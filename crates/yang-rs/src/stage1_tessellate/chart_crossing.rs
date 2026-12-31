//! Stage-1 chart simplicity (Yang §4.5.4 "removing illegal intersections",
//! 2026-09-05): a face's unrolled boundary polygon must be SIMPLE before the
//! CDT sees it. [`chart_polygon_crossings`] finds every proper crossing
//! between boundary chords (a sweep-pruned pair scan), and
//! [`chart_rim_demand`] turns the crossings that involve a RIM chord into
//! the rim segment count that clears them — the crossed vertex's radial
//! distance to the rim halves the allowed sagitta (a factor-2 margin).
//! The planar CDT path feeds it the circle itself. A cylinder or cone face is
//! held to the same rule on its mesh: [`flipped_rim_demand`] reads the
//! triangles that face against the surface, each standing on a rim chord
//! that passes on the far side of one of the face's vertices.
//!
//! Anchors: R0044 face 173 at N = 131 — its two rims clear each other
//! (gap 2.25, sag 1.06) but a rim chord 176 units long still passes over
//! the hyperbola × surface-pair junction vertex that sits 0.5 units inside
//! the band. F0082
//! face 372 (2026-09-12) — a cylinder's base cap re-entering the next union
//! with the two corners where the near-coplanar stack's plane∩plane line
//! meets the rectangle walls 1.457e-3 inside the rim (r 0.2123) under a
//! 40° rim chord (N = 9, sag 1.3e-2): the planar CDT refused the
//! self-crossing ring loud; the scan derives N = 38 and the driver's retry
//! lands the cap.

/// A chord of chart polygon `poly`, from its vertex `seg` to `seg + 1`
/// (wrapping).
pub(crate) type ChartSeg = (usize, usize);

/// Every PROPER crossing between two chords of the chart polygons (the outer
/// boundary and the holes, all as closed loops). Chords that share a vertex
/// (adjacent chords of one loop, or two loops touching at a vertex) do not
/// cross; collinear overlaps are not reported (they are not what a coarse
/// sample produces — the CDT stop stays loud for those). Pairs are returned
/// with the lower `(poly, seg)` first, in scan order.
pub(crate) fn chart_polygon_crossings(
    polys: &[Vec<cad_primitives::Point2>],
) -> Vec<(ChartSeg, ChartSeg)> {
    struct Seg {
        id: ChartSeg,
        a: (f64, f64),
        b: (f64, f64),
        xmin: f64,
        xmax: f64,
        ymin: f64,
        ymax: f64,
    }
    let mut segs: Vec<Seg> = Vec::new();
    for (pi, poly) in polys.iter().enumerate() {
        let n = poly.len();
        if n < 2 {
            continue;
        }
        for k in 0..n {
            let (p, q) = (poly[k], poly[(k + 1) % n]);
            let a = (p.x(), p.y());
            let b = (q.x(), q.y());
            segs.push(Seg {
                id: (pi, k),
                a,
                b,
                xmin: a.0.min(b.0),
                xmax: a.0.max(b.0),
                ymin: a.1.min(b.1),
                ymax: a.1.max(b.1),
            });
        }
    }
    segs.sort_by(|s, t| {
        s.xmin
            .partial_cmp(&t.xmin)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(s.id.cmp(&t.id))
    });
    let orient = |o: (f64, f64), p: (f64, f64), q: (f64, f64)| -> f64 {
        (p.0 - o.0) * (q.1 - o.1) - (p.1 - o.1) * (q.0 - o.0)
    };
    let mut out: Vec<(ChartSeg, ChartSeg)> = Vec::new();
    for i in 0..segs.len() {
        let s = &segs[i];
        for t in &segs[i + 1..] {
            if t.xmin > s.xmax {
                break; // sorted by xmin: nothing further can overlap in x
            }
            if t.ymin > s.ymax || t.ymax < s.ymin {
                continue;
            }
            // Shared endpoint (adjacent chords, or loops touching at a vertex).
            if s.a == t.a || s.a == t.b || s.b == t.a || s.b == t.b {
                continue;
            }
            let o1 = orient(s.a, s.b, t.a);
            let o2 = orient(s.a, s.b, t.b);
            let o3 = orient(t.a, t.b, s.a);
            let o4 = orient(t.a, t.b, s.b);
            if o1 * o2 < 0.0 && o3 * o4 < 0.0 {
                let (lo, hi) = if s.id <= t.id {
                    (s.id, t.id)
                } else {
                    (t.id, s.id)
                };
                out.push((lo, hi));
            }
        }
    }
    out.sort();
    out
}

/// A rim circle as it appears in a face's chart: the centre of its chart
/// image, that image's chart radius `ell`, and the circle's 3-D `radius`
/// (the radius the Stage-1 sagitta `r(1 − cos(π/N))` is taken at). A cone's
/// development puts every rim about the origin at `ell = h / cos α`; a plane
/// carries the circle itself (`ell = radius`, the centre projected into the
/// face frame).
pub(crate) struct RimChart {
    pub(crate) center: (f64, f64),
    pub(crate) ell: f64,
    pub(crate) radius: f64,
}

/// The rim segment count that clears `crossings` on a chart whose rim
/// circles `rim` describes: for every crossing whose chord `c` belongs to a
/// rim (`rim(c) = Some(_)`), the crossed chord's endpoints `q` sit at radial
/// distance `d = |‖q − center‖ − ell|` from the rim's chart image, and the
/// rim must keep `sag(radius, N) = radius(1 − cos(π/N)) ≤ d / 2` (the
/// thin-band guard's factor-2 margin; on a cone the 3-D sagitta bounds the
/// development sagitta by `sin α`, so this is conservative there).
///
/// `d` is the SMALLER of the crossed chord's endpoint distances **among the
/// endpoints that are not on the rim** (2026-09-12, F0082 face 372): a chord
/// that leaves a rim vertex for a point just inside the rim is crossed
/// because of that inside point — the rim chords must pass outside IT — and
/// near the rim vertex the chord departs the circle more steeply than any
/// rim chord of a shorter span, so no rim chord can cross it there. An
/// endpoint within `1e-9·(1 + ell)` of the rim (the on-circle band the rim
/// sampler itself accepts) is "on the rim"; a crossed chord with both
/// endpoints on the rim derives nothing. The demand is the max over
/// crossings; `None` when no crossing involves a rim chord, no crossed
/// endpoint is off the rim, or the density would exceed 4096 (a true
/// near-tangency: the loud stop stands, P9).
pub(crate) fn chart_rim_demand(
    polys: &[Vec<cad_primitives::Point2>],
    crossings: &[(ChartSeg, ChartSeg)],
    rim: impl Fn(ChartSeg) -> Option<RimChart>,
) -> Option<usize> {
    let pt = |(pi, k): ChartSeg, second: bool| -> (f64, f64) {
        let poly = &polys[pi];
        let p = poly[(k + usize::from(second)) % poly.len()];
        (p.x(), p.y())
    };
    let positive = |x: f64| x.partial_cmp(&0.0) == Some(std::cmp::Ordering::Greater);
    let mut demand: Option<usize> = None;
    for &(a, b) in crossings {
        for (rim_seg, other) in [(a, b), (b, a)] {
            let Some(rc) = rim(rim_seg) else {
                continue;
            };
            if !positive(rc.radius) || !positive(rc.ell) {
                continue; // a degenerate rim / NaN
            }
            let dist = |q: (f64, f64)| -> f64 {
                let (dx, dy) = (q.0 - rc.center.0, q.1 - rc.center.1);
                ((dx * dx + dy * dy).sqrt() - rc.ell).abs()
            };
            let on_rim_band = 1e-9 * (1.0 + rc.ell);
            let d = [pt(other, false), pt(other, true)]
                .into_iter()
                .map(dist)
                .filter(|&d| d > on_rim_band)
                .fold(f64::INFINITY, f64::min);
            if !d.is_finite() {
                continue; // every crossed endpoint is ON the rim (or NaN)
            }
            if let Some(n) = rim_demand_at(rc.radius, d) {
                demand = Some(demand.map_or(n, |m: usize| m.max(n)));
            }
        }
    }
    demand
}

/// The smallest rim segment count whose sagitta `radius·(1 − cos(π/N))` is
/// inside half of `d`; `None` past 4096 (a true near-tangency: the loud stop
/// stands, P9).
pub(crate) fn rim_demand_at(radius: f64, d: f64) -> Option<usize> {
    let sag = |n: usize| radius * (1.0 - (std::f64::consts::PI / n as f64).cos());
    let mut n = 3usize;
    while sag(n) > d / 2.0 {
        n += 1;
        if n > 4096 {
            return None;
        }
    }
    Some(n)
}

/// A rim circle in space: centre, unit normal, radius.
pub(crate) type RimCircle = ([f64; 3], [f64; 3], f64);

/// The rim segment count that clears a face mesh's `flipped` triangles
/// (each its three vertex ids and their positions). A triangle faces against
/// its surface because one of its edges is a boundary chord passing on the
/// far side of the triangle's third vertex; where that chord is a rim
/// circle's (`rim(a, b) = Some(_)`), the rim must keep its sagitta inside
/// half the third vertex's distance `d` to the circle
/// ([`rim_demand_at`]). A third vertex within `1e-9·(1 + radius)` of the
/// circle is on the rim and derives nothing. The demand is the max over the
/// triangles; `None` when no flipped triangle stands on a rim chord.
pub(crate) fn flipped_rim_demand(
    flipped: &[([u32; 3], [[f64; 3]; 3])],
    rim: impl Fn(u32, u32) -> Option<RimCircle>,
) -> Option<usize> {
    let mut demand: Option<usize> = None;
    for (ids, pts) in flipped {
        for k in 0..3 {
            let (a, b, s) = (ids[k], ids[(k + 1) % 3], pts[(k + 2) % 3]);
            let Some((c, n, radius)) = rim(a, b) else {
                continue;
            };
            if radius.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            let w = [s[0] - c[0], s[1] - c[1], s[2] - c[2]];
            let z = w[0] * n[0] + w[1] * n[1] + w[2] * n[2];
            let rho =
                ((w[0] - z * n[0]).powi(2) + (w[1] - z * n[1]).powi(2) + (w[2] - z * n[2]).powi(2))
                    .sqrt();
            let d = ((rho - radius).powi(2) + z * z).sqrt();
            if d.partial_cmp(&(1e-9 * (1.0 + radius))) != Some(std::cmp::Ordering::Greater) {
                continue;
            }
            if let Some(m) = rim_demand_at(radius, d) {
                demand = Some(demand.map_or(m, |x| x.max(m)));
            }
        }
    }
    demand
}

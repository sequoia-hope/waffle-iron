//! Yang §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:540-548`) — a curve
//! the optimization has reduced to one point.
//!
//! "During optimization, we remove a point if it is too close to another
//! point on the same loop. For cases where … after removing all the points
//! too close to each other, there is only one point left, the point being
//! either a tangent point or a point on a small loop. Then we compare the
//! normal vectors of the two surfaces … Otherwise, it belongs to a loop … we
//! … use this point as a seed to find the whole loop."
//!
//! The removals are several passes (the same-point merge, the removal at
//! the model tolerance, §4.5.3's out-and-back point), so the reading is one
//! vantage point over all of them: [`pair_curves`] lists the curves the mesh
//! holds when the relocation is done, and [`lone_point_loops`] reads, when
//! the removals are done, which of them the mesh no longer holds an edge of.
//! Such a curve is one point. [`arc_from_lone_point`] is the tracing: the
//! curve of the two surfaces is followed from the point, each way, while it
//! stays inside the two faces. The kernel does not put a traced loop into
//! the meshes (ledger N91), so a loop that is there is a failure of the
//! meshes to hold it, and §4.5.2's: it is recorded against the two faces.
//!
//! Whether a point of a face's surface is inside the face is read from the
//! face's own mesh and its own edges. The mesh says where the face is: the
//! point lies over it, no farther off it than the mesh is off the surface.
//! At a mesh edge the face ends on, the B-Rep edge says where it ends: the
//! point must lie on the triangle's side of that edge's divider
//! ([`FaceCrease::divider`]) — a chord of a curved edge is up to its sagitta
//! from the edge, and a sliver thinner than that is the customer. An edge
//! with no divider (a `SurfacePair` edge) is read from the chord. Inside is
//! strictly inside, by more than the band: a curve that rides an edge is on
//! the boundary, and no arc of it is counted.

use crate::shell_contact::{closest_on_triangle, surface_deviation};
use crate::stage4_boundary_curve::FaceCrease;
use crate::stage4_relocate::{relocate_onto_implicit_pair, surface_distance_and_normal};
use crate::{BRep, InputId, Mesh, Surface, TriangleAttribution};
use cad_primitives::Point3;
use std::collections::{BTreeMap, BTreeSet};

type V3 = [f64; 3];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: V3) -> f64 {
    dot(a, a).sqrt()
}
fn dist(a: V3, b: V3) -> f64 {
    norm(sub(a, b))
}
fn along(a: V3, d: V3, t: f64) -> V3 {
    [a[0] + t * d[0], a[1] + t * d[1], a[2] + t * d[2]]
}

/// One face of an operand, as its Stage-1 mesh and its B-Rep edges hold it.
pub(crate) struct FaceDomain<'m> {
    mesh: &'m Mesh,
    tris: Vec<u32>,
    /// Every mesh edge one triangle of the face uses, `(v_min, v_max)`, with
    /// the divider of the B-Rep edge it samples where there is one.
    boundary: BTreeMap<(u32, u32), Option<Surface>>,
    /// The largest mesh-to-surface deviation over the face.
    dev: f64,
    /// The shortest triangle edge of the face.
    shortest: f64,
    pub(crate) surface: Surface,
}

impl<'m> FaceDomain<'m> {
    /// `creases` are the face's own (`CreaseIndex::faces[face]`).
    pub(crate) fn new(
        brep: &'m BRep,
        face: u32,
        creases: &[FaceCrease],
        band: f64,
    ) -> Option<Self> {
        let mesh = brep.as_mesh();
        let surface = brep.faces().get(face as usize)?.surface;
        let pt = |v: u32| mesh.verts.get(v as usize).map(|p| p.as_array());
        let mut tris = Vec::new();
        let mut uses: BTreeMap<(u32, u32), u32> = BTreeMap::new();
        let (mut dev, mut shortest) = (0.0_f64, f64::INFINITY);
        for (t, tri) in mesh.tris.iter().enumerate() {
            if brep.tri_face().get(t) != Some(&face) {
                continue;
            }
            tris.push(t as u32);
            let pts = [pt(tri[0])?, pt(tri[1])?, pt(tri[2])?];
            dev = dev.max(surface_deviation(&surface, pts));
            for k in 0..3 {
                let (i, j) = (tri[k], tri[(k + 1) % 3]);
                *uses.entry((i.min(j), i.max(j))).or_default() += 1;
                let l = dist(pts[k], pts[(k + 1) % 3]);
                if l > 0.0 {
                    shortest = shortest.min(l);
                }
            }
        }
        if tris.is_empty() || !shortest.is_finite() || !dev.is_finite() {
            return None;
        }
        let mut boundary = BTreeMap::new();
        for ((i, j), n) in uses {
            if n != 1 {
                continue;
            }
            let (a, b) = (pt(i)?, pt(j)?);
            let m = along(a, sub(b, a), 0.5);
            // The crease whose divider holds both ends; of several (the two
            // ends of an arc lie on its chord's plane too), the one the
            // chord stays nearest.
            let divider = creases
                .iter()
                .filter_map(|c| {
                    let on = |x: V3| metric_distance(c.divider, x).is_some_and(|g| g.abs() <= band);
                    (on(a) && on(b))
                        .then(|| metric_distance(c.divider, m).map(|g| (g.abs(), c.divider)))
                        .flatten()
                })
                .min_by(|x, y| x.0.total_cmp(&y.0))
                .map(|(_, d)| d);
            boundary.insert((i, j), divider);
        }
        Some(FaceDomain {
            mesh,
            tris,
            boundary,
            dev,
            shortest,
            surface,
        })
    }

    fn tri_pts(&self, t: u32) -> Option<[V3; 3]> {
        let tri = self.mesh.tris.get(t as usize)?;
        Some([
            self.mesh.verts.get(tri[0] as usize)?.as_array(),
            self.mesh.verts.get(tri[1] as usize)?.as_array(),
            self.mesh.verts.get(tri[2] as usize)?.as_array(),
        ])
    }

    /// Is `q`, a point of the face's surface, strictly inside the face.
    pub(crate) fn holds(&self, q: V3, band: f64) -> bool {
        let mut best: Option<(f64, u32, V3)> = None;
        for &t in &self.tris {
            let Some([a, b, c]) = self.tri_pts(t) else {
                continue;
            };
            let cp = closest_on_triangle(q, a, b, c);
            let d = dist(q, cp);
            if best.is_none_or(|(bd, _, _)| d < bd) {
                best = Some((d, t, cp));
            }
        }
        let Some((d, t, cp)) = best else {
            return false;
        };
        let (Some(tri), Some(p)) = (self.mesh.tris.get(t as usize), self.tri_pts(t)) else {
            return false;
        };
        let centroid = [
            (p[0][0] + p[1][0] + p[2][0]) / 3.0,
            (p[0][1] + p[1][1] + p[2][1]) / 3.0,
            (p[0][2] + p[1][2] + p[2][2]) / 3.0,
        ];
        let normal = cross(sub(p[1], p[0]), sub(p[2], p[0]));
        let nl = norm(normal);
        // Whether the mesh is left through an edge whose divider reads it.
        let mut through_exact_edge = false;
        for k in 0..3 {
            let (i, j) = (tri[k], tri[(k + 1) % 3]);
            let Some(divider) = self.boundary.get(&(i.min(j), i.max(j))) else {
                continue;
            };
            let (p0, p1, p2) = (p[k], p[(k + 1) % 3], p[(k + 2) % 3]);
            let e = sub(p1, p0);
            let el2 = dot(e, e);
            if el2 <= 0.0 {
                continue;
            }
            // The edge's inward normal in the triangle's plane.
            let w = sub(p2, p0);
            let inward = sub(w, e.map(|c| c * dot(w, e) / el2));
            let il = norm(inward);
            if il <= 0.0 {
                continue;
            }
            let inward = inward.map(|c| c / il);
            let cp_on_edge = dot(sub(cp, p0), inward).abs() <= band;
            // The triangle's side of the divider: its third corner's, or
            // (three corners on the divider: a chord fan of a disc) its
            // centroid's.
            let side = divider.and_then(|s| {
                let far = |x: V3| metric_distance(s, x).filter(|g| g.abs() > band);
                let g_ref = far(p2).or_else(|| far(centroid))?;
                Some((s, g_ref.signum()))
            });
            match side {
                Some((s, sign)) => {
                    match metric_distance(s, q) {
                        Some(g) if sign * g > band => {}
                        _ => return false,
                    }
                    through_exact_edge |= cp_on_edge;
                }
                None => {
                    if cp_on_edge && dot(sub(q, cp), inward) <= band {
                        return false;
                    }
                }
            }
        }
        // Off the mesh no farther than the mesh is off the surface; past a
        // chord of an edge whose divider held the point, only the distance
        // off the triangle's plane is the mesh's to answer for.
        let off = if through_exact_edge && nl > 0.0 {
            (dot(sub(q, cp), normal) / nl).abs()
        } else {
            d
        };
        off <= self.dev * 1.0001 + band
    }
}

/// Metric signed distance of `p` to `s` (a cone's radial residual × cos α).
fn metric_distance(s: Surface, p: V3) -> Option<f64> {
    let scale = match s {
        Surface::Cone { half_angle, .. } => half_angle.cos(),
        _ => 1.0,
    };
    crate::geom::signed_distance_to_surface(s, Point3::new(p[0], p[1], p[2]))
        .ok()
        .map(|d| d * scale)
        .filter(|d| d.is_finite())
}

/// The most steps a curve is followed for, each way. A way that stops here
/// has met neither a face edge nor the mesh: its length is a lower bound.
const MAX_STEPS: usize = 65_536;

/// One way along the curve from a lone point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Way {
    /// How far the curve runs inside both faces: the sum of the steps'
    /// chords, so a little under the arc.
    pub(crate) length: f64,
    /// The way ended at a point the mesh holds on a curve of the two faces.
    pub(crate) reached_mesh: bool,
}

fn point_segment_distance(w: V3, p: V3, q: V3) -> f64 {
    let e = sub(q, p);
    let l2 = dot(e, e);
    if l2 <= 0.0 {
        return dist(w, p);
    }
    let t = (dot(sub(w, p), e) / l2).clamp(0.0, 1.0);
    dist(w, along(p, e, t))
}

/// The curve of the two faces' surfaces followed from `x`, each way along
/// `n_A × n_B`, while it stays inside both faces and until it meets one of
/// `held` — the points the mesh holds on a curve of these two faces. `None`
/// where there is no curve to follow from `x`: the surfaces are tangent
/// there (§4.3.3's tangent point), or `x` is on no point of both.
pub(crate) fn arc_from_lone_point(
    fa: &FaceDomain<'_>,
    fb: &FaceDomain<'_>,
    x: V3,
    band: f64,
    held: &[V3],
) -> Option<[Way; 2]> {
    let (sa, sb) = (fa.surface, fb.surface);
    let solve = |p: V3| -> Option<V3> {
        relocate_onto_implicit_pair(Point3::new(p[0], p[1], p[2]), sa, sb).map(|q| q.as_array())
    };
    let tangent = |q: V3| -> Option<V3> {
        let (_, na) = surface_distance_and_normal(sa, q)?;
        let (_, nb) = surface_distance_and_normal(sb, q)?;
        let c = cross(na, nb);
        let l = norm(c);
        // Yang §5's angular tolerance.
        (l > 1e-6 * norm(na) * norm(nb)).then(|| c.map(|v| v / l))
    };
    let inside = |q: V3| fa.holds(q, band) && fb.holds(q, band);
    // A held point on the stretch p → q: within the stretch's own sag off
    // its chord.
    let meets = |p: V3, q: V3, sag: f64| {
        held.iter()
            .any(|&w| point_segment_distance(w, p, q) <= sag + band)
    };
    let start = solve(x)?;
    let t0 = tangent(start)?;
    let h = fa.shortest.min(fb.shortest) / 8.0;
    if !(h.is_finite() && h > band) {
        return None;
    }
    let mut out = [Way {
        length: 0.0,
        reached_mesh: false,
    }; 2];
    let mut closed = false;
    for (slot, dir) in [1.0_f64, -1.0].into_iter().enumerate() {
        if closed {
            out[1] = out[0];
            break;
        }
        let mut p = start;
        let mut t = t0.map(|c| c * dir);
        let way = &mut out[slot];
        for _ in 0..MAX_STEPS {
            // Predict along the tangent, correct onto the curve.
            let mut step = h;
            let q = loop {
                let guess = along(p, t, step);
                match solve(guess) {
                    Some(c) if dist(c, guess) <= 0.5 * step && dist(c, p) > 0.25 * step => {
                        break Some((c, dist(c, guess)))
                    }
                    _ => {
                        step *= 0.5;
                        if step < h / 1024.0 {
                            break None;
                        }
                    }
                }
            };
            let Some((q, sag)) = q else {
                break;
            };
            if !inside(q) {
                // The curve leaves a face between p and q: find where.
                let (mut lo, mut hi, mut end) = (0.0, step, None);
                for _ in 0..40 {
                    let mid = 0.5 * (lo + hi);
                    match solve(along(p, t, mid)) {
                        Some(c) if inside(c) => {
                            lo = mid;
                            end = Some(c);
                        }
                        _ => hi = mid,
                    }
                }
                if let Some(e) = end {
                    way.length += dist(p, e);
                    way.reached_mesh = meets(p, e, sag);
                }
                break;
            }
            way.length += dist(p, q);
            if meets(p, q, sag) {
                way.reached_mesh = true;
                break;
            }
            // Back at the start: the curve is closed inside both faces, and
            // the other way is the same loop.
            if way.length > 4.0 * h && dist(q, start) <= step {
                closed = true;
                break;
            }
            let Some(tn) = tangent(q) else {
                break;
            };
            t = if dot(tn, t) < 0.0 { tn.map(|c| -c) } else { tn };
            p = q;
        }
    }
    Some(out)
}

/// One curve of the mesh: a connected run of mesh edges that each bound a
/// triangle of face `fa` of A and a triangle of face `fb` of B, with its
/// points where they stood when it was read.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PairCurve {
    pub(crate) fa: u32,
    pub(crate) fb: u32,
    pub(crate) points: Vec<(u32, V3)>,
}

/// Per face pair `(fa, fb)`: the mesh edges with a triangle of each.
fn pair_edges(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
) -> BTreeMap<(u32, u32), Vec<(u32, u32)>> {
    let slot_of = |t: usize| {
        attribution.get(t).copied().flatten().map(|att| {
            (
                match att.input {
                    InputId::A => 0usize,
                    InputId::B => 1,
                },
                att.face,
            )
        })
    };
    // An edge of both operands joins two vertices of both operands: only
    // those edges are kept, so the map is the size of the curves and not of
    // the mesh.
    let mut of_operand = vec![0u8; mesh.verts.len()];
    for (t, tri) in mesh.tris.iter().enumerate() {
        if let Some((slot, _)) = slot_of(t) {
            for &v in tri {
                if let Some(m) = of_operand.get_mut(v as usize) {
                    *m |= 1 << slot;
                }
            }
        }
    }
    let both = |v: u32| of_operand.get(v as usize) == Some(&3);
    let mut on_edge: BTreeMap<(u32, u32), [BTreeSet<u32>; 2]> = BTreeMap::new();
    for (t, tri) in mesh.tris.iter().enumerate() {
        let Some((slot, face)) = slot_of(t) else {
            continue;
        };
        for k in 0..3 {
            let (i, j) = (tri[k], tri[(k + 1) % 3]);
            if i != j && both(i) && both(j) {
                on_edge.entry((i.min(j), i.max(j))).or_default()[slot].insert(face);
            }
        }
    }
    let mut out: BTreeMap<(u32, u32), Vec<(u32, u32)>> = BTreeMap::new();
    for (edge, [fa, fb]) in on_edge {
        for &x in &fa {
            for &y in &fb {
                out.entry((x, y)).or_default().push(edge);
            }
        }
    }
    out
}

/// Every curve the mesh holds, by face pair ([`PairCurve`]).
pub(crate) fn pair_curves(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
) -> Vec<PairCurve> {
    let mut out = Vec::new();
    for ((fa, fb), edges) in pair_edges(mesh, attribution) {
        // Connected components of the pair's edges.
        let mut parent: BTreeMap<u32, u32> = BTreeMap::new();
        fn find(parent: &mut BTreeMap<u32, u32>, v: u32) -> u32 {
            let mut r = v;
            while let Some(&p) = parent.get(&r) {
                if p == r {
                    break;
                }
                r = p;
            }
            parent.insert(v, r);
            r
        }
        for &(u, v) in &edges {
            parent.entry(u).or_insert(u);
            parent.entry(v).or_insert(v);
            let (ru, rv) = (find(&mut parent, u), find(&mut parent, v));
            if ru != rv {
                parent.insert(ru.max(rv), ru.min(rv));
            }
        }
        let verts: Vec<u32> = parent.keys().copied().collect();
        let mut comps: BTreeMap<u32, Vec<(u32, V3)>> = BTreeMap::new();
        for v in verts {
            let Some(p) = mesh.verts.get(v as usize) else {
                continue;
            };
            let root = find(&mut parent, v);
            comps.entry(root).or_default().push((v, p.as_array()));
        }
        out.extend(
            comps
                .into_values()
                .map(|points| PairCurve { fa, fb, points }),
        );
    }
    out
}

/// d_p (`refs/text/yang2025_hybrid_boolean.txt:744-745`) at `x`,
/// scale-relative as everywhere else.
fn d_p_at(x: V3) -> f64 {
    cad_primitives::TAU_MODEL * (1.0 + x.iter().fold(0.0_f64, |m, c| m.max(c.abs())))
}

/// The curves of `before` the mesh no longer holds an edge of: no point of
/// the curve is on an edge of its two faces, and no point of the mesh that
/// is on one stands where a point of the curve stood (the curve was merged
/// into another run of the same two faces, which passes on from there).
pub(crate) fn reduced_to_a_point<'c>(
    before: &'c [PairCurve],
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
) -> Vec<&'c PairCurve> {
    let after: BTreeMap<(u32, u32), BTreeSet<u32>> = pair_edges(mesh, attribution)
        .into_iter()
        .map(|(pair, edges)| (pair, edges.into_iter().flat_map(|(u, v)| [u, v]).collect()))
        .collect();
    let none = BTreeSet::new();
    before
        .iter()
        .filter(|c| {
            let held = after.get(&(c.fa, c.fb)).unwrap_or(&none);
            if c.points.iter().any(|(v, _)| held.contains(v)) {
                return false;
            }
            !held.iter().any(|&w| {
                mesh.verts.get(w as usize).is_some_and(|q| {
                    let q = q.as_array();
                    c.points.iter().any(|&(_, x)| dist(q, x) <= d_p_at(x))
                })
            })
        })
        .collect()
}

/// Yang §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:540-548`): "after
/// removing all the points too close to each other, there is only one point
/// left, the point being either a tangent point or a point on a small loop.
/// Then we compare the normal vectors of the two surfaces … Otherwise, it
/// belongs to a loop … we … use this point as a seed to find the whole
/// loop."
///
/// `before` are the curves the mesh held when the relocation was done
/// ([`pair_curves`]); the mesh is as the §4.3.3 removals leave it. A curve
/// the mesh no longer holds an edge of ([`reduced_to_a_point`]) is one
/// point. Where the two surfaces cross there, their curve is followed from
/// it ([`arc_from_lone_point`]). A way that reaches a curve the mesh holds
/// makes the point that curve's own (`:502-506`); otherwise an arc inside
/// both faces longer than d_p — two points farther apart than "too close"
/// — is a loop the meshes do not hold. The kernel does not put a traced loop into the meshes (ledger
/// N91), so the loop is recorded against the two faces for §4.5.2
/// (`boolean::refine_loop`), as a missed intersection.
///
/// Measured on the pair matrix's cylinder × cone cut, seed 1 (2026-12-30): a
/// sliver 236 mm long and 2.5 mm deep between a cap, its lateral and the
/// cone, of which the meshes hold a 15 mm wedge at one corner. The wedge's
/// two rim crossings relocate to the one exact triple point there, the
/// same-point merge joins them, and §4.5.3's out-and-back removal takes
/// what is left: one body for two, closed and on-surface, with an empty
/// failure set.
///
/// Tracing only: `YANG_452_PROBE` prints each loop, and
/// `YANG_S433_LONE_POINT_LOG=<path>` appends one line per reduced curve.
pub(crate) fn lone_point_loops(
    before: &[PairCurve],
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    a: &BRep,
    b: &BRep,
) {
    use crate::stage4_boundary_curve::{CreaseIndex, FaceCrease};
    let reduced = reduced_to_a_point(before, mesh, attribution);
    if reduced.is_empty() {
        return;
    }
    let (ca, cb) = (CreaseIndex::build(a), CreaseIndex::build(b));
    let none: Vec<FaceCrease> = Vec::new();
    // Per face pair: the points the mesh holds on its curves.
    let held: BTreeMap<(u32, u32), Vec<V3>> = pair_edges(mesh, attribution)
        .into_iter()
        .map(|(pair, edges)| {
            let verts: BTreeSet<u32> = edges.into_iter().flat_map(|(u, v)| [u, v]).collect();
            let points = verts
                .into_iter()
                .filter_map(|v| mesh.verts.get(v as usize).map(|p| p.as_array()))
                .collect();
            (pair, points)
        })
        .collect();
    for c in reduced {
        let Some(&(_, x0)) = c.points.first() else {
            continue;
        };
        let d_p = d_p_at(x0);
        let (da, db) = (
            FaceDomain::new(a, c.fa, ca.faces.get(c.fa as usize).unwrap_or(&none), d_p),
            FaceDomain::new(b, c.fb, cb.faces.get(c.fb as usize).unwrap_or(&none), d_p),
        );
        // The curve from each place a point of it stood. One that reaches a
        // curve the mesh holds is that curve's own point (`:502-506`: "a
        // point is regarded redundant if it falls in another accurately
        // solved intersection curve"); of the others, the longest arc.
        let mut seeds: Vec<V3> = Vec::new();
        for &(_, x) in &c.points {
            if !seeds.iter().any(|&s| dist(s, x) <= d_p) {
                seeds.push(x);
            }
        }
        let held: &[V3] = held.get(&(c.fa, c.fb)).map_or(&[], Vec::as_slice);
        let mut ways: Vec<(V3, [Way; 2])> = Vec::new();
        if let (Some(da), Some(db)) = (&da, &db) {
            for &x in &seeds {
                if let Some(w) = arc_from_lone_point(da, db, x, d_p, held) {
                    ways.push((x, w));
                }
            }
        }
        let longest = ways
            .iter()
            .filter(|(_, w)| !w[0].reached_mesh && !w[1].reached_mesh)
            .map(|&(x, w)| (w[0].length.max(w[1].length), x, [w[0].length, w[1].length]))
            .max_by(|p, q| p.0.total_cmp(&q.0));
        if let Some(path) = std::env::var_os("YANG_S433_LONE_POINT_LOG") {
            use std::io::Write as _;
            let case = std::env::var("ASSAY_CASE").unwrap_or_default();
            let rung = crate::stage1_tessellate::chord_refine_scale();
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = file.write_all(
                    format!(
                        "{case} rung={rung} A:{} B:{} points={} seeds={} at=({:.6e},{:.6e},{:.6e}) \
                         arc={:?} d_p={d_p:.3e}\n",
                        c.fa,
                        c.fb,
                        c.points.len(),
                        seeds.len(),
                        x0[0],
                        x0[1],
                        x0[2],
                        ways.iter().map(|(_, w)| *w).collect::<Vec<_>>(),
                    )
                    .as_bytes(),
                );
            }
        }
        let Some((length, x, arc)) = longest else {
            continue;
        };
        if length.is_nan() || length <= d_p {
            continue;
        }
        if std::env::var_os("YANG_452_PROBE").is_some() {
            eprintln!(
                "YANG_S433_LONE_POINT A:{} x B:{} at ({:.9},{:.9},{:.9}): the curve runs \
                 {:.4e} and {:.4e} from it inside both faces",
                c.fa, c.fb, x[0], x[1], x[2], arc[0], arc[1]
            );
        }
        crate::repair_census::log("s433_lone_point_loop", 1);
        crate::boolean::failures::record(crate::boolean::failures::FailureSite {
            trigger: crate::boolean::failures::FailureTrigger::MissedIntersection,
            faces: vec![(InputId::A, c.fa), (InputId::B, c.fb)],
            detail: format!(
                "the curve of these two faces was reduced to one point at \
                 ({:.6e}, {:.6e}, {:.6e}), where the two surfaces cross; their curve runs at \
                 least {length:.3e} from it inside both faces (a small loop, Yang §4.3.3)",
                x[0], x[1], x[2]
            ),
        });
    }
}

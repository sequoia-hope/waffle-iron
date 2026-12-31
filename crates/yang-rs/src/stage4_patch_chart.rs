//! F2 — the §4.4.1 patch chart on the face's parameter domain.
//!
//! Spec: `specs/yang_f2_patch_chart.md`. Yang 2025 §4.4.1 triangulates each
//! trimmed patch "totally ... in the parametric domain"
//! (`refs/text/yang2025_hybrid_boolean.txt:560-561`). The paper's NURBS faces
//! carry their seam and degenerate edges in the face loop; ours do not, so
//! this module supplies them: it charts a patch in its surface's
//! [`ParamSurface`] domain, cuts a patch that wraps a period open along a
//! seam, and represents a cone apex or a sphere pole inside the patch as a
//! degenerate EDGE of the chart polygon whose copies all map to one mesh
//! vertex.
//!
//! The patch's own triangles answer every topological question: they are
//! developed onto the universal cover of the domain, and the period lattice
//! their loops reach, the degenerate points they cover and the windings of
//! the boundary cycles classify the patch (spec §3).

use crate::param_surface::{AnalyticInverse, Degeneracy, ParamSurface, Uv};
use crate::stage4_project::point_in_polygon;
use crate::stage4_update::Patch;
use crate::Surface;
use cad_primitives::{Point2, Point3};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Whether the §4.4.1 update reads a chart point its cycles pass more than
/// once as one point of the polygon ([`weld_passes`]). NOT WIRED: built and
/// pinned, and measured on its three corpus customers
/// (`specs/yang_f2_fig11b_cdt_input_merge.md` §8.28) — two of them then stop
/// loudly on what the rebuilt patch uncovers, and both stops are answered
/// first.
pub(crate) const PASSES_WIRED: bool = false;

/// A degenerate edge is split into pieces no wider than this in u — the
/// angular span the analytic Bézier nets are split to (F5a §3).
const MAX_DEGENERATE_PIECE: f64 = std::f64::consts::FRAC_PI_2;
/// Bisection depth cap for a seam iso-line's subdivision.
const MAX_SEAM_DEPTH: u32 = 10;

/// Which chart polygon the patch's topology called for (spec §3 item 5).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DomainClass {
    /// Wraps no period and covers no degenerate point.
    Disc,
    /// Two opposite cycles wind the u period (an azimuth band).
    UBand,
    /// Two opposite cycles wind the v period (a torus tube band).
    VBand,
    /// One cycle winds the azimuth around a degenerate point the patch covers
    /// (a cone apex, a sphere pole).
    Cap,
    /// A sphere patch covering both poles; every cycle is a hole.
    Zone,
    /// A patch that wraps both periods of its domain (a torus with holes in
    /// it); every cycle is a hole of the whole domain rectangle.
    Whole,
}

/// Why the domain chart refused a patch. Every variant is loud: the caller
/// keeps the patch's triangles and names the class in its census.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DomainRefusal {
    /// The surface's inverse refused a patch vertex (a cone point behind the
    /// apex, an invalid surface).
    Inverse,
    /// More than two of the patch's triangles share an edge and run along it
    /// two or more times oftener one way than the other: two sheets, which
    /// no boundary cycle bounds. (An edge its triangles cover as often one
    /// way as the other is a FOLD — triangles lapping over each other on one
    /// sheet — and is charted: the cycles are the net boundary, and the CDT
    /// replaces the lapping triangles.)
    NotManifold,
    /// The patch's triangles are not edge-connected.
    Disconnected,
    /// Two developments of one vertex differ by something other than whole
    /// periods, or the patch's loops reach both periods and it is not the
    /// whole domain with holes in it (a cycle winds, or the loops reach only
    /// part of the period lattice).
    Lattice,
    /// A triangle winds around an axis the surface has no degenerate point
    /// on.
    WindingTriangle,
    /// A boundary cycle passes through a degenerate point (an apex or pole ON
    /// the patch boundary).
    DegenerateOnCycle,
    /// Two distinct mesh vertices sit on one degenerate point.
    DegenerateVertices,
    /// The cycle windings and covered degenerate points fit no class.
    Cycles,
    /// A disc's outer loop meets its own copy one period on: the face is
    /// wider than a turn on some iso-line and is not an embedded disc.
    SelfOverlap,
    /// No seam clear of every cycle exists.
    NoSeam,
    /// A cycle is shorter than 3 vertices, a vertex is in no triangle, or the
    /// polygon has zero area.
    Polygon,
    /// A replaced triangle's d(T) could not be certified.
    Certify,
    /// A cycle edge joins two vertices at one chart point.
    ZeroEdge,
    /// The cycles pass one chart point more than once and fit no polygon
    /// there: what is left of the outer loop once the holes touching it are
    /// cut out is no closed walk round an area, or the triangles round the
    /// point do not lie in sectors with one vertex each.
    Passes,
}

/// One pass of a boundary cycle through a chart point the cycles pass more
/// than once: the cycle arrives along one edge and leaves along another, on
/// the vertex `vert` — the passes of one point may be one mesh vertex (a
/// patch touching itself there) or one copy per sheet of a pinch. The
/// patch's triangles at the point lie in sectors, each counter-clockwise in
/// the chart from a constrained edge round to the next: `first` is the far
/// end of the edge of this pass a sector starts at, `last` that of the edge a
/// sector ends at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pass {
    pub first: u32,
    pub last: u32,
    pub vert: ChartVert,
}

/// A chart-polygon vertex: an existing mesh vertex, or the `k`-th new one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ChartVert {
    Mesh(u32),
    New(usize),
}

/// One patch charted on its surface's parameter domain.
#[derive(Debug, Clone)]
pub(crate) struct DomainChart {
    pub class: DomainClass,
    /// The chart polygon in (u, v): `boundary` CCW, `holes` as walked;
    /// `verts` also holds the carried interior points (`interior`).
    pub polygon: Patch,
    /// 1:1 with `polygon.verts`.
    pub back: Vec<ChartVert>,
    /// 1:1 with `polygon.verts`: the vertex is a copy on a degenerate edge.
    pub degenerate: Vec<bool>,
    /// Indices into `polygon.verts` of the carried interior vertices.
    pub interior: Vec<u32>,
    /// Positions of the new vertices (`ChartVert::New(k)`), exactly on the
    /// surface.
    pub new_verts: Vec<Point3>,
    /// Certified max d(T) of the replaced triangles, read on their developed
    /// coordinates.
    pub old_max: f64,
    /// `min(old_max, d_ε)` — the budget the rebuild must meet.
    pub budget: f64,
    /// Arc length per unit of u and of v at the polygon's centre: the scale
    /// the CDT's Delaunay criterion runs in.
    pub metric: [f64; 2],
    /// Interior vertices lying outside the polygon on every copy (relocated
    /// past the curve), removed rather than carried.
    pub removed_outside: usize,
    /// The surface's period on each axis.
    pub period: [Option<f64>; 2],
    /// The replaced triangles' sampling scale as an arc length: the widest
    /// of them along an axis the surface curves in, the smaller of the two
    /// where it curves in both. Zero on a surface that curves in neither.
    pub old_arc_span: f64,
    /// The chart points the cycles pass more than once, each with its
    /// passes. Such a point is ONE vertex of the polygon, which its loops
    /// share or pass again.
    pub passes: BTreeMap<u32, Vec<Pass>>,
}

impl DomainChart {
    /// The vertex of each triangle corner that sits on a point the cycles
    /// pass more than once: `(triangle, corner) → vertex`. `tris` index the
    /// chart polygon's vertices and are counter-clockwise in the chart (the
    /// CDT's output). Every other corner is `back` of its index.
    ///
    /// A corner is given the vertex of the sector its triangle lies in: the
    /// triangles round the point from one constrained edge to the next. The
    /// pass that leaves along the first edge and the pass that arrives along
    /// the last are on one vertex, or the patch is refused.
    pub(crate) fn pass_corners(
        &self,
        tris: &[[u32; 3]],
    ) -> Result<BTreeMap<(usize, usize), ChartVert>, DomainRefusal> {
        let mut out = BTreeMap::new();
        if self.passes.is_empty() {
            return Ok(out);
        }
        let key = |a: u32, b: u32| if a < b { (a, b) } else { (b, a) };
        let mut walls: BTreeSet<(u32, u32)> = BTreeSet::new();
        for lp in std::iter::once(&self.polygon.boundary).chain(&self.polygon.holes) {
            let n = lp.len();
            for i in 0..n {
                let (a, b) = (lp[i], lp[(i + 1) % n]);
                if self.passes.contains_key(&a) || self.passes.contains_key(&b) {
                    walls.insert(key(a, b));
                }
            }
        }
        // Per point: the triangles round it, by the corner that follows it.
        let mut fans: BTreeMap<u32, BTreeMap<u32, (usize, usize, u32)>> = BTreeMap::new();
        for (ti, t) in tris.iter().enumerate() {
            for k in 0..3 {
                if self.passes.contains_key(&t[k]) {
                    let (x, y) = (t[(k + 1) % 3], t[(k + 2) % 3]);
                    if fans
                        .entry(t[k])
                        .or_default()
                        .insert(x, (ti, k, y))
                        .is_some()
                    {
                        return Err(DomainRefusal::Passes);
                    }
                }
            }
        }
        for (&p, passes) in &self.passes {
            let Some(fan) = fans.get(&p) else {
                continue;
            };
            let mut taken = 0usize;
            for (&a, _) in fan.iter().filter(|(&x, _)| walls.contains(&key(p, x))) {
                let mut sector: Vec<(usize, usize)> = Vec::new();
                let mut at = a;
                let b = loop {
                    let &(ti, k, y) = fan.get(&at).ok_or(DomainRefusal::Passes)?;
                    sector.push((ti, k));
                    if sector.len() > fan.len() {
                        return Err(DomainRefusal::Passes);
                    }
                    if walls.contains(&key(p, y)) {
                        break y;
                    }
                    at = y;
                };
                let mut from = passes.iter().filter(|q| q.first == a);
                let mut to = passes.iter().filter(|q| q.last == b);
                let (Some(from), None, Some(to), None) =
                    (from.next(), from.next(), to.next(), to.next())
                else {
                    return Err(DomainRefusal::Passes);
                };
                if from.vert != to.vert {
                    return Err(DomainRefusal::Passes);
                }
                taken += sector.len();
                for c in sector {
                    out.insert(c, from.vert);
                }
            }
            if taken != fan.len() {
                return Err(DomainRefusal::Passes);
            }
        }
        Ok(out)
    }

    /// The copy of `q` (whole periods away on each periodic axis) inside the
    /// chart polygon and outside its holes.
    pub(crate) fn place(&self, q: Uv) -> Option<Uv> {
        const KS: [f64; 5] = [0.0, -1.0, 1.0, -2.0, 2.0];
        let shifts = |p: Option<f64>| -> Vec<f64> {
            match p {
                Some(p) => KS.iter().map(|k| k * p).collect(),
                None => vec![0.0],
            }
        };
        for du in shifts(self.period[0]) {
            for dv in shifts(self.period[1]) {
                let c = Point2::new(q.x() + du, q.y() + dv);
                if point_in_polygon(c, &self.polygon.boundary, &self.polygon.verts)
                    && !self
                        .polygon
                        .holes
                        .iter()
                        .any(|h| point_in_polygon(c, h, &self.polygon.verts))
                {
                    return Some(c);
                }
            }
        }
        None
    }
}

/// d(T) corners for a triangle with chart corners `uv`: a corner on a
/// degenerate iso-line has no azimuth, so it takes the u of a corner that
/// has one — the covering rectangle is then the wedge the triangle spans.
pub(crate) fn dt_corners(uv: [Uv; 3], degenerate: [bool; 3]) -> [Uv; 3] {
    let Some(k) = (0..3).find(|&k| !degenerate[k]) else {
        return uv;
    };
    let mut out = uv;
    for m in 0..3 {
        if degenerate[m] {
            out[m] = Point2::new(uv[k].x(), uv[m].y());
        }
    }
    out
}

struct Ctx<'a> {
    surface: &'a Surface,
    verts: &'a [Point3],
    period: [Option<f64>; 2],
    deg_v: Vec<f64>,
}

impl Ctx<'_> {
    fn inv(&self, v: u32, seed: Option<Uv>) -> Result<Uv, DomainRefusal> {
        let p = self
            .verts
            .get(v as usize)
            .ok_or(DomainRefusal::Polygon)?
            .as_array();
        self.surface
            .inverse(p, seed)
            .map_err(|_| DomainRefusal::Inverse)
    }

    fn is_deg(&self, uv: Uv) -> bool {
        self.deg_v.contains(&uv.y())
    }

    /// Whole periods between two developments of one point, per axis;
    /// `None` when a non-periodic coordinate differs.
    fn periods_between(&self, a: Uv, b: Uv) -> Option<(i64, i64)> {
        let mut k = [0i64; 2];
        for (ax, d) in [(0, b.x() - a.x()), (1, b.y() - a.y())] {
            match self.period[ax] {
                Some(p) => k[ax] = (d / p).round() as i64,
                None if d != 0.0 => return None,
                None => {}
            }
        }
        Some((k[0], k[1]))
    }

    fn eval(&self, uv: Uv) -> Result<Point3, DomainRefusal> {
        self.surface
            .eval(uv)
            .map(|q| Point3::new(q[0], q[1], q[2]))
            .map_err(|_| DomainRefusal::Inverse)
    }
}

fn coord(p: Point2, ax: usize) -> f64 {
    if ax == 0 {
        p.x()
    } else {
        p.y()
    }
}

fn shifted(p: Point2, ax: usize, by: f64) -> Point2 {
    if ax == 0 {
        Point2::new(p.x() + by, p.y())
    } else {
        Point2::new(p.x(), p.y() + by)
    }
}

/// The patch's triangles developed onto the universal cover of the domain.
struct Development {
    corner: Vec<[Uv; 3]>,
    deg: Vec<[bool; 3]>,
    lattice: BTreeSet<(i64, i64)>,
    /// The first non-degenerate development of each vertex.
    vert_uv: BTreeMap<u32, Uv>,
    /// Mesh vertices sitting exactly on a degenerate iso-line, by iso value
    /// (as bits, for ordering).
    deg_vertex: BTreeMap<u64, BTreeSet<u32>>,
    /// Degenerate iso values (as bits) some triangle winds around.
    wound: BTreeSet<u64>,
}

fn develop(ctx: &Ctx<'_>, old: &[[u32; 3]]) -> Result<Development, DomainRefusal> {
    let n = old.len();
    if n == 0 {
        return Err(DomainRefusal::Polygon);
    }
    let mut edges: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    let mut net: BTreeMap<(u32, u32), i32> = BTreeMap::new();
    for (ti, t) in old.iter().enumerate() {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            edges.entry((a.min(b), a.max(b))).or_default().push(ti);
            *net.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
        }
    }
    if edges.iter().any(|(e, ts)| ts.len() > 2 && net[e].abs() > 1) {
        return Err(DomainRefusal::NotManifold);
    }
    let place =
        |t: [u32; 3], known: [Option<Uv>; 3]| -> Result<([Uv; 3], [bool; 3]), DomainRefusal> {
            let mut seed = (0..3).find_map(|m| known[m].filter(|&c| !ctx.is_deg(c)));
            if seed.is_none() {
                for &v in &t {
                    let c = ctx.inv(v, None)?;
                    if !ctx.is_deg(c) {
                        seed = Some(c);
                        break;
                    }
                }
            }
            let seed = seed.ok_or(DomainRefusal::Inverse)?;
            let mut uv = [seed; 3];
            let mut deg = [false; 3];
            for m in 0..3 {
                uv[m] = match known[m] {
                    Some(c) => c,
                    None => ctx.inv(t[m], Some(seed))?,
                };
                deg[m] = ctx.is_deg(uv[m]);
            }
            Ok((uv, deg))
        };

    let mut corner = vec![[Point2::new(0.0, 0.0); 3]; n];
    let mut deg = vec![[false; 3]; n];
    let mut placed = vec![false; n];
    let mut lattice = BTreeSet::new();
    let (c0, d0) = place(old[0], [None; 3])?;
    corner[0] = c0;
    deg[0] = d0;
    placed[0] = true;
    let mut queue = VecDeque::from([0usize]);
    while let Some(ti) = queue.pop_front() {
        let t = old[ti];
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let shared = [
                (a, corner[ti][k], deg[ti][k]),
                (b, corner[ti][(k + 1) % 3], deg[ti][(k + 1) % 3]),
            ];
            for &tj in &edges[&(a.min(b), a.max(b))] {
                if tj == ti {
                    continue;
                }
                if !placed[tj] {
                    let mut known = [None; 3];
                    for m in 0..3 {
                        for &(v, c, _) in &shared {
                            if old[tj][m] == v {
                                known[m] = Some(c);
                            }
                        }
                    }
                    let (c, d) = place(old[tj], known)?;
                    corner[tj] = c;
                    deg[tj] = d;
                    placed[tj] = true;
                    queue.push_back(tj);
                } else {
                    for &(v, c, dv) in &shared {
                        if dv {
                            continue;
                        }
                        for m in 0..3 {
                            if old[tj][m] == v && !deg[tj][m] {
                                let k = ctx
                                    .periods_between(c, corner[tj][m])
                                    .ok_or(DomainRefusal::Lattice)?;
                                if k != (0, 0) {
                                    lattice.insert(k);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if placed.iter().any(|&p| !p) {
        return Err(DomainRefusal::Disconnected);
    }

    let mut vert_uv = BTreeMap::new();
    let mut deg_vertex: BTreeMap<u64, BTreeSet<u32>> = BTreeMap::new();
    let mut wound = BTreeSet::new();
    for ti in 0..n {
        for m in 0..3 {
            if deg[ti][m] {
                deg_vertex
                    .entry(corner[ti][m].y().to_bits())
                    .or_default()
                    .insert(old[ti][m]);
            } else {
                vert_uv.entry(old[ti][m]).or_insert(corner[ti][m]);
            }
        }
        // A triangle around the azimuth axis: its corner azimuths, unwrapped
        // consecutively, sum to ±2π.
        if let (Some(p), false) = (ctx.period[0], deg[ti].iter().any(|&d| d)) {
            let half = 0.5 * p;
            let wrap = |d: f64| d - p * (d / p).round();
            let u = corner[ti].map(|c| c.x());
            let s = wrap(u[1] - u[0]) + wrap(u[2] - u[1]) + wrap(u[0] - u[2]);
            if s.abs() > half {
                let v_mean = (corner[ti][0].y() + corner[ti][1].y() + corner[ti][2].y()) / 3.0;
                let which = match ctx.deg_v.len() {
                    0 => return Err(DomainRefusal::WindingTriangle),
                    1 => ctx.deg_v[0],
                    _ => {
                        // Two degenerate iso-lines (a sphere's poles): the one
                        // on the triangle's side of the middle.
                        let (lo, hi) = (
                            ctx.deg_v.iter().copied().fold(f64::INFINITY, f64::min),
                            ctx.deg_v.iter().copied().fold(f64::NEG_INFINITY, f64::max),
                        );
                        if v_mean > 0.5 * (lo + hi) {
                            hi
                        } else {
                            lo
                        }
                    }
                };
                wound.insert(which.to_bits());
            }
        }
    }
    Ok(Development {
        corner,
        deg,
        lattice,
        vert_uv,
        deg_vertex,
        wound,
    })
}

/// One boundary cycle unwrapped along itself.
struct Walk {
    verts: Vec<u32>,
    pts: Vec<Uv>,
    /// The first vertex reached again after one walk round.
    close: Uv,
    wind: (i64, i64),
}

impl Walk {
    /// The chart point of position `i` (any `i ≥ 0`), shifted by the walk's
    /// winding for every completed round.
    fn at(&self, i: usize, period: [Option<f64>; 2]) -> (u32, Uv) {
        let n = self.verts.len();
        let (q, r) = (i / n, i % n);
        let p = self.pts[r];
        let du = period[0].map_or(0.0, |t| t * (q as i64 * self.wind.0) as f64);
        let dv = period[1].map_or(0.0, |t| t * (q as i64 * self.wind.1) as f64);
        (self.verts[r], Point2::new(p.x() + du, p.y() + dv))
    }

    /// Edges as chart segments with their mesh endpoints.
    fn edges(&self) -> impl Iterator<Item = ((u32, Uv), (u32, Uv))> + '_ {
        let n = self.verts.len();
        (0..n).map(move |i| {
            let b = if i + 1 < n {
                self.pts[i + 1]
            } else {
                self.close
            };
            ((self.verts[i], self.pts[i]), (self.verts[(i + 1) % n], b))
        })
    }
}

fn walk(ctx: &Ctx<'_>, cyc: &[u32], start: Uv) -> Result<Walk, DomainRefusal> {
    if cyc.len() < 3 {
        return Err(DomainRefusal::Polygon);
    }
    let mut pts = Vec::with_capacity(cyc.len());
    pts.push(start);
    for &v in &cyc[1..] {
        let c = ctx.inv(v, pts.last().copied())?;
        if ctx.is_deg(c) {
            return Err(DomainRefusal::DegenerateOnCycle);
        }
        pts.push(c);
    }
    let close = ctx.inv(cyc[0], pts.last().copied())?;
    let wind = ctx
        .periods_between(start, close)
        .ok_or(DomainRefusal::Lattice)?;
    Ok(Walk {
        verts: cyc.to_vec(),
        pts,
        close,
        wind,
    })
}

/// Proper crossing or touching of two chart segments.
fn segments_meet(a0: Point2, a1: Point2, b0: Point2, b1: Point2) -> bool {
    let o = |p: Point2, q: Point2, r: Point2| {
        (q.x() - p.x()) * (r.y() - p.y()) - (q.y() - p.y()) * (r.x() - p.x())
    };
    let (d1, d2) = (o(a0, a1, b0), o(a0, a1, b1));
    let (d3, d4) = (o(b0, b1, a0), o(b0, b1, a1));
    d1 * d2 <= 0.0 && d3 * d4 <= 0.0
}

/// A seam segment is clear when it meets no cycle edge on any copy (two
/// periods either way on every periodic axis), edges incident to its own
/// mesh endpoints excepted.
fn seam_clear(
    walks: &[Walk],
    period: [Option<f64>; 2],
    s0: Point2,
    s1: Point2,
    ends: &[u32],
) -> bool {
    let ku: &[i64] = if period[0].is_some() {
        &[-2, -1, 0, 1, 2]
    } else {
        &[0]
    };
    let kv: &[i64] = if period[1].is_some() {
        &[-2, -1, 0, 1, 2]
    } else {
        &[0]
    };
    for w in walks {
        for ((va, pa), (vb, pb)) in w.edges() {
            if ends.contains(&va) || ends.contains(&vb) {
                continue;
            }
            for &i in ku {
                for &j in kv {
                    let du = period[0].map_or(0.0, |t| t * i as f64);
                    let dv = period[1].map_or(0.0, |t| t * j as f64);
                    let a = Point2::new(pa.x() + du, pa.y() + dv);
                    let b = Point2::new(pb.x() + du, pb.y() + dv);
                    if segments_meet(s0, s1, a, b) {
                        return false;
                    }
                }
            }
        }
    }
    true
}

/// The point at `t` along the iso-line that holds coordinate `ax` at `c`.
fn iso_at(ax: usize, c: f64, t: f64) -> Point2 {
    if ax == 0 {
        Point2::new(c, t)
    } else {
        Point2::new(t, c)
    }
}

/// Points strictly between `v0` and `v1` on the iso-line that holds
/// coordinate `ax` at `u`, ordered from `v0`, so that each piece's chord
/// stays within `sag` of the surface at its midpoint (bisection;
/// depth-capped — the caller's d(T) gate certifies).
fn iso_points(
    ctx: &Ctx<'_>,
    ax: usize,
    u: f64,
    v0: f64,
    v1: f64,
    sag: f64,
) -> Result<Vec<f64>, DomainRefusal> {
    #[allow(clippy::too_many_arguments)]
    fn rec(
        ctx: &Ctx<'_>,
        ax: usize,
        u: f64,
        a: f64,
        b: f64,
        sag: f64,
        depth: u32,
        out: &mut Vec<f64>,
    ) -> Result<(), DomainRefusal> {
        if depth >= MAX_SEAM_DEPTH {
            return Ok(());
        }
        let m = 0.5 * (a + b);
        let (pa, pb, pm) = (
            ctx.eval(iso_at(ax, u, a))?.as_array(),
            ctx.eval(iso_at(ax, u, b))?.as_array(),
            ctx.eval(iso_at(ax, u, m))?.as_array(),
        );
        let mid = [
            0.5 * (pa[0] + pb[0]),
            0.5 * (pa[1] + pb[1]),
            0.5 * (pa[2] + pb[2]),
        ];
        let d =
            ((pm[0] - mid[0]).powi(2) + (pm[1] - mid[1]).powi(2) + (pm[2] - mid[2]).powi(2)).sqrt();
        if d <= sag {
            return Ok(());
        }
        rec(ctx, ax, u, a, m, sag, depth + 1, out)?;
        out.push(m);
        rec(ctx, ax, u, m, b, sag, depth + 1, out)
    }
    let mut out = Vec::new();
    rec(ctx, ax, u, v0, v1, sag, 0, &mut out)?;
    Ok(out)
}

/// The copy of `q` in the domain cell with lower corner `origin` and the
/// periods `period` for sides.
fn cell(q: Uv, origin: (f64, f64), period: (f64, f64)) -> Uv {
    Point2::new(
        q.x() - period.0 * ((q.x() - origin.0) / period.0).floor(),
        q.y() - period.1 * ((q.y() - origin.1) / period.1).floor(),
    )
}

struct Builder {
    pts: Vec<Uv>,
    back: Vec<ChartVert>,
    deg: Vec<bool>,
}

impl Builder {
    fn push(&mut self, p: Uv, b: ChartVert, d: bool) -> u32 {
        self.pts.push(p);
        self.back.push(b);
        self.deg.push(d);
        (self.pts.len() - 1) as u32
    }

    fn area2(&self, lp: &[u32]) -> f64 {
        (0..lp.len())
            .map(|i| {
                let (a, b) = (
                    self.pts[lp[i] as usize],
                    self.pts[lp[(i + 1) % lp.len()] as usize],
                );
                a.x() * b.y() - b.x() * a.y()
            })
            .sum()
    }

    /// Orient `outer` CCW; refuse a zero or non-finite area.
    fn ccw(&self, mut outer: Vec<u32>) -> Result<Vec<u32>, DomainRefusal> {
        let a = self.area2(&outer);
        if a == 0.0 || !a.is_finite() {
            return Err(DomainRefusal::Polygon);
        }
        if a < 0.0 {
            outer.reverse();
        }
        Ok(outer)
    }

    fn inside(&self, q: Uv, outer: &[u32], holes: &[Vec<u32>]) -> bool {
        point_in_polygon(q, outer, &self.pts)
            && !holes.iter().any(|h| point_in_polygon(q, h, &self.pts))
    }
}

/// Place each walk in `idx` as a hole on the copy (shifts along `ax`) whose
/// first vertex lies inside `outer`.
fn place_holes(
    b: &mut Builder,
    walks: &[Walk],
    idx: &[usize],
    outer: &[u32],
    shift_axis: Option<(usize, f64)>,
) -> Result<Vec<Vec<u32>>, DomainRefusal> {
    let mut holes = Vec::new();
    for &hi in idx {
        let w = &walks[hi];
        let ks: Vec<f64> = match shift_axis {
            Some((_, p)) => [0.0, -1.0, 1.0, -2.0, 2.0].iter().map(|k| k * p).collect(),
            None => vec![0.0],
        };
        let ax = shift_axis.map_or(0, |s| s.0);
        let by = ks
            .into_iter()
            .find(|&s| point_in_polygon(shifted(w.pts[0], ax, s), outer, &b.pts))
            .ok_or(DomainRefusal::Polygon)?;
        let lp = w
            .verts
            .iter()
            .zip(&w.pts)
            .map(|(&v, &p)| b.push(shifted(p, ax, by), ChartVert::Mesh(v), false))
            .collect();
        holes.push(lp);
    }
    Ok(holes)
}

/// The polygon of cycles that pass one chart point more than once.
///
/// The CDT's input is the points and constrained edges of the trimmed patch
/// in the parameter domain (`refs/text/yang2025_hybrid_boolean.txt:556-561`),
/// and a point of the domain is one point of it however often the boundary
/// passes there: two parts of a patch meeting at a vertex, a hole tangent to
/// the outer loop, a line pinch through the patch with one copy of the line
/// per sheet. Chart vertices at one position are read as the first of them,
/// so a loop may pass a vertex again and run along an edge both ways. The
/// CDT finds the outside of the outer loop from the hull, which does not
/// reach a hole that touches the loop: a part of the outer loop that turns
/// the other way between two passes of a point is cut out as a hole. The
/// passes are recorded so that each triangle corner at such a point is given
/// its own vertex ([`DomainChart::pass_corners`]).
///
/// `outer` is counter-clockwise. Returns the loops unchanged, with no pass,
/// when no two loop vertices share a position.
#[allow(clippy::type_complexity)]
fn weld_passes(
    b: &Builder,
    outer: Vec<u32>,
    holes: Vec<Vec<u32>>,
) -> Result<(Vec<u32>, Vec<Vec<u32>>, BTreeMap<u32, Vec<Pass>>), DomainRefusal> {
    // `+ 0.0` reads -0.0 as 0.0, the way the triangulation compares.
    let at = |i: u32| {
        let p = b.pts[i as usize];
        [(p.x() + 0.0).to_bits(), (p.y() + 0.0).to_bits()]
    };
    let mut first_at: BTreeMap<[u64; 2], u32> = BTreeMap::new();
    let mut canon: BTreeMap<u32, u32> = BTreeMap::new();
    let mut shared: BTreeSet<u32> = BTreeSet::new();
    for &i in outer.iter().chain(holes.iter().flatten()) {
        let c = *first_at.entry(at(i)).or_insert(i);
        if canon.insert(i, c).is_some() || c != i {
            shared.insert(c);
        }
    }
    if shared.is_empty() {
        return Ok((outer, holes, BTreeMap::new()));
    }
    // A copy on a degenerate edge shares no point: left to the CDT's refusal.
    if canon
        .iter()
        .any(|(&i, c)| shared.contains(c) && b.deg[i as usize])
    {
        return Ok((outer, holes, BTreeMap::new()));
    }

    let mut passes: BTreeMap<u32, Vec<Pass>> = BTreeMap::new();
    let mut new_outer: Vec<u32> = Vec::new();
    let mut new_holes: Vec<Vec<u32>> = Vec::new();
    for (li, lp) in std::iter::once(&outer).chain(holes.iter()).enumerate() {
        let is_outer = li == 0;
        let area = b.area2(lp);
        if area == 0.0 || !area.is_finite() {
            return Err(DomainRefusal::Polygon);
        }
        // The patch lies to the left of the outer loop, and to the left of a
        // hole walked clockwise.
        let left = is_outer || area < 0.0;
        let n = lp.len();
        let welded: Vec<u32> = lp.iter().map(|i| canon[i]).collect();
        for k in 0..n {
            let (prev, c, next) = (welded[(k + n - 1) % n], welded[k], welded[(k + 1) % n]);
            if next == c {
                return Err(DomainRefusal::ZeroEdge);
            }
            if shared.contains(&c) {
                let (first, last) = if left { (next, prev) } else { (prev, next) };
                passes.entry(c).or_default().push(Pass {
                    first,
                    last,
                    vert: b.back[lp[k] as usize],
                });
            }
        }
        if !is_outer {
            // A hole is taken out by parity, which a loop passing a point
            // again keeps.
            new_holes.push(welded);
            continue;
        }
        // The outer loop, cut at each point it passes again into parts (the
        // edges between two passes of the point, parts cut earlier left
        // out). A part that turns clockwise is a hole touching the loop; the
        // others — a part turning with the loop, a line run out along and
        // back — stay in it, in the loop's order.
        let mut part_of: Vec<usize> = vec![usize::MAX; n];
        let mut clockwise: Vec<bool> = Vec::new();
        let mut stack: Vec<usize> = Vec::with_capacity(n);
        let mut on_stack: BTreeMap<u32, usize> = BTreeMap::new();
        let mut close = |ks: &[usize], clockwise: &mut Vec<bool>, holes: &mut Vec<Vec<u32>>| {
            let part: Vec<u32> = ks.iter().map(|&k| welded[k]).collect();
            let is_hole = b.area2(&part) < 0.0;
            for &k in ks {
                part_of[k] = clockwise.len();
            }
            clockwise.push(is_hole);
            if is_hole {
                holes.push(part);
            }
        };
        for (k, &c) in welded.iter().enumerate() {
            if shared.contains(&c) {
                if let Some(&from) = on_stack.get(&c) {
                    let ks: Vec<usize> = stack.drain(from..).collect();
                    for &j in &ks[1..] {
                        on_stack.remove(&welded[j]);
                    }
                    close(&ks, &mut clockwise, &mut new_holes);
                } else {
                    on_stack.insert(c, stack.len());
                }
            }
            stack.push(k);
        }
        close(&stack, &mut clockwise, &mut new_holes);
        let kept: Vec<usize> = (0..n).filter(|&k| !clockwise[part_of[k]]).collect();
        // What is left is one closed walk: each edge kept ends where the
        // next begins.
        let m = kept.len();
        if (0..m).any(|i| welded[(kept[i] + 1) % n] != welded[kept[(i + 1) % m]]) {
            return Err(DomainRefusal::Passes);
        }
        new_outer = kept.iter().map(|&k| welded[k]).collect();
        let a = b.area2(&new_outer);
        if m < 3 || a.is_nan() || a <= 0.0 {
            return Err(DomainRefusal::Passes);
        }
    }
    Ok((new_outer, new_holes, passes))
}

/// What a chart needs to know about a patch besides its boundary cycles:
/// where its vertices sit on the universal cover of the domain, which
/// degenerate points it covers, which periods its loops reach, and the
/// bound its triangles met. [`ChartFacts::of_triangles`] reads them off the
/// patch's own triangles (the §4.4.1 update); a face that has no mesh yet
/// states them from its loops (§4.1, roadmap F5b).
#[derive(Debug, Clone)]
pub(crate) struct ChartFacts {
    /// Certified max d(T) of the triangles the chart replaces; `INFINITY`
    /// when it replaces none (the budget is then d_ε alone).
    pub old_max: f64,
    /// Their widest extent in u and in v.
    pub old_span: [f64; 2],
    /// A cover coordinate of each vertex off the degenerate iso-lines: at
    /// least the first vertex of every cycle and every carried vertex.
    pub vert_uv: BTreeMap<u32, Uv>,
    /// Mesh vertices on each degenerate iso-line (iso value as bits).
    pub deg_vertex: BTreeMap<u64, BTreeSet<u32>>,
    /// Degenerate iso values the patch covers with no vertex on them.
    pub wound: BTreeSet<u64>,
    /// Whole-period pairs the patch's loops reach.
    pub lattice: BTreeSet<(i64, i64)>,
    /// Vertices that may be carried as interior points of the chart.
    pub carried: BTreeSet<u32>,
}

impl ChartFacts {
    /// The facts of a patch with triangles `old`, developed onto the cover.
    fn of_triangles(
        ctx: &Ctx<'_>,
        surface: &Surface,
        old: &[[u32; 3]],
    ) -> Result<Self, DomainRefusal> {
        let dev = develop(ctx, old)?;
        // The replaced triangles' certified bound, on their developed
        // corners.
        let mut old_max = 0.0f64;
        let mut old_span = [0.0f64; 2];
        for ti in 0..old.len() {
            let uv = dt_corners(dev.corner[ti], dev.deg[ti]);
            let d = crate::stage4_dt::d_of_t(surface, uv).map_err(|_| DomainRefusal::Certify)?;
            old_max = old_max.max(d);
            for (ax, span) in old_span.iter_mut().enumerate() {
                let c = uv.map(|q| coord(q, ax));
                let ext = c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]);
                *span = span.max(ext);
            }
        }
        Ok(ChartFacts {
            old_max,
            old_span,
            vert_uv: dev.vert_uv,
            deg_vertex: dev.deg_vertex,
            wound: dev.wound,
            lattice: dev.lattice,
            carried: old.iter().flatten().copied().collect(),
        })
    }
}

impl ChartFacts {
    /// The facts of a FACE from its trim cycles alone (Yang 2025 §4.1.2: a
    /// trimmed face is its surface's domain inside its boundary curves).
    /// Each cycle is a closed walk of mesh vertices with the face on its left
    /// seen along the face's outward normal; `reversed` says that normal is
    /// the surface's own negated, so the face is on a cycle's RIGHT in
    /// (u, v). `apex` lists the face's vertices that are on no cycle (a
    /// cone's apex vertex): one on a degenerate iso-line is the chart's
    /// vertex there.
    ///
    /// What the loops decide (measured against the mesh on the corpus,
    /// `specs/yang_f5b_stage1_one_cdt_per_face.md` §5b):
    ///
    /// - no cycle winds a period, one turns the face's way: a disc with the
    ///   others as holes;
    /// - no cycle winds and none turns the face's way: the whole domain
    ///   with holes in it, where the domain is closed (a sphere, a torus);
    /// - two cycles wind the azimuth opposite ways: the band between them;
    /// - one cycle winds the azimuth: the cap between it and the degenerate
    ///   point on the face's side of it — or the only degenerate point the
    ///   surface has, since a closed one-edge loop has no direction of its
    ///   own and only that side is bounded.
    ///
    /// Anything else is refused (`Cycles`), a torus band among them: its two
    /// loops bound two bands and the copy of the second loop on the other
    /// period is not read here yet.
    fn of_loops(
        ctx: &Ctx<'_>,
        cycles: &[Vec<u32>],
        reversed: bool,
        apex: &[u32],
        points: &[u32],
    ) -> Result<Self, DomainRefusal> {
        let mut vert_uv: BTreeMap<u32, Uv> = BTreeMap::new();
        // The points the face holds inside it, each on its principal period.
        let mut held: Vec<(u32, Uv)> = Vec::with_capacity(points.len());
        for &v in points {
            let q = ctx.inv(v, None)?;
            if ctx.is_deg(q) {
                return Err(DomainRefusal::DegenerateOnCycle);
            }
            held.push((v, q));
        }
        let mut walks = Vec::with_capacity(cycles.len());
        for c in cycles {
            let Some(&first) = c.first() else {
                return Err(DomainRefusal::Polygon);
            };
            let start = match vert_uv.get(&first) {
                Some(&q) => q,
                None => ctx.inv(first, None)?,
            };
            if ctx.is_deg(start) {
                return Err(DomainRefusal::DegenerateOnCycle);
            }
            vert_uv.entry(first).or_insert(start);
            walks.push(walk(ctx, c, start)?);
        }
        let mut deg_vertex: BTreeMap<u64, BTreeSet<u32>> = BTreeMap::new();
        for &v in apex {
            let q = ctx.inv(v, None)?;
            if ctx.is_deg(q) {
                deg_vertex.entry(q.y().to_bits()).or_default().insert(v);
            }
        }
        // Twice the area a non-winding walk encloses on the cover, signed
        // the face's way.
        let turn = |w: &Walk| -> f64 {
            let n = w.pts.len();
            let mut a2 = 0.0;
            for i in 0..n {
                let (p, q) = (w.pts[i], if i + 1 < n { w.pts[i + 1] } else { w.close });
                a2 += p.x() * q.y() - q.x() * p.y();
            }
            if reversed {
                -a2
            } else {
                a2
            }
        };
        let winding: Vec<usize> = (0..walks.len())
            .filter(|&i| walks[i].wind != (0, 0))
            .collect();
        let both_periodic = ctx.period[0].is_some() && ctx.period[1].is_some();
        let mut lattice = BTreeSet::new();
        let mut wound = BTreeSet::new();
        match winding.len() {
            0 => {
                let outers = walks.iter().filter(|w| turn(w) > 0.0).count();
                match (outers, ctx.deg_v.len(), both_periodic) {
                    (1, _, _) => {
                        // On the cover a disc's holes lie inside its outer
                        // loop. A loop read from its own first vertex sits
                        // on that vertex's principal period, which may be
                        // whole periods from the outer loop's: each hole is
                        // read on the copy the outer loop encloses.
                        let oi = walks
                            .iter()
                            .position(|w| turn(w) > 0.0)
                            .ok_or(DomainRefusal::Cycles)?;
                        let outer_pts = &walks[oi].pts;
                        let ring: Vec<u32> = (0..outer_pts.len() as u32).collect();
                        // An embedded disc lifts to the cover one-to-one:
                        // its loop and the loop's copy a period on neither
                        // cross nor hold a vertex of one another.
                        for ax in 0..2 {
                            let Some(p) = ctx.period[ax] else {
                                continue;
                            };
                            let moved: Vec<Uv> =
                                outer_pts.iter().map(|&q| shifted(q, ax, p)).collect();
                            let crosses = crate::stage1_tessellate::chart_polygon_crossings(&[
                                outer_pts.clone(),
                                moved.clone(),
                            ])
                            .iter()
                            .any(|(a, b)| a.0 != b.0);
                            let nested =
                                moved.iter().any(|&q| point_in_polygon(q, &ring, outer_pts))
                                    || outer_pts
                                        .iter()
                                        .any(|&q| point_in_polygon(q, &ring, &moved));
                            if crosses || nested {
                                return Err(DomainRefusal::SelfOverlap);
                            }
                        }
                        let on_outer: BTreeSet<u32> = walks[oi].verts.iter().copied().collect();
                        let steps = |ax: usize| -> Vec<f64> {
                            match ctx.period[ax] {
                                Some(p) => {
                                    [0.0, -1.0, 1.0, -2.0, 2.0].iter().map(|k| k * p).collect()
                                }
                                None => vec![0.0],
                            }
                        };
                        for (i, w) in walks.iter().enumerate() {
                            // A hole every vertex of which is the outer
                            // loop's was read from the outer loop's copy.
                            let Some(at) = (i != oi)
                                .then(|| w.verts.iter().position(|v| !on_outer.contains(v)))
                                .flatten()
                            else {
                                continue;
                            };
                            let by = steps(0)
                                .into_iter()
                                .flat_map(|du| steps(1).into_iter().map(move |dv| (du, dv)))
                                .find(|&(du, dv)| {
                                    let q = Point2::new(w.pts[at].x() + du, w.pts[at].y() + dv);
                                    point_in_polygon(q, &ring, outer_pts)
                                })
                                .ok_or(DomainRefusal::Polygon)?;
                            if by != (0.0, 0.0) {
                                let q0 = w.pts[0];
                                vert_uv
                                    .insert(w.verts[0], Point2::new(q0.x() + by.0, q0.y() + by.1));
                            }
                        }
                        // A held point likewise: on the copy the outer loop
                        // encloses. One it encloses on no copy stays where
                        // it is, and the chart does not carry it.
                        for (_, q) in held.iter_mut() {
                            let at = steps(0)
                                .into_iter()
                                .flat_map(|du| steps(1).into_iter().map(move |dv| (du, dv)))
                                .map(|(du, dv)| Point2::new(q.x() + du, q.y() + dv))
                                .find(|&c| point_in_polygon(c, &ring, outer_pts));
                            if let Some(c) = at {
                                *q = c;
                            }
                        }
                    }
                    (0, 2, false) => wound.extend(ctx.deg_v.iter().map(|v| v.to_bits())),
                    (0, 0, true) => {
                        lattice.insert((1, 0));
                        lattice.insert((0, 1));
                    }
                    _ => return Err(DomainRefusal::Cycles),
                }
            }
            2 if !both_periodic => {
                lattice.insert((1, 0));
            }
            1 if !both_periodic => {
                let w = &walks[winding[0]];
                if w.wind.1 != 0 || w.wind.0.abs() != 1 {
                    return Err(DomainRefusal::Cycles);
                }
                // Walking toward +u the face's side is +v, unless reversed.
                let up = (w.wind.0 > 0) != reversed;
                let v_mean = w.pts.iter().map(|q| q.y()).sum::<f64>() / w.pts.len() as f64;
                let on_side =
                    ctx.deg_v
                        .iter()
                        .copied()
                        .find(|&d| if up { d > v_mean } else { d < v_mean });
                let d = match (on_side, ctx.deg_v.as_slice()) {
                    (Some(d), _) => d,
                    (None, &[only]) => only,
                    _ => return Err(DomainRefusal::Cycles),
                };
                wound.insert(d.to_bits());
            }
            _ => return Err(DomainRefusal::Cycles),
        }
        // A vertex on a degenerate point the face does not cover is not the
        // chart's.
        deg_vertex.retain(|d, _| wound.contains(d));
        let mut carried = BTreeSet::new();
        for (v, q) in held {
            vert_uv.entry(v).or_insert(q);
            carried.insert(v);
        }
        Ok(ChartFacts {
            old_max: f64::INFINITY,
            old_span: [0.0; 2],
            vert_uv,
            deg_vertex,
            wound,
            lattice,
            carried,
        })
    }
}

/// What a face holds besides its boundary loops.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FaceInside<'a> {
    /// Vertices that stand on a degenerate point of the surface (a cone's
    /// apex).
    pub apex: &'a [u32],
    /// Points the face already has as vertices inside it: carried by the
    /// chart like a patch's interior vertices, on its cut or inside it.
    pub points: &'a [u32],
    /// The two end vertices of each seam the face's B-Rep has: where a band
    /// or a cap is cut open, when the cut is clear.
    pub seams: &'a [(u32, u32)],
}

/// Chart a FACE with trim `cycles` on `surface`'s parameter domain from its
/// loops alone ([`ChartFacts::of_loops`]); the budget is `d_eps`.
pub(crate) fn face_chart(
    surface: &Surface,
    verts: &[Point3],
    cycles: &[Vec<u32>],
    reversed: bool,
    inside: FaceInside<'_>,
    d_eps: f64,
) -> Result<DomainChart, DomainRefusal> {
    if surface.validate().is_err() || !(d_eps.is_finite() && d_eps > 0.0) {
        return Err(DomainRefusal::Inverse);
    }
    let dom = surface.domain();
    let mut deg_v = Vec::new();
    for d in &dom.degenerate {
        match *d {
            Degeneracy::VIso(v) => deg_v.push(v),
            Degeneracy::UIso(_) => return Err(DomainRefusal::Cycles),
        }
    }
    let ctx = Ctx {
        surface,
        verts,
        period: [dom.u.period, dom.v.period],
        deg_v,
    };
    let facts = ChartFacts::of_loops(&ctx, cycles, reversed, inside.apex, inside.points)?;
    chart_from_facts(
        &ctx,
        cycles,
        &facts,
        &BTreeSet::new(),
        Some(d_eps),
        false,
        inside.seams,
    )
}

/// Give the loops that carry no direction the one their face needs.
///
/// A loop of one closed edge — a circle, an ellipse — is listed by that edge
/// alone, and the same edge bounds the face on its other side: `BRepFace`
/// does not say which way this face walks it. What the face is follows from
/// the loops that do carry a direction and from the domain:
///
/// - two loops round a periodic direction, on a domain that is open across
///   them, bound the band between them however they are drawn, and a band's
///   loops run against each other;
/// - with a loop round the domain present, a loop that goes round nothing is
///   a hole;
/// - with none, one loop is the outer boundary and the others are holes in
///   it: the directed one that turns the face's way, or else the largest.
///
/// `undirected[i]` marks `cycles[i]` as such a loop; it is reversed in place
/// where its direction disagrees. A domain periodic both ways is left alone
/// (two loops round a torus bound two bands, and nothing here says which).
pub(crate) fn orient_undirected_loops(
    surface: &Surface,
    verts: &[Point3],
    cycles: &mut [Vec<u32>],
    undirected: &[bool],
    reversed: bool,
) -> Result<(), DomainRefusal> {
    if !undirected.iter().any(|&u| u) {
        return Ok(());
    }
    if surface.validate().is_err() {
        return Err(DomainRefusal::Inverse);
    }
    let dom = surface.domain();
    if dom.u.period.is_some() && dom.v.period.is_some() {
        return Ok(());
    }
    let mut deg_v = Vec::new();
    for d in &dom.degenerate {
        match *d {
            Degeneracy::VIso(v) => deg_v.push(v),
            Degeneracy::UIso(_) => return Err(DomainRefusal::Cycles),
        }
    }
    let ctx = Ctx {
        surface,
        verts,
        period: [dom.u.period, dom.v.period],
        deg_v,
    };
    // Each loop's winding, and twice the area it encloses the face's way.
    let mut wind = Vec::with_capacity(cycles.len());
    let mut turn = Vec::with_capacity(cycles.len());
    for c in cycles.iter() {
        let Some(&first) = c.first() else {
            return Err(DomainRefusal::Polygon);
        };
        let w = walk(&ctx, c, ctx.inv(first, None)?)?;
        let n = w.pts.len();
        let mut a2 = 0.0;
        for i in 0..n {
            let (p, q) = (w.pts[i], if i + 1 < n { w.pts[i + 1] } else { w.close });
            a2 += p.x() * q.y() - q.x() * p.y();
        }
        wind.push(w.wind);
        turn.push(if reversed { -a2 } else { a2 });
    }
    let free = |i: usize| undirected.get(i).copied().unwrap_or(false);
    let round: Vec<usize> = (0..cycles.len()).filter(|&i| wind[i] != (0, 0)).collect();
    let mut flip: Vec<usize> = Vec::new();
    if let [a, b] = round[..] {
        if wind[a] == wind[b] {
            if free(b) {
                flip.push(b);
            } else if free(a) {
                flip.push(a);
            }
        }
    }
    let outer = if round.is_empty() {
        let directed = (0..cycles.len()).find(|&i| !free(i) && turn[i] > 0.0);
        directed.or_else(|| {
            (0..cycles.len())
                .filter(|&i| free(i))
                .max_by(|&i, &j| turn[i].abs().total_cmp(&turn[j].abs()))
        })
    } else {
        None
    };
    for i in 0..cycles.len() {
        if !free(i) || wind[i] != (0, 0) {
            continue;
        }
        let wants_outer = outer == Some(i);
        if (turn[i] > 0.0) != wants_outer {
            flip.push(i);
        }
    }
    for i in flip {
        cycles[i].reverse();
    }
    Ok(())
}

/// Chart the patch with boundary `cycles` and triangles `old` (mesh indices)
/// on `surface`'s parameter domain. `excluded` interiors are not carried.
/// `d_eps` caps the d(T) budget (`min(old max, d_ε)`). With
/// `one_point_passes` a chart point the cycles pass more than once is one
/// point of the polygon ([`weld_passes`]); without, each pass is a vertex of
/// its own and the CDT refuses the two at one position.
pub(crate) fn domain_chart(
    surface: &Surface,
    verts: &[Point3],
    cycles: &[Vec<u32>],
    old: &[[u32; 3]],
    excluded: &BTreeSet<u32>,
    d_eps: Option<f64>,
    one_point_passes: bool,
) -> Result<DomainChart, DomainRefusal> {
    if surface.validate().is_err() {
        return Err(DomainRefusal::Inverse);
    }
    let dom = surface.domain();
    let mut deg_v = Vec::new();
    for d in &dom.degenerate {
        match *d {
            Degeneracy::VIso(v) => deg_v.push(v),
            // No analytic instance degenerates along a u-iso-line.
            Degeneracy::UIso(_) => return Err(DomainRefusal::Cycles),
        }
    }
    let ctx = Ctx {
        surface,
        verts,
        period: [dom.u.period, dom.v.period],
        deg_v,
    };
    let facts = ChartFacts::of_triangles(&ctx, surface, old)?;
    chart_from_facts(&ctx, cycles, &facts, excluded, d_eps, one_point_passes, &[])
}

/// The chart polygon of the patch with boundary `cycles` and the given
/// [`ChartFacts`].
fn chart_from_facts(
    ctx: &Ctx<'_>,
    cycles: &[Vec<u32>],
    dev: &ChartFacts,
    excluded: &BTreeSet<u32>,
    d_eps: Option<f64>,
    one_point_passes: bool,
    seams: &[(u32, u32)],
) -> Result<DomainChart, DomainRefusal> {
    let (surface, verts) = (ctx.surface, ctx.verts);
    // A seam the face's B-Rep already has is where its domain is cut.
    let is_seam = |a: u32, b: u32| seams.iter().any(|&s| s == (a, b) || s == (b, a));
    let on_a_seam = |a: u32| seams.iter().any(|&s| s.0 == a || s.1 == a);
    let (old_max, old_span) = (dev.old_max, dev.old_span);
    let budget = match d_eps {
        Some(e) if e.is_finite() && e > 0.0 => old_max.min(e),
        _ => old_max,
    };

    // Degenerate points the patch covers, and the mesh vertex on each.
    let mut covered: BTreeSet<u64> = dev.deg_vertex.keys().copied().collect();
    covered.extend(dev.wound.iter().copied());
    let mut deg_mesh: BTreeMap<u64, Option<u32>> = BTreeMap::new();
    for &d in &covered {
        let on = dev.deg_vertex.get(&d);
        if on.is_some_and(|s| s.len() > 1) {
            return Err(DomainRefusal::DegenerateVertices);
        }
        deg_mesh.insert(d, on.and_then(|s| s.iter().next().copied()));
    }

    let cycle_set: BTreeSet<u32> = cycles.iter().flatten().copied().collect();
    let mut walks = Vec::with_capacity(cycles.len());
    for c in cycles {
        let Some(&first) = c.first() else {
            return Err(DomainRefusal::Polygon);
        };
        if dev.deg_vertex.values().any(|s| s.contains(&first)) {
            return Err(DomainRefusal::DegenerateOnCycle);
        }
        let start = *dev.vert_uv.get(&first).ok_or(DomainRefusal::Polygon)?;
        walks.push(walk(ctx, c, start)?);
    }
    let enc: Vec<usize> = (0..walks.len())
        .filter(|&i| walks[i].wind != (0, 0))
        .collect();
    let lat_u = !dev.lattice.is_empty() && dev.lattice.iter().all(|k| k.1 == 0);
    let lat_v = !dev.lattice.is_empty() && dev.lattice.iter().all(|k| k.0 == 0);
    // A loop round a degenerate point inside one triangle (a cap with no
    // vertex on the apex) develops without a mismatch, so a cap or zone may
    // show an empty lattice.
    let u_only = dev.lattice.is_empty() || lat_u;
    let band = |ax_wind: fn(&Walk) -> i64, other: fn(&Walk) -> i64| {
        let (a, b) = (&walks[enc[0]], &walks[enc[1]]);
        other(a) == 0 && other(b) == 0 && ax_wind(a).abs() == 1 && ax_wind(a) == -ax_wind(b)
    };
    // The patch's loops reach both periods. With no cycle winding, the patch
    // is the whole domain with holes in it, and its loops then reach every
    // period pair: two of them span a cell of area one.
    let lat_both = !dev.lattice.is_empty() && !lat_u && !lat_v;
    let lat_all = {
        let mut g = 0i64;
        for a in &dev.lattice {
            for b in &dev.lattice {
                let (mut x, mut y) = (g, (a.0 * b.1 - a.1 * b.0).abs());
                while y != 0 {
                    (x, y) = (y, x % y);
                }
                g = x;
            }
        }
        g == 1
    };
    if lat_both && !(covered.is_empty() && enc.is_empty() && lat_all) {
        return Err(DomainRefusal::Lattice);
    }
    let class = match (covered.len(), enc.len()) {
        (0, 0) if lat_both => DomainClass::Whole,
        (0, 0) if dev.lattice.is_empty() => DomainClass::Disc,
        (0, 2) if lat_u && band(|w| w.wind.0, |w| w.wind.1) => DomainClass::UBand,
        (0, 2) if lat_v && band(|w| w.wind.1, |w| w.wind.0) => DomainClass::VBand,
        (1, 1) if u_only && walks[enc[0]].wind.1 == 0 && walks[enc[0]].wind.0.abs() == 1 => {
            DomainClass::Cap
        }
        (2, 0) if u_only => DomainClass::Zone,
        _ => return Err(DomainRefusal::Cycles),
    };
    let wrap_axis: Option<(usize, f64)> = match class {
        // The whole domain is placed by its own cell (`cell`, below).
        DomainClass::Disc | DomainClass::Whole => None,
        DomainClass::VBand => Some((1, ctx.period[1].ok_or(DomainRefusal::Cycles)?)),
        _ => Some((0, ctx.period[0].ok_or(DomainRefusal::Cycles)?)),
    };

    // Interior vertices: every old vertex not on a cycle, not excluded, not
    // on a degenerate point, not on a cycle edge (a removed vertex, §4.4.1),
    // with its developed coordinate. On an affine surface an interior vertex
    // carries no shape (d(T) ≡ 0 for any triangulation of the polygon) and is
    // not carried.
    let on_cycle_edge = |v: u32| -> bool {
        cycles.iter().any(|cyc| {
            let n = cyc.len();
            (0..n).any(|i| {
                crate::stage4_construct::on_segment_interior(verts, cyc[i], cyc[(i + 1) % n], v)
            })
        })
    };
    let deg_mesh_verts: BTreeSet<u32> = dev.deg_vertex.values().flatten().copied().collect();
    let mut inner: Vec<(u32, Uv)> = Vec::new();
    let affine = surface.is_affine();
    for &v in &dev.carried {
        if affine
            || cycle_set.contains(&v)
            || excluded.contains(&v)
            || deg_mesh_verts.contains(&v)
            || on_cycle_edge(v)
        {
            continue;
        }
        inner.push((v, *dev.vert_uv.get(&v).ok_or(DomainRefusal::Polygon)?));
    }
    // Interior vertices lying exactly on a seam segment `s0 → s1` (on any
    // copy along the wrap axis) become seam vertices: the CDT would split the
    // seam at them on one copy only. Returned in order from `s0`, each on the
    // `s0 → s1` copy.
    let on_seam = |s0: Uv, s1: Uv| -> Vec<(u32, Uv)> {
        let (dx, dy) = (s1.x() - s0.x(), s1.y() - s0.y());
        let len2 = dx * dx + dy * dy;
        let mut hits: Vec<(f64, u32, Uv)> = Vec::new();
        for &(v, base) in &inner {
            let copies: Vec<Uv> = match wrap_axis {
                None => vec![base],
                Some((ax, p)) => [0.0, -1.0, 1.0, -2.0, 2.0]
                    .iter()
                    .map(|k| shifted(base, ax, k * p))
                    .collect(),
            };
            for q in copies {
                let (qx, qy) = (q.x() - s0.x(), q.y() - s0.y());
                let t = (qx * dx + qy * dy) / len2;
                if dx * qy - dy * qx == 0.0 && t > 0.0 && t < 1.0 {
                    hits.push((t, v, q));
                    break;
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0));
        hits.into_iter().map(|(_, v, q)| (v, q)).collect()
    };
    let mut seam_verts: BTreeSet<u32> = BTreeSet::new();
    // The whole domain is cut open along one circle of each family, through
    // no vertex of the patch and across no cycle edge: the middles of the
    // gaps between all the patch's coordinates on the axis, widest first. A
    // full circle meets an edge when the edge's extent on the axis holds the
    // circle's coordinate on some period.
    let seam_circle = |ax: usize| -> Result<f64, DomainRefusal> {
        let p = ctx.period[ax].ok_or(DomainRefusal::Cycles)?;
        let mut cs: Vec<f64> = walks
            .iter()
            .flat_map(|w| w.pts.iter().map(|&q| coord(q, ax).rem_euclid(p)))
            .chain(inner.iter().map(|&(_, q)| coord(q, ax).rem_euclid(p)))
            .collect();
        cs.sort_by(f64::total_cmp);
        cs.dedup();
        let mut gaps: Vec<(f64, f64)> = (0..cs.len())
            .map(|i| {
                let (a, c) = (
                    cs[i],
                    if i + 1 < cs.len() {
                        cs[i + 1]
                    } else {
                        cs[0] + p
                    },
                );
                (c - a, 0.5 * (a + c), a, c)
            })
            .filter(|&(_, m, a, c)| a < m && m < c)
            .map(|(w, m, _, _)| (w, m))
            .collect();
        gaps.sort_by(|x, y| y.0.total_cmp(&x.0));
        gaps.into_iter()
            .map(|g| g.1)
            .find(|&c| {
                walks.iter().all(|w| {
                    w.edges().all(|((_, qa), (_, qb))| {
                        let (lo, hi) = (
                            coord(qa, ax).min(coord(qb, ax)),
                            coord(qa, ax).max(coord(qb, ax)),
                        );
                        c + p * ((lo - c) / p).ceil() > hi
                    })
                })
            })
            .ok_or(DomainRefusal::NoSeam)
    };
    let cell_origin = match class {
        DomainClass::Whole => Some((seam_circle(0)?, seam_circle(1)?)),
        _ => None,
    };

    // Polygon in (u, v).
    let mut b = Builder {
        pts: Vec::new(),
        back: Vec::new(),
        deg: Vec::new(),
    };
    let mut new_verts: Vec<Point3> = Vec::new();
    // The vertex every copy of a degenerate edge maps to: the mesh vertex on
    // the point, else one new vertex there (minted once).
    let mut deg_new: BTreeMap<u64, ChartVert> = BTreeMap::new();
    let mut deg_vert = |d: u64, u: f64, nv: &mut Vec<Point3>| -> Result<ChartVert, DomainRefusal> {
        if let Some(&c) = deg_new.get(&d) {
            return Ok(c);
        }
        let c = match deg_mesh.get(&d).copied().flatten() {
            Some(v) => ChartVert::Mesh(v),
            None => {
                nv.push(ctx.eval(Point2::new(u, f64::from_bits(d)))?);
                ChartVert::New(nv.len() - 1)
            }
        };
        deg_new.insert(d, c);
        Ok(c)
    };
    // An iso-line seam holding coordinate `ax` at `u`, from `v0` to `v1`
    // (exclusive) of the other, through the interior vertices on it, each
    // piece subdivided to `sag`.
    let sag = 0.5 * budget;
    let iso_seam = |ax: usize,
                    u: f64,
                    v0: f64,
                    v1: f64,
                    fixed: &[(u32, Uv)],
                    nv: &mut Vec<Point3>|
     -> Result<Vec<(f64, ChartVert)>, DomainRefusal> {
        let mut stops: Vec<(f64, Option<u32>)> = vec![(v0, None)];
        stops.extend(fixed.iter().map(|&(v, q)| (coord(q, 1 - ax), Some(v))));
        stops.push((v1, None));
        let mut out = Vec::new();
        for w in stops.windows(2) {
            for v in iso_points(ctx, ax, u, w[0].0, w[1].0, sag)? {
                nv.push(ctx.eval(iso_at(ax, u, v))?);
                out.push((v, ChartVert::New(nv.len() - 1)));
            }
            if let Some(m) = w[1].1 {
                out.push((w[1].0, ChartVert::Mesh(m)));
            }
        }
        Ok(out)
    };
    let (outer, holes): (Vec<u32>, Vec<Vec<u32>>) = match class {
        DomainClass::Disc => {
            let mut loops: Vec<Vec<u32>> = walks
                .iter()
                .map(|w| {
                    w.verts
                        .iter()
                        .zip(&w.pts)
                        .map(|(&v, &p)| b.push(p, ChartVert::Mesh(v), false))
                        .collect()
                })
                .collect();
            let mut outer_at = 0;
            for k in 1..loops.len() {
                if b.area2(&loops[k]).abs() > b.area2(&loops[outer_at]).abs() {
                    outer_at = k;
                }
            }
            let outer = b.ccw(loops.swap_remove(outer_at))?;
            (outer, loops)
        }
        DomainClass::UBand | DomainClass::VBand => {
            let (ax, p) = wrap_axis.ok_or(DomainRefusal::Cycles)?;
            let (wa_i, wb_i) = (enc[0], enc[1]);
            let (wa, wb) = (&walks[wa_i], &walks[wb_i]);
            let wind_a = if ax == 0 { wa.wind.0 } else { wa.wind.1 };
            // Shortest clear seam: for each vertex of A, the three vertices of
            // B nearest along the wrap axis; of the clear ones the shortest,
            // and on a tie the first in that order. The candidates are tried
            // shortest first, so the first clear one is it.
            let mut cands: Vec<(f64, usize, usize, Uv)> = Vec::new();
            for (ia, &pa) in wa.pts.iter().enumerate() {
                // The three nearest, a tie going to the lower index of B.
                let mut near: Vec<(f64, usize, Uv)> = Vec::with_capacity(4);
                for (ib, &pb) in wb.pts.iter().enumerate() {
                    let k = ((coord(pa, ax) - coord(pb, ax)) / p).round();
                    let q = shifted(pb, ax, k * p);
                    let key = (coord(q, ax) - coord(pa, ax)).abs();
                    let at = near
                        .iter()
                        .position(|n| key.total_cmp(&n.0).is_lt())
                        .unwrap_or(near.len());
                    if at < 3 {
                        near.insert(at, (key, ib, q));
                        near.truncate(3);
                    }
                }
                for (_, ib, pb) in near {
                    let len = ((pb.x() - pa.x()).powi(2) + (pb.y() - pa.y()).powi(2)).sqrt();
                    cands.push((len, ia, ib, pb));
                }
            }
            cands.sort_by(|x, y| {
                let own = |c: &(f64, usize, usize, Uv)| !is_seam(wa.verts[c.1], wb.verts[c.2]);
                own(x).cmp(&own(y)).then(x.0.total_cmp(&y.0))
            });
            let best = cands.into_iter().find(|&(_, ia, ib, pb)| {
                seam_clear(
                    &walks,
                    ctx.period,
                    wa.pts[ia],
                    pb,
                    &[wa.verts[ia], wb.verts[ib]],
                )
            });
            let (_, ia, ib, pb) = best.ok_or(DomainRefusal::NoSeam)?;
            let pa = wa.pts[ia];
            let fixed = on_seam(pa, pb);
            seam_verts.extend(fixed.iter().map(|f| f.0));
            let mut outer = Vec::new();
            let na = wa.verts.len();
            for k in 0..=na {
                let (v, q) = wa.at(ia + k, ctx.period);
                outer.push(b.push(q, ChartVert::Mesh(v), false));
            }
            // The seam's copy one turn on, from a' to b''.
            let turn = wind_a as f64 * p;
            for &(v, q) in &fixed {
                outer.push(b.push(shifted(q, ax, turn), ChartVert::Mesh(v), false));
            }
            // B from b's copy one turn on, once round, ending at b.
            let start_b = shifted(pb, ax, turn);
            let (_, base_b) = wb.at(ib, ctx.period);
            let nb = wb.verts.len();
            for k in 0..=nb {
                let (v, q) = wb.at(ib + k, ctx.period);
                let q = Point2::new(
                    q.x() - base_b.x() + start_b.x(),
                    q.y() - base_b.y() + start_b.y(),
                );
                outer.push(b.push(q, ChartVert::Mesh(v), false));
            }
            // The seam back from b to a.
            for &(v, q) in fixed.iter().rev() {
                outer.push(b.push(q, ChartVert::Mesh(v), false));
            }
            let outer = b.ccw(outer)?;
            let rest: Vec<usize> = (0..walks.len())
                .filter(|&i| i != wa_i && i != wb_i)
                .collect();
            let holes = place_holes(&mut b, &walks, &rest, &outer, wrap_axis)?;
            (outer, holes)
        }
        DomainClass::Cap => {
            let p = wrap_axis.ok_or(DomainRefusal::Cycles)?.1;
            let d = *covered.iter().next().ok_or(DomainRefusal::Cycles)?;
            let v_d = f64::from_bits(d);
            let we = &walks[enc[0]];
            // The shortest clear seam, the first vertex on a tie: tried
            // shortest first, the first clear one is it.
            let mut order: Vec<(f64, usize)> = we
                .pts
                .iter()
                .enumerate()
                .map(|(i, &pa)| ((pa.y() - v_d).abs(), i))
                .collect();
            order.sort_by(|x, y| {
                let own = |c: &(f64, usize)| !on_a_seam(we.verts[c.1]);
                own(x).cmp(&own(y)).then(x.0.total_cmp(&y.0))
            });
            let best = order.into_iter().find(|&(_, i)| {
                let pa = we.pts[i];
                seam_clear(
                    &walks,
                    ctx.period,
                    pa,
                    Point2::new(pa.x(), v_d),
                    &[we.verts[i]],
                )
            });
            let (_, i) = best.ok_or(DomainRefusal::NoSeam)?;
            let pa = we.pts[i];
            let foot = Point2::new(pa.x(), v_d);
            let u_end = pa.x() + we.wind.0 as f64 * p;
            let fixed = on_seam(pa, foot);
            seam_verts.extend(fixed.iter().map(|f| f.0));
            let seam = iso_seam(0, pa.x(), pa.y(), v_d, &fixed, &mut new_verts)?;
            let dv = deg_vert(d, pa.x(), &mut new_verts)?;
            let mut outer = Vec::new();
            let n = we.verts.len();
            for k in 0..=n {
                let (v, q) = we.at(i + k, ctx.period);
                outer.push(b.push(q, ChartVert::Mesh(v), false));
            }
            for &(v, c) in &seam {
                outer.push(b.push(Point2::new(u_end, v), c, false));
            }
            let pieces = ((u_end - pa.x()).abs() / MAX_DEGENERATE_PIECE)
                .ceil()
                .max(1.0) as usize;
            for s in 0..=pieces {
                let u = u_end + (pa.x() - u_end) * s as f64 / pieces as f64;
                outer.push(b.push(Point2::new(u, v_d), dv, true));
            }
            for &(v, c) in seam.iter().rev() {
                outer.push(b.push(Point2::new(pa.x(), v), c, false));
            }
            let outer = b.ccw(outer)?;
            let rest: Vec<usize> = (0..walks.len()).filter(|&k| k != enc[0]).collect();
            let holes = place_holes(&mut b, &walks, &rest, &outer, wrap_axis)?;
            (outer, holes)
        }
        DomainClass::Zone => {
            let p = wrap_axis.ok_or(DomainRefusal::Cycles)?.1;
            let mut ds = covered.iter().map(|&d| f64::from_bits(d));
            let (d0, d1) = (
                ds.next().ok_or(DomainRefusal::Cycles)?,
                ds.next().ok_or(DomainRefusal::Cycles)?,
            );
            let (v_lo, v_hi) = (d0.min(d1), d0.max(d1));
            // A meridian through no vertex and clear of every cycle: the
            // middles of the gaps between all the patch's azimuths, widest
            // first.
            let mut us: Vec<f64> = walks
                .iter()
                .flat_map(|w| w.pts.iter().map(|q| q.x().rem_euclid(p)))
                .chain(inner.iter().map(|&(_, q)| q.x().rem_euclid(p)))
                .collect();
            us.sort_by(f64::total_cmp);
            us.dedup();
            let mut gaps: Vec<(f64, f64)> = (0..us.len())
                .map(|i| {
                    let (a, c) = (
                        us[i],
                        if i + 1 < us.len() {
                            us[i + 1]
                        } else {
                            us[0] + p
                        },
                    );
                    (c - a, 0.5 * (a + c))
                })
                .collect();
            gaps.sort_by(|x, y| y.0.total_cmp(&x.0));
            let u_s = gaps
                .iter()
                .map(|g| g.1)
                .find(|&u| {
                    seam_clear(
                        &walks,
                        ctx.period,
                        Point2::new(u, v_lo),
                        Point2::new(u, v_hi),
                        &[],
                    )
                })
                .ok_or(DomainRefusal::NoSeam)?;
            let seam = iso_seam(0, u_s, v_lo, v_hi, &[], &mut new_verts)?;
            let south = deg_vert(v_lo.to_bits(), u_s, &mut new_verts)?;
            let north = deg_vert(v_hi.to_bits(), u_s, &mut new_verts)?;
            let pieces = (p / MAX_DEGENERATE_PIECE).ceil().max(1.0) as usize;
            let mut outer = Vec::new();
            for s in 0..=pieces {
                let u = u_s + p * s as f64 / pieces as f64;
                outer.push(b.push(Point2::new(u, v_lo), south, true));
            }
            for &(v, c) in &seam {
                outer.push(b.push(Point2::new(u_s + p, v), c, false));
            }
            for s in 0..=pieces {
                let u = u_s + p - p * s as f64 / pieces as f64;
                outer.push(b.push(Point2::new(u, v_hi), north, true));
            }
            for &(v, c) in seam.iter().rev() {
                outer.push(b.push(Point2::new(u_s, v), c, false));
            }
            let outer = b.ccw(outer)?;
            let all: Vec<usize> = (0..walks.len()).collect();
            let holes = place_holes(&mut b, &walks, &all, &outer, wrap_axis)?;
            (outer, holes)
        }
        DomainClass::Whole => {
            let (u_s, v_s) = cell_origin.ok_or(DomainRefusal::Cycles)?;
            let (pu, pv) = (
                ctx.period[0].ok_or(DomainRefusal::Cycles)?,
                ctx.period[1].ok_or(DomainRefusal::Cycles)?,
            );
            // The domain rectangle: one new vertex at its corner, on all four
            // corners, and each seam circle's points on two opposite sides.
            new_verts.push(ctx.eval(Point2::new(u_s, v_s))?);
            let corner = ChartVert::New(new_verts.len() - 1);
            let along_u = iso_seam(1, v_s, u_s, u_s + pu, &[], &mut new_verts)?;
            let along_v = iso_seam(0, u_s, v_s, v_s + pv, &[], &mut new_verts)?;
            let mut outer = vec![b.push(Point2::new(u_s, v_s), corner, false)];
            for &(u, c) in &along_u {
                outer.push(b.push(Point2::new(u, v_s), c, false));
            }
            outer.push(b.push(Point2::new(u_s + pu, v_s), corner, false));
            for &(v, c) in &along_v {
                outer.push(b.push(Point2::new(u_s + pu, v), c, false));
            }
            outer.push(b.push(Point2::new(u_s + pu, v_s + pv), corner, false));
            for &(u, c) in along_u.iter().rev() {
                outer.push(b.push(Point2::new(u, v_s + pv), c, false));
            }
            outer.push(b.push(Point2::new(u_s, v_s + pv), corner, false));
            for &(v, c) in along_v.iter().rev() {
                outer.push(b.push(Point2::new(u_s, v), c, false));
            }
            let outer = b.ccw(outer)?;
            // No cycle crosses a seam circle, so each lies in the cell whole,
            // on the copy its first vertex is on.
            let mut holes = Vec::with_capacity(walks.len());
            for w in &walks {
                let at = cell(w.pts[0], (u_s, v_s), (pu, pv));
                let (du, dv) = (at.x() - w.pts[0].x(), at.y() - w.pts[0].y());
                if !point_in_polygon(at, &outer, &b.pts) {
                    return Err(DomainRefusal::Polygon);
                }
                holes.push(
                    w.verts
                        .iter()
                        .zip(&w.pts)
                        .map(|(&v, &p)| {
                            b.push(
                                Point2::new(p.x() + du, p.y() + dv),
                                ChartVert::Mesh(v),
                                false,
                            )
                        })
                        .collect(),
                );
            }
            (outer, holes)
        }
    };

    let (outer, holes, passes) = if one_point_passes {
        weld_passes(&b, outer, holes)?
    } else {
        (outer, holes, BTreeMap::new())
    };

    // The remaining interior vertices, carried on the copy inside the
    // polygon. One inside on no copy has been relocated past the curve: it is
    // removed, the extreme case of §4.4.1's "remove a mesh vertex if it is
    // too close to the intersection curve" (`:563-564`).
    let mut interior = Vec::new();
    let mut removed_outside = 0usize;
    for &(v, base) in &inner {
        if seam_verts.contains(&v) {
            continue;
        }
        let q = match wrap_axis {
            None if class == DomainClass::Whole => {
                let (o, p) = (
                    cell_origin.ok_or(DomainRefusal::Cycles)?,
                    (
                        ctx.period[0].ok_or(DomainRefusal::Cycles)?,
                        ctx.period[1].ok_or(DomainRefusal::Cycles)?,
                    ),
                );
                let q = cell(base, o, p);
                b.inside(q, &outer, &holes).then_some(q)
            }
            None => b.inside(base, &outer, &holes).then_some(base),
            Some((ax, p)) => [0.0, -1.0, 1.0, -2.0, 2.0]
                .iter()
                .map(|k| shifted(base, ax, k * p))
                .find(|&q| b.inside(q, &outer, &holes)),
        };
        match q {
            Some(q) => interior.push(b.push(q, ChartVert::Mesh(v), false)),
            None => removed_outside += 1,
        }
    }

    // The Delaunay metric: arc length per unit u and v at the polygon centre.
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for q in &b.pts {
        lo = [lo[0].min(q.x()), lo[1].min(q.y())];
        hi = [hi[0].max(q.x()), hi[1].max(q.y())];
    }
    let centre = Point2::new(0.5 * (lo[0] + hi[0]), 0.5 * (lo[1] + hi[1]));
    let norm = |a: [f64; 3]| (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let derivs = surface.derivs(centre).ok();
    let metric = match &derivs {
        Some(d) if norm(d.su) > 0.0 && norm(d.sv) > 0.0 => [norm(d.su), norm(d.sv)],
        _ => [1.0, 1.0],
    };
    // The axes the surface curves along at the centre: a nonzero second
    // derivative across the tangent plane.
    let mut old_arc_span = 0.0f64;
    if let Some(d) = &derivs {
        let n = [
            d.su[1] * d.sv[2] - d.su[2] * d.sv[1],
            d.su[2] * d.sv[0] - d.su[0] * d.sv[2],
            d.su[0] * d.sv[1] - d.su[1] * d.sv[0],
        ];
        let across = |a: [f64; 3]| a[0] * n[0] + a[1] * n[1] + a[2] * n[2];
        for (ax, second) in [(0, d.suu), (1, d.svv)] {
            let arc = old_span[ax] * metric[ax];
            if across(second) != 0.0 && arc > 0.0 {
                old_arc_span = if old_arc_span > 0.0 {
                    old_arc_span.min(arc)
                } else {
                    arc
                };
            }
        }
    }
    Ok(DomainChart {
        class,
        polygon: Patch {
            verts: b.pts,
            boundary: outer,
            holes,
        },
        back: b.back,
        degenerate: b.deg,
        interior,
        new_verts,
        old_max,
        budget,
        metric,
        removed_outside,
        period: ctx.period,
        old_arc_span,
        passes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stage4_construct::{
        directed_boundary, plan_keeps_boundary, rebuild_patch_domain, rebuild_patch_domain_gated,
        rebuild_patch_update, ConstructError,
    };
    use crate::stage4_splice::SplicePatch;
    use cad_primitives::Vector3;
    use cherchi_rs::Mesh;
    use std::f64::consts::{FRAC_PI_2, PI, TAU};

    fn z() -> Vector3 {
        Vector3::new(0.0, 0.0, 1.0)
    }
    fn o() -> Point3 {
        Point3::new(0.0, 0.0, 0.0)
    }
    fn cone() -> Surface {
        Surface::Cone {
            apex: o(),
            axis_dir: z(),
            half_angle: PI / 6.0,
        }
    }
    fn sphere() -> Surface {
        Surface::Sphere {
            center: o(),
            radius: 1.0,
        }
    }
    fn torus() -> Surface {
        Surface::Torus {
            center: o(),
            axis_dir: z(),
            major_radius: 3.0,
            minor_radius: 1.0,
        }
    }

    /// A (u, v) grid patch on `s`: `nu` × `nv` cells over the given ranges,
    /// the u (v) columns closing on themselves when `wrap_u` (`wrap_v`), a row
    /// on a degenerate iso-line collapsed to one vertex. Cells for which
    /// `keep(i, j)` is false are left out. Triangles are CCW in (u, v).
    #[allow(clippy::too_many_arguments)]
    fn grid(
        s: &Surface,
        (u0, u1, nu): (f64, f64, usize),
        (v0, v1, nv): (f64, f64, usize),
        wrap_u: bool,
        wrap_v: bool,
        keep: impl Fn(usize, usize) -> bool,
    ) -> Mesh {
        let deg: Vec<f64> = s
            .domain()
            .degenerate
            .iter()
            .filter_map(|d| match *d {
                Degeneracy::VIso(v) => Some(v),
                Degeneracy::UIso(_) => None,
            })
            .collect();
        let cols = if wrap_u { nu } else { nu + 1 };
        let rows = if wrap_v { nv } else { nv + 1 };
        let mut verts = Vec::new();
        let mut index = vec![vec![0u32; rows]; cols];
        let mut pole: BTreeMap<usize, u32> = BTreeMap::new();
        for (j, row) in (0..rows).map(|j| (j, v0 + (v1 - v0) * j as f64 / nv as f64)) {
            for (i, col) in index.iter_mut().enumerate() {
                let u = u0 + (u1 - u0) * i as f64 / nu as f64;
                if deg.contains(&row) {
                    let k = *pole.entry(j).or_insert_with(|| {
                        let q = s.eval(Point2::new(u, row)).unwrap();
                        verts.push(Point3::new(q[0], q[1], q[2]));
                        (verts.len() - 1) as u32
                    });
                    col[j] = k;
                } else {
                    let q = s.eval(Point2::new(u, row)).unwrap();
                    verts.push(Point3::new(q[0], q[1], q[2]));
                    col[j] = (verts.len() - 1) as u32;
                }
            }
        }
        let at = |i: usize, j: usize| index[i % cols][j % rows];
        let mut tris = Vec::new();
        for i in 0..nu {
            for j in 0..nv {
                if !keep(i, j) {
                    continue;
                }
                let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
                for t in [[a, b, c], [a, c, d]] {
                    if t[0] != t[1] && t[1] != t[2] && t[2] != t[0] {
                        tris.push(t);
                    }
                }
            }
        }
        // Drop unreferenced vertices? Not needed: the patch names its tris.
        Mesh { verts, tris }
    }

    /// The boundary loops of a triangle set, each in its walk order.
    fn loops(tris: &[[u32; 3]]) -> Vec<Vec<u32>> {
        let mut next: BTreeMap<u32, u32> = BTreeMap::new();
        for (u, v) in directed_boundary(tris) {
            assert!(next.insert(u, v).is_none(), "pinched boundary at {u}");
        }
        let mut out = Vec::new();
        while let Some((&s, _)) = next.iter().next() {
            let mut cyc = vec![s];
            let mut cur = next.remove(&s).unwrap();
            while cur != s {
                cyc.push(cur);
                cur = next.remove(&cur).unwrap();
            }
            out.push(cyc);
        }
        out
    }

    fn patch_of(s: Surface, mesh: &Mesh) -> SplicePatch {
        SplicePatch {
            cycles: loops(&mesh.tris),
            tris: (0..mesh.tris.len() as u32).collect(),
            surface: s,
        }
    }

    fn chart(s: Surface, mesh: &Mesh) -> Result<DomainChart, DomainRefusal> {
        let p = patch_of(s, mesh);
        domain_chart(
            &s,
            &mesh.verts,
            &p.cycles,
            &mesh.tris,
            &BTreeSet::new(),
            None,
            false,
        )
    }

    /// The rebuild keeps the patch's directed boundary, repeats no vertex,
    /// and every triangle faces the way the surface's old triangles did.
    fn rebuild_holds(s: Surface, mesh: &Mesh) -> crate::stage4_construct::PatchRebuild {
        let p = patch_of(s, mesh);
        // With the budget: rebuilt, or refused only by the d(T) budget.
        match rebuild_patch_domain(mesh, 0, &p, None, &BTreeSet::new()) {
            Ok(_) | Err(ConstructError::ChordDegradation { .. }) => {}
            Err(e) => panic!("domain rebuild refused: {e:?}"),
        }
        let plan = rebuild_patch_domain_gated(mesh, 0, &p, None, &BTreeSet::new(), false)
            .unwrap_or_else(|e| panic!("domain rebuild refused: {e:?}"));
        let old: Vec<[u32; 3]> = mesh.tris.clone();
        assert!(
            plan_keeps_boundary(&old, &plan.new_tris),
            "boundary changed: old {:?} new {:?} tris {:?}",
            directed_boundary(&old),
            directed_boundary(&plan.new_tris),
            plan.new_tris
        );
        let pos = |v: u32| -> [f64; 3] {
            if (v as usize) < mesh.verts.len() {
                mesh.verts[v as usize].as_array()
            } else {
                plan.new_verts[v as usize - mesh.verts.len()].as_array()
            }
        };
        for t in &plan.new_tris {
            let (a, b, c) = (pos(t[0]), pos(t[1]), pos(t[2]));
            let n = [
                (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
            ];
            let g = [
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            ];
            let uv = s.inverse(g, None).unwrap();
            let nn = s.normal(uv).unwrap();
            assert!(
                n[0] * nn[0] + n[1] * nn[1] + n[2] * nn[2] > 0.0,
                "triangle {t:?} faces inward"
            );
        }
        assert!(plan
            .new_tri_bounds
            .iter()
            .all(|d| d.is_finite() && *d >= 0.0));
        plan
    }

    fn cylinder() -> Surface {
        Surface::Cylinder {
            axis_point: o(),
            axis_dir: z(),
            radius: 2.0,
        }
    }

    /// Twice the area of a chart loop.
    fn ring2(c: &DomainChart, lp: &[u32]) -> f64 {
        let n = lp.len();
        (0..n)
            .map(|i| {
                let (p, q) = (
                    c.polygon.verts[lp[i] as usize],
                    c.polygon.verts[lp[(i + 1) % n] as usize],
                );
                p.x() * q.y() - q.x() * p.y()
            })
            .sum()
    }

    /// The face of `mesh` charted from its loops alone — as given, and as
    /// the reversed face with the same point set — is the chart its
    /// triangles give: class, polygon sizes, new vertices and areas.
    fn loops_chart_as_the_triangles_do(s: Surface, mesh: &Mesh) -> DomainChart {
        let p = patch_of(s, mesh);
        let from_tris = chart(s, mesh).expect("the triangles chart");
        let on: BTreeSet<u32> = p.cycles.iter().flatten().copied().collect();
        let apex: Vec<u32> = (0..mesh.verts.len() as u32)
            .filter(|v| !on.contains(v))
            .collect();
        let budget = if from_tris.budget > 0.0 {
            from_tris.budget
        } else {
            1.0
        };
        let backwards: Vec<Vec<u32>> = p
            .cycles
            .iter()
            .map(|c| c.iter().rev().copied().collect())
            .collect();
        let mut out = None;
        for (cycles, reversed) in [(&p.cycles, false), (&backwards, true)] {
            let c = face_chart(
                &s,
                &mesh.verts,
                cycles,
                reversed,
                FaceInside {
                    apex: &apex,
                    ..Default::default()
                },
                budget,
            )
            .unwrap_or_else(|e| panic!("reversed {reversed}: the loops chart: {e:?}"));
            assert_eq!(c.class, from_tris.class, "reversed {reversed}");
            // The outer loop's passes through the cycles' own vertices: the
            // triangles' chart also runs its seam through the interior
            // vertices lying on it, which a face does not have.
            let trim = |c: &DomainChart| {
                c.polygon
                    .boundary
                    .iter()
                    .filter(
                        |&&i| matches!(c.back[i as usize], ChartVert::Mesh(v) if on.contains(&v)),
                    )
                    .count()
            };
            assert_eq!(trim(&c), trim(&from_tris));
            assert_eq!(c.polygon.holes.len(), from_tris.polygon.holes.len());
            assert!(c.interior.is_empty(), "a face carries no interior vertex");
            let (a, b) = (
                ring2(&c, &c.polygon.boundary),
                ring2(&from_tris, &from_tris.polygon.boundary),
            );
            assert!(a > 0.0 && (a - b).abs() <= 1e-9 * b, "area {a} vs {b}");
            let holes = |c: &DomainChart| -> f64 {
                c.polygon.holes.iter().map(|h| ring2(c, h).abs()).sum()
            };
            assert!((holes(&c) - holes(&from_tris)).abs() <= 1e-9 * (1.0 + b));
            // Each hole is on the period copy its outer loop encloses.
            for h in &c.polygon.holes {
                for &i in h {
                    assert!(
                        point_in_polygon(
                            c.polygon.verts[i as usize],
                            &c.polygon.boundary,
                            &c.polygon.verts
                        ),
                        "reversed {reversed}: a hole vertex outside the outer loop"
                    );
                }
            }
            assert_eq!(c.budget, budget, "the budget is d_ε alone");
            out.get_or_insert(c);
        }
        out.unwrap()
    }

    #[test]
    fn a_face_charts_from_its_loops_as_from_its_triangles() {
        // A disc, and a disc with a hole in it.
        let disc = |keep: fn(usize, usize) -> bool| {
            grid(
                &cylinder(),
                (0.3, 1.9, 6),
                (-1.0, 2.0, 5),
                false,
                false,
                keep,
            )
        };
        let c = loops_chart_as_the_triangles_do(cylinder(), &disc(|_, _| true));
        assert_eq!(c.class, DomainClass::Disc);
        let c = loops_chart_as_the_triangles_do(cylinder(), &disc(|i, j| !(i == 2 && j == 2)));
        assert_eq!((c.class, c.polygon.holes.len()), (DomainClass::Disc, 1));
        // A disc across the azimuth's branch cut, on a cone.
        let m = grid(
            &cone(),
            (5.5, 7.0, 5),
            (0.5, 1.5, 3),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(
            loops_chart_as_the_triangles_do(cone(), &m).class,
            DomainClass::Disc
        );
        // A disc across the azimuth's branch cut with a hole wholly on one
        // side of it: read from its own first vertex, the hole is a period
        // away from the outer loop wherever that loop starts.
        for s in [cylinder(), cone()] {
            for hole_at in [1usize, 7] {
                let m = grid(&s, (5.0, 8.0, 10), (0.5, 1.7, 4), false, false, |i, j| {
                    !(i == hole_at && j == 2)
                });
                let c = loops_chart_as_the_triangles_do(s, &m);
                assert_eq!((c.class, c.polygon.holes.len()), (DomainClass::Disc, 1));
            }
        }
        // Bands: a tube, a frustum, a sphere's belt, each with a hole too.
        for s in [cylinder(), cone(), sphere()] {
            let v = if s == sphere() {
                (-0.6, 0.6, 4)
            } else {
                (0.5, 1.7, 4)
            };
            let m = grid(&s, (0.0, TAU, 16), v, true, false, |_, _| true);
            assert_eq!(
                loops_chart_as_the_triangles_do(s, &m).class,
                DomainClass::UBand
            );
            let m = grid(&s, (0.0, TAU, 16), v, true, false, |i, j| {
                !(i == 5 && j == 1)
            });
            let c = loops_chart_as_the_triangles_do(s, &m);
            assert_eq!((c.class, c.polygon.holes.len()), (DomainClass::UBand, 1));
        }
        // Caps: a cone through its apex vertex, and each pole of a sphere —
        // which pole is read from the way the one loop winds.
        let m = grid(
            &cone(),
            (0.0, TAU, 16),
            (0.0, 1.0, 3),
            true,
            false,
            |_, _| true,
        );
        let c = loops_chart_as_the_triangles_do(cone(), &m);
        assert_eq!(c.class, DomainClass::Cap);
        assert!(c.new_verts.is_empty(), "the apex vertex is the chart's");
        for v in [(PI / 6.0, FRAC_PI_2, 4), (-FRAC_PI_2, -PI / 6.0, 4)] {
            let m = grid(&sphere(), (0.0, TAU, 16), v, true, false, |_, _| true);
            let c = loops_chart_as_the_triangles_do(sphere(), &m);
            assert_eq!(c.class, DomainClass::Cap);
            let pole = if v.0 > 0.0 { FRAC_PI_2 } else { -FRAC_PI_2 };
            assert!(
                (0..c.polygon.verts.len())
                    .any(|i| c.degenerate[i] && c.polygon.verts[i].y() == pole),
                "the cap's degenerate edge is on its own pole"
            );
        }
        // The whole domain with a hole in it: a sphere, a torus.
        let m = grid(
            &sphere(),
            (0.0, TAU, 16),
            (-FRAC_PI_2, FRAC_PI_2, 8),
            true,
            false,
            |i, j| !((7..9).contains(&i) && (3..5).contains(&j)),
        );
        assert_eq!(
            loops_chart_as_the_triangles_do(sphere(), &m).class,
            DomainClass::Zone
        );
        let m = grid(
            &torus(),
            (0.0, TAU, 12),
            (-PI, PI, 8),
            true,
            true,
            |i, j| !(i == 3 && j == 2),
        );
        assert_eq!(
            loops_chart_as_the_triangles_do(torus(), &m).class,
            DomainClass::Whole
        );
        // A disc on a torus.
        let m = grid(
            &torus(),
            (0.0, 1.0, 4),
            (2.5, 3.8, 4),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(
            loops_chart_as_the_triangles_do(torus(), &m).class,
            DomainClass::Disc
        );
    }

    #[test]
    fn a_loop_without_a_direction_takes_the_one_its_face_needs() {
        // A tube: two rims round the axis. Drawn the same way they bound no
        // band as directed loops, and the band between them as closed edges.
        let m = grid(
            &cylinder(),
            (0.0, TAU, 16),
            (0.0, 1.0, 2),
            true,
            false,
            |_, _| true,
        );
        let band = patch_of(cylinder(), &m).cycles;
        assert_eq!(band.len(), 2);
        let class = |cycles: &[Vec<u32>]| {
            face_chart(
                &cylinder(),
                &m.verts,
                cycles,
                false,
                FaceInside::default(),
                1.0,
            )
            .map(|c| c.class)
        };
        assert_eq!(class(&band), Ok(DomainClass::UBand));
        let mut alike = band.clone();
        alike[1].reverse();
        assert_eq!(class(&alike), Err(DomainRefusal::Cycles));
        for undirected in [[false, true], [true, false], [true, true]] {
            let mut cycles = alike.clone();
            orient_undirected_loops(&cylinder(), &m.verts, &mut cycles, &undirected, false)
                .expect("orients");
            assert_eq!(class(&cycles), Ok(DomainClass::UBand), "{undirected:?}");
        }
        // Directed loops are never touched: a malformed band stays refused.
        let mut cycles = alike.clone();
        orient_undirected_loops(&cylinder(), &m.verts, &mut cycles, &[false, false], false)
            .expect("no-op");
        assert_eq!(cycles, alike);
        // Loops that already agree are left as they are.
        let mut cycles = band.clone();
        orient_undirected_loops(&cylinder(), &m.verts, &mut cycles, &[true, true], false)
            .expect("no-op");
        assert_eq!(cycles, band);

        // A disc with a hole: the hole's loop is a closed edge drawn the
        // outer loop's way, and is turned to run against it.
        let m = grid(
            &cylinder(),
            (0.3, 1.9, 6),
            (-1.0, 2.0, 5),
            false,
            false,
            |i, j| !(i == 2 && j == 2),
        );
        let disc = patch_of(cylinder(), &m).cycles;
        assert_eq!(disc.len(), 2);
        let class = |cycles: &[Vec<u32>]| {
            face_chart(
                &cylinder(),
                &m.verts,
                cycles,
                false,
                FaceInside::default(),
                1.0,
            )
            .map(|c| c.class)
        };
        assert_eq!(class(&disc), Ok(DomainClass::Disc));
        let hole = if disc[0].len() < disc[1].len() { 0 } else { 1 };
        let mut alike = disc.clone();
        alike[hole].reverse();
        assert_eq!(class(&alike), Err(DomainRefusal::Cycles));
        let mut mask = [false, false];
        mask[hole] = true;
        let mut cycles = alike.clone();
        orient_undirected_loops(&cylinder(), &m.verts, &mut cycles, &mask, false).expect("orients");
        assert_eq!(class(&cycles), Ok(DomainClass::Disc));
        // Both loops without a direction: the larger is the boundary.
        for start in [&disc, &alike] {
            let mut cycles = start.clone();
            cycles[1 - hole].reverse();
            orient_undirected_loops(&cylinder(), &m.verts, &mut cycles, &[true, true], false)
                .expect("orients");
            assert_eq!(class(&cycles), Ok(DomainClass::Disc));
        }
    }

    #[test]
    fn loops_that_bound_no_face_are_refused() {
        let chart_loops = |s: Surface, m: &Mesh, reversed: bool| {
            face_chart(
                &s,
                &m.verts,
                &patch_of(s, m).cycles,
                reversed,
                FaceInside::default(),
                1.0,
            )
            .map(|c| c.class)
        };
        // One loop turning away from the face on an open domain: the face
        // would be the rest of an unbounded cylinder.
        let m = grid(
            &cylinder(),
            (0.3, 1.9, 6),
            (-1.0, 2.0, 5),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(
            chart_loops(cylinder(), &m, true),
            Err(DomainRefusal::Cycles)
        );
        // Read the other way, the same loop on a sphere is a hole in the
        // whole sphere, and on a torus a hole in the whole torus.
        let m = grid(
            &sphere(),
            (0.3, 1.9, 6),
            (-0.5, 0.7, 5),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(chart_loops(sphere(), &m, false), Ok(DomainClass::Disc));
        assert_eq!(chart_loops(sphere(), &m, true), Ok(DomainClass::Zone));
        let m = grid(
            &torus(),
            (0.3, 1.9, 6),
            (-0.5, 0.7, 5),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(chart_loops(torus(), &m, true), Ok(DomainClass::Whole));
        // A torus band's two loops bound two bands: not read from loops yet.
        let m = grid(
            &torus(),
            (0.0, TAU, 24),
            (-0.5, 0.5, 3),
            true,
            false,
            |_, _| true,
        );
        assert_eq!(chart_loops(torus(), &m, false), Err(DomainRefusal::Cycles));
        // One winding loop on a cylinder closes nothing.
        let m = grid(
            &cylinder(),
            (0.0, TAU, 16),
            (0.0, 1.0, 2),
            true,
            false,
            |_, _| true,
        );
        let one = vec![patch_of(cylinder(), &m).cycles[0].clone()];
        assert_eq!(
            face_chart(
                &cylinder(),
                &m.verts,
                &one,
                false,
                FaceInside::default(),
                1.0
            )
            .map(|c| c.class),
            Err(DomainRefusal::Cycles)
        );
        // A tolerance that is no tolerance.
        assert!(face_chart(
            &cylinder(),
            &m.verts,
            &one,
            false,
            FaceInside::default(),
            0.0
        )
        .is_err());
    }

    #[test]
    fn a_cone_cap_through_its_apex_vertex_charts_as_a_cap() {
        let m = grid(
            &cone(),
            (0.0, TAU, 16),
            (0.0, 1.0, 3),
            true,
            false,
            |_, _| true,
        );
        let c = chart(cone(), &m).expect("cap charts");
        assert_eq!(c.class, DomainClass::Cap);
        assert!(c.new_verts.is_empty(), "the apex vertex is reused");
        assert!(c.degenerate.iter().any(|&d| d));
        let plan = rebuild_holds(cone(), &m);
        // The apex vertex (the collapsed row) is still the fan's centre.
        let apex = m
            .verts
            .iter()
            .position(|p| p.as_array() == [0.0, 0.0, 0.0])
            .unwrap() as u32;
        assert!(plan.new_tris.iter().any(|t| t.contains(&apex)));
    }

    #[test]
    fn a_sphere_cap_round_a_pole_charts_as_a_cap() {
        let m = grid(
            &sphere(),
            (0.0, TAU, 16),
            (PI / 6.0, FRAC_PI_2, 4),
            true,
            false,
            |_, _| true,
        );
        let c = chart(sphere(), &m).expect("cap charts");
        assert_eq!(c.class, DomainClass::Cap);
        rebuild_holds(sphere(), &m);
        // The south cap too (the pole is the first row).
        let m = grid(
            &sphere(),
            (0.0, TAU, 16),
            (-FRAC_PI_2, -PI / 6.0, 4),
            true,
            false,
            |_, _| true,
        );
        assert_eq!(chart(sphere(), &m).unwrap().class, DomainClass::Cap);
        rebuild_holds(sphere(), &m);
    }

    #[test]
    fn a_sphere_band_charts_as_a_u_band() {
        let m = grid(
            &sphere(),
            (0.0, TAU, 16),
            (-PI / 6.0, PI / 6.0, 4),
            true,
            false,
            |_, _| true,
        );
        assert_eq!(chart(sphere(), &m).unwrap().class, DomainClass::UBand);
        rebuild_holds(sphere(), &m);
    }

    #[test]
    fn a_sphere_with_a_hole_charts_as_a_zone() {
        // Pole to pole, a 2×2-cell hole on the equator.
        let m = grid(
            &sphere(),
            (0.0, TAU, 16),
            (-FRAC_PI_2, FRAC_PI_2, 8),
            true,
            false,
            |i, j| !((7..9).contains(&i) && (3..5).contains(&j)),
        );
        let c = chart(sphere(), &m).expect("zone charts");
        assert_eq!(c.class, DomainClass::Zone);
        let plan = rebuild_holds(sphere(), &m);
        // Both pole vertices exist in the grid and are reused; only seam
        // points are new.
        assert_eq!(plan.new_verts.len(), c.new_verts.len());
    }

    #[test]
    fn torus_patches_chart_as_disc_and_both_bands() {
        // A disc straddling the tube angle's ±π branch.
        let m = grid(
            &torus(),
            (0.0, 1.0, 4),
            (2.5, 3.8, 4),
            false,
            false,
            |_, _| true,
        );
        assert_eq!(chart(torus(), &m).unwrap().class, DomainClass::Disc);
        rebuild_holds(torus(), &m);
        // A band round the axis.
        let m = grid(
            &torus(),
            (0.0, TAU, 24),
            (-0.5, 0.5, 3),
            true,
            false,
            |_, _| true,
        );
        assert_eq!(chart(torus(), &m).unwrap().class, DomainClass::UBand);
        rebuild_holds(torus(), &m);
        // A band round the tube.
        let m = grid(
            &torus(),
            (0.2, 1.0, 4),
            (-PI, PI, 16),
            false,
            true,
            |_, _| true,
        );
        assert_eq!(chart(torus(), &m).unwrap().class, DomainClass::VBand);
        rebuild_holds(torus(), &m);
    }

    #[test]
    fn an_interior_vertex_past_the_boundary_is_removed() {
        // A torus disc whose interior vertex at cell corner (1, 1) was
        // relocated past the patch's u = 0 edge.
        let mut m = grid(
            &torus(),
            (0.0, 1.0, 4),
            (2.5, 3.8, 4),
            false,
            false,
            |_, _| true,
        );
        let v = 5 + 1; // row 1, column 1 (5 columns per row)
        let q = torus().eval(Point2::new(-0.05, 2.5 + 1.3 / 4.0)).unwrap();
        m.verts[v] = Point3::new(q[0], q[1], q[2]);
        let c = chart(torus(), &m).expect("charts");
        assert_eq!(c.removed_outside, 1);
        let plan = rebuild_holds(torus(), &m);
        assert!(plan.dropped.contains(&(v as u32)));
    }

    /// A 4 × 4 torus disc whose interior vertex at cell corner (2, 2) was
    /// merged, by index alone, into the vertex at (3, 1) — a vertex across
    /// its link, not a neighbour. Its six triangles lap over the cells round
    /// (3, 1): no vertex moved, and the net boundary is the disc's own.
    fn folded_disc() -> Mesh {
        let mut m = grid(
            &torus(),
            (0.0, 1.0, 4),
            (2.5, 3.8, 4),
            false,
            false,
            |_, _| true,
        );
        let (from, onto) = (5 * 2 + 2, 5 + 3); // 5 columns per row
        for t in &mut m.tris {
            for v in t.iter_mut() {
                if *v == from {
                    *v = onto;
                }
            }
        }
        m
    }

    /// The most triangles any one edge of the set is shared by.
    fn most_on_an_edge(tris: &[[u32; 3]]) -> usize {
        let mut n: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for t in tris {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *n.entry((a.min(b), a.max(b))).or_default() += 1;
            }
        }
        n.values().copied().max().unwrap_or(0)
    }

    #[test]
    fn a_fold_is_charted_and_replaced_from_the_net_boundary() {
        let m = folded_disc();
        assert_eq!(most_on_an_edge(&m.tris), 4, "the fixture laps");
        assert_eq!(chart(torus(), &m).unwrap().class, DomainClass::Disc);
        // Boundary kept, no directed edge twice, every triangle facing out.
        let plan = rebuild_holds(torus(), &m);
        assert_eq!(most_on_an_edge(&plan.new_tris), 2);
        assert!(plan.new_verts.is_empty());
    }

    #[test]
    fn two_sheets_on_one_edge_are_refused() {
        let mut m = grid(
            &torus(),
            (0.0, 1.0, 4),
            (2.5, 3.8, 4),
            false,
            false,
            |_, _| true,
        );
        let cycles = loops(&m.tris);
        // Two more triangles run along the diagonal (1, 1) → (2, 2) the way
        // one triangle of its cell already does: three one way, one the other.
        let (a, c) = (5 + 1, 5 * 2 + 2);
        m.tris.push([a, c, 5 * 3]);
        m.tris.push([a, c, 5 * 4 + 4]);
        assert!(matches!(
            domain_chart(
                &torus(),
                &m.verts,
                &cycles,
                &m.tris,
                &BTreeSet::new(),
                None,
                false
            ),
            Err(DomainRefusal::NotManifold)
        ));
    }

    #[test]
    fn a_torus_with_a_hole_charts_as_its_whole_domain() {
        let m = grid(
            &torus(),
            (0.0, TAU, 12),
            (-PI, PI, 8),
            true,
            true,
            |i, j| !(i == 3 && j == 2),
        );
        let c = chart(torus(), &m).expect("the whole domain charts");
        assert_eq!(c.class, DomainClass::Whole);
        // The rectangle is one period by one period, and the hole lies in it.
        let (lo, hi) = c.polygon.boundary.iter().fold(
            ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]),
            |(lo, hi), &i| {
                let q = c.polygon.verts[i as usize];
                (
                    [lo[0].min(q.x()), lo[1].min(q.y())],
                    [hi[0].max(q.x()), hi[1].max(q.y())],
                )
            },
        );
        assert!((hi[0] - lo[0] - TAU).abs() < 1e-12 && (hi[1] - lo[1] - TAU).abs() < 1e-12);
        assert_eq!(c.polygon.holes.len(), 1);
        for &i in &c.polygon.holes[0] {
            let q = c.polygon.verts[i as usize];
            assert!(lo[0] < q.x() && q.x() < hi[0] && lo[1] < q.y() && q.y() < hi[1]);
        }
        // One new vertex is on all four corners; every other seam vertex is
        // on two opposite sides.
        let mut copies: BTreeMap<usize, usize> = BTreeMap::new();
        for &i in &c.polygon.boundary {
            match c.back[i as usize] {
                ChartVert::New(k) => *copies.entry(k).or_default() += 1,
                ChartVert::Mesh(v) => panic!("mesh vertex {v} on a seam through no vertex"),
            }
        }
        assert_eq!(copies.values().filter(|&&n| n == 4).count(), 1);
        assert!(copies.values().all(|&n| n == 2 || n == 4));
        assert_eq!(copies.len(), c.new_verts.len());
        // Every vertex of the patch off the hole is carried inside.
        let on_hole: BTreeSet<u32> = loops(&m.tris).into_iter().flatten().collect();
        let all: BTreeSet<u32> = m.tris.iter().flatten().copied().collect();
        assert_eq!(c.interior.len(), all.len() - on_hole.len());
        assert_eq!(c.removed_outside, 0);
        let plan = rebuild_holds(torus(), &m);
        assert_eq!(plan.new_verts.len(), c.new_verts.len());
    }

    #[test]
    fn a_torus_with_two_holes_charts_whole_where_a_seam_circle_is_clear() {
        // Two holes on different columns and rows: a circle of each family
        // still misses both.
        let m = grid(
            &torus(),
            (0.0, TAU, 12),
            (-PI, PI, 8),
            true,
            true,
            |i, j| !((i == 3 && j == 2) || (i == 8 && j == 5)),
        );
        let c = chart(torus(), &m).expect("the whole domain charts");
        assert_eq!(c.class, DomainClass::Whole);
        assert_eq!(c.polygon.holes.len(), 2);
        rebuild_holds(torus(), &m);
        // A hole in every column leaves no clear circle round the tube.
        let m = grid(
            &torus(),
            (0.0, TAU, 12),
            (-PI, PI, 8),
            true,
            true,
            |i, j| j != [0, 3, 6, 1, 4, 7, 2, 5, 0, 3, 6, 3][i],
        );
        match chart(torus(), &m) {
            Err(DomainRefusal::NoSeam) => {}
            other => panic!("expected NoSeam, got {:?}", other.map(|c| c.class)),
        }
    }

    #[test]
    fn a_cone_cap_without_an_apex_vertex_mints_one() {
        // The apex row left out: the innermost cells' rim at v = 0.25 closes
        // over the axis with one triangle fan replaced by a single triangle.
        let mut m = grid(
            &cone(),
            (0.0, TAU, 3),
            (0.25, 1.0, 1),
            true,
            false,
            |_, _| true,
        );
        // Close the inner 3-ring with one triangle winding round the apex.
        let inner: Vec<u32> = (0..3).map(|i| i as u32).collect();
        m.tris.push([inner[0], inner[2], inner[1]]);
        // Orientation of the closing triangle must match its neighbours:
        // flip if the boundary is no longer a single loop.
        if loops(&m.tris).len() != 1 {
            let last = m.tris.len() - 1;
            m.tris[last].swap(1, 2);
        }
        let c = chart(cone(), &m).expect("cap charts");
        assert_eq!(c.class, DomainClass::Cap);
        assert_eq!(c.new_verts.len(), 1, "the apex is minted");
        let plan = rebuild_holds(cone(), &m);
        assert_eq!(plan.new_verts[0].as_array(), [0.0, 0.0, 0.0]);
    }

    #[test]
    fn the_update_routes_a_cone_cap_to_the_domain_chart() {
        let m = grid(
            &cone(),
            (0.0, TAU, 16),
            (0.0, 1.0, 3),
            true,
            false,
            |_, _| true,
        );
        let p = patch_of(cone(), &m);
        // The SurfaceChart rebuild refuses the cap ...
        assert!(matches!(
            crate::stage4_construct::rebuild_patch_planar_bounded_ex(
                &m,
                0,
                &p,
                None,
                &BTreeSet::new()
            ),
            Err(ConstructError::ThetaUnwrap { .. } | ConstructError::ApexInPatch { .. })
        ));
        // ... and the update takes it on the domain chart.
        let plan = rebuild_patch_update(&m, 0, &p, None, &BTreeSet::new()).expect("rebuilt");
        assert!(plan_keeps_boundary(&m.tris, &plan.new_tris));
    }

    fn plane() -> Surface {
        Surface::Plane {
            normal: z(),
            d: 0.0,
        }
    }

    fn flat(pts: &[(f64, f64)], tris: &[[u32; 3]]) -> Mesh {
        Mesh {
            verts: pts.iter().map(|&(x, y)| Point3::new(x, y, 0.0)).collect(),
            tris: tris.to_vec(),
        }
    }

    /// The plane patch `mesh` with the given boundary cycles, rebuilt: its
    /// directed boundary is kept edge for edge, so every corner at a point
    /// the cycles pass twice is on the vertex of its own pass.
    fn rebuild_passes(mesh: &Mesh, cycles: Vec<Vec<u32>>) -> crate::stage4_construct::PatchRebuild {
        let p = SplicePatch {
            cycles,
            tris: (0..mesh.tris.len() as u32).collect(),
            surface: plane(),
        };
        // Not wired: the update's own entry still refuses the patch.
        assert!(matches!(
            rebuild_patch_domain(mesh, 0, &p, None, &BTreeSet::new()),
            Err(ConstructError::Cdt {
                error: cherchi_rs::CdtError::DuplicateVertex,
                ..
            })
        ));
        let plan = crate::stage4_construct::rebuild_patch_domain_one_point(mesh, 0, &p)
            .unwrap_or_else(|e| panic!("domain rebuild refused: {e:?}"));
        assert!(
            plan_keeps_boundary(&mesh.tris, &plan.new_tris),
            "boundary changed: old {:?} new {:?}",
            directed_boundary(&mesh.tris),
            directed_boundary(&plan.new_tris)
        );
        let area: f64 = plan
            .new_tris
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|v| mesh.verts[v as usize].as_array());
                let n = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
                assert!(n > 0.0, "triangle {t:?} faces down or has no area");
                0.5 * n
            })
            .sum();
        let old_area: f64 = mesh
            .tris
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|v| mesh.verts[v as usize].as_array());
                0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]))
            })
            .sum();
        assert!(
            (area - old_area).abs() < 1e-12,
            "area {area} for {old_area}"
        );
        assert!(plan.new_verts.is_empty());
        plan
    }

    /// A square with a triangular hole that has a corner on the square's
    /// corner. `copy` gives the wedge on the far side of the hole its own
    /// vertex at that corner.
    fn square_with_a_corner_hole(copy: bool) -> (Mesh, Vec<Vec<u32>>) {
        let c = if copy { 6 } else { 0 };
        let mut pts = vec![
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 4.0),
            (0.0, 4.0),
            (2.0, 1.0),
            (1.0, 2.0),
        ];
        if copy {
            pts.push((0.0, 0.0));
        }
        let m = flat(
            &pts,
            &[[0, 1, 4], [1, 2, 4], [4, 2, 5], [5, 2, 3], [c, 5, 3]],
        );
        (m, vec![vec![0, 1, 2, 3, c, 5, 4]])
    }

    #[test]
    fn a_boundary_through_one_vertex_twice_is_one_point_of_the_polygon() {
        // P0040: the cycle passes vertex 0 twice, the hole touching the outer
        // loop there.
        let (m, cycles) = square_with_a_corner_hole(false);
        let c = domain_chart(
            &plane(),
            &m.verts,
            &cycles,
            &m.tris,
            &BTreeSet::new(),
            None,
            true,
        )
        .expect("charts");
        assert_eq!(c.polygon.boundary.len(), 4);
        assert_eq!(c.polygon.holes.len(), 1);
        assert_eq!(c.polygon.holes[0].len(), 3);
        assert_eq!(c.passes.len(), 1);
        assert!(c.polygon.holes[0].contains(&c.polygon.boundary[0]));
        rebuild_passes(&m, cycles);
    }

    #[test]
    fn a_tangent_hole_keeps_one_vertex_per_sheet_at_the_tangent_point() {
        // C0056: the same polygon, the two wedges at the shared point on two
        // mesh vertices (one per sheet of the pinch).
        let (m, cycles) = square_with_a_corner_hole(true);
        let plan = rebuild_passes(&m, cycles);
        let with = |v: u32| -> Vec<[u32; 3]> {
            plan.new_tris
                .iter()
                .copied()
                .filter(|t| t.contains(&v))
                .collect()
        };
        // Vertex 0 holds the wedge below the hole, vertex 6 the one above.
        assert!(with(0).iter().all(|t| t.contains(&1) || t.contains(&4)));
        assert!(with(6).iter().all(|t| t.contains(&3) || t.contains(&5)));
        assert!(!with(0).is_empty() && !with(6).is_empty());
    }

    #[test]
    fn a_line_pinch_through_a_patch_is_a_constrained_edge_with_a_copy_per_side() {
        // F0055: the boundary runs from the top edge down a line to its tip
        // and back, on its own copies of the line's vertices on each side.
        let m = flat(
            &[
                (0.0, 0.0),
                (4.0, 0.0),
                (4.0, 4.0),
                (0.0, 4.0),
                (2.0, 4.0), // 4, 5: the line's end on the top edge
                (2.0, 4.0),
                (2.0, 3.0), // 6, 7: a point of the line
                (2.0, 3.0),
                (2.0, 2.0), // 8: the tip, one vertex
            ],
            &[
                [0, 1, 8],
                [1, 2, 6],
                [2, 4, 6],
                [1, 6, 8],
                [0, 8, 7],
                [0, 7, 3],
                [7, 5, 3],
            ],
        );
        let cycles = vec![vec![0, 1, 2, 4, 6, 8, 7, 5, 3]];
        let c = domain_chart(
            &plane(),
            &m.verts,
            &cycles,
            &m.tris,
            &BTreeSet::new(),
            None,
            true,
        )
        .expect("charts");
        // The loop runs along the line both ways, on one vertex a point.
        assert_eq!(c.polygon.boundary.len(), 9);
        assert_eq!(c.polygon.boundary.iter().collect::<BTreeSet<_>>().len(), 7);
        assert!(c.polygon.holes.is_empty());
        assert_eq!(c.passes.len(), 2);
        let plan = rebuild_passes(&m, cycles);
        // Each side of the line is on its own copies.
        for t in &plan.new_tris {
            let right = t.contains(&4) || t.contains(&6);
            let left = t.contains(&5) || t.contains(&7);
            assert!(!(right && left), "triangle {t:?} spans the line");
        }
    }

    #[test]
    fn two_parts_meeting_at_a_point_stay_one_loop() {
        // A figure of eight, both parts turning the same way: neither is a
        // hole of the other, and the loop passes the point twice.
        let mut b = Builder {
            pts: Vec::new(),
            back: Vec::new(),
            deg: Vec::new(),
        };
        let pts = [
            (0.0, 0.0),
            (2.0, -1.0),
            (2.0, 1.0),
            (0.0, 0.0),
            (-2.0, 1.0),
            (-2.0, -1.0),
        ];
        let lp: Vec<u32> = pts
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| b.push(Point2::new(x, y), ChartVert::Mesh(i as u32), false))
            .collect();
        let (outer, holes, passes) = weld_passes(&b, lp, Vec::new()).unwrap();
        assert_eq!(outer, vec![0, 1, 2, 0, 4, 5]);
        assert!(holes.is_empty());
        assert_eq!(
            passes[&0],
            vec![
                Pass {
                    first: 1,
                    last: 5,
                    vert: ChartVert::Mesh(0)
                },
                Pass {
                    first: 4,
                    last: 2,
                    vert: ChartVert::Mesh(3)
                },
            ]
        );
        // A loop edge between two vertices at one point.
        let mut b = Builder {
            pts: Vec::new(),
            back: Vec::new(),
            deg: Vec::new(),
        };
        let lp: Vec<u32> = [(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| b.push(Point2::new(x, y), ChartVert::Mesh(i as u32), false))
            .collect();
        assert_eq!(
            weld_passes(&b, lp, Vec::new()).unwrap_err(),
            DomainRefusal::ZeroEdge
        );
    }

    #[test]
    fn a_degenerate_corner_takes_a_neighbouring_azimuth_for_dt() {
        let uv = [
            Point2::new(5.0, 0.0),
            Point2::new(1.0, 1.0),
            Point2::new(1.2, 1.0),
        ];
        let fixed = dt_corners(uv, [true, false, false]);
        assert_eq!(fixed[0], Point2::new(1.0, 0.0));
        assert_eq!(fixed[1..], uv[1..]);
    }
}

//! Yang 2025 §4.1.1–§4.1.2 on one trimmed face
//! (`refs/text/yang2025_hybrid_boolean.txt:316-321`, `:354-383`).
//!
//! The rectangle of the surface's parameter domain the face covers is split
//! four ways, uniformly, until every sub-patch passes the Theorem A.2 test
//! against d_ε (`param_surface::uniform_subdivision_level`). The nodes of
//! that grid inside the face and the samples of the face's boundary curves
//! are then triangulated together, once, as a constrained Delaunay
//! triangulation on the face's chart (`stage4_patch_chart::face_chart`).
//! A grid node is a vertex sampled from the surface at its (u, v); a
//! boundary sample is the vertex the neighbouring face also has.

use super::*;
use crate::param_surface::{uniform_subdivision_level, AnalyticInverse, ParamRect, ParamSurface};
use crate::stage4_patch_chart::{face_chart, ChartVert, DomainClass, DomainRefusal, FaceInside};
use crate::stage4_project::point_in_polygon;
use cad_primitives::Point2;

/// The most four-way splits a face's rectangle takes.
pub(crate) const FACE_LEVEL_MAX: u32 = 9;

/// A grid node nearer a boundary chord than this part of the grid's smaller
/// cell side is left out: a node ON a constraint would split the chord on
/// this face alone. (The clearance `stage4_construct`'s seed grid keeps.)
const NODE_CLEARANCE: f64 = 0.25;

/// What [`mesh_face_on_chart`] made of one face.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FaceMesh {
    pub class: DomainClass,
    /// Four-way splits of the base partition.
    pub level: u32,
    /// Cells along u and along v.
    pub grid: (usize, usize),
    /// Grid nodes that became vertices.
    pub nodes: usize,
    /// Grid nodes inside the face left out for standing too near a chord.
    pub near: usize,
    /// Grid nodes left out for lying beyond a chord as the surface sees it.
    pub beyond: usize,
    /// Triangles whose three corners are grid nodes of more than one cell:
    /// inner triangles Theorem A.2 was not asked about.
    pub wide_inner: usize,
}

/// Why a face was not meshed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum FaceMeshError {
    /// Two different vertices of the loops are one point: the boundary
    /// returns to a point it has left (N74). `inner_edges` and `inner_area2`
    /// are the shorter of the two sub-loops the contact cuts the loop into
    /// and twice the area it encloses on the cover of the domain — exactly
    /// zero for an excursion out and back along one curve (N78).
    Pinch {
        vertices: (u32, u32),
        inner_edges: u32,
        inner_area2: f64,
    },
    /// A loop vertex is farther than d_ε from the face's surface: the
    /// triangles' bound d(T) is a bound on triangles whose corners are on
    /// the surface to within the tolerance (§4.1.1).
    OffSurface(u32),
    /// The loops do not chart.
    Chart(DomainRefusal),
    /// Chords of the loops cross in the parameter domain this many times
    /// (§4.5.4): the boundary is sampled too coarsely for the face.
    Crossing(usize),
    /// The face covers no rectangle of the domain.
    Extent,
    /// The surface refused a sub-patch.
    Surface,
    /// d_ε is not met within [`FACE_LEVEL_MAX`] splits.
    Level,
    /// The triangulation refused its input.
    Cdt(String),
    /// Triangles that face against the surface where the rest of the face
    /// faces along it, each with its corners' positions: the map from the
    /// triangulation of the domain to the mesh is not one-to-one there
    /// (§4.1.1's bijective mapping). A boundary chord passes on the far
    /// side of a vertex of the face — the boundary is sampled too coarsely
    /// (§4.5.4).
    Flipped(Vec<([u32; 3], [[f64; 3]; 3])>),
    /// A triangle collapsed onto fewer than three vertices away from a
    /// degenerate point, or a new vertex is in no triangle.
    Topology,
    /// A point the face must hold as a vertex is not inside its boundary on
    /// the chart.
    Point(u32),
    /// A point the face must hold is within the weld band
    /// `TAU_MODEL·(1 + scale)` of another vertex the face has: §4.3 would
    /// merge the two downstream.
    PointBand(u32, u32),
}

impl FaceMeshError {
    /// The refusal in a few words, for the face-mesh log.
    pub(crate) fn tag(&self) -> String {
        match self {
            Self::Flipped(t) => format!("Flipped({})", t.len()),
            other => format!("{other:?}"),
        }
    }
}

/// The first two different vertices of `cycles` that are one point, as a
/// [`FaceMeshError::Pinch`]; `None` when every vertex is a point of its own.
fn loops_pinch(
    surface: &Surface,
    verts: &[Point3],
    cycles: &[Vec<u32>],
) -> Result<Option<FaceMeshError>, FaceMeshError> {
    let mut at: std::collections::BTreeMap<[u64; 3], u32> = std::collections::BTreeMap::new();
    let mut pair = None;
    'scan: for &v in cycles.iter().flatten() {
        let p = verts.get(v as usize).ok_or(FaceMeshError::Topology)?;
        let key = p.as_array().map(f64::to_bits);
        match at.get(&key) {
            Some(&w) if w != v => {
                pair = Some((w, v));
                break 'scan;
            }
            _ => {
                at.insert(key, v);
            }
        }
    }
    let Some((a, b)) = pair else {
        return Ok(None);
    };
    // The loop that carries both, on the cover: each vertex its own inverse
    // on the period nearest the vertex before it, so one point read twice
    // is one coordinate twice.
    let dom = surface.domain();
    let period = [dom.u.period, dom.v.period];
    let shape = cycles
        .iter()
        .find(|c| c.contains(&a) && c.contains(&b))
        .and_then(|c| {
            let mut pts: Vec<Point2> = Vec::with_capacity(c.len());
            for &v in c {
                let q = surface.inverse(verts[v as usize].as_array(), None).ok()?;
                let lift = |x: f64, prev: Option<f64>, p: Option<f64>| match (prev, p) {
                    (Some(x0), Some(p)) => x + p * ((x0 - x) / p).round(),
                    _ => x,
                };
                let prev = pts.last().copied();
                pts.push(Point2::new(
                    lift(q.x(), prev.map(|r| r.x()), period[0]),
                    lift(q.y(), prev.map(|r| r.y()), period[1]),
                ));
            }
            let ring: Vec<u32> = (0..c.len() as u32).collect();
            let (ia, ib) = (
                c.iter().position(|&v| v == a)? as u32,
                c.iter().position(|&v| v == b)? as u32,
            );
            loop_self_contact(&ring, &pts, ia, ib)
        })
        .unwrap_or((0, f64::NAN));
    Ok(Some(FaceMeshError::Pinch {
        vertices: (a, b),
        inner_edges: shape.0,
        inner_area2: shape.1,
    }))
}

/// The base partition of a rectangle spanning `span` along an axis the
/// surface is periodic in: quarter turns, the arc one rational quadratic
/// patch is taken over. One cell along an axis with no period.
fn base_cells(span: f64, period: Option<f64>) -> usize {
    match period {
        Some(p) if p.is_finite() && p > 0.0 => ((4.0 * span / p) - 1e-9).ceil().max(1.0) as usize,
        _ => 1,
    }
}

/// Mesh face `f` whose trim loops are `cycles` (global vertex indices, the
/// outer loop's direction the B-Rep's) to `d_eps`. On success the grid
/// nodes are appended to `out_verts` / `sources` and the triangles are
/// returned on global indices, facing the way the face does; on a refusal
/// nothing is appended.
pub(crate) fn mesh_face_on_chart(
    f_idx: usize,
    f: &BRepFace,
    cycles: &[Vec<u32>],
    inside: FaceInside<'_>,
    d_eps: f64,
    out_verts: &mut Vec<Point3>,
    sources: &mut Vec<TessellationSource>,
) -> Result<(Vec<[u32; 3]>, FaceMesh), FaceMeshError> {
    let points = inside.points;
    let surface = f.surface;
    // A vertex pair at one point is read after the crossings: a crossing is
    // the boundary's sampling, which a denser sampling may clear, and a
    // doubled sample can go with it; two B-Rep vertices at one point cannot.
    for &v in cycles.iter().flatten() {
        let p = out_verts
            .get(v as usize)
            .ok_or(FaceMeshError::Topology)?
            .as_array();
        let on = surface
            .inverse(p, None)
            .and_then(|q| surface.eval(q))
            .map_err(|_| FaceMeshError::OffSurface(v))?;
        let d2: f64 = (0..3).map(|k| (p[k] - on[k]) * (p[k] - on[k])).sum();
        if d2.partial_cmp(&(d_eps * d_eps)) == Some(std::cmp::Ordering::Greater) || d2.is_nan() {
            return Err(FaceMeshError::OffSurface(v));
        }
    }
    for (k, &v) in points.iter().enumerate() {
        let p = out_verts
            .get(v as usize)
            .ok_or(FaceMeshError::Topology)?
            .as_array();
        let scale = p.iter().fold(0.0f64, |m, c| m.max(c.abs()));
        let band = cad_primitives::TAU_MODEL * (1.0 + scale);
        let others = cycles.iter().flatten().chain(points[..k].iter());
        for &w in others {
            let q = out_verts
                .get(w as usize)
                .ok_or(FaceMeshError::Topology)?
                .as_array();
            let d2: f64 = (0..3).map(|i| (p[i] - q[i]) * (p[i] - q[i])).sum();
            if w != v && d2 <= band * band {
                return Err(FaceMeshError::PointBand(v, w));
            }
        }
    }
    let pinch = loops_pinch(&surface, out_verts, cycles)?;
    let chart = match face_chart(&surface, out_verts, cycles, f.reversed, inside, d_eps) {
        Ok(c) => c,
        Err(e) => return Err(pinch.unwrap_or(FaceMeshError::Chart(e))),
    };
    let pv = &chart.polygon.verts;
    {
        let [mu, mv] = chart.metric;
        let polys: Vec<Vec<Point2>> = std::iter::once(&chart.polygon.boundary)
            .chain(chart.polygon.holes.iter())
            .map(|lp| {
                lp.iter()
                    .map(|&i| Point2::new(mu * pv[i as usize].x(), mv * pv[i as usize].y()))
                    .collect()
            })
            .collect();
        let crossings = chart_polygon_crossings(&polys);
        if !crossings.is_empty() {
            return Err(FaceMeshError::Crossing(crossings.len()));
        }
    }
    if let Some(p) = pinch {
        return Err(p);
    }
    let (mut u0, mut u1, mut v0, mut v1) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &i in &chart.polygon.boundary {
        let p = pv[i as usize];
        u0 = u0.min(p.x());
        u1 = u1.max(p.x());
        v0 = v0.min(p.y());
        v1 = v1.max(p.y());
    }
    if !(u1 > u0 && v1 > v0 && (u1 - u0).is_finite() && (v1 - v0).is_finite()) {
        return Err(FaceMeshError::Extent);
    }
    let rect = ParamRect { u0, u1, v0, v1 };
    let base = (
        base_cells(u1 - u0, chart.period[0]),
        base_cells(v1 - v0, chart.period[1]),
    );
    let level = uniform_subdivision_level(&surface, rect, base, d_eps, FACE_LEVEL_MAX)
        .map_err(|_| FaceMeshError::Surface)?
        .ok_or(FaceMeshError::Level)?;
    let (nu, nv) = (base.0 << level, base.1 << level);
    let (du, dv) = ((u1 - u0) / nu as f64, (v1 - v0) / nv as f64);
    let [mu, mv] = chart.metric;
    // Never nearer than roundoff: a node within it is a point of the chord.
    let clear2 = {
        let scale = rings_extent(pv, &chart.polygon.boundary, [mu, mv]);
        let c =
            (NODE_CLEARANCE * (mu * du).min(mv * dv)).max(cad_primitives::TAU_WORK * (1.0 + scale));
        c * c
    };
    // Squared arc distance from `p` to the nearest chord of `ring`.
    let dist2 = |p: Point2, ring: &[u32]| -> f64 {
        let (px, py) = (mu * p.x(), mv * p.y());
        let n = ring.len();
        let mut best = f64::INFINITY;
        for i in 0..n {
            let (a, b) = (pv[ring[i] as usize], pv[ring[(i + 1) % n] as usize]);
            let (ax, ay) = (mu * a.x(), mv * a.y());
            let (dx, dy) = (mu * b.x() - ax, mv * b.y() - ay);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (qx, qy) = (ax + t * dx - px, ay + t * dy - py);
            best = best.min(qx * qx + qy * qy);
        }
        best
    };
    let rings = || std::iter::once(&chart.polygon.boundary).chain(chart.polygon.holes.iter());
    // The points the face already holds inside it — §4.1.2's re-sampling
    // does not make them, an earlier stage did — are vertices of its mesh
    // where they stand: on the chart's cut, or inside the polygon.
    let held: Vec<Point2> = chart.interior.iter().map(|&i| pv[i as usize]).collect();
    // The grid's nodes inside the face, each with its (i, j).
    let mut nodes: Vec<(Point2, [usize; 2])> = Vec::new();
    let mut near = 0usize;
    for i in 0..=nu {
        for j in 0..=nv {
            let p = Point2::new(u0 + i as f64 * du, v0 + j as f64 * dv);
            if !point_in_polygon(p, &chart.polygon.boundary, pv)
                || chart
                    .polygon
                    .holes
                    .iter()
                    .any(|h| point_in_polygon(p, h, pv))
            {
                continue;
            }
            if rings().any(|r| dist2(p, r) < clear2)
                || held.iter().any(|q| {
                    let (dx, dy) = (mu * (q.x() - p.x()), mv * (q.y() - p.y()));
                    dx * dx + dy * dy < clear2
                })
            {
                near += 1;
                continue;
            }
            nodes.push((p, [i, j]));
        }
    }

    // §4.1.2 removes the trimmed area. A node the chart holds inside the
    // boundary may still lie beyond a chord as the surface sees it — the
    // chord is straight in space, not in the domain — and the triangle it
    // makes there faces against the surface. Such a node is outside the
    // face's mesh boundary and is left out like any other; a triangle that
    // faces against the surface between the loops' own vertices is the
    // boundary's sampling, and is reported.
    let mut beyond = 0usize;
    let (mut tris, new_pts, wide_inner, along) = loop {
        let n_pool = pv.len();
        let mut uv = pv.clone();
        uv.extend(nodes.iter().map(|n| n.0));
        let pool: Vec<Point2> = uv
            .iter()
            .map(|p| Point2::new(mu * p.x(), mv * p.y()))
            .collect();
        let mut interior = chart.interior.clone();
        interior.extend((n_pool..uv.len()).map(|i| i as u32));
        let tris2 = cherchi_rs::triangulation::cdt_with_interior_constraints(
            &pool,
            &chart.polygon.boundary,
            &chart.polygon.holes,
            &interior,
            &[],
        )
        .map_err(|e| FaceMeshError::Cdt(format!("{e:?}")))?;

        let base_len = out_verts.len() as u32;
        let n_new = chart.new_verts.len() as u32;
        let global = |i: u32| -> u32 {
            match chart.back.get(i as usize) {
                Some(ChartVert::Mesh(v)) => *v,
                Some(ChartVert::New(k)) => base_len + *k as u32,
                None => base_len + n_new + (i - n_pool as u32),
            }
        };
        let is_deg = |i: u32| chart.degenerate.get(i as usize).copied().unwrap_or(false);
        let area2 = |t: [u32; 3]| -> f64 {
            let [a, b, c] = t.map(|i| pool[i as usize]);
            (b.x() - a.x()) * (c.y() - a.y()) - (b.y() - a.y()) * (c.x() - a.x())
        };
        let mut tris: Vec<[u32; 3]> = Vec::with_capacity(tris2.len());
        let mut wide_inner = 0usize;
        for mut t in tris2 {
            // Counter-clockwise on the chart.
            if area2(t) < 0.0 {
                t.swap(1, 2);
            }
            let g = t.map(global);
            let repeats: Vec<usize> = (0..3).filter(|&k| g[k] == g[(k + 1) % 3]).collect();
            if !repeats.is_empty() {
                if repeats
                    .iter()
                    .all(|&k| is_deg(t[k]) && is_deg(t[(k + 1) % 3]))
                {
                    // Two copies of one degenerate point.
                    continue;
                }
                return Err(FaceMeshError::Topology);
            }
            if t.iter().all(|&i| i as usize >= n_pool) {
                let ij = t.map(|i| nodes[i as usize - n_pool].1);
                let span = |a: usize| {
                    let (lo, hi) = ij
                        .iter()
                        .fold((usize::MAX, 0), |(lo, hi), c| (lo.min(c[a]), hi.max(c[a])));
                    hi - lo
                };
                if span(0) > 1 || span(1) > 1 {
                    wide_inner += 1;
                }
            }
            tris.push(g);
        }
        if tris.is_empty() {
            return Err(FaceMeshError::Topology);
        }
        // New vertices: the chart's own, then the grid nodes.
        let mut new_pts: Vec<(Point3, Point2)> = Vec::with_capacity(n_new as usize + nodes.len());
        for k in 0..n_new as usize {
            let at = chart
                .back
                .iter()
                .position(|b| *b == ChartVert::New(k))
                .ok_or(FaceMeshError::Topology)?;
            new_pts.push((chart.new_verts[k], pv[at]));
        }
        for (p, _) in &nodes {
            let q = surface.eval(*p).map_err(|_| FaceMeshError::Surface)?;
            new_pts.push((Point3::new(q[0], q[1], q[2]), *p));
        }
        let used: std::collections::BTreeSet<u32> = tris.iter().flatten().copied().collect();
        if (0..new_pts.len() as u32).any(|k| !used.contains(&(base_len + k))) {
            return Err(FaceMeshError::Topology);
        }
        // Every vertex of every loop is a vertex of the face's mesh.
        if cycles.iter().flatten().any(|v| !used.contains(v)) {
            return Err(FaceMeshError::Topology);
        }
        if let Some(&v) = points.iter().find(|v| !used.contains(v)) {
            return Err(FaceMeshError::Point(v));
        }
        // The chart's counter-clockwise against the surface's normal, read over
        // the whole face; a reversed face looks the other way.
        let pos = |g: u32| -> [f64; 3] {
            if g < base_len {
                out_verts[g as usize].as_array()
            } else {
                new_pts[(g - base_len) as usize].0.as_array()
            }
        };
        let mut along = 0.0f64;
        let mut facing: Vec<f64> = Vec::with_capacity(tris.len());
        for t in &tris {
            let [a, b, c] = t.map(pos);
            let (e1, e2) = (
                [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
            );
            let cr = [
                e1[1] * e2[2] - e1[2] * e2[1],
                e1[2] * e2[0] - e1[0] * e2[2],
                e1[0] * e2[1] - e1[1] * e2[0],
            ];
            let centroid = Point3::new(
                (a[0] + b[0] + c[0]) / 3.0,
                (a[1] + b[1] + c[1]) / 3.0,
                (a[2] + b[2] + c[2]) / 3.0,
            );
            let dot = crate::geom::surface_normal_at(surface, centroid)
                .map_or(0.0, |n| cr[0] * n[0] + cr[1] * n[1] + cr[2] * n[2]);
            along += dot;
            facing.push(dot);
        }
        if along == 0.0 || !along.is_finite() {
            return Err(FaceMeshError::Topology);
        }
        let flipped: Vec<([u32; 3], [[f64; 3]; 3])> = tris
            .iter()
            .zip(&facing)
            .filter(|(_, &d)| d * along < 0.0)
            .map(|(t, _)| (*t, t.map(pos)))
            .collect();
        if !flipped.is_empty() {
            let first_node = base_len + n_new;
            let drop: std::collections::BTreeSet<usize> = flipped
                .iter()
                .flat_map(|(t, _)| t.iter())
                .filter(|&&g| g >= first_node)
                .map(|&g| (g - first_node) as usize)
                .collect();
            if drop.is_empty() {
                return Err(FaceMeshError::Flipped(flipped));
            }
            beyond += drop.len();
            let mut k = 0usize;
            nodes.retain(|_| {
                k += 1;
                !drop.contains(&(k - 1))
            });
            continue;
        }
        break (tris, new_pts, wide_inner, along);
    };
    if (along < 0.0) != f.reversed {
        for t in &mut tris {
            t.swap(1, 2);
        }
    }
    let wrap = |x: f64, period: Option<f64>| -> f64 {
        match period {
            Some(p) => {
                let r = x.rem_euclid(p);
                if r > 0.5 * p {
                    r - p
                } else {
                    r
                }
            }
            None => x,
        }
    };
    for (p, q) in &new_pts {
        out_verts.push(*p);
        sources.push(TessellationSource::BRepFace {
            face: f_idx as u32,
            u: wrap(q.x(), chart.period[0]),
            v: wrap(q.y(), chart.period[1]),
        });
    }
    Ok((
        tris,
        FaceMesh {
            class: chart.class,
            level,
            grid: (nu, nv),
            nodes: nodes.len(),
            near,
            beyond,
            wide_inner,
        },
    ))
}

/// The largest arc coordinate of the ring, in magnitude.
fn rings_extent(pv: &[Point2], ring: &[u32], metric: [f64; 2]) -> f64 {
    ring.iter()
        .map(|&i| {
            let p = pv[i as usize];
            (metric[0] * p.x()).abs().max((metric[1] * p.y()).abs())
        })
        .fold(0.0, f64::max)
}

/// One line per face to `YANG_S1_FACE_MESH_LOG`.
pub(crate) fn log_face_mesh(f_idx: usize, kind: &str, what: &str) {
    let Some(path) = std::env::var_os("YANG_S1_FACE_MESH_LOG") else {
        return;
    };
    let case = std::env::var("ASSAY_CASE").unwrap_or_else(|_| "-".into());
    let line = format!("{case}\t{f_idx}\t{kind}\t{what}\n");
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        use std::io::Write;
        let _ = file.write_all(line.as_bytes());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn cylinder() -> Surface {
        Surface::Cylinder {
            axis_point: Point3::new(0.3, -0.2, 0.1),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        }
    }

    fn face(surface: Surface, reversed: bool) -> BRepFace {
        BRepFace {
            surface,
            outer_loop: Vec::new(),
            inner_loops: Vec::new(),
            reversed,
        }
    }

    /// A loop of chart points sampled onto the surface, as vertex indices.
    fn ring(surface: &Surface, verts: &mut Vec<Point3>, uv: &[(f64, f64)]) -> Vec<u32> {
        uv.iter()
            .map(|&(u, v)| {
                let p = surface.eval(Point2::new(u, v)).expect("on the surface");
                verts.push(Point3::new(p[0], p[1], p[2]));
                verts.len() as u32 - 1
            })
            .collect()
    }

    /// The rectangle [u0, u1] × [v0, v1] walked counter-clockwise, its two
    /// arcs in `n` chords each.
    fn rect(u0: f64, u1: f64, v0: f64, v1: f64, n: usize) -> Vec<(f64, f64)> {
        let mut out = Vec::new();
        for k in 0..=n {
            out.push((u0 + (u1 - u0) * k as f64 / n as f64, v0));
        }
        for k in 0..=n {
            out.push((u1 - (u1 - u0) * k as f64 / n as f64, v1));
        }
        out
    }

    fn directed_boundary(tris: &[[u32; 3]]) -> BTreeMap<(u32, u32), i32> {
        let mut m: BTreeMap<(u32, u32), i32> = BTreeMap::new();
        for t in tris {
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                if let Some(c) = m.get_mut(&(b, a)) {
                    *c -= 1;
                } else {
                    *m.entry((a, b)).or_insert(0) += 1;
                }
            }
        }
        m.retain(|_, c| *c != 0);
        m
    }

    fn area(verts: &[Point3], tris: &[[u32; 3]]) -> f64 {
        tris.iter()
            .map(|t| {
                let [a, b, c] = t.map(|v| verts[v as usize].as_array());
                let (e1, e2) = (
                    [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
                    [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
                );
                let cr = [
                    e1[1] * e2[2] - e1[2] * e2[1],
                    e1[2] * e2[0] - e1[0] * e2[2],
                    e1[0] * e2[1] - e1[1] * e2[0],
                ];
                0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt()
            })
            .sum()
    }

    /// A cylinder patch, with and without a window, as the face and as the
    /// reversed face: the triangles are bounded by the loops' own chords in
    /// the loops' direction, every grid triangle is half a cell, the grid's
    /// cells pass the bound asked for, and the mesh's area is the face's.
    #[test]
    fn a_cylinder_patch_is_its_grid_and_its_boundary_in_one_triangulation() {
        let s = cylinder();
        let d_eps = 2.0e-3;
        for holed in [false, true] {
            for reversed in [false, true] {
                let mut verts = Vec::new();
                let mut outer = rect(0.4, 2.3, -0.5, 1.5, 24);
                let mut hole = vec![(1.0, 0.2), (1.0, 0.8), (1.6, 0.8), (1.6, 0.2)];
                if reversed {
                    outer.reverse();
                    hole.reverse();
                }
                let mut cycles = vec![ring(&s, &mut verts, &outer)];
                if holed {
                    cycles.push(ring(&s, &mut verts, &hole));
                }
                let n_boundary = verts.len();
                let mut sources = Vec::new();
                let (tris, m) = mesh_face_on_chart(
                    7,
                    &face(s, reversed),
                    &cycles,
                    FaceInside::default(),
                    d_eps,
                    &mut verts,
                    &mut sources,
                )
                .expect("the patch meshes");
                assert_eq!(m.class, DomainClass::Disc);
                assert_eq!(m.wide_inner, 0, "holed={holed} reversed={reversed}");
                assert_eq!(verts.len(), n_boundary + m.nodes);
                assert_eq!(sources.len(), m.nodes);
                // The cell passes Theorem A.2's bound (on a cylinder
                // r·(sec h − cos h) over a half step h), and one split
                // fewer would not.
                let bound = |h: f64| 1.0 / h.cos() - h.cos();
                let step = (2.3 - 0.4) / m.grid.0 as f64;
                assert!(bound(0.5 * step) < d_eps);
                assert!(m.level > 0 && bound(step) >= d_eps);
                // Bounded by the loops' chords, each once, in their direction.
                let want: BTreeMap<(u32, u32), i32> = cycles
                    .iter()
                    .flat_map(|c| (0..c.len()).map(move |i| ((c[i], c[(i + 1) % c.len()]), 1)))
                    .collect();
                assert_eq!(directed_boundary(&tris), want);
                // Facing: outward on the face, inward on the reversed face.
                for t in &tris {
                    let [a, b, c] = t.map(|v| verts[v as usize].as_array());
                    let cr = [
                        (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                        (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                    ];
                    let radial = [
                        (a[0] + b[0] + c[0]) / 3.0 - 0.3,
                        (a[1] + b[1] + c[1]) / 3.0 + 0.2,
                    ];
                    let out = cr[0] * radial[0] + cr[1] * radial[1];
                    assert!((out > 0.0) != reversed, "a triangle faces the wrong way");
                }
                // Every source evaluates to its vertex.
                for (k, src) in sources.iter().enumerate() {
                    let TessellationSource::BRepFace { face, u, v } = *src else {
                        panic!("a grid node is a face sample");
                    };
                    assert_eq!(face, 7);
                    let p = s.eval(Point2::new(u, v)).expect("evaluates");
                    let q = verts[n_boundary + k].as_array();
                    assert!((0..3).all(|i| (p[i] - q[i]).abs() < 1e-12));
                }
                let exact = 1.9 * 2.0 - if holed { 0.6 * 0.6 } else { 0.0 };
                let got = area(&verts, &tris);
                assert!(
                    (got - exact).abs() < 2.0 * d_eps * exact,
                    "area {got} for {exact}"
                );
            }
        }
    }

    /// A tighter bound takes more splits, and each split halves the cells.
    #[test]
    fn a_tighter_bound_splits_the_grid_again() {
        let s = cylinder();
        let grid_at = |d_eps: f64| {
            let mut verts = Vec::new();
            let cycles = vec![ring(&s, &mut verts, &rect(0.0, 1.5, 0.0, 1.0, 12))];
            let (_, m) = mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside::default(),
                d_eps,
                &mut verts,
                &mut Vec::new(),
            )
            .expect("meshes");
            (m.level, m.grid)
        };
        let (l0, g0) = grid_at(1.0e-2);
        let (l1, g1) = grid_at(1.0e-2 / 16.0);
        assert_eq!(l1, l0 + 2);
        assert_eq!(g1, (4 * g0.0, 4 * g0.1));
    }

    /// Loops that chart as no face are refused and leave the mesh alone.
    #[test]
    fn a_refused_face_appends_nothing() {
        let s = cylinder();
        let mut verts = Vec::new();
        // Two nested loops turning the same way bound no face.
        let cycles = vec![
            ring(&s, &mut verts, &rect(0.0, 1.5, 0.0, 1.0, 6)),
            ring(&s, &mut verts, &rect(0.5, 1.0, 0.2, 0.8, 3)),
        ];
        let n = verts.len();
        let mut sources = Vec::new();
        let got = mesh_face_on_chart(
            0,
            &face(s, false),
            &cycles,
            FaceInside::default(),
            1e-2,
            &mut verts,
            &mut sources,
        );
        assert!(matches!(got, Err(FaceMeshError::Chart(_))), "{got:?}");
        assert_eq!((verts.len(), sources.len()), (n, 0));
    }

    /// A loop vertex farther than d_ε from the surface is named and the face
    /// refused: the triangles' bound is a bound on triangles whose corners
    /// are on the surface.
    #[test]
    fn a_loop_vertex_off_the_surface_is_refused() {
        let s = cylinder();
        let d_eps = 2.0e-3;
        let mut verts = Vec::new();
        let cycles = vec![ring(&s, &mut verts, &rect(0.4, 2.3, -0.5, 1.5, 24))];
        // Vertex 5 moved 2·d_ε along the axis' normal plane, off the wall.
        let p = verts[5].as_array();
        let radial = [p[0] - 0.3, p[1] + 0.2];
        verts[5] = Point3::new(
            p[0] + 2.0 * d_eps * radial[0],
            p[1] + 2.0 * d_eps * radial[1],
            p[2],
        );
        let n = verts.len();
        let mut sources = Vec::new();
        let mut run = |verts: &mut Vec<Point3>| {
            mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside::default(),
                d_eps,
                verts,
                &mut sources,
            )
        };
        let got = run(&mut verts);
        assert!(matches!(got, Err(FaceMeshError::OffSurface(5))), "{got:?}");
        assert_eq!(verts.len(), n);
        // Inside d_ε it is a boundary sample like any other.
        verts[5] = Point3::new(
            p[0] + 0.5 * d_eps * radial[0],
            p[1] + 0.5 * d_eps * radial[1],
            p[2],
        );
        assert!(run(&mut verts).is_ok());
    }

    /// A thin band on a cone under rim chords whose sagitta is larger than
    /// the band is wide. The chords pass on the far side of grid nodes as
    /// the cone sees them: those nodes are outside the face's mesh boundary
    /// and are left out, and every triangle faces along the cone. Where the
    /// chords of one rim pass beyond the VERTICES of the other, the
    /// triangles between them face against the cone and are named: that is
    /// the boundary's sampling, and no node's.
    #[test]
    fn a_node_beyond_a_chord_is_left_out_and_a_vertex_beyond_one_is_reported() {
        let s = Surface::Cone {
            apex: Point3::new(0.0, 0.0, 0.0),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            half_angle: std::f64::consts::FRAC_PI_4,
        };
        let d_eps = 2.0e-3;
        // The chart's v of the point at height z on the cone.
        let v_of = |z: f64| {
            s.inverse([z, 0.0, z], None)
                .expect("a point of the cone inverts")
                .y()
        };
        // The band between heights 1 and 1.05 over 1.9 rad of azimuth, its
        // lower arc in `lower` chords and its upper arc in `upper`.
        let band = |lower: usize, upper: usize| {
            let (u0, u1, v0, v1) = (0.4, 2.3, v_of(1.0), v_of(1.05));
            let mut uv = Vec::new();
            for k in 0..=lower {
                uv.push((u0 + (u1 - u0) * k as f64 / lower as f64, v0));
            }
            for k in 0..=upper {
                uv.push((u1 - (u1 - u0) * k as f64 / upper as f64, v1));
            }
            let mut verts = Vec::new();
            let cycles = vec![ring(&s, &mut verts, &uv)];
            let mut sources = Vec::new();
            let got = mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside::default(),
                d_eps,
                &mut verts,
                &mut sources,
            );
            (got, cycles, verts)
        };
        // Both rims in two chords: the chords run side by side, and only
        // nodes lie beyond them.
        let (got, _, verts) = band(2, 2);
        let (tris, m) = got.expect("the band meshes without the nodes beyond its chords");
        assert!(m.beyond > 0, "{m:?}");
        for t in &tris {
            let [a, b, c] = t.map(|v| verts[v as usize].as_array());
            let cr = [
                (b[1] - a[1]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[1] - a[1]),
                (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]),
                (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]),
            ];
            // The cone's outward normal at the centroid: radial out, axial down.
            let (x, y) = ((a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0);
            let rho = x.hypot(y);
            let out = cr[0] * x / rho + cr[1] * y / rho - cr[2];
            assert!(out > 0.0, "a triangle faces against the cone");
        }
        // The lower rim in 24 chords under an upper rim in two: the upper
        // chords pass beyond the lower rim's vertices.
        let (got, cycles, _) = band(24, 2);
        let Err(FaceMeshError::Flipped(flipped)) = got else {
            panic!("a 0.05 band under chords sagging 0.11 folds: {got:?}");
        };
        let ring = &cycles[0];
        for (t, _) in &flipped {
            assert!(
                t.iter().all(|v| ring.contains(v)),
                "no node is left in {t:?}"
            );
        }
        let chord = |a: u32, b: u32| {
            (0..ring.len()).any(|i| {
                let (x, y) = (ring[i], ring[(i + 1) % ring.len()]);
                (x, y) == (a, b) || (x, y) == (b, a)
            })
        };
        assert!(
            flipped
                .iter()
                .any(|(t, _)| (0..3).any(|k| chord(t[k], t[(k + 1) % 3]))),
            "a flipped triangle stands on a boundary chord"
        );
        // Sampled finely, the same band meshes with every node.
        let (fine, _, _) = band(96, 96);
        let (_, m) = fine.expect("the finely sampled band meshes");
        assert_eq!(m.beyond, 0);
    }
    /// A tube: two rims round the axis, the face between them.
    fn tube(verts: &mut Vec<Point3>, n: usize) -> Vec<Vec<u32>> {
        let s = cylinder();
        let lo: Vec<(f64, f64)> = (0..n)
            .map(|k| (std::f64::consts::TAU * k as f64 / n as f64, 0.0))
            .collect();
        let mut hi: Vec<(f64, f64)> = lo.iter().map(|&(u, _)| (u, 1.0)).collect();
        hi.reverse();
        vec![ring(&s, verts, &lo), ring(&s, verts, &hi)]
    }

    /// A point the face holds before it is meshed is a vertex of its mesh
    /// where it stands — inside the band, or on the ruling the chart cuts
    /// the band along — and the mesh is still bounded by the two rims alone.
    #[test]
    fn a_point_the_face_holds_is_a_vertex_of_its_mesh() {
        let s = cylinder();
        for (u, v) in [
            (2.0, 0.37),
            (0.0, 0.5),
            (std::f64::consts::TAU / 16.0, 0.25),
        ] {
            let mut verts = Vec::new();
            let cycles = tube(&mut verts, 16);
            let held = ring(&s, &mut verts, &[(u, v)]);
            let n_given = verts.len();
            let mut sources = Vec::new();
            let (tris, m) = mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside {
                    points: &held,
                    ..Default::default()
                },
                1.0e-2,
                &mut verts,
                &mut sources,
            )
            .unwrap_or_else(|e| panic!("({u}, {v}): {}", e.tag()));
            assert_eq!(m.class, DomainClass::UBand);
            assert!(tris.iter().flatten().any(|&g| g == held[0]), "({u}, {v})");
            assert_eq!(verts.len(), n_given + sources.len());
            let mut want: BTreeMap<(u32, u32), i32> = BTreeMap::new();
            for c in &cycles {
                for k in 0..c.len() {
                    want.insert((c[k], c[(k + 1) % c.len()]), 1);
                }
            }
            assert_eq!(directed_boundary(&tris), want, "({u}, {v})");
        }
    }

    /// The chart cuts a band along the seam its face already has, so the
    /// seam is an edge of the mesh, and a sample on the seam is a vertex of
    /// it there.
    #[test]
    fn a_band_is_cut_at_the_seam_its_face_has() {
        let s = cylinder();
        let n = 16usize;
        for k in [0usize, 5, 11] {
            let mut verts = Vec::new();
            let cycles = tube(&mut verts, n);
            // Rim vertex `k` and the one above it.
            let (a, b) = (cycles[0][k], cycles[1][n - 1 - k]);
            let u = std::f64::consts::TAU * k as f64 / n as f64;
            let mid = ring(&s, &mut verts, &[(u, 0.5)]);
            let mut sources = Vec::new();
            let (tris, _) = mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside {
                    points: &mid,
                    seams: &[(a, b)],
                    ..Default::default()
                },
                1.0e-2,
                &mut verts,
                &mut sources,
            )
            .unwrap_or_else(|e| panic!("seam {k}: {}", e.tag()));
            let has = |x: u32, y: u32| {
                tris.iter()
                    .any(|t| (0..3).any(|i| (t[i], t[(i + 1) % 3]) == (x, y)))
            };
            for (x, y) in [(a, mid[0]), (mid[0], b)] {
                assert!(has(x, y) && has(y, x), "seam {k}: {x}–{y} is a mesh edge");
            }
        }
    }

    /// A held point outside the face, and one within the weld band of a
    /// vertex the face already has, are refused; nothing is appended.
    #[test]
    fn a_held_point_the_face_cannot_take_is_refused() {
        let s = cylinder();
        let mut verts = Vec::new();
        let cycles = tube(&mut verts, 16);
        let outside = ring(&s, &mut verts, &[(1.0, 1.5)]);
        let near = ring(&s, &mut verts, &[(1.0, 0.5), (1.0, 0.5 + 1.0e-9)]);
        let n_given = verts.len();
        let mut sources = Vec::new();
        let mut run = |held: &[u32], verts: &mut Vec<Point3>| {
            mesh_face_on_chart(
                0,
                &face(s, false),
                &cycles,
                FaceInside {
                    points: held,
                    ..Default::default()
                },
                1.0e-2,
                verts,
                &mut sources,
            )
            .map(|_| ())
        };
        assert!(matches!(
            run(&outside, &mut verts),
            Err(FaceMeshError::Point(v)) if v == outside[0]
        ));
        assert!(matches!(
            run(&near, &mut verts),
            Err(FaceMeshError::PointBand(v, w)) if (v, w) == (near[1], near[0])
        ));
        assert_eq!(verts.len(), n_given);
    }
}

//! §4.5.1's last step — seating `q1`, `p`, `q2` (Fig. 12 (e);
//! `refs/text/yang2025_hybrid_boolean.txt:680-689`; ledger N90; spec
//! `specs/yang_451_optimize_across_boundaries.md` §17.5).
//!
//! "After obtaining the correct position of p, we first solve the
//! intersection points q1 and q2 on C_b using Newton's method, and then
//! refine the curve as mentioned in Sec. 4.3.4 to obtain the final
//! intersection curve."
//!
//! The paper inserts the three points into the curve and lets §4.4.1 rebuild
//! the face meshes. Here the curve is the arrangement's own edge chain, so
//! the seating is a change of the arrangement between the two bounds. With
//! X the operand whose crease `C_b` is crossed, S2 the face the mesh curve
//! runs on and S1 its neighbour across `C_b`:
//!
//! ```text
//! before:  S2 far | polyline v0–m–v1 | S2 strip | crease chain | S1
//! after:   S2 far | crease q1–q2 | S1 cap | curve q1–p–q2 | S1 rest
//! ```
//!
//! between the crossings, and the present order outside them. The other
//! operand's two sheets follow the polyline: its edges are split at q1 and
//! q2 and the region's point moves to p.
//!
//! [`seat_across_boundary`] is the mesh primitive alone; the planner
//! (`s451::s451_plan_seat`) gives it the three points and the stage applies
//! it on a copy of the arrangement.

use crate::brep::TriangleSideLabel;
use crate::{InputId, Mesh, TriangleAttribution};
use cad_primitives::Point3;
use std::collections::{BTreeMap, BTreeSet};

/// One Fig. 12 region, after its points were collapsed to one.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SeatInput {
    /// The operand whose crease is crossed.
    pub x: InputId,
    /// The face of `x` the mesh curve runs on (S2).
    pub s2: u32,
    /// Its neighbour across the crease (S1).
    pub s1: u32,
    /// The region's one point.
    pub m: u32,
    /// Its neighbours on the curve — the two successfully optimized bounds.
    pub v0: u32,
    pub v1: u32,
    /// The crossing on `v0`'s side, the continued point, the crossing on
    /// `v1`'s side.
    pub q1: Point3,
    pub p: Point3,
    pub q2: Point3,
}

/// The vertices at q1 and q2 after a seating. A crossing that stands on a
/// vertex the crease already has keeps that vertex; any other is added.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seated {
    pub a1: u32,
    pub a2: u32,
    /// Whether the seating added the vertex.
    pub a1_new: bool,
    pub a2_new: bool,
}

impl Seated {
    /// The vertices the seating appended to the mesh, in index order.
    pub(crate) fn added(&self) -> impl Iterator<Item = u32> {
        [(self.a1, self.a1_new), (self.a2, self.a2_new)]
            .into_iter()
            .filter_map(|(v, new)| new.then_some(v))
    }
}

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
fn key(u: u32, w: u32) -> (u32, u32) {
    if u < w {
        (u, w)
    } else {
        (w, u)
    }
}

/// The sine below which two edges of a polygon count as collinear. The
/// thinnest cap measured is 6e-5 of its chord (P0037); a crossing solved on
/// a straight crease is off the crease's line by roundoff alone.
const COLLINEAR_SIN: f64 = 1e-9;

/// The most triangles the window takes beyond the fans and the first row.
/// The measured windows take one or two; past this the region is not one
/// Fig. 12 arc and is left to §4.5.2.
const MAX_WINDOW_GROWTH: usize = 16;

/// Triangulate the simple polygon `ring`, counter-clockwise about `n`, by
/// clipping ears. `None` when the ring is not counter-clockwise about `n`
/// or has no ear left — a polygon that folds over itself.
///
/// An ear is a convex corner, not collinear, whose triangle holds no other
/// vertex of the ring inside it or on its border. Among the ears the one
/// with the largest smallest sine is clipped first, so a chain of collinear
/// crease vertices is fanned from the vertex opposite it.
pub(crate) fn clip_ears(ring: &[u32], pos: &dyn Fn(u32) -> V3, n: V3) -> Option<Vec<[u32; 3]>> {
    let mut r: Vec<u32> = Vec::with_capacity(ring.len());
    for &v in ring {
        if r.last() != Some(&v) {
            r.push(v);
        }
    }
    if r.len() > 1 && r.first() == r.last() {
        r.pop();
    }
    if r.len() < 3 || r.iter().collect::<BTreeSet<_>>().len() != r.len() {
        return None;
    }
    // Twice the ring's area about `n`, taken from its first vertex so a ring
    // far from the origin does not cancel.
    let o = pos(r[0]);
    let area: f64 = (1..r.len() - 1)
        .map(|i| dot(cross(sub(pos(r[i]), o), sub(pos(r[i + 1]), o)), n))
        .sum();
    if area.is_nan() || area <= 0.0 {
        return None;
    }
    // The sine at `b` of the corner `a, b, c`, signed about `n`.
    let corner = |a: V3, b: V3, c: V3| -> f64 {
        let (e0, e1) = (sub(b, a), sub(c, b));
        let l = norm(e0) * norm(e1);
        if l > 0.0 {
            dot(cross(e0, e1), n) / l
        } else {
            0.0
        }
    };
    let mut out = Vec::with_capacity(r.len() - 2);
    while r.len() > 3 {
        let k = r.len();
        let mut best: Option<(f64, usize)> = None;
        for i in 0..k {
            let (ia, ic) = ((i + k - 1) % k, (i + 1) % k);
            let (a, b, c) = (pos(r[ia]), pos(r[i]), pos(r[ic]));
            let quality = corner(a, b, c).min(corner(b, c, a)).min(corner(c, a, b));
            if quality.is_nan() || quality <= COLLINEAR_SIN {
                continue;
            }
            // No other vertex inside the ear or on its border.
            let blocked = (0..k).any(|j| {
                if j == ia || j == i || j == ic {
                    return false;
                }
                let x = pos(r[j]);
                [(a, b), (b, c), (c, a)].iter().all(|&(s, e)| {
                    let (d, w) = (sub(e, s), sub(x, s));
                    dot(cross(d, w), n) >= -COLLINEAR_SIN * norm(d) * norm(w)
                })
            });
            if blocked {
                continue;
            }
            if best.is_none_or(|(q, _)| quality > q) {
                best = Some((quality, i));
            }
        }
        let (_, i) = best?;
        out.push([r[(i + k - 1) % k], r[i], r[(i + 1) % k]]);
        r.remove(i);
    }
    let (a, b, c) = (pos(r[0]), pos(r[1]), pos(r[2]));
    if corner(a, b, c).min(corner(b, c, a)).min(corner(c, a, b)) <= COLLINEAR_SIN {
        return None;
    }
    out.push([r[0], r[1], r[2]]);
    Some(out)
}

/// Seat the crossings and the continued point of one Fig. 12 region (see the
/// module doc; spec §17.5).
///
/// The window on X — the S2 strip between the polyline and the crease, the
/// S2 fan round `m` on the other side, and S1's triangles under the crease
/// from the edge that holds q1 to the edge that holds q2 — is replaced by
/// five polygons, each triangulated on its own side of the crease:
///
/// | polygon | surface | side label |
/// |---|---|---|
/// | strip, left of q1 | S2 | the strip's |
/// | strip, right of q2 | S2 | the strip's |
/// | far side, down to the crease between q1 and q2 | S2 | the far side's |
/// | cap `q1, p, q2` and the crease between | S1 | the far side's |
/// | S1's first row, less the cap | S1 | S1's |
///
/// The cap takes the far side's label because the two meet across the
/// crease with no sheet of the other operand between them. Every other
/// triangle on a polyline edge — the other operand's — is split at q1 or q2
/// with its attribution, label and bound (the §4.3.4 refinement's split).
///
/// The window is read from the mesh, three ways beyond the fans and the
/// first row:
///
/// - a crossing within roundoff of a crease vertex IS that vertex — the
///   crease is not split there and the strip's polygon on that side may be
///   empty;
/// - a strip that reaches the crease only at an end of the chain is closed
///   through that vertex's S2 triangles up to the crease;
/// - S1's part grows across every edge the arc `q1, p, q2` crosses, so a
///   first row thinner than the arc is deep does not leave `p` outside it.
///
/// `p` must lie in one of S1's triangles of the window; the crease's plane
/// does not say which side of it S1 is on (a square edge has S1 in it).
///
/// `bound(face, triangle)` gives a new triangle's `d(T)`. Nothing is
/// changed unless every check passes; the `Err` names the first that fails.
#[allow(clippy::too_many_arguments)]
pub(crate) fn seat_across_boundary(
    mesh: &mut Mesh,
    attribution: &mut Vec<Option<TriangleAttribution>>,
    side_labels: &mut Vec<TriangleSideLabel>,
    tri_bounds: &mut Vec<f64>,
    bound: &dyn Fn(u32, [Point3; 3]) -> f64,
    input: &SeatInput,
) -> Result<Seated, String> {
    let SeatInput {
        x,
        s2,
        s1,
        m,
        v0,
        v1,
        q1,
        p,
        q2,
    } = *input;
    let nt = mesh.tris.len();
    if attribution.len() != nt || side_labels.len() != nt || tri_bounds.len() != nt {
        return Err("the seating needs the full arrangement's per-triangle arrays".into());
    }
    let nv = mesh.verts.len();
    if [m, v0, v1].iter().any(|&v| v as usize >= nv) || m == v0 || m == v1 || v0 == v1 {
        return Err("the region's point and its two bounds are not three vertices".into());
    }
    let is = |t: usize, face: u32| -> bool {
        attribution[t].is_some_and(|a| a.input == x && a.face == face)
    };
    let old = |v: u32| -> V3 { mesh.verts[v as usize].as_array() };

    // The crease chain between S2 and S1: edges with one triangle of each.
    let mut edge_tris: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (t, tri) in mesh.tris.iter().enumerate() {
        if !(is(t, s2) || is(t, s1)) {
            continue;
        }
        for k in 0..3 {
            edge_tris
                .entry(key(tri[k], tri[(k + 1) % 3]))
                .or_default()
                .push(t);
        }
    }
    let crease: BTreeSet<(u32, u32)> = edge_tris
        .iter()
        .filter(|(_, ts)| {
            ts.len() == 2 && ts.iter().any(|&t| is(t, s2)) && ts.iter().any(|&t| is(t, s1))
        })
        .map(|(&e, _)| e)
        .collect();
    if crease.is_empty() {
        return Err("the two faces share no crease edge in the mesh".into());
    }
    let mut crease_adj: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &(u, w) in &crease {
        crease_adj.entry(u).or_default().push(w);
        crease_adj.entry(w).or_default().push(u);
    }
    if [m, v0, v1].iter().any(|v| crease_adj.contains_key(v)) {
        return Err("the region's point or a bound is a crease vertex".into());
    }

    // Where a crossing stands on the crease chain: inside an edge, at a
    // parameter from the edge's lower-indexed end, or on a vertex the chain
    // already has.
    #[derive(Clone, Copy, PartialEq)]
    enum At {
        Edge((u32, u32), f64),
        Vertex(u32),
    }
    let holds = |q: Point3| -> Result<At, String> {
        let qa = q.as_array();
        let mut best: Option<(f64, (u32, u32), f64)> = None;
        for &(u, w) in &crease {
            let (pu, pw) = (old(u), old(w));
            let d = sub(pw, pu);
            let l2 = dot(d, d);
            if l2.is_nan() || l2 <= 0.0 {
                continue;
            }
            let t = dot(sub(qa, pu), d) / l2;
            let tc = t.clamp(0.0, 1.0);
            let foot = [pu[0] + tc * d[0], pu[1] + tc * d[1], pu[2] + tc * d[2]];
            let dist = norm(sub(qa, foot));
            if best.is_none_or(|(b, _, _)| dist < b) {
                best = Some((dist, (u, w), t));
            }
        }
        let (dist, e, t) = best.ok_or("no crease edge near a crossing")?;
        let len = norm(sub(old(e.1), old(e.0)));
        // A crossing is on the crease's curve; its edge is that curve's
        // chord, so the crossing sits within the chord's sag of it.
        if dist > 0.25 * len {
            return Err("a crossing is not on a crease edge of the mesh".into());
        }
        if t <= COLLINEAR_SIN || t >= 1.0 - COLLINEAR_SIN {
            let c = if t < 0.5 { e.0 } else { e.1 };
            if norm(sub(qa, old(c))) > COLLINEAR_SIN * len {
                return Err("a crossing is off the end of its crease edge".into());
            }
            return Ok(At::Vertex(c));
        }
        Ok(At::Edge(e, t))
    };
    let (at1, at2) = (holds(q1)?, holds(q2)?);

    // x_L, the crease vertices strictly between the crossings, x_R. A
    // crossing on a vertex is its own end of the chain.
    let (x_l, c_mid, x_r): (u32, Vec<u32>, u32) = match (at1, at2) {
        (At::Vertex(a), At::Vertex(b)) if a == b => {
            return Err("the two crossings are one point of the crease".into());
        }
        (At::Edge(e1, t1), At::Edge(e2, t2)) if e1 == e2 => {
            if (t1 - t2).abs() <= COLLINEAR_SIN {
                return Err("the two crossings are one point of the crease".into());
            }
            if t1 < t2 {
                (e1.0, Vec::new(), e1.1)
            } else {
                (e1.1, Vec::new(), e1.0)
            }
        }
        _ => {
            // The shortest crease path from the first crossing to the second,
            // through neither crossing's own edge.
            const MAX_BETWEEN: usize = 16;
            let ends = |at: At| -> Vec<u32> {
                match at {
                    At::Edge(e, _) => vec![e.0, e.1],
                    At::Vertex(c) => vec![c],
                }
            };
            let split = |e: (u32, u32)| -> bool {
                [at1, at2]
                    .iter()
                    .any(|at| matches!(at, At::Edge(x, _) if *x == e))
            };
            let goals = ends(at2);
            let mut found: Option<Vec<u32>> = None;
            for start in ends(at1) {
                let mut prev: BTreeMap<u32, u32> = BTreeMap::new();
                let mut frontier = vec![start];
                let mut seen: BTreeSet<u32> = [start].into_iter().collect();
                let mut hit: Option<u32> = goals.contains(&start).then_some(start);
                let mut depth = 0;
                while hit.is_none() && !frontier.is_empty() && depth < MAX_BETWEEN {
                    depth += 1;
                    let mut next = Vec::new();
                    for &u in &frontier {
                        for &w in crease_adj.get(&u).into_iter().flatten() {
                            if split(key(u, w)) || !seen.insert(w) {
                                continue;
                            }
                            prev.insert(w, u);
                            if goals.contains(&w) {
                                hit = Some(w);
                            }
                            next.push(w);
                        }
                    }
                    frontier = next;
                }
                if let Some(end) = hit {
                    let mut path = vec![end];
                    while let Some(&u) = prev.get(path.last().unwrap_or(&end)) {
                        path.push(u);
                    }
                    path.reverse();
                    if found.as_ref().is_none_or(|f| path.len() < f.len()) {
                        found = Some(path);
                    }
                }
            }
            let mut path = found.ok_or("the crossings are not joined along the crease")?;
            let (first, last) = (path[0], path[path.len() - 1]);
            let other = |e: (u32, u32), v: u32| if e.0 == v { e.1 } else { e.0 };
            let x_l = match at1 {
                At::Edge(e, _) => other(e, first),
                At::Vertex(c) => c,
            };
            let x_r = match at2 {
                At::Edge(e, _) => other(e, last),
                At::Vertex(c) => c,
            };
            if matches!(at2, At::Vertex(_)) {
                path.pop();
            }
            if matches!(at1, At::Vertex(_)) && !path.is_empty() {
                path.remove(0);
            }
            (x_l, path, x_r)
        }
    };
    if x_l == x_r {
        return Err("the crease closes on itself between the crossings".into());
    }
    let mid_set: BTreeSet<u32> = c_mid.iter().copied().collect();
    let chain: Vec<u32> = std::iter::once(x_l)
        .chain(c_mid.iter().copied())
        .chain(std::iter::once(x_r))
        .collect();
    let path_edges: BTreeSet<(u32, u32)> = chain.windows(2).map(|w| key(w[0], w[1])).collect();

    // m's S2 triangles fall in two fans, parted by the polyline's two edges:
    // the strip (it reaches the crease) and the far side.
    let star: Vec<usize> = (0..nt)
        .filter(|&t| is(t, s2) && mesh.tris[t].contains(&m))
        .collect();
    let mut fan_of: BTreeMap<usize, usize> = BTreeMap::new();
    let mut fans: Vec<Vec<usize>> = Vec::new();
    for &seed in &star {
        if fan_of.contains_key(&seed) {
            continue;
        }
        let id = fans.len();
        let mut stack = vec![seed];
        let mut fan = Vec::new();
        fan_of.insert(seed, id);
        while let Some(t) = stack.pop() {
            fan.push(t);
            for &u in &mesh.tris[t] {
                if u == m || u == v0 || u == v1 {
                    continue;
                }
                for &o in &star {
                    if !fan_of.contains_key(&o) && mesh.tris[o].contains(&u) {
                        fan_of.insert(o, id);
                        stack.push(o);
                    }
                }
            }
        }
        fans.push(fan);
    }
    if fans.len() != 2 {
        return Err(format!(
            "the region's point has {} fans on its face (need 2)",
            fans.len()
        ));
    }
    let touches = |fan: &[usize]| -> bool {
        fan.iter()
            .any(|&t| mesh.tris[t].iter().any(|u| crease_adj.contains_key(u)))
    };
    let (strip_fan, far_fan) = match (touches(&fans[0]), touches(&fans[1])) {
        (true, false) => (&fans[0], &fans[1]),
        (false, true) => (&fans[1], &fans[0]),
        _ => return Err("the strip and the far side cannot be told apart".into()),
    };

    // The window.
    #[derive(Clone, Copy, PartialEq)]
    enum Part {
        Strip,
        Far,
        First,
    }
    let mut window: BTreeMap<usize, Part> = BTreeMap::new();
    for &t in far_fan {
        window.insert(t, Part::Far);
    }
    for &t in strip_fan {
        window.insert(t, Part::Strip);
    }
    for (t, tri) in mesh.tris.iter().enumerate() {
        if window.contains_key(&t) || !(is(t, s2) || is(t, s1)) {
            continue;
        }
        let on_path = (0..3).any(|k| path_edges.contains(&key(tri[k], tri[(k + 1) % 3])));
        if on_path || tri.iter().any(|u| mid_set.contains(u)) {
            window.insert(t, if is(t, s2) { Part::Strip } else { Part::First });
        }
    }
    // A strip that reaches the crease only at an end of the chain: its fan
    // and the S2 triangle on the chain's end edge share that vertex and no
    // edge. The S2 triangles round the vertex between the two are the
    // strip's as well.
    for (c, along) in [(x_l, chain[1]), (x_r, chain[chain.len() - 2])] {
        let Some(mut t) = edge_tris
            .get(&key(c, along))
            .and_then(|ts| ts.iter().copied().find(|&t| is(t, s2)))
        else {
            continue;
        };
        let mut from = along;
        let mut gap: Vec<usize> = Vec::new();
        let closes = loop {
            let Some(&w) = mesh.tris[t].iter().find(|&&u| u != c && u != from) else {
                break false;
            };
            let Some(o) = edge_tris
                .get(&key(c, w))
                .and_then(|ts| ts.iter().copied().find(|&o| o != t && is(o, s2)))
            else {
                break false;
            };
            if let Some(&part) = window.get(&o) {
                break part == Part::Strip;
            }
            gap.push(o);
            if gap.len() > MAX_WINDOW_GROWTH {
                break false;
            }
            (from, t) = (w, o);
        };
        if closes {
            for o in gap {
                window.insert(o, Part::Strip);
            }
        }
    }
    // S1's part grows across every edge the arc q1, p, q2 crosses.
    {
        let (qa, pa, qb) = (q1.as_array(), p.as_array(), q2.as_array());
        let mut queue: Vec<usize> = window
            .iter()
            .filter(|&(_, &pt)| pt == Part::First)
            .map(|(&t, _)| t)
            .collect();
        let mut grown = 0;
        while let Some(t) = queue.pop() {
            let tri = mesh.tris[t];
            let n = cross(sub(old(tri[1]), old(tri[0])), sub(old(tri[2]), old(tri[0])));
            for k in 0..3 {
                let (u, w) = (tri[k], tri[(k + 1) % 3]);
                if crease.contains(&key(u, w)) {
                    continue;
                }
                let (pu, pw) = (old(u), old(w));
                let crossed = [(qa, pa), (pa, qb)].iter().any(|&(a, b)| {
                    let side = |s: V3, e: V3, x: V3| dot(cross(sub(e, s), sub(x, s)), n);
                    side(a, b, pu) * side(a, b, pw) < 0.0 && side(pu, pw, a) * side(pu, pw, b) < 0.0
                });
                if !crossed {
                    continue;
                }
                let Some(o) = edge_tris
                    .get(&key(u, w))
                    .and_then(|ts| ts.iter().copied().find(|&o| o != t && is(o, s1)))
                else {
                    continue;
                };
                if window.contains_key(&o) {
                    continue;
                }
                grown += 1;
                if grown > MAX_WINDOW_GROWTH {
                    return Err("the arc on the neighbour crosses too many of its triangles".into());
                }
                window.insert(o, Part::First);
                queue.push(o);
            }
        }
        // The arc ends inside S1's part. Where it does not, p is not in
        // S1's face: it lies on S1's surface on the other side of the
        // crease (across an acute edge the surface runs on past it), or
        // past a seam or S1's far crease. S1's own triangles say so; the
        // crease's plane does not (a square edge has S1 in it).
        let holds_p = window
            .iter()
            .filter(|&(_, &pt)| pt == Part::First)
            .any(|(&t, _)| {
                let [a, b, c] = mesh.tris[t].map(old);
                let n = cross(sub(b, a), sub(c, a));
                [(a, b), (b, c), (c, a)].iter().all(|&(s, e)| {
                    let (d, w) = (sub(e, s), sub(pa, s));
                    dot(cross(d, w), n) >= -COLLINEAR_SIN * norm(d) * norm(w) * norm(n)
                })
            });
        if !holds_p {
            return Err("the continued point is outside the neighbour's triangles".into());
        }
    }
    let label_of = |part: Part| -> Result<TriangleSideLabel, String> {
        let mut it = window
            .iter()
            .filter(|&(_, &pt)| pt == part)
            .map(|(&t, _)| side_labels[t]);
        let first = it.next().ok_or("a part of the window is empty")?;
        if it.any(|l| l != first) {
            return Err("a part of the window carries two side labels".into());
        }
        Ok(first)
    };
    let (strip_label, far_label, first_label) = (
        label_of(Part::Strip)?,
        label_of(Part::Far)?,
        label_of(Part::First)?,
    );
    if strip_label != first_label {
        return Err("the strip and S1's first row are on two sides of the other operand".into());
    }

    // The window's border: one cycle, in the triangles' own winding.
    let mut directed: BTreeMap<(u32, u32), usize> = BTreeMap::new();
    for &t in window.keys() {
        let tri = mesh.tris[t];
        for k in 0..3 {
            if directed.insert((tri[k], tri[(k + 1) % 3]), t).is_some() {
                return Err("the window's triangles lap".into());
            }
        }
    }
    let mut next: BTreeMap<u32, (u32, usize)> = BTreeMap::new();
    for (&(u, w), &t) in &directed {
        if directed.contains_key(&(w, u)) {
            continue;
        }
        if next.insert(u, (w, t)).is_some() {
            return Err("the window is not a disc".into());
        }
    }
    if !next.contains_key(&v0) {
        return Err("a bound is not on the window's border".into());
    }
    // (vertex, the part of the window triangle on the edge leaving it)
    let mut cycle: Vec<(u32, Part)> = Vec::with_capacity(next.len());
    let mut at = v0;
    loop {
        let &(to, t) = next.get(&at).ok_or("the window's border is open")?;
        cycle.push((at, window[&t]));
        at = to;
        if at == v0 {
            break;
        }
        if cycle.len() > next.len() {
            return Err("the window is not a disc".into());
        }
    }
    if cycle.len() != next.len() {
        return Err("the window is not a disc".into());
    }
    let on_border: BTreeSet<u32> = cycle.iter().map(|&(v, _)| v).collect();
    for &t in window.keys() {
        for &u in &mesh.tris[t] {
            if !on_border.contains(&u) && u != m && !mid_set.contains(&u) {
                return Err("the window holds a vertex the seating does not place".into());
            }
        }
    }
    if on_border.contains(&m) || c_mid.iter().any(|c| on_border.contains(c)) {
        return Err(
            "the region's point or a crease vertex between the crossings is on the window's border"
                .into(),
        );
    }
    let index = |v: u32| cycle.iter().position(|&(u, _)| u == v);
    let (Some(i_l), Some(i_r), Some(i_1)) = (index(x_l), index(x_r), index(v1)) else {
        return Err("a bound or a crease end is not on the window's border".into());
    };
    // Canonical order from v0: the strip's left end, x_L, S1's first row,
    // x_R, the strip's right end, v1, the far side.
    let k = cycle.len();
    let (reversed, i_l, i_r, i_1) = if 0 < i_l && i_l < i_r && i_r < i_1 {
        (false, i_l, i_r, i_1)
    } else if 0 < i_1 && i_1 < i_r && i_r < i_l {
        (true, k - i_l, k - i_r, k - i_1)
    } else {
        return Err("the window's border does not run strip, first row, strip, far side".into());
    };
    // `ring[i]` and the part of the edge from `ring[i]` to `ring[i + 1]`.
    let ring: Vec<(u32, Part)> = if reversed {
        (0..k)
            .map(|i| {
                let j = (k - i) % k;
                (cycle[j].0, cycle[(j + k - 1) % k].1)
            })
            .collect()
    } else {
        cycle
    };
    for (i, &(_, part)) in ring.iter().enumerate() {
        let want = if i < i_l || (i_r <= i && i < i_1) {
            Part::Strip
        } else if i < i_r {
            Part::First
        } else {
            Part::Far
        };
        if part != want {
            return Err(
                "the window's border does not run strip, first row, strip, far side".into(),
            );
        }
    }

    // The vertices at the crossings, and positions after the seating. A
    // crossing on a crease vertex keeps that vertex where it is.
    let fresh = u32::try_from(nv).map_err(|_| "vertex count overflows")?;
    let (a1, a1_new) = match at1 {
        At::Vertex(c) => (c, false),
        At::Edge(..) => (fresh, true),
    };
    let (a2, a2_new) = match at2 {
        At::Vertex(c) => (c, false),
        At::Edge(..) => (fresh + u32::from(a1_new), true),
    };
    let placed = |v: u32| -> V3 {
        if v == a1 && a1_new {
            q1.as_array()
        } else if v == a2 && a2_new {
            q2.as_array()
        } else if v == m {
            p.as_array()
        } else {
            old(v)
        }
    };
    // The window's two sides of the crease, as its old triangles face.
    let facing = |parts: &[Part]| -> Result<V3, String> {
        let mut n = [0.0; 3];
        for (&t, pt) in &window {
            if parts.contains(pt) {
                let tri = mesh.tris[t];
                let c = cross(sub(old(tri[1]), old(tri[0])), sub(old(tri[2]), old(tri[0])));
                n = [n[0] + c[0], n[1] + c[1], n[2] + c[2]];
            }
        }
        let l = norm(n);
        if l.is_nan() || l <= 0.0 {
            return Err("a side of the window has no area".into());
        }
        Ok([n[0] / l, n[1] / l, n[2] / l])
    };
    let n2 = facing(&[Part::Strip, Part::Far])?;
    let n1 = facing(&[Part::First])?;

    let verts_of = |from: usize, to: usize| ring[from..to].iter().map(|&(v, _)| v);
    // A crossing on the strip's own crease end leaves that side no polygon.
    let closed = |mut ring: Vec<u32>| -> Vec<u32> {
        ring.dedup();
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        ring
    };
    let mut strip_left: Vec<u32> = verts_of(0, i_l + 1).collect();
    strip_left.push(a1);
    let strip_left = closed(strip_left);
    let mut rest: Vec<u32> = verts_of(i_l, i_r + 1).collect();
    rest.extend([a2, m, a1]);
    let rest = closed(rest);
    let mut strip_right: Vec<u32> = verts_of(i_r, i_1 + 1).collect();
    strip_right.push(a2);
    let strip_right = closed(strip_right);
    let mut far: Vec<u32> = verts_of(i_1, k).collect();
    far.extend([v0, a1]);
    far.extend(c_mid.iter().copied());
    far.push(a2);
    let mut cap: Vec<u32> = vec![a1, m, a2];
    cap.extend(c_mid.iter().rev().copied());
    let mut polygons = [
        (strip_left, s2, strip_label, n2),
        (strip_right, s2, strip_label, n2),
        (far, s2, far_label, n2),
        (cap, s1, far_label, n1),
        (rest, s1, first_label, n1),
    ];
    let mut made: Vec<([u32; 3], u32, TriangleSideLabel)> = Vec::new();
    for (i, (ring, face, label, n)) in polygons.iter_mut().enumerate() {
        // The strip's two polygons (the first two) may be empty.
        if i < 2 && ring.len() < 3 {
            continue;
        }
        if reversed {
            ring.reverse();
        }
        let tris = clip_ears(ring, &placed, *n)
            .ok_or("a polygon of the seating has no triangulation on its side of the crease")?;
        made.extend(tris.into_iter().map(|t| (t, *face, *label)));
    }

    // Apply: every other triangle on a polyline edge is split at q1 or q2;
    // the window is replaced.
    let mut inserts: BTreeMap<(u32, u32), Vec<u32>> = BTreeMap::new();
    inserts.insert(key(v0, m), vec![a1]);
    inserts.insert(key(m, v1), vec![a2]);
    // A crease vertex that takes a crossing joins the other operand's
    // sheets there; a sheet triangle that already has it cannot be split
    // at it.
    //
    // A sheet triangle on BOTH polyline edges is the polygon
    // v0, q1, p, q2, v1 after the seating. Cutting its corner q1, p, q2 off
    // leaves a triangle with no area wherever the arc on S1 is straight (a
    // plane's section of a plane), so the polygon is triangulated as a
    // polygon.
    let mut corner_sheets: BTreeMap<usize, Vec<[u32; 3]>> = BTreeMap::new();
    for (t, tri) in mesh.tris.iter().enumerate() {
        if window.contains_key(&t) {
            continue;
        }
        let on = |e: (u32, u32)| tri.contains(&e.0) && tri.contains(&e.1);
        for (e, a) in [(key(v0, m), a1), (key(m, v1), a2)] {
            if on(e) && tri.contains(&a) {
                return Err(
                    "a crossing's crease vertex is already on the other operand's sheet".into(),
                );
            }
        }
        if !(on(key(v0, m)) && on(key(m, v1))) {
            continue;
        }
        let i = tri.iter().position(|&u| u == m).unwrap_or(0);
        let (x, y) = (tri[(i + 1) % 3], tri[(i + 2) % 3]);
        let crossing = |u: u32| if u == v0 { a1 } else { a2 };
        let ring = [m, crossing(x), x, y, crossing(y)];
        let o = placed(m);
        let mut n = [0.0; 3];
        for w in ring[1..].windows(2) {
            let c = cross(sub(placed(w[0]), o), sub(placed(w[1]), o));
            n = [n[0] + c[0], n[1] + c[1], n[2] + c[2]];
        }
        let l = norm(n);
        let parts = (l.is_finite() && l > 0.0)
            .then(|| clip_ears(&ring, &placed, [n[0] / l, n[1] / l, n[2] / l]))
            .flatten()
            .ok_or("a sheet of the other operand has no area at the seated point")?;
        corner_sheets.insert(t, parts);
    }
    if a1_new {
        mesh.verts.push(q1);
    }
    if a2_new {
        mesh.verts.push(q2);
    }
    mesh.verts[m as usize] = p;
    let old_tris = std::mem::take(&mut mesh.tris);
    let old_attr = std::mem::take(attribution);
    let old_labels = std::mem::take(side_labels);
    let old_bounds = std::mem::take(tri_bounds);
    for (t, tri) in old_tris.iter().enumerate() {
        if window.contains_key(&t) {
            continue;
        }
        let mut parts: Vec<[u32; 3]> = Vec::new();
        match corner_sheets.remove(&t) {
            Some(made) => parts = made,
            None => super::refine::split_triangle(*tri, &inserts, &mut parts),
        }
        for part in parts {
            mesh.tris.push(part);
            attribution.push(old_attr[t]);
            side_labels.push(old_labels[t]);
            tri_bounds.push(old_bounds[t]);
        }
    }
    for (tri, face, label) in made {
        let corners = [
            mesh.verts[tri[0] as usize],
            mesh.verts[tri[1] as usize],
            mesh.verts[tri[2] as usize],
        ];
        mesh.tris.push(tri);
        attribution.push(Some(TriangleAttribution { input: x, face }));
        side_labels.push(label);
        tri_bounds.push(bound(face, corners));
    }
    Ok(Seated {
        a1,
        a2,
        a1_new,
        a2_new,
    })
}

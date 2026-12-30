//! §4.5.1's last step, the mesh primitive (ledger N90; spec
//! `specs/yang_451_optimize_across_boundaries.md` §17.5): seating q1, p, q2
//! of one Fig. 12 region (`refs/text/yang2025_hybrid_boolean.txt:680-689`).
//!
//! The strips here are flat: X's two faces are the half-planes `y > 0` (S2,
//! face 2) and `y < 0` (S1, face 1) of `z = 0`, their crease the x-axis, and
//! the other operand a sheet through the polyline. A flat strip keeps every
//! reading exact — each face's area is conserved by a correct seating — and
//! the primitive reads nothing but the mesh.
//!
//! The rung positions are the measured ones (spec §17.3 Q-a): outside both
//! crossings, one crease vertex serving both bounds from beyond q2, and a
//! crease vertex between the crossings.

use crate::brep::TriangleSideLabel;
use crate::stage4_correct::{clip_ears, seat_across_boundary, SeatInput};
use crate::{InputId, Mesh, TriangleAttribution};
use cad_primitives::Point3;
use std::collections::BTreeMap;

const S2: u32 = 2;
const S1: u32 = 1;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}
fn label(patch: u32) -> TriangleSideLabel {
    TriangleSideLabel {
        cherchi_patch: patch,
        ..TriangleSideLabel::default()
    }
}
const FAR: u32 = 10;
const NEAR: u32 = 11;

struct Strip {
    mesh: Mesh,
    att: Vec<Option<TriangleAttribution>>,
    labels: Vec<TriangleSideLabel>,
    bounds: Vec<f64>,
}

impl Strip {
    fn new(verts: Vec<Point3>) -> Self {
        Self {
            mesh: Mesh {
                verts,
                tris: Vec::new(),
            },
            att: Vec::new(),
            labels: Vec::new(),
            bounds: Vec::new(),
        }
    }
    fn x(&mut self, tri: [u32; 3], face: u32, patch: u32) {
        self.mesh.tris.push(tri);
        self.att.push(Some(TriangleAttribution {
            input: InputId::A,
            face,
        }));
        self.labels.push(label(patch));
        self.bounds.push(0.0);
    }
    /// The other operand's two triangles on the polyline edge `(u, w)`.
    fn sheet(&mut self, u: u32, w: u32, top: u32, bottom: u32) {
        for tri in [[u, w, top], [w, u, bottom]] {
            self.mesh.tris.push(tri);
            self.att.push(Some(TriangleAttribution {
                input: InputId::B,
                face: 0,
            }));
            self.labels.push(label(20));
            self.bounds.push(0.0);
        }
    }
    fn seat(&mut self, input: &SeatInput) -> Result<crate::stage4_correct::Seated, String> {
        seat_across_boundary(
            &mut self.mesh,
            &mut self.att,
            &mut self.labels,
            &mut self.bounds,
            &|_, _| 0.5,
            input,
        )
    }
    /// Signed area about +z of X's triangles on `face`, and whether every
    /// one of them is counter-clockwise.
    fn face_area(&self, face: u32) -> (f64, bool) {
        let (mut sum, mut all_ccw) = (0.0, true);
        for (t, tri) in self.mesh.tris.iter().enumerate() {
            if self.att[t]
                != Some(TriangleAttribution {
                    input: InputId::A,
                    face,
                })
            {
                continue;
            }
            let [a, b, c] = tri.map(|v| self.mesh.verts[v as usize].as_array());
            let area = 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
            sum += area;
            all_ccw &= area > 0.0;
        }
        (sum, all_ccw)
    }
    /// The triangles on the undirected edge `(u, w)`: X's on S2, X's on S1,
    /// the other operand's.
    fn on_edge(&self, u: u32, w: u32) -> (usize, usize, usize) {
        let mut n = (0, 0, 0);
        for (t, tri) in self.mesh.tris.iter().enumerate() {
            if !(tri.contains(&u) && tri.contains(&w)) {
                continue;
            }
            match self.att[t] {
                Some(a) if a.input == InputId::A && a.face == S2 => n.0 += 1,
                Some(a) if a.input == InputId::A => n.1 += 1,
                _ => n.2 += 1,
            }
        }
        n
    }
    /// Every edge of X's triangles has exactly two of them.
    fn x_is_closed_inside(&self, border: &[(u32, u32)]) -> bool {
        let mut count: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for (t, tri) in self.mesh.tris.iter().enumerate() {
            if self.att[t].is_none_or(|a| a.input != InputId::A) {
                continue;
            }
            for k in 0..3 {
                let (u, w) = (tri[k], tri[(k + 1) % 3]);
                *count
                    .entry(if u < w { (u, w) } else { (w, u) })
                    .or_default() += 1;
            }
        }
        count.iter().all(|(&(u, w), &n)| {
            let on_border = border.contains(&(u, w)) || border.contains(&(w, u));
            n == if on_border { 1 } else { 2 }
        })
    }
    fn in_step(&self) -> bool {
        let n = self.mesh.tris.len();
        self.att.len() == n && self.labels.len() == n && self.bounds.len() == n
    }
}

// Vertex indices shared by the strips below.
const CA: u32 = 0;
const CB: u32 = 1;
const V0: u32 = 2;
const M: u32 = 3;
const V1: u32 = 4;
const F: u32 = 5;
const S: u32 = 6;
const YT: u32 = 7;
const YB: u32 = 8;

/// Both rungs outside the crossings; q1 and q2 on the one crease edge.
fn strip_rungs_outside() -> Strip {
    let mut s = Strip::new(vec![
        p(0.0, 0.0, 0.0),  // CA
        p(1.0, 0.0, 0.0),  // CB
        p(0.2, 0.2, 0.0),  // V0
        p(0.5, 0.1, 0.0),  // M
        p(0.8, 0.2, 0.0),  // V1
        p(0.5, 1.0, 0.0),  // F
        p(0.5, -1.0, 0.0), // S
        p(0.5, 0.3, 1.0),  // YT
        p(0.5, 0.3, -1.0), // YB
    ]);
    s.x([CA, M, V0], S2, NEAR);
    s.x([CA, CB, M], S2, NEAR);
    s.x([CB, V1, M], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([CB, CA, S], S1, NEAR);
    s.sheet(V0, M, YT, YB);
    s.sheet(M, V1, YT, YB);
    s
}

fn region() -> SeatInput {
    SeatInput {
        x: InputId::A,
        s2: S2,
        s1: S1,
        m: M,
        v0: V0,
        v1: V1,
        q1: p(0.4, 0.0, 0.0),
        p: p(0.5, -0.05, 0.0),
        q2: p(0.6, 0.0, 0.0),
    }
}

const BORDER: [(u32, u32); 6] = [(V0, CA), (CA, S), (S, CB), (CB, V1), (V1, F), (F, V0)];

/// What every seating must leave: the curve `v0, q1, p, q2, v1` with two
/// triangles of each operand on each edge, the crease through q1 and q2 with
/// no sheet on it, each face's area as it was, nothing folded.
fn assert_seated(s: &Strip, before: (f64, f64), a1: u32, a2: u32, crease: &[u32]) {
    assert!(s.in_step(), "per-triangle arrays in step");
    assert_eq!(s.mesh.verts[a1 as usize], p(0.4, 0.0, 0.0));
    assert_eq!(s.mesh.verts[a2 as usize], p(0.6, 0.0, 0.0));
    assert_eq!(s.mesh.verts[M as usize], p(0.5, -0.05, 0.0));
    // The curve: S2 on both sides outside the crossings, S1 between them.
    assert_eq!(s.on_edge(V0, a1), (2, 0, 2));
    assert_eq!(s.on_edge(a1, M), (0, 2, 2));
    assert_eq!(s.on_edge(M, a2), (0, 2, 2));
    assert_eq!(s.on_edge(a2, V1), (2, 0, 2));
    // The crease: one triangle of each face, no sheet.
    for w in crease.windows(2) {
        assert_eq!(s.on_edge(w[0], w[1]), (1, 1, 0), "crease edge {w:?}");
    }
    let (a2_after, ccw2) = s.face_area(S2);
    let (a1_after, ccw1) = s.face_area(S1);
    assert!(ccw2 && ccw1, "no triangle of X is folded");
    assert!(
        (a2_after - before.0).abs() < 1e-12,
        "S2's area is conserved"
    );
    assert!(
        (a1_after - before.1).abs() < 1e-12,
        "S1's area is conserved"
    );
}

#[test]
fn the_crossings_and_the_point_are_seated_on_one_crease_edge() {
    let mut s = strip_rungs_outside();
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s.seat(&region()).expect("seats");
    assert_seated(
        &s,
        before,
        seated.a1,
        seated.a2,
        &[CA, seated.a1, seated.a2, CB],
    );
    assert!(s.x_is_closed_inside(&BORDER));
    // The cap: S1's triangle q1, p, q2, on the far side's side of the sheet.
    let cap = s
        .mesh
        .tris
        .iter()
        .position(|t| t.contains(&seated.a1) && t.contains(&seated.a2) && t.contains(&M))
        .expect("the cap is one triangle");
    assert_eq!(s.att[cap].map(|a| a.face), Some(S1));
    assert_eq!(s.labels[cap], label(FAR));
    assert_eq!(
        s.bounds[cap], 0.5,
        "a new triangle takes its d(T) from the caller"
    );
    // The other operand's four triangles became eight.
    let sheet = s
        .att
        .iter()
        .filter(|a| a.is_some_and(|a| a.input == InputId::B))
        .count();
    assert_eq!(sheet, 8);
}

#[test]
fn the_same_seating_from_the_other_bound_runs_the_border_backwards() {
    let mut s = strip_rungs_outside();
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let r = region();
    let seated = s
        .seat(&SeatInput {
            v0: V1,
            v1: V0,
            q1: r.q2,
            q2: r.q1,
            ..r
        })
        .expect("seats");
    // a1 stands at the crossing next to V1 here.
    assert_seated(
        &s,
        before,
        seated.a2,
        seated.a1,
        &[CA, seated.a2, seated.a1, CB],
    );
    assert!(s.x_is_closed_inside(&BORDER));
}

/// P0045's shape: one crease vertex serves both bounds and lies beyond q2,
/// so the crease edge that holds the crossings is on no triangle of the
/// region's point.
#[test]
fn a_rung_that_reaches_past_both_crossings_is_seated() {
    let mut s = Strip::new(vec![
        p(0.0, 0.0, 0.0),  // CA
        p(2.0, 0.0, 0.0),  // CB
        p(0.2, 0.2, 0.0),  // V0
        p(0.5, 0.25, 0.0), // M
        p(0.8, 0.3, 0.0),  // V1
        p(0.5, 1.0, 0.0),  // F
        p(1.0, -1.0, 0.0), // S
        p(0.5, 0.3, 1.0),  // YT
        p(0.5, 0.3, -1.0), // YB
    ]);
    s.x([CA, CB, V0], S2, NEAR);
    s.x([V0, CB, M], S2, NEAR);
    s.x([M, CB, V1], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([CB, CA, S], S1, NEAR);
    s.sheet(V0, M, YT, YB);
    s.sheet(M, V1, YT, YB);
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s.seat(&region()).expect("seats");
    assert_seated(
        &s,
        before,
        seated.a1,
        seated.a2,
        &[CA, seated.a1, seated.a2, CB],
    );
    assert!(s.x_is_closed_inside(&BORDER));
}

/// A crease vertex between the crossings stays on the crease — the far side
/// and the cap share it — and leaves S1's side of the curve.
#[test]
fn a_crease_vertex_between_the_crossings_stays_on_the_crease() {
    const C: u32 = 9;
    let mut s = strip_rungs_outside();
    s.mesh.verts.push(p(0.5, 0.0, 0.0)); // C
    s.mesh.tris.clear();
    s.att.clear();
    s.labels.clear();
    s.bounds.clear();
    s.x([CA, M, V0], S2, NEAR);
    s.x([CA, C, M], S2, NEAR);
    s.x([C, CB, M], S2, NEAR);
    s.x([CB, V1, M], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([C, CA, S], S1, NEAR);
    s.x([CB, C, S], S1, NEAR);
    s.sheet(V0, M, YT, YB);
    s.sheet(M, V1, YT, YB);
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s.seat(&region()).expect("seats");
    assert_seated(
        &s,
        before,
        seated.a1,
        seated.a2,
        &[CA, seated.a1, C, seated.a2, CB],
    );
    assert!(s.x_is_closed_inside(&BORDER));
    // C is on the far side and the cap only.
    for (t, tri) in s.mesh.tris.iter().enumerate() {
        if tri.contains(&C) {
            assert_eq!(s.labels[t], label(FAR), "triangle {tri:?} on C");
        }
    }
}

/// The curve after a seating whose crossings may stand on crease vertices:
/// two triangles of the other operand on each of its four edges, S1 between
/// the crossings, each face's area as it was, nothing folded.
fn assert_curve(s: &Strip, before: (f64, f64), a1: u32, a2: u32, crease: &[u32]) {
    assert!(s.in_step(), "per-triangle arrays in step");
    assert_eq!(s.mesh.verts[M as usize], p(0.5, -0.05, 0.0));
    assert_eq!(s.on_edge(V0, a1).2, 2);
    assert_eq!(s.on_edge(a1, M), (0, 2, 2));
    assert_eq!(s.on_edge(M, a2), (0, 2, 2));
    assert_eq!(s.on_edge(a2, V1).2, 2);
    for w in crease.windows(2) {
        assert_eq!(s.on_edge(w[0], w[1]), (1, 1, 0), "crease edge {w:?}");
    }
    let (a2_after, ccw2) = s.face_area(S2);
    let (a1_after, ccw1) = s.face_area(S1);
    assert!(ccw2 && ccw1, "no triangle of X is folded");
    assert!(
        (a2_after - before.0).abs() < 1e-12,
        "S2's area is conserved"
    );
    assert!(
        (a1_after - before.1).abs() < 1e-12,
        "S1's area is conserved"
    );
}

/// A crossing within roundoff of a crease vertex is that vertex: the crease
/// is not split there, the strip has no polygon on that side, and the curve
/// runs along the mesh edge from the bound to the vertex.
#[test]
fn a_crossing_on_a_crease_vertex_takes_the_vertex() {
    let mut s = strip_rungs_outside();
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let verts = s.mesh.verts.len();
    let seated = s
        .seat(&SeatInput {
            q1: p(0.0, 1e-17, 0.0),
            ..region()
        })
        .expect("seats");
    assert_eq!((seated.a1, seated.a1_new, seated.a2_new), (CA, false, true));
    assert_eq!(seated.added().collect::<Vec<_>>(), vec![seated.a2]);
    assert_eq!(s.mesh.verts.len(), verts + 1);
    assert_eq!(s.mesh.verts[CA as usize], p(0.0, 0.0, 0.0), "CA stays");
    assert_eq!(s.mesh.verts[seated.a2 as usize], p(0.6, 0.0, 0.0));
    assert_curve(&s, before, CA, seated.a2, &[CA, seated.a2, CB]);
    // V0–CA was the strip's border; the far side now ends on it.
    assert_eq!(s.on_edge(V0, CA), (1, 0, 2));
    assert_eq!(s.on_edge(seated.a2, V1), (2, 0, 2));
    assert!(s.x_is_closed_inside(&BORDER));
}

/// P0007's and P0037's shape: both crossings are crease vertices with one
/// crease vertex between them. Nothing is added; the strip's fan becomes the
/// far side and the cap.
#[test]
fn two_crossings_on_crease_vertices_add_no_vertex() {
    const QA: u32 = 9;
    const QB: u32 = 10;
    const C: u32 = 11;
    let mut s = strip_rungs_outside();
    s.mesh
        .verts
        .extend([p(0.4, 0.0, 0.0), p(0.6, 0.0, 0.0), p(0.5, 0.0, 0.0)]);
    s.mesh.tris.clear();
    s.att.clear();
    s.labels.clear();
    s.bounds.clear();
    s.x([CA, QA, V0], S2, NEAR);
    s.x([QA, M, V0], S2, NEAR);
    s.x([QA, C, M], S2, NEAR);
    s.x([C, QB, M], S2, NEAR);
    s.x([QB, V1, M], S2, NEAR);
    s.x([QB, CB, V1], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([QA, CA, S], S1, NEAR);
    s.x([C, QA, S], S1, NEAR);
    s.x([QB, C, S], S1, NEAR);
    s.x([CB, QB, S], S1, NEAR);
    s.sheet(V0, M, YT, YB);
    s.sheet(M, V1, YT, YB);
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let verts = s.mesh.verts.len();
    let seated = s.seat(&region()).expect("seats");
    assert_eq!((seated.a1, seated.a2), (QA, QB));
    assert_eq!(seated.added().count(), 0);
    assert_eq!(s.mesh.verts.len(), verts);
    assert_seated(&s, before, QA, QB, &[CA, QA, C, QB, CB]);
    assert!(s.x_is_closed_inside(&BORDER));
    // C is on the far side and the cap only.
    for (t, tri) in s.mesh.tris.iter().enumerate() {
        if tri.contains(&C) {
            assert_eq!(s.labels[t], label(FAR), "triangle {tri:?} on C");
        }
    }
}

/// P0037's shape: the crease dips between two crossings that are crease
/// vertices, the arc on S1 is a straight line through them, and the other
/// operand has ONE triangle on both polyline edges. Cut at the crossings,
/// that triangle's corner q1, p, q2 has no area; the sheet is triangulated
/// as the polygon v0, q1, p, q2, v1 instead.
#[test]
fn a_sheet_triangle_on_both_polyline_edges_keeps_its_area_on_a_straight_arc() {
    const QA: u32 = 9;
    const QB: u32 = 10;
    const C: u32 = 11;
    let mut s = Strip::new(vec![
        p(0.0, 0.0, 0.0),  // CA
        p(1.0, 0.0, 0.0),  // CB
        p(0.2, 0.2, 0.0),  // V0
        p(0.5, 0.3, 0.0),  // M
        p(0.8, 0.2, 0.0),  // V1
        p(0.5, 1.0, 0.0),  // F
        p(0.5, -1.0, 0.0), // S
        p(0.5, 0.3, 1.0),  // YT
        p(0.5, 0.3, -1.0), // YB (unused: the lower sheet is one triangle)
        p(0.4, 0.0, 0.0),  // QA
        p(0.6, 0.0, 0.0),  // QB
        p(0.5, 0.1, 0.0),  // C: the crease dips into S2 here
    ]);
    s.x([CA, QA, V0], S2, NEAR);
    s.x([QA, M, V0], S2, NEAR);
    s.x([QA, C, M], S2, NEAR);
    s.x([C, QB, M], S2, NEAR);
    s.x([QB, V1, M], S2, NEAR);
    s.x([QB, CB, V1], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([QA, CA, S], S1, NEAR);
    s.x([C, QA, S], S1, NEAR);
    s.x([QB, C, S], S1, NEAR);
    s.x([CB, QB, S], S1, NEAR);
    for tri in [[V0, M, YT], [M, V1, YT], [V1, M, V0]] {
        s.mesh.tris.push(tri);
        s.att.push(Some(TriangleAttribution {
            input: InputId::B,
            face: 0,
        }));
        s.labels.push(label(20));
        s.bounds.push(0.0);
    }
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s
        .seat(&SeatInput {
            p: p(0.5, 0.0, 0.0),
            ..region()
        })
        .expect("seats");
    assert_eq!((seated.a1, seated.a2), (QA, QB));
    assert!(s.in_step());
    assert_eq!(s.on_edge(V0, QA), (2, 0, 2));
    assert_eq!(s.on_edge(QA, M), (0, 2, 2));
    assert_eq!(s.on_edge(M, QB), (0, 2, 2));
    assert_eq!(s.on_edge(QB, V1), (2, 0, 2));
    let (a2_after, ccw2) = s.face_area(S2);
    let (a1_after, ccw1) = s.face_area(S1);
    assert!(ccw2 && ccw1, "no triangle of X is folded");
    assert!((a2_after - before.0).abs() < 1e-12);
    assert!((a1_after - before.1).abs() < 1e-12);
    for tri in &s.mesh.tris {
        let [a, b, c] = tri.map(|v| s.mesh.verts[v as usize].as_array());
        let (u, w) = (
            [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
            [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
        );
        let n = [
            u[1] * w[2] - u[2] * w[1],
            u[2] * w[0] - u[0] * w[2],
            u[0] * w[1] - u[1] * w[0],
        ];
        let area = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        assert!(area > 1e-6, "triangle {tri:?} has no area");
    }
    // The lower sheet: three triangles of the polygon V0, QA, M, QB, V1.
    let lower = s
        .mesh
        .tris
        .iter()
        .zip(&s.att)
        .filter(|(tri, a)| a.is_some_and(|a| a.input == InputId::B) && !tri.contains(&YT))
        .count();
    assert_eq!(lower, 3);
}

/// R0032's shape (spec §19): the strip's fan reaches the crease at the
/// chain's end vertex only, and another S2 triangle lies between it and the
/// triangle on the crease edge. The window is closed through that vertex.
#[test]
fn a_strip_that_reaches_the_crease_at_a_vertex_is_closed_through_it() {
    const G: u32 = 9;
    let mut s = Strip::new(vec![
        p(0.0, 0.0, 0.0),  // CA
        p(1.0, 0.0, 0.0),  // CB
        p(0.1, 0.3, 0.0),  // V0
        p(0.4, 0.25, 0.0), // M
        p(0.7, 0.3, 0.0),  // V1
        p(0.4, 1.0, 0.0),  // F
        p(0.5, -1.0, 0.0), // S
        p(0.5, 0.3, 1.0),  // YT
        p(0.5, 0.3, -1.0), // YB
        p(0.8, 0.1, 0.0),  // G
    ]);
    s.x([CA, M, V0], S2, NEAR);
    s.x([CA, V1, M], S2, NEAR);
    s.x([CA, G, V1], S2, NEAR);
    s.x([CA, CB, G], S2, NEAR);
    s.x([V0, M, F], S2, FAR);
    s.x([M, V1, F], S2, FAR);
    s.x([CB, CA, S], S1, NEAR);
    s.sheet(V0, M, YT, YB);
    s.sheet(M, V1, YT, YB);
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s.seat(&region()).expect("seats");
    assert_seated(
        &s,
        before,
        seated.a1,
        seated.a2,
        &[CA, seated.a1, seated.a2, CB],
    );
    assert!(s.x_is_closed_inside(&[
        (V0, CA),
        (CA, S),
        (S, CB),
        (CB, G),
        (G, V1),
        (V1, F),
        (F, V0)
    ]));
}

/// R0032's other shape: S1's triangle under the crease is a sliver and the
/// continued point lies beyond it. S1's part of the window grows across the
/// edge the arc crosses.
#[test]
fn a_first_row_thinner_than_the_arc_is_deep_grows_across_the_edge_it_crosses() {
    const D: u32 = 9;
    let mut s = strip_rungs_outside();
    s.mesh.verts[S as usize] = p(0.9, -0.02, 0.0);
    s.mesh.verts.push(p(0.5, -1.0, 0.0)); // D
    s.x([CA, D, S], S1, NEAR);
    let before = (s.face_area(S2).0, s.face_area(S1).0);
    let seated = s.seat(&region()).expect("seats");
    assert_seated(
        &s,
        before,
        seated.a1,
        seated.a2,
        &[CA, seated.a1, seated.a2, CB],
    );
    assert!(s.x_is_closed_inside(&[
        (V0, CA),
        (CA, D),
        (D, S),
        (S, CB),
        (CB, V1),
        (V1, F),
        (F, V0)
    ]));
    // The sliver alone does not hold p: without the neighbour there is no
    // window for the arc.
    let mut thin = strip_rungs_outside();
    thin.mesh.verts[S as usize] = p(0.9, -0.02, 0.0);
    let mesh = thin.mesh.clone();
    let err = thin.seat(&region()).unwrap_err();
    assert!(err.contains("outside the neighbour's triangles"), "{err}");
    assert_eq!(thin.mesh, mesh);
}

/// P0049's shape: the face is one triangle deep on both sides of the curve,
/// so both fans of the region's point reach the crease.
#[test]
fn a_far_side_that_reaches_the_crease_is_declined() {
    let mut s = strip_rungs_outside();
    // The far apex becomes a crease vertex: an S1 triangle on (V1, F)'s far
    // vertex makes F–CB a crease edge.
    s.x([CB, F, V1], S2, FAR);
    s.x([F, CB, S], S1, NEAR);
    let mesh = s.mesh.clone();
    let err = s.seat(&region()).unwrap_err();
    assert!(err.contains("cannot be told apart"), "{err}");
    assert_eq!(s.mesh, mesh);
}

#[test]
fn a_strip_and_first_row_on_two_sides_of_the_sheet_are_declined() {
    let mut s = strip_rungs_outside();
    let first_row = s
        .att
        .iter()
        .position(|a| a.is_some_and(|a| a.input == InputId::A && a.face == S1))
        .expect("S1's triangle");
    s.labels[first_row] = label(FAR);
    let err = s.seat(&region()).unwrap_err();
    assert!(err.contains("two sides of the other operand"), "{err}");
}

/// P0045's shape (spec §19): across an acute edge the continued point lies
/// on S1's surface beyond the crease, where S1's face is not.
#[test]
fn a_point_that_stays_above_the_crease_has_no_cap_and_is_declined() {
    // p on S2's side: the cap q1, p, q2 would be clockwise on S1.
    let mut s = strip_rungs_outside();
    let mesh = s.mesh.clone();
    let err = s
        .seat(&SeatInput {
            p: p(0.5, 0.05, 0.0),
            ..region()
        })
        .unwrap_err();
    assert!(err.contains("outside the neighbour's triangles"), "{err}");
    assert_eq!(s.mesh, mesh, "nothing is changed by a declined seating");
}

fn flat(points: &[(f64, f64)]) -> impl Fn(u32) -> [f64; 3] + '_ {
    |v| [points[v as usize].0, points[v as usize].1, 0.0]
}
const UP: [f64; 3] = [0.0, 0.0, 1.0];

#[test]
fn clip_ears_fans_a_collinear_chain_from_the_vertex_opposite() {
    // Three collinear points on the bottom edge: no triangle may be flat.
    let pts = [(0.0, 0.0), (0.4, 0.0), (0.6, 0.0), (1.0, 0.0), (0.5, 1.0)];
    let tris = clip_ears(&[0, 1, 2, 3, 4], &flat(&pts), UP).expect("triangulates");
    assert_eq!(tris.len(), 3);
    assert!(tris.iter().all(|t| t.contains(&4)), "{tris:?}");
}

#[test]
fn clip_ears_triangulates_a_notched_polygon_without_covering_the_notch() {
    // S1's first row less a thin cap: the notch 1, 2, 3 dips 0.05 below the
    // top edge.
    let pts = [
        (0.0, 0.0),
        (0.4, 0.0),
        (0.5, -0.05),
        (0.6, 0.0),
        (1.0, 0.0),
        (0.5, -1.0),
    ];
    // Counter-clockwise: along the bottom, back along the top through the notch.
    let ring = [0, 5, 4, 3, 2, 1];
    let tris = clip_ears(&ring, &flat(&pts), UP).expect("triangulates");
    let area: f64 = tris
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|v| pts[v as usize]);
            0.5 * ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0))
        })
        .sum();
    assert_eq!(tris.len(), 4);
    assert!((area - (0.5 - 0.005)).abs() < 1e-15, "{area}");
}

#[test]
fn clip_ears_refuses_a_clockwise_ring_and_a_repeated_vertex() {
    let pts = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    assert!(clip_ears(&[0, 1, 2, 3], &flat(&pts), UP).is_some());
    assert!(clip_ears(&[3, 2, 1, 0], &flat(&pts), UP).is_none());
    assert!(clip_ears(&[0, 1, 2, 1, 3], &flat(&pts), UP).is_none());
}

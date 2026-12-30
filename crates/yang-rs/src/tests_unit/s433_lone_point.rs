//! Yang §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:540-548`): a curve
//! the optimization reduced to one point is "either a tangent point or a
//! point on a small loop", and a point where the normals are not parallel
//! is "a seed to find the whole loop". `loop_seed::arc_from_lone_point` is
//! that tracing, inside the two faces; ledger N91.

use crate::stage4_boundary_curve::CreaseIndex;
use crate::stage4_correct::loop_seed::{arc_from_lone_point, FaceDomain};
use crate::tests_unit::{rj_box, rj_cylinder};
use crate::{BRep, Surface};

const BAND: f64 = 1e-7;

fn domain(brep: &BRep, face: u32) -> FaceDomain<'_> {
    let creases = CreaseIndex::build(brep);
    FaceDomain::new(brep, face, &creases.faces[face as usize], BAND).expect("the face has a mesh")
}

/// The face of `brep` on a cylinder (its lateral).
fn lateral_face(brep: &BRep) -> u32 {
    brep.faces()
        .iter()
        .position(|f| matches!(f.surface, Surface::Cylinder { .. }))
        .expect("a lateral") as u32
}

/// The face of `brep` on the plane `n · x = h`.
fn plane_face(brep: &BRep, n: [f64; 3], h: f64) -> u32 {
    brep.faces()
        .iter()
        .position(|f| match f.surface {
            // `Plane` is `n · x + d = 0`.
            Surface::Plane { normal, d } => {
                let m = normal.as_array();
                let s = m[0] * n[0] + m[1] * n[1] + m[2] * n[2];
                (s.abs() - 1.0).abs() < 1e-12 && (d * s + h).abs() < 1e-12
            }
            _ => false,
        })
        .expect("the box has that face") as u32
}

/// The box whose top face is the rectangle `[-2, 2] × [-0.5, 0.98]` of
/// `z = 0`, and the unit cylinder about z between `z = -1` and `z = 1`: the
/// unit circle leaves the rectangle across `y = 0.98` at 78.52° and 101.48°
/// and across `y = -0.5` at -30° and 210°.
fn operands() -> (BRep, BRep) {
    (
        rj_box([-2.0, -0.5, -1.0], [2.0, 0.98, 0.0]),
        rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0),
    )
}

#[test]
fn a_face_holds_the_points_of_its_surface_inside_its_edges() {
    let (a, b) = operands();
    let top = domain(&a, plane_face(&a, [0.0, 0.0, 1.0], 0.0));
    assert!(top.holds([0.3, 0.3, 0.0], BAND));
    assert!(
        !top.holds([0.0, 0.98, 0.0], BAND),
        "a point of the edge is not inside"
    );
    assert!(top.holds([0.0, 0.98 - 1e-6, 0.0], BAND));
    assert!(!top.holds([0.0, 0.99, 0.0], BAND), "beyond the top edge");
    assert!(!top.holds([2.5, 0.0, 0.0], BAND));
    // The cylinder's lateral: a point of the surface between two mesh
    // vertices is off the chord mesh by its sagitta and still inside.
    let lateral = domain(&b, lateral_face(&b));
    let t = 0.2_f64;
    assert!(lateral.holds([t.cos(), t.sin(), 0.5], BAND));
    assert!(
        !lateral.holds([t.cos(), t.sin(), 1.01], BAND),
        "beyond the rim"
    );
    assert!(!lateral.holds([t.cos(), t.sin(), -1.01], BAND));
}

#[test]
fn the_curve_is_followed_from_a_point_on_a_face_edge_to_the_next_edge() {
    let (a, b) = operands();
    let top = domain(&a, plane_face(&a, [0.0, 0.0, 1.0], 0.0));
    let lateral = domain(&b, lateral_face(&b));
    // Where the circle crosses y = 0.98, on the +x side.
    let x = [(1.0f64 - 0.98 * 0.98).sqrt(), 0.98, 0.0];
    let arc = arc_from_lone_point(&top, &lateral, x, BAND, &[])
        .expect("the plane and the cylinder cross here");
    // One way the curve leaves the rectangle at once; the other it runs to
    // y = -0.5 at -30°. The length is the sum of the steps' chords, a
    // little under the arc.
    let want = 0.98f64.asin() + 30f64.to_radians();
    let (long, short) = (
        arc[0].length.max(arc[1].length),
        arc[0].length.min(arc[1].length),
    );
    assert!(long <= want && want - long < 1e-3, "{long} against {want}");
    assert!(short < 1e-6, "{short}");
}

#[test]
fn a_way_that_meets_a_curve_the_mesh_holds_stops_there() {
    // The same crossing, with the mesh holding the circle's point at 0°:
    // the way down from 78.52° ends there and says so (the paper's
    // redundant point, `:502-506`).
    let (a, b) = operands();
    let top = domain(&a, plane_face(&a, [0.0, 0.0, 1.0], 0.0));
    let lateral = domain(&b, lateral_face(&b));
    let x = [(1.0f64 - 0.98 * 0.98).sqrt(), 0.98, 0.0];
    let arc = arc_from_lone_point(&top, &lateral, x, BAND, &[[1.0, 0.0, 0.0]])
        .expect("the plane and the cylinder cross here");
    let (down, up) = if arc[0].length > arc[1].length {
        (arc[0], arc[1])
    } else {
        (arc[1], arc[0])
    };
    assert!(down.reached_mesh && !up.reached_mesh, "{arc:?}");
    let want = 0.98f64.asin();
    assert!(
        (down.length - want).abs() < 0.2,
        "{} against {want}",
        down.length
    );
    // A held point off the curve is not met.
    let arc = arc_from_lone_point(&top, &lateral, x, BAND, &[[0.9, 0.0, 0.0]])
        .expect("the plane and the cylinder cross here");
    assert!(!arc[0].reached_mesh && !arc[1].reached_mesh, "{arc:?}");
}

#[test]
fn a_closed_curve_inside_both_faces_is_followed_once_round() {
    // The unit circle of z = 0.5 lies wholly inside the lateral and inside a
    // wide box's top face: from any point of it the curve runs on both ways
    // (to the step cap, a lower bound).
    let a = rj_box([-2.0, -2.0, -1.0], [2.0, 2.0, 0.5]);
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0);
    let top = domain(&a, plane_face(&a, [0.0, 0.0, 1.0], 0.5));
    let lateral = domain(&b, lateral_face(&b));
    let arc = arc_from_lone_point(&top, &lateral, [1.0, 0.0, 0.5], BAND, &[])
        .expect("the plane and the cylinder cross here");
    // Once round, a little under 2π (short by at most the last step, which
    // closes the loop); the other way is the same loop.
    let round = 2.0 * std::f64::consts::PI;
    assert!(
        arc[0].length <= round && round - arc[0].length < 0.1,
        "{arc:?}"
    );
    assert_eq!(arc[0], arc[1]);
    assert!(!arc[0].reached_mesh);
}

#[test]
fn a_tangent_contact_has_no_curve_to_follow() {
    // The box face x = 1 touches the unit cylinder along a ruling: the
    // normals are parallel there, §4.3.3's other case.
    let a = rj_box([1.0, -1.0, -1.0], [2.0, 1.0, 1.0]);
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0);
    let side = domain(&a, plane_face(&a, [1.0, 0.0, 0.0], 1.0));
    let lateral = domain(&b, lateral_face(&b));
    assert!(arc_from_lone_point(&side, &lateral, [1.0, 0.0, 0.0], BAND, &[]).is_none());
}

#[test]
fn a_curve_that_only_touches_a_corner_of_a_face_has_no_arc_inside() {
    // The rectangle's corner (2, 0.98) on a cylinder of radius |(2, 0.98)|:
    // the circle passes through the corner and is outside the rectangle on
    // both sides of it.
    let (a, _) = operands();
    let r = (4.0f64 + 0.98 * 0.98).sqrt();
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], r, 2.0);
    let top = domain(&a, plane_face(&a, [0.0, 0.0, 1.0], 0.0));
    let lateral = domain(&b, lateral_face(&b));
    let arc = arc_from_lone_point(&top, &lateral, [2.0, 0.98, 0.0], BAND, &[])
        .expect("the surfaces cross");
    assert!(arc[0].length < 1e-6 && arc[1].length < 1e-6, "{arc:?}");
}

/// The cylinder's cap at `z = 1`.
fn cap_face(brep: &BRep) -> u32 {
    plane_face(brep, [0.0, 0.0, 1.0], 1.0)
}

#[test]
fn a_cap_ends_at_its_rim_and_not_at_the_chords_of_its_mesh() {
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0);
    let cap = domain(&b, cap_face(&b));
    // Midway between two rim vertices the chord is a sagitta inside the rim.
    let mesh = b.as_mesh();
    let rim: Vec<[f64; 3]> = mesh
        .verts
        .iter()
        .map(|p| p.as_array())
        .filter(|p| (p[2] - 1.0).abs() < 1e-12 && (p[0].hypot(p[1]) - 1.0).abs() < 1e-9)
        .collect();
    let (p0, p1) = rim
        .iter()
        .flat_map(|a| rim.iter().map(move |b| (*a, *b)))
        .filter(|(a, b)| a != b)
        .min_by(|x, y| {
            let d = |(a, b): &([f64; 3], [f64; 3])| (a[0] - b[0]).hypot(a[1] - b[1]);
            d(x).total_cmp(&d(y))
        })
        .expect("two rim vertices");
    let mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
    let r_chord = mid[0].hypot(mid[1]);
    assert!(
        r_chord < 1.0 - 1e-4,
        "the chord is inside the rim: {r_chord}"
    );
    let at = |r: f64| [mid[0] / r_chord * r, mid[1] / r_chord * r, 1.0];
    assert!(
        cap.holds(at(0.5 * (r_chord + 1.0)), BAND),
        "between chord and rim"
    );
    assert!(cap.holds(at(1.0 - 1e-6), BAND));
    assert!(!cap.holds(at(1.0 + 1e-6), BAND), "beyond the rim");
    assert!(cap.holds(at(r_chord - 1e-3), BAND));
}

#[test]
fn a_lateral_ends_at_its_rim_plane() {
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0);
    let lateral = domain(&b, lateral_face(&b));
    let t = 0.37_f64;
    assert!(lateral.holds([t.cos(), t.sin(), 1.0 - 1e-6], BAND));
    assert!(!lateral.holds([t.cos(), t.sin(), 1.0 + 1e-6], BAND));
    assert!(
        !lateral.holds([t.cos(), t.sin(), 1.0], BAND),
        "on the rim is not inside"
    );
}

#[test]
fn a_plate_ends_at_its_hole_and_not_at_the_chords_of_its_mesh() {
    // A plate cap with a through-hole of radius 0.3 at the origin: the
    // hole's chords lie inside the hole circle, so the cap's mesh covers
    // the lens between each chord and the hole's rim, which is not plate.
    let hr = 0.3_f64;
    let plate = crate::tests_unit::two_cyl_brep(0.0, 0.0, hr);
    let top = plane_face(&plate, [0.0, 0.0, 1.0], 0.23);
    let cap = domain(&plate, top);
    let mesh = plate.as_mesh();
    let rim: Vec<[f64; 3]> = mesh
        .verts
        .iter()
        .map(|p| p.as_array())
        .filter(|p| (p[2] - 0.23).abs() < 1e-12 && (p[0].hypot(p[1]) - hr).abs() < 1e-9)
        .collect();
    let (p0, p1) = rim
        .iter()
        .flat_map(|a| rim.iter().map(move |b| (*a, *b)))
        .filter(|(a, b)| a != b)
        .min_by(|x, y| {
            let d = |(a, b): &([f64; 3], [f64; 3])| (a[0] - b[0]).hypot(a[1] - b[1]);
            d(x).total_cmp(&d(y))
        })
        .expect("two hole-rim vertices");
    let mid = [(p0[0] + p1[0]) / 2.0, (p0[1] + p1[1]) / 2.0];
    let r_chord = mid[0].hypot(mid[1]);
    assert!(
        r_chord < hr - 1e-4,
        "the chord is inside the hole: {r_chord}"
    );
    let at = |r: f64| [mid[0] / r_chord * r, mid[1] / r_chord * r, 0.23];
    assert!(
        !cap.holds(at(0.5 * (r_chord + hr)), BAND),
        "between chord and rim: the hole"
    );
    assert!(!cap.holds(at(hr - 1e-6), BAND));
    assert!(cap.holds(at(hr + 1e-6), BAND), "past the rim: plate");
    assert!(!cap.holds(at(r_chord - 1e-3), BAND));
}

#[test]
fn a_thin_arc_under_a_cap_chord_is_followed() {
    // A plane that cuts the cap in a chord 1e-3 inside the rim — far inside
    // the cap mesh's sagitta at Stage-1 density. From one end of that chord
    // (a point of the rim) the line runs to the other end.
    let b = rj_cylinder([0.0, 0.0, -1.0], [0.0, 0.0, 1.0], 1.0, 2.0);
    let x0 = 1.0 - 1e-3;
    let a = rj_box([x0, -2.0, 0.0], [3.0, 2.0, 2.0]);
    let cap = domain(&b, cap_face(&b));
    let wall = domain(&a, plane_face(&a, [1.0, 0.0, 0.0], x0));
    let half = (1.0f64 - x0 * x0).sqrt();
    let arc = arc_from_lone_point(&wall, &cap, [x0, -half, 1.0], BAND, &[])
        .expect("the wall and the cap cross");
    let (long, short) = (
        arc[0].length.max(arc[1].length),
        arc[0].length.min(arc[1].length),
    );
    assert!(
        (long - 2.0 * half).abs() < 1e-5,
        "{long} against {}",
        2.0 * half
    );
    assert!(short < 1e-6, "{short}");
}

// ── which curves the removals reduced to one point ─────────────────────────

use crate::stage4_correct::loop_seed::{pair_curves, reduced_to_a_point};
use crate::{InputId, Mesh, TriangleAttribution};
use cad_primitives::Point3;

fn att(input: InputId, face: u32) -> Option<TriangleAttribution> {
    Some(TriangleAttribution { input, face })
}

/// A's face 0 in `z = 0` and B's face 1 in `y = 0` meeting along the x axis
/// at the points 0, 1, 2 (`x = 0, 1, 2`), and far away at 7, 8 (`x = 10, 11`).
fn two_runs() -> (Mesh, Vec<Option<TriangleAttribution>>) {
    let p = Point3::new;
    let verts = vec![
        p(0.0, 0.0, 0.0),
        p(1.0, 0.0, 0.0),
        p(2.0, 0.0, 0.0),
        p(0.5, 1.0, 0.0),  // 3: A
        p(1.5, 1.0, 0.0),  // 4: A
        p(0.5, 0.0, 1.0),  // 5: B
        p(1.5, 0.0, 1.0),  // 6: B
        p(10.0, 0.0, 0.0), // 7
        p(11.0, 0.0, 0.0), // 8
        p(10.5, 1.0, 0.0), // 9: A
        p(10.5, 0.0, 1.0), // 10: B
    ];
    let tris = vec![
        [0, 1, 3],
        [1, 2, 4],
        [0, 1, 5],
        [1, 2, 6],
        [7, 8, 9],
        [7, 8, 10],
    ];
    let attribution = vec![
        att(InputId::A, 0),
        att(InputId::A, 0),
        att(InputId::B, 1),
        att(InputId::B, 1),
        att(InputId::A, 0),
        att(InputId::B, 1),
    ];
    (Mesh { verts, tris }, attribution)
}

#[test]
fn the_mesh_holds_one_curve_per_connected_run_of_a_face_pair() {
    let (mesh, attribution) = two_runs();
    let curves = pair_curves(&mesh, &attribution);
    assert_eq!(curves.len(), 2);
    let ids = |k: usize| curves[k].points.iter().map(|&(v, _)| v).collect::<Vec<_>>();
    assert_eq!((curves[0].fa, curves[0].fb, ids(0)), (0, 1, vec![0, 1, 2]));
    assert_eq!((curves[1].fa, curves[1].fb, ids(1)), (0, 1, vec![7, 8]));
    // Nothing removed: nothing reduced.
    assert!(reduced_to_a_point(&curves, &mesh, &attribution).is_empty());
}

#[test]
fn a_curve_with_no_edge_left_is_reduced_to_a_point() {
    let (mut mesh, mut attribution) = two_runs();
    let curves = pair_curves(&mesh, &attribution);
    // The removals take the first run's triangles (its points collapse to
    // one); the far run is untouched.
    mesh.tris.drain(0..4);
    attribution.drain(0..4);
    let reduced = reduced_to_a_point(&curves, &mesh, &attribution);
    assert_eq!(reduced.len(), 1);
    assert_eq!(reduced[0].points[0].0, 0);
}

#[test]
fn a_curve_that_keeps_one_edge_is_not_reduced() {
    let (mut mesh, mut attribution) = two_runs();
    let curves = pair_curves(&mesh, &attribution);
    // Point 2 is removed into point 1: the edge 0–1 stays.
    mesh.tris.remove(3);
    attribution.remove(3);
    mesh.tris.remove(1);
    attribution.remove(1);
    assert!(reduced_to_a_point(&curves, &mesh, &attribution).is_empty());
}

#[test]
fn a_curve_merged_into_another_run_of_its_faces_is_not_reduced() {
    // The far run is moved to start where the first run's point 0 stood: a
    // run whose points were all merged into its end is the same curve
    // passing on.
    let (mut mesh, mut attribution) = two_runs();
    let curves = pair_curves(&mesh, &attribution);
    mesh.tris.drain(0..4);
    attribution.drain(0..4);
    mesh.verts[7] = Point3::new(0.0, 0.0, 0.0);
    assert!(reduced_to_a_point(&curves, &mesh, &attribution).is_empty());
}

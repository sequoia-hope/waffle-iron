//! §4.5.1 for a relocated point that left its face, on every surface pair
//! (ledger N90; `refs/text/yang2025_hybrid_boolean.txt:652-660`, `:676-680`).
//!
//! The shape is R0026's v71 and P0005's v20: the curve crosses a crease of
//! its face, the mesh point next to the crossing sits far off the curve, and
//! its own §4.3.2 step lands past the crossing, outside the face. Its two
//! neighbours on the curve are converged — one inside the face, one at the
//! crossing — so the paper replaces it by their midpoint and steps from
//! there, and that step stays in the face.
//!
//! Here: A's face is the rectangle `[-2, 2] × [-0.5, 0.98]` of the plane
//! `z = 0`, B's is the unit cylinder about z, and the curve is the unit
//! circle, which leaves the rectangle across its top edge between 78.5° and
//! 101.5°.

use crate::stage4_correct::{s451_plan_domain_repairs, SectionStep};
use crate::stage4_relocate::{project_onto_circle, EllipseReloc, LineReloc};
use crate::{
    BRep, BRepEdge, BRepFace, BRepVertex, Curve, InputId, Mesh, Surface, TriangleAttribution,
    Vector3,
};
use cad_primitives::Point3;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}
fn plane_z0() -> Surface {
    Surface::Plane {
        normal: Vector3::new(0.0, 0.0, 1.0),
        d: 0.0,
    }
}
fn unit_cylinder() -> Surface {
    Surface::Cylinder {
        axis_point: p(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        radius: 1.0,
    }
}
fn on_circle(deg: f64) -> Point3 {
    let t = deg.to_radians();
    p(t.cos(), t.sin(), 0.0)
}
fn circle_step() -> SectionStep {
    SectionStep::Circle {
        center: p(0.0, 0.0, 0.0),
        normal: Vector3::new(0.0, 0.0, 1.0),
        radius: 1.0,
    }
}

/// A's rectangle (its top edge, `y = 0.98`, is edge 2).
fn operand_a() -> BRep {
    let verts = [(-2.0, -0.5), (2.0, -0.5), (2.0, 0.98), (-2.0, 0.98)]
        .iter()
        .map(|&(x, y)| BRepVertex {
            point: p(x, y, 0.0),
        })
        .collect();
    let seg = |s: u32, e: u32| BRepEdge {
        start: s,
        end: e,
        curve: Curve::LineSegment,
    };
    BRep::new(
        verts,
        vec![seg(0, 1), seg(1, 2), seg(2, 3), seg(3, 0)],
        vec![BRepFace {
            surface: plane_z0(),
            outer_loop: vec![0, 1, 2, 3],
            inner_loops: Vec::new(),
            reversed: false,
        }],
    )
    .expect("rectangle")
}

/// B's cylinder lateral between `z = -1` and `z = 1`.
fn operand_b() -> BRep {
    let verts = vec![
        BRepVertex {
            point: p(1.0, 0.0, -1.0),
        },
        BRepVertex {
            point: p(1.0, 0.0, 1.0),
        },
    ];
    let rim = |v: u32, z: f64| BRepEdge {
        start: v,
        end: v,
        curve: Curve::Circle {
            center: p(0.0, 0.0, z),
            normal: Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        },
    };
    let seam = |s: u32, e: u32| BRepEdge {
        start: s,
        end: e,
        curve: Curve::LineSegment,
    };
    BRep::new(
        verts,
        vec![rim(0, -1.0), seam(0, 1), rim(1, 1.0), seam(1, 0)],
        vec![BRepFace {
            surface: unit_cylinder(),
            outer_loop: vec![0, 1, 2, 3],
            inner_loops: Vec::new(),
            reversed: false,
        }],
    )
    .expect("cylinder lateral")
}

/// The curve polyline `w0 — v — w1` with one triangle of each operand on
/// each of its two edges. `entry` is the mesh as Stage 4 received it; the
/// returned mesh holds `v` where its own step took it.
struct Region {
    mesh: Mesh,
    attribution: Vec<Option<TriangleAttribution>>,
    entry: Vec<[f64; 3]>,
}

fn region(w0: Point3, v_entry: Point3, w1: Point3) -> Region {
    let (v_post, _) =
        project_onto_circle(v_entry, p(0.0, 0.0, 0.0), Vector3::new(0.0, 0.0, 1.0), 1.0)
            .expect("v steps onto the circle");
    // 3: a point of A's face; 4: a point of B's cylinder.
    let rest = [p(0.3, 0.3, 0.0), p(0.6, 0.8, 0.5)];
    let entry: Vec<[f64; 3]> = [w0, v_entry, w1, rest[0], rest[1]]
        .iter()
        .map(|q| q.as_array())
        .collect();
    let mesh = Mesh {
        verts: vec![w0, v_post, w1, rest[0], rest[1]],
        tris: vec![[0, 1, 3], [1, 2, 3], [0, 1, 4], [1, 2, 4]],
    };
    let att = |input: InputId| Some(TriangleAttribution { input, face: 0 });
    let attribution = vec![
        att(InputId::A),
        att(InputId::A),
        att(InputId::B),
        att(InputId::B),
    ];
    Region {
        mesh,
        attribution,
        entry,
    }
}

fn plan(r: &Region) -> Vec<crate::stage4_correct::S451PlannedRepair> {
    s451_plan_domain_repairs(
        &r.mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &|_| Some(circle_step()),
    )
}

/// Where the circle crosses the rectangle's top edge.
fn crossing() -> Point3 {
    p((1.0f64 - 0.98 * 0.98).sqrt(), 0.98, 0.0)
}

#[test]
fn a_point_that_overshot_the_crease_is_replaced_by_its_bounds_midpoint() {
    // v's mesh position is inside the face, 0.1 short of the circle; its own
    // step lands at 86.8°, past the crossing at 78.5°.
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    assert!(r.mesh.verts[1].y() > 0.98, "v's own step left the face");
    let plans = plan(&r);
    assert_eq!(plans.len(), 1);
    let plan = &plans[0];
    assert_eq!(plan.survivor, 1);
    assert!(plan.victims.is_empty());
    // The new point is the circle's point on the bisector of the bounds,
    // inside the face, and it carries the circle's own parameter.
    let q = plan.proj.as_array();
    assert!((q[0] * q[0] + q[1] * q[1] - 1.0).abs() < 1e-14 && q[2] == 0.0);
    assert!(q[1] < 0.98);
    let (w0, w1) = (on_circle(60.0).as_array(), crossing().as_array());
    let d0 = (q[0] - w0[0]).hypot(q[1] - w0[1]);
    let d1 = (q[0] - w1[0]).hypot(q[1] - w1[1]);
    assert!((d0 - d1).abs() < 1e-14, "equidistant from the bounds");
    let (again, t) = project_onto_circle(
        plan.proj,
        p(0.0, 0.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
        1.0,
    )
    .expect("on the circle");
    assert!((again.x() - q[0]).abs() < 1e-15 && (again.y() - q[1]).abs() < 1e-15);
    assert_eq!(plan.retag, Some(t));
}

#[test]
fn a_midpoint_whose_step_leaves_the_face_is_fig_12_and_declines() {
    // Both bounds are inside the face, on either side of the stretch where
    // the circle runs above the top edge: the curve between them is not on
    // this face. Truncation, continuation and q1/q2 are not built (N90).
    let r = region(on_circle(70.0), p(0.0, 0.9, 0.0), on_circle(110.0));
    assert!(r.mesh.verts[1].y() > 0.98);
    assert!(plan(&r).is_empty());
}

#[test]
fn a_region_with_one_converged_bound_is_left_to_refinement() {
    // w1 is 0.1 off the cylinder: not successfully optimized, so the region
    // has one bound (`:659-661`, "if such bound cannot be found").
    let c = crossing().as_array();
    let r = region(
        on_circle(60.0),
        p(0.05, 0.9, 0.0),
        p(0.9 * c[0], 0.9 * c[1], 0.0),
    );
    assert!(plan(&r).is_empty());
}

#[test]
fn a_mesh_no_step_left_its_face_on_plans_nothing() {
    // v's step stays below the top edge.
    let r = region(on_circle(40.0), p(0.55, 0.65, 0.0), on_circle(60.0));
    assert!(r.mesh.verts[1].y() < 0.98);
    assert!(plan(&r).is_empty());
}

#[test]
fn a_vertex_with_no_single_curve_record_declines() {
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let plans = s451_plan_domain_repairs(
        &r.mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &|_| None,
    );
    assert!(plans.is_empty());
}

#[test]
fn the_implicit_pair_step_reaches_the_same_point_as_the_circle_step() {
    // A torus-carried or procedural curve has no record: the region's two
    // surfaces are stepped onto as an implicit pair, and carry no parameter.
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let by_circle = plan(&r);
    let by_pair = s451_plan_domain_repairs(
        &r.mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &|_| Some(SectionStep::Pair),
    );
    assert_eq!(by_pair.len(), 1);
    assert_eq!(by_pair[0].retag, None);
    let (q, c) = (by_pair[0].proj.as_array(), by_circle[0].proj.as_array());
    assert!((q[0] - c[0]).hypot(q[1] - c[1]) < 1e-12 && q[2].abs() < 1e-15);
}

#[test]
fn the_line_step_is_the_foot_of_the_perpendicular() {
    let lr = LineReloc {
        point: p(1.0, 2.0, 3.0),
        dir: Vector3::new(0.0, 0.0, 2.0),
        band_budget: 0.0,
    };
    let (q, t) = SectionStep::Line(lr)
        .step(p(1.5, 2.5, 7.0), [plane_z0(), plane_z0()])
        .expect("a line step always lands");
    assert_eq!(q.as_array(), [1.0, 2.0, 7.0]);
    assert_eq!(t, Some(4.0));
}

#[test]
fn the_ellipse_step_lands_on_the_cylinder_and_the_plane() {
    // The unit cylinder cut by the plane z = x: the ellipse
    // (cos φ, sin φ, cos φ), semi-axes √2 along (1, 0, 1) and 1 along y.
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let er = EllipseReloc {
        axis_point: p(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        radius: 1.0,
        plane_n: Vector3::new(s, 0.0, -s),
        plane_d: 0.0,
        center: p(0.0, 0.0, 0.0),
        normal: Vector3::new(s, 0.0, -s),
        major_axis: Vector3::new(s, 0.0, s),
        major_radius: std::f64::consts::SQRT_2,
        minor_radius: 1.0,
        second_cyl: None,
    };
    let at = |phi: f64| [phi.cos(), phi.sin(), phi.cos()];
    let (a, b) = (at(0.5), at(0.9));
    let mid = p(
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    );
    let (q, t) = SectionStep::Ellipse(er)
        .step(mid, [plane_z0(), plane_z0()])
        .expect("the midpoint of a short chord steps onto the ellipse");
    let q = q.as_array();
    assert!(
        (q[0] * q[0] + q[1] * q[1] - 1.0).abs() < 1e-12,
        "on the cylinder"
    );
    assert!((q[0] - q[2]).abs() < 1e-12, "on the plane");
    let phi = q[1].atan2(q[0]);
    assert!(phi > 0.5 && phi < 0.9, "between the bounds");
    assert!(t.is_some());
}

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

use crate::stage4_correct::{s451_plan_domain_repairs, s451_plan_repairs, SectionStep};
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
    let plans = s451_plan_domain_repairs(
        &r.mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &|_| Some(circle_step()),
    );
    assert!(plans.seats.is_empty(), "A's one face has no neighbour");
    plans.repairs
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
fn a_midpoint_that_leaves_a_face_with_no_neighbour_declines() {
    // Both bounds are inside the face, on either side of the stretch where
    // the circle runs above the top edge: the curve between them is not on
    // this face, and A has no face across that edge to continue on.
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
    assert!(plans.repairs.is_empty() && plans.seats.is_empty());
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
    )
    .repairs;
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

/// A's sheet folded along the rectangle's top edge: the floor `z = 0` for
/// `y < 0.98` (face 0, S2) and, beyond it, the slope `z = -(y - 0.98)`
/// (face 1, S1). The unit cylinder meets the slope in the arc from
/// `crossing()` over `(0, 1, -0.02)` to the crossing's mirror image — the
/// stretch of the curve Fig. 12 draws on S1.
fn operand_a_folded() -> BRep {
    let verts = [
        (-2.0, -0.5, 0.0),
        (2.0, -0.5, 0.0),
        (2.0, 0.98, 0.0),
        (-2.0, 0.98, 0.0),
        (2.0, 1.5, -0.52),
        (-2.0, 1.5, -0.52),
    ]
    .iter()
    .map(|&(x, y, z)| BRepVertex { point: p(x, y, z) })
    .collect();
    let seg = |s: u32, e: u32| BRepEdge {
        start: s,
        end: e,
        curve: Curve::LineSegment,
    };
    let s = std::f64::consts::FRAC_1_SQRT_2;
    BRep::new(
        verts,
        vec![
            seg(0, 1),
            seg(1, 2),
            seg(2, 3),
            seg(3, 0),
            seg(2, 4),
            seg(4, 5),
            seg(5, 3),
            // The crease again, as face 1 runs it.
            seg(3, 2),
        ],
        vec![
            BRepFace {
                surface: plane_z0(),
                outer_loop: vec![0, 1, 2, 3],
                inner_loops: Vec::new(),
                reversed: false,
            },
            BRepFace {
                surface: Surface::Plane {
                    normal: Vector3::new(0.0, s, s),
                    d: -0.98 * s,
                },
                outer_loop: vec![7, 4, 5, 6],
                inner_loops: Vec::new(),
                reversed: false,
            },
        ],
    )
    .expect("folded sheet")
}

fn plan_folded(r: &Region) -> crate::stage4_correct::S451DomainPlans {
    s451_plan_domain_repairs(
        &r.mesh,
        &r.attribution,
        &operand_a_folded(),
        &operand_b(),
        &r.entry,
        &|_| Some(circle_step()),
    )
}

#[test]
fn a_midpoint_that_leaves_its_face_is_continued_on_the_neighbour_and_its_crossings_solved() {
    // Fig. 12: both bounds on the floor, the curve between them on the slope.
    let r = region(on_circle(70.0), p(0.0, 0.9, 0.0), on_circle(110.0));
    let plans = plan_folded(&r);
    assert!(plans.repairs.is_empty());
    assert_eq!(plans.seats.len(), 1);
    let seat = &plans.seats[0];
    assert_eq!((seat.x, seat.s2, seat.s1), (InputId::A, 0, 1));
    assert_eq!((seat.survivor, seat.v0, seat.v1), (1, 0, 2));
    assert!(seat.victims.is_empty());
    let near = |q: Point3, want: [f64; 3]| {
        let q = q.as_array();
        (0..3).all(|k| (q[k] - want[k]).abs() < 1e-12)
    };
    // The truncated step ends on the crease, under the bounds' midpoint.
    assert!(near(seat.p_b, [0.0, 0.98, 0.0]), "p_b = {:?}", seat.p_b);
    // The continued point: on the cylinder and on the slope.
    assert!(near(seat.p, [0.0, 1.0, -0.02]), "p = {:?}", seat.p);
    // The crossings, each on its bound's side.
    let c = crossing().as_array();
    assert!(near(seat.q1, c), "q1 = {:?}", seat.q1);
    assert!(near(seat.q2, [-c[0], c[1], 0.0]), "q2 = {:?}", seat.q2);
}

#[test]
fn a_midpoint_that_stays_in_its_face_is_not_seated() {
    // The first strategy's plain form holds on the folded sheet too.
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let plans = plan_folded(&r);
    assert_eq!(plans.repairs.len(), 1);
    assert!(plans.seats.is_empty());
}

#[test]
fn an_arc_on_the_neighbour_below_the_model_tolerance_is_not_seated() {
    // The crease at y = 1 - 1e-9: the cylinder passes 1e-9 beyond it, so the
    // continued point is 1.4e-9 from the crease — below the model tolerance,
    // one point with it (§4.3.3, `:535-536`), and no arc to seat.
    let r = region(on_circle(89.0), p(0.0, 0.9, 0.0), on_circle(91.0));
    let a = {
        let y = 1.0 - 1e-9;
        let verts = [
            (-2.0, -0.5, 0.0),
            (2.0, -0.5, 0.0),
            (2.0, y, 0.0),
            (-2.0, y, 0.0),
            (2.0, 1.5, y - 1.5),
            (-2.0, 1.5, y - 1.5),
        ]
        .iter()
        .map(|&(x, y, z)| BRepVertex { point: p(x, y, z) })
        .collect();
        let seg = |s: u32, e: u32| BRepEdge {
            start: s,
            end: e,
            curve: Curve::LineSegment,
        };
        let s = std::f64::consts::FRAC_1_SQRT_2;
        BRep::new(
            verts,
            vec![
                seg(0, 1),
                seg(1, 2),
                seg(2, 3),
                seg(3, 0),
                seg(2, 4),
                seg(4, 5),
                seg(5, 3),
                seg(3, 2),
            ],
            vec![
                BRepFace {
                    surface: plane_z0(),
                    outer_loop: vec![0, 1, 2, 3],
                    inner_loops: Vec::new(),
                    reversed: false,
                },
                BRepFace {
                    surface: Surface::Plane {
                        normal: Vector3::new(0.0, s, s),
                        d: -y * s,
                    },
                    outer_loop: vec![7, 4, 5, 6],
                    inner_loops: Vec::new(),
                    reversed: false,
                },
            ],
        )
        .expect("folded sheet")
    };
    let plans =
        s451_plan_domain_repairs(&r.mesh, &r.attribution, &a, &operand_b(), &r.entry, &|_| {
            Some(circle_step())
        });
    assert!(plans.seats.is_empty());
}

/// A failure the optimization RECORDED at `v`: the point is still where
/// Stage 4 received it.
fn recorded(r: &Region) -> (Mesh, Vec<(u32, crate::YangError)>) {
    let mut mesh = r.mesh.clone();
    mesh.verts[1] = p(r.entry[1][0], r.entry[1][1], r.entry[1][2]);
    (
        mesh,
        vec![(1, crate::YangError::MalformedTopology("recorded".into()))],
    )
}

#[test]
fn a_recorded_failure_takes_the_same_plan_as_a_point_that_left_its_face() {
    // One clause for both collections (`:652-660`): the region between the
    // two converged bounds, replaced by their midpoint on the region's own
    // curve — here a plane and a cylinder, a pair the recorded failures'
    // own planner used to refuse.
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let (mesh, failures) = recorded(&r);
    let plans = s451_plan_repairs(
        &mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &failures,
        &|_| Some(circle_step()),
    );
    assert!(
        plans.declined.is_empty(),
        "the region has two converged bounds"
    );
    assert!(plans.seats.is_empty());
    assert_eq!(plans.repairs.len(), 1);
    let left = plan(&r);
    let (x, y) = (plans.repairs[0].proj.as_array(), left[0].proj.as_array());
    assert_eq!(x, y, "the same midpoint, stepped the same way");
    assert_eq!(plans.repairs[0].retag, left[0].retag);
    assert_eq!(plans.repairs[0].survivor, 1);
}

#[test]
fn a_recorded_failure_whose_midpoint_leaves_its_face_is_fig_12() {
    let r = region(on_circle(70.0), p(0.0, 0.9, 0.0), on_circle(110.0));
    let (mesh, failures) = recorded(&r);
    let plans = s451_plan_repairs(
        &mesh,
        &r.attribution,
        &operand_a_folded(),
        &operand_b(),
        &r.entry,
        &failures,
        &|_| Some(circle_step()),
    );
    assert!(
        plans.declined.is_empty(),
        "the curve continues on the neighbouring face"
    );
    assert!(plans.repairs.is_empty());
    assert_eq!(plans.seats.len(), 1);
    let seat = &plans.seats[0];
    assert_eq!((seat.x, seat.s2, seat.s1), (InputId::A, 0, 1));
    let q = seat.p.as_array();
    assert!((q[0]).abs() < 1e-12 && (q[1] - 1.0).abs() < 1e-12 && (q[2] + 0.02).abs() < 1e-12);
}

#[test]
fn a_recorded_failure_on_a_boundary_point_goes_to_refinement() {
    // "The first strategy only applies to the interior points but not to
    // the boundary points that glide along the boundary curves" (`:635-638`).
    // v lies in two faces of A: the floor on one side, the slope on the
    // other.
    let r = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let (mesh, failures) = recorded(&r);
    let mut attribution = r.attribution.clone();
    attribution[1] = Some(TriangleAttribution {
        input: InputId::A,
        face: 1,
    });
    let plans = s451_plan_repairs(
        &mesh,
        &attribution,
        &operand_a_folded(),
        &operand_b(),
        &r.entry,
        &failures,
        &|_| Some(circle_step()),
    );
    assert_eq!(plans.declined, vec![1]);
    assert!(plans.repairs.is_empty() && plans.seats.is_empty());
}

/// A region with one converged bound: `w1` sits inside the circle.
fn region_with_one_bound() -> Region {
    let c = crossing().as_array();
    region(
        on_circle(60.0),
        p(0.05, 0.9, 0.0),
        p(0.9 * c[0], 0.9 * c[1], 0.0),
    )
}

#[test]
fn one_region_that_declines_sends_every_recorded_failure_to_refinement() {
    // `:664-667`: a region with one converged bound has no first strategy.
    // It is the only region here, so every recorded failure is declined
    // and the caller returns the first of them unchanged.
    let r = region_with_one_bound();
    let (mesh, failures) = recorded(&r);
    let plans = s451_plan_repairs(
        &mesh,
        &r.attribution,
        &operand_a(),
        &operand_b(),
        &r.entry,
        &failures,
        &|_| Some(circle_step()),
    );
    assert_eq!(plans.declined, vec![1]);
    assert!(plans.repairs.is_empty() && plans.seats.is_empty());
}

#[test]
fn a_region_that_declines_leaves_the_other_regions_their_plans() {
    // The strategies are chosen region by region (`:659-667`): "For each
    // erroneous region … If such bound cannot be found … we increase the
    // mesh resolution locally". Two regions of one curve, apart: the first
    // has two converged bounds and keeps its midpoint plan; the second has
    // one and is the only one declined.
    let first = region(on_circle(60.0), p(0.05, 0.9, 0.0), crossing());
    let second = region_with_one_bound();
    let (first_mesh, _) = recorded(&first);
    let (second_mesh, _) = recorded(&second);
    // The second region mirrored in x = 0, appended after the first.
    let n = first_mesh.verts.len() as u32;
    let mirror = |q: Point3| p(-q.x(), q.y(), q.z());
    let mesh = Mesh {
        verts: first_mesh
            .verts
            .iter()
            .copied()
            .chain(second_mesh.verts.iter().map(|&q| mirror(q)))
            .collect(),
        tris: first_mesh
            .tris
            .iter()
            .copied()
            .chain(
                second_mesh
                    .tris
                    .iter()
                    .map(|t| [t[0] + n, t[1] + n, t[2] + n]),
            )
            .collect(),
    };
    let attribution: Vec<_> = first
        .attribution
        .iter()
        .chain(&second.attribution)
        .copied()
        .collect();
    let entry: Vec<[f64; 3]> = first
        .entry
        .iter()
        .copied()
        .chain(second.entry.iter().map(|e| [-e[0], e[1], e[2]]))
        .collect();
    let failure = |v: u32| (v, crate::YangError::MalformedTopology("recorded".into()));
    let plans = s451_plan_repairs(
        &mesh,
        &attribution,
        &operand_a(),
        &operand_b(),
        &entry,
        &[failure(1), failure(1 + n)],
        &|_| Some(circle_step()),
    );
    assert_eq!(plans.declined, vec![1 + n], "only the second region");
    assert_eq!(plans.repairs.len(), 1);
    assert_eq!(plans.repairs[0].survivor, 1);
    // The plan is the one the first region takes alone.
    let alone = plan(&first);
    assert_eq!(plans.repairs[0].proj.as_array(), alone[0].proj.as_array());
}

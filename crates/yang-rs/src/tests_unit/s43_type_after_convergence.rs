//! Yang §4.3 (`refs/text/yang2025_hybrid_boolean.txt:521-534`): an
//! intersection edge's curve is read after its points converge onto the two
//! surfaces (`stage3_ssi::type_after_convergence`). Each test builds the two
//! surfaces of one edge, the closed-form candidates `ssi_rs::intersect`
//! returns for them, and points placed where a mesh would leave them — off
//! the curve by a chord — and reads what the converged points say. Where a
//! band and a tie-break decided the same edge before, the band reading
//! (`curve_contains_point` and its amplifications, test-only) is read
//! beside it.

#[allow(unused_imports)]
use super::*;
use crate::stage3_ssi::{converge_onto_pair, type_after_convergence, ConvergedTyping};

fn candidates(s0: Surface, s1: Surface) -> Vec<ssi_rs::SsiCurve> {
    let q0 = surface_to_quadric(s0).expect("quadric");
    let q1 = surface_to_quadric(s1).expect("quadric");
    ssi_rs::intersect(&q0, &q1).expect("closed-form intersection")
}

fn z_cylinder(r: f64) -> Surface {
    Surface::Cylinder {
        axis_point: p(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        radius: r,
    }
}

/// The plane `n · x = c`.
fn plane(n: [f64; 3], c: f64) -> Surface {
    Surface::Plane {
        normal: Vector3::new(n[0], n[1], n[2]),
        d: -c,
    }
}

fn distance(curve: &ssi_rs::SsiCurve, q: Point3) -> f64 {
    crate::geom::ssi_curve_point_distance(curve, q).expect("distance to a candidate")
}

/// A mesh point is off the curve by its chord; the converged point is on
/// both surfaces and the one candidate holds it.
#[test]
pub(crate) fn a_point_a_chord_off_its_circle_converges_onto_it() {
    let (cyl, cut) = (z_cylinder(1.0), plane([0.0, 0.0, 1.0], 0.5));
    let returned = candidates(cyl, cut);
    assert_eq!(returned.len(), 1);
    // Inside the cylinder by a chord's sagitta, as a mesh vertex of the cut
    // between two rim samples is.
    let (c, s) = (0.3_f64.cos(), 0.3_f64.sin());
    let pts = [p(0.97 * c, 0.97 * s, 0.5), p(0.98 * s, 0.98 * c, 0.5)];
    assert!(distance(&returned[0], pts[0]) > 1e-2);
    assert_eq!(
        type_after_convergence(&returned, cyl, cut, &pts),
        ConvergedTyping::Curve(0)
    );
    let q = converge_onto_pair(pts[0], cyl, cut).expect("converges");
    assert!(distance(&returned[0], q) < 1e-12);
}

/// Two equal cylinders with meeting axes cross in two ellipses that meet at
/// two points. A point there is on both; the edge's other point says which
/// ellipse the edge is on. An edge with one point on each is on neither.
#[test]
pub(crate) fn where_two_branches_cross_the_other_point_names_the_branch() {
    let cz = z_cylinder(1.0);
    let cx = Surface::Cylinder {
        axis_point: p(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(1.0, 0.0, 0.0),
        radius: 1.0,
    };
    let returned = candidates(cz, cx);
    assert_eq!(returned.len(), 2, "two ellipses: {returned:?}");
    // The ellipses lie in the planes z = ±x and cross at (0, ±1, 0).
    let crossing = p(0.0, 1.0, 0.0);
    let t = 0.4_f64;
    let on_plus = p(t.sin(), t.cos(), t.sin());
    let on_minus = p(t.sin(), t.cos(), -t.sin());
    let plus = (0..2)
        .find(|&i| distance(&returned[i], on_plus) < 1e-12)
        .expect("one ellipse holds z = x");
    let minus = 1 - plus;
    assert!(distance(&returned[minus], on_minus) < 1e-12);

    // A chord off the branch, as the arrangement leaves it.
    let near_plus = p(0.99 * t.sin(), 0.99 * t.cos(), 0.99 * t.sin());
    assert_eq!(
        type_after_convergence(&returned, cz, cx, &[crossing, near_plus]),
        ConvergedTyping::Curve(plus)
    );
    assert_eq!(
        type_after_convergence(&returned, cz, cx, &[on_minus, crossing]),
        ConvergedTyping::Curve(minus)
    );
    // Both points at the crossing: both branches hold them.
    assert_eq!(
        type_after_convergence(&returned, cz, cx, &[crossing, crossing]),
        ConvergedTyping::HeldBy(2)
    );
    // One point on each branch: neither holds both.
    assert_eq!(
        type_after_convergence(&returned, cz, cx, &[on_plus, on_minus]),
        ConvergedTyping::HeldBy(0)
    );
}

/// A plane through a cone's apex and axis cuts it in two generators that
/// cross at the apex (R0008, ledger N45). Near the apex a band a chord wide
/// admits both; the converged points are on one.
#[test]
pub(crate) fn two_generators_through_an_apex_are_told_apart_by_the_converged_points() {
    let alpha = 1.2_f64; // a flat cone: the band is wide beside the apex
    let cone = Surface::Cone {
        apex: p(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        half_angle: alpha,
    };
    let cut = plane([0.0, 1.0, 0.0], 0.0);
    let returned = candidates(cone, cut);
    let lines: Vec<usize> = (0..returned.len())
        .filter(|&i| matches!(returned[i], ssi_rs::SsiCurve::Line { .. }))
        .collect();
    assert_eq!(lines.len(), 2, "two generators: {returned:?}");
    // On the generator x = +z·tan α, a little above the cone as a chord is.
    let on = |z: f64| p(z * alpha.tan(), 0.0, z);
    let pts = [
        p(0.05 * alpha.tan(), 0.0, 0.05 + 2e-3),
        p(0.08 * alpha.tan(), 0.0, 0.08 + 2e-3),
    ];
    let truth = *lines
        .iter()
        .find(|&&i| distance(&returned[i], on(0.05)) < 1e-12)
        .expect("one generator is x = z·tan α");
    let other = *lines.iter().find(|&&i| i != truth).expect("the other");
    // The band reading: a band the size of the rival's distance admits both.
    let band = 1.01 * distance(&returned[other], pts[1]);
    assert!(pts
        .iter()
        .all(|&q| curve_contains_point(&returned[truth], q, band, None)
            && curve_contains_point(&returned[other], q, band, None)));
    assert_eq!(
        type_after_convergence(&returned, cone, cut, &pts),
        ConvergedTyping::Curve(truth)
    );
}

/// A plane a little inside a cylinder's silhouette cuts it in two parallel
/// generators close together (R0072). The converged points are on one.
#[test]
pub(crate) fn two_near_generators_of_a_grazing_plane_are_told_apart() {
    let cyl = z_cylinder(1.0);
    let cut = plane([1.0, 0.0, 0.0], 1.0 - 1e-3);
    let returned = candidates(cyl, cut);
    assert_eq!(returned.len(), 2, "two generators: {returned:?}");
    let y = (1.0_f64 - (1.0 - 1e-3_f64).powi(2)).sqrt();
    let truth = (0..2)
        .find(|&i| distance(&returned[i], p(1.0 - 1e-3, y, 0.0)) < 1e-12)
        .expect("the generator at +y");
    // In the plane, a chord's sagitta inside the cylinder: nearer the other
    // generator than the surface's own chord bound.
    let pts = [p(1.0 - 1e-3, 0.8 * y, 0.1), p(1.0 - 1e-3, 0.7 * y, 0.6)];
    assert!(pts
        .iter()
        .all(|&q| { (0..2).all(|i| curve_contains_point(&returned[i], q, 2.0 * y, None)) }));
    assert_eq!(
        type_after_convergence(&returned, cyl, cut, &pts),
        ConvergedTyping::Curve(truth)
    );
}

/// Along a line of tangency the tangent planes are parallel and the
/// geometric step is not defined; the paper's Newton converges there
/// (§4.3.3), and the one candidate is the edge's curve.
#[test]
pub(crate) fn a_line_of_tangency_holds_the_points_on_it() {
    let cyl = z_cylinder(1.0);
    let touch = plane([1.0, 0.0, 0.0], 1.0);
    let returned = candidates(cyl, touch);
    assert_eq!(returned.len(), 1, "one tangent generator: {returned:?}");
    let pts = [p(1.0, 0.0, 0.2), p(1.0, 0.0, 0.7)];
    assert_eq!(
        type_after_convergence(&returned, cyl, touch, &pts),
        ConvergedTyping::Curve(0)
    );
}

/// A sphere's section circle (ledger N11): a mesh point on the sphere's
/// chord is off the circle by more than the chord bound where the cut is
/// near the pole. The flat band refuses it; the converged point is on the
/// circle.
#[test]
pub(crate) fn a_small_circle_near_a_pole_holds_its_converged_points() {
    let sphere = Surface::Sphere {
        center: p(0.0, 0.0, 0.0),
        radius: 1.0,
    };
    let cut = plane([0.0, 0.0, 1.0], 0.99);
    let returned = candidates(sphere, cut);
    assert_eq!(returned.len(), 1);
    let r_c = (1.0_f64 - 0.99 * 0.99).sqrt();
    // In the cut plane, inside the sphere by d = 1e-3 along its normal:
    // off the circle by about d / r_c.
    let d = 1e-3_f64;
    let rho = ((1.0 - d) * (1.0 - d) - 0.99 * 0.99).sqrt();
    let pts = [p(rho, 0.0, 0.99), p(0.0, rho, 0.99)];
    assert!(r_c - rho > 5.0 * d);
    assert!(!curve_contains_point(&returned[0], pts[0], d, None));
    assert_eq!(
        type_after_convergence(&returned, sphere, cut, &pts),
        ConvergedTyping::Curve(0)
    );
}

/// Two surfaces that do not meet: the optimization has no solution, which is
/// the paper's solving failure (`:528-532`), not a curve.
#[test]
pub(crate) fn no_solution_is_a_solving_failure() {
    let cyl = z_cylinder(1.0);
    let far = plane([1.0, 0.0, 0.0], 2.0);
    assert!(converge_onto_pair(p(1.5, 0.0, 0.0), cyl, far).is_none());
    assert_eq!(
        type_after_convergence(&[], cyl, far, &[p(1.5, 0.0, 0.0)]),
        ConvergedTyping::NoSolution
    );
}

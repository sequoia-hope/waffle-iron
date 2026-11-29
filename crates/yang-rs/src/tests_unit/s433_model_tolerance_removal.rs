//! Yang §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:535-536`): "During
//! optimization, we remove a point if it is too close to another point on
//! the same loop." The removal at the model tolerance
//! (`stage4_correct::remove_model_tolerance_curve_points`) reads the curves
//! from the mesh and runs ahead of the §4.5.3 sweep.

use super::s453_curve_chains::crossing;
use crate::*;
use std::collections::HashSet;

fn remove(
    mesh: &mut Mesh,
    attr: &mut Vec<Option<TriangleAttribution>>,
    a: &BRep,
    b: &BRep,
) -> bool {
    let mut side_labels = vec![TriangleSideLabel::default(); mesh.tris.len()];
    let mut tri_bounds = vec![1.0f64; mesh.tris.len()];
    let removed = remove_model_tolerance_curve_points(
        mesh,
        attr,
        &mut side_labels,
        &mut tri_bounds,
        a,
        b,
        false,
        None,
        None,
    )
    .expect("the curves of the fixture are read");
    assert_eq!(tri_bounds.len(), mesh.tris.len());
    assert_eq!(attr.len(), mesh.tris.len());
    removed
}

#[test]
fn a_curve_point_within_the_model_tolerance_of_the_next_one_is_removed() {
    // Points 1 and 2 of the curve are 5e-8 apart.
    let (mut mesh, mut attr, a, b) = crossing([0.0, 1.0, 1.0 + 5.0e-8, 3.0], false);
    assert!(remove(&mut mesh, &mut attr, &a, &b));
    // The lower index stays, where it was.
    assert!(mesh.tris.iter().all(|t| !t.contains(&2)));
    assert_eq!(mesh.verts[1].as_array(), [0.0, 1.0, 0.0]);
    // Each patch lost the triangle on the removed segment.
    assert_eq!(mesh.tris.len(), 4);
    let after = curve_chains(
        &mesh,
        &TriangleAttributionMap {
            attributions: attr.clone(),
        },
        None,
        &a,
        &b,
    )
    .expect("curve_chains");
    assert!(after.chains.contains(&(vec![0, 1, 3], false)));
}

#[test]
fn a_curve_point_farther_than_the_model_tolerance_stays() {
    let (mut mesh, mut attr, a, b) = crossing([0.0, 1.0, 1.0 + 1.0e-6, 3.0], false);
    let before = mesh.tris.clone();
    assert!(!remove(&mut mesh, &mut attr, &a, &b));
    assert_eq!(mesh.tris, before);
}

#[test]
fn a_point_of_one_operand_beside_the_curve_is_not_a_curve_point() {
    // A's apex (vertex 4) sits 5e-8 from point 1 of the curve. The edge
    // between them is inside A's patch: it is no intersection segment.
    let (mut mesh, mut attr, a, b) = crossing([0.0, 1.0, 2.0, 3.0], false);
    mesh.verts[4] = super::m4_substitute::p(5.0e-8, 1.0, 0.0);
    let before = mesh.tris.clone();
    assert!(!remove(&mut mesh, &mut attr, &a, &b));
    assert_eq!(mesh.tris, before);
}

#[test]
fn the_sweep_meets_a_removed_pair_as_one_point() {
    // Points 1 and 2 are out of order along the curve and 5e-8 apart: after
    // the removal there is no reversal left for §4.5.3 to correct.
    let (mut mesh, mut attr, a, b) = crossing([0.0, 1.0 + 5.0e-8, 1.0, 3.0], false);
    assert!(remove(&mut mesh, &mut attr, &a, &b));
    let entry_pos: Vec<[f64; 3]> = mesh.verts.iter().map(|v| v.as_array()).collect();
    let mut side_labels = vec![TriangleSideLabel::default(); mesh.tris.len()];
    let mut tri_bounds = vec![1.0f64; mesh.tris.len()];
    let swept = sweep_reversed_intersections(
        &mut mesh,
        &mut attr,
        &mut side_labels,
        &mut tri_bounds,
        &a,
        &b,
        1.0,
        &HashSet::new(),
        &entry_pos,
        &std::collections::BTreeSet::new(),
        false,
        None,
    )
    .expect("the sweep reads the curve");
    assert!(!swept, "nothing is reversed once the pair is one point");
}

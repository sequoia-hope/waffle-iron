//! Yang §4.3.4 (`refs/text/yang2025_hybrid_boolean.txt:575-593`): midpoints
//! are inserted between two consecutive points of an optimized intersection
//! line until `h < d_p·10²`, `l < d_p·10³` and `α < π/18` hold.
//! `stage4_correct::refine_intersection_curves` makes that refinement on the
//! mesh, by splitting each edge that carries a closed-form conic.

use super::i13_junction_overrun::planes_carrier_brep;
use super::m4_substitute::p;
use crate::*;

const R: f64 = 1.0e-3;

fn on(input: InputId, face: u32) -> Option<TriangleAttribution> {
    Some(TriangleAttribution { input, face })
}

/// A's face `z = 0` and B's cylinder of radius 1 mm about the z axis cross
/// along a circle. Vertices 0–3 are on it at 0°, 30°, 60° and 90°; A's patch
/// is a fan from vertex 4 (the centre), B's a fan from vertex 5 (on the
/// cylinder, above the arc).
fn arc() -> (Mesh, Vec<Option<TriangleAttribution>>, BRep, BRep) {
    arc_of(R, [0.0, 30.0, 60.0, 90.0])
}

/// [`arc`] on a circle of radius `r`, its four points at `degs`.
fn arc_of(r: f64, degs: [f64; 4]) -> (Mesh, Vec<Option<TriangleAttribution>>, BRep, BRep) {
    let at = |deg: f64, z: f64| {
        let t = deg.to_radians();
        p(r * t.cos(), r * t.sin(), z)
    };
    let verts = vec![
        at(degs[0], 0.0),
        at(degs[1], 0.0),
        at(degs[2], 0.0),
        at(degs[3], 0.0),
        p(0.0, 0.0, 0.0),
        at(45.0, r),
    ];
    let tris = vec![
        [0, 1, 4],
        [1, 2, 4],
        [2, 3, 4],
        [1, 0, 5],
        [2, 1, 5],
        [3, 2, 5],
    ];
    let b = super::n2_junction::rj_cylinder([0.0, 0.0, -r], [0.0, 0.0, 1.0], r, 2.0 * r);
    let lateral = b
        .faces()
        .iter()
        .position(|f| matches!(f.surface, Surface::Cylinder { .. }))
        .expect("the cylinder's lateral face") as u32;
    let mut attr = vec![on(InputId::A, 0); 3];
    attr.extend([on(InputId::B, lateral); 3]);
    (
        Mesh::new(verts, tris),
        attr,
        planes_carrier_brep(&[Surface::Plane {
            normal: Vector3::new(0.0, 0.0, 1.0),
            d: 0.0,
        }]),
        b,
    )
}

fn refine(
    mesh: &mut Mesh,
    attr: &mut Vec<Option<TriangleAttribution>>,
    a: &BRep,
    b: &BRep,
) -> Vec<(u32, f64)> {
    let mut side_labels = vec![TriangleSideLabel::default(); mesh.tris.len()];
    // Each triangle's d(T) is its own index here, so a part names the
    // triangle it was cut from.
    let mut tri_bounds: Vec<f64> = (0..mesh.tris.len()).map(|t| t as f64).collect();
    let parents = mesh.tris.clone();
    let parent_attr = attr.clone();
    let new_verts = refine_intersection_curves(
        mesh,
        attr,
        &mut side_labels,
        &mut tri_bounds,
        a,
        b,
        false,
        None,
    )
    .expect("the curves of the fixture are read");
    assert_eq!(attr.len(), mesh.tris.len());
    assert_eq!(tri_bounds.len(), mesh.tris.len());
    for (t, tri) in mesh.tris.iter().enumerate() {
        let parent = tri_bounds[t] as usize;
        assert_eq!(attr[t], parent_attr[parent]);
        // The part keeps its parent's apex, the vertex off the curve.
        let apex = parents[parent]
            .iter()
            .copied()
            .find(|&v| v == 4 || v == 5)
            .expect("an apex");
        assert!(tri.contains(&apex), "part {tri:?} of {:?}", parents[parent]);
    }
    new_verts
}

#[test]
fn a_sparse_arc_takes_the_papers_midpoints() {
    let (mut mesh, mut attr, a, b) = arc();
    let new_verts = refine(&mut mesh, &mut attr, &a, &b);
    // A 30° step of a 1 mm circle is a 0.52 mm chord: halved twice, its
    // pieces are 0.065 mm, under `l < d_p·10³` = 0.1 mm. Three midpoints a
    // step, on three steps.
    assert_eq!(
        new_verts.iter().map(|&(v, _)| v).collect::<Vec<u32>>(),
        (6..15).collect::<Vec<u32>>()
    );
    for &(v, t) in &new_verts {
        let q = mesh.verts[v as usize].as_array();
        assert!(t.is_finite());
        assert_eq!(q[2], 0.0);
        assert!(
            (q[0].hypot(q[1]) - R).abs() < 1.0e-18,
            "on the circle: {q:?}"
        );
    }
    // Each triangle on a step became four.
    assert_eq!(mesh.tris.len(), 24);
    // The curve is one chain still, through all thirteen points in order of
    // angle, and each of its edges bounds one triangle of A and one of B.
    let read = curve_chains(
        &mesh,
        &TriangleAttributionMap {
            attributions: attr.clone(),
        },
        None,
        &a,
        &b,
    )
    .expect("curve_chains");
    let chain = read
        .chains
        .iter()
        .find(|(verts, _)| verts.len() == 13)
        .expect("one chain of thirteen points");
    assert!(!chain.1);
    // Each new vertex came back with its parameter on the curve its edges
    // carry: the curve evaluated there is the vertex.
    for &(v, t) in &new_verts {
        let curve = read
            .curves
            .iter()
            .find(|(&(lo, hi), _)| lo == v || hi == v)
            .map(|(_, c)| c)
            .expect("an edge of the curve at the new vertex");
        let at = crate::geom::conic_eval(curve, t).expect("the circle at t");
        let (at, q) = (at.as_array(), mesh.verts[v as usize].as_array());
        let off = (0..3).map(|k| (at[k] - q[k]).powi(2)).sum::<f64>().sqrt();
        assert!(
            off < 1.0e-15,
            "vertex {v} at parameter {t}: {q:?} against {at:?}"
        );
    }
    let angle = |v: u32| {
        let q = mesh.verts[v as usize].as_array();
        q[1].atan2(q[0])
    };
    let angles: Vec<f64> = chain.0.iter().map(|&v| angle(v)).collect();
    assert!(
        angles.windows(2).all(|w| w[0] < w[1]) || angles.windows(2).all(|w| w[0] > w[1]),
        "in order along the circle: {angles:?}"
    );
    for w in chain.0.windows(2) {
        let on_edge: Vec<InputId> = mesh
            .tris
            .iter()
            .zip(&attr)
            .filter(|(t, _)| t.contains(&w[0]) && t.contains(&w[1]))
            .map(|(_, at)| at.expect("attributed").input)
            .collect();
        assert_eq!(on_edge.len(), 2);
        assert!(on_edge.contains(&InputId::A) && on_edge.contains(&InputId::B));
    }
}

/// The paper names no most number of points between p and q. A third of a
/// 10 m circle between two points takes every midpoint the three bounds ask
/// for.
#[test]
fn a_long_step_takes_every_midpoint_the_bounds_ask_for() {
    let r = 10.0;
    let (mut mesh, mut attr, a, b) = arc_of(r, [0.0, 120.0, 200.0, 280.0]);
    let new_verts = refine(&mut mesh, &mut attr, &a, &b);
    let third = 120.0f64.to_radians();
    let on_first: Vec<f64> = new_verts
        .iter()
        .map(|&(v, _)| {
            let q = mesh.verts[v as usize].as_array();
            q[1].atan2(q[0])
        })
        .filter(|&t| t > 0.0 && t < third)
        .collect();
    // Halved fourteen times, a piece is 1.3 mm; halved thirteen, 2.6 mm,
    // and `l` is over `d_p·10³` (1.1 mm with the scale of 10 m).
    assert_eq!(on_first.len(), (1 << 14) - 1);
    // After the refinement every step of the curve meets the three bounds.
    let read = curve_chains(
        &mesh,
        &TriangleAttributionMap {
            attributions: attr.clone(),
        },
        None,
        &a,
        &b,
    )
    .expect("curve_chains");
    let (chain, _) = read
        .chains
        .iter()
        .max_by_key(|(verts, _)| verts.len())
        .expect("a chain");
    assert_eq!(chain.len(), new_verts.len() + 4);
    for w in chain.windows(2) {
        let (pa, pb) = (mesh.verts[w[0] as usize], mesh.verts[w[1] as usize]);
        let (qa, qb) = (pa.as_array(), pb.as_array());
        let tm = 0.5 * (qa[1].atan2(qa[0]) + qb[1].atan2(qb[0]));
        // The step across the cut of atan2 is between two refined points
        // like the others; skip it rather than unwrap it.
        if (qa[1].atan2(qa[0]) - qb[1].atan2(qb[0])).abs() > 1.0 {
            continue;
        }
        let m = [r * tm.cos(), r * tm.sin(), 0.0];
        assert!(
            crate::stage4_correct::paper_chain_sample_redundant(qa, m, qb),
            "step {w:?} is within the bounds"
        );
    }
}

#[test]
fn a_refined_arc_is_left_as_it_is() {
    let (mut mesh, mut attr, a, b) = arc();
    refine(&mut mesh, &mut attr, &a, &b);
    let (verts, tris) = (mesh.verts.len(), mesh.tris.clone());
    assert!(refine(&mut mesh, &mut attr, &a, &b).is_empty());
    assert_eq!(mesh.verts.len(), verts);
    assert_eq!(mesh.tris, tris);
}

#[test]
fn a_straight_curve_takes_no_point() {
    let (mut mesh, mut attr, a, b) =
        super::s453_curve_chains::crossing([0.0, 1.0, 2.0, 3.0], false);
    let tris = mesh.tris.clone();
    let mut side_labels = vec![TriangleSideLabel::default(); mesh.tris.len()];
    let mut tri_bounds = vec![0.0f64; mesh.tris.len()];
    let new_verts = refine_intersection_curves(
        &mut mesh,
        &mut attr,
        &mut side_labels,
        &mut tri_bounds,
        &a,
        &b,
        false,
        None,
    )
    .expect("the curves of the fixture are read");
    assert!(new_verts.is_empty());
    assert_eq!(mesh.tris, tris);
}

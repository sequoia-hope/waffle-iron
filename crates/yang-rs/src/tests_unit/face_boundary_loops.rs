//! A face's edge lists read as its closed boundary curves and its seams
//! (`stage1_tessellate::face_boundary_loops`; Yang §4.1.2,
//! `refs/text/yang2025_hybrid_boolean.txt:354-383`: the boundary curves of
//! a face are what its one triangulation is constrained to).

use crate::stage1_tessellate::face_boundary_loops;
use crate::{BRepEdge, BRepFace, Curve, Surface, Vector3};
use cad_primitives::Point3;

fn cylinder() -> Surface {
    Surface::Cylinder {
        axis_point: Point3::new(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        radius: 1.0,
    }
}
fn rim(v: u32, z: f64) -> BRepEdge {
    BRepEdge {
        start: v,
        end: v,
        curve: Curve::Circle {
            center: Point3::new(0.0, 0.0, z),
            normal: Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        },
    }
}
fn line(s: u32, e: u32) -> BRepEdge {
    BRepEdge {
        start: s,
        end: e,
        curve: Curve::LineSegment,
    }
}
fn face(outer: &[u32], inner: &[&[u32]]) -> BRepFace {
    BRepFace {
        surface: cylinder(),
        outer_loop: outer.to_vec(),
        inner_loops: inner.iter().map(|l| l.to_vec()).collect(),
        reversed: false,
    }
}

/// A tube lists both rims in one edge list. Each is a loop of its own; the
/// ruling between them — one edge passed twice, or two line edges between
/// the same two vertices — is a seam, and no part of the boundary.
#[test]
fn a_tubes_edge_list_is_two_rims_and_a_seam() {
    // No seam at all.
    let edges = [rim(0, 0.0), rim(1, 1.0)];
    assert_eq!(
        face_boundary_loops(&face(&[0, 1], &[]), &edges),
        (vec![vec![0], vec![1]], vec![])
    );
    // One seam edge, out and back.
    let edges = [rim(0, 0.0), line(0, 1), rim(1, 1.0)];
    assert_eq!(
        face_boundary_loops(&face(&[0, 1, 2, 1], &[]), &edges),
        (vec![vec![0], vec![2]], vec![1])
    );
    // Two line edges along the one ruling.
    let edges = [rim(0, 0.0), line(0, 1), rim(1, 1.0), line(1, 0)];
    assert_eq!(
        face_boundary_loops(&face(&[0, 1, 2, 3], &[]), &edges),
        (vec![vec![0], vec![2]], vec![1, 3])
    );
}

/// A loop of open edges stays one loop, and its holes theirs.
#[test]
fn a_plain_loop_and_its_holes_are_kept_as_they_are() {
    let edges = [
        line(0, 1),
        line(1, 2),
        line(2, 3),
        line(3, 0),
        line(4, 5),
        line(5, 6),
        line(6, 4),
        rim(7, 0.5),
    ];
    assert_eq!(
        face_boundary_loops(&face(&[0, 1, 2, 3], &[&[4, 5, 6], &[7]]), &edges),
        (vec![vec![0, 1, 2, 3], vec![4, 5, 6], vec![7]], vec![])
    );
}

/// Two closed curves of open edges in one list close where each chain
/// returns to a vertex it has left.
#[test]
fn two_closed_chains_in_one_list_are_two_loops() {
    let edges = [
        line(0, 1),
        line(1, 2),
        line(2, 0),
        line(3, 4),
        line(4, 5),
        line(5, 3),
    ];
    assert_eq!(
        face_boundary_loops(&face(&[0, 1, 2, 3, 4, 5], &[]), &edges),
        (vec![vec![0, 1, 2], vec![3, 4, 5]], vec![])
    );
}

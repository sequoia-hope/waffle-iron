//! The render sub-resolution rule at the body's coordinate scale
//! (`body_subresolution_gate`).
//!
//! A face's own gate reads the rule at the face's scale. A face that stays
//! near the origin has a lower floor than its body, and a triangle between
//! the two floors is one the oracle refuses when it reads the body.
use super::{body_subresolution_gate, render_height_floor, render_subresolution_triangle};
use crate::arena::FaceId;
use crate::error::KernelV2Error;
use crate::tessellate::{FaceRange, RenderMesh};

/// A needle 6e-9 tall on a 1e-4 base, on a face that reaches 5 mm.
const NEEDLE: [[f64; 3]; 3] = [
    [0.005, 0.0, 0.0],
    [0.0049, 0.0, 0.0],
    [0.00495, 6.0e-9, 0.0],
];
/// A healthy triangle that reaches 20 mm.
const FAR: [[f64; 3]; 3] = [[0.02, 0.0, 0.0], [0.02, 0.01, 0.0], [0.01, 0.01, 0.0]];

fn mesh_of(faces: &[(FaceId, [[f64; 3]; 3])]) -> RenderMesh {
    let mut mesh = RenderMesh::default();
    for (face, tri) in faces {
        let base = mesh.num_vertices() as u32;
        let start = mesh.indices.len() as u32;
        for p in tri {
            mesh.positions.extend_from_slice(p);
            mesh.normals.extend_from_slice(&[0.0, 0.0, 1.0]);
        }
        mesh.indices.extend_from_slice(&[base, base + 1, base + 2]);
        mesh.face_ranges.push(FaceRange {
            face: *face,
            start,
            count: 3,
        });
    }
    mesh
}

#[test]
fn a_needle_above_its_faces_floor_and_below_its_bodys_is_refused_at_its_face() {
    let [a, b, c] = NEEDLE;
    // The face's own gate lets it through: 6e-9 is above four f32 ulps of 5 mm.
    let face_floor = render_height_floor(NEEDLE.iter());
    assert!(face_floor < 6.0e-9, "face floor {face_floor:e}");
    assert!(!render_subresolution_triangle(a, b, c, face_floor));
    // Alone, the needle's face is the whole body and the body's floor is the face's.
    assert_eq!(
        body_subresolution_gate(&mesh_of(&[(FaceId(7), NEEDLE)])),
        Ok(())
    );

    // Beside a face that reaches 20 mm the floor is 9.5e-9, and the needle is under it.
    let body = mesh_of(&[(FaceId(3), FAR), (FaceId(7), NEEDLE)]);
    let body_floor = render_height_floor(NEEDLE.iter().chain(FAR.iter()));
    assert!(body_floor > 6.0e-9, "body floor {body_floor:e}");
    assert!(matches!(
        body_subresolution_gate(&body),
        Err(KernelV2Error::TessellationFailed {
            face: FaceId(7),
            ..
        })
    ));
}

#[test]
fn a_body_of_healthy_triangles_passes() {
    assert_eq!(
        body_subresolution_gate(&mesh_of(&[(FaceId(3), FAR)])),
        Ok(())
    );
}

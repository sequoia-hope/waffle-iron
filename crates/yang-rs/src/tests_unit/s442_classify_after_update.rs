//! Roadmap F1, increment I3b (`specs/yang_442_classify_after_update.md` §6):
//! Stage 4 on the whole arrangement, the op's triangles kept after the
//! §4.4.1 update — Yang §4.4.2's order
//! (`refs/text/yang2025_hybrid_boolean.txt:574-578`). Wired 2026-12-10
//! (`crate::boolean::CLASSIFY_AFTER_UPDATE`); the order this kernel ran
//! before, classifying first, is kept behind a test-only switch as a
//! differential oracle.

use cad_primitives::{BoolOp, Point3};
use cherchi_rs::Mesh;

use crate::boolean::{
    cancel_subresolution_pleats, cancel_subresolution_pleats_scoped, CLASSIFY_AFTER_UPDATE_IN_TEST,
    CLASSIFY_AFTER_UPDATE_RUNS,
};
use crate::brep::{
    InputId, TriangleAttribution, TriangleAttributionMap, TriangleErrorBoundMap, TriangleSideLabel,
    TriangleSideLabelMap,
};
use crate::errors::YangError;
use crate::stage5_topology::keep_op_triangles_after_update;
use crate::tests_unit::n2_junction::{rj_box, rj_cylinder};

fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

/// Runs this thread's booleans in the I3b order until dropped.
struct ClassifyAfterUpdate;

impl ClassifyAfterUpdate {
    fn on() -> Self {
        CLASSIFY_AFTER_UPDATE_IN_TEST.with(|c| c.set(Some(true)));
        Self
    }
}

impl Drop for ClassifyAfterUpdate {
    fn drop(&mut self) {
        CLASSIFY_AFTER_UPDATE_IN_TEST.with(|c| c.set(None));
    }
}

/// Runs this thread's booleans classifying FIRST — the order before
/// 2026-12-10, kept as a differential oracle — until dropped.
struct ClassifyFirst;

impl ClassifyFirst {
    fn on() -> Self {
        CLASSIFY_AFTER_UPDATE_IN_TEST.with(|c| c.set(Some(false)));
        Self
    }
}

impl Drop for ClassifyFirst {
    fn drop(&mut self) {
        CLASSIFY_AFTER_UPDATE_IN_TEST.with(|c| c.set(None));
    }
}

const TETRA: [[u32; 3]; 4] = [[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]];

/// Operand A: a tetrahedron wholly outside B. Operand B: a small
/// tetrahedron wholly inside A. No triangle of one touches the other, so
/// the arrangement is the two shells with one side label each.
struct Nested {
    mesh: Mesh,
    attribution: TriangleAttributionMap,
    side_labels: TriangleSideLabelMap,
    tri_bounds: TriangleErrorBoundMap,
}

fn nested() -> Nested {
    let mut verts = vec![
        pt(0.0, 0.0, 0.0),
        pt(8.0, 0.0, 0.0),
        pt(0.0, 8.0, 0.0),
        pt(0.0, 0.0, 8.0),
    ];
    verts.extend([
        pt(1.0, 1.0, 1.0),
        pt(2.0, 1.0, 1.0),
        pt(1.0, 2.0, 1.0),
        pt(1.0, 1.0, 2.0),
    ]);
    let mut tris: Vec<[u32; 3]> = TETRA.to_vec();
    tris.extend(TETRA.iter().map(|t| t.map(|v| v + 4)));
    let a_label = TriangleSideLabel {
        cherchi_patch: 0,
        inside: [false, false],
        surface: [true, false],
        sheet_opposite: None,
    };
    let b_label = TriangleSideLabel {
        cherchi_patch: 1,
        inside: [true, false],
        surface: [false, true],
        sheet_opposite: None,
    };
    let attr = |input: InputId, face: u32| Some(TriangleAttribution { input, face });
    Nested {
        mesh: Mesh::new(verts, tris),
        attribution: TriangleAttributionMap {
            attributions: (0..4)
                .map(|f| attr(InputId::A, f))
                .chain((0..4).map(|f| attr(InputId::B, f)))
                .collect(),
        },
        side_labels: TriangleSideLabelMap {
            labels: [a_label; 4].into_iter().chain([b_label; 4]).collect(),
        },
        tri_bounds: TriangleErrorBoundMap::from_bounds(
            (0..8).map(|i| f64::from(i) * 0.5).collect(),
        ),
    }
}

fn keep(n: &mut Nested, op: BoolOp, stage4_ran: bool) -> Result<usize, YangError> {
    keep_op_triangles_after_update(
        &mut n.mesh,
        &mut n.attribution,
        &mut n.side_labels,
        &mut n.tri_bounds,
        &mut Vec::new(),
        None,
        &std::collections::BTreeSet::new(),
        op,
        stage4_ran,
    )
}

/// §4.4.2 (`:574-578`): the triangles an op retains are read from the side
/// labels the arrangement gave them, after Stage 4. Union keeps A's shell,
/// intersection B's, and `A − B` both with B's reversed — and the three maps
/// that ride the triangles stay 1:1 with what is kept, unreferenced vertices
/// gone.
#[test]
fn keep_after_update_retains_and_orients_by_side_label() {
    let b_shell: Vec<[u32; 3]> = TETRA.iter().map(|t| t.map(|v| v + 4)).collect();

    let mut u = nested();
    assert!(matches!(keep(&mut u, BoolOp::Union, true), Ok(0)));
    assert_eq!(u.mesh.tris, TETRA.to_vec(), "union: A's shell, as wound");
    assert_eq!(u.mesh.verts.len(), 4, "B's vertices are compacted out");
    assert!(u
        .attribution
        .attributions
        .iter()
        .all(|a| a.is_some_and(|a| a.input == InputId::A)));
    assert_eq!(u.tri_bounds.bounds, vec![0.0, 0.5, 1.0, 1.5]);
    assert_eq!(u.side_labels.labels.len(), 4);

    let mut i = nested();
    assert!(matches!(keep(&mut i, BoolOp::Intersect, true), Ok(0)));
    assert_eq!(i.mesh.tris, TETRA.to_vec(), "intersection: B's shell alone");
    assert_eq!(i.mesh.verts[0].as_array(), [1.0, 1.0, 1.0]);
    assert!(i
        .attribution
        .attributions
        .iter()
        .all(|a| a.is_some_and(|a| a.input == InputId::B)));
    assert_eq!(i.tri_bounds.bounds, vec![2.0, 2.5, 3.0, 3.5]);

    let mut s = nested();
    assert!(matches!(keep(&mut s, BoolOp::Subtract, true), Ok(0)));
    assert_eq!(s.mesh.tris.len(), 8);
    assert_eq!(s.mesh.tris[..4], TETRA, "A − B: A's shell as wound");
    let reversed: Vec<[u32; 3]> = b_shell.iter().map(|t| [t[0], t[2], t[1]]).collect();
    assert_eq!(s.mesh.tris[4..], reversed[..], "A − B: B's shell reversed");
    assert_eq!(s.side_labels.labels.len(), 8);
    assert_eq!(s.attribution.attributions.len(), 8);
    assert_eq!(s.tri_bounds.bounds.len(), 8);
}

/// §4.4.3: where Stage 4 ran, the kept mesh is closed or the build stops. A
/// lines-only build is not gated here — Stage 4 did not run and nothing was
/// updated (today's order gates it nowhere either).
#[test]
fn keep_after_update_gates_the_kept_mesh_where_stage4_ran() {
    let open = || {
        let mut n = nested();
        n.mesh.tris.remove(3);
        n.attribution.attributions.remove(3);
        n.side_labels.labels.remove(3);
        n.tri_bounds.bounds.remove(3);
        n
    };
    assert!(
        matches!(
            keep(&mut open(), BoolOp::Union, true),
            Err(YangError::NonManifoldOutput)
        ),
        "an open kept shell stops where Stage 4 ran"
    );
    // The missing triangle is A's; B's shell is whole.
    assert!(matches!(keep(&mut open(), BoolOp::Intersect, true), Ok(0)));
    assert!(matches!(keep(&mut open(), BoolOp::Union, false), Ok(0)));
}

/// §4.5.5: a kept overlap triangle (on both surfaces) is one sheet of two,
/// and which one is retained is read from its resolved orientation. One
/// that carries none stops the build; it is never guessed.
#[test]
fn keep_after_update_refuses_an_unresolved_overlap_sheet() {
    let mut n = nested();
    n.side_labels.labels[2].surface = [true, true];
    assert!(matches!(
        keep(&mut n, BoolOp::Union, true),
        Err(YangError::FaceResolutionFailed { tri: 2 })
    ));
    // Resolved as same-normal: union keeps it.
    let mut n = nested();
    n.side_labels.labels[2].surface = [true, true];
    n.side_labels.labels[2].sheet_opposite = Some(false);
    assert!(matches!(keep(&mut n, BoolOp::Union, true), Ok(0)));
    assert_eq!(n.mesh.tris.len(), 4);
}

/// The sub-resolution pleat (I6.6) pairs a sliver of each operand on one
/// triple. On the whole arrangement the two are sheets of different sides
/// awaiting classification (`:574-578`): scoped by side they are left alone,
/// and in one scope — the kept mesh — they cancel as before.
#[test]
fn pleat_cancellation_is_scoped_to_one_side() {
    let x = 0.002098864222810959_f64;
    let build = || {
        let verts = vec![
            pt(0.0, 0.0, 0.0),
            pt(1.0, 0.0, 0.0),
            pt(0.0, 1.0, 0.0),
            pt(0.0, 0.0, 1.0),
            pt(x, -0.0021517584090181025, -0.0012358681872400303),
            pt(
                f64::from_bits(x.to_bits() + 1),
                -0.0021517584090181016,
                -0.0012358681872400305,
            ),
            pt(
                f64::from_bits(x.to_bits() + 2),
                -0.0021517584090181016,
                -0.0012358681872400305,
            ),
        ];
        let mut tris: Vec<[u32; 3]> = vec![[4, 5, 6], [4, 6, 5]];
        tris.extend(TETRA);
        let orig: Vec<usize> = vec![900, 901, 10, 11, 12, 13];
        let remap: Vec<Option<u32>> = (0..7u32).map(Some).collect();
        (verts, tris, orig, remap)
    };

    let (mut v, mut t, mut o, mut r) = build();
    let by_side = |orig: usize| u8::from(orig == 900);
    assert_eq!(
        cancel_subresolution_pleats_scoped(&mut v, &mut t, &mut o, &mut r, &by_side),
        Ok(0),
        "two sides: nothing is paired"
    );
    assert_eq!(t.len(), 6);
    assert_eq!(v.len(), 7);

    let (mut v, mut t, mut o, mut r) = build();
    assert_eq!(
        cancel_subresolution_pleats_scoped(&mut v, &mut t, &mut o, &mut r, &|_| 0),
        Ok(2),
        "one side: the pair cancels"
    );
    let (mut v2, mut t2, mut o2, mut r2) = build();
    assert_eq!(
        cancel_subresolution_pleats(&mut v2, &mut t2, &mut o2, &mut r2),
        Ok(2)
    );
    assert_eq!(
        (v, t, o, r),
        (v2, t2, o2, r2),
        "the unscoped form is one scope"
    );
}

fn signed_volume(mesh: &Mesh) -> f64 {
    mesh.tris
        .iter()
        .map(|t| {
            let [a, b, c] = t.map(|v| mesh.verts[v as usize].as_array());
            (a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]))
                / 6.0
        })
        .sum()
}

/// The two orders agree where the dropped side holds nothing Stage 4 has to
/// repair: a cylinder through a box (Stage 4 runs), two crossing boxes
/// (lines only) and two boxes sharing part of a face (the §4.5.5 sheet), in
/// every op. Same face count, same volume.
#[test]
fn classify_after_update_agrees_with_classify_first_on_plain_crossings() {
    let backend = crate::native_backend().expect("native backend");
    let pairs = [
        (
            "cylinder through a box",
            rj_box([-1.0, -1.0, 0.0], [1.0, 1.0, 1.0]),
            rj_cylinder([0.1, 0.05, -0.5], [0.0, 0.0, 1.0], 0.4, 2.0),
        ),
        (
            "crossing boxes",
            rj_box([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
            rj_box([1.0, 1.0, 1.0], [3.0, 3.0, 3.0]),
        ),
        (
            "boxes sharing part of a face",
            rj_box([0.0, 0.0, 0.0], [2.0, 2.0, 2.0]),
            rj_box([1.0, 0.0, 0.0], [3.0, 2.0, 2.0]),
        ),
    ];
    for (what, a, b) in &pairs {
        for op in [BoolOp::Union, BoolOp::Intersect, BoolOp::Subtract] {
            let runs = || CLASSIFY_AFTER_UPDATE_RUNS.with(|c| c.get());
            let runs_at_start = runs();
            let first = {
                let _order = ClassifyFirst::on();
                crate::boolean(a, b, op, &backend)
                    .unwrap_or_else(|e| panic!("{what} {op:?}, classify first: {e:?}"))
            };
            assert_eq!(
                runs(),
                runs_at_start,
                "classifying first runs the old order"
            );
            let after = crate::boolean(a, b, op, &backend)
                .unwrap_or_else(|e| panic!("{what} {op:?}, classify after update: {e:?}"));
            assert!(
                runs() > runs_at_start,
                "{what} {op:?}: the production order classifies after the update"
            );
            assert_eq!(
                after.faces().len(),
                first.faces().len(),
                "{what} {op:?}: face count"
            );
            let (v_first, v_after) = (
                signed_volume(first.as_mesh()),
                signed_volume(after.as_mesh()),
            );
            assert!(v_first > 0.0, "{what} {op:?}: a positive volume");
            assert!(
                (v_after - v_first).abs() <= 1e-9 * v_first,
                "{what} {op:?}: volume {v_after} against {v_first}"
            );
        }
    }
}

/// The C0058 pair (two equal cylinders tangent at two points) on the whole
/// arrangement. A relocated intersection point lands 7.66e-3 past a minted
/// tangent point; the §4.5.3 sweep removes its two neighbours onto the
/// tangent point, which leaves the curve running out to it and back
/// (`refs/text/yang2025_hybrid_boolean.txt:746-751`: its next point is the
/// curve's endpoint, so the point itself is removed). Left in place it is
/// an interior vertex of the one patch whose triangles around it do not
/// cancel — A inside B, which union drops — at a position across A's seam,
/// and the build ends `RefinementExhausted` on a boundary-domain failure.
#[test]
fn a_curve_left_running_out_and_back_loses_its_point_on_the_whole_arrangement() {
    let backend = crate::native_backend().expect("native backend");
    let r = 0.4;
    let a = rj_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], r, 2.0);
    let b = rj_cylinder(
        [-0.8749999999999999, 0.0, -0.5155444566227678],
        [0.49999999999999994, 0.0, 0.8660254037844387],
        r,
        3.5,
    );
    let _order = ClassifyAfterUpdate::on();
    let out = crate::boolean(&a, &b, BoolOp::Union, &backend)
        .unwrap_or_else(|e| panic!("C0058 pair, union, classify after update: {e:?}"));
    // The exact union: πr²(2 + 3.5) less the common part, 0.6358139 by
    // quadrature. The lens of the two infinite cylinders (16r³ / 3 sin 30°
    // = 0.6826667, the figure the corpus meta's 2.0819349 was built from)
    // reaches r / tan 15° = 1.49 along A's axis either way from the
    // crossing at z = 1 and A's caps at z = 0 and z = 2 cut its two tips
    // off. The mesh under-fills by its chords.
    let (vol, expect) = (signed_volume(out.as_mesh()), 2.128787640385263);
    assert!(
        vol <= expect * 1.005 && vol >= 0.90 * expect,
        "union volume {vol} against {expect}"
    );
}

/// The per-operand shell gate counts an edge that two side-label patches
/// each cross as their own interior diagonal as two edges of the glued
/// surface. The failure site of a shell it refuses is read with the same
/// count: on the gate's own fixture (two quads glued along their boundary,
/// both cut by the diagonal 0–2) the labelled reader passes the shell the
/// gate passes and names the faces of the one it refuses. Read with the
/// plain count, a shell the gate refuses can come out even — it did on
/// R0061 with Stage 4 on the whole arrangement — and then names no face,
/// which leaves the §4.5.2 loop nothing to refine.
#[test]
fn a_refused_operand_shell_names_its_faces_by_the_gates_own_count() {
    use crate::boolean::failures::{euler_sites, euler_sites_with_patch_labels};
    let verts = vec![
        pt(0.0, 0.0, 0.0),
        pt(1.0, 0.0, 0.0),
        pt(1.0, 1.0, 0.0),
        pt(0.0, 1.0, 0.0),
    ];
    let tris = vec![[0, 2, 1], [0, 3, 2], [0, 1, 2], [0, 2, 3]];
    let mesh = Mesh::new(verts, tris);
    let attribution = TriangleAttributionMap {
        attributions: (0..4)
            .map(|_| {
                Some(TriangleAttribution {
                    input: InputId::B,
                    face: 7,
                })
            })
            .collect(),
    };
    let label = |patch: u32, inside_a: bool| TriangleSideLabel {
        cherchi_patch: patch,
        inside: [inside_a, false],
        surface: [false, true],
        sheet_opposite: None,
    };
    let (out, inn) = (label(10, false), label(11, true));
    let two_patches = TriangleSideLabelMap {
        labels: vec![out, out, inn, inn],
    };
    let one_patch = TriangleSideLabelMap {
        labels: vec![out; 4],
    };
    let gate = |labels: &TriangleSideLabelMap| {
        crate::stage4_relocate::check_watertight_2manifold_per_operand(
            &mesh,
            &attribution,
            labels,
            false,
            None,
        )
    };

    // Two patches: a sphere. The gate passes it and the labelled reader has
    // no site; the plain count reads the diagonal once and calls it χ = 3.
    assert!(gate(&two_patches).is_ok());
    assert!(
        euler_sites_with_patch_labels(&mesh, &attribution, Some(&two_patches.labels)).is_empty()
    );
    assert_eq!(euler_sites(&mesh, &attribution).len(), 1);

    // One patch: the same triangles are a fold. The gate refuses it and the
    // site names the face.
    assert!(matches!(
        gate(&one_patch),
        Err(YangError::NonManifoldOutput)
    ));
    let sites = euler_sites_with_patch_labels(&mesh, &attribution, Some(&one_patch.labels));
    assert_eq!(sites.len(), 1);
    assert_eq!(sites[0].faces, vec![(InputId::B, 7)]);
}

/// P0038's third boolean, turned a quarter about x so that the helper
/// cylinder's seam is the case's. A plane of A cuts the cylinder along a
/// ruling that ends on an edge of A. The cylinder's mesh holds the ruling as
/// an edge up to that end; one facet beyond it dips through the plane and
/// meets A's edge again, 0.02 off. Both meetings relocate to the one corner
/// (A's two faces and the cylinder) and are merged as one point (§4.3.3),
/// which leaves the curve between them running out to its one point and back
/// (`refs/text/yang2025_hybrid_boolean.txt:746-751`: the point is removed).
/// Left in place the point lies on the ruling, between its two ends, and a
/// triangle of A's plane on the side inside the cylinder has zero area:
/// `A ∩ B` stopped on it classifying first, and every op classifying after
/// the update.
#[test]
fn merging_the_two_ends_of_a_curve_removes_the_point_between_them() {
    let backend = crate::native_backend().expect("native backend");
    let turn = |p: [f64; 3]| [p[0], -p[2], p[1]];
    let prism = crate::tests_unit::s455_edge_in_plane::prism;
    let diamond = prism(
        &[[0.7, 0.0], [0.0, 0.7], [-0.7, 0.0], [0.0, -0.7]],
        [0.0, 0.0, 0.0],
        turn([1.0, 0.0, 0.0]),
        turn([0.0, 1.0, 0.0]),
        0.8,
    );
    let o = [0.3, -0.4, 0.7];
    let unit = |p: [f64; 3]| {
        let d = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        [d[0] / l, d[1] / l, d[2] / l]
    };
    let tilted = prism(
        &[[0.8, 0.0], [0.0, 0.8], [-0.8, 0.0], [0.0, -0.8]],
        turn(o),
        turn(unit([
            1.099001871102276,
            -0.36004990644488605,
            0.6999999999999998,
        ])),
        turn(unit([
            0.26805429748899146,
            0.23891405022017526,
            0.2196164984907057,
        ])),
        2.0,
    );
    let a = crate::boolean(&diamond, &tilted, BoolOp::Union, &backend).expect("A");
    let b = rj_cylinder(turn([-0.6, -0.53, 0.92]), [1.0, 0.0, 0.0], 1.0, 1.4);
    let volume = |op: BoolOp, what: &str| {
        let out = crate::boolean(&a, &b, op, &backend)
            .unwrap_or_else(|e| panic!("P0038 pair, {what}: {e:?}"));
        signed_volume(out.as_mesh())
    };

    // Classify first: the part of A inside B and the part outside it add up
    // to A, whose faces are planes.
    let inside = volume(BoolOp::Intersect, "intersect");
    let outside = volume(BoolOp::Subtract, "subtract");
    let whole = signed_volume(a.as_mesh());
    assert!(
        (inside + outside - whole).abs() <= 1e-9 * whole,
        "A∩B {inside} + A−B {outside} against A {whole}"
    );

    // Classify after the update: the op that drops the patch meets it too.
    let union = volume(BoolOp::Union, "union");
    let _order = ClassifyAfterUpdate::on();
    let after = volume(BoolOp::Union, "union, classify after update");
    assert!(
        (after - union).abs() <= 1e-9 * union,
        "union {after} classifying after the update against {union}"
    );
}

/// `tests/s43_curve_domain.rs`'s cylinder on a box top (the F0076 site moved
/// rigidly), turned 10° about z so that the helper cylinder's seam leaves no
/// regular rim sample in the 12° window where the base rim is outside the
/// box's wall. The chord between the two minted rim samples lies in the wall
/// plane; the output types it wall ∩ cylinder, an arc that leaves the
/// cylinder face across its base rim, and the curve-domain certificate (T9)
/// refuses that body. On the whole arrangement the chord is also an edge of
/// the cylinder's own base rim: it carries three surfaces, Stage 4 gives it
/// no curve, and a certificate read there passes the nine-face body with the
/// sliver of the base disc missing. Read on the kept mesh, where the edge
/// has the two faces the output gives it, the certificate fires under either
/// order and the union has the sliver.
#[test]
fn a_curve_on_an_operands_own_rim_is_held_to_its_faces_after_the_keep() {
    use crate::Surface;
    let backend = crate::native_backend().expect("native backend");
    let (half_x, half_y, depth) = (
        0.114_629_883_864_957_29,
        0.126_494_443_168_207_38,
        0.177_051_792_849_347_63,
    );
    let (radius, height) = (0.115_293_319_946_664_7, 0.299_407_598_498_290_8);
    let (c, s) = (10.0_f64.to_radians().cos(), 10.0_f64.to_radians().sin());
    let turn = |p: [f64; 3]| [c * p[0] + s * p[1], -s * p[0] + c * p[1], p[2]];
    let (ax, ay) = (0.902_f64.to_radians().sin(), 2.276_f64.to_radians().sin());
    let axis = turn([ax, ay, (1.0 - ax * ax - ay * ay).sqrt()]);
    let prism = crate::tests_unit::s455_edge_in_plane::prism;
    let a = prism(
        &[
            [-half_x, -half_y],
            [half_x, -half_y],
            [half_x, half_y],
            [-half_x, half_y],
        ],
        [0.0, 0.0, 0.0],
        turn([1.0, 0.0, 0.0]),
        turn([0.0, 1.0, 0.0]),
        depth,
    );
    let b = rj_cylinder([0.0, 0.0, depth], axis, radius, height);
    // Faces of the union on the cylinder's base plane: the half of the disc
    // above the box top, and the sliver outside the wall.
    let on_base = |out: &crate::BRep| {
        out.faces()
            .iter()
            .filter(|f| match f.surface {
                Surface::Plane { normal, d } => {
                    let n = normal.as_array();
                    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
                    let along = (n[0] * axis[0] + n[1] * axis[1] + n[2] * axis[2]) / l;
                    (along.abs() - 1.0).abs() < 1e-9 && ((n[2] * depth + d) / l).abs() < 1e-9
                }
                _ => false,
            })
            .count()
    };
    let check = |what: &str| {
        let out = crate::boolean(&a, &b, BoolOp::Union, &backend)
            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
        assert_eq!(on_base(&out), 2, "{what}: faces on the base plane");
        assert_eq!(out.faces().len(), 10, "{what}: face count");
    };
    check("classify first");
    let _order = ClassifyAfterUpdate::on();
    check("classify after the update");
}

/// The reader of the sites a same-point merge is about to make: an open
/// chain of two intersection edges of one surface pair whose ends the merge
/// joins, where the two surfaces cross at the point between them — and only
/// that. A longer chain stays a ring the sweep reads; a chain of an
/// operand's own edges is no curve of the two surfaces; and where the
/// surfaces are tangent at the point the two edges are the two sides of a
/// tangent contact, which §4.5.3 has no direction to judge.
#[test]
fn a_merge_of_a_curves_two_ends_is_read_as_out_and_back() {
    use crate::stage4_correct::{out_and_back_after_merge, CurveChains};
    use crate::Surface;
    use cad_primitives::Vector3;
    use std::collections::BTreeMap;
    // A's plane z = 0 against three surfaces of B: a plane that crosses it,
    // a cylinder of radius 1 about the x axis lifted to touch it along
    // y = 0, and (for the chain of four) the crossing plane again.
    let floor = (
        InputId::A,
        Surface::Plane {
            normal: Vector3::new(0.0, 0.0, 1.0),
            d: 0.0,
        },
    );
    let wall = (
        InputId::B,
        Surface::Plane {
            normal: Vector3::new(0.0, 1.0, 0.0),
            d: 0.0,
        },
    );
    let touching = (
        InputId::B,
        Surface::Cylinder {
            axis_point: pt(0.0, 0.0, 1.0),
            axis_dir: Vector3::new(1.0, 0.0, 0.0),
            radius: 1.0,
        },
    );
    // Every vertex on the line y = z = 0, which all three curves share.
    let verts: Vec<Point3> = (0..32).map(|k| pt(f64::from(k), 0.0, 0.0)).collect();
    let mesh = Mesh::new(verts, Vec::new());
    let mut incidence = BTreeMap::new();
    for e in [(1, 2), (2, 3), (4, 5), (5, 6), (6, 7), (10, 11), (11, 12)] {
        incidence.insert(e, vec![floor, wall]);
    }
    for e in [(14, 15), (15, 16)] {
        incidence.insert(e, vec![floor, touching]);
    }
    for e in [(20, 21), (21, 22)] {
        incidence.insert(e, vec![floor]);
    }
    let chains = CurveChains {
        chains: vec![
            (vec![1, 2, 3], false),    // ends 1 and 3, one point: the site
            (vec![4, 5, 6, 7], false), // ends 4 and 7, two points
            (vec![20, 21, 22], false), // A's own edges
            (vec![10, 11, 12], false), // ends that stay apart
            (vec![14, 15, 16], false), // the two sides of a tangent contact
        ],
        incidence,
        curves: BTreeMap::new(),
        walk: [0; 4],
    };
    let merge: BTreeMap<u32, u32> = [(3, 1), (7, 4), (22, 20), (16, 14)].into_iter().collect();
    assert_eq!(
        out_and_back_after_merge(&mesh, &chains, &merge),
        vec![(2, 1)]
    );
    // The point merged onto the same vertex as the ends: nothing is left.
    let all: BTreeMap<u32, u32> = [(3, 1), (2, 1)].into_iter().collect();
    assert!(out_and_back_after_merge(&mesh, &chains, &all).is_empty());
    assert!(out_and_back_after_merge(&mesh, &chains, &BTreeMap::new()).is_empty());
}

/// F0060's pair: a cylinder with caps at z = ±0.3 and an equal cylinder on
/// a horizontal axis, whose side is tangent to both cap planes along a
/// diameter. `A − B` keeps all four triangles of each tangent line, and the
/// result is pinched there: one copy of the line per sheet (owner,
/// 2026-11-26). On the whole arrangement the line is interior to a patch of
/// each operand, so the split runs at Stage-4 entry on the lines the op
/// keeps whole (spec `yang_442_classify_after_update.md` §6.4, owner
/// 2026-12-10); `A ∪ B` keeps one operand's side of each line and leaves it
/// whole.
///
/// Union builds the same body under either order. Subtract builds at natural
/// density classifying after the update — before the entry split it refused B's
/// shell there and was adopted, WRONG, at the third rung — with the same
/// faces and a volume within the meshes' chord tolerance: B's patches by the
/// bottom line are rebuilt as fans to the crossing curve, inside d_ε but not
/// the mesh classify-first makes, and that line keeps two points the
/// classify-first body dissolves (spec §6.4, "What remains"). Intersect
/// refuses this pair under classify-first already (`NonManifoldOutput`) and
/// is not read here.
#[test]
fn a_line_pinch_the_op_keeps_is_split_before_the_merges_on_the_whole_arrangement() {
    let backend = crate::native_backend().expect("native backend");
    let a = rj_cylinder([0.0, 0.0, -0.3], [0.0, 0.0, 1.0], 0.3, 0.6);
    // B on the x axis: the helper puts B's seam on the top tangent line,
    // so a ruling of B's mesh lies along it, and A's seam (+y) is clear of
    // both lines' ends.
    let b = rj_cylinder([-0.3, 0.0, 0.0], [1.0, 0.0, 0.0], 0.3, 0.6);
    let build = |op: BoolOp, after: bool| {
        let runs = || CLASSIFY_AFTER_UPDATE_RUNS.with(|c| c.get());
        let at_start = runs();
        let out = if after {
            crate::boolean(&a, &b, op, &backend)
        } else {
            let _order = ClassifyFirst::on();
            crate::boolean(&a, &b, op, &backend)
        }
        .unwrap_or_else(|e| panic!("F0060 pair {op:?}, after the update {after}: {e:?}"));
        // One Stage-4 run classifying after the update: natural density, no rung.
        assert_eq!(
            runs() - at_start,
            usize::from(after),
            "F0060 pair {op:?}: runs"
        );
        out
    };

    let (first, after) = (build(BoolOp::Union, false), build(BoolOp::Union, true));
    assert_eq!(
        (after.faces().len(), after.edges().len()),
        (first.faces().len(), first.edges().len()),
        "F0060 pair Union: faces, edges"
    );
    let (v_first, v_after) = (
        signed_volume(first.as_mesh()),
        signed_volume(after.as_mesh()),
    );
    assert!(
        (v_after - v_first).abs() <= 1e-9 * v_first,
        "F0060 pair Union: volume {v_after} against {v_first}"
    );

    let (first, after) = (
        build(BoolOp::Subtract, false),
        build(BoolOp::Subtract, true),
    );
    assert_eq!(
        after.faces().len(),
        first.faces().len(),
        "F0060 pair Subtract: faces"
    );
    let (v_first, v_after) = (
        signed_volume(first.as_mesh()),
        signed_volume(after.as_mesh()),
    );
    // The exact A − B is πr²h − 16r³/3; both meshes fall short of it by their
    // chords, and by no more than the coarser one's.
    let exact = std::f64::consts::PI * 0.09 * 0.6 - 16.0 * 0.027 / 3.0;
    for (what, v) in [("classify first", v_first), ("after the update", v_after)] {
        assert!(
            v > 0.9 * exact && v < exact,
            "F0060 pair Subtract, {what}: volume {v} against exact {exact}"
        );
    }
}

//! PR-KV6a RED oracles — revolve: polygon profiles with axis-aligned edges
//! swept about an in-plane axis, partial angles (0, 2π) AND full 360°.
//!
//! ## Scope (corpus-derived + user decision 2026-06-11)
//!
//! The 38 assay revolve cases generate: axis = the sketch-plane x-basis,
//! offset 1.5×profile_size along the in-plane perpendicular (profile
//! strictly on one side), rectangle profiles whose edges are exactly
//! parallel/perpendicular to the axis, partial angles 30–360° exclusive.
//! Full 360° is additionally in scope because the app's revolve dialog
//! defaults to it. Since KV6c (cones), KV6a-tilted (§8 below,
//! non-alternating full-turn profiles), and KV6d closed torus
//! (`tests/kv6d_closed_torus.rs`) the remaining typed walls are: ON-AXIS
//! full-turn circle profiles (sphere — KV6d increment 2), consecutive
//! annular edges, and axis touching or crossing the profile
//! (an ERROR, not NotSupported — F0073/F0074 pin `expect_rebuild_error`).
//!
//! ## Output vocabulary
//!
//! Partial revolve of an offset rectangle = exactly the KV5b partial-patch
//! vocabulary: 2 planar end caps, 2 partial-cylinder laterals (outer
//! `reversed: false`, inner `reversed: true`), 2 planar annular-sector
//! faces, 4 sweep [`Curve::Arc`] edges (forward traversal CCW around +â).
//! V=2k, E=3k, F=k+2, χ=2 (k = profile edge count).
//!
//! Full 360° of an offset rectangle is a genus-1 washer in the KV5a
//! canonical vocabulary: 2 annular caps (outer circle loop + circle ring),
//! outer + inner full cylinders, 4 full-circle rims; V=4, E=6, F=4, R=2,
//! G=1 ⇒ V−E+F−R = 0 = 2(S−G).
//!
//! ## Oracle groups
//!
//! 1. Topology + validation census (partial + full)
//! 2. Analytic volume: Pappus `V = α·R̄·A = α(r₂²−r₁²)h/2` via
//!    `geom::signed_volume` (tessellation-independent) — bitwise-adjacent
//!    (≤1e-12 rel) for partial; bitwise `9π` for the exact 360 fixture
//! 3. Tessellation: watertight position-paired mesh, positive volume in the
//!    chord band, quadratic convergence, at 90°, 350° (major-arc sectors),
//!    and 360° (annular caps)
//! 4. Rejections: typed, loud, pre-mutation (arena untouched)
//! 5. Determinism: bit-identical arenas and meshes
//! 6. KV6b wall: revolve outputs do NOT enter yang booleans yet (typed)
//! 7. Legacy-trait adapter: revolve_face end-to-end, error mapping
//!    (axis-through-profile must NOT carry the NotSupported marker)

use std::f64::consts::PI;

use cad_primitives::{BoolOp, Point2, Point3, Vector3};
use kernel_v2::{
    boolean_op, extrude, geom, revolve, tessellate, tessellate_with_chord_tolerance, to_yang_brep,
    validate_solid, BrepArena, Curve, KernelV2Error, Profile, RenderMesh, RevolveResult, Surface,
};

// =========================================================================
// Fixtures
// =========================================================================

/// Inner radius, outer radius, axial extent of the offset rectangle.
const R1: f64 = 1.0;
const R2: f64 = 2.0;
const H: f64 = 3.0;

/// Rectangle x∈[0,3], y∈[1,2] in the XY plane (CCW), revolved about the
/// world x-axis (in-plane, profile strictly on the +y side).
fn rect_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, R1),
            Point2::new(H, R1),
            Point2::new(H, R2),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect("rect profile")
}

const AXIS_O: Point3 = Point3::new(0.0, 0.0, 0.0);
const AXIS_D: Vector3 = Vector3::new(1.0, 0.0, 0.0);

fn revolve_rect(arena: &mut BrepArena, angle: f64) -> RevolveResult {
    let profile = rect_profile();
    revolve(arena, &profile, AXIS_O, AXIS_D, angle)
        .unwrap_or_else(|e| panic!("revolve({angle}) failed: {e:?}"))
}

/// Pappus: V = α·R̄·A with R̄·A = (r₂²−r₁²)·h/2.
fn pappus_volume(angle: f64) -> f64 {
    angle * (R2 * R2 - R1 * R1) * H / 2.0
}

// =========================================================================
// Shared oracle helpers
// =========================================================================

fn mesh_signed_volume(mesh: &RenderMesh) -> f64 {
    let p = |i: u32| {
        let k = (i as usize) * 3;
        [
            mesh.positions[k],
            mesh.positions[k + 1],
            mesh.positions[k + 2],
        ]
    };
    let mut six_v = 0.0;
    for t in mesh.indices.chunks_exact(3) {
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        six_v += a[0] * (b[1] * c[2] - b[2] * c[1])
            + a[1] * (b[2] * c[0] - b[0] * c[2])
            + a[2] * (b[0] * c[1] - b[1] * c[0]);
    }
    six_v / 6.0
}

/// Watertightness by POSITION-keyed directed-edge pairing (faces emit
/// duplicated vertices). Shared ARCS agree bitwise (the KV5b twin-symmetric
/// sampling), but full-circle rim junctions are sampled CCW around OPPOSITE
/// axes by their two faces, so they agree only within trig rounding
/// (~1e-16) — keys are therefore quantized at 1e-9 absolute, far below any
/// feature scale and far above the rounding band.
fn assert_watertight(mesh: &RenderMesh, what: &str) {
    use std::collections::HashMap;
    let q = |x: f64| (x / 1e-9).round() as i64;
    let key = |i: u32| {
        let k = (i as usize) * 3;
        (
            q(mesh.positions[k]),
            q(mesh.positions[k + 1]),
            q(mesh.positions[k + 2]),
        )
    };
    let mut count: HashMap<_, i64> = HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(a), key(b));
            if ka == kb {
                continue; // degenerate edge keys are caught by the area check
            }
            *count.entry((ka, kb)).or_insert(0) += 1;
            *count.entry((kb, ka)).or_insert(0) -= 1;
        }
    }
    let unpaired = count.values().filter(|&&c| c != 0).count();
    assert_eq!(unpaired, 0, "{what}: {unpaired} unpaired directed edges");
}

fn assert_mesh_sane(mesh: &RenderMesh, what: &str) {
    assert!(!mesh.indices.is_empty(), "{what}: empty mesh");
    for v in &mesh.positions {
        assert!(v.is_finite(), "{what}: non-finite position");
    }
    for chunk in mesh.normals.chunks_exact(3) {
        let len = (chunk[0] * chunk[0] + chunk[1] * chunk[1] + chunk[2] * chunk[2]).sqrt();
        assert!(
            (len - 1.0).abs() < 1e-9,
            "{what}: non-unit normal {chunk:?}"
        );
    }
}

fn assert_rel_eq(actual: f64, expected: f64, rel: f64, what: &str) {
    let err = (actual - expected).abs();
    assert!(
        err <= rel * expected.abs(),
        "{what}: |{actual} - {expected}| = {err} > {rel} * {}",
        expected.abs()
    );
}

/// Census of typed surfaces: (planes, cylinders, reversed cylinders).
fn surface_census(
    arena: &BrepArena,
    faces: impl IntoIterator<Item = kernel_v2::FaceId>,
) -> (usize, usize, usize) {
    let (mut planes, mut cyls, mut rev) = (0, 0, 0);
    for f in faces {
        match arena.face(f).expect("face").surface {
            Some(Surface::Plane(_)) => planes += 1,
            Some(Surface::Cylinder { reversed, .. }) => {
                cyls += 1;
                if reversed {
                    rev += 1;
                }
            }
            other => panic!("untyped/unknown surface {other:?}"),
        }
    }
    (planes, cyls, rev)
}

fn all_faces(_arena: &BrepArena, r: &RevolveResult) -> Vec<kernel_v2::FaceId> {
    let mut v = vec![r.start_cap.expect("start cap"), r.end_cap.expect("end cap")];
    v.extend(r.walls.iter().copied());
    v
}

// =========================================================================
// 1. Topology + validation census
// =========================================================================

#[test]
fn partial_revolve_topology_census() {
    for angle in [PI / 2.0, PI, 1.5 * PI] {
        let mut arena = BrepArena::new();
        let r = revolve_rect(&mut arena, angle);

        let report = validate_solid(&arena, r.solid)
            .unwrap_or_else(|e| panic!("revolve({angle}) validates: {e:?}"));
        assert_eq!(report.vertices, 8, "V at {angle}");
        assert_eq!(report.edges, 12, "E at {angle}");
        assert_eq!(report.faces, 6, "F at {angle}");
        assert_eq!(report.rings, 0, "R at {angle}");
        assert_eq!(report.shells, 1);
        assert_eq!(report.genus, 0, "partial revolve is genus 0");
        assert_eq!(report.euler_lhs, 2);
        assert_eq!(report.euler_rhs, 2);

        // 4 walls (one per profile edge) + 2 caps; 4 planes + 2 cylinders,
        // exactly one of them the inner cavity-sense wall.
        assert_eq!(r.walls.len(), 4, "one wall per profile edge");
        let (planes, cyls, rev) = surface_census(&arena, all_faces(&arena, &r));
        assert_eq!((planes, cyls, rev), (4, 2, 1), "census at {angle}");

        // Cylinder walls carry the axis and the profile-edge radii.
        for f in &r.walls {
            if let Some(Surface::Cylinder {
                axis_point,
                axis_dir,
                radius,
                reversed,
            }) = arena.face(*f).expect("wall").surface
            {
                assert!(
                    radius == R1 || radius == R2,
                    "wall radius {radius} not a profile-edge radius"
                );
                assert_eq!(
                    reversed,
                    radius == R1,
                    "inner wall (r={R1}) is the cavity sense, outer is not"
                );
                assert_eq!(
                    (axis_dir.x, axis_dir.y, axis_dir.z),
                    (1.0, 0.0, 0.0),
                    "cylinder axis is the revolve axis"
                );
                // axis_point on the revolve axis (y = z = 0).
                assert_eq!((axis_point.y(), axis_point.z()), (0.0, 0.0));
            }
        }

        // Sweep arcs: 4 undirected arc edges (8 half-edges), forward
        // traversal CCW around +â = +x̂, twins exactly negated; radii are
        // the profile-vertex radii, centers on the axis.
        let mut arc_hes = 0;
        let mut plus = 0;
        let mut minus = 0;
        for slot in &arena.half_edges {
            let Some(he) = slot else { continue };
            if let Curve::Arc {
                center,
                normal,
                radius,
            } = he.curve
            {
                arc_hes += 1;
                assert!(
                    radius == R1 || radius == R2,
                    "arc radius {radius} not a profile-vertex radius"
                );
                assert_eq!((center.y(), center.z()), (0.0, 0.0), "arc center on axis");
                match (normal.x, normal.y, normal.z) {
                    (1.0, 0.0, 0.0) => plus += 1,
                    (-1.0, 0.0, 0.0) => minus += 1,
                    other => panic!("arc normal {other:?} not ±â"),
                }
            }
        }
        assert_eq!(arc_hes, 8, "8 arc half-edges (4 sweep edges)");
        assert_eq!(
            (plus, minus),
            (4, 4),
            "each arc edge has a +â and a −â side"
        );

        // Cap planes: start cap outward normal opposes the sweep velocity
        // (−ẑ for this fixture); end cap normal = R_x(angle)·(+ẑ).
        let Some(Surface::Plane(p_start)) = arena
            .face(r.start_cap.expect("start cap"))
            .expect("start")
            .surface
        else {
            panic!("start cap not planar");
        };
        assert_eq!(
            (p_start.normal.x, p_start.normal.y, p_start.normal.z),
            (0.0, 0.0, -1.0),
            "start cap outward normal at {angle}"
        );
        let Some(Surface::Plane(p_end)) = arena
            .face(r.end_cap.expect("end cap"))
            .expect("end")
            .surface
        else {
            panic!("end cap not planar");
        };
        let expect = (0.0, -angle.sin(), angle.cos());
        assert!(
            (p_end.normal.x - expect.0).abs() < 1e-12
                && (p_end.normal.y - expect.1).abs() < 1e-12
                && (p_end.normal.z - expect.2).abs() < 1e-12,
            "end cap outward normal at {angle}: got ({}, {}, {}), want {expect:?}",
            p_end.normal.x,
            p_end.normal.y,
            p_end.normal.z
        );
    }
}

#[test]
fn full_revolve_topology_census_genus_one_washer() {
    let mut arena = BrepArena::new();
    let r = revolve_rect(&mut arena, 2.0 * PI);

    let report = validate_solid(&arena, r.solid).expect("360° washer validates");
    assert_eq!(report.vertices, 4, "one seam vertex per rim circle");
    assert_eq!(report.edges, 6, "4 rim circles + 2 seam rulings");
    assert_eq!(report.faces, 4, "2 annular caps + 2 cylinders");
    assert_eq!(report.rings, 2, "one ring per annular cap");
    assert_eq!(report.shells, 1);
    assert_eq!(report.genus, 1, "a washer is a torus topologically");
    assert_eq!(report.euler_lhs, 0);
    assert_eq!(report.euler_rhs, 0);

    let (planes, cyls, rev) = surface_census(&arena, all_faces(&arena, &r));
    assert_eq!(
        (planes, cyls, rev),
        (2, 2, 1),
        "2 caps + outer/inner cylinder"
    );

    // No arcs anywhere: the 360° branch is in the full-circle vocabulary.
    for slot in &arena.half_edges {
        let Some(he) = slot else { continue };
        assert!(
            !matches!(he.curve, Curve::Arc { .. }),
            "full revolve must not contain Arc edges"
        );
    }

    // Caps are the annuli at the axial extremes, normals exactly ∓â.
    let mut cap_normals: Vec<(f64, f64, f64)> =
        [r.start_cap.expect("start cap"), r.end_cap.expect("end cap")]
            .iter()
            .map(|&f| {
                let face = arena.face(f).expect("cap");
                assert_eq!(face.inner_loops.len(), 1, "annular cap has one ring");
                let Some(Surface::Plane(p)) = face.surface else {
                    panic!("cap not planar");
                };
                (p.normal.x, p.normal.y, p.normal.z)
            })
            .collect();
    cap_normals.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
    assert_eq!(cap_normals, vec![(-1.0, 0.0, 0.0), (1.0, 0.0, 0.0)]);
}

// =========================================================================
// 2. Analytic volume (tessellation-independent)
// =========================================================================

#[test]
fn partial_volume_matches_pappus_analytically() {
    for angle in [PI / 3.0, PI / 2.0, PI, 1.75 * PI] {
        let mut arena = BrepArena::new();
        let r = revolve_rect(&mut arena, angle);
        let vol = geom::signed_volume(&arena, r.solid)
            .unwrap_or_else(|e| panic!("analytic volume at {angle}: {e:?}"));
        assert!(vol > 0.0, "outward orientation at {angle}");
        assert_rel_eq(vol, pappus_volume(angle), 1e-12, "Pappus volume");
    }
}

#[test]
fn full_volume_is_exactly_pi_r2sq_minus_r1sq_h() {
    let mut arena = BrepArena::new();
    let r = revolve_rect(&mut arena, 2.0 * PI);
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic washer volume");
    // (r₂² − r₁²)·h = 9 exactly; the rational π-coefficient path must
    // surface it bitwise (disk + ring-disk + two canonical laterals).
    assert_eq!(vol, 9.0 * PI, "washer volume == π(r₂²−r₁²)h bitwise");
}

// =========================================================================
// 3. Tessellation
// =========================================================================

#[test]
fn partial_meshes_watertight_with_volume_in_band() {
    // 350° exercises the major-arc annular sector (non-convex, sweep > π).
    for angle in [PI / 2.0, 350.0_f64.to_radians()] {
        let mut arena = BrepArena::new();
        let r = revolve_rect(&mut arena, angle);
        let mesh =
            tessellate(&arena, r.solid).unwrap_or_else(|e| panic!("tessellate at {angle}: {e:?}"));
        assert_mesh_sane(&mesh, "partial revolve mesh");
        assert_watertight(&mesh, "partial revolve mesh");
        let v = mesh_signed_volume(&mesh);
        assert!(v > 0.0, "positive mesh volume at {angle}");
        // Inscribed chords under-estimate; 2% band at the default chord
        // tolerance is generous and catches gross winding defects.
        assert_rel_eq(v, pappus_volume(angle), 2e-2, "mesh volume band");
    }
}

#[test]
fn full_mesh_watertight_with_annular_caps() {
    let mut arena = BrepArena::new();
    let r = revolve_rect(&mut arena, 2.0 * PI);
    let mesh = tessellate(&arena, r.solid).expect("tessellate 360° washer");
    assert_mesh_sane(&mesh, "washer mesh");
    assert_watertight(&mesh, "washer mesh");
    let v = mesh_signed_volume(&mesh);
    assert!(v > 0.0);
    assert_rel_eq(v, 9.0 * PI, 2e-2, "washer mesh volume band");
}

#[test]
fn mesh_volume_converges_quadratically() {
    let angle = 1.25 * PI;
    let mut arena = BrepArena::new();
    let r = revolve_rect(&mut arena, angle);
    let analytic = pappus_volume(angle);
    let mut defects = Vec::new();
    for tol in [1e-2, 2.5e-3, 6.25e-4] {
        let mesh =
            tessellate_with_chord_tolerance(&arena, r.solid, tol).expect("tessellate at tol");
        assert_watertight(&mesh, "tightened mesh");
        defects.push((analytic - mesh_signed_volume(&mesh)).abs());
    }
    assert!(
        defects[1] < defects[0] / 3.0 && defects[2] < defects[1] / 3.0,
        "quadratic convergence expected, got {defects:?}"
    );
}

// =========================================================================
// 4. Rejections (typed, loud, pre-mutation)
// =========================================================================

#[test]
fn invalid_angles_rejected_typed() {
    for bad in [0.0, -1.0, 2.0 * PI + 1e-6, f64::NAN, f64::INFINITY] {
        let mut arena = BrepArena::new();
        let profile = rect_profile();
        let err = revolve(&mut arena, &profile, AXIS_O, AXIS_D, bad)
            .expect_err("invalid angle must be rejected");
        assert_eq!(err, KernelV2Error::RevolveInvalidAngle, "angle {bad}");
        assert_eq!(arena, BrepArena::new(), "arena untouched after Err");
    }
}

#[test]
fn axis_out_of_plane_rejected_typed() {
    let profile = rect_profile();
    // Origin off the profile plane.
    let mut arena = BrepArena::new();
    let err = revolve(&mut arena, &profile, Point3::new(0.0, 0.0, 0.5), AXIS_D, PI)
        .expect_err("off-plane axis origin");
    assert_eq!(err, KernelV2Error::RevolveAxisNotInPlane);
    // Direction out of the plane (along the normal).
    let err = revolve(
        &mut arena,
        &profile,
        AXIS_O,
        Vector3::new(0.0, 0.0, 1.0),
        PI,
    )
    .expect_err("normal-direction axis");
    assert_eq!(err, KernelV2Error::RevolveAxisNotInPlane);
    // Degenerate direction.
    let err = revolve(
        &mut arena,
        &profile,
        AXIS_O,
        Vector3::new(0.0, 0.0, 0.0),
        PI,
    )
    .expect_err("zero axis direction");
    assert_eq!(err, KernelV2Error::RevolveAxisNotInPlane);
    assert_eq!(arena, BrepArena::new(), "arena untouched");
}

#[test]
fn axis_crossing_or_touching_profile_rejected_as_error() {
    // Crossing: rectangle straddles the axis (the F0073/F0074 class).
    let crossing = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, -1.0),
            Point2::new(3.0, -1.0),
            Point2::new(3.0, 1.0),
            Point2::new(0.0, 1.0),
        ],
        vec![],
    )
    .expect("crossing profile");
    let mut arena = BrepArena::new();
    let err = revolve(&mut arena, &crossing, AXIS_O, AXIS_D, PI)
        .expect_err("axis through the profile interior");
    assert_eq!(err, KernelV2Error::RevolveAxisIntersectsProfile);
    assert_eq!(arena, BrepArena::new(), "arena untouched");

    // PIN FLIPPED at KV6 slice 3 (spec `kv6_on_axis_revolve_partial_wedge.md`):
    // a partial-angle TOUCHING lathe rectangle is the on-axis WEDGE, no
    // longer a rejection — the 180° half-cylinder builds with the exact
    // (α/2)·r²·h volume. (The full wedge contract lives in
    // `tests/kv6_on_axis_wedge.rs`.)
    let touching = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(3.0, 0.0),
            Point2::new(3.0, 1.0),
            Point2::new(0.0, 1.0),
        ],
        vec![],
    )
    .expect("touching profile");
    let r = revolve(&mut arena, &touching, AXIS_O, AXIS_D, PI)
        .expect("touching lathe rectangle builds the 180° wedge (slice 3)");
    let vol = kernel_v2::geom::signed_volume(&arena, r.solid).expect("wedge volume");
    let expect = (PI / 2.0) * 1.0 * 3.0;
    assert!(
        ((vol - expect) / expect).abs() < 1e-9,
        "half-cylinder wedge volume {vol} vs {expect}"
    );
}

/// KV6c increment 5 (spec `specs/kv6c_partial_revolve_cone_patch.md`): a
/// partial revolve of an off-axis polygon with an OBLIQUE edge now builds an
/// arc-bounded `Surface::Cone` patch. (Split out of the former
/// `oblique_edges_circle_profiles_and_holes_rejected_typed` — the oblique arm
/// flipped from a typed rejection to a green build; the full contract lives in
/// `tests/kv6c_partial_cone_patch.rs`.)
#[test]
fn partial_oblique_edge_builds_cone_patch() {
    // Oblique edge (3,1)→(4,2): neither parallel nor perpendicular to x̂.
    let oblique = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 1.0),
            Point2::new(3.0, 1.0),
            Point2::new(4.0, 2.0),
            Point2::new(0.0, 2.0),
        ],
        vec![],
    )
    .expect("oblique profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &oblique, AXIS_O, AXIS_D, PI)
        .expect("oblique edge → partial cone patch (KV6c increment 5)");
    let cone_walls = r
        .walls
        .iter()
        .filter(|&&w| matches!(arena.face(w).unwrap().surface, Some(Surface::Cone { .. })))
        .count();
    assert_eq!(cone_walls, 1, "exactly one partial cone patch wall");
    validate_solid(&arena, r.solid).expect("partial cone patch validates");
}

#[test]
fn circle_and_holed_profiles_are_not_walls() {
    // FULL-turn circle profiles build the CLOSED torus (off-axis, spec
    // `kv6d_closed_torus_revolve.md`) or the CLOSED sphere (on-axis, spec
    // `kv6d_sphere_revolve.md`, `tests/kv6d_sphere_revolve.rs`) since
    // KV6d — no circle-profile full-turn wall remains.

    // A holed polygon: the hole sweeps a tunnel between the caps
    // (`tests/revolve_holed_profile.rs` holds the full contract).
    let holed = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 1.0),
            Point2::new(3.0, 1.0),
            Point2::new(3.0, 2.0),
            Point2::new(0.0, 2.0),
        ],
        vec![vec![
            Point2::new(1.0, 1.25),
            Point2::new(2.0, 1.25),
            Point2::new(2.0, 1.75),
            Point2::new(1.0, 1.75),
        ]],
    )
    .expect("holed profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &holed, AXIS_O, AXIS_D, PI).expect("holed profile revolves");
    let report = validate_solid(&arena, r.solid).expect("holed revolve validates");
    assert_eq!((report.shells, report.genus, report.rings), (1, 1, 2));
    // Pappus: π·(1.5·3 − 1.5·0.5) = 3.75π.
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, 3.75 * PI, 1e-12, "holed half-turn volume");
}

// =========================================================================
// KV6c: full-turn cone (oblique edge → frustum band)
// =========================================================================

/// A conical washer — inner cylinder r=1, two annular caps, and an OUTER cone
/// frustum (radius 2 at axial 0 rising to 3 at axial 3) — revolved 360° about
/// the x-axis. The oblique edge (3,3)→(0,2) sweeps a `Surface::Cone` band
/// (KV6c increment 4). The solid-of-revolution volume is
/// ∫₀³ π((2 + x/3)² − 1) dx = 16π.
#[test]
fn full_turn_oblique_edge_builds_cone_frustum() {
    let profile = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 1.0),
            Point2::new(3.0, 1.0),
            Point2::new(3.0, 3.0),
            Point2::new(0.0, 2.0),
        ],
        vec![],
    )
    .expect("conical-washer profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("full-turn oblique revolve builds a cone frustum");

    // `validate_solid` already ran inside `revolve` (finalize_solid). Confirm
    // exactly one cone lateral was built.
    let cone_walls = r
        .walls
        .iter()
        .filter(|&&w| matches!(arena.face(w).unwrap().surface, Some(Surface::Cone { .. })))
        .count();
    assert_eq!(cone_walls, 1, "exactly one cone frustum wall");

    // Analytic solid-of-revolution volume = 16π. This is the orientation
    // oracle: a wrong cone normal / reversed sense would shift the total.
    let v = geom::signed_volume(&arena, r.solid).expect("volume");
    assert!(
        (v - 16.0 * PI).abs() < 1e-9,
        "volume {v}, want {}",
        16.0 * PI
    );

    // Tessellation succeeds end to end (exercises tessellate_cone_lateral).
    let mesh = tessellate(&arena, r.solid).expect("frustum solid tessellates");
    let nv = mesh.num_vertices();
    assert!(!mesh.indices.is_empty(), "non-empty mesh");
    assert!(
        mesh.indices.iter().all(|&i| (i as usize) < nv),
        "all triangle indices in range"
    );
}

// =========================================================================
// 5. Determinism
// =========================================================================

#[test]
fn revolve_construction_and_tessellation_deterministic() {
    let build = |angle: f64| {
        let mut arena = BrepArena::new();
        let r = revolve_rect(&mut arena, angle);
        let mesh = tessellate(&arena, r.solid).expect("tessellate");
        (arena, mesh)
    };
    for angle in [1.2, 2.0 * PI] {
        let (a1, m1) = build(angle);
        let (a2, m2) = build(angle);
        assert_eq!(a1, a2, "bit-identical arenas at {angle}");
        assert_eq!(m1, m2, "bit-identical meshes at {angle}");
    }
}

// =========================================================================
// 6. KV6b: revolve operands CONVERT (the wall narrowed to OUTPUT re-entry —
//    see kv6b_revolve_boolean.rs for the end-to-end boolean suite)
// =========================================================================

#[test]
fn revolve_output_boolean_reentry_is_typed_wall() {
    // PR-KV6b-2 flipped the operand-level wall: revolve solids (partial AND
    // washer) now convert into yang BReps. What remains walled is boolean
    // OUTPUT re-entry (chord-polyline curved boundaries), pinned in
    // kv6b_revolve_boolean.rs::revolve_boolean_output_reentry_stays_typed_wall.
    let mut arena = BrepArena::new();
    let r = revolve_rect(&mut arena, PI / 2.0);
    to_yang_brep(&arena, r.solid).expect("partial revolve operand converts since KV6b");

    let mut arena2 = BrepArena::new();
    let r2 = revolve_rect(&mut arena2, 2.0 * PI);
    to_yang_brep(&arena2, r2.solid).expect("washer operand converts since KV6b");
}

// =========================================================================
// 7. Legacy-trait adapter
// =========================================================================

mod adapter {
    use super::*;
    use kernel_v2::KernelV2Adapter;
    use std::collections::HashMap;
    use waffle_types::kernel::{ClosedProfile, Kernel, KernelError, KernelIntrospect};

    fn rect_closed_profile() -> (ClosedProfile, HashMap<u32, (f64, f64)>) {
        let profile = ClosedProfile {
            entity_ids: vec![1, 2, 3, 4],
            is_outer: true,
            vertex_ids: vec![],
            circle: None,
            spline_segments: vec![],
            arc_segments: vec![],
        };
        let mut positions = HashMap::new();
        positions.insert(1, (0.0, R1));
        positions.insert(2, (H, R1));
        positions.insert(3, (H, R2));
        positions.insert(4, (0.0, R2));
        (profile, positions)
    }

    fn staged_face(k: &mut KernelV2Adapter) -> waffle_types::kernel::KernelId {
        let (profile, positions) = rect_closed_profile();
        let faces = k
            .make_faces_from_profiles(
                &[profile],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                &positions,
            )
            .expect("stage rect profile");
        faces[0]
    }

    #[test]
    fn revolve_face_partial_and_full_end_to_end() {
        for (angle_deg, expect_faces) in [(180.0, 6usize), (360.0, 4usize)] {
            let mut k = KernelV2Adapter::new();
            let face = staged_face(&mut k);
            let handle = k
                .revolve_face(face, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], angle_deg)
                .unwrap_or_else(|e| panic!("revolve_face({angle_deg}°): {e:?}"));

            assert_eq!(
                k.list_faces(&handle).len(),
                expect_faces,
                "face count at {angle_deg}°"
            );
            let mesh = k
                .tessellate(&handle, 0.001)
                .unwrap_or_else(|e| panic!("adapter tessellate({angle_deg}°): {e:?}"));
            assert!(!mesh.indices.is_empty(), "non-empty mesh at {angle_deg}°");

            // Mesh volume in the Pappus band.
            let analytic = super::pappus_volume(angle_deg.to_radians());
            let mut six_v = 0.0f64;
            for t in mesh.indices.chunks_exact(3) {
                let p = |i: u32| {
                    let j = (i as usize) * 3;
                    [
                        mesh.vertices[j] as f64,
                        mesh.vertices[j + 1] as f64,
                        mesh.vertices[j + 2] as f64,
                    ]
                };
                let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
                six_v += a[0] * (b[1] * c[2] - b[2] * c[1])
                    + a[1] * (b[2] * c[0] - b[0] * c[2])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]);
            }
            let v = six_v / 6.0;
            assert!(
                (v - analytic).abs() < 0.03 * analytic,
                "adapter mesh volume at {angle_deg}°: {v} vs {analytic}"
            );
        }
    }

    /// F0073/F0074 semantics: the axis-through-profile rejection must reach
    /// the engine as a plain rebuild ERROR — its message must NOT carry the
    /// `"operation not supported:"` marker, or the assay would categorize
    /// the case UNSUPPORTED instead of the meta-expected rebuild error.
    #[test]
    fn axis_through_profile_is_error_not_notsupported() {
        let mut k = KernelV2Adapter::new();
        let (profile, mut positions) = rect_closed_profile();
        // Straddle the axis: y ∈ [−1, 1].
        positions.insert(1, (0.0, -1.0));
        positions.insert(2, (H, -1.0));
        let faces = k
            .make_faces_from_profiles(
                &[profile],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                &positions,
            )
            .expect("stage straddling profile");
        let err = k
            .revolve_face(faces[0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 180.0)
            .expect_err("axis through profile");
        let msg = format!("{err}");
        assert!(
            !msg.contains("operation not supported:"),
            "axis-through-profile must be an ERROR, not NotSupported: {msg}"
        );
        assert!(
            matches!(err, KernelError::Other { .. }),
            "mapped to KernelError::Other, got {err:?}"
        );
    }

    /// Capability walls keep the NotSupported marker (assay UNSUPPORTED).
    #[test]
    fn capability_walls_keep_notsupported_marker() {
        // Out-of-range angle is invalid input → Other (not a capability).
        let mut k = KernelV2Adapter::new();
        let face = staged_face(&mut k);
        let err = k
            .revolve_face(face, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 400.0)
            .expect_err(">360° angle");
        assert!(matches!(err, KernelError::Other { .. }), "got {err:?}");

        // PR-KV6b-2: booleans over revolve operands now RUN (see
        // kv6b_revolve_boolean.rs::adapter for the end-to-end positive
        // suite). The disjoint union here exercises the adapter path.
        let mut k2 = KernelV2Adapter::new();
        let face2 = staged_face(&mut k2);
        let rev = k2
            .revolve_face(face2, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 90.0)
            .expect("revolve");
        let (profile, positions) = rect_closed_profile();
        let f3 = k2
            .make_faces_from_profiles(
                &[profile],
                [10.0, 10.0, 10.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                &positions,
            )
            .expect("stage box profile");
        let bx = k2.extrude_face(f3[0], [0.0, 0.0, 1.0], 1.0).expect("box");
        let out = k2
            .boolean_union(&rev, &bx)
            .expect("disjoint revolve ∪ box runs since KV6b");
        assert!(!k2.list_faces(&out).is_empty());
    }
}

// =========================================================================
// KV6d: partial torus (revolve a circle profile)
// =========================================================================

/// Revolving a circle profile by a partial angle builds a bent solid tube
/// (partial torus): 2 disk caps + 1 `Surface::Torus` lateral with longitude
/// arc seams. Validates as a genus-0 solid (V=2, E=3, F=3).
#[test]
fn kv6d_partial_torus_revolve_validates() {
    // Circle in the XY plane, center at radial 3 from the x-axis, minor r=1.
    let profile = Profile::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Point2::new(0.0, 3.0),
        1.0,
    )
    .expect("circle profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, PI / 2.0)
        .expect("partial torus revolve builds");
    let report = validate_solid(&arena, r.solid).expect("partial torus validates");
    assert_eq!(report.faces, 3, "2 caps + 1 toroidal lateral");
    assert_eq!(report.vertices, 2, "2 seam vertices");
    assert_eq!(report.edges, 3, "2 profile circles + 1 seam");
    assert_eq!(report.genus, 0);
    assert!(
        r.walls
            .iter()
            .any(|&w| matches!(arena.face(w).unwrap().surface, Some(Surface::Torus { .. }))),
        "a Surface::Torus lateral was built"
    );

    // Tessellates watertight, and the mesh volume approaches the analytic
    // partial-torus volume (Pappus): V = α · R · π r² (here α=π/2, R=3, r=1).
    let mesh = tessellate(&arena, r.solid).expect("partial torus tessellates");
    assert_mesh_sane(&mesh, "partial torus");
    assert_watertight(&mesh, "partial torus");
    let exact = (PI / 2.0) * 3.0 * PI * 1.0 * 1.0;
    let vol = mesh_signed_volume(&mesh).abs();
    assert!(
        (vol - exact).abs() <= 0.05 * exact,
        "partial torus mesh volume {vol} vs analytic {exact} (5% facet band)"
    );
}

// =========================================================================
// 8. KV6 on-axis slice 1: rectangle → solid cylinder (task #65, spec
//    `specs/kv6_on_axis_revolve_rectangle.md`)
// =========================================================================

/// Rectangle x∈[0,H], y∈[0,R2] — the y=0 edge lies ON the revolve axis
/// (the lathe-shaft profile, C0061/C0062/C0069's primary op).
fn on_axis_rect_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(H, R2),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect("on-axis rect profile")
}

/// Full-turn revolve of the on-axis rectangle = the canonical solid
/// cylinder (I1–I3): KV5a census, analytic π·r²·h volume, watertight mesh.
#[test]
fn on_axis_rectangle_full_turn_builds_solid_cylinder() {
    let mut arena = BrepArena::new();
    let profile = on_axis_rect_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("on-axis full-turn revolve (the lathe shaft)");

    let report = validate_solid(&arena, r.solid).expect("shaft validates");
    assert_eq!(report.vertices, 2, "one seam vertex per rim circle");
    assert_eq!(report.edges, 3, "2 rim circles + 1 seam ruling");
    assert_eq!(report.faces, 3, "2 disc caps + 1 lateral");
    assert_eq!(report.shells, 1);
    assert_eq!(report.genus, 0, "a solid cylinder is a ball topologically");

    // I3: caps at the axial extremes, walls = the single lateral.
    assert_eq!(r.walls.len(), 1, "one lateral cylinder");
    let (planes, cyls, rev) = surface_census(&arena, all_faces(&arena, &r));
    assert_eq!(
        (planes, cyls, rev),
        (2, 1, 0),
        "2 disc caps + outer lateral"
    );
    match arena.face(r.walls[0]).expect("lateral").surface {
        Some(Surface::Cylinder { radius, .. }) => {
            assert!((radius - R2).abs() <= 1e-12 * R2, "lateral radius {radius}")
        }
        s => panic!("lateral surface {s:?}"),
    }

    // I2: analytic volume π·R2²·H (tessellation-independent).
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic shaft volume");
    let want = PI * R2 * R2 * H;
    assert!(
        (vol - want).abs() <= 1e-12 * want,
        "shaft volume {vol} != π·r²·h {want}"
    );

    // Mesh oracles: watertight, positive volume within the chord band.
    let mesh = tessellate(&arena, r.solid).expect("tessellate shaft");
    assert_mesh_sane(&mesh, "shaft mesh");
    assert_watertight(&mesh, "shaft mesh");
    let mv = mesh_signed_volume(&mesh);
    assert!(
        mv > 0.0 && mv <= want + 1e-9 && mv >= 0.98 * want,
        "shaft mesh volume {mv} outside chord band of {want}"
    );
}

/// On-axis apex-triangle profile (the C0063 primary): on-axis edge
/// (0,0)→(H,0), oblique edge from the apex at (H,0) out to radius R2 at
/// t=0, perpendicular cap edge back to the axis at t=0.
fn on_axis_triangle_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect("on-axis triangle profile")
}

/// Slice 2 increment B (I3, I5, I6): full-turn revolve of the on-axis
/// apex triangle = the SOLID CONE — 1 seam vertex, 1 edge (the base rim),
/// 2 faces (disc cap + apex lateral, the apex an interior singular point,
/// yang's own cone model), exact volume π·r²·h/3, watertight mesh.
/// (Replaces the slice-boundary pin
/// `on_axis_triangle_full_turn_stays_rejected` — the boundary moved.)
#[test]
fn on_axis_triangle_full_turn_builds_solid_cone() {
    let mut arena = BrepArena::new();
    let profile = on_axis_triangle_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("on-axis full-turn apex-cone revolve");

    let report = validate_solid(&arena, r.solid).expect("apex cone validates");
    assert_eq!(report.vertices, 1, "one seam vertex on the base rim");
    assert_eq!(report.edges, 1, "the base rim circle");
    assert_eq!(report.faces, 2, "disc cap + apex lateral");
    assert_eq!(report.shells, 1);
    assert_eq!(report.genus, 0);

    // I3: the lateral is the analytic apex cone — apex at (H, 0, 0) on
    // the axis, axis_dir from the apex toward the base rim (−x̂),
    // half_angle = atan(R2/H).
    assert_eq!(r.walls.len(), 1, "one apex-cone lateral");
    let want_half_angle = (R2 / H).atan();
    match arena.face(r.walls[0]).expect("lateral").surface {
        Some(Surface::Cone {
            apex,
            axis_dir,
            half_angle,
            reversed,
        }) => {
            assert!(!reversed, "outer solid lateral");
            assert!(
                (apex.x() - H).abs() <= 1e-12 * H
                    && apex.y().abs() <= 1e-15
                    && apex.z().abs() <= 1e-15,
                "apex {apex:?} != ({H}, 0, 0)"
            );
            assert!(
                (axis_dir.x + 1.0).abs() <= 1e-15
                    && axis_dir.y.abs() <= 1e-15
                    && axis_dir.z.abs() <= 1e-15,
                "axis_dir {axis_dir:?} != -x̂"
            );
            assert!(
                (half_angle - want_half_angle).abs() <= 1e-15,
                "half_angle {half_angle} != {want_half_angle}"
            );
        }
        s => panic!("lateral surface {s:?}"),
    }

    // I6: the single disc cap fills both result fields.
    assert_eq!(r.start_cap, r.end_cap, "one cap names both extremes");

    // I5: exact analytic volume π·R2²·H/3 = 4π.
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic cone volume");
    let want = PI * R2 * R2 * H / 3.0;
    assert!(
        (vol - want).abs() <= 1e-12 * want,
        "cone volume {vol} != π·r²·h/3 {want}"
    );

    // Mesh oracles: watertight, positive volume within the chord band.
    let mesh = tessellate(&arena, r.solid).expect("tessellate apex cone");
    assert_mesh_sane(&mesh, "apex cone mesh");
    assert_watertight(&mesh, "apex cone mesh");
    let mv = mesh_signed_volume(&mesh);
    assert!(
        mv > 0.0 && mv <= want + 1e-9 && mv >= 0.97 * want,
        "apex cone mesh volume {mv} outside chord band of {want}"
    );
}

/// Slice 2 I8: determinism — two identical apex-cone revolves produce
/// bit-identical arenas.
#[test]
fn on_axis_apex_cone_deterministic() {
    let build = || {
        let mut arena = BrepArena::new();
        let profile = on_axis_triangle_profile();
        revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("apex cone");
        arena
    };
    assert_eq!(build(), build(), "apex-cone revolve must be deterministic");
}

/// Branch row, CONVERTED 2026-09-24: the BICONE triangle (both connector
/// edges oblique — an apex at BOTH on-axis vertices, no perpendicular cap)
/// was outside slice 2 and is inside the GENERAL lathe
/// (`docs/notes/eiffel/FEATURE_NOTES.md` §1). Two apex cones sharing one
/// rim: V − E + F = 1 − 1 + 2 = 2, and the volume is the two cones'.
#[test]
fn on_axis_bicone_triangle_builds_as_two_apex_cones() {
    let bicone = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(H / 2.0, R2),
        ],
        vec![],
    )
    .expect("bicone profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &bicone, AXIS_O, AXIS_D, 2.0 * PI).expect("bicone");
    validate_solid(&arena, r.solid).expect("valid");
    let faces = arena.shell(r.shell).expect("shell").faces.clone();
    assert_eq!(faces.len(), 2, "two lateral cones, no planar cap");
    // No planar face to name as a cap at either end (the capless convention).
    assert_eq!((r.start_cap, r.end_cap), (None, None));
    let mesh = tessellate(&arena, r.solid).expect("tessellate");
    // Two cones of radius R2, heights H/2 each: 2 · πR²(H/2)/3.
    let want = 2.0 * PI * R2 * R2 * (H / 2.0) / 3.0;
    let got = mesh_signed_volume(&mesh);
    assert!(
        got > 0.0 && (got - want).abs() < 2e-3 * want,
        "{got} vs {want}"
    );
}

/// Slice 2 I7 → KV14 apex-cone OPERAND (2026-09-04): the solid cone ENTERS
/// yang as a boolean operand (the 1-half-edge lateral loop converts to the
/// PR-YR16 fan shape: shared base rim + a minted apex vertex). Until then
/// this pin asserted the typed `UnsupportedCurvedBoolean` wall; the wall
/// fell, so the pin is now the positive one. A slab x ∈ [1, 2] across the
/// axis removes the cone's middle and leaves TWO bodies — the base frustum
/// x ∈ [0, 1] (radii R2 → R2·(1 − 1/H)) and the tip x ∈ [2, 3] (an apex
/// cone with a CIRCULAR rim, the structured apex form) — with exact volume
/// π/3·(R0² + R0·R1 + R1²)·1 + π·r_tip²·1/3 = 80π/27 for H = 3, R2 = 2.
#[test]
fn apex_cone_boolean_operand_enters_yang() {
    let mut arena = BrepArena::new();
    let profile = on_axis_triangle_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("apex cone");
    let v_cone = mesh_signed_volume(&tessellate(&arena, r.solid).expect("cone tessellates"));
    let exact_cone = PI * R2 * R2 * H / 3.0;
    let chord_deficit = exact_cone - v_cone;
    assert!(
        chord_deficit >= 0.0 && chord_deficit < 0.01 * exact_cone,
        "cone volume {v_cone} vs exact {exact_cone}"
    );
    let slab_profile = Profile::new(
        Point3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
        vec![
            Point2::new(-5.0, -5.0),
            Point2::new(5.0, -5.0),
            Point2::new(5.0, 5.0),
            Point2::new(-5.0, 5.0),
        ],
        vec![],
    )
    .expect("slab profile");
    let slab = extrude(&mut arena, &slab_profile, Vector3::new(1.0, 0.0, 0.0), 1.0).expect("slab");
    let out = boolean_op(&mut arena, r.solid, slab.solid, BoolOp::Subtract)
        .unwrap_or_else(|e| panic!("apex-cone operand must enter yang (KV14): {e:?}"));
    validate_solid(&arena, out).expect("cone − mid slab validates");
    let v = mesh_signed_volume(&tessellate(&arena, out).expect("result tessellates"));
    let r_mid = R2 * (1.0 - 1.0 / H); // radius at x = 1
    let r_tip = R2 * (1.0 - 2.0 / H); // radius at x = 2
    let exact = PI / 3.0 * (R2 * R2 + R2 * r_mid + r_mid * r_mid) + PI * r_tip * r_tip / 3.0;
    assert!(
        (exact - 80.0 * PI / 27.0).abs() < 1e-12,
        "oracle arithmetic: {exact} vs 80π/27"
    );
    // Both survivors' curved faces are inscribed: at or below exact, by at
    // most the whole cone's chord deficit.
    assert!(
        v <= exact + 1e-9 && v >= exact - chord_deficit.max(1e-9),
        "cone − mid slab volume {v} vs exact {exact} (chord deficit {chord_deficit})"
    );
}

/// Branch row: determinism — two identical on-axis shaft revolves produce
/// bit-identical arenas.
#[test]
fn on_axis_shaft_deterministic() {
    let build = || {
        let mut arena = BrepArena::new();
        let profile = on_axis_rect_profile();
        revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("shaft");
        arena
    };
    assert_eq!(build(), build(), "on-axis revolve must be deterministic");
}

/// Adversarial: a full-turn CROSSING profile (material on both radial
/// sides) must stay invalid input — the recovery branch splits touching
/// from crossing.
#[test]
fn full_turn_crossing_profile_stays_rejected() {
    let crossing = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, -1.0),
            Point2::new(H, -1.0),
            Point2::new(H, R2),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect("crossing profile");
    let mut arena = BrepArena::new();
    let err = revolve(&mut arena, &crossing, AXIS_O, AXIS_D, 2.0 * PI)
        .expect_err("full-turn crossing profile");
    assert_eq!(err, KernelV2Error::RevolveAxisIntersectsProfile);
    assert_eq!(arena, BrepArena::new(), "arena untouched");
}

// =========================================================================
// KV6 on-axis slice 2 (spec `specs/kv6_on_axis_revolve_oblique.md`,
// task #66): on-axis profiles with an OBLIQUE edge.
// =========================================================================

/// On-axis frustum profile (the C0064 class): on-axis edge (0,0)→(H,0),
/// perpendicular caps at both ends, oblique off-axis edge from radius R1
/// at t=H down to radius R2 at t=0.
fn on_axis_frustum_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(H, R1),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect("on-axis frustum profile")
}

/// Slice 2 increment A (I1–I2): full-turn revolve of the on-axis oblique
/// quad = the SOLID FRUSTUM — solid-cylinder census with a `Surface::Cone`
/// lateral, exact analytic volume `(π·H/3)(r₀² + r₀r₁ + r₁²)`, watertight
/// mesh. (Replaces the slice-boundary pin
/// `on_axis_oblique_quad_full_turn_stays_rejected` — the boundary moved.)
#[test]
fn on_axis_oblique_quad_full_turn_builds_solid_frustum() {
    let mut arena = BrepArena::new();
    let profile = on_axis_frustum_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("on-axis full-turn frustum revolve");

    let report = validate_solid(&arena, r.solid).expect("frustum validates");
    assert_eq!(report.vertices, 2, "one seam vertex per rim circle");
    assert_eq!(report.edges, 3, "2 rim circles + 1 seam ruling");
    assert_eq!(report.faces, 3, "2 disc caps + 1 cone lateral");
    assert_eq!(report.shells, 1);
    assert_eq!(report.genus, 0, "a solid frustum is a ball topologically");

    // I1: the lateral is the analytic cone from the slant. The slant runs
    // from (t=0, s=R2) to (t=H, s=R1): extended it meets the axis at
    // t_apex = 0 − R2·H/(R1−R2) = 6; radius shrinks with t, so axis_dir
    // (apex → rims, τ > 0) is −x̂; half_angle = atan((R2−R1)/H).
    assert_eq!(r.walls.len(), 1, "one cone lateral");
    let apex_t = -R2 * H / (R1 - R2);
    let want_half_angle = ((R2 - R1) / H).atan();
    match arena.face(r.walls[0]).expect("lateral").surface {
        Some(Surface::Cone {
            apex,
            axis_dir,
            half_angle,
            reversed,
        }) => {
            assert!(!reversed, "outer solid lateral");
            assert!(
                (apex.x() - apex_t).abs() <= 1e-12 * apex_t
                    && apex.y().abs() <= 1e-15
                    && apex.z().abs() <= 1e-15,
                "apex {apex:?} != ({apex_t}, 0, 0)"
            );
            assert!(
                (axis_dir.x + 1.0).abs() <= 1e-15
                    && axis_dir.y.abs() <= 1e-15
                    && axis_dir.z.abs() <= 1e-15,
                "axis_dir {axis_dir:?} != -x̂"
            );
            assert!(
                (half_angle - want_half_angle).abs() <= 1e-15,
                "half_angle {half_angle} != {want_half_angle}"
            );
        }
        s => panic!("lateral surface {s:?}"),
    }

    // I2: exact analytic volume (π·H/3)(R2² + R2·R1 + R1²) = 7π.
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic frustum volume");
    let want = PI * H / 3.0 * (R2 * R2 + R2 * R1 + R1 * R1);
    assert!(
        (vol - want).abs() <= 1e-12 * want,
        "frustum volume {vol} != (πH/3)(r₀²+r₀r₁+r₁²) {want}"
    );

    // Mesh oracles: watertight, positive volume within the chord band.
    let mesh = tessellate(&arena, r.solid).expect("tessellate frustum");
    assert_mesh_sane(&mesh, "frustum mesh");
    assert_watertight(&mesh, "frustum mesh");
    let mv = mesh_signed_volume(&mesh);
    assert!(
        mv > 0.0 && mv <= want + 1e-9 && mv >= 0.98 * want,
        "frustum mesh volume {mv} outside chord band of {want}"
    );
}

/// Slice 2 I7 (chain): the revolve-built frustum is a working boolean
/// operand for the PR-KV6c 5c supported class (flat ⊥-axis cut). Subtract
/// a slab covering t ∈ [2.5, 4]: the surviving solid is the frustum
/// truncated at t = 2.5, volume (π·2.5/3)(r(0)² + r(0)r(2.5) + r(2.5)²)
/// with r(t) = (6 − t)/3.
#[test]
fn on_axis_frustum_boolean_chain() {
    let mut arena = BrepArena::new();
    let profile = on_axis_frustum_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("frustum");
    let slab_profile = Profile::new(
        Point3::new(2.5, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
        vec![
            Point2::new(-5.0, -5.0),
            Point2::new(5.0, -5.0),
            Point2::new(5.0, 5.0),
            Point2::new(-5.0, 5.0),
        ],
        vec![],
    )
    .expect("slab profile");
    let slab = extrude(&mut arena, &slab_profile, Vector3::new(1.0, 0.0, 0.0), 1.5).expect("slab");

    let out = boolean_op(&mut arena, r.solid, slab.solid, BoolOp::Subtract)
        .expect("frustum − ⊥ slab (the 5c supported class)");
    validate_solid(&arena, out).expect("truncated frustum validates");
    let has_cone = arena.solid(out).expect("solid").shells.iter().any(|&sh| {
        arena.shell(sh).expect("shell").faces.iter().any(|&fc| {
            matches!(
                arena.face(fc).expect("face").surface,
                Some(Surface::Cone { .. })
            )
        })
    });
    assert!(has_cone, "a cone lateral survives the cut");
    let mesh = tessellate(&arena, out).expect("truncated frustum tessellates");
    assert_watertight(&mesh, "truncated frustum mesh");
    let rt = |t: f64| (6.0 - t) / 3.0;
    let (ra, rb) = (rt(0.0), rt(2.5));
    let want = PI * 2.5 / 3.0 * (ra * ra + ra * rb + rb * rb);
    let mv = mesh_signed_volume(&mesh);
    assert!(
        mv > 0.0 && mv <= want + 1e-9 && mv >= 0.98 * want,
        "truncated frustum mesh volume {mv} outside chord band of {want}"
    );
}

/// Slice 2 I8: determinism — two identical frustum revolves produce
/// bit-identical arenas.
#[test]
fn on_axis_frustum_deterministic() {
    let build = || {
        let mut arena = BrepArena::new();
        let profile = on_axis_frustum_profile();
        revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("frustum");
        arena
    };
    assert_eq!(build(), build(), "frustum revolve must be deterministic");
}

/// Branch row, CONVERTED 2026-09-24: the PENCIL quad (on-axis edge, one
/// oblique CAP edge whose on-axis endpoint is an apex, one parallel
/// lateral) needed the mixed lateral+apex vocabulary, which is what the
/// GENERAL lathe is. Disc + cylinder + apex cone, three faces.
#[test]
fn on_axis_pencil_quad_builds_as_a_cylinder_with_a_tip() {
    let pencil = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(2.0, R1),
            Point2::new(0.0, R1),
        ],
        vec![],
    )
    .expect("pencil profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &pencil, AXIS_O, AXIS_D, 2.0 * PI).expect("pencil");
    validate_solid(&arena, r.solid).expect("valid");
    assert_eq!(arena.shell(r.shell).expect("shell").faces.len(), 3);
    let mesh = tessellate(&arena, r.solid).expect("tessellate");
    // Cylinder radius R1 over t ∈ [0, 2] plus the cone tip t ∈ [2, H].
    let want = PI * R1 * R1 * 2.0 + PI * R1 * R1 * (H - 2.0) / 3.0;
    let got = mesh_signed_volume(&mesh);
    assert!(
        got > 0.0 && (got - want).abs() < 2e-3 * want,
        "{got} vs {want}"
    );
}

/// Adversarial: a mixed-sign oblique quad (one off-axis vertex on EACH
/// radial side) cannot reach the frustum assembler AT ALL — with both cap
/// edges axis-perpendicular, the oblique edge must cross the on-axis edge,
/// so `Profile::new` already rejects the polygon as non-simple (typed,
/// loud, upstream). Pins that geometric argument; the assembler's radii
/// positivity gate is defense-in-depth, same as slice 1's clearance gate.
#[test]
fn crossing_oblique_quad_rejected_upstream_not_simple() {
    let err = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 0.0),
            Point2::new(H, 0.0),
            Point2::new(H, -R1),
            Point2::new(0.0, R2),
        ],
        vec![],
    )
    .expect_err("mixed-sign quad with perpendicular caps self-intersects");
    assert_eq!(err, KernelV2Error::ProfileNotSimple { loop_index: 0 });
}

/// PIN FLIPPED at KV6 slice 3 (spec `kv6_on_axis_revolve_partial_wedge.md`):
/// a PARTIAL-angle on-axis oblique quad now builds the FRUSTUM WEDGE (the
/// full contract lives in `tests/kv6_on_axis_wedge.rs`; this pin keeps the
/// kv6a-local fixture on the green side of the moved boundary).
#[test]
fn on_axis_partial_oblique_quad_builds_frustum_wedge() {
    let mut arena = BrepArena::new();
    let profile = on_axis_frustum_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, PI)
        .expect("partial on-axis frustum builds the wedge (slice 3)");
    let has_cone = r.walls.iter().any(|&f| {
        matches!(
            arena.face(f).expect("wall").surface,
            Some(Surface::Cone { .. })
        )
    });
    assert!(has_cone, "the frustum wedge carries a Surface::Cone wall");
}

// =========================================================================
// 8. KV6a-tilted: non-alternating full-turn profiles
//    (spec `kv6a_nonalternating_full_revolve.md`, driver C0070)
// =========================================================================

/// Square rotated 45° to the axis (half-diagonal 1, centred at (0, 2) in
/// the (x=axial, y=radial) profile plane, CCW): all four edges are OBLIQUE
/// to the x-axis — four cone frusta, zero annuli. The C0070 tilted-axis
/// shape.
fn diamond_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 3.0),
            Point2::new(-1.0, 2.0),
            Point2::new(0.0, 1.0),
        ],
        vec![],
    )
    .expect("diamond profile")
}

/// Staircase pentagon (CCW): parallel r=1 → +x annulus → oblique cone →
/// parallel r=3 → −x annulus. Exactly one wall-wall junction (oblique →
/// parallel at (1.5, 3)) plus both annular caps.
fn staircase_profile() -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 1.0),
            Point2::new(3.0, 1.0),
            Point2::new(3.0, 2.0),
            Point2::new(1.5, 3.0),
            Point2::new(0.0, 3.0),
        ],
        vec![],
    )
    .expect("staircase profile")
}

/// Branch 2: the all-oblique diamond ring builds — census, cone vocabulary,
/// capless result, Pappus volume (V = 2π·R̄·A = 2π·2·2 = 8π).
#[test]
fn full_revolve_all_oblique_diamond_ring_builds() {
    let mut arena = BrepArena::new();
    let profile = diamond_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("all-oblique full revolve builds the cone-frustum ring");

    let report = validate_solid(&arena, r.solid).expect("diamond ring validates");
    assert_eq!(report.vertices, 4, "one seam vertex per rim circle");
    assert_eq!(report.edges, 8, "4 rim circles + 4 seam rulings");
    assert_eq!(report.faces, 4, "four cone frusta");
    assert_eq!(report.rings, 0, "no annulus, no ring loop");
    assert_eq!(report.genus, 1, "the ring is a topological torus");
    assert_eq!(report.euler_lhs, 0);
    assert_eq!(report.euler_rhs, 0);

    // Vocabulary: 4 cones (2 outward, 2 reversed toward-axis), no planes.
    let (mut cones, mut rev) = (0, 0);
    for &f in &r.walls {
        match arena.face(f).expect("wall").surface {
            Some(Surface::Cone { reversed, .. }) => {
                cones += 1;
                if reversed {
                    rev += 1;
                }
            }
            other => panic!("diamond ring face must be a cone, got {other:?}"),
        }
    }
    assert_eq!((cones, rev), (4, 2), "2 outward + 2 reversed cones");

    // No planar face exists to name.
    assert_eq!(r.start_cap, None, "capless ring: no start cap");
    assert_eq!(r.end_cap, None, "capless ring: no end cap");
    assert_eq!(r.walls.len(), 4, "all four faces are walls");

    // Pappus, tessellation-independent.
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic diamond-ring volume");
    assert_rel_eq(vol, 8.0 * PI, 1e-12, "diamond ring Pappus volume");

    // Render mesh: watertight, volume in the chord band.
    let mesh = tessellate(&arena, r.solid).expect("tessellate diamond ring");
    assert_mesh_sane(&mesh, "diamond ring mesh");
    assert_watertight(&mesh, "diamond ring mesh");
    let v = mesh_signed_volume(&mesh);
    assert!(v > 0.0, "positive mesh volume");
    assert_rel_eq(v, 8.0 * PI, 2e-2, "diamond ring mesh volume band");
}

/// Branch 3: staircase with one wall-wall junction — census, caps at the
/// axial extremes, Pappus volume (Cȳ·A = 10 ⇒ V = 20π).
#[test]
fn full_revolve_staircase_wall_wall_junction_builds() {
    let mut arena = BrepArena::new();
    let profile = staircase_profile();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect("staircase full revolve builds");

    let report = validate_solid(&arena, r.solid).expect("staircase ring validates");
    assert_eq!(report.vertices, 5, "one seam vertex per rim circle");
    assert_eq!(report.edges, 8, "5 rim circles + 3 seam rulings");
    assert_eq!(report.faces, 5, "2 annuli + 2 cylinders + 1 cone");
    assert_eq!(report.rings, 2, "one ring per annular cap");
    assert_eq!(report.genus, 1);
    assert_eq!(report.euler_lhs, 0);
    assert_eq!(report.euler_rhs, 0);

    // Caps are the two annuli, outward exactly ∓x̂.
    let cap = |f: Option<kernel_v2::FaceId>, what: &str| {
        let face = arena
            .face(f.unwrap_or_else(|| panic!("{what} present")))
            .expect(what);
        let Some(Surface::Plane(p)) = face.surface else {
            panic!("{what} not planar");
        };
        (p.normal.x, p.normal.y, p.normal.z)
    };
    assert_eq!(cap(r.start_cap, "start cap"), (-1.0, 0.0, 0.0));
    assert_eq!(cap(r.end_cap, "end cap"), (1.0, 0.0, 0.0));

    // Pappus.
    let vol = geom::signed_volume(&arena, r.solid).expect("analytic staircase volume");
    assert_rel_eq(vol, 20.0 * PI, 1e-12, "staircase Pappus volume");

    // Render mesh.
    let mesh = tessellate(&arena, r.solid).expect("tessellate staircase ring");
    assert_mesh_sane(&mesh, "staircase mesh");
    assert_watertight(&mesh, "staircase mesh");
    assert_rel_eq(
        mesh_signed_volume(&mesh),
        20.0 * PI,
        2e-2,
        "staircase mesh volume band",
    );
}

/// Branch 4: consecutive ANNULAR edges (a subdivided radial edge via a
/// collinear straight-through vertex) keep a typed, pre-mutation wall —
/// two coplanar adjacent annuli are out of scope.
#[test]
fn full_revolve_consecutive_annular_edges_stay_rejected() {
    let profile = Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(0.0, 1.0),
            Point2::new(3.0, 1.0),
            Point2::new(3.0, 1.5),
            Point2::new(3.0, 2.0),
            Point2::new(0.0, 2.0),
        ],
        vec![],
    )
    .expect("subdivided-radial-edge profile");
    let mut arena = BrepArena::new();
    let err = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI)
        .expect_err("consecutive annular edges stay walled");
    assert!(
        matches!(err, KernelV2Error::NotImplemented(_)),
        "typed NotImplemented, got {err:?}"
    );
    assert_eq!(arena, BrepArena::new(), "arena untouched");
}

/// Determinism: two identical diamond-ring revolves produce bit-identical
/// arenas.
#[test]
fn full_revolve_diamond_ring_deterministic() {
    let build = || {
        let mut arena = BrepArena::new();
        let profile = diamond_profile();
        revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("diamond ring");
        arena
    };
    assert_eq!(
        build(),
        build(),
        "diamond-ring revolve must be deterministic"
    );
}

// =========================================================================
// 12. Strict-tier evaluation-precision floor (R0027 witness, 2026-07-29)
// =========================================================================

/// R0027's authored revolve, verbatim from the assay corpus: a circle
/// profile (r = 2137.715522861295) on a plane at ~(-1.5e3, -1.2e3, -7.1e3)
/// revolved 330.72357…° about an in-plane axis ~3.2e3 away.
fn r0027_witness_revolve(arena: &mut BrepArena) -> Result<RevolveResult, KernelV2Error> {
    let n = [
        0.7592178558986921_f64,
        -0.2856971169570957,
        0.5847780815377713,
    ];
    // The app's sketch basis (feature-engine `tangent_x_from_normal`):
    // ex = normalize(ẑ × n̂), ey = n̂ × ex (unnormalized, |ey| ≈ 1).
    let cx = [-n[1], n[0], 0.0];
    let len = (cx[0] * cx[0] + cx[1] * cx[1]).sqrt();
    let ex = [cx[0] / len, cx[1] / len, 0.0];
    let ey = [
        n[1] * ex[2] - n[2] * ex[1],
        n[2] * ex[0] - n[0] * ex[2],
        n[0] * ex[1] - n[1] * ex[0],
    ];
    let profile = Profile::circle(
        Point3::new(-1527.5134218720932, -1228.5989113468231, -7071.7140095928),
        Vector3::new(ex[0], ex[1], ex[2]),
        Vector3::new(ey[0], ey[1], ey[2]),
        Point2::new(0.0, 0.0),
        2137.715522861295,
    )
    .expect("R0027 circle profile");
    revolve(
        arena,
        &profile,
        Point3::new(-2253.2899265682186, -4301.522112340404, -7630.734307579604),
        Vector3::new(-0.6102117270266365, 0.0, 0.7922383783932522),
        330.72357275429266_f64.to_radians(),
    )
}

/// The torus seam vertex v0 = center + (major+minor)·ŵ of the R0027 revolve
/// lands at coordinates ~6.7e3, where a single ulp of ρ (≈9.1e-13) exceeds
/// the un-floored torus band's 5e-13 linear equivalent — strict validation
/// rejected a vertex that is exact to one ulp of what f64 can represent
/// (the R0027 assay failure). The band is now floored at evaluation
/// precision (`validate::eval_floor_linear`), so the revolve validates.
#[test]
fn r0027_scale_torus_revolve_validates_at_evaluation_floor() {
    let mut arena = BrepArena::new();
    let r = r0027_witness_revolve(&mut arena)
        .expect("R0027-scale torus revolve builds + validates at the evaluation floor");
    let report = validate_solid(&arena, r.solid).expect("R0027-scale torus validates");
    assert_eq!(report.faces, 3, "2 caps + 1 toroidal lateral");
}

/// Oracle power retained: a vertex displaced 1e-6 radially (five orders
/// above the evaluation floor, three below the tube radius) at the SAME
/// coordinate scale still rejects loudly — the floor admits only what f64
/// arithmetic cannot distinguish from exact, never a real defect.
///
/// Gated like the check it pins (see `unit_scale_torus_band_still_governs`).
#[cfg(any(debug_assertions, feature = "strict-validation"))]
#[test]
fn r0027_scale_genuinely_off_vertex_still_rejects() {
    let mut arena = BrepArena::new();
    let r = r0027_witness_revolve(&mut arena).expect("R0027-scale torus revolve builds");
    let torus_face = *r
        .walls
        .iter()
        .find(|&&w| matches!(arena.face(w).unwrap().surface, Some(Surface::Torus { .. })))
        .expect("torus lateral face");
    let Some(Surface::Torus { center, .. }) = arena.face(torus_face).unwrap().surface else {
        unreachable!()
    };
    // Displace the seam vertex radially in the tube plane (normal to the
    // surface at poloidal 0): rho grows by 1e-6, residual ≈ 2·minor·1e-6.
    let v0 = arena.vertices[0].as_ref().unwrap().point;
    let d = [
        v0.x() - center.x(),
        v0.y() - center.y(),
        v0.z() - center.z(),
    ];
    let dl = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let s = 1e-6 / dl;
    arena.vertices[0].as_mut().unwrap().point =
        Point3::new(v0.x() + d[0] * s, v0.y() + d[1] * s, v0.z() + d[2] * s);
    let err = validate_solid(&arena, r.solid).expect_err("1e-6 off-surface vertex must reject");
    assert!(
        matches!(err, KernelV2Error::VertexOffSurface { .. }),
        "typed VertexOffSurface, got {err:?}"
    );
}

/// Unit-scale behavior unchanged: at unit scale the evaluation floor
/// (~1.8e-15) sits far below the canonical band, so the band still governs
/// — a vertex 3e-12 off a unit-scale torus rejects exactly as before the
/// floor landed.
///
/// Gated like the check it pins (`validate.rs`: the strict on-surface band is
/// compiled under `debug_assertions` OR `strict-validation`) — in a bare
/// `--release` build the band does not exist and this test cannot pass
/// (latent since the check was feature-gated; surfaced 2026-08-08 by the
/// first bare-release run of this suite).
#[cfg(any(debug_assertions, feature = "strict-validation"))]
#[test]
fn unit_scale_torus_band_still_governs() {
    let profile = Profile::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Point2::new(0.0, 3.0),
        1.0,
    )
    .expect("unit circle profile");
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, PI / 2.0).expect("unit partial torus");
    let torus_face = *r
        .walls
        .iter()
        .find(|&&w| matches!(arena.face(w).unwrap().surface, Some(Surface::Torus { .. })))
        .expect("torus lateral face");
    let Some(Surface::Torus { center, .. }) = arena.face(torus_face).unwrap().surface else {
        unreachable!()
    };
    let v0 = arena.vertices[0].as_ref().unwrap().point;
    let d = [
        v0.x() - center.x(),
        v0.y() - center.y(),
        v0.z() - center.z(),
    ];
    let dl = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    let s = 3e-12 / dl;
    arena.vertices[0].as_mut().unwrap().point =
        Point3::new(v0.x() + d[0] * s, v0.y() + d[1] * s, v0.z() + d[2] * s);
    let err =
        validate_solid(&arena, r.solid).expect_err("3e-12 off a unit torus rejects as before");
    assert!(
        matches!(err, KernelV2Error::VertexOffSurface { .. }),
        "typed VertexOffSurface, got {err:?}"
    );
}

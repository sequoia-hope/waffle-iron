//! Revolve of a polygon profile that carries holes (kernel 1.0 gate 3.3).
//!
//! ## What a hole sweeps
//!
//! - **Partial turn** — a tunnel from the start cap to the end cap. The
//!   hole's two copies are rings of the caps; each hole edge sweeps one
//!   wall. One shell, genus = number of holes. Per hole of `k` edges:
//!   V += 2k, E += 3k, F += k, R += 2.
//! - **Full turn** — a closed toroidal VOID inside the material: one more
//!   shell of genus 1 per hole, its faces looking into the void. Per hole of
//!   `k` edges (`W` walls, `A` annuli, `W + A = k`): V += k, E += k + W,
//!   F += k, R += A.
//!
//! A hole edge sweeps the surface an outer edge in its place would
//! (axis-parallel → cylinder, axis-perpendicular → plane, oblique → cone),
//! with the `reversed` sense of the side its material is on.
//!
//! ## Oracles
//!
//! 1. Topology census + `validate_solid` (closed, twin-paired, manifold
//!    vertices, per-surface orientation, Euler–Poincaré `V−E+F−R = 2(S−G)`).
//! 2. Exact volume `geom::signed_volume` against Pappus
//!    `V = θ·(A_outer·r̄_outer − Σ A_hole·r̄_hole)` at 1e-9 relative — the
//!    orientation oracle too: a hole wall facing the wrong way adds its
//!    void instead of removing it.
//! 3. Surface senses of every hole face, read against the hole's geometry.
//! 4. Tessellation: watertight, and its volume in the chord band of (2).
//! 5. Refusals, typed and pre-mutation: a hole on the axis, an outer loop
//!    across it, a full-turn hole with two consecutive annular edges.
//! 6. The `Kernel` trait end to end (`make_faces_from_profiles` →
//!    `revolve_face` → `solid_volume` / `tessellate` / `export_step`).

use std::f64::consts::PI;

use cad_primitives::{Point2, Point3, Vector3};
use kernel_v2::{
    geom, revolve, tessellate, to_yang_brep, validate_solid, BrepArena, FaceId, KernelV2Error,
    Profile, RenderMesh, RevolveResult, Surface,
};

// =========================================================================
// Fixtures
// =========================================================================

/// The XY plane; the revolve axis is the world x-axis, so a profile point
/// `(x, y)` has axial coordinate `x` and radius `y`.
const AXIS_O: Point3 = Point3::new(0.0, 0.0, 0.0);
const AXIS_D: Vector3 = Vector3::new(1.0, 0.0, 0.0);

fn pts(xy: &[(f64, f64)]) -> Vec<Point2> {
    xy.iter().map(|&(x, y)| Point2::new(x, y)).collect()
}

fn xy_profile(outer: &[(f64, f64)], holes: &[&[(f64, f64)]]) -> Profile {
    Profile::new(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        pts(outer),
        holes.iter().map(|h| pts(h)).collect(),
    )
    .expect("profile")
}

/// Rectangle x∈[0,3], y∈[1,2].
const RECT: [(f64, f64); 4] = [(0.0, 1.0), (3.0, 1.0), (3.0, 2.0), (0.0, 2.0)];
/// Rectangle x∈[1,2], y∈[1.25,1.75], strictly inside [`RECT`].
const RECT_HOLE: [(f64, f64); 4] = [(1.0, 1.25), (2.0, 1.25), (2.0, 1.75), (1.0, 1.75)];

/// `A·r̄ = ∫ r dA` of a polygon about the x-axis (its first moment of area):
/// `|Σ (xᵢ·yⱼ − xⱼ·yᵢ)(yᵢ + yⱼ)| / 6`. Independent of the kernel.
fn area_moment(poly: &[(f64, f64)]) -> f64 {
    let n = poly.len();
    let mut m = 0.0;
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[(i + 1) % n];
        m += (xi * yj - xj * yi) * (yi + yj);
    }
    (m / 6.0).abs()
}

/// Pappus: `V = θ·(A_outer·r̄_outer − Σ A_hole·r̄_hole)`.
fn pappus(angle: f64, outer: &[(f64, f64)], holes: &[&[(f64, f64)]]) -> f64 {
    angle * (area_moment(outer) - holes.iter().map(|h| area_moment(h)).sum::<f64>())
}

fn assert_rel_eq(actual: f64, expected: f64, rel: f64, what: &str) {
    let err = (actual - expected).abs();
    assert!(
        err <= rel * expected.abs(),
        "{what}: |{actual} - {expected}| = {err} > {rel} * {}",
        expected.abs()
    );
}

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

/// Watertightness by position-keyed directed-edge pairing (faces emit
/// duplicated vertices; full-circle rims are sampled by their two faces
/// around opposite axes and agree only within trig rounding, so keys are
/// quantized at 1e-9 — the `kv6a_revolve.rs` oracle).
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
                continue;
            }
            *count.entry((ka, kb)).or_insert(0) += 1;
            *count.entry((kb, ka)).or_insert(0) -= 1;
        }
    }
    let unpaired = count.values().filter(|&&c| c != 0).count();
    assert_eq!(unpaired, 0, "{what}: {unpaired} unpaired directed edges");
    assert!(!mesh.indices.is_empty(), "{what}: empty mesh");
}

/// Tessellate, and hold the mesh to the exact volume: watertight, and inside
/// the inscribed-chord band below the exact value (a revolve's curved faces
/// are convex outward and concave at bores, so the band is two-sided; 1e-2
/// relative is far inside what a wrong-way hole wall would move it).
fn assert_mesh_matches(arena: &BrepArena, r: &RevolveResult, exact: f64, what: &str) {
    let mesh = tessellate(arena, r.solid).unwrap_or_else(|e| panic!("{what}: tessellate: {e:?}"));
    assert_watertight(&mesh, what);
    let v = mesh_signed_volume(&mesh);
    assert!(v > 0.0, "{what}: mesh volume {v} not positive");
    assert_rel_eq(v, exact, 1e-2, &format!("{what}: mesh volume"));
}

/// `(planes, cylinders, reversed cylinders, cones, reversed cones)`.
fn surface_census(arena: &BrepArena, faces: &[FaceId]) -> (usize, usize, usize, usize, usize) {
    let mut c = (0, 0, 0, 0, 0);
    for &f in faces {
        match arena.face(f).expect("face").surface {
            Some(Surface::Plane(_)) => c.0 += 1,
            Some(Surface::Cylinder { reversed, .. }) => {
                c.1 += 1;
                c.2 += usize::from(reversed);
            }
            Some(Surface::Cone { reversed, .. }) => {
                c.3 += 1;
                c.4 += usize::from(reversed);
            }
            other => panic!("unexpected surface {other:?}"),
        }
    }
    c
}

// =========================================================================
// 1–4. Partial turn: the tunnel
// =========================================================================

#[test]
fn partial_turn_hole_is_a_tunnel_between_the_caps() {
    let profile = xy_profile(&RECT, &[&RECT_HOLE]);
    // 180° and 90° snap their trig; 1 rad and 350° do not (350° makes every
    // sweep arc a major arc).
    for angle in [PI / 2.0, PI, 1.0, 350.0_f64.to_radians()] {
        let mut arena = BrepArena::new();
        let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle)
            .unwrap_or_else(|e| panic!("revolve({angle}): {e:?}"));

        // Census: the hole-free wedge (V=8, E=12, F=6) plus the tunnel
        // (V += 8, E += 12, F += 4, R += 2); one shell of genus 1.
        let report = validate_solid(&arena, r.solid)
            .unwrap_or_else(|e| panic!("validates at {angle}: {e:?}"));
        assert_eq!(report.vertices, 16, "V at {angle}");
        assert_eq!(report.edges, 24, "E at {angle}");
        assert_eq!(report.faces, 10, "F at {angle}");
        assert_eq!(report.rings, 2, "one ring on each cap at {angle}");
        assert_eq!(report.shells, 1);
        assert_eq!(report.genus, 1, "one through-hole");
        assert_eq!((report.euler_lhs, report.euler_rhs), (0, 0));

        // The caps carry the hole as a ring each.
        for cap in [r.start_cap, r.end_cap] {
            let cap = arena.face(cap.expect("cap")).expect("cap face");
            assert_eq!(cap.inner_loops.len(), 1, "cap ring at {angle}");
        }

        // Walls: the outer loop's four, then the hole's four.
        assert_eq!(r.walls.len(), 8);
        let hole_walls = &r.walls[4..];
        assert_eq!(
            surface_census(&arena, hole_walls),
            (2, 2, 1, 0, 0),
            "hole walls at {angle}"
        );
        for &f in hole_walls {
            match arena.face(f).expect("wall").surface {
                // The tunnel's wall at its LARGER radius has the material
                // beyond it: it faces the axis (the cavity sense). The wall
                // at its smaller radius faces away from the axis.
                Some(Surface::Cylinder {
                    radius, reversed, ..
                }) => {
                    assert!(radius == 1.25 || radius == 1.75, "radius {radius}");
                    assert_eq!(reversed, radius == 1.75, "sense at r = {radius}");
                }
                // The tunnel's end walls face INTO the void: +x̂ at the
                // hole's low-x side, −x̂ at its high-x side.
                Some(Surface::Plane(p)) => {
                    let x = p.point.x();
                    assert!(x == 1.0 || x == 2.0, "plane at x = {x}");
                    let want = if x == 1.0 { 1.0 } else { -1.0 };
                    assert_eq!((p.normal.x, p.normal.y, p.normal.z), (want, 0.0, 0.0));
                }
                other => panic!("unexpected hole wall {other:?}"),
            }
        }

        let exact = pappus(angle, &RECT, &[&RECT_HOLE]);
        let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
        assert_rel_eq(v, exact, 1e-9, &format!("Pappus at {angle}"));
        assert_mesh_matches(&arena, &r, exact, &format!("partial {angle}"));
    }
}

#[test]
fn partial_turn_two_holes_raise_the_genus_twice() {
    let a: [(f64, f64); 4] = [(0.25, 1.25), (1.0, 1.25), (1.0, 1.75), (0.25, 1.75)];
    let b: [(f64, f64); 3] = [(1.5, 1.2), (2.75, 1.3), (2.0, 1.8)];
    let profile = xy_profile(&RECT, &[&a, &b]);
    let angle = 2.0;
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle).expect("two holes");

    let report = validate_solid(&arena, r.solid).expect("validates");
    // Wedge (8, 12, 6) + rectangle tunnel (8, 12, 4, 2 rings) + triangle
    // tunnel (6, 9, 3, 2 rings).
    assert_eq!(
        (
            report.vertices,
            report.edges,
            report.faces,
            report.rings,
            report.shells,
            report.genus
        ),
        (22, 33, 13, 4, 1, 2)
    );
    assert_eq!((report.euler_lhs, report.euler_rhs), (-2, -2));
    assert_eq!(r.walls.len(), 4 + 4 + 3);
    // The triangle's three edges are all oblique: three cone patches.
    assert_eq!(surface_census(&arena, &r.walls[8..]).3, 3);

    let exact = pappus(angle, &RECT, &[&a, &b]);
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, exact, 1e-9, "Pappus, two holes");
    assert_mesh_matches(&arena, &r, exact, "two holes");
}

// =========================================================================
// 1–4. Full turn: the void
// =========================================================================

#[test]
fn full_turn_hole_is_a_toroidal_void_shell() {
    let profile = xy_profile(&RECT, &[&RECT_HOLE]);
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("full turn");

    // The washer (V=4, E=6, F=4, R=2, G=1) and a second washer-shaped shell
    // around the void, counted the same way.
    let report = validate_solid(&arena, r.solid).expect("validates");
    assert_eq!(
        (
            report.vertices,
            report.edges,
            report.faces,
            report.rings,
            report.shells,
            report.genus
        ),
        (8, 12, 8, 4, 2, 2)
    );
    assert_eq!((report.euler_lhs, report.euler_rhs), (0, 0));

    // Each shell alone is a closed genus-1 surface: V − E + F − R = 0.
    let shells = arena.solid(r.solid).expect("solid").shells.clone();
    assert_eq!(shells.len(), 2);
    assert_eq!(shells[0], r.shell, "the peripheral shell comes first");
    for &sh in &shells {
        let shell = arena.shell(sh).expect("shell");
        assert_eq!(shell.genus, 1);
        assert_eq!(shell.faces.len(), 4);
    }

    // The void shell's faces look INTO the void.
    let void_faces = arena.shell(shells[1]).expect("void shell").faces.clone();
    assert_eq!(&r.walls[r.walls.len() - 4..], void_faces.as_slice());
    assert_eq!(surface_census(&arena, &void_faces), (2, 2, 1, 0, 0));
    for &f in &void_faces {
        match arena.face(f).expect("void face").surface {
            Some(Surface::Cylinder {
                radius, reversed, ..
            }) => assert_eq!(reversed, radius == 1.75, "sense at r = {radius}"),
            Some(Surface::Plane(p)) => {
                let want = if p.point.x() == 1.0 { 1.0 } else { -1.0 };
                assert_eq!((p.normal.x, p.normal.y, p.normal.z), (want, 0.0, 0.0));
            }
            other => panic!("unexpected void face {other:?}"),
        }
    }

    // 2π·(1.5·3·1 − 1.5·1·0.5) = 2π·3.75 = 7.5π.
    let exact = pappus(2.0 * PI, &RECT, &[&RECT_HOLE]);
    assert_rel_eq(exact, 7.5 * PI, 1e-15, "fixture arithmetic");
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, exact, 1e-9, "Pappus, full turn");
    assert_mesh_matches(&arena, &r, exact, "full turn");
}

#[test]
fn full_turn_oblique_hole_sweeps_cone_walls() {
    // A trapezoid hole: one axis-parallel edge, one axis-perpendicular edge,
    // two oblique ones.
    let hole: [(f64, f64); 4] = [(0.5, 1.2), (2.5, 1.2), (2.0, 1.8), (0.5, 1.5)];
    let profile = xy_profile(&RECT, &[&hole]);
    for angle in [2.0 * PI, 2.5] {
        let mut arena = BrepArena::new();
        let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle)
            .unwrap_or_else(|e| panic!("revolve({angle}): {e:?}"));
        validate_solid(&arena, r.solid).unwrap_or_else(|e| panic!("validates at {angle}: {e:?}"));
        let hole_faces = &r.walls[r.walls.len() - 4..];
        // (0.5,1.5)→(0.5,1.2) is the annulus; (0.5,1.2)→(2.5,1.2) the inner
        // cylinder; the other two are cones, both with the material on the
        // larger-radius side (they face the axis).
        assert_eq!(
            surface_census(&arena, hole_faces),
            (1, 1, 0, 2, 2),
            "hole faces at {angle}"
        );
        let exact = pappus(angle, &RECT, &[&hole]);
        let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
        assert_rel_eq(v, exact, 1e-9, &format!("Pappus, oblique hole at {angle}"));
        assert_mesh_matches(&arena, &r, exact, &format!("oblique hole at {angle}"));
    }
}

#[test]
fn full_turn_two_holes_are_two_void_shells() {
    let a: [(f64, f64); 4] = [(0.25, 1.25), (1.0, 1.25), (1.0, 1.75), (0.25, 1.75)];
    let b: [(f64, f64); 3] = [(1.5, 1.2), (2.75, 1.3), (2.0, 1.8)];
    let profile = xy_profile(&RECT, &[&a, &b]);
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("two voids");
    let report = validate_solid(&arena, r.solid).expect("validates");
    assert_eq!((report.shells, report.genus), (3, 3));
    assert_eq!((report.euler_lhs, report.euler_rhs), (0, 0));
    let exact = pappus(2.0 * PI, &RECT, &[&a, &b]);
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, exact, 1e-9, "Pappus, two voids");
    assert_mesh_matches(&arena, &r, exact, "two voids");
}

// =========================================================================
// Frames: the radial direction flipped, the axis reversed, another plane
// =========================================================================

/// An L-shaped hole (no symmetry: a mirrored or reversed hole lands outside
/// the outer loop or changes the volume).
const L_HOLE: [(f64, f64); 6] = [
    (0.5, 1.2),
    (2.5, 1.2),
    (2.5, 1.4),
    (1.0, 1.4),
    (1.0, 1.8),
    (0.5, 1.8),
];

#[test]
fn every_frame_orientation_builds_the_same_volume() {
    let exact_per_radian = pappus(1.0, &RECT, &[&L_HOLE]);
    // (profile y sign, axis direction sign): the profile above or below the
    // axis (below flips ŵ, so m̂ = −n̂), the axis pointing either way.
    for (y_sign, axis_sign) in [(1.0, 1.0), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
        let flip = |poly: &[(f64, f64)]| -> Vec<(f64, f64)> {
            poly.iter().map(|&(x, y)| (x, y_sign * y)).collect()
        };
        let (outer, hole) = (flip(&RECT), flip(&L_HOLE));
        let profile = xy_profile(&outer, &[&hole]);
        let axis = Vector3::new(axis_sign, 0.0, 0.0);
        for angle in [1.25, 2.0 * PI] {
            let what = format!("y×{y_sign}, axis×{axis_sign}, angle {angle}");
            let mut arena = BrepArena::new();
            let r = revolve(&mut arena, &profile, AXIS_O, axis, angle)
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
            validate_solid(&arena, r.solid).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
            assert_rel_eq(v, angle * exact_per_radian, 1e-9, &what);
            assert_mesh_matches(&arena, &r, angle * exact_per_radian, &what);
        }
    }
}

#[test]
fn a_profile_in_a_tilted_plane_about_an_offset_axis() {
    // Plane through (2, −1, 0.5) spanned by û = (0, 0.6, 0.8) and
    // v̂ = (1, 0, 0); the axis runs along û through the plane origin, so a
    // profile point (u, v) has axial coordinate u and radius |v|.
    let origin = Point3::new(2.0, -1.0, 0.5);
    let u = Vector3::new(0.0, 0.6, 0.8);
    let v = Vector3::new(1.0, 0.0, 0.0);
    let profile = Profile::new(origin, u, v, pts(&RECT), vec![pts(&L_HOLE)]).expect("profile");
    for angle in [0.75, 2.0 * PI] {
        let mut arena = BrepArena::new();
        let r = revolve(&mut arena, &profile, origin, u, angle)
            .unwrap_or_else(|e| panic!("tilted, angle {angle}: {e:?}"));
        validate_solid(&arena, r.solid).unwrap_or_else(|e| panic!("tilted {angle}: {e:?}"));
        let exact = pappus(angle, &RECT, &[&L_HOLE]);
        let vol = geom::signed_volume(&arena, r.solid).expect("signed volume");
        assert_rel_eq(vol, exact, 1e-9, &format!("tilted, angle {angle}"));
        assert_mesh_matches(&arena, &r, exact, &format!("tilted, angle {angle}"));
    }
}

// =========================================================================
// An outer loop with an edge ON the axis (the lathe family), holed
// =========================================================================

/// Rectangle x∈[0,3], y∈[0,2]: its low edge lies on the axis.
const ON_AXIS_RECT: [(f64, f64); 4] = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)];
/// Rectangle x∈[1,2], y∈[0.5,1.5].
const MID_HOLE: [(f64, f64); 4] = [(1.0, 0.5), (2.0, 0.5), (2.0, 1.5), (1.0, 1.5)];

#[test]
fn on_axis_outer_full_turn_is_a_cylinder_with_a_void() {
    let profile = xy_profile(&ON_AXIS_RECT, &[&MID_HOLE]);
    let mut arena = BrepArena::new();
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect("lathe + void");
    let report = validate_solid(&arena, r.solid).expect("validates");
    // The solid cylinder is a ball (genus 0); the void is a torus.
    assert_eq!((report.shells, report.genus), (2, 1));
    assert_eq!(report.euler_lhs, report.euler_rhs);
    // π·2²·3 − 2π·(1·1)·1 = 10π.
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, 10.0 * PI, 1e-9, "cylinder minus toroidal void");
    assert_mesh_matches(&arena, &r, 10.0 * PI, "cylinder with void");
}

#[test]
fn on_axis_outer_partial_turn_is_a_wedge_with_a_tunnel() {
    let profile = xy_profile(&ON_AXIS_RECT, &[&MID_HOLE]);
    for angle in [PI / 2.0, 4.0] {
        let mut arena = BrepArena::new();
        let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle)
            .unwrap_or_else(|e| panic!("wedge + tunnel at {angle}: {e:?}"));
        let report = validate_solid(&arena, r.solid).unwrap_or_else(|e| panic!("validates: {e:?}"));
        assert_eq!((report.shells, report.genus, report.rings), (1, 1, 2));
        assert_eq!(report.euler_lhs, report.euler_rhs);
        let exact = angle / (2.0 * PI) * 10.0 * PI;
        let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
        assert_rel_eq(v, exact, 1e-9, &format!("wedge + tunnel at {angle}"));
        assert_mesh_matches(&arena, &r, exact, &format!("wedge + tunnel at {angle}"));
    }
}

// =========================================================================
// 5. Refusals: typed, and the arena untouched
// =========================================================================

#[test]
fn a_hole_on_the_axis_is_refused_by_name() {
    // The outer loop lies on the axis (a legitimate lathe shape); the hole
    // is strictly inside it but within rounding of the axis, where its wall
    // would pinch.
    let hole: [(f64, f64); 4] = [(1.0, 1e-12), (2.0, 1e-12), (2.0, 1.0), (1.0, 1.0)];
    let profile = xy_profile(&ON_AXIS_RECT, &[&MID_HOLE_FAR, &hole]);
    for angle in [PI, 2.0 * PI] {
        let mut arena = BrepArena::new();
        let err = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle).expect_err("hole on axis");
        assert_eq!(err, KernelV2Error::RevolveAxisIntersectsHole { hole: 1 });
        assert_eq!(arena, BrepArena::new(), "arena untouched");
    }
}

/// A small hole well clear of everything (hole 0 of the refusal fixture, so
/// the refused hole's index is not 0).
const MID_HOLE_FAR: [(f64, f64); 4] = [(0.25, 1.5), (0.75, 1.5), (0.75, 1.75), (0.25, 1.75)];

#[test]
fn an_outer_loop_across_the_axis_is_the_profiles_refusal() {
    // y ∈ [−1, 2]: the outer loop crosses the axis; the hole is clear of it.
    let outer: [(f64, f64); 4] = [(0.0, -1.0), (3.0, -1.0), (3.0, 2.0), (0.0, 2.0)];
    let profile = xy_profile(&outer, &[&RECT_HOLE]);
    for angle in [PI, 2.0 * PI] {
        let mut arena = BrepArena::new();
        let err = revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle).expect_err("crossing");
        assert_eq!(err, KernelV2Error::RevolveAxisIntersectsProfile);
        assert_eq!(arena, BrepArena::new(), "arena untouched");
    }
}

#[test]
fn a_full_turn_hole_with_consecutive_annular_edges_stays_typed() {
    // The hole's low-x side is two collinear axis-perpendicular edges. A
    // full turn would sweep them into two coplanar neighbouring annuli — the
    // same typed wall the outer loop has.
    let hole: [(f64, f64); 5] = [
        (1.0, 1.25),
        (2.0, 1.25),
        (2.0, 1.75),
        (1.0, 1.75),
        (1.0, 1.5),
    ];
    let profile = xy_profile(&RECT, &[&hole]);
    let mut arena = BrepArena::new();
    let err = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 2.0 * PI).expect_err("annuli");
    assert!(
        matches!(err, KernelV2Error::NotImplemented(_)),
        "typed: {err:?}"
    );
    assert_eq!(arena, BrepArena::new(), "arena untouched");

    // A partial turn has no such wall: the two edges sweep two sectors.
    let r = revolve(&mut arena, &profile, AXIS_O, AXIS_D, 1.0).expect("partial builds");
    validate_solid(&arena, r.solid).expect("validates");
    let v = geom::signed_volume(&arena, r.solid).expect("signed volume");
    assert_rel_eq(v, pappus(1.0, &RECT, &[&RECT_HOLE]), 1e-9, "Pappus");
}

// =========================================================================
// Determinism, and the hole-free path unmoved
// =========================================================================

#[test]
fn holed_revolve_is_deterministic() {
    let profile = xy_profile(&RECT, &[&L_HOLE]);
    for angle in [1.0, 2.0 * PI] {
        let build = || {
            let mut arena = BrepArena::new();
            revolve(&mut arena, &profile, AXIS_O, AXIS_D, angle).expect("revolve");
            arena
        };
        assert_eq!(build(), build(), "bit-identical arenas at {angle}");
    }
}

#[test]
fn the_outer_loops_faces_are_the_hole_free_solids() {
    // The outer loop builds what it builds alone: same face ids, same
    // surfaces. The holes only append.
    for angle in [1.0, 2.0 * PI] {
        let mut plain = BrepArena::new();
        let p = revolve(&mut plain, &xy_profile(&RECT, &[]), AXIS_O, AXIS_D, angle).expect("plain");
        let mut holed = BrepArena::new();
        let h = revolve(
            &mut holed,
            &xy_profile(&RECT, &[&RECT_HOLE]),
            AXIS_O,
            AXIS_D,
            angle,
        )
        .expect("holed");
        assert_eq!((p.start_cap, p.end_cap), (h.start_cap, h.end_cap));
        assert_eq!(p.walls.as_slice(), &h.walls[..p.walls.len()]);
        for &f in &p.walls {
            assert_eq!(
                plain.face(f).expect("plain face").surface,
                holed.face(f).expect("holed face").surface
            );
        }
    }
}

#[test]
fn holed_revolve_solids_convert_as_boolean_operands() {
    for angle in [1.0, 2.0 * PI] {
        let mut arena = BrepArena::new();
        let r = revolve(
            &mut arena,
            &xy_profile(&RECT, &[&RECT_HOLE]),
            AXIS_O,
            AXIS_D,
            angle,
        )
        .expect("revolve");
        to_yang_brep(&arena, r.solid)
            .unwrap_or_else(|e| panic!("operand conversion at {angle}: {e:?}"));
    }
}

// =========================================================================
// 6. The `Kernel` trait, end to end
// =========================================================================

mod adapter {
    use super::*;
    use kernel_v2::KernelV2Adapter;
    use std::collections::HashMap;
    use waffle_types::kernel::{
        ClosedProfile, Kernel, KernelError, KernelId, KernelIntrospect, TopoKind,
    };

    fn loop_profile(ids: &[u32], is_outer: bool) -> ClosedProfile {
        ClosedProfile {
            entity_ids: vec![],
            is_outer,
            vertex_ids: ids.to_vec(),
            circle: None,
            spline_segments: vec![],
            arc_segments: vec![],
        }
    }

    /// Stage `outer` with `hole` as its inner loop on the XY plane; returns
    /// the holed face.
    fn stage(k: &mut KernelV2Adapter, outer: &[(f64, f64)], hole: &[(f64, f64)]) -> KernelId {
        let mut positions: HashMap<u32, (f64, f64)> = HashMap::new();
        let outer_ids: Vec<u32> = (0..outer.len() as u32).collect();
        let hole_ids: Vec<u32> = (100..100 + hole.len() as u32).collect();
        for (id, p) in outer_ids.iter().zip(outer) {
            positions.insert(*id, *p);
        }
        for (id, p) in hole_ids.iter().zip(hole) {
            positions.insert(*id, *p);
        }
        let faces = k
            .make_faces_from_profiles(
                &[
                    loop_profile(&outer_ids, true),
                    loop_profile(&hole_ids, false),
                ],
                [0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [1.0, 0.0, 0.0],
                &positions,
            )
            .expect("stage holed profile");
        faces[0]
    }

    #[test]
    fn revolve_face_of_a_holed_profile_partial_and_full() {
        // (degrees, faces, shells written to STEP as voids)
        for (angle_deg, expect_faces, voids) in [(180.0_f64, 10usize, 0usize), (360.0, 8, 1)] {
            let mut k = KernelV2Adapter::new();
            let face = stage(&mut k, &RECT, &RECT_HOLE);
            let handle = k
                .revolve_face(face, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], angle_deg)
                .unwrap_or_else(|e| panic!("revolve_face({angle_deg}°): {e:?}"));

            assert_eq!(
                k.list_faces(&handle).len(),
                expect_faces,
                "faces at {angle_deg}°"
            );
            let exact = pappus(angle_deg.to_radians(), &RECT, &[&RECT_HOLE]);
            let v = k.solid_volume(&handle).expect("exact volume");
            assert_rel_eq(v, exact, 1e-9, &format!("solid_volume at {angle_deg}°"));

            // Every face has a signature (typed surface, finite area).
            let sigs = k.compute_all_signatures(&handle, TopoKind::Face);
            assert_eq!(sigs.len(), expect_faces);
            for (_, s) in &sigs {
                assert!(s.area.expect("area") > 0.0);
            }

            let mesh = k.tessellate(&handle, 1e-3).expect("tessellates");
            assert!(!mesh.indices.is_empty());
            let edges = k.extract_edges(&handle, 1e-3).expect("edges");
            assert!(!edges.edge_ranges.is_empty());

            let step = k.export_step(&handle, "holed_revolve.step").expect("STEP");
            assert_eq!(
                step.matches("BREP_WITH_VOIDS").count(),
                usize::from(voids > 0),
                "a full-turn hole is a void shell at {angle_deg}°"
            );
            assert_eq!(
                step.matches("MANIFOLD_SOLID_BREP").count(),
                usize::from(voids == 0),
                "a partial-turn hole stays one shell at {angle_deg}°"
            );
            assert_eq!(step.matches("ADVANCED_FACE").count(), expect_faces);
        }
    }

    /// A holed revolve as a boolean operand: a slot cut radially through the
    /// outer wall, both hole walls and the bore, at both turn kinds (the
    /// tunnel, and the void shell the slot opens to the outside). The removed
    /// volume is closed-form: the slot `x ∈ [1.3, 1.7]`, `|y| < 0.4` meets
    /// material at radii `[1, 1.25] ∪ [1.75, 2]`, and the strip `|y| < 0.4`
    /// of a half disc of radius `R` has area
    /// `F(R) = 0.4·√(R² − 0.16) + R²·asin(0.4/R)`.
    #[test]
    fn a_slot_through_the_hole_walls_subtracts_exactly() {
        const SLOT: [(f64, f64); 4] = [(1.3, -0.4), (1.7, -0.4), (1.7, 0.4), (1.3, 0.4)];
        let strip = |r: f64| 0.4 * (r * r - 0.16_f64).sqrt() + r * r * (0.4 / r).asin();
        let per_half_turn = 0.4 * ((strip(2.0) - strip(1.75)) + (strip(1.25) - strip(1.0)));

        for (angle_deg, half_turns) in [(180.0_f64, 1.0_f64), (360.0, 2.0)] {
            let mut k = KernelV2Adapter::new();
            let face = stage(&mut k, &RECT, &RECT_HOLE);
            let tube = k
                .revolve_face(face, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], angle_deg)
                .unwrap_or_else(|e| panic!("revolve_face({angle_deg}°): {e:?}"));

            // The slot: its rectangle on the plane z = −3, extruded through
            // z = +3 — across the whole tube, clear of every tube face plane.
            let mut positions: HashMap<u32, (f64, f64)> = HashMap::new();
            let ids: Vec<u32> = (0..4).collect();
            for (id, p) in ids.iter().zip(&SLOT) {
                positions.insert(*id, *p);
            }
            let slot_face = k
                .make_faces_from_profiles(
                    &[loop_profile(&ids, true)],
                    [0.0, 0.0, -3.0],
                    [0.0, 0.0, 1.0],
                    [1.0, 0.0, 0.0],
                    &positions,
                )
                .expect("stage slot")[0];
            let slot = k
                .extrude_face(slot_face, [0.0, 0.0, 1.0], 6.0)
                .expect("slot box");

            let cut = k
                .boolean_subtract(&tube, &slot)
                .unwrap_or_else(|e| panic!("subtract at {angle_deg}°: {e:?}"));
            let exact =
                pappus(angle_deg.to_radians(), &RECT, &[&RECT_HOLE]) - half_turns * per_half_turn;
            let v = k.solid_volume(&cut).expect("exact volume");
            assert_rel_eq(v, exact, 1e-9, &format!("cut volume at {angle_deg}°"));
            let mesh = k.tessellate(&cut, 1e-3).expect("tessellates");
            assert!(!mesh.indices.is_empty());
        }
    }

    #[test]
    fn a_hole_on_the_axis_is_invalid_input_not_a_capability_wall() {
        let mut k = KernelV2Adapter::new();
        let hole: [(f64, f64); 4] = [(1.0, 1e-12), (2.0, 1e-12), (2.0, 1.0), (1.0, 1.0)];
        let face = stage(&mut k, &ON_AXIS_RECT, &hole);
        let err = k
            .revolve_face(face, [0.0, 0.0, 0.0], [1.0, 0.0, 0.0], 360.0)
            .expect_err("hole on the axis");
        match err {
            KernelError::Other { message } => assert!(
                message.contains("hole loop 0 of the profile touches or crosses the revolve axis"),
                "names the hole: {message}"
            ),
            other => panic!("invalid input must be a plain error, got {other:?}"),
        }
    }
}

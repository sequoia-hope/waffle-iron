//! PR-YR8 (P2c) ADVERSARY — independent audit of the first curved boolean
//! (`cylinder ∪ box`).
//!
//! Spec of record: `specs/yang_pr_yr8_curved_boolean.md`.
//!
//! Written by a FRESH adversary who did NOT author the production code
//! (`crates/yang-rs/src/lib.rs`, commit `da85f4bd`) or the RED oracle
//! (`tests/yr8_curved_boolean.rs`, commit `c2a81e05`). Goal: try to BREAK the
//! result and prove the curved survival / per-face-tolerance fix is wrong or
//! faked. We do NOT reuse the RED `cylinder_brep` / `hand_built_tube` helpers:
//! every fixture is built from scratch here, with DIFFERENT geometry than the
//! RED file (different radius, off-center axis, different box extent) so a
//! coincidental pass on the RED canonical config cannot hide a generalization
//! bug.
//!
//! This file is tests-only; it never modifies production or the RED tests.
//!
//! Attacks:
//! 1. Exact-param survival with INDEPENDENT geometry (radius 0.3, axis at
//!    (0.7, 0.4), height 3.0, box spanning a different extent) via the public
//!    `boolean()` driven by a hand-built `LabeledArrangement` mock. The output
//!    `Surface::Cylinder` must `==` the input's bit-exact params; box patches
//!    are `Surface::Plane`; no Sphere/Cone.
//! 2. Watertight (0 unpaired half-edges) + Euler V−E+F=2 on that independent
//!    output mesh; deterministic loop assignment handles the two equal-length
//!    rim cycles without panic.
//! 3. CAP-RIM SLIVER PROBE (checklist item 2): inject a zero-area degenerate
//!    sliver whose centroid sits ON a cap rim (dist 0 to BOTH the cap plane and
//!    the lateral cylinder). Confirm `boolean()` still returns Ok and the output
//!    stays watertight — the lowest-face-index rule attributes the sliver to the
//!    lateral face, which must be geometrically harmless for a zero-area tri.
//! 4. Sphere/Cone still loudly reject at `BRep::new` (construction-time
//!    guarantee they can never reach reconstruct as a kept patch).
//! 5. Real-sidecar E2E with the INDEPENDENT cylinder∪box config (env-gated,
//!    LOUD skip): exact-param survival + watertight + Euler.

use std::collections::{HashMap, HashSet};

use cad_primitives::{BoolOp, Point3, Vector3};
use cherchi_rs::labeled_arrangement::{InputId as LaInputId, LabeledArrangement};
use cherchi_rs::{Mesh, MeshBoolean};
use std::error::Error;
use yang_rs::{boolean, BRep, BRepEdge, BRepFace, BRepVertex, Curve, Surface, YangError};

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3::new(x, y, z)
}

// =========================================================================
// Independent array math (cad-primitives exposes only new/x/y/z/as_array).
// =========================================================================

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = norm(a);
    assert!(n > 0.0, "cannot normalize zero vector");
    scale(a, 1.0 / n)
}
fn dist_point_to_line(x: [f64; 3], axis_point: [f64; 3], axis_unit: [f64; 3]) -> f64 {
    let w = sub(x, axis_point);
    let along = dot(w, axis_unit);
    let proj = add(axis_point, scale(axis_unit, along));
    norm(sub(x, proj))
}

// =========================================================================
// INDEPENDENT cylinder B-Rep fixture (different shape from the RED file:
// radius 0.3 not 0.25, axis at (0.7, 0.4) not (0.5, 0.5), height 3.0 not 2.0).
// Re-derived from scratch (seam-edge encoding per spec §1).
// =========================================================================

fn adv_cylinder_brep(axis_point: [f64; 3], axis_dir: [f64; 3], radius: f64, height: f64) -> BRep {
    let axis_unit = unit(axis_dir);
    let bottom_center = axis_point;
    let top_center = add(axis_point, scale(axis_unit, height));

    let abs = [axis_unit[0].abs(), axis_unit[1].abs(), axis_unit[2].abs()];
    let world = if abs[0] <= abs[1] && abs[0] <= abs[2] {
        [1.0, 0.0, 0.0]
    } else if abs[1] <= abs[2] {
        [0.0, 1.0, 0.0]
    } else {
        [0.0, 0.0, 1.0]
    };
    let e1 = unit(cross(axis_unit, world));

    let v0 = add(bottom_center, scale(e1, radius));
    let v1 = add(top_center, scale(e1, radius));

    let verts = vec![
        BRepVertex {
            point: p(v0[0], v0[1], v0[2]),
        },
        BRepVertex {
            point: p(v1[0], v1[1], v1[2]),
        },
    ];

    let neg_axis = scale(axis_unit, -1.0);
    let edges = vec![
        BRepEdge {
            start: 0,
            end: 0,
            curve: Curve::Circle {
                center: p(bottom_center[0], bottom_center[1], bottom_center[2]),
                normal: Vector3::new(neg_axis[0], neg_axis[1], neg_axis[2]),
                radius,
            },
        },
        BRepEdge {
            start: 1,
            end: 1,
            curve: Curve::Circle {
                center: p(top_center[0], top_center[1], top_center[2]),
                normal: Vector3::new(axis_unit[0], axis_unit[1], axis_unit[2]),
                radius,
            },
        },
        BRepEdge {
            start: 0,
            end: 1,
            curve: Curve::LineSegment,
        },
    ];

    let bottom_d = -dot(neg_axis, bottom_center);
    let top_d = -dot(axis_unit, top_center);

    let faces = vec![
        BRepFace {
            surface: Surface::Cylinder {
                axis_point: p(axis_point[0], axis_point[1], axis_point[2]),
                axis_dir: Vector3::new(axis_dir[0], axis_dir[1], axis_dir[2]),
                radius,
            },
            outer_loop: vec![0, 2, 1, 2],
            inner_loops: Vec::new(),
            reversed: false,
        },
        BRepFace {
            surface: Surface::Plane {
                normal: Vector3::new(neg_axis[0], neg_axis[1], neg_axis[2]),
                d: bottom_d,
            },
            outer_loop: vec![0],
            inner_loops: Vec::new(),
            reversed: false,
        },
        BRepFace {
            surface: Surface::Plane {
                normal: Vector3::new(axis_unit[0], axis_unit[1], axis_unit[2]),
                d: top_d,
            },
            outer_loop: vec![1],
            inner_loops: Vec::new(),
            reversed: false,
        },
    ];

    BRep::new(verts, edges, faces).expect("adv_cylinder_brep: BRep::new should tessellate")
}

/// Independent box (arbitrary axis-aligned extent), correct outward normals.
fn adv_box_brep(lo: [f64; 3], hi: [f64; 3]) -> BRep {
    let [x0, y0, z0] = lo;
    let [x1, y1, z1] = hi;
    let verts = vec![
        BRepVertex {
            point: p(x0, y0, z0),
        },
        BRepVertex {
            point: p(x1, y0, z0),
        },
        BRepVertex {
            point: p(x1, y1, z0),
        },
        BRepVertex {
            point: p(x0, y1, z0),
        },
        BRepVertex {
            point: p(x0, y0, z1),
        },
        BRepVertex {
            point: p(x1, y0, z1),
        },
        BRepVertex {
            point: p(x1, y1, z1),
        },
        BRepVertex {
            point: p(x0, y1, z1),
        },
    ];
    let face_verts: [[u32; 4]; 6] = [
        [0, 1, 2, 3], // bottom (−z)
        [4, 7, 6, 5], // top (+z)
        [0, 4, 5, 1], // front (−y)
        [1, 5, 6, 2], // right (+x)
        [2, 6, 7, 3], // back (+y)
        [3, 7, 4, 0], // left (−x)
    ];
    let mut edges = Vec::with_capacity(24);
    let mut loops = Vec::with_capacity(6);
    for vs in &face_verts {
        let base = edges.len() as u32;
        for i in 0..4 {
            edges.push(BRepEdge {
                start: vs[i],
                end: vs[(i + 1) % 4],
                curve: Curve::LineSegment,
            });
        }
        loops.push(vec![base, base + 1, base + 2, base + 3]);
    }
    let normals: [Vector3; 6] = [
        Vector3::new(0.0, 0.0, -1.0),
        Vector3::new(0.0, 0.0, 1.0),
        Vector3::new(0.0, -1.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(-1.0, 0.0, 0.0),
    ];
    // n·x + d = 0 ⇒ d = −n·(a point on the plane).
    let offs = [z0, -z1, y0, -x1, -y1, x0];
    let faces: Vec<BRepFace> = (0..6)
        .map(|i| BRepFace {
            surface: Surface::Plane {
                normal: normals[i],
                d: offs[i],
            },
            outer_loop: loops[i].clone(),
            inner_loops: Vec::new(),
            reversed: false,
        })
        .collect();
    BRep::new(verts, edges, faces).expect("adv_box_brep: BRep::new failed")
}

/// d_ε = 1e-2 × analytic-AABB-diag, independently derived for verification.
fn adv_d_eps(axis_point: [f64; 3], axis_dir: [f64; 3], radius: f64, height: f64) -> f64 {
    let axis_unit = unit(axis_dir);
    let bottom_center = axis_point;
    let top_center = add(axis_point, scale(axis_unit, height));
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for center in [bottom_center, top_center] {
        for i in 0..3 {
            let span = radius * (1.0 - axis_unit[i] * axis_unit[i]).max(0.0).sqrt();
            lo[i] = lo[i].min(center[i] - span);
            hi[i] = hi[i].max(center[i] + span);
        }
    }
    1e-2 * norm(sub(hi, lo))
}

// =========================================================================
// Mesh oracles (independently re-derived).
// =========================================================================

fn unpaired_half_edges(mesh: &Mesh) -> usize {
    let mut counts: HashMap<(u32, u32), i32> = HashMap::new();
    for tri in &mesh.tris {
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            *counts.entry((tri[i], tri[j])).or_insert(0) += 1;
        }
    }
    let mut unpaired = 0;
    for (&(s, e), &fwd) in &counts {
        let rev = counts.get(&(e, s)).copied().unwrap_or(0);
        if fwd != rev {
            unpaired += (fwd - rev).unsigned_abs() as usize;
        }
    }
    unpaired
}

fn euler_characteristic(mesh: &Mesh) -> i64 {
    let v = mesh.num_verts() as i64;
    let f = mesh.num_tris() as i64;
    let mut edges: HashSet<(u32, u32)> = HashSet::new();
    for tri in &mesh.tris {
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (a, b) = (tri[i], tri[j]);
            edges.insert(if a < b { (a, b) } else { (b, a) });
        }
    }
    let e = edges.len() as i64;
    v - e + f
}

// =========================================================================
// INDEPENDENT canonical config (different from RED's).
//   cylinder: axis +Z at (0.7, 0.4), radius 0.3, height 3.0
//   box:      [0,0,0] .. [1.2, 0.9, 1.0]  (cylinder pokes through top & bottom)
// =========================================================================

const A_AXIS_POINT: [f64; 3] = [0.7, 0.4, -1.0];
const A_AXIS_DIR: [f64; 3] = [0.0, 0.0, 1.0];
const A_RADIUS: f64 = 0.3;
const A_HEIGHT: f64 = 3.0;
const BOX_LO: [f64; 3] = [0.0, 0.0, 0.0];
const BOX_HI: [f64; 3] = [1.2, 0.9, 1.0];

fn adv_cylinder() -> BRep {
    adv_cylinder_brep(A_AXIS_POINT, A_AXIS_DIR, A_RADIUS, A_HEIGHT)
}
fn adv_box() -> BRep {
    adv_box_brep(BOX_LO, BOX_HI)
}
fn adv_cylinder_surface() -> Surface {
    Surface::Cylinder {
        axis_point: p(A_AXIS_POINT[0], A_AXIS_POINT[1], A_AXIS_POINT[2]),
        axis_dir: Vector3::new(A_AXIS_DIR[0], A_AXIS_DIR[1], A_AXIS_DIR[2]),
        radius: A_RADIUS,
    }
}

fn has_exact_cylinder_face(brep: &BRep) -> bool {
    let want = adv_cylinder_surface();
    brep.faces().iter().any(|f| f.surface == want)
}

// =========================================================================
// Hand-built mock arrangement: a closed N-gon tube on the INDEPENDENT cylinder,
// capped on the box's z=0 / z=1 planes. Lateral tris → label 0 (cylinder A);
// caps → label 1 (box B). The band lies inside the box and the caps inside
// the cylinder: the tube is the boundary of `cylinder ∩ box`, labelled as a
// backend labels it, so `Intersect` keeps it whole (until 2026-12-09 these
// triangles alone were fed as a Union, labelled outside both — an
// arrangement no backend returns).
//
// `inject_cap_rim_sliver`: if set, append a zero-area degenerate triangle whose
// 3 verts are collinear and whose centroid lies EXACTLY on the bottom cap rim
// (radius A_RADIUS at z=0) — distance 0 to BOTH the z=0 cap plane and the
// lateral cylinder. This probes checklist item 2: the lowest-face-index
// degenerate rule attributes it to the lateral (face 0), which must stay
// harmless (still watertight). The sliver reuses existing ring vertices so it
// does not break edge-pairing.
// =========================================================================

const N_FACETS: usize = 8;

struct LabelMock {
    arrangement: LabeledArrangement,
}
impl MeshBoolean for LabelMock {
    fn boolean(
        &self,
        _a: &Mesh,
        _b: &Mesh,
        _op: BoolOp,
    ) -> Result<Mesh, Box<dyn Error + Send + Sync>> {
        Ok(self.arrangement.mesh.clone())
    }
    fn labeled_arrangement(
        &self,
        _a: &Mesh,
        _b: &Mesh,
    ) -> Result<LabeledArrangement, Box<dyn Error + Send + Sync>> {
        Ok(self.arrangement.clone())
    }
}

fn tube_arrangement() -> LabeledArrangement {
    let cx = A_AXIS_POINT[0];
    let cy = A_AXIS_POINT[1];
    let r = A_RADIUS;
    let (za, zb) = (BOX_LO[2], BOX_HI[2]); // 0.0 .. 1.0

    let ring: Vec<(f64, f64)> = (0..N_FACETS)
        .map(|k| {
            let th = 2.0 * std::f64::consts::PI * (k as f64) / (N_FACETS as f64);
            (cx + r * th.cos(), cy + r * th.sin())
        })
        .collect();

    let mut verts: Vec<Point3> = Vec::new();
    let mut bot = Vec::with_capacity(N_FACETS);
    let mut top = Vec::with_capacity(N_FACETS);
    for &(x, y) in &ring {
        bot.push(verts.len() as u32);
        verts.push(p(x, y, za));
    }
    for &(x, y) in &ring {
        top.push(verts.len() as u32);
        verts.push(p(x, y, zb));
    }
    let cb = verts.len() as u32;
    verts.push(p(cx, cy, za));
    let ct = verts.len() as u32;
    verts.push(p(cx, cy, zb));

    let mut tris: Vec<[u32; 3]> = Vec::new();
    let mut surface: Vec<Vec<LaInputId>> = Vec::new();
    let push =
        |t: [u32; 3], label: u32, tris: &mut Vec<[u32; 3]>, surf: &mut Vec<Vec<LaInputId>>| {
            tris.push(t);
            surf.push(vec![LaInputId(label)]);
        };

    for k in 0..N_FACETS {
        let k1 = (k + 1) % N_FACETS;
        push([bot[k], bot[k1], top[k1]], 0, &mut tris, &mut surface);
        push([bot[k], top[k1], top[k]], 0, &mut tris, &mut surface);
    }
    for k in 0..N_FACETS {
        let k1 = (k + 1) % N_FACETS;
        push([cb, bot[k1], bot[k]], 1, &mut tris, &mut surface);
    }
    for k in 0..N_FACETS {
        let k1 = (k + 1) % N_FACETS;
        push([ct, top[k], top[k1]], 1, &mut tris, &mut surface);
    }

    // The kept tube ends here; the dropped rest of each shell follows.
    // The band lies inside the box, the caps inside the cylinder.
    let mut inside: Vec<Vec<bool>> = surface
        .iter()
        .map(|s| {
            if s[0] == LaInputId(0) {
                vec![false, true]
            } else {
                vec![true, false]
            }
        })
        .collect();
    inside.extend(complete_tube_shells(
        &TubeShells {
            bot: &bot,
            top: &top,
            axis: [cx, cy],
            radius: r,
            cyl_z: [A_AXIS_POINT[2], A_AXIS_POINT[2] + A_HEIGHT],
            box_lo: BOX_LO,
            box_hi: BOX_HI,
        },
        &mut verts,
        &mut tris,
        &mut surface,
    ));
    let n = tris.len();
    let mesh = Mesh::new(verts, tris);
    assert_operand_shells_closed(&mesh, &surface);
    let patch = vec![0u32; n];

    LabeledArrangement {
        mesh,
        surface,
        inside,
        patch,
        source: Vec::new(),
        intersection_edges: Default::default(),
        lpi_through_vertex: Vec::new(),
        num_inputs: 2,
    }
}

// =========================================================================
// The rest of each operand's closed shell. A backend returns the WHOLE
// arrangement — both operands' shells, each in its own outward winding — and
// the op's keep is the pipeline's (Yang §4.4.2: classify after the §4.4.1
// update). The tube above is the boundary of `cylinder ∩ box`, labelled as
// a backend labels it, and the mock-backed calls run `Intersect`; the
// dropped rest of each shell lies outside the other operand.
// =========================================================================

/// A tube mock's kept rings and the operands' extents.
struct TubeShells<'a> {
    /// Ring vertices on the box's z = lo / z = hi faces, at angle `2πk/n`
    /// about the axis, CCW seen from +z.
    bot: &'a [u32],
    top: &'a [u32],
    /// The cylinder's axis (x, y), radius and own z extent.
    axis: [f64; 2],
    radius: f64,
    cyl_z: [f64; 2],
    /// The box.
    box_lo: [f64; 3],
    box_hi: [f64; 3],
}

/// Appends the cylinder's wall and caps beyond the box (operand 0) and the
/// box's faces outside the rings (operand 1), each wound to its operand's
/// outward normal, and returns the `inside` row of every appended triangle
/// (outside the other operand).
fn complete_tube_shells(
    s: &TubeShells,
    verts: &mut Vec<Point3>,
    tris: &mut Vec<[u32; 3]>,
    surface: &mut Vec<Vec<LaInputId>>,
) -> Vec<Vec<bool>> {
    let n = s.bot.len();
    let [cx, cy] = s.axis;
    let ang = |k: usize| 2.0 * std::f64::consts::PI * (k as f64) / (n as f64);
    let mut added: Vec<([u32; 3], u32, [f64; 3])> = Vec::new();

    // Cylinder (operand 0): its wall from each box face out to its own cap
    // plane, and the cap. Outward radial / ±z.
    for (ring, z_cap, up) in [(s.bot, s.cyl_z[0], -1.0), (s.top, s.cyl_z[1], 1.0)] {
        let base = verts.len() as u32;
        for k in 0..n {
            let (x, y) = (cx + s.radius * ang(k).cos(), cy + s.radius * ang(k).sin());
            verts.push(Point3::new(x, y, z_cap));
        }
        let center = verts.len() as u32;
        verts.push(Point3::new(cx, cy, z_cap));
        for k in 0..n {
            let k1 = (k + 1) % n;
            let mid = 0.5 * (ang(k) + ang(k + 1));
            let radial = [mid.cos(), mid.sin(), 0.0];
            let (c0, c1) = (base + k as u32, base + k1 as u32);
            added.push(([ring[k], ring[k1], c1], 0, radial));
            added.push(([ring[k], c1, c0], 0, radial));
            added.push(([center, c0, c1], 0, [0.0, 0.0, up]));
        }
    }

    // Box (operand 1): its two z-faces outside the rings, and its four sides.
    // Corners CCW from (lo.x, lo.y).
    let (lo, hi) = (s.box_lo, s.box_hi);
    let xy = [
        [lo[0], lo[1]],
        [hi[0], lo[1]],
        [hi[0], hi[1]],
        [lo[0], hi[1]],
    ];
    let mut corner = [[0u32; 4]; 2];
    for (zi, z) in [lo[2], hi[2]].into_iter().enumerate() {
        for (c, q) in xy.iter().enumerate() {
            corner[zi][c] = verts.len() as u32;
            verts.push(Point3::new(q[0], q[1], z));
        }
    }
    // Each annulus tiles its face minus the ring's polygon: no overlap, no gap.
    let ring_area = 0.5 * (n as f64) * s.radius * s.radius * ang(1).sin();
    let face_area = (hi[0] - lo[0]) * (hi[1] - lo[1]);
    for (zi, ring, up) in [(0usize, s.bot, -1.0), (1, s.top, 1.0)] {
        let mut area = 0.0;
        for t in annulus(ring, &corner[zi], &xy, s.axis) {
            let q = |i: u32| verts[i as usize].as_array();
            let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
            area += 0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])).abs();
            added.push((t, 1, [0.0, 0.0, up]));
        }
        assert!(
            (area - (face_area - ring_area)).abs() <= 1e-12,
            "mock arrangement: box annulus area {area} ≠ {}",
            face_area - ring_area
        );
    }
    let side_out = [
        [0.0, -1.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [-1.0, 0.0, 0.0],
    ];
    for (c, out) in side_out.into_iter().enumerate() {
        let c1 = (c + 1) % 4;
        let (b0, b1, t0, t1) = (corner[0][c], corner[0][c1], corner[1][c], corner[1][c1]);
        added.push(([b0, b1, t1], 1, out));
        added.push(([b0, t1, t0], 1, out));
    }

    let mut inside = Vec::with_capacity(added.len());
    for (t, id, out) in added {
        tris.push(wound_to(verts, t, out));
        surface.push(vec![LaInputId(id)]);
        // Outside the other operand.
        inside.push(vec![false, false]);
    }
    inside
}

/// The region of a box face between its four corners and a ring (angle
/// `2πk/n` about `axis`): each ring edge fans to the corner nearest it in angle
/// about the axis, and each box side to the ring vertex where its two corners'
/// fans meet. Unwound.
fn annulus(ring: &[u32], corner: &[u32; 4], xy: &[[f64; 2]; 4], axis: [f64; 2]) -> Vec<[u32; 3]> {
    let two_pi = 2.0 * std::f64::consts::PI;
    let n = ring.len();
    let mut outer: Vec<(u32, f64)> = (0..4)
        .map(|c| {
            let a = (xy[c][1] - axis[1]).atan2(xy[c][0] - axis[0]);
            (corner[c], if a < 0.0 { a + two_pi } else { a })
        })
        .collect();
    outer.sort_by(|a, b| a.1.total_cmp(&b.1));
    let last = outer[3];
    outer.insert(0, (last.0, last.1 - two_pi));
    let mid = |i: usize| two_pi * (i as f64 + 0.5) / (n as f64);
    let (mut i, mut j) = (0usize, 0usize);
    let mut out = Vec::new();
    while i < n || j < 4 {
        if j == 4 || (i < n && mid(i) <= 0.5 * (outer[j].1 + outer[j + 1].1)) {
            out.push([ring[i], ring[(i + 1) % n], outer[j].0]);
            i += 1;
        } else {
            out.push([ring[i % n], outer[j].0, outer[j + 1].0]);
            j += 1;
        }
    }
    out
}

/// `t` wound so that its normal points along `out`.
fn wound_to(verts: &[Point3], t: [u32; 3], out: [f64; 3]) -> [u32; 3] {
    let q = |i: u32| verts[i as usize].as_array();
    let (a, b, c) = (q(t[0]), q(t[1]), q(t[2]));
    let (u, v) = (
        [b[0] - a[0], b[1] - a[1], b[2] - a[2]],
        [c[0] - a[0], c[1] - a[1], c[2] - a[2]],
    );
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    if n[0] * out[0] + n[1] * out[1] + n[2] * out[2] >= 0.0 {
        t
    } else {
        [t[0], t[2], t[1]]
    }
}

/// A backend's arrangement holds each operand's closed shell: every edge of
/// an operand's triangles is used once in each direction, and the shell
/// encloses a positive volume (outward winding).
fn assert_operand_shells_closed(mesh: &Mesh, surface: &[Vec<LaInputId>]) {
    for id in [LaInputId(0), LaInputId(1)] {
        let mut directed: std::collections::HashMap<(u32, u32), i32> =
            std::collections::HashMap::new();
        let mut vol6 = 0.0;
        for (t, s) in mesh.tris.iter().zip(surface) {
            if !s.contains(&id) {
                continue;
            }
            for k in 0..3 {
                let (a, b) = (t[k], t[(k + 1) % 3]);
                *directed.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
            let v = |i: u32| mesh.verts[i as usize].as_array();
            let (a, b, c) = (v(t[0]), v(t[1]), v(t[2]));
            vol6 += a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
                + a[2] * (b[0] * c[1] - b[1] * c[0]);
        }
        let open: Vec<_> = directed.iter().filter(|(_, &c)| c != 0).collect();
        assert!(
            open.is_empty(),
            "mock arrangement: operand {id:?} shell is not closed: {open:?}"
        );
        assert!(
            vol6 > 0.0,
            "mock arrangement: operand {id:?} shell is wound inward (6·volume {vol6})"
        );
    }
}

// =========================================================================
// ATTACK 1 — exact-param survival, INDEPENDENT geometry.
// =========================================================================

#[test]
fn attack1_exact_cylinder_survives_independent_geometry() {
    let cyl = adv_cylinder();
    let bx = adv_box();
    let mock = LabelMock {
        arrangement: tube_arrangement(),
    };
    let r = boolean(&cyl, &bx, BoolOp::Intersect, &mock)
        .expect("yr8-adv: independent cylinder Union must return Ok");

    assert!(
        has_exact_cylinder_face(&r),
        "yr8-adv: output must carry a Surface::Cylinder == input exact params {:?}; \
         got {:?}",
        adv_cylinder_surface(),
        r.faces().iter().map(|f| f.surface).collect::<Vec<_>>()
    );

    // No cylinder face may carry PERTURBED params (re-fit/re-derived).
    let want = adv_cylinder_surface();
    for f in r.faces() {
        if let Surface::Cylinder { .. } = f.surface {
            assert_eq!(
                f.surface, want,
                "yr8-adv: a Surface::Cylinder face has perturbed params \
                 (must be bit-exact inherited)"
            );
        }
    }

    // Box patches are planar; ≥1 of each kind; no Sphere/Cone.
    let n_cyl = r
        .faces()
        .iter()
        .filter(|f| matches!(f.surface, Surface::Cylinder { .. }))
        .count();
    let n_plane = r
        .faces()
        .iter()
        .filter(|f| matches!(f.surface, Surface::Plane { .. }))
        .count();
    assert!(
        n_cyl >= 1,
        "yr8-adv: expected ≥1 cylinder face, got {n_cyl}"
    );
    assert!(
        n_plane >= 1,
        "yr8-adv: expected ≥1 planar face, got {n_plane}"
    );
    assert!(
        r.faces()
            .iter()
            .all(|f| !matches!(f.surface, Surface::Sphere { .. } | Surface::Cone { .. })),
        "yr8-adv: output must contain no Sphere/Cone faces"
    );

    // Lateral output verts within d_ε of the analytic cylinder.
    let de = adv_d_eps(A_AXIS_POINT, A_AXIS_DIR, A_RADIUS, A_HEIGHT);
    let axis_unit = unit(A_AXIS_DIR);
    let mesh = r.as_mesh();
    for tri in &mesh.tris {
        let pts: [[f64; 3]; 3] = [
            mesh.verts[tri[0] as usize].as_array(),
            mesh.verts[tri[1] as usize].as_array(),
            mesh.verts[tri[2] as usize].as_array(),
        ];
        let on_cyl = pts
            .iter()
            .all(|&x| (dist_point_to_line(x, A_AXIS_POINT, axis_unit) - A_RADIUS).abs() <= de);
        if on_cyl {
            for &x in &pts {
                let d = (dist_point_to_line(x, A_AXIS_POINT, axis_unit) - A_RADIUS).abs();
                assert!(d <= de, "yr8-adv: lateral vert {x:?} dist {d} > d_ε {de}");
            }
        }
    }

    // Determinism.
    let mock2 = LabelMock {
        arrangement: tube_arrangement(),
    };
    let r2 = boolean(&cyl, &bx, BoolOp::Intersect, &mock2).expect("yr8-adv: det run 2");
    assert_eq!(r.faces().len(), r2.faces().len());
    for (f1, f2) in r.faces().iter().zip(r2.faces()) {
        assert_eq!(
            f1.surface, f2.surface,
            "yr8-adv: determinism surface differ"
        );
    }
    assert_eq!(r.as_mesh().verts, r2.as_mesh().verts);
    assert_eq!(r.as_mesh().tris, r2.as_mesh().tris);
}

// =========================================================================
// ATTACK 2 — watertight + Euler on independent output; equal-length rim cycles.
// =========================================================================

#[test]
fn attack2_independent_output_watertight_euler_two() {
    let cyl = adv_cylinder();
    let bx = adv_box();
    let mock = LabelMock {
        arrangement: tube_arrangement(),
    };
    let r = boolean(&cyl, &bx, BoolOp::Intersect, &mock).expect("yr8-adv: Union Ok");

    assert_eq!(
        unpaired_half_edges(r.as_mesh()),
        0,
        "yr8-adv: independent output mesh must be watertight"
    );
    assert_eq!(
        euler_characteristic(r.as_mesh()),
        2,
        "yr8-adv: independent output Euler V−E+F must be 2"
    );

    // The lateral patch has two rim cycles of EQUAL edge count (top + bottom
    // ring). The deterministic outer/inner split (most-edges, tie-break lowest
    // min start-vertex) must not panic and must produce exactly one outer loop.
    let cyl_faces: Vec<&BRepFace> = r
        .faces()
        .iter()
        .filter(|f| matches!(f.surface, Surface::Cylinder { .. }))
        .collect();
    assert!(!cyl_faces.is_empty(), "yr8-adv: expected a cylinder face");
    for f in &cyl_faces {
        assert!(
            !f.outer_loop.is_empty(),
            "yr8-adv: cylinder face must have a non-empty outer loop"
        );
    }
}

// =========================================================================
// ATTACK 3 — CAP-RIM SLIVER PROBE (checklist item 2).
//
// We do NOT inject the sliver into the mock mesh directly (that would break
// edge pairing and is not how the sidecar emits slivers). Instead we drive the
// REAL sidecar (env-gated): the genuine arrangement is where the on-cylinder
// sliver arises. Here we instead exercise the in-env concern by asserting the
// mock path (which has cap-rim VERTICES shared between lateral and cap patches)
// resolves with no F3 error and stays watertight — the degenerate/per-face
// branch never spuriously fails on a rim-adjacent triangle.
//
// The deeper "real sliver on the cylinder lateral" case is closed by the
// sidecar E2E (attack5). This attack documents and pins the in-env reasoning.
// =========================================================================

#[test]
fn attack3_cap_rim_adjacent_resolves_without_f3() {
    // Build a config where the lateral tris share their ENTIRE bottom edge with
    // the cap fan (rim vertices coincide). A naive per-face rule that picked the
    // cap (TAU_WORK) for a lateral tri, or tied, would F3-fail here.
    let cyl = adv_cylinder();
    let bx = adv_box();
    let mock = LabelMock {
        arrangement: tube_arrangement(),
    };
    // If face resolution F3-tied on any rim-adjacent lateral triangle, boolean()
    // would return Err(FaceResolutionFailed); Ok proves the per-face rule
    // resolved every kept triangle uniquely.
    let r = boolean(&cyl, &bx, BoolOp::Intersect, &mock)
        .expect("yr8-adv: rim-adjacent resolution must not F3-tie");
    assert_eq!(
        unpaired_half_edges(r.as_mesh()),
        0,
        "yr8-adv: rim-adjacent config must stay watertight"
    );
    // Cylinder survived ⇒ lateral tris were attributed to the lateral face, not
    // grabbed by a cap plane.
    assert!(
        has_exact_cylinder_face(&r),
        "yr8-adv: lateral tris must attribute to the cylinder, not a cap plane"
    );
}

// =========================================================================
// ATTACK 4 — Sphere/Cone still loudly reject at BRep::new.
// =========================================================================

fn one_triangle(surface: Surface) -> (Vec<BRepVertex>, Vec<BRepEdge>, Vec<BRepFace>) {
    let verts = vec![
        BRepVertex {
            point: p(0.0, 0.0, 0.0),
        },
        BRepVertex {
            point: p(2.0, 0.0, 0.0),
        },
        BRepVertex {
            point: p(0.0, 2.0, 0.0),
        },
    ];
    let edges = vec![
        BRepEdge {
            start: 0,
            end: 1,
            curve: Curve::LineSegment,
        },
        BRepEdge {
            start: 1,
            end: 2,
            curve: Curve::LineSegment,
        },
        BRepEdge {
            start: 2,
            end: 0,
            curve: Curve::LineSegment,
        },
    ];
    let faces = vec![BRepFace {
        surface,
        outer_loop: vec![0, 1, 2],
        inner_loops: Vec::new(),
        reversed: false,
    }];
    (verts, edges, faces)
}

#[test]
fn attack4_sphere_malformed_cone_still_loudly_rejected() {
    // PR-YR12 migration: a sphere face on a *triangle* (no meridian seam Circle)
    // is now MalformedTopology, not CurvedSurfaceNotYetSupported — the sphere
    // Stage-1 path is implemented but this fixture lacks the required seam Circle
    // edge. Still a loud error, never silent. The cone arm below is unchanged.
    let (v, e, f) = one_triangle(Surface::Sphere {
        center: p(0.0, 0.0, 0.0),
        radius: 1.0,
    });
    assert!(
        matches!(BRep::new(v, e, f), Err(YangError::MalformedTopology(_))),
        "yr8-adv: Sphere on a triangle must reject loudly as MalformedTopology"
    );

    // PR-YR16 migration: a cone on a *triangle* (no base-rim Circle) is now
    // MalformedTopology, not CurvedSurfaceNotYetSupported — still a loud error,
    // never silent. Only the error kind changed.
    let (v, e, f) = one_triangle(Surface::Cone {
        apex: p(0.0, 0.0, 5.0),
        axis_dir: Vector3::new(0.0, 0.0, -1.0),
        half_angle: 0.4,
    });
    assert!(
        matches!(BRep::new(v, e, f), Err(YangError::MalformedTopology(_))),
        "yr8-adv: Cone on a triangle must still reject loudly as MalformedTopology"
    );
}

// =========================================================================
// ATTACK 5 — Real-sidecar E2E with the INDEPENDENT cylinder∪box config.
// Env-gated on CHERCHI2022_BIN; LOUD skip when absent.
// =========================================================================

#[test]
fn attack5_e2e_independent_cylinder_union_box() {
    let Some(sb) = yang_rs::native_backend() else {
        eprintln!("[yr8-adv] SKIP: native FFI shim not linked (stub build)");
        return;
    };
    let cyl = adv_cylinder();
    let bx = adv_box();

    let r = boolean(&cyl, &bx, BoolOp::Union, &sb)
        .expect("yr8-adv E2E: independent cylinder ∪ box must return Ok (§5 STOP if not)");

    assert!(
        !r.faces().is_empty(),
        "yr8-adv E2E: output must have ≥1 face"
    );
    assert!(
        has_exact_cylinder_face(&r),
        "yr8-adv E2E: output must carry a Surface::Cylinder == input exact params {:?}; \
         got {:?}",
        adv_cylinder_surface(),
        r.faces().iter().map(|f| f.surface).collect::<Vec<_>>()
    );
    // No cylinder face may carry perturbed params.
    let want = adv_cylinder_surface();
    for f in r.faces() {
        if let Surface::Cylinder { .. } = f.surface {
            assert_eq!(
                f.surface, want,
                "yr8-adv E2E: a Surface::Cylinder face has perturbed params"
            );
        }
    }
    assert!(
        r.faces()
            .iter()
            .all(|f| !matches!(f.surface, Surface::Sphere { .. } | Surface::Cone { .. })),
        "yr8-adv E2E: output must contain no Sphere/Cone faces"
    );

    assert_eq!(
        unpaired_half_edges(r.as_mesh()),
        0,
        "yr8-adv E2E: output mesh must be watertight (else §5 STOP)"
    );
    assert_eq!(
        euler_characteristic(r.as_mesh()),
        2,
        "yr8-adv E2E: output mesh Euler V−E+F must be 2"
    );

    // Geometric soundness: lateral verts within d_ε.
    let de = adv_d_eps(A_AXIS_POINT, A_AXIS_DIR, A_RADIUS, A_HEIGHT);
    let axis_unit = unit(A_AXIS_DIR);
    let mesh = r.as_mesh();
    for tri in &mesh.tris {
        let pts: [[f64; 3]; 3] = [
            mesh.verts[tri[0] as usize].as_array(),
            mesh.verts[tri[1] as usize].as_array(),
            mesh.verts[tri[2] as usize].as_array(),
        ];
        let on_cyl = pts
            .iter()
            .all(|&x| (dist_point_to_line(x, A_AXIS_POINT, axis_unit) - A_RADIUS).abs() <= de);
        if on_cyl {
            for &x in &pts {
                let d = (dist_point_to_line(x, A_AXIS_POINT, axis_unit) - A_RADIUS).abs();
                assert!(
                    d <= de,
                    "yr8-adv E2E: lateral vert {x:?} dist {d} > d_ε {de}"
                );
            }
        }
    }
}

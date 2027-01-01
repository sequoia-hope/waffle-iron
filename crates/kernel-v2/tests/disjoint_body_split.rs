//! Body decomposition: `split_solid_into_bodies` splits a disjoint union into
//! one body per OUTWARD shell (a lump), each void filed with the lump that
//! encloses it; overlapping unions stay one.
use cad_primitives::{BoolOp, Point2, Point3, Vector3};
use kernel_v2::*;

fn make_box(arena: &mut BrepArena, lo: [f64; 3], hi: [f64; 3]) -> SolidId {
    let profile = Profile::new(
        Point3::new(0.0, 0.0, lo[2]),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        vec![
            Point2::new(lo[0], lo[1]),
            Point2::new(hi[0], lo[1]),
            Point2::new(hi[0], hi[1]),
            Point2::new(lo[0], hi[1]),
        ],
        vec![],
    )
    .unwrap();
    extrude(arena, &profile, Vector3::new(0.0, 0.0, 1.0), hi[2] - lo[2])
        .unwrap()
        .solid
}

#[test]
fn split_disjoint_union_into_two_bodies() {
    let mut arena = BrepArena::new();
    let a = make_box(&mut arena, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
    let b = make_box(&mut arena, [5.0, 5.0, 0.0], [6.0, 6.0, 1.0]);
    let s = boolean_op(&mut arena, a, b, BoolOp::Union).unwrap();
    let bodies = split_solid_into_bodies(&mut arena, s).unwrap();
    eprintln!("PROBE bodies={}", bodies.len());
    assert_eq!(bodies.len(), 2, "disjoint union should split into 2 bodies");
    // Each body is a single-shell solid with volume 1.0.
    for bid in &bodies {
        assert_eq!(arena.solid(*bid).unwrap().shells.len(), 1);
        let v = geom::signed_volume(&arena, *bid).unwrap();
        assert!((v - 1.0).abs() < 1e-9, "each body volume ~1.0, got {v}");
    }
}

#[test]
fn overlapping_union_stays_one_body() {
    let mut arena = BrepArena::new();
    let a = make_box(&mut arena, [0.0, 0.0, 0.0], [2.0, 2.0, 2.0]);
    let b = make_box(&mut arena, [1.0, 1.0, 1.0], [3.0, 3.0, 3.0]); // overlaps
    let s = boolean_op(&mut arena, a, b, BoolOp::Union).unwrap();
    let bodies = split_solid_into_bodies(&mut arena, s).unwrap();
    assert_eq!(bodies.len(), 1, "overlapping union is a single body");
}

/// A cylinder of radius 1 about z, z ∈ [0, 2]: its conservative box is
/// [−1, 1]² × [0, 2]; a block tucked into that box's corner, outside the
/// disc (its nearest corner (0.8, 0.8) is 1.13 from the axis), is a
/// disjoint lump whose box OVERLAPS the cylinder's.
fn cylinder_z(arena: &mut BrepArena) -> SolidId {
    let p = Profile::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Point2::new(0.0, 0.0),
        1.0,
    )
    .unwrap();
    extrude(arena, &p, Vector3::new(0.0, 0.0, 1.0), 2.0)
        .unwrap()
        .solid
}

/// Move every shell of `donor` into `host` (one multi-shell solid), the way
/// a disjoint union's output holds its lumps.
fn adopt_shells(arena: &mut BrepArena, host: SolidId, donor: SolidId) {
    let shells = arena.solid(donor).unwrap().shells.clone();
    for sh in &shells {
        arena.shell_mut(*sh).unwrap().solid = host;
    }
    arena.solid_mut(host).unwrap().shells.extend(shells);
    arena.solid_mut(donor).unwrap().shells.clear();
}

/// Two lumps whose conservative boxes overlap are still two bodies: a body
/// is an OUTWARD shell, and box overlap says nothing about containment. The
/// render-view parity golden pinned this on R0052 (a gear revolve beside an
/// oblique gear extrude, boxes overlapping, never meeting) when the
/// splitter briefly clustered by conservative-box overlap (2026-10-12,
/// Amendment 2 of `kv2_multishell_boolean_operands`): one body where there
/// are two. RED under box-overlap clustering.
#[test]
fn disjoint_lumps_with_overlapping_boxes_are_two_bodies() {
    let mut arena = BrepArena::new();
    let cyl = cylinder_z(&mut arena);
    let block = make_box(&mut arena, [0.8, 0.8, 0.5], [0.95, 0.95, 1.5]);
    adopt_shells(&mut arena, cyl, block);
    assert_eq!(arena.solid(cyl).unwrap().shells.len(), 2);
    let bodies = split_solid_into_bodies(&mut arena, cyl).unwrap();
    assert_eq!(bodies.len(), 2, "two outward shells are two bodies");
    for bid in &bodies {
        assert_eq!(arena.solid(*bid).unwrap().shells.len(), 1);
    }
}

/// A void files with the lump that ENCLOSES it, not with a neighbour whose
/// box it merely overlaps: the cylinder's cavity [−0.3, 0.9] × [−0.3, 0.3] ×
/// [0.6, 1.4] (far corner (0.9, 0.3) is 0.95 from the axis, inside r = 1)
/// reaches toward the box corner the block sits in, so its box overlaps the
/// block's box in x and z; it stays with the cylinder, whose box contains
/// it, and the block is a body of its own.
#[test]
fn a_void_files_with_its_enclosing_lump_not_an_overlapping_neighbour() {
    let mut arena = BrepArena::new();
    let cyl = cylinder_z(&mut arena);
    let tool = make_box(&mut arena, [-0.3, -0.3, 0.6], [0.9, 0.3, 1.4]);
    let voided = boolean_op(&mut arena, cyl, tool, BoolOp::Subtract).unwrap();
    assert_eq!(
        arena.solid(voided).unwrap().shells.len(),
        2,
        "fixture: boss + cavity"
    );
    let block = make_box(&mut arena, [0.8, 0.8, 0.5], [0.95, 0.95, 1.5]);
    adopt_shells(&mut arena, voided, block);
    let bodies = split_solid_into_bodies(&mut arena, voided).unwrap();
    assert_eq!(bodies.len(), 2, "cylinder-with-cavity and the block");
    let shell_counts: Vec<usize> = bodies
        .iter()
        .map(|b| arena.solid(*b).unwrap().shells.len())
        .collect();
    assert_eq!(
        shell_counts,
        vec![2, 1],
        "the cavity went with the cylinder"
    );
    let v = geom::signed_volume(&arena, bodies[0]).unwrap();
    let expect = std::f64::consts::PI * 2.0 - 1.2 * 0.6 * 0.8;
    assert!(
        (v - expect).abs() < 1e-9,
        "voided cylinder volume {v} vs {expect}"
    );
}

/// A cavity stays with the body it is IN when another lump's box holds it
/// too and is the smaller box. The bar [0, 10] × [0, 1]² has a cavity at
/// x ∈ [4.4, 4.6]; a square frame stands round the bar at x ∈ [4, 5]
/// without touching it (its opening is [−0.5, 1.5]², the bar is [0, 1]²).
/// The frame's box [4, 5] × [−1, 2]² has volume 9 against the bar's 10 and
/// holds the cavity's box, so "the smallest box that contains the void's"
/// filed the bar's cavity under the frame. RED before containment was read
/// from the shells themselves.
#[test]
fn a_cavity_stays_with_its_bar_when_a_frame_stands_round_it() {
    let mut arena = BrepArena::new();
    let bar = make_box(&mut arena, [0.0, 0.0, 0.0], [10.0, 1.0, 1.0]);
    let cavity = make_box(&mut arena, [4.4, 0.4, 0.4], [4.6, 0.6, 0.6]);
    let voided = boolean_op(&mut arena, bar, cavity, BoolOp::Subtract).unwrap();
    assert_eq!(
        arena.solid(voided).unwrap().shells.len(),
        2,
        "fixture: bar + cavity"
    );
    let plate = make_box(&mut arena, [4.0, -1.0, -1.0], [5.0, 2.0, 2.0]);
    let opening = make_box(&mut arena, [3.5, -0.5, -0.5], [5.5, 1.5, 1.5]);
    let frame = boolean_op(&mut arena, plate, opening, BoolOp::Subtract).unwrap();
    assert_eq!(
        arena.solid(frame).unwrap().shells.len(),
        1,
        "fixture: the frame is one shell with a through opening"
    );
    // The frame first, so no rule of order hides the choice.
    adopt_shells(&mut arena, frame, voided);
    let bodies = split_solid_into_bodies(&mut arena, frame).unwrap();
    assert_eq!(bodies.len(), 2, "the frame and the bar");
    let volumes: Vec<f64> = bodies
        .iter()
        .map(|b| geom::signed_volume(&arena, *b).unwrap())
        .collect();
    let frame_volume = 9.0 - 4.0;
    let bar_volume = 10.0 - 0.2 * 0.2 * 0.2;
    assert!(
        (volumes[0] - frame_volume).abs() < 1e-9 && (volumes[1] - bar_volume).abs() < 1e-9,
        "frame {frame_volume} and bar-with-cavity {bar_volume}, got {volumes:?}"
    );
    let shell_counts: Vec<usize> = bodies
        .iter()
        .map(|b| arena.solid(*b).unwrap().shells.len())
        .collect();
    assert_eq!(shell_counts, vec![1, 2], "the cavity went with the bar");
}

/// A cylinder of `radius` about the x axis through `(0, cy, cz)`,
/// x ∈ [x0, x0 + length].
fn cylinder_x(
    arena: &mut BrepArena,
    x0: f64,
    cy: f64,
    cz: f64,
    radius: f64,
    length: f64,
) -> SolidId {
    let p = Profile::circle(
        Point3::new(x0, cy, cz),
        Vector3::new(0.0, 1.0, 0.0),
        Vector3::new(0.0, 0.0, 1.0),
        Point2::new(0.0, 0.0),
        radius,
    )
    .unwrap();
    extrude(arena, &p, Vector3::new(1.0, 0.0, 0.0), length)
        .unwrap()
        .solid
}

/// A cylinder of radius 1 about the z axis through `(cx, 0)`, z ∈ [0, 2],
/// crossed by a cylinder of radius 0.5 about the x axis at z = 1: a lump
/// whose edges include the two cylinders' intersection curve, for which no
/// cheap box exists (`conservative_shell_aabb` is `None`).
fn crossed_cylinders(arena: &mut BrepArena, cx: f64) -> SolidId {
    let p = Profile::circle(
        Point3::new(cx, 0.0, 0.0),
        Vector3::new(1.0, 0.0, 0.0),
        Vector3::new(0.0, 1.0, 0.0),
        Point2::new(0.0, 0.0),
        1.0,
    )
    .unwrap();
    let upright = extrude(arena, &p, Vector3::new(0.0, 0.0, 1.0), 2.0)
        .unwrap()
        .solid;
    let across = cylinder_x(arena, cx - 2.0, 0.0, 1.0, 0.5, 4.0);
    boolean_op(arena, upright, across, BoolOp::Union).unwrap()
}

/// Of two lumps with no cheap box, the cavity goes to the one it is in —
/// not to the first. Seed 6 `X00000006-00121` (found by the OCCT oracle,
/// 2026-12-30): the union of a cavity body with a disjoint body whose
/// edges include hyperbolas filed the cavity under the disjoint body, and
/// the STEP file said so (`BREP_WITH_VOIDS` on the wrong solid). A shell
/// with no box was "contained by and containing everything", and the
/// first such lump won. RED before containment was read from the shells.
#[test]
fn a_cavity_goes_to_the_lump_it_is_in_when_no_lump_has_a_box() {
    let mut arena = BrepArena::new();
    let near = crossed_cylinders(&mut arena, 0.0);
    let far = crossed_cylinders(&mut arena, 10.0);
    for s in [near, far] {
        let sh = arena.solid(s).unwrap().shells[0];
        assert!(
            introspect::conservative_shell_aabb(&arena, sh)
                .unwrap()
                .is_none(),
            "fixture: a lump with a surface-pair edge has no cheap box"
        );
    }
    let cavity = make_box(&mut arena, [9.8, -0.2, 0.8], [10.2, 0.2, 1.2]);
    let voided = boolean_op(&mut arena, far, cavity, BoolOp::Subtract).unwrap();
    assert_eq!(
        arena.solid(voided).unwrap().shells.len(),
        2,
        "fixture: the far lump + its cavity"
    );
    adopt_shells(&mut arena, near, voided);
    let bodies = split_solid_into_bodies(&mut arena, near).unwrap();
    assert_eq!(bodies.len(), 2, "two lumps are two bodies");
    let shell_counts: Vec<usize> = bodies
        .iter()
        .map(|b| arena.solid(*b).unwrap().shells.len())
        .collect();
    assert_eq!(
        shell_counts,
        vec![1, 2],
        "the cavity went with the far lump, which it is in"
    );
}

/// A lump inside a cavity of another lump, with a cavity of its own: the
/// inner cavity is enclosed by BOTH lumps and belongs to the inner one,
/// the one that encloses the least volume.
#[test]
fn a_cavity_of_a_lump_inside_a_cavity_goes_to_the_inner_lump() {
    let mut arena = BrepArena::new();
    let outer = make_box(&mut arena, [0.0, 0.0, 0.0], [10.0, 10.0, 10.0]);
    let room = make_box(&mut arena, [2.0, 2.0, 2.0], [8.0, 8.0, 8.0]);
    let hollow = boolean_op(&mut arena, outer, room, BoolOp::Subtract).unwrap();
    let inner = make_box(&mut arena, [4.0, 4.0, 4.0], [6.0, 6.0, 6.0]);
    let pocket = make_box(&mut arena, [4.5, 4.5, 4.5], [5.5, 5.5, 5.5]);
    let inner_hollow = boolean_op(&mut arena, inner, pocket, BoolOp::Subtract).unwrap();
    // A second lump beside the first, so the boxes rule nothing in alone.
    adopt_shells(&mut arena, hollow, inner_hollow);
    assert_eq!(arena.solid(hollow).unwrap().shells.len(), 4);
    let bodies = split_solid_into_bodies(&mut arena, hollow).unwrap();
    assert_eq!(bodies.len(), 2, "the hollow box and the box inside it");
    let volumes: Vec<f64> = bodies
        .iter()
        .map(|b| geom::signed_volume(&arena, *b).unwrap())
        .collect();
    assert!(
        (volumes[0] - (1000.0 - 216.0)).abs() < 1e-9 && (volumes[1] - (8.0 - 1.0)).abs() < 1e-9,
        "hollow box 784 and inner box 7, got {volumes:?}"
    );
}

/// A strictly disjoint union leaves its operands whole: each still owns its
/// shells, the output's faces are fresh, and the journal holds no face that
/// is its own ancestor (design review 2027-01-01, D1 — the shortcut handed
/// the operands' shells to the new solid and journaled `(pid, pid, Same)`,
/// on which `face_lineage` spins for the length of the journal).
#[test]
fn a_disjoint_union_copies_its_operands_and_journals_no_self_edge() {
    let mut arena = BrepArena::new();
    let a = make_box(&mut arena, [0.0, 0.0, 0.0], [1.0, 1.0, 1.0]);
    let b = make_box(&mut arena, [5.0, 5.0, 0.0], [6.0, 6.0, 1.0]);
    let operand_faces = |arena: &BrepArena, s: SolidId| -> Vec<FaceId> {
        arena
            .solid(s)
            .unwrap()
            .shells
            .iter()
            .flat_map(|&sh| arena.shell(sh).unwrap().faces.clone())
            .collect()
    };
    let before: Vec<(Vec<ShellId>, Vec<FaceId>)> = [a, b]
        .iter()
        .map(|&s| {
            (
                arena.solid(s).unwrap().shells.clone(),
                operand_faces(&arena, s),
            )
        })
        .collect();
    let operand_pids: Vec<Pid> = before
        .iter()
        .flat_map(|(_, faces)| faces.iter().map(|&f| arena.face_pid(f).unwrap()))
        .collect();

    let u = boolean_op(&mut arena, a, b, BoolOp::Union).unwrap();

    // The operands are what they were, and own their shells.
    for (&s, (shells, faces)) in [a, b].iter().zip(&before) {
        assert_eq!(&arena.solid(s).unwrap().shells, shells);
        assert_eq!(&operand_faces(&arena, s), faces);
        for &sh in shells {
            assert_eq!(
                arena.shell(sh).unwrap().solid,
                s,
                "operand shell re-parented"
            );
        }
        validate_solid(&arena, s).expect("operand still valid");
        let v = geom::signed_volume(&arena, s).unwrap();
        assert!((v - 1.0).abs() < 1e-9, "operand volume {v}");
    }

    // The union is its own two shells, on fresh faces.
    let out_shells = arena.solid(u).unwrap().shells.clone();
    assert_eq!(out_shells.len(), 2);
    let out_faces = operand_faces(&arena, u);
    assert_eq!(out_faces.len(), 12);
    for &sh in &out_shells {
        assert_eq!(arena.shell(sh).unwrap().solid, u);
        assert!(before.iter().all(|(shells, _)| !shells.contains(&sh)));
    }
    for f in &out_faces {
        assert!(before.iter().all(|(_, faces)| !faces.contains(f)));
    }
    validate_solid(&arena, u).expect("union valid");

    // No face is its own ancestor, and every output face walks back to the
    // operand face it is a copy of in at most one step.
    for ev in &arena.journal {
        for &(from, to, _) in &ev.modified {
            assert_ne!(from, to, "self-edge in the journal");
        }
    }
    for &f in &out_faces {
        let pid = arena.face_pid(f).expect("output face has a pid");
        let lineage = face_lineage(&arena.journal, pid);
        assert!(operand_pids.contains(&lineage.root), "{lineage:?}");
        assert!(lineage.through.len() <= 1, "{lineage:?}");
    }
}

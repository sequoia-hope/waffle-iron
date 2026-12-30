//! Arc-segment profiles with NO `vertex_ids` chord polygon (kernel 1.0 gate
//! 3.3), through the `Kernel` trait.
//!
//! ## The form
//!
//! A `ClosedProfile` whose `vertex_ids` is empty names its loop by
//! `entity_ids` read as solved point ids — the fallback every polygon
//! profile has. Its `arc_segments` index that loop. A segment's run
//! `[start ..= end]` lies on the segment's circle, and consecutive run
//! vertices are joined by the MINOR arc between them — the only arc two
//! points, a centre and a radius determine. So:
//!
//! - an arc under a half turn needs only its two endpoints;
//! - an arc of a half turn or more needs a loop vertex inside it (two
//!   antipodal vertices fit either semicircle: a typed error, not a guess).
//!
//! Staging builds the exact line/arc loop (`Profile::arc_polygon`, the exact
//! simplicity / containment gate) and extrudes it with one cylinder patch per
//! arc. Nothing is sampled: where the loop is not an exact line/arc loop the
//! call is an error that says why, never a chord polygon.
//!
//! ## Oracles
//!
//! Exact volume (`solid_volume`) against the closed form at 1e-9 relative;
//! the cylinder-patch census; tessellation; STEP export; the same profile
//! authored WITH a sampled chord polygon builds the same solid; every
//! refusal typed and worded.

use std::collections::HashMap;
use std::f64::consts::PI;

use kernel_v2::KernelV2Adapter;
use waffle_types::kernel::{
    ClosedProfile, Kernel, KernelError, KernelId, KernelIntrospect, KernelSolidHandle, RenderMesh,
    TopoKind,
};
use waffle_types::{ArcSegment, CircleProfile};

// =========================================================================
// Fixtures
// =========================================================================

type Positions = HashMap<u32, (f64, f64)>;

fn arc(start: usize, end: usize, center: (f64, f64), radius: f64) -> ArcSegment {
    ArcSegment {
        start_vertex_index: start,
        end_vertex_index: end,
        center_u: center.0,
        center_v: center.1,
        radius,
    }
}

/// A profile with no `vertex_ids`: its loop is `ids`, as `entity_ids`.
fn bare(ids: &[u32], is_outer: bool, arcs: Vec<ArcSegment>) -> ClosedProfile {
    ClosedProfile {
        entity_ids: ids.to_vec(),
        is_outer,
        vertex_ids: vec![],
        circle: None,
        spline_segments: vec![],
        arc_segments: arcs,
    }
}

fn put(positions: &mut Positions, base: u32, pts: &[(f64, f64)]) -> Vec<u32> {
    let ids: Vec<u32> = (base..base + pts.len() as u32).collect();
    for (id, p) in ids.iter().zip(pts) {
        positions.insert(*id, *p);
    }
    ids
}

fn stage(
    k: &mut KernelV2Adapter,
    profiles: &[ClosedProfile],
    positions: &Positions,
) -> Result<Vec<KernelId>, KernelError> {
    k.make_faces_from_profiles(
        profiles,
        [0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        [1.0, 0.0, 0.0],
        positions,
    )
}

const H: f64 = 2.0;

fn extrude(k: &mut KernelV2Adapter, face: KernelId) -> KernelSolidHandle {
    k.extrude_face(face, [0.0, 0.0, 1.0], H)
        .unwrap_or_else(|e| panic!("extrude: {e:?}"))
}

fn stage_and_extrude(
    k: &mut KernelV2Adapter,
    profiles: &[ClosedProfile],
    positions: &Positions,
) -> KernelSolidHandle {
    let faces = stage(k, profiles, positions).unwrap_or_else(|e| panic!("stage: {e:?}"));
    extrude(k, faces[0])
}

fn face_types(k: &KernelV2Adapter, h: &KernelSolidHandle) -> (usize, usize) {
    let sigs = k.compute_all_signatures(h, TopoKind::Face);
    let count = |t: &str| {
        sigs.iter()
            .filter(|(_, s)| s.surface_type.as_deref() == Some(t))
            .count()
    };
    (count("planar"), count("cylindrical"))
}

fn assert_rel_eq(actual: f64, expected: f64, rel: f64, what: &str) {
    let err = (actual - expected).abs();
    assert!(
        err <= rel * expected.abs(),
        "{what}: |{actual} - {expected}| = {err} > {rel} * {}",
        expected.abs()
    );
}

/// Watertightness of the trait's render mesh by position-keyed directed-edge
/// pairing: every directed edge is met by exactly one opposite. Faces emit
/// their own copies of a shared vertex, in `f32`; a shared arc is sampled by
/// its cap and by its cylinder patch, so keys are quantized at 1e-5 (the
/// fixtures are metres-sized, far above it).
fn assert_watertight(mesh: &RenderMesh, what: &str) {
    let q = |x: f32| (f64::from(x) / 1e-5).round() as i64;
    let key = |i: u32| {
        let k = (i as usize) * 3;
        (
            q(mesh.vertices[k]),
            q(mesh.vertices[k + 1]),
            q(mesh.vertices[k + 2]),
        )
    };
    let mut count: HashMap<_, i64> = HashMap::new();
    for t in mesh.indices.chunks_exact(3) {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(a), key(b));
            assert_ne!(ka, kb, "{what}: a triangle edge of no length");
            *count.entry((ka, kb)).or_insert(0) += 1;
            *count.entry((kb, ka)).or_insert(0) -= 1;
        }
    }
    let unpaired = count.values().filter(|&&c| c != 0).count();
    assert_eq!(unpaired, 0, "{what}: {unpaired} unpaired directed edges");
    assert!(!mesh.indices.is_empty(), "{what}: empty mesh");
}

/// Exact volume, a watertight mesh, and a STEP file — the three things a
/// staged solid must be able to give.
fn assert_solid(k: &mut KernelV2Adapter, h: &KernelSolidHandle, volume: f64, what: &str) {
    let v = k
        .solid_volume(h)
        .unwrap_or_else(|e| panic!("{what}: volume: {e:?}"));
    assert_rel_eq(v, volume, 1e-9, what);
    let mesh = k
        .tessellate(h, 1e-3)
        .unwrap_or_else(|e| panic!("{what}: tessellate: {e:?}"));
    assert_watertight(&mesh, what);
    let step = k
        .export_step(h, "arcs.step")
        .unwrap_or_else(|e| panic!("{what}: STEP: {e:?}"));
    assert!(step.contains("CYLINDRICAL_SURFACE"), "{what}: exact arcs");
}

/// A `W × D` rectangle with its four corners rounded at radius `R`, walked
/// counter-clockwise from the bottom edge: 8 vertices, 4 quarter arcs.
const W: f64 = 4.0;
const D: f64 = 3.0;
const R: f64 = 1.0;

fn rounded_rect_points() -> Vec<(f64, f64)> {
    vec![
        (R, 0.0),
        (W - R, 0.0),
        (W, R),
        (W, D - R),
        (W - R, D),
        (R, D),
        (0.0, D - R),
        (0.0, R),
    ]
}

/// The corner arcs, as loop-index runs over [`rounded_rect_points`] rotated
/// by `shift` and optionally `reversed` (so the same shape can be authored
/// from any start vertex, either way round).
fn rounded_rect(positions: &mut Positions, base: u32, reversed: bool) -> ClosedProfile {
    let mut pts = rounded_rect_points();
    // Corner arcs join vertices (1,2), (3,4), (5,6), (7,0) around these
    // centres.
    let mut arcs = vec![
        (1usize, 2usize, (W - R, R)),
        (3, 4, (W - R, D - R)),
        (5, 6, (R, D - R)),
        (7, 0, (R, R)),
    ];
    if reversed {
        pts.reverse();
        let n = pts.len();
        // Vertex i moves to n−1−i, and a run s→e becomes e'→s'.
        arcs = arcs
            .into_iter()
            .map(|(s, e, c)| (n - 1 - e, n - 1 - s, c))
            .collect();
    }
    let ids = put(positions, base, &pts);
    bare(
        &ids,
        true,
        arcs.into_iter().map(|(s, e, c)| arc(s, e, c, R)).collect(),
    )
}

fn rounded_rect_area() -> f64 {
    W * D - (4.0 - PI) * R * R
}

// =========================================================================
// The exact loop, staged with no chord polygon
// =========================================================================

#[test]
fn rounded_rectangle_extrudes_with_exact_corner_cylinders() {
    let mut k = KernelV2Adapter::new();
    let mut positions = Positions::new();
    let profile = rounded_rect(&mut positions, 0, false);
    let h = stage_and_extrude(&mut k, &[profile], &positions);

    // 2 caps + 4 straight walls + 4 quarter-cylinder corners: the arcs are
    // one exact patch each, not facets.
    assert_eq!(face_types(&k, &h), (6, 4));
    assert_solid(&mut k, &h, rounded_rect_area() * H, "rounded rectangle");
}

#[test]
fn a_clockwise_loop_builds_the_same_solid() {
    let mut k = KernelV2Adapter::new();
    let mut positions = Positions::new();
    let profile = rounded_rect(&mut positions, 0, true);
    let h = stage_and_extrude(&mut k, &[profile], &positions);
    assert_eq!(face_types(&k, &h), (6, 4));
    assert_solid(
        &mut k,
        &h,
        rounded_rect_area() * H,
        "clockwise rounded rect",
    );
}

#[test]
fn the_sampled_form_of_the_same_profile_builds_the_same_solid() {
    // The app's form: every arc sampled into the `vertex_ids` polygon, the
    // arc segment's run covering its samples.
    const SAMPLES: usize = 16;
    let corners = [
        ((W - R, R), -90.0_f64),
        ((W - R, D - R), 0.0),
        ((R, D - R), 90.0),
        ((R, R), 180.0),
    ];
    let mut pts: Vec<(f64, f64)> = Vec::new();
    let mut arcs = Vec::new();
    for (c, start_deg) in corners {
        let start = pts.len();
        for s in 0..=SAMPLES {
            let a = (start_deg + 90.0 * s as f64 / SAMPLES as f64).to_radians();
            pts.push((c.0 + R * a.cos(), c.1 + R * a.sin()));
        }
        arcs.push(arc(start, pts.len() - 1, c, R));
    }
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &pts);
    let sampled = ClosedProfile {
        entity_ids: vec![],
        is_outer: true,
        vertex_ids: ids,
        circle: None,
        spline_segments: vec![],
        arc_segments: arcs,
    };
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[sampled], &positions);
    assert_eq!(face_types(&k, &h), (6, 4), "one patch per quarter arc");
    assert_solid(&mut k, &h, rounded_rect_area() * H, "sampled rounded rect");
}

#[test]
fn a_loop_of_two_vertices_closes_on_a_chord_and_its_arc() {
    // Circular segment: the chord from 30° to 150° on the unit circle and
    // the 120° arc over it. Area = ½(θ − sin θ) at θ = 2π/3.
    let (a0, a1) = (30.0_f64.to_radians(), 150.0_f64.to_radians());
    let mut positions = Positions::new();
    let ids = put(
        &mut positions,
        0,
        &[(a0.cos(), a0.sin()), (a1.cos(), a1.sin())],
    );
    let profile = bare(&ids, true, vec![arc(0, 1, (0.0, 0.0), 1.0)]);
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[profile], &positions);
    assert_eq!(face_types(&k, &h), (3, 1), "2 caps + chord wall + 1 arc");
    let theta = 2.0 * PI / 3.0;
    assert_solid(&mut k, &h, 0.5 * (theta - theta.sin()) * H, "segment");
}

#[test]
fn a_loop_of_two_arcs_is_a_lens() {
    // Two unit circles centred (±0.5, 0) meet at (0, ±√3/2). The lens is
    // the right-hand arc of the LEFT circle and the left-hand arc of the
    // RIGHT one, each a 120° arc: area = 2·½(θ − sin θ), θ = 2π/3.
    let y = 3.0_f64.sqrt() / 2.0;
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &[(0.0, -y), (0.0, y)]);
    let profile = bare(
        &ids,
        true,
        vec![
            arc(0, 1, (-0.5, 0.0), 1.0), // up the right side: centre on the left
            arc(1, 0, (0.5, 0.0), 1.0),  // back down the left side
        ],
    );
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[profile], &positions);
    assert_eq!(face_types(&k, &h), (2, 2));
    let theta = 2.0 * PI / 3.0;
    assert_solid(&mut k, &h, (theta - theta.sin()) * H, "lens");
}

#[test]
fn a_half_turn_arc_with_a_vertex_inside_it_is_exact() {
    // The D shape: a diameter and its semicircle, the semicircle's run
    // carrying its midpoint. Two quarter-cylinder patches.
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]);
    let profile = bare(&ids, true, vec![arc(0, 2, (0.0, 0.0), 1.0)]);
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[profile], &positions);
    assert_eq!(face_types(&k, &h), (3, 2));
    assert_solid(&mut k, &h, 0.5 * PI * H, "D shape");
}

// =========================================================================
// Holes
// =========================================================================

/// A circle of radius `r` about `c` as a bare arc loop: 4 vertices, 4
/// quarter arcs.
fn arc_circle(
    positions: &mut Positions,
    base: u32,
    c: (f64, f64),
    r: f64,
    is_outer: bool,
) -> ClosedProfile {
    let ids = put(
        positions,
        base,
        &[
            (c.0 + r, c.1),
            (c.0, c.1 + r),
            (c.0 - r, c.1),
            (c.0, c.1 - r),
        ],
    );
    bare(
        &ids,
        is_outer,
        (0..4).map(|i| arc(i, (i + 1) % 4, c, r)).collect(),
    )
}

#[test]
fn an_arc_outer_carries_an_arc_hole_and_a_polygon_hole() {
    let mut positions = Positions::new();
    let outer = rounded_rect(&mut positions, 0, false);
    let bore = arc_circle(&mut positions, 100, (1.25, 1.5), 0.5, false);
    let slot_ids = put(
        &mut positions,
        200,
        &[(2.5, 1.0), (3.5, 1.0), (3.5, 2.0), (2.5, 2.0)],
    );
    let slot = ClosedProfile {
        entity_ids: vec![],
        is_outer: false,
        vertex_ids: slot_ids,
        circle: None,
        spline_segments: vec![],
        arc_segments: vec![],
    };
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[outer, bore, slot], &positions);
    // Caps 2; outer 4 walls + 4 corners; bore 4 quarter cylinders; slot 4
    // walls.
    assert_eq!(face_types(&k, &h), (2 + 4 + 4, 4 + 4));
    let area = rounded_rect_area() - PI * 0.25 - 1.0;
    assert_solid(&mut k, &h, area * H, "arc outer, arc + polygon holes");
}

#[test]
fn a_polygon_outer_carries_an_exact_arc_hole() {
    let mut positions = Positions::new();
    let ids = put(
        &mut positions,
        0,
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (0.0, 3.0)],
    );
    let outer = ClosedProfile {
        entity_ids: vec![],
        is_outer: true,
        vertex_ids: ids,
        circle: None,
        spline_segments: vec![],
        arc_segments: vec![],
    };
    let bore = arc_circle(&mut positions, 100, (2.0, 1.5), 1.0, false);
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[outer, bore], &positions);
    // The bore's wall is four exact quarter cylinders, not a faceted ring.
    assert_eq!(face_types(&k, &h), (2 + 4, 4));
    assert_solid(&mut k, &h, (12.0 - PI) * H, "polygon outer, arc hole");
}

#[test]
fn a_circle_outer_carries_an_exact_arc_hole() {
    let mut positions = Positions::new();
    let outer = ClosedProfile {
        entity_ids: vec![],
        is_outer: true,
        vertex_ids: vec![],
        circle: Some(CircleProfile {
            center_u: 0.0,
            center_v: 0.0,
            radius: 2.0,
        }),
        spline_segments: vec![],
        arc_segments: vec![],
    };
    let bore = arc_circle(&mut positions, 100, (0.5, 0.0), 1.0, false);
    let mut k = KernelV2Adapter::new();
    let h = stage_and_extrude(&mut k, &[outer, bore], &positions);
    // Both rims exact: four quarter cylinders each. The tube's volume is
    // π(R² − r²)·H whatever the bore's offset.
    assert_eq!(face_types(&k, &h), (2, 8));
    assert_solid(&mut k, &h, PI * (4.0 - 1.0) * H, "eccentric tube");
}

#[test]
fn an_inner_arc_loop_alone_is_a_face_of_its_own() {
    // The `profile_index` contract: an inner loop's index stages that loop
    // as a standalone face (selecting just the hole region extrudes it).
    let mut positions = Positions::new();
    let outer = rounded_rect(&mut positions, 0, false);
    let bore = arc_circle(&mut positions, 100, (2.0, 1.5), 0.5, false);
    let mut k = KernelV2Adapter::new();
    let faces = stage(&mut k, &[outer, bore], &positions).expect("stage");
    let plug = extrude(&mut k, faces[1]);
    assert_eq!(face_types(&k, &plug), (2, 4));
    assert_solid(&mut k, &plug, PI * 0.25 * H, "the bore's own disc");
}

// =========================================================================
// Refusals: each typed, each saying why — and none of them `NotSupported`
// =========================================================================

fn stage_error(profiles: &[ClosedProfile], positions: &Positions) -> String {
    let mut k = KernelV2Adapter::new();
    match stage(&mut k, profiles, positions) {
        Err(KernelError::Other { message }) => message,
        other => panic!("expected an invalid-input error, got {other:?}"),
    }
}

#[test]
fn antipodal_arc_endpoints_do_not_say_which_semicircle() {
    // The D shape with no vertex inside its semicircle: the upper and the
    // lower half both close the loop.
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &[(1.0, 0.0), (-1.0, 0.0)]);
    let profile = bare(&ids, true, vec![arc(0, 1, (0.0, 0.0), 1.0)]);
    let message = stage_error(&[profile], &positions);
    assert!(message.contains("a half turn apart"), "{message}");
    assert!(message.contains("which semicircle"), "{message}");
}

#[test]
fn a_loop_vertex_off_its_arcs_circle_is_refused() {
    let mut positions = Positions::new();
    let mut pts = rounded_rect_points();
    pts[2] = (W, R + 0.01); // the first corner arc's end, off its circle
    let ids = put(&mut positions, 0, &pts);
    let profile = bare(
        &ids,
        true,
        vec![
            arc(1, 2, (W - R, R), R),
            arc(3, 4, (W - R, D - R), R),
            arc(5, 6, (R, D - R), R),
            arc(7, 0, (R, R), R),
        ],
    );
    let message = stage_error(&[profile], &positions);
    assert!(message.contains("off the segment's circle"), "{message}");
}

#[test]
fn a_loop_named_only_by_entity_ids_is_no_loop() {
    // What an app-authored profile looks like with its `vertex_ids` taken
    // away: `entity_ids` are sketch ENTITY ids (an arc and a line), which
    // name no solved point, and the arc segment's indices point into the
    // polygon that is gone.
    let mut positions = Positions::new();
    put(&mut positions, 1, &[(0.0, 0.0), (0.01, 0.0), (-0.01, 0.0)]);
    let profile = ClosedProfile {
        entity_ids: vec![4, 5],
        is_outer: true,
        vertex_ids: vec![],
        circle: None,
        spline_segments: vec![],
        arc_segments: vec![arc(0, 16, (0.0, 0.0), 0.01)],
    };
    let message = stage_error(&[profile], &positions);
    assert!(message.contains("names no vertex loop"), "{message}");
}

#[test]
fn an_arc_segment_index_outside_the_loop_is_refused() {
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &[(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)]);
    let profile = bare(&ids, true, vec![arc(0, 3, (0.0, 0.0), 1.0)]);
    let message = stage_error(&[profile], &positions);
    assert!(message.contains("out of range"), "{message}");
}

#[test]
fn a_self_crossing_arc_loop_is_refused_exactly() {
    // A 4 × 0.2 strip whose top edge is replaced by the minor arc about
    // (2, 2.2) through its two top corners: the arc sags to
    // y = 2.2 − √8 ≈ −0.63, through the bottom edge.
    let r = 8.0_f64.sqrt();
    let mut positions = Positions::new();
    let ids = put(
        &mut positions,
        0,
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 0.2), (0.0, 0.2)],
    );
    let profile = bare(&ids, true, vec![arc(2, 3, (2.0, 2.2), r)]);
    let message = stage_error(&[profile], &positions);
    assert!(message.contains("ProfileNotSimple"), "{message}");
    assert!(message.contains("not replaced by chords"), "{message}");
}

// =========================================================================
// `Profile::arc_polygon`: the loop's own order does not matter
// =========================================================================

mod loops {
    use cad_primitives::{Point2, Point3, Vector3};
    use kernel_v2::{
        extrude, geom, validate_solid, BrepArena, KernelV2Error, Profile, ProfileEdge,
        ProfileRegion,
    };

    fn arc(a: Point2, b: Point2, center: Point2, radius: f64) -> ProfileEdge {
        ProfileEdge::Arc {
            a,
            b,
            center,
            radius,
            ccw: true,
        }
    }

    fn build(
        outer: Vec<ProfileEdge>,
        holes: Vec<Vec<ProfileEdge>>,
    ) -> Result<Profile, KernelV2Error> {
        Profile::arc_polygon(
            Point3::new(0.0, 0.0, 0.0),
            Vector3::new(1.0, 0.0, 0.0),
            Vector3::new(0.0, 1.0, 0.0),
            outer,
            holes,
        )
    }

    /// The two arcs from (−1, 0) to (1, 0) about (0, −h): `upper` bulges to
    /// +y. A crescent is one of them out and the other back.
    fn bulge(h: f64, forward: bool) -> ProfileEdge {
        let (a, b) = (Point2::new(-1.0, 0.0), Point2::new(1.0, 0.0));
        let (center, radius) = (Point2::new(0.0, -h), (1.0 + h * h).sqrt());
        if forward {
            arc(a, b, center, radius)
        } else {
            arc(b, a, center, radius)
        }
    }

    /// A square with one corner rounded, walked clockwise, with a
    /// counter-clockwise square hole: both the wrong way round for a stored
    /// profile.
    fn clockwise_outer_and_hole() -> (Vec<ProfileEdge>, Vec<ProfileEdge>) {
        let p = Point2::new;
        let line = |a, b| ProfileEdge::Line { a, b };
        let outer = vec![
            line(p(0.0, 0.0), p(0.0, 4.0)),
            line(p(0.0, 4.0), p(3.0, 4.0)),
            arc(p(3.0, 4.0), p(4.0, 3.0), p(3.0, 3.0), 1.0),
            line(p(4.0, 3.0), p(4.0, 0.0)),
            line(p(4.0, 0.0), p(0.0, 0.0)),
        ];
        let hole = vec![
            line(p(1.0, 1.0), p(2.0, 1.0)),
            line(p(2.0, 1.0), p(2.0, 2.0)),
            line(p(2.0, 2.0), p(1.0, 2.0)),
            line(p(1.0, 2.0), p(1.0, 1.0)),
        ];
        (outer, hole)
    }

    #[test]
    fn loops_are_stored_counter_clockwise_whatever_their_input_order() {
        let (outer, hole) = clockwise_outer_and_hole();
        let profile = build(outer.clone(), vec![hole.clone()]).expect("valid");
        let ProfileRegion::ArcPolygon {
            outer: stored,
            holes,
        } = profile.region()
        else {
            panic!("an arc polygon");
        };
        // The clockwise outer is reversed: it now starts where the input
        // ended and ends where it began. The hole, already counter-clockwise,
        // is kept as given.
        assert_eq!(stored.len(), outer.len());
        assert_eq!(stored[0].start(), outer[outer.len() - 1].end());
        assert_eq!(stored[0].end(), outer[outer.len() - 1].start());
        assert_eq!(holes[0], hole);

        // And the solid it extrudes is right side out, with the exact volume:
        // 16 − (1 − π/4) for the rounded corner, − 1 for the hole.
        let mut arena = BrepArena::new();
        let solid = extrude(&mut arena, &profile, Vector3::new(0.0, 0.0, 1.0), 2.0)
            .expect("extrudes")
            .solid;
        validate_solid(&arena, solid).expect("validates");
        let volume = geom::signed_volume(&arena, solid).expect("volume");
        let exact = (16.0 - (1.0 - std::f64::consts::FRAC_PI_4) - 1.0) * 2.0;
        assert!(
            (volume - exact).abs() <= 1e-12 * exact,
            "{volume} vs {exact}"
        );
    }

    #[test]
    fn a_crescent_winds_by_which_arc_is_outside() {
        // Out along the flatter arc and back along the rounder one, and the
        // same crescent walked the other way: one region either way.
        for forward_flat in [true, false] {
            let profile = build(
                vec![bulge(1.0, forward_flat), bulge(0.5, !forward_flat)],
                vec![],
            )
            .expect("a crescent");
            let mut arena = BrepArena::new();
            let solid = extrude(&mut arena, &profile, Vector3::new(0.0, 0.0, 1.0), 1.0)
                .expect("extrudes")
                .solid;
            validate_solid(&arena, solid).expect("validates");
            // Segment areas ½r²(θ − sin θ), θ = 2·atan(1/h), r² = 1 + h².
            let segment = |h: f64| {
                let theta = 2.0 * (1.0 / h).atan();
                0.5 * (1.0 + h * h) * (theta - theta.sin())
            };
            let exact = segment(0.5) - segment(1.0);
            let volume = geom::signed_volume(&arena, solid).expect("volume");
            assert!(
                (volume - exact).abs() <= 1e-12 * exact,
                "{volume} vs {exact}"
            );
        }
    }

    #[test]
    fn a_crescent_thinner_than_its_arcs_are_held_is_refused() {
        // Two arcs through the same endpoints whose circles differ by one
        // part in 10⁹: the area between them is under what the arcs' own
        // on-circle band decides, so the loop has no readable winding.
        let err = build(vec![bulge(1.0, true), bulge(1.0 + 1e-9, false)], vec![])
            .expect_err("an unresolved sliver");
        assert_eq!(
            err,
            KernelV2Error::ProfileArcLoopAreaUnresolved { loop_index: 0 }
        );
    }
}

// =========================================================================
// What stays a wall
// =========================================================================

#[test]
fn a_spline_profile_without_a_polygon_is_the_typed_wall() {
    // Its exact edge is a B-spline and its sweep a B-spline surface: geometry
    // kernel-v2 does not represent. NotSupported, naming that.
    let mut positions = Positions::new();
    let ids = put(&mut positions, 0, &[(0.0, 0.0), (2.0, 0.0), (1.0, 1.0)]);
    let profile = ClosedProfile {
        entity_ids: ids,
        is_outer: true,
        vertex_ids: vec![],
        circle: None,
        spline_segments: vec![waffle_types::kernel::SplineSegment {
            start_point_index: 0,
            end_point_index: 1,
            control_points: vec![(0.0, 0.0), (1.0, -0.5), (2.0, 0.0)],
        }],
        arc_segments: vec![],
    };
    let mut k = KernelV2Adapter::new();
    match stage(&mut k, &[profile], &positions) {
        Err(KernelError::NotSupported { operation }) => {
            assert!(operation.contains("B-spline"), "{operation}");
            assert!(operation.contains("F5b"), "{operation}");
        }
        other => panic!("expected the typed B-spline wall, got {other:?}"),
    }
}

#[test]
fn revolving_a_profile_with_arc_edges_is_the_typed_wall() {
    // An arc edge swept about an axis is a torus (or sphere) patch, which
    // the revolve does not build — for an arc profile authored either way.
    // Typed; the solid is not approximated.
    let mut k = KernelV2Adapter::new();
    let mut positions = Positions::new();
    let profile = rounded_rect(&mut positions, 0, false);
    let faces = stage(&mut k, &[profile], &positions).expect("stage");
    let err = k
        .revolve_face(faces[0], [0.0, -2.0, 0.0], [1.0, 0.0, 0.0], 90.0)
        .expect_err("arc profile revolve");
    match err {
        KernelError::NotSupported { operation } => {
            assert!(operation.contains("arc edges"), "{operation}")
        }
        other => panic!("expected the typed revolve wall, got {other:?}"),
    }
}

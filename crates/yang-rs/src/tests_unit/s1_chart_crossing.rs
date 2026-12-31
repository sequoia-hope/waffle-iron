//! Stage-1 chart simplicity (Yang §4.5.4; spec `yang_stage1_curved_holed_patch`,
//! the detect-then-refine): the crossing scan, the rim demand a triangle
//! facing against its surface derives, and the R0044-shaped spike band.

use super::*;

fn p2(x: f64, y: f64) -> cad_primitives::Point2 {
    cad_primitives::Point2::new(x, y)
}

#[test]
fn a_simple_polygon_and_touching_loops_have_no_crossings() {
    let square = vec![p2(0.0, 0.0), p2(1.0, 0.0), p2(1.0, 1.0), p2(0.0, 1.0)];
    assert!(chart_polygon_crossings(std::slice::from_ref(&square)).is_empty());
    // A hole touching the outer boundary at a vertex is not a crossing.
    let hole = vec![p2(0.0, 0.0), p2(0.3, 0.1), p2(0.1, 0.3)];
    assert!(chart_polygon_crossings(&[square, hole]).is_empty());
}

#[test]
fn a_bowtie_crosses_once_and_a_rim_chord_over_a_notch_crosses_twice() {
    let bowtie = vec![p2(0.0, 0.0), p2(1.0, 1.0), p2(1.0, 0.0), p2(0.0, 1.0)];
    assert_eq!(chart_polygon_crossings(&[bowtie]), vec![((0, 0), (0, 2))]);
    // A long chord (0,0)→(4,0) of one loop over a two-chord notch of the
    // same loop that dips below it: both notch chords cross it.
    let notched = vec![
        p2(0.0, 0.0),
        p2(4.0, 0.0),
        p2(4.0, 1.0),
        p2(2.5, 1.0),
        p2(2.0, -0.5), // the notch vertex, below the chord
        p2(1.5, 1.0),
        p2(0.0, 1.0),
    ];
    let x = chart_polygon_crossings(&[notched]);
    assert_eq!(x, vec![((0, 0), (0, 3)), ((0, 0), (0, 4))], "{x:?}");
}

/// The demand: a flipped triangle standing on a chord of a rim circle of
/// radius 10 whose third vertex sits 0.02 from the circle — the rim must keep
/// `sag ≤ 0.01`, i.e. N ≥ 71. A triangle on no rim chord derives nothing, and
/// neither does one whose third vertex is ON the rim (there is no point to
/// clear); the demand of several triangles is the largest.
#[test]
fn rim_demand_halves_the_far_vertex_distance() {
    let rim = ([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 10.0_f64);
    let on = |t: f64, r: f64, z: f64| [r * t.cos(), r * t.sin(), z];
    // Chord 0→1 is the rim chord; vertex 2 is 0.02 inside the rim's circle.
    let near = (
        [0u32, 1, 2],
        [on(0.0, 10.0, 0.0), on(0.1, 10.0, 0.0), on(0.05, 9.98, 0.0)],
    );
    let is_rim = |a: u32, b: u32| (a.min(b), a.max(b)) == (0, 1);
    let n = flipped_rim_demand(&[near], |a, b| is_rim(a, b).then_some(rim))
        .expect("a rim chord is involved");
    let sag = |n: usize| 10.0 * (1.0 - (std::f64::consts::PI / n as f64).cos());
    assert!(sag(n) <= 0.01 && sag(n - 1) > 0.01, "N={n}");
    assert_eq!(n, 71);
    assert_eq!(rim_demand_at(10.0, 0.02), Some(n));
    assert_eq!(
        flipped_rim_demand(&[near], |_, _| None),
        None,
        "no rim chord, nothing to refine"
    );
    // The distance is taken in space: 0.02 off the rim's plane is as far as
    // 0.02 inside the circle.
    let above = (
        [0u32, 1, 2],
        [on(0.0, 10.0, 0.0), on(0.1, 10.0, 0.0), on(0.05, 10.0, 0.02)],
    );
    assert_eq!(
        flipped_rim_demand(&[above], |a, b| is_rim(a, b).then_some(rim)),
        Some(n)
    );
    // A third vertex ON the rim derives nothing.
    let on_rim = (
        [0u32, 1, 2],
        [on(0.0, 10.0, 0.0), on(0.1, 10.0, 0.0), on(0.3, 10.0, 0.0)],
    );
    assert_eq!(
        flipped_rim_demand(&[on_rim], |a, b| is_rim(a, b).then_some(rim)),
        None,
        "the far vertex is on the rim: nothing to clear"
    );
    // The nearest far vertex governs.
    let nearer = (
        [0u32, 1, 3],
        [on(0.0, 10.0, 0.0), on(0.1, 10.0, 0.0), on(0.05, 9.995, 0.0)],
    );
    let m =
        flipped_rim_demand(&[near, nearer], |a, b| is_rim(a, b).then_some(rim)).expect("demand");
    assert!(m > n && sag(m) <= 0.0025 && sag(m - 1) > 0.0025, "N={m}");
    // A near-tangency past 4096 segments derives nothing: the stop is loud.
    assert_eq!(rim_demand_at(10.0, 1e-9), None);
}

/// The R0044 shape at unit scale: the thin 45° cone band (rims 0.0283 apart
/// in slant) with a SPIKE bitten out of it from rim A up to 0.2 of the gap
/// below rim B, placed under a rim-B chord. The spike's apex is a plain
/// vertex joining two straight edges (R0044's notch vertex is a hyperbola ×
/// surface-pair junction). At the natural rim count the rim-B chords pass on
/// the far side of the apex (0.0057 below rim B) and of the face's own grid
/// nodes: `stage1_tessellate_once` reports the triangles that face against
/// the cone with a demand (sag ≤ 0.0028 ⇒ N ≥ 133) and the driver's retry
/// tessellates the face at that density — area = band minus spike within
/// 5 % (the corrugation allowance), no fold, rim B at ≥ 133 segments per
/// turn.
fn spike_band() -> (Vec<BRepVertex>, Vec<BRepEdge>, Vec<BRepFace>) {
    use std::f64::consts::PI;
    let alpha = PI / 4.0;
    let (h1, h2) = (10.0_f64, 10.02_f64);
    let h6 = h2 - 0.2 * (h2 - h1);
    let (r1, r2, r6) = (h1 * alpha.tan(), h2 * alpha.tan(), h6 * alpha.tan());
    let (t1, t2) = (1.50_f64, 1.54_f64); // under rim B's chord [1.466, 1.571] at N = 60
    let on = |r: f64, theta: f64, z: f64| Point3::new(r * theta.cos(), r * theta.sin(), z);
    let verts = [
        on(r1, 0.0, h1),             // V0
        on(r1, t1, h1),              // V1
        on(r6, 0.5 * (t1 + t2), h6), // V2 the spike apex
        on(r1, t2, h1),              // V3
        on(r1, PI, h1),              // V4
        on(r2, PI, h2),              // V5
        on(r2, PI / 3.0, h2),        // V6
        on(r2, 0.0, h2),             // V7
    ]
    .into_iter()
    .map(|point| BRepVertex { point })
    .collect::<Vec<_>>();
    let circ = |z: f64, r: f64, sign: f64| Curve::Circle {
        center: Point3::new(0.0, 0.0, z),
        normal: Vector3::new(0.0, 0.0, sign),
        radius: r,
    };
    let line = Curve::LineSegment;
    let e = |start: u32, end: u32, curve: Curve| BRepEdge { start, end, curve };
    let edges = vec![
        e(0, 1, circ(h1, r1, 1.0)),
        e(1, 2, line),
        e(2, 3, line),
        e(3, 4, circ(h1, r1, 1.0)),
        e(4, 5, line),
        e(5, 6, circ(h2, r2, -1.0)),
        e(6, 7, circ(h2, r2, -1.0)),
        e(7, 0, line),
    ];
    let faces = vec![BRepFace {
        surface: Surface::Cone {
            apex: Point3::new(0.0, 0.0, 0.0),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            half_angle: alpha,
        },
        outer_loop: (0..8).collect(),
        inner_loops: vec![],
        reversed: false,
    }];
    (verts, edges, faces)
}

/// One pass of the spike band at rim count `min_n`: the rim count the pass
/// used and, when it reports a crossing, (crossings, demanded rim count).
fn spike_band_pass(min_n: Option<usize>) -> (usize, Option<(usize, usize)>) {
    let (verts, edges, faces) = spike_band();
    let mut n_used = None;
    let empty = std::collections::BTreeMap::new();
    let no_demands = std::collections::BTreeMap::new();
    let got = stage1_tessellate_once(
        &verts,
        &edges,
        &faces,
        &empty,
        &empty,
        &empty,
        &crate::stage1_tessellate::FaceConstraints::new(),
        &no_demands,
        &crate::stage1_tessellate::FaceRefine::new(),
        min_n,
        &mut n_used,
    );
    let n_used = n_used.expect("the pass chose an N");
    match got {
        Err(YangError::Stage1ChartCrossing {
            face: 0,
            crossings,
            demand_n: Some(n),
        }) => (n_used, Some((crossings, n))),
        Err(e) => panic!("expected a chart crossing with a demand, got {e:?}"),
        Ok(_) => (n_used, None),
    }
}

/// At the natural rim count the rim-B chords pass on the far side of the
/// spike apex (0.0057 from rim B) and of every point of the face nearer the
/// rim than their sagitta: the mesh has triangles facing against the cone.
/// The pass demands a rim count whose sagitta is inside half the apex's
/// distance (sag ≤ 0.0028 ⇒ N ≥ 133), and at that count the face meshes.
#[test]
fn a_spike_under_a_rim_chord_is_reported_with_a_demand_by_one_pass() {
    let (natural, got) = spike_band_pass(None);
    let (crossings, n) = got.expect("the natural rim count folds the band");
    assert!(crossings >= 1, "crossings {crossings}");
    assert!(natural < 60, "natural N {natural}");
    let sag = |n: usize| 10.02 * (1.0 - (std::f64::consts::PI / n as f64).cos());
    assert!(sag(n) <= 0.00283 && n > natural, "demand N={n}");

    let (cur, got) = spike_band_pass(Some(n));
    assert_eq!(cur, n);
    assert_eq!(got, None, "the demanded rim count clears the band");
}

#[test]
fn the_driver_refines_the_spike_band_to_the_demand_and_tessellates() {
    use std::f64::consts::PI;
    let (verts, edges, faces) = spike_band();
    let t =
        stage1_tessellate(&verts, &edges, &faces).expect("the §4.5.4 retry lands the spike band");
    let alpha = PI / 4.0;
    let (h1, h2) = (10.0_f64, 10.02_f64);
    let h6 = h2 - 0.2 * (h2 - h1);
    let n_upper = t
        .verts
        .iter()
        .filter(|p| (p.as_array()[2] - h2).abs() < 1e-9)
        .count();
    assert!(
        n_upper >= 67,
        "rim B vertices {n_upper} (≥ 133 segments/turn ⇒ ≥ 67 on the half turn)"
    );
    // Band sector minus the spike triangle (base = rim A's 0.04 rad of arc
    // in the development, height = the spike's slant reach).
    let (l1, l2, l6) = (h1 / alpha.cos(), h2 / alpha.cos(), h6 / alpha.cos());
    let expect =
        0.5 * alpha.sin() * PI * (l2 * l2 - l1 * l1) - 0.5 * (l1 * 0.04 * alpha.sin()) * (l6 - l1);
    let mut area = 0.0;
    let mut cover: std::collections::BTreeMap<(u32, u32), u32> = Default::default();
    for tri in &t.tris {
        let p: Vec<[f64; 3]> = tri
            .iter()
            .map(|&i| t.verts[i as usize].as_array())
            .collect();
        let e1 = [p[1][0] - p[0][0], p[1][1] - p[0][1], p[1][2] - p[0][2]];
        let e2 = [p[2][0] - p[0][0], p[2][1] - p[0][1], p[2][2] - p[0][2]];
        let c = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        area += 0.5 * (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        for k in 0..3 {
            let (x, y) = (tri[k], tri[(k + 1) % 3]);
            *cover.entry((x.min(y), x.max(y))).or_insert(0) += 1;
        }
    }
    assert!(
        (area - expect).abs() < 0.05 * expect,
        "spike band area {area} vs {expect}"
    );
    assert!(cover.values().all(|&c| c <= 2), "fold");
}

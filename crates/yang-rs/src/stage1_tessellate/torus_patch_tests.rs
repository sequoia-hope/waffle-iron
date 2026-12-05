use super::*;
use std::collections::BTreeMap;

#[allow(clippy::too_many_arguments)]
fn eval(
    center: Point3,
    ax: [f64; 3],
    e1a: [f64; 3],
    e2a: [f64; 3],
    major: f64,
    minor: f64,
    u: f64,
    v: f64,
) -> Point3 {
    let c = center.as_array();
    let (cu, su) = (u.cos(), u.sin());
    let (cv, sv) = (v.cos(), v.sin());
    let rad = major + minor * cu;
    Point3::new(
        c[0] + rad * (cv * e1a[0] + sv * e2a[0]) + minor * su * ax[0],
        c[1] + rad * (cv * e1a[1] + sv * e2a[1]) + minor * su * ax[1],
        c[2] + rad * (cv * e1a[2] + sv * e2a[2]) + minor * su * ax[2],
    )
}

#[test]
fn torus_patch_roundtrip_on_surface_watertight() {
    // Torus: center origin, axis +Z, R=3, r=1.
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());

    // A sub-(u,v)-rectangle patch boundary, finely sampled along its 4 edges.
    let (u0, u1, v0, v1) = (0.2_f64, 1.2_f64, 0.5_f64, 1.8_f64);
    let ns = 8;
    let mut boundary: Vec<Point3> = Vec::new();
    let mut push = |u: f64, v: f64| boundary.push(eval(center, ax, e1a, e2a, major, minor, u, v));
    for k in 0..ns {
        let t = k as f64 / ns as f64;
        push(u0 + (u1 - u0) * t, v0);
    }
    for k in 0..ns {
        let t = k as f64 / ns as f64;
        push(u1, v0 + (v1 - v0) * t);
    }
    for k in 0..ns {
        let t = k as f64 / ns as f64;
        push(u1 - (u1 - u0) * t, v1);
    }
    for k in 0..ns {
        let t = k as f64 / ns as f64;
        push(u0, v1 - (v1 - v0) * t);
    }
    // The consumer fills the loop's INTERIOR only for a loop that bounds it
    // with the material on its left about the outward normal — CW in this
    // (u, v) chart (`∂u × ∂v = −(R + r cos u)·r·n̂_out`). The rectangle above
    // is walked CCW, so reverse it (KV14 Slice F-3; before that slice the disk
    // branch filled the interior regardless of the loop's sense).
    boundary.reverse();

    let n = boundary.len();
    let (verts, tris) =
        tessellate_torus_patch(center, axis, major, minor, &boundary, &[], 0.05, false)
            .expect("patch tessellation");

    // Interior Steiner points were added (refinement actually fired).
    assert!(verts.len() > n, "no Steiner points: {} verts", verts.len());

    // Boundary verts preserved bit-for-bit (conformal).
    for i in 0..n {
        assert_eq!(verts[i], boundary[i], "boundary vert {i} moved");
    }

    // Every vert lies on the torus surface.
    let surf = Surface::Torus {
        center,
        axis_dir: axis,
        major_radius: major,
        minor_radius: minor,
    };
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).expect("torus distance");
        assert!(d.abs() < 1e-9, "vert {i} off torus: d={d}");
    }

    // Manifold/watertight: every edge in 1 (boundary) or 2 (interior) tris.
    let mut edges: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for t in &tris {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge present"
    );

    // The closed boundary loop is exactly the count-1 edges (no slits).
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(
        boundary_edges, n,
        "boundary edge count {boundary_edges} != {n}"
    );

    // The chorded 3D area matches the analytic patch area (a faithful, hole-
    // free, non-folded tessellation). Analytic area of the (u,v) rectangle:
    //   ∫∫ (R + r·cos u)·r du dv = r·(v1−v0)·[R·(u1−u0) + r·(sin u1 − sin u0)].
    let analytic = minor * (v1 - v0) * (major * (u1 - u0) + minor * (u1.sin() - u0.sin()));
    let mut area3d = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area3d += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    // Inscribed chords slightly under-shoot the smooth area; refinement keeps
    // it within ~1%. It must never exceed the smooth area (that would signal
    // folded/overlapping triangles).
    assert!(
        area3d <= analytic * (1.0 + 1e-6) && area3d >= analytic * 0.985,
        "area3d {area3d} vs analytic {analytic} (folds or holes?)"
    );
}

#[test]
fn torus_patch_rejects_degenerate() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let too_few = [Point3::new(4.0, 0.0, 0.0), Point3::new(3.0, 0.0, 1.0)];
    assert!(tessellate_torus_patch(center, axis, 3.0, 1.0, &too_few, &[], 0.05, false).is_none());
}

/// Seam-wrapping (cylindrical) BAND render: a longitude slice v ∈ [v0, v1] of
/// the tube wraps the full meridian (u ∈ [0, 2π)). Bounded by two meridian
/// circles (opposite winding), it is triangulated via the universal-cover
/// seam bridge into a watertight, on-tube mesh.
#[test]
fn torus_band_seam_wrapping_render() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    // A FULL-quarter longitude slice (Δv = π/2): a large band whose seam
    // bridges must be subdivided, or the edge regions stay coarse and the
    // chorded area undershoots (the KV6d band-render regression).
    let (v0, v1) = (0.0_f64, std::f64::consts::FRAC_PI_2);
    let nu = 24;
    // Two meridian circles: v0 wound +u (wrap +1), v1 wound −u (wrap −1).
    let mut c0: Vec<Point3> = Vec::new();
    let mut c1: Vec<Point3> = Vec::new();
    for k in 0..nu {
        let u = std::f64::consts::TAU * (k as f64) / (nu as f64);
        // Wound as a real B-Rep band's loops are (material-CCW about the
        // outward normal): the rim at the LARGER longitude wraps +u, the one
        // at the smaller wraps −u — the band lies at decreasing v from the +1
        // wrap (2026-09-03 class-A fix; see `tessellate_torus_patch`).
        c0.push(eval(center, ax, e1a, e2a, major, minor, -u, v0));
        c1.push(eval(center, ax, e1a, e2a, major, minor, u, v1));
    }
    let (verts, tris) = tessellate_torus_patch(center, axis, major, minor, &c0, &[c1], 0.05, false)
        .expect("band tessellation");
    assert!(!tris.is_empty(), "non-empty band mesh");

    // Every vertex on the tube.
    let surf = torus(major, minor);
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).unwrap();
        assert!(d.abs() < 1e-9, "band vert {i} off tube: {d:e}");
    }
    // Manifold + watertight across the SEAM: group edges by 3D POSITION (the
    // periodic seam's duplicated vertices coincide in 3D). Every edge is
    // shared by 2 tris (interior + the seam, where the universal-cover bridge
    // duplicates coincide) EXCEPT the band's two real meridian-circle
    // boundaries at v0 / v1 (shared by 1). No edge is shared by >2.
    let key = |p: Point3| {
        let a = p.as_array();
        [
            (a[0] * 1e7).round() as i64,
            (a[1] * 1e7).round() as i64,
            (a[2] * 1e7).round() as i64,
        ]
    };
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), u32> = BTreeMap::new();
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(verts[a as usize]), key(verts[b as usize]));
            let e = if ka < kb { (ka, kb) } else { (kb, ka) };
            *edges.entry(e).or_insert(0) += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge (some positional edge in >2 tris) — seam not watertight"
    );
    // Exactly the two meridian-circle boundaries (nu edges each) are count-1;
    // the seam bridges coincide in 3D and are interior (count-2).
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(
        boundary_edges,
        2 * nu,
        "expected the two v-circle boundaries ({} edges), got {boundary_edges}",
        2 * nu
    );

    // The chorded area approaches the analytic band area
    // ∫∫ (R + r cos u)·r du dv = r·(v1−v0)·2π·R  (∫cos u over a full turn = 0).
    let analytic = minor * (v1 - v0) * std::f64::consts::TAU * major;
    let mut area = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "band area {area} vs analytic {analytic}"
    );
}

/// KV14 Slice F-2: a seam-wrapping torus BAND with a WINDOW HOLE in the tube
/// wall — the two meridian-circle band edges wrap the full meridian, and a
/// small non-wrapping (u,v) window is excluded. The band's universal-cover
/// seam bridge must still triangulate the outer ring while the window is
/// carved as a CDT hole (placed into the band's unrolled u-period).
#[test]
fn torus_band_with_window_hole_render() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    // Band longitude slice v ∈ [0, π/2]; meridian wraps fully.
    let (v0, v1) = (0.0_f64, std::f64::consts::FRAC_PI_2);
    let nu = 24;
    let mut c0: Vec<Point3> = Vec::new();
    let mut c1: Vec<Point3> = Vec::new();
    for k in 0..nu {
        let u = std::f64::consts::TAU * (k as f64) / (nu as f64);
        // Wound as a real B-Rep band's loops are (material-CCW about the
        // outward normal): the rim at the LARGER longitude wraps +u, the one
        // at the smaller wraps −u — the band lies at decreasing v from the +1
        // wrap (2026-09-03 class-A fix; see `tessellate_torus_patch`).
        c0.push(eval(center, ax, e1a, e2a, major, minor, -u, v0));
        c1.push(eval(center, ax, e1a, e2a, major, minor, u, v1));
    }
    // A small non-wrapping window inside the band: u ∈ [1.0, 2.0],
    // v ∈ [0.4, 1.0] (both well inside the band's ranges, non-wrapping).
    let (wu0, wu1, wv0, wv1) = (1.0_f64, 2.0_f64, 0.4_f64, 1.0_f64);
    let nw = 6;
    let mut win: Vec<Point3> = Vec::new();
    let mut wpush = |u: f64, v: f64| win.push(eval(center, ax, e1a, e2a, major, minor, u, v));
    for k in 0..nw {
        wpush(wu0 + (wu1 - wu0) * (k as f64 / nw as f64), wv0);
    }
    for k in 0..nw {
        wpush(wu1, wv0 + (wv1 - wv0) * (k as f64 / nw as f64));
    }
    for k in 0..nw {
        wpush(wu1 - (wu1 - wu0) * (k as f64 / nw as f64), wv1);
    }
    for k in 0..nw {
        wpush(wu0, wv1 - (wv1 - wv0) * (k as f64 / nw as f64));
    }
    let win_edges = win.len();

    let (verts, tris) =
        tessellate_torus_patch(center, axis, major, minor, &c0, &[c1, win], 0.05, false)
            .expect("holed band tessellation");
    assert!(!tris.is_empty(), "non-empty holed band mesh");
    // Every returned vertex is a vertex of a triangle: a Steiner point the
    // CDT put inside the window or outside the band is not part of the face.
    let mut used = vec![false; verts.len()];
    for t in &tris {
        for &i in t {
            used[i as usize] = true;
        }
    }
    assert!(used.iter().all(|&u| u), "a vertex is in no triangle");

    // Every vertex on the tube.
    let surf = torus(major, minor);
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).unwrap();
        assert!(d.abs() < 1e-9, "holed band vert {i} off tube: {d:e}");
    }
    // Manifold + watertight by 3D position; the three boundaries (2 meridian
    // circles + 1 window) are count-1, everything else count-2, none > 2.
    let key = |p: Point3| {
        let a = p.as_array();
        [
            (a[0] * 1e7).round() as i64,
            (a[1] * 1e7).round() as i64,
            (a[2] * 1e7).round() as i64,
        ]
    };
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), u32> = BTreeMap::new();
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(verts[a as usize]), key(verts[b as usize]));
            let e = if ka < kb { (ka, kb) } else { (kb, ka) };
            *edges.entry(e).or_insert(0) += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge (some positional edge in >2 tris)"
    );
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(
        boundary_edges,
        2 * nu + win_edges,
        "expected 2 meridian circles ({}) + 1 window ({win_edges}), got {boundary_edges}",
        2 * nu
    );

    // Chorded area ≈ analytic band area MINUS the excluded window area.
    //   band:   r·(v1−v0)·2π·R
    //   window: r·(wv1−wv0)·[R·(wu1−wu0) + r·(sin wu1 − sin wu0)]
    let band_area = minor * (v1 - v0) * std::f64::consts::TAU * major;
    let win_area = minor * (wv1 - wv0) * (major * (wu1 - wu0) + minor * (wu1.sin() - wu0.sin()));
    let analytic = band_area - win_area;
    let mut area = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "holed band area {area} vs analytic {analytic} (band {band_area} − window {win_area})"
    );
}

/// KV14 Slice F-2 seam-avoidance branch: the window straddles the DEFAULT
/// seam (meridian u=0, where both band edges are anchored). `band_seam_bridge`
/// must skip that anchor and cut the seam elsewhere, so the window projects as
/// a simple interior hole (not split across the seam → CDT self-intersection).
/// This is R0028's complement-band wall in miniature.
#[test]
fn torus_band_window_on_seam_render() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    let (v0, v1) = (0.0_f64, std::f64::consts::FRAC_PI_2);
    let nu = 24;
    // Band edges anchored at meridian u=0 (k=0), same as the default seam.
    let mut c0: Vec<Point3> = Vec::new();
    let mut c1: Vec<Point3> = Vec::new();
    for k in 0..nu {
        let u = std::f64::consts::TAU * (k as f64) / (nu as f64);
        // Wound as a real B-Rep band's loops are (material-CCW about the
        // outward normal): the rim at the LARGER longitude wraps +u, the one
        // at the smaller wraps −u — the band lies at decreasing v from the +1
        // wrap (2026-09-03 class-A fix; see `tessellate_torus_patch`).
        c0.push(eval(center, ax, e1a, e2a, major, minor, -u, v0));
        c1.push(eval(center, ax, e1a, e2a, major, minor, u, v1));
    }
    // Window centred ON the u=0 seam: u ∈ [−0.3, 0.3], v ∈ [0.4, 1.0].
    let (wu0, wu1, wv0, wv1) = (-0.3_f64, 0.3_f64, 0.4_f64, 1.0_f64);
    let nw = 6;
    let mut win: Vec<Point3> = Vec::new();
    let mut wpush = |u: f64, v: f64| win.push(eval(center, ax, e1a, e2a, major, minor, u, v));
    for k in 0..nw {
        wpush(wu0 + (wu1 - wu0) * (k as f64 / nw as f64), wv0);
    }
    for k in 0..nw {
        wpush(wu1, wv0 + (wv1 - wv0) * (k as f64 / nw as f64));
    }
    for k in 0..nw {
        wpush(wu1 - (wu1 - wu0) * (k as f64 / nw as f64), wv1);
    }
    for k in 0..nw {
        wpush(wu0, wv1 - (wv1 - wv0) * (k as f64 / nw as f64));
    }
    let win_edges = win.len();

    let (verts, tris) =
        tessellate_torus_patch(center, axis, major, minor, &c0, &[c1, win], 0.05, false)
            .expect("seam-straddling window band tessellates (seam avoided)");

    // Every vertex on the tube.
    let surf = torus(major, minor);
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).unwrap();
        assert!(d.abs() < 1e-9, "vert {i} off tube: {d:e}");
    }
    // Watertight/manifold by 3D position; the window survives as a boundary.
    let key = |p: Point3| {
        let a = p.as_array();
        [
            (a[0] * 1e7).round() as i64,
            (a[1] * 1e7).round() as i64,
            (a[2] * 1e7).round() as i64,
        ]
    };
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), u32> = BTreeMap::new();
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(verts[a as usize]), key(verts[b as usize]));
            let e = if ka < kb { (ka, kb) } else { (kb, ka) };
            *edges.entry(e).or_insert(0) += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge (seam or window split)"
    );
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(
        boundary_edges,
        2 * nu + win_edges,
        "expected 2 meridian circles + 1 window, got {boundary_edges}"
    );
    // Area = band − window (a split window would leak area or fold).
    let band_area = minor * (v1 - v0) * std::f64::consts::TAU * major;
    let win_area = minor * (wv1 - wv0) * (major * (wu1 - wu0) + minor * (wu1.sin() - wu0.sin()));
    let analytic = band_area - win_area;
    let mut area = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "seam-window band area {area} vs analytic {analytic}"
    );
}

/// P0045 in miniature: the seam bridge is a SEGMENT, not a meridian line. The
/// rims are sampled at meridians offset by 0.12 rad, so the bridge from the
/// first `pc` anchor (u = 0.12) to its nearest `mc` vertex (u = 0) slants
/// through a narrow window whose u-interval [0.02, 0.10] excludes the anchor's
/// foot. Testing the foot alone took that anchor and handed the CDT a hole
/// crossing the outer ring; the bridge must be tested against the window's
/// edges, and the anchor skipped.
#[test]
fn torus_band_slanted_seam_bridge_avoids_a_window() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    let (v0, v1) = (0.0_f64, std::f64::consts::FRAC_PI_2);
    let (nu, off) = (24, 0.12_f64);
    let mut c0: Vec<Point3> = Vec::new();
    let mut c1: Vec<Point3> = Vec::new();
    for k in 0..nu {
        let u = std::f64::consts::TAU * (k as f64) / (nu as f64);
        c0.push(eval(center, ax, e1a, e2a, major, minor, -u, v0));
        c1.push(eval(center, ax, e1a, e2a, major, minor, u + off, v1));
    }
    // A window over the middle of the band's longitude, between the anchor
    // meridian u = 0.12 and its bridge's far end u = 0.
    let (wv0, wv1) = (0.3 * (v1 - v0), 0.7 * (v1 - v0));
    let window = |wu0: f64, wu1: f64| -> Vec<Point3> {
        let nw = 6;
        let mut w: Vec<Point3> = Vec::new();
        let mut push = |u: f64, v: f64| w.push(eval(center, ax, e1a, e2a, major, minor, u, v));
        for k in 0..nw {
            push(wu0 + (wu1 - wu0) * (k as f64 / nw as f64), wv0);
        }
        for k in 0..nw {
            push(wu1, wv0 + (wv1 - wv0) * (k as f64 / nw as f64));
        }
        for k in 0..nw {
            push(wu1 - (wu1 - wu0) * (k as f64 / nw as f64), wv1);
        }
        for k in 0..nw {
            push(wu0, wv1 - (wv1 - wv0) * (k as f64 / nw as f64));
        }
        w
    };
    let wins = [(0.02_f64, 0.10_f64)];
    let wa = window(wins[0].0, wins[0].1);
    let win_edges = wa.len();

    let (verts, tris) =
        tessellate_torus_patch(center, axis, major, minor, &c0, &[c1, wa], 0.05, false)
            .expect("band tessellates with the slanted bridge moved off the windows");

    let surf = torus(major, minor);
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).unwrap();
        assert!(d.abs() < 1e-9, "vert {i} off tube: {d:e}");
    }
    let key = |p: Point3| {
        let a = p.as_array();
        [
            (a[0] * 1e7).round() as i64,
            (a[1] * 1e7).round() as i64,
            (a[2] * 1e7).round() as i64,
        ]
    };
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), u32> = BTreeMap::new();
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(verts[a as usize]), key(verts[b as usize]));
            let e = if ka < kb { (ka, kb) } else { (kb, ka) };
            *edges.entry(e).or_insert(0) += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge (seam or window split)"
    );
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(boundary_edges, 2 * nu + win_edges);
    let band_area = minor * (v1 - v0) * std::f64::consts::TAU * major;
    let win_area: f64 = wins
        .iter()
        .map(|&(wu0, wu1)| {
            minor * (wv1 - wv0) * (major * (wu1 - wu0) + minor * (wu1.sin() - wu0.sin()))
        })
        .sum();
    let analytic = band_area - win_area;
    let mut area = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "band area {area} vs analytic {analytic}"
    );
}

/// KV14 Slice F-4 (C0065): a CLOSED torus carrying only WINDOW loops — the
/// through-slot's two holes in the tube, no loop wrapping either period.
/// The face's "outer" loop bounds the complement (it is a window), so the
/// consumer lays a full period rectangle with both seam cuts clear of the
/// windows and carves every loop as a hole. Window A straddles BOTH default
/// seams (u = 0 and v = 0); window B sits elsewhere.
#[test]
fn torus_closed_with_two_windows_render() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    // A window loop walked CCW in (u, v) bounds the COMPLEMENT of an outward
    // face (a material-left disk loop runs CW in this chart).
    let window = |wu0: f64, wu1: f64, wv0: f64, wv1: f64| -> Vec<Point3> {
        let nw = 6;
        let mut win: Vec<Point3> = Vec::new();
        let mut wpush = |u: f64, v: f64| win.push(eval(center, ax, e1a, e2a, major, minor, u, v));
        for k in 0..nw {
            wpush(wu0 + (wu1 - wu0) * (k as f64 / nw as f64), wv0);
        }
        for k in 0..nw {
            wpush(wu1, wv0 + (wv1 - wv0) * (k as f64 / nw as f64));
        }
        for k in 0..nw {
            wpush(wu1 - (wu1 - wu0) * (k as f64 / nw as f64), wv1);
        }
        for k in 0..nw {
            wpush(wu0, wv1 - (wv1 - wv0) * (k as f64 / nw as f64));
        }
        win
    };
    let win_area = |wu0: f64, wu1: f64, wv0: f64, wv1: f64| -> f64 {
        minor * (wv1 - wv0) * (major * (wu1 - wu0) + minor * (wu1.sin() - wu0.sin()))
    };
    let (a0, a1, b0, b1) = (-0.3_f64, 0.3_f64, -0.35_f64, 0.35_f64);
    let (c0, c1, d0, d1) = (1.0_f64, 2.0_f64, 2.0_f64, 2.6_f64);
    let win_a = window(a0, a1, b0, b1);
    let win_b = window(c0, c1, d0, d1);
    let n_window_edges = win_a.len() + win_b.len();

    let (verts, tris) = tessellate_torus_patch(
        center,
        axis,
        major,
        minor,
        &win_a,
        std::slice::from_ref(&win_b),
        0.05,
        false,
    )
    .expect("closed torus with two windows tessellates");
    assert!(!tris.is_empty());

    // Every window vertex is emitted bit-for-bit.
    for p in win_a.iter().chain(win_b.iter()) {
        assert!(
            verts.iter().any(|q| q.as_array() == p.as_array()),
            "window vertex {:?} not emitted bit-exact",
            p.as_array()
        );
    }
    // Every vertex on the tube.
    let surf = torus(major, minor);
    for (i, &p) in verts.iter().enumerate() {
        let d = signed_distance_to_surface(surf, p).unwrap();
        assert!(d.abs() < 1e-9, "vert {i} off tube: {d:e}");
    }
    // Watertight/manifold by 3D position across BOTH seams: only the two
    // windows are boundaries (count-1); every other positional edge is
    // count-2, none more.
    let key = |p: Point3| {
        let a = p.as_array();
        [
            (a[0] * 1e7).round() as i64,
            (a[1] * 1e7).round() as i64,
            (a[2] * 1e7).round() as i64,
        ]
    };
    let mut edges: BTreeMap<([i64; 3], [i64; 3]), u32> = BTreeMap::new();
    for t in &tris {
        for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            let (ka, kb) = (key(verts[a as usize]), key(verts[b as usize]));
            let e = if ka < kb { (ka, kb) } else { (kb, ka) };
            *edges.entry(e).or_insert(0) += 1;
        }
    }
    assert!(
        edges.values().all(|&c| c == 1 || c == 2),
        "non-manifold edge (a seam copy or window split)"
    );
    let boundary_edges = edges.values().filter(|&&c| c == 1).count();
    assert_eq!(
        boundary_edges, n_window_edges,
        "expected exactly the two windows as boundary, got {boundary_edges}"
    );
    // Chorded area ≈ the whole tube 4π²Rr minus both windows.
    let analytic = 4.0 * std::f64::consts::PI * std::f64::consts::PI * major * minor
        - win_area(a0, a1, b0, b1)
        - win_area(c0, c1, d0, d1);
    let mut area = 0.0;
    for t in &tris {
        let a = verts[t[0] as usize].as_array();
        let b = verts[t[1] as usize].as_array();
        let c = verts[t[2] as usize].as_array();
        let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
        let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
        let cr = [
            ab[1] * ac[2] - ab[2] * ac[1],
            ab[2] * ac[0] - ab[0] * ac[2],
            ab[0] * ac[1] - ab[1] * ac[0],
        ];
        area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
    }
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "closed-torus-with-windows area {area} vs analytic {analytic}"
    );

    // A mixed-orientation loop set (one window wound as a disk) stays a loud
    // decline, as does a disk loop with the disk sense (the pre-F-4 path).
    let mut win_b_disk = win_b.clone();
    win_b_disk.reverse();
    assert!(
        tessellate_torus_patch(
            center,
            axis,
            major,
            minor,
            &win_a,
            &[win_b_disk],
            0.05,
            false
        )
        .is_none(),
        "a window wound in the disk sense must decline"
    );
}

#[test]
fn seam_cut_in_largest_gap_clears_every_window() {
    let period = std::f64::consts::TAU;
    // Two windows: one straddling 0 (as [−0.3, 0.3]), one at [1, 2]. The
    // largest gap is (2, 2π − 0.3), midpoint ≈ (2 + 5.983)/2.
    let cut = seam_cut_in_largest_gap(&[(-0.3, 0.3), (1.0, 2.0)], period).unwrap();
    let expect = 0.5 * (2.0 + period - 0.3);
    assert!((cut - expect).abs() < 1e-12, "cut {cut} vs {expect}");
    for &(lo, hi) in &[(-0.3_f64, 0.3_f64), (1.0, 2.0)] {
        let d = (cut - lo).rem_euclid(period);
        assert!(
            !(d > 0.0 && d < hi - lo),
            "cut {cut} splits window [{lo}, {hi}]"
        );
    }
    // The wrap-around gap wins when it is the largest.
    let cut = seam_cut_in_largest_gap(&[(2.5, 3.5), (3.6, 4.0)], period).unwrap();
    let expect = (0.5 * (4.0 + period + 2.5)).rem_euclid(period);
    assert!((cut - expect).abs() < 1e-12, "wrap cut {cut} vs {expect}");
    // Overlapping intervals merge; a full cover has no cut.
    assert!(seam_cut_in_largest_gap(&[(0.0, 4.0), (3.0, period + 0.5)], period).is_none());
    assert!(seam_cut_in_largest_gap(&[(0.0, period)], period).is_none());
    assert_eq!(seam_cut_in_largest_gap(&[], period), Some(0.0));
}

fn torus(major: f64, minor: f64) -> Surface {
    Surface::Torus {
        center: Point3::new(0.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 0.0, 1.0),
        major_radius: major,
        minor_radius: minor,
    }
}

#[test]
fn newton_relocates_onto_torus_plane_intersection() {
    // Torus R=3 r=1 axis +z; oblique-ish plane x = 3.4 (a spiric section,
    // NOT a conic). A chord point near the curve must land on BOTH surfaces.
    let t = torus(3.0, 1.0);
    let plane = Surface::Plane {
        normal: Vector3::new(1.0, 0.0, 0.0),
        d: -3.4,
    };
    // Seed: a torus surface point near x≈3.4, nudged off both surfaces.
    let (u, v) = (0.7_f64, 0.15_f64);
    let rad = 3.0 + 1.0 * u.cos();
    let seed = Point3::new(
        rad * v.cos() + 0.03,
        rad * v.sin() - 0.02,
        1.0 * u.sin() + 0.04,
    );
    let relocated = relocate_onto_implicit_pair(seed, t, plane).expect("converges");
    let ft = signed_distance_to_surface(t, relocated).unwrap();
    let fp = signed_distance_to_surface(plane, relocated).unwrap();
    assert!(ft.abs() <= cad_primitives::TAU_MODEL, "off torus: {ft:e}");
    assert!(fp.abs() <= cad_primitives::TAU_MODEL, "off plane: {fp:e}");
}

#[test]
fn newton_relocates_onto_torus_cylinder_intersection() {
    let t = torus(3.0, 1.0);
    // Cylinder coaxial-offset: axis ∥ +y through (3,0,0), radius 0.6 — cuts
    // the tube near θ=0 in a degree-4 curve.
    let cyl = Surface::Cylinder {
        axis_point: Point3::new(3.0, 0.0, 0.0),
        axis_dir: Vector3::new(0.0, 1.0, 0.0),
        radius: 0.6,
    };
    let seed = Point3::new(3.5, 0.1, 0.45);
    let r = relocate_onto_implicit_pair(seed, t, cyl).expect("converges");
    assert!(signed_distance_to_surface(t, r).unwrap().abs() <= cad_primitives::TAU_MODEL);
    assert!(signed_distance_to_surface(cyl, r).unwrap().abs() <= cad_primitives::TAU_MODEL);
}

#[test]
fn newton_relocates_onto_torus_torus_intersection() {
    // M5 #172 (R0096 class): TWO tori in general position — degree-8 curve,
    // no closed form; the implicit-pair Newton is the paper's procedural
    // relocation. Torus A: axis +z, center origin. Torus B: axis +x, center
    // (0.5, 0, 0) (offset breaks the tangential symmetry of the coaxial-
    // perpendicular pair). Both R=3 r=1; they intersect near the +y side.
    let ta = torus(3.0, 1.0);
    let tb = Surface::Torus {
        center: Point3::new(0.5, 0.0, 0.0),
        axis_dir: Vector3::new(1.0, 0.0, 0.0),
        major_radius: 3.0,
        minor_radius: 1.0,
    };
    // Seed: an A-surface point near B's zero set (u≈0.65, v=π/2), nudged off.
    let seed = Point3::new(0.02, 3.82, 0.57);
    let r = relocate_onto_implicit_pair(seed, ta, tb).expect("converges");
    let fa = signed_distance_to_surface(ta, r).unwrap();
    let fb = signed_distance_to_surface(tb, r).unwrap();
    assert!(fa.abs() <= cad_primitives::TAU_MODEL, "off torus A: {fa:e}");
    assert!(fb.abs() <= cad_primitives::TAU_MODEL, "off torus B: {fb:e}");
    // The move is a chord-scale correction, not a jump to a far branch.
    let d = {
        let (s, q) = (seed.as_array(), r.as_array());
        ((q[0] - s[0]).powi(2) + (q[1] - s[1]).powi(2) + (q[2] - s[2]).powi(2)).sqrt()
    };
    assert!(d < 0.5, "relocation jumped {d:e} — wrong branch");
}

#[test]
fn newton_relocates_onto_torus_torus_plane_junction() {
    // M5 #172 (R0096 v7/v18 class): a torus×torus lateral curve meeting a
    // cutting plane — the 3-surface junction resolved by the triple Newton.
    let ta = torus(3.0, 1.0);
    let tb = Surface::Torus {
        center: Point3::new(0.5, 0.0, 0.0),
        axis_dir: Vector3::new(1.0, 0.0, 0.0),
        major_radius: 3.0,
        minor_radius: 1.0,
    };
    let plane = Surface::Plane {
        normal: Vector3::new(0.0, 0.0, 1.0),
        d: -0.5,
    };
    let seed = Point3::new(0.02, 3.83, 0.52);
    let j = relocate_onto_implicit_triple(seed, ta, tb, plane).expect("converges");
    for (name, s) in [("torus A", ta), ("torus B", tb), ("plane", plane)] {
        let f = signed_distance_to_surface(s, j).unwrap();
        assert!(f.abs() <= cad_primitives::TAU_MODEL, "off {name}: {f:e}");
    }
}

#[test]
fn newton_stops_on_coincident_tori() {
    // Identical tori: normals parallel everywhere ⇒ rank-deficient pair ⇒
    // the tangential gate must REFUSE (there is no 1D curve to land on).
    let t = torus(3.0, 1.0);
    let seed = Point3::new(4.0, 0.0, 0.01);
    assert!(
        relocate_onto_implicit_pair(seed, t, t).is_none(),
        "coincident tori ⇒ STOP, not a fabricated curve"
    );
}

#[test]
fn newton_stops_when_there_is_no_intersection() {
    // Plane x = 10 lies entirely outside the torus (max x = R+r = 4): no
    // common zero, so the relocation must REFUSE (no curve to land on)
    // rather than wander to a wrong point.
    let t = torus(3.0, 1.0);
    let far = Surface::Plane {
        normal: Vector3::new(1.0, 0.0, 0.0),
        d: -10.0,
    };
    let seed = Point3::new(3.5, 0.0, 0.2);
    assert!(
        relocate_onto_implicit_pair(seed, t, far).is_none(),
        "no intersection ⇒ STOP, not a guessed relocation"
    );
}

/// The exact-membership oracle's class-A finding (2026-09-03, R0091 / R0045 /
/// R0096): a band spanning MORE than 180° of longitude must be laid on the
/// side its loops' orientation dictates, not on the shorter arc. Two rims at
/// v = 0 and v = 220°, wound material-CCW about the outward normal (the
/// +1 meridian wrap at the larger longitude): the band is [0°, 220°] — area
/// r·Δv·2πR with Δv = 220°, every triangle centroid inside it. With
/// `reversed` (a bore, outward = −n̂_torus) the same loops bound the
/// complementary 140° band.
#[test]
fn torus_band_beyond_180_degrees_lies_on_the_oriented_side() {
    let center = Point3::new(0.0, 0.0, 0.0);
    let axis = Vector3::new(0.0, 0.0, 1.0);
    let (major, minor) = (3.0_f64, 1.0_f64);
    let ax = normalize3(axis.as_array());
    let (e1, e2) = ortho_basis(axis);
    let (e1a, e2a) = (e1.as_array(), e2.as_array());
    let (v0, v1) = (0.0_f64, 220.0_f64.to_radians());
    let nu = 24;
    let mut c0: Vec<Point3> = Vec::new();
    let mut c1: Vec<Point3> = Vec::new();
    for k in 0..nu {
        let u = std::f64::consts::TAU * (k as f64) / (nu as f64);
        c0.push(eval(center, ax, e1a, e2a, major, minor, -u, v0));
        c1.push(eval(center, ax, e1a, e2a, major, minor, u, v1));
    }
    let longitude = |p: Point3| -> f64 {
        let a = p.as_array();
        let wx = a[0] * e1a[0] + a[1] * e1a[1] + a[2] * e1a[2];
        let wy = a[0] * e2a[0] + a[1] * e2a[1] + a[2] * e2a[2];
        wy.atan2(wx).rem_euclid(std::f64::consts::TAU)
    };
    let area_of = |verts: &[Point3], tris: &[[u32; 3]]| -> f64 {
        let mut area = 0.0;
        for t in tris {
            let a = verts[t[0] as usize].as_array();
            let b = verts[t[1] as usize].as_array();
            let c = verts[t[2] as usize].as_array();
            let ab = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let ac = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cr = [
                ab[1] * ac[2] - ab[2] * ac[1],
                ab[2] * ac[0] - ab[0] * ac[2],
                ab[0] * ac[1] - ab[1] * ac[0],
            ];
            area += 0.5 * (cr[0] * cr[0] + cr[1] * cr[1] + cr[2] * cr[2]).sqrt();
        }
        area
    };
    let centroid_longitudes = |verts: &[Point3], tris: &[[u32; 3]]| -> Vec<f64> {
        tris.iter()
            .map(|t| {
                let a = verts[t[0] as usize].as_array();
                let b = verts[t[1] as usize].as_array();
                let c = verts[t[2] as usize].as_array();
                longitude(Point3::new(
                    (a[0] + b[0] + c[0]) / 3.0,
                    (a[1] + b[1] + c[1]) / 3.0,
                    (a[2] + b[2] + c[2]) / 3.0,
                ))
            })
            .collect()
    };

    // Outward-facing band: [0°, 220°].
    let (verts, tris) =
        tessellate_torus_patch(center, axis, major, minor, &c0, &[c1.clone()], 0.05, false)
            .expect("band tessellation");
    let analytic = minor * (v1 - v0) * std::f64::consts::TAU * major;
    let area = area_of(&verts, &tris);
    assert!(
        area <= analytic * (1.0 + 1e-6) && area >= analytic * 0.97,
        "220° band area {area} vs analytic {analytic} (the complement would be {})",
        minor * (std::f64::consts::TAU - (v1 - v0)) * std::f64::consts::TAU * major
    );
    for (i, lon) in centroid_longitudes(&verts, &tris).into_iter().enumerate() {
        assert!(
            lon <= v1 + 1e-9,
            "triangle {i} centroid at longitude {:.3}° is outside the [0°, 220°] band",
            lon.to_degrees()
        );
    }

    // The same loops on a REVERSED face bound the complementary 140° band.
    let (verts, tris) = tessellate_torus_patch(center, axis, major, minor, &c0, &[c1], 0.05, true)
        .expect("reversed band tessellation");
    let complement = minor * (std::f64::consts::TAU - (v1 - v0)) * std::f64::consts::TAU * major;
    let area = area_of(&verts, &tris);
    assert!(
        area <= complement * (1.0 + 1e-6) && area >= complement * 0.97,
        "reversed band area {area} vs analytic complement {complement}"
    );
    for (i, lon) in centroid_longitudes(&verts, &tris).into_iter().enumerate() {
        assert!(
            lon >= v1 - 1e-9 || lon <= 1e-9,
            "reversed: triangle {i} centroid at longitude {:.3}° is inside the [0°, 220°] band",
            lon.to_degrees()
        );
    }
}

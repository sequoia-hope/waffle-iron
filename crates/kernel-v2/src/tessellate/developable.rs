//! Developable-patch tessellation — the single shared unroll engine
//! (`tessellate_developable_patch`) plus the cylinder/cone patch dispatchers
//! (crate hard rule 5: ONE engine, per-surface parameterization). Move-only
//! split from the tessellate god-module (design review 2026-07-12 F9).

use super::*;

/// Which developable surface the shared patch engine is developing (KV6c
/// increment 5, spec `kv6c_partial_revolve_cone_patch.md` §8 / I5 — ONE
/// engine, per-surface parameterization; crate hard rule 5). The engine's
/// (u, v) chart is `u = sense·θ·r_unroll`, `v` = the axial coordinate from
/// the anchor (`axis_point` height for cylinders, τ from the apex for
/// cones); only the on-surface radius at `v` differs.
enum DevSurface {
    Cylinder { radius: f64 },
    Cone { tan_half_angle: f64 },
}

/// The ISOMETRIC development of a developable patch chart: the plane in
/// which Euclidean distance equals surface (geodesic) distance.
///
/// The engine's working chart is `(u, v) = (sense·θ·r_unroll, axial)`. For a
/// CYLINDER that chart already IS the isometric development. For a CONE it
/// is not — there `|∂P/∂u| = v·tanα/r_unroll`, which both differs from 1 and
/// VARIES with `v`, while `|∂P/∂v| = 1/cos α`. The cone's isometric
/// development is the polar unroll about the apex: slant radius
/// `ρ = v/cos α`, developed angle `φ = θ·sin α`.
///
/// This matters because Rivara longest-edge bisection's non-degeneracy
/// guarantee (finitely many similarity classes ⇒ angles bounded below by the
/// initial mesh's) is a statement about ONE Euclidean structure — the one
/// "longest edge" and "midpoint" are both taken in. Run in the working chart
/// on a cone, it bounds chart angles while surface angles degrade freely
/// (KV9-F2: R0017 face 17 went from a worst 3D aspect of 204 to 947 and
/// folded, while its same-development control face 14 held at 109.80).
///
/// Both operations work in a frame ROTATED so that `a` sits on the +x axis,
/// i.e. from the RELATIVE angle Δφ only. No `atan2` is ever taken of an
/// absolute developed angle, so a patch whose u-window is unwrapped across
/// the seam (`|φ| > π`) stays well-defined.
#[derive(Clone, Copy, Debug)]
struct IsoDev {
    /// Developed angle per unit chart `u` (`sin α / r_unroll`).
    dphi_du: f64,
    /// Chart `v` per unit slant radius (`cos α`).
    cos_a: f64,
    /// False for a cylinder (chart already isometric) and for a cone whose
    /// developed angle is degenerate (α → 0); then both operations are the
    /// plain chart ones.
    active: bool,
}

impl IsoDev {
    fn new(dev: &DevSurface, r_unroll: f64) -> Self {
        match *dev {
            DevSurface::Cylinder { .. } => Self {
                dphi_du: 0.0,
                cos_a: 1.0,
                active: false,
            },
            DevSurface::Cone { tan_half_angle } => {
                let cos_a = 1.0 / (1.0 + tan_half_angle * tan_half_angle).sqrt();
                let dphi_du = tan_half_angle * cos_a / r_unroll;
                Self {
                    dphi_du,
                    cos_a,
                    active: dphi_du.is_finite() && dphi_du > 0.0 && cos_a > 0.0,
                }
            }
        }
    }

    /// The two developed slant radii, or `None` when this chart has no usable
    /// polar development for these points — a cylinder, a degenerate cone, or
    /// a point at/behind the apex (`ρ ≤ 0`, the other nappe). Callers then
    /// fall back to the plain chart, which is what they had before.
    fn radii(&self, a: Point2, b: Point2) -> Option<(f64, f64)> {
        if !self.active {
            return None;
        }
        let (ra, rb) = (a.y() / self.cos_a, b.y() / self.cos_a);
        (ra > 0.0 && rb > 0.0 && ra.is_finite() && rb.is_finite()).then_some((ra, rb))
    }

    /// Squared isometric (geodesic) distance between two chart points.
    fn dist2(&self, a: Point2, b: Point2) -> f64 {
        let Some((ra, rb)) = self.radii(a, b) else {
            let (dx, dy) = (a.x() - b.x(), a.y() - b.y());
            return dx * dx + dy * dy;
        };
        let dphi = (b.x() - a.x()) * self.dphi_du;
        // Law of cosines in the developed sector.
        (ra * ra + rb * rb - 2.0 * ra * rb * dphi.cos()).max(0.0)
    }
}

pub(crate) fn tessellate_cylinder_patch(
    arena: &BrepArena,
    fid: FaceId,
    n_seg: u32,
    out: &mut RenderMesh,
) -> Result<(), KernelV2Error> {
    let face = arena.face(fid)?;
    let Some(Surface::Cylinder {
        axis_point,
        axis_dir,
        radius,
        reversed,
    }) = face.surface
    else {
        return Err(KernelV2Error::FaceWithoutSurface { face: fid });
    };
    tessellate_developable_patch(
        arena,
        fid,
        n_seg,
        out,
        [axis_point.x(), axis_point.y(), axis_point.z()],
        [axis_dir.x, axis_dir.y, axis_dir.z],
        reversed,
        radius,
        DevSurface::Cylinder { radius },
    )
}

/// KV6c increment 5: the arc-bounded partial cone patch (the partial-revolve
/// oblique wall; boolean-output cone patches ride the same engine). The
/// unroll scale `r_unroll` is the face's maximum boundary radial distance —
/// deterministic and positive; the (θ, τ) chart is bijective on the single
/// nappe regardless of the u-scale, and CDT correctness needs bijectivity,
/// not isometry.
pub(crate) fn tessellate_cone_patch(
    arena: &BrepArena,
    fid: FaceId,
    n_seg: u32,
    out: &mut RenderMesh,
) -> Result<(), KernelV2Error> {
    let face = arena.face(fid)?;
    let Some(Surface::Cone {
        apex,
        axis_dir,
        half_angle,
        reversed,
    }) = face.surface
    else {
        return Err(KernelV2Error::FaceWithoutSurface { face: fid });
    };
    let ap = [apex.x(), apex.y(), apex.z()];
    let a = [axis_dir.x, axis_dir.y, axis_dir.z];
    let mut r_max = 0.0f64;
    let mut loops = vec![face.outer_loop];
    loops.extend(face.inner_loops.iter().copied());
    for lid in loops {
        for p in arena.loop_points(lid)? {
            let d = [p.x() - ap[0], p.y() - ap[1], p.z() - ap[2]];
            let t = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
            let r = [d[0] - t * a[0], d[1] - t * a[1], d[2] - t * a[2]];
            r_max = r_max.max((r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt());
        }
    }
    if !(r_max.is_finite() && r_max > 0.0) {
        return Err(KernelV2Error::TessellationFailed {
            face: fid,
            reason: "cone patch has no off-axis boundary vertex",
        });
    }
    // KV14 apex-cone operand, output side: a hole-free face whose single
    // loop wraps the axis once is an APEX CAP (the apex a singular interior
    // point) — the developable unroll has no chart for it (the apex is the
    // whole v = 0 line), so it is fanned from the apex instead.
    if face.inner_loops.is_empty() {
        if let Some(polyline) = apex_cap_polyline(arena, fid, n_seg, ap, a)? {
            return tessellate_cone_apex_cap(fid, out, ap, a, half_angle, reversed, &polyline);
        }
    }
    tessellate_developable_patch(
        arena,
        fid,
        n_seg,
        out,
        ap,
        a,
        reversed,
        r_max,
        DevSurface::Cone {
            tan_half_angle: half_angle.tan(),
        },
    )
}

/// The outer loop of a cone face as a sampled 3D polyline (vertices + each
/// curved half-edge's twin-canonical interior samples, in walk order) IF the
/// loop wraps the axis exactly once with a MONOTONE azimuth walk — the
/// star-shaped-from-the-apex certificate of an apex cap. `None` for
/// everything else — a loop that does not wrap (a bounded patch), wraps more
/// than once, doubles back in azimuth (a generator crossing it twice, a
/// non-planar bite — a later slice would need the development CDT with the
/// apex on its pole line), or touches the axis — so the developable path
/// keeps its own verdict on every face that is not a clean apex cap
/// (byte-identical to before this certificate existed).
fn apex_cap_polyline(
    arena: &BrepArena,
    fid: FaceId,
    n_seg: u32,
    ap: [f64; 3],
    a: [f64; 3],
) -> Result<Option<Vec<Point3>>, KernelV2Error> {
    use std::f64::consts::PI;
    let face = arena.face(fid)?;
    let hes = arena.loop_half_edges(face.outer_loop)?;
    let mut pts: Vec<Point3> = Vec::with_capacity(hes.len() * 4);
    for &h in &hes {
        let he = arena.half_edge(h)?;
        pts.push(arena.vertex(he.origin)?.point);
        match he.curve {
            Curve::LineSegment => {}
            Curve::Arc { .. } | Curve::Circle { .. } => {
                pts.extend(super::arc_interior_samples(arena, h, n_seg)?);
            }
            Curve::EllipseArc { .. } => {
                pts.extend(super::ellipse_interior_samples(arena, h, n_seg)?);
            }
            Curve::HyperbolaArc { .. } => {
                pts.extend(super::hyperbola_interior_samples(arena, h, n_seg)?);
            }
            Curve::SurfacePair { .. } => {
                pts.extend(super::surface_pair_edge_samples(arena, h, n_seg)?);
            }
        }
    }
    if pts.len() < 3 {
        return Ok(None);
    }
    // Azimuth walk about the axis, anchored at the first point's radial.
    let radial = |p: Point3| -> Option<[f64; 3]> {
        let d = [p.x() - ap[0], p.y() - ap[1], p.z() - ap[2]];
        let t = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        let r = [d[0] - t * a[0], d[1] - t * a[1], d[2] - t * a[2]];
        let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if !(rl.is_finite() && rl > 0.0) {
            return None;
        }
        Some([r[0] / rl, r[1] / rl, r[2] / rl])
    };
    let Some(e1) = radial(pts[0]) else {
        return Ok(None);
    };
    let e2 = [
        a[1] * e1[2] - a[2] * e1[1],
        a[2] * e1[0] - a[0] * e1[2],
        a[0] * e1[1] - a[1] * e1[0],
    ];
    let theta = |p: Point3| -> Option<f64> {
        let r = radial(p)?;
        let x = r[0] * e1[0] + r[1] * e1[1] + r[2] * e1[2];
        let y = r[0] * e2[0] + r[1] * e2[1] + r[2] * e2[2];
        Some(y.atan2(x))
    };
    let m = pts.len();
    let mut total = 0.0f64;
    let (mut pos, mut neg) = (0usize, 0usize);
    let Some(mut prev) = theta(pts[0]) else {
        return Ok(None);
    };
    for k in 1..=m {
        let Some(cur) = theta(pts[k % m]) else {
            return Ok(None);
        };
        let d = crate::geom::wrap_to_pi(cur - prev);
        if d > 0.0 {
            pos += 1;
        } else if d < 0.0 {
            neg += 1;
        }
        total += d;
        prev = cur;
    }
    let wraps = (total / (2.0 * PI)).round();
    if (total / (2.0 * PI) - wraps).abs() > 1e-3 || wraps.abs() != 1.0 || (pos > 0 && neg > 0) {
        return Ok(None);
    }
    Ok(Some(pts))
}

/// KV14 apex-cone operand, output side: render an APEX CAP — a cone face
/// bounded by ONE loop that wraps the axis once, the apex a singular interior
/// point (the tip an oblique slab leaves of a solid cone; `reversed`, the
/// conical pocket it leaves in a body). Every generator through the apex
/// meets a planar section exactly once, so the face is star-shaped from the
/// apex and the fan (P_k, P_{k+1}, apex) over the sampled boundary polyline
/// lies ON the cone along both rulings; its only deviation is the boundary
/// chord's own sagitta — the bound the structured apex form's fan
/// (`tessellate_cone_lateral`) carries too. Per-triangle apex copies carry
/// the triangle's own azimuth normal (the apex normal is undefined), as the
/// structured fan does; positions are bit-identical so the fan is watertight.
fn tessellate_cone_apex_cap(
    fid: FaceId,
    out: &mut RenderMesh,
    ap: [f64; 3],
    a: [f64; 3],
    half_angle: f64,
    reversed: bool,
    polyline: &[Point3],
) -> Result<(), KernelV2Error> {
    let (sa, ca) = half_angle.sin_cos();
    let sense = if reversed { -1.0 } else { 1.0 };
    let normal_at = |p: Point3| -> Option<[f64; 3]> {
        let d = [p.x() - ap[0], p.y() - ap[1], p.z() - ap[2]];
        let t = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        let r = [d[0] - t * a[0], d[1] - t * a[1], d[2] - t * a[2]];
        let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if !(rl.is_finite() && rl > 0.0) {
            return None;
        }
        Some([
            sense * (ca * r[0] / rl - sa * a[0]),
            sense * (ca * r[1] / rl - sa * a[1]),
            sense * (ca * r[2] / rl - sa * a[2]),
        ])
    };
    let range_start = out.indices.len() as u32;
    let base = out.num_vertices() as u32;
    let m = polyline.len();
    let mut normals: Vec<[f64; 3]> = Vec::with_capacity(m);
    for &p in polyline {
        let Some(n) = normal_at(p) else {
            return Err(KernelV2Error::TessellationFailed {
                face: fid,
                reason: "apex-cap cone loop vertex lies on the axis",
            });
        };
        out.positions.extend_from_slice(&[p.x(), p.y(), p.z()]);
        out.normals.extend_from_slice(&n);
        normals.push(n);
    }
    // One apex copy per fan triangle, carrying the mean of its two boundary
    // normals; a triangle whose two boundary points share a generator is
    // degenerate (zero area on the ruling) and is skipped.
    for k in 0..m {
        let j = (k + 1) % m;
        let (p, q) = (polyline[k], polyline[j]);
        let e1 = [q.x() - p.x(), q.y() - p.y(), q.z() - p.z()];
        let e2 = [ap[0] - p.x(), ap[1] - p.y(), ap[2] - p.z()];
        let n = [
            e1[1] * e2[2] - e1[2] * e2[1],
            e1[2] * e2[0] - e1[0] * e2[2],
            e1[0] * e2[1] - e1[1] * e2[0],
        ];
        let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
        if !(nl.is_finite() && nl > 0.0) {
            continue;
        }
        let (nk, nj) = (normals[k], normals[j]);
        let mut an = [nk[0] + nj[0], nk[1] + nj[1], nk[2] + nj[2]];
        let al = (an[0] * an[0] + an[1] * an[1] + an[2] * an[2])
            .sqrt()
            .max(1e-300);
        an = [an[0] / al, an[1] / al, an[2] / al];
        let apex_idx = out.num_vertices() as u32;
        out.positions.extend_from_slice(&ap);
        out.normals.extend_from_slice(&an);
        // Wind with the analytic outward normal of the boundary point.
        let dot = n[0] * nk[0] + n[1] * nk[1] + n[2] * nk[2];
        let (i0, i1) = if dot >= 0.0 {
            (base + k as u32, base + j as u32)
        } else {
            (base + j as u32, base + k as u32)
        };
        out.indices.extend_from_slice(&[i0, i1, apex_idx]);
    }
    if out.indices.len() as u32 == range_start {
        return Err(KernelV2Error::TessellationFailed {
            face: fid,
            reason: "apex-cap cone fan produced no triangle",
        });
    }
    out.face_ranges.push(FaceRange {
        face: fid,
        start: range_start,
        count: out.indices.len() as u32 - range_start,
    });
    Ok(())
}

/// The shared developable-patch engine: unroll the boundary loops into the
/// surface's (u, v) development, CDT, chord-bound refinement, emit. See the
/// wrappers above for the per-surface charts. Body unchanged from the
/// original cylinder implementation except for the `DevSurface` chart
/// parameterization (spec `kv6c_partial_revolve_cone_patch.md` §8).
#[allow(clippy::too_many_arguments)]
fn tessellate_developable_patch(
    arena: &BrepArena,
    fid: FaceId,
    n_seg: u32,
    out: &mut RenderMesh,
    ap: [f64; 3],
    a: [f64; 3],
    reversed: bool,
    r_unroll: f64,
    dev: DevSurface,
) -> Result<(), KernelV2Error> {
    use std::f64::consts::PI;
    let fail = |reason: &'static str| KernelV2Error::TessellationFailed { face: fid, reason };

    let face = arena.face(fid)?;
    let sense = if reversed { -1.0 } else { 1.0 };
    // The outward-normal tilt: 0 for cylinders (pure radial), tan α for
    // cones (`n̂ ∝ r̂ − tan α·â`, ⊥ the generator).
    let tan_a = match dev {
        DevSurface::Cylinder { .. } => 0.0,
        DevSurface::Cone { tan_half_angle } => tan_half_angle,
    };
    let w_facet = 2.0 * PI * r_unroll / f64::from(n_seg);
    /// Facet-width fraction for triangles touching a SPUR node (spec
    /// `kv2_cdt_triangulation_core` §6b M3d).
    ///
    /// A spur is the trace of another sheet TANGENT to this face along a
    /// line (C0056: the outer wall of a cylinder whose blind hole touches
    /// it along one generator). Two inscribed renders of internally tangent
    /// cylinders CROSS next to the tangent line unless the outer's first
    /// chord is shorter than the inner's: a chord leaving the shared tangent
    /// line at angular step φ lies `s·φ/2` below the common tangent plane at
    /// tangent distance `s` — on ANY radius — while the surfaces themselves
    /// separate only quadratically, so both renders dip below the tangent
    /// plane and the deeper one is simply the one with the larger step. The
    /// per-face relative sagitta gives every cylinder the SAME angular step,
    /// which makes the two first chords coincide to second order and cross
    /// on higher-order terms (measured: `SelfIntersectingBooleanOutput`,
    /// four penetrations, ~1e-4 deep — real crossings of the render, not of
    /// the B-Rep, whose tangency is exact). Taking this fraction of the
    /// neighbour's step at the spur puts this face's first chord strictly
    /// above the neighbour's (`φ/2 < ψ`); the second chord and beyond are
    /// already far outside the tangent sheet (its gap at azimuth θ is
    /// `R θ² (R−r)/(2r)` against a sag of `R φ²/32`). The neighbour carries
    /// the line as an ordinary boundary (a seam, not a spur) and keeps its
    /// own step, which is what makes the rule ASYMMETRIC and hence
    /// effective. Its step is the facet width only where the line lies on
    /// an azimuth of the sampling grid; elsewhere its first sample off the
    /// line is wherever the grid puts it, and the step is measured
    /// ([`tangent_sheet_step`]). Not a band: an unresolved crossing still
    /// trips the loud self-intersection gate.
    const SPUR_FACET_FRACTION: f64 = 0.5;
    // §4.3.4 inc-0 census (spec `yang_434_output_chord_refinement.md` §3,
    // env-gated `KV2_CHORD_DEPTH_CENSUS`, print-only): per face, the depth of
    // the boundary `LineSegment` chords below this developable surface
    // (`max_chord_sag`, measured at each chord's midpoint against the ideal
    // development) and — after refinement — the materialized split deviation
    // (`max_split_dev`), the thinnest emitted 2D triangle (`min_h2d`), and
    // whether the KV9-F2 fold tripwire fired. Decides the refinement band
    // target and blast radius for the §4.3.4 output-polyline refinement.
    let census_on = std::env::var_os("KV2_CHORD_DEPTH_CENSUS").is_some();
    let mut census_n_chord = 0usize;
    let mut census_max_sag = 0.0f64;

    let mut all_loops = vec![face.outer_loop];
    all_loops.extend(face.inner_loops.iter().copied());

    // ---- shared angular frame (anchored at the first outer vertex) -------
    let theta_h = |p: Point3, e1: [f64; 3], e2: [f64; 3]| -> Result<(f64, f64), KernelV2Error> {
        let d = [p.x() - ap[0], p.y() - ap[1], p.z() - ap[2]];
        let h = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        let r = [d[0] - h * a[0], d[1] - h * a[1], d[2] - h * a[2]];
        let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if !(rl.is_finite() && rl > 0.0) {
            return Err(fail("patch vertex lies on the cylinder axis"));
        }
        let x = r[0] * e1[0] + r[1] * e1[1] + r[2] * e1[2];
        let y = r[0] * e2[0] + r[1] * e2[1] + r[2] * e2[2];
        Ok((y.atan2(x), h))
    };
    let outer_hes = arena.loop_half_edges(face.outer_loop)?;
    if outer_hes.is_empty() {
        return Err(fail("patch with an empty boundary loop"));
    }
    let mut p0 = arena.vertex(arena.half_edge(outer_hes[0])?.origin)?.point;
    if !face.inner_loops.is_empty() {
        // On a holed barrel (`wrapping` non-empty), `yang-rs` may store either
        // a rim or a window in `face.outer_loop` (`s6_outer_loop_by_extent`
        // R0099 strip rule; `boolean_chains::curved_holed_lateral_reentry`
        // customer; Pass 2 classifies loops by winding). Place axis-wrapping
        // loops first in `(x, y, z)` minimum-vertex order and anchor `(e1, e2)`
        // at the `(x, y, z)`-lexicographically smallest vertex across those
        // axis-wrapping loops (all barrel loop vertices are off-axis via
        // `theta_h`; world-frame `(x, y, z)` tie-break) so the unrolled frame
        // and Pass 1.5 host order do not depend on `outer_loop` vs `inner_loops`
        // labelling. Uses `Result` throughout so malformed loops (`len < 2`,
        // on-axis vertex, or `Curve::Circle`) fail loudly with Pass 1's own
        // errors rather than silently falling back.
        let ref_ax = if a[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let td = [
            ref_ax[1] * a[2] - ref_ax[2] * a[1],
            ref_ax[2] * a[0] - ref_ax[0] * a[2],
            ref_ax[0] * a[1] - ref_ax[1] * a[0],
        ];
        let tdl = (td[0] * td[0] + td[1] * td[1] + td[2] * td[2]).sqrt();
        if tdl.is_finite() && tdl > 0.0 {
            let te1 = [td[0] / tdl, td[1] / tdl, td[2] / tdl];
            let te2 = [
                a[1] * te1[2] - a[2] * te1[1],
                a[2] * te1[0] - a[0] * te1[2],
                a[0] * te1[1] - a[1] * te1[0],
            ];
            let cmp_xyz = |u: [f64; 3], v: [f64; 3]| -> std::cmp::Ordering {
                u[0].total_cmp(&v[0])
                    .then_with(|| u[1].total_cmp(&v[1]))
                    .then_with(|| u[2].total_cmp(&v[2]))
            };
            let loop_wrap_and_min =
                |lid: crate::arena::LoopId| -> Result<(bool, Point3), KernelV2Error> {
                    let hes = arena.loop_half_edges(lid)?;
                    if hes.len() < 2 {
                        return Err(fail("patch loop with fewer than 2 edges"));
                    }
                    let mut total = 0.0f64;
                    let mut min_pt: Option<Point3> = None;
                    for &h in &hes {
                        let he = arena.half_edge(h)?;
                        let p = arena.vertex(he.origin)?.point;
                        let q = arena.vertex(arena.half_edge(he.next)?.origin)?.point;
                        let (theta_p, _) = theta_h(p, te1, te2)?;
                        if min_pt.is_none_or(|m| {
                            cmp_xyz([p.x(), p.y(), p.z()], [m.x(), m.y(), m.z()]).is_lt()
                        }) {
                            min_pt = Some(p);
                        }
                        match he.curve {
                            Curve::LineSegment => {
                                let (theta_q, _) = theta_h(q, te1, te2)?;
                                total += crate::geom::wrap_to_pi(theta_q - theta_p);
                            }
                            Curve::Arc { center, normal, .. } => {
                                let Some(sw) = crate::geom::ccw_sweep(
                                    center,
                                    [normal.x, normal.y, normal.z],
                                    p,
                                    q,
                                ) else {
                                    return Err(fail("degenerate patch arc (endpoint not radial)"));
                                };
                                let dir =
                                    if normal.x * a[0] + normal.y * a[1] + normal.z * a[2] > 0.0 {
                                        1.0
                                    } else {
                                        -1.0
                                    };
                                total += dir * sw;
                            }
                            Curve::EllipseArc { .. } => {
                                let samples = ellipse_interior_samples(arena, h, n_seg)?;
                                let mut prev = theta_p;
                                for sp in &samples {
                                    let (ts, _) = theta_h(*sp, te1, te2)?;
                                    total += crate::geom::wrap_to_pi(ts - prev);
                                    prev = ts;
                                }
                                let (tq, _) = theta_h(q, te1, te2)?;
                                total += crate::geom::wrap_to_pi(tq - prev);
                            }
                            Curve::HyperbolaArc { .. } => {
                                let samples = hyperbola_interior_samples(arena, h, n_seg)?;
                                let mut prev = theta_p;
                                for sp in &samples {
                                    let (ts, _) = theta_h(*sp, te1, te2)?;
                                    total += crate::geom::wrap_to_pi(ts - prev);
                                    prev = ts;
                                }
                                let (tq, _) = theta_h(q, te1, te2)?;
                                total += crate::geom::wrap_to_pi(tq - prev);
                            }
                            Curve::SurfacePair { .. } => {
                                let samples = surface_pair_edge_samples(arena, h, n_seg)?;
                                let mut prev = theta_p;
                                for sp in &samples {
                                    let (ts, _) = theta_h(*sp, te1, te2)?;
                                    total += crate::geom::wrap_to_pi(ts - prev);
                                    prev = ts;
                                }
                                let (tq, _) = theta_h(q, te1, te2)?;
                                total += crate::geom::wrap_to_pi(tq - prev);
                            }
                            Curve::Circle { .. } => {
                                return Err(fail(
                                    "full-circle edge inside a partial cylinder patch",
                                ));
                            }
                        }
                    }
                    Ok((
                        total.abs() > PI,
                        min_pt.expect("hes.len() >= 2 checked above"),
                    ))
                };
            let mut info: Vec<(crate::arena::LoopId, bool, Point3)> =
                Vec::with_capacity(all_loops.len());
            for &lid in &all_loops {
                let (wraps, min_pt) = loop_wrap_and_min(lid)?;
                info.push((lid, wraps, min_pt));
            }
            if info.iter().any(|(_, wraps, _)| *wraps) {
                info.sort_by(|x, y| {
                    (!x.1)
                        .cmp(&(!y.1))
                        .then_with(|| {
                            cmp_xyz([x.2.x(), x.2.y(), x.2.z()], [y.2.x(), y.2.y(), y.2.z()])
                        })
                        .then_with(|| x.0 .0.cmp(&y.0 .0))
                });
                all_loops = info.iter().map(|(lid, _, _)| *lid).collect();
                if let Some(best_p0) = info
                    .iter()
                    .filter(|(_, wraps, _)| *wraps)
                    .map(|(_, _, p)| *p)
                    .min_by(|u, v| cmp_xyz([u.x(), u.y(), u.z()], [v.x(), v.y(), v.z()]))
                {
                    p0 = best_p0;
                }
            }
        }
    }
    let d0 = [p0.x() - ap[0], p0.y() - ap[1], p0.z() - ap[2]];
    let h00 = d0[0] * a[0] + d0[1] * a[1] + d0[2] * a[2];
    let r0 = [d0[0] - h00 * a[0], d0[1] - h00 * a[1], d0[2] - h00 * a[2]];
    let r0l = (r0[0] * r0[0] + r0[1] * r0[1] + r0[2] * r0[2]).sqrt();
    if !(r0l.is_finite() && r0l > 0.0) {
        return Err(fail("patch anchor vertex lies on the cylinder axis"));
    }
    let e1 = [r0[0] / r0l, r0[1] / r0l, r0[2] / r0l];
    let e2 = [
        a[1] * e1[2] - a[2] * e1[1],
        a[2] * e1[0] - a[0] * e1[2],
        a[0] * e1[1] - a[1] * e1[0],
    ];
    // (u, v) ← 3D, and 3D ← (u, v) for on-surface points. The on-surface
    // radius at v is the chart's only per-surface difference.
    let unroll_u = |theta: f64| sense * theta * r_unroll;
    let surface_point = |u: f64, v: f64| -> [f64; 3] {
        let theta = sense * u / r_unroll;
        let (s, c) = theta.sin_cos();
        let rr = match dev {
            DevSurface::Cylinder { radius } => radius,
            DevSurface::Cone { tan_half_angle } => v * tan_half_angle,
        };
        [
            ap[0] + v * a[0] + rr * (c * e1[0] + s * e2[0]),
            ap[1] + v * a[1] + rr * (c * e1[1] + s * e2[1]),
            ap[2] + v * a[2] + rr * (c * e1[2] + s * e2[2]),
        ]
    };

    let outward_at = |pos: [f64; 3]| -> Option<[f64; 3]> {
        let d = [pos[0] - ap[0], pos[1] - ap[1], pos[2] - ap[2]];
        let h = d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
        let r = [d[0] - h * a[0], d[1] - h * a[1], d[2] - h * a[2]];
        let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if !(rl.is_finite() && rl > 0.0) {
            return None;
        }
        let raw = [
            r[0] / rl - tan_a * a[0],
            r[1] / rl - tan_a * a[1],
            r[2] / rl - tan_a * a[2],
        ];
        let m = (raw[0] * raw[0] + raw[1] * raw[1] + raw[2] * raw[2]).sqrt();
        Some([sense * raw[0] / m, sense * raw[1] / m, sense * raw[2] / m])
    };
    let iso = IsoDev::new(&dev, r_unroll);

    // TEMP diagnostic (uncommitted): boundary feature-size survey.
    if std::env::var_os("KV2_PATCH_MINLEN_PROBE").is_some() {
        let mut min_edge = f64::INFINITY;
        let mut min_pair = f64::INFINITY;
        let mut all_pts: Vec<[f64; 3]> = Vec::new();
        for &lid in &all_loops {
            if let Ok(hes) = arena.loop_half_edges(lid) {
                for &h in &hes {
                    if let Ok(he) = arena.half_edge(h) {
                        if let (Ok(p), Ok(nx)) = (arena.vertex(he.origin), arena.half_edge(he.next))
                        {
                            if let Ok(q) = arena.vertex(nx.origin) {
                                let d = [
                                    q.point.x() - p.point.x(),
                                    q.point.y() - p.point.y(),
                                    q.point.z() - p.point.z(),
                                ];
                                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                                min_edge = min_edge.min(l);
                                all_pts.push([p.point.x(), p.point.y(), p.point.z()]);
                            }
                        }
                    }
                }
            }
        }
        for i in 0..all_pts.len() {
            for j in (i + 1)..all_pts.len() {
                let d = [
                    all_pts[i][0] - all_pts[j][0],
                    all_pts[i][1] - all_pts[j][1],
                    all_pts[i][2] - all_pts[j][2],
                ];
                let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if l < min_pair {
                    min_pair = l;
                }
            }
        }
        eprintln!(
            "[minlen-probe] face={fid:?} boundary_verts={} min_edge={min_edge:.3e} \
             min_pair={min_pair:.3e}",
            all_pts.len()
        );
    }

    // ---- pass 1: per-loop unrolled chains ---------------------------------
    struct Chain {
        /// (node index, kind of the edge to the NEXT chain entry, cyclic).
        entries: Vec<(usize, PatchEdgeKind)>,
        wrap: i64,
    }
    let mut nodes: Vec<PatchNode> = Vec::new();
    let mut chains: Vec<Chain> = Vec::new();
    // Dev-only ring provenance (env-gated, print-only): which half-edge minted
    // each ORIGIN node. Arc-sample nodes get no entry and print as "sample".
    // Companion to the planar `KV2_RING_PROVENANCE` probe in `sampled_loop_points`.
    // The map is only POPULATED under the env gate, so the production path keeps
    // its allocation profile unchanged.
    let prov_on = std::env::var_os("KV2_RING_PROVENANCE").is_some();
    let mut node_prov: std::collections::HashMap<
        usize,
        (crate::arena::HalfEdgeId, crate::arena::HalfEdgeId),
    > = std::collections::HashMap::new();
    // Planar-neighbor tags per BOUNDARY node (P0008, 2026-09-30): the
    // planar face(s) across the half-edge(s) this node lies on — a loop
    // origin lies on two half-edges, an interior sample on one. Every
    // boundary node of a planar section curve (ellipse / hyperbola / an
    // oblique arc) lies IN the neighbor's plane, so a chart triangle whose
    // three corners share a planar neighbor spans a flat triangle in that
    // plane — it renders the neighbor's sheet, not this surface (zero lift
    // off the neighbor), and coincides with or overlaps the neighbor's own
    // triangles there. The refinement below splits such a triangle on its
    // longest INTERIOR edge (an on-surface midpoint), which is the only
    // edge that can carry lift. Nodes minted by interior splits carry no
    // tag; a boundary sub-edge split inherits the tags common to its ends.
    //
    // P0034 (2026-10-11): the neighbor need not be PLANAR. Two faces meeting
    // along a shared curved edge at a small dihedral angle — a cylinder ×
    // cylinder pair edge near its near-tangent pinch, 8.6° there — both
    // ear-clip a concave dip of that curve with the SAME two diagonals over
    // the SAME twin-canonical samples, and a triangle with all three
    // corners on the shared curve is the same flat triangle whichever
    // surface claims it: the thin wedge between the surfaces (1.7e-7 at
    // the dip, below the render sagitta) renders as two coincident
    // opposite triangles and the mesh is non-manifold on their shared
    // diagonals (measured: two render edges with four incident triangles).
    // The criterion is the same: an interior chart edge whose two ends lie
    // on ONE neighbor's boundary is split at its on-surface midpoint, and
    // the lift is visible exactly when the chord sags below THIS surface —
    // which gives the two faces two distinct interior nodes, one on each
    // surface. So the tag is the twin face itself, whatever its surface;
    // a seam's twin (this face) carries no tag.
    let mut node_nbr: std::collections::HashMap<usize, [Option<FaceId>; 2]> =
        std::collections::HashMap::new();
    let twin_face = |h: crate::arena::HalfEdgeId| -> Result<Option<FaceId>, KernelV2Error> {
        let tw = arena.half_edge(arena.half_edge(h)?.twin)?;
        let f = arena.loop_(tw.loop_id)?.face;
        Ok((f != fid).then_some(f))
    };
    for &lid in &all_loops {
        let hes = arena.loop_half_edges(lid)?;
        // N76: a developable patch bounded by exactly TWO edges on DISTINCT
        // curves, meeting at two vertices, is a genuine LENS and bounds a real
        // area — P0017's cone sliver (rim `Arc` + cyl×cone `SurfacePair`) after
        // the output spur normalization. `from_yang_brep`'s `lens_bigon` arm is
        // the gate that admits it, and it still refuses a SAME-curve bigon (and
        // anything with a `Seg`), which is the zero-area form this guard was
        // written for. The ring itself is not two points: N71's canonical chart
        // polygon carries both curves' interior samples. One edge (or none)
        // still cannot bound an area and stays loud.
        if hes.len() < 2 {
            return Err(fail("patch loop with fewer than 2 edges"));
        }
        let mut entries: Vec<(usize, PatchEdgeKind)> = Vec::new();
        let mut u_cur = f64::NAN;
        let mut total_theta = 0.0f64;
        for (i, &h) in hes.iter().enumerate() {
            let he = arena.half_edge(h)?;
            let p = arena.vertex(he.origin)?.point;
            let q = arena.vertex(arena.half_edge(he.next)?.origin)?.point;
            let (theta_p, hp) = theta_h(p, e1, e2)?;
            if i == 0 {
                u_cur = unroll_u(theta_p);
            }
            let nbr_here = twin_face(h)?;
            let nbr_prev = twin_face(hes[(i + hes.len() - 1) % hes.len()])?;
            // Dev-only chain probe: per-half-edge curve kind + endpoints for
            // one face id — names WHICH boundary curve minted a fold's deep
            // ArcSample layer (Arc gets conforming inserts; the conic arms
            // do not).
            if std::env::var("KV2_PATCH_CHAIN_PROBE").is_ok_and(|v| v == format!("{}", fid.0)) {
                let kind = match &he.curve {
                    Curve::LineSegment => "LineSegment",
                    Curve::Arc { .. } => "Arc",
                    Curve::Circle { .. } => "Circle",
                    Curve::EllipseArc { .. } => "EllipseArc",
                    Curve::HyperbolaArc { .. } => "HyperbolaArc",
                    Curve::SurfacePair { .. } => "SurfacePair",
                };
                eprintln!(
                    "[chain-probe] face={} loop={lid:?} i={i} h={h:?} kind={kind} n0={} \
                     p=({:.9e},{:.9e},{:.9e}) q=({:.9e},{:.9e},{:.9e})",
                    fid.0,
                    nodes.len(),
                    p.x(),
                    p.y(),
                    p.z(),
                    q.x(),
                    q.y(),
                    q.z()
                );
                if let Curve::SurfacePair { a, b } = &he.curve {
                    eprintln!("[chain-probe]   spair a={a:?}");
                    eprintln!("[chain-probe]   spair b={b:?}");
                }
                // The twin's owner: which face sits across this boundary edge
                // (N76 — a loop that double-covers one curve has the SAME
                // twin owner on both of its uses).
                if let Ok(tw) = arena.half_edge(he.twin) {
                    let tf = arena.loop_(tw.loop_id).map(|l| l.face).ok();
                    let ts = tf
                        .and_then(|f| arena.face(f).ok())
                        .map(|f| match f.surface {
                            Some(Surface::Plane(_)) => "Plane",
                            Some(Surface::Cylinder { .. }) => "Cylinder",
                            Some(Surface::Cone { .. }) => "Cone",
                            Some(Surface::Sphere { .. }) => "Sphere",
                            Some(Surface::Torus { .. }) => "Torus",
                            _ => "other/none",
                        });
                    eprintln!(
                        "[chain-probe]   twin={:?} twin_loop={:?} twin_face={tf:?} \
                         twin_surface={ts:?}",
                        he.twin, tw.loop_id,
                    );
                }
                if let Curve::HyperbolaArc { .. } = &he.curve {
                    eprintln!("[chain-probe]   hyp {:?}", he.curve);
                }
                if let Curve::Arc {
                    center,
                    normal,
                    radius,
                } = &he.curve
                {
                    eprintln!(
                        "[chain-probe]   arc center=({:.9e},{:.9e},{:.9e}) \
                         normal=({:.9e},{:.9e},{:.9e}) radius={radius:.9e} \
                         face_axis=({:.9e},{:.9e},{:.9e}) face_apex=({:.9e},{:.9e},{:.9e})",
                        center.x(),
                        center.y(),
                        center.z(),
                        normal.x,
                        normal.y,
                        normal.z,
                        a[0],
                        a[1],
                        a[2],
                        ap[0],
                        ap[1],
                        ap[2]
                    );
                }
            }
            let origin_node = nodes.len();
            nodes.push(PatchNode {
                p2: Point2::new(u_cur, hp),
                pos: [p.x(), p.y(), p.z()],
            });
            if prov_on {
                node_prov.insert(origin_node, (h, he.twin));
            }
            if nbr_here.is_some() || nbr_prev.is_some() {
                node_nbr.insert(origin_node, [nbr_here, nbr_prev]);
            }
            // Interior samples of this half-edge lie on its curve — in the
            // plane of `nbr_here` when that neighbor is planar.
            let sample_tag = |idx: usize,
                              node_nbr: &mut std::collections::HashMap<
                usize,
                [Option<FaceId>; 2],
            >| {
                if nbr_here.is_some() {
                    node_nbr.insert(idx, [nbr_here, None]);
                }
            };
            match he.curve {
                Curve::LineSegment => {
                    let (theta_q, hq) = theta_h(q, e1, e2)?;
                    let delta = crate::geom::wrap_to_pi(theta_q - theta_p);
                    entries.push((origin_node, PatchEdgeKind::Chord));
                    if census_on {
                        // Chord depth at the midpoint: 3D lerp vs the ideal
                        // development at the averaged work coords — exactly
                        // the deviation a future Chord split there would keep.
                        let u_mid = u_cur + sense * delta * r_unroll / 2.0;
                        let h_mid = (hp + hq) / 2.0;
                        let ideal = surface_point(u_mid, h_mid);
                        let mid = [
                            (p.x() + q.x()) / 2.0,
                            (p.y() + q.y()) / 2.0,
                            (p.z() + q.z()) / 2.0,
                        ];
                        let sag = ((mid[0] - ideal[0]).powi(2)
                            + (mid[1] - ideal[1]).powi(2)
                            + (mid[2] - ideal[2]).powi(2))
                        .sqrt();
                        census_n_chord += 1;
                        census_max_sag = census_max_sag.max(sag);
                    }
                    u_cur += sense * delta * r_unroll;
                    total_theta += delta;
                }
                Curve::Arc {
                    center,
                    normal,
                    radius: _,
                } => {
                    let n_arr = [normal.x, normal.y, normal.z];
                    let Some(sweep) = crate::geom::ccw_sweep(center, n_arr, p, q) else {
                        return Err(fail("degenerate patch arc (endpoint not radial)"));
                    };
                    let dir = if normal.x * a[0] + normal.y * a[1] + normal.z * a[2] > 0.0 {
                        1.0
                    } else {
                        -1.0
                    };
                    let samples = arc_interior_samples_frac(arena, h, n_seg)?;
                    entries.push((origin_node, PatchEdgeKind::ArcSample));
                    for (frac, sp) in &samples {
                        let su = u_cur + sense * dir * sweep * frac * r_unroll;
                        let (_, sh) = theta_h(*sp, e1, e2)?;
                        entries.push((nodes.len(), PatchEdgeKind::ArcSample));
                        sample_tag(nodes.len(), &mut node_nbr);
                        nodes.push(PatchNode {
                            p2: Point2::new(su, sh),
                            pos: [sp.x(), sp.y(), sp.z()],
                        });
                    }
                    u_cur += sense * dir * sweep * r_unroll;
                    total_theta += dir * sweep;
                }
                Curve::EllipseArc { .. } => {
                    // Oblique-section arc: per-sample wrapped-Δθ walk (the
                    // SurfacePair/HyperbolaArc mechanism) — each sample's
                    // azimuth is derived from its POSITION, never from its
                    // index. A uniform-fraction shortcut existed here for
                    // cylinders (Δθ = s_w·Δt with uniform-in-parameter
                    // samples); inc-8's sag-bound ellipse sampling is
                    // NON-uniform in parameter, so the shortcut's premise
                    // is gone and it scrambled the chart (fold tripwire,
                    // `ellipse_bounded_tunnel_reentry`). The walk is
                    // kind-agnostic and was already the cone-section path
                    // (KV16). Samples are grid-step dense, far below the
                    // wrap_to_pi ambiguity at π.
                    let samples = ellipse_interior_samples(arena, h, n_seg)?;
                    let mut theta_prev = theta_p;
                    entries.push((origin_node, PatchEdgeKind::ArcSample));
                    for sp in &samples {
                        let (theta_s, sh) = theta_h(*sp, e1, e2)?;
                        let delta = crate::geom::wrap_to_pi(theta_s - theta_prev);
                        u_cur += sense * delta * r_unroll;
                        total_theta += delta;
                        theta_prev = theta_s;
                        entries.push((nodes.len(), PatchEdgeKind::ArcSample));
                        sample_tag(nodes.len(), &mut node_nbr);
                        nodes.push(PatchNode {
                            p2: Point2::new(u_cur, sh),
                            pos: [sp.x(), sp.y(), sp.z()],
                        });
                    }
                    let (theta_q, _) = theta_h(q, e1, e2)?;
                    let delta = crate::geom::wrap_to_pi(theta_q - theta_prev);
                    u_cur += sense * delta * r_unroll;
                    total_theta += delta;
                }
                Curve::Circle { .. } => {
                    return Err(fail("full-circle edge inside a partial cylinder patch"))
                }
                // KV16: hyperbola-arc boundary piece (the axis-steep
                // plane∩cone section). Same mechanism as the SurfacePair
                // arm below: each closed-form sample advances the unroll
                // azimuth by its own small wrapped Δθ (samples are sag-bound
                // dense, every step far below π; the hyperbola's azimuth
                // advance is non-uniform in its parameter, so the
                // uniform-fraction shortcut of the circle/ellipse arms does
                // not apply).
                Curve::HyperbolaArc { .. } => {
                    let samples = hyperbola_interior_samples(arena, h, n_seg)?;
                    let mut theta_prev = theta_p;
                    entries.push((origin_node, PatchEdgeKind::ArcSample));
                    for sp in &samples {
                        let (theta_s, sh) = theta_h(*sp, e1, e2)?;
                        let delta = crate::geom::wrap_to_pi(theta_s - theta_prev);
                        u_cur += sense * delta * r_unroll;
                        total_theta += delta;
                        theta_prev = theta_s;
                        entries.push((nodes.len(), PatchEdgeKind::ArcSample));
                        sample_tag(nodes.len(), &mut node_nbr);
                        nodes.push(PatchNode {
                            p2: Point2::new(u_cur, sh),
                            pos: [sp.x(), sp.y(), sp.z()],
                        });
                    }
                    let (theta_q, _) = theta_h(q, e1, e2)?;
                    let delta = crate::geom::wrap_to_pi(theta_q - theta_prev);
                    u_cur += sense * delta * r_unroll;
                    total_theta += delta;
                }
                // M5: quartic boundary piece. Each certified sample advances
                // the unroll azimuth by its own small wrapped Δθ (samples
                // are chord-bound dense — every step is far below π, so
                // `wrap_to_pi` is unambiguous; the uniform-fraction shortcut
                // of the arc arms does not apply because the quartic's
                // azimuth advance is non-uniform in arc length).
                Curve::SurfacePair { .. } => {
                    let samples = surface_pair_edge_samples(arena, h, n_seg)?;
                    let mut theta_prev = theta_p;
                    entries.push((origin_node, PatchEdgeKind::ArcSample));
                    for sp in &samples {
                        let (theta_s, sh) = theta_h(*sp, e1, e2)?;
                        let delta = crate::geom::wrap_to_pi(theta_s - theta_prev);
                        u_cur += sense * delta * r_unroll;
                        total_theta += delta;
                        theta_prev = theta_s;
                        entries.push((nodes.len(), PatchEdgeKind::ArcSample));
                        sample_tag(nodes.len(), &mut node_nbr);
                        nodes.push(PatchNode {
                            p2: Point2::new(u_cur, sh),
                            pos: [sp.x(), sp.y(), sp.z()],
                        });
                    }
                    let (theta_q, _) = theta_h(q, e1, e2)?;
                    let delta = crate::geom::wrap_to_pi(theta_q - theta_prev);
                    u_cur += sense * delta * r_unroll;
                    total_theta += delta;
                }
            }
        }
        let wraps_f = total_theta / (2.0 * PI);
        let wraps = wraps_f.round();
        if (wraps_f - wraps).abs() > 1e-3 || wraps.abs() > 1.0 {
            return Err(fail("patch loop's net axis winding is not a valid integer"));
        }
        // Mirror the wrap into the (sense-applied) unrolled frame.
        if std::env::var_os("KV2_PATCH_PASS_PROBE").is_some() {
            let us: Vec<f64> = entries.iter().map(|(n, _)| nodes[*n].p2.x()).collect();
            let (umin, umax) = us
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), &u| {
                    (lo.min(u), hi.max(u))
                });
            eprintln!(
                "[pass-probe] face={fid:?} loop: entries={} total_theta={total_theta:.6} \
                 wraps={wraps} u_extent=[{umin:.6},{umax:.6}] w_facet={w_facet:.6}",
                entries.len()
            );
        }
        chains.push(Chain {
            entries,
            wrap: (sense * wraps) as i64,
        });
    }

    // ---- pass 2: assemble one simple polygon + holes ----------------------
    let span = 2.0 * PI * r_unroll; // |u| span of one full wrap (sense-free)

    // ---- pass 1.5: canonicalize shared boundary vertices across chains ----
    // (#188 inc-4, spec `yang_188_f0082_j3_envelope_selection.md` §10.6.)
    // A B-Rep vertex visited by TWO loops of this face — a pinched ring,
    // e.g. a notch hole touching the outer at one vertex — is minted once
    // per loop walk, and each walk accumulates its unroll azimuth `u`
    // independently: the copies land a few ulps apart (accumulation
    // rounding), or a full span apart (the later walk's atan2 anchor picks
    // the (−π, π] branch while the earlier walk accumulated past the cut).
    // The flood-fill CDT admits a vertex-touching hole ONLY by bitwise
    // coincidence (spec `kv2_cdt_triangulation_core` §6b M3b weld), so all
    // copies of one vertex must present ONE bit pattern. Identity is exact
    // — same 3D position bits — never a distance band (P9).
    //
    // Per chain: the FIRST entry matching an earlier chain's vertex fixes
    // the chain's window offset k = round(Δu/span); the whole chain is
    // translated RIGIDLY by −k·span (a pinned hole is congruent to its
    // host's frame), every matched entry is re-pointed to the earlier node
    // (bit-equal by construction), and any second match must agree on k —
    // a pinch spanning inconsistent seam windows is out of scope, loudly.
    // Wrap chains are never translated (their absolute window anchors the
    // seam cut): a wrap chain matching at k ≠ 0 is equally out of scope.
    //
    // A SAME-chain match a whole window apart is not a pinch at all: it is a
    // SEAM DUPLICATE — one loop cut open along a seam visits the seam's end
    // vertex on both sides of the cut, a span apart by construction, and the
    // two copies must stay distinct nodes at distinct 2D positions (the CDT
    // accepts them as such; spec §6b M3d, C0056's hole-wall cylinder whose
    // seam is the tangent line it shares with the outer wall). Skip those;
    // a same-chain match at k = 0 is a genuine in-loop pinch (spur or lobe)
    // and canonicalizes like any other.
    {
        let mut canon_of: std::collections::BTreeMap<(u64, u64, u64), (usize, usize)> =
            std::collections::BTreeMap::new();
        for (ci, c) in chains.iter_mut().enumerate() {
            let mut anchored = false;
            for i in 0..c.entries.len() {
                let e = c.entries[i].0;
                let p = nodes[e].pos;
                let key = (p[0].to_bits(), p[1].to_bits(), p[2].to_bits());
                let Some(&(c0, n0)) = canon_of.get(&key) else {
                    canon_of.insert(key, (ci, e));
                    continue;
                };
                if n0 == e {
                    continue;
                }
                let k = ((nodes[e].p2.x() - nodes[n0].p2.x()) / span).round();
                if k != 0.0 && c0 == ci {
                    continue; // seam duplicate of this very loop
                }
                if k != 0.0 {
                    if anchored || c.wrap != 0 {
                        return Err(fail("pinched loop spans inconsistent seam windows"));
                    }
                    // Rigid translate into the host's window; the matched
                    // entry is then re-seated exactly by the re-point below.
                    for j in 0..c.entries.len() {
                        let nj = c.entries[j].0;
                        let pj = nodes[nj].p2;
                        nodes[nj].p2 = Point2::new(pj.x() - k * span, pj.y());
                    }
                }
                anchored = true;
                c.entries[i].0 = n0;
            }
        }
    }
    // Nodes referenced by MORE than one chain (possible only through the
    // merge above). A chain sharing a node with another is frame-LOCKED to
    // it: shifting one by k·span would tear the shared vertex, so the
    // mid-window shifts below skip pinned chains (a pinned hole is already
    // in its host's window through the shared node).
    let shared_nodes: std::collections::BTreeSet<usize> = {
        let mut seen = std::collections::BTreeSet::new();
        let mut shared = std::collections::BTreeSet::new();
        for c in &chains {
            for n in c
                .entries
                .iter()
                .map(|&(n, _)| n)
                .collect::<std::collections::BTreeSet<usize>>()
            {
                if !seen.insert(n) {
                    shared.insert(n);
                }
            }
        }
        shared
    };
    let is_pinned =
        |c: &Chain| -> bool { c.entries.iter().any(|&(n, _)| shared_nodes.contains(&n)) };

    fn mid_u(c: &Chain, nodes: &[PatchNode]) -> f64 {
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for &(n, _) in &c.entries {
            let u = nodes[n].p2.x();
            lo = lo.min(u);
            hi = hi.max(u);
        }
        (lo + hi) / 2.0
    }

    let wrapping: Vec<usize> = (0..chains.len()).filter(|&i| chains[i].wrap != 0).collect();
    // Boundary-edge registry for refinement (node-index pairs, unordered).
    let mut boundary: std::collections::BTreeMap<(usize, usize), PatchEdgeKind> =
        std::collections::BTreeMap::new();
    let register_chain =
        |c: &Chain, boundary: &mut std::collections::BTreeMap<(usize, usize), PatchEdgeKind>| {
            let m = c.entries.len();
            for i in 0..m {
                let (n0, kind) = c.entries[i];
                let (n1, _) = c.entries[(i + 1) % m];
                let key = (n0.min(n1), n0.max(n1));
                boundary.insert(key, kind);
            }
        };

    // Shift a chain's u coordinates by k·span (re-pointing its nodes).
    let shift_chain = |c: &Chain, k: f64, nodes: &mut Vec<PatchNode>| {
        if k == 0.0 {
            return;
        }
        for &(n, _) in &c.entries {
            let p = nodes[n].p2;
            nodes[n].p2 = Point2::new(p.x() + k * span, p.y());
        }
    };

    let (poly, holes): (Vec<Node>, Vec<Vec<Node>>);
    match wrapping.len() {
        0 => {
            // Bounded patch: outer = the unique CCW loop (validated).
            let shoelace2 = |c: &Chain| -> f64 {
                let m = c.entries.len();
                let mut s = 0.0;
                for i in 0..m {
                    let p = nodes[c.entries[i].0].p2;
                    let q = nodes[c.entries[(i + 1) % m].0].p2;
                    s += p.x() * q.y() - q.x() * p.y();
                }
                s
            };
            let Some(outer_idx) = (0..chains.len()).find(|&i| shoelace2(&chains[i]) > 0.0) else {
                return Err(fail("bounded patch has no CCW loop in the unrolled frame"));
            };
            let outer_mid = mid_u(&chains[outer_idx], &nodes);
            for (i, c) in chains.iter().enumerate() {
                if i != outer_idx && !is_pinned(c) {
                    let k = ((outer_mid - mid_u(c, &nodes)) / span).round();
                    shift_chain(c, k, &mut nodes);
                }
            }
            for c in &chains {
                register_chain(c, &mut boundary);
            }
            poly = chains[outer_idx]
                .entries
                .iter()
                .map(|&(n, _)| Node {
                    p2: nodes[n].p2,
                    vid: n as u32,
                })
                .collect();
            holes = (0..chains.len())
                .filter(|&i| i != outer_idx)
                .map(|i| {
                    chains[i]
                        .entries
                        .iter()
                        .map(|&(n, _)| Node {
                            p2: nodes[n].p2,
                            vid: n as u32,
                        })
                        .collect()
                })
                .collect();
        }
        2 => {
            // Barrel segment: cut the two wrapping loops open along a seam
            // bridge pair (universal cover).
            let (ci_p, ci_m) = if chains[wrapping[0]].wrap > 0 {
                (wrapping[0], wrapping[1])
            } else {
                (wrapping[1], wrapping[0])
            };
            if chains[ci_p].wrap + chains[ci_m].wrap != 0 {
                return Err(fail("patch wrapping loops do not wind oppositely"));
            }
            // Place windows near the +wrap loop's span first (they are
            // re-checked by bridge validity below).
            let pmid = mid_u(&chains[ci_p], &nodes);
            for (i, c) in chains.iter().enumerate() {
                if i != ci_p && i != ci_m && c.wrap == 0 && !is_pinned(c) {
                    let k = ((pmid - mid_u(c, &nodes)) / span).round();
                    shift_chain(c, k, &mut nodes);
                }
            }
            for c in &chains {
                register_chain(c, &mut boundary);
            }

            // Candidate anchors: x over the +wrap chain's nodes; y = the
            // u-closest node of the −wrap chain (mod span).
            let pe = &chains[ci_p].entries;
            let me = &chains[ci_m].entries;
            type BuiltRing = (Vec<Node>, Vec<(usize, usize)>);
            let mut built: Option<BuiltRing> = None;
            'anchors: for xi in 0..pe.len() {
                let xu = nodes[pe[xi].0].p2.x();
                // y: minimize |principal Δu|.
                let mut best: Option<(usize, f64)> = None;
                for (yi, &(yn, _)) in me.iter().enumerate() {
                    let du = nodes[yn].p2.x() - xu;
                    let dpr = du - (du / span).round() * span;
                    if best.map(|(_, b)| dpr.abs() < b.abs()).unwrap_or(true) {
                        best = Some((yi, dpr));
                    }
                }
                let Some((yi, dpr)) = best else {
                    continue;
                };
                // Rotated + unwrapped polygon: x..x'(+span), bridge to
                // y'(x'+dpr), M walked from y (REVERSED in u: its wrap is
                // −1, so walking its stored order decreases u), back to y,
                // bridge to x.
                let mut ring: Vec<Node> = Vec::new();
                let m = pe.len();
                let base_x = nodes[pe[xi].0].p2.x();
                for j in 0..=m {
                    let (n, _) = pe[(xi + j) % m];
                    let mut u = nodes[n].p2.x();
                    if j > 0 && (xi + j) >= m {
                        u += span; // continued past the wrap
                    }
                    if j == m {
                        u = base_x + span; // the closing duplicate x'
                    }
                    ring.push(Node {
                        p2: Point2::new(u, nodes[n].p2.y()),
                        vid: n as u32,
                    });
                }
                let mm = me.len();
                let y_target = base_x + span + dpr;
                let y_base = nodes[me[yi].0].p2.x();
                for j in 0..=mm {
                    let (n, _) = me[(yi + j) % mm];
                    let mut u = nodes[n].p2.x();
                    if j > 0 && (yi + j) >= mm {
                        u += f64::from(chains[ci_m].wrap as i32) * span; // −span past the wrap
                    }
                    if j == mm {
                        u = y_base + f64::from(chains[ci_m].wrap as i32) * span;
                    }
                    ring.push(Node {
                        p2: Point2::new(u - y_base + y_target, nodes[n].p2.y()),
                        vid: n as u32,
                    });
                }
                // Bridge edges: (x' → y) at the right seam and (y_end → x)
                // at the left; check both against every boundary edge.
                let bridge_pairs = [
                    (ring[m].p2, ring[m + 1].p2),
                    (ring[m + 1 + mm].p2, ring[0].p2),
                ];
                // Hole chains must be tested (and later placed) at their
                // image INSIDE this candidate ring's window [base_x,
                // base_x+span): the pre-pass mid-window shift centered them
                // near the +wrap chain's MIDPOINT, but the assembled ring is
                // anchored at the CHOSEN bridge azimuth — a hole left at a
                // ±span image of its in-ring position is outside the outer
                // polygon, the flood-fill CDT ignores it, and the corridor
                // over its territory is silently FILLED (measured:
                // `curved_output_reentry_through_boss`, a slot window on a
                // recovered boss whose bridge anchor landed right of the
                // hole after the §4.4.2 restoration shortened the rim
                // chains; the selfx gate caught the filled notch). Pinned
                // chains are frame-locked to the ring and never shifted.
                let hole_window_k = |c: &Chain, base_x: f64| -> f64 {
                    ((base_x + span / 2.0 - mid_u(c, &nodes)) / span).round()
                };
                // P0035 (2026-10-12): a seam bridge is a cut through the
                // face INTERIOR, and the corridor it opens must be wide
                // enough for the render channel to represent. The first
                // outer vertex sat at the bottom of a boundary GENERATOR
                // (the +X cap's line on a boss through a slab), so the
                // left bridge ran down that generator's supporting line
                // while the boundary edge ran back up it, the two
                // separated only by the generator top's accumulated-u
                // roundoff (5e-20 against a 6.9e-10 floor). The exact
                // crossing predicate below cannot see a corridor that is
                // open by one ulp: the ring was weakly simple, the CDT
                // tiled the corridor with ears whose three corners all lie
                // on one 3D generator, and the emit gate STOPped them as
                // "collapsed at render precision". A bridge that passes a
                // boundary node closer than the emit gate's own f32 floor
                // (`render_height_floor`, no new constant) is rejected
                // here, so the anchor moves to the generator's top and the
                // cut leaves the boundary at a visible angle. Nodes that
                // ARE the bridge's endpoints (by exact p2 equality, as
                // `bridge_blocked_by` keys them) do not count.
                let seam_floor = render_height_floor(nodes.iter().map(|n| &n.pos));
                let within_floor = |n: Point2, p: Point2, q: Point2| -> bool {
                    if n == p || n == q {
                        return false;
                    }
                    let (dx, dy) = (q.x() - p.x(), q.y() - p.y());
                    let l2 = dx * dx + dy * dy;
                    if !l2.is_finite() || l2 <= 0.0 {
                        return false;
                    }
                    let t = (((n.x() - p.x()) * dx + (n.y() - p.y()) * dy) / l2).clamp(0.0, 1.0);
                    let (cx, cy) = (p.x() + t * dx - n.x(), p.y() + t * dy - n.y());
                    (cx * cx + cy * cy).sqrt() < seam_floor
                };
                let blocked = |p: Point2, q: Point2, base_x: f64| -> bool {
                    let mut edges_iter: Vec<(Point2, Point2)> = Vec::new();
                    let rl = ring.len();
                    for i in 0..rl {
                        // The two seam-bridge edges themselves (at indices m
                        // and m+1+mm) are the candidates under test — they
                        // must not self-block.
                        if i == m || i == m + 1 + mm {
                            continue;
                        }
                        edges_iter.push((ring[i].p2, ring[(i + 1) % rl].p2));
                    }
                    for (ci, c) in chains.iter().enumerate() {
                        if ci == ci_p || ci == ci_m {
                            continue;
                        }
                        let k = if is_pinned(c) {
                            0.0
                        } else {
                            hole_window_k(c, base_x)
                        };
                        let cm = c.entries.len();
                        for i in 0..cm {
                            let a2 = nodes[c.entries[i].0].p2;
                            let b2 = nodes[c.entries[(i + 1) % cm].0].p2;
                            edges_iter.push((
                                Point2::new(a2.x() + k * span, a2.y()),
                                Point2::new(b2.x() + k * span, b2.y()),
                            ));
                        }
                    }
                    edges_iter.into_iter().any(|(ea, eb)| {
                        exact2d::bridge_blocked_by(p, q, ea, eb)
                            || within_floor(ea, p, q)
                            || within_floor(eb, p, q)
                    })
                };
                if bridge_pairs
                    .iter()
                    .any(|&(p, q)| p == q || blocked(p, q, base_x))
                {
                    continue 'anchors;
                }
                // Accepted: place every un-pinned hole chain at its image
                // inside THIS ring's window (rigid k·span shift — the same
                // image `blocked` just validated against).
                let shifts: Vec<(usize, f64)> = chains
                    .iter()
                    .enumerate()
                    .filter(|&(ci, c)| ci != ci_p && ci != ci_m && !is_pinned(c))
                    .map(|(ci, c)| (ci, hole_window_k(c, base_x)))
                    .collect();
                for (ci, k) in shifts {
                    shift_chain(&chains[ci], k, &mut nodes);
                }
                // Register the bridge edges (Chord kind) for refinement.
                let xs = pe[xi].0;
                let ys = me[yi].0;
                if std::env::var_os("KV2_PATCH_PASS_PROBE").is_some() {
                    eprintln!(
                        "[pass-probe] face={fid:?} seam anchor xi={xi} x=node{xs} y=node{ys} \
                         dpr={dpr:.3e} floor={seam_floor:.3e} right=({:.6e},{:.6e})->({:.6e},{:.6e}) \
                         left=({:.6e},{:.6e})->({:.6e},{:.6e})",
                        bridge_pairs[0].0.x(),
                        bridge_pairs[0].0.y(),
                        bridge_pairs[0].1.x(),
                        bridge_pairs[0].1.y(),
                        bridge_pairs[1].0.x(),
                        bridge_pairs[1].0.y(),
                        bridge_pairs[1].1.x(),
                        bridge_pairs[1].1.y(),
                    );
                }
                let b1 = (xs.min(ys), xs.max(ys));
                built = Some((ring, vec![b1]));
                break;
            }
            let Some((ring, bridges)) = built else {
                return Err(fail(
                    "no unblocked seam bridge for the wrapping patch loops",
                ));
            };
            for key in bridges {
                boundary.insert(key, PatchEdgeKind::Chord);
            }
            poly = ring;
            let mut holes_v: Vec<Vec<Node>> = (0..chains.len())
                .filter(|&i| i != ci_p && i != ci_m)
                .map(|i| {
                    chains[i]
                        .entries
                        .iter()
                        .map(|&(n, _)| Node {
                            p2: nodes[n].p2,
                            vid: n as u32,
                        })
                        .collect()
                })
                .collect();
            // A hole pinned to the outer ring (shared node — pass 1.5) must
            // present its shared vertices at the ring copy's EXACT cut-frame
            // p2: the CDT weld needs bit equality, and the ring assembly
            // above may have moved the copy (±span past the wrap, or the
            // −wrap chain's seam re-anchor). The rest of the hole translates
            // rigidly by the first shared vertex's Δu so the hole stays
            // congruent. A hole with no ring-shared node is untouched.
            for hole in &mut holes_v {
                let ring_copy = |vid: u32, near_u: f64| -> Option<Point2> {
                    poly.iter()
                        .filter(|rn| rn.vid == vid)
                        .map(|rn| rn.p2)
                        .min_by(|a, b| (a.x() - near_u).abs().total_cmp(&(b.x() - near_u).abs()))
                };
                let Some(du) = hole
                    .iter()
                    .find_map(|hn| ring_copy(hn.vid, hn.p2.x()).map(|rp| rp.x() - hn.p2.x()))
                else {
                    continue;
                };
                for hn in hole.iter_mut() {
                    match ring_copy(hn.vid, hn.p2.x()) {
                        Some(rp) => hn.p2 = rp,
                        None => hn.p2 = Point2::new(hn.p2.x() + du, hn.p2.y()),
                    }
                }
            }
            holes = holes_v;
        }
        _ => return Err(fail("patch must have exactly 0 or 2 axis-wrapping loops")),
    }

    // ---- pass 3: constrained-Delaunay triangulation -----------------------
    // (spec kv2_cdt_triangulation_core §3, branches C1–C4; §6b M1/M2/M3). The
    // greedy exact ear-clip + f64 flip minted sub-f32 slivers from healthy
    // boundaries: the flip's plain-f64 incircle is catastrophically
    // ill-conditioned exactly on slivers, so it could not remove them and LEPP
    // then propagated them into dozens of B2 twins. `triangulate_ring` runs the
    // flood-fill CDT (M2, topological interior classification) + the M1
    // grid-degeneracy flip pass, so if any triangulation avoids the sliver, the
    // CDT avoids it and the flip pass repairs the residual grid-flat wedges.
    // Hole loops are passed NATIVELY (no bridge corridors — corridor-doubled
    // vertices would be rejected by the CDT as coincident).
    //
    // Register every outer-ring adjacency (covers the no-hole case and the
    // seam duplicates); hole adjacencies were registered by `register_chain`
    // above. Kinds set earlier (arc samples, seam bridges) survive `or_insert`.
    {
        let m = poly.len();
        for i in 0..m {
            let (a_id, b_id) = (poly[i].vid as usize, poly[(i + 1) % m].vid as usize);
            if a_id == b_id {
                continue;
            }
            let key = (a_id.min(b_id), a_id.max(b_id));
            boundary.entry(key).or_insert(PatchEdgeKind::Chord);
        }
    }

    // CDT vertex pool: the outer ring's per-ring Point2 (CUT frame — carrying
    // the seam-shifted u values and duplicate node ids at DISTINCT 2D
    // positions, which the CDT accepts), then each hole loop's Point2. Each
    // pool index keeps its original node-table id so the refinement and emit
    // keys below stay in node-id space.
    let mut pool_p2: Vec<Point2> = Vec::with_capacity(poly.len());
    let mut pool_node: Vec<usize> = Vec::with_capacity(poly.len());
    let mut outer_cdt: Vec<u32> = Vec::with_capacity(poly.len());
    for nd in &poly {
        outer_cdt.push(pool_p2.len() as u32);
        pool_p2.push(nd.p2);
        pool_node.push(nd.vid as usize);
    }
    let holes_cdt: Vec<Vec<u32>> = holes
        .iter()
        .map(|hole| {
            hole.iter()
                .map(|nd| {
                    let idx = pool_p2.len() as u32;
                    pool_p2.push(nd.p2);
                    pool_node.push(nd.vid as usize);
                    idx
                })
                .collect()
        })
        .collect();
    // 3D positions per pool index (for the M1 grid-degeneracy flip pass).
    let mut pool_p3: Vec<[f64; 3]> = pool_node.iter().map(|&nd| nodes[nd].pos).collect();
    // Branch C4: any CDT rejection (coincident verts / crossing constraints /
    // zero area) is a loud typed failure — never a fallback (P9). The M1
    // grid-degeneracy flip pass (spec §6b) runs BEFORE pass 4 refinement.
    if prov_on {
        for (i, nd) in poly.iter().enumerate() {
            let nid = nd.vid as usize;
            let (he_s, tw_s, ck) = match node_prov.get(&nid) {
                Some((h, t)) => (
                    format!("{h:?}"),
                    format!("{t:?}"),
                    arena.half_edge(*h).map_or("?", |he| match he.curve {
                        Curve::LineSegment => "Line",
                        Curve::SurfacePair { .. } => "SurfacePair",
                        Curve::Circle { .. } => "Circle",
                        Curve::Arc { .. } => "Arc",
                        Curve::EllipseArc { .. } => "EllipseArc",
                        Curve::HyperbolaArc { .. } => "HyperbolaArc",
                    }),
                ),
                None => ("sample".to_string(), "sample".to_string(), "sample"),
            };
            let p = nodes[nid].pos;
            eprintln!(
                "KV2_PATCH_PROV face={fid:?} idx={i} node={nid} he={he_s} twin={tw_s} \
                 curve={ck} p2=[{:.12},{:.12}] pos=[{:.12},{:.12},{:.12}]",
                nd.p2.x(),
                nd.p2.y(),
                p[0],
                p[1],
                p[2],
            );
        }
    }
    let (mut cdt_tris, slits) =
        triangulate_with_pinch_split(&pool_p2, &pool_p3, &outer_cdt, &holes_cdt).map_err(fail)?;
    insert_graded_hole_collars(
        &mut pool_p2,
        &mut pool_node,
        &mut pool_p3,
        &mut nodes,
        &mut cdt_tris,
        &outer_cdt,
        &holes_cdt,
        &slits,
        w_facet,
        &surface_point,
    )
    .map_err(fail)?;
    // Work nodes on a SPUR (M3d slit): the trace of another sheet tangent to
    // this face along a line. See `SPUR_FACET_FRACTION` below.
    let spur_w: std::collections::BTreeSet<usize> =
        slits.iter().flatten().map(|&pi| pi as usize).collect();
    // The angular step the tangent sheet takes off each spur, the least
    // over the spurs' ends.
    let mut spur_step = f64::INFINITY;
    for &[sa, sb] in &slits {
        let step = tangent_sheet_step(
            arena,
            fid,
            n_seg,
            pool_p3[sa as usize],
            pool_p3[sb as usize],
        )?;
        spur_step = spur_step.min(step);
    }

    // ---- pass 4: conforming chord-bound refinement -------------------------
    // Triangles in "work" coordinates: each corner = (p2 in the CUT frame,
    // node id). Two corners may share a node id at different p2 (the seam);
    // refinement keys edges by (node-id pair + p2 pair bits) so the two
    // seam instances refine independently but their splits stay collinear
    // 3D chords (closure-safe).
    #[derive(Clone, Copy)]
    struct WNode {
        p2: Point2,
        node: usize,
    }
    let mut wnodes: Vec<WNode> = pool_p2
        .iter()
        .zip(pool_node.iter())
        .map(|(&p, &n)| WNode { p2: p, node: n })
        .collect();
    // Fold-probe context: nodes below this index existed before refinement
    // (ring/pool); at or above = minted by the LEPP splits.
    let n_prerefine = nodes.len();
    // Dev-only chain probe part 2: the FINAL work-node chart table (post
    // seam-window shifts), one row per work node — names which samples are
    // grid-aligned, which are conforming inserts, and where the ladders
    // interleave.
    if std::env::var("KV2_PATCH_CHAIN_PROBE").is_ok_and(|v| v == format!("{}", fid.0)) {
        for (wi, wn) in wnodes.iter().enumerate() {
            let p = nodes[wn.node].pos;
            eprintln!(
                "[chain-node] w={wi} node={} u={:.6} v={:.6} pos=({:.9e},{:.9e},{:.9e})",
                wn.node,
                wn.p2.x(),
                wn.p2.y(),
                p[0],
                p[1],
                p[2]
            );
        }
    }
    let mut wtris: Vec<[usize; 3]> = cdt_tris
        .iter()
        .map(|t| [t[0] as usize, t[1] as usize, t[2] as usize])
        .collect();
    // Edge kind lookup for work edges: boundary by node-id pair, else
    // Interior.
    let kind_of = |wa: &WNode,
                   wb: &WNode,
                   boundary: &std::collections::BTreeMap<(usize, usize), PatchEdgeKind>|
     -> PatchEdgeKind {
        let key = (wa.node.min(wb.node), wa.node.max(wb.node));
        *boundary.get(&key).unwrap_or(&PatchEdgeKind::Interior)
    };
    // Cache of split midpoints keyed by the WORK edge (p2-bit pair), so the
    // two triangles sharing an edge get the same midpoint node (conforming).
    // Midpoint cache: WORK edge (p2-bit pair) → wnode index of its split.
    let mut split_cache: std::collections::BTreeMap<EKey, usize> =
        std::collections::BTreeMap::new();
    let w_limit = w_facet * (1.0 + 1e-9);
    // Refinement by Rivara longest-edge propagation (LEPP), EUCLIDEAN
    // metric, with the chord-bound STOP criterion in Δu: a triangle needs
    // refinement while any of its edges spans more than one facet width in
    // `u`; the edge BISECTED is always a locally-longest (Euclidean) edge,
    // found by walking strictly-longer neighbor maxima to a terminal edge.
    // Euclidean longest-edge bisection is the classic quality-preserving
    // scheme (Rivara 1984: finitely many similarity classes, angles bounded
    // below by the initial mesh's) — a Δu-metric variant tried first
    // produced sliver cascades (degenerate metric ⇒ no angle bound) that
    // blew the triangle count up and emitted zero-area slivers. Convergence
    // of the stop criterion: bisection halves edge lengths geometrically,
    // and an edge's Δu is bounded by its length.
    // KV9-F2b: the SECOND refinement criterion — the chart→3D lift must be
    // orientation-faithful on every emitted triangle.
    //
    // The Δu criterion below bounds each chord's sagitta, which is what the
    // render band needs, but it says nothing about whether a triangle SURVIVES
    // the lift. A chart triangle is lifted by taking its three corners onto the
    // surface and spanning them flat; the chords cut INSIDE the surface, so a
    // triangle thin enough relative to the sagitta of its own edges comes out
    // facing inward. That is the KV9-F2 fold, and until now nothing upstream of
    // the emit tripwire could prevent it — the refinement was free to MINT a
    // folded triangle and the tripwire's only move was to fail the whole patch.
    //
    // Bisection converges on this quadratically: halving an edge quarters its
    // sagitta while only halving the triangle's height, so height/sagitta
    // doubles per level.
    //
    // But bisection can only ever remove SAGITTA. It cannot move a node that
    // sits off the ideal development, and a fold caused by such a node is not
    // this criterion's to fix — that is the F2a family, owned by
    // `yang_434_output_chord_refinement.md` (a `Chord` split inheriting its
    // parent chord's off-surface depth). The two are told apart by comparing
    // the two quantities directly, with no tuned constant between them:
    //
    //   dev  = how far the nodes sit OFF the ideal development  (immovable)
    //   sag  = the ideal chart-lift sagitta of the triangle's edges (removable)
    //
    // Refining is worth attempting only while `dev < sag`. This also makes the
    // arm SELF-TERMINATING: sag falls quadratically under bisection, so it
    // crosses any fixed dev within a few levels and the arm declines on its
    // own. Measured: R0003 face 577 (dev 8.2e-2 against a sag of 1.4e-9 — a
    // node further off-surface than the triangle is wide) declines immediately
    // instead of burning 28 104 splits on a fold refinement cannot reach.
    //
    // This is NOT a tolerance band. The predicate is `the lift inverts`
    // (dot ≤ 0), not a tuned margin; it is strictly INSIDE the emit tripwire's
    // own −0.1 verdict; and it silences nothing — a triangle it declines, or
    // fails to fix, reaches the tripwire and fails loudly exactly as before.
    let lift_inverts = |t: [usize; 3], wnodes: &[WNode], nodes: &[PatchNode]| -> bool {
        let p = |w: usize| nodes[wnodes[w].node].pos;
        let (pa, pb, pc) = (p(t[0]), p(t[1]), p(t[2]));
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let n3 = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let nl = (n3[0] * n3[0] + n3[1] * n3[1] + n3[2] * n3[2]).sqrt();
        // Same sub-resolution skip the emit tripwire uses: below this the
        // normal carries no signal to refine towards. A NaN falls through to
        // the dot test below, which is false for NaN — so it is skipped too.
        if nl <= 1e-12 * (1.0 + r_unroll * r_unroll) {
            return false;
        }
        let cen = [
            (pa[0] + pb[0] + pc[0]) / 3.0,
            (pa[1] + pb[1] + pc[1]) / 3.0,
            (pa[2] + pb[2] + pc[2]) / 3.0,
        ];
        let inverted = match outward_at(cen) {
            Some(ow) => (n3[0] * ow[0] + n3[1] * ow[1] + n3[2] * ow[2]) / nl <= 0.0,
            None => false,
        };
        if !inverted {
            return false;
        }
        let dist = |x: [f64; 3], y: [f64; 3]| -> f64 {
            let d = [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
            (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
        };
        // How far the nodes sit off the ideal development — what bisection
        // CANNOT remove.
        let mut dev = 0.0f64;
        for &w in &t {
            let q = wnodes[w].p2;
            dev = dev.max(dist(nodes[wnodes[w].node].pos, surface_point(q.x(), q.y())));
        }
        // The ideal chart-lift sagitta of the triangle's edges — what bisection
        // CAN remove. Taken between IDEAL surface points so it stays
        // independent of `dev` above.
        let mut sag = 0.0f64;
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (qa, qb) = (wnodes[t[i]].p2, wnodes[t[j]].p2);
            let (sa, sb) = (surface_point(qa.x(), qa.y()), surface_point(qb.x(), qb.y()));
            let chord_mid = [
                (sa[0] + sb[0]) / 2.0,
                (sa[1] + sb[1]) / 2.0,
                (sa[2] + sb[2]) / 2.0,
            ];
            let on_surf = surface_point((qa.x() + qb.x()) / 2.0, (qa.y() + qb.y()) / 2.0);
            sag = sag.max(dist(chord_mid, on_surf));
        }
        dev < sag
    };
    // P0008 (2026-09-30): the THIRD refinement criterion — an INTERIOR
    // chart edge whose two ends both lie on ONE neighbor's boundary
    // (planar then; any neighbor since P0034, see `twin_face` above)
    // renders as a 3D segment IN that neighbor's plane: the neighbor's
    // face region contains it (a chord of the neighbor's own convex ear
    // over the same samples), so the two render sheets meet along it and
    // the mesh is non-manifold there — the seed-1 index-19 double cover
    // (six render edges with four incident triangles: a slender cone's
    // ellipse-arc ears ≡ a gear flank's ears; after the ears alone were
    // split, one chord a–b survived as an interior diagonal of BOTH
    // faces). A boundary sub-edge between two such nodes IS the shared
    // boundary and stays. Purely combinatorial: no constant, no band.
    // Returns the longest such interior edge of the triangle; its
    // on-surface midpoint (the `Interior` split below) is the lift.
    //
    // The split earns its keep only when that lift is VISIBLE: the
    // on-surface midpoint must clear the chord's own 3D midpoint by more
    // than the render height floor (the emit gate's f32-ulp floor, not a
    // new constant). A chord along a generator — a straight line ON the
    // surface — lifts by nothing, and splitting it would only mint the
    // sub-resolution needle the emit gate rejects (R0085 op 3, face 1764:
    // three nodes on the seam generator u = 0); such a chord coincides
    // with the surface, so its overlap with the neighbor is below render
    // resolution already and the gate's verdict stays the loud check.
    let coplanar_height_floor = render_height_floor(nodes.iter().map(|n| &n.pos));
    let coplanar_edge = |t: [usize; 3],
                         wnodes: &[WNode],
                         nodes: &[PatchNode],
                         node_nbr: &std::collections::HashMap<usize, [Option<FaceId>; 2]>,
                         boundary: &std::collections::BTreeMap<(usize, usize), PatchEdgeKind>|
     -> Option<(usize, usize)> {
        let tags = |w: usize| {
            node_nbr
                .get(&wnodes[w].node)
                .copied()
                .unwrap_or([None, None])
        };
        let mut best: Option<(usize, usize, f64)> = None;
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (wa, wb) = (t[i], t[j]);
            if kind_of(&wnodes[wa], &wnodes[wb], boundary) != PatchEdgeKind::Interior {
                continue;
            }
            let (ta, tb) = (tags(wa), tags(wb));
            if !ta
                .iter()
                .flatten()
                .any(|f| tb.iter().flatten().any(|g| g == f))
            {
                continue;
            }
            let (qa, qb) = (wnodes[wa].p2, wnodes[wb].p2);
            let lifted = surface_point((qa.x() + qb.x()) / 2.0, (qa.y() + qb.y()) / 2.0);
            let (pa, pb) = (nodes[wnodes[wa].node].pos, nodes[wnodes[wb].node].pos);
            let lift = ((lifted[0] - (pa[0] + pb[0]) / 2.0).powi(2)
                + (lifted[1] - (pa[1] + pb[1]) / 2.0).powi(2)
                + (lifted[2] - (pa[2] + pb[2]) / 2.0).powi(2))
            .sqrt();
            if lift <= coplanar_height_floor {
                continue;
            }
            let dx = qa.x() - qb.x();
            let dy = qa.y() - qb.y();
            let l2 = dx * dx + dy * dy;
            if best.is_none_or(|b| l2 > b.2) {
                best = Some((wa, wb, l2));
            }
        }
        best.map(|(a, b, _)| (a, b))
    };
    let max_du = |t: [usize; 3], wnodes: &[WNode]| -> f64 {
        let mut best = -1.0f64;
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            best = best.max((wnodes[t[i]].p2.x() - wnodes[t[j]].p2.x()).abs());
        }
        best
    };
    let longest_edge = |t: [usize; 3], wnodes: &[WNode]| -> (usize, usize, f64) {
        let mut best = (t[0], t[1], -1.0f64);
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let dx = wnodes[t[i]].p2.x() - wnodes[t[j]].p2.x();
            let dy = wnodes[t[i]].p2.y() - wnodes[t[j]].p2.y();
            let l2 = dx * dx + dy * dy;
            if l2 > best.2 {
                best = (t[i], t[j], l2);
            }
        }
        best
    };
    // Edge → incident-triangle adjacency (by p2-bit key), kept current
    // across splits so LEPP walks and conforming splits are O(degree), not
    // full-mesh scans.
    type EKey = ((u64, u64), (u64, u64));
    let ekey = |wa: &WNode, wb: &WNode| -> EKey {
        let (ka, kb) = (
            (wa.p2.x().to_bits(), wa.p2.y().to_bits()),
            (wb.p2.x().to_bits(), wb.p2.y().to_bits()),
        );
        if ka <= kb {
            (ka, kb)
        } else {
            (kb, ka)
        }
    };
    let mut edge_tris: std::collections::BTreeMap<EKey, Vec<usize>> =
        std::collections::BTreeMap::new();
    for (ti, t) in wtris.iter().enumerate() {
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            edge_tris
                .entry(ekey(&wnodes[t[i]], &wnodes[t[j]]))
                .or_default()
                .push(ti);
        }
    }
    let mut work: std::collections::VecDeque<usize> = (0..wtris.len()).collect();
    let mut guard = 0usize;
    // Convergence budget for the orientation arm (NOT an accuracy band): how
    // far below the chord criterion it may keep bisecting before giving up and
    // letting the emit tripwire speak. Sagitta falls as Δu², so 2^-12 of a
    // facet width is ~1.7e7× less sag than the chord criterion allows — far
    // past where any real fold survives. A triangle that still inverts there
    // is chart-degenerate, and more bisection cannot help it.
    let du_floor = w_limit / 4096.0;
    while let Some(seed) = work.pop_front() {
        let du = max_du(wtris[seed], &wnodes);
        // Facet limit for this triangle: the render facet width, or its
        // spur fraction for a triangle with a corner ON a spur (a chart node
        // the ring reaches by a zero-width slit — the tangent line another
        // sheet shares with this face).
        let limit = if wtris[seed].iter().any(|w| spur_w.contains(w)) {
            w_limit.min(r_unroll * spur_step) * SPUR_FACET_FRACTION
        } else {
            w_limit
        };
        let chord_or_fold =
            du > limit || (du > du_floor && lift_inverts(wtris[seed], &wnodes, &nodes));
        let coplanar = if chord_or_fold {
            None
        } else {
            coplanar_edge(wtris[seed], &wnodes, &nodes, &node_nbr, &boundary)
        };
        if !chord_or_fold && coplanar.is_none() {
            continue;
        }
        guard += 1;
        if guard > 4_000_000 {
            return Err(fail("refinement did not converge (split budget exhausted)"));
        }
        // LEPP walk: follow strictly-longer neighbor maxima (Euclidean
        // length strictly increases each hop, so the walk is finite; the
        // inner guard is a loud tripwire, never a silent clamp).
        //
        // A neighbor-coplanar interior edge (P0008) is split directly, no
        // walk: only an INTERIOR split — an on-surface midpoint — lifts
        // the edge off the neighbor's plane (a boundary split lerps on the
        // chord and stays in it). Both triangles sharing the edge are
        // split (conforming), and the minted node carries no neighbor
        // tag, so the criterion terminates in one split per such edge.
        let mut cur = seed;
        let mut hops = 0usize;
        let (ia, ib) = loop {
            if let Some((a, b)) = coplanar {
                break (a, b);
            }
            hops += 1;
            if hops > wtris.len() + 16 {
                return Err(fail("refinement LEPP walk did not terminate"));
            }
            let (ia, ib, l2) = longest_edge(wtris[cur], &wnodes);
            let ck = ekey(&wnodes[ia], &wnodes[ib]);
            let mut next = None;
            if let Some(tris) = edge_tris.get(&ck) {
                for &tj in tris {
                    if tj != cur && longest_edge(wtris[tj], &wnodes).2 > l2 {
                        next = Some(tj);
                        break;
                    }
                }
            }
            match next {
                Some(tj) => cur = tj,
                None => break (ia, ib),
            }
        };
        let (wa, wb) = (wnodes[ia], wnodes[ib]);
        let kind = kind_of(&wa, &wb, &boundary);
        let ckey = ekey(&wa, &wb);
        let mid_w = match split_cache.get(&ckey) {
            Some(&mi) => mi,
            None => {
                let mp2 = Point2::new((wa.p2.x() + wb.p2.x()) / 2.0, (wa.p2.y() + wb.p2.y()) / 2.0);
                let (pa, pb) = (nodes[wa.node].pos, nodes[wb.node].pos);
                let pos = match kind {
                    // Boundary edges split ON their own straight 3D
                    // geometry. An ArcSample sub-edge is the chord between
                    // two on-circle samples — already within the chord band;
                    // its lerped split point stays ON that chord (exactly
                    // collinear), so the neighboring face's unsplit copy of
                    // the chord remains closure-safe (T-junction).
                    PatchEdgeKind::Chord | PatchEdgeKind::ArcSample => [
                        (pa[0] + pb[0]) / 2.0,
                        (pa[1] + pb[1]) / 2.0,
                        (pa[2] + pb[2]) / 2.0,
                    ],
                    PatchEdgeKind::Interior => surface_point(mp2.x(), mp2.y()),
                };
                let node_idx = nodes.len();
                nodes.push(PatchNode { p2: mp2, pos });
                // Sub-edges inherit the kind so further splits stay on
                // the same geometry.
                if kind != PatchEdgeKind::Interior {
                    let k1 = (wa.node.min(node_idx), wa.node.max(node_idx));
                    let k2 = (wb.node.min(node_idx), wb.node.max(node_idx));
                    boundary.insert(k1, kind);
                    boundary.insert(k2, kind);
                    // A boundary sub-edge split lerps on the chord, which
                    // stays in every plane both ends share (P0008 tags).
                    let (ta, tb) = (
                        node_nbr.get(&wa.node).copied().unwrap_or([None, None]),
                        node_nbr.get(&wb.node).copied().unwrap_or([None, None]),
                    );
                    let mut common = ta
                        .iter()
                        .flatten()
                        .filter(|f| tb.iter().flatten().any(|g| g == *f))
                        .copied();
                    let tag = [common.next(), common.next()];
                    if tag[0].is_some() {
                        node_nbr.insert(node_idx, tag);
                    }
                }
                let mi = wnodes.len();
                wnodes.push(WNode {
                    p2: mp2,
                    node: node_idx,
                });
                split_cache.insert(ckey, mi);
                mi
            }
        };
        // Split EVERY triangle currently containing this work edge
        // (1 on boundary, 2 interior; corridor duplicates share the key) —
        // conforming. Adjacency is updated in place.
        let incident = edge_tris.remove(&ckey).unwrap_or_default();
        for tj in incident {
            let tt = wtris[tj];
            let mut found = None;
            for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                if ekey(&wnodes[tt[i]], &wnodes[tt[j]]) == ckey {
                    found = Some((i, j));
                    break;
                }
            }
            let Some((i, j)) = found else {
                continue; // stale adjacency entry (triangle already replaced)
            };
            let k = 3 - i - j;
            let (na, nb, nc) = (tt[i], tt[j], tt[k]);
            // Unregister tj's old edges, register the two children's.
            for (x, y) in [(na, nb), (nb, nc), (nc, na)] {
                if let Some(v) = edge_tris.get_mut(&ekey(&wnodes[x], &wnodes[y])) {
                    v.retain(|&t| t != tj);
                }
            }
            let new_idx = wtris.len();
            // TEMP diagnostic (KV9-F2b, env-gated `KV2_PATCH_MINT_PROBE`):
            // the MINTING event. For each split, the parent's and the two
            // children's aspect in the surface metric, printed when a child
            // is materially worse than its parent. Names which bisection
            // degrades quality rather than inferring it from the end state.
            if std::env::var_os("KV2_PATCH_MINT_PROBE").is_some() {
                let asp = |x: usize, y: usize, z: usize| -> f64 {
                    let (p, q, r) = (wnodes[x].p2, wnodes[y].p2, wnodes[z].p2);
                    let (la, lb, lc) = (
                        iso.dist2(p, q).sqrt(),
                        iso.dist2(q, r).sqrt(),
                        iso.dist2(r, p).sqrt(),
                    );
                    let s = (la + lb + lc) / 2.0;
                    let ar =
                        (s * (s - la).max(0.0) * (s - lb).max(0.0) * (s - lc).max(0.0)).max(0.0);
                    let area2 = 2.0 * ar.sqrt();
                    let lmax = la.max(lb).max(lc);
                    if area2 <= 0.0 {
                        f64::INFINITY
                    } else {
                        lmax * lmax / area2
                    }
                };
                let parent = asp(na, nb, nc);
                let (c1, c2) = (asp(na, mid_w, nc), asp(mid_w, nb, nc));
                if c1.max(c2) > 2.0 * parent.max(20.0) {
                    eprintln!(
                        "[mint] face={fid:?} split#{} parent_asp={parent:.1} \
                         children={c1:.1},{c2:.1} kind={kind:?} hops={hops} \
                         edge=({:.3},{:.3})-({:.3},{:.3}) apex=({:.3},{:.3})",
                        split_cache.len(),
                        wa.p2.x(),
                        wa.p2.y(),
                        wb.p2.x(),
                        wb.p2.y(),
                        wnodes[nc].p2.x(),
                        wnodes[nc].p2.y()
                    );
                }
            }
            wtris[tj] = [na, mid_w, nc];
            wtris.push([mid_w, nb, nc]);
            for (ti2, tri) in [(tj, [na, mid_w, nc]), (new_idx, [mid_w, nb, nc])] {
                for (x, y) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                    edge_tris
                        .entry(ekey(&wnodes[x], &wnodes[y]))
                        .or_default()
                        .push(ti2);
                }
                work.push_back(ti2);
            }
        }
        // The seed may still carry an over-limit edge — requeue it.
        work.push_back(seed);
    }

    // TEMP diagnostic (KV9-F2 anchor, env-gated `KV2_PATCH_ASPECT_PROBE`):
    // triangle quality measured in the TRUE SURFACE metric (3D chord aspect =
    // lmax^2 / (2*area3D)), reported for the initial CDT and for the
    // post-refinement mesh. Answers whether the refinement MINTS the KV9-F2
    // sliver or inherits it from the CDT. The chart metric is NOT the surface
    // metric on a cone, so a chart-benign triangle can be a 3D sliver.
    if std::env::var_os("KV2_PATCH_ASPECT_PROBE").is_some() {
        let aspect3 = |na: usize, nb: usize, nc: usize| -> f64 {
            let (pa, pb, pc) = (nodes[na].pos, nodes[nb].pos, nodes[nc].pos);
            let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
            let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
            let w = [pc[0] - pb[0], pc[1] - pb[1], pc[2] - pb[2]];
            let n3 = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let area2 = (n3[0] * n3[0] + n3[1] * n3[1] + n3[2] * n3[2]).sqrt();
            let l = |d: [f64; 3]| (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let lmax = l(u).max(l(v)).max(l(w));
            if area2 <= 0.0 {
                f64::INFINITY
            } else {
                lmax * lmax / area2
            }
        };
        let aspect_iso = |na: usize, nb: usize, nc: usize| -> f64 {
            let (a2, b2, c2) = (nodes[na].p2, nodes[nb].p2, nodes[nc].p2);
            let (la, lb, lc) = (
                iso.dist2(a2, b2).sqrt(),
                iso.dist2(b2, c2).sqrt(),
                iso.dist2(c2, a2).sqrt(),
            );
            let s = (la + lb + lc) / 2.0;
            let ar = (s * (s - la).max(0.0) * (s - lb).max(0.0) * (s - lc).max(0.0)).max(0.0);
            let area2 = 2.0 * ar.sqrt();
            let lmax = la.max(lb).max(lc);
            if area2 <= 0.0 {
                f64::INFINITY
            } else {
                lmax * lmax / area2
            }
        };
        let mut cdt_worst_iso = 0.0f64;
        let mut ref_worst_iso = 0.0f64;
        let mut cdt_worst = 0.0f64;
        for t in &cdt_tris {
            let (i, j, k) = (t[0] as usize, t[1] as usize, t[2] as usize);
            cdt_worst = cdt_worst.max(aspect3(pool_node[i], pool_node[j], pool_node[k]));
            cdt_worst_iso = cdt_worst_iso.max(aspect_iso(pool_node[i], pool_node[j], pool_node[k]));
        }
        let mut ref_worst = 0.0f64;
        let mut n_over_100 = 0usize;
        for t in &wtris {
            let a3 = aspect3(wnodes[t[0]].node, wnodes[t[1]].node, wnodes[t[2]].node);
            ref_worst_iso = ref_worst_iso.max(aspect_iso(
                wnodes[t[0]].node,
                wnodes[t[1]].node,
                wnodes[t[2]].node,
            ));
            ref_worst = ref_worst.max(a3);
            if a3 > 100.0 {
                n_over_100 += 1;
            }
        }
        eprintln!(
            "[aspect-probe] face={fid:?} cdt_tris={} cdt_worst3={cdt_worst:.2} \
             cdt_worst_iso={cdt_worst_iso:.2} refined_tris={} refined_worst3={ref_worst:.2} \
             refined_worst_iso={ref_worst_iso:.2} n_over_100={n_over_100}",
            cdt_tris.len(),
            wtris.len()
        );
    }

    if std::env::var_os("KV2_PATCH_PASS_PROBE").is_some() {
        eprintln!(
            "[pass-probe] face={fid:?} cdt_tris={} refined_tris={} wnodes={} splits={}",
            cdt_tris.len(),
            wtris.len(),
            wnodes.len(),
            split_cache.len()
        );
        // Ring/hole window extents: a hole outside the outer ring's window
        // is the filled-corridor defect the barrel-arm hole re-windowing
        // guards against.
        for (hi_, hole) in holes.iter().enumerate() {
            let us: Vec<f64> = hole.iter().map(|n| n.p2.x()).collect();
            let (lo, hi2) = us
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &u| {
                    (a.min(u), b.max(u))
                });
            eprintln!("[hole-ring] {hi_}: u=[{lo:.4},{hi2:.4}] n={}", hole.len());
        }
        {
            let us: Vec<f64> = poly.iter().map(|n| n.p2.x()).collect();
            let (lo, hi2) = us
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &u| {
                    (a.min(u), b.max(u))
                });
            eprintln!("[outer-ring] u=[{lo:.4},{hi2:.4}] n={}", poly.len());
        }
    }

    // §4.3.4 inc-0 census: post-refinement stats. The row itself prints at
    // the emit exits (fold verdict known there); `None` when the census is
    // off — zero cost on the production path.
    let census_prefix: Option<String> = if census_on {
        let mut max_split_dev = 0.0f64;
        for wn in &wnodes {
            if wn.node >= n_prerefine {
                let p = nodes[wn.node].pos;
                let ideal = surface_point(wn.p2.x(), wn.p2.y());
                let dev = ((p[0] - ideal[0]).powi(2)
                    + (p[1] - ideal[1]).powi(2)
                    + (p[2] - ideal[2]).powi(2))
                .sqrt();
                max_split_dev = max_split_dev.max(dev);
            }
        }
        let mut min_h2d = f64::INFINITY;
        for t in &wtris {
            let (a2, b2, c2) = (wnodes[t[0]].p2, wnodes[t[1]].p2, wnodes[t[2]].p2);
            let area2 = ((b2.x() - a2.x()) * (c2.y() - a2.y())
                - (b2.y() - a2.y()) * (c2.x() - a2.x()))
            .abs();
            let mut lmax = 0.0f64;
            for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                let (pi2, pj2) = (wnodes[t[i]].p2, wnodes[t[j]].p2);
                let l2 = (pi2.x() - pj2.x()).powi(2) + (pi2.y() - pj2.y()).powi(2);
                lmax = lmax.max(l2);
            }
            let lmax = lmax.sqrt();
            if area2 > 0.0 && lmax > 0.0 {
                min_h2d = min_h2d.min(area2 / lmax);
            }
        }
        Some(format!(
            "[chord-census] face={fid:?} kind=dev w_facet={w_facet:.6e} \
             r_unroll={r_unroll:.6e} n_chord={census_n_chord} \
             max_chord_sag={census_max_sag:.6e} n_split={} \
             max_split_dev={max_split_dev:.6e} min_h2d={min_h2d:.6e}",
            split_cache.len()
        ))
    } else {
        None
    };

    // ---- pass 5: emit ------------------------------------------------------
    // Sense-adjusted outward normal at a surface point: `unit(r̂ − tan α·â)`
    // — the generator-perpendicular cone normal, reducing EXACTLY to the
    // pure radial `r̂` for cylinders (tan α = 0). `None` on the axis.
    let range_start = out.indices.len() as u32;
    let base = out.num_vertices() as u32;
    // One render vertex per WORK node (seam duplicates emit twice at the
    // same position — per-face vertices are never shared anyway).
    for wn in &wnodes {
        let pos = nodes[wn.node].pos;
        let Some(nrm) = outward_at(pos) else {
            return Err(fail("patch render vertex has no radial direction"));
        };
        out.positions.extend_from_slice(&pos);
        out.normals.extend_from_slice(&nrm);
    }
    let height_floor = render_height_floor(nodes.iter().map(|n| &n.pos));
    for t in &wtris {
        // PR-KV9 fold tripwire (KV7-F1 class): a folded unrolled
        // triangulation emits triangles whose 3D winding faces INTO the
        // surface. Each emitted triangle's normal must agree with the
        // sense-adjusted outward radial at its centroid — a clear-margin
        // check (unit dot < −0.1 is a fold, not sliver noise; slivers with
        // sub-resolution area are skipped). Loud failure beats silently
        // shipping inverted geometry (P9).
        let pnt = |w: usize| nodes[wnodes[w].node].pos;
        let (pa, pb, pc) = (pnt(t[0]), pnt(t[1]), pnt(t[2]));
        // Render-precision degeneracy gate (spec
        // `kv2_patch_render_degeneracy_gate`, the F0047 class): geometry
        // that is valid at f64 but COLLAPSED at f32 render precision must
        // fail loudly — the f64 ear-clip/refinement can converge while
        // emitting sub-f32 slivers whose render edges then pair wrong
        // (silent non-manifold output past every fold tripwire below).
        // B2: two vertices bitwise-identical after f32 rounding. B3: the
        // f32 cross product exactly zero (collinear at render precision).
        // Always-on (I3) — never debug-gated, never a skip/snap (P9).
        let f32_degenerate = f32_render_degenerate(pa, pb, pc);
        // P10 safety net (R0085 op 3, 2026-09-18): the corpus oracle's own
        // SUB-RESOLUTION rule (area < 1e-12 AND height < 4 f32 ulps of the
        // coordinate scale). A needle triangle the bitwise gate cannot see
        // (vertices ~1e-6 apart, height ~1e-8) is fused by the render weld
        // grid and the mesh reads χ short by two. Loud at the producing
        // face. The 2026-09-18 reading ("surface-pair samples bunched at a
        // near-tangential crossing") was a misattribution: the R0085 ear
        // spans three CONSECUTIVE boundary vertices of a collinear run and
        // was MINTED by the M1 grid-degeneracy flip pass (spec
        // `kv2_cdt_triangulation_core` §6e M1c, 2026-09-22) — the CDT itself
        // fanned the run legally.
        // Both gates share the diagnostic probe below so a collapse class
        // self-localizes the same way a sub-resolution class does.
        if f32_degenerate || render_subresolution_triangle(pa, pb, pc, height_floor) {
            // Diagnostic probe (env-gated, zero-cost off): the triangle's
            // corners with node provenance, then the face's boundary loops
            // edge by edge (curve kind, chord length, interior sample
            // count, tightest consecutive sample spacing) so a bunching
            // class self-localizes to its producing edge.
            if std::env::var_os("KV2_SUBRES_PROBE").is_some() {
                eprintln!(
                    "[subres-probe] face={fid:?} height_floor={height_floor:.3e} \
                     r_unroll={r_unroll:.6e} tan_a={tan_a:.6e}"
                );
                for (label, w) in [("a", t[0]), ("b", t[1]), ("c", t[2])] {
                    let wn = &wnodes[w];
                    let p = nodes[wn.node].pos;
                    eprintln!(
                        "  {label}: node={}{} p2=({:.9e},{:.9e}) pos=({:.17e},{:.17e},{:.17e})",
                        wn.node,
                        if wn.node < n_prerefine {
                            " (pool)"
                        } else {
                            " (split)"
                        },
                        wn.p2.x(),
                        wn.p2.y(),
                        p[0],
                        p[1],
                        p[2]
                    );
                }
                eprintln!("  surface: {:?}", face.surface);
                // Replay dump: the chart polygon exactly as the CDT saw it,
                // plus the raw CDT triangles, so the triangulation can be
                // reproduced offline (`KV2_SUBRES_DUMP=<path>`).
                if let Ok(path) = std::env::var("KV2_SUBRES_DUMP") {
                    let mut s = String::new();
                    for (i, p) in pool_p2.iter().enumerate() {
                        s.push_str(&format!("P {i} {:e} {:e}\n", p.x(), p.y()));
                    }
                    s.push_str(&format!(
                        "O {}\n",
                        outer_cdt
                            .iter()
                            .map(|v| v.to_string())
                            .collect::<Vec<_>>()
                            .join(" ")
                    ));
                    for hcdt in &holes_cdt {
                        s.push_str(&format!(
                            "H {}\n",
                            hcdt.iter()
                                .map(|v| v.to_string())
                                .collect::<Vec<_>>()
                                .join(" ")
                        ));
                    }
                    for tri in &cdt_tris {
                        s.push_str(&format!("T {} {} {}\n", tri[0], tri[1], tri[2]));
                    }
                    s.push_str(&format!("X {} {} {}\n", t[0], t[1], t[2]));
                    let _ = std::fs::write(path, s);
                }
                let mut twin_faces_seen: Vec<FaceId> = Vec::new();
                for (li, lp) in all_loops.iter().enumerate() {
                    let hes = arena.loop_half_edges(*lp)?;
                    eprintln!("  loop {li}: {} half-edges", hes.len());
                    for h in hes {
                        let he = arena.half_edge(h)?;
                        let twin_face = arena.loop_(arena.half_edge(he.twin)?.loop_id)?.face;
                        if !twin_faces_seen.contains(&twin_face) {
                            twin_faces_seen.push(twin_face);
                            eprintln!(
                                "  twin face {:?}: {:?}",
                                twin_face,
                                arena.face(twin_face)?.surface
                            );
                        }
                        // Out-degree of the origin vertex (walk twin.next).
                        let mut valence = 0usize;
                        let mut cur = h;
                        loop {
                            valence += 1;
                            cur = arena.half_edge(arena.half_edge(cur)?.twin)?.next;
                            if cur == h || valence > 64 {
                                break;
                            }
                        }
                        let p = arena.vertex(he.origin)?.point;
                        let q = arena.vertex(arena.half_edge(he.next)?.origin)?.point;
                        let samples = boundary_half_edge_samples(arena, h, n_seg)?;
                        let mut chain = vec![p];
                        chain.extend(samples.iter().copied());
                        chain.push(q);
                        let mut min_gap = f64::INFINITY;
                        for w in chain.windows(2) {
                            let d = ((w[1].x() - w[0].x()).powi(2)
                                + (w[1].y() - w[0].y()).powi(2)
                                + (w[1].z() - w[0].z()).powi(2))
                            .sqrt();
                            min_gap = min_gap.min(d);
                        }
                        let len = ((q.x() - p.x()).powi(2)
                            + (q.y() - p.y()).powi(2)
                            + (q.z() - p.z()).powi(2))
                        .sqrt();
                        let kind = match he.curve {
                            Curve::LineSegment => "line",
                            Curve::Arc { .. } => "arc",
                            Curve::Circle { .. } => "circle",
                            Curve::EllipseArc { .. } => "ellipse",
                            Curve::HyperbolaArc { .. } => "hyperbola",
                            Curve::SurfacePair { .. } => "pair",
                        };
                        eprintln!(
                            "    he={} twin={} tf={} v={} val={valence} kind={kind} len={len:.6e} \
                             n_samples={} min_gap={min_gap:.6e} origin=({:.17e},{:.17e},{:.17e})",
                            h.0,
                            he.twin.0,
                            twin_face.0,
                            he.origin.0,
                            samples.len(),
                            p.x(),
                            p.y(),
                            p.z()
                        );
                    }
                }
            }
            if f32_degenerate {
                return Err(fail("patch triangle collapsed at render precision"));
            }
            return Err(fail(
                "patch triangle below render resolution (area < 1e-12, height < 4 f32 ulps)",
            ));
        }
        let u = [pb[0] - pa[0], pb[1] - pa[1], pb[2] - pa[2]];
        let v = [pc[0] - pa[0], pc[1] - pa[1], pc[2] - pa[2]];
        let n3 = [
            u[1] * v[2] - u[2] * v[1],
            u[2] * v[0] - u[0] * v[2],
            u[0] * v[1] - u[1] * v[0],
        ];
        let nl = (n3[0] * n3[0] + n3[1] * n3[1] + n3[2] * n3[2]).sqrt();
        if nl > 1e-12 * (1.0 + r_unroll * r_unroll) {
            let cen = [
                (pa[0] + pb[0] + pc[0]) / 3.0,
                (pa[1] + pb[1] + pc[1]) / 3.0,
                (pa[2] + pb[2] + pc[2]) / 3.0,
            ];
            if let Some(ow) = outward_at(cen) {
                let dot = (n3[0] * ow[0] + n3[1] * ow[1] + n3[2] * ow[2]) / nl;
                if dot < -0.1 {
                    // Diagnostic probe (env-gated, zero-cost off): dump the
                    // folded triangle's work/3D coordinates so a fold class
                    // self-localizes (which region of the development, which
                    // edge kinds, boundary or interior split points).
                    if std::env::var_os("KV2_PATCH_FOLD_PROBE").is_some() {
                        eprintln!(
                            "[fold-probe] face={fid:?} dot={dot:.4} sense={sense} \
                             tan_a={tan_a:.6e} r_unroll={r_unroll:.6e}"
                        );
                        for (label, w) in [("a", t[0]), ("b", t[1]), ("c", t[2])] {
                            let wn = &wnodes[w];
                            let p = nodes[wn.node].pos;
                            // Deviation from the ideal development: the 3D
                            // distance between the stored position and the
                            // surface point of the node's own work coords.
                            let ideal = surface_point(wn.p2.x(), wn.p2.y());
                            let dev = ((p[0] - ideal[0]).powi(2)
                                + (p[1] - ideal[1]).powi(2)
                                + (p[2] - ideal[2]).powi(2))
                            .sqrt();
                            eprintln!(
                                "  {label}: p2=({:.6},{:.6}) node={}{} dev={dev:.3e} \
                                 pos=({:.9e},{:.9e},{:.9e})",
                                wn.p2.x(),
                                wn.p2.y(),
                                wn.node,
                                if wn.node < n_prerefine {
                                    " (pool)"
                                } else {
                                    " (split)"
                                },
                                p[0],
                                p[1],
                                p[2]
                            );
                        }
                        for (la, lb, i, j) in [
                            ("a", "b", t[0], t[1]),
                            ("b", "c", t[1], t[2]),
                            ("c", "a", t[2], t[0]),
                        ] {
                            let kind = kind_of(&wnodes[i], &wnodes[j], &boundary);
                            eprintln!("  edge {la}-{lb}: kind={kind:?}");
                        }
                        // Deep-chord localizer: every Chord-kind boundary
                        // entry whose 3D midpoint sits off the ideal
                        // development names a candidate F2a parent. Print
                        // the deepest with node ids + 3D endpoints so the
                        // producing yang output edge is identifiable by
                        // coordinates.
                        let mut deep: Vec<(f64, usize, usize)> = boundary
                            .iter()
                            .filter(|(_, k)| **k == PatchEdgeKind::Chord)
                            .map(|(&(i, j), _)| {
                                let (a, b) = (&nodes[i], &nodes[j]);
                                let mp2x = (a.p2.x() + b.p2.x()) / 2.0;
                                let mp2y = (a.p2.y() + b.p2.y()) / 2.0;
                                let ideal = surface_point(mp2x, mp2y);
                                let mid = [
                                    (a.pos[0] + b.pos[0]) / 2.0,
                                    (a.pos[1] + b.pos[1]) / 2.0,
                                    (a.pos[2] + b.pos[2]) / 2.0,
                                ];
                                let dev = ((mid[0] - ideal[0]).powi(2)
                                    + (mid[1] - ideal[1]).powi(2)
                                    + (mid[2] - ideal[2]).powi(2))
                                .sqrt();
                                (dev, i, j)
                            })
                            .collect();
                        deep.sort_by(|x, y| y.0.total_cmp(&x.0));
                        for &(dev, i, j) in deep.iter().take(8) {
                            let (a, b) = (&nodes[i], &nodes[j]);
                            eprintln!(
                                "  [deep-chord] dev={dev:.3e} n{i}{}–n{j}{} \
                                 pa=({:.9e},{:.9e},{:.9e}) pb=({:.9e},{:.9e},{:.9e})",
                                if i < n_prerefine { "" } else { "*" },
                                if j < n_prerefine { "" } else { "*" },
                                a.pos[0],
                                a.pos[1],
                                a.pos[2],
                                b.pos[0],
                                b.pos[1],
                                b.pos[2]
                            );
                        }
                    }
                    if let Some(prefix) = &census_prefix {
                        eprintln!("{prefix} fold=inverted");
                    }
                    return Err(fail(
                        "patch triangulation folded (inverted triangle) — KV9-F2: the                          unrolled ear-clip/refinement produced inward-facing geometry;                          loud instead of silently-wrong render output",
                    ));
                }
            }
        }
        out.indices.extend_from_slice(&[
            base + t[0] as u32,
            base + t[1] as u32,
            base + t[2] as u32,
        ]);
    }
    // PR-KV11 fold tripwire extension (KV7-F1/KV9-F2 class): a folded
    // unrolled triangulation can keep its 3D winding within the −0.1 radial
    // margin yet stack jittered sliver layers over one boundary strip — the
    // render edges then triple up after seam quantization and the closed
    // mesh goes non-manifold (the F0046 class). In the unrolled 2D domain a
    // valid triangulation is a planar subdivision: every non-sliver work
    // triangle has the SAME orientation sign. Mixed signs ⇒ a fold. Loud
    // failure beats silently-wrong render output (P9). Sub-resolution
    // slivers are excluded with the scale-relative band (KV8b pattern).
    {
        let mut max_c = 0.0_f64;
        for wn in &wnodes {
            max_c = max_c.max(wn.p2.x().abs()).max(wn.p2.y().abs());
        }
        let area_eps = 1e-12 * (1.0 + max_c) * (1.0 + max_c);
        let (mut pos_n, mut neg_n) = (0usize, 0usize);
        for t in &wtris {
            let (a2, b2, c2) = (wnodes[t[0]].p2, wnodes[t[1]].p2, wnodes[t[2]].p2);
            let area2 =
                (b2.x() - a2.x()) * (c2.y() - a2.y()) - (b2.y() - a2.y()) * (c2.x() - a2.x());
            if area2 > area_eps {
                pos_n += 1;
            } else if area2 < -area_eps {
                neg_n += 1;
            }
        }
        if pos_n > 0 && neg_n > 0 {
            if let Some(prefix) = &census_prefix {
                eprintln!("{prefix} fold=mixed2d");
            }
            return Err(fail(
                "patch triangulation folded (mixed 2D orientation) — KV7-F1/KV9-F2: \
                 the unrolled ear-clip/refinement self-overlapped; loud instead of \
                 silently-wrong render output",
            ));
        }
    }
    if let Some(prefix) = &census_prefix {
        eprintln!("{prefix} fold=0");
    }
    out.face_ranges.push(FaceRange {
        face: fid,
        start: range_start,
        count: out.indices.len() as u32 - range_start,
    });
    Ok(())
}

/// Altitude-to-edge ratio `√3 / 2` of an equilateral triangle.
const COLLAR_EQUILATERAL_ALTITUDE_RATIO: f64 = 0.866_025_403_784_438_6;
/// Minimum hole-edge-to-facet ratio `ds_0 / w_facet < 1/4` (`4 * ds_0 < w_facet`)
/// requiring ≥2 dyadic grading doublings (`ds_0 -> 2 ds_0 -> 4 ds_0 = w_facet`);
/// coarser holes stay byte-identical.
const COLLAR_FINE_HOLE_W_FACET_RATIO: f64 = 0.25;
/// Dimensionless minimum norm of the sum of two unit 2D edge normals (`prev + cur`)
/// before falling back to `cur` on near-`180°` spikes.
const COLLAR_UNIT_SUM_MIN_NORM: f64 = 1e-12;
/// Innermost collar step floor in multiples of `render_height_floor` so triangle
/// altitudes `(√3 / 2) * ds_min >= 2√3 * height_floor` clear `render_subresolution_triangle`.
const COLLAR_MIN_STEP_HEIGHT_FLOOR_MULT: f64 = 4.0;
/// Dyadic coarsening factor (`2.0`) per concentric ring (`ds_k = 2^k ds_min`).
const COLLAR_DYADIC_RATIO: f64 = 2.0;
/// Maximum dyadic ring index (`2^24 > 1.6e7`, spanning `MIN_FEATURE_SIZE` to `w_facet`).
const COLLAR_MAX_DYADIC_RINGS: i32 = 24;
/// Minimum sample count around a concentric collar ring (`30°` angular resolution).
const COLLAR_MIN_RING_SAMPLES: usize = 12;
/// Maximum sample count cap on a single collar ring.
const COLLAR_MAX_RING_SAMPLES: usize = 2048;
/// Standard equilateral half-step ring stagger (`0.5` on odd rings, `0.0` on even rings;
/// zero reflection-asymmetric phase stagger).
const COLLAR_ODD_RING_PHASE: f64 = 0.5;
/// Clearance from a collar ring to its own hole boundary (`0.5 * offset`, Voronoi bisector).
const COLLAR_OWN_HOLE_CLEAR_OFFSET_FRAC: f64 = 0.5;
/// The angular step a render sample `q` takes off a line of tangency: the
/// line runs along `t` through `v`, and `n` is the normal there of the face
/// the line lies in. A chord from the line to `q` lies `s·step/2` below the
/// tangent plane at tangent distance `s`, on any radius, so two renders
/// tangent along the line are ordered by this one number. Returns
/// `(s, step)`.
///
/// `None` for a sample on the line (no step), and for one that leaves the
/// tangent plane faster than it leaves the line — an edge of a sheet that
/// crosses the face there, not one tangent to it.
fn step_off_tangent_line(n: [f64; 3], t: [f64; 3], v: [f64; 3], q: [f64; 3]) -> Option<(f64, f64)> {
    let w = [
        n[1] * t[2] - n[2] * t[1],
        n[2] * t[0] - n[0] * t[2],
        n[0] * t[1] - n[1] * t[0],
    ];
    let dq = [q[0] - v[0], q[1] - v[1], q[2] - v[2]];
    let s = (dq[0] * w[0] + dq[1] * w[1] + dq[2] * w[2]).abs();
    let d = (dq[0] * n[0] + dq[1] * n[1] + dq[2] * n[2]).abs();
    (s > 0.0 && d < s).then(|| (s, 2.0 * d / s))
}

/// The least angular step the sheets tangent to face `fid` along the spur
/// `va → vb` take off it, read from the first render sample of every
/// boundary edge of another face that ends at either end of the spur
/// ([`step_off_tangent_line`]). `INFINITY` where no such edge leaves the
/// line tangentially.
///
/// An edge this face shares is on the face itself, not on a sheet tangent
/// to it. A sample so near the line that the render cannot hold the
/// crossing it could make is left out: at this face's regular spur step the
/// crossing lies at most `s·δ/4` under the tangent plane, and once that is
/// under the f32 render quantum the step it would ask of this face is one
/// no facet count reaches.
fn tangent_sheet_step(
    arena: &BrepArena,
    fid: FaceId,
    n_seg: u32,
    va: [f64; 3],
    vb: [f64; 3],
) -> Result<f64, KernelV2Error> {
    let face = arena.face(fid)?;
    let Some(surf) = &face.surface else {
        return Ok(f64::INFINITY);
    };
    let t = [vb[0] - va[0], vb[1] - va[1], vb[2] - va[2]];
    let tl = (t[0] * t[0] + t[1] * t[1] + t[2] * t[2]).sqrt();
    if !(tl.is_finite() && tl > 0.0) {
        return Ok(f64::INFINITY);
    }
    let t = [t[0] / tl, t[1] / tl, t[2] / tl];
    let delta = 2.0 * std::f64::consts::PI / f64::from(n_seg);
    let solid = arena.shell(face.shell)?.solid;
    let mut step = f64::INFINITY;
    for v in [va, vb] {
        let Some(n) = crate::signature::outward_normal_at(surf, Point3::new(v[0], v[1], v[2]))
        else {
            continue;
        };
        let scale = v[0].abs().max(v[1].abs()).max(v[2].abs()).max(1.0);
        let lin = 8.0 * f64::from(f32::EPSILON) * scale;
        for &sh in &arena.solid(solid)?.shells {
            for &f2 in &arena.shell(sh)?.faces {
                if f2 == fid {
                    continue;
                }
                let face2 = arena.face(f2)?;
                for lid in
                    std::iter::once(face2.outer_loop).chain(face2.inner_loops.iter().copied())
                {
                    for h2 in arena.loop_half_edges(lid)? {
                        let he2 = arena.half_edge(h2)?;
                        if arena.loop_(arena.half_edge(he2.twin)?.loop_id)?.face == fid {
                            continue;
                        }
                        let o = arena.vertex(he2.origin)?.point.as_array();
                        let e = arena
                            .vertex(arena.half_edge(he2.next)?.origin)?
                            .point
                            .as_array();
                        let (at_o, at_e) = (dist3(o, v) <= lin, dist3(e, v) <= lin);
                        if at_o == at_e {
                            continue;
                        }
                        let pts = boundary_half_edge_samples(arena, h2, n_seg)?;
                        let q = if at_o {
                            pts.first().map_or(e, |p| p.as_array())
                        } else {
                            pts.last().map_or(o, |p| p.as_array())
                        };
                        if let Some((s, b)) = step_off_tangent_line(n, t, v, q) {
                            if s * delta / 4.0 > lin {
                                step = step.min(b);
                            }
                        }
                    }
                }
            }
        }
    }
    Ok(step)
}

/// Clearance from collar/grid Steiner points to fixed outer/slit/peer-hole boundaries
/// (`0.5 * step`, keeping incident boundary triangle altitudes `>= 0.5 * step`).
const COLLAR_BOUNDARY_CLEAR_STEP_FRAC: f64 = 0.5;
/// Minimum chord separation between consecutive accepted points on the same collar ring
/// (`0.5 * ds_k`).
const COLLAR_RING_SELF_CLEAR_STEP_FRAC: f64 = 0.5;
/// Minimum separation `(1/3) * step` from any existing cavity vertex (the centroid-to-base
/// inradius fraction `(√3/6) / (√3/2) = 1/3` of an equilateral triangle).
const COLLAR_CAVITY_MIN_SEP_STEP_FRAC: f64 = 1.0 / 3.0;
/// Relative convergence tolerance `16 * ε_mach` for `ds_k` reaching `target_max`.
const COLLAR_TARGET_CONVERGED_REL_TOL: f64 = 16.0 * f64::EPSILON;
/// Vertical transition half-belt around `[hg.min_y - offset, hg.max_y + offset]` in
/// multiples of `w_facet` (`1.0 * w_facet`).
const COLLAR_BELT_HALF_BAND_W_FACET_MULT: f64 = 1.0;
/// Sparse outer-row vertical step cap outside the fine-hole belt (`4.0 * w_facet`).
const COLLAR_OUTER_ROW_MAX_W_FACET_MULT: f64 = 4.0;
/// Maximum sparse outer-row subdivisions across `v_span` (`v_span / 16`).
const COLLAR_OUTER_ROW_SPAN_DIV: f64 = 16.0;
/// Overlap fraction (`0.25 * w_facet`) where the `du = (√3/2) * w_facet` background
/// equilateral lattice meets the outermost `target_max = (√3/2) * w_facet` collar ring.
const COLLAR_EXCLUSION_OVERLAP_W_FACET_FRAC: f64 = 0.25;
/// Maximum visibility-walk steps from `hint_ti` before falling back to linear scan.
const COLLAR_WALK_MAX_STEPS: usize = 128;
/// Maximum Bowyer–Watson local Delaunay cavity size per Steiner insertion.
const COLLAR_MAX_CAVITY_TRIS: usize = 64;

/// Insert concentric dyadic Steiner collar rings around interior hole loops
/// whose boundary edge spacing `ds_0` is much finer than `w_facet`
/// (`ds_0 < COLLAR_FINE_HOLE_W_FACET_RATIO * w_facet`), maintaining exact 2D
/// orientation and Delaunay edge quality via incremental Lawson flips.
///
/// Measured necessity (`C0116`, `f4_small_loop_collar_render`): without graded
/// interior Steiner nodes, an interior hole with ~380 sub-facet edges (`ds_0 ≈
/// 1.4e-3 << w_facet ≈ 0.049`) fans needle triangles across the full `[0, 2πR] ×
/// [0, 2]` cylinder sheet to the `θ = 2π` seam; Pass-4 Rivara LEPP bisection then
/// splits one side of the `θ = 0 / 2π` seam 16 times (`17` non-manifold `f32`
/// render edges). Coarsening `ds_k = 2^k ds_min` up to `target_max = (√3/2) *
/// w_facet` into an equilateral `du = (√3/2) * w_facet`, `dv = (3/4) * w_facet`
/// lattice confines fine spacing to a narrow collar (all lattice chords `= du <
/// w_facet`) while leaving patches without fine holes byte-identical.
#[allow(clippy::too_many_arguments)]
fn insert_graded_hole_collars(
    pool_p2: &mut Vec<Point2>,
    pool_node: &mut Vec<usize>,
    pool_p3: &mut Vec<[f64; 3]>,
    nodes: &mut Vec<PatchNode>,
    cdt_tris: &mut Vec<[u32; 3]>,
    outer_cdt: &[u32],
    holes_cdt: &[Vec<u32>],
    slits: &[[u32; 2]],
    w_facet: f64,
    surface_point: &dyn Fn(f64, f64) -> [f64; 3],
) -> Result<(), &'static str> {
    if holes_cdt.is_empty() || cdt_tris.is_empty() || !(w_facet.is_finite() && w_facet > 0.0) {
        return Ok(());
    }

    let patch_scale = outer_cdt.iter().fold(w_facet, |acc, &idx| {
        let p = pool_p2[idx as usize];
        acc.max(p.x().abs()).max(p.y().abs())
    });
    let seg_len_eps = f64::EPSILON * patch_scale;
    let seg_len2_eps = seg_len_eps * seg_len_eps;

    let dist2_2d = |a: Point2, b: Point2| -> f64 {
        let dx = a.x() - b.x();
        let dy = a.y() - b.y();
        dx * dx + dy * dy
    };
    let pt_seg_dist2 = |p: Point2, a: Point2, b: Point2| -> f64 {
        let dx = b.x() - a.x();
        let dy = b.y() - a.y();
        let l2 = dx * dx + dy * dy;
        if l2 <= seg_len2_eps {
            return dist2_2d(p, a);
        }
        let t = (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / l2).clamp(0.0, 1.0);
        let qx = a.x() + t * dx;
        let qy = a.y() + t * dy;
        (p.x() - qx).powi(2) + (p.y() - qy).powi(2)
    };

    let mut fine_holes: Vec<(usize, f64, f64)> = Vec::new();
    for (hi, h_ids) in holes_cdt.iter().enumerate() {
        let m = h_ids.len();
        if m < 3 {
            continue;
        }
        let mut perim = 0.0_f64;
        for i in 0..m {
            let a = pool_p2[h_ids[i] as usize];
            let b = pool_p2[h_ids[(i + 1) % m] as usize];
            perim += dist2_2d(a, b).sqrt();
        }
        let ds0 = perim / (m as f64);
        if ds0 > 0.0 && ds0 < COLLAR_FINE_HOLE_W_FACET_RATIO * w_facet {
            fine_holes.push((hi, perim, ds0));
        }
    }
    if fine_holes.is_empty() {
        return Ok(());
    }

    // Collect boundary/slit segments with per-group AABBs.
    struct SegGroup {
        min_x: f64,
        max_x: f64,
        min_y: f64,
        max_y: f64,
        pts: Vec<Point2>,
        segs: Vec<(Point2, Point2)>,
    }
    let build_ring_group = |ids: &[u32]| -> SegGroup {
        let rm = ids.len();
        let mut pts = Vec::with_capacity(rm);
        let mut segs = Vec::with_capacity(rm);
        let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..rm {
            let a = pool_p2[ids[i] as usize];
            let b = pool_p2[ids[(i + 1) % rm] as usize];
            min_x = min_x.min(a.x());
            max_x = max_x.max(a.x());
            min_y = min_y.min(a.y());
            max_y = max_y.max(a.y());
            pts.push(a);
            segs.push((a, b));
        }
        SegGroup {
            min_x,
            max_x,
            min_y,
            max_y,
            pts,
            segs,
        }
    };
    let outer_group = build_ring_group(outer_cdt);
    let mut hole_groups: Vec<SegGroup> = Vec::with_capacity(holes_cdt.len());
    for h_ids in holes_cdt {
        hole_groups.push(build_ring_group(h_ids));
    }
    let slit_group = if slits.is_empty() {
        None
    } else {
        let (mut min_x, mut max_x) = (f64::INFINITY, f64::NEG_INFINITY);
        let (mut min_y, mut max_y) = (f64::INFINITY, f64::NEG_INFINITY);
        let mut segs = Vec::with_capacity(slits.len());
        for &[sa, sb] in slits {
            let (a, b) = (pool_p2[sa as usize], pool_p2[sb as usize]);
            min_x = min_x.min(a.x()).min(b.x());
            max_x = max_x.max(a.x()).max(b.x());
            min_y = min_y.min(a.y()).min(b.y());
            max_y = max_y.max(a.y()).max(b.y());
            segs.push((a, b));
        }
        Some(SegGroup {
            min_x,
            max_x,
            min_y,
            max_y,
            pts: Vec::new(),
            segs,
        })
    };

    let clears_group = |q: Point2, grp: &SegGroup, rad: f64, rad2: f64| -> bool {
        if q.x() < grp.min_x - rad
            || q.x() > grp.max_x + rad
            || q.y() < grp.min_y - rad
            || q.y() > grp.max_y + rad
        {
            return true;
        }
        grp.segs
            .iter()
            .all(|&(sa, sb)| pt_seg_dist2(q, sa, sb) >= rad2)
    };
    let outside_all_holes = |q: Point2| -> bool {
        for hg in &hole_groups {
            if q.x() >= hg.min_x
                && q.x() <= hg.max_x
                && q.y() >= hg.min_y
                && q.y() <= hg.max_y
                && hg.pts.len() >= 3
                && exact2d::point_strictly_inside(q, &hg.pts)
            {
                return false;
            }
        }
        true
    };

    let height_floor = render_height_floor(pool_p3.iter());
    let target_max = COLLAR_EQUILATERAL_ALTITUDE_RATIO * w_facet;
    let mut ring_batches: Vec<(f64, Vec<Point2>)> = Vec::new();
    let mut fine_hole_extents: Vec<(usize, f64)> = Vec::with_capacity(fine_holes.len());
    let mut belt_vmin = f64::INFINITY;
    let mut belt_vmax = f64::NEG_INFINITY;

    for &(hi, perim, ds0) in &fine_holes {
        let hg = &hole_groups[hi];
        let h_pts = &hg.pts;
        let m = h_pts.len();
        let mut area2 = 0.0_f64;
        let mut seg_len = Vec::with_capacity(m);
        let mut cum_s = Vec::with_capacity(m + 1);
        cum_s.push(0.0);
        for i in 0..m {
            let a = h_pts[i];
            let b = h_pts[(i + 1) % m];
            area2 += a.x() * b.y() - b.x() * a.y();
            let l = dist2_2d(a, b).sqrt();
            seg_len.push(l);
            cum_s.push(cum_s[i] + l);
        }
        let out_sign = if area2 <= 0.0 { 1.0 } else { -1.0 };
        let mut e_nrm: Vec<[f64; 2]> = Vec::with_capacity(m);
        for i in 0..m {
            let a = h_pts[i];
            let b = h_pts[(i + 1) % m];
            let l = seg_len[i];
            if l > seg_len_eps {
                e_nrm.push([
                    out_sign * (-(b.y() - a.y())) / l,
                    out_sign * (b.x() - a.x()) / l,
                ]);
            } else {
                e_nrm.push([0.0, 0.0]);
            }
        }
        let mut v_nrm: Vec<[f64; 2]> = Vec::with_capacity(m);
        for i in 0..m {
            let prev = e_nrm[(i + m - 1) % m];
            let cur = e_nrm[i];
            let sx = prev[0] + cur[0];
            let sy = prev[1] + cur[1];
            let sl = (sx * sx + sy * sy).sqrt();
            if sl > COLLAR_UNIT_SUM_MIN_NORM {
                v_nrm.push([sx / sl, sy / sl]);
            } else {
                v_nrm.push(cur);
            }
        }

        let ds_min = (COLLAR_MIN_STEP_HEIGHT_FLOOR_MULT * height_floor)
            .max(COLLAR_DYADIC_RATIO * ds0)
            .min(target_max);
        let mut offset = 0.0_f64;
        for k in 0..=COLLAR_MAX_DYADIC_RINGS {
            let ds_k = (ds_min * COLLAR_DYADIC_RATIO.powi(k)).min(target_max);
            offset += COLLAR_EQUILATERAL_ALTITUDE_RATIO * ds_k;
            let tube_len = perim + 2.0 * std::f64::consts::PI * offset;
            let n_k = ((tube_len / ds_k).round() as usize)
                .clamp(COLLAR_MIN_RING_SAMPLES, COLLAR_MAX_RING_SAMPLES);
            let phase = if k % 2 == 1 {
                COLLAR_ODD_RING_PHASE
            } else {
                0.0
            };
            let own_clear = COLLAR_OWN_HOLE_CLEAR_OFFSET_FRAC * offset;
            let own_clear2 = own_clear * own_clear;
            let other_clear = COLLAR_BOUNDARY_CLEAR_STEP_FRAC * ds_k.min(offset);
            let other_clear2 = other_clear * other_clear;
            let self_clear2 = (COLLAR_RING_SELF_CLEAR_STEP_FRAC * ds_k).powi(2);
            let mut ring_pts: Vec<Point2> = Vec::with_capacity(n_k);

            for j in 0..n_k {
                let s_target = ((j as f64 + phase) / (n_k as f64)) * perim;
                let seg_i = cum_s
                    .partition_point(|&cs| cs <= s_target)
                    .saturating_sub(1)
                    .min(m - 1);
                let t = if seg_len[seg_i] > seg_len_eps {
                    ((s_target - cum_s[seg_i]) / seg_len[seg_i]).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let next_i = (seg_i + 1) % m;
                let bx = h_pts[seg_i].x() + t * (h_pts[next_i].x() - h_pts[seg_i].x());
                let by = h_pts[seg_i].y() + t * (h_pts[next_i].y() - h_pts[seg_i].y());
                let nx = v_nrm[seg_i][0] + t * (v_nrm[next_i][0] - v_nrm[seg_i][0]);
                let ny = v_nrm[seg_i][1] + t * (v_nrm[next_i][1] - v_nrm[seg_i][1]);
                let nl = (nx * nx + ny * ny).sqrt();
                if nl <= COLLAR_UNIT_SUM_MIN_NORM {
                    continue;
                }
                let q = Point2::new(bx + offset * (nx / nl), by + offset * (ny / nl));
                if q.x() <= outer_group.min_x
                    || q.x() >= outer_group.max_x
                    || q.y() <= outer_group.min_y
                    || q.y() >= outer_group.max_y
                {
                    continue;
                }
                if ring_pts.iter().any(|&rp| dist2_2d(q, rp) < self_clear2) {
                    continue;
                }
                if !clears_group(q, &outer_group, other_clear, other_clear2) {
                    continue;
                }
                if let Some(sg) = &slit_group {
                    if !clears_group(q, sg, other_clear, other_clear2) {
                        continue;
                    }
                }
                let mut ok = true;
                for (ohi, ohg) in hole_groups.iter().enumerate() {
                    let (rad, rad2) = if ohi == hi {
                        (own_clear, own_clear2)
                    } else {
                        (other_clear, other_clear2)
                    };
                    if !clears_group(q, ohg, rad, rad2) {
                        ok = false;
                        break;
                    }
                }
                if !ok || !outside_all_holes(q) {
                    continue;
                }
                ring_pts.push(q);
            }
            if !ring_pts.is_empty() {
                ring_batches.push((ds_k, ring_pts));
            }
            if ds_k >= target_max * (1.0 - COLLAR_TARGET_CONVERGED_REL_TOL) {
                break;
            }
        }
        fine_hole_extents.push((hi, offset));
        belt_vmin = belt_vmin.min(hg.min_y - offset - COLLAR_BELT_HALF_BAND_W_FACET_MULT * w_facet);
        belt_vmax = belt_vmax.max(hg.max_y + offset + COLLAR_BELT_HALF_BAND_W_FACET_MULT * w_facet);
    }

    // Coarse-to-fine candidate schedule:
    // 1. Equilateral horizontal rows (`du = target_max = (√3/2) * w_facet`,
    //    `dv_belt = (√3/2) * du = (3/4) * w_facet` inside `[belt_vmin, belt_vmax]`
    //    so all three edges of every belt triangle equal `du < w_facet`, and
    //    bounded `dv_outer` outside) so zero high-aspect generator ribbons reach
    //    the collar or the `θ = 0 / 2π` cylinder seam.
    // 2. Collar rings sorted from largest `ds_k` down to smallest `ds_k` (`k_max -> 0`).
    let mut candidates: Vec<(Point2, f64)> = Vec::new();
    let row_inset = COLLAR_BOUNDARY_CLEAR_STEP_FRAC * target_max;
    let grid_clear = COLLAR_CAVITY_MIN_SEP_STEP_FRAC * target_max;
    let u_lo = outer_group.min_x + row_inset;
    let u_hi = outer_group.max_x - row_inset;
    if u_hi > u_lo {
        let n_u = ((u_hi - u_lo) / target_max).ceil().max(1.0) as usize;
        let du = (u_hi - u_lo) / (n_u as f64);
        let dv_belt = COLLAR_EQUILATERAL_ALTITUDE_RATIO * du;
        let v_span = (outer_group.max_y - outer_group.min_y).max(0.0);
        let dv_outer =
            (COLLAR_OUTER_ROW_MAX_W_FACET_MULT * w_facet).max(v_span / COLLAR_OUTER_ROW_SPAN_DIV);
        let grid_clear2 = grid_clear * grid_clear;
        let mut v_cur = outer_group.min_y + row_inset;
        let v_end = outer_group.max_y - row_inset;
        let mut row_idx = 0usize;
        while v_cur <= v_end {
            let (col_count, phase_u) = if row_idx % 2 == 1 {
                (n_u, COLLAR_ODD_RING_PHASE)
            } else {
                (n_u + 1, 0.0)
            };
            let mut row_pts: Vec<Point2> = Vec::with_capacity(col_count);
            for col in 0..col_count {
                let u_cur = u_lo + ((col as f64) + phase_u) * du;
                let q = Point2::new(u_cur, v_cur);
                let mut ok = clears_group(q, &outer_group, grid_clear, grid_clear2);
                if ok {
                    if let Some(sg) = &slit_group {
                        ok = clears_group(q, sg, grid_clear, grid_clear2);
                    }
                }
                if ok {
                    for (ohi, ohg) in hole_groups.iter().enumerate() {
                        if !clears_group(q, ohg, grid_clear, grid_clear2) {
                            ok = false;
                            break;
                        }
                        if let Some(&(_, col_off)) =
                            fine_hole_extents.iter().find(|&&(fhi, _)| fhi == ohi)
                        {
                            let excl = (col_off - COLLAR_EXCLUSION_OVERLAP_W_FACET_FRAC * w_facet)
                                .max(grid_clear);
                            if !clears_group(q, ohg, excl, excl * excl) {
                                ok = false;
                                break;
                            }
                        }
                    }
                }
                if ok && outside_all_holes(q) {
                    row_pts.push(q);
                }
            }
            if row_idx % 2 == 1 {
                row_pts.reverse();
            }
            let min_sep2 = (COLLAR_CAVITY_MIN_SEP_STEP_FRAC * du).powi(2);
            for q in row_pts {
                candidates.push((q, min_sep2));
            }
            let in_belt = v_cur + dv_belt >= belt_vmin && v_cur <= belt_vmax;
            v_cur += if in_belt {
                dv_belt
            } else if v_cur < belt_vmin {
                dv_outer.min((belt_vmin - v_cur).max(dv_belt))
            } else {
                dv_outer
            };
            row_idx += 1;
        }
    }

    ring_batches.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (ds_k, pts) in ring_batches {
        let min_sep2 = (COLLAR_CAVITY_MIN_SEP_STEP_FRAC * ds_k).powi(2);
        for q in pts {
            candidates.push((q, min_sep2));
        }
    }
    if candidates.is_empty() {
        return Ok(());
    }

    let mut fixed_edges: std::collections::BTreeSet<(u32, u32)> = std::collections::BTreeSet::new();
    let add_ring = |ring: &[u32], set: &mut std::collections::BTreeSet<(u32, u32)>| {
        let rm = ring.len();
        for i in 0..rm {
            let (a, b) = (ring[i], ring[(i + 1) % rm]);
            set.insert((a.min(b), a.max(b)));
        }
    };
    add_ring(outer_cdt, &mut fixed_edges);
    for h_ids in holes_cdt {
        add_ring(h_ids, &mut fixed_edges);
    }
    for &[sa, sb] in slits {
        fixed_edges.insert((sa.min(sb), sa.max(sb)));
    }

    let ukey = |a: u32, b: u32| -> (u32, u32) { (a.min(b), a.max(b)) };
    let mut edge_adj: std::collections::BTreeMap<(u32, u32), [Option<usize>; 2]> =
        std::collections::BTreeMap::new();
    let adj_insert = |adj: &mut std::collections::BTreeMap<(u32, u32), [Option<usize>; 2]>,
                      a: u32,
                      b: u32,
                      ti: usize| {
        let entry = adj.entry(ukey(a, b)).or_insert([None, None]);
        if entry[0].is_none() || entry[0] == Some(ti) {
            entry[0] = Some(ti);
        } else {
            entry[1] = Some(ti);
        }
    };
    let adj_remove = |adj: &mut std::collections::BTreeMap<(u32, u32), [Option<usize>; 2]>,
                      a: u32,
                      b: u32,
                      ti: usize| {
        let k = ukey(a, b);
        if let Some(entry) = adj.get_mut(&k) {
            if entry[0] == Some(ti) {
                entry[0] = entry[1].take();
            } else if entry[1] == Some(ti) {
                entry[1] = None;
            }
            if entry[0].is_none() && entry[1].is_none() {
                adj.remove(&k);
            }
        }
    };

    for (ti, t) in cdt_tris.iter().enumerate() {
        adj_insert(&mut edge_adj, t[0], t[1], ti);
        adj_insert(&mut edge_adj, t[1], t[2], ti);
        adj_insert(&mut edge_adj, t[2], t[0], ti);
    }

    let tri_refused = |pa: [f64; 3], pb: [f64; 3], pc: [f64; 3]| -> bool {
        f32_render_degenerate(pa, pb, pc) || render_subresolution_triangle(pa, pb, pc, height_floor)
    };
    let locate_seed = |q: Point2,
                       ti: usize,
                       tris: &[[u32; 3]],
                       p2: &[Point2],
                       fixed: &std::collections::BTreeSet<(u32, u32)>,
                       adj: &std::collections::BTreeMap<(u32, u32), [Option<usize>; 2]>|
     -> Option<Vec<usize>> {
        let t = tris[ti];
        let (pa, pb, pc) = (p2[t[0] as usize], p2[t[1] as usize], p2[t[2] as usize]);
        let min_x = pa.x().min(pb.x()).min(pc.x());
        let max_x = pa.x().max(pb.x()).max(pc.x());
        let min_y = pa.y().min(pb.y()).min(pc.y());
        let max_y = pa.y().max(pb.y()).max(pc.y());
        if q.x() < min_x || q.x() > max_x || q.y() < min_y || q.y() > max_y {
            return None;
        }
        let o0 = exact2d::orient2d(pa, pb, q);
        let o1 = exact2d::orient2d(pb, pc, q);
        let o2 = exact2d::orient2d(pc, pa, q);
        if o0 == std::cmp::Ordering::Greater
            && o1 == std::cmp::Ordering::Greater
            && o2 == std::cmp::Ordering::Greater
        {
            return Some(vec![ti]);
        }
        // Collinear hit on a single non-fixed interior edge -> 2-triangle seed.
        let eq_edge = match (o0, o1, o2) {
            (
                std::cmp::Ordering::Equal,
                std::cmp::Ordering::Greater,
                std::cmp::Ordering::Greater,
            ) => Some((t[0], t[1])),
            (
                std::cmp::Ordering::Greater,
                std::cmp::Ordering::Equal,
                std::cmp::Ordering::Greater,
            ) => Some((t[1], t[2])),
            (
                std::cmp::Ordering::Greater,
                std::cmp::Ordering::Greater,
                std::cmp::Ordering::Equal,
            ) => Some((t[2], t[0])),
            _ => None,
        }?;
        let ek = ukey(eq_edge.0, eq_edge.1);
        if fixed.contains(&ek) {
            return None;
        }
        let tj = adj
            .get(&ek)
            .and_then(|pair| pair.iter().flatten().copied().find(|&c| c != ti))?;
        let tb = tris[tj];
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (u, v) = (tb[i], tb[j]);
            if ukey(u, v) == ek {
                continue;
            }
            if exact2d::orient2d(p2[u as usize], p2[v as usize], q) != std::cmp::Ordering::Greater {
                return None;
            }
        }
        Some(vec![ti, tj])
    };

    let extract_cavity_boundary =
        |cav: &[usize],
         tris: &[[u32; 3]],
         fixed: &std::collections::BTreeSet<(u32, u32)>,
         adj: &std::collections::BTreeMap<(u32, u32), [Option<usize>; 2]>|
         -> Vec<(u32, u32, usize)> {
            let mut bnd = Vec::with_capacity(cav.len() + 2);
            for &ct in cav {
                let t = tris[ct];
                for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                    let (ea, eb) = (t[i], t[j]);
                    let ek = ukey(ea, eb);
                    let twin_in_cav = if fixed.contains(&ek) {
                        false
                    } else {
                        adj.get(&ek)
                            .and_then(|pair| pair.iter().flatten().copied().find(|&c| c != ct))
                            .is_some_and(|nb| cav.contains(&nb))
                    };
                    if !twin_in_cav {
                        bnd.push((ea, eb, ct));
                    }
                }
            }
            bnd
        };

    let valid_star_disk =
        |cav: &[usize], bnd: &[(u32, u32, usize)], q: Point2, p2: &[Point2]| -> bool {
            let b = bnd.len();
            if b < 3 || cav.len() + 2 != b {
                return false;
            }
            for &(ea, eb, _) in bnd {
                if exact2d::orient2d(p2[ea as usize], p2[eb as usize], q)
                    != std::cmp::Ordering::Greater
                {
                    return false;
                }
            }
            // Verify single closed boundary cycle (`B == V_bnd` and one connected loop).
            let mut cur = bnd[0].0;
            let start = cur;
            for step in 0..b {
                let mut next_v: Option<u32> = None;
                for &(ea, eb, _) in bnd {
                    if ea == cur {
                        if next_v.is_some() {
                            return false; // pinched boundary vertex (out-degree > 1)
                        }
                        next_v = Some(eb);
                    }
                }
                let Some(nv) = next_v else {
                    return false;
                };
                cur = nv;
                if cur == start {
                    return step + 1 == b;
                }
            }
            false
        };

    let mut hint_ti = 0usize;
    let mut cav: Vec<usize> = Vec::with_capacity(COLLAR_MAX_CAVITY_TRIS);
    for (q, min_sep2) in candidates {
        let mut seed_opt: Option<Vec<usize>> = None;
        if hint_ti < cdt_tris.len() {
            let mut cur = hint_ti;
            for _ in 0..COLLAR_WALK_MAX_STEPS {
                if let Some(s) = locate_seed(q, cur, cdt_tris, pool_p2, &fixed_edges, &edge_adj) {
                    seed_opt = Some(s);
                    break;
                }
                let t = cdt_tris[cur];
                let mut worst_e: Option<(u32, u32, f64)> = None;
                for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                    let (va, vb) = (t[i], t[j]);
                    let (pa, pb) = (pool_p2[va as usize], pool_p2[vb as usize]);
                    let cross =
                        (pb.x() - pa.x()) * (q.y() - pa.y()) - (pb.y() - pa.y()) * (q.x() - pa.x());
                    if cross < 0.0 && worst_e.is_none_or(|w| cross < w.2) {
                        worst_e = Some((va, vb, cross));
                    }
                }
                let Some((va, vb, _)) = worst_e else {
                    break;
                };
                let ek = ukey(va, vb);
                if fixed_edges.contains(&ek) {
                    break;
                }
                let next = edge_adj
                    .get(&ek)
                    .and_then(|adj| adj.iter().flatten().copied().find(|&cand| cand != cur));
                let Some(nxt) = next else {
                    break;
                };
                cur = nxt;
            }
        }
        if seed_opt.is_none() {
            for ti in 0..cdt_tris.len() {
                if let Some(s) = locate_seed(q, ti, cdt_tris, pool_p2, &fixed_edges, &edge_adj) {
                    seed_opt = Some(s);
                    break;
                }
            }
        }
        let Some(seed) = seed_opt else {
            continue;
        };

        // Expand exact constrained Bowyer-Watson Delaunay cavity around `seed`.
        cav.clear();
        cav.extend_from_slice(&seed);
        let mut head = 0usize;
        while head < cav.len() && cav.len() < COLLAR_MAX_CAVITY_TRIS {
            let ct = cav[head];
            head += 1;
            let t = cdt_tris[ct];
            for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
                let ek = ukey(t[i], t[j]);
                if fixed_edges.contains(&ek) {
                    continue;
                }
                let Some(nb) = edge_adj
                    .get(&ek)
                    .and_then(|pair| pair.iter().flatten().copied().find(|&c| c != ct))
                else {
                    continue;
                };
                if cav.contains(&nb) {
                    continue;
                }
                let nt = cdt_tris[nb];
                if exact2d::incircle(
                    pool_p2[nt[0] as usize],
                    pool_p2[nt[1] as usize],
                    pool_p2[nt[2] as usize],
                    q,
                ) == std::cmp::Ordering::Greater
                {
                    cav.push(nb);
                    if cav.len() >= COLLAR_MAX_CAVITY_TRIS {
                        break;
                    }
                }
            }
        }

        // Enforce minimum vertex spacing against all cavity vertices.
        if cav.iter().any(|&ct| {
            cdt_tris[ct]
                .iter()
                .any(|&vi| dist2_2d(pool_p2[vi as usize], q) < min_sep2)
        }) {
            continue;
        }

        // Prune any cavity triangle whose boundary edge is not strictly star-visible from `q`.
        let mut bnd = extract_cavity_boundary(&cav, cdt_tris, &fixed_edges, &edge_adj);
        while cav.len() > seed.len() {
            let bad_owner = bnd.iter().find_map(|&(ea, eb, owner)| {
                (!seed.contains(&owner)
                    && exact2d::orient2d(pool_p2[ea as usize], pool_p2[eb as usize], q)
                        != std::cmp::Ordering::Greater)
                    .then_some(owner)
            });
            let Some(bad) = bad_owner else {
                break;
            };
            cav.retain(|&c| c != bad);
            bnd = extract_cavity_boundary(&cav, cdt_tris, &fixed_edges, &edge_adj);
        }

        if !valid_star_disk(&cav, &bnd, q, pool_p2) {
            cav.clear();
            cav.extend_from_slice(&seed);
            bnd = extract_cavity_boundary(&cav, cdt_tris, &fixed_edges, &edge_adj);
            if !valid_star_disk(&cav, &bnd, q, pool_p2) {
                continue;
            }
        }

        let pos = surface_point(q.x(), q.y());
        if bnd
            .iter()
            .any(|&(ea, eb, _)| tri_refused(pool_p3[ea as usize], pool_p3[eb as usize], pos))
        {
            continue;
        }

        let node_idx = nodes.len();
        nodes.push(PatchNode { p2: q, pos });
        let p_idx = pool_p2.len() as u32;
        pool_p2.push(q);
        pool_node.push(node_idx);
        pool_p3.push(pos);

        for &ct in &cav {
            let tr = cdt_tris[ct];
            adj_remove(&mut edge_adj, tr[0], tr[1], ct);
            adj_remove(&mut edge_adj, tr[1], tr[2], ct);
            adj_remove(&mut edge_adj, tr[2], tr[0], ct);
        }

        let c_len = cav.len();
        for (bi, &(ea, eb, _)) in bnd.iter().enumerate() {
            let new_tri = [ea, eb, p_idx];
            let slot = if bi < c_len {
                let s = cav[bi];
                cdt_tris[s] = new_tri;
                s
            } else {
                let s = cdt_tris.len();
                cdt_tris.push(new_tri);
                s
            };
            adj_insert(&mut edge_adj, new_tri[0], new_tri[1], slot);
            adj_insert(&mut edge_adj, new_tri[1], new_tri[2], slot);
            adj_insert(&mut edge_adj, new_tri[2], new_tri[0], slot);
        }
        hint_ti = cav[0];
    }

    grid_degeneracy_flip_pass(cdt_tris, pool_p2, pool_p3, &|i, j| {
        fixed_edges.contains(&(i.min(j), i.max(j)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 30° half-angle cone, the R0017 anchor's shape.
    fn cone(r_unroll: f64) -> IsoDev {
        IsoDev::new(
            &DevSurface::Cone {
                tan_half_angle: (30.0f64).to_radians().tan(),
            },
            r_unroll,
        )
    }

    fn chart_dist2(a: Point2, b: Point2) -> f64 {
        let (dx, dy) = (a.x() - b.x(), a.y() - b.y());
        dx * dx + dy * dy
    }

    #[test]
    fn cylinder_chart_is_already_isometric() {
        // The (θ·r, h) chart of a cylinder IS its isometric development, so
        // the surface metric must be the plain chart one, exactly.
        let iso = IsoDev::new(&DevSurface::Cylinder { radius: 7.0 }, 7.0);
        assert!(!iso.active);
        let (a, b) = (Point2::new(-3.0, 11.0), Point2::new(5.0, 2.0));
        assert_eq!(iso.dist2(a, b), chart_dist2(a, b));
    }

    #[test]
    fn cone_same_generator_distance_is_slant_length() {
        // Two points on one generator (equal θ) are `Δv / cos α` apart on the
        // surface — the chart, which measures |Δv|, understates by 1/cos α.
        let iso = cone(4000.0);
        let (a, b) = (Point2::new(120.0, 3000.0), Point2::new(120.0, 5000.0));
        let want = 2000.0 / (30.0f64).to_radians().cos();
        let got = iso.dist2(a, b).sqrt();
        assert!((got - want).abs() < 1e-9, "got {got} want {want}");
        assert!(iso.dist2(a, b) > chart_dist2(a, b));
    }

    #[test]
    fn cone_same_height_short_arc_matches_circumferential_arc_length() {
        // At height v the on-surface radius is v·tanα, so a small Δθ spans an
        // arc of v·tanα·Δθ — while the chart calls it Δθ·r_unroll. The two
        // agree only where v·tanα == r_unroll; this is the varying u-scale
        // that makes the working chart non-isometric on a cone.
        let r_unroll = 4000.0;
        let iso = cone(r_unroll);
        let (v, dtheta) = (5000.0, 1.0e-4);
        let du = dtheta * r_unroll;
        let (a, b) = (Point2::new(0.0, v), Point2::new(du, v));
        let want = v * (30.0f64).to_radians().tan() * dtheta;
        let got = iso.dist2(a, b).sqrt();
        assert!((got - want).abs() < 1e-6 * want, "got {got} want {want}");
        // The chart overstates here: v·tanα (2886.8) < r_unroll (4000).
        assert!(got < chart_dist2(a, b).sqrt());
    }

    #[test]
    fn cone_distance_is_wrap_safe_beyond_half_a_turn() {
        // A patch unwrapped across the seam has |u| > π·r_unroll, so the
        // developed angle φ leaves (−π, π]. Working from the RELATIVE Δφ keeps
        // the metric continuous there: translating both points by a whole
        // extra turn must not change the distance.
        let r_unroll = 4000.0;
        let iso = cone(r_unroll);
        let turn = 2.0 * std::f64::consts::PI * r_unroll;
        let (a, b) = (Point2::new(100.0, 5000.0), Point2::new(900.0, 5200.0));
        let (a2, b2) = (
            Point2::new(a.x() + turn, a.y()),
            Point2::new(b.x() + turn, b.y()),
        );
        assert!((iso.dist2(a, b) - iso.dist2(a2, b2)).abs() < 1e-6);
    }

    #[test]
    fn cone_falls_back_to_the_chart_at_or_behind_the_apex() {
        // ρ ≤ 0 is the apex/other nappe: no usable polar development, so the
        // metric degrades to exactly the chart one rather than yielding a NaN.
        let iso = cone(4000.0);
        let (a, b) = (Point2::new(100.0, -50.0), Point2::new(900.0, 5200.0));
        assert_eq!(iso.dist2(a, b), chart_dist2(a, b));
    }

    #[test]
    fn degenerate_cone_falls_back_to_the_chart() {
        // α → 0 has no developed angle at all (dphi_du == 0).
        let iso = IsoDev::new(
            &DevSurface::Cone {
                tan_half_angle: 0.0,
            },
            4000.0,
        );
        assert!(!iso.active);
        let (a, b) = (Point2::new(1.0, 2.0), Point2::new(4.0, 6.0));
        assert_eq!(iso.dist2(a, b), 25.0);
    }

    /// A sample of a circle of radius `r` tangent to the plane z = 0 along
    /// the x axis, at angle β round it, steps `2·tan(β/2)` off the line —
    /// β itself to second order, whatever the radius.
    #[test]
    fn a_tangent_circles_sample_steps_its_own_angle_off_the_line() {
        let (n, t, v) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.3, 0.0, 0.0]);
        for r in [0.5_f64, 1.0, 40.0] {
            for beta in [0.019_f64, 0.0694, 0.0885] {
                let q = [0.3, r * beta.sin(), -r * (1.0 - beta.cos())];
                let (s, step) = step_off_tangent_line(n, t, v, q).unwrap();
                assert!(
                    (s - r * beta.sin()).abs() < 1e-12,
                    "r={r} beta={beta}: s={s}"
                );
                assert!(
                    (step - 2.0 * (beta / 2.0).tan()).abs() < 1e-12,
                    "r={r} beta={beta}: step={step}"
                );
            }
        }
    }

    /// A point along the line has no step, and an edge that leaves the
    /// tangent plane faster than it leaves the line is not tangent to it.
    #[test]
    fn a_sample_on_the_line_or_leaving_it_steeply_has_no_step() {
        let (n, t, v) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 0.0]);
        assert!(step_off_tangent_line(n, t, v, [0.7, 0.0, 0.0]).is_none());
        assert!(step_off_tangent_line(n, t, v, [0.0, 0.1, -0.2]).is_none());
        assert!(step_off_tangent_line(n, t, v, [0.0, 0.0, -0.2]).is_none());
        assert!(step_off_tangent_line(n, t, v, [0.4, 0.1, -0.01]).is_some());
    }

    #[test]
    fn graded_hole_collar_shields_micro_hole_and_leaves_coarse_hole_untouched() {
        let r = 0.3_f64;
        let w_facet = 0.03_f64;
        let surf = |u: f64, v: f64| -> [f64; 3] {
            let th = u / r;
            [r * th.cos(), r * th.sin(), v]
        };

        let build_case = |hole_r: f64, hole_n: usize| {
            let mut pool_p2 = Vec::new();
            let mut pool_node = Vec::new();
            let mut pool_p3 = Vec::new();
            let mut nodes = Vec::new();
            let mut push_pt = |u: f64, v: f64| -> u32 {
                let p2 = Point2::new(u, v);
                let pos = surf(u, v);
                let nid = nodes.len();
                nodes.push(PatchNode { p2, pos });
                let idx = pool_p2.len() as u32;
                pool_p2.push(p2);
                pool_node.push(nid);
                pool_p3.push(pos);
                idx
            };

            let mut outer_cdt = Vec::new();
            let n_rim = 60usize;
            for i in 0..=n_rim {
                let u = -0.9 + 1.8 * (i as f64) / (n_rim as f64);
                outer_cdt.push(push_pt(u, 0.0));
            }
            for i in 0..=n_rim {
                let u = 0.9 - 1.8 * (i as f64) / (n_rim as f64);
                outer_cdt.push(push_pt(u, 3.0));
            }

            // CW interior hole centered at (0.0, 1.5).
            let mut hole_cdt = Vec::with_capacity(hole_n);
            for i in 0..hole_n {
                let ang = -2.0 * std::f64::consts::PI * (i as f64) / (hole_n as f64);
                hole_cdt.push(push_pt(hole_r * ang.cos(), 1.5 + hole_r * ang.sin()));
            }
            let holes_cdt = vec![hole_cdt];
            let (tris, slits) =
                triangulate_with_pinch_split(&pool_p2, &pool_p3, &outer_cdt, &holes_cdt)
                    .expect("initial cdt");
            (
                pool_p2, pool_node, pool_p3, nodes, tris, outer_cdt, holes_cdt, slits,
            )
        };

        // 1. Coarse hole (`ds0 ≈ 0.026`, `4 * ds0 > w_facet`): untouched.
        let (mut p2, mut pn, mut p3, mut nds, mut tris, outer, holes, slits) = build_case(0.05, 12);
        let n_before = p2.len();
        insert_graded_hole_collars(
            &mut p2, &mut pn, &mut p3, &mut nds, &mut tris, &outer, &holes, &slits, w_facet, &surf,
        )
        .expect("coarse hole");
        assert_eq!(p2.len(), n_before, "coarse hole must remain byte-identical");

        // 2. Micro-hole (`hole_r = 6e-5`, `ds0 ≈ 1.57e-5 << w_facet`, C0118 class):
        //    hole vertices are shielded by concentric collars (no rim-length spokes),
        //    every triangle is strictly CCW, and total 2D area is preserved.
        let (mut p2, mut pn, mut p3, mut nds, mut tris, outer, holes, slits) =
            build_case(6.0e-5, 24);
        let hole_set: std::collections::BTreeSet<u32> = holes[0].iter().copied().collect();
        let area_sum = |ts: &[[u32; 3]], pts: &[Point2]| -> f64 {
            ts.iter()
                .map(|t| {
                    let (a, b, c) = (pts[t[0] as usize], pts[t[1] as usize], pts[t[2] as usize]);
                    0.5 * ((b.x() - a.x()) * (c.y() - a.y()) - (b.y() - a.y()) * (c.x() - a.x()))
                })
                .sum()
        };
        let area_before = area_sum(&tris, &p2);
        insert_graded_hole_collars(
            &mut p2, &mut pn, &mut p3, &mut nds, &mut tris, &outer, &holes, &slits, w_facet, &surf,
        )
        .expect("micro hole collar");
        let area_after = area_sum(&tris, &p2);
        assert!(
            (area_after - area_before).abs() < 1e-11,
            "domain area drifted: before={area_before} after={area_after}"
        );
        let mut max_hole_spoke = 0.0_f64;
        for &t in &tris {
            let (a, b, c) = (p2[t[0] as usize], p2[t[1] as usize], p2[t[2] as usize]);
            assert_eq!(
                exact2d::orient2d(a, b, c),
                std::cmp::Ordering::Greater,
                "every post-collar triangle must be strictly CCW"
            );
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                if hole_set.contains(&u) || hole_set.contains(&v) {
                    let d = chart_dist2(p2[u as usize], p2[v as usize]).sqrt();
                    max_hole_spoke = max_hole_spoke.max(d);
                }
            }
        }
        assert!(
            max_hole_spoke < 5.0e-4,
            "micro-hole must be shielded from far rims (max incident edge = {max_hole_spoke:e})"
        );
    }
}

//! Stage 4 — relocation of mesh intersection points onto exact curves
//! (Yang §4.4.1) + §4.5.3 reversed-intersection correction primitives
//! (extracted verbatim from lib.rs — spec
//! `specs/yang_rs_lib_decomposition.md`, increment 5).

#[allow(clippy::wildcard_imports)]
use crate::param_surface::ParamSurface;
use crate::*;

// =========================================================================
// PR-YR10 — Stage 4: relocate mesh intersection points onto exact curves
// (Yang §4.4.1 mesh updating) + §4.5.3 reversed-intersection correction.
// =========================================================================

/// PR-YR10 (spec §4.3): closed-form radial projection of `p` onto the exact
/// `Circle { center, normal, radius }`. Returns `(proj, t)` where `t` is the
/// angle in the circle's `ortho_basis(normal)` frame — the SAME frame Stage-1
/// sampling and [`BRep::eval_source`] use, so a relocated vertex tagged
/// `BRepEdge { edge, t }` round-trips exactly.
///
/// `Err(OnAxis)` when the point's radial component is below `MIN_FEATURE_SIZE`
/// (the projection direction is undefined on the axis). No Newton, no tolerance
/// widening (P9).
pub(crate) fn project_onto_circle(
    p: Point3,
    center: Point3,
    normal: Vector3,
    radius: f64,
) -> Result<(Point3, f64), Stage4InvalidReason> {
    let (e1, e2) = ortho_basis(normal);
    let e1a = e1.as_array();
    let e2a = e2.as_array();
    let c = center.as_array();
    let x = p.as_array();
    let w = [x[0] - c[0], x[1] - c[1], x[2] - c[2]];
    let u = w[0] * e1a[0] + w[1] * e1a[1] + w[2] * e1a[2];
    let v = w[0] * e2a[0] + w[1] * e2a[1] + w[2] * e2a[2];
    let rho = u.hypot(v);
    if rho < cad_primitives::MIN_FEATURE_SIZE {
        return Err(Stage4InvalidReason::OnAxis);
    }
    let t = v.atan2(u);
    let (ct, st) = (t.cos(), t.sin());
    let proj = Point3::new(
        c[0] + radius * (ct * e1a[0] + st * e2a[0]),
        c[1] + radius * (ct * e1a[1] + st * e2a[1]),
        c[2] + radius * (ct * e1a[2] + st * e2a[2]),
    );
    Ok((proj, t))
}

/// KV6d Tier B: the implicit value `F(x)` and UNIT gradient (the surface's
/// analytic unit normal) of a `Surface` at `x`. `F` matches
/// [`signed_distance_to_surface`] byte-for-byte (so the residual gate is
/// shared), and the gradient is `∇F / |∇F|`. Returns `None` where the normal is
/// undefined — a point on a cylinder/torus axis, a cone apex, a sphere centre,
/// or (torus) a point on the tube centre circle — which the caller treats as a
/// loud STOP, never a guess (P9).
/// Increment 4 §4d (spec `yang_rim_junction_insertion`): scale-aware
/// exactness certificate band for a signed surface distance evaluated at
/// `p`. f64 evaluation of `surface_value_and_normal` at coordinate
/// magnitude L carries O(ε·L) rounding, so an ABSOLUTE `TAU_WORK = 1e-12`
/// is ~2 ULP at magnitude 4000 — unreachable by ANY correct evaluation
/// (R0017's already-exact junctions measured 1.36e-12 ≈ 1.2·ε·L). The
/// band certifies "exact to evaluation precision": `max(TAU_WORK,
/// 8·ε·L)` with L = |p|∞ + |surface reference|∞ — never narrower than the
/// shipped increment-3 band (spec I7), and ≥10 orders below the Stage-1
/// chord bound (d_ε = 1e-2·diag) at the same scale, so chord-sagitta
/// inexactness can never certify. NOT a tolerance widening (P9): the
/// property witnessed is the strongest float arithmetic can express.
/// The magnitude of the point a surface's signed distance is measured FROM
/// (`x − apex`, `x − center`, `x − axis_point`, the plane offset): that
/// subtraction rounds at `max(|x|, |anchor|)`, so a relocation Newton's
/// evaluation-precision floor is `8·ε·max(|x|, this)` — the same scale
/// kernel-v2's strict on-surface checks use (`validate::eval_floor_linear`
/// of `coord_mag(p).max(coord_mag(anchor))`). Measured R0032: a converged
/// torus × cone point, cone apex 8.4e3 away, oscillated at 4e-13 against the
/// seed-only floor 3e-13 in yang's AND kernel-v2's projector.
pub(crate) fn surface_anchor_magnitude(s: Surface) -> f64 {
    let mag3 = |v: [f64; 3]| v[0].abs().max(v[1].abs()).max(v[2].abs());
    match s {
        Surface::Plane { normal, d } => {
            let n = normal.as_array();
            let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if nl > 0.0 {
                d.abs() / nl
            } else {
                d.abs()
            }
        }
        Surface::Sphere { center, .. } | Surface::Torus { center, .. } => mag3(center.as_array()),
        Surface::Cylinder { axis_point, .. } => mag3(axis_point.as_array()),
        Surface::Cone { apex, .. } => mag3(apex.as_array()),
    }
}

pub(crate) fn junction_certificate_band(p: [f64; 3], s: Surface) -> f64 {
    let mag3 = |v: [f64; 3]| v[0].abs().max(v[1].abs()).max(v[2].abs());
    let refmag = match s {
        Surface::Plane { normal, d } => {
            let n = normal.as_array();
            let nl = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            if nl > 0.0 {
                d.abs() / nl
            } else {
                d.abs()
            }
        }
        Surface::Sphere { center, radius } => mag3(center.as_array()) + radius.abs(),
        Surface::Cylinder {
            axis_point, radius, ..
        } => mag3(axis_point.as_array()) + radius.abs(),
        Surface::Cone { apex, .. } => mag3(apex.as_array()),
        Surface::Torus {
            center,
            major_radius,
            minor_radius,
            ..
        } => mag3(center.as_array()) + major_radius.abs() + minor_radius.abs(),
    };
    let l = mag3(p) + refmag;
    cad_primitives::TAU_WORK.max(8.0 * f64::EPSILON * l)
}

/// Tangency cutoff (unit sine) for the CIRCLE-PAIR membership
/// amplification: sin α at/below this is tangent-grade — the constraint
/// band diverges — so the amplification returns `None` and the caller
/// falls back to the tangent-direction discriminator (the SAFE direction).
pub(crate) const AMP_TANGENCY_MIN_SIN_CIRCLE_PAIR: f64 = cad_primitives::MIN_FEATURE_SIZE;

/// Tangency cutoff (unit sine) for the CYL×CYL radial-gradient
/// amplification. F8 HONEST NOTE (design review 2026-07-12): this is 1000×
/// coarser than [`AMP_TANGENCY_MIN_SIN_CIRCLE_PAIR`]. Both cutoffs trigger
/// the SAFE fallback (`None` → tangent-direction discriminator), so the
/// spread is a conservatism difference between two amplification forms,
/// not a correctness fudge — but it is UNJUSTIFIED spread; unifying the two
/// requires a full-assay measurement (banked debt, deviations ledger).
pub(crate) const AMP_TANGENCY_MIN_SIN_CYL_CYL: f64 = 1e-3;

/// Work floor for the torus-block relocation convergence/certificate
/// band. F8 HONEST NOTE (design review 2026-07-12): `1e-13`, i.e. 10×
/// TIGHTER than the crate's `TAU_WORK` (1e-12) — the value was chosen when
/// the torus-block relocation shipped so that behavior stayed
/// byte-identical (see the comment at the use site). Unifying it up to
/// `TAU_WORK` is a behavior change requiring a full-assay measurement
/// (banked debt, deviations ledger). Never lower it further to pass a case
/// (P9).
pub(crate) const TORUS_RELOC_WORK_FLOOR: f64 = 1e-13;

pub(crate) fn surface_value_and_normal(s: Surface, x: [f64; 3]) -> Option<(f64, [f64; 3])> {
    let eps = cad_primitives::MIN_FEATURE_SIZE;
    match s {
        Surface::Plane { normal, d } => {
            let n = normal.as_array();
            let f = n[0] * x[0] + n[1] * x[1] + n[2] * x[2] + d;
            Some((f, normalize3(n)))
        }
        Surface::Sphere { center, radius } => {
            let c = center.as_array();
            let w = [x[0] - c[0], x[1] - c[1], x[2] - c[2]];
            let l = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
            if l < eps {
                return None;
            }
            Some((l - radius, [w[0] / l, w[1] / l, w[2] / l]))
        }
        Surface::Cylinder {
            axis_point,
            axis_dir,
            radius,
        } => {
            let au = normalize3(axis_dir.as_array());
            let ap = axis_point.as_array();
            let w = [x[0] - ap[0], x[1] - ap[1], x[2] - ap[2]];
            let along = w[0] * au[0] + w[1] * au[1] + w[2] * au[2];
            let rad = [
                w[0] - along * au[0],
                w[1] - along * au[1],
                w[2] - along * au[2],
            ];
            let l = (rad[0] * rad[0] + rad[1] * rad[1] + rad[2] * rad[2]).sqrt();
            if l < eps {
                return None;
            }
            Some((l - radius, [rad[0] / l, rad[1] / l, rad[2] / l]))
        }
        Surface::Cone {
            apex,
            axis_dir,
            half_angle,
        } => {
            let au = normalize3(axis_dir.as_array());
            let a = apex.as_array();
            let w = [x[0] - a[0], x[1] - a[1], x[2] - a[2]];
            let h = w[0] * au[0] + w[1] * au[1] + w[2] * au[2];
            let rad = [w[0] - h * au[0], w[1] - h * au[1], w[2] - h * au[2]];
            let l = (rad[0] * rad[0] + rad[1] * rad[1] + rad[2] * rad[2]).sqrt();
            if l < eps {
                return None;
            }
            let f = l - h.abs() * half_angle.tan();
            // ∇F = r̂ − sign(h)·tanα·â ; its unit form is the cone normal
            // cosα·r̂ − sign(h)·sinα·â.
            let sgn = if h >= 0.0 { 1.0 } else { -1.0 };
            let (sa, ca) = half_angle.sin_cos();
            let g = [
                ca * rad[0] / l - sgn * sa * au[0],
                ca * rad[1] / l - sgn * sa * au[1],
                ca * rad[2] / l - sgn * sa * au[2],
            ];
            Some((f, normalize3(g)))
        }
        Surface::Torus {
            center,
            axis_dir,
            major_radius,
            minor_radius,
        } => {
            let au = normalize3(axis_dir.as_array());
            let c = center.as_array();
            let w = [x[0] - c[0], x[1] - c[1], x[2] - c[2]];
            let tau = w[0] * au[0] + w[1] * au[1] + w[2] * au[2];
            let rad = [w[0] - tau * au[0], w[1] - tau * au[1], w[2] - tau * au[2]];
            let rho = (rad[0] * rad[0] + rad[1] * rad[1] + rad[2] * rad[2]).sqrt();
            if rho < eps {
                return None; // on the torus axis: radial direction undefined
            }
            let rhat = [rad[0] / rho, rad[1] / rho, rad[2] / rho];
            // Nearest tube-centre-circle point q = c + R·r̂; normal = (x − q)/|x − q|.
            let q = [
                c[0] + major_radius * rhat[0],
                c[1] + major_radius * rhat[1],
                c[2] + major_radius * rhat[2],
            ];
            let xq = [x[0] - q[0], x[1] - q[1], x[2] - q[2]];
            let l = (xq[0] * xq[0] + xq[1] * xq[1] + xq[2] * xq[2]).sqrt();
            if l < eps {
                return None; // on the tube centre circle: normal undefined
            }
            Some((l - minor_radius, [xq[0] / l, xq[1] / l, xq[2] / l]))
        }
    }
}

/// TRUE signed distance along the unit normal, for the Newton solvers below.
/// The Newton systems pair each residual with the UNIT surface normal, so
/// every residual must be the true signed distance along it.
/// `surface_value_and_normal`'s cone arm returns the radial-deviation form
/// `l − |h|·tanα` = distance × sec α — fine for its band-audit consumers
/// (conservative) but an OVERSHOOTING Newton step (secα× too long): the
/// error multiplies by `(1 − secα)` per step, so at half-angle 60° (sec α =
/// 2) the iteration bounces without converging and above 60° it DIVERGES
/// geometrically. Rescale the cone residual to the true distance
/// `l·cosα − |h|·sinα` (the kernel-v2 `pair_surface_residual_gradient`
/// convention); plane/sphere/cylinder/torus residuals are already true
/// distances along their unit gradients.
///
/// History: KV16 fixed this in `relocate_onto_implicit_triple` (the R0017
/// v47 60°-band pierce) but the PAIR solver kept the raw residual for
/// another five weeks; 2026-08-19 the `YANG_PAIR_NEWTON_TRACE` probe showed
/// R0032 (torus×cone α=1.19 rad, ratio −1.7 = 1−secα), R0044 (cyl×cone,
/// ratio −7.5) and R0053 (cyl×cone, ratio −2.6) all diverging with EXACTLY
/// the predicted geometric factor. One helper now serves both solvers.
pub(crate) fn surface_kind_tag(s: Surface) -> &'static str {
    match s {
        Surface::Plane { .. } => "Plane",
        Surface::Cylinder { .. } => "Cylinder",
        Surface::Cone { .. } => "Cone",
        Surface::Sphere { .. } => "Sphere",
        Surface::Torus { .. } => "Torus",
    }
}

/// Print-only census probe `YANG_S43_TANGENCY_CENSUS=<file>` (spec
/// `specs/yang_43_tangency_newton.md`): appends `<case>\t<event>\t<detail>`
/// keyed by `ASSAY_CASE`. Never alters geometry or control flow.
pub(crate) fn s43_tangency_census_log(event: &str, detail: &str) {
    let Some(path) = std::env::var_os("YANG_S43_TANGENCY_CENSUS") else {
        return;
    };
    use std::io::Write as _;
    let case = std::env::var("ASSAY_CASE").unwrap_or_else(|_| "-".to_string());
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(f, "{case}\t{event}\t{detail}");
    }
}

pub(crate) fn surface_distance_and_normal(s: Surface, x: [f64; 3]) -> Option<(f64, [f64; 3])> {
    let (f, n) = surface_value_and_normal(s, x)?;
    match s {
        Surface::Cone { half_angle, .. } => Some((f * half_angle.cos(), n)),
        _ => Some((f, n)),
    }
}

/// KV6d Tier B: relocate `p` onto the exact intersection curve of two surfaces
/// by Gauss–Newton on the implicit system `{F0(x)=0, F1(x)=0}` — the degree-4
/// analog of the closed-form conic projectors, used when a torus is one of the
/// pair (a torus's intersections are not conics, so there is no closed form).
/// Each step is the least-norm solution of `J·dx = −[F0; F1]`, with
/// `J = [n̂0; n̂1]` the 2×3 unit-normal Jacobian; for unit rows
/// `J Jᵀ = [[1, b], [b, 1]]`, `b = n̂0·n̂1`.
///
/// Returns the relocated point with both residuals ≤ `TAU_MODEL`, or `None` for
/// a loud STOP (P9 — never a partial move or a guessed root):
/// - a TANGENTIAL pair (`sin²θ = 1 − b² ≤ MIN_FEATURE_SIZE²`): §4.3.2's
///   geometric two-plane step is defined only for non-parallel tangent planes
///   (`yang2025_hybrid_boolean.txt:501-505`), so per §4.3.1/§4.3.3 (`:489-492`,
///   `:518-534`) this switches to parametric tangency Newton
///   ([`crate::stage4_tangency::solve_isolated_tangent_point_near`]); 2D
///   coincident surfaces (`rank <= 2`) and 1D tangent loci (`rank == 3`) still
///   return `None`;
/// - an UNDEFINED normal at the iterate (axis / apex / centre circle);
/// - NON-CONVERGENCE within `MAX_ITERS`.
pub(crate) fn relocate_onto_implicit_pair(p: Point3, s0: Surface, s1: Surface) -> Option<Point3> {
    const MAX_ITERS: usize = 32;
    // Converge tightly (well below the 1e-12 on-surface validation band; the
    // torus residual is ~2·minor·|F|): Newton is quadratic so this is a few
    // extra cheap steps.
    //
    // The floor is the EVALUATION-PRECISION term `8·ε·L`, not the bare 1e-13 —
    // the identical amendment `relocate_onto_implicit_triple` already carries
    // (increment 5). Every `surface_value_and_normal` residual is a LENGTH
    // (plane: signed distance; sphere/cylinder/torus: `l − radius`; cone:
    // `l − |h|·tanα`), so at coordinate magnitude `L` no residual can be
    // evaluated below ~8·ε·L: demanding 1e-13 at the R0044 scale (L ≈ 6.2e3,
    // 8·ε·L ≈ 1.1e-11) demands ~100× BELOW one ULP and can never be met, so a
    // fully converged root ran out of iterations and returned the loud STOP.
    // Measured on the corpus group: R0044 exits with f=(0, 2.3e-12), R0025
    // with (−2.8e-13, 0) at det = 1.0 (perfectly transversal), R0077 with
    // (0, 4.5e-13) — every one already BELOW its own 8·ε·L. This is a
    // reachability correction, NOT a band widening: at unit scale
    // 8·ε·L ≈ 5e-15 < 1e-13, so the shipped unit-scale behavior is
    // byte-identical, exactly as it was for the triple.
    //
    // `L` comes from the SEED `p`, never the iterate: a DIVERGING iterate
    // (R0044 has a second vertex that blows up to |x| ≈ 5e25) would otherwise
    // inflate its own acceptance threshold and turn a divergence into a
    // silent accept. Seed-scaled keeps divergence loud.
    //
    // Each residual's floor reads its surface's anchor too
    // ([`surface_anchor_magnitude`]) — the residual is evaluated against it.
    // Still seed-anchored: both terms are fixed before the first step.
    let mag3 = |v: [f64; 3]| v[0].abs().max(v[1].abs()).max(v[2].abs());
    let floor = |s: Surface| {
        TORUS_RELOC_WORK_FLOOR
            .max(8.0 * f64::EPSILON * mag3(p.as_array()).max(surface_anchor_magnitude(s)))
    };
    let (tau0, tau1) = (floor(s0), floor(s1));
    let rank_eps = cad_primitives::MIN_FEATURE_SIZE * cad_primitives::MIN_FEATURE_SIZE;
    let mut x = p.as_array();
    let trace = std::env::var_os("YANG_PAIR_NEWTON_TRACE").is_some();
    let census = std::env::var_os("YANG_S43_TANGENCY_CENSUS").is_some();
    for it in 0..=MAX_ITERS {
        // TRUE distances along the unit normals (cone rescaled) — see
        // `surface_distance_and_normal`; a raw cone residual overshoots.
        let Some((f0, n0)) = surface_distance_and_normal(s0, x) else {
            if census {
                s43_tangency_census_log(
                    "pair_newton_undef_normal",
                    &format!(
                        "it={it} pair={}×{}",
                        surface_kind_tag(s0),
                        surface_kind_tag(s1)
                    ),
                );
            }
            return None;
        };
        let Some((f1, n1)) = surface_distance_and_normal(s1, x) else {
            if census {
                s43_tangency_census_log(
                    "pair_newton_undef_normal",
                    &format!(
                        "it={it} pair={}×{}",
                        surface_kind_tag(s0),
                        surface_kind_tag(s1)
                    ),
                );
            }
            return None;
        };
        let b = n0[0] * n1[0] + n0[1] * n1[1] + n0[2] * n1[2];
        let det = 1.0 - b * b; // sin²θ between the two unit normals
        if trace {
            eprintln!(
                "YANG_PAIR_NEWTON it={it} f0={f0:.3e} f1={f1:.3e} det={det:.3e} tau=({tau0:.3e}, {tau1:.3e}) \
                 x={x:?} s0={s0:?} s1={s1:?}"
            );
        }
        // §4.3.2's geometric two-plane step requires non-parallel tangent
        // planes (`yang2025_hybrid_boolean.txt:501-505` R); where the surface
        // normals are collinear within `rank_eps` (§4.3.3 "compare the normal
        // vectors", `:536-540` R, `:567-569` L), switch to §4.3.1/§4.3.3's
        // parametric tangency Newton (`:489-492` R, `:518-534` R) for isolated
        // 0D tangent points (`rank == 4`, bounded scale-relatively from `p`).
        if det <= rank_eps {
            if let Some(q) = crate::stage4_tangency::solve_isolated_tangent_point_near(
                Point3::new(x[0], x[1], x[2]),
                p,
                s0,
                s1,
                tau0.max(tau1),
            ) {
                return Some(q);
            }
            if census {
                s43_tangency_census_log(
                    "pair_newton_refusal",
                    &format!(
                        "it={it} det={det:.3e} f0={f0:.3e} f1={f1:.3e} pair={}×{}",
                        surface_kind_tag(s0),
                        surface_kind_tag(s1)
                    ),
                );
            }
            return None;
        }
        if f0.abs() <= tau0 && f1.abs() <= tau1 {
            return Some(Point3::new(x[0], x[1], x[2]));
        }
        // (J Jᵀ)⁻¹ [f0; f1] = 1/det · [[1, −b], [−b, 1]] [f0; f1]
        let m0 = (f0 - b * f1) / det;
        let m1 = (f1 - b * f0) / det;
        // dx = −Jᵀ m = −(n̂0·m0 + n̂1·m1)
        x = [
            x[0] - (n0[0] * m0 + n1[0] * m1),
            x[1] - (n0[1] * m0 + n1[1] * m1),
            x[2] - (n0[2] * m0 + n1[2] * m1),
        ];
    }
    if census {
        s43_tangency_census_log(
            "pair_newton_max_iter",
            &format!("pair={}×{}", surface_kind_tag(s0), surface_kind_tag(s1)),
        );
    }
    None
}

/// KV6d Tier B junction: relocate `p` onto the common point of THREE surfaces
/// `{F0=0, F1=0, F2=0}` by Newton on the square system (3×3 Jacobian of unit
/// normals). The torus analog of the conic line+circle / ellipse×ellipse
/// junctions — e.g. a box EDGE (two planes) piercing the torus: the shared
/// vertex must land on the torus AND both planes, else relocating it onto only
/// one pair slides it off the third. `None` is a loud STOP: a degenerate
/// (near-coplanar normals → `|det J|` below the rank floor) junction, an
/// undefined normal, or non-convergence (P9 — no partial move).
pub(crate) fn relocate_onto_implicit_triple(
    p: Point3,
    s0: Surface,
    s1: Surface,
    s2: Surface,
) -> Option<Point3> {
    const MAX_ITERS: usize = 32;
    // Converge tightly (well below the 1e-12 on-surface validation band; the
    // torus residual is ~2·minor·|F|): Newton is quadratic so this is a few
    // extra cheap steps. Increment 5 (spec `yang_stage4_conic_triple_junction`
    // wiring amendment): the absolute 1e-13 floor is sub-ULP at coordinate
    // magnitude ~4000 (the R0017 corpus scale) and could never converge
    // there — take the max with the same 8·ε·L evaluation-precision term as
    // the increment-4 certificate band. At unit scale 8·ε·L ≈ 5e-15 < 1e-13,
    // so the shipped torus-block behavior is byte-identical.
    let mag3 = |v: [f64; 3]| v[0].abs().max(v[1].abs()).max(v[2].abs());
    let l = mag3(p.as_array());
    // Each residual at its surface's anchor scale, as in the pair projector.
    let floor = |s: Surface| {
        TORUS_RELOC_WORK_FLOOR.max(8.0 * f64::EPSILON * l.max(surface_anchor_magnitude(s)))
    };
    let (tau0, tau1, tau2) = (floor(s0), floor(s1), floor(s2));
    let rank_eps = cad_primitives::MIN_FEATURE_SIZE;
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // KV16: the Newton system pairs each residual with the UNIT surface
    // normal, so every residual must be the TRUE signed distance along it
    // (the R0017 v47 prism-edge × 60°-band pierce bounced on the raw cone
    // residual). Shared with the pair solver: `surface_distance_and_normal`.
    let mut x = p.as_array();
    let census = std::env::var_os("YANG_S43_TANGENCY_CENSUS").is_some();
    for it in 0..=MAX_ITERS {
        let (f0, n0) = surface_distance_and_normal(s0, x)?;
        let (f1, n1) = surface_distance_and_normal(s1, x)?;
        let (f2, n2) = surface_distance_and_normal(s2, x)?;
        let c12 = cross(n1, n2);
        let det = n0[0] * c12[0] + n0[1] * c12[1] + n0[2] * c12[2];
        if det.abs() <= rank_eps {
            if census {
                s43_tangency_census_log(
                    "triple_newton_refusal",
                    &format!(
                        "it={it} det={det:.3e} f=({f0:.3e},{f1:.3e},{f2:.3e}) surfs={}×{}×{}",
                        surface_kind_tag(s0),
                        surface_kind_tag(s1),
                        surface_kind_tag(s2)
                    ),
                );
            }
            return None; // coplanar normals → ill-posed junction
        }
        if f0.abs() <= tau0 && f1.abs() <= tau1 && f2.abs() <= tau2 {
            return Some(Point3::new(x[0], x[1], x[2]));
        }
        // dx = −J⁻¹ f = −(1/det)[ f0·(n1×n2) + f1·(n2×n0) + f2·(n0×n1) ]
        let c20 = cross(n2, n0);
        let c01 = cross(n0, n1);
        for i in 0..3 {
            x[i] -= (f0 * c12[i] + f1 * c20[i] + f2 * c01[i]) / det;
        }
    }
    if census {
        s43_tangency_census_log(
            "triple_newton_max_iter",
            &format!(
                "surfs={}×{}×{}",
                surface_kind_tag(s0),
                surface_kind_tag(s1),
                surface_kind_tag(s2)
            ),
        );
    }
    None
}

/// The displacement divergence of a 3-surface junction relocation whose
/// surfaces include exactly TWO transversal planes (spec
/// `yang_stage4_conic_triple_junction.md`, "Junction-line amendment"):
/// the vertex is an arrangement crossing of the planes' shared mesh edge with
/// the third surface's facet, so it sits on BOTH planes exactly and the exact
/// junction lies on their line `L = n₁ × n₂`; the relocation moves ALONG `L`,
/// closing the third surface's chord offset `δ` (|δ| ≤ d_ε) by `|δ| / |L̂·n₃|`
/// to first order — the PR-KV11 box-edge line metric `2·d_ε / |d̂·r̂|`
/// (`stage4_correct` ellipse-junction arm), with `n₃` the third surface's unit
/// normal at the relocated point `q`. The surface-pair corridor
/// `2·d_ε / sin θ` (θ between two SURFACE normals) is the bound for a vertex
/// sliding within one surface toward the pair's CURVE and says nothing about
/// a move along a line: measured on R0077 (2026-09-11, box edge × torus at a
/// 17° grazing pierce, chord offset 58 within a 100 band) the line move was
/// 259 against a curve corridor of 251 and a line corridor of 688 — the
/// curve metric refused an exact junction. Because each plane normal is
/// perpendicular to `L`, `sin θ ≥ |L̂·n₃|` always (equality when the line
/// runs along the third surface's normal), so the line corridor is never
/// below the curve corridor: this admits ONLY plane-pair junctions the curve
/// corridor mis-measured — a metric correction (the SAME line metric the
/// cylinder box-edge arm has used since PR-KV11), not a new band — and a
/// relocation the chord offset cannot explain (`ρ > 2·d_ε/|L̂·n₃|`) stays a
/// loud STOP, as does every non-line junction (curve corridor, byte-identical).
///
/// `None` (the caller keeps its surface-pair metric, byte-identical): not
/// exactly two planes; the planes are parallel to `MIN_FEATURE_SIZE` (the
/// triple Newton is rank-deficient there and STOPs before any gate); or the
/// third surface's normal is undefined at `q`.
pub(crate) fn junction_line_divergence(surfs: [Surface; 3], q: [f64; 3]) -> Option<f64> {
    let mut planes: Vec<[f64; 3]> = Vec::with_capacity(2);
    let mut third: Option<Surface> = None;
    for s in surfs {
        match s.affine_plane() {
            Some((normal, _)) => planes.push(normalize3(normal.as_array())),
            None => third = Some(s),
        }
    }
    if planes.len() != 2 {
        return None;
    }
    let third = third?;
    let (a, b) = (planes[0], planes[1]);
    let l = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let ll = (l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).sqrt();
    if ll < cad_primitives::MIN_FEATURE_SIZE {
        return None;
    }
    let (_, n3) = surface_value_and_normal(third, q)?;
    Some(((l[0] * n3[0] + l[1] * n3[1] + l[2] * n3[2]) / ll).abs())
}

/// Junction-line metric, the LINE-CURVE arm (R0070, 2026-09-17; spec
/// `yang_stage4_conic_triple_junction.md`, "Junction-line amendment — the
/// line-curve carriers"): the vertex is an endpoint of an exact Stage-3
/// `Line` intersection curve (`LineReloc` — a plane∩cylinder GENERATOR when
/// the plane runs parallel to the axis, a cylinder∩cylinder Steinmetz line,
/// a cone-apex generator) and sits ON that line; the exact junction lies
/// along it where the line pierces the third surface. The relocation moves
/// along `L̂ = dir` and closes the pierced surface's chord offset δ (|δ| ≤ d_ε)
/// by `|δ| / |L̂·n₃|` to first order — the same principle as
/// [`junction_line_divergence`], with the line supplied by the curve rather
/// than by two planes. Measured on R0070 op 3 (`[triple-gate]`,
/// 2026-09-17): the cut cylinder's cap-plane generator (plane residual
/// −3.5e-18, cylinder residual 0) pierces the revolve boss's lateral at
/// |L̂·n| 0.3454, the chord vertex sits 6.116e-4 inside the boss (d_ε
/// 7.338e-4) and the exact junction 2.0014e-3 along the generator — the
/// move has ZERO off-line component; the curve corridor (sin θ = 1 between
/// the cap plane and the boss lateral, two surfaces neither of which the
/// move slides within) refused it at 1.4677e-3, the line corridor admits it
/// at 4.249e-3.
///
/// Certificate (what makes this a metric correction and not a band): the
/// vertex `p` lies on the line to `1e-9·(1+‖p‖)` (the on-surface band of
/// `torus_plane_clip_junction`), exactly TWO of the three surfaces carry the
/// line — their normals at `q` are perpendicular to `L̂` within
/// `MIN_FEATURE_SIZE` — and the remaining one is pierced transversally
/// (`|L̂·n₃| > MIN_FEATURE_SIZE`). Each carrier normal ⊥ `L̂` gives
/// `sin θ(carrier, third) ≥ |L̂·n₃|` for both carrier/third pairs, so the
/// line corridor is never below the curve corridor measured against a
/// carrier. `None` (the caller keeps its metric, byte-identical): the vertex
/// is off the line, the carrier count is not two, or a normal is undefined
/// at `q`.
pub(crate) fn junction_line_curve_divergence(
    line: (Point3, Vector3),
    p: [f64; 3],
    surfs: [Surface; 3],
    q: [f64; 3],
) -> Option<f64> {
    let (point, dir) = line;
    let l = normalize3(dir.as_array());
    if !(l[0] * l[0] + l[1] * l[1] + l[2] * l[2]).is_finite() {
        return None;
    }
    // The vertex sits on the line (its two carriers are exact at p).
    let p_norm = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
    if line_perp_distance(Point3::new(p[0], p[1], p[2]), point, dir) > 1e-9 * (1.0 + p_norm) {
        return None;
    }
    let mut carriers = 0usize;
    let mut pierced: Option<f64> = None;
    for s in surfs {
        let (_, n) = surface_value_and_normal(s, q)?;
        let cos = (l[0] * n[0] + l[1] * n[1] + l[2] * n[2]).abs();
        if cos <= cad_primitives::MIN_FEATURE_SIZE {
            carriers += 1;
        } else if pierced.replace(cos).is_some() {
            return None; // two transversal surfaces: not a line junction
        }
    }
    if carriers != 2 {
        return None;
    }
    pierced
}

/// Junction metric, the THREE-SLAB arm (R0050, 2026-09-22; spec
/// `yang_stage4_conic_triple_junction.md`, "Junction-line amendment — the
/// three-slab bound"): the displacement bound of a 3-surface junction
/// relocation derived from nothing but the Stage-1 chord contract on all
/// THREE surfaces.
///
/// A Stage-2 crossing vertex `p` lies on a facet of every surface it is
/// attributed to, so it is within the chord band `d_ε` of each: `|F_k(p)| ≤
/// d_ε`, `k = 0..3`. To first order about the exact junction `q`,
/// `F_k(p) = −n_k·(q − p)`, so the displacement `d = q − p` lies in the
/// PARALLELEPIPED `{ d : |n_k·d| ≤ d_ε ∀k } = N⁻¹·[−d_ε, d_ε]³` with `N` the
/// matrix of unit normals at `q`. Its farthest point from the origin is a
/// vertex `N⁻¹·σ·d_ε`, `σ ∈ {±1}³`, so `|d| ≤ d_ε · max_σ |N⁻¹σ|` — the
/// exact first-order bound, with no choice of which two surfaces "carry the
/// curve". The surface-pair corridor `2·d_ε/sin θ` (θ between two of the
/// normals) is the bound for a vertex sliding within the two surfaces'
/// slabs toward their curve and ignores the third slab entirely: it says
/// nothing about a move ALONG the curve, which the third surface's slab
/// bounds by `d_ε/|t̂·n₃|` — enormous where the third surface pierces the
/// curve at a grazing angle. Measured on R0050 op 3 (`YANG_TORUS_PROBE`,
/// 2026-09-22, the §4.5.2 ladder's d_ε/4 rung): B's torus pierces A's
/// torus∩cap-plane parallel circle at |t̂·n_B| = 0.0347 (2.0°); the chord
/// vertex sits 1.98e-2 off A's torus and 6.2e-3 off B's (d_ε 8.18e-2), the
/// exact junction — Newton-converged on all three, and the only crossing of
/// that circle within 6.7 units of arc — lies 0.332 away, 0.327 of it along
/// the circle; the pair corridor (sin θ 0.567 between A's torus and its cap)
/// refused it at 0.289, and every rung of the ladder refused the same site
/// (ρ/d_ε 4 → 11 as d_ε shrank: the along-curve error is the pierce angle's,
/// not the density's). The line arms ([`junction_line_divergence`],
/// [`junction_line_curve_divergence`]) are this bound's special cases with
/// two of the slabs collapsed to zero width (the vertex is EXACT on its two
/// carriers), which is why they stay tighter and keep precedence.
///
/// Returned as a DIVERGENCE `1/max_σ|N⁻¹σ|` so the caller's
/// `tangent_plane_corridor(d_ε, ·) = 2·d_ε/divergence` is the bound in the
/// same `2·d_ε` budget convention as every other Stage-4 gate. The caller
/// takes the SMALLER of this and the pair divergence, so the gate is never
/// below the pair corridor — this admits ONLY junctions the pair corridor
/// mis-measured — and a relocation the three chord slabs cannot explain
/// stays a loud STOP.
///
/// `None` (the caller keeps its metric, byte-identical): a normal is
/// undefined at `q`, or the three normals are rank-deficient to
/// `MIN_FEATURE_SIZE` (the triple Newton is singular there and STOPs before
/// any gate).
pub(crate) fn junction_slab_divergence(surfs: [Surface; 3], q: [f64; 3]) -> Option<f64> {
    let mut n = [[0.0f64; 3]; 3];
    for (k, s) in surfs.into_iter().enumerate() {
        let (_, nk) = surface_value_and_normal(s, q)?;
        n[k] = normalize3(nk);
    }
    let cross = |a: [f64; 3], b: [f64; 3]| -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    // N⁻¹ = [n₁×n₂ | n₂×n₀ | n₀×n₁] / det, columns.
    let c0 = cross(n[1], n[2]);
    let c1 = cross(n[2], n[0]);
    let c2 = cross(n[0], n[1]);
    let det = n[0][0] * c0[0] + n[0][1] * c0[1] + n[0][2] * c0[2];
    if !det.is_finite() || det.abs() < cad_primitives::MIN_FEATURE_SIZE {
        return None;
    }
    // The eight parallelepiped vertices come in antipodal pairs; four suffice.
    let mut max_sq = 0.0f64;
    for (s1, s2) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
        let d = [
            (c0[0] + s1 * c1[0] + s2 * c2[0]) / det,
            (c0[1] + s1 * c1[1] + s2 * c2[1]) / det,
            (c0[2] + s1 * c1[2] + s2 * c2[2]) / det,
        ];
        max_sq = max_sq.max(d[0] * d[0] + d[1] * d[1] + d[2] * d[2]);
    }
    let max = max_sq.sqrt();
    (max.is_finite() && max > 0.0).then(|| 1.0 / max)
}

/// #137 N-137.1 (spec `specs/yang_137_torus_plane_grazing_corner.md`): the exact
/// grazing-CORNER junction `torus ∩ cutting_plane ∩ clip_plane`, refined from a
/// mesh `seed` via the existing 3-surface Newton and then VALIDATED to lie on all
/// three surfaces within the on-surface band. This is the point where a torus∩plane
/// intersection loop crosses a transversal clip plane of the same operand (the box
/// notch's perpendicular face) — the Fig. 13 corner `s` that the eventual §4.5.2
/// assembly must pin so the loop terminates on a shared 3-surface vertex instead of
/// dangling (the C0065/R0074 unpaired-edge defect at fine resolution).
///
/// `None` for a loud STOP: the triple Newton did not converge, OR it converged to a
/// point that is not on all three surfaces to `1e-9·(1+‖s‖)` (a spurious/tangent
/// root — never returned as a junction). Pure geometry; NO topology side effects.
/// Currently exercised only by unit tests — the wiring is N-137.4, gated.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn torus_plane_clip_junction(
    seed: Point3,
    torus: Surface,
    cutting_plane: Surface,
    clip_plane: Surface,
) -> Option<Point3> {
    debug_assert!(matches!(torus, Surface::Torus { .. }));
    debug_assert!(matches!(cutting_plane, Surface::Plane { .. }));
    debug_assert!(matches!(clip_plane, Surface::Plane { .. }));
    let q = relocate_onto_implicit_triple(seed, torus, cutting_plane, clip_plane)?;
    // Validate on ALL three surfaces (the triple Newton STOPs on rank-deficiency
    // but a converged point could still be a spurious root reached across a fold);
    // scale-relative band, looser than the 1e-13 Newton tol but tight vs feature.
    let qa = q.as_array();
    let band = 1e-9 * (1.0 + qa[0].abs().max(qa[1].abs()).max(qa[2].abs()));
    for s in [torus, cutting_plane, clip_plane] {
        let (f, _) = surface_value_and_normal(s, qa)?;
        if f.abs() > band {
            return None;
        }
    }
    Some(q)
}

/// PR-YR10 (spec §4.4): per-component residual `(|axial|, |radial − r|)` of `pt`
/// to an exact circle. This is the spec §4.5 classification residual the Stage-4
/// relocation drives ≤ `TAU_MODEL`. The legacy combined form
/// `ρ = max(|axial|, |radial − r|)` (PR-YR10) is recovered as `axial.max(radial_dev)`.
///
/// PR-YR19: the Stage-4 circle relocation guard splits the residual so the
/// in-plane RADIAL band can be the propagated `(R/r_c)·d_ε` for a sphere section
/// circle while the AXIAL band stays `d_ε` (spec §2/§4 Site 2, N11). Non-sphere
/// callers fold it back to the combined max, so behavior there is byte-identical.
pub(crate) fn circle_residual_split(
    pt: Point3,
    center: Point3,
    normal: Vector3,
    radius: f64,
) -> (f64, f64) {
    let n = normalize3(normal.as_array());
    let c = center.as_array();
    let x = pt.as_array();
    let w = [x[0] - c[0], x[1] - c[1], x[2] - c[2]];
    let axial = (w[0] * n[0] + w[1] * n[1] + w[2] * n[2]).abs();
    let radial_vec = [
        w[0] - (w[0] * n[0] + w[1] * n[1] + w[2] * n[2]) * n[0],
        w[1] - (w[0] * n[0] + w[1] * n[1] + w[2] * n[2]) * n[1],
        w[2] - (w[0] * n[0] + w[1] * n[1] + w[2] * n[2]) * n[2],
    ];
    let radial = (radial_vec[0] * radial_vec[0]
        + radial_vec[1] * radial_vec[1]
        + radial_vec[2] * radial_vec[2])
        .sqrt();
    (axial, (radial - radius).abs())
}

/// Whether two circles `(c_a, n_a)` and `(c_b, n_b)` lie in ONE plane:
/// parallel normals AND `c_b` in `c_a`'s plane, both within
/// `MIN_FEATURE_SIZE` (the M8 disc∩disc identity band). This is the
/// eligibility test of [`coplanar_circle_circle_intersection`]'s closed form
/// — and, negated, the Stage-4 triple block's admission of a circle∩circle
/// junction as a THREE-surface corner (two non-coplanar section circles meet
/// where their two planes' line pierces the shared quadric; spec
/// `yang_stage4_conic_triple_junction` "Junction-map candidates", C0067).
pub(crate) fn circles_coplanar(c_a: Point3, n_a: Vector3, c_b: Point3, n_b: Vector3) -> bool {
    let n = normalize3(n_a.as_array());
    let nb = normalize3(n_b.as_array());
    let ca = c_a.as_array();
    let cb = c_b.as_array();
    let cross_n = [
        n[1] * nb[2] - n[2] * nb[1],
        n[2] * nb[0] - n[0] * nb[2],
        n[0] * nb[1] - n[1] * nb[0],
    ];
    let cross_mag =
        (cross_n[0] * cross_n[0] + cross_n[1] * cross_n[1] + cross_n[2] * cross_n[2]).sqrt();
    let u = [cb[0] - ca[0], cb[1] - ca[1], cb[2] - ca[2]];
    let off_plane = (u[0] * n[0] + u[1] * n[1] + u[2] * n[2]).abs();
    !(cross_mag > cad_primitives::MIN_FEATURE_SIZE || off_plane > cad_primitives::MIN_FEATURE_SIZE)
}

/// P0025 (2026-10-08, spec `yang_stage4_conic_triple_junction`, "Junction-map
/// candidates — the coplanar ellipse pair"): do two ellipse records lie in
/// the SAME cutting plane? The PR-KV9 ellipse×ellipse junction closed form is
/// `(plane₁ ∩ plane₂) ∩ cylinder` — two DISTINCT planes cutting ONE cylinder
/// (the Steinmetz / box-edge crossing). Its dual — ONE plane cutting two
/// DIFFERENT cylinders, the point where a cylinder×cylinder crease of one
/// operand pierces a planar face of the other — has no plane-pair line
/// (`|n₁ × n₂| < MIN_FEATURE_SIZE`, the `stage4_correct.rs` STOP 14 of 32
/// seed-3 ERROR rows raised at) and IS the `{plane, cyl_A, cyl_B}` corner the
/// triple block solves. Plane identity is orientation-free (`(−n, −d)` is the
/// same plane): parallel normals AND the second record's centre on the first
/// record's plane, both against `MIN_FEATURE_SIZE` — the same identity band
/// as [`circles_coplanar`]. (Same plane AND same cylinder is the same ellipse,
/// which `insert_ellipse_or_junction` never demotes, so a coplanar pair in
/// the junction map always carries two different cylinders.)
///
/// 2026-10-13: no longer a production gate — the triple block admits by
/// incidence count (three distinct surfaces) and needs no curve-type
/// predicate. Kept as the tested identity it is, for the unit pins.
#[cfg(test)]
pub(crate) fn ellipse_pair_coplanar(a: &EllipseReloc, b: &EllipseReloc) -> bool {
    let na = normalize3(a.plane_n.as_array());
    let nb = normalize3(b.plane_n.as_array());
    let cross = [
        na[1] * nb[2] - na[2] * nb[1],
        na[2] * nb[0] - na[0] * nb[2],
        na[0] * nb[1] - na[1] * nb[0],
    ];
    let cross_mag = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    // `a`'s plane offset expressed for ITS unit normal.
    let la = {
        let r = a.plane_n.as_array();
        (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()
    };
    let cb = b.center.as_array();
    let off_plane = (na[0] * cb[0] + na[1] * cb[1] + na[2] * cb[2] + a.plane_d / la).abs();
    !(cross_mag > cad_primitives::MIN_FEATURE_SIZE || off_plane > cad_primitives::MIN_FEATURE_SIZE)
}

/// M8 disc∩disc CROSSING: the exact intersection of two COPLANAR circles
/// `(c_a, n_a, r_a)` and `(c_b, n_b, r_b)`, picking the root nearest `near`.
/// Two coplanar circles meet in ≤ 2 points (the lens corners); closed-form 2D
/// in their shared plane. Returns `None` (→ a loud Stage-4 STOP) when the
/// circles are NOT coplanar ([`circles_coplanar`]), are concentric, or do
/// not actually cross — none of which is a disc∩disc lens corner, so we
/// never guess. (A NON-coplanar pair is not this arm's customer at all: it
/// is a three-surface corner the triple block resolves BEFORE this arm
/// runs; reaching `None` here for non-coplanarity means that block declined
/// it — ≠ 3 distinct surfaces, or Newton diverged — and the STOP is loud.)
pub(crate) fn coplanar_circle_circle_intersection(
    c_a: Point3,
    n_a: Vector3,
    r_a: f64,
    c_b: Point3,
    n_b: Vector3,
    r_b: f64,
    near: Point3,
) -> Option<Point3> {
    if !circles_coplanar(c_a, n_a, c_b, n_b) {
        return None; // not coplanar → not a disc∩disc lens corner
    }
    let n = normalize3(n_a.as_array());
    let ca = c_a.as_array();
    let cb = c_b.as_array();
    let u = [cb[0] - ca[0], cb[1] - ca[1], cb[2] - ca[2]];
    let d = (u[0] * u[0] + u[1] * u[1] + u[2] * u[2]).sqrt();
    if d < cad_primitives::MIN_FEATURE_SIZE {
        return None; // concentric
    }
    let uh = [u[0] / d, u[1] / d, u[2] / d];
    // Distance from c_a to the radical line along û.
    let a = (d * d + r_a * r_a - r_b * r_b) / (2.0 * d);
    let h2 = r_a * r_a - a * a;
    if h2 <= 0.0 {
        return None; // circles do not cross (tangent/disjoint)
    }
    let h = h2.sqrt();
    let m = [ca[0] + a * uh[0], ca[1] + a * uh[1], ca[2] + a * uh[2]];
    // In-plane perpendicular: v̂ = n × û (unit by construction).
    let vh = [
        n[1] * uh[2] - n[2] * uh[1],
        n[2] * uh[0] - n[0] * uh[2],
        n[0] * uh[1] - n[1] * uh[0],
    ];
    let q = near.as_array();
    let mut best: Option<(Point3, f64)> = None;
    for s in [h, -h] {
        let x = [m[0] + s * vh[0], m[1] + s * vh[1], m[2] + s * vh[2]];
        let dd = (x[0] - q[0]).powi(2) + (x[1] - q[1]).powi(2) + (x[2] - q[2]).powi(2);
        if best.map(|(_, b)| dd < b).unwrap_or(true) {
            best = Some((Point3::new(x[0], x[1], x[2]), dd));
        }
    }
    best.map(|(p, _)| p)
}

/// PR-F3 (KV6b-F3): the exact ruling LINE for one plane∥axis × cylinder
/// intersection edge (`ssi` plane_cylinder C3a/C3b), carried per-vertex like
/// `vert_circle`. The stored `Curve::LineSegment` carries no analytic data, so
/// Stage 4 recomputes the line from the edge's incidence (cylinder + plane)
/// and re-selects the unique candidate through both endpoints — the SAME
/// matching rule Stage 3 used, so selection here cannot disagree with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct LineReloc {
    pub(crate) point: Point3,
    pub(crate) dir: Vector3,
    /// PR-F3b/PR-KV9: the ABSOLUTE residual budget for the line-distance
    /// metric — the owner chord band(s) propagated through the
    /// [`line_band_amplification`] metric conversion. Cylinder×plane:
    /// `amp · d_ε(cylinder owner)`; cylinder×cylinder: `amp · (d_ε(A) +
    /// d_ε(B))` (both meshes' chords contribute to the crossing).
    pub(crate) band_budget: f64,
}

/// Two line records name the SAME line: `b`'s point lies on `a`'s line and
/// the directions are parallel (either sense), both against `TAU_MODEL`.
/// The line arm's identity test, hoisted (P0027) so the line-pair junction
/// map and the arm agree byte-for-byte on what "a different line" is.
pub(crate) fn same_line(a: &LineReloc, b: &LineReloc) -> bool {
    line_perp_distance(a.point, b.point, b.dir) <= cad_primitives::TAU_MODEL && {
        let d1 = normalize3(a.dir.as_array());
        let d2 = normalize3(b.dir.as_array());
        let cx = [
            d1[1] * d2[2] - d1[2] * d2[1],
            d1[2] * d2[0] - d1[0] * d2[2],
            d1[0] * d2[1] - d1[1] * d2[0],
        ];
        (cx[0] * cx[0] + cx[1] * cx[1] + cx[2] * cx[2]).sqrt() <= cad_primitives::TAU_MODEL
    }
}

/// Per-vertex circle assignment `(center, normal, radius, source_sphere_radius)`
/// — the `vert_circle` value tuple, shared by the PR-F3 line+circle junction map.
pub(crate) type CircleAssign = (Point3, Vector3, f64, Option<f64>);

/// PR-F3b: band amplification for a ruling-LINE membership / residual test on
/// a `cylinder × plane` pair. A mesh point on a Stage-1 facet chord is off the
/// cylinder RADIALLY by `ρ ≤ d_ε` (the Stage-1 contract), but its
/// perpendicular distance to the C3a intersection line — measured IN the
/// cutting plane — is `ρ·r/√(r² − d²)` where `d` is the axis-to-plane
/// distance: the radial deficit divides by the cosine between the radial
/// direction at the line and the in-plane direction. This is the line analog
/// of the PR-YR19 sphere section-circle `(R/r_c)` propagation (see
/// `chord_band_propagates_into_section_metric`): a DERIVED metric conversion,
/// not tolerance widening. Surface-normal backstops (the on-both-surfaces
/// gate) stay UNSCALED. Returns `None` for non-cylinder/plane pairs and for
/// near-tangent planes (`d → r`, where the factor diverges — such a pair
/// fails loud upstream rather than matching everything).
pub(crate) fn line_band_amplification(surf0: Surface, surf1: Surface) -> Option<f64> {
    // PR-KV9: PARALLEL cylinder × cylinder ruling lines (ssi cyl∥cyl secant/
    // tangent). The same gradient-geometry derivation applies with BOTH
    // constraint gradients radial: at a crossing point X of the two
    // cross-section circles (radii r1, r2, inter-axis distance d), the angle
    // α between the radial directions r̂ᵢ = (X − cᵢ)/rᵢ follows the law of
    // cosines in the triangle (c1, c2, X):
    //   cos α = (r1² + r2² − d²) / (2·r1·r2)
    // (symmetric for both crossing lines), and the membership band is
    // 1/sin α — the general 1/‖ĝ1 × ĝ2‖ form the cylinder×plane case is a
    // special case of (there ĝ2 = the plane normal and 1/sin α reduces to
    // r/√(r² − d²)). Near-tangent (sin α → 0) returns None: no finite
    // propagated band, the pair fails loud upstream.
    if let (
        Surface::Cylinder {
            axis_point: p1,
            axis_dir: d1,
            radius: r1,
        },
        Surface::Cylinder {
            axis_point: p2,
            axis_dir: d2,
            radius: r2,
        },
    ) = (surf0, surf1)
    {
        let u1 = normalize3(d1.as_array());
        let u2 = normalize3(d2.as_array());
        let cx = [
            u1[1] * u2[2] - u1[2] * u2[1],
            u1[2] * u2[0] - u1[0] * u2[2],
            u1[0] * u2[1] - u1[1] * u2[0],
        ];
        let cross_norm = (cx[0] * cx[0] + cx[1] * cx[1] + cx[2] * cx[2]).sqrt();
        if cross_norm > cad_primitives::TAU_MODEL || r1 <= 0.0 || r2 <= 0.0 {
            return None; // non-parallel axes: no ruling lines from this pair
        }
        let q1a = p1.as_array();
        let q2a = p2.as_array();
        let rel = [q2a[0] - q1a[0], q2a[1] - q1a[1], q2a[2] - q1a[2]];
        let along = rel[0] * u1[0] + rel[1] * u1[1] + rel[2] * u1[2];
        let perp = [
            rel[0] - along * u1[0],
            rel[1] - along * u1[1],
            rel[2] - along * u1[2],
        ];
        let d = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
        let cos_a = ((r1 * r1 + r2 * r2 - d * d) / (2.0 * r1 * r2)).clamp(-1.0, 1.0);
        let sin_a = (1.0 - cos_a * cos_a).max(0.0).sqrt();
        if sin_a <= AMP_TANGENCY_MIN_SIN_CIRCLE_PAIR {
            return None; // tangent-grade crossing: band diverges
        }
        return Some(1.0 / sin_a);
    }
    let (cyl, pl) = match (surf0, surf1) {
        (c @ Surface::Cylinder { .. }, p @ Surface::Plane { .. }) => (c, p),
        (p @ Surface::Plane { .. }, c @ Surface::Cylinder { .. }) => (c, p),
        _ => return None,
    };
    let (
        Surface::Cylinder {
            axis_point, radius, ..
        },
        Surface::Plane { normal, d },
    ) = (cyl, pl)
    else {
        return None;
    };
    let n = normal.as_array();
    let nn = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    // NaN-safe: a non-finite `nn` fails the `>=` and returns None.
    if nn < cad_primitives::MIN_FEATURE_SIZE || !nn.is_finite() || radius <= 0.0 {
        return None;
    }
    let p = axis_point.as_array();
    let dist = ((n[0] * p[0] + n[1] * p[1] + n[2] * p[2] + d) / nn).abs();
    let half_sep_sq = radius * radius - dist * dist;
    if half_sep_sq <= (cad_primitives::MIN_FEATURE_SIZE * radius).powi(2) {
        return None; // near-tangent: no finite propagated band.
    }
    Some(radius / half_sep_sq.sqrt())
}

/// N46 (task #164): the EXACT worst-case membership band for a `cylinder ∩
/// plane` generator LINE — supersedes the first-order [`line_band_amplification`]
/// factor for this specific pair.
///
/// A plane parallel to a cylinder's axis sections it into two parallel generator
/// lines at in-plane perpendicular offset `±√(R²−d²)` from the axis foot, where
/// `d` is the axis-to-plane distance. A point at radial distance `radial` from
/// the axis lies at in-plane offset `η(radial) = √(radial²−d²)`; its
/// perpendicular distance to the near generator is `√(R²−d²) − η(radial)`.
/// `η` is **concave** (`η'' < 0`), so `line_band_amplification`'s constant
/// `amp = R/√(R²−d²) = η'(R)` (the tangent slope at `radial = R`) UNDER-predicts
/// the offset drop for a point radially `tol` *inside* the cylinder. The exact
/// worst-case in-plane term is
///
/// ```text
///   B_in = √(R²−d²) − √((R−tol)²−d²)   ( ≥ amp·tol, and > the outside case )
/// ```
///
/// A legitimate mesh chord point is also within `tol` of the plane; that
/// out-of-plane displacement is orthogonal to both `B_in` and the (in-plane)
/// generator direction, so the 3-D perpendicular distance `curve_contains_point`
/// measures is at most `√(B_in² + tol²)` — the returned band. This is a DERIVED
/// metric conversion of the Stage-1 chord contract, not a widening. R0026's
/// spurious `AmbiguousCurve{2,0}` is exactly the ~7 % gap between `amp·tol` and
/// this exact band near tangency (`d/R = 0.86`). Spec
/// `specs/yr_r0026_cyl_plane_generator_band.md`.
///
/// `None` for a non-cylinder/plane pair, `d ≥ R` (plane misses / tangent — no
/// transversal generators), or `R − tol ≤ d` (a radially-inside worst-case point
/// no longer reaches the plane: the two generators have merged below mesh
/// resolution, genuine near-tangency — the loud stop stands, task #137).
pub(crate) fn cyl_plane_generator_band(surf0: Surface, surf1: Surface, tol: f64) -> Option<f64> {
    let (cyl, pl) = match (surf0, surf1) {
        (c @ Surface::Cylinder { .. }, p @ Surface::Plane { .. }) => (c, p),
        (p @ Surface::Plane { .. }, c @ Surface::Cylinder { .. }) => (c, p),
        _ => return None,
    };
    let (
        Surface::Cylinder {
            axis_point, radius, ..
        },
        Surface::Plane { normal, d },
    ) = (cyl, pl)
    else {
        return None;
    };
    let n = normal.as_array();
    let nn = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    // NaN-safe: a non-finite `nn`/`tol` fails the guards and returns None.
    if nn < cad_primitives::MIN_FEATURE_SIZE
        || !nn.is_finite()
        || radius <= 0.0
        || !tol.is_finite()
        || tol < 0.0
    {
        return None;
    }
    let p = axis_point.as_array();
    let dist = ((n[0] * p[0] + n[1] * p[1] + n[2] * p[2] + d) / nn).abs();
    let r_in = radius - tol;
    // `d ≥ R`: plane misses / tangent — no transversal generators.
    // `r_in ≤ d`: the inside worst-case point leaves the plane's reach (near
    // tangency); return None so the loud stop stands rather than widening.
    if dist >= radius || r_in <= dist {
        return None;
    }
    let b_in = (radius * radius - dist * dist).sqrt() - (r_in * r_in - dist * dist).sqrt();
    Some((b_in * b_in + tol * tol).sqrt())
}

/// PR-KV9: per-point membership amplification for a curve on TWO cylinders
/// — `1/‖ĝ₁×ĝ₂‖` with `ĝᵢ` the unit radial gradients of the two cylinders
/// at `x`. The constraint-band intersection at angle α has diameter
/// `(ρ₁+ρ₂)/sin α`; near surface tangency (the Steinmetz ellipse crossing
/// points, where both radials align) the band legitimately diverges —
/// `None` there, and the caller falls back to the tangent-direction
/// discriminator.
pub(crate) fn cyl_cyl_point_amplification(
    x: Point3,
    c1: (Point3, Vector3),
    c2: (Point3, Vector3),
) -> Option<f64> {
    let grad = |(ap, ad): (Point3, Vector3)| -> Option<[f64; 3]> {
        let a = normalize3(ad.as_array());
        let p = ap.as_array();
        let w = [x.x() - p[0], x.y() - p[1], x.z() - p[2]];
        let h = w[0] * a[0] + w[1] * a[1] + w[2] * a[2];
        let r = [w[0] - h * a[0], w[1] - h * a[1], w[2] - h * a[2]];
        let rl = (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt();
        if rl < cad_primitives::MIN_FEATURE_SIZE {
            return None;
        }
        Some([r[0] / rl, r[1] / rl, r[2] / rl])
    };
    let g1 = grad(c1)?;
    let g2 = grad(c2)?;
    let cx = [
        g1[1] * g2[2] - g1[2] * g2[1],
        g1[2] * g2[0] - g1[0] * g2[2],
        g1[0] * g2[1] - g1[1] * g2[0],
    ];
    let sin_a = (cx[0] * cx[0] + cx[1] * cx[1] + cx[2] * cx[2]).sqrt();
    if sin_a < AMP_TANGENCY_MIN_SIN_CYL_CYL {
        return None; // tangency-grade: no finite band
    }
    Some(1.0 / sin_a)
}

/// N38 follow-up (task #161): per-point membership amplification for a
/// transversal intersection curve of ANY two surfaces — `1/sin α` with α the
/// angle between the two surfaces' UNIT GRADIENTS (`surface_normal_at`) at `x`.
///
/// A mesh point on a Stage-1 facet chord is off each surface by ρ ≤ its d_ε
/// (the chord sagitta). Its perpendicular distance to the intersection CURVE
/// (which lies on BOTH surfaces) is the chord band measured in the metric of
/// the band INTERSECTION of the two surfaces: two half-spaces of half-width ρ
/// meeting at gradient-angle α have an intersection slab of half-width
/// `ρ/sin α`. So the curve-membership band is `d_ε/sin α` — the general form
/// the `cyl_cyl_point_amplification` (two RADIAL gradients) and
/// `line_band_amplification` (`r/√(r²−d²) = 1/sin α` for cyl∩plane) are both
/// special cases of. For a CONE∩PLANE conic the cone gradient tilts ⟂ the
/// generator (`surface_normal_at`'s cone arm), so a grazing plane-∥-axis
/// hyperbola — small α — legitimately needs a larger band than the raw cone
/// chord sagitta; the conic membership arms previously omitted this factor
/// (deviation N39).
///
/// `None` at a gradient singularity (cone apex, cylinder/sphere axis) or at
/// tangency (`sin α → 0`, the band diverges), where the caller keeps the flat
/// band and the tangent-direction discriminator decides — the SAFE fallback,
/// never a silent everything-matches.
pub(crate) fn surface_pair_point_amplification(
    x: Point3,
    surf0: Surface,
    surf1: Surface,
) -> Option<f64> {
    let g0 = surface_normal_at(surf0, x)?;
    let g1 = surface_normal_at(surf1, x)?;
    let cx = [
        g0[1] * g1[2] - g0[2] * g1[1],
        g0[2] * g1[0] - g0[0] * g1[2],
        g0[0] * g1[1] - g0[1] * g1[0],
    ];
    let sin_a = (cx[0] * cx[0] + cx[1] * cx[1] + cx[2] * cx[2]).sqrt();
    if sin_a < AMP_TANGENCY_MIN_SIN_CYL_CYL {
        return None; // tangency-grade: no finite band
    }
    Some(1.0 / sin_a)
}

/// PR-KV9: unit tangent of an ssi candidate curve at (the projection of)
/// `x` — the tangent-direction discriminator for multi-matched candidates.
/// `None` for curve types without a closed-form tangent here.
pub(crate) fn curve_tangent_at(curve: &ssi_rs::SsiCurve, x: Point3) -> Option<[f64; 3]> {
    match curve {
        ssi_rs::SsiCurve::Line { dir, .. } => Some(normalize3(dir.as_array())),
        ssi_rs::SsiCurve::Ellipse {
            center,
            normal,
            major_axis,
            major_radius,
            minor_radius,
        } => {
            let n = normalize3(normal.as_array());
            let m = normalize3(major_axis.as_array());
            let w = [
                n[1] * m[2] - n[2] * m[1],
                n[2] * m[0] - n[0] * m[2],
                n[0] * m[1] - n[1] * m[0],
            ];
            let c = center.as_array();
            let dxv = [x.x() - c[0], x.y() - c[1], x.z() - c[2]];
            let u = (dxv[0] * m[0] + dxv[1] * m[1] + dxv[2] * m[2]) / major_radius;
            let v = (dxv[0] * w[0] + dxv[1] * w[1] + dxv[2] * w[2]) / minor_radius;
            let t = v.atan2(u);
            // dP/dt = −a·sin t·m̂ + b·cos t·ŵ
            let (st, ct) = t.sin_cos();
            let tan = [
                -major_radius * st * m[0] + minor_radius * ct * w[0],
                -major_radius * st * m[1] + minor_radius * ct * w[1],
                -major_radius * st * m[2] + minor_radius * ct * w[2],
            ];
            Some(normalize3(tan))
        }
        // M5 (Y3): the tangent of a transversal surface-pair curve at `x` is
        // `n̂_a × n̂_b` (perpendicular to both surface normals). Parallel
        // normals (tangency) → no finite tangent → `None`, so the candidate
        // stays non-tie-breakable and the loud `AmbiguousCurve` stop stands.
        ssi_rs::SsiCurve::SurfacePair { a, b } => {
            let quadric_normal = |q: &ssi_rs::QuadricSurface| -> Option<[f64; 3]> {
                match q {
                    ssi_rs::QuadricSurface::Cylinder {
                        axis_point,
                        axis_dir,
                        ..
                    } => {
                        let ap = axis_point.as_array();
                        let ad = normalize3(axis_dir.as_array());
                        let w = [x.x() - ap[0], x.y() - ap[1], x.z() - ap[2]];
                        let along = w[0] * ad[0] + w[1] * ad[1] + w[2] * ad[2];
                        let radial = [
                            w[0] - along * ad[0],
                            w[1] - along * ad[1],
                            w[2] - along * ad[2],
                        ];
                        let rl =
                            (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2])
                                .sqrt();
                        (rl > cad_primitives::MIN_FEATURE_SIZE)
                            .then(|| [radial[0] / rl, radial[1] / rl, radial[2] / rl])
                    }
                    // Cone normal: cosα·r̂ − sign(h)·sinα·â (the unit gradient of
                    // `radial − |h|·tanα`; matches `surface_value_and_normal`).
                    ssi_rs::QuadricSurface::Cone {
                        apex,
                        axis_dir,
                        half_angle,
                    } => {
                        let ap = apex.as_array();
                        let ad = normalize3(axis_dir.as_array());
                        let w = [x.x() - ap[0], x.y() - ap[1], x.z() - ap[2]];
                        let h = w[0] * ad[0] + w[1] * ad[1] + w[2] * ad[2];
                        let radial = [w[0] - h * ad[0], w[1] - h * ad[1], w[2] - h * ad[2]];
                        let rl =
                            (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2])
                                .sqrt();
                        (rl > cad_primitives::MIN_FEATURE_SIZE).then(|| {
                            let sgn = if h >= 0.0 { 1.0 } else { -1.0 };
                            let (sa, ca) = half_angle.sin_cos();
                            normalize3([
                                ca * radial[0] / rl - sgn * sa * ad[0],
                                ca * radial[1] / rl - sgn * sa * ad[1],
                                ca * radial[2] / rl - sgn * sa * ad[2],
                            ])
                        })
                    }
                    // M5 torus arm (YT3): the torus normal is the unit
                    // gradient `surface_value_and_normal` already computes.
                    ssi_rs::QuadricSurface::Torus {
                        center,
                        axis_dir,
                        major_radius,
                        minor_radius,
                    } => surface_value_and_normal(
                        Surface::Torus {
                            center: *center,
                            axis_dir: *axis_dir,
                            major_radius: *major_radius,
                            minor_radius: *minor_radius,
                        },
                        [x.x(), x.y(), x.z()],
                    )
                    .map(|(_, n)| n),
                    _ => None,
                }
            };
            let (na, nb) = (quadric_normal(a)?, quadric_normal(b)?);
            let cx = [
                na[1] * nb[2] - na[2] * nb[1],
                na[2] * nb[0] - na[0] * nb[2],
                na[0] * nb[1] - na[1] * nb[0],
            ];
            let cl = (cx[0] * cx[0] + cx[1] * cx[1] + cx[2] * cx[2]).sqrt();
            (cl > 1e-3).then(|| normalize3(cx))
        }
        _ => None,
    }
}

/// Perpendicular distance of `p` to the line `(point, dir)` (`dir` need not be
/// unit). PR-F3 line membership / residual metric.
pub(crate) fn line_perp_distance(p: Point3, point: Point3, dir: Vector3) -> f64 {
    let d = normalize3(dir.as_array());
    let pt = point.as_array();
    let x = p.as_array();
    let w = [x[0] - pt[0], x[1] - pt[1], x[2] - pt[2]];
    let along = w[0] * d[0] + w[1] * d[1] + w[2] * d[2];
    let perp = [
        w[0] - along * d[0],
        w[1] - along * d[1],
        w[2] - along * d[2],
    ];
    (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt()
}

/// R0072: position tie-break among near-coincident PARALLEL line candidates.
///
/// A near-tangent `plane ∩ cylinder` secant yields two near-coincident parallel
/// generators; both pass the chord-band containment test, so a `matched == 1`
/// selector deadlocks (`AmbiguousCurve`). The tangent-direction discriminator
/// cannot help — parallel lines share a direction. But the mesh edge lies on
/// exactly ONE generator, which is nearer to BOTH endpoints.
///
/// Given matched line candidates `(point, unit dir)` and the edge endpoints,
/// return the index whose endpoint-distance interval `[min, max]` lies strictly
/// below every other candidate's (`hi_w < lo_j ∀ j≠w`): the winner's worst
/// endpoint still beats every rival's best, so the endpoints unambiguously lie
/// on it. Margin-free and scale-free. Returns `None` (caller keeps its loud
/// stop) when there are < 2 candidates, the candidates are NOT mutually parallel
/// (a transversal multi-match the tangent pass owns), or the intervals overlap
/// (generators merged below mesh resolution — true-tangency territory). P9: a
/// proximity tie-break on geometry already gate-verified on both surfaces, never
/// a band widening; genuine ambiguity is preserved. Spec
/// `specs/yr_r0072_parallel_line_position_tiebreak.md`.
pub(crate) fn select_disjoint_parallel_line(
    cands: &[(Point3, Vector3)],
    p_s: Point3,
    p_e: Point3,
) -> Option<usize> {
    if cands.len() < 2 {
        return None;
    }
    // Every candidate must be mutually parallel — the case the tangent
    // discriminator structurally cannot resolve. (The disjoint-interval core is
    // sound for crossing lines too; that generalization is exposed separately as
    // `select_disjoint_line_by_distance` for the R0008 cone-apex case, keeping
    // this wrapper's R0072-only contract — and its callers — byte-identical.)
    let dirs: Vec<[f64; 3]> = cands.iter().map(|c| normalize3(c.1.as_array())).collect();
    for w in dirs.windows(2) {
        let (a, b) = (w[0], w[1]);
        let c = [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ];
        if (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt() >= cad_primitives::TAU_MODEL {
            return None;
        }
    }
    select_disjoint_line_by_distance(cands, p_s, p_e)
}

/// The disjoint perpendicular-distance interval core shared by the parallel
/// (R0072, `select_disjoint_parallel_line`) and crossing (R0008) line
/// selectors. Given matched line candidates `(point, dir)` and the edge
/// endpoints, return the index whose endpoint perp-distance interval
/// `[min, max]` lies STRICTLY below every other candidate's (`hi_w < lo_j
/// ∀ j≠w`): the winner's worst endpoint still beats every rival's best, so the
/// endpoints unambiguously lie on it. Margin-free and scale-free. Returns
/// `None` for < 2 candidates or overlapping intervals (ambiguity preserved).
///
/// This is a pure POSITION discriminator — it makes NO parallelism assumption,
/// so it is sound for crossing lines (e.g. the two generators of a cone
/// sectioned through its apex, R0008) as well as parallel ones. P9: a proximity
/// tie-break on geometry already gate-verified on both surfaces, never a band
/// widening. Spec `specs/yr_r0008_cone_apex_generators.md`.
pub(crate) fn select_disjoint_line_by_distance(
    cands: &[(Point3, Vector3)],
    p_s: Point3,
    p_e: Point3,
) -> Option<usize> {
    if cands.len() < 2 {
        return None;
    }
    let ivs: Vec<(f64, f64)> = cands
        .iter()
        .map(|c| {
            let ds = line_perp_distance(p_s, c.0, c.1);
            let de = line_perp_distance(p_e, c.0, c.1);
            (ds.min(de), ds.max(de))
        })
        .collect();
    let wk = (0..ivs.len()).min_by(|&i, &j| {
        ivs[i]
            .1
            .partial_cmp(&ivs[j].1)
            .unwrap_or(std::cmp::Ordering::Equal)
    })?;
    let hi_w = ivs[wk].1;
    if (0..ivs.len()).all(|k| k == wk || hi_w < ivs[k].0) {
        Some(wk)
    } else {
        None
    }
}

/// PR-YR11 (spec §1): the true cylinder + cutting plane for one oblique ellipse
/// edge, carried per-vertex (analogous to `vert_circle`'s `(center, normal,
/// radius)`). The cylinder fields are `Surface::Cylinder`; the plane fields are
/// the cutting `Surface::Plane` (`n·x + d = 0`); the ellipse fields are the
/// stored `Curve::Ellipse` (for the relocation parameter `t` + the round-trip).
#[derive(Clone, Copy)]
pub(crate) struct EllipseReloc {
    pub(crate) axis_point: Point3,
    pub(crate) axis_dir: Vector3,
    pub(crate) radius: f64,
    pub(crate) plane_n: Vector3,
    pub(crate) plane_d: f64,
    pub(crate) center: Point3,
    pub(crate) normal: Vector3,
    pub(crate) major_axis: Vector3,
    pub(crate) major_radius: f64,
    pub(crate) minor_radius: f64,
    /// PR-KV9: `Some((other_axis_point, other_axis_dir, combined_band))`
    /// for a cylinder×CYLINDER section — the residual gate then uses the
    /// per-point gradient amplification against the combined band instead
    /// of the global `d_ε` (the metric conversion diverges at surface
    /// tangency, where the Stage-3 surface-membership gate remains the
    /// backstop). `None` keeps the cylinder×plane path byte-identical.
    pub(crate) second_cyl: Option<(Point3, Vector3, f64)>,
}

/// PR-YR11 (spec §2): relocate `p` onto the exact ellipse via the CYLINDER
/// parameterization (Yang §4.3.2) — closed-form, NO quartic. The relocated point
/// lies on BOTH the cylinder (radius `r` about its axis) AND the cutting plane
/// (`n·x + d = 0`), hence exactly on `plane ∩ cylinder` = the ellipse. Returns
/// `(proj, t)` where `t` is the ellipse parameter in the shared
/// [`ellipse_point`] frame, so a relocated vertex tagged `BRepEdge { edge, t }`
/// round-trips exactly.
///
/// LOUD STOPs (P9/P10), never a silent snap / divide-by-~0:
/// - `Err(OnAxis)` when the radial component `ρ < MIN_FEATURE_SIZE`.
/// - `Err(LocalRefinementRequired)` for the out-of-scope axis-parallel section
///   `|n·â| < MIN_FEATURE_SIZE` (the linear axial solve is degenerate there).
pub(crate) fn project_onto_ellipse_via_cylinder(
    p: Point3,
    er: &EllipseReloc,
) -> Result<(Point3, f64), Stage4InvalidReason> {
    let q = er.axis_point.as_array();
    let a_hat = normalize3(er.axis_dir.as_array());
    let n = normalize3(er.plane_n.as_array());
    // The plane offset `d` must be expressed for the UNIT normal `n`. The stored
    // `Surface::Plane` normals in the corpus are already unit, but normalize the
    // offset defensively against the same scale used for `n`.
    let n_raw = er.plane_n.as_array();
    let n_len = (n_raw[0] * n_raw[0] + n_raw[1] * n_raw[1] + n_raw[2] * n_raw[2]).sqrt();
    let d = if n_len < cad_primitives::TAU_WORK {
        er.plane_d
    } else {
        er.plane_d / n_len
    };
    let r = er.radius;
    let x = p.as_array();

    let w = [x[0] - q[0], x[1] - q[1], x[2] - q[2]];
    let along = w[0] * a_hat[0] + w[1] * a_hat[1] + w[2] * a_hat[2];
    let radial = [
        w[0] - along * a_hat[0],
        w[1] - along * a_hat[1],
        w[2] - along * a_hat[2],
    ];
    let rho = (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2]).sqrt();
    if rho < cad_primitives::MIN_FEATURE_SIZE {
        return Err(Stage4InvalidReason::OnAxis);
    }
    let rdir = [radial[0] / rho, radial[1] / rho, radial[2] / rho];

    let n_dot_a = n[0] * a_hat[0] + n[1] * a_hat[1] + n[2] * a_hat[2];
    if n_dot_a.abs() < cad_primitives::MIN_FEATURE_SIZE {
        // Axis-parallel / degenerate-line section: out of scope. Loud STOP rather
        // than dividing by ~0 (spec §6).
        if std::env::var_os("YANG_LRR_PROBE").is_some() {
            eprintln!(
                "YANG_LRR_SITE site=ellipse_axis_parallel_section p={p:?} n_dot_a={n_dot_a:.3e}"
            );
        }
        return Err(Stage4InvalidReason::LocalRefinementRequired);
    }
    let n_dot_q = n[0] * q[0] + n[1] * q[1] + n[2] * q[2];
    let n_dot_rdir = n[0] * rdir[0] + n[1] * rdir[1] + n[2] * rdir[2];
    let s = -(n_dot_q + r * n_dot_rdir + d) / n_dot_a;

    let proj = Point3::new(
        q[0] + s * a_hat[0] + r * rdir[0],
        q[1] + s * a_hat[1] + r * rdir[1],
        q[2] + s * a_hat[2] + r * rdir[2],
    );
    let t = ellipse_param(
        proj,
        er.center,
        er.normal,
        er.major_axis,
        er.major_radius,
        er.minor_radius,
    );
    Ok((proj, t))
}

/// Task #145 mechanism 2 (spec `yang_453_mixed_cycle_conic_backtrack` §3b):
/// the IN-PLANE nearest point on the section ellipse. Unlike
/// [`project_onto_ellipse_via_cylinder`] — which preserves the vertex's
/// cylinder azimuth and amplifies any azimuthal offset by `1/(n·â)` ALONG a
/// near-tangent section — this projection is intrinsic to the ellipse and
/// stays a small multiple of the true off-curve residual everywhere (I6).
///
/// Method ([#1] Patrikalakis-Maekawa-Cho, point-to-curve projection, with the
/// standard first-quadrant symmetry reduction): drop `p` onto the section
/// plane, express it in the shared PR-YR11 ellipse frame as `(u, v)`, reduce
/// to `(|u|, |v|)` where the nearest parameter is UNIQUE on `[0, π/2]`, and
/// BISECT the distance stationarity
/// `f(t) = (a² − b²)·cos t·sin t − |u|·a·sin t + |v|·b·cos t`
/// (`f(0) = |v|·b ≥ 0`, `f(π/2) = −|u|·a ≤ 0` — a guaranteed bracket, so
/// convergence is unconditional; a plain Newton from the `atan2` seed
/// DIVERGES to a far stationary point on eccentric ellipses — the F0047
/// vertex-42 RED measurement). Signs map the solution back to the quadrant.
pub(crate) fn project_onto_ellipse_nearest(
    p: Point3,
    er: &EllipseReloc,
) -> Result<(Point3, f64), Stage4InvalidReason> {
    let n_raw = er.plane_n.as_array();
    let n_len = (n_raw[0] * n_raw[0] + n_raw[1] * n_raw[1] + n_raw[2] * n_raw[2]).sqrt();
    if n_len < cad_primitives::TAU_WORK {
        if std::env::var_os("YANG_LRR_PROBE").is_some() {
            eprintln!("YANG_LRR_SITE site=ellipse_plane_degenerate p={p:?} n_len={n_len:.3e}");
        }
        return Err(Stage4InvalidReason::LocalRefinementRequired);
    }
    let n = [n_raw[0] / n_len, n_raw[1] / n_len, n_raw[2] / n_len];
    let d = er.plane_d / n_len;
    let x = p.as_array();
    // Drop onto the section plane (move = the out-of-plane residual component).
    let h = n[0] * x[0] + n[1] * x[1] + n[2] * x[2] + d;
    let q = [x[0] - h * n[0], x[1] - h * n[1], x[2] - h * n[2]];
    // Shared PR-YR11 ellipse frame (byte-identical to `ellipse_param`).
    let maj = normalize3(er.major_axis.as_array());
    let mindir = crate::geom::ellipse_frame(er.normal, er.major_axis);
    let c = er.center.as_array();
    let w = [q[0] - c[0], q[1] - c[1], q[2] - c[2]];
    let u = w[0] * maj[0] + w[1] * maj[1] + w[2] * maj[2];
    let v = w[0] * mindir[0] + w[1] * mindir[1] + w[2] * mindir[2];
    let a = er.major_radius;
    let b = er.minor_radius;
    let (au, av) = (u.abs(), v.abs());
    let f = |t: f64| -> f64 {
        let (st, ct) = (t.sin(), t.cos());
        (a * a - b * b) * ct * st - au * a * st + av * b * ct
    };
    // Bisection on the guaranteed bracket [0, π/2]; ~80 halvings reach the
    // f64 resolution of the interval unconditionally (deterministic).
    // `f(0) = |v|·b ≥ 0` and `f(π/2) = −|u|·a ≤ 0` hold unconditionally, so
    // the bracket never needs a validity check; the axis-degenerate cases
    // (|u| = 0 or |v| = 0) converge to the correct endpoint or the interior
    // evolute root by the same iteration.
    let mut lo = 0.0_f64;
    let mut hi = std::f64::consts::FRAC_PI_2;
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if f(mid) >= 0.0 {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let tq = 0.5 * (lo + hi);
    // Map the first-quadrant solution back through the sign symmetry (an
    // exactly-zero coordinate keeps the +quadrant representative).
    let ct = tq.cos().copysign(if u == 0.0 { 1.0 } else { u });
    let st = tq.sin().copysign(if v == 0.0 { 1.0 } else { v });
    let proj = Point3::new(
        c[0] + a * ct * maj[0] + b * st * mindir[0],
        c[1] + a * ct * maj[1] + b * st * mindir[1],
        c[2] + a * ct * maj[2] + b * st * mindir[2],
    );
    // Parameter in the `ellipse_param` convention (−π, π].
    let t_out = st.atan2(ct);
    Ok((proj, t_out))
}

/// Task #146 (spec `yang_stage4_circle_pp_line_junction`): the closed-form
/// LINE of two intersecting planes `n1·x + d1 = 0`, `n2·x + d2 = 0` —
/// `dir = n1 × n2`, `point = ((−d1)(n2 × dir) + (−d2)(dir × n1)) / |dir|²`.
/// `None` for (near-)parallel planes (`|n1 × n2|² < TAU_WORK²` — no unique
/// line; the caller STOPs loudly).
pub(crate) fn pp_line(n1: Vector3, d1: f64, n2: Vector3, d2: f64) -> Option<(Point3, Vector3)> {
    let a = normalize3(n1.as_array());
    let b = normalize3(n2.as_array());
    // Normalize the offsets with the same scale as the unit normals.
    let l1 = {
        let r = n1.as_array();
        (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()
    };
    let l2 = {
        let r = n2.as_array();
        (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt()
    };
    if l1 < cad_primitives::TAU_WORK || l2 < cad_primitives::TAU_WORK {
        return None;
    }
    let (e1, e2) = (d1 / l1, d2 / l2);
    let dir = [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ];
    let dd = dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2];
    if dd < cad_primitives::TAU_WORK * cad_primitives::TAU_WORK {
        return None;
    }
    let bxd = [
        b[1] * dir[2] - b[2] * dir[1],
        b[2] * dir[0] - b[0] * dir[2],
        b[0] * dir[1] - b[1] * dir[0],
    ];
    let dxa = [
        dir[1] * a[2] - dir[2] * a[1],
        dir[2] * a[0] - dir[0] * a[2],
        dir[0] * a[1] - dir[1] * a[0],
    ];
    let point = Point3::new(
        ((-e1) * bxd[0] + (-e2) * dxa[0]) / dd,
        ((-e1) * bxd[1] + (-e2) * dxa[1]) / dd,
        ((-e1) * bxd[2] + (-e2) * dxa[2]) / dd,
    );
    Some((point, Vector3::new(dir[0], dir[1], dir[2])))
}

/// Task #146 (spec `yang_stage4_circle_pp_line_junction` branches 4–5): the
/// junction of an exact line with a circle — the line∩SPHERE(C, r) quadratic
/// (exact for BOTH the in-plane and the transversal configuration; a junction
/// point on the circle is on that sphere regardless of the line's
/// inclination), then the circle-plane residual certifies circle membership.
/// Returns the root nearest `current` whose plane residual is within `band`;
/// `None` when the line misses the sphere or no root is on the plane
/// (branch 5 — the caller STOPs loudly).
pub(crate) fn pp_line_circle_junction(
    point: Point3,
    dir: Vector3,
    center: Point3,
    normal: Vector3,
    radius: f64,
    current: Point3,
    band: f64,
) -> Option<Point3> {
    let d = normalize3(dir.as_array());
    let n = normalize3(normal.as_array());
    let p = point.as_array();
    let c = center.as_array();
    let w = [p[0] - c[0], p[1] - c[1], p[2] - c[2]];
    let b_half = w[0] * d[0] + w[1] * d[1] + w[2] * d[2];
    let c0 = w[0] * w[0] + w[1] * w[1] + w[2] * w[2] - radius * radius;
    let disc = b_half * b_half - c0;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let cur = current.as_array();
    let mut best: Option<(f64, Point3)> = None;
    for t in [-b_half - sq, -b_half + sq] {
        let j = [p[0] + t * d[0], p[1] + t * d[1], p[2] + t * d[2]];
        let plane_res = (n[0] * (j[0] - c[0]) + n[1] * (j[1] - c[1]) + n[2] * (j[2] - c[2])).abs();
        if plane_res > band {
            continue;
        }
        let dist2 = (j[0] - cur[0]).powi(2) + (j[1] - cur[1]).powi(2) + (j[2] - cur[2]).powi(2);
        if best.is_none_or(|(bd, _)| dist2 < bd) {
            best = Some((dist2, Point3::new(j[0], j[1], j[2])));
        }
    }
    best.map(|(_, j)| j)
}

/// M5 K11 inc-2 (spec `m5_surface_pair_curve.md` "K11 inc-2"): why a
/// ruling × section-circle junction whose ruling is PARALLEL to the circle's
/// plane has no junction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum CoplanarJunctionDecline {
    /// The ruling is parallel to the circle's plane but OFFSET from it (or, in
    /// the plane, misses the circle): the two section curves never meet, the
    /// arrangement vertex is a chord artefact of two near-missing chains, and
    /// the loud stop stands. Carries the ulp-order plane band the residual was
    /// certified against.
    Miss { plane_band: f64 },
    /// The ruling is tangent to the circle at the junction: a grazing contact,
    /// not a transversal junction. Carries `sin θ`.
    Tangent { sin_theta: f64 },
}

/// M5 K11 inc-2 (2026-09-05, spec `m5_surface_pair_curve.md` "K11 inc-2"):
/// the junction of a cylinder RULING with a section CIRCLE when the ruling
/// lies IN the circle's plane — the `pair curve ∩ plane` junction of an INPUT
/// surface-pair chain (cyl_A × cyl_A') crossed by a cutting plane B that is
/// parallel to cyl_A's axis (its section of cyl_A is a ruling) and
/// perpendicular to cyl_A''s axis (its section of cyl_A' is a circle). Both
/// section curves lie in B, and their in-plane crossing IS the three-surface
/// point `{B, cyl_A, cyl_A'}` the pair chain passes through: a point on the
/// ruling is on B and cyl_A, a point on the circle is on B and cyl_A'. The
/// exact junction is the in-plane line∩circle — [`pp_line_circle_junction`]
/// (the Task #146 line∩sphere quadratic + circle-plane residual certificate),
/// root nearest `current`.
///
/// `line` = (point, direction) of the ruling; `circle` = (center, normal,
/// radius) of the section circle.
///
/// Returns `(junction, gate)`: the exact point and the DERIVED displacement
/// bound the caller gates `|current − junction|` against — the vertex is
/// within `line_band` of the ruling and within `d_eps` of the circle, both
/// in-plane, so its displacement to their crossing is at most
/// `(line_band + d_eps) / sin θ`, θ the angle between the ruling and the
/// circle's tangent at the junction (the pp-circle arm's Branch-6 crossing
/// amplification with the ruling's OWN band added, because a ruling vertex —
/// unlike a pp-line vertex — is not exact in the mesh). Not a widening.
///
/// The certificate separating "in the plane" from "parallel but offset" is
/// the scale-aware junction band of the circle's plane
/// ([`junction_certificate_band`], ulp-order — the increment-3 exactness
/// band): the ruling and the circle are both EXACT sections of the same
/// cutting plane, so a genuine in-plane crossing has ulp residual and an
/// offset of any modelling size is refused. Never the chord band — that
/// would accept a non-junction and land the vertex on the line but off the
/// circle by the offset (P9/P10). A tangent crossing (`sin θ` below
/// `TAU_MODEL`) declines as a grazing contact.
pub(crate) fn ruling_circle_coplanar_junction(
    line: (Point3, Vector3),
    circle: (Point3, Vector3, f64),
    current: Point3,
    line_band: f64,
    d_eps: f64,
) -> Result<(Point3, f64), CoplanarJunctionDecline> {
    let (line_point, line_dir) = line;
    let (center, normal, radius) = circle;
    let c = center.as_array();
    let nr = normal.as_array();
    let plane_band = junction_certificate_band(
        line_point.as_array(),
        Surface::Plane {
            normal,
            d: nr[0] * c[0] + nr[1] * c[1] + nr[2] * c[2],
        },
    );
    let Some(j) = pp_line_circle_junction(
        line_point, line_dir, center, normal, radius, current, plane_band,
    ) else {
        return Err(CoplanarJunctionDecline::Miss { plane_band });
    };
    let n = normalize3(nr);
    let d = normalize3(line_dir.as_array());
    let ja = j.as_array();
    let rvec = normalize3([ja[0] - c[0], ja[1] - c[1], ja[2] - c[2]]);
    let tangent = [
        n[1] * rvec[2] - n[2] * rvec[1],
        n[2] * rvec[0] - n[0] * rvec[2],
        n[0] * rvec[1] - n[1] * rvec[0],
    ];
    let cross = [
        d[1] * tangent[2] - d[2] * tangent[1],
        d[2] * tangent[0] - d[0] * tangent[2],
        d[0] * tangent[1] - d[1] * tangent[0],
    ];
    let sin_theta = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
    if sin_theta < cad_primitives::TAU_MODEL {
        return Err(CoplanarJunctionDecline::Tangent { sin_theta });
    }
    Ok((j, (line_band + d_eps) / sin_theta))
}

/// PR-YR21 (spec §3.1/§3.2): per-vertex Ellipse relocation data for a
/// `cone ∩ plane` oblique section — the cone analog of [`EllipseReloc`]. Carries
/// the true cone (apex / axis / half-angle), the cutting plane (`plane_n` /
/// `plane_d`), the stored ellipse params (for the `ellipse_param` round-trip),
/// and the cone's OWN Stage-1 chord budget `cone_d_eps`
/// (`cone_chord_bound(height, half_angle)`) — NOT the rim-AABB `d_eps`, so a
/// tall-thin cone's residual is gated against the honest cone bound.
#[derive(Clone, Copy)]
pub(crate) struct ConeEllipseReloc {
    pub(crate) apex: Point3,
    pub(crate) axis_dir: Vector3,
    pub(crate) half_angle: f64,
    pub(crate) plane_n: Vector3,
    pub(crate) plane_d: f64,
    pub(crate) center: Point3,
    pub(crate) normal: Vector3,
    pub(crate) major_axis: Vector3,
    pub(crate) major_radius: f64,
    pub(crate) minor_radius: f64,
    pub(crate) cone_d_eps: f64,
}

/// PR-YR22: per-vertex Parabola relocation data for a `cone ∩ plane` θ=α
/// (generator-parallel) section — the parabola sibling of [`ConeEllipseReloc`].
/// Carries the true cone (`apex` / `cone_axis_dir` / `half_angle`), the cutting
/// plane (`plane_n` / `plane_d`), and the stored parabola params (`vertex` /
/// parabola `normal` / `para_axis_dir` — these differ from the cone's
/// `cone_axis_dir`/normal, hence the unambiguous names), plus the cone's OWN
/// Stage-1 chord budget `cone_d_eps`. `focal_length` is not stored: the
/// relocation tag `t` is the conjugate-axis coordinate (needs only `vertex` /
/// `normal` / `para_axis_dir`), and `eval_source` / `is_reversed` recover the
/// full parabola from the output edge's own `Curve::Parabola` fields.
#[derive(Clone, Copy)]
pub(crate) struct ConeParabolaReloc {
    pub(crate) apex: Point3,
    pub(crate) cone_axis_dir: Vector3,
    pub(crate) half_angle: f64,
    pub(crate) plane_n: Vector3,
    pub(crate) plane_d: f64,
    pub(crate) vertex: Point3,
    pub(crate) normal: Vector3,
    pub(crate) para_axis_dir: Vector3,
    pub(crate) cone_d_eps: f64,
}

/// PR-YR23: per-vertex Hyperbola relocation data for a `cone ∩ plane`
/// axis-parallel (HYPE) section — the hyperbola sibling of [`ConeParabolaReloc`].
/// Carries the true cone (`apex` / `cone_axis_dir` / `half_angle`), the cutting
/// plane (`plane_n` / `plane_d`), and the stored hyperbola params (`center` /
/// hyperbola `normal` / `major_axis` / `semi_transverse` / `semi_conjugate`) plus
/// the cone's OWN Stage-1 chord budget `cone_d_eps`. The relocation tag `t` is
/// `asinh(v / b)` where `v` is the conjugate-axis coordinate (`(proj − center)·
/// (normal × major_axis)`) and `b = semi_conjugate` (the `sinh` coordinate is the
/// bijective one). `eval_source` / `is_reversed` recover the full hyperbola from
/// the output edge's own `Curve::Hyperbola` fields. (`semi_transverse` is NOT
/// stored: the relocation tag `t = asinh(v / b)` needs only `semi_conjugate`,
/// mirroring how [`ConeParabolaReloc`] omits `focal_length`.)
#[derive(Clone, Copy)]
pub(crate) struct ConeHyperbolaReloc {
    pub(crate) apex: Point3,
    pub(crate) cone_axis_dir: Vector3,
    pub(crate) half_angle: f64,
    pub(crate) plane_n: Vector3,
    pub(crate) plane_d: f64,
    pub(crate) center: Point3,
    pub(crate) normal: Vector3,
    pub(crate) major_axis: Vector3,
    pub(crate) semi_conjugate: f64,
    pub(crate) cone_d_eps: f64,
}

/// PR-YR21: relocate `p` onto the exact `cone ∩ plane` section (ellipse,
/// parabola or hyperbola — the result is type-agnostic; the caller does its
/// own conic param inversion) by Yang §4.3.2's geometric method: linearize
/// both surfaces as tangent planes at the iterate and step to the closest
/// point of their intersection line `L_k` (`refs/text/yang2025_hybrid_boolean.txt:493-502`),
/// i.e. [`relocate_onto_implicit_pair`] on (cone, plane).
///
/// **Ledger N97 (2026-10-22, R0049).** This used to be a closed-form
/// substitute: keep `p`'s cone AZIMUTH and slide along that generator to the
/// plane. That step is not §4.3.2's — it moves the vertex ALONG the curve by
/// `(radial residual)·(n·r̂)/(n·g)`, unbounded as the generators turn
/// parallel to the plane. R0049's gear-flank facet cuts a 0.015-rad cone
/// with `|n·g| ≈ 6e-3`: a 1.4e-6 radial residual slid the vertex 1.6e-4
/// along the hyperbola and past the {cone, flank, flank} corner 8.4e-6 away,
/// where the exact foot point lies 1.8e-6 off, inside its own facet.
/// The geometric step moves a point by a small multiple of its residual
/// whenever the two surfaces meet transversally, which is the paper's own
/// condition for the method.
///
/// LOUD STOPs (P9/P10), never a silent snap:
/// - `Err(OnAxis)` when `p`'s radial component `ρ < MIN_FEATURE_SIZE` (the
///   cone normal is undefined on its axis).
/// - `Err(LocalRefinementRequired)` when the pair is tangential at an iterate,
///   the iterate meets the axis, the iteration does not converge, or the
///   converged point lies on the other nappe (an apex crossing is not a
///   relocation of `p`).
pub(crate) fn project_onto_cone_section(
    p: Point3,
    apex: Point3,
    axis_dir: Vector3,
    half_angle: f64,
    plane_n: Vector3,
    plane_d: f64,
) -> Result<Point3, Stage4InvalidReason> {
    let ap = apex.as_array();
    let a_hat = normalize3(axis_dir.as_array());
    let axial_rho = |q: [f64; 3]| -> (f64, f64) {
        let w = [q[0] - ap[0], q[1] - ap[1], q[2] - ap[2]];
        let axial = w[0] * a_hat[0] + w[1] * a_hat[1] + w[2] * a_hat[2];
        let r = [
            w[0] - axial * a_hat[0],
            w[1] - axial * a_hat[1],
            w[2] - axial * a_hat[2],
        ];
        (axial, (r[0] * r[0] + r[1] * r[1] + r[2] * r[2]).sqrt())
    };
    let (axial, rho) = axial_rho(p.as_array());
    if rho < cad_primitives::MIN_FEATURE_SIZE {
        return Err(Stage4InvalidReason::OnAxis);
    }
    let cone = Surface::Cone {
        apex,
        axis_dir,
        half_angle,
    };
    let plane = Surface::Plane {
        normal: plane_n,
        d: plane_d,
    };
    let Some(proj) = relocate_onto_implicit_pair(p, cone, plane) else {
        if std::env::var_os("YANG_LRR_PROBE").is_some() {
            eprintln!("YANG_LRR_SITE site=cone_section_geometric_step p={p:?}");
        }
        return Err(Stage4InvalidReason::LocalRefinementRequired);
    };
    let (axial_out, _) = axial_rho(proj.as_array());
    if axial_out * axial <= 0.0 {
        if std::env::var_os("YANG_LRR_PROBE").is_some() {
            eprintln!("YANG_LRR_SITE site=cone_wrong_nappe axial={axial:.3e} -> {axial_out:.3e}");
        }
        return Err(Stage4InvalidReason::LocalRefinementRequired);
    }
    Ok(proj)
}

/// PR-YR21 (spec §3.3): derive a cone's Stage-1 chord budget
/// `cone_chord_bound(height, half_angle)` from the cone OWNER's rim
/// `Curve::Circle`, using the SAME height derivation as `cone_chord_tol_for_owner`
/// / `tol_for`: `height = |(rim_center − apex)·â|`.
///
/// **N72 (P0016).** A cone owner with no rim `Curve::Circle` is NOT a producer
/// fault — it is a cone patch re-entering from a prior boolean, bounded by
/// conic chains alone, and Stage 1 gave it a chord budget all the same
/// ([`owner_stage1_chord_budget`]). This is the exact MIRROR of Stage 3's
/// `cone_chord_tol_for_owner`: P0016 STOPped first there
/// (`AmbiguousCurve { candidates: 0, matched: 0 }`) and then, with that arm
/// fixed, HERE (`LocalRefinementRequired` at `stage4_correct.rs`'s cone-ellipse
/// budget site) — one defect wearing two error texts, and fixing one arm alone
/// only silences the twin. Both now read the same single source back. `None`
/// survives only for an owner with no curved rim of any kind, where the
/// caller's loud STOP stands (P10 — never a `TAU_WORK` default for a curved
/// relocation).
pub(crate) fn cone_chord_budget_from_owner(
    apex: Point3,
    axis_dir: Vector3,
    half_angle: f64,
    owner: &BRep,
) -> Option<f64> {
    let au = normalize3(axis_dir.as_array());
    let ap = apex.as_array();
    for f in owner.faces() {
        if let Surface::Cone { .. } = f.surface {
            for &e_idx in &f.outer_loop {
                if let Curve::Circle { center, .. } = owner.edges()[e_idx as usize].curve {
                    let c = center.as_array();
                    let height =
                        ((c[0] - ap[0]) * au[0] + (c[1] - ap[1]) * au[1] + (c[2] - ap[2]) * au[2])
                            .abs();
                    return Some(cone_chord_bound(height, half_angle));
                }
            }
        }
    }
    // N72: no cone face carries a rim Circle — read back the owner's Stage-1
    // chord budget, the single source Stage 1 sized its charts against.
    owner_stage1_chord_budget(owner)
}

/// PR-YR21 (spec §3.1/§4): the on-both-surfaces residual `max(cone radial,
/// plane)` of `pt` to an exact `cone ∩ plane` ellipse, recomputed from the
/// stored cone/plane. The cone analog of [`ellipse_residual`]. Cone radial
/// residual `|ρ − |axial|·tanα|` + plane residual `|n·x + d|` (plane offset
/// normalized to the unit normal).
pub(crate) fn cone_ellipse_residual(pt: Point3, cer: &ConeEllipseReloc) -> f64 {
    cone_plane_residual(
        pt,
        cer.apex,
        cer.axis_dir,
        cer.half_angle,
        cer.plane_n,
        cer.plane_d,
    )
}

/// PR-YR22: the on-both-surfaces residual `max(cone radial, plane)` of `pt` to an
/// exact `cone ∩ plane` section, recomputed from the stored cone/plane. Cone
/// radial residual `|ρ − |axial|·tanα|` + plane residual `|n·x + d|` (plane
/// offset normalized to the unit normal). Shared by [`cone_ellipse_residual`]
/// (ellipse) and the Stage-4 parabola loop — the conic TYPE does not change this
/// cone+plane residual (it only depends on the two surfaces, not the section
/// shape), so both call it (spec §3.1/§4).
pub(crate) fn cone_plane_residual(
    pt: Point3,
    apex: Point3,
    axis_dir: Vector3,
    half_angle: f64,
    plane_n: Vector3,
    plane_d: f64,
) -> f64 {
    let ap = apex.as_array();
    let a_hat = normalize3(axis_dir.as_array());
    let x = pt.as_array();
    let w = [x[0] - ap[0], x[1] - ap[1], x[2] - ap[2]];
    let axial = w[0] * a_hat[0] + w[1] * a_hat[1] + w[2] * a_hat[2];
    let radial = [
        w[0] - axial * a_hat[0],
        w[1] - axial * a_hat[1],
        w[2] - axial * a_hat[2],
    ];
    let rho = (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2]).sqrt();
    let cone_res = (rho - axial.abs() * half_angle.tan()).abs();

    let n_raw = plane_n.as_array();
    let n_len = (n_raw[0] * n_raw[0] + n_raw[1] * n_raw[1] + n_raw[2] * n_raw[2]).sqrt();
    let (n, d) = if n_len < cad_primitives::TAU_WORK {
        (n_raw, plane_d)
    } else {
        (
            [n_raw[0] / n_len, n_raw[1] / n_len, n_raw[2] / n_len],
            plane_d / n_len,
        )
    };
    let plane_res = (x[0] * n[0] + x[1] * n[1] + x[2] * n[2] + d).abs();
    cone_res.max(plane_res)
}

/// PR-YR11 (spec §4): the on-both-surfaces residual `max(|dist(x,axis)−r|,
/// |n·x+d|)` of `pt` to an exact oblique ellipse (cylinder ∩ plane). Matches the
/// RED Oracle-1 contract. The plane offset is normalized to the unit normal.
pub(crate) fn ellipse_residual(pt: Point3, er: &EllipseReloc) -> f64 {
    let q = er.axis_point.as_array();
    let a_hat = normalize3(er.axis_dir.as_array());
    let x = pt.as_array();
    let w = [x[0] - q[0], x[1] - q[1], x[2] - q[2]];
    let along = w[0] * a_hat[0] + w[1] * a_hat[1] + w[2] * a_hat[2];
    let radial = [
        w[0] - along * a_hat[0],
        w[1] - along * a_hat[1],
        w[2] - along * a_hat[2],
    ];
    let dist = (radial[0] * radial[0] + radial[1] * radial[1] + radial[2] * radial[2]).sqrt();
    let radial_res = (dist - er.radius).abs();

    let n_raw = er.plane_n.as_array();
    let n_len = (n_raw[0] * n_raw[0] + n_raw[1] * n_raw[1] + n_raw[2] * n_raw[2]).sqrt();
    let (n, d) = if n_len < cad_primitives::TAU_WORK {
        (n_raw, er.plane_d)
    } else {
        (
            [n_raw[0] / n_len, n_raw[1] / n_len, n_raw[2] / n_len],
            er.plane_d / n_len,
        )
    };
    let plane_res = (x[0] * n[0] + x[1] * n[1] + x[2] * n[2] + d).abs();
    radial_res.max(plane_res)
}

/// PR-YR10 (spec §4.4): the explicit Stage-4 watertightness gate (§4.4.3).
/// Every directed half-edge `(a, b)` must have exactly one opposite `(b, a)`
/// (a watertight 2-manifold), and each connected shell must be a closed
/// orientable 2-manifold with Euler characteristic
/// `χ = V − E + F = 2 − 2g` for genus `g ≥ 0` (χ even and ≤ 2); odd χ or
/// χ > 2 is impossible for such a shell and is rejected. Returns
/// `Err(NonManifoldOutput)` on failure.
/// KV9-F1 Increment 0c probe (kept env-gated, like the Stage-4 probes): name
/// the specific non-manifold gate that fired via `NONMANIFOLD_SITE_PROBE` so a
/// `NonManifoldOutput` wall self-localizes, then construct the error.
pub(crate) fn non_manifold_at(site: &str, detail: std::fmt::Arguments<'_>) -> YangError {
    if std::env::var("NONMANIFOLD_SITE_PROBE").is_ok() {
        eprintln!("NONMANIFOLD_SITE_PROBE {site}: {detail}");
    }
    // §4.5 trigger T5 (`boolean::failures`): the raise names the faces of
    // the enclosing `NonManifoldScope`, read if the run ends here.
    crate::boolean::failures::note_nonmanifold_raise(site, detail.to_string());
    YangError::NonManifoldOutput
}

/// Orientation of `tri` relative to its ASCENDING-sorted key: `+1` for an
/// even permutation, `−1` for an odd one. `key` must be `tri` sorted (all
/// three vertices distinct). Two triangles with the same key and OPPOSITE
/// sign are a doubled membrane (§ [`remove_doubled_membranes`]).
pub(crate) fn membrane_orientation_sign(tri: [u32; 3], key: [u32; 3]) -> i8 {
    let idx = |v: u32| key.iter().position(|&k| k == v).unwrap();
    let perm = (idx(tri[0]), idx(tri[1]), idx(tri[2]));
    // Even permutations of (0,1,2): (0,1,2),(1,2,0),(2,0,1).
    if matches!(perm, (0, 1, 2) | (1, 2, 0) | (2, 0, 1)) {
        1
    } else {
        -1
    }
}

/// DOUBLED-MEMBRANE removal (spec `yang_doubled_membrane_removal.md`, task
/// #146 χ=3 sub-layer). A DOUBLED MEMBRANE is a pair of triangles with the
/// IDENTICAL vertex set and OPPOSITE winding — a zero-thickness "fin" the
/// mesh boolean mints when a backtrack-spike / near-tangent junction leaves a
/// spur vertex just off a real edge (F0064 op-4 membrane {1237,1282,1290};
/// R0051 op-3 membrane {116,117,132} — the spur apex is used by NOTHING but
/// the two fin copies). The two coincident triangles carry opposite normals,
/// so the pair contributes NOTHING to the represented point-set, yet each of
/// its three shared edges gains one surplus `fwd` + one surplus `rev`
/// directed half-edge. The union shell then reads the topologically
/// IMPOSSIBLE odd Euler characteristic (χ=3: exactly one double-cover edge)
/// and [`check_watertight_2manifold`]'s shell gate stops loud.
///
/// Removing BOTH triangles of every opposite-winding pair is:
/// - **volume / point-set preserving** — a membrane is a zero-volume fin;
/// - **balance preserving** — each of the 3 shared edges loses exactly one
///   `fwd` and one `rev`, so the `fwd == rev` watertight invariant is
///   maintained and an edge that drops to zero simply vanishes; the pass can
///   NEVER open a new boundary or unbalance an edge (this is why it is safe
///   without re-checking the surrounding star);
/// - a strict **no-op on any valid 2-manifold**, which never contains two
///   triangles sharing a vertex set, so the entire green corpus is
///   BYTE-IDENTICAL through the pass (I5).
///
/// Purely combinatorial — NO positional tolerance (P9/P10), exactly like
/// [`split_pinch_vertices`]. A SAME-winding duplicate (a distinct defect, not
/// a cancelling fin) is deliberately left for the loud gate. The spur apex
/// vertex is left dangling here and dropped by the caller's
/// `compact_unreferenced_verts` (the pass returns `> 0`, which the caller
/// treats like a §4.5.3 collapse). Deterministic: sorted-triple + triangle
/// index order (I7). Returns the number of triangles removed.
///
/// `attribution` is the per-triangle `(input, face)` map, 1:1 with
/// `mesh.tris`, and is filtered in LOCKSTEP (spec I8). Measured 2026-09-07
/// on R0051 op 3: the pass removed two fins (4 triangles) from the mesh
/// alone, so every later triangle read the attribution of a slot earlier —
/// B's inner-cylinder triangle `(v3, v11, v10)` took the annulus's `face 3`,
/// the recomputed Phase A grouped it into a planar patch, and Stage 6
/// STOPped `s6-planar-loop-nonplanar` on a vertex 1.19e-3 off the plane
/// (a third of the model). A silent relabel one slot wide is a topology
/// defect minted by plumbing, not by geometry.
#[cfg(test)]
pub(crate) fn remove_doubled_membranes(
    mesh: &mut Mesh,
    attribution: &mut Vec<Option<TriangleAttribution>>,
    side_labels: &mut Vec<crate::brep::TriangleSideLabel>,
) -> usize {
    remove_doubled_membranes_scoped(mesh, attribution, side_labels, false)
}

/// Remove opposite-winding coincident triangle pairs, optionally scoped per
/// operand shell (`(surface, sheet_opposite)` from [`crate::brep::TriangleSideLabel`]).
///
/// On the full Stage-4 arrangement (`scope_by_side_label = true`, Yang 2025
/// §4.4.2 `refs/text/yang2025_hybrid_boolean.txt:572-578`), two opposite-winding
/// triangles on the same vertex triple cancel ONLY when they belong to the same
/// operand shell (`(lbl.surface, lbl.sheet_opposite)` equal — an intra-operand
/// fold/fin). Cross-operand coplanar pairs (`[true, false]` vs `[false, true]`)
/// are distinct operand boundaries and must stay intact until post-keep
/// classification. Post-keep (`scope_by_side_label = false`), opposite-winding
/// membranes cancel across operands as well.
#[cfg(test)]
pub(crate) fn remove_doubled_membranes_scoped(
    mesh: &mut Mesh,
    attribution: &mut Vec<Option<TriangleAttribution>>,
    side_labels: &mut Vec<crate::brep::TriangleSideLabel>,
    scope_by_side_label: bool,
) -> usize {
    let mut dummy_bounds = vec![f64::NAN; mesh.tris.len()];
    remove_doubled_membranes_scoped_with_bounds(
        mesh,
        attribution,
        side_labels,
        &mut dummy_bounds,
        scope_by_side_label,
    )
}

#[cfg(test)]
pub(crate) fn remove_doubled_membranes_scoped_with_bounds(
    mesh: &mut Mesh,
    attribution: &mut Vec<Option<TriangleAttribution>>,
    side_labels: &mut Vec<crate::brep::TriangleSideLabel>,
    tri_bounds: &mut Vec<f64>,
    scope_by_side_label: bool,
) -> usize {
    debug_assert_eq!(
        attribution.len(),
        mesh.tris.len(),
        "attribution must be 1:1 with mesh.tris on entry"
    );
    debug_assert_eq!(
        side_labels.len(),
        mesh.tris.len(),
        "side_labels must be 1:1 with mesh.tris on entry"
    );
    assert_eq!(
        tri_bounds.len(),
        mesh.tris.len(),
        "tri_bounds must be 1:1 with mesh.tris on entry"
    );
    use std::collections::BTreeMap;
    type ScopeKey = Option<crate::brep::TriangleSideLabel>;
    type GroupKey = ([u32; 3], ScopeKey);
    // Group triangles by (ascending-sorted vertex triple, scope) → (index, sign).
    // On the full arrangement (`scope_by_side_label = true`, Yang §4.4.2
    // `yang2025_hybrid_boolean.txt:572-578`), scoping by the full
    // `TriangleSideLabel` ensures opposite-winding fins only cancel within the
    // same patch, never tearing a kept patch boundary against a dropped patch.
    let mut groups: BTreeMap<GroupKey, Vec<(usize, i8)>> = BTreeMap::new();
    for (ti, &tri) in mesh.tris.iter().enumerate() {
        let mut key = tri;
        key.sort_unstable();
        // A repeated vertex is a degenerate triangle, not a membrane — leave
        // it for the loud gate.
        if key[0] == key[1] || key[1] == key[2] {
            continue;
        }
        let scope: ScopeKey =
            scope_by_side_label.then(|| side_labels.get(ti).copied().unwrap_or_default());
        groups
            .entry((key, scope))
            .or_default()
            .push((ti, membrane_orientation_sign(tri, key)));
    }
    let mut remove = vec![false; mesh.tris.len()];
    for members in groups.values() {
        if members.len() < 2 {
            continue;
        }
        // Cancel opposite-winding pairs (both directions of the same fin).
        // Any same-winding surplus is a DIFFERENT defect (two coincident
        // like-oriented triangles) and is left untouched (P9 — do not mask an
        // unexplained defect).
        let pos: Vec<usize> = members
            .iter()
            .filter(|&&(_, s)| s > 0)
            .map(|&(i, _)| i)
            .collect();
        let neg: Vec<usize> = members
            .iter()
            .filter(|&&(_, s)| s < 0)
            .map(|&(i, _)| i)
            .collect();
        let k = pos.len().min(neg.len());
        for i in 0..k {
            remove[pos[i]] = true;
            remove[neg[i]] = true;
        }
    }
    let removed = remove.iter().filter(|&&r| r).count();
    if removed > 0 {
        let kept: Vec<[u32; 3]> = mesh
            .tris
            .iter()
            .enumerate()
            .filter(|&(i, _)| !remove[i])
            .map(|(_, &t)| t)
            .collect();
        // Lockstep (I8): the attribution slot of every removed triangle goes
        // with it, so the survivors keep their own `(input, face)`. A
        // shorter-than-mesh attribution (never on the production path) is
        // padded by `get(..).flatten()` exactly as `collapse_vertex` does.
        let kept_attr: Vec<Option<TriangleAttribution>> = (0..mesh.tris.len())
            .filter(|&i| !remove[i])
            .map(|i| attribution.get(i).copied().flatten())
            .collect();
        let kept_labels: Vec<crate::brep::TriangleSideLabel> = (0..mesh.tris.len())
            .filter(|&i| !remove[i])
            .map(|i| side_labels.get(i).copied().unwrap_or_default())
            .collect();
        let kept_bounds: Vec<f64> = (0..mesh.tris.len())
            .filter(|&i| !remove[i])
            .map(|i| tri_bounds[i])
            .collect();
        *mesh = Mesh::new(std::mem::take(&mut mesh.verts), kept);
        *attribution = kept_attr;
        *side_labels = kept_labels;
        *tri_bounds = kept_bounds;
        assert_eq!(tri_bounds.len(), mesh.tris.len());
    }
    removed
}

// The EDGE-pinch extension of [`split_pinch_vertices`] is ON since 2026-09-13
// (spec `yang_tangency_pinch_split.md` §0c — F0060 converts once the assay
// oracle counts shells by edge adjacency), and runs at its SPEC'D placement,
// Stage-4 ENTRY only.
//
// `specs/yang_tangency_pinch_split.md` fixes the placement twice, by
// measurement: §0a.3 "**Therefore the split must run at Stage-4 ENTRY, before
// the §4.4.1(b) merge**" (the merge destroys the `2 × A + 2 × B` evidence the
// certificate needs), and §0b "**The placement.** It must run at Stage-4
// ENTRY. Run at the existing (4a2) site it is inert on F0060". The code arms
// it at BOTH sites, and the late one is not inert everywhere: P0020's mesh is
// MANIFOLD at `s4-entry` and at `after-reloc` (0 over-2 edges, measured
// 2026-10-03 with the four-way `YANG_NM_EDGE_PROBE` bisect of this region) —
// its two 4-valent edges are MINTED inside Stage 4 by §4.5.3's
// reversed-intersection edge collapse, so the §0a certificate is read on a
// mesh the arrangement never produced. The certificate's premise ("the exact
// mesh boolean hands it over, which is the honest output for a line-pinched
// solid" — §0a.1) does not hold there, and splitting anyway cuts a zero-width
// SLIT into an output face, which Stage 6 emits and the next boolean's Stage-1
// chart refuses (`Stage1SelfTouchingLoop`). Deviation **N78**.
//
// **ALWAYS-ON since 2026-10-03 (night UTC).** The full release categorized
// assay with this and the N77 gate on measured **324C / 0W / 22E / 5EE /
// 0T over 351** (8 jobs, 900 s; wall 1129.6 s): exactly two category moves
// (P0019, P0020 → SUPPORTED_CORRECT), zero regressions. The
// `YANG_EDGE_PINCH_SPLIT` / `YANG_EDGE_PINCH_ENTRY_ONLY` knobs were deleted
// 2026-10-16 (cleanup spec §4).

/// EDGE-PINCH per-sheet pairing (spec `yang_tangency_pinch_split.md` §0a).
///
/// A face of one operand that is TANGENT to a face of the other along a whole
/// LINE leaves the exact mesh boolean with edges carrying FOUR triangles — the
/// honest boundary of a line-pinched solid, present in the arrangement itself
/// (measured on F0060: 14 such edges already at Stage-4 entry, all on the two
/// tangent lines). The two sheets have to be told apart before the vertex fans
/// can be separated, and the usual discriminator is unavailable: at a tangency
/// the contact triangles of the curved operand are ZERO-AREA (they lie in the
/// other operand's plane), so first-order dihedral sorting is degenerate by
/// construction.
///
/// The certificate that replaces it is exact and carries no tolerance. A sheet
/// of a tangential contact is `face-of-A ∪ face-of-B`, so it holds exactly one
/// triangle from each operand; and a consistently-wound surface gives each
/// sheet one FORWARD and one REVERSE triangle on the shared edge. Require both
/// (2 + 2 by `InputId`, one forward and one reverse within each operand) and
/// the partition is FORCED: each operand's forward triangle pairs with the
/// other operand's reverse triangle. Returns `None` — leaving the vertex to
/// today's loud gates — whenever the certificate does not hold, so a
/// same-operand self-contact or any other 4-valent edge is never guessed at.
pub(crate) fn edge_pinch_sheets(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    v: u32,
    u: u32,
    star: &[u32],
    local: &[usize],
) -> Option<[(usize, usize); 2]> {
    edge_pinch_sheets_wound(mesh, attribution, v, u, star, local, &|_| false)
}

/// [`edge_pinch_sheets`] read in the RESULT's winding: a triangle `flipped`
/// names (by mesh index) is read with its winding reversed, as the keep will
/// emit it (`TriangleSideLabel::flip_winding_for_op`). On the whole
/// arrangement an operand the op reverses (B of `A − B`) still carries its own
/// winding, and the certificate's forward/reverse pairing is the result's.
pub(crate) fn edge_pinch_sheets_wound(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    v: u32,
    u: u32,
    star: &[u32],
    local: &[usize],
    flipped: &dyn Fn(usize) -> bool,
) -> Option<[(usize, usize); 2]> {
    debug_assert_eq!(local.len(), 4);
    // `(local index, is-forward on v→u, operand)` for each of the four.
    let mut tagged: Vec<(usize, bool, InputId)> = Vec::with_capacity(4);
    for &li in local {
        let ti = star[li] as usize;
        let tri = mesh.tris[ti];
        let fwd = (0..3).any(|k| tri[k] == v && tri[(k + 1) % 3] == u);
        let rev = (0..3).any(|k| tri[k] == u && tri[(k + 1) % 3] == v);
        if fwd == rev {
            return None; // degenerate winding — never guess
        }
        let fwd = fwd != flipped(ti);
        let input = attribution.get(ti).copied().flatten()?.input;
        tagged.push((li, fwd, input));
    }
    let a_count = tagged.iter().filter(|t| t.2 == InputId::A).count();
    if a_count != 2 {
        return None; // not a cross-operand contact
    }
    let pick = |input: InputId, fwd: bool| -> Option<usize> {
        let mut hits = tagged.iter().filter(|t| t.2 == input && t.1 == fwd);
        let first = hits.next()?;
        if hits.next().is_some() {
            return None; // not one-forward-one-reverse within the operand
        }
        Some(first.0)
    };
    let a_fwd = pick(InputId::A, true)?;
    let a_rev = pick(InputId::A, false)?;
    let b_fwd = pick(InputId::B, true)?;
    let b_rev = pick(InputId::B, false)?;
    Some([(a_fwd, b_rev), (a_rev, b_fwd)])
}

/// The sheets of a four-triangle edge of ONE operand on the kept mesh, read
/// from the patches: two triangles of one patch, one forward and one
/// reverse on the edge, are one sheet. It is reached only after the keep on
/// the §4.4.2 order, at a line recorded at Stage-4 entry
/// (`detect_arrangement_tangential_contact_verts`): there the same-point
/// merge of a line end's twins can fold the two sides of an operand's own
/// tangent ruling into one edge, each side's patch meeting it twice (spec
/// `yang_442_classify_after_update.md` §6.4). Anything else is `None`.
pub(crate) fn edge_pinch_sheets_by_patch(
    mesh: &Mesh,
    side_labels: &[crate::brep::TriangleSideLabel],
    v: u32,
    u: u32,
    star: &[u32],
    local: &[usize],
) -> Option<[(usize, usize); 2]> {
    let mut by_patch: std::collections::BTreeMap<u32, Vec<(usize, bool)>> = Default::default();
    for &li in local {
        let ti = star[li] as usize;
        let tri = mesh.tris[ti];
        let fwd = (0..3).any(|k| tri[k] == v && tri[(k + 1) % 3] == u);
        let rev = (0..3).any(|k| tri[k] == u && tri[(k + 1) % 3] == v);
        if fwd == rev {
            return None;
        }
        by_patch
            .entry(side_labels.get(ti)?.cherchi_patch)
            .or_default()
            .push((li, fwd));
    }
    let groups: Vec<&Vec<(usize, bool)>> = by_patch.values().collect();
    if groups.len() != 2 || groups.iter().any(|g| g.len() != 2 || g[0].1 == g[1].1) {
        return None;
    }
    Some([
        (groups[0][0].0, groups[0][1].0),
        (groups[1][0].0, groups[1][1].0),
    ])
}

/// Euclidean length of a candidate pinch edge `(v, u)` — reported by
/// `YANG_EDGE_PINCH_PROBE` so a certified contact can be read against the
/// paper's distance tolerance `d_p` (P0020: 2.507e-6 and 6.155e-6, i.e. 25×
/// and 62× it, which is what refuted the sub-resolution reading of N74).
pub(crate) fn pinch_edge_len(mesh: &Mesh, v: u32, u: u32) -> f64 {
    let p = mesh.verts[v as usize].as_array();
    let q = mesh.verts[u as usize].as_array();
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// Tangency PINCH-VERTEX split (spec `yang_tangency_pinch_split.md`, task
/// #86): a vertex whose triangle star decomposes into ≥ 2 edge-connected
/// components, EACH a closed fan, is the mesh weld of a tangency pinch —
/// the union of two tangentially-touching solids (C0058's equal-R 30°
/// cylinders) self-touches at isolated points, and the standard manifold
/// B-Rep representation is one vertex PER SHEET at the same position
/// (Mäntylä [#23]). Without the split the shell-Euler accounting is a
/// bit-level lottery: an asymmetric weld reads the impossible χ=1 (loud
/// stop), a symmetric one reads χ=0 and SILENTLY masquerades as genus-1.
///
/// Split rule (I1, P9): a vertex splits ONLY when every v-incident edge of
/// its star has exactly 2 incident star triangles (so each component is a
/// closed disk). Open fans, isolated triangles, and non-manifold EDGES
/// (≠ 2 incident triangles — the perpendicular-Steinmetz EDGE-pinch class)
/// leave the vertex untouched and today's gates stay in charge. Split
/// copies carry IDENTICAL position bits (I2) and duplicate the vertex's
/// Stage-4 relocation tags (same curve parameter — the copies sit at the
/// same on-curve point). Deterministic: vertices, triangles, and fan
/// components in index order (I7).
/// Identify vertices of Stage-2 tangential A×B line-contact edges on the full
/// arrangement before Stage-4 collapses (`specs/yang_tangency_pinch_split.md`
/// §0a, ledger N78, `specs/yang_442_classify_after_update.md` §4).
///
/// On the full arrangement every A×B intersection edge is 4-valent (`2 × A +
/// 2 × B`). A transversal crossing flips `inside` across the edge on both
/// operands (`a0.inside[1] != a1.inside[1]`, `b0.inside[0] != b1.inside[0]`),
/// whereas a tangential line contact keeps each operand strictly on one side
/// of the other (`a0.inside[1] == a1.inside[1]` and
/// `b0.inside[0] == b1.inside[0]`). Recording the vertices of those pre-Stage-4
/// tangential edges lets post-keep `split_pinch_vertices_scoped` separate true
/// arrangement line pinches (F0060: 14 edges at `s4-entry`) while refusing
/// Stage-4-minted hairline slits (P0020: 0 tangential edges at `s4-entry`).
pub(crate) fn detect_arrangement_tangential_contact_verts(
    mesh: &Mesh,
    side_labels: &[crate::brep::TriangleSideLabel],
) -> std::collections::BTreeSet<u32> {
    use std::collections::{BTreeMap, BTreeSet};
    debug_assert_eq!(side_labels.len(), mesh.tris.len());
    // Map undirected edge (min, max) -> Vec<(tri_idx, is_fwd)>.
    let mut edge_inc: BTreeMap<(u32, u32), Vec<(usize, bool)>> = BTreeMap::new();
    for (ti, tri) in mesh.tris.iter().enumerate() {
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (u, v) = (tri[i], tri[j]);
            if u == v {
                continue;
            }
            let (lo, hi, fwd) = if u < v { (u, v, true) } else { (v, u, false) };
            edge_inc.entry((lo, hi)).or_default().push((ti, fwd));
        }
    }
    let mut out = BTreeSet::new();
    for (&(u, v), inc) in &edge_inc {
        if inc.len() != 4 {
            continue;
        }
        let mut a_tris: Vec<(bool, bool)> = Vec::with_capacity(2);
        let mut b_tris: Vec<(bool, bool)> = Vec::with_capacity(2);
        for &(ti, fwd) in inc {
            let Some(lbl) = side_labels.get(ti) else {
                continue;
            };
            match lbl.surface {
                [true, false] => a_tris.push((fwd, lbl.inside[1])),
                [false, true] => b_tris.push((fwd, lbl.inside[0])),
                _ => {}
            }
        }
        if a_tris.len() == 2
            && b_tris.len() == 2
            && a_tris[0].0 != a_tris[1].0
            && b_tris[0].0 != b_tris[1].0
            && a_tris[0].1 == a_tris[1].1
            && b_tris[0].1 == b_tris[1].1
        {
            out.insert(u);
            out.insert(v);
        }
    }
    out
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn split_pinch_vertices(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    edge_pinch: bool,
) -> usize {
    let dummy_bounds = vec![f64::NAN; mesh.tris.len()];
    split_pinch_vertices_with_bounds(
        mesh,
        relocations,
        attribution,
        side_labels,
        &dummy_bounds,
        edge_pinch,
        None,
    )
}

/// The pinch split of one Stage-4 site (spec `yang_tangency_pinch_split.md`).
///
/// `edge_pinch = true` is the Stage-4 ENTRY call: it separates the vertices of
/// a LINE pinch (an edge with four triangles carrying the §0a certificate)
/// while the arrangement still holds the certificate, and no other vertex.
/// `edge_pinch = false` is the (4a2) call: it separates a POINT pinch (a
/// vertex whose star is two or more closed fans) and leaves a vertex with a
/// four-triangle edge alone. A point pinch is therefore one vertex — one
/// point of both curves through it — for the whole of Stage 4.
pub(crate) fn split_pinch_vertices_with_bounds(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    tri_bounds: &[f64],
    edge_pinch: bool,
    params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> usize {
    if edge_pinch {
        split_pinch_vertices_where(
            mesh,
            relocations,
            attribution,
            side_labels,
            tri_bounds,
            None,
            params,
            true,
            None,
        )
    } else {
        let empty = std::collections::BTreeSet::new();
        split_pinch_vertices_where(
            mesh,
            relocations,
            attribution,
            side_labels,
            tri_bounds,
            Some(&empty),
            params,
            false,
            None,
        )
    }
}

/// [`split_pinch_vertices`] with an optional vertex allowlist for the 4-valent
/// edge-pinch arm (`None` = allow any certified 4-valent edge; `Some(set)` =
/// allow only edges `(v, u)` whose endpoints both belong to `set`, i.e.
/// pre-Stage-4 arrangement tangential contacts).
#[allow(dead_code)]
pub(crate) fn split_pinch_vertices_scoped(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    allowed_edge_pinch_verts: Option<&std::collections::BTreeSet<u32>>,
) -> usize {
    let dummy_bounds = vec![f64::NAN; mesh.tris.len()];
    split_pinch_vertices_scoped_with_bounds(
        mesh,
        relocations,
        attribution,
        side_labels,
        &dummy_bounds,
        allowed_edge_pinch_verts,
        None,
    )
}

pub(crate) fn split_pinch_vertices_scoped_with_bounds(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    tri_bounds: &[f64],
    allowed_edge_pinch_verts: Option<&std::collections::BTreeSet<u32>>,
    params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> usize {
    split_pinch_vertices_where(
        mesh,
        relocations,
        attribution,
        side_labels,
        tri_bounds,
        allowed_edge_pinch_verts,
        params,
        false,
        None,
    )
}

/// The line-pinch split at Stage-4 entry on the WHOLE arrangement (§4.4.2
/// order, ledger N80; spec `yang_442_classify_after_update.md` §6.4, owner
/// 2026-12-10): a vertex is separated where `op` keeps all four triangles of
/// a certified four-triangle edge through it, one copy per sheet of the
/// result, and nowhere else. The sheets then exist before the same-point
/// merge, as they do on the classify-first order.
pub(crate) fn split_kept_line_pinches(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    tri_bounds: &[f64],
    op: cad_primitives::BoolOp,
    params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> usize {
    split_pinch_vertices_where(
        mesh,
        relocations,
        attribution,
        side_labels,
        tri_bounds,
        None,
        params,
        true,
        Some(op),
    )
}

/// The split itself. With `line_pinch_only` a vertex is separated only when
/// one of its edges carries four triangles (a line pinch, certified per
/// edge); a vertex whose star is two closed fans and nothing else is left as
/// one vertex.
#[allow(clippy::too_many_arguments)]
fn split_pinch_vertices_where(
    mesh: &mut Mesh,
    relocations: &mut Vec<(u32, f64)>,
    attribution: &[Option<TriangleAttribution>],
    side_labels: &[crate::brep::TriangleSideLabel],
    tri_bounds: &[f64],
    allowed_edge_pinch_verts: Option<&std::collections::BTreeSet<u32>>,
    mut params: Option<&mut crate::param_surface::carried::VertexParamMap>,
    line_pinch_only: bool,
    keep: Option<cad_primitives::BoolOp>,
) -> usize {
    debug_assert_eq!(
        side_labels.len(),
        mesh.tris.len(),
        "split_pinch_vertices: side_labels ({}) must be 1:1 with mesh.tris ({})",
        side_labels.len(),
        mesh.tris.len(),
    );
    assert_eq!(
        tri_bounds.len(),
        mesh.tris.len(),
        "split_pinch_vertices: tri_bounds ({}) must be 1:1 with mesh.tris ({})",
        tri_bounds.len(),
        mesh.tris.len(),
    );
    use std::collections::BTreeMap;
    let n = mesh.verts.len();
    let mut incident: Vec<Vec<u32>> = vec![Vec::new(); n];
    for (ti, tri) in mesh.tris.iter().enumerate() {
        for &v in tri {
            incident[v as usize].push(ti as u32);
        }
    }
    fn find(parent: &mut [usize], x: usize) -> usize {
        let mut r = x;
        while parent[r] != r {
            r = parent[r];
        }
        let mut cur = x;
        while parent[cur] != r {
            let next = parent[cur];
            parent[cur] = r;
            cur = next;
        }
        r
    }
    let mut splits = 0usize;
    for v in 0..n as u32 {
        let star = &incident[v as usize];
        if star.len() < 2 {
            continue;
        }
        // Star triangles connect when they share a v-incident edge (v, u).
        let mut by_u: BTreeMap<u32, Vec<usize>> = BTreeMap::new();
        for (li, &ti) in star.iter().enumerate() {
            for &u in &mesh.tris[ti as usize] {
                if u != v {
                    by_u.entry(u).or_default().push(li);
                }
            }
        }
        // Star-edge pairing. A 2-valent v-incident edge pairs its two star
        // triangles (the original closed-fan rule). A 4-valent one is the EDGE
        // PINCH (§0a of the spec): it pairs per-sheet IF it carries the tangency
        // certificate — see `edge_pinch_sheets`. Anything else (boundary fan,
        // an uncertified non-manifold edge) → leave the vertex alone, loud gates
        // unchanged.
        let mut pairs: Vec<(usize, usize)> = Vec::new();
        let mut bail = false;
        if line_pinch_only && by_u.values().all(|l| l.len() != 4) {
            continue;
        }
        if let Some(op) = keep {
            // The whole arrangement (§4.4.2 order): a line is a pinch of the
            // RESULT only where the op keeps all four of its triangles; there
            // the certificate pairs them in the result's winding. A vertex is
            // separated here only where the op keeps or drops every triangle
            // of each edge through it whole. Where an edge carries kept and
            // dropped triangles (a crossing curve, as at a line's end), its
            // two sides must stay one vertex for the update to sample that
            // curve once, and a dropped patch touching both sheets would join
            // them; such a vertex is left to the point split after the keep,
            // which reads the kept mesh (spec §6.4).
            let kept = |ti: usize| side_labels[ti].keep_for_op_with_membrane(op) == Some(true);
            let flipped = |ti: usize| side_labels[ti].flip_winding_for_op(op);
            let mut any_line = false;
            for (&u, l) in &by_u {
                let k = l.iter().filter(|&&li| kept(star[li] as usize)).count();
                match (l.len(), k) {
                    (2, 0 | 2) => pairs.push((l[0], l[1])),
                    (4, 4) => {
                        match edge_pinch_sheets_wound(mesh, attribution, v, u, star, l, &flipped) {
                            Some([a, b]) => {
                                pairs.push(a);
                                pairs.push(b);
                                any_line = true;
                            }
                            None => bail = true,
                        }
                    }
                    (4, 0) => pairs.extend([(l[0], l[1]), (l[1], l[2]), (l[2], l[3])]),
                    _ => bail = true,
                }
                if bail {
                    break;
                }
            }
            if std::env::var_os("YANG_EDGE_PINCH_PROBE").is_some() && any_line {
                eprintln!("[edge-pinch] keep-scoped v{v} bail={bail}");
            }
            if bail || !any_line {
                continue;
            }
        }
        for (&u, l) in by_u.iter().filter(|_| keep.is_none()) {
            let edge_allowed =
                allowed_edge_pinch_verts.is_none_or(|s| s.contains(&v) && s.contains(&u));
            match l.len() {
                2 => pairs.push((l[0], l[1])),
                4 if edge_allowed => match edge_pinch_sheets(mesh, attribution, v, u, star, l) {
                    Some([a, b]) => {
                        if std::env::var_os("YANG_EDGE_PINCH_PROBE").is_some() {
                            eprintln!(
                                "[edge-pinch] v{v} edge ({v},{u}) CERTIFIED (len={:.3e})",
                                pinch_edge_len(mesh, v, u)
                            );
                        }
                        pairs.push(a);
                        pairs.push(b);
                    }
                    None => match allowed_edge_pinch_verts
                        .is_some()
                        .then(|| edge_pinch_sheets_by_patch(mesh, side_labels, v, u, star, l))
                        .flatten()
                    {
                        Some([a, b]) => {
                            pairs.push(a);
                            pairs.push(b);
                        }
                        None => {
                            if std::env::var_os("YANG_EDGE_PINCH_PROBE").is_some() {
                                eprintln!("[edge-pinch] v{v} edge ({v},{u}) REFUSED (4-valent)");
                            }
                            bail = true;
                            break;
                        }
                    },
                },
                other => {
                    if std::env::var_os("YANG_EDGE_PINCH_PROBE").is_some() && other != 2 {
                        eprintln!("[edge-pinch] v{v} edge ({v},{u}) star-valence {other} — bail");
                    }
                    bail = true;
                    break;
                }
            }
        }
        if bail {
            continue;
        }
        let mut parent: Vec<usize> = (0..star.len()).collect();
        for &(x, y) in &pairs {
            let (ra, rb) = (find(&mut parent, x), find(&mut parent, y));
            if ra != rb {
                parent[ra] = rb;
            }
        }
        let mut comps: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for li in 0..star.len() {
            let r = find(&mut parent, li);
            comps.entry(r).or_default().push(li);
        }
        if comps.len() < 2 {
            continue;
        }
        // Every component is a closed fan (its v-edges are 2-valent and both
        // incident triangles landed in the same component by the union).
        // Component containing the lowest triangle index keeps v; each
        // further component gets a fresh vertex with v's position bits.
        let mut comp_list: Vec<Vec<usize>> = comps.into_values().collect();
        comp_list.sort_by_key(|c| c.iter().map(|&li| star[li]).min());
        for comp in comp_list.into_iter().skip(1) {
            let nv = mesh.verts.len() as u32;
            let pos = mesh.verts[v as usize];
            mesh.verts.push(pos);
            if let Some(params) = params.as_deref_mut() {
                params.push_copy(v);
            }
            for &li in &comp {
                let ti = star[li] as usize;
                for slot in mesh.tris[ti].iter_mut() {
                    if *slot == v {
                        *slot = nv;
                    }
                }
            }
            let dup: Vec<(u32, f64)> = relocations
                .iter()
                .filter(|&&(rv, _)| rv == v)
                .map(|&(_, t)| (nv, t))
                .collect();
            relocations.extend(dup);
            splits += 1;
        }
    }
    assert_eq!(tri_bounds.len(), mesh.tris.len());
    splits
}

/// Extract one operand's closed subdivided shell ($M_A$ or $M_B$) from the full
/// welded arrangement (`specs/yang_442_classify_after_update.md` §4, Yang 2025
/// §4.4.2 `refs/text/yang2025_hybrid_boolean.txt:572-578`).
///
/// Shares `mesh.verts` uncompacted so vertex indices match `mesh` directly.
/// Coplanar `[true, true]` overlap triangles belong to both operand shells; on
/// opposite-normal sheets (`sheet_opposite == Some(true)`), `mesh.tris` carries
/// operand A's winding, so operand B's shell reverses those triangles.
pub(crate) fn extract_operand_shell(
    mesh: &Mesh,
    attribution: &TriangleAttributionMap,
    side_labels: &crate::brep::TriangleSideLabelMap,
    input: InputId,
) -> (
    Mesh,
    TriangleAttributionMap,
    Vec<crate::brep::TriangleSideLabel>,
) {
    debug_assert_eq!(side_labels.len(), mesh.tris.len());
    debug_assert_eq!(attribution.attributions.len(), mesh.tris.len());
    let mut tris = Vec::new();
    let mut attrs = Vec::new();
    let mut labels = Vec::new();
    for (ti, &tri) in mesh.tris.iter().enumerate() {
        let lbl = side_labels.labels[ti];
        if !lbl.in_operand(input) {
            continue;
        }
        let oriented = if lbl.operand_winding_reversed(input) {
            [tri[0], tri[2], tri[1]]
        } else {
            tri
        };
        tris.push(oriented);
        attrs.push(attribution.attributions[ti]);
        labels.push(lbl);
    }
    (
        Mesh::new(mesh.verts.clone(), tris),
        TriangleAttributionMap {
            attributions: attrs,
        },
        labels,
    )
}

/// Per-operand closed-manifold gate for the full Stage-4 arrangement
/// (`specs/yang_442_classify_after_update.md` §4 / §5-I3).
///
/// On the full arrangement `M_A ∪ M_B`, global directed half-edge balance is
/// vacuous at every curve edge (`2 fwd == 2 rev`), which could mask an A-hole
/// cancelling a B-hole. Checking $M_A$ and $M_B$ separately enforces exact
/// directed half-edge pairing and even Euler characteristic ($\chi \le 2$) on
/// each subdivided operand shell independently. When `record_t4` is true, any
/// failing operand shell records its unpaired seam faces via §4.5 trigger T4.
pub(crate) fn check_watertight_2manifold_per_operand(
    mesh: &Mesh,
    attribution: &TriangleAttributionMap,
    side_labels: &crate::brep::TriangleSideLabelMap,
    record_t4: bool,
    pinch_sheets: Option<&std::collections::BTreeMap<u32, u32>>,
) -> Result<(), YangError> {
    for input in [InputId::A, InputId::B] {
        let (mut op_mesh, op_attr, op_labels) =
            extract_operand_shell(mesh, attribution, side_labels, input);
        // A line pinch's copies are one point of each operand: the split cut
        // the RESULT's sheets apart, never an operand's own shell.
        if let Some(sheets) = pinch_sheets.filter(|m| !m.is_empty()) {
            for tri in &mut op_mesh.tris {
                for v in tri.iter_mut() {
                    if let Some(&point) = sheets.get(v) {
                        *v = point;
                    }
                }
            }
        }
        if let Err(gate_err) =
            check_watertight_2manifold_with_patch_labels(&op_mesh, Some(&op_labels))
        {
            if record_t4 {
                crate::boolean::failures::record_nonmanifold_mesh_with_patch_labels(
                    &op_mesh,
                    &op_attr,
                    Some(&op_labels),
                );
            }
            return Err(gate_err);
        }
    }
    Ok(())
}

/// Every DOUBLED MEMBRANE of `mesh`: a pair of triangles on the same vertex
/// set with opposite winding (ledger N41), as `(i, j)` triangle indices in
/// ascending order. Purely combinatorial, no tolerance. A zero-volume fin like
/// this keeps every half-edge paired and raises χ by one per membrane, so two
/// of them read an EVEN χ the Euler gate alone would pass; the shell gate
/// therefore names them directly. A same-winding duplicate is a different
/// defect and is not reported here.
pub(crate) fn doubled_membranes(mesh: &Mesh) -> Vec<(usize, usize)> {
    doubled_membranes_scoped(mesh, None)
}

/// [`doubled_membranes`] within one patch: with `patch_labels` (the full
/// Stage-4 arrangement, I3), two opposite-winding sheets of DIFFERENT
/// `TriangleSideLabel` patches are distinct operand boundaries awaiting
/// classification (§4.4.2 `:572-578`), not a fin.
fn doubled_membranes_scoped(
    mesh: &Mesh,
    patch_labels: Option<&[crate::brep::TriangleSideLabel]>,
) -> Vec<(usize, usize)> {
    use std::collections::BTreeMap;
    type Key = ([u32; 3], Option<crate::brep::TriangleSideLabel>);
    let mut groups: BTreeMap<Key, (Vec<usize>, Vec<usize>)> = BTreeMap::new();
    for (ti, &tri) in mesh.tris.iter().enumerate() {
        let mut key = tri;
        key.sort_unstable();
        if key[0] == key[1] || key[1] == key[2] {
            continue;
        }
        let scope = patch_labels.map(|l| l[ti]);
        let g = groups.entry((key, scope)).or_default();
        if membrane_orientation_sign(tri, key) > 0 {
            g.0.push(ti);
        } else {
            g.1.push(ti);
        }
    }
    let mut out: Vec<(usize, usize)> = groups
        .values()
        .flat_map(|(pos, neg)| pos.iter().zip(neg).map(|(&i, &j)| (i.min(j), i.max(j))))
        .collect();
    out.sort_unstable();
    out
}

pub(crate) fn check_watertight_2manifold(mesh: &Mesh) -> Result<(), YangError> {
    check_watertight_2manifold_with_patch_labels(mesh, None)
}

fn check_watertight_2manifold_with_patch_labels(
    mesh: &Mesh,
    patch_labels: Option<&[crate::brep::TriangleSideLabel]>,
) -> Result<(), YangError> {
    use std::collections::{BTreeMap, BTreeSet};
    if let Some(lbls) = patch_labels {
        debug_assert_eq!(lbls.len(), mesh.tris.len());
    }
    // Directed half-edge multiset: every (a,b) must be paired by one (b,a).
    let mut dir: BTreeMap<(u32, u32), i32> = BTreeMap::new();
    for tri in &mesh.tris {
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            *dir.entry((tri[i], tri[j])).or_insert(0) += 1;
        }
    }
    for (&(s, e), &fwd) in &dir {
        let rev = dir.get(&(e, s)).copied().unwrap_or(0);
        if fwd != rev {
            if std::env::var("NONMANIFOLD_SITE_PROBE").is_ok() {
                eprintln!(
                    "NONMANIFOLD_SITE_PROBE s4-halfedge-pairing coords: \
                     v{s}={:?} v{e}={:?}",
                    mesh.verts[s as usize], mesh.verts[e as usize]
                );
                for (ti, tri) in mesh.tris.iter().enumerate() {
                    if tri.contains(&s) && tri.contains(&e) {
                        eprintln!(
                            "NONMANIFOLD_SITE_PROBE s4-halfedge-pairing incident: \
                             tri {ti} {tri:?}"
                        );
                    }
                }
            }
            return Err(non_manifold_at(
                "s4-halfedge-pairing",
                format_args!("edge ({s},{e}) fwd={fwd} rev={rev}"),
            ));
        }
        // NOTE (P10 record, re-confirmed 2026-07-08): do NOT tighten this
        // gate to reject `fwd == rev > 1` double covers — the kept set is
        // LEGITIMATELY edge-doubled at surface-tangency seams (the Steinmetz
        // subtract carries fwd=rev=2 along the tangency line and is a
        // CORRECT solid). This re-measures the standing
        // `yang_kept_mesh_manifold_gate` §2b record: no mesh-level
        // watertight/manifold invariant survives the kept set.
    }
    // A doubled membrane is NOT such a seam: two coincident opposite-winding
    // triangles bound no volume (N41; its cancellation retired 2026-11-06).
    if let Some(&(i, j)) = doubled_membranes_scoped(mesh, patch_labels).first() {
        return Err(non_manifold_at(
            "s4-doubled-membrane",
            format_args!(
                "triangles {i} {:?} and {j} {:?} share a vertex set with opposite winding",
                mesh.tris[i], mesh.tris[j]
            ),
        ));
    }

    // Euler χ = 2 − 2g per connected shell (g ≥ 0). Connectivity via undirected
    // edges; the whole mesh is a union of disjoint closed orientable shells,
    // each of which has χ = 2 − 2g (sphere g=0 / through-hole g=1 / …).
    let n_verts = mesh.num_verts();
    if n_verts == 0 {
        return Ok(());
    }
    // Union-find over vertices through triangle edges.
    let mut parent: Vec<u32> = (0..n_verts as u32).collect();
    fn find(parent: &mut [u32], x: u32) -> u32 {
        let mut r = x;
        while parent[r as usize] != r {
            r = parent[r as usize];
        }
        // Path compression.
        let mut cur = x;
        while parent[cur as usize] != r {
            let next = parent[cur as usize];
            parent[cur as usize] = r;
            cur = next;
        }
        r
    }
    let union = |parent: &mut Vec<u32>, a: u32, b: u32| {
        let ra = find(parent, a);
        let rb = find(parent, b);
        if ra != rb {
            parent[ra as usize] = rb;
        }
    };
    for tri in &mesh.tris {
        union(&mut parent, tri[0], tri[1]);
        union(&mut parent, tri[1], tri[2]);
    }
    // Per-shell V, E (undirected), F, plus per-patch directed counts on
    // multi-covered edges when `patch_labels` is supplied (`M_op` glued across
    // `cherchi_patch` boundaries: if k ≥ 2 distinct patches each carry `(a, b)`
    // as a balanced `(1 fwd, 1 rev)` patch-interior diagonal, those k diagonals
    // are k distinct interior 1-cells of the glued surface CW-complex, whereas
    // intra-patch folds `(2, 2)` or 4-sheet boundary pinches `(1, 0)` keep the
    // single undirected count so odd χ = 3 rejects loudly).
    let mut shell_v: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    let mut shell_e: BTreeMap<u32, BTreeSet<(u32, u32)>> = BTreeMap::new();
    let mut shell_f: BTreeMap<u32, i64> = BTreeMap::new();
    type PatchEdgeCounts = BTreeMap<crate::brep::TriangleSideLabel, (u32, u32)>;
    let mut edge_patch_dir: BTreeMap<(u32, u32), PatchEdgeCounts> = BTreeMap::new();
    for (ti, tri) in mesh.tris.iter().enumerate() {
        let root = find(&mut parent, tri[0]);
        let v_set = shell_v.entry(root).or_default();
        for &vi in tri {
            v_set.insert(vi);
        }
        let e_set = shell_e.entry(root).or_default();
        for (i, j) in [(0usize, 1usize), (1, 2), (2, 0)] {
            let (a, b) = (tri[i], tri[j]);
            let key = if a < b { (a, b) } else { (b, a) };
            e_set.insert(key);
            if let Some(lbls) = patch_labels {
                let entry = edge_patch_dir
                    .entry(key)
                    .or_default()
                    .entry(lbls[ti])
                    .or_insert((0, 0));
                if a < b {
                    entry.0 += 1;
                } else {
                    entry.1 += 1;
                }
            }
        }
        *shell_f.entry(root).or_insert(0) += 1;
    }
    for (root, v_set) in &shell_v {
        let v = v_set.len() as i64;
        let mut e = shell_e.get(root).map(|s| s.len()).unwrap_or(0) as i64;
        if patch_labels.is_some() {
            if let Some(edges) = shell_e.get(root) {
                for key in edges {
                    if let Some(by_patch) = edge_patch_dir.get(key) {
                        if by_patch.len() >= 2
                            && by_patch
                                .values()
                                .all(|&(fwd_p, rev_p)| fwd_p == 1 && rev_p == 1)
                        {
                            e += (by_patch.len() - 1) as i64;
                        }
                    }
                }
            }
        }
        let f = shell_f.get(root).copied().unwrap_or(0);
        let chi = v - e + f;
        // A closed orientable 2-manifold shell has χ = 2 − 2g for integer genus
        // g ≥ 0, so χ is EVEN and ≤ 2. Accept any such χ (sphere χ=2 / g=0;
        // through-hole χ=0 / g=1; …). Reject odd χ or χ > 2 — impossible for a
        // closed orientable manifold → a real defect (NOT a tolerance/fallback
        // relaxation; P9/P10).
        if chi > 2 || chi.rem_euclid(2) != 0 {
            // Probe-only forensics (#188 inc-7): an odd χ means double-cover
            // edges (fwd == rev ≥ 2, admitted above per the tangency-seam
            // record) unbalance the count — name them with coordinates and
            // incident triangles so the site self-localizes.
            if std::env::var("NONMANIFOLD_SITE_PROBE").is_ok() {
                for (&(s, e), &fwd) in &dir {
                    if s < e && fwd >= 2 {
                        eprintln!(
                            "NONMANIFOLD_SITE_PROBE s4-shell-euler double-cover \
                             edge ({s},{e}) fwd={fwd} v{s}={:?} v{e}={:?}",
                            mesh.verts[s as usize], mesh.verts[e as usize]
                        );
                        for (ti, tri) in mesh.tris.iter().enumerate() {
                            let has = |a: u32, b: u32| {
                                [(0, 1), (1, 2), (2, 0)]
                                    .iter()
                                    .any(|&(i, j)| tri[i] == a && tri[j] == b)
                            };
                            if has(s, e) || has(e, s) {
                                eprintln!(
                                    "NONMANIFOLD_SITE_PROBE   tri {ti}: {tri:?} \
                                     [{:?} {:?} {:?}]",
                                    mesh.verts[tri[0] as usize],
                                    mesh.verts[tri[1] as usize],
                                    mesh.verts[tri[2] as usize]
                                );
                            }
                        }
                    }
                }
            }
            return Err(non_manifold_at(
                "s4-shell-euler",
                format_args!("shell root {root} chi={chi} v={v} e={e} f={f}"),
            ));
        }
    }
    Ok(())
}

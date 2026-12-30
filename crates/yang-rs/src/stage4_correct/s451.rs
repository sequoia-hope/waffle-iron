#[allow(clippy::wildcard_imports)]
use super::*;

/// §4.5.1 inc-0 (spec `specs/yang_451_optimize_across_boundaries.md`): the
/// shared constructor for the relocation sweep's `OffCurveBeyondChordBand`
/// STOPs — behaviour identical to constructing the error inline. Under
/// `YANG_451=census` it additionally prints the firing SITE (`#[track_caller]`,
/// so sites don't lie — the `YANG_LRR_PROBE` pattern) and the vertex's
/// incident edge-level curve assignments, the data that decides the spec's
/// Q1: at a curve-graph junction, can the branches be paired by the vertex's
/// own assigned conic?
#[track_caller]
pub(crate) fn offcurve_beyond_chord_band(
    v: u32,
    curves0: &std::collections::BTreeMap<(u32, u32), Curve>,
    inc0: &std::collections::BTreeMap<(u32, u32), Vec<(InputId, Surface)>>,
) -> YangError {
    if std::env::var("YANG_451").as_deref() == Ok("census") {
        let loc = std::panic::Location::caller();
        eprintln!("YANG_451_SITE v{v} at {}:{}", loc.file(), loc.line());
        for (&(s, e), curve) in curves0.iter() {
            if s == v || e == v {
                eprintln!("YANG_451_EDGE v{v} edge=({s},{e}) curve={curve:?}");
            }
        }
        for (&(s, e), entries) in inc0.iter() {
            if s == v || e == v {
                eprintln!("YANG_451_INC v{v} edge=({s},{e}) surfs={entries:?}");
            }
        }
        // Own-curve CHAIN (spec Q1's other half): follow edges assigned the
        // SAME analytic curve VALUE outward from `v`, both directions. This
        // supplies the region's topology; which chain vertices are CONVERGED
        // is adjudicated against the I12 walk's log at the outer STOP catch.
        // `LineSegment` is a unit variant (every segment compares equal), so
        // it cannot key a chain and is skipped — the §4.5 population is conic.
        let mut own_curves: Vec<Curve> = Vec::new();
        for (&(s, e), &c) in curves0.iter() {
            if (s == v || e == v) && c != Curve::LineSegment && !own_curves.contains(&c) {
                own_curves.push(c);
            }
        }
        for curve in &own_curves {
            let nbrs_on = |w: u32| -> Vec<u32> {
                curves0
                    .iter()
                    .filter(|(&(s, e), c)| (s == w || e == w) && *c == curve)
                    .map(|(&(s, e), _)| if s == w { e } else { s })
                    .collect()
            };
            for start in nbrs_on(v) {
                let mut chain = vec![v, start];
                let (mut prev, mut cur) = (v, start);
                let end: &str = loop {
                    if chain.len() > 32 {
                        break "cap";
                    }
                    let next: Vec<u32> = nbrs_on(cur).into_iter().filter(|&x| x != prev).collect();
                    match next.len() {
                        0 => break "chain ends (no continuing same-curve edge)",
                        1 => {
                            prev = cur;
                            cur = next[0];
                            chain.push(cur);
                        }
                        _ => break "own-curve BRANCHES",
                    }
                };
                eprintln!("YANG_451_CHAIN v{v} via v{start}: {chain:?} end={end} curve={curve:?}");
            }
        }
    }
    YangError::stage4_region_invalid(v, Stage4InvalidReason::OffCurveBeyondChordBand)
}

/// §4.5.1 inc-1 census (spec `specs/yang_451_optimize_across_boundaries.md`
/// §7): the record-and-continue valve on the `OffCurveBeyondChordBand` gates.
///
/// Gate OFF (`YANG_451` unset/`0`): returns `Some(err)` and the caller aborts
/// exactly as today — byte-identical. `YANG_451=census`: RECORDS the failure
/// and returns `None`, and the caller SKIPS the vertex's relocation (the
/// paper's "cannot converge" state — the point keeps its mesh position) so
/// the sweep completes and the post-sweep selector measures at the paper's
/// own vantage (§4.5 `:652-656`, failures collected AFTER optimization —
/// inc-0 measured WHY: a mid-sweep refusal cannot see a bound the sweep has
/// not reached). The stage still cannot complete: after the census the FIRST
/// recorded error returns unchanged (P10).
#[track_caller]
pub(crate) fn s451_stop(
    census: bool,
    failures: &mut Vec<(u32, YangError)>,
    v: u32,
    curves0: &std::collections::BTreeMap<(u32, u32), Curve>,
    inc0: &std::collections::BTreeMap<(u32, u32), Vec<(InputId, Surface)>>,
) -> Option<YangError> {
    let err = offcurve_beyond_chord_band(v, curves0, inc0);
    if census {
        failures.push((v, err));
        None
    } else {
        Some(err)
    }
}

/// §4.5 trigger T1 for COLLECTED failures (spec `yang_452_cp_region.md` §3):
/// one site per distinct failed vertex, naming the faces its C_p span
/// traverses — the run "cannot converge to a distance of 0" from the first
/// failure to the nearest successfully optimized points either way. The
/// vantage is the census's: every non-failed vertex is relocated, so `good`
/// is `vertex_converged` minus the failed set minus §4-I9's domain-endpoint
/// crossers. The STOP returned is unchanged (the first error).
pub(crate) fn record_collected_spans(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    a: &BRep,
    b: &BRep,
    entry: &[[f64; 3]],
    failures: &[(u32, YangError)],
) {
    let patches = build_patch_map(mesh, attribution);
    let adj = build_live_adjacency(mesh);
    let graph = IsectGraph::new(mesh, attribution);
    let failed: std::collections::BTreeSet<u32> = failures.iter().map(|&(v, _)| v).collect();
    let good = |w: u32| -> bool {
        !failed.contains(&w)
            && vertex_converged(mesh, &patches, a, b, w)
            && !vertex_crossed_domain_endpoint(mesh, attribution, a, b, &adj, entry, w)
    };
    let mut seen: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for (v, err) in failures {
        if !seen.insert(*v) || (*v as usize) >= mesh.verts.len() {
            continue;
        }
        let (members, bounds, capped) = graph.cp_span(*v, &good);
        if std::env::var_os("YANG_452_PROBE").is_some() {
            eprintln!(
                "[cp-span] T1 v{v} members={} bounds={:?}{} faces at v {} → span {}",
                members.len(),
                bounds.iter().take(4).collect::<Vec<_>>(),
                if capped { " capped" } else { "" },
                patches.get(v).map_or(0, |f| f.len()),
                cp_span_faces(&patches, &members, &bounds).len()
            );
        }
        crate::boolean::failures::record(crate::boolean::failures::FailureSite {
            trigger: crate::boolean::failures::FailureTrigger::RelocationDiverged,
            faces: cp_span_faces(&patches, &members, &bounds),
            detail: format!(
                "v{v} C_p span: {} failing point(s), bounds {:?}{} — {err}",
                members.len(),
                bounds.iter().take(6).collect::<Vec<_>>(),
                if capped { " (capped)" } else { "" }
            ),
        });
    }
}

/// §4.5.1 inc-1: the post-sweep selector census at the paper's vantage —
/// every non-failed vertex is relocated, so "successfully optimized" is
/// finally well-posed. Per recorded failure (deduped by vertex, sweep
/// order): clause 1 (Fig-13 carrier reading), I12's all-curve clause-2 walk
/// (`failed` = the recorded set), and the OWN-CURVE chain with per-vertex
/// convergence — the region's true extent and its bounds, the §4.5.1/§4.5.2
/// verdict data. Census-only prints; the caller returns the first error
/// after this regardless.
#[allow(clippy::too_many_arguments)]
pub(crate) fn s451_post_sweep_census(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    a: &BRep,
    b: &BRep,
    curves0: &std::collections::BTreeMap<(u32, u32), Curve>,
    entry: &[[f64; 3]],
    failures: &[(u32, YangError)],
) {
    let patches = build_patch_map(mesh, attribution);
    let adj = build_live_adjacency(mesh);
    let failed: std::collections::BTreeSet<u32> = failures.iter().map(|&(v, _)| v).collect();
    let on_curve = |w: u32| vertex_on_curve(&patches, w);
    let good = |w: u32| -> bool {
        !failed.contains(&w)
            && vertex_converged(mesh, &patches, a, b, w)
            && !vertex_crossed_domain_endpoint(mesh, attribution, a, b, &adj, entry, w)
    };
    eprintln!(
        "YANG_451_POSTSWEEP failures={} distinct={}",
        failures.len(),
        failed.len()
    );
    let mut seen: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    // Repair previews are per REGION, not per member — dedup by bound pair.
    let mut previewed: std::collections::BTreeSet<(u32, u32)> = std::collections::BTreeSet::new();
    for &(v, _) in failures {
        if !seen.insert(v) {
            continue;
        }
        let pos = mesh.verts[v as usize].as_array();
        let (ca, cb) = carrier_counts(&patches, a, b, v, pos);
        let near = ca.max(cb);
        let class = match near {
            0 => "unlocated",
            1 => "INTERIOR",
            _ => "BOUNDARY",
        };
        eprintln!("YANG_451_POSTSWEEP v{v} carrier=(A{ca},B{cb}) clause1={class}");
        let all_curve_data =
            selector_clause2_walk(mesh, attribution, a, b, &adj, v, &on_curve, &good);
        let all_curve = all_curve_data.is_some();
        // OWN-CURVE region: follow edges assigned the SAME analytic curve
        // VALUE from `v`, each direction, until a `good` vertex (the bound)
        // or the chain gives out. `LineSegment` is a unit variant (every
        // segment equal) and cannot key a chain — skipped.
        let mut own_curves: Vec<Curve> = Vec::new();
        for (&(s, e), &c) in curves0.iter() {
            if (s == v || e == v) && c != Curve::LineSegment && !own_curves.contains(&c) {
                own_curves.push(c);
            }
        }
        let mut bounds_found = 0usize;
        let mut directions = 0usize;
        let mut dir_bounds: Vec<Option<u32>> = Vec::new();
        for curve in &own_curves {
            let nbrs_on = |w: u32| -> Vec<u32> {
                curves0
                    .iter()
                    .filter(|(&(s, e), c)| (s == w || e == w) && *c == curve)
                    .map(|(&(s, e), _)| if s == w { e } else { s })
                    .collect()
            };
            for start in nbrs_on(v) {
                directions += 1;
                let mut this_bound: Option<u32> = None;
                let mut region: Vec<u32> = vec![v];
                let (mut prev, mut cur) = (v, start);
                let outcome: String = loop {
                    if good(cur) {
                        bounds_found += 1;
                        this_bound = Some(cur);
                        break format!("bound v{cur} (converged)");
                    }
                    region.push(cur);
                    if region.len() > 128 {
                        break "cap(128)".to_string();
                    }
                    let next: Vec<u32> = nbrs_on(cur).into_iter().filter(|&x| x != prev).collect();
                    match next.len() {
                        0 => break "chain ends".to_string(),
                        1 => {
                            prev = cur;
                            cur = next[0];
                        }
                        _ => break "own-curve branches".to_string(),
                    }
                };
                eprintln!(
                    "YANG_451_REGION v{v} via v{start}: len={} members={:?} outcome={outcome}",
                    region.len(),
                    &region[..region.len().min(24)]
                );
                dir_bounds.push(this_bound);
            }
        }
        // §4.5.1 inc-2a repair PREVIEW (census-only, spec §9): the data that
        // decides the repair VARIANT per region. The paper replaces the region
        // with the midpoint of the bounds and re-optimizes; whether that
        // optimization stays on ONE surface pair (a DRIFT region — simple
        // projection) or must cross a patch boundary (a STRADDLE region —
        // Fig-12's full cross-boundary mechanism) is readable from the bounds'
        // carried far-operand surfaces. For a shared cone+plane pair the
        // simple repair's outcome is computable outright: project the midpoint
        // onto the section and check the shared certificate on both surfaces —
        // no repair code involved.
        if let [Some(w0), Some(w1)] = dir_bounds[..] {
            let key = (w0.min(w1), w0.max(w1));
            if previewed.insert(key) {
                let p0 = mesh.verts[w0 as usize].as_array();
                let p1 = mesh.verts[w1 as usize].as_array();
                let (sa0, sb0) = carrier_surface_sets(&patches, a, b, w0, p0);
                let (sa1, sb1) = carrier_surface_sets(&patches, a, b, w1, p1);
                // The FAR operand is the one the failed traveller is OFF
                // (count 0). A hull-check failure can be within band on both
                // operands; B is taken as far there, and both sets print.
                let (far0, far1) = if ca == 0 { (&sa0, &sa1) } else { (&sb0, &sb1) };
                let shared_far: Vec<Surface> =
                    far0.iter().filter(|s| far1.contains(s)).copied().collect();
                let all_shared: Vec<Surface> = sa0
                    .iter()
                    .chain(sb0.iter())
                    .filter(|s| sa1.contains(s) || sb1.contains(s))
                    .copied()
                    .collect();
                let mid = [
                    (p0[0] + p1[0]) * 0.5,
                    (p0[1] + p1[1]) * 0.5,
                    (p0[2] + p1[2]) * 0.5,
                ];
                eprintln!(
                    "YANG_451_PREVIEW v{v} bounds=(v{w0},v{w1}) far0={} far1={} \
                     shared_far={} kind={}",
                    far0.len(),
                    far1.len(),
                    shared_far.len(),
                    if shared_far.is_empty() {
                        "STRADDLE (cross-boundary needed)"
                    } else {
                        "DRIFT (single pair)"
                    }
                );
                let cone = all_shared
                    .iter()
                    .copied()
                    .find(|s| matches!(s, Surface::Cone { .. }));
                let plane = all_shared
                    .iter()
                    .copied()
                    .find(|s| matches!(s, Surface::Plane { .. }));
                if let (
                    Some(
                        sc @ Surface::Cone {
                            apex,
                            axis_dir,
                            half_angle,
                        },
                    ),
                    Some(sp @ Surface::Plane { normal, d }),
                ) = (cone, plane)
                {
                    match project_onto_cone_section(
                        Point3::new(mid[0], mid[1], mid[2]),
                        apex,
                        axis_dir,
                        half_angle,
                        normal,
                        d,
                    ) {
                        Ok(proj) => {
                            let pa = proj.as_array();
                            let mut cert = true;
                            let mut dists = String::new();
                            for s in [sc, sp] {
                                let dd = surface_distance_and_normal(s, pa).map(|(x, _)| x.abs());
                                let band = junction_certificate_band(pa, s);
                                cert &= dd.is_some_and(|x| x <= band);
                                dists.push_str(&format!(" d={dd:?}/band={band:.3e}"));
                            }
                            eprintln!(
                                "YANG_451_PREVIEW v{v} simple_projection \
                                 proj=({:.9},{:.9},{:.9}) certificate={cert}{dists}",
                                pa[0], pa[1], pa[2]
                            );
                        }
                        Err(reason) => {
                            eprintln!("YANG_451_PREVIEW v{v} simple_projection FAILED: {reason:?}")
                        }
                    }
                } else {
                    eprintln!(
                        "YANG_451_PREVIEW v{v} shared pair is not cone+plane \
                         ({} shared surfaces) — no closed-form preview in census",
                        all_shared.len()
                    );
                }
            }
        }
        // §4.5.1 inc-3 preview (spec §12): failures with NO own-curve chain
        // (torus-carried — their pair traces no `Curve` conic) preview via the
        // ALL-CURVE walk's bounds and the implicit-pair Newton, the same arm
        // the torus block relocates with. The pair: the bounds' two common
        // surfaces when there are two; else the single common surface plus a
        // carrier surface of the traveller. Certificate + region-scale sanity
        // only — the owner-face hull verdict (C0065's own gate) is NOT
        // previewed and stays with the repair increment.
        if directions == 0 {
            if let Some((walk_bounds, common)) = &all_curve_data {
                if let [w0, w1] = walk_bounds[..] {
                    let key = (w0.min(w1), w0.max(w1));
                    if previewed.insert(key) {
                        let p0 = mesh.verts[w0 as usize].as_array();
                        let p1 = mesh.verts[w1 as usize].as_array();
                        let mid = [
                            (p0[0] + p1[0]) * 0.5,
                            (p0[1] + p1[1]) * 0.5,
                            (p0[2] + p1[2]) * 0.5,
                        ];
                        let pair: Option<(Surface, Surface)> = match common[..] {
                            [s0, s1] => Some((s0, s1)),
                            [s0] => {
                                let (va, vb) = carrier_surface_sets(&patches, a, b, v, pos);
                                va.into_iter()
                                    .chain(vb)
                                    .find(|s| *s != s0)
                                    .map(|s1| (s0, s1))
                            }
                            _ => None,
                        };
                        match pair {
                            Some((s0, s1)) => {
                                match relocate_onto_implicit_pair(
                                    Point3::new(mid[0], mid[1], mid[2]),
                                    s0,
                                    s1,
                                ) {
                                    Some(proj) => {
                                        let pn = proj.as_array();
                                        let mut cert = true;
                                        let mut dists = String::new();
                                        for s in [s0, s1] {
                                            let dd = surface_distance_and_normal(s, pn)
                                                .map(|(x, _)| x.abs());
                                            let band = junction_certificate_band(pn, s);
                                            cert &= dd.is_some_and(|x| x <= band);
                                            dists.push_str(&format!(" d={dd:?}/band={band:.3e}"));
                                        }
                                        let chord = dist3(p0, p1);
                                        let scale_ok = dist3(pn, mid) <= chord;
                                        eprintln!(
                                            "YANG_451_PREVIEW v{v} pair_newton \
                                             bounds=(v{w0},v{w1}) \
                                             proj=({:.9},{:.9},{:.9}) certificate={cert} \
                                             scale_ok={scale_ok}{dists}",
                                            pn[0], pn[1], pn[2]
                                        );
                                    }
                                    None => eprintln!(
                                        "YANG_451_PREVIEW v{v} pair_newton \
                                         bounds=(v{w0},v{w1}) NEWTON DIVERGED"
                                    ),
                                }
                            }
                            None => eprintln!(
                                "YANG_451_PREVIEW v{v} pair_newton: no usable pair \
                                 (common={})",
                                common.len()
                            ),
                        }
                    }
                } else {
                    eprintln!(
                        "YANG_451_PREVIEW v{v} pair_newton: {} all-curve bounds (need 2)",
                        walk_bounds.len()
                    );
                }
            }
        }
        let confirmed = near == 1 && directions == 2 && bounds_found == 2;
        eprintln!(
            "YANG_451_POSTSWEEP v{v} VERDICT clause1={class} allcurve_clause2={all_curve} \
             owncurve_bounds={bounds_found}/{directions} => {}",
            if confirmed {
                "§4.5.1 (region bounded both ways on its own curve)"
            } else {
                "§4.5.2 (a selector condition fails at the paper's vantage)"
            }
        );
    }
}

/// One planned §4.5.1 DRIFT-region repair (spec
/// `specs/yang_451_optimize_across_boundaries.md` §9–10): the region's
/// members collapse onto `survivor`, which moves to `proj` (the closed-form
/// projection of the bounds' midpoint onto the region's shared cone∩plane
/// section) with retag param `t`.
pub(crate) struct S451PlannedRepair {
    pub(crate) survivor: u32,
    pub(crate) victims: Vec<u32>,
    pub(crate) proj: Point3,
    /// Conic repairs carry the curve param for the `relocations` retag; the
    /// torus-region arm carries `None` — the torus block records no retag
    /// (its bookkeeping is `moved` only), and the repair mirrors its arm.
    pub(crate) retag: Option<f64>,
}

/// §4.5.1 inc-2b — the DRIFT-region repair, planned read-only.
///
/// The variant was SELECTED by the inc-2a preview (spec §9): on the measured
/// population every bounded region is a DRIFT region (both bounds carry the
/// SAME far-operand surface) whose midpoint projection certificates on both
/// surfaces — the cross-boundary half of §4.5.1 (truncation, neighbour-patch
/// continuation, q1/q2) has NO measured customer and stays unbuilt until one
/// appears.
///
/// Per distinct recorded failure, walk its own-curve chain both ways to the
/// nearest `good` vertex (converged ∧ not recorded ∧ not an I9-style
/// crosser). A region repairs only when ALL of:
/// - clause 1: every position reading is INTERIOR (the Fig-13 exclusion);
/// - two DISTINCT converged bounds exist (the paper's clause 2);
/// - the bounds share a cone+plane pair and the midpoint's projection onto
///   that section lies within the shared certificate band of BOTH surfaces;
/// - the projection stays at the region's own scale (`|proj − mid| ≤
///   |p0 − p1|` — a sanity STOP that turns a far-side conic landing into a
///   loud decline, never an acceptance band);
/// - §4-I8's containment holds for every collapse (`carried(victim) ⊆
///   carried(survivor at proj)`);
/// - the retag param is computable (Ellipse / Hyperbola — the measured
///   kinds).
///
/// Any condition failing for any recorded failure ⇒ `Err(())` and the caller
/// returns the FIRST recorded error unchanged (P10: no partial acceptance,
/// no band widening — the certificate and the collapse rule are the shared
/// ones).
///
/// Planning is READ-ONLY and complete before the first mutation, so region
/// walks never see a half-collapsed mesh; bounds may be shared between
/// adjacent regions (they are converged, never victims).
/// §4.5.1 inc-4a (spec §14): the DISTINCT surfaces carried by the inc0 edges
/// incident to any vertex in `verts` — the full constraint set a repair's
/// relocation must satisfy. A collapse rewires victims' edges onto the
/// survivor, so the survivor inherits every member's constraints; a repaired
/// position off ANY of them is the R0028 v64 mint (a q-point solved on 2 of
/// its 3 surfaces), never acceptable.
pub(crate) fn s451_constraint_surfaces(
    inc0: &std::collections::BTreeMap<(u32, u32), Vec<(InputId, Surface)>>,
    verts: &[u32],
) -> Vec<Surface> {
    let mut out: Vec<Surface> = Vec::new();
    for (&(s, e), entries) in inc0 {
        if !(verts.contains(&s) || verts.contains(&e)) {
            continue;
        }
        for &(_input, surf) in entries {
            if !out.contains(&surf) {
                out.push(surf);
            }
        }
    }
    out
}

#[allow(clippy::too_many_arguments)] // the READ-ONLY planner takes the stage's shared context
pub(crate) fn s451_plan_repairs(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    a: &BRep,
    b: &BRep,
    curves0: &std::collections::BTreeMap<(u32, u32), Curve>,
    inc0: &std::collections::BTreeMap<(u32, u32), Vec<(InputId, Surface)>>,
    entry: &[[f64; 3]],
    failures: &[(u32, YangError)],
) -> Result<Vec<S451PlannedRepair>, ()> {
    let patches = build_patch_map(mesh, attribution);
    let adj = build_live_adjacency(mesh);
    let failed: std::collections::BTreeSet<u32> = failures.iter().map(|&(v, _)| v).collect();
    let good = |w: u32| -> bool {
        !failed.contains(&w)
            && vertex_converged(mesh, &patches, a, b, w)
            && !vertex_crossed_domain_endpoint(mesh, attribution, a, b, &adj, entry, w)
    };
    let mut consumed: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    let mut plans: Vec<S451PlannedRepair> = Vec::new();
    let mut creases: Option<[crate::stage4_boundary_curve::CreaseIndex; 2]> = None;
    let trace = std::env::var_os("YANG_451_PROBE").is_some()
        || std::env::var("YANG_451").as_deref() == Ok("census");
    macro_rules! say {
        ($($t:tt)*) => {
            if trace {
                eprintln!($($t)*);
            }
        };
    }

    for &(v, _) in failures {
        if consumed.contains(&v) {
            continue;
        }
        // Clause 1 at the failure itself: an INTERIOR point (`:635-657`, the
        // Fig. 13 exclusion) — no operand carries it on two surfaces. A count
        // of 0 is no boundary reading: an unrelocated arrangement vertex sits
        // off its own plane by rounding (P0005 v443: 1.1e-11 against a
        // 3.0e-12 certificate band), and the repair certifies its own result.
        let pos = mesh.verts[v as usize].as_array();
        let (ca, cb) = carrier_counts(&patches, a, b, v, pos);
        if ca.max(cb) > 1 {
            say!("YANG_451_REPAIR v{v} DECLINE clause1 carrier=(A{ca},B{cb})");
            return Err(());
        }
        // The failure's own conic (LineSegment cannot key a chain).
        let mut own_curves: Vec<Curve> = Vec::new();
        for (&(s, e), &c) in curves0.iter() {
            if (s == v || e == v) && c != Curve::LineSegment && !own_curves.contains(&c) {
                own_curves.push(c);
            }
        }
        if own_curves.is_empty() {
            // §4.5.1 inc-3 TORUS-REGION arm (spec §12–13): the failure's pair
            // traces no `Curve` conic (torus-carried), so region and bounds
            // come from the intersection-curve graph and the re-optimization
            // is the torus block's own implicit-pair Newton — accepted by the
            // SAME three-part reading its gate uses: shared certificate,
            // region scale, and the owner-face hull
            // (`planar_partner_hull_contains`, the extracted gate reading).
            // k = 1 only: both bounds must be DIRECT curve neighbours of the
            // failure — no measured k>1 torus customer.
            let on_curve = |w: u32| vertex_on_curve(&patches, w);
            let Some((walk_bounds, _common)) =
                selector_clause2_walk(mesh, attribution, a, b, &adj, v, &on_curve, &good)
            else {
                say!("YANG_451_REPAIR v{v} DECLINE torus arm: clause 2 fails");
                return Err(());
            };
            let [w0, w1] = walk_bounds[..] else {
                say!(
                    "YANG_451_REPAIR v{v} DECLINE torus arm: {} bounds (need 2)",
                    walk_bounds.len()
                );
                return Err(());
            };
            let direct = |w: u32| adj.get(&v).is_some_and(|nb| nb.contains(&w)) && on_curve(w);
            if !(direct(w0) && direct(w1)) {
                say!("YANG_451_REPAIR v{v} DECLINE torus arm: region k > 1");
                return Err(());
            }
            let p0 = mesh.verts[w0 as usize].as_array();
            let p1 = mesh.verts[w1 as usize].as_array();
            let mid = [
                (p0[0] + p1[0]) * 0.5,
                (p0[1] + p1[1]) * 0.5,
                (p0[2] + p1[2]) * 0.5,
            ];
            // §4.5.1 inc-4b (spec §14): the solve set is the failure's FULL
            // inc0 constraint set, not a pair completed from carrier order.
            // 3 distinct surfaces = the paper's q-point on C_b (`:665-668`,
            // "solve the intersection points q1 and q2 on C_b using Newton's
            // method") computed as 3 implicits — the same primitive the
            // sweep's own triple block uses. The walk still supplies the
            // bounds; `common` is no longer the solve authority.
            let constraints = s451_constraint_surfaces(inc0, &[v]);
            let midp = Point3::new(mid[0], mid[1], mid[2]);
            let proj = match constraints[..] {
                [s0, s1] => relocate_onto_implicit_pair(midp, s0, s1),
                [s0, s1, s2] => relocate_onto_implicit_triple(midp, s0, s1, s2),
                _ => {
                    say!(
                        "YANG_451_REPAIR v{v} DECLINE torus arm: {} constraint surfaces \
                         (need 2 or 3)",
                        constraints.len()
                    );
                    return Err(());
                }
            };
            let Some(proj) = proj else {
                say!(
                    "YANG_451_REPAIR v{v} DECLINE torus arm: Newton diverged on {} surfaces",
                    constraints.len()
                );
                return Err(());
            };
            let pa2 = proj.as_array();
            // inc-4a: certificate on EVERY constraint surface — a projection
            // off any carried surface is the v64 mint, a loud decline.
            for &s in &constraints {
                let ok = surface_distance_and_normal(s, pa2)
                    .is_some_and(|(x, _)| x.abs() <= junction_certificate_band(pa2, s));
                if !ok {
                    say!("YANG_451_REPAIR v{v} DECLINE torus arm: certificate fails on {s:?}");
                    return Err(());
                }
            }
            let chord = dist3(p0, p1);
            if dist3(pa2, mid) > chord {
                say!(
                    "YANG_451_REPAIR v{v} DECLINE torus arm: projection left the region \
                     scale (|proj-mid|={:.3e} > |bounds|={:.3e})",
                    dist3(pa2, mid),
                    chord
                );
                return Err(());
            }
            let Some(d_eps) = stage4_chord_band(a, b) else {
                say!("YANG_451_REPAIR v{v} DECLINE torus arm: no chord band");
                return Err(());
            };
            for &s in &constraints {
                if planar_partner_hull_contains(a, b, s, pa2, d_eps) == Some(false) {
                    say!(
                        "YANG_451_REPAIR v{v} DECLINE torus arm: owner-face hull refuses \
                         on {s:?}"
                    );
                    return Err(());
                }
            }
            say!(
                "YANG_451_REPAIR torus region k=1 survivor=v{v} bounds=(v{w0},v{w1}) \
                 n_surfs={} proj=({:.9},{:.9},{:.9})",
                constraints.len(),
                pa2[0],
                pa2[1],
                pa2[2]
            );
            consumed.insert(v);
            plans.push(S451PlannedRepair {
                survivor: v,
                victims: Vec::new(),
                proj,
                retag: None,
            });
            continue;
        }
        let [curve] = own_curves[..] else {
            say!(
                "YANG_451_REPAIR v{v} DECLINE own-curve count {} != 1",
                own_curves.len()
            );
            return Err(());
        };
        let nbrs_on = |w: u32| -> Vec<u32> {
            curves0
                .iter()
                .filter(|(&(s, e), c)| (s == w || e == w) && **c == curve)
                .map(|(&(s, e), _)| if s == w { e } else { s })
                .collect()
        };
        let mut members: Vec<u32> = vec![v];
        let mut bounds: Vec<u32> = Vec::new();
        for start in nbrs_on(v) {
            let (mut prev, mut cur) = (v, start);
            loop {
                if good(cur) {
                    bounds.push(cur);
                    break;
                }
                if members.len() > 128 {
                    say!("YANG_451_REPAIR v{v} DECLINE region cap");
                    return Err(());
                }
                if !members.contains(&cur) {
                    members.push(cur);
                }
                let next: Vec<u32> = nbrs_on(cur).into_iter().filter(|&x| x != prev).collect();
                match next.len() {
                    1 => {
                        prev = cur;
                        cur = next[0];
                    }
                    n => {
                        say!(
                            "YANG_451_REPAIR v{v} DECLINE chain via v{start}: {} continuations",
                            n
                        );
                        return Err(());
                    }
                }
            }
        }
        let [w0, w1] = bounds[..] else {
            say!("YANG_451_REPAIR v{v} DECLINE bounds {} != 2", bounds.len());
            return Err(());
        };
        if w0 == w1 {
            say!("YANG_451_REPAIR v{v} DECLINE bounds coincide (v{w0})");
            return Err(());
        }
        members.sort_unstable();
        members.dedup();
        let survivor = members[0];
        // The shared cone+plane pair, read from the bounds' carried surfaces.
        let p0 = mesh.verts[w0 as usize].as_array();
        let p1 = mesh.verts[w1 as usize].as_array();
        let (sa0, sb0) = carrier_surface_sets(&patches, a, b, w0, p0);
        let (sa1, sb1) = carrier_surface_sets(&patches, a, b, w1, p1);
        let shared: Vec<Surface> = sa0
            .iter()
            .chain(sb0.iter())
            .filter(|s| sa1.contains(s) || sb1.contains(s))
            .copied()
            .collect();
        let cone = shared
            .iter()
            .copied()
            .find(|s| matches!(s, Surface::Cone { .. }));
        let plane = shared
            .iter()
            .copied()
            .find(|s| matches!(s, Surface::Plane { .. }));
        let (
            Some(
                sc @ Surface::Cone {
                    apex,
                    axis_dir,
                    half_angle,
                },
            ),
            Some(sp @ Surface::Plane { normal, d }),
        ) = (cone, plane)
        else {
            say!(
                "YANG_451_REPAIR v{v} DECLINE shared pair not cone+plane ({} shared)",
                shared.len()
            );
            return Err(());
        };
        let mid = [
            (p0[0] + p1[0]) * 0.5,
            (p0[1] + p1[1]) * 0.5,
            (p0[2] + p1[2]) * 0.5,
        ];
        let proj = match project_onto_cone_section(
            Point3::new(mid[0], mid[1], mid[2]),
            apex,
            axis_dir,
            half_angle,
            normal,
            d,
        ) {
            Ok(p) => p,
            Err(reason) => {
                say!("YANG_451_REPAIR v{v} DECLINE projection failed: {reason:?}");
                return Err(());
            }
        };
        // The midpoint's step must stay in the plane's face (`:680-683`). One
        // that leaves it is Fig. 12 proper: truncate at C_b and continue on
        // S1 (`cone_section_continue_across_crease`), then q1 / q2 on C_b —
        // and q1 / q2 is not built (N90), so it declines loudly.
        let crease_idx = creases.get_or_insert_with(|| {
            [
                crate::stage4_boundary_curve::CreaseIndex::build(a),
                crate::stage4_boundary_curve::CreaseIndex::build(b),
            ]
        });
        let leaves =
            members
                .iter()
                .filter_map(|m| patches.get(m))
                .flatten()
                .any(|&(input, face)| {
                    let slot = match input {
                        InputId::A => 0,
                        InputId::B => 1,
                    };
                    crease_idx[slot].faces.get(face as usize).is_some_and(|cr| {
                        cone_section_step_leaves_face(
                            Point3::new(mid[0], mid[1], mid[2]),
                            proj,
                            (normal, d),
                            cr,
                        )
                    })
                });
        if leaves {
            say!(
                "YANG_451_REPAIR v{v} DECLINE the midpoint's step leaves its face: \
                 continuation on S1 needs q1/q2 on C_b (N90)"
            );
            return Err(());
        }
        let pa = proj.as_array();
        // Shared certificate on BOTH surfaces — the same reading the selector
        // and §4-I9 use; no new band.
        for s in [sc, sp] {
            let ok = surface_distance_and_normal(s, pa)
                .is_some_and(|(x, _)| x.abs() <= junction_certificate_band(pa, s));
            if !ok {
                say!("YANG_451_REPAIR v{v} DECLINE certificate fails on {s:?}");
                return Err(());
            }
        }
        // §4.5.1 inc-4a (spec §14): the survivor inherits every member's inc0
        // edges under the collapse, so the projection must ALSO certificate on
        // every surface the whole region carries — a third surface here is a
        // boundary-crossing region (the R0028 v64 shape) and declines loudly.
        for s in s451_constraint_surfaces(inc0, &members) {
            let ok = surface_distance_and_normal(s, pa)
                .is_some_and(|(x, _)| x.abs() <= junction_certificate_band(pa, s));
            if !ok {
                say!("YANG_451_REPAIR v{v} DECLINE region constraint surface fails at proj: {s:?}");
                return Err(());
            }
        }
        // Region-scale sanity: a projection landing on a FAR part of the same
        // infinite conic is a wrong answer — STOP, never accept.
        let chord = dist3(p0, p1);
        if dist3(pa, mid) > chord {
            say!(
                "YANG_451_REPAIR v{v} DECLINE projection left the region scale \
                 (|proj-mid|={:.3e} > |bounds|={:.3e})",
                dist3(pa, mid),
                chord
            );
            return Err(());
        }
        // Retag param on the region's own conic (the measured kinds).
        let t = match curve {
            Curve::Ellipse {
                center,
                normal: en,
                major_axis,
                major_radius,
                minor_radius,
            } => ellipse_param(proj, center, en, major_axis, major_radius, minor_radius),
            Curve::Hyperbola {
                center,
                normal: hn,
                major_axis,
                semi_conjugate,
                ..
            } => {
                // t = asinh(v_coord / b) in the stored frame — the same
                // round-trip the cone-hyperbola arm records.
                let n = normalize3(hn.as_array());
                let maj = normalize3(major_axis.as_array());
                let conj = [
                    n[1] * maj[2] - n[2] * maj[1],
                    n[2] * maj[0] - n[0] * maj[2],
                    n[0] * maj[1] - n[1] * maj[0],
                ];
                let ctr = center.as_array();
                let vc = (pa[0] - ctr[0]) * conj[0]
                    + (pa[1] - ctr[1]) * conj[1]
                    + (pa[2] - ctr[2]) * conj[2];
                (vc / semi_conjugate).asinh()
            }
            // t = the conjugate-axis coordinate `(proj − vertex)·(normal ×
            // axis)` — the same round-trip the cone-parabola arm records.
            Curve::Parabola {
                vertex,
                normal: pn,
                axis_dir,
                ..
            } => crate::geom::parabola_param(proj, vertex, pn, axis_dir),
            other => {
                say!("YANG_451_REPAIR v{v} DECLINE unretaggable curve kind {other:?}");
                return Err(());
            }
        };
        // §4-I8 containment per collapse, against the survivor's FINAL
        // position: every victim's carried set must be a subset of what the
        // repaired survivor carries.
        let surv_carried: Vec<Surface> = {
            let (xa, xb) = carrier_surface_sets(&patches, a, b, survivor, pa);
            xa.into_iter().chain(xb).collect()
        };
        for &m in &members {
            let mp = mesh.verts[m as usize].as_array();
            let (ma, mb) = carrier_surface_sets(&patches, a, b, m, mp);
            if !ma.iter().chain(mb.iter()).all(|s| surv_carried.contains(s)) {
                say!("YANG_451_REPAIR v{v} DECLINE §4-I8 containment fails for member v{m}");
                return Err(());
            }
        }
        say!(
            "YANG_451_REPAIR region k={} survivor=v{survivor} bounds=(v{w0},v{w1}) \
             proj=({:.9},{:.9},{:.9}) t={t:.6} cone_tan={:.6} chord={chord:.4e}",
            members.len(),
            pa[0],
            pa[1],
            pa[2],
            half_angle.tan()
        );
        let victims: Vec<u32> = members.iter().copied().filter(|&m| m != survivor).collect();
        consumed.extend(members.iter().copied());
        plans.push(S451PlannedRepair {
            survivor,
            victims,
            proj,
            retag: Some(t),
        });
    }
    // Every recorded failure must belong to a planned region — a failure the
    // walk could not reach (e.g. a torus-carried vertex with no conic edges)
    // means the repair set is incomplete and the stage must STOP.
    for &(v, _) in failures {
        if !consumed.contains(&v) {
            say!("YANG_451_REPAIR v{v} DECLINE not reachable by any planned region");
            return Err(());
        }
    }
    Ok(plans)
}

pub(crate) fn dist3(p: [f64; 3], q: [f64; 3]) -> f64 {
    ((p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)).sqrt()
}

/// §4.5.1 for an INTERIOR point of a `cone ∩ plane` section (ledger N90,
/// `refs/text/yang2025_hybrid_boolean.txt:680-686`): "Instead of taking a
/// full step length that takes the point to a position p1 outside the
/// surface S2 where the point is initially located, we truncate the step so
/// that the point moves to p on the boundary curve C_b between S2 and the
/// neighboring surface S1. In the next iteration, the optimization step of p
/// is computed using the parameterization of S1."
///
/// `proj` is the §4.3.2 step's converged point on cone ∩ S2 (S2 = the
/// section's plane, `plane`). When the step `p → proj` leaves S2's face
/// across one of its creases (`creases`, the face's own) and the surface
/// across that crease is again a plane S1, the optimization continues on
/// cone ∩ S1 from the truncation point and the point lands there. Returns the
/// continued point and the crossed B-Rep edge; `None` = no crossing, or a
/// crossing this form cannot continue (S1 not a plane, so the pair is no
/// longer a cone section; a continuation the cone solve refuses). Those keep
/// `proj`, and the §4.5 domain certificate reports them loudly.
///
/// Not wired: the paper applies it to the bounded MIDPOINT (`:678-683`), and
/// `s451_plan_repairs` declines a midpoint whose step leaves its face, because
/// the paper's last step — q1 / q2 on C_b, seating the point in S1's mesh — is
/// not built (N90). The primitive is pinned for that increment. (Measured
/// 2026-10-23: P0005's fires, which this once continued, were not Fig. 12 —
/// each point's bounds put it on its own facet, and the midpoint stays there.)
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn cone_section_continue_across_crease(
    p: Point3,
    proj: Point3,
    cone: (Point3, Vector3, f64),
    plane: (Vector3, f64),
    creases: &[crate::stage4_boundary_curve::FaceCrease],
) -> Option<(Point3, crate::stage4_boundary_curve::FaceCrease)> {
    let fire = crate::stage4_boundary_curve::boundary_crease_crossed(p, proj, creases)?;
    let crease = &creases[fire.crease];
    let own_is_plane = matches!(
        crease.s_own,
        Surface::Plane { normal, d } if normal == plane.0 && d == plane.1
    );
    let Some(Surface::Plane { normal: n1, d: d1 }) = crease.s_other else {
        return None;
    };
    if !own_is_plane {
        return None;
    }
    // Truncate at C_b: the point on the segment where the divider vanishes.
    let s = fire.f_pre / (fire.f_pre - fire.f_post);
    let (a, b) = (p.as_array(), proj.as_array());
    let at = Point3::new(
        a[0] + s * (b[0] - a[0]),
        a[1] + s * (b[1] - a[1]),
        a[2] + s * (b[2] - a[2]),
    );
    let (apex, axis_dir, half_angle) = cone;
    let q = project_onto_cone_section(at, apex, axis_dir, half_angle, n1, d1).ok()?;
    Some((q, *crease))
}

/// One cone ∩ plane section a Stage-4 vertex relocates onto — the three
/// conic records share the §4.3.2 step and differ only in how the relocated
/// point is tagged with its curve parameter.
#[derive(Clone, Copy)]
pub(crate) enum ConeSection {
    Ellipse(crate::stage4_relocate::ConeEllipseReloc),
    Parabola(crate::stage4_relocate::ConeParabolaReloc),
    Hyperbola(crate::stage4_relocate::ConeHyperbolaReloc),
}

impl ConeSection {
    /// The cone (apex, axis, half-angle).
    pub(crate) fn cone(&self) -> (Point3, Vector3, f64) {
        match self {
            Self::Ellipse(c) => (c.apex, c.axis_dir, c.half_angle),
            Self::Parabola(c) => (c.apex, c.cone_axis_dir, c.half_angle),
            Self::Hyperbola(c) => (c.apex, c.cone_axis_dir, c.half_angle),
        }
    }

    /// The cutting plane (unit normal, offset).
    pub(crate) fn plane(&self) -> (Vector3, f64) {
        match self {
            Self::Ellipse(c) => (c.plane_n, c.plane_d),
            Self::Parabola(c) => (c.plane_n, c.plane_d),
            Self::Hyperbola(c) => (c.plane_n, c.plane_d),
        }
    }

    /// §4.3.2's step onto the section (`project_onto_cone_section`).
    pub(crate) fn step(&self, p: Point3) -> Result<Point3, Stage4InvalidReason> {
        let ((apex, axis, half), (n, d)) = (self.cone(), self.plane());
        project_onto_cone_section(p, apex, axis, half, n, d)
    }

    /// Distance-like residual of `p` against cone and plane.
    pub(crate) fn residual(&self, p: Point3) -> f64 {
        let ((apex, axis, half), (n, d)) = (self.cone(), self.plane());
        cone_plane_residual(p, apex, axis, half, n, d)
    }

    /// The stored curve's parameter at a relocated point, so the unchanged
    /// `eval_source` arm of each conic reproduces the position (oracle 3).
    pub(crate) fn param(&self, proj: Point3) -> f64 {
        let cross = |n: [f64; 3], ax: [f64; 3]| {
            [
                n[1] * ax[2] - n[2] * ax[1],
                n[2] * ax[0] - n[0] * ax[2],
                n[0] * ax[1] - n[1] * ax[0],
            ]
        };
        let along = |origin: Point3, dir: [f64; 3]| {
            let (o, pr) = (origin.as_array(), proj.as_array());
            (pr[0] - o[0]) * dir[0] + (pr[1] - o[1]) * dir[1] + (pr[2] - o[2]) * dir[2]
        };
        match self {
            Self::Ellipse(c) => ellipse_param(
                proj,
                c.center,
                c.normal,
                c.major_axis,
                c.major_radius,
                c.minor_radius,
            ),
            // The conjugate-axis coordinate `(proj − vertex)·(normal × axis)`.
            Self::Parabola(c) => {
                crate::geom::parabola_param(proj, c.vertex, c.normal, c.para_axis_dir)
            }
            // `asinh(v / b)`, `v = (proj − center)·(normal × major)`: the
            // eval is `center + a·cosh(t)·major + b·sinh(t)·(normal×major)`,
            // and sinh is the bijective coordinate.
            Self::Hyperbola(c) => {
                let n = normalize3(c.normal.as_array());
                let maj = normalize3(c.major_axis.as_array());
                (along(c.center, cross(n, maj)) / c.semi_conjugate).asinh()
            }
        }
    }
}

/// Whether §4.3.2's step `p → proj` on a cone ∩ plane section leaves the
/// plane's face: the face's own creases (`creases`, all of one face) and the
/// first one the step crosses. Only a face whose surface IS the section's
/// plane is read — the step's domain is that face.
pub(crate) fn cone_section_step_leaves_face(
    p: Point3,
    proj: Point3,
    plane: (Vector3, f64),
    creases: &[crate::stage4_boundary_curve::FaceCrease],
) -> bool {
    let own_is_plane = creases.first().is_some_and(|c| {
        matches!(
            c.s_own,
            Surface::Plane { normal, d } if normal == plane.0 && d == plane.1
        )
    });
    own_is_plane
        && crate::stage4_boundary_curve::boundary_crease_crossed(p, proj, creases).is_some()
}

/// §4.3.2's step for the curve a relocated vertex is on — the projection its
/// own relocation loop takes, as one type, so §4.5.1 can restart a region's
/// midpoint on every surface pair (ledger N90). `Pair` is the implicit pair
/// of the region's two surfaces: a torus-carried or procedural curve, which
/// carries no curve parameter.
#[derive(Clone, Copy)]
pub(crate) enum SectionStep {
    Circle {
        center: Point3,
        normal: Vector3,
        radius: f64,
    },
    Ellipse(crate::stage4_relocate::EllipseReloc),
    Cone(ConeSection),
    Line(crate::stage4_relocate::LineReloc),
    Pair,
}

impl SectionStep {
    /// The step from `p`, and the curve parameter of the point it reaches
    /// (`None` where the curve has none). `pair` is read by `Pair` only.
    pub(crate) fn step(&self, p: Point3, pair: [Surface; 2]) -> Option<(Point3, Option<f64>)> {
        match self {
            Self::Circle {
                center,
                normal,
                radius,
            } => project_onto_circle(p, *center, *normal, *radius)
                .ok()
                .map(|(q, t)| (q, Some(t))),
            // The in-plane nearest point (N97): the midpoint of two bounds
            // is a chord's, off the cylinder by the whole sagitta, where the
            // azimuth form slides along a near-tangent section.
            Self::Ellipse(er) => project_onto_ellipse_nearest(p, er)
                .ok()
                .map(|(q, t)| (q, Some(t))),
            Self::Cone(sec) => sec.step(p).ok().map(|q| (q, Some(sec.param(q)))),
            Self::Line(lr) => {
                let d = normalize3(lr.dir.as_array());
                let (pt, x) = (lr.point.as_array(), p.as_array());
                let along = (x[0] - pt[0]) * d[0] + (x[1] - pt[1]) * d[1] + (x[2] - pt[2]) * d[2];
                Some((
                    Point3::new(
                        pt[0] + along * d[0],
                        pt[1] + along * d[1],
                        pt[2] + along * d[2],
                    ),
                    Some(along),
                ))
            }
            Self::Pair => relocate_onto_implicit_pair(p, pair[0], pair[1]).map(|q| (q, None)),
        }
    }
}

/// Both operands' crease indices, each built when first read.
pub(crate) struct CreaseCache<'a> {
    breps: [&'a BRep; 2],
    index: [Option<crate::stage4_boundary_curve::CreaseIndex>; 2],
}

impl<'a> CreaseCache<'a> {
    pub(crate) fn new(a: &'a BRep, b: &'a BRep) -> Self {
        Self {
            breps: [a, b],
            index: [None, None],
        }
    }

    /// Whether the step `pre → post` crosses a crease of `face` — the
    /// boundary-point certificate's own reading
    /// (`boundary_domain_postcondition`).
    pub(crate) fn crossed(
        &mut self,
        input: InputId,
        face: u32,
        pre: [f64; 3],
        post: [f64; 3],
    ) -> bool {
        self.fire(input, face, pre, post).is_some()
    }

    /// The crease of `face` the step `pre → post` crosses, by the same
    /// reading as [`Self::crossed`].
    pub(crate) fn fire(
        &mut self,
        input: InputId,
        face: u32,
        pre: [f64; 3],
        post: [f64; 3],
    ) -> Option<(
        crate::stage4_boundary_curve::FaceCrease,
        crate::stage4_boundary_curve::CreaseFire,
    )> {
        let slot = match input {
            InputId::A => 0,
            InputId::B => 1,
        };
        let brep = self.breps[slot];
        let idx = self.index[slot]
            .get_or_insert_with(|| crate::stage4_boundary_curve::CreaseIndex::build(brep));
        let cr = idx.faces.get(face as usize)?;
        let fire = crate::stage4_boundary_curve::boundary_crease_crossed(
            Point3::new(pre[0], pre[1], pre[2]),
            Point3::new(post[0], post[1], post[2]),
            cr,
        )?;
        Some((*cr.get(fire.crease)?, fire))
    }
}

/// One Fig. 12 region, planned (`refs/text/yang2025_hybrid_boolean.txt:676-689`;
/// spec `specs/yang_451_optimize_across_boundaries.md` §17, §18): the bounds'
/// midpoint, stepped by §4.3.2, leaves the face `s2` of operand `x` across the
/// crease it shares with `s1`. The step is truncated at `p_b` on that crease,
/// continued on `s1` to `p`, and the curve's crossings of the crease are `q1`
/// (on `v0`'s side) and `q2` (on `v1`'s).
#[derive(Clone, Debug)]
pub(crate) struct S451SeatPlan {
    /// The region's point that becomes `p`; the others collapse onto it.
    pub(crate) survivor: u32,
    pub(crate) victims: Vec<u32>,
    pub(crate) x: InputId,
    pub(crate) s2: u32,
    pub(crate) s1: u32,
    pub(crate) v0: u32,
    pub(crate) v1: u32,
    pub(crate) p_b: Point3,
    pub(crate) q1: Point3,
    pub(crate) p: Point3,
    pub(crate) q2: Point3,
}

/// What [`s451_plan_domain_repairs`] plans: regions replaced by their
/// bounds' midpoint on their own curve, and Fig. 12 regions whose midpoint
/// crosses into the neighbouring face.
#[derive(Default)]
pub(crate) struct S451DomainPlans {
    pub(crate) repairs: Vec<S451PlannedRepair>,
    pub(crate) seats: Vec<S451SeatPlan>,
}

/// The geometry of one Fig. 12 region (`:680-689`): "we truncate the step so
/// that the point moves to p on the boundary curve C_b between S2 and the
/// neighboring surface S1. In the next iteration, the optimization step of p
/// is computed using the parameterization of S1 … After obtaining the correct
/// position of p, we first solve the intersection points q1 and q2 on C_b
/// using Newton's method."
///
/// `mid → stepped` is the midpoint's full step, which `fired` says leaves
/// `(x, s2)` across one crease. `pair` is the region's one surface of each
/// operand. A reading that does not hold declines the region, which stays
/// §4.5.2's (`:664-666`, "or after crossing boundaries the optimization
/// still fails").
#[allow(clippy::too_many_arguments)]
fn s451_plan_seat(
    creases: &mut CreaseCache,
    faces: &std::collections::BTreeSet<(InputId, u32)>,
    fired: &[(
        (InputId, u32),
        crate::stage4_boundary_curve::FaceCrease,
        crate::stage4_boundary_curve::CreaseFire,
    )],
    pair: [(InputId, Surface); 2],
    bounds: [(u32, [f64; 3]); 2],
    mid: [f64; 3],
    stepped: [f64; 3],
    on: &dyn Fn(Surface, [f64; 3]) -> bool,
) -> Result<(InputId, u32, u32, [Point3; 4]), String> {
    let [((x, s2), crease, fire)] = fired[..] else {
        return Err(format!(
            "the midpoint's step leaves {} faces of the region",
            fired.len()
        ));
    };
    let (Some(s1), Some(surf_s1)) = (crease.face_other, crease.s_other) else {
        return Err("the crossed crease has no neighbouring face".into());
    };
    let surf_s2 = crease.s_own;
    if faces.iter().any(|&(input, face)| input == x && face != s2) {
        return Err("the region lies on two faces of the crossed operand".into());
    }
    let Some(&(_, surf_y)) = pair.iter().find(|&&(input, _)| input != x) else {
        return Err("the region has no surface of the other operand".into());
    };
    if !pair.iter().any(|&(input, s)| input == x && s == surf_s2) {
        return Err("the crossed face is not on the region's surface".into());
    }
    let others: Vec<(InputId, u32)> = faces.iter().copied().filter(|f| f.0 != x).collect();
    let pt = |q: [f64; 3]| Point3::new(q[0], q[1], q[2]);

    // Truncation: where the step meets the crease's divider, taken onto C_b.
    let t = fire.f_pre / (fire.f_pre - fire.f_post);
    if !(t > 0.0 && t < 1.0) {
        return Err("the step does not meet the crease between its ends".into());
    }
    let at_divider = [
        mid[0] + t * (stepped[0] - mid[0]),
        mid[1] + t * (stepped[1] - mid[1]),
        mid[2] + t * (stepped[2] - mid[2]),
    ];
    let Some(p_b) = relocate_onto_implicit_pair(pt(at_divider), surf_s2, surf_s1) else {
        return Err("the truncated step does not reach C_b".into());
    };
    let pb = p_b.as_array();
    // Continuation on S1's parameterization, against the other operand.
    let Some(p) = relocate_onto_implicit_pair(p_b, surf_s1, surf_y) else {
        return Err("the continuation on S1 does not converge".into());
    };
    let pa = p.as_array();
    if !(on(surf_s1, pa) && on(surf_y, pa)) {
        return Err("the continued point is not on S1 and the other surface".into());
    }
    // p is inside S1's face and inside the other operand's faces. Which side
    // of C_b it is on is not read here: the crease's divider is transverse
    // to S2, and S1 lies across it, in it (a square edge) or back under S2
    // (an acute one). The seating reads the side from the mesh — the cap
    // `q1, p, q2` must be positive on S1's own triangles — and a point of
    // C_b itself is the model-tolerance reading below.
    if creases.crossed(x, s1, pb, pa) {
        return Err("the continued point leaves S1's face".into());
    }
    if others
        .iter()
        .any(|&(i, f)| creases.crossed(i, f, mid, pb) || creases.crossed(i, f, pb, pa))
    {
        return Err("the continued point leaves the other operand's face".into());
    }
    // q1, q2: the curve's crossings of C_b, by Newton from each bound.
    let [(_, p0), (_, p1)] = bounds;
    let solve = |from: [f64; 3]| relocate_onto_implicit_triple(pt(from), surf_s2, surf_s1, surf_y);
    let (Some(q1), Some(q2)) = (solve(p0), solve(p1)) else {
        return Err("a crossing of C_b does not solve".into());
    };
    let (qa1, qa2) = (q1.as_array(), q2.as_array());
    let chord = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let c2 = chord[0] * chord[0] + chord[1] * chord[1] + chord[2] * chord[2];
    if c2.is_nan() || c2 <= 0.0 {
        return Err("the bounds are one point".into());
    }
    let along = |q: [f64; 3]| {
        ((q[0] - p0[0]) * chord[0] + (q[1] - p0[1]) * chord[1] + (q[2] - p0[2]) * chord[2]) / c2
    };
    let (t1, tp, t2) = (along(qa1), along(pa), along(qa2));
    if !(0.0 < t1 && t1 < tp && tp < t2 && t2 < 1.0) {
        return Err(format!(
            "q1, p, q2 are not in order between the bounds (t = {t1:.3e}, {tp:.3e}, {t2:.3e})"
        ));
    }
    // Each crossing is reached from its bound inside the region's faces
    // (it rides C_b, which the reading exempts).
    for (from, q) in [(p0, qa1), (p1, qa2)] {
        if faces.iter().any(|&(i, f)| creases.crossed(i, f, from, q)) {
            return Err("a crossing is outside a face of the region".into());
        }
    }
    // The region's own scale (§9's reading).
    let c = c2.sqrt();
    if dist3(pa, mid) > c {
        return Err(format!(
            "the continued point left the region scale (|p-mid|={:.3e} > |bounds|={c:.3e})",
            dist3(pa, mid)
        ));
    }
    // §4.3.3 (`:535-536`): points closer than the model tolerance are one
    // point of the curve, so an arc on S1 that small is not seated — the
    // region stays a failure and §4.5.2 refines it.
    let scale = pa
        .iter()
        .chain(qa1.iter())
        .chain(qa2.iter())
        .fold(0.0f64, |m, c| m.max(c.abs()));
    let tau = cad_primitives::TAU_MODEL * (1.0 + scale);
    if dist3(qa1, qa2) <= tau || dist3(pa, pb) <= tau {
        return Err("the arc on S1 is below the model tolerance".into());
    }
    Ok((x, s2, s1, [p_b, q1, p, q2]))
}

/// §4.5.1 for a relocated point that left its face, on every surface pair
/// (ledger N90; `refs/text/yang2025_hybrid_boolean.txt:652-660`, `:676-680`).
///
/// "After optimization, we collect the point pairs that cannot converge to a
/// distance of 0 within their domains. Then for each erroneous region bounded
/// by two successfully optimized points v0 and v1 on the same surface … we
/// apply the first strategy, which removes all the points between v0 and v1,
/// replaces them with a new point, and restarts the optimization."
///
/// The failures are the boundary-point certificate's own (a relocated vertex
/// whose step crossed a crease of a face it lies on), read after the §4.5.3
/// sweep instead of only at the end of the stage: a point that passed a
/// junction along its curve is a reversed point, the sweep's to remove, and
/// is not a failure here (ahead of the sweep P0005 and P0020 hold 5 and 24
/// such regions; after it none and one).
/// Each region is planned on its own: one that does not meet the
/// paper's clause is left as it is, the certificate fires on it at the end
/// of the stage, and §4.5.2 refines it (`:659-662`, "if such bound cannot be
/// found … we increase the mesh resolution locally").
///
/// A region repairs when all of these hold:
/// - every point of it is an interior point (Fig. 13's exclusion): none lies
///   on two surfaces of one operand;
/// - it is bounded by exactly two successfully optimized points, and the
///   whole region and both bounds are on one surface pair;
/// - the midpoint of the bounds, stepped onto the region's own curve
///   ([`SectionStep`]), stays in every face of the region;
/// - the new point is on both surfaces at the shared certificate band, at
///   the region's own scale, and §4-I8's containment holds for each removed
///   point — the readings [`s451_plan_repairs`] takes.
///
/// A midpoint whose step leaves a face of the region is Fig. 12 proper
/// (`:680-689`): the step is truncated at C_b, continued on S1, and q1 and
/// q2 are solved on C_b ([`s451_plan_seat`]). Such a region is returned as
/// an [`S451SeatPlan`]; the caller seats the three points in the mesh
/// ([`seat_across_boundary`]) and leaves the region as it is when the mesh
/// does not take them.
#[allow(clippy::too_many_arguments)] // the READ-ONLY planner takes the stage's shared context
pub(crate) fn s451_plan_domain_repairs(
    mesh: &Mesh,
    attribution: &[Option<TriangleAttribution>],
    a: &BRep,
    b: &BRep,
    entry: &[[f64; 3]],
    step_of: &dyn Fn(u32) -> Option<SectionStep>,
) -> S451DomainPlans {
    let n = entry.len().min(mesh.verts.len());
    let patches = build_patch_map(mesh, attribution);
    let mut creases = CreaseCache::new(a, b);
    let mut fired: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    for (&v, faces) in &patches {
        let i = v as usize;
        if i >= n {
            continue;
        }
        let (pre, post) = (entry[i], mesh.verts[i].as_array());
        if pre == post {
            continue;
        }
        if faces
            .iter()
            .any(|&(input, face)| creases.crossed(input, face, pre, post))
        {
            fired.insert(v);
        }
    }
    if fired.is_empty() {
        return S451DomainPlans::default();
    }
    let trace = std::env::var_os("YANG_451_PROBE").is_some();
    let adj = build_live_adjacency(mesh);
    let graph = IsectGraph::new(mesh, attribution);
    let good = |w: u32| -> bool {
        !fired.contains(&w)
            && vertex_converged(mesh, &patches, a, b, w)
            && !vertex_crossed_domain_endpoint(mesh, attribution, a, b, &adj, entry, w)
    };
    let on = |s: Surface, p: [f64; 3]| -> bool {
        surface_distance_and_normal(s, p)
            .is_some_and(|(x, _)| x.abs() <= junction_certificate_band(p, s))
    };
    let mut consumed: std::collections::BTreeSet<u32> = std::collections::BTreeSet::new();
    enum Planned {
        Midpoint(S451PlannedRepair),
        Seat(S451SeatPlan),
    }
    let mut plans = S451DomainPlans::default();
    for &v in &fired {
        if consumed.contains(&v) {
            continue;
        }
        let (mut members, bounds, capped) = graph.cp_span(v, &good);
        members.sort_unstable();
        members.dedup();
        // One region is planned once, whatever the verdict.
        consumed.extend(members.iter().copied());
        let mut plan = || -> Result<Planned, String> {
            if capped {
                return Err("region capped".into());
            }
            let bl: Vec<u32> = bounds.iter().copied().collect();
            let [w0, w1] = bl[..] else {
                return Err(format!("{} bounds (need 2)", bl.len()));
            };
            for &m in &members {
                let (ca, cb) = carrier_counts(&patches, a, b, m, mesh.verts[m as usize].as_array());
                if ca.max(cb) > 1 {
                    return Err(format!("v{m} is a boundary point (A{ca},B{cb})"));
                }
            }
            // One surface of each operand over every face the region's
            // points lie in: a third surface is a boundary curve or a
            // corner inside the region.
            let surface_of = |(input, face): (InputId, u32)| {
                let faces = match input {
                    InputId::A => a.faces(),
                    InputId::B => b.faces(),
                };
                faces.get(face as usize).map(|f| (input, f.surface))
            };
            let mut carried: Vec<(InputId, Surface)> = Vec::new();
            for f in members.iter().filter_map(|m| patches.get(m)).flatten() {
                let Some(s) = surface_of(*f) else {
                    return Err("a face of the region is not in its operand".into());
                };
                if !carried.contains(&s) {
                    carried.push(s);
                }
            }
            let [(i0, s0), (i1, s1)] = carried[..] else {
                return Err(format!(
                    "the region lies on {} surfaces (need one of each operand)",
                    carried.len()
                ));
            };
            if i0 == i1 {
                return Err("the region lies on two surfaces of one operand".into());
            }
            let p0 = mesh.verts[w0 as usize].as_array();
            let p1 = mesh.verts[w1 as usize].as_array();
            if !(on(s0, p0) && on(s1, p0) && on(s0, p1) && on(s1, p1)) {
                return Err("a bound is not on the region's surface pair".into());
            }
            let Some(step) = step_of(v) else {
                return Err("no single curve record".into());
            };
            let mid = [
                (p0[0] + p1[0]) * 0.5,
                (p0[1] + p1[1]) * 0.5,
                (p0[2] + p1[2]) * 0.5,
            ];
            let Some((proj, retag)) = step.step(Point3::new(mid[0], mid[1], mid[2]), [s0, s1])
            else {
                return Err("the midpoint's step does not converge".into());
            };
            let pa = proj.as_array();
            let faces: std::collections::BTreeSet<(InputId, u32)> = members
                .iter()
                .filter_map(|m| patches.get(m))
                .flatten()
                .copied()
                .collect();
            let left: Vec<_> = faces
                .iter()
                .filter_map(|&(input, face)| {
                    creases
                        .fire(input, face, mid, pa)
                        .map(|(c, f)| ((input, face), c, f))
                })
                .collect();
            if !left.is_empty() {
                // Fig. 12 proper: truncate at C_b, continue on S1, solve
                // q1 and q2 (`:680-689`).
                let (x, s2, s1f, [p_b, q1, p, q2]) = s451_plan_seat(
                    &mut creases,
                    &faces,
                    &left,
                    [(i0, s0), (i1, s1)],
                    [(w0, p0), (w1, p1)],
                    mid,
                    pa,
                    &on,
                )
                .map_err(|why| format!("the midpoint's step leaves its face: {why}"))?;
                let Some(&survivor) = members.iter().find(|&&m| (m as usize) < n) else {
                    return Err("no member of the region has an entry position".into());
                };
                return Ok(Planned::Seat(S451SeatPlan {
                    survivor,
                    victims: members.iter().copied().filter(|&m| m != survivor).collect(),
                    x,
                    s2,
                    s1: s1f,
                    v0: w0,
                    v1: w1,
                    p_b,
                    q1,
                    p,
                    q2,
                }));
            }
            if !(on(s0, pa) && on(s1, pa)) {
                return Err("certificate fails at the new point".into());
            }
            let chord = dist3(p0, p1);
            if dist3(pa, mid) > chord {
                return Err(format!(
                    "projection left the region scale (|proj-mid|={:.3e} > |bounds|={chord:.3e})",
                    dist3(pa, mid)
                ));
            }
            // The new point takes the identity of a member whose own mesh
            // position reaches it inside the region's faces — the reading
            // the certificate takes of it at the end of the stage.
            let Some(&survivor) = members.iter().find(|&&m| {
                (m as usize) < n
                    && !faces
                        .iter()
                        .any(|&(input, face)| creases.crossed(input, face, entry[m as usize], pa))
            }) else {
                return Err("no member reaches the new point inside the region's faces".into());
            };
            let surv_carried: Vec<Surface> = {
                let (xa, xb) = carrier_surface_sets(&patches, a, b, survivor, pa);
                xa.into_iter().chain(xb).collect()
            };
            for &m in &members {
                let mp = mesh.verts[m as usize].as_array();
                let (ma, mb) = carrier_surface_sets(&patches, a, b, m, mp);
                if !ma.iter().chain(mb.iter()).all(|s| surv_carried.contains(s)) {
                    return Err(format!("§4-I8 containment fails for member v{m}"));
                }
            }
            Ok(Planned::Midpoint(S451PlannedRepair {
                survivor,
                victims: members.iter().copied().filter(|&m| m != survivor).collect(),
                proj,
                retag,
            }))
        };
        match plan() {
            Ok(Planned::Seat(seat)) => {
                if trace {
                    eprintln!(
                        "YANG_451_DOMAIN region k={} FIG12 survivor=v{} bounds=({},{}) \
                         x={:?} s2={} s1={} |q1q2|={:.3e} |p_b p|={:.3e}",
                        members.len(),
                        seat.survivor,
                        seat.v0,
                        seat.v1,
                        seat.x,
                        seat.s2,
                        seat.s1,
                        dist3(seat.q1.as_array(), seat.q2.as_array()),
                        dist3(seat.p_b.as_array(), seat.p.as_array()),
                    );
                }
                plans.seats.push(seat);
            }
            Ok(Planned::Midpoint(p)) => {
                if trace {
                    eprintln!(
                        "YANG_451_DOMAIN region k={} survivor=v{} bounds={:?} \
                         proj=({:.9},{:.9},{:.9})",
                        members.len(),
                        p.survivor,
                        bounds,
                        p.proj.x(),
                        p.proj.y(),
                        p.proj.z()
                    );
                }
                plans.repairs.push(p);
            }
            Err(why) => {
                if trace {
                    eprintln!("YANG_451_DOMAIN v{v} k={} DECLINE {why}", members.len());
                }
            }
        }
    }
    plans
}

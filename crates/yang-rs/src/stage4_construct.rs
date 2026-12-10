//! §4.4.1 AS WRITTEN — increment I1: the curve-authoritative seam
//! construction (spec `specs/yang_441_trim_cdt_construction.md` §3–§4).
//!
//! The production Stage 4 relocates existing mesh crossing vertices onto the
//! exact curve while KEEPING the Stage-2 connectivity; the 2026-08-06 census
//! measured that every self-crossing loop in the corpus is MINTED by exactly
//! that step (`cross_inherited = 0`). The paper's own construction
//! (`refs/text/yang2025_hybrid_boolean.txt:546-563`) does not have the
//! failure mode: the seam is the CURVE's own sample chain, the patch is
//! re-triangulated by CDT around it, and displaced chain vertices simply
//! cease to exist.
//!
//! This module holds the PURE mechanism for the I1 slice (planar patch
//! pairs, `Curve::LineSegment` seams — the plane×plane class of the CDT
//! ring-reject census cases):
//!
//! - [`seam_groups`] enumerates every intersection-curve seam UNCONDITIONALLY
//!   (the paper does not condition §4.4.1 on a defect detector — the measured
//!   negative of the `detect_nonmanifold_seams` selector, 2026-08-06).
//! - [`replace_seam_run`] rewrites a patch cycle so the seam run between its
//!   two junction endpoints becomes the direct chain — for a LineSegment the
//!   resample IS the two endpoints, and the relocated fold-back interior
//!   vertices (collinear but order-scrambled — the census's crossing mint)
//!   drop out of the boundary entirely. The pair-wide CDT rebuild
//!   (the since-removed `stage4_splice::splice_seam_pair`) then re-triangulates both
//!   sides against the clean seam with shared vertex identities.
//!
//! The pass driver lives beside the other Stage-4/5 passes in
//! `stage5_topology::run_construct_passes`, always on; `YANG_441_CONSTRUCT`
//! only re-enables its diagnostic chatter (`c441_verbose`).
//!
//! # I1b — the PATCH with ALL its curves (2026-08-09)
//!
//! I1's one-seam-per-pass application measured SOUND, ZERO CONVERSIONS on
//! F0067: 39 seams collapsed, and the fixpoint decline census
//! (`SelfIntersectingPolyline` ×500) named the reason — a collapsed straight
//! seam still crosses the OTHER not-yet-collapsed relocated chains of the
//! same cycle, so mutually-blocked seams can never collapse pairwise. The
//! paper's own unit of work is plural ("we trim and update the meshes using
//! the intersection curveS"): the PATCH with all its curves.
//!
//! The I1b mechanism ([`collapse_patch_runs`] + [`rebuild_patch_planar`] +
//! [`apply_rebuild_batch`]) therefore collapses ALL of a patch's eligible
//! seam runs simultaneously and re-triangulates the patch SINGLE-SIDED: after
//! collapse each seam is an ordinary boundary edge of the modified cycles, so
//! a plain CDT of the cycle polygon suffices — no two-sided driver, no
//! constraint insertion, no tolerance. Conformality is by construction:
//! a collapsed seam is the SAME `(e0, e1)` mesh-vertex pair on both owner
//! patches (both rebuilt in the same batch), and every untouched boundary
//! chain is reproduced edge-for-edge by the CDT, so interfaces to
//! non-rebuilt neighbours are byte-identical.

use crate::param_surface::ParamSurface;
use std::collections::{BTreeMap, BTreeSet};

use cad_primitives::{Point2, Point3};
use cherchi_rs::{cdt_with_interior_constraints, CdtError, Mesh};

use crate::brep::{TriangleAttribution, TriangleAttributionMap};
use crate::geom::{Curve, Surface};
use crate::stage4_project::{patch_from_cycles_shifted, SurfaceChart};
use crate::stage4_splice::{area_vector, dot3, SplicePatch};

/// One seam: the intersection-curve edges shared by a consistent tuple of 2..=4
/// patches (2 on a post-keep submesh or membrane boundary, up to 4 across both
/// operands on the full arrangement), all naming the same exact curve.
#[derive(Debug, Clone)]
pub(crate) struct SeamGroup {
    /// Sorted, deduplicated patch indices (`2 <= owners.len() <= 4`).
    pub owners: Vec<usize>,
    /// The seam's exact analytic curve (every member edge names it).
    pub curve: Curve,
    /// Canonical `(min, max)` mesh edges of the seam.
    pub edges: BTreeSet<(u32, u32)>,
}

/// Enumerate every intersection-curve seam over the current patch set.
///
/// An intersection edge belongs to a seam iff it appears in the CYCLES of
/// 2..=4 patches (2 on a 2-manifold submesh; 3 or 4 on the full welded
/// arrangement where up to two patches of each operand meet along the curve —
/// Yang et al. 2025 §4.4.1–§4.4.2, `yang2025_hybrid_boolean.txt:546-578`).
/// Edges sharing the same sorted owner tuple are partitioned by exact-curve
/// equality: patches meeting along two distinct curves (two junction-separated
/// seams) yield two groups. Deterministic: iteration is over `BTreeMap` /
/// `BTreeSet` orders only.
pub(crate) fn seam_groups(
    patches: &[SplicePatch],
    curves: &BTreeMap<(u32, u32), Curve>,
) -> Vec<SeamGroup> {
    // Canonical edge -> owning patch indices (via each patch's cycles).
    let mut owners: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (pi, p) in patches.iter().enumerate() {
        for cyc in &p.cycles {
            let n = cyc.len();
            for i in 0..n {
                let (s, e) = (cyc[i], cyc[(i + 1) % n]);
                let key = (s.min(e), s.max(e));
                let v = owners.entry(key).or_default();
                // A cycle may repeat an edge (a slit); count each owner once.
                if !v.contains(&pi) {
                    v.push(pi);
                }
            }
        }
    }

    let mut groups: Vec<SeamGroup> = Vec::new();
    for (&edge, curve) in curves {
        let Some(raw_own) = owners.get(&edge) else {
            continue; // curve edge not on any current patch boundary
        };
        let mut own = raw_own.clone();
        own.sort_unstable();
        own.dedup();
        if !(2..=4).contains(&own.len()) {
            continue; // border (1) or >4 non-manifold multiplicity — not this seam class
        }
        match groups
            .iter_mut()
            .find(|g| g.owners == own && g.curve == *curve)
        {
            Some(g) => {
                g.edges.insert(edge);
            }
            None => groups.push(SeamGroup {
                owners: own,
                curve: *curve,
                edges: [edge].into(),
            }),
        }
    }
    groups
}

/// Rewrite `cycles` so the contiguous run spelled by `chain` (forward or
/// reversed, wraparound included) collapses to its two endpoints.
///
/// Returns `None` when no cycle contains the run — the caller's loud skip.
/// The interior chain vertices leave the boundary; the CDT rebuild decides
/// their fate (planar: geometrically redundant, dropped — exactly the
/// paper's "remove a mesh vertex" quality step for the collinear case).
pub(crate) fn replace_seam_run(cycles: &[Vec<u32>], chain: &[u32]) -> Option<Vec<Vec<u32>>> {
    if chain.len() < 3 {
        return None; // nothing to collapse — callers filter this earlier
    }
    let reversed: Vec<u32> = chain.iter().rev().copied().collect();
    for (ci, cyc) in cycles.iter().enumerate() {
        let n = cyc.len();
        if n < chain.len() {
            continue;
        }
        for cand in [chain, reversed.as_slice()] {
            for start in 0..n {
                if (0..cand.len()).all(|k| cyc[(start + k) % n] == cand[k]) {
                    // Rotate the cycle so the run begins at index 0, then keep
                    // its endpoints and everything after it.
                    let rot: Vec<u32> = (0..n).map(|k| cyc[(start + k) % n]).collect();
                    let mut new_cyc = Vec::with_capacity(n - cand.len() + 2);
                    new_cyc.push(cand[0]);
                    new_cyc.push(cand[cand.len() - 1]);
                    new_cyc.extend_from_slice(&rot[cand.len()..]);
                    let mut out = cycles.to_vec();
                    out[ci] = new_cyc;
                    return Some(out);
                }
            }
        }
    }
    None
}

/// Worst RELATIVE perpendicular offset of the chain's interior vertices from
/// the line through its endpoints (relative to the chain's own extent), or
/// `None` for a degenerate chord (coincident endpoints).
///
/// This is the STRAIGHTNESS IDENTITY the collapse requires and
/// `Curve::LineSegment`'s unit-variant equality fails to encode:
/// `seam_groups` merges ALL straight seams of one patch pair into one group,
/// so a chain `e0–x–e1` can be TWO different lines meeting at a real corner
/// `x` (coplanar-contact region boundaries — the R0095 regression), and
/// collapsing it to the chord `(e0,e1)` would CUT THE CORNER. A genuine
/// §4.4.1 seam's interior vertices were relocated ONTO the one exact line
/// (off-line by f64 rounding only, ~1e-15 relative, even when their PARAMETER
/// order is scrambled — the F0067 fold-backs), while a real corner is off by
/// a macroscopic fraction. The caller's band (1e-9 relative) sits six orders
/// from both; outside it the seam is LOUDLY skipped, never collapsed — the
/// P10-sanctioned use of a band: turning a silent wrong into a loud stop.
pub(crate) fn chain_straightness(verts: &[cad_primitives::Point3], chain: &[u32]) -> Option<f64> {
    let p = |v: u32| -> [f64; 3] {
        let w = verts[v as usize];
        [w.x(), w.y(), w.z()]
    };
    let (p0, p1) = (p(chain[0]), p(*chain.last().expect("chain non-empty")));
    let d = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let len2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if len2 == 0.0 || !len2.is_finite() {
        return None;
    }
    let mut extent2 = len2;
    let mut worst2 = 0.0f64;
    for &v in &chain[1..chain.len() - 1] {
        let x = p(v);
        let r = [x[0] - p0[0], x[1] - p0[1], x[2] - p0[2]];
        let r2 = r[0] * r[0] + r[1] * r[1] + r[2] * r[2];
        extent2 = extent2.max(r2);
        let t = (r[0] * d[0] + r[1] * d[1] + r[2] * d[2]) / len2;
        let perp = [r[0] - t * d[0], r[1] - t * d[1], r[2] - t * d[2]];
        worst2 = worst2.max(perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]);
    }
    if extent2 == 0.0 || !worst2.is_finite() {
        return None;
    }
    Some((worst2 / extent2).sqrt())
}

/// §4.4.1's NEAR-CURVE VERTEX REMOVAL predicate (spec §3 step 2, the I1f
/// increment): is `v` a boundary vertex lying ON the collapsed seam's
/// segment `e0→e1`, STRICTLY between the junction endpoints?
///
/// These are the F0067 walk-back vertices: exact plane×plane geometry puts
/// them EXACTLY on the seam line (perp ~1e-16 relative), parametrically
/// inside the run, but their edges are plain mesh boundary edges — so the
/// run collapse never swallows them and the boundary walks out to the
/// junction and back over them. The paper removes them ("we remove a mesh
/// vertex if it is too close to the intersection curve") and re-CDTs. The
/// band is the same 1e-9 relative measure as [`chain_straightness`] — an
/// identity test, six orders from both f64 noise and real geometry.
pub(crate) fn on_segment_interior(verts: &[Point3], e0: u32, e1: u32, v: u32) -> bool {
    let p = |i: u32| -> [f64; 3] {
        let w = verts[i as usize];
        [w.x(), w.y(), w.z()]
    };
    point_on_segment_interior(p(e0), p(e1), p(v))
}

/// [`on_segment_interior`] on bare POSITIONS — the same identity, for callers
/// whose segment endpoints are not two mesh vertices.
///
/// The §4-I9 relocation-domain postcondition needs exactly this: its segment is
/// ONE vertex's travel, `pre → post`, and the question is whether a still
/// neighbour lies on it. Sharing the predicate keeps the two gates on one
/// metric (the 1e-9 relative identity, i.e. `perp² ≤ 1e-18·len²`) rather than
/// letting a second collinearity band drift away from this one.
pub(crate) fn point_on_segment_interior(a: [f64; 3], b: [f64; 3], x: [f64; 3]) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let len2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if len2 == 0.0 || !len2.is_finite() {
        return false;
    }
    let r = [x[0] - a[0], x[1] - a[1], x[2] - a[2]];
    let t = (r[0] * d[0] + r[1] * d[1] + r[2] * d[2]) / len2;
    if t <= 0.0 || t >= 1.0 {
        return false; // beyond an endpoint — not this segment's interior
    }
    let perp = [r[0] - t * d[0], r[1] - t * d[1], r[2] - t * d[2]];
    let perp2 = perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2];
    perp2 <= 1e-18 * len2
}

/// Why an I1b patch rebuild or batch write-back was refused. Every variant is
/// a P9/P10 LOUD stop, censused by the driver — never a silent partial repair.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ConstructError {
    /// The patch is not planar. Single-sided rebuild of a curved patch would
    /// drop its interior chord-fidelity vertices — increment I2's scope.
    NonPlanarPatch { patch: usize },
    /// `patch_from_cycles_shifted` rejected the modified cycles (short cycle,
    /// bad index, zero-area outer boundary).
    MalformedPatch { patch: usize },
    /// A cylinder patch's θ-branches could not be resolved: the boundary
    /// encircles the axis, a vertex is reached on two branches, or an
    /// interior vertex has no branch inside the unwrapped boundary span.
    ThetaUnwrap { patch: usize },
    /// I13a: a cone patch's boundary touches or crosses the apex station
    /// (`z ≤ 0` in the chart) — the single-nappe `(θ, z)` chart is not
    /// injective there, so the rebuild refuses rather than re-triangulate
    /// through the apex.
    ApexInPatch { patch: usize },
    /// The plain CDT of the modified cycle polygon refused. The two live
    /// classes: `TriangulationFailed` — the modified boundary still
    /// self-crosses (a residual crossing NOT minted by a seam chain) — and
    /// `DuplicateVertex` — two kept boundary vertices coincide in the chart
    /// (the femto-pair junction family).
    Cdt { patch: usize, error: CdtError },
    /// The rebuilt patch has no well-defined orientation to match against the
    /// original (degenerate area vector).
    DegenerateOrientation { patch: usize },
    /// The patch's old triangles do not all share one attribution, so the
    /// replacement triangles have no unambiguous attribution to inherit.
    MixedAttribution { patch: usize },
    /// I2d (Yang §4.4.1's closing sentence, "we recalculate d(T) to
    /// maintain controllable error"): the rebuilt CURVED patch certifies a
    /// LARGER discretization error than the triangles it replaces. A chart
    /// CDT is geometry-blind — on a curved patch, chart-valid
    /// triangulations are NOT geometry-equivalent, and a boundary whose
    /// θ-sampling is sparse away from the rims forces secant triangles
    /// that shave the cylindrical bulge (the kv6b revolve∪box measurement:
    /// watertight, topology-clean, −10 % pipeline-mesh volume). The budget
    /// is the patch's own PRE-rebuild certified max `d(T)` — like for like
    /// (certified bound vs certified bound), tolerance-free.
    ChordDegradation {
        patch: usize,
        old_max: f64,
        new_max: f64,
    },
    /// I2d: a pre- or post-rebuild triangle could not be `d(T)`-certified
    /// (a θ-branch lands outside the patch's unwrapped span, or
    /// [`crate::stage4_dt::d_of_t`] refused). Without a certified budget
    /// the curved rebuild refuses — loud, never a silent acceptance.
    ChordCertify { patch: usize },
    /// [`apply_rebuild_batch`] was handed a plan built against a different
    /// mesh.
    StalePlan {
        expected_tris: u32,
        actual_tris: u32,
    },
    /// Two rebuilds in one batch claim the same old triangle — a driver bug,
    /// not input (flood-fill patches are disjoint).
    OverlappingBatch { tri: u32 },
    /// [`rebuild_merge_fan`]: the triangles incident to the victim do not form
    /// ONE simple fan — their opposite edges chain into more than one run, or a
    /// vertex is reached twice. A pinched / non-manifold vertex; re-triangulating
    /// it locally would guess which sheet the merge belongs to. `reason` names
    /// WHICH condition rejected, so the decline is attributable without a
    /// re-run (the §4-I6 census lesson: a refusal that does not name its
    /// condition cannot be scoped).
    FanNotSimple {
        patch: usize,
        victim: u32,
        reason: FanReason,
    },
    /// [`rebuild_merge_fan`]: the survivor is not on the victim's link, so the
    /// two are not joined by a triangle edge and the merge is not the local
    /// Fig-11 operation.
    FanSurvivorNotAdjacent { patch: usize, victim: u32 },
    /// F2 [`rebuild_patch_domain`]: the parameter-domain chart refused the
    /// patch (spec `specs/yang_f2_patch_chart.md` §3).
    DomainChart {
        patch: usize,
        refusal: crate::stage4_patch_chart::DomainRefusal,
    },
}

/// Which condition made [`rebuild_merge_fan`] declare the victim's fan
/// unsimple. Diagnostic only — every variant is the same loud refusal — but it
/// separates populations that need DIFFERENT repairs, so the census can scope
/// them apart instead of reporting one opaque `FanNotSimple` count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FanReason {
    /// A fan triangle repeats the victim, or its two link corners coincide.
    Degenerate,
    /// Two fan triangles leave the victim toward the SAME link vertex, or two
    /// arrive at the same one: the patch meets the victim on more than one
    /// sheet and the link is not a path.
    Pinch { fan: usize },
    /// The link edges chain into `runs` disjoint runs — the patch holds the
    /// victim in several separate fans. `with_survivor` counts the runs whose
    /// link contains the survivor.
    Split {
        fan: usize,
        runs: usize,
        with_survivor: usize,
    },
    /// One run, but shorter than a triangle: the link has 2 vertices, so the
    /// victim carries a SINGLE fan triangle in this patch (`fan == 1`) or a
    /// doubled pair over the same link edge (`fan == 2`). Those are different
    /// configurations, so the count is reported.
    Short { fan: usize, link: usize },
}

/// One patch's single-sided rebuild, entirely in MESH index space and ready
/// for [`apply_rebuild_batch`]. The CDT adds no Steiner points of its own; a
/// seedless rebuild references only existing mesh vertices. An I2e-seeded
/// curved rebuild additionally carries `new_verts` — chart-lifted interior
/// seed positions, referenced by `new_tris` as `plan_verts + k` and remapped
/// onto the appended block by the write-back.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PatchRebuild {
    /// Index of the patch in the pass's patch list (diagnostic only).
    pub patch: usize,
    /// The old triangles this rebuild replaces (indices into `mesh.tris`).
    pub old_tris: Vec<u32>,
    /// Replacement triangles in mesh vertex indices, orientation matched to
    /// the old patch's outward sense.
    pub new_tris: Vec<[u32; 3]>,
    /// Per-replacement-triangle error bound `d_ε(T)` (1:1 with `new_tris`;
    /// Yang 2025 §4.1.2 / §4.4.1, `refs/text/yang2025_hybrid_boolean.txt:375-382, 566-571`).
    pub new_tri_bounds: Vec<f64>,
    /// I2e interior seed vertices (chart-lifted, exactly on-surface) to
    /// append to the mesh; `new_tris` references the k-th one as
    /// `plan_verts + k`. Empty for every seedless rebuild.
    pub new_verts: Vec<Point3>,
    /// Mesh vertices the old triangles referenced that the rebuild does not:
    /// collapsed seam-chain interiors plus planar flood interiors. The driver
    /// scans these for foreign references before committing the batch.
    pub dropped: BTreeSet<u32>,
    /// Mesh extents the plan was built against; the write-back refuses a
    /// changed mesh.
    pub plan_verts: u32,
    pub plan_tris: u32,
}

/// Collapse ALL of `chains` in `cycles` — the I1b per-patch simultaneous
/// collapse. Chains of distinct seams are disjoint runs sharing at most
/// junction ENDPOINTS (which every collapse keeps), so sequential application
/// is order-independent; each chain must still spell a contiguous run when
/// its turn comes.
///
/// `Err(i)` names the chain that failed — either its run was not contiguous
/// in the (progressively modified) cycles, or collapsing it would leave a
/// cycle with fewer than 3 vertices (the whole cycle was the open chain).
/// The caller drops that SEAM from the batch (both owners) and retries.
// Superseded in the driver by the mixed-action loop (I2b adds conic
// reorders), which applies the same sequential semantics inline. Kept as the
// pure line-only form its own tests exercise.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn collapse_patch_runs(
    cycles: &[Vec<u32>],
    chains: &[Vec<u32>],
) -> Result<Vec<Vec<u32>>, usize> {
    let mut cur: Vec<Vec<u32>> = cycles.to_vec();
    for (i, chain) in chains.iter().enumerate() {
        cur = replace_seam_run(&cur, chain).ok_or(i)?;
        if cur.iter().any(|c| c.len() < 3) {
            return Err(i);
        }
    }
    Ok(cur)
}

/// Re-triangulate one patch single-sided against its modified cycles —
/// Plane and Cylinder charts (I2a; Sphere/Cone/Torus stay a loud refusal).
///
/// `patch.cycles` are the post-[`collapse_patch_runs`] cycles; `patch.tris`
/// the ORIGINAL triangle set being replaced. The collapsed seams are ordinary
/// boundary edges here — the CDT reproduces every boundary edge exactly, so
/// each collapsed seam's `(e0, e1)` pair and every untouched neighbour chain
/// come out shared-by-index.
///
/// Interior vertices: for a PLANAR patch they are geometrically redundant and
/// are dropped (the paper's collinear "remove a mesh vertex" quality step; the
/// caller's foreign-reference scan makes that safe). For a CYLINDER patch they
/// carry chord fidelity, so they are CARRIED into the CDT (`interior` keep
/// list) after θ-branch assignment: a cylinder patch never encircles the axis
/// (`unwrap_theta` refuses), so its unwrapped boundary spans < 2π and each
/// interior vertex has exactly one branch landing inside that span — no
/// tolerance, a branch containment check that fails loud.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn rebuild_patch_planar(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_planar_bounded(mesh, patch_index, patch, None)
}

/// [`rebuild_patch_planar`] with the paper's d(T) bound: Yang §4.4.1 closes
/// with "we recalculate d(T) to maintain controllable error" — the bound is
/// the patch's d_ε (§4.1), not whatever the replaced triangles reached. A
/// relocated mesh can certify far worse than d_ε (the corner-in-band band:
/// old max 0.86 on a unit cylinder), and "no worse than the old" then admits
/// a rebuild of secant triangles that shaves the surface (−7 % volume). The
/// budget is therefore `min(old max, d_eps)` — never looser than the
/// old-max rule, stricter exactly where the old triangulation already
/// exceeds the paper's bound; the seeded retry is how it is met.
pub(crate) fn rebuild_patch_planar_bounded(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_planar_bounded_ex(mesh, patch_index, patch, d_eps, &BTreeSet::new())
}

/// [`rebuild_patch_planar_bounded`] with an explicit `excluded_interiors` set
/// for boundary vertices removed by §4.4.1 curve-chain decimation (so curved
/// Cylinder/Cone charts never re-carry a removed `SurfacePair` boundary sample
/// as an interior Steiner vertex).
pub(crate) fn rebuild_patch_planar_bounded_ex(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_planar_bounded_with_metric(
        mesh,
        patch_index,
        patch,
        d_eps,
        excluded_interiors,
        ChartMetric::Isometric,
    )
}

type BoundedCdtOutput = (Vec<[u32; 3]>, Vec<Point3>, Vec<f64>);

/// Chart metric used for the Delaunay criterion in
/// [`rebuild_patch_planar_bounded_with_metric`].
///
/// * [`ChartMetric::Parametric`]: Delaunay in the raw unwrapped `(θ, y)` chart
///   (`SurfaceChart::project`) — production until 2026-11-03, kept for the
///   pins that compare the two charts.
/// * [`ChartMetric::Isometric`]: PRODUCTION since 2026-11-03 (N106) — Delaunay in the
///   intrinsic isometric chart: `(r·θ, y)` on a cylinder of radius `r`, and the
///   developed (unrolled) circular-sector chart `(s·sin φ, s·cos φ − s_0)` with
///   `s = z·sec α`, `φ = (θ − θ_0)·sin α` on a cone of half-angle `α`
///   (`refs/text/yang2025_hybrid_boolean.txt:357-378, 546-571`). Boundary
///   cycles, interior constraints, 3D vertex lifting, and `stage4_dt::d_of_t`
///   certification remain identical; only the metric passed to the CDT's
///   Delaunay criterion changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub(crate) enum ChartMetric {
    Parametric,
    Isometric,
}

/// Map unwrapped parametric coordinates `pool` into the intrinsic isometric 2D
/// chart of `chart` for [`ChartMetric::Isometric`]:
///
/// * `Cylinder { radius, .. }`: `(θ, y) ↦ (radius · θ, y)` (`ds² = r² dθ² + dy²`).
/// * `Cone { tan_half, .. }`: developed circular sector around the pool's
///   midpoint `(θ_0, z_0)` with slant distance `s = z · √(1 + tan²α)` and
///   sector angle `φ = (θ − θ_0) · sin α` (`sin α = tan α / √(1 + tan²α)`):
///   `X = s · sin φ`, `Y = (s − s_0) · cos φ − 2 · s_0 · sin²(φ / 2)`
///   (`dX² + dY² = sec²α dz² + z² tan²α dθ²`, Jacobian `+s · tan α > 0` for
///   `z > 0`, orientation-preserving, cancellation-free near `φ = 0`).
/// * `Plane` / `Torus`: unchanged (`Plane` is already Euclidean orthonormal).
pub(crate) fn isometric_cdt_pool(chart: &SurfaceChart, pool: &[Point2]) -> Vec<Point2> {
    match *chart {
        SurfaceChart::Cylinder { radius, .. } => pool
            .iter()
            .map(|p| Point2::new(radius * p.x(), p.y()))
            .collect(),
        SurfaceChart::Cone { tan_half, .. } => {
            let sec_a = (1.0 + tan_half * tan_half).sqrt();
            let sin_a = tan_half / sec_a;
            let (mut th_lo, mut th_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            let (mut z_lo, mut z_hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for p in pool {
                th_lo = th_lo.min(p.x());
                th_hi = th_hi.max(p.x());
                z_lo = z_lo.min(p.y());
                z_hi = z_hi.max(p.y());
            }
            let theta_0 = if th_lo.is_finite() && th_hi.is_finite() {
                0.5 * (th_lo + th_hi)
            } else {
                0.0
            };
            let s_0 = if z_lo.is_finite() && z_hi.is_finite() {
                0.5 * (z_lo + z_hi) * sec_a
            } else {
                0.0
            };
            pool.iter()
                .map(|p| {
                    let s = p.y() * sec_a;
                    let phi = (p.x() - theta_0) * sin_a;
                    let half_sin = (0.5 * phi).sin();
                    let x = s * phi.sin();
                    let y = (s - s_0) * phi.cos() - 2.0 * s_0 * half_sin * half_sin;
                    Point2::new(x, y)
                })
                .collect()
        }
        SurfaceChart::Plane { .. } | SurfaceChart::Torus { .. } => pool.to_vec(),
    }
}

/// [`rebuild_patch_planar`] with an explicit [`ChartMetric`] for the CDT's
/// Delaunay criterion — the pins compare the two charts through it.
#[allow(dead_code)]
pub(crate) fn rebuild_patch_planar_with_metric(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    metric: ChartMetric,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_planar_bounded_with_metric(
        mesh,
        patch_index,
        patch,
        None,
        &BTreeSet::new(),
        metric,
    )
}

/// [`rebuild_patch_planar_bounded_ex`] parameterized by [`ChartMetric`].
/// Production passes [`ChartMetric::Isometric`] through
/// [`rebuild_patch_planar_bounded_ex`]: the CDT's Delaunay criterion runs in
/// `(r·θ, y)` on cylinders and in the developed circular-sector chart on cones
/// without changing patch boundaries, constraints, 3D lifting, or
/// `stage4_dt::d_of_t` certification. The `(θ, y)` chart builds
/// circumferential slivers whose covering rectangle (Fig. 6) charges a
/// diagonal sliver its full width — the first of the two pieces the 2026-10-31
/// N106 trial needed before the d(T) refusal can go.
pub(crate) fn rebuild_patch_planar_bounded_with_metric(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
    metric: ChartMetric,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_inner(mesh, patch_index, patch, d_eps, excluded_interiors, metric)
}

/// N106 increment 2: the simplices of one curved patch's update CDT that the
/// OTHER operand's mesh already holds — the coincidences
/// [`separate_coincident_simplices`] found — and the chart seeds earlier
/// rounds already inserted for them.
#[derive(Debug, Clone, Default)]
pub(crate) struct CoincidentSplit {
    /// Chart seeds of earlier rounds (re-inserted as they were).
    pub prior: Vec<Point2>,
    /// Coincident triangles (mesh indices, any order): each gets the surface
    /// point at its chart centroid.
    pub tris: Vec<[u32; 3]>,
    /// Coincident interior edges: each gets the surface point at its chart
    /// midpoint.
    pub edges: Vec<(u32, u32)>,
}

fn rebuild_patch_inner(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
    metric: ChartMetric,
) -> Result<PatchRebuild, ConstructError> {
    if !SurfaceChart::supports(&patch.surface) {
        return Err(ConstructError::NonPlanarPatch { patch: patch_index });
    }
    let chart = SurfaceChart::new(patch.surface)
        .ok_or(ConstructError::NonPlanarPatch { patch: patch_index })?;
    // Phase 2b (spec `yang_441_phase2b_patch_update.md` §6 item 1): a patch
    // whose cycles encircle the axis is a BAND — its chart is the periodic
    // domain cut open along a clear seam (`band_patch_from_cycles`).
    let (p2, back, band) = match crate::stage4_splice::unwrap_theta(
        &chart,
        &mesh.verts,
        &patch.cycles,
        crate::stage4_splice::Side::A,
    ) {
        Ok(shift) => {
            let (p2, back) = patch_from_cycles_shifted(&chart, &mesh.verts, &patch.cycles, &shift)
                .ok_or(ConstructError::MalformedPatch { patch: patch_index })?;
            (p2, back, false)
        }
        Err(_) => {
            let (p2, back) =
                crate::stage4_project::band_patch_from_cycles(&chart, &mesh.verts, &patch.cycles)
                    .ok_or(ConstructError::ThetaUnwrap { patch: patch_index })?;
            (p2, back, true)
        }
    };
    // In a band the interior branch is the one INSIDE the cut polygon (the
    // θ span is a full turn, so span containment cannot choose it).
    let band_branch = |uv: Point2| -> Option<f64> {
        (-2..=2)
            .map(|k| uv.x() + k as f64 * std::f64::consts::TAU)
            .find(|&t| {
                let q = Point2::new(t, uv.y());
                crate::stage4_project::point_in_polygon(q, &p2.boundary, &p2.verts)
                    && !p2
                        .holes
                        .iter()
                        .any(|h| crate::stage4_project::point_in_polygon(q, h, &p2.verts))
            })
    };
    // I13a apex guard: the cone chart's `(θ, z)` is injective only on the
    // single nappe strictly beyond the apex (`z > 0` — the same `v ≥ 0`
    // convention `d_of_t` certifies; the apex itself has no azimuth). A patch
    // touching or crossing the apex station refuses loudly — a capability
    // boundary, never a fallback.
    if matches!(chart, SurfaceChart::Cone { .. }) && p2.verts.iter().any(|p| p.y() <= 0.0) {
        return Err(ConstructError::ApexInPatch { patch: patch_index });
    }

    // Interior carry (cylinder only): every old-triangle vertex not on the
    // cycles, branch-assigned into the unwrapped boundary span.
    let cycle_verts: BTreeSet<u32> = patch.cycles.iter().flatten().copied().collect();
    let mut interior_back: Vec<u32> = Vec::new();
    let mut pool = p2.verts.clone();
    let mut interior_idx: Vec<u32> = Vec::new();
    let theta_span: Option<(f64, f64)> = if !patch.surface.is_affine() {
        Some(
            pool.iter()
                .take(back.len())
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p.x()), hi.max(p.x()))
                }),
        )
    } else {
        None
    };
    if let Some((theta_min, theta_max)) = theta_span {
        let interiors: BTreeSet<u32> = patch
            .tris
            .iter()
            .flat_map(|&t| mesh.tris[t as usize])
            .filter(|v| !cycle_verts.contains(v))
            .collect();
        // §4.4.1 near-curve removal applies to cylinder patches too: a
        // candidate lying ON a boundary edge (a dropped seam-chain interior —
        // collinear ruling vertices) is a REMOVED vertex, not a fidelity
        // point. Carrying it would make spade split the boundary constraint
        // one-sidedly — the F0059 edge-use imbalance.
        let on_boundary_edge = |v: u32| -> bool {
            patch.cycles.iter().any(|cyc| {
                let n = cyc.len();
                (0..n).any(|i| on_segment_interior(&mesh.verts, cyc[i], cyc[(i + 1) % n], v))
            })
        };
        for &v in &interiors {
            if excluded_interiors.contains(&v) || on_boundary_edge(v) {
                continue;
            }
            let uv = chart.project(mesh.verts[v as usize]);
            // I13a, interior form: the apex has no azimuth, so carrying it
            // into the CDT as `(θ, 0)` drops the apex fan and leaves a
            // secant polygon — the yr23 hyperbola fixture's cone patch went
            // flat onto its cap, and the coincident pair was deleted as a
            // membrane. An interior at or behind the apex station touches the
            // apex exactly as a boundary vertex there does: refuse.
            if matches!(chart, SurfaceChart::Cone { .. }) && uv.y() <= 0.0 {
                return Err(ConstructError::ApexInPatch { patch: patch_index });
            }
            let theta = if band {
                band_branch(uv).ok_or(ConstructError::ThetaUnwrap { patch: patch_index })?
            } else {
                let mid = 0.5 * (theta_min + theta_max);
                let k = ((mid - uv.x()) / std::f64::consts::TAU).round();
                uv.x() + k * std::f64::consts::TAU
            };
            if !band && (theta < theta_min || theta > theta_max) {
                return Err(ConstructError::ThetaUnwrap { patch: patch_index });
            }
            interior_idx.push(pool.len() as u32);
            pool.push(cad_primitives::Point2::new(theta, uv.y()));
            interior_back.push(v);
        }
    }

    let old: Vec<[u32; 3]> = patch.tris.iter().map(|&t| mesh.tris[t as usize]).collect();

    // I2d budget — certify the OLD triangles once (cylinder only): the max
    // certified d(T) over the triangles this rebuild replaces, plus the
    // patch's own θ-arc sampling scale (the I2e seed-spacing basis).
    // Projection-based uv with span containment — old-triangle vertices
    // include the boundary-edge-filtered ones that are not in `pool`.
    let mut old_max: Option<f64> = None;
    let mut old_arc_span = 0.0f64;
    let radius = match chart {
        SurfaceChart::Cylinder { radius, .. } => radius,
        // I13a: the θ↔arc-length reference for seed spacing / arc spans. The
        // patch's LARGEST station gives the largest local radius — seeds are
        // then never sparser than `spacing` anywhere on the patch.
        SurfaceChart::Cone { tan_half, .. } => {
            p2.verts.iter().fold(0.0f64, |m, p| m.max(p.y())) * tan_half
        }
        SurfaceChart::Plane { .. } => 0.0,
        // inc-2c-3b-3: unreachable today — the wholesale path charts via
        // `SurfaceChart::new`, which never builds a Torus (a whole patch may
        // wrap a period; only fan-local holders use `new_local`). The value
        // is the honest θ↔arc reference all the same: the outer equator.
        SurfaceChart::Torus { major, minor, .. } => major + minor,
    };
    if let Some((theta_min, theta_max)) = theta_span {
        let uv_of = |v: u32| -> Result<Point2, ConstructError> {
            let uv = chart.project(mesh.verts[v as usize]);
            let mid = 0.5 * (theta_min + theta_max);
            let k = ((mid - uv.x()) / std::f64::consts::TAU).round();
            let theta = uv.x() + k * std::f64::consts::TAU;
            if theta < theta_min || theta > theta_max {
                return Err(ConstructError::ChordCertify { patch: patch_index });
            }
            Ok(Point2::new(theta, uv.y()))
        };
        // A band's old triangle is read on one branch: its other two
        // vertices unwrapped to the nearest copy of the first (d(T) is
        // invariant under a 2π shift in θ).
        let tri_uv = |t: &[u32; 3]| -> Result<[Point2; 3], ConstructError> {
            if !band {
                return Ok([uv_of(t[0])?, uv_of(t[1])?, uv_of(t[2])?]);
            }
            let p = t.map(|v| chart.project(mesh.verts[v as usize]));
            let near = |q: Point2| {
                let k = ((p[0].x() - q.x()) / std::f64::consts::TAU).round();
                Point2::new(q.x() + k * std::f64::consts::TAU, q.y())
            };
            Ok([p[0], near(p[1]), near(p[2])])
        };
        let mut m = 0.0f64;
        for t in &old {
            let uv = tri_uv(t)?;
            let dt = crate::stage4_dt::d_of_t(&patch.surface, uv)
                .map_err(|_| ConstructError::ChordCertify { patch: patch_index })?;
            m = m.max(dt);
            let (lo, hi) = uv
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p.x()), hi.max(p.x()))
                });
            old_arc_span = old_arc_span.max((hi - lo) * radius);
        }
        old_max = Some(match d_eps {
            Some(e) if e.is_finite() && e > 0.0 => m.min(e),
            _ => m,
        });
    }

    // One CDT attempt over `pool` extended with `seeds` (chart points, I2e).
    // Attempt 0 runs seedless — the pre-I2e path, byte-identical when it
    // passes the gate.
    let n_pool = pool.len();
    let run_attempt = |seeds: &[Point2]| -> Result<BoundedCdtOutput, ConstructError> {
        let mut pool_ext = pool.clone();
        let mut interior_ext = interior_idx.clone();
        for s in seeds {
            interior_ext.push(pool_ext.len() as u32);
            pool_ext.push(*s);
        }
        let cdt_pool: std::borrow::Cow<'_, [Point2]> = match metric {
            ChartMetric::Parametric => std::borrow::Cow::Borrowed(&pool_ext),
            ChartMetric::Isometric => match chart {
                SurfaceChart::Cylinder { .. } | SurfaceChart::Cone { .. } => {
                    std::borrow::Cow::Owned(isometric_cdt_pool(&chart, &pool_ext))
                }
                SurfaceChart::Plane { .. } | SurfaceChart::Torus { .. } => {
                    std::borrow::Cow::Borrowed(&pool_ext)
                }
            },
        };
        let tris2 =
            cdt_with_interior_constraints(&cdt_pool, &p2.boundary, &p2.holes, &interior_ext, &[])
                .map_err(|error| ConstructError::Cdt {
                patch: patch_index,
                error,
            })?;

        // 3D positions for pool indices: boundary and carried interiors are
        // existing mesh vertices; seeds lift through the chart — exactly
        // on-surface, and `lift` is 2π-periodic so the unwrap shift is a
        // world-space no-op.
        let pos3 = |i: u32| -> Point3 {
            let iu = i as usize;
            if iu < back.len() {
                mesh.verts[back[iu] as usize]
            } else if iu < n_pool {
                mesh.verts[interior_back[iu - back.len()] as usize]
            } else {
                chart.lift(pool_ext[iu])
            }
        };
        // Match the ORIGINAL patch's outward sense by measurement — the
        // chart basis has arbitrary handedness relative to the surface
        // normal.
        let mesh_pos = |v: u32| -> Point3 { mesh.verts[v as usize] };
        // A BAND's area vector sums to ~0 around the axis (its sign is
        // rounding noise), so a band is oriented by its BOUNDARY instead: a
        // directed boundary edge of the replaced triangles must be traversed
        // the same way by the new ones (the paper's "boundary curves to
        // boundary curves"). Boundary pool vertices map 1:1 to mesh vertices
        // (`back`), so the test reads mesh indices directly.
        let d = if band {
            let mesh_of = |i: u32| -> Option<u32> {
                let iu = i as usize;
                if iu < back.len() {
                    Some(back[iu])
                } else if iu < n_pool {
                    Some(interior_back[iu - back.len()])
                } else {
                    None
                }
            };
            let cycle_edges = patch
                .cycles
                .iter()
                .filter(|c| !c.is_empty())
                .flat_map(|c| (0..c.len()).map(move |i| (c[i], c[(i + 1) % c.len()])));
            let mut sense = 0.0f64;
            for (u, v) in directed_boundary(&old).into_iter().chain(cycle_edges) {
                for t in &tris2 {
                    let m = [mesh_of(t[0]), mesh_of(t[1]), mesh_of(t[2])];
                    for k in 0..3 {
                        match (m[k], m[(k + 1) % 3]) {
                            (Some(a), Some(b)) if a == u && b == v => sense = 1.0,
                            (Some(a), Some(b)) if a == v && b == u => sense = -1.0,
                            _ => {}
                        }
                    }
                }
                if sense != 0.0 {
                    break;
                }
            }
            sense
        } else {
            let want = area_vector(&old, &mesh_pos);
            let got = area_vector(&tris2, &pos3);
            dot3(want, got)
        };
        if d == 0.0 || !d.is_finite() {
            return Err(ConstructError::DegenerateOrientation { patch: patch_index });
        }
        let mut tris2 = tris2;
        if d < 0.0 {
            for t in &mut tris2 {
                t.swap(1, 2);
            }
        }

        // I2d gate — Yang §4.4.1's closing sentence ("we recalculate d(T)
        // to maintain controllable error",
        // refs/text/yang2025_hybrid_boolean.txt:568-571). Certified like for
        // like, in the CDT's own frame: the pool coordinates ARE the
        // unwrapped parametrization the new triangles were built in. The
        // rebuild is accepted only if its certified max d(T) does not
        // exceed the certified max of the triangles it replaces — the
        // patch's own pre-rebuild bound as the budget, no external
        // constant. Planar patches are exempt by identity (d(T) ≡ 0 for
        // any triangulation of a plane polygon).
        //
        // Per-triangle bound (Yang 2025 §4.1.2 / §4.4.1, N106 D2.3): every
        // curved triangle created in Stage 4/5 — boundary, carried-interior,
        // or I2e-seeded — carries its own recomputed `d(T)` via `d_of_t`
        // (`0.0` on exact planar patches; `d_ε` is reserved strictly for
        // surviving unsplit Stage-1 inner triangles).
        let mut new_tri_bounds: Vec<f64> = Vec::with_capacity(tris2.len());
        if let Some(budget) = old_max {
            let mut new_max = 0.0f64;
            for t in &tris2 {
                let uv = [
                    pool_ext[t[0] as usize],
                    pool_ext[t[1] as usize],
                    pool_ext[t[2] as usize],
                ];
                let dt = crate::stage4_dt::d_of_t(&patch.surface, uv)
                    .map_err(|_| ConstructError::ChordCertify { patch: patch_index })?;
                new_max = new_max.max(dt);
                new_tri_bounds.push(dt);
            }
            if new_max > budget {
                return Err(ConstructError::ChordDegradation {
                    patch: patch_index,
                    old_max: budget,
                    new_max,
                });
            }
        } else {
            new_tri_bounds.resize(tris2.len(), 0.0);
        }

        // Back into mesh index space; a seed index lands at plan_verts + k
        // and `apply_rebuild_batch` remaps it onto the appended block.
        let plan_verts = mesh.verts.len() as u32;
        let at = |i: u32| -> u32 {
            let iu = i as usize;
            if iu < back.len() {
                back[iu]
            } else if iu < n_pool {
                interior_back[iu - back.len()]
            } else {
                plan_verts + (i - n_pool as u32)
            }
        };
        let new_tris: Vec<[u32; 3]> = tris2
            .iter()
            .map(|t| [at(t[0]), at(t[1]), at(t[2])])
            .collect();
        let new_verts: Vec<Point3> = seeds.iter().map(|&s| chart.lift(s)).collect();
        Ok((new_tris, new_verts, new_tri_bounds))
    };

    let (new_tris, new_verts, new_tri_bounds) = match run_attempt(&[]) {
        Ok(out) => out,
        // I2e — a seedless curved rebuild that certifies coarser than what
        // it replaces is retried with a deterministic interior seed grid at
        // the patch's own pre-rebuild θ-arc sampling scale (halved once on
        // a second failure). The banding a chart CDT cannot reproduce from
        // cycle constraints alone is re-established as interior sampling —
        // the §4.1.2/§4.3.4 tessellation discipline — and the I2d gate
        // re-verifies every attempt; a rescue is never taken on faith.
        Err(ConstructError::ChordDegradation {
            patch: ep,
            old_max: eo,
            new_max: en,
        }) if old_arc_span > 0.0 => {
            let mut rescued = None;
            let mut spacing = old_arc_span;
            for _ in 0..2 {
                let seeds = i2e_seed_grid(&pool, &p2.boundary, &p2.holes, [radius, 1.0], spacing);
                if !seeds.is_empty() {
                    match run_attempt(&seeds) {
                        Ok(out) => {
                            if crate::stage5_topology::c441_verbose() {
                                eprintln!(
                                    "[s4-construct] I2E SEEDED patch {patch_index}: {} seeds \
                                     at arc spacing {spacing:.3e}",
                                    out.1.len()
                                );
                            }
                            rescued = Some(out);
                            break;
                        }
                        Err(ConstructError::ChordDegradation { .. }) => {}
                        Err(e) => return Err(e),
                    }
                } else if crate::stage5_topology::c441_verbose() {
                    eprintln!(
                        "[s4-construct] I2E patch {patch_index}: empty seed grid at arc \
                         spacing {spacing:.3e} (degenerate span or seed cap)"
                    );
                }
                spacing *= 0.5;
            }
            match rescued {
                Some(out) => out,
                None => {
                    return Err(ConstructError::ChordDegradation {
                        patch: ep,
                        old_max: eo,
                        new_max: en,
                    })
                }
            }
        }
        Err(e) => return Err(e),
    };

    let kept: BTreeSet<u32> = new_tris.iter().flatten().copied().collect();
    let dropped: BTreeSet<u32> = old
        .iter()
        .flatten()
        .copied()
        .filter(|v| !kept.contains(v))
        .collect();

    Ok(PatchRebuild {
        patch: patch_index,
        old_tris: patch.tris.clone(),
        new_tris,
        new_tri_bounds,
        new_verts,
        dropped,
        plan_verts: mesh.verts.len() as u32,
        plan_tris: mesh.tris.len() as u32,
    })
}

/// The §4.4.1 update's rebuild of one patch, on the parameter domain of its
/// surface ([`rebuild_patch_domain`]) for every surface (F2 increment 3,
/// spec `specs/yang_f2_patch_chart.md` §4).
pub(crate) fn rebuild_patch_update(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_domain(mesh, patch_index, patch, d_eps, excluded_interiors)
}

/// F2 (spec `specs/yang_f2_patch_chart.md`): the §4.4.1 update of one patch
/// "totally operated in the parametric domain"
/// (`refs/text/yang2025_hybrid_boolean.txt:560-561`) of its surface — the
/// chart polygon of [`crate::stage4_patch_chart::domain_chart`] (a seam cut
/// where the patch wraps a period, a degenerate edge where it covers an apex
/// or pole), triangulated by CDT with the cycles as constraints, the
/// interior vertices carried. A triangle with two corners on one degenerate
/// edge has two identical 3D corners and is dropped; the fan round the apex
/// or pole closes over it. Oriented by the boundary, d(T) recalculated per
/// triangle against `min(old max, d_ε)` (`:568-571`).
pub(crate) fn rebuild_patch_domain(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_domain_gated(mesh, patch_index, patch, d_eps, excluded_interiors, true)
}

/// [`rebuild_patch_domain`] with the d(T) budget gate switchable: the unit
/// pins check a chart's topology on grids too coarse for the budget.
pub(crate) fn rebuild_patch_domain_gated(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
    budget_gate: bool,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_domain_inner(
        mesh,
        patch_index,
        patch,
        d_eps,
        excluded_interiors,
        budget_gate,
        None,
        &mut Vec::new(),
        crate::stage4_patch_chart::PASSES_WIRED,
        None,
    )
}

/// [`rebuild_patch_domain`] with a chart point the cycles pass more than once
/// read as one point of the polygon
/// ([`crate::stage4_patch_chart::PASSES_WIRED`], not wired).
#[cfg(test)]
pub(crate) fn rebuild_patch_domain_one_point(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_domain_inner(
        mesh,
        patch_index,
        patch,
        None,
        &BTreeSet::new(),
        true,
        None,
        &mut Vec::new(),
        true,
        None,
    )
}

/// [`rebuild_patch_domain`] with the N106 increment-2 points: the patch CDT
/// re-run with one interior surface point per coincident simplex (Fig. 11(c)
/// generalized, `refs/text/yang2025_hybrid_boolean.txt:564-566`). The seeded
/// retry does not run (the points are this pass's, not a grid); `seeds_out`
/// receives every chart point the plan inserted, so a later round can
/// re-insert them.
pub(crate) fn rebuild_patch_domain_separating(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    split: &CoincidentSplit,
    seeds_out: &mut Vec<Point2>,
) -> Result<PatchRebuild, ConstructError> {
    rebuild_patch_domain_inner(
        mesh,
        patch_index,
        patch,
        d_eps,
        &BTreeSet::new(),
        true,
        Some(split),
        seeds_out,
        crate::stage4_patch_chart::PASSES_WIRED,
        None,
    )
}

/// The §4.4.1 update of one fan of a patch — the triangles `reference`
/// round the vertices leaving it, `polygon` their boundary without those
/// vertices — on the parameter domain of the patch's surface, as
/// [`rebuild_patch_domain`] does a whole patch.
///
/// With `seed_budget` the budget is the replaced triangles' own largest
/// d(T); on a miss the chart centroid of the worst new triangle is inserted,
/// that many points at most. Without it d(T) is recalculated per triangle
/// and not held to the replaced fan's: a fan whose boundary the update
/// itself shortened (a chain vertex the curve no longer passes) has no
/// like-for-like budget, since its new boundary edge is longer than the two
/// it replaces.
pub(crate) fn rebuild_fan_domain(
    mesh: &Mesh,
    patch_index: usize,
    surface: Surface,
    polygon: &[u32],
    reference: &[u32],
    seed_budget: Option<usize>,
    condemned: &BTreeSet<u32>,
) -> Result<PatchRebuild, ConstructError> {
    let fan = SplicePatch {
        cycles: vec![polygon.to_vec()],
        tris: reference.to_vec(),
        surface,
    };
    rebuild_patch_domain_inner(
        mesh,
        patch_index,
        &fan,
        None,
        condemned,
        seed_budget.is_some(),
        None,
        &mut Vec::new(),
        crate::stage4_patch_chart::PASSES_WIRED,
        seed_budget,
    )
}

#[allow(clippy::too_many_arguments)]
fn rebuild_patch_domain_inner(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    d_eps: Option<f64>,
    excluded_interiors: &BTreeSet<u32>,
    budget_gate: bool,
    split: Option<&CoincidentSplit>,
    seeds_out: &mut Vec<Point2>,
    one_point_passes: bool,
    fan_seed_budget: Option<usize>,
) -> Result<PatchRebuild, ConstructError> {
    use crate::param_surface::{AnalyticInverse, ParamSurface};
    use crate::stage4_patch_chart::{domain_chart, dt_corners, ChartVert};
    let old: Vec<[u32; 3]> = patch.tris.iter().map(|&t| mesh.tris[t as usize]).collect();
    let chart = domain_chart(
        &patch.surface,
        &mesh.verts,
        &patch.cycles,
        &old,
        excluded_interiors,
        d_eps,
        one_point_passes,
    )
    .map_err(|refusal| ConstructError::DomainChart {
        patch: patch_index,
        refusal,
    })?;
    log_update_census(&format!(
        "DOMAIN patch={patch_index} class={:?} new_verts={} removed_outside={} old_max={:.3e} budget={:.3e}",
        chart.class,
        chart.new_verts.len(),
        chart.removed_outside,
        chart.old_max,
        chart.budget
    ));
    let plan_verts = mesh.verts.len() as u32;
    let n_pool = chart.polygon.verts.len();
    let n_chart_new = chart.new_verts.len() as u32;
    // Orientation witnesses: the replaced triangles' directed boundary, then
    // the cycles themselves (a caller that shortens a cycle keeps its
    // direction, and may leave no old boundary edge standing).
    let old_boundary: Vec<(u32, u32)> = directed_boundary(&old)
        .into_iter()
        .chain(
            patch
                .cycles
                .iter()
                .filter(|c| !c.is_empty())
                .flat_map(|c| (0..c.len()).map(move |i| (c[i], c[(i + 1) % c.len()]))),
        )
        .collect();

    // One CDT over the chart polygon extended with `seeds` (chart points).
    // A seed is a new vertex at the surface point of its chart point, after
    // the chart's own new vertices.
    // The chart centroid of the triangle that set `new_max` in the last
    // attempt the d(T) budget refused.
    let worst_centroid: std::cell::Cell<Option<Point2>> = std::cell::Cell::new(None);
    let run_attempt = |seeds: &[Point2]| -> Result<BoundedCdtOutput, ConstructError> {
        let mut uv = chart.polygon.verts.clone();
        uv.extend_from_slice(seeds);
        let mut interior = chart.interior.clone();
        interior.extend((n_pool..n_pool + seeds.len()).map(|i| i as u32));
        let pool: Vec<Point2> = uv
            .iter()
            .map(|p| Point2::new(chart.metric[0] * p.x(), chart.metric[1] * p.y()))
            .collect();
        let tris2 = cdt_with_interior_constraints(
            &pool,
            &chart.polygon.boundary,
            &chart.polygon.holes,
            &interior,
            &[],
        )
        .map_err(|error| ConstructError::Cdt {
            patch: patch_index,
            error,
        })?;
        let mesh_of = |i: u32| -> u32 {
            match chart.back.get(i as usize) {
                Some(ChartVert::Mesh(v)) => *v,
                Some(ChartVert::New(k)) => plan_verts + *k as u32,
                None => plan_verts + n_chart_new + (i - n_pool as u32),
            }
        };
        let is_deg = |i: u32| chart.degenerate.get(i as usize).copied().unwrap_or(false);
        // A corner on a point the cycles pass more than once takes the
        // vertex of its own pass (one copy per sheet of a pinch).
        let pass_corners =
            chart
                .pass_corners(&tris2)
                .map_err(|refusal| ConstructError::DomainChart {
                    patch: patch_index,
                    refusal,
                })?;
        let corner_mesh = |ti: usize, t: [u32; 3]| -> [u32; 3] {
            let mut m = t.map(mesh_of);
            if !pass_corners.is_empty() {
                for (k, slot) in m.iter_mut().enumerate() {
                    match pass_corners.get(&(ti, k)) {
                        Some(ChartVert::Mesh(v)) => *slot = *v,
                        Some(ChartVert::New(n)) => *slot = plan_verts + *n as u32,
                        None => {}
                    }
                }
            }
            m
        };
        // Each kept triangle on the chart's indices and on the mesh's.
        let mut kept: Vec<([u32; 3], [u32; 3])> = Vec::with_capacity(tris2.len());
        for (ti, t) in tris2.into_iter().enumerate() {
            let m = corner_mesh(ti, t);
            let repeats: Vec<usize> = (0..3).filter(|&k| m[k] == m[(k + 1) % 3]).collect();
            if repeats.is_empty() {
                kept.push((t, m));
            } else if repeats
                .iter()
                .all(|&k| is_deg(t[k]) && is_deg(t[(k + 1) % 3]))
            {
                // Two copies of one degenerate point: a zero-area 3D triangle.
                continue;
            } else {
                return Err(ConstructError::MalformedPatch { patch: patch_index });
            }
        }
        if kept.is_empty() {
            return Err(ConstructError::MalformedPatch { patch: patch_index });
        }
        // Orientation from the boundary: a directed boundary edge of the
        // replaced triangles must be traversed the same way by the new ones.
        let mut sense = 0i32;
        'edges: for &(u, v) in &old_boundary {
            for (_, m) in &kept {
                for k in 0..3 {
                    let (a, b) = (m[k], m[(k + 1) % 3]);
                    if (a, b) == (u, v) {
                        sense = 1;
                        break 'edges;
                    }
                    if (a, b) == (v, u) {
                        sense = -1;
                        break 'edges;
                    }
                }
            }
        }
        if sense == 0 {
            return Err(ConstructError::DegenerateOrientation { patch: patch_index });
        }
        if sense < 0 {
            for (t, m) in &mut kept {
                t.swap(1, 2);
                m.swap(1, 2);
            }
        }
        let mut new_tri_bounds = Vec::with_capacity(kept.len());
        let mut new_max = 0.0f64;
        for (t, _) in &kept {
            let corners = t.map(|i| uv[i as usize]);
            let deg = t.map(is_deg);
            let dt = crate::stage4_dt::d_of_t(&patch.surface, dt_corners(corners, deg))
                .map_err(|_| ConstructError::ChordCertify { patch: patch_index })?;
            if dt > new_max {
                worst_centroid.set(Some(Point2::new(
                    (corners[0].x() + corners[1].x() + corners[2].x()) / 3.0,
                    (corners[0].y() + corners[1].y() + corners[2].y()) / 3.0,
                )));
            }
            new_max = new_max.max(dt);
            new_tri_bounds.push(dt);
        }
        if budget_gate && new_max > chart.budget {
            return Err(ConstructError::ChordDegradation {
                patch: patch_index,
                old_max: chart.budget,
                new_max,
            });
        }
        let new_tris: Vec<[u32; 3]> = kept.iter().map(|&(_, m)| m).collect();
        let mut new_verts = chart.new_verts.clone();
        for &s in seeds {
            let q = patch
                .surface
                .eval(s)
                .map_err(|_| ConstructError::MalformedPatch { patch: patch_index })?;
            new_verts.push(Point3::new(q[0], q[1], q[2]));
        }
        // Every new vertex must be a vertex of the new triangulation — an
        // unreferenced one would be appended to the mesh as an orphan.
        let used: BTreeSet<u32> = new_tris.iter().flatten().copied().collect();
        if (0..new_verts.len() as u32).any(|k| !used.contains(&(plan_verts + k))) {
            return Err(ConstructError::MalformedPatch { patch: patch_index });
        }
        Ok((new_tris, new_verts, new_tri_bounds))
    };

    let (new_tris, new_verts, new_tri_bounds) = if let Some(split) = split {
        // One chart point per coincident simplex — the chart centroid of a
        // triangle, the chart midpoint of an edge — read on one branch (each
        // corner on the copy nearest the first; a corner on a degenerate
        // point takes that azimuth) and placed on the copy inside the
        // polygon. A point the polygon does not contain is skipped: the
        // caller's re-check then still sees the coincidence and keeps the
        // previous plan.
        let chart_uv = |v: u32| -> Option<Point2> {
            (0..n_pool)
                .find(|&i| chart.back[i] == ChartVert::Mesh(v) && !chart.degenerate[i])
                .map(|i| chart.polygon.verts[i])
        };
        let simplex_point = |vs: &[u32]| -> Option<Point2> {
            let anchor = vs.iter().find_map(|&v| chart_uv(v))?;
            let (mut su, mut sv) = (0.0f64, 0.0f64);
            for &v in vs {
                let p = mesh.verts.get(v as usize)?.as_array();
                let q = patch.surface.inverse(p, Some(anchor)).ok()?;
                su += q.x();
                sv += q.y();
            }
            let n = vs.len() as f64;
            chart.place(Point2::new(su / n, sv / n))
        };
        let mut seeds = split.prior.clone();
        let mut push = |q: Option<Point2>| {
            if let Some(q) = q {
                if !seeds.contains(&q) {
                    seeds.push(q);
                }
            }
        };
        for t in &split.tris {
            push(simplex_point(t));
        }
        for &(u, v) in &split.edges {
            push(simplex_point(&[u, v]));
        }
        let out = run_attempt(&seeds)?;
        seeds_out.clear();
        seeds_out.extend(seeds);
        out
    } else if let Some(seed_budget) = fan_seed_budget {
        // A fan: on a budget miss the chart centroid of the worst triangle
        // goes in as an interior point, one per removed vertex at most.
        let mut seeds: Vec<Point2> = Vec::new();
        loop {
            match run_attempt(&seeds) {
                Ok(out) => break out,
                Err(e @ ConstructError::ChordDegradation { .. }) => {
                    if seeds.len() >= seed_budget {
                        return Err(e);
                    }
                    match worst_centroid.take() {
                        Some(c) if !seeds.contains(&c) => seeds.push(c),
                        _ => return Err(e),
                    }
                }
                Err(e) => return Err(e),
            }
        }
    } else {
        match run_attempt(&[]) {
            Ok(out) => out,
            // A rebuild that certifies coarser than what it replaces is
            // retried with a deterministic interior seed grid at the replaced
            // triangles' own sampling scale, halved once on a second failure
            // (§4.1.2's interior sampling re-established; the d(T) gate
            // re-verifies every attempt).
            Err(ConstructError::ChordDegradation {
                patch: ep,
                old_max: eo,
                new_max: en,
            }) if chart.old_arc_span > 0.0 => {
                let mut rescued = None;
                let mut spacing = chart.old_arc_span;
                for _ in 0..2 {
                    let seeds = i2e_seed_grid(
                        &chart.polygon.verts,
                        &chart.polygon.boundary,
                        &chart.polygon.holes,
                        chart.metric,
                        spacing,
                    );
                    if !seeds.is_empty() {
                        match run_attempt(&seeds) {
                            Ok(out) => {
                                rescued = Some(out);
                                break;
                            }
                            Err(ConstructError::ChordDegradation { .. }) => {}
                            Err(e) => return Err(e),
                        }
                    }
                    spacing *= 0.5;
                }
                match rescued {
                    Some(out) => out,
                    None => {
                        return Err(ConstructError::ChordDegradation {
                            patch: ep,
                            old_max: eo,
                            new_max: en,
                        })
                    }
                }
            }
            Err(e) => return Err(e),
        }
    };

    let used: BTreeSet<u32> = new_tris.iter().flatten().copied().collect();
    let dropped: BTreeSet<u32> = old
        .iter()
        .flatten()
        .copied()
        .filter(|v| !used.contains(v))
        .collect();
    Ok(PatchRebuild {
        patch: patch_index,
        old_tris: patch.tris.clone(),
        new_tris,
        new_tri_bounds,
        new_verts,
        dropped,
        plan_verts,
        plan_tris: mesh.tris.len() as u32,
    })
}

/// I2e seed grid: deterministic interior points at `spacing` (arc-length
/// units; `metric` is the arc length per unit of each chart axis) over the
/// chart polygon — strictly inside the outer
/// boundary, outside every hole, and at least `0.25·spacing` (arc metric)
/// clear of every boundary edge. A seed ON a constraint would make spade
/// split it one-sidedly (the F0059 hazard); the clearance choice is
/// quality-only — it decides which OPTIONAL seeds to insert and cannot make
/// an accepted rebuild wrong, because the d(T) gate re-verifies every
/// attempt. Returns empty (→ the caller keeps the loud decline) for
/// degenerate spans or when the grid would exceed the runaway backstop.
fn i2e_seed_grid(
    pool: &[Point2],
    outer: &[u32],
    holes: &[Vec<u32>],
    metric: [f64; 2],
    spacing: f64,
) -> Vec<Point2> {
    const MAX_SEEDS: usize = 4096;
    let [radius, rise] = metric;
    if !spacing.is_finite()
        || spacing <= 0.0
        || !radius.is_finite()
        || radius <= 0.0
        || !rise.is_finite()
        || rise <= 0.0
    {
        return Vec::new();
    }
    let pt = |i: u32| pool[i as usize];
    let (mut tlo, mut thi, mut zlo, mut zhi) = (
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    );
    for &i in outer {
        let p = pt(i);
        tlo = tlo.min(p.x());
        thi = thi.max(p.x());
        zlo = zlo.min(p.y());
        zhi = zhi.max(p.y());
    }
    let s_theta = spacing / radius;
    let s_z = spacing / rise;
    let nt = ((thi - tlo) / s_theta).floor();
    let nz = ((zhi - zlo) / s_z).floor();
    if !nt.is_finite() || !nz.is_finite() || nt * nz > 4.0 * MAX_SEEDS as f64 {
        return Vec::new();
    }
    let inside = |p: Point2, ring: &[u32]| -> bool {
        let n = ring.len();
        let mut inside = false;
        for i in 0..n {
            let a = pt(ring[i]);
            let b = pt(ring[(i + 1) % n]);
            if (a.y() > p.y()) != (b.y() > p.y()) {
                let x = a.x() + (p.y() - a.y()) / (b.y() - a.y()) * (b.x() - a.x());
                if p.x() < x {
                    inside = !inside;
                }
            }
        }
        inside
    };
    let clear_of = |p: Point2, ring: &[u32]| -> bool {
        let n = ring.len();
        let (px, py) = (p.x() * radius, p.y() * rise);
        let min_d2 = (0.25 * spacing) * (0.25 * spacing);
        for i in 0..n {
            let a = pt(ring[i]);
            let b = pt(ring[(i + 1) % n]);
            let (ax, ay) = (a.x() * radius, a.y() * rise);
            let (bx, by) = (b.x() * radius, b.y() * rise);
            let (dx, dy) = (bx - ax, by - ay);
            let l2 = dx * dx + dy * dy;
            let t = if l2 > 0.0 {
                (((px - ax) * dx + (py - ay) * dy) / l2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let (qx, qy) = (ax + t * dx, ay + t * dy);
            let d2 = (px - qx) * (px - qx) + (py - qy) * (py - qy);
            if d2 < min_d2 {
                return false;
            }
        }
        true
    };
    let mut seeds = Vec::new();
    let mut theta = tlo + s_theta;
    while theta < thi {
        let mut z = zlo + s_z;
        while z < zhi {
            let p = Point2::new(theta, z);
            if inside(p, outer)
                && holes.iter().all(|h| !inside(p, h))
                && clear_of(p, outer)
                && holes.iter().all(|h| clear_of(p, h))
            {
                if seeds.len() >= MAX_SEEDS {
                    return Vec::new();
                }
                seeds.push(p);
            }
            z += s_z;
        }
        theta += s_theta;
    }
    seeds
}

/// Chain a victim's link edges into every maximal run — the general form of the
/// single-run walk [`rebuild_merge_fan`] performs. With in- and out-degree both
/// capped at 1 the link graph is a disjoint union of paths and cycles, so the
/// paths (each from an in-degree-0 source) and then the leftover cycles cover it
/// exactly. Deterministic: `BTreeMap` order throughout.
fn chain_link_runs(next: &BTreeMap<u32, u32>, indeg: &BTreeMap<u32, usize>) -> Vec<Vec<u32>> {
    fn walk(next: &BTreeMap<u32, u32>, seen: &mut BTreeSet<u32>, start: u32) -> Vec<u32> {
        let mut run = vec![start];
        seen.insert(start);
        let mut cur = start;
        while let Some(&nx) = next.get(&cur) {
            if !seen.insert(nx) {
                break;
            }
            run.push(nx);
            cur = nx;
        }
        run
    }
    let mut seen: BTreeSet<u32> = BTreeSet::new();
    let mut runs: Vec<Vec<u32>> = Vec::new();
    for (&v, &d) in indeg {
        if d == 0 && !seen.contains(&v) {
            runs.push(walk(next, &mut seen, v));
        }
    }
    for &v in indeg.keys() {
        if !seen.contains(&v) {
            runs.push(walk(next, &mut seen, v));
        }
    }
    runs
}

/// Yang §4.4.1 **Fig-11(b)→(c)**, LOCALLY: merge `victim` into `survivor` by
/// re-triangulating exactly the triangles of `patch` incident to `victim`.
///
/// # Why local rather than whole-patch
///
/// [`rebuild_patch_planar`] re-CDTs a patch's ENTIRE boundary, which imposes two
/// requirements the merge does not need and often cannot meet (measured
/// 2026-08-19 over the ring-reject family):
/// * the patch must not encircle the cylinder axis (`unwrap_theta` refuses) —
///   F0045 and R0090 both merge on the rim of a lateral that wraps all the way
///   around, so the whole-patch rebuild declines `ThetaUnwrap`;
/// * the patch's whole boundary must already be simple — but a patch generally
///   carries SEVERAL folds, so the CDT of the full cycle refuses
///   (`TriangulationFailed`) until every one of them is repaired, which no
///   single merge can achieve (R0074, R0085).
///
/// The fan has neither problem: it is charted on its own (its triangles
/// developed across their shared edges, so no global span exists to fall
/// outside of) and its polygon is local, so one fold's repair never waits on
/// another's.
///
/// It is emphatically NOT the bare `collapse_vertex` the 2026-08-05 trial
/// measured negative: the triangles around the victim are DISCARDED and rebuilt
/// by CDT, so no fan is left inconsistent by an index rewrite.
///
/// # Construction
///
/// The fan triangles are `victim → l_i → l_{i+1}`, so their opposite directed
/// edges chain into the victim's LINK. Removing the victim leaves exactly the
/// link polygon `l_0 … l_k` — closed by `l_k → l_0` when the victim is on the
/// patch boundary (the new boundary edge the merge creates), or already closed
/// when the victim is interior. The survivor must be a link vertex; the merge is
/// then precisely "the boundary now runs to the survivor instead of the victim".
/// The polygon is triangulated on the parameter domain of the patch's surface
/// ([`rebuild_fan_domain`]) and oriented by the boundary of the triangles it
/// replaces, exactly as the whole-patch rebuild does.
///
/// `fan_of_one` enables the §4-I8 degenerate case (the victim has a SINGLE
/// triangle here, so the merge deletes it rather than re-triangulating a
/// 2-vertex link); it is the caller's gate (on at the one caller, the
/// §4.4.1 update's chain-fold arm), passed explicitly so the tests can
/// exercise both settings.
pub(crate) fn rebuild_merge_fan(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    victim: u32,
    survivor: u32,
    fan_of_one: bool,
) -> Result<PatchRebuild, ConstructError> {
    // Fan triangles, and each one's opposite directed edge (the link edge).
    let mut old_tris: Vec<u32> = Vec::new();
    let mut link_edges: Vec<(u32, u32)> = Vec::new();
    for &t in &patch.tris {
        let tri = mesh.tris[t as usize];
        let Some(k) = tri.iter().position(|&v| v == victim) else {
            continue;
        };
        old_tris.push(t);
        let (x, y) = (tri[(k + 1) % 3], tri[(k + 2) % 3]);
        if x == victim || y == victim || x == y {
            return Err(ConstructError::FanNotSimple {
                patch: patch_index,
                victim,
                reason: FanReason::Degenerate,
            });
        }
        link_edges.push((x, y));
    }
    if old_tris.is_empty() {
        return Err(ConstructError::MalformedPatch { patch: patch_index });
    }

    // Chain the directed link edges into ONE run. A vertex appearing as the
    // source (or target) of two edges is a pinch — loud, never guessed.
    let fan = old_tris.len();
    let mut next: BTreeMap<u32, u32> = BTreeMap::new();
    let mut indeg: BTreeMap<u32, usize> = BTreeMap::new();
    for &(x, y) in &link_edges {
        if next.insert(x, y).is_some() {
            return Err(ConstructError::FanNotSimple {
                patch: patch_index,
                victim,
                reason: FanReason::Pinch { fan },
            });
        }
        *indeg.entry(y).or_default() += 1;
        indeg.entry(x).or_default();
    }
    if indeg.values().any(|&d| d > 1) {
        return Err(ConstructError::FanNotSimple {
            patch: patch_index,
            victim,
            reason: FanReason::Pinch { fan },
        });
    }
    // Start at the run's source (boundary victim) or anywhere (interior victim,
    // where the link is a closed cycle).
    let start = indeg
        .iter()
        .find(|&(_, &d)| d == 0)
        .map(|(&v, _)| v)
        .unwrap_or_else(|| link_edges[0].0);
    let mut link: Vec<u32> = vec![start];
    let mut cur = start;
    while let Some(&nx) = next.get(&cur) {
        if nx == start {
            break; // closed link (interior victim)
        }
        if link.len() > link_edges.len() {
            return Err(ConstructError::FanNotSimple {
                patch: patch_index,
                victim,
                reason: FanReason::Pinch { fan },
            });
        }
        link.push(nx);
        cur = nx;
    }
    if link.len() != indeg.len() {
        // Not every link vertex was reached: the fan is split into several runs.
        // Enumerate them all so the decline reports HOW MANY sheets meet at the
        // victim and which of them the survivor is on — the two numbers that
        // decide whether a multi-run repair is even well-posed.
        let runs = chain_link_runs(&next, &indeg);
        let with_survivor = runs.iter().filter(|r| r.contains(&survivor)).count();
        return Err(ConstructError::FanNotSimple {
            patch: patch_index,
            victim,
            reason: FanReason::Split {
                fan,
                runs: runs.len(),
                with_survivor,
            },
        });
    }
    if !link.contains(&survivor) {
        return Err(ConstructError::FanSurvivorNotAdjacent {
            patch: patch_index,
            victim,
        });
    }
    if link.len() == 2 && fan == 1 && fan_of_one {
        // FAN OF ONE. The victim is a corner of exactly ONE triangle here, so
        // its link is the single edge `(x, y)` — no polygon to re-triangulate.
        // That is not a refusal, it is the ANSWER: the merge rewrites the
        // triangle `(victim, x, y)` as `(survivor, x, y)` with `survivor` one of
        // `x`/`y` (checked above), which is degenerate, so the triangle is
        // simply removed. The patch's boundary walk `… y → victim → x …`
        // becomes `… y → x …`, exactly one edge, which is what the merge means
        // — and the same edge every OTHER holder's re-CDT produces, so the
        // batch stays conformal.
        //
        // Measured 2026-08-20 over the ring-reject family: `Short { fan: 1,
        // link: 2 }` was the decline on EVERY Fig-11 site that reached its
        // repair (R0011 v828, R0074 v127, R0085 v316) — the fan-of-one is the
        // family's dominant configuration, not an exotic one. (The spec's
        // earlier reading of these declines as a "pinched victim" was an
        // inference; the reason discriminator measured them.)
        if crate::stage5_topology::c441_verbose() {
            eprintln!(
                "[s4-construct] FAN-OF-ONE patch {patch_index}: victim v{victim} -> v{survivor}, \
                 dropping tri {} of the patch's {} ({} link)",
                old_tris[0],
                patch.tris.len(),
                link.len(),
            );
        }
        return Ok(PatchRebuild {
            patch: patch_index,
            old_tris,
            new_tris: Vec::new(),
            new_tri_bounds: Vec::new(),
            new_verts: Vec::new(),
            dropped: [victim].into_iter().collect(),
            plan_verts: mesh.verts.len() as u32,
            plan_tris: mesh.tris.len() as u32,
        });
    }
    if link.len() < 3 {
        // A 2-vertex link with TWO triangles is a doubled pair over the same
        // link edge — a distinct configuration this has never measured. Loud,
        // never guessed.
        return Err(ConstructError::FanNotSimple {
            patch: patch_index,
            victim,
            reason: FanReason::Short {
                fan,
                link: link.len(),
            },
        });
    }

    // The link polygon is rebuilt on the parameter domain of the patch's
    // surface (F2, `specs/yang_f2_patch_chart.md` §9), oriented by the
    // boundary of the triangles it replaces. d(T) is recalculated per
    // triangle and not held to the fan's: the new boundary edge is longer
    // than the two it replaces.
    rebuild_fan_domain(
        mesh,
        patch_index,
        patch.surface,
        &link,
        &old_tris,
        None,
        &[victim].into_iter().collect(),
    )
}

/// The HOLE RE-FILL: seedless CDT of a polygon of patch vertices in the
/// patch's fan-local chart ([`SurfaceChart::new_local`]), replacing the
/// `reference` triangles that covered it.
///
/// `polygon` is the cyclic boundary in mesh ids; `reference` the old
/// triangles being replaced (orientation and — on curved charts — the
/// like-for-like d(T) budget, Yang §4.4.1's closing sentence). Returns
/// oriented replacement triangles in mesh ids. Every failure is a typed
/// refusal; nothing is legalized. Test-only: production rebuilds a fan on
/// the parameter domain ([`rebuild_fan_domain`]), and this fill on the older
/// chart is kept as its second, independent construction.
#[cfg(test)]
pub(crate) fn refill_fan_hole(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    polygon: &[u32],
    reference: &[u32],
) -> Result<Vec<[u32; 3]>, ConstructError> {
    let (tris, _bounds) =
        refill_fan_hole_with_bounds(mesh, patch_index, patch, polygon, reference)?;
    Ok(tris)
}

#[cfg(test)]
pub(crate) fn refill_fan_hole_with_bounds(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    polygon: &[u32],
    reference: &[u32],
) -> Result<(Vec<[u32; 3]>, Vec<f64>), ConstructError> {
    let (tris, seeds, bounds) = refill_fan_hole_seeded_with_bounds(
        mesh,
        patch_index,
        patch,
        polygon,
        reference,
        0,
        u32::MAX,
        &BTreeSet::new(),
    )?;
    debug_assert!(seeds.is_empty(), "seed budget 0 mints nothing");
    Ok((tris, bounds))
}

/// The SEEDED refill: when the boundary-only fill certifies coarser than the
/// triangles it replaces (the like-for-like d(T) budget), insert interior
/// Steiner vertices — the worst triangle's chart centroid, LIFTED exactly
/// onto the analytic surface — and re-CDT, up to `seed_budget` points.
/// §4.4.1's mesh update inserts vertices; it never legalizes a coarser fill.
/// Seed ids in the returned triangles start at `seed_id_base` and map to the
/// returned positions in order; exhausting the budget refuses
/// `ChordDegradation` with the last certified value (loud).
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn refill_fan_hole_seeded_with_bounds(
    mesh: &Mesh,
    patch_index: usize,
    patch: &SplicePatch,
    polygon: &[u32],
    reference: &[u32],
    seed_budget: usize,
    seed_id_base: u32,
    condemned: &BTreeSet<u32>,
) -> Result<BoundedCdtOutput, ConstructError> {
    let chart = SurfaceChart::new_local(patch.surface)
        .ok_or(ConstructError::NonPlanarPatch { patch: patch_index })?;
    if polygon.len() < 3 || reference.is_empty() {
        return Err(ConstructError::MalformedPatch { patch: patch_index });
    }
    // Chain θ-unwrap: each vertex within a half turn of its predecessor —
    // the polygon is corner-local by construction, so a wrap means the
    // premise failed and the CDT would be fed a self-crossing boundary.
    // A torus chart (inc-2c-3b-3) is DOUBLY periodic: φ gets the same
    // predecessor-relative unwrap and the same span guard as θ.
    let planar = matches!(chart, SurfaceChart::Plane { .. });
    let biperiodic = matches!(chart, SurfaceChart::Torus { .. });
    let wrap_near = |prev: f64, val: f64| -> f64 {
        let mut d = val - prev;
        while d > std::f64::consts::PI {
            d -= std::f64::consts::TAU;
        }
        while d <= -std::f64::consts::PI {
            d += std::f64::consts::TAU;
        }
        prev + d
    };
    let mut pool: Vec<Point2> = Vec::with_capacity(polygon.len());
    for (i, &v) in polygon.iter().enumerate() {
        let uv = chart.project(mesh.verts[v as usize]);
        let theta = if i == 0 || planar {
            uv.x()
        } else {
            wrap_near(pool[i - 1].x(), uv.x())
        };
        let vee = if i == 0 || !biperiodic {
            uv.y()
        } else {
            wrap_near(pool[i - 1].y(), uv.y())
        };
        pool.push(Point2::new(theta, vee));
    }
    if matches!(chart, SurfaceChart::Cone { .. }) && pool.iter().any(|p| p.y() <= 0.0) {
        return Err(ConstructError::ApexInPatch { patch: patch_index });
    }
    if !planar {
        let (lo, hi) = pool
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.x()), hi.max(p.x()))
            });
        if !(hi - lo).is_finite() || hi - lo >= std::f64::consts::TAU {
            return Err(ConstructError::ThetaUnwrap { patch: patch_index });
        }
    }
    if biperiodic {
        let (lo, hi) = pool
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.y()), hi.max(p.y()))
            });
        if !(hi - lo).is_finite() || hi - lo >= std::f64::consts::TAU {
            return Err(ConstructError::ThetaUnwrap { patch: patch_index });
        }
    }
    let boundary: Vec<u32> = (0..polygon.len() as u32).collect();
    let old: Vec<[u32; 3]> = reference.iter().map(|&t| mesh.tris[t as usize]).collect();
    let mesh_pos = |v: u32| -> Point3 { mesh.verts[v as usize] };
    let want = crate::stage4_splice::area_vector(&old, &mesh_pos);
    // I2d like-for-like d(T) on curved charts: the fossil fan's own
    // certified bound is the budget — no external constant. Old-triangle
    // vertices (the phantom included) unwrap toward the pool's span mid.
    let budget: Option<f64> = if planar {
        None
    } else {
        let (lo, hi) = pool
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                (lo.min(p.x()), hi.max(p.x()))
            });
        let mid = 0.5 * (lo + hi);
        let ymid = if biperiodic {
            let (ylo, yhi) = pool
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), p| {
                    (lo.min(p.y()), hi.max(p.y()))
                });
            0.5 * (ylo + yhi)
        } else {
            0.0
        };
        let uv_of = |v: u32| -> Result<Point2, ConstructError> {
            let uv = chart.project(mesh.verts[v as usize]);
            let k = ((mid - uv.x()) / std::f64::consts::TAU).round();
            let y = if biperiodic {
                let l = ((ymid - uv.y()) / std::f64::consts::TAU).round();
                uv.y() + l * std::f64::consts::TAU
            } else {
                uv.y()
            };
            Ok(Point2::new(uv.x() + k * std::f64::consts::TAU, y))
        };
        let mut b = 0.0f64;
        for t in &old {
            let uv = [uv_of(t[0])?, uv_of(t[1])?, uv_of(t[2])?];
            b = b.max(
                crate::stage4_dt::d_of_t(&patch.surface, uv)
                    .map_err(|_| ConstructError::ChordCertify { patch: patch_index })?,
            );
        }
        Some(b)
    };
    // The seeded fill loop: boundary-only first; on a budget miss, insert
    // the worst triangle's chart centroid (lifted exactly onto the analytic
    // surface) and re-CDT, up to `seed_budget` interior points.
    let mut all: Vec<Point2> = pool.clone();
    loop {
        let interior: Vec<u32> = (polygon.len() as u32..all.len() as u32).collect();
        let tris2 = cdt_with_interior_constraints(&all, &boundary, &[], &interior, &[]).map_err(
            |error| ConstructError::Cdt {
                patch: patch_index,
                error,
            },
        )?;
        let pos3 = |i: u32| -> Point3 {
            if (i as usize) < polygon.len() {
                mesh.verts[polygon[i as usize] as usize]
            } else {
                chart.lift(all[i as usize])
            }
        };
        let got = crate::stage4_splice::area_vector(&tris2, &pos3);
        let d = crate::stage4_splice::dot3(want, got);
        if d == 0.0 || !d.is_finite() {
            return Err(ConstructError::DegenerateOrientation { patch: patch_index });
        }
        let mut tris2 = tris2;
        if d < 0.0 {
            for t in &mut tris2 {
                t.swap(1, 2);
            }
        }
        // Orientation certificate (spec §3q): a rim edge shared with a
        // SURVIVING same-patch triangle must be traversed in OPPOSITE
        // directions by the survivor and the refill. The fossil area
        // vector above is only a heuristic — the relocation that made the
        // region a defect can FOLD the deleted triangles (R0044 comp 398:
        // v142 moved 104 across the corner; the folded fossil flipped the
        // sum and the refill came out inverted — one flipped triangle
        // produced every unpaired edge at that corner). Survivors are
        // healthy by construction; where none touches the rim, the area
        // arm stands. Mixed survivor testimony is a loud stop.
        {
            let deleted: std::collections::BTreeSet<u32> = reference.iter().copied().collect();
            let mut surv_sense: std::collections::BTreeMap<(u32, u32), (bool, bool)> =
                std::collections::BTreeMap::new();
            let n = polygon.len();
            for i in 0..n {
                surv_sense.insert(
                    (
                        polygon[i].min(polygon[(i + 1) % n]),
                        polygon[i].max(polygon[(i + 1) % n]),
                    ),
                    (false, false),
                );
            }
            for &t in patch.tris.iter().filter(|t| !deleted.contains(t)) {
                let tri = mesh.tris[t as usize];
                // Another region's condemned fan can border this rim one
                // edge away (non-adjacent victim sets) — its winding is as
                // unreliable as this region's fossil. Only genuinely
                // surviving triangles testify.
                if tri.iter().any(|v| condemned.contains(v)) {
                    continue;
                }
                for k in 0..3 {
                    let (x, y) = (tri[k], tri[(k + 1) % 3]);
                    if let Some(s) = surv_sense.get_mut(&(x.min(y), x.max(y))) {
                        if x < y {
                            s.0 = true;
                        } else {
                            s.1 = true;
                        }
                    }
                }
            }
            let (mut same, mut opposed) = (0usize, 0usize);
            for t in &tris2 {
                for k in 0..3 {
                    let (i, j) = (t[k] as usize, t[(k + 1) % 3] as usize);
                    if i >= n || j >= n {
                        continue;
                    }
                    let (x, y) = (polygon[i], polygon[j]);
                    if let Some(&(fwd, rev)) = surv_sense.get(&(x.min(y), x.max(y))) {
                        let ours_fwd = x < y;
                        if (ours_fwd && fwd) || (!ours_fwd && rev) {
                            same += 1;
                        }
                        if (ours_fwd && rev) || (!ours_fwd && fwd) {
                            opposed += 1;
                        }
                    }
                }
            }
            if same > 0 && opposed > 0 {
                return Err(ConstructError::DegenerateOrientation { patch: patch_index });
            }
            if same > 0 {
                for t in &mut tris2 {
                    t.swap(1, 2);
                }
            }
        }
        let mut tri_bounds: Vec<f64> = Vec::with_capacity(tris2.len());
        if let Some(budget) = budget {
            let mut new_max = 0.0f64;
            let mut worst: Option<[u32; 3]> = None;
            for t in &tris2 {
                let uv = [all[t[0] as usize], all[t[1] as usize], all[t[2] as usize]];
                let dt = crate::stage4_dt::d_of_t(&patch.surface, uv)
                    .map_err(|_| ConstructError::ChordCertify { patch: patch_index })?;
                if dt > new_max {
                    new_max = dt;
                    worst = Some(*t);
                }
                tri_bounds.push(dt);
            }
            if new_max > budget {
                let n_seeds = all.len() - polygon.len();
                if n_seeds >= seed_budget {
                    return Err(ConstructError::ChordDegradation {
                        patch: patch_index,
                        old_max: budget,
                        new_max,
                    });
                }
                let w = worst.expect("new_max > 0 implies a worst triangle");
                let c = [
                    (all[w[0] as usize].x() + all[w[1] as usize].x() + all[w[2] as usize].x())
                        / 3.0,
                    (all[w[0] as usize].y() + all[w[1] as usize].y() + all[w[2] as usize].y())
                        / 3.0,
                ];
                all.push(Point2::new(c[0], c[1]));
                continue;
            }
        } else {
            tri_bounds.resize(tris2.len(), 0.0);
        }
        let seeds: Vec<Point3> = all[polygon.len()..]
            .iter()
            .map(|&uv| chart.lift(uv))
            .collect();
        return Ok((
            tris2
                .iter()
                .map(|t| {
                    let id = |i: u32| -> u32 {
                        if (i as usize) < polygon.len() {
                            polygon[i as usize]
                        } else {
                            seed_id_base + (i - polygon.len() as u32)
                        }
                    };
                    [id(t[0]), id(t[1]), id(t[2])]
                })
                .collect(),
            seeds,
            tri_bounds,
        ));
    }
}

/// Write a batch of [`PatchRebuild`]s into the mesh in ONE pass: drop every
/// rebuilt patch's old triangles, append each patch's replacements carrying
/// that patch's (uniform) attribution. `attribution.attributions` stays in
/// lockstep with `mesh.tris` — the invariant every downstream consumer
/// depends on. I2e seed vertices (`new_verts`) are appended per rebuild and
/// that rebuild's `plan_verts + k` triangle indices are remapped onto the
/// appended block; orphaned old vertices are left for the caller's usual
/// `compact_unreferenced_verts` pass.
pub(crate) fn apply_rebuild_batch(
    mesh: &mut Mesh,
    attribution: &mut TriangleAttributionMap,
    side_labels: &mut crate::brep::TriangleSideLabelMap,
    tri_bounds: &mut crate::brep::TriangleErrorBoundMap,
    rebuilds: &[PatchRebuild],
    mut vertex_params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> Result<(), ConstructError> {
    debug_assert_eq!(
        side_labels.len(),
        mesh.tris.len(),
        "apply_rebuild_batch: side_labels ({}) must be 1:1 with mesh.tris ({})",
        side_labels.len(),
        mesh.tris.len(),
    );
    tri_bounds.assert_lockstep(mesh.tris.len(), "apply_rebuild_batch");
    if let Some(vp) = vertex_params.as_deref() {
        vp.assert_lockstep(mesh.verts.len(), "apply_rebuild_batch");
    }
    let (n_verts, n_tris) = (mesh.verts.len() as u32, mesh.tris.len() as u32);
    let mut removed: BTreeSet<u32> = BTreeSet::new();
    let mut attrs_of: Vec<Option<TriangleAttribution>> = Vec::with_capacity(rebuilds.len());
    let mut labels_of: Vec<crate::brep::TriangleSideLabel> = Vec::with_capacity(rebuilds.len());
    for r in rebuilds {
        assert_eq!(
            r.new_tri_bounds.len(),
            r.new_tris.len(),
            "apply_rebuild_batch: patch {} new_tri_bounds ({}) != new_tris ({})",
            r.patch,
            r.new_tri_bounds.len(),
            r.new_tris.len(),
        );
        if r.plan_verts != n_verts || r.plan_tris != n_tris {
            return Err(ConstructError::StalePlan {
                expected_tris: r.plan_tris,
                actual_tris: n_tris,
            });
        }
        let mut it = r
            .old_tris
            .iter()
            .map(|&t| attribution.attributions[t as usize]);
        let first = it.next().flatten();
        if it.any(|a| a != first) {
            return Err(ConstructError::MixedAttribution { patch: r.patch });
        }
        attrs_of.push(first);
        labels_of.push(
            r.old_tris
                .first()
                .and_then(|&t| side_labels.labels.get(t as usize).copied())
                .unwrap_or_default(),
        );
        for &t in &r.old_tris {
            if !removed.insert(t) {
                return Err(ConstructError::OverlappingBatch { tri: t });
            }
        }
    }

    let added: usize = rebuilds.iter().map(|r| r.new_tris.len()).sum();
    let mut tris = Vec::with_capacity(mesh.tris.len() - removed.len() + added);
    let mut attrs = Vec::with_capacity(tris.capacity());
    let mut labels = Vec::with_capacity(tris.capacity());
    let mut bounds = Vec::with_capacity(tris.capacity());
    for (t, tri) in mesh.tris.iter().enumerate() {
        if removed.contains(&(t as u32)) {
            continue;
        }
        tris.push(*tri);
        attrs.push(attribution.attributions[t]);
        labels.push(side_labels.labels[t]);
        bounds.push(tri_bounds.bounds[t]);
    }
    for ((r, attr), side_lbl) in rebuilds.iter().zip(attrs_of).zip(labels_of) {
        // I2e: append this rebuild's seed vertices and point its
        // `plan_verts + k` indices at the appended block. Every rebuild in
        // the batch was planned against the same pre-batch mesh (the
        // StalePlan check above), so `v >= r.plan_verts` identifies exactly
        // the seed references.
        let seed_base = mesh.verts.len() as u32;
        mesh.verts.extend_from_slice(&r.new_verts);
        if let Some(vp) = vertex_params.as_deref_mut() {
            vp.push_bare(r.new_verts.len());
        }
        for ti in 0..r.new_tris.len() {
            let mut out = r.new_tris[ti];
            let tb = r.new_tri_bounds[ti];
            if !r.new_verts.is_empty() {
                for v in &mut out {
                    if *v >= r.plan_verts {
                        *v = seed_base + (*v - r.plan_verts);
                    }
                }
            }
            tris.push(out);
            attrs.push(attr);
            labels.push(side_lbl);
            bounds.push(tb);
        }
    }
    mesh.tris = tris;
    attribution.attributions = attrs;
    side_labels.labels = labels;
    tri_bounds.bounds = bounds;
    tri_bounds.assert_lockstep(mesh.tris.len(), "apply_rebuild_batch exit");
    // F5a: the seeds, and every vertex the rebuild put on a new face, get
    // their (u, v) on the patch's face.
    if let Some(vp) = vertex_params {
        vp.settle(&mesh.verts, &mesh.tris, &attribution.attributions);
    }
    Ok(())
}

/// I5-0 — the §4.3.4 seam-density census of one ordered conic seam chain
/// (spec `yang_441_trim_cdt_construction.md` §4-I5; read-only). Measures how
/// far the mesh-inherited chain is from the paper's h/l/α acceptance
/// (`refs/text/yang2025_hybrid_boolean.txt:575-593`), and how many samples
/// the paper's own subdivision loop would insert to reach it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct ChainDensityCensus {
    /// Consecutive sample pairs measured (n−1 open, n closed).
    pub pairs: usize,
    /// Pairs failing each criterion individually (h ≥ d_p·10², l ≥ d_p·10³,
    /// α ≥ π/18) and the paper's conjunction (`fail_any` = the pairs §4.3.4
    /// would subdivide).
    pub fail_h: usize,
    pub fail_l: usize,
    pub fail_alpha: usize,
    pub fail_any: usize,
    /// Worst measurements over the chain (radians for `max_alpha`).
    pub max_h: f64,
    pub max_l: f64,
    pub max_alpha: f64,
    /// Largest scale-relative d_p seen (context for the maxima).
    pub dp_max: f64,
    /// Samples the paper's recursion would insert over the whole chain,
    /// simulated on the exact curve; `capped` when the simulation hit its
    /// depth or budget guard (the count is then a lower bound).
    pub implied_inserts: u64,
    pub capped: bool,
}

/// Budget/depth guards for the [`census_conic_seam_density`] subdivision
/// simulation — bounds work on pathological chains; `capped` reports a hit.
const I5_SIM_DEPTH_MAX: u32 = 32;
const I5_SIM_INSERT_BUDGET: u64 = 1_000_000;

/// See [`ChainDensityCensus`]. `None` when any chain vertex has no conic
/// parameter or the curve has no closed form — the caller reports the skip
/// loudly; a partial census would misreport the seam as sparse-but-healthy.
pub(crate) fn census_conic_seam_density(
    verts: &[Point3],
    chain: &[u32],
    curve: &Curve,
    closed: bool,
) -> Option<ChainDensityCensus> {
    use crate::stage4_correct::{conic_param, paper_chain_metrics, paper_chain_sample_redundant};
    let pi = std::f64::consts::PI;
    let n = chain.len();
    if n < 2 {
        return None;
    }
    // I13b: the (−π, π] delta wrap below is angle-domain — open-conic params
    // must not pass through it. Same loud `None` a missing parameter produced.
    if !crate::stage4_correct::conic_param_periodic(curve) {
        return None;
    }
    let mut out = ChainDensityCensus::default();
    let pair_count = if closed { n } else { n - 1 };
    for i in 0..pair_count {
        let (va, vb) = (chain[i], chain[(i + 1) % n]);
        let (pa, pb) = (verts[va as usize], verts[vb as usize]);
        let ta = conic_param(curve, pa)?;
        let tb = conic_param(curve, pb)?;
        if !ta.is_finite() || !tb.is_finite() {
            return None;
        }
        // Wrap the delta to (−π, π] — a seam chord subtends less than a half
        // turn (the port's standing convention, cf. `conic_param_deltas`).
        // The unwrapped interval [ta, ta+d] then contains every midpoint, so
        // the recursion below needs no further wrapping.
        let mut d = tb - ta;
        while d > pi {
            d -= 2.0 * pi;
        }
        while d <= -pi {
            d += 2.0 * pi;
        }
        let tb_unwrapped = ta + d;
        let tm = 0.5 * (ta + tb_unwrapped);
        let m = crate::geom::conic_eval(curve, tm)?;
        let mt = paper_chain_metrics(pa.as_array(), m.as_array(), pb.as_array());
        out.pairs += 1;
        if mt.h >= mt.dp * 1e2 {
            out.fail_h += 1;
        }
        if mt.l >= mt.dp * 1e3 {
            out.fail_l += 1;
        }
        if !mt.degenerate && mt.alpha >= pi / 18.0 {
            out.fail_alpha += 1;
        }
        if !paper_chain_sample_redundant(pa.as_array(), m.as_array(), pb.as_array()) {
            out.fail_any += 1;
        }
        out.max_h = out.max_h.max(mt.h);
        out.max_l = out.max_l.max(mt.l);
        out.max_alpha = out.max_alpha.max(mt.alpha);
        out.dp_max = out.dp_max.max(mt.dp);
        let mut budget = I5_SIM_INSERT_BUDGET.saturating_sub(out.implied_inserts);
        let mut capped = false;
        let ins = implied_inserts_rec(
            curve,
            ta,
            pa,
            tb_unwrapped,
            pb,
            I5_SIM_DEPTH_MAX,
            &mut budget,
            &mut capped,
        );
        out.implied_inserts = out.implied_inserts.saturating_add(ins);
        out.capped |= capped;
    }
    Some(out)
}

/// The §4.3.4 refinement of an ordered open chain on a circle or an ellipse
/// (`refs/text/yang2025_hybrid_boolean.txt:575-593`): the paper's midpoint
/// recursion between each two consecutive points, with no limit on the
/// points it inserts.
///
/// Returns `(new_points, refined)` where `refined` interleaves the existing
/// chain indices with `base + k` references into `new_points` (parameter
/// order; endpoints preserved). `new_points` is empty when the chain already
/// meets the three bounds. `None`: the curve has no periodic parameter, a
/// point has no parameter on it, or the recursion reached its depth guard
/// (32 levels, beyond any curve: `l` halves with each level).
pub(crate) fn refine_conic_chain(
    verts: &[Point3],
    chain: &[u32],
    curve: &Curve,
    base: u32,
) -> Option<(Vec<Point3>, Vec<u32>)> {
    use crate::stage4_correct::conic_param;
    let pi = std::f64::consts::PI;
    if chain.len() < 2 {
        return None;
    }
    // I13b: same angle-domain guard as `census_conic_seam_density` — the
    // wrap below and the midpoint recursion are for periodic params only.
    if !crate::stage4_correct::conic_param_periodic(curve) {
        return None;
    }
    let mut new_points: Vec<Point3> = Vec::new();
    let mut refined: Vec<u32> = Vec::with_capacity(chain.len());
    for i in 0..chain.len() - 1 {
        let (va, vb) = (chain[i], chain[i + 1]);
        let (pa, pb) = (verts[va as usize], verts[vb as usize]);
        let ta = conic_param(curve, pa)?;
        let tb = conic_param(curve, pb)?;
        if !ta.is_finite() || !tb.is_finite() {
            return None;
        }
        let mut d = tb - ta;
        while d > pi {
            d -= 2.0 * pi;
        }
        while d <= -pi {
            d += 2.0 * pi;
        }
        refined.push(va);
        let before = new_points.len() as u64;
        let mut capped = false;
        // In-order traversal: left half, midpoint, right half — so the
        // points land in `new_points` already in parameter order and the
        // chain slice for this pair is a contiguous run of ordinals.
        collect_inserts_rec(
            curve,
            ta,
            pa,
            ta + d,
            pb,
            I5_SIM_DEPTH_MAX,
            &mut capped,
            &mut new_points,
        )?;
        if capped {
            return None;
        }
        for k in before..new_points.len() as u64 {
            refined.push(base + u32::try_from(k).ok()?);
        }
    }
    refined.push(*chain.last().expect("chain len >= 2"));
    Some((new_points, refined))
}

/// In-order §4.3.4 recursion collecting the inserted points (the executable
/// twin of [`implied_inserts_rec`] — same acceptance, same guards). `None`
/// only on a failed curve evaluation.
#[allow(clippy::too_many_arguments)]
fn collect_inserts_rec(
    curve: &Curve,
    ta: f64,
    pa: Point3,
    tb: f64,
    pb: Point3,
    depth: u32,
    capped: &mut bool,
    out: &mut Vec<Point3>,
) -> Option<()> {
    let tm = 0.5 * (ta + tb);
    let m = crate::geom::conic_eval(curve, tm)?;
    if crate::stage4_correct::paper_chain_sample_redundant(
        pa.as_array(),
        m.as_array(),
        pb.as_array(),
    ) {
        return Some(());
    }
    if depth == 0 {
        *capped = true;
        return Some(());
    }
    collect_inserts_rec(curve, ta, pa, tm, m, depth - 1, capped, out)?;
    out.push(m);
    collect_inserts_rec(curve, tm, m, tb, pb, depth - 1, capped, out)?;
    Some(())
}

/// The paper's §4.3.4 recursion, simulated on the exact curve: test the
/// parameter-midpoint sample; if the pair fails h/l/α, count the insert and
/// recurse on both halves. Returns the insert count for this interval;
/// `budget`/`depth` exhaustion sets `capped` and under-counts (a lower
/// bound, reported as such).
#[allow(clippy::too_many_arguments)]
fn implied_inserts_rec(
    curve: &Curve,
    ta: f64,
    pa: Point3,
    tb: f64,
    pb: Point3,
    depth: u32,
    budget: &mut u64,
    capped: &mut bool,
) -> u64 {
    let tm = 0.5 * (ta + tb);
    let Some(m) = crate::geom::conic_eval(curve, tm) else {
        *capped = true;
        return 0;
    };
    if crate::stage4_correct::paper_chain_sample_redundant(
        pa.as_array(),
        m.as_array(),
        pb.as_array(),
    ) {
        return 0;
    }
    if depth == 0 || *budget == 0 {
        *capped = true;
        return 0;
    }
    *budget -= 1;
    let left = implied_inserts_rec(curve, ta, pa, tm, m, depth - 1, budget, capped);
    let right = implied_inserts_rec(curve, tm, m, tb, pb, depth - 1, budget, capped);
    1 + left + right
}

/// Phase 2b increment 0 (spec `yang_441_phase2b_patch_update.md` §4): the
/// §4.4.1 per-patch update CENSUS — print-only, never changes a result. For
/// every patch an intersection edge bounds, run [`rebuild_patch_planar`] (a
/// pure planner: it reads `mesh` and returns a plan) and tally its outcome,
/// plus the degenerate triangles the patch carries now (the population the
/// later §4.4.1(a) unzip and the degenerate STOP act on). Appends one line per
/// call to the file named by `YANG_441_UPDATE_CENSUS`, keyed by the worker's
/// `ASSAY_CASE` (the subprocess runner discards stderr; best effort).
#[allow(dead_code)]
pub(crate) fn update_census(
    mesh: &Mesh,
    attribution: &TriangleAttributionMap,
    a: &crate::brep::BRep,
    b: &crate::brep::BRep,
    tag: &str,
) {
    update_census_with_side_labels(mesh, attribution, None, a, b, tag);
}

pub(crate) fn update_census_with_side_labels(
    mesh: &Mesh,
    attribution: &TriangleAttributionMap,
    side_labels: Option<&crate::brep::TriangleSideLabelMap>,
    a: &crate::brep::BRep,
    b: &crate::brep::BRep,
    tag: &str,
) {
    let Some(path) = std::env::var_os("YANG_441_UPDATE_CENSUS") else {
        return;
    };
    let t0 = std::time::Instant::now(); // wasm-ok: env-gated probe (YANG_441_UPDATE_CENSUS), never set in wasm
    let adjacency = crate::stage5_topology::triangle_adjacency(mesh);
    let raw = crate::stage4_correct::merge_same_plane_patches_with_side_labels(
        crate::stage5_topology::flood_fill_patches_with_side_labels(
            mesh,
            attribution,
            side_labels,
            &adjacency,
        ),
        &adjacency,
        side_labels,
        a,
        b,
    );
    let line = match crate::stage4_correct::compute_phase_a_with_side_labels(
        mesh,
        attribution,
        side_labels,
        a,
        b,
        &crate::stage3_ssi::NO_EDGE_PROVENANCE,
    ) {
        Err(e) => format!("phase_a_err={e:?}"),
        Ok((infos, incidence, curves)) if infos.len() == raw.len() => {
            let key = |s: u32, e: u32| if s < e { (s, e) } else { (e, s) };
            let is_isect = |k: (u32, u32)| {
                curves.contains_key(&k)
                    || incidence.get(&k).is_some_and(|en| {
                        en.iter().any(|&(i, _)| i == crate::brep::InputId::A)
                            && en.iter().any(|&(i, _)| i == crate::brep::InputId::B)
                    })
            };
            let mut tally: BTreeMap<String, usize> = BTreeMap::new();
            let (mut n_isect, mut degen_patches, mut degen_tris) = (0usize, 0usize, 0usize);
            for (pi, (p, info)) in raw.iter().zip(infos.iter()).enumerate() {
                let touched = info
                    .cycles
                    .iter()
                    .flatten()
                    .any(|&(s, e)| is_isect(key(s, e)));
                if !touched {
                    continue;
                }
                n_isect += 1;
                let nd = p
                    .tri_indices
                    .iter()
                    .filter(|&&t| {
                        let tri = mesh.tris[t as usize];
                        crate::stage4_correct::tri_is_degenerate(
                            mesh.verts[tri[0] as usize].as_array(),
                            mesh.verts[tri[1] as usize].as_array(),
                            mesh.verts[tri[2] as usize].as_array(),
                        )
                    })
                    .count();
                if nd > 0 {
                    degen_patches += 1;
                    degen_tris += nd;
                }
                let patch = SplicePatch {
                    cycles: info
                        .cycles
                        .iter()
                        .map(|c| c.iter().map(|&(s, _)| s).collect())
                        .collect(),
                    tris: p.tri_indices.clone(),
                    surface: info.inherited,
                };
                let uniform = {
                    let mut it = p
                        .tri_indices
                        .iter()
                        .map(|&t| attribution.attributions[t as usize]);
                    let first = it.next().flatten();
                    first.is_some() && it.all(|x| x == first)
                };
                let kind = if !uniform {
                    "mixed_attribution".to_string()
                } else if !SurfaceChart::supports(&info.inherited) {
                    let s = format!("{:?}", info.inherited);
                    format!("unsupported_{}", s.split([' ', '{']).next().unwrap_or("?"))
                } else {
                    match rebuild_patch_planar_bounded(
                        mesh,
                        pi,
                        &patch,
                        crate::stage4_correct::stage4_chord_band(a, b),
                    ) {
                        Ok(plan) => {
                            let old: Vec<[u32; 3]> = plan
                                .old_tris
                                .iter()
                                .map(|&t| mesh.tris[t as usize])
                                .collect();
                            if plan_keeps_boundary(&old, &plan.new_tris) {
                                "ok".to_string()
                            } else {
                                "boundary_changed".to_string()
                            }
                        }
                        Err(ConstructError::Cdt { error, .. }) => format!("cdt_{error:?}"),
                        Err(e) => {
                            let s = format!("{e:?}");
                            s.split([' ', '{']).next().unwrap_or("?").to_string()
                        }
                    }
                };
                let kind = if nd > 0 {
                    format!("{kind}+degen")
                } else {
                    kind
                };
                *tally.entry(kind).or_default() += 1;
            }
            format!(
                "patches={} isect={n_isect} degen_patches={degen_patches} \
                 degen_tris={degen_tris} {tally:?}",
                raw.len()
            )
        }
        Ok((infos, ..)) => format!("correspondence_broken {} vs {}", infos.len(), raw.len()),
    };
    use std::io::Write as _;
    let case = std::env::var("ASSAY_CASE").unwrap_or_default();
    let rung = crate::stage1_tessellate::chord_refine_scale();
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(
            f,
            "{case} {tag} rung={rung} {line} ms={}",
            t0.elapsed().as_millis()
        );
    }
}

/// The §4.4.1 update's postcondition on one patch plan: the new triangles are
/// a valid triangulation in MESH indices — no triangle repeats a vertex (a band
/// chart has two copies of each seam vertex, and a triangle joining them is
/// 2π wide), no directed edge is used twice — and their directed boundary is
/// the replaced triangles' own ("maps boundary curves to boundary curves").
pub(crate) fn plan_keeps_boundary(old: &[[u32; 3]], new: &[[u32; 3]]) -> bool {
    let mut seen: BTreeSet<(u32, u32)> = BTreeSet::new();
    for t in new {
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            return false;
        }
        for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !seen.insert(e) {
                return false;
            }
        }
    }
    directed_boundary(old) == directed_boundary(new)
}

/// The directed boundary of a triangle set: each directed edge `(u, v)` with
/// multiplicity `count(u, v) − count(v, u)` where positive — the edges the
/// set exposes to its neighbours. Sorted, so two sets compare by value.
pub(crate) fn directed_boundary(tris: &[[u32; 3]]) -> Vec<(u32, u32)> {
    let mut count: BTreeMap<(u32, u32), i64> = BTreeMap::new();
    for t in tris {
        for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            *count.entry((u, v)).or_default() += 1;
            *count.entry((v, u)).or_default() -= 1;
        }
    }
    let mut out = Vec::new();
    for (&e, &c) in &count {
        for _ in 0..c.max(0) {
            out.push(e);
        }
    }
    out
}

/// Phase 2b increment 1 (spec `yang_441_phase2b_patch_update.md` §4): the
/// §4.4.1 per-patch update — every patch an intersection edge bounds is
/// re-triangulated in its surface's chart against its own cycles
/// ([`rebuild_patch_planar`]: CDT with the cycles as constraints, the
/// near-curve / redundant interior removal, the d(T) budget), written back in
/// one batch. A patch the rebuild refuses keeps its triangles (the census
/// names the refusal classes, spec §6), as does a plan whose directed
/// boundary differs from the replaced triangles' ([`directed_boundary`]).
/// Returns the number of patches rebuilt. Always on since 2026-10-16 (the
/// measuring corpus: 358C, zero moves, 14,983 patches rebuilt).
#[allow(dead_code)]
pub(crate) fn update_patches(
    mesh: &mut Mesh,
    attribution: &mut TriangleAttributionMap,
    side_labels: &mut crate::brep::TriangleSideLabelMap,
    a: &crate::brep::BRep,
    b: &crate::brep::BRep,
) -> usize {
    update_patches_ex(
        mesh,
        attribution,
        side_labels,
        a,
        b,
        false,
        &std::collections::HashSet::new(),
        None,
    )
}

type Fig11aSeedMap = BTreeMap<(u32, u32), (Vec<(u32, f64)>, [bool; 2])>;
type Fig11aSplitMap = BTreeMap<(u32, u32), (Vec<u32>, [bool; 2])>;
type Fig11aLocalPlan = (Vec<PatchRebuild>, Vec<[u32; 3]>, BTreeSet<(u32, u32)>);
type BoundarySplitJob = (u32, u32, Vec<(u32, u32)>);
type PatchPlanEntry = (Vec<PatchRebuild>, Vec<[u32; 3]>);

fn segment_param(verts: &[Point3], u: u32, v: u32, q: u32) -> Option<f64> {
    let pu = verts[u as usize].as_array();
    let pv = verts[v as usize].as_array();
    let pq = verts[q as usize].as_array();
    if pq == pu || pq == pv {
        return None;
    }
    let d = [pv[0] - pu[0], pv[1] - pu[1], pv[2] - pu[2]];
    let len2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
    if !(len2 > 0.0 && len2.is_finite()) {
        return None;
    }
    let rel = [pq[0] - pu[0], pq[1] - pu[1], pq[2] - pu[2]];
    let t = (rel[0] * d[0] + rel[1] * d[1] + rel[2] * d[2]) / len2;
    (t > 0.0 && t < 1.0 && t.is_finite()).then_some(t)
}

/// For a collinear-degenerate triangle `tri`, identify the unique edge `(lo, hi)`
/// (`lo < hi`) and opposite vertex `off` strictly inside `lo..hi` (`0 < t < 1`),
/// independent of `tri`'s cyclic vertex ordering or vertex-index numbering.
fn collinear_split_edge_and_off(verts: &[Point3], tri: [u32; 3]) -> Option<(u32, u32, u32, f64)> {
    let d2 = |u: u32, v: u32| -> f64 {
        let p = verts[u as usize].as_array();
        let q = verts[v as usize].as_array();
        (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2)
    };
    let canon_edge_pts = |u: u32, v: u32| -> (Point3, Point3) {
        let pu = verts[u as usize];
        let pv = verts[v as usize];
        if crate::stage5_seam_merge::point_cmp(pu, pv).is_le() {
            (pu, pv)
        } else {
            (pv, pu)
        }
    };
    let mut cands = [
        (tri[0], tri[1], tri[2], d2(tri[0], tri[1])),
        (tri[1], tri[2], tri[0], d2(tri[1], tri[2])),
        (tri[2], tri[0], tri[1], d2(tri[2], tri[0])),
    ];
    cands.sort_by(|a, b| {
        b.3.total_cmp(&a.3).then_with(|| {
            let (a0, a1) = canon_edge_pts(a.0, a.1);
            let (b0, b1) = canon_edge_pts(b.0, b.1);
            crate::stage5_seam_merge::point_cmp(a0, b0)
                .then_with(|| crate::stage5_seam_merge::point_cmp(a1, b1))
                .then_with(|| (a.0.min(a.1), a.0.max(a.1)).cmp(&(b.0.min(b.1), b.0.max(b.1))))
        })
    });
    for (u, v, off, _) in cands {
        let (lo, hi) = if u < v { (u, v) } else { (v, u) };
        if let Some(t) = segment_param(verts, lo, hi, off) {
            return Some((lo, hi, off, t));
        }
    }
    None
}

/// Collect Fig. 11(a) constrained-edge split chains
/// (`refs/text/yang2025_hybrid_boolean.txt:605-607`, `:546-572`, Fig. 11(a)
/// `:561-562`: "(a). We locate the constrained edge containing q (the red edge)
/// and split it using q") from relocated (`moved`-touching) collinear
/// degenerate triangles.
fn collect_fig11a_edge_splits(
    mesh: &Mesh,
    side_labels: Option<&crate::brep::TriangleSideLabelMap>,
    moved: &std::collections::HashSet<u32>,
) -> Fig11aSplitMap {
    if moved.is_empty() {
        return BTreeMap::new();
    }
    let edge_key = |u: u32, v: u32| if u < v { (u, v) } else { (v, u) };
    let tri_ops = |ti: usize| -> [bool; 2] {
        match side_labels.and_then(|sl| sl.labels.get(ti)) {
            Some(lbl) => [
                lbl.in_operand(crate::brep::InputId::A),
                lbl.in_operand(crate::brep::InputId::B),
            ],
            None => [true, true],
        }
    };
    let mut edge_ops: BTreeMap<(u32, u32), [bool; 2]> = BTreeMap::new();
    for (ti, tri) in mesh.tris.iter().enumerate() {
        let ops = tri_ops(ti);
        for (u, v) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
            if u != v {
                let e = edge_ops.entry(edge_key(u, v)).or_insert([false, false]);
                e[0] |= ops[0];
                e[1] |= ops[1];
            }
        }
    }

    let mut raw_seeds: Fig11aSeedMap = BTreeMap::new();
    for (ti, &tri) in mesh.tris.iter().enumerate() {
        if tri[0] == tri[1] || tri[1] == tri[2] || tri[2] == tri[0] {
            continue;
        }
        if !tri.iter().any(|v| moved.contains(v)) {
            continue;
        }
        let p0 = mesh.verts[tri[0] as usize].as_array();
        let p1 = mesh.verts[tri[1] as usize].as_array();
        let p2 = mesh.verts[tri[2] as usize].as_array();
        if !crate::stage4_correct::tri_is_degenerate(p0, p1, p2) {
            continue;
        }
        let Some((lo, hi, b, t)) = collinear_split_edge_and_off(&mesh.verts, tri) else {
            continue;
        };
        let e_ops = edge_ops.get(&(lo, hi)).copied().unwrap_or(tri_ops(ti));
        let entry = raw_seeds
            .entry((lo, hi))
            .or_insert_with(|| (Vec::new(), [false, false]));
        if !entry.0.iter().any(|&(v, _)| v == b) {
            entry.0.push((b, t));
        }
        entry.1[0] |= e_ops[0];
        entry.1[1] |= e_ops[1];
    }

    let mut base_chains: BTreeMap<(u32, u32), (Vec<u32>, [bool; 2])> = BTreeMap::new();
    let mut ambiguous: BTreeSet<(u32, u32)> = BTreeSet::new();
    for ((lo, hi), (mut pts, ops)) in raw_seeds {
        pts.sort_by(|x, y| {
            x.1.total_cmp(&y.1)
                .then_with(|| {
                    crate::stage5_seam_merge::point_cmp(
                        mesh.verts[x.0 as usize],
                        mesh.verts[y.0 as usize],
                    )
                })
                .then_with(|| x.0.cmp(&y.0))
        });
        // Equal parameters give no deterministic chain order — refuse so
        // `validate_relocated_triangles` turns the unresolved degenerate
        // triangle into a loud STOP.
        let tied = pts.windows(2).any(|w| {
            w[1].1 <= w[0].1
                || mesh.verts[w[0].0 as usize].as_array() == mesh.verts[w[1].0 as usize].as_array()
        });
        if tied {
            ambiguous.insert((lo, hi));
            continue;
        }
        base_chains.insert((lo, hi), (pts.into_iter().map(|(v, _)| v).collect(), ops));
    }

    // Expand nested sub-segment splits to fixpoint: each productive pass splices
    // at least one distinct sub-edge chain from `base_chains`, so DAG depth is
    // bounded by `base_chains.len()`.
    let max_expand_passes = base_chains.len().max(1);
    for _ in 0..max_expand_passes {
        let snap = base_chains.clone();
        let mut changed = false;
        let keys: Vec<(u32, u32)> = base_chains.keys().copied().collect();
        for k in keys {
            let Some((chain, mut ops)) = base_chains.get(&k).cloned() else {
                continue;
            };
            let mut full = Vec::with_capacity(chain.len() + 2);
            full.push(k.0);
            full.extend(chain.iter().copied());
            full.push(k.1);
            let mut expanded: Vec<u32> = Vec::new();
            let mut sub_ambig = false;
            for w in full.windows(2) {
                let (u, v) = (w[0], w[1]);
                let sk = edge_key(u, v);
                if ambiguous.contains(&sk) {
                    sub_ambig = true;
                    break;
                }
                if sk != k {
                    if let Some((sub, sub_ops)) = snap.get(&sk) {
                        if (ops[0] && sub_ops[0]) || (ops[1] && sub_ops[1]) {
                            if u < v {
                                expanded.extend(sub.iter().copied());
                            } else {
                                expanded.extend(sub.iter().rev().copied());
                            }
                            ops[0] |= sub_ops[0];
                            ops[1] |= sub_ops[1];
                            changed = true;
                        }
                    }
                }
                if v != k.1 {
                    expanded.push(v);
                }
            }
            if sub_ambig {
                base_chains.remove(&k);
                ambiguous.insert(k);
                continue;
            }
            if expanded != chain {
                let mut seen_v = BTreeSet::new();
                let mut prev_t = 0.0f64;
                let mut ok = true;
                for &q in &expanded {
                    if q == k.0 || q == k.1 || !seen_v.insert(q) {
                        ok = false;
                        break;
                    }
                    let Some(tq) = segment_param(&mesh.verts, k.0, k.1, q) else {
                        ok = false;
                        break;
                    };
                    if tq <= prev_t
                        || !crate::stage4_correct::tri_is_degenerate(
                            mesh.verts[k.0 as usize].as_array(),
                            mesh.verts[k.1 as usize].as_array(),
                            mesh.verts[q as usize].as_array(),
                        )
                    {
                        ok = false;
                        break;
                    }
                    prev_t = tq;
                }
                if ok {
                    base_chains.insert(k, (expanded, ops));
                } else {
                    base_chains.remove(&k);
                    ambiguous.insert(k);
                }
            }
        }
        if !changed {
            break;
        }
    }

    // Propagate ordered chains to existing mesh sub-edges sharing an operand
    // with `(lo, hi)` (e.g. mutual-quad insertion edges `(a, bh)` and `(bl, c)`
    // inside `a -> bl -> bh -> c`).
    let mut out: Fig11aSplitMap = BTreeMap::new();
    for (&(lo, hi), (chain, ops)) in &base_chains {
        let mut full = Vec::with_capacity(chain.len() + 2);
        full.push(lo);
        full.extend(chain.iter().copied());
        full.push(hi);
        for ix in 0..full.len() {
            for iy in (ix + 2)..full.len() {
                let (u, v) = (full[ix], full[iy]);
                let sk = edge_key(u, v);
                let Some(&s_ops_mesh) = edge_ops.get(&sk) else {
                    continue;
                };
                if ambiguous.contains(&sk)
                    || !((ops[0] && s_ops_mesh[0]) || (ops[1] && s_ops_mesh[1]))
                {
                    continue;
                }
                let mut sub: Vec<u32> = full[(ix + 1)..iy].to_vec();
                if u > v {
                    sub.reverse();
                }
                let valid_sub = sub.iter().all(|&q| {
                    segment_param(&mesh.verts, sk.0, sk.1, q).is_some()
                        && crate::stage4_correct::tri_is_degenerate(
                            mesh.verts[sk.0 as usize].as_array(),
                            mesh.verts[sk.1 as usize].as_array(),
                            mesh.verts[q as usize].as_array(),
                        )
                });
                if !valid_sub {
                    continue;
                }
                if let Some((prev, prev_ops)) = out.get_mut(&sk) {
                    if *prev != sub {
                        out.remove(&sk);
                        ambiguous.insert(sk);
                    } else {
                        prev_ops[0] |= s_ops_mesh[0];
                        prev_ops[1] |= s_ops_mesh[1];
                    }
                } else {
                    out.insert(sk, (sub, s_ops_mesh));
                }
            }
        }
    }
    out
}

/// A boundary chain the relocation put out of order, read as Fig. 11(a)
/// (`refs/text/yang2025_hybrid_boolean.txt:561-562`: "We locate the
/// constrained edge containing q (the red edge) and split it using q").
///
/// The mesh arrangement places an intersection point `q` on one edge of a
/// boundary chain; the relocation to the exact curve may carry it past the
/// chain's next vertex `p`, onto the edge beyond. The chain then walks
/// `q → p → b` with `q` inside `(p, b)`: out along the line and back. The
/// constrained edge that contains `q` is `(p, b)`, so that edge takes `q` as
/// its split point; [`split_cycle_with_hairpin_cancel`] then cancels
/// `q → p → q` and each holder's boundary runs `q → b`.
///
/// Read on straight chain edges only (three collinear points); a curved
/// boundary curve is not read here. Both edges must be boundary-curve edges,
/// the middle vertex unmoved and the far end of the shorter edge moved; and
/// the middle vertex must be a vertex of that one boundary curve, with no
/// third boundary edge at it (a model vertex is not `p`: a point relocated
/// past one has left its curve).
///
/// **A point relocated past two or more vertices.** The chain then walks
/// `q → p₁ → p₂ → … → pⱼ → b`, `q` inside `(pⱼ, b)` and every `p` between
/// `p₁` and `q`: the fold is at `p₁`, and the vertex inside the long edge
/// `(q, p₁)` is the unmoved `p₂`. The constrained edge that contains `q` is
/// `(pⱼ, b)` and takes `q`; the edge `(q, p₁)` contains `p₂ … pⱼ` and takes
/// them, so the walk out and back is edge for edge the same and
/// [`split_cycle_with_hairpin_cancel`] cancels all of it. Each passed vertex
/// is held to the rule of the one above: unmoved, on straight boundary-curve
/// edges, and a vertex of that one curve.
///
/// Returns, per such edge, `(p, q, seeded)`: the vertex the cancel removes
/// from the chain, the relocated point that stays, and whether the split is
/// this reading's own (false: a degenerate triangle had already seeded it).
/// With three or more passed vertices the edge `(q, p₁)` has no entry: its
/// split removes more than one vertex.
fn seed_fig11a_chain_folds<'a>(
    mesh: &Mesh,
    side_labels: Option<&crate::brep::TriangleSideLabelMap>,
    moved: &std::collections::HashSet<u32>,
    cycles: impl Iterator<Item = &'a Vec<(u32, u32)>>,
    is_isect: &dyn Fn(u32, u32) -> bool,
    splits: &mut Fig11aSplitMap,
) -> BTreeMap<(u32, u32), (u32, u32, bool)> {
    let mut out: BTreeMap<(u32, u32), (u32, u32, bool)> = BTreeMap::new();
    if moved.is_empty() {
        return out;
    }
    let p3 = |v: u32| mesh.verts[v as usize].as_array();
    let edge_key = |u: u32, v: u32| if u < v { (u, v) } else { (v, u) };
    let cycles: Vec<&Vec<(u32, u32)>> = cycles.collect();
    // Every boundary neighbour of a vertex, over all the cycles: a vertex of
    // one boundary curve has two; a third makes it a model vertex.
    let mut nbrs: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    for c in &cycles {
        for &(s, e) in c.iter() {
            nbrs.entry(s).or_default().insert(e);
            nbrs.entry(e).or_default().insert(s);
        }
    }
    let tri_ops_of = |k: (u32, u32)| -> [bool; 2] {
        let mut ops = [false, false];
        for (ti, t) in mesh.tris.iter().enumerate() {
            if t.contains(&k.0) && t.contains(&k.1) {
                match side_labels.and_then(|sl| sl.labels.get(ti)) {
                    Some(lbl) => {
                        ops[0] |= lbl.in_operand(crate::brep::InputId::A);
                        ops[1] |= lbl.in_operand(crate::brep::InputId::B);
                    }
                    None => ops = [true, true],
                }
            }
        }
        ops
    };
    for c in cycles {
        let n = c.len();
        if n < 3 {
            continue;
        }
        for i in 0..n {
            let (s, e) = c[i];
            let (e2, nx) = c[(i + 1) % n];
            if e2 != e || s == nx || moved.contains(&e) || is_isect(s, e) || is_isect(e, nx) {
                continue;
            }
            let (ps, pe, pn) = (p3(s), p3(e), p3(nx));
            if !crate::stage4_correct::tri_is_degenerate(ps, pe, pn) {
                continue;
            }
            let d1 = [pe[0] - ps[0], pe[1] - ps[1], pe[2] - ps[2]];
            let d2 = [pn[0] - pe[0], pn[1] - pe[1], pn[2] - pe[2]];
            if d1[0] * d2[0] + d1[1] * d2[1] + d1[2] * d2[2] >= 0.0 {
                continue;
            }
            let l1 = d1[0] * d1[0] + d1[1] * d1[1] + d1[2] * d1[2];
            let l2 = d2[0] * d2[0] + d2[1] * d2[1] + d2[2] * d2[2];
            // The far end of the shorter edge lies inside the longer one.
            let (q, far) = if l1 < l2 { (s, nx) } else { (nx, s) };
            let k = edge_key(e, far);
            let verdict = if l1 == l2 || (!moved.contains(&q) && !moved.contains(&far)) {
                "not-a-relocated-point"
            } else if !moved.contains(&q) {
                // The relocated point is the far end of the long edge: it
                // has passed `e` and `q`, and more of the chain beyond `q`.
                'past: {
                    if nbrs.get(&e).is_none_or(|n| n.len() != 2) {
                        break 'past "model-vertex";
                    }
                    let at = |j: isize| c[j.rem_euclid(n as isize) as usize].0;
                    let (mut j, step): (isize, isize) = if q == nx {
                        (i as isize + 2, 1)
                    } else {
                        (i as isize, -1)
                    };
                    let pfar = p3(far);
                    let mut passed: Vec<u32> = Vec::new();
                    let mut holds: Option<(u32, u32)> = None;
                    for _ in 0..n {
                        let (u, v) = (at(j), at(j + step));
                        if u == far
                            || u == e
                            || moved.contains(&u)
                            || is_isect(u, v)
                            || !crate::stage4_correct::tri_is_degenerate(p3(e), p3(u), pfar)
                            || segment_param(&mesh.verts, e, far, u).is_none()
                        {
                            break;
                        }
                        if nbrs.get(&u).is_none_or(|n| n.len() != 2) {
                            break 'past "model-vertex";
                        }
                        passed.push(u);
                        if v != far
                            && crate::stage4_correct::tri_is_degenerate(p3(u), pfar, p3(v))
                            && segment_param(&mesh.verts, u, v, far).is_some()
                        {
                            holds = Some((u, v));
                            break;
                        }
                        j += step;
                    }
                    let Some((u_last, b)) = holds else {
                        break 'past "not-inside";
                    };
                    // The two splits: `far` on the edge that contains it, the
                    // passed vertices on the long edge, in its key's order.
                    let k_holds = edge_key(u_last, b);
                    let mut on_long: Vec<(f64, u32)> = Vec::with_capacity(passed.len());
                    for &u in &passed {
                        match segment_param(&mesh.verts, k.0, k.1, u) {
                            Some(t) => on_long.push((t, u)),
                            None => break 'past "not-inside",
                        }
                    }
                    on_long.sort_by(|x, y| x.0.total_cmp(&y.0));
                    if on_long.windows(2).any(|w| w[1].0 <= w[0].0) {
                        break 'past "not-inside";
                    }
                    let long_chain: Vec<u32> = on_long.iter().map(|&(_, u)| u).collect();
                    let want = [(k_holds, vec![far]), (k, long_chain)];
                    if want
                        .iter()
                        .any(|(key, chain)| splits.get(key).is_some_and(|(c, _)| c != chain))
                    {
                        break 'past "other-split";
                    }
                    let mut seeded = false;
                    for (key, chain) in want {
                        if let std::collections::btree_map::Entry::Vacant(slot) = splits.entry(key)
                        {
                            slot.insert((chain, tri_ops_of(key)));
                            seeded = true;
                        }
                    }
                    out.entry(k_holds).or_insert((u_last, far, seeded));
                    if passed.len() == 1 {
                        out.entry(k).or_insert((e, far, seeded));
                    }
                    if seeded {
                        "seeded-past-chain"
                    } else {
                        "already-split"
                    }
                }
            } else if nbrs.get(&e).is_none_or(|n| n.len() != 2) {
                "model-vertex"
            } else if segment_param(&mesh.verts, k.0, k.1, q).is_none() {
                "not-inside"
            } else if let Some((chain, _)) = splits.get(&k) {
                if chain.as_slice() == [q] {
                    out.entry(k).or_insert((e, q, false));
                    "already-split"
                } else {
                    "other-split"
                }
            } else {
                splits.insert(k, (vec![q], tri_ops_of(k)));
                out.insert(k, (e, q, true));
                "seeded"
            };
            log_update_census(&format!(
                "CHAIN_FOLD {verdict} edge=(v{},v{}) q=v{q} p=v{e} out={:.4e} back={:.4e} \
                 p=({:.6},{:.6},{:.6})",
                k.0,
                k.1,
                l1.sqrt(),
                l2.sqrt(),
                pe[0],
                pe[1],
                pe[2],
            ));
        }
    }
    out
}

fn expand_directed_edge(
    u: u32,
    v: u32,
    patch_ops: [bool; 2],
    splits: &Fig11aSplitMap,
    used_splits: &mut BTreeSet<(u32, u32)>,
) -> Vec<(u32, u32)> {
    let key = if u < v { (u, v) } else { (v, u) };
    if let Some((chain, s_ops)) = splits.get(&key) {
        if (patch_ops[0] && s_ops[0]) || (patch_ops[1] && s_ops[1]) {
            used_splits.insert(key);
            let mut out = Vec::with_capacity(chain.len() + 1);
            let mut prev = u;
            if u < v {
                for &q in chain {
                    out.push((prev, q));
                    prev = q;
                }
            } else {
                for &q in chain.iter().rev() {
                    out.push((prev, q));
                    prev = q;
                }
            }
            out.push((prev, v));
            return out;
        }
    }
    vec![(u, v)]
}

fn split_cycle_with_hairpin_cancel(
    cycle: &[(u32, u32)],
    patch_ops: [bool; 2],
    splits: &Fig11aSplitMap,
    used_splits: &mut BTreeSet<(u32, u32)>,
) -> Vec<u32> {
    let mut edges: Vec<(u32, u32)> = Vec::new();
    for &(u, v) in cycle {
        edges.extend(expand_directed_edge(u, v, patch_ops, splits, used_splits));
    }
    loop {
        let n = edges.len();
        if n < 2 {
            break;
        }
        let mut cancel_at: Option<usize> = None;
        for i in 0..n {
            let j = (i + 1) % n;
            if edges[i].0 == edges[j].1 && edges[i].1 == edges[j].0 {
                cancel_at = Some(i);
                break;
            }
        }
        let Some(i) = cancel_at else {
            break;
        };
        if i + 1 < n {
            edges.remove(i + 1);
            edges.remove(i);
        } else {
            edges.pop();
            edges.remove(0);
        }
    }
    edges.into_iter().map(|(s, _)| s).collect()
}

fn expected_boundary_after_splits(
    old_tris: &[[u32; 3]],
    patch_ops: [bool; 2],
    splits: &Fig11aSplitMap,
) -> Vec<(u32, u32)> {
    let mut count: BTreeMap<(u32, u32), i64> = BTreeMap::new();
    let mut dummy = BTreeSet::new();
    for (u, v) in directed_boundary(old_tris) {
        for (a, b) in expand_directed_edge(u, v, patch_ops, splits, &mut dummy) {
            *count.entry((a, b)).or_default() += 1;
            *count.entry((b, a)).or_default() -= 1;
        }
    }
    let mut out = Vec::new();
    for (&e, &c) in &count {
        for _ in 0..c.max(0) {
            out.push(e);
        }
    }
    out
}

fn plan_matches_boundary(new_tris: &[[u32; 3]], want_boundary: &[(u32, u32)]) -> bool {
    let mut seen: BTreeSet<(u32, u32)> = BTreeSet::new();
    let mut seen_triples: BTreeSet<[u32; 3]> = BTreeSet::new();
    for t in new_tris {
        if t[0] == t[1] || t[1] == t[2] || t[2] == t[0] {
            return false;
        }
        let mut tr = *t;
        tr.sort_unstable();
        if !seen_triples.insert(tr) {
            return false;
        }
        for e in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
            if !seen.insert(e) {
                return false;
            }
        }
    }
    directed_boundary(new_tris) == want_boundary
}

/// The surface kind's name, for census lines.
pub(crate) fn surface_kind_name(s: &Surface) -> &'static str {
    match s {
        Surface::Plane { .. } => "Plane",
        Surface::Cylinder { .. } => "Cylinder",
        Surface::Cone { .. } => "Cone",
        Surface::Sphere { .. } => "Sphere",
        Surface::Torus { .. } => "Torus",
    }
}

/// The §4.4.1(a) unzip's local arms, KEPT ONLY for a patch the update refuses
/// with `ChordDegradation` — the d(T) budget refusal that is not the paper's
/// operation (ledger N106). Every other refusal class reaches the loud STOP.
/// Retires with N106's remediation (accept the CDT, carry d(T) as the
/// triangle's bound); measured customers R0059, P0005 (2026-10-31: both
/// CORRECT → ERROR `DegenerateTriangle` without it). Emits per-slot `PatchRebuild`s (`old_tris: vec![ti]`)
/// alongside the complete post-update patch triangle list `final_tris`.
fn local_fig11a_patch_plans(
    mesh: &Mesh,
    patch_index: usize,
    surface: Surface,
    tri_indices: &[u32],
    patch_ops: [bool; 2],
    splits: &Fig11aSplitMap,
    moved: &std::collections::HashSet<u32>,
) -> Option<Fig11aLocalPlan> {
    let is_moved_degen_tri = |t: [u32; 3]| -> bool {
        t.iter().any(|v| moved.contains(v))
            && crate::stage4_correct::tri_is_degenerate(
                mesh.verts[t[0] as usize].as_array(),
                mesh.verts[t[1] as usize].as_array(),
                mesh.verts[t[2] as usize].as_array(),
            )
    };
    let old_tris: Vec<[u32; 3]> = tri_indices
        .iter()
        .map(|&ti| mesh.tris[ti as usize])
        .collect();
    let mut used_splits = BTreeSet::new();
    for (u, v) in directed_boundary(&old_tris) {
        let _ = expand_directed_edge(u, v, patch_ops, splits, &mut used_splits);
    }
    let mut cur: Vec<(usize, [u32; 3])> = old_tris.iter().copied().enumerate().collect();

    // 1. Resolve intra-patch moved-degenerate triangles and peel boundary
    //    moved-degenerate flaps whose split edge is in `splits`.
    loop {
        let mut progressed = false;
        let mut dir_owner: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
        for (idx, &(_, t)) in cur.iter().enumerate() {
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                dir_owner.entry((u, v)).or_default().push(idx);
            }
        }
        for d_pos in 0..cur.len() {
            let (_, dt) = cur[d_pos];
            if !is_moved_degen_tri(dt) {
                continue;
            }
            let Some((a, c, b, _)) = collinear_split_edge_and_off(&mesh.verts, dt) else {
                continue;
            };
            let key_ac = (a, c);
            let dir_ac = [(dt[0], dt[1]), (dt[1], dt[2]), (dt[2], dt[0])]
                .into_iter()
                .find(|&(x, y)| (x == a && y == c) || (x == c && y == a))
                .unwrap_or((a, c));
            let opp_owners = dir_owner
                .get(&(dir_ac.1, dir_ac.0))
                .cloned()
                .unwrap_or_default();
            if opp_owners.is_empty() {
                let active = splits.get(&key_ac).is_some_and(|(_, s_ops)| {
                    (patch_ops[0] && s_ops[0]) || (patch_ops[1] && s_ops[1])
                });
                if active {
                    used_splits.insert(key_ac);
                    cur.remove(d_pos);
                    progressed = true;
                    break;
                }
            } else if opp_owners.len() == 1 {
                let n_pos = opp_owners[0];
                let (n_src, nt) = cur[n_pos];
                if !is_moved_degen_tri(nt) {
                    if let Some((c1, c2)) = crate::stage4_correct::split_tri_at_edge(nt, a, c, b) {
                        let hi = d_pos.max(n_pos);
                        let lo = d_pos.min(n_pos);
                        cur.remove(hi);
                        cur.remove(lo);
                        cur.push((n_src, c1));
                        cur.push((n_src, c2));
                        progressed = true;
                        break;
                    }
                } else if let Some((na, nc, b2, _)) = collinear_split_edge_and_off(&mesh.verts, nt)
                {
                    if (na, nc) == key_ac && b2 != b {
                        if let (Some(t1), Some(t2)) = (
                            segment_param(&mesh.verts, a, c, b),
                            segment_param(&mesh.verts, a, c, b2),
                        ) {
                            if t1 != t2
                                && mesh.verts[b as usize].as_array()
                                    != mesh.verts[b2 as usize].as_array()
                            {
                                let (bl, bh) = if t1 < t2 { (b, b2) } else { (b2, b) };
                                let split_active = |u: u32, v: u32| -> bool {
                                    let k = if u < v { (u, v) } else { (v, u) };
                                    splits.get(&k).is_some_and(|(_, s_ops)| {
                                        (patch_ops[0] && s_ops[0]) || (patch_ops[1] && s_ops[1])
                                    })
                                };
                                enum SideAction {
                                    Internal(usize, [u32; 3], [u32; 3]),
                                    BoundarySplit((u32, u32)),
                                }
                                let classify_side =
                                    |u: u32, v: u32, ins: u32| -> Option<SideAction> {
                                        let mut hits = Vec::new();
                                        for (k, &(_, kt)) in cur.iter().enumerate() {
                                            if k == d_pos || k == n_pos {
                                                continue;
                                            }
                                            if kt.contains(&u) && kt.contains(&v) {
                                                hits.push(k);
                                            }
                                        }
                                        if hits.is_empty() {
                                            if split_active(u, v) {
                                                let ek = if u < v { (u, v) } else { (v, u) };
                                                Some(SideAction::BoundarySplit(ek))
                                            } else {
                                                None
                                            }
                                        } else if hits.len() == 1
                                            && !is_moved_degen_tri(cur[hits[0]].1)
                                        {
                                            let pos = hits[0];
                                            let (s1, s2) =
                                                crate::stage4_correct::split_tri_at_edge(
                                                    cur[pos].1, u, v, ins,
                                                )?;
                                            Some(SideAction::Internal(pos, s1, s2))
                                        } else {
                                            None
                                        }
                                    };
                                if let (Some(act_h), Some(act_l)) =
                                    (classify_side(a, bh, bl), classify_side(bl, c, bh))
                                {
                                    let same_internal = matches!(
                                        (&act_h, &act_l),
                                        (SideAction::Internal(ph, _, _), SideAction::Internal(pl, _, _))
                                            if ph == pl
                                    );
                                    if !same_internal {
                                        let mut rem = vec![d_pos, n_pos];
                                        let mut add: Vec<(usize, [u32; 3])> = Vec::new();
                                        used_splits.insert(key_ac);
                                        for act in [act_h, act_l] {
                                            match act {
                                                SideAction::Internal(pos, s1, s2) => {
                                                    let src = cur[pos].0;
                                                    rem.push(pos);
                                                    add.push((src, s1));
                                                    add.push((src, s2));
                                                }
                                                SideAction::BoundarySplit(ek) => {
                                                    used_splits.insert(ek);
                                                }
                                            }
                                        }
                                        rem.sort_unstable();
                                        for &r in rem.iter().rev() {
                                            cur.remove(r);
                                        }
                                        cur.extend(add);
                                        progressed = true;
                                        break;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        if !progressed {
            break;
        }
    }

    // 2. Subdivide any remaining unsplit boundary edge `(u, v)` of `cur` that
    //    has an active split chain in `splits` (ordered by 3D endpoint coordinates
    //    so multi-edge splits on a single triangle do not depend on `u32` IDs).
    loop {
        let cur_tris: Vec<[u32; 3]> = cur.iter().map(|&(_, t)| t).collect();
        let mut bd = directed_boundary(&cur_tris);
        bd.sort_by(|&(u1, v1), &(u2, v2)| {
            crate::stage5_seam_merge::point_cmp(mesh.verts[u1 as usize], mesh.verts[u2 as usize])
                .then_with(|| {
                    crate::stage5_seam_merge::point_cmp(
                        mesh.verts[v1 as usize],
                        mesh.verts[v2 as usize],
                    )
                })
                .then_with(|| (u1, v1).cmp(&(u2, v2)))
        });
        let mut split_job: Option<BoundarySplitJob> = None;
        for (u, v) in bd {
            let exp = expand_directed_edge(u, v, patch_ops, splits, &mut used_splits);
            if exp.len() > 1 {
                split_job = Some((u, v, exp));
                break;
            }
        }
        let Some((u, v, exp)) = split_job else {
            break;
        };
        let pos = cur.iter().position(|&(_, t)| {
            [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
                .into_iter()
                .any(|e| e == (u, v))
        })?;
        let (src_slot, parent) = cur.remove(pos);
        let apex = parent.into_iter().find(|&x| x != u && x != v)?;
        if exp.iter().any(|&(s, e)| s == apex || e == apex) {
            return None;
        }
        for (s, e) in exp {
            cur.push((src_slot, [s, e, apex]));
        }
    }

    let final_tris: Vec<[u32; 3]> = cur.iter().map(|&(_, t)| t).collect();
    if final_tris == old_tris || final_tris.iter().copied().any(is_moved_degen_tri) {
        return None;
    }
    let want_bd = expected_boundary_after_splits(&old_tris, patch_ops, splits);
    if !plan_matches_boundary(&final_tris, &want_bd) {
        return None;
    }

    let mut by_slot: Vec<Vec<[u32; 3]>> = vec![Vec::new(); tri_indices.len()];
    for (slot, t) in cur {
        by_slot[slot].push(t);
    }
    let mut rebuilds = Vec::new();
    for (slot, &ti) in tri_indices.iter().enumerate() {
        if by_slot[slot].len() == 1 && by_slot[slot][0] == old_tris[slot] {
            continue;
        }
        let new_tri_bounds: Vec<f64> = by_slot[slot]
            .iter()
            .map(|t| {
                crate::brep::recompute_tri_bound_from_world(
                    surface,
                    [
                        mesh.verts[t[0] as usize],
                        mesh.verts[t[1] as usize],
                        mesh.verts[t[2] as usize],
                    ],
                )
            })
            .collect();
        rebuilds.push(PatchRebuild {
            patch: patch_index,
            old_tris: vec![ti],
            new_tris: by_slot[slot].clone(),
            new_tri_bounds,
            new_verts: Vec::new(),
            dropped: BTreeSet::new(),
            plan_verts: mesh.verts.len() as u32,
            plan_tris: mesh.tris.len() as u32,
        });
    }
    (!rebuilds.is_empty()).then_some((rebuilds, final_tris, used_splits))
}

/// Whether more than two of the triangles share an edge: triangles lapping
/// over each other (a fold).
fn has_fold(tris: &[[u32; 3]]) -> bool {
    let mut count: BTreeMap<(u32, u32), u32> = BTreeMap::new();
    for t in tris {
        for k in 0..3 {
            let (u, v) = (t[k], t[(k + 1) % 3]);
            let c = count
                .entry(if u < v { (u, v) } else { (v, u) })
                .or_default();
            *c += 1;
            if *c > 2 {
                return true;
            }
        }
    }
    false
}

pub(crate) fn log_update_census(msg: &str) {
    if let Some(path) = std::env::var_os("YANG_441_UPDATE_CENSUS") {
        use std::io::Write as _;
        let case = std::env::var("ASSAY_CASE").unwrap_or_default();
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            // One write per line: `writeln!` writes in pieces, and parallel
            // assay jobs appending to one file splice each other's lines.
            let _ = f.write_all(format!("{case} {msg}\n").as_bytes());
        }
    }
}

#[allow(clippy::too_many_arguments)]
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn update_patches_ex(
    mesh: &mut Mesh,
    attribution: &mut TriangleAttributionMap,
    side_labels: &mut crate::brep::TriangleSideLabelMap,
    a: &crate::brep::BRep,
    b: &crate::brep::BRep,
    full_arrangement: bool,
    moved: &std::collections::HashSet<u32>,
    tangential_verts: Option<&mut std::collections::BTreeSet<u32>>,
) -> usize {
    let mut dummy_bounds =
        crate::brep::TriangleErrorBoundMap::from_bounds(vec![f64::NAN; mesh.tris.len()]);
    update_patches_ex_with_bounds(
        mesh,
        attribution,
        side_labels,
        &mut dummy_bounds,
        a,
        b,
        full_arrangement,
        moved,
        tangential_verts,
        None,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn update_patches_ex_with_bounds(
    mesh: &mut Mesh,
    attribution: &mut TriangleAttributionMap,
    side_labels: &mut crate::brep::TriangleSideLabelMap,
    tri_bounds: &mut crate::brep::TriangleErrorBoundMap,
    a: &crate::brep::BRep,
    b: &crate::brep::BRep,
    full_arrangement: bool,
    moved: &std::collections::HashSet<u32>,
    tangential_verts: Option<&mut std::collections::BTreeSet<u32>>,
    vertex_params: Option<&mut crate::param_surface::carried::VertexParamMap>,
) -> usize {
    tri_bounds.assert_lockstep(mesh.tris.len(), "update_patches_ex_with_bounds");
    let sl_opt = full_arrangement.then_some(&*side_labels);
    let mut splits = collect_fig11a_edge_splits(mesh, sl_opt, moved);
    let is_moved_degen_tri = |t: [u32; 3]| -> bool {
        t.iter().any(|v| moved.contains(v))
            && crate::stage4_correct::tri_is_degenerate(
                mesh.verts[t[0] as usize].as_array(),
                mesh.verts[t[1] as usize].as_array(),
                mesh.verts[t[2] as usize].as_array(),
            )
    };
    let adjacency = crate::stage5_topology::triangle_adjacency(mesh);
    let raw = crate::stage4_correct::merge_same_plane_patches_with_side_labels(
        crate::stage5_topology::flood_fill_patches_with_side_labels(
            mesh,
            attribution,
            sl_opt,
            &adjacency,
        ),
        &adjacency,
        sl_opt,
        a,
        b,
    );
    let Ok((infos, incidence, curves)) = crate::stage4_correct::compute_phase_a_with_side_labels(
        mesh,
        attribution,
        sl_opt,
        a,
        b,
        &crate::stage3_ssi::NO_EDGE_PROVENANCE,
    ) else {
        log_update_census("DECLINED reason=phase_a_err");
        return 0;
    };
    if infos.len() != raw.len() {
        log_update_census(&format!(
            "DECLINED reason=partition_mismatch raw={} infos={}",
            raw.len(),
            infos.len()
        ));
        return 0;
    }
    let key = |s: u32, e: u32| if s < e { (s, e) } else { (e, s) };
    let is_isect = |k: (u32, u32)| {
        curves.contains_key(&k)
            || incidence.get(&k).is_some_and(|en| {
                en.iter().any(|&(i, _)| i == crate::brep::InputId::A)
                    && en.iter().any(|&(i, _)| i == crate::brep::InputId::B)
            })
    };

    let patch_ops_of = |p: &crate::stage5_topology::Patch| -> [bool; 2] {
        if full_arrangement {
            p.tri_indices
                .first()
                .and_then(|&ti| side_labels.labels.get(ti as usize))
                .map(|lbl| {
                    [
                        lbl.in_operand(crate::brep::InputId::A),
                        lbl.in_operand(crate::brep::InputId::B),
                    ]
                })
                .unwrap_or([true, true])
        } else {
            [true, true]
        }
    };

    // Fig. 11(a) on a boundary chain the relocation put out of order: the
    // constrained edge that contains a relocated point is located and split
    // there, whichever chain edge the mesh arrangement had the point on.
    let chain_folds = seed_fig11a_chain_folds(
        mesh,
        sl_opt,
        moved,
        infos.iter().flat_map(|info| info.cycles.iter()),
        &|s, e| is_isect(key(s, e)),
        &mut splits,
    );

    let n_patches = raw.len();
    let mut patch_ops_vec: Vec<[bool; 2]> = Vec::with_capacity(n_patches);
    let mut patch_old_tris: Vec<Vec<[u32; 3]>> = Vec::with_capacity(n_patches);
    let mut patch_req_splits: Vec<BTreeSet<(u32, u32)>> = vec![BTreeSet::new(); n_patches];
    for (pi, p) in raw.iter().enumerate() {
        let p_ops = patch_ops_of(p);
        let old_tris: Vec<[u32; 3]> = p
            .tri_indices
            .iter()
            .map(|&t| mesh.tris[t as usize])
            .collect();
        if !splits.is_empty() {
            for (u, v) in directed_boundary(&old_tris) {
                let _ = expand_directed_edge(u, v, p_ops, &splits, &mut patch_req_splits[pi]);
            }
        }
        patch_ops_vec.push(p_ops);
        patch_old_tris.push(old_tris);
    }

    let chord_band = crate::stage4_correct::stage4_chord_band(a, b);
    let mut patch_plans: Vec<Option<PatchPlanEntry>> = vec![None; n_patches];
    // The SplicePatch each wholesale plan was built from, so N106's
    // coincident-simplex separation can re-run it with points.
    let mut patch_splices: Vec<Option<SplicePatch>> = vec![None; n_patches];
    let mut fig11a_cdt_patches = 0usize;
    let mut fig11a_declined_patches = 0usize;
    let mut fig11a_n106_arm_patches = 0usize;
    let mut fig11a_declined_components = 0usize;
    let mut cdt_crossing_refused = 0usize;
    let mut cdt_other_refused = 0usize;
    let mut cdt_bd_refused = 0usize;
    let census_on = std::env::var_os("YANG_441_UPDATE_CENSUS").is_some();

    // Why a plan is not taken: it keeps a degenerate triangle at a relocated
    // vertex, or its boundary is not the one wanted.
    let plan_refusal = |plan: &PatchRebuild, want_bd: &[(u32, u32)]| -> Option<&'static str> {
        let pos_of = |v: u32| -> [f64; 3] {
            if v < plan.plan_verts {
                mesh.verts[v as usize].as_array()
            } else {
                plan.new_verts[(v - plan.plan_verts) as usize].as_array()
            }
        };
        let plan_has_moved_degen = !moved.is_empty()
            && plan.new_tris.iter().any(|&t| {
                t.iter().any(|&v| v < plan.plan_verts && moved.contains(&v))
                    && crate::stage4_correct::tri_is_degenerate(
                        pos_of(t[0]),
                        pos_of(t[1]),
                        pos_of(t[2]),
                    )
            });
        if plan_has_moved_degen {
            Some("plan-keeps-moved-degenerate")
        } else if !plan_matches_boundary(&plan.new_tris, want_bd) {
            Some("boundary-mismatch")
        } else {
            None
        }
    };
    // The faces of each patch the same-surface merge made of several: the
    // patches as the flood fill finds them, by the merged patch they are in.
    let mut face_parts: Option<Vec<Vec<crate::stage5_topology::Patch>>> = None;

    for (pi, (p, info)) in raw.iter().zip(infos.iter()).enumerate() {
        let p_ops = patch_ops_vec[pi];
        let old_tris = &patch_old_tris[pi];
        let has_isect = info
            .cycles
            .iter()
            .flatten()
            .any(|&(s, e)| is_isect(key(s, e)));
        let has_split_bd = !patch_req_splits[pi].is_empty();
        let has_moved_degen =
            !moved.is_empty() && old_tris.iter().copied().any(&is_moved_degen_tri);
        if !has_isect && !has_split_bd && !has_moved_degen {
            continue;
        }

        let mut split_cycles: Vec<Vec<u32>> = Vec::with_capacity(info.cycles.len());
        let mut cycles_valid_for_cdt = true;
        if has_split_bd {
            let mut used = BTreeSet::new();
            for c in &info.cycles {
                let sc = split_cycle_with_hairpin_cancel(c, p_ops, &splits, &mut used);
                if sc.is_empty() {
                    continue;
                }
                if sc.len() < 3 {
                    cycles_valid_for_cdt = false;
                    break;
                }
                split_cycles.push(sc);
            }
            patch_req_splits[pi].extend(used);
        } else {
            for c in &info.cycles {
                split_cycles.push(c.iter().map(|&(s, _)| s).collect());
            }
        }

        let uniform_attr = {
            let mut it = p
                .tri_indices
                .iter()
                .map(|&t| attribution.attributions[t as usize]);
            let first = it.next().flatten();
            first.is_some() && !it.any(|x| x != first)
        };

        let mut cdt_crossing_failed = false;
        let mut chord_degradation = false;
        // Census: why the §4.4.1 CDT did not take this patch.
        let mut refusal: String = if !cycles_valid_for_cdt {
            "split-cycle<3".into()
        } else if split_cycles.is_empty() {
            "no-cycles".into()
        } else if !uniform_attr {
            "mixed-attribution".into()
        } else {
            String::new()
        };
        if cycles_valid_for_cdt && !split_cycles.is_empty() && uniform_attr {
            let patch = SplicePatch {
                cycles: split_cycles,
                tris: p.tri_indices.clone(),
                surface: info.inherited,
            };
            match rebuild_patch_update(mesh, pi, &patch, chord_band, &BTreeSet::new()) {
                Ok(plan) => {
                    let want_bd = if has_split_bd {
                        expected_boundary_after_splits(old_tris, p_ops, &splits)
                    } else {
                        directed_boundary(old_tris)
                    };
                    if let Some(why) = plan_refusal(&plan, &want_bd) {
                        refusal = why.into();
                        cdt_bd_refused += 1;
                    } else {
                        if has_split_bd {
                            fig11a_cdt_patches += 1;
                        }
                        if std::env::var_os("YANG_REPAIR_CENSUS").is_some() && has_fold(old_tris) {
                            crate::repair_census::log("fold_whole_patch_rebuilt", 1);
                        }
                        let post_tris = plan.new_tris.clone();
                        patch_plans[pi] = Some((vec![plan], post_tris));
                        patch_splices[pi] = Some(patch.clone());
                    }
                }
                Err(ConstructError::Cdt {
                    error: CdtError::TriangulationFailed,
                    ..
                }) => {
                    refusal = "cdt-crossing".into();
                    cdt_crossing_refused += 1;
                    cdt_crossing_failed = true;
                }
                Err(e) => {
                    chord_degradation = matches!(e, ConstructError::ChordDegradation { .. });
                    let d = format!("{e:?}");
                    refusal = match &e {
                        ConstructError::ChordDegradation { old_max, new_max, .. } => format!(
                            "other:ChordDegradation budget={old_max:.3e} new={new_max:.3e} d_eps={chord_band:?}"
                        ),
                        _ => format!("other:{}", d.replace(' ', "")),
                    };
                    cdt_other_refused += 1;
                }
            }
        }
        // A patch of several input faces (`merge_same_plane_patches`). The
        // paper's update is made on the mesh of each face, which stays
        // "bijective to [its] corresponding surface"
        // (`refs/text/yang2025_hybrid_boolean.txt:559-560`): each face's part
        // is rebuilt on its own surface, and the line between two parts is a
        // constrained edge of both.
        if cycles_valid_for_cdt && !uniform_attr {
            let parts = &face_parts.get_or_insert_with(|| {
                let mut owner = vec![usize::MAX; mesh.tris.len()];
                for (qi, q) in raw.iter().enumerate() {
                    for &t in &q.tri_indices {
                        owner[t as usize] = qi;
                    }
                }
                let mut by_patch: Vec<Vec<crate::stage5_topology::Patch>> =
                    (0..n_patches).map(|_| Vec::new()).collect();
                for part in crate::stage5_topology::flood_fill_patches_with_side_labels(
                    mesh,
                    attribution,
                    sl_opt,
                    &adjacency,
                ) {
                    if let Some(qi) = part
                        .tri_indices
                        .first()
                        .map(|&t| owner[t as usize])
                        .filter(|&qi| qi != usize::MAX)
                    {
                        by_patch[qi].push(part);
                    }
                }
                by_patch
            })[pi];
            let mut rebuilds: Vec<PatchRebuild> = Vec::new();
            let mut used_all: BTreeSet<(u32, u32)> = BTreeSet::new();
            let mut gone: BTreeSet<u32> = BTreeSet::new();
            let mut why: Option<String> = None;
            for part in parts {
                let part_old: Vec<[u32; 3]> = part
                    .tri_indices
                    .iter()
                    .map(|&t| mesh.tris[t as usize])
                    .collect();
                let Ok(cycles) = crate::stage5_topology::patch_boundary_cycle(part, mesh) else {
                    why = Some("face-part-boundary".into());
                    break;
                };
                let mut used = BTreeSet::new();
                let mut part_cycles: Vec<Vec<u32>> = Vec::with_capacity(cycles.len());
                let mut short_cycle = false;
                for c in &cycles {
                    let sc = split_cycle_with_hairpin_cancel(c, p_ops, &splits, &mut used);
                    if sc.is_empty() {
                        continue;
                    }
                    if sc.len() < 3 {
                        short_cycle = true;
                        break;
                    }
                    part_cycles.push(sc);
                }
                if short_cycle {
                    why = Some("split-cycle<3".into());
                    break;
                }
                // A face is updated for what the patch is: an intersection
                // edge on its boundary, a split boundary edge, or a
                // degenerate triangle at a relocated vertex.
                let part_isect = cycles.iter().flatten().any(|&(s, e)| is_isect(key(s, e)));
                let part_degen =
                    !moved.is_empty() && part_old.iter().copied().any(&is_moved_degen_tri);
                if !part_isect && used.is_empty() && !part_degen {
                    continue;
                }
                let face = match part.attribution.input {
                    crate::brep::InputId::A => a,
                    crate::brep::InputId::B => b,
                }
                .faces()
                .get(part.attribution.face as usize);
                let Some(face) = face else {
                    why = Some("face-part-surface".into());
                    break;
                };
                if part_cycles.is_empty() {
                    why = Some("no-cycles".into());
                    break;
                }
                let part_patch = SplicePatch {
                    cycles: part_cycles,
                    tris: part.tri_indices.clone(),
                    surface: face.surface,
                };
                match rebuild_patch_update(mesh, pi, &part_patch, chord_band, &BTreeSet::new()) {
                    Ok(plan) => {
                        let want_bd = if used.is_empty() {
                            directed_boundary(&part_old)
                        } else {
                            expected_boundary_after_splits(&part_old, p_ops, &splits)
                        };
                        if let Some(w) = plan_refusal(&plan, &want_bd) {
                            why = Some(w.into());
                            cdt_bd_refused += 1;
                            break;
                        }
                        gone.extend(part.tri_indices.iter().copied());
                        rebuilds.push(plan);
                        used_all.extend(used);
                    }
                    Err(ConstructError::Cdt {
                        error: CdtError::TriangulationFailed,
                        ..
                    }) => {
                        why = Some("cdt-crossing".into());
                        cdt_crossing_refused += 1;
                        cdt_crossing_failed = true;
                        break;
                    }
                    Err(e) => {
                        why = Some(match &e {
                            ConstructError::ChordDegradation { old_max, new_max, .. } => format!(
                                "other:ChordDegradation budget={old_max:.3e} new={new_max:.3e} d_eps={chord_band:?}"
                            ),
                            _ => format!("other:{}", format!("{e:?}").replace(' ', "")),
                        });
                        cdt_other_refused += 1;
                        break;
                    }
                }
            }
            if census_on {
                log_update_census(&format!(
                    "FACE_PARTS patch={pi} surface={} faces={} rebuilt={} refusal={}",
                    surface_kind_name(&info.inherited),
                    parts.len(),
                    rebuilds.len(),
                    why.as_deref().unwrap_or("-")
                ));
            }
            match why {
                Some(w) => refusal = format!("face-part:{w}"),
                None if rebuilds.is_empty() => refusal = "face-part:none-intersected".into(),
                None => {
                    if !used_all.is_empty() {
                        fig11a_cdt_patches += 1;
                    }
                    let post_tris: Vec<[u32; 3]> = p
                        .tri_indices
                        .iter()
                        .filter(|t| !gone.contains(t))
                        .map(|&t| mesh.tris[t as usize])
                        .chain(rebuilds.iter().flat_map(|r| r.new_tris.iter().copied()))
                        .collect();
                    patch_req_splits[pi].extend(used_all);
                    patch_plans[pi] = Some((rebuilds, post_tris));
                }
            }
        }
        if census_on {
            log_update_census(&format!(
                "PATCH patch={pi} surface={} tris={} outcome={}",
                surface_kind_name(&info.inherited),
                p.tri_indices.len(),
                if patch_plans[pi].is_some() {
                    "ok"
                } else {
                    refusal.as_str()
                }
            ));
        }

        // A chain fold on a patch the update refuses on the d(T) budget
        // (N106): the vertex the cancel removed leaves by a local fan
        // rebuild, the same boundary the whole-patch CDT would have drawn.
        if patch_plans[pi].is_none() && chord_degradation && !patch_req_splits[pi].is_empty() {
            let victims: Option<Vec<(u32, u32, bool)>> = patch_req_splits[pi]
                .iter()
                .map(|k| chain_folds.get(k).copied())
                .collect();
            if let Some(victims) = victims {
                let fan_patch = SplicePatch {
                    cycles: info
                        .cycles
                        .iter()
                        .map(|c| c.iter().map(|&(s, _)| s).collect())
                        .collect(),
                    tris: p.tri_indices.clone(),
                    surface: info.inherited,
                };
                let mut rebuilds: Vec<PatchRebuild> = Vec::new();
                let mut gone: BTreeSet<u32> = BTreeSet::new();
                // The fans' new vertices, each fan's numbered after those
                // of the fans before it.
                let mut fan_new_verts: Vec<Point3> = Vec::new();
                let plan_verts = mesh.verts.len() as u32;
                let mut ok = true;
                for (victim, survivor, _) in victims {
                    match rebuild_merge_fan(mesh, pi, &fan_patch, victim, survivor, true) {
                        Ok(mut r) if r.old_tris.iter().all(|&t| gone.insert(t)) => {
                            let off = fan_new_verts.len() as u32;
                            for v in r.new_tris.iter_mut().flatten() {
                                if *v >= plan_verts {
                                    *v += off;
                                }
                            }
                            fan_new_verts.append(&mut r.new_verts);
                            rebuilds.push(r)
                        }
                        _ => {
                            ok = false;
                            break;
                        }
                    }
                }
                let final_tris: Vec<[u32; 3]> = p
                    .tri_indices
                    .iter()
                    .filter(|t| !gone.contains(t))
                    .map(|&t| mesh.tris[t as usize])
                    .chain(rebuilds.iter().flat_map(|r| r.new_tris.iter().copied()))
                    .collect();
                let want_bd = expected_boundary_after_splits(old_tris, p_ops, &splits);
                let fits = ok && plan_matches_boundary(&final_tris, &want_bd);
                log_update_census(&format!(
                    "CHAIN_FOLD_FAN patch={pi} surface={} fans={} applied={fits}",
                    surface_kind_name(&info.inherited),
                    rebuilds.len()
                ));
                if fits {
                    // One plan for the whole patch (the triangles outside
                    // the fans carried over with their bounds), so the
                    // component check below reads the complete result.
                    let new_tri_bounds: Vec<f64> = p
                        .tri_indices
                        .iter()
                        .filter(|t| !gone.contains(t))
                        .map(|&t| tri_bounds.bounds[t as usize])
                        .chain(
                            rebuilds
                                .iter()
                                .flat_map(|r| r.new_tri_bounds.iter().copied()),
                        )
                        .collect();
                    let whole = PatchRebuild {
                        patch: pi,
                        old_tris: p.tri_indices.clone(),
                        new_tris: final_tris.clone(),
                        new_tri_bounds,
                        new_verts: fan_new_verts,
                        dropped: rebuilds
                            .iter()
                            .flat_map(|r| r.dropped.iter().copied())
                            .collect(),
                        plan_verts,
                        plan_tris: mesh.tris.len() as u32,
                    };
                    patch_plans[pi] = Some((vec![whole], final_tris));
                }
            }
        }

        // A fold on a patch the update did not rebuild stays as it is: the
        // triangles lapping over each other reach the §4.4.3 gate and the
        // emitted-loop check, loud STOPs the §4.5.2 loop refines (there is
        // no rebuild of a part of a patch). Counted for the census.
        if patch_plans[pi].is_none()
            && std::env::var_os("YANG_REPAIR_CENSUS").is_some()
            && has_fold(old_tris)
        {
            crate::repair_census::log("fold_left_on_unrebuilt_patch", 1);
        }

        // A Fig. 11(a) patch the update could not rebuild keeps its triangles:
        // its moved degenerate triangle reaches `validate_relocated_triangles`,
        // a loud STOP the §4.5.2 loop refines (there is no local repair arm).
        // (Not for a chain fold of this reading's own: splitting the long
        // edge under the triangles that still hold the removed vertex would
        // fold the fan over itself.)
        let own_chain_fold = patch_req_splits[pi]
            .iter()
            .any(|k| chain_folds.get(k).is_some_and(|&(_, _, seeded)| seeded));
        if patch_plans[pi].is_none()
            && (has_split_bd || has_moved_degen)
            && chord_degradation
            && !own_chain_fold
        {
            if let Some((rebuilds, final_tris, used)) = local_fig11a_patch_plans(
                mesh,
                pi,
                info.inherited,
                &p.tri_indices,
                p_ops,
                &splits,
                moved,
            ) {
                fig11a_n106_arm_patches += 1;
                log_update_census(&format!(
                    "FIG11A_N106_ARM patch={pi} surface={} tris={}",
                    surface_kind_name(&info.inherited),
                    p.tri_indices.len()
                ));
                patch_req_splits[pi].extend(used);
                patch_plans[pi] = Some((rebuilds, final_tris));
            }
        }
        if patch_plans[pi].is_none() && (has_split_bd || has_moved_degen) {
            fig11a_declined_patches += 1;
            log_update_census(&format!(
                "FIG11A_DECLINED patch={pi} surface={} split_bd={has_split_bd} moved_degen={has_moved_degen} tris={} refusal={refusal}",
                surface_kind_name(&info.inherited),
                p.tri_indices.len()
            ));
        }

        if patch_plans[pi].is_none() && cdt_crossing_failed {
            let on_curve: Vec<u32> = info
                .cycles
                .iter()
                .flatten()
                .filter(|&&(s, e)| is_isect(key(s, e)))
                .flat_map(|&(s, e)| [s, e])
                .collect();
            let faces = crate::boolean::failures::faces_at_vertices(
                mesh,
                &attribution.attributions,
                &on_curve,
            );
            if !faces.is_empty() {
                crate::boolean::failures::record(crate::boolean::failures::FailureSite {
                    trigger: crate::boolean::failures::FailureTrigger::IllegalIntersection,
                    faces,
                    detail: format!(
                        "§4.4.1 update refused patch {pi}: its cycles cross in the {:?} chart",
                        info.inherited
                    )
                    .chars()
                    .take(160)
                    .collect(),
                });
            }
        }
    }

    // Partition patches into independent patches (`patch_req_splits[pi]` empty)
    // and Fig. 11(a) split-coupled components so boundary-edge splits apply
    // conformally across all sharing patches or decline atomically (leaving any
    // unresolved degenerate relocated triangle for `validate_relocated_triangles`
    // to raise as a loud typed STOP).
    let mut plans: Vec<PatchRebuild> = Vec::new();
    let mut applied_split_keys: BTreeSet<(u32, u32)> = BTreeSet::new();

    for (req, plan_opt) in patch_req_splits.iter().zip(patch_plans.iter()) {
        if req.is_empty() {
            if let Some((rebuilds, _)) = plan_opt {
                plans.extend(rebuilds.iter().cloned());
            }
        }
    }

    let mut key_to_patches: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
    for (pi, req) in patch_req_splits.iter().enumerate() {
        for &k in req {
            key_to_patches.entry(k).or_default().push(pi);
        }
    }
    let mut visited_patch = vec![false; n_patches];
    for start_pi in 0..n_patches {
        if patch_req_splits[start_pi].is_empty() || visited_patch[start_pi] {
            continue;
        }
        let mut comp_patches: Vec<usize> = Vec::new();
        let mut comp_keys: BTreeSet<(u32, u32)> = BTreeSet::new();
        let mut queue = std::collections::VecDeque::from([start_pi]);
        visited_patch[start_pi] = true;
        while let Some(u_pi) = queue.pop_front() {
            comp_patches.push(u_pi);
            for &k in &patch_req_splits[u_pi] {
                if comp_keys.insert(k) {
                    if let Some(nbrs) = key_to_patches.get(&k) {
                        for &v_pi in nbrs {
                            if !visited_patch[v_pi] {
                                visited_patch[v_pi] = true;
                                queue.push_back(v_pi);
                            }
                        }
                    }
                }
            }
        }
        comp_patches.sort_unstable();
        if comp_patches.iter().any(|&pi| patch_plans[pi].is_none()) {
            fig11a_declined_components += 1;
            continue;
        }

        let sorted_triple = |t: [u32; 3]| -> [u32; 3] {
            let mut s = t;
            s.sort_unstable();
            s
        };
        let remap_seed_tri = |r: &PatchRebuild, seed_base: u32, mut t: [u32; 3]| -> [u32; 3] {
            if !r.new_verts.is_empty() {
                for v in &mut t {
                    if *v >= r.plan_verts {
                        *v = seed_base + (*v - r.plan_verts);
                    }
                }
            }
            t
        };
        let comp_valid = if !full_arrangement {
            let mut old_g: Vec<[u32; 3]> = Vec::new();
            let mut post_g: Vec<[u32; 3]> = Vec::new();
            let mut new_triples: BTreeSet<[u32; 3]> = BTreeSet::new();
            let mut dup_triple = false;
            let mut comp_seed_base = mesh.verts.len() as u32;
            for &pi in &comp_patches {
                old_g.extend(patch_old_tris[pi].iter().copied());
                let (rebuilds, _) = patch_plans[pi].as_ref().expect("checked Some");
                for r in rebuilds {
                    for &raw_nt in &r.new_tris {
                        let nt = remap_seed_tri(r, comp_seed_base, raw_nt);
                        post_g.push(nt);
                        if !new_triples.insert(sorted_triple(nt)) {
                            dup_triple = true;
                        }
                    }
                    comp_seed_base += r.new_verts.len() as u32;
                }
            }
            !dup_triple && plan_matches_boundary(&post_g, &directed_boundary(&old_g))
        } else {
            let mut ok = true;
            for op in [crate::brep::InputId::A, crate::brep::InputId::B] {
                let mut old_g_op: Vec<[u32; 3]> = Vec::new();
                let mut post_g_op: Vec<[u32; 3]> = Vec::new();
                let mut old_triple_counts: BTreeMap<[u32; 3], usize> = BTreeMap::new();
                let mut post_triple_counts: BTreeMap<[u32; 3], usize> = BTreeMap::new();
                let mut comp_seed_base = mesh.verts.len() as u32;
                for &pi in &comp_patches {
                    let lbl = raw[pi]
                        .tri_indices
                        .first()
                        .and_then(|&ti| side_labels.labels.get(ti as usize))
                        .copied()
                        .unwrap_or_default();
                    let (rebuilds, _) = patch_plans[pi].as_ref().expect("checked Some");
                    if !lbl.in_operand(op) {
                        for r in rebuilds {
                            comp_seed_base += r.new_verts.len() as u32;
                        }
                        continue;
                    }
                    let rev = lbl.operand_winding_reversed(op);
                    let orient_op = |mut t: [u32; 3]| -> [u32; 3] {
                        if rev {
                            t.swap(1, 2);
                        }
                        t
                    };
                    for &ot in &patch_old_tris[pi] {
                        old_g_op.push(orient_op(ot));
                        *old_triple_counts.entry(sorted_triple(ot)).or_default() += 1;
                    }
                    for r in rebuilds {
                        for &raw_pt in &r.new_tris {
                            let pt = remap_seed_tri(r, comp_seed_base, raw_pt);
                            post_g_op.push(orient_op(pt));
                            *post_triple_counts.entry(sorted_triple(pt)).or_default() += 1;
                        }
                        comp_seed_base += r.new_verts.len() as u32;
                    }
                }
                let minted_fold = post_triple_counts.iter().any(|(tr, &cnt)| {
                    cnt > 1 && cnt > old_triple_counts.get(tr).copied().unwrap_or(0)
                });
                if minted_fold || directed_boundary(&old_g_op) != directed_boundary(&post_g_op) {
                    ok = false;
                    break;
                }
            }
            ok
        };
        if !comp_valid {
            fig11a_declined_components += 1;
            continue;
        }
        for &pi in &comp_patches {
            let (rebuilds, _) = patch_plans[pi].as_ref().expect("checked Some");
            plans.extend(rebuilds.iter().cloned());
        }
        applied_split_keys.extend(comp_keys);
    }

    // N106 increment 2: an update chord the other operand already holds.
    let separable: Vec<Option<SeparablePatch>> = (0..n_patches)
        .map(|pi| {
            if !patch_req_splits[pi].is_empty() {
                return None;
            }
            patch_splices[pi]
                .clone()
                .map(|sp| (sp, directed_boundary(&patch_old_tris[pi])))
        })
        .collect();
    separate_coincident_simplices(mesh, attribution, &mut plans, &separable, chord_band);

    if plans.is_empty() {
        log_update_census(&format!(
            "APPLIED patches=0 of_plans=0 batch_err=false fig11a_seeds={} fig11a_cdt={fig11a_cdt_patches} fig11a_declined={fig11a_declined_patches} fig11a_n106_arm={fig11a_n106_arm_patches} fig11a_declined_comp={fig11a_declined_components} cdt_crossing={cdt_crossing_refused} cdt_other={cdt_other_refused} cdt_bd={cdt_bd_refused}",
            splits.len()
        ));
        return 0;
    }
    let mut batch_err = false;
    let n = match apply_rebuild_batch(
        mesh,
        attribution,
        side_labels,
        tri_bounds,
        &plans,
        vertex_params,
    ) {
        Ok(()) => plans.len(),
        Err(_) => {
            batch_err = true;
            0
        }
    };
    if n > 0 {
        if let Some(tv) = tangential_verts {
            for k in applied_split_keys {
                if tv.contains(&k.0) && tv.contains(&k.1) {
                    if let Some((chain, _)) = splits.get(&k) {
                        for &q in chain {
                            tv.insert(q);
                        }
                    }
                }
            }
        }
    }
    log_update_census(&format!(
        "APPLIED patches={n} of_plans={} batch_err={batch_err} fig11a_seeds={} fig11a_cdt={fig11a_cdt_patches} fig11a_declined={fig11a_declined_patches} fig11a_n106_arm={fig11a_n106_arm_patches} fig11a_declined_comp={fig11a_declined_components} cdt_crossing={cdt_crossing_refused} cdt_other={cdt_other_refused} cdt_bd={cdt_bd_refused}",
        plans.len(),
        splits.len()
    ));
    tri_bounds.assert_lockstep(mesh.tris.len(), "update_patches_ex_with_bounds exit");
    n
}

/// N106 increment 2 — an update chord the other operand already holds.
///
/// Yang §4.4.1 sets r_A = r_B = r for every intersection point
/// (`refs/text/yang2025_hybrid_boolean.txt:550-554`), so the two operands'
/// meshes share the curve's vertices by index. A patch CDT whose only
/// vertices there are curve vertices can then draw the very simplex the
/// other operand's mesh holds: a triangle (F0058, R0046, R0063: both patches
/// close a corner with the same ear; C0052, C0054, P0057, F0060) or an edge
/// (C0103: the chart-straight chord of a boundary-only cylinder patch lifts
/// onto the box edge). The two surfaces are apart there by the triangle's own
/// d(T), but the meshes coincide, and nothing downstream can tell them apart
/// — N41's membrane cancel deletes a coincident pair, an edge in four
/// triangles is a double cover. Where a curved patch's new triangle cannot
/// carry its surface this way, the paper's remedy for a loop with no surface
/// sample applies (Fig. 11(c), "we insert a point to ensure that the
/// topology of the trimmed mesh patch aligns with the trimmed surface",
/// `:564-566`): the surface point at the coincident triangle's chart
/// centroid, or the coincident edge's chart midpoint, is inserted and the
/// patch re-triangulated. Owner-signed 2026-11-06 (N106).
///
/// The test is exact and tolerance-free: a sorted vertex triple (or vertex
/// pair, for an edge interior to the patch) present in the other operand's
/// post-update mesh. Only a curved patch (some coincident triangle with
/// d(T) > 0) inserts — a point on a plane stays on the plane. Rounds repeat
/// until no coincidence remains or [`SEPARATE_ROUNDS`]; a re-plan the
/// rebuild refuses, or whose boundary changed, keeps the previous plan and
/// the coincidence is left to the loud consumers downstream.
fn separate_coincident_simplices(
    mesh: &Mesh,
    attribution: &TriangleAttributionMap,
    plans: &mut [PatchRebuild],
    separable: &[Option<SeparablePatch>],
    chord_band: Option<f64>,
) {
    use crate::brep::InputId;
    let op_of = |t: u32| -> Option<InputId> {
        attribution
            .attributions
            .get(t as usize)
            .copied()
            .flatten()
            .map(|a| a.input)
    };
    let sorted = |mut t: [u32; 3]| {
        t.sort_unstable();
        t
    };
    let ekey = |u: u32, v: u32| if u < v { (u, v) } else { (v, u) };
    let mut seeds: BTreeMap<usize, Vec<Point2>> = BTreeMap::new();
    let mut frozen: BTreeSet<usize> = BTreeSet::new();
    for round in 0..SEPARATE_ROUNDS {
        // The post-update mesh, per operand: untouched triangles plus every
        // plan's new ones (a seed vertex is private to its plan, so a
        // triangle using one coincides with nothing).
        let replaced: BTreeSet<u32> = plans
            .iter()
            .flat_map(|r| r.old_tris.iter().copied())
            .collect();
        let mut tri_set: [BTreeSet<[u32; 3]>; 2] = [BTreeSet::new(), BTreeSet::new()];
        let mut edge_set: [BTreeSet<(u32, u32)>; 2] = [BTreeSet::new(), BTreeSet::new()];
        let slot = |op: InputId| usize::from(op == InputId::B);
        let mut add = |op: InputId, t: [u32; 3]| {
            tri_set[slot(op)].insert(sorted(t));
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                edge_set[slot(op)].insert(ekey(u, v));
            }
        };
        for (ti, &t) in mesh.tris.iter().enumerate() {
            if replaced.contains(&(ti as u32)) {
                continue;
            }
            if let Some(op) = op_of(ti as u32) {
                add(op, t);
            }
        }
        for r in plans.iter() {
            let Some(op) = r.old_tris.first().and_then(|&t| op_of(t)) else {
                continue;
            };
            for &t in &r.new_tris {
                if t.iter().all(|&v| v < r.plan_verts) {
                    add(op, t);
                }
            }
        }

        let mut work: Vec<(usize, CoincidentSplit)> = Vec::new();
        for (k, r) in plans.iter().enumerate() {
            if frozen.contains(&r.patch) {
                continue;
            }
            let Some(Some((sp, _))) = separable.get(r.patch) else {
                continue;
            };
            if sp.surface.is_affine() {
                continue;
            }
            let Some(op) = r.old_tris.first().and_then(|&t| op_of(t)) else {
                continue;
            };
            let other = 1 - slot(op);
            let mut split = CoincidentSplit {
                prior: seeds.get(&r.patch).cloned().unwrap_or_default(),
                ..Default::default()
            };
            let mut forced_tri = vec![false; r.new_tris.len()];
            for (i, &t) in r.new_tris.iter().enumerate() {
                let curved = r.new_tri_bounds.get(i).is_some_and(|&d| d > 0.0);
                if curved
                    && t.iter().all(|&v| v < r.plan_verts)
                    && tri_set[other].contains(&sorted(t))
                {
                    forced_tri[i] = true;
                    split.tris.push(t);
                }
            }
            let mut uses: BTreeMap<(u32, u32), Vec<usize>> = BTreeMap::new();
            for (i, &t) in r.new_tris.iter().enumerate() {
                for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                    uses.entry(ekey(u, v)).or_default().push(i);
                }
            }
            for (&(u, v), at) in &uses {
                let interior = at.len() == 2;
                let curved = at
                    .iter()
                    .any(|&i| r.new_tri_bounds.get(i).is_some_and(|&d| d > 0.0));
                if interior
                    && curved
                    && u < r.plan_verts
                    && v < r.plan_verts
                    && !at.iter().any(|&i| forced_tri[i])
                    && edge_set[other].contains(&(u, v))
                {
                    split.edges.push((u, v));
                }
            }
            if !split.tris.is_empty() || !split.edges.is_empty() {
                work.push((k, split));
            }
        }
        if work.is_empty() {
            return;
        }
        for (k, split) in work {
            let pi = plans[k].patch;
            let Some(Some((sp, want_bd))) = separable.get(pi) else {
                continue;
            };
            let mut used = Vec::new();
            match rebuild_patch_domain_separating(mesh, pi, sp, chord_band, &split, &mut used) {
                Ok(plan) if plan_matches_boundary(&plan.new_tris, want_bd) => {
                    log_update_census(&format!(
                        "SEPARATED round={round} patch={pi} tris={} edges={} points={}",
                        split.tris.len(),
                        split.edges.len(),
                        used.len()
                    ));
                    seeds.insert(pi, used);
                    plans[k] = plan;
                }
                other => {
                    log_update_census(&format!(
                        "SEPARATE_REFUSED round={round} patch={pi} tris={} edges={} why={}",
                        split.tris.len(),
                        split.edges.len(),
                        match other {
                            Ok(_) => "boundary-mismatch".to_string(),
                            Err(e) => format!("{e:?}").replace(' ', ""),
                        }
                    ));
                    frozen.insert(pi);
                }
            }
        }
    }
}

/// A wholesale-plan patch [`separate_coincident_simplices`] may re-plan: the
/// SplicePatch it was built from and its old directed boundary.
type SeparablePatch = (SplicePatch, Vec<(u32, u32)>);

/// Rounds of [`separate_coincident_simplices`]: a re-plan can draw a new
/// coincident simplex elsewhere in the patch, so the check repeats; each
/// round adds at least one point per remaining coincidence.
const SEPARATE_ROUNDS: usize = 8;

#[cfg(test)]
mod tests {

    // Phase 2b: the §4.4.1 update's boundary postcondition reads the
    // directed boundary of a triangle set, multiplicity-aware.
    // Phase 2b: a closed cylinder BAND rebuilds through the cut-open chart,
    // and is oriented by its boundary — its area vector sums to zero around
    // the axis, so the area-vector rule cannot orient it (the F0067 flip).
    #[test]
    fn a_closed_band_rebuilds_with_its_boundary_unchanged() {
        let n = 8u32;
        let mut verts = Vec::new();
        for z in [0.0, 0.3] {
            for i in 0..n {
                let t = std::f64::consts::TAU * i as f64 / n as f64;
                verts.push(Point3::new(t.cos(), t.sin(), z));
            }
        }
        let (b, t) = (|i: u32| i % n, |i: u32| n + i % n);
        let mut tris = Vec::new();
        for i in 0..n {
            tris.push([b(i), b(i + 1), t(i + 1)]);
            tris.push([b(i), t(i + 1), t(i)]);
        }
        let mesh = Mesh::new(verts, tris.clone());
        let patch = SplicePatch {
            cycles: vec![(0..n).collect(), (n..2 * n).rev().collect()],
            tris: (0..tris.len() as u32).collect(),
            surface: Surface::Cylinder {
                axis_point: Point3::new(0.0, 0.0, 0.0),
                axis_dir: cad_primitives::Vector3::new(0.0, 0.0, 1.0),
                radius: 1.0,
            },
        };
        let plan = rebuild_patch_planar(&mesh, 0, &patch).expect("a band rebuilds");
        assert!(
            plan_keeps_boundary(&tris, &plan.new_tris),
            "the rebuilt band keeps its directed boundary (orientation from the boundary)"
        );
    }

    fn unit_cylinder() -> Surface {
        Surface::Cylinder {
            axis_point: Point3::new(0.0, 0.0, 0.0),
            axis_dir: cad_primitives::Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        }
    }

    fn on_cyl(theta: f64, z: f64) -> Point3 {
        Point3::new(theta.cos(), theta.sin(), z)
    }

    fn a_b_attribution(ops: &[crate::brep::InputId]) -> TriangleAttributionMap {
        TriangleAttributionMap {
            attributions: ops
                .iter()
                .map(|&input| Some(crate::brep::TriangleAttribution { input, face: 0 }))
                .collect(),
        }
    }

    // N106 increment 2: a curved patch whose update CDT draws the triangle
    // the other operand already holds gets the surface point at that
    // triangle's chart centroid; the coincidence is gone and the patch keeps
    // its boundary.
    #[test]
    fn a_coincident_cross_operand_triangle_gets_its_surface_centroid() {
        use crate::brep::InputId;
        let verts = vec![on_cyl(0.0, 0.0), on_cyl(1.0, 0.0), on_cyl(0.5, 1.0)];
        let mesh = Mesh::new(verts, vec![[0, 1, 2], [0, 2, 1]]);
        let attribution = a_b_attribution(&[InputId::A, InputId::B]);
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2]],
            tris: vec![0],
            surface: unit_cylinder(),
        };
        let plan = rebuild_patch_planar(&mesh, 0, &patch).expect("the patch rebuilds");
        assert_eq!(
            plan.new_tris.len(),
            1,
            "a boundary-only triangle is its own CDT"
        );
        let want_bd = directed_boundary(&[mesh.tris[0]]);
        let mut plans = vec![plan];
        let separable = vec![Some((patch, want_bd.clone()))];
        separate_coincident_simplices(&mesh, &attribution, &mut plans, &separable, None);
        let r = &plans[0];
        assert_eq!(r.new_verts.len(), 1, "one point for the one coincidence");
        let c = r.new_verts[0];
        let (rho, theta) = (c.x().hypot(c.y()), c.y().atan2(c.x()));
        assert!(
            (rho - 1.0).abs() < 1e-12,
            "the point is on the cylinder: r = {rho}"
        );
        assert!((theta - 0.5).abs() < 1e-12 && (c.z() - 1.0 / 3.0).abs() < 1e-12);
        assert_eq!(r.new_tris.len(), 3);
        assert!(!r.new_tris.iter().any(|t| {
            let mut s = *t;
            s.sort_unstable();
            s == [0, 1, 2]
        }));
        assert!(plan_matches_boundary(&r.new_tris, &want_bd));
    }

    // C0103's form: the update CDT's interior chord is an edge of the other
    // operand's mesh. The chord gets the surface point at its chart
    // midpoint, and no triangle of the patch uses the chord any more.
    #[test]
    fn a_coincident_cross_operand_edge_gets_its_surface_midpoint() {
        use crate::brep::InputId;
        let verts = vec![
            on_cyl(0.0, 0.0),
            on_cyl(1.0, 0.0),
            on_cyl(1.0, 1.0),
            on_cyl(0.0, 1.0),
            Point3::new(0.0, 0.0, 0.5),
        ];
        let quad = vec![[0, 1, 2], [0, 2, 3]];
        let mesh0 = Mesh::new(verts.clone(), quad.clone());
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3]],
            tris: vec![0, 1],
            surface: unit_cylinder(),
        };
        let first = rebuild_patch_planar(&mesh0, 0, &patch).expect("the patch rebuilds");
        let mut uses: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for t in &first.new_tris {
            for (u, v) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *uses.entry((u.min(v), u.max(v))).or_default() += 1;
            }
        }
        let (&(u, v), _) = uses.iter().find(|(_, &n)| n == 2).expect("one diagonal");
        // B holds the diagonal as an edge of one of its triangles.
        let mut tris = quad;
        tris.push([u, v, 4]);
        let mesh = Mesh::new(verts, tris);
        let attribution = a_b_attribution(&[InputId::A, InputId::A, InputId::B]);
        let want_bd = directed_boundary(&mesh.tris[..2]);
        let mut plans = vec![rebuild_patch_planar(&mesh, 0, &patch).expect("rebuilds")];
        let separable = vec![Some((patch, want_bd.clone()))];
        separate_coincident_simplices(&mesh, &attribution, &mut plans, &separable, None);
        let r = &plans[0];
        assert_eq!(r.new_verts.len(), 1);
        let c = r.new_verts[0];
        assert!((c.x().hypot(c.y()) - 1.0).abs() < 1e-12, "on the cylinder");
        assert!(!r.new_tris.iter().any(|t| {
            [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])]
                .iter()
                .any(|&(a, b)| (a.min(b), a.max(b)) == (u, v))
        }));
        assert!(plan_matches_boundary(&r.new_tris, &want_bd));
    }

    // A planar patch never inserts: a point on a plane stays on the plane,
    // so the coincidence is not the patch's to separate.
    #[test]
    fn a_planar_patch_is_not_separated() {
        use crate::brep::InputId;
        let verts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let mesh = Mesh::new(verts, vec![[0, 1, 2], [0, 2, 1]]);
        let attribution = a_b_attribution(&[InputId::A, InputId::B]);
        let patch = plane_patch(vec![vec![0, 1, 2]], vec![0]);
        let mut plans = vec![rebuild_patch_planar(&mesh, 0, &patch).expect("rebuilds")];
        let before = plans.clone();
        let separable = vec![Some((patch, directed_boundary(&[mesh.tris[0]])))];
        separate_coincident_simplices(&mesh, &attribution, &mut plans, &separable, None);
        assert_eq!(plans, before);
    }

    #[test]
    fn directed_boundary_of_a_fan_and_its_retriangulation() {
        // A square 0-1-2-3 split two ways: same boundary.
        let a = [[0, 1, 2], [0, 2, 3]];
        let b = [[0, 1, 3], [1, 2, 3]];
        assert_eq!(directed_boundary(&a), vec![(0, 1), (1, 2), (2, 3), (3, 0)]);
        assert_eq!(directed_boundary(&a), directed_boundary(&b));
        // A T-junction: vertex 4 on edge 1-2 used by the new set only — the
        // boundary changed, the neighbour across 1-2 would no longer pair.
        let c = [[0, 1, 4], [0, 4, 2], [0, 2, 3]];
        assert_ne!(directed_boundary(&a), directed_boundary(&c));
        // Flipped orientation is a different boundary.
        let d = [[0, 2, 1], [0, 3, 2]];
        assert_ne!(directed_boundary(&a), directed_boundary(&d));
        // The plan postcondition: a valid retriangulation passes; a triangle
        // repeating a vertex (two chart copies of one seam vertex) or a
        // directed edge used twice fails although the boundary multiset
        // matches.
        assert!(plan_keeps_boundary(&a, &b));
        assert!(!plan_keeps_boundary(&a, &[[0, 1, 2], [0, 2, 3], [0, 0, 2]]));
        assert!(!plan_keeps_boundary(
            &a,
            &[[0, 1, 2], [0, 2, 3], [0, 2, 4], [4, 2, 0]]
        ));
    }
    use super::*;
    use crate::geom::Surface;
    use cad_primitives::{Point3, Vector3};

    fn plane_patch(cycles: Vec<Vec<u32>>, tris: Vec<u32>) -> SplicePatch {
        SplicePatch {
            cycles,
            tris,
            surface: Surface::Plane {
                normal: Vector3::new(0.0, 0.0, 1.0),
                d: 0.0,
            },
        }
    }

    #[test]
    fn seam_groups_pairs_edges_by_curve() {
        let a = plane_patch(vec![vec![0, 1, 2, 3]], vec![0]);
        let b = plane_patch(vec![vec![1, 0, 4, 5]], vec![1]);
        let mut curves = BTreeMap::new();
        curves.insert((0u32, 1u32), Curve::LineSegment);
        let gs = seam_groups(&[a, b], &curves);
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].owners, vec![0, 1]);
        assert_eq!(gs[0].edges.len(), 1);
        assert!(matches!(gs[0].curve, Curve::LineSegment));
    }

    #[test]
    fn seam_groups_groups_four_patch_full_arrangement_seam() {
        // Full-arrangement intersection curve (§4.4.1–§4.4.2): 2 patches of A
        // and 2 patches of B share edge (0, 1); 5 patches (bogus non-manifold)
        // is skipped.
        let p0 = plane_patch(vec![vec![0, 1, 2]], vec![0]);
        let p1 = plane_patch(vec![vec![1, 0, 3]], vec![1]);
        let p2 = plane_patch(vec![vec![0, 1, 4]], vec![2]);
        let p3 = plane_patch(vec![vec![1, 0, 5]], vec![3]);
        let mut curves = BTreeMap::new();
        curves.insert((0u32, 1u32), Curve::LineSegment);
        let gs = seam_groups(&[p0.clone(), p1.clone(), p2.clone(), p3.clone()], &curves);
        assert_eq!(gs.len(), 1);
        assert_eq!(gs[0].owners, vec![0, 1, 2, 3]);
        let p4 = plane_patch(vec![vec![0, 1, 6]], vec![4]);
        assert!(seam_groups(&[p0, p1, p2, p3, p4], &curves).is_empty());
    }

    #[test]
    fn seam_groups_skips_non_pair_multiplicity() {
        // Edge (0,1) on ONE patch only — a border, not a seam.
        let a = plane_patch(vec![vec![0, 1, 2]], vec![0]);
        let mut curves = BTreeMap::new();
        curves.insert((0u32, 1u32), Curve::LineSegment);
        assert!(seam_groups(&[a], &curves).is_empty());
    }

    #[test]
    fn seam_groups_splits_distinct_curves_of_one_pair() {
        let a = plane_patch(vec![vec![0, 1, 2, 5, 3]], vec![0]);
        let b = plane_patch(vec![vec![1, 0, 4, 3, 5]], vec![1]);
        let circle = Curve::Circle {
            center: Point3::new(0.0, 0.0, 0.0),
            normal: Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        };
        let mut curves = BTreeMap::new();
        curves.insert((0u32, 1u32), Curve::LineSegment);
        curves.insert((3u32, 5u32), circle);
        let gs = seam_groups(&[a, b], &curves);
        assert_eq!(gs.len(), 2, "two curves ⇒ two seams for the same pair");
        assert!(gs.iter().all(|g| g.owners == vec![0, 1]));
    }

    #[test]
    fn chain_straightness_separates_online_scramble_from_a_real_corner() {
        // An on-line chain with a SCRAMBLED parameter order (the F0067
        // fold-back mint): interior at x=2.0 lies beyond the chord but ON the
        // line — straightness ~0, collapse stays allowed.
        let verts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 1e-16, 0.0),
            Point3::new(1.0, 0.0, 0.0),
        ];
        let s = chain_straightness(&verts, &[0, 1, 2]).expect("non-degenerate");
        assert!(s < 1e-9, "on-line overshoot must pass, got {s:.3e}");
        // A REAL corner (two different lines meeting at x): macroscopic.
        let verts = vec![
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
        ];
        let s = chain_straightness(&verts, &[0, 1, 2]).expect("non-degenerate");
        assert!(
            s > 1e-3,
            "a corner must be loudly non-straight, got {s:.3e}"
        );
        // Coincident endpoints: degenerate, refused.
        let verts = vec![Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
        assert_eq!(chain_straightness(&verts, &[0, 1, 0]), None);
    }

    #[test]
    fn on_segment_interior_takes_inside_and_refuses_beyond_and_off() {
        let verts = vec![
            Point3::new(0.0, 0.0, 0.0),   // e0
            Point3::new(1.0, 0.0, 0.0),   // e1
            Point3::new(0.4, 0.0, 0.0),   // inside, exact
            Point3::new(1.2, 0.0, 0.0),   // beyond e1 — a different feature's vertex
            Point3::new(0.4, 1e-8, 0.0),  // off the line just above the band
            Point3::new(0.4, 1e-12, 0.0), // exactness-scale noise — inside
        ];
        assert!(on_segment_interior(&verts, 0, 1, 2), "exact interior");
        assert!(!on_segment_interior(&verts, 0, 1, 3), "beyond junction");
        assert!(
            !on_segment_interior(&verts, 0, 1, 4),
            "1e-8 relative is above the 1e-9 identity band"
        );
        assert!(
            on_segment_interior(&verts, 0, 1, 5),
            "1e-12 relative is exactness noise — inside the band"
        );
        // Degenerate chord refuses.
        assert!(!on_segment_interior(&verts, 0, 0, 2));
    }

    #[test]
    fn collapse_patch_runs_collapses_all_runs_of_one_cycle() {
        // Two disjoint seam runs on one cycle: 0-7-8-1 and 2-9-3. Collapsing
        // BOTH is exactly the I1b move I1 could not make one-at-a-time.
        let cycles = vec![vec![0, 7, 8, 1, 5, 2, 9, 3]];
        let out = collapse_patch_runs(&cycles, &[vec![0, 7, 8, 1], vec![2, 9, 3]])
            .expect("both runs collapse");
        assert_eq!(out[0], vec![2, 3, 0, 1, 5]);
    }

    #[test]
    fn collapse_patch_runs_keeps_shared_junction_endpoints() {
        // Adjacent seams share junction vertex 1; both collapses keep it.
        let cycles = vec![vec![0, 7, 1, 8, 2, 5]];
        let out = collapse_patch_runs(&cycles, &[vec![0, 7, 1], vec![1, 8, 2]])
            .expect("adjacent runs collapse");
        assert_eq!(out[0], vec![1, 2, 5, 0]);
    }

    #[test]
    fn collapse_patch_runs_names_the_degenerating_chain() {
        // Collapsing the second chain would leave a 2-gon: Err names it.
        let cycles = vec![vec![0, 7, 8, 1, 9]];
        assert_eq!(
            collapse_patch_runs(&cycles, &[vec![0, 7, 8, 1], vec![1, 9, 0]]),
            Err(1)
        );
        // A chain absent from the cycles is named too.
        assert_eq!(collapse_patch_runs(&cycles, &[vec![2, 3, 4]]), Err(0));
    }

    #[test]
    fn has_fold_reads_an_edge_three_triangles_share() {
        let quad = [[0, 1, 2], [0, 2, 3]];
        assert!(!has_fold(&quad));
        // A third triangle on the diagonal laps over one of the two.
        assert!(has_fold(&[[0, 1, 2], [0, 2, 3], [0, 2, 4]]));
    }

    fn square_fan_mesh() -> Mesh {
        // Unit square in z=0, CCW from +z, with a kept-out-of-boundary center
        // vertex 4 fanned by four triangles.
        Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(0.5, 0.5, 0.0),
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        }
    }

    // ---- I6: Fig-11(b)->(c) local fan merge ----------------------------

    /// A boundary victim: the fan around vertex 4 on a half-square, merged into
    /// its boundary neighbour. The rebuild must replace exactly the fan, drop
    /// the victim, and keep the same outward sense.
    #[test]
    fn rebuild_merge_fan_replaces_only_the_victim_fan() {
        // Pentagon 0,1,2,3 with a boundary vertex 4 between 0 and 1, fanned to
        // an interior vertex 5.
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(0.5, 0.0, 0.0),
                Point3::new(0.5, 0.5, 0.0),
            ],
            tris: vec![[0, 4, 5], [4, 1, 5], [1, 2, 5], [2, 3, 5], [3, 0, 5]],
        };
        let patch = plane_patch(vec![vec![0, 4, 1, 2, 3]], vec![0, 1, 2, 3, 4]);
        let r = rebuild_merge_fan(&mesh, 9, &patch, 4, 0, false).expect("fan rebuild");
        assert_eq!(r.patch, 9);
        assert_eq!(r.old_tris, vec![0, 1], "exactly the two triangles at v4");
        assert_eq!(r.dropped, [4u32].into());
        assert!(
            r.new_tris.iter().flatten().all(|&v| v != 4),
            "the victim is gone: {:?}",
            r.new_tris
        );
        // Link 0 -> 5 -> 1 closed by 1 -> 0: one triangle.
        assert_eq!(r.new_tris.len(), 1);
        let t = r.new_tris[0];
        assert_eq!(
            t.iter().copied().collect::<BTreeSet<u32>>(),
            [0u32, 1, 5].into()
        );
        // Orientation matches the fan it replaces (both +z here).
        let pos = |v: u32| -> Point3 { mesh.verts[v as usize] };
        let want = crate::stage4_splice::area_vector(&[[0, 4, 5], [4, 1, 5]], &pos);
        let got = crate::stage4_splice::area_vector(&r.new_tris, &pos);
        assert!(crate::stage4_splice::dot3(want, got) > 0.0);
    }

    /// An INTERIOR victim: the link is a closed cycle, and the hole it leaves
    /// is re-triangulated whole.
    #[test]
    fn rebuild_merge_fan_handles_an_interior_victim() {
        let mesh = square_fan_mesh();
        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]);
        let r = rebuild_merge_fan(&mesh, 0, &patch, 4, 0, false).expect("interior fan rebuild");
        assert_eq!(r.old_tris, vec![0, 1, 2, 3], "the whole fan");
        assert_eq!(r.dropped, [4u32].into());
        assert_eq!(r.new_tris.len(), 2, "the square link is two triangles");
        assert!(r.new_tris.iter().flatten().all(|&v| v != 4));
    }

    /// The survivor must be joined to the victim by a triangle edge — otherwise
    /// this is not the local Fig-11 operation and the pass refuses it loudly.
    #[test]
    fn rebuild_merge_fan_refuses_a_survivor_off_the_link() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(0.5, 0.5, 0.0),
                Point3::new(9.0, 9.0, 0.0), // not on any fan triangle
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        };
        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]);
        assert_eq!(
            rebuild_merge_fan(&mesh, 2, &patch, 4, 5, false),
            Err(ConstructError::FanSurvivorNotAdjacent {
                patch: 2,
                victim: 4
            })
        );
    }

    /// A PINCHED victim — two triangle fans meeting only at the vertex — chains
    /// into two link runs. Re-triangulating it locally would have to guess which
    /// sheet the merge belongs to, so it is a loud refusal (this is the measured
    /// R0011 / R0074 / R0085 decline).
    #[test]
    fn rebuild_merge_fan_refuses_a_pinched_vertex() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(-1.0, 0.0, 0.0),
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(0.5, 0.5, 0.0),
            ],
            // Two disjoint fans around vertex 0.
            tris: vec![[0, 1, 2], [0, 3, 4]],
        };
        let patch = plane_patch(vec![vec![1, 2, 0, 3, 4]], vec![0, 1]);
        assert_eq!(
            rebuild_merge_fan(&mesh, 4, &patch, 0, 1, false),
            Err(ConstructError::FanNotSimple {
                patch: 4,
                victim: 0,
                reason: FanReason::Split {
                    fan: 2,
                    runs: 2,
                    with_survivor: 1
                }
            })
        );
    }

    /// The §4-I9 certificate separates the two measured populations by seven
    /// orders: a crossed carrier vertex sits ON the travel segment (measured
    /// 6.4e-13 down to exactly 0 relative), a legitimate Fig-11 victim sits
    /// 5–6.6 % of travel OFF it.
    #[test]
    fn point_on_segment_interior_separates_a_crossing_from_a_fig11_victim() {
        let pre = [0.0, 0.0, 0.0];
        let post = [22.213, 0.0, 0.0];
        // R0011's shape: the corner at t = 0.668, on the line to 6.4e-13.
        let crossed = [0.668 * 22.213, 6.4e-13, 0.0];
        assert!(point_on_segment_interior(pre, post, crossed));
        // F0045/R0090's shape: the victim is 5–6.6 % of travel off the line.
        let off = [0.535 * 22.213, 0.066 * 22.213, 0.0];
        assert!(!point_on_segment_interior(pre, post, off));
        // Beyond either endpoint is not a crossing.
        assert!(!point_on_segment_interior(pre, post, [-1.0, 0.0, 0.0]));
        assert!(!point_on_segment_interior(pre, post, [23.0, 0.0, 0.0]));
        // A zero-length travel has no interior.
        assert!(!point_on_segment_interior(pre, pre, pre));
    }

    /// A FAN OF ONE — the victim is a corner of exactly one triangle in this
    /// patch. The merge makes that triangle degenerate, so the rebuild is the
    /// EMPTY one: drop the triangle, add nothing. Measured 2026-08-20 to be the
    /// configuration of every Fig-11 site in the ring-reject family that
    /// reached its repair (R0011 / R0074 / R0085).
    #[test]
    fn rebuild_merge_fan_drops_a_fan_of_one() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            // Vertex 0 is a corner of ONE triangle; vertex 2 of both.
            tris: vec![[0, 1, 2], [2, 3, 0]],
        };
        // The patch holds only the first triangle, so v0's fan there is a
        // single triangle with link [1, 2].
        let patch = plane_patch(vec![vec![0, 1, 2]], vec![0]);
        let r = rebuild_merge_fan(&mesh, 3, &patch, 0, 1, true).expect("fan-of-one merge");
        // Gate off, the same fan is the pre-2026-08-20 loud refusal.
        assert_eq!(
            rebuild_merge_fan(&mesh, 3, &patch, 0, 1, false),
            Err(ConstructError::FanNotSimple {
                patch: 3,
                victim: 0,
                reason: FanReason::Short { fan: 1, link: 2 }
            })
        );
        assert_eq!(r.old_tris, vec![0]);
        assert!(r.new_tris.is_empty(), "the merged triangle is degenerate");
        assert_eq!(r.dropped, [0].into_iter().collect());
    }

    /// A fan of one whose survivor is NOT on the link is still refused: that
    /// merge would RE-ANCHOR the triangle rather than degenerate it, which is
    /// not the local Fig-11 operation.
    #[test]
    fn rebuild_merge_fan_of_one_refuses_a_survivor_off_the_link() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 2], [2, 3, 0]],
        };
        let patch = plane_patch(vec![vec![0, 1, 2]], vec![0]);
        assert_eq!(
            rebuild_merge_fan(&mesh, 3, &patch, 0, 3, true),
            Err(ConstructError::FanSurvivorNotAdjacent {
                patch: 3,
                victim: 0
            })
        );
    }

    /// The decline NAMES its condition: a victim whose fan triangles leave it
    /// toward the same link vertex twice is a `Pinch`, not a `Split` — two
    /// populations that would need different repairs, so the census must not
    /// see one opaque count.
    #[test]
    fn rebuild_merge_fan_names_a_pinch_apart_from_a_split() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            // Both triangles leave the victim toward vertex 1: the link is not
            // a path (duplicate source), which is the pinch condition.
            tris: vec![[0, 1, 2], [0, 1, 3]],
        };
        let patch = plane_patch(vec![vec![1, 2, 0, 3]], vec![0, 1]);
        assert_eq!(
            rebuild_merge_fan(&mesh, 7, &patch, 0, 1, false),
            Err(ConstructError::FanNotSimple {
                patch: 7,
                victim: 0,
                reason: FanReason::Pinch { fan: 2 }
            })
        );
    }

    /// A fan whose polygon has no area — every point of it on one line — has
    /// no triangulation on the parameter domain and is refused; the chain
    /// decimation then rebuilds the patch whole (`R0031`, `R0076`, `F0077`).
    #[test]
    fn rebuild_fan_domain_refuses_a_polygon_of_no_area() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0), // leaves
                Point3::new(2.0, 0.0, 0.0),
                Point3::new(5.0, 0.0, 0.0),
            ],
            tris: vec![[0, 1, 3], [1, 2, 3]],
        };
        let plane = plane_patch(vec![], vec![]).surface;
        let r = rebuild_fan_domain(
            &mesh,
            0,
            plane,
            &[0, 2, 3],
            &[0, 1],
            Some(1),
            &[1u32].into(),
        );
        assert!(
            matches!(r, Err(ConstructError::DomainChart { .. })),
            "{r:?}"
        );
    }

    /// A fan with area on a cylinder, rebuilt on the parameter domain, is
    /// held to the d(T) of the triangles it replaces and answers a miss with
    /// inserted points, as the older fan-local fill does: at every seed
    /// budget the two constructions give the same verdict and, where they
    /// build, the same count of points and triangles.
    #[test]
    fn rebuild_fan_domain_agrees_with_the_fan_local_fill() {
        let at = |th: f64, z: f64| Point3::new(th.cos(), th.sin(), z);
        let mesh = Mesh {
            verts: vec![
                at(0.0, 0.0),
                at(0.4, 0.0),
                at(0.4, 1.0),
                at(0.0, 1.0),
                at(0.2, 0.5), // leaves
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        };
        let surface = Surface::Cylinder {
            axis_point: Point3::new(0.0, 0.0, 0.0),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            radius: 1.0,
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3]],
            tris: vec![0, 1, 2, 3],
            surface,
        };
        let condemned: BTreeSet<u32> = [4u32].into();
        let (polygon, reference) = ([0u32, 1, 2, 3], [0u32, 1, 2, 3]);
        let mut built = 0;
        for budget in 0..6usize {
            let domain = rebuild_fan_domain(
                &mesh,
                0,
                surface,
                &polygon,
                &reference,
                Some(budget),
                &condemned,
            );
            let local = refill_fan_hole_seeded_with_bounds(
                &mesh, 0, &patch, &polygon, &reference, budget, 5, &condemned,
            );
            match (&domain, &local) {
                (Ok(d), Ok((tris, seeds, bounds))) => {
                    built += 1;
                    assert_eq!(d.new_tris.len(), tris.len(), "budget {budget}");
                    assert_eq!(d.new_verts.len(), seeds.len(), "budget {budget}");
                    assert!(d.dropped.contains(&4));
                    let (dm, lm) = (
                        d.new_tri_bounds.iter().copied().fold(0.0, f64::max),
                        bounds.iter().copied().fold(0.0, f64::max),
                    );
                    assert!((dm - lm).abs() <= 1e-9 * lm.max(1.0), "{dm} vs {lm}");
                }
                (
                    Err(ConstructError::ChordDegradation { .. }),
                    Err(ConstructError::ChordDegradation { .. }),
                ) => {}
                _ => panic!("budget {budget}: {domain:?} vs {local:?}"),
            }
        }
        assert!(built > 0, "no budget up to 5 points met the bound");
        assert!(matches!(
            rebuild_fan_domain(&mesh, 0, surface, &polygon, &reference, Some(0), &condemned),
            Err(ConstructError::ChordDegradation { .. })
        ));
    }

    /// A cylinder fan straddling the θ = ±π branch cut: the unwrap is against
    /// the VICTIM's own branch, so the fan is contiguous and the rebuild
    /// succeeds — this is why the merge does not need `unwrap_theta`'s
    /// non-encircling precondition.
    #[test]
    fn rebuild_merge_fan_unwraps_across_the_branch_cut() {
        // Unit cylinder about +z. Victim at theta = pi (the cut), neighbours
        // just either side of it.
        let at = |th: f64, z: f64| Point3::new(th.cos(), th.sin(), z);
        use std::f64::consts::PI;
        let mesh = Mesh {
            verts: vec![
                at(PI, 0.0),         // 0 — victim, exactly on the cut
                at(PI - 0.3, 0.0),   // 1
                at(PI - 0.15, 0.6),  // 2
                at(-PI + 0.15, 0.6), // 3  (== PI + 0.15, other branch)
                at(-PI + 0.3, 0.0),  // 4
            ],
            tris: vec![[0, 1, 2], [0, 2, 3], [0, 3, 4]],
        };
        let patch = SplicePatch {
            cycles: vec![vec![1, 0, 4, 3, 2]],
            tris: vec![0, 1, 2],
            surface: Surface::Cylinder {
                axis_point: Point3::new(0.0, 0.0, 0.0),
                axis_dir: Vector3::new(0.0, 0.0, 1.0),
                radius: 1.0,
            },
        };
        let r = rebuild_merge_fan(&mesh, 1, &patch, 0, 1, false).expect("branch-cut fan rebuild");
        assert_eq!(r.dropped, [0u32].into());
        assert!(r.new_tris.iter().flatten().all(|&v| v != 0));
        assert_eq!(r.new_tris.len(), 2, "link 1,2,3,4 is two triangles");
    }

    #[test]
    fn rebuild_patch_planar_keeps_boundary_edges_and_drops_interiors() {
        let mesh = square_fan_mesh();
        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]);
        let r = rebuild_patch_planar(&mesh, 7, &patch).expect("planar rebuild");
        assert_eq!(r.patch, 7);
        assert_eq!(r.dropped, [4u32].into());
        assert_eq!(r.new_tris.len(), 2, "square CDT is two triangles");
        // Every boundary edge of the cycle survives edge-for-edge.
        let mut edges: BTreeSet<(u32, u32)> = BTreeSet::new();
        for t in &r.new_tris {
            for k in 0..3 {
                let (s, e) = (t[k], t[(k + 1) % 3]);
                edges.insert((s.min(e), s.max(e)));
            }
        }
        for e in [(0u32, 1u32), (1, 2), (2, 3), (0, 3)] {
            assert!(edges.contains(&e), "boundary edge {e:?} must survive");
        }
        // Orientation matches the original fan's outward (+z) sense.
        let pos = |v: u32| mesh.verts[v as usize];
        let got = area_vector(&r.new_tris, &pos);
        assert!(got[2] > 0.0, "rebuilt patch keeps the +z outward sense");
        assert_eq!(r.plan_verts, 5);
        assert_eq!(r.plan_tris, 4);
    }

    #[test]
    fn rebuild_patch_planar_refuses_an_unchartable_patch() {
        let mesh = square_fan_mesh();
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3]],
            tris: vec![0, 1, 2, 3],
            surface: Surface::Sphere {
                center: Point3::new(0.0, 0.0, 0.0),
                radius: 1.0,
            },
        };
        assert_eq!(
            rebuild_patch_planar(&mesh, 3, &patch),
            Err(ConstructError::NonPlanarPatch { patch: 3 })
        );
    }

    fn cylinder_patch_mesh(theta0: f64) -> (Mesh, SplicePatch) {
        // Unit cylinder about z; patch spans θ ∈ [theta0, theta0+0.8],
        // z ∈ [0, 1], with one INTERIOR vertex mid-patch fanned by the
        // triangulation. I2a must carry that vertex through the rebuild.
        let cyl = |theta: f64, z: f64| Point3::new(theta.cos(), theta.sin(), z);
        let (t0, t1) = (theta0, theta0 + 0.8);
        let tm = theta0 + 0.4;
        let mesh = Mesh {
            verts: vec![
                cyl(t0, 0.0), // 0
                cyl(t1, 0.0), // 1
                cyl(t1, 1.0), // 2
                cyl(t0, 1.0), // 3
                cyl(tm, 0.5), // 4 interior
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3]],
            tris: vec![0, 1, 2, 3],
            surface: Surface::Cylinder {
                axis_point: Point3::new(0.0, 0.0, 0.0),
                axis_dir: Vector3::new(0.0, 0.0, 1.0),
                radius: 1.0,
            },
        };
        (mesh, patch)
    }

    #[test]
    fn rebuild_cylinder_patch_carries_interior_vertices() {
        let (mesh, patch) = cylinder_patch_mesh(0.2);
        let r = rebuild_patch_planar(&mesh, 5, &patch).expect("cylinder rebuild");
        assert!(r.dropped.is_empty(), "interior vertex must be CARRIED");
        assert!(
            r.new_tris.iter().flatten().any(|&v| v == 4),
            "interior vertex 4 appears in the rebuilt triangulation"
        );
        // Orientation matches the original outward sense.
        let pos = |v: u32| mesh.verts[v as usize];
        let want = area_vector(
            &patch
                .tris
                .iter()
                .map(|&t| mesh.tris[t as usize])
                .collect::<Vec<_>>(),
            &pos,
        );
        let got = area_vector(&r.new_tris, &pos);
        assert!(dot3(want, got) > 0.0, "outward sense preserved");
    }

    /// The kv6b revolve∪box wall in miniature: cylinder r=2 about z, wall
    /// θ ∈ [0, π/2] × z ∈ [0, height] with a notch [0, π/16] cut into the
    /// θ=0 edge across the middle third of the height (the box bite). Both
    /// rims are densely sampled (π/8 columns) but the notch verts are the
    /// ONLY mid-height vertices, and there are NO interior vertices: the
    /// old banding's fidelity lives purely in rim-to-rim CONNECTIVITY,
    /// which a chart CDT discards — chart Delaunay (θ-radians ×
    /// world-units, aspect-distorted) fans the mid-height notch verts
    /// across wide θ, minting 3D secants that shave the cylindrical bulge.
    fn notched_drum(height: f64) -> (Mesh, SplicePatch) {
        let cyl = |theta: f64, z: f64| Point3::new(2.0 * theta.cos(), 2.0 * theta.sin(), z);
        let s = std::f64::consts::PI / 8.0;
        let n = std::f64::consts::PI / 16.0;
        let (z1, z2) = (height / 3.0, 2.0 * height / 3.0);
        let mesh = Mesh {
            verts: vec![
                cyl(0.0, 0.0),        // 0  rim z=0
                cyl(s, 0.0),          // 1
                cyl(2.0 * s, 0.0),    // 2
                cyl(3.0 * s, 0.0),    // 3
                cyl(4.0 * s, 0.0),    // 4  far ruling bottom
                cyl(4.0 * s, height), // 5  far ruling top
                cyl(3.0 * s, height), // 6  rim z=height
                cyl(2.0 * s, height), // 7
                cyl(s, height),       // 8
                cyl(0.0, height),     // 9  near ruling top
                cyl(0.0, z2),         // 10 notch NW
                cyl(n, z2),           // 11 notch NE
                cyl(n, z1),           // 12 notch SE
                cyl(0.0, z1),         // 13 notch SW
            ],
            tris: vec![
                // band θ ∈ [0, π/8] around the notch
                [0, 1, 13],
                [13, 1, 12],
                [12, 1, 11],
                [11, 1, 8],
                [11, 8, 10],
                [10, 8, 9],
                // full-height bands, θ-span π/8 each
                [1, 2, 8],
                [2, 7, 8],
                [2, 3, 7],
                [3, 6, 7],
                [3, 4, 6],
                [4, 5, 6],
            ],
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13]],
            tris: (0..12).collect(),
            surface: Surface::Cylinder {
                axis_point: Point3::new(0.0, 0.0, 0.0),
                axis_dir: Vector3::new(0.0, 0.0, 1.0),
                radius: 2.0,
            },
        };
        (mesh, patch)
    }

    #[test]
    fn rebuild_cylinder_chord_gate_seeds_wide_theta_rebuild() {
        // I2d + I2e: the seedless rebuild of the notched drum certifies
        // coarser than the banding it replaces (the kv6b secant class), so
        // the escalation retries with an interior seed grid at the patch's
        // own θ-arc sampling scale — and the seeded rebuild must PASS the
        // d(T) gate, carrying chart-lifted (exactly on-surface) new
        // vertices referenced as plan_verts + k.
        let (mesh, patch) = notched_drum(3.0);
        let r = rebuild_patch_planar(&mesh, 4, &patch).expect("seeded rebuild passes the gate");
        assert!(
            !r.new_verts.is_empty(),
            "the wide-θ rebuild is only certifiable WITH seeds"
        );
        for (k, p) in r.new_verts.iter().enumerate() {
            let rad = (p.x() * p.x() + p.y() * p.y()).sqrt();
            assert!(
                (rad - 2.0).abs() <= 1e-12,
                "seed {k} off the cylinder: r = {rad}"
            );
        }
        let plan_verts = mesh.verts.len() as u32;
        let seeds_referenced: BTreeSet<u32> = r
            .new_tris
            .iter()
            .flatten()
            .copied()
            .filter(|&v| v >= plan_verts)
            .collect();
        assert_eq!(
            seeds_referenced.len(),
            r.new_verts.len(),
            "every appended seed vertex is used by the new triangulation"
        );
        assert!(
            seeds_referenced
                .iter()
                .all(|&v| ((v - plan_verts) as usize) < r.new_verts.len()),
            "seed references stay inside the appended block"
        );
        assert!(r.dropped.is_empty(), "no boundary vertex may be lost");
    }

    #[test]
    fn rebuild_cylinder_squashed_drum_passes_seedless() {
        // The drum squashed to z ∈ [0, 0.01]: the chart aspect inverts —
        // θ columns are now FAT relative to the height, so chart Delaunay
        // ladders them naturally and the seedless rebuild certifies within
        // the old budget. Attempt 0 must pass WITHOUT seeds (the pre-I2e
        // path is byte-identical wherever it already passes the gate).
        let (mesh, patch) = notched_drum(0.01);
        let r = rebuild_patch_planar(&mesh, 4, &patch).expect("squashed drum passes");
        assert!(
            r.new_verts.is_empty(),
            "no seeds when the gate passes seedless"
        );
    }

    #[test]
    fn i2e_seed_grid_populates_interior_with_clearance() {
        // Chart rectangle θ ∈ [0, 1] × z ∈ [0, 2] on a radius-2 cylinder
        // (arc width 2.0), spacing 0.5: seeds must be strictly interior
        // with ≥ 0.125 arc-metric clearance from every edge.
        let pool = vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        let outer = vec![0u32, 1, 2, 3];
        let seeds = i2e_seed_grid(&pool, &outer, &[], [2.0, 1.0], 0.5);
        assert!(!seeds.is_empty(), "an open rectangle must seed");
        for s in &seeds {
            let arc = s.x() * 2.0;
            assert!(arc >= 0.125 - 1e-12 && 2.0 - arc >= 0.125 - 1e-12);
            assert!(s.y() >= 0.125 - 1e-12 && 2.0 - s.y() >= 0.125 - 1e-12);
        }
        // A hole swallowing the middle excludes its seeds.
        let pool_h = [
            pool.clone(),
            vec![
                Point2::new(0.2, 0.4),
                Point2::new(0.8, 0.4),
                Point2::new(0.8, 1.6),
                Point2::new(0.2, 1.6),
            ],
        ]
        .concat();
        let hole = vec![4u32, 5, 6, 7];
        let seeded = i2e_seed_grid(
            &pool_h,
            &outer,
            std::slice::from_ref(&hole),
            [2.0, 1.0],
            0.5,
        );
        for s in &seeded {
            let in_hole = s.x() > 0.2 && s.x() < 0.8 && s.y() > 0.4 && s.y() < 1.6;
            assert!(!in_hole, "seed {s:?} landed inside the hole");
        }
    }

    #[test]
    fn i2e_seed_grid_returns_empty_on_degenerate_input() {
        let pool = vec![
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(1.0, 2.0),
            Point2::new(0.0, 2.0),
        ];
        let outer = vec![0u32, 1, 2, 3];
        assert!(i2e_seed_grid(&pool, &outer, &[], [2.0, 1.0], 0.0).is_empty());
        assert!(i2e_seed_grid(&pool, &outer, &[], [2.0, 1.0], f64::NAN).is_empty());
        assert!(i2e_seed_grid(&pool, &outer, &[], [0.0, 1.0], 0.5).is_empty());
        // A spacing far below the runaway backstop's grid bound refuses
        // loudly-by-decline instead of exploding.
        assert!(i2e_seed_grid(&pool, &outer, &[], [2.0, 1.0], 1e-6).is_empty());
    }

    #[test]
    fn apply_rebuild_batch_appends_seed_vertices_and_remaps() {
        // The write-back appends new_verts and points plan_verts + k at the
        // appended block; attribution stays in lockstep with mesh.tris.
        let (mut mesh, patch) = notched_drum(3.0);
        let r = rebuild_patch_planar(&mesh, 4, &patch).expect("seeded rebuild");
        let n_verts_before = mesh.verts.len();
        let n_seeds = r.new_verts.len();
        assert!(n_seeds > 0);
        let mut attribution = TriangleAttributionMap {
            attributions: vec![attr(crate::brep::InputId::A, 7); mesh.tris.len()],
        };
        let mut side_labels = crate::brep::TriangleSideLabelMap {
            labels: vec![crate::brep::TriangleSideLabel::default(); mesh.tris.len()],
        };
        let mut tri_bounds =
            crate::brep::TriangleErrorBoundMap::from_bounds(vec![0.0; mesh.tris.len()]);
        apply_rebuild_batch(
            &mut mesh,
            &mut attribution,
            &mut side_labels,
            &mut tri_bounds,
            std::slice::from_ref(&r),
            None,
        )
        .expect("write-back");
        assert_eq!(mesh.verts.len(), n_verts_before + n_seeds);
        assert_eq!(mesh.tris.len(), attribution.attributions.len());
        assert_eq!(mesh.tris.len(), side_labels.len());
        assert_eq!(mesh.tris.len(), tri_bounds.len());
        for (k, p) in r.new_verts.iter().enumerate() {
            assert_eq!(
                mesh.verts[n_verts_before + k],
                *p,
                "seed {k} appended in order"
            );
        }
        for tri in &mesh.tris {
            for &v in tri {
                assert!(
                    (v as usize) < mesh.verts.len(),
                    "no dangling vertex reference after remap"
                );
            }
        }
    }

    #[test]
    fn rebuild_cylinder_patch_unwraps_the_theta_seam() {
        // Patch straddling θ = ±π: the unwrap must place all vertices on one
        // branch and the rebuild must succeed with the interior carried.
        let (mesh, patch) = cylinder_patch_mesh(std::f64::consts::PI - 0.4);
        let r = rebuild_patch_planar(&mesh, 6, &patch).expect("straddling rebuild");
        assert!(r.dropped.is_empty());
        assert!(r.new_tris.iter().flatten().any(|&v| v == 4));
    }

    // ---- F2 increment 3: the update's one chart on plane, cylinder, cone ----

    fn on_cylinder(p: Point3, radius: f64) -> bool {
        ((p.x() * p.x() + p.y() * p.y()).sqrt() - radius).abs() <= 1e-12
    }

    fn update_plan(mesh: &Mesh, patch: &SplicePatch) -> PatchRebuild {
        let plan = rebuild_patch_update(mesh, 0, patch, None, &BTreeSet::new())
            .unwrap_or_else(|e| panic!("the update refused: {e:?}"));
        let old: Vec<[u32; 3]> = patch.tris.iter().map(|&t| mesh.tris[t as usize]).collect();
        assert!(
            plan_matches_boundary(&plan.new_tris, &directed_boundary(&old)),
            "the update keeps the patch's directed boundary"
        );
        let plan_verts = mesh.verts.len() as u32;
        let used: BTreeSet<u32> = plan.new_tris.iter().flatten().copied().collect();
        assert!(
            (0..plan.new_verts.len() as u32).all(|k| used.contains(&(plan_verts + k))),
            "every new vertex is used"
        );
        assert_eq!(plan.new_tri_bounds.len(), plan.new_tris.len());
        plan
    }

    #[test]
    fn the_update_carries_a_cylinder_interior_on_the_domain_chart() {
        // Away from the domain's azimuth branch cut (u = 0) and across it.
        for theta0 in [0.2, -0.4] {
            let (mesh, patch) = cylinder_patch_mesh(theta0);
            let r = update_plan(&mesh, &patch);
            assert!(r.dropped.is_empty(), "the interior vertex is carried");
            assert!(r.new_tris.iter().flatten().any(|&v| v == 4));
            assert!(r.new_verts.is_empty(), "no seed where the gate passes");
            let pos = |v: u32| mesh.verts[v as usize];
            let want = area_vector(&mesh.tris, &pos);
            let got = area_vector(&r.new_tris, &pos);
            assert!(dot3(want, got) > 0.0, "outward sense preserved");
        }
    }

    #[test]
    fn the_update_seeds_a_wide_cylinder_rebuild_on_the_domain_chart() {
        // The seedless CDT of the notched drum certifies coarser than the
        // banding it replaces; the retry's seed grid at the old triangles'
        // arc scale must pass the d(T) gate with points on the surface.
        let (mesh, patch) = notched_drum(3.0);
        let r = update_plan(&mesh, &patch);
        assert!(!r.new_verts.is_empty(), "certifiable only with seeds");
        assert!(r.new_verts.iter().all(|&p| on_cylinder(p, 2.0)));
        assert!(r.dropped.is_empty(), "no boundary vertex is lost");
        // Squashed, the seedless CDT already passes.
        let (mesh, patch) = notched_drum(0.01);
        assert!(update_plan(&mesh, &patch).new_verts.is_empty());
    }

    #[test]
    fn the_update_drops_a_planar_interior_and_keeps_a_planar_hole() {
        // A square fanned round its centre: the centre carries no shape.
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(4.0, 0.0, 0.0),
                Point3::new(4.0, 4.0, 0.0),
                Point3::new(0.0, 4.0, 0.0),
                Point3::new(2.0, 2.0, 0.0),
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        };
        let r = update_plan(
            &mesh,
            &plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]),
        );
        assert_eq!(r.new_tris.len(), 2);
        assert_eq!(r.dropped, BTreeSet::from([4u32]));
        assert!(r.new_tri_bounds.iter().all(|&d| d == 0.0));

        // The square with a square hole: eight triangles, both loops kept.
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(4.0, 0.0, 0.0),
                Point3::new(4.0, 4.0, 0.0),
                Point3::new(0.0, 4.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(3.0, 1.0, 0.0),
                Point3::new(3.0, 3.0, 0.0),
                Point3::new(1.0, 3.0, 0.0),
            ],
            tris: vec![
                [0, 1, 5],
                [0, 5, 4],
                [1, 2, 6],
                [1, 6, 5],
                [2, 3, 7],
                [2, 7, 6],
                [3, 0, 4],
                [3, 4, 7],
            ],
        };
        let patch = plane_patch(vec![vec![0, 1, 2, 3], vec![5, 4, 7, 6]], (0..8).collect());
        let r = update_plan(&mesh, &patch);
        assert_eq!(r.new_tris.len(), 8);
        assert!(r.dropped.is_empty() && r.new_verts.is_empty());
    }

    /// [`cylinder_patch_mesh`] on a cone of half-angle π/4 about z, stations
    /// z ∈ [1, 2] — clear of the apex.
    fn cone_patch_mesh(theta0: f64) -> (Mesh, SplicePatch) {
        let cone = |theta: f64, z: f64| Point3::new(z * theta.cos(), z * theta.sin(), z);
        let (t0, t1, tm) = (theta0, theta0 + 0.8, theta0 + 0.4);
        let mesh = Mesh {
            verts: vec![
                cone(t0, 1.0),
                cone(t1, 1.0),
                cone(t1, 2.0),
                cone(t0, 2.0),
                cone(tm, 1.5),
            ],
            tris: vec![[0, 1, 4], [1, 2, 4], [2, 3, 4], [3, 0, 4]],
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3]],
            tris: vec![0, 1, 2, 3],
            surface: Surface::Cone {
                apex: Point3::new(0.0, 0.0, 0.0),
                axis_dir: Vector3::new(0.0, 0.0, 1.0),
                half_angle: std::f64::consts::FRAC_PI_4,
            },
        };
        (mesh, patch)
    }

    #[test]
    fn the_update_carries_a_cone_interior_on_the_domain_chart() {
        for theta0 in [0.2, -0.4] {
            let (mesh, patch) = cone_patch_mesh(theta0);
            let r = update_plan(&mesh, &patch);
            assert!(r.dropped.is_empty(), "the interior vertex is carried");
            assert!(r.new_tri_bounds.iter().all(|&d| d > 0.0));
        }
    }

    #[test]
    fn the_separation_inserts_one_surface_point_per_coincident_simplex() {
        // Across the branch cut, so a simplex's corners are read on one copy.
        let (mesh, patch) = cylinder_patch_mesh(-0.4);
        let first = update_plan(&mesh, &patch);
        let tri = first.new_tris[0];
        let other = first.new_tris[1];
        let edge = (0..3)
            .map(|k| (other[k], other[(k + 1) % 3]))
            .find(|&(u, v)| (u == 4 || v == 4) && !(tri.contains(&u) && tri.contains(&v)))
            .expect("an interior edge off the chosen triangle");
        let split = CoincidentSplit {
            prior: Vec::new(),
            tris: vec![tri],
            edges: vec![edge],
        };
        let mut seeds = Vec::new();
        let r = rebuild_patch_domain_separating(&mesh, 0, &patch, None, &split, &mut seeds)
            .expect("separated");
        assert_eq!(seeds.len(), 2, "one chart point per simplex");
        assert_eq!(r.new_verts.len(), 2);
        assert!(r.new_verts.iter().all(|&p| on_cylinder(p, 1.0)));
        let sorted = |mut t: [u32; 3]| {
            t.sort_unstable();
            t
        };
        assert!(
            !r.new_tris.iter().any(|&t| sorted(t) == sorted(tri)),
            "the coincident triangle is split"
        );
        assert!(
            !r.new_tris
                .iter()
                .any(|t| t.contains(&edge.0) && t.contains(&edge.1)),
            "the coincident edge is split"
        );
        assert!(plan_matches_boundary(
            &r.new_tris,
            &directed_boundary(&mesh.tris)
        ));
        // A later round re-inserts the earlier points as they were.
        let again = CoincidentSplit {
            prior: seeds.clone(),
            ..Default::default()
        };
        let mut seeds2 = Vec::new();
        let r2 = rebuild_patch_domain_separating(&mesh, 0, &patch, None, &again, &mut seeds2)
            .expect("re-planned");
        assert_eq!(seeds2, seeds);
        assert_eq!(r2.new_verts, r.new_verts);
    }

    #[test]
    fn rebuild_patch_planar_reports_a_femto_pair_as_duplicate_vertex() {
        // Two distinct boundary vertices whose chart projections coincide:
        // the CDT sees one point twice — the femto-pair junction family stays
        // a LOUD decline, not a weld.
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(0.5, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 2], [0, 2, 3]],
        };
        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1]);
        assert_eq!(
            rebuild_patch_planar(&mesh, 0, &patch),
            Err(ConstructError::Cdt {
                patch: 0,
                error: CdtError::DuplicateVertex
            })
        );
    }

    #[test]
    fn apply_rebuild_batch_swaps_tris_and_keeps_attribution_lockstep() {
        use crate::brep::InputId;
        let mut mesh = square_fan_mesh();
        // Two foreign triangles after the fan, with a different attribution.
        mesh.verts.push(Point3::new(2.0, 0.0, 0.0));
        mesh.tris.push([1, 5, 2]);
        mesh.tris.push([2, 5, 3]);
        let fan_attr = Some(TriangleAttribution {
            input: InputId::A,
            face: 0,
        });
        let foreign_attr = Some(TriangleAttribution {
            input: InputId::B,
            face: 9,
        });
        let mut attribution = TriangleAttributionMap::empty();
        attribution.attributions = vec![
            fan_attr,
            fan_attr,
            fan_attr,
            fan_attr,
            foreign_attr,
            foreign_attr,
        ];
        let fan_lbl = crate::brep::TriangleSideLabel {
            cherchi_patch: 3,
            inside: [false, false],
            surface: [true, false],
            sheet_opposite: None,
        };
        let foreign_lbl = crate::brep::TriangleSideLabel {
            cherchi_patch: 9,
            inside: [true, false],
            surface: [false, true],
            sheet_opposite: None,
        };
        let mut side_labels = crate::brep::TriangleSideLabelMap {
            labels: vec![fan_lbl, fan_lbl, fan_lbl, fan_lbl, foreign_lbl, foreign_lbl],
        };
        let mut tri_bounds =
            crate::brep::TriangleErrorBoundMap::from_bounds(vec![1.0, 2.0, 3.0, 4.0, 9.5, 9.75]);

        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]);
        let r = rebuild_patch_planar(&mesh, 0, &patch).expect("planar rebuild");
        apply_rebuild_batch(
            &mut mesh,
            &mut attribution,
            &mut side_labels,
            &mut tri_bounds,
            &[r],
            None,
        )
        .expect("write-back");

        assert_eq!(mesh.tris.len(), 4, "2 foreign survivors + 2 replacements");
        assert_eq!(attribution.attributions.len(), 4, "lockstep");
        assert_eq!(side_labels.len(), 4, "side_labels lockstep");
        assert_eq!(tri_bounds.len(), 4, "tri_bounds lockstep");
        assert_eq!(
            &attribution.attributions[..2],
            &[foreign_attr, foreign_attr]
        );
        assert_eq!(&attribution.attributions[2..], &[fan_attr, fan_attr]);
        assert_eq!(&side_labels.labels[..2], &[foreign_lbl, foreign_lbl]);
        assert_eq!(&side_labels.labels[2..], &[fan_lbl, fan_lbl]);
        assert_eq!(&tri_bounds.bounds, &[9.5, 9.75, 0.0, 0.0]);
        assert!(
            !mesh.tris.iter().flatten().any(|&v| v == 4),
            "interior dropped"
        );
    }

    #[test]
    fn apply_rebuild_batch_refuses_stale_and_overlapping_plans() {
        let mut mesh = square_fan_mesh();
        let mut attribution = TriangleAttributionMap::empty();
        attribution.attributions = vec![None; 4];
        let mut side_labels = crate::brep::TriangleSideLabelMap {
            labels: vec![crate::brep::TriangleSideLabel::default(); 4],
        };
        let mut tri_bounds = crate::brep::TriangleErrorBoundMap::from_bounds(vec![0.0; 4]);
        let patch = plane_patch(vec![vec![0, 1, 2, 3]], vec![0, 1, 2, 3]);
        let r = rebuild_patch_planar(&mesh, 0, &patch).expect("planar rebuild");

        // Stale: the mesh grew after the plan was built.
        let mut grown = mesh.clone();
        grown.tris.push([0, 1, 2]);
        let mut grown_attr = TriangleAttributionMap::empty();
        grown_attr.attributions = vec![None; 5];
        let mut grown_labels = crate::brep::TriangleSideLabelMap {
            labels: vec![crate::brep::TriangleSideLabel::default(); 5],
        };
        let mut grown_bounds = crate::brep::TriangleErrorBoundMap::from_bounds(vec![0.0; 5]);
        assert!(matches!(
            apply_rebuild_batch(
                &mut grown,
                &mut grown_attr,
                &mut grown_labels,
                &mut grown_bounds,
                std::slice::from_ref(&r),
                None,
            ),
            Err(ConstructError::StalePlan { .. })
        ));

        // Overlap: the same patch twice in one batch.
        assert!(matches!(
            apply_rebuild_batch(
                &mut mesh,
                &mut attribution,
                &mut side_labels,
                &mut tri_bounds,
                &[r.clone(), r],
                None,
            ),
            Err(ConstructError::OverlappingBatch { .. })
        ));
    }

    fn attr(input: crate::brep::InputId, face: u32) -> Option<TriangleAttribution> {
        Some(TriangleAttribution { input, face })
    }

    #[test]
    fn replace_seam_run_forward_reversed_and_wraparound() {
        // Forward, mid-cycle: run 0-7-8-1 collapses to 0-1.
        let cycles = vec![vec![9, 0, 7, 8, 1, 5]];
        let out = replace_seam_run(&cycles, &[0, 7, 8, 1]).expect("forward");
        assert_eq!(out[0], vec![0, 1, 5, 9]);
        // The partner side walks the same run REVERSED (opposite winding).
        let cycles_rev = vec![vec![9, 1, 8, 7, 0, 5]];
        let out = replace_seam_run(&cycles_rev, &[0, 7, 8, 1]).expect("reversed");
        assert_eq!(out[0], vec![1, 0, 5, 9]);
        // Wraparound: the run crosses the cycle's representation seam.
        let cycles_wrap = vec![vec![8, 1, 5, 9, 0, 7]];
        let out = replace_seam_run(&cycles_wrap, &[0, 7, 8, 1]).expect("wraparound");
        assert_eq!(out[0], vec![0, 1, 5, 9]);
        // Not found.
        assert!(replace_seam_run(&cycles_wrap, &[2, 3, 4]).is_none());
    }
    // ---- refill_fan_hole -----------------------------------------------

    /// The measured hole shape on a planar stand-in: a boundary victim 5
    /// whose fossil fan spans the strip; the fill re-covers the link
    /// polygon MINUS the dropped-end corner, orientation matched.
    #[test]
    fn refill_fan_hole_covers_the_trimmed_polygon() {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.0, 0.0, 0.0),  // 0 = dropped corner
                Point3::new(1.0, 1.0, 0.0),  // 1 upper link
                Point3::new(2.0, 1.1, 0.0),  // 2 upper link
                Point3::new(3.0, 1.0, 0.0),  // 3 upper link
                Point3::new(3.5, 0.0, 0.0),  // 4 = kept corner
                Point3::new(1.7, -0.4, 0.0), // 5 = victim (overhang)
            ],
            tris: vec![[5, 0, 1], [5, 1, 2], [5, 2, 3], [5, 3, 4]],
        };
        let patch = plane_patch(vec![vec![0, 1, 2, 3, 4, 5]], vec![0, 1, 2, 3]);
        // The victim's fan is the whole patch; its link is the rest of the
        // cycle.
        let (link, fan): (Vec<u32>, Vec<u32>) = (vec![0, 1, 2, 3, 4], vec![0, 1, 2, 3]);
        let fill = refill_fan_hole(&mesh, 0, &patch, &link[1..], &fan).expect("planar fill");
        assert_eq!(fill.len(), 2, "quad polygon fills with two triangles");
        // Only polygon vertices referenced; the victim and the dropped
        // corner appear nowhere.
        for t in &fill {
            for v in t {
                assert!(link[1..].contains(v), "foreign vertex {v} in {fill:?}");
            }
        }
        // Orientation matches the fossil fan's sense per triangle.
        let pos = |v: u32| mesh.verts[v as usize];
        let want = area_vector(&[[5, 0, 1], [5, 1, 2], [5, 2, 3], [5, 3, 4]], &pos);
        for t in &fill {
            let av = area_vector(&[*t], &pos);
            assert!(dot3(want, av) > 0.0, "triangle {t:?} flipped");
        }
        // A polygon shorter than a triangle refuses loudly.
        match refill_fan_hole(&mesh, 0, &patch, &link[3..], &fan) {
            Err(ConstructError::MalformedPatch { .. }) => {}
            other => panic!("short polygon must refuse, got {other:?}"),
        }
    }

    /// The cone-chart path: chain θ-unwrap, the like-for-like d(T) budget
    /// (the fossil slivers' own certified bound), and the apex guard.
    #[test]
    fn refill_fan_hole_cone_chart_unwraps_and_respects_the_budget() {
        let half_angle = 0.4f64;
        let tan = half_angle.tan();
        let on_cone = |theta: f64, z: f64| {
            // ortho_basis(+z) is deterministic; evaluate through the chart
            // itself so the fixture matches project() exactly.
            let chart = crate::stage4_project::SurfaceChart::Cone {
                apex: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                e1: [1.0, 0.0, 0.0],
                e2: [0.0, 1.0, 0.0],
                tan_half: tan,
            };
            chart.lift(cad_primitives::Point2::new(theta, z))
        };
        let surface = Surface::Cone {
            apex: Point3::new(0.0, 0.0, 0.0),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            half_angle,
        };
        let mesh = Mesh {
            verts: vec![
                on_cone(0.00, 2.0),  // 0 = dropped corner (on the lower rim)
                on_cone(0.30, 2.6),  // 1 upper link
                on_cone(-0.10, 2.6), // 2 upper link (θ zigzag)
                on_cone(0.12, 2.0),  // 3 = kept corner
                on_cone(0.06, 1.9),  // 4 = victim below the rim
            ],
            tris: vec![[4, 0, 1], [4, 1, 2], [4, 2, 3]],
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3, 4]],
            tris: vec![0, 1, 2],
            surface,
        };
        let (link, fan): (Vec<u32>, Vec<u32>) = (vec![0, 1, 2, 3], vec![0, 1, 2]);
        let fill = refill_fan_hole(&mesh, 0, &patch, &link[1..], &fan).expect("cone fill");
        assert_eq!(fill.len(), 1, "triangle polygon fills with one triangle");
        let pos = |v: u32| mesh.verts[v as usize];
        let want = area_vector(&[[4, 0, 1], [4, 1, 2], [4, 2, 3]], &pos);
        assert!(dot3(want, area_vector(&fill, &pos)) > 0.0);
        // A polygon touching the apex station refuses loudly.
        let mut apex_mesh = mesh.clone();
        apex_mesh.verts[1] = Point3::new(0.0, 0.0, 0.0);
        match refill_fan_hole(&apex_mesh, 0, &patch, &link[1..], &fan) {
            Err(ConstructError::ApexInPatch { .. }) => {}
            other => panic!("apex polygon must refuse, got {other:?}"),
        }
    }

    /// §4.5.1 inc-2c-3b-3 — the fan-local Torus chart (always on since
    /// inc-3a). The window straddles BOTH seams (θ = π azimuth AND φ = π
    /// tube angle), so raw `atan2` coordinates jump a full turn between chain
    /// neighbours in each coordinate — the double chain-unwrap is what makes
    /// the CDT boundary simple. (The knob-off half — the pre-flip R0074
    /// `NonPlanarPatch` wall — went with the `YANG_441_TORUS_CHART` knob,
    /// deleted 2026-10-16.)
    #[test]
    fn refill_fan_hole_torus_chart_double_unwraps_across_both_seams() {
        let (major, minor) = (10.0, 2.0);
        let chart = crate::stage4_project::SurfaceChart::Torus {
            center: [0.0, 0.0, 0.0],
            axis: [0.0, 0.0, 1.0],
            e1: [1.0, 0.0, 0.0],
            e2: [0.0, 1.0, 0.0],
            major,
            minor,
        };
        let on_torus = |theta: f64, phi: f64| chart.lift(cad_primitives::Point2::new(theta, phi));
        let surface = Surface::Torus {
            center: Point3::new(0.0, 0.0, 0.0),
            axis_dir: Vector3::new(0.0, 0.0, 1.0),
            major_radius: major,
            minor_radius: minor,
        };
        let pi = std::f64::consts::PI;
        let mesh = Mesh {
            verts: vec![
                on_torus(pi - 0.30, pi - 0.25), // 0 link end (θ, φ both below seam)
                on_torus(pi + 0.25, pi - 0.30), // 1 link (θ crosses the seam)
                on_torus(pi + 0.30, pi + 0.25), // 2 link (φ crosses the seam too)
                on_torus(pi - 0.25, pi + 0.30), // 3 link end (θ back across)
                on_torus(pi - 0.02, pi + 0.02), // 4 = the phantom (victim mid-window)
                // 5 = the corridor mint replacing it — at the SAME station, so
                // the fill reproduces the fossil's own granularity exactly and
                // the like-for-like budget is met with equality (the test pins
                // the chart/unwrap/budget plumbing; mint placement is the
                // planner's business).
                on_torus(pi - 0.02, pi + 0.02),
            ],
            tris: vec![[4, 0, 1], [4, 1, 2], [4, 2, 3]],
        };
        let patch = SplicePatch {
            cycles: vec![vec![0, 1, 2, 3, 4]],
            tris: vec![0, 1, 2],
            surface,
        };
        let fan: Vec<u32> = vec![0, 1, 2];
        // The far-arm polygon shape (§3j): the link plus the corridor path
        // closing the hole where the phantom sat — same footprint, same
        // density, so the like-for-like budget is satisfiable.
        let polygon = [0u32, 1, 2, 3, 5];
        let fill = refill_fan_hole(&mesh, 0, &patch, &polygon, &fan).expect("torus fill");
        assert_eq!(fill.len(), 3, "pentagon fills with three triangles");
        assert!(
            fill.iter().any(|t| t.contains(&5)),
            "the mint must appear in the fill"
        );
        let pos = |v: u32| mesh.verts[v as usize];
        let want = area_vector(&[[4, 0, 1], [4, 1, 2], [4, 2, 3]], &pos);
        assert!(dot3(want, area_vector(&fill, &pos)) > 0.0);
    }

    fn make_distinct_planes_brep(normals: &[[f64; 3]]) -> crate::brep::BRep {
        use crate::brep::{BRep, BRepEdge, BRepFace, BRepVertex};
        let mut verts = Vec::with_capacity(normals.len() * 3);
        let mut edges = Vec::with_capacity(normals.len() * 3);
        let mut faces = Vec::with_capacity(normals.len());
        for &n in normals {
            let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
            let nu = [n[0] / len, n[1] / len, n[2] / len];
            let axis = if nu[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let mut e1 = [
                nu[1] * axis[2] - nu[2] * axis[1],
                nu[2] * axis[0] - nu[0] * axis[2],
                nu[0] * axis[1] - nu[1] * axis[0],
            ];
            let l1 = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
            e1 = [e1[0] / l1, e1[1] / l1, e1[2] / l1];
            let e2 = [
                nu[1] * e1[2] - nu[2] * e1[1],
                nu[2] * e1[0] - nu[0] * e1[2],
                nu[0] * e1[1] - nu[1] * e1[0],
            ];
            let v_base = verts.len() as u32;
            verts.push(BRepVertex {
                point: Point3::new(0.0, 0.0, 0.0),
            });
            verts.push(BRepVertex {
                point: Point3::new(e1[0], e1[1], e1[2]),
            });
            verts.push(BRepVertex {
                point: Point3::new(e2[0], e2[1], e2[2]),
            });
            let e_base = edges.len() as u32;
            edges.push(BRepEdge {
                start: v_base,
                end: v_base + 1,
                curve: Curve::LineSegment,
            });
            edges.push(BRepEdge {
                start: v_base + 1,
                end: v_base + 2,
                curve: Curve::LineSegment,
            });
            edges.push(BRepEdge {
                start: v_base + 2,
                end: v_base,
                curve: Curve::LineSegment,
            });
            faces.push(BRepFace {
                surface: Surface::Plane {
                    normal: cad_primitives::Vector3::new(nu[0], nu[1], nu[2]),
                    d: 0.0,
                },
                outer_loop: vec![e_base, e_base + 1, e_base + 2],
                inner_loops: Vec::new(),
                reversed: false,
            });
        }
        BRep::new(verts, edges, faces).expect("distinct-planes test brep")
    }

    /// Yang §4.4.1 Fig. 11(a) (`refs/text/yang2025_hybrid_boolean.txt:546-571`,
    /// matrix `4.4-12`): `update_patches_ex` splits boundary edges carrying
    /// relocated curve vertices inside the per-patch update — resolving the
    /// closed 8-triangle mutual-degenerate pillow to the 8-triangle `a-bl-bh-c`
    /// chain while rejecting equal-parameter ties and the R0038 same-apex
    /// double-cover fan.
    #[test]
    fn update_patches_fig11a_declines_zero_area_pair_tied_and_same_apex_loudly() {
        use crate::brep::{InputId, TriangleAttribution, TriangleSideLabel, TriangleSideLabelMap};
        let normals_a = [
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 1.0],
            [1.0, 0.0, 1.0],
            [0.0, -1.0, 1.0],
            [-1.0, 0.0, 1.0],
            [1.0, 1.0, 1.0],
            [-1.0, 1.0, 1.0],
            [0.0, 0.0, -1.0],
        ];
        let brep_a = make_distinct_planes_brep(&normals_a);
        let brep_b = make_distinct_planes_brep(&normals_a);

        let d = 1.0e-13;
        let pillow_verts = vec![
            Point3::new(0.0, 0.0, 0.0),  // 0 = a
            Point3::new(1.0, 0.0, 0.0),  // 1 = c
            Point3::new(0.25, d, 0.0),   // 2 = bl
            Point3::new(0.6, -d, 0.0),   // 3 = bh
            Point3::new(0.5, 1.0, 0.0),  // 4 = NL apex
            Point3::new(0.5, -1.0, 0.0), // 5 = NH apex
        ];
        let pillow_tris = vec![
            [0, 2, 4], // 0 M1
            [1, 4, 2], // 1 NL -> (A, 7)
            [1, 2, 0], // 2 T1 (degen, off = bl)
            [3, 1, 0], // 3 T2 (degen, off = bh)
            [3, 0, 5], // 4 NH -> (B, 3)
            [1, 3, 5], // 5 M2
            [5, 0, 4], // 6 E1
            [4, 1, 5], // 7 E2
        ];
        let pillow_attrs = vec![
            Some(TriangleAttribution {
                input: InputId::A,
                face: 0,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 7,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 3,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 2,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 4,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 5,
            }),
        ];
        let mk_labels = |n: usize| TriangleSideLabelMap {
            labels: (0..n)
                .map(|i| TriangleSideLabel {
                    cherchi_patch: i as u32,
                    inside: [false, false],
                    surface: [true, false],
                    sheet_opposite: None,
                })
                .collect(),
        };
        let moved: std::collections::HashSet<u32> = [2u32, 3u32].into_iter().collect();

        // 1. The pillow's degenerate pair sits on two zero-area single-triangle
        //    patches (A face 1, B face 1): no CDT of a collapsed polygon exists,
        //    and there is no local repair arm (retired with the §4.4.1(a)
        //    unzip). The update declines the coupled component atomically —
        //    the mesh stays closed and untouched — and the degenerate pair
        //    reaches the loud `DegenerateTriangle` STOP the §4.5.2 loop refines.
        let mut mesh = Mesh::new(pillow_verts.clone(), pillow_tris.clone());
        let mut attr = TriangleAttributionMap {
            attributions: pillow_attrs.clone(),
        };
        let mut sl = mk_labels(8);
        let _ = update_patches_ex(
            &mut mesh, &mut attr, &mut sl, &brep_a, &brep_b, false, &moved, None,
        );
        assert!(
            directed_boundary(&mesh.tris).is_empty(),
            "pillow must stay closed"
        );
        assert!(
            mesh.tris.contains(&[1, 2, 0]) && mesh.tris.contains(&[3, 1, 0]),
            "the declined pair is left for the STOP, not half-split"
        );
        assert!(
            matches!(
                crate::stage4_correct::validate_relocated_triangles(&mesh, &attr, &moved),
                Err(crate::errors::YangError::Stage4RegionInvalid {
                    reason: crate::errors::Stage4InvalidReason::DegenerateTriangle,
                    ..
                })
            ),
            "the unresolved mutual pair must trigger the loud DegenerateTriangle STOP"
        );

        // 2. Tied parameters along a->c leave chain order ambiguous -> Fig. 11(a)
        //    refuses to split `(0, 1)`, keeping the mesh watertight and leaving
        //    both degenerate triangles for `validate_relocated_triangles` to STOP loudly.
        let mut tied_verts = pillow_verts;
        tied_verts[2] = Point3::new(0.6, d, 0.0);
        let mut tied_mesh = Mesh::new(tied_verts, pillow_tris);
        let mut tied_attr = TriangleAttributionMap {
            attributions: pillow_attrs,
        };
        let mut tied_sl = mk_labels(8);
        let _ = update_patches_ex(
            &mut tied_mesh,
            &mut tied_attr,
            &mut tied_sl,
            &brep_a,
            &brep_b,
            false,
            &moved,
            None,
        );
        assert!(
            directed_boundary(&tied_mesh.tris).is_empty(),
            "tied decline must not leave a half-split boundary"
        );
        assert!(
            tied_mesh.tris.contains(&[1, 2, 0]) && tied_mesh.tris.contains(&[3, 1, 0]),
            "equal-parameter tie must leave both degenerate triangles unsplit"
        );
        assert!(
            matches!(
                crate::stage4_correct::validate_relocated_triangles(&tied_mesh, &tied_attr, &moved),
                Err(crate::errors::YangError::Stage4RegionInvalid {
                    reason: crate::errors::Stage4InvalidReason::DegenerateTriangle,
                    ..
                })
            ),
            "unresolved tied pair must trigger loud DegenerateTriangle STOP"
        );

        // 3. Same-apex fan (R0038): NL and NH share apex 4, which would double-cover
        //    {2, 3, 4} with opposite-winding triangles -> declined cleanly, loud STOP.
        let dy = 1.0e-13;
        let apex_verts = vec![
            Point3::new(0.0, 0.0, 0.0),  // 0 = a
            Point3::new(1.0, 0.0, 0.0),  // 1 = c
            Point3::new(0.41, dy, 0.0),  // 2 = bl
            Point3::new(0.68, -dy, 0.0), // 3 = bh
            Point3::new(0.5, 1.0, 0.0),  // 4 = shared apex
            Point3::new(0.5, -1.0, 0.0), // 5 = distinct apex
        ];
        let same_apex_tris = vec![
            [1, 2, 0], // T1
            [3, 1, 0], // T2
            [1, 4, 2], // NL (apex 4)
            [3, 0, 4], // NH (same apex 4)
        ];
        let fan_attrs = vec![
            Some(TriangleAttribution {
                input: InputId::A,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 2,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 3,
            }),
        ];
        let mut same_mesh = Mesh::new(apex_verts.clone(), same_apex_tris);
        let mut same_attr = TriangleAttributionMap {
            attributions: fan_attrs.clone(),
        };
        let mut same_sl = mk_labels(4);
        assert_eq!(
            update_patches_ex(
                &mut same_mesh,
                &mut same_attr,
                &mut same_sl,
                &brep_a,
                &brep_b,
                false,
                &moved,
                None
            ),
            0,
            "same-apex fan must be rejected to prevent double-cover fold"
        );
        assert!(
            matches!(
                crate::stage4_correct::validate_relocated_triangles(&same_mesh, &same_attr, &moved),
                Err(crate::errors::YangError::Stage4RegionInvalid {
                    reason: crate::errors::Stage4InvalidReason::DegenerateTriangle,
                    ..
                })
            ),
            "rejected same-apex fan must trigger loud DegenerateTriangle STOP"
        );
        // Re-apex NH to distinct vertex 5: still two zero-area single-triangle
        // patches with no CDT, and no local arm — declined, mesh unchanged,
        // loud STOP.
        let two_sided_tris = vec![[1, 2, 0], [3, 1, 0], [1, 4, 2], [3, 0, 5]];
        let mut ok_mesh = Mesh::new(apex_verts, two_sided_tris.clone());
        let mut ok_attr = TriangleAttributionMap {
            attributions: fan_attrs,
        };
        let mut ok_sl = mk_labels(4);
        let _ = update_patches_ex(
            &mut ok_mesh,
            &mut ok_attr,
            &mut ok_sl,
            &brep_a,
            &brep_b,
            false,
            &moved,
            None,
        );
        assert_eq!(
            ok_mesh.tris, two_sided_tris,
            "declined component left untouched"
        );
        assert!(matches!(
            crate::stage4_correct::validate_relocated_triangles(&ok_mesh, &ok_attr, &moved),
            Err(crate::errors::YangError::Stage4RegionInvalid {
                reason: crate::errors::Stage4InvalidReason::DegenerateTriangle,
                ..
            })
        ));
    }

    /// A patch `merge_same_plane_patches` made of two input faces on one
    /// plane (B:0 and B:1, the base of a pyramid whose sides are A's) is
    /// updated one face at a time, each part on its own surface
    /// (`refs/text/yang2025_hybrid_boolean.txt:559-560`), where the update
    /// refused it whole as a mixed attribution.
    #[test]
    fn a_patch_of_two_faces_on_one_plane_is_updated_face_by_face() {
        use crate::brep::{InputId, TriangleAttribution, TriangleSideLabelMap};
        let brep_a = make_distinct_planes_brep(&[
            [0.0, -1.0, 0.5],
            [1.0, 0.0, 0.5],
            [0.0, 1.0, 0.5],
            [-1.0, 0.0, 0.5],
        ]);
        let brep_b = make_distinct_planes_brep(&[[0.0, 0.0, -1.0], [0.0, 0.0, -1.0]]);
        let mut mesh = Mesh::new(
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
                Point3::new(0.5, 0.5, 1.0),
            ],
            vec![
                [0, 2, 1],
                [0, 3, 2],
                [0, 1, 4],
                [1, 2, 4],
                [2, 3, 4],
                [3, 0, 4],
            ],
        );
        let at = |input, face| Some(TriangleAttribution { input, face });
        let mut attr = TriangleAttributionMap {
            attributions: vec![
                at(InputId::B, 0),
                at(InputId::B, 1),
                at(InputId::A, 0),
                at(InputId::A, 1),
                at(InputId::A, 2),
                at(InputId::A, 3),
            ],
        };
        let mut side_labels = TriangleSideLabelMap {
            labels: vec![Default::default(); 6],
        };
        let adjacency = crate::stage5_topology::triangle_adjacency(&mesh);
        let merged = crate::stage4_correct::merge_same_plane_patches(
            crate::stage5_topology::flood_fill_patches_with_side_labels(
                &mesh, &attr, None, &adjacency,
            ),
            &adjacency,
            &brep_a,
            &brep_b,
        );
        assert_eq!(merged.len(), 5, "the base is one patch of two faces");

        let applied = update_patches_ex(
            &mut mesh,
            &mut attr,
            &mut side_labels,
            &brep_a,
            &brep_b,
            false,
            &std::collections::HashSet::new(),
            None,
        );
        assert_eq!(applied, 6, "four sides and the two faces of the base");
        let base_faces: BTreeSet<u32> = attr
            .attributions
            .iter()
            .flatten()
            .filter(|t| t.input == InputId::B)
            .map(|t| t.face)
            .collect();
        assert_eq!(
            base_faces,
            BTreeSet::from([0, 1]),
            "each part keeps its face"
        );
        assert_eq!(
            directed_boundary(&mesh.tris),
            vec![],
            "the shell stays closed"
        );
    }

    /// Pin for I3b customer `R0063` (`specs/yang_442_classify_after_update.md` §3(d)):
    /// two dropped cutter patches `(B, 0)` and `(B, 1)` meet along planar crease
    /// `(0, 2)` at 90°, and junction relocation seats vertex `1` at `t = 0.8026`
    /// on `(0, 2)`, leaving opposite-winding collinear degenerate pair `[0, 2, 1]`
    /// and `[1, 2, 0]` with no non-degenerate partner on `(0, 2)`. Under
    /// `update_patches_ex(..., full_arrangement = true, ...)`, both planar patches
    /// split their crease boundary edge `(0, 2)` at `1` during CDT, eliminating
    /// both degenerate triangles and keeping `M_A` and `M_B` closed 2-manifolds,
    /// invariant under arbitrary vertex renumbering.
    #[test]
    fn update_patches_fig11a_splits_r0063_planar_crease_opposite_winding_pair() {
        use crate::brep::{InputId, TriangleAttribution, TriangleSideLabel, TriangleSideLabelMap};
        let brep_a = make_distinct_planes_brep(&[
            [0.0, 0.0, -1.0],
            [0.0, -1.0, 0.0],
            [-1.0, 1.0, 0.0],
            [1.0, 0.0, 1.0],
        ]);
        let brep_b = make_distinct_planes_brep(&[
            [0.0, 0.0, -1.0], // face 0: z = 0 plane
            [0.0, -1.0, 0.0], // face 1: y = 0 plane
            [0.0, 1.0, 1.0],  // face 2: closing slant
            [-1.0, 0.0, 1.0], // face 3: closing slant
            [1.0, 0.0, 1.0],  // face 4: closing slant
        ]);
        let base_verts = vec![
            Point3::new(0.0, 0.0, 0.0),    // 0: crease start
            Point3::new(0.8026, 0.0, 0.0), // 1: relocated junction on crease (0, 2)
            Point3::new(1.0, 0.0, 0.0),    // 2: crease end
            Point3::new(0.5, 1.0, 0.0),    // 3: B face 0 apex (z = 0)
            Point3::new(0.5, 0.0, 1.0),    // 4: B face 1 apex (y = 0)
            Point3::new(2.0, 0.0, 0.0),    // 5..8: disjoint closed tetrahedron A
            Point3::new(3.0, 0.0, 0.0),
            Point3::new(2.5, 1.0, 0.0),
            Point3::new(2.5, 0.3, 1.0),
        ];
        let base_tris = vec![
            [0, 2, 1], // 0: B face 0 degen flap
            [0, 1, 3], // 1: B face 0
            [1, 2, 3], // 2: B face 0
            [1, 2, 0], // 3: B face 1 opposite-winding degen flap
            [0, 4, 1], // 4: B face 1
            [1, 4, 2], // 5: B face 1
            [2, 4, 3], // 6: B face 2
            [0, 3, 4], // 7: B face 3
            [5, 7, 6],
            [5, 6, 8],
            [6, 7, 8],
            [7, 5, 8],
        ];
        let base_attr = vec![
            Some(TriangleAttribution {
                input: InputId::B,
                face: 0,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 0,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 0,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 2,
            }),
            Some(TriangleAttribution {
                input: InputId::B,
                face: 3,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 0,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 1,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 2,
            }),
            Some(TriangleAttribution {
                input: InputId::A,
                face: 3,
            }),
        ];
        let b_dropped = TriangleSideLabel {
            cherchi_patch: 10,
            inside: [true, false],
            surface: [false, true],
            sheet_opposite: None,
        };
        let a_kept = TriangleSideLabel {
            cherchi_patch: 20,
            inside: [false, false],
            surface: [true, false],
            sheet_opposite: None,
        };
        let base_labels = vec![
            b_dropped, b_dropped, b_dropped, b_dropped, b_dropped, b_dropped, b_dropped, b_dropped,
            a_kept, a_kept, a_kept, a_kept,
        ];

        let run_with_perm = |perm: &[u32; 9]| -> BTreeSet<([i64; 3], [i64; 3], [i64; 3])> {
            let mut verts = vec![Point3::new(0.0, 0.0, 0.0); 9];
            for (old_v, &new_v) in perm.iter().enumerate() {
                verts[new_v as usize] = base_verts[old_v];
            }
            let tris: Vec<[u32; 3]> = base_tris
                .iter()
                .map(|t| {
                    [
                        perm[t[0] as usize],
                        perm[t[1] as usize],
                        perm[t[2] as usize],
                    ]
                })
                .collect();
            let mut mesh = Mesh::new(verts, tris);
            let mut attr = TriangleAttributionMap {
                attributions: base_attr.clone(),
            };
            let mut side_labels = TriangleSideLabelMap {
                labels: base_labels.clone(),
            };
            let moved: std::collections::HashSet<u32> = [perm[1]].into_iter().collect();

            let applied = update_patches_ex(
                &mut mesh,
                &mut attr,
                &mut side_labels,
                &brep_a,
                &brep_b,
                true,
                &moved,
                None,
            );
            assert_eq!(
                applied, 2,
                "both crease-sharing planar patches (B,0) and (B,1) must rebuild"
            );
            for &t in &mesh.tris {
                assert!(
                    !crate::stage4_correct::tri_is_degenerate(
                        mesh.verts[t[0] as usize].as_array(),
                        mesh.verts[t[1] as usize].as_array(),
                        mesh.verts[t[2] as usize].as_array(),
                    ),
                    "degenerate crease flap {t:?} survived Fig. 11(a) update"
                );
            }
            crate::stage4_relocate::check_watertight_2manifold_per_operand(
                &mesh,
                &attr,
                &side_labels,
                false,
                None,
            )
            .expect("both operand shells must remain closed 2-manifolds after crease split");

            let quant = |p: Point3| -> [i64; 3] {
                let a = p.as_array();
                [
                    (a[0] * 1.0e12).round() as i64,
                    (a[1] * 1.0e12).round() as i64,
                    (a[2] * 1.0e12).round() as i64,
                ]
            };
            mesh.tris
                .iter()
                .map(|&t| {
                    let mut pts = [
                        quant(mesh.verts[t[0] as usize]),
                        quant(mesh.verts[t[1] as usize]),
                        quant(mesh.verts[t[2] as usize]),
                    ];
                    let min_i = (0..3).min_by_key(|&i| pts[i]).unwrap();
                    pts.rotate_left(min_i);
                    (pts[0], pts[1], pts[2])
                })
                .collect()
        };

        let id_tris = run_with_perm(&[0, 1, 2, 3, 4, 5, 6, 7, 8]);
        let rev_tris = run_with_perm(&[8, 7, 6, 5, 4, 3, 2, 1, 0]);
        assert_eq!(
            id_tris, rev_tris,
            "Fig. 11(a) crease split must produce identical 3D triangles under reversed vertex numbering"
        );
    }

    // ---- Fig. 11(a) on a boundary chain out of order ---------------------

    /// A chain along y = 0 walked q → p → b, with the relocated q (v0) at
    /// x = 0.6, p (v1) at x = 0.4 and b (v2) at x = 1: q lies inside (p, b).
    fn chain_fold_mesh() -> (Mesh, Vec<(u32, u32)>) {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.6, 0.0, 0.0),
                Point3::new(0.4, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.6, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 4], [1, 2, 3], [1, 3, 4]],
        };
        (mesh, vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)])
    }

    #[test]
    fn a_relocated_point_past_the_next_chain_vertex_splits_the_edge_it_lies_on() {
        let (mesh, cycle) = chain_fold_mesh();
        let moved: std::collections::HashSet<u32> = [0u32].into();
        let mut splits: Fig11aSplitMap = BTreeMap::new();
        let folds = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&cycle),
            &|_, _| false,
            &mut splits,
        );
        assert_eq!(folds, BTreeMap::from([((1, 2), (1, 0, true))]));
        assert_eq!(splits, BTreeMap::from([((1, 2), (vec![0], [true, true]))]));
        // The cancel then takes p out of the walk: q → b → …
        let mut used = BTreeSet::new();
        assert_eq!(
            split_cycle_with_hairpin_cancel(&cycle, [true, true], &splits, &mut used),
            vec![0, 2, 3, 4]
        );
        assert_eq!(used, BTreeSet::from([(1, 2)]));
        // The same chain walked the other way (the holder across the crease)
        // names the same edge.
        let back: Vec<(u32, u32)> = cycle.iter().rev().map(|&(s, e)| (e, s)).collect();
        let mut again: Fig11aSplitMap = BTreeMap::new();
        let folds_back = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&back),
            &|_, _| false,
            &mut again,
        );
        assert_eq!(folds_back, folds);
        assert_eq!(again, splits);
    }

    /// A chain along y = 0 walked q → p₁ → p₂ → b, with the relocated q (v0)
    /// at x = 0.6, p₁ (v1) at 0.2, p₂ (v2) at 0.4 and b (v3) at 1: q has
    /// passed both and lies inside (p₂, b).
    fn chain_fold_past_two_mesh() -> (Mesh, Vec<(u32, u32)>) {
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.6, 0.0, 0.0),
                Point3::new(0.2, 0.0, 0.0),
                Point3::new(0.4, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.2, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 5], [1, 2, 5], [2, 3, 4], [2, 4, 5]],
        };
        (mesh, vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)])
    }

    #[test]
    fn a_relocated_point_past_two_chain_vertices_splits_both_edges() {
        let (mesh, cycle) = chain_fold_past_two_mesh();
        let moved: std::collections::HashSet<u32> = [0u32].into();
        let mut splits: Fig11aSplitMap = BTreeMap::new();
        let folds = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&cycle),
            &|_, _| false,
            &mut splits,
        );
        // The edge that contains q takes q; the edge q's move stretched over
        // p₂ takes p₂.
        assert_eq!(
            splits,
            BTreeMap::from([
                ((0, 1), (vec![2], [true, true])),
                ((2, 3), (vec![0], [true, true])),
            ])
        );
        assert_eq!(
            folds,
            BTreeMap::from([((0, 1), (1, 0, true)), ((2, 3), (2, 0, true))])
        );
        // The walk out and back cancels edge for edge: q → b → …
        let mut used = BTreeSet::new();
        assert_eq!(
            split_cycle_with_hairpin_cancel(&cycle, [true, true], &splits, &mut used),
            vec![0, 3, 4, 5]
        );
        assert_eq!(used, BTreeSet::from([(0, 1), (2, 3)]));
        // The holder across the crease walks the chain the other way and
        // names the same two edges.
        let back: Vec<(u32, u32)> = cycle.iter().rev().map(|&(s, e)| (e, s)).collect();
        let mut again: Fig11aSplitMap = BTreeMap::new();
        let folds_back = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&back),
            &|_, _| false,
            &mut again,
        );
        assert_eq!(folds_back, folds);
        assert_eq!(again, splits);
        let mut used = BTreeSet::new();
        assert_eq!(
            split_cycle_with_hairpin_cancel(&back, [true, true], &again, &mut used),
            vec![0, 5, 4, 3]
        );
    }

    #[test]
    fn a_relocated_point_past_three_chain_vertices_cancels_the_whole_walk() {
        // q (v0) at 0.6 past p₁ (v1) at 0.1, p₂ (v2) at 0.25 and p₃ (v3) at
        // 0.4; b (v4) at 1.
        let mesh = Mesh {
            verts: vec![
                Point3::new(0.6, 0.0, 0.0),
                Point3::new(0.1, 0.0, 0.0),
                Point3::new(0.25, 0.0, 0.0),
                Point3::new(0.4, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.1, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 6], [1, 2, 6], [2, 3, 6], [3, 4, 5], [3, 5, 6]],
        };
        let cycle = vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 0)];
        let moved: std::collections::HashSet<u32> = [0u32].into();
        let mut splits: Fig11aSplitMap = BTreeMap::new();
        let folds = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&cycle),
            &|_, _| false,
            &mut splits,
        );
        // The long edge (0, 1) holds p₃ then p₂ from its lower end, q.
        assert_eq!(
            splits,
            BTreeMap::from([
                ((0, 1), (vec![3, 2], [true, true])),
                ((3, 4), (vec![0], [true, true])),
            ])
        );
        // Its split removes two vertices, so it names no single one.
        assert_eq!(folds, BTreeMap::from([((3, 4), (3, 0, true))]));
        let mut used = BTreeSet::new();
        assert_eq!(
            split_cycle_with_hairpin_cancel(&cycle, [true, true], &splits, &mut used),
            vec![0, 4, 5, 6]
        );
    }

    #[test]
    fn a_point_past_two_vertices_is_not_read_where_the_rule_does_not_hold() {
        let (mesh, cycle) = chain_fold_past_two_mesh();
        let seed = |mesh: &Mesh,
                    moved: &[u32],
                    cycle: &Vec<(u32, u32)>,
                    isect: &dyn Fn(u32, u32) -> bool| {
            let moved: std::collections::HashSet<u32> = moved.iter().copied().collect();
            let mut splits: Fig11aSplitMap = BTreeMap::new();
            let folds = seed_fig11a_chain_folds(
                mesh,
                None,
                &moved,
                std::iter::once(cycle),
                isect,
                &mut splits,
            );
            (folds, splits)
        };
        let nothing = (BTreeMap::new(), BTreeMap::new());
        // A passed vertex beyond the second was relocated itself: with p₃ at
        // x = 0.5 between p₂ and b, and moved.
        let longer = Mesh {
            verts: vec![
                Point3::new(0.6, 0.0, 0.0),
                Point3::new(0.2, 0.0, 0.0),
                Point3::new(0.4, 0.0, 0.0),
                Point3::new(0.5, 0.0, 0.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 1.0, 0.0),
                Point3::new(0.2, 1.0, 0.0),
            ],
            tris: vec![[0, 1, 6], [1, 2, 6], [2, 3, 6], [3, 4, 5], [3, 5, 6]],
        };
        let longer_cycle = vec![(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 0)];
        assert_eq!(
            seed(&longer, &[0, 3], &longer_cycle, &|_, _| false),
            nothing
        );
        // The edge that contains q is an intersection edge.
        assert_eq!(
            seed(&mesh, &[0], &cycle, &|s, e| (s.min(e), s.max(e)) == (2, 3)),
            nothing
        );
        // The second passed vertex is a model vertex: a third boundary edge
        // meets it.
        let spur = vec![(2, 4), (4, 5), (5, 2)];
        let moved: std::collections::HashSet<u32> = [0u32].into();
        let mut splits: Fig11aSplitMap = BTreeMap::new();
        let folds = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            [&cycle, &spur].into_iter(),
            &|_, _| false,
            &mut splits,
        );
        assert_eq!((folds, splits), nothing);
        // q is not inside the edge beyond p₂: b is short of it.
        let mut short = mesh.clone();
        short.verts[3] = Point3::new(0.5, 0.0, 0.0);
        assert_eq!(seed(&short, &[0], &cycle, &|_, _| false), nothing);
    }

    #[test]
    fn a_split_a_degenerate_triangle_already_seeded_is_kept_as_it_is() {
        let (mesh, cycle) = chain_fold_mesh();
        let moved: std::collections::HashSet<u32> = [0u32].into();
        let mut splits: Fig11aSplitMap = BTreeMap::from([((1, 2), (vec![0], [true, false]))]);
        let folds = seed_fig11a_chain_folds(
            &mesh,
            None,
            &moved,
            std::iter::once(&cycle),
            &|_, _| false,
            &mut splits,
        );
        assert_eq!(folds, BTreeMap::from([((1, 2), (1, 0, false))]));
        assert_eq!(splits, BTreeMap::from([((1, 2), (vec![0], [true, false]))]));
    }

    #[test]
    fn a_chain_fold_is_not_read_where_the_rule_does_not_hold() {
        let (mesh, cycle) = chain_fold_mesh();
        let seed = |mesh: &Mesh,
                    moved: &[u32],
                    cycle: &Vec<(u32, u32)>,
                    isect: &dyn Fn(u32, u32) -> bool| {
            let moved: std::collections::HashSet<u32> = moved.iter().copied().collect();
            let mut splits: Fig11aSplitMap = BTreeMap::new();
            let folds = seed_fig11a_chain_folds(
                mesh,
                None,
                &moved,
                std::iter::once(cycle),
                isect,
                &mut splits,
            );
            (folds, splits)
        };
        let nothing = (BTreeMap::new(), BTreeMap::new());
        // The point inside the long edge was not relocated.
        assert_eq!(seed(&mesh, &[3], &cycle, &|_, _| false), nothing);
        // The middle vertex was relocated itself.
        assert_eq!(seed(&mesh, &[0, 1], &cycle, &|_, _| false), nothing);
        // One of the two edges is an intersection edge, not a boundary curve.
        assert_eq!(
            seed(&mesh, &[0], &cycle, &|s, e| (s.min(e), s.max(e)) == (0, 1)),
            nothing
        );
        // A third boundary edge at the middle vertex: a model vertex.
        let mut branched = cycle.clone();
        branched.extend([(1, 3), (3, 1)]);
        assert_eq!(seed(&mesh, &[0], &branched, &|_, _| false), nothing);
        // The chain is in order: q before p.
        let mut in_order = mesh.clone();
        in_order.verts[0] = Point3::new(0.2, 0.0, 0.0);
        assert_eq!(seed(&in_order, &[0], &cycle, &|_, _| false), nothing);
        // Out and back to the same point: a crack, not a fold.
        let mut crack = mesh.clone();
        crack.verts[0] = Point3::new(1.0, 0.0, 0.0);
        assert_eq!(seed(&crack, &[0], &cycle, &|_, _| false), nothing);
    }
}

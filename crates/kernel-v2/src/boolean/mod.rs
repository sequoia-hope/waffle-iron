//! Boolean delegation to yang-rs (PR-KV3 planar, PR-KV5b curved).
//!
//! kernel-v2 does NOT implement boolean labeling — that is `cherchi-rs` via
//! `yang-rs` (crate hard rule: this crate's only kernel-rewrite deps are
//! `cad-primitives` and `yang-rs`). This module is the **boundary**: it
//! converts a kernel-v2 solid to yang-rs's own `BRep` input type, invokes
//! `yang_rs::boolean` with the production native backend, and reassembles
//! yang-rs's output `BRep` into a kernel-v2 solid that passes the full
//! [`crate::validate::validate_solid`] invariant set. Per yang-rs's scope
//! rules the conversion lives HERE, on the kernel-v2 side of the boundary —
//! yang-rs never imports kernel-v2's types.
//!
//! ## The three conversion functions
//!
//! - [`to_yang_brep`] — kernel-v2 arena solid → `yang_rs::BRep`. Planar
//!   faces convert per-loop as in PR-KV3. CANONICAL cylinder solids
//!   (PR-KV5b): the KV5a vertex-anchored topology converts to exactly the
//!   yang-rs M5 fixture shape — SHARED full-circle rim edges (each
//!   referenced by its cap loop and the lateral loop, normal = the cap's
//!   outward normal) and a shared seam edge appearing twice in the lateral
//!   loop. Sharing is REQUIRED: yang Stage 1 builds one cached rim ring per
//!   circle edge index and the lateral stitches to the caps' rings — split
//!   edges would tessellate non-watertight. PARTIAL curved faces (arc
//!   edges, non-canonical laterals — the shape a previous curved boolean
//!   produced) cannot re-enter yang Stage 1 (`BRep::new` requires laterals
//!   with exactly 2 full circle rims) and are rejected with the typed
//!   [`KernelV2Error::UnsupportedCurvedBoolean`].
//! - [`from_yang_brep`] — yang-rs *output* `BRep` → kernel-v2 solid.
//!   PR-KV5b vocabulary, established by the survey
//!   (`tests/kv5b_survey.rs`): `Plane` + `Cylinder` surfaces (`reversed`
//!   only on cylinder cavity walls), `LineSegment` + `Circle` edges where
//!   `start != end` circles are MINOR ARCS of the exact intersection
//!   circles ([`crate::arena::Curve::Arc`]), plus the full
//!   (`start == end`) circles of the canonical M5 shape for the mechanical
//!   round-trip. Anything else — `Ellipse`/`Parabola`/`Hyperbola` (oblique
//!   sections), near-half-circle arcs (minor side ambiguous) — is the
//!   typed, NAMED [`KernelV2Error::UnsupportedBooleanOutputCurve`];
//!   `Sphere`/`Cone` surfaces stay
//!   [`KernelV2Error::UnsupportedBooleanOutputSurface`].
//! - [`boolean_op`] — the composition: convert both inputs, run
//!   `yang_rs::boolean(a, b, op, native_backend)`, reassemble the output.
//!
//! ## Reassembly strategy: direct arena assembler (documented decision)
//!
//! `from_yang_brep` rebuilds topology with a **direct arena assembler**
//! (validated afterward by `validate_solid`), not an Euler-operator
//! sequence. Rationale: yang-rs output is a *face soup with arbitrary
//! (already-final) topology* — possibly holed faces (through-cut results),
//! genus > 0, even multiple disjoint closed shells. Deriving an Euler
//! construction schedule (which `mev` chain, where to `kemr`, which face
//! pairs to `kfmrh`) from such a soup is a graph-search problem that adds
//! no safety: the safety comes from the invariant CHECK, not from the
//! mutation path. The assembler validates the yang structure exhaustively
//! BEFORE the first arena mutation (same atomicity contract as the KV2
//! constructors), assembles, then runs the full production
//! `validate_solid` (twin pairing, loop closure, vertex fans, Newell and
//! its curved analogs, ring winding, Euler–Poincaré) as defense in depth —
//! the result meets exactly the same bar as an Euler-built solid.
//!
//! ## Circle-edge sense derivation (PR-KV5b)
//!
//! yang's `Curve::Circle` normal is the circle's plane normal; it does NOT
//! encode traversal direction, while kernel-v2's [`Curve`] normals are
//! directional (the curved orientation source of truth). The conversion
//! derives the direction:
//!
//! - **Arc edges**: the geometry IS the minor arc (each arrangement mesh
//!   edge subtends one facet, far below π). The CCW sweep around the
//!   stored normal from `start` to `end` decides the directional normal
//!   (`< π` → as stored, `> π` → negated); a sweep within
//!   [`ARC_MINOR_AMBIGUITY_BAND`] of π is rejected loudly rather than
//!   guessed.
//! - **Full-circle edges**: the planar (cap) use takes the stored normal
//!   sign-adjusted to the face's plane normal (`+` for an outer loop, `−`
//!   for a ring — the KV5a cap convention); the cylinder-lateral use takes
//!   the exact negation. Underivable configurations (both uses on cylinder
//!   faces) are rejected loudly.
//!
//! ## Error mapping (loud, typed)
//!
//! - Coplanar input pairs in the unsupported Stage-0 residue surface as the
//!   typed [`KernelV2Error::UnsupportedCoplanar`] (see [`map_yang_error`]).
//! - Every other yang-rs failure surfaces as
//!   [`KernelV2Error::BooleanFailed`] carrying the yang error's full
//!   Display text — including the cylinder×cylinder Stage-3 SSI wall
//!   (`SsiRefinementFailed`/AmbiguousCurve: the lateral∩lateral
//!   intersection is a degree-4 space curve with no analytic conic). No
//!   masking, no retry, no tolerance fallback (P9/P10).
//! - An empty result (e.g. intersection of disjoint solids) is the typed
//!   [`KernelV2Error::EmptyBooleanResult`] — kernel-v2 has no empty solid.

use std::collections::BTreeMap;

use crate::arena::{
    BrepArena, Curve, Face, FaceId, HalfEdge, HalfEdgeId, Loop, LoopBoundary, LoopId, LoopKind,
    PairSurface, Plane, Shell, ShellId, Solid, SolidId, Surface, UnitVector3, Vertex, VertexId,
};
use crate::construct::finalize_solid;
use crate::error::KernelV2Error;
use crate::geom;
use cad_primitives::{BoolOp, Point3, Vector3};

/// Tolerance on `1 − dot(Newell(loop), yang_plane_normal)` for the
/// cross-check that a yang output face's stated plane agrees with its
/// boundary walk. Same bar as `validate::NORMAL_AGREEMENT_TOLERANCE` —
/// both vectors are unit-length; only normalization rounding is absorbed.
/// (= the central [`cad_primitives::TAU_EVAL`] rounding tier, F8.)
const YANG_NORMAL_AGREEMENT_TOLERANCE: f64 = cad_primitives::TAU_EVAL;

/// Sweep band (radians) around π inside which an arc's minor side is
/// declared ambiguous and rejected (`UnsupportedBooleanOutputCurve`)
/// rather than guessed. Arrangement mesh edges subtend ≈ one Stage-1 facet
/// (2π/8 .. 2π/16 on the surveyed corpus), orders of magnitude below π, so
/// the band never fires on in-scope geometry — it exists to make the
/// minor-arc assumption a CHECKED precondition, not a silent one.
pub const ARC_MINOR_AMBIGUITY_BAND: f64 = 1e-6;

mod canonicalize;
use self::canonicalize::{canonicalize_sibling_planes, canonicalize_vertices_to_planes};

mod to_yang;
pub use self::to_yang::{to_yang_brep, to_yang_brep_indexed};

mod from_yang;
pub use self::from_yang::{
    from_yang_brep, from_yang_brep_indexed, from_yang_brep_indexed_with_operands,
};

// ---------------------------------------------------------------------------
// small vector helpers (component math local to this module)
// ---------------------------------------------------------------------------

fn sub(a: Point3, b: Point3) -> [f64; 3] {
    [a.x() - b.x(), a.y() - b.y(), a.z() - b.z()]
}

fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn norm3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}

fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn normalize3_arr(a: [f64; 3]) -> [f64; 3] {
    let n = norm3(a);
    [a[0] / n, a[1] / n, a[2] / n]
}

fn neg_unit(n: UnitVector3) -> UnitVector3 {
    UnitVector3 {
        x: -n.x,
        y: -n.y,
        z: -n.z,
    }
}

// ---------------------------------------------------------------------------
// boolean_op
// ---------------------------------------------------------------------------

/// Boolean operation on two kernel-v2 solids via the yang-rs pipeline with
/// the production native (cherchi-rs) backend.
///
/// The input solids stay live in the arena; the result is a NEW solid.
/// Error contract: [`KernelV2Error::UnsupportedCoplanar`] for coplanar
/// input face pairs (M8 boundary), [`KernelV2Error::EmptyBooleanResult`]
/// for an empty result, [`KernelV2Error::UnsupportedCurvedBoolean`] for
/// curved input shapes that cannot re-enter yang Stage 1 (partial patches
/// from a previous curved boolean), [`KernelV2Error::BooleanFailed`] for
/// any other yang-rs failure (loud Display text — including the
/// cylinder×cylinder Stage-3 SSI wall), plus the [`from_yang_brep`]
/// reassembly errors (named curve/surface walls).
pub fn boolean_op(
    arena: &mut BrepArena,
    a: SolidId,
    b: SolidId,
    op: BoolOp,
) -> Result<SolidId, KernelV2Error> {
    // Spec `kv2_multishell_boolean_operands` (KV7-F2): multi-shell operands
    // — disjoint lumps, interlocking lumps, AND internal voids — are
    // admitted. `to_yang_brep_indexed` emits every shell into one
    // multi-component BRep, and the pipeline is component- and
    // cavity-agnostic: the Cherchi 2022 §2.4/§5 in/out labeling is
    // ray-cast parity against each whole input mesh (a cavity-interior
    // point crosses two boundaries and classifies OUTSIDE), the Stage-4
    // Euler gate is per connected shell, and `from_yang_brep` assembles
    // multi-component outputs into multi-shell solids (production since
    // the disjoint-union path). The former PR-KV7 wall
    // (`UnsupportedMultiShellBoolean`) pinned a stale "reassembly cannot
    // rebuild voids" claim and is deleted.
    let (ya, a_faces) = to_yang_brep_indexed(arena, a)?;
    let (yb, b_faces) = to_yang_brep_indexed(arena, b)?;
    // The output's geometry tier is the operands' JOIN (spec
    // `si5_geometry_provenance_tier.md` §3.3): a boolean carries operand
    // faces through unchanged and relocates operand vertices, so a single
    // ingested operand makes every band on the output a file-tier band.
    // `Asserted > Constructed`, so `max` IS the join.
    let operand_provenance = arena.solid(a)?.provenance.max(arena.solid(b)?.provenance);
    // Task #134 (spec `yang_disjoint_union_passthrough`): a UNION of
    // strictly AABB-disjoint operands (yang's own predicate — beyond the
    // YR24 weld band, conservative curved bounds) is the DISJOINT SUM.
    // Merge the shells at the ARENA level: every face/edge/curve of both
    // operands is preserved bit-for-bit (yang's passthrough output is
    // INPUT-convention topology, which `from_yang_brep` does not ingest,
    // so the merge happens here instead). Lineage: every operand face is
    // `Same` (identity — the faces ARE the output faces).
    if op == BoolOp::Union && yang_rs::union_operands_strictly_disjoint(&ya, &yb) {
        // The shells are COPIED, as the clear-shell path below copies them:
        // the operands stay whole solids that own their shells (the engine
        // runs this union to ask whether two bodies touch, and keeps the
        // operands when they do not), and each output face is named and
        // journaled as any other boolean's carried-through face is.
        let picks: Vec<(ShellId, bool)> = arena
            .solid(a)?
            .shells
            .iter()
            .chain(arena.solid(b)?.shells.iter())
            .map(|&sh| (sh, false))
            .collect();
        return copied_shells_as_boolean_output(
            arena,
            &picks,
            op,
            operand_provenance,
            &a_faces,
            &b_faces,
        );
    }
    // Spec `untouched_shell_passthrough.md` inc-1: when NO shell of either
    // operand is reachable by the other's exact surface (yang's §4.3.1
    // contact census), the result is set algebra on whole shells — the
    // pipeline would hand Stage 6 a closed sphere/torus face with no
    // boundary to segment along (P0030, `s6-curved-empty-cycles`).
    if let Some(out) = clear_operands_set_algebra(
        arena,
        (a, &ya, &a_faces),
        (b, &yb, &b_faces),
        op,
        operand_provenance,
    )? {
        return Ok(out);
    }
    if std::env::var_os("KV2_PLANE_TRACE").is_some() {
        for (tag, y) in [("A", &ya), ("B", &yb)] {
            for (i, f) in y.faces().iter().enumerate() {
                if let yang_rs::Surface::Plane { normal, d } = f.surface {
                    let n = normal.as_array();
                    eprintln!(
                        "[plane-trace] input {tag} face {i} n=({:.17e},{:.17e},{:.17e}) d={d:.17e}",
                        n[0], n[1], n[2]
                    );
                }
            }
        }
    }
    let Some(backend) = yang_rs::native_backend() else {
        // Unreachable since cherchi-rs M7c (the backend is always available),
        // kept as a loud arm rather than an unwrap (P9, no-panic rule).
        return Err(KernelV2Error::BooleanFailed(
            "yang-rs native backend unavailable".to_string(),
        ));
    };
    let out = yang_rs::boolean(&ya, &yb, op, &backend).map_err(map_yang_error)?;
    if std::env::var_os("KV2_PLANE_TRACE").is_some() {
        for (i, f) in out.faces().iter().enumerate() {
            if let yang_rs::Surface::Plane { normal, d } = f.surface {
                let n = normal.as_array();
                eprintln!(
                    "[plane-trace] OUTPUT face {i} n=({:.17e},{:.17e},{:.17e}) d={d:.17e}",
                    n[0], n[1], n[2]
                );
            }
        }
    }
    // KV9-F3 diagnosis probe (read-only, env-gated): census near-twin
    // vertex pairs in yang's OUTPUT B-Rep, with incident-edge context —
    // localizes output-identity defects to the yang side vs the assembler.
    if std::env::var_os("KV2_OUT_TWIN_PROBE").is_some() {
        let vs: Vec<_> = out.vertices().iter().map(|v| v.point).collect();
        let scale = vs
            .iter()
            .flat_map(|p| p.as_array())
            .fold(1.0_f64, |m, c| m.max(c.abs()));
        let band = 1.0e-9 * scale;
        for i in 0..vs.len() {
            for j in (i + 1)..vs.len() {
                let (p, q) = (vs[i].as_array(), vs[j].as_array());
                let d2 = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2);
                if d2 <= band * band {
                    eprintln!(
                        "[out-twin-probe] verts {i}/{j} dist={:e}\n  {i}: ({},{},{})\n  {j}: ({},{},{})",
                        d2.sqrt(),
                        p[0],
                        p[1],
                        p[2],
                        q[0],
                        q[1],
                        q[2]
                    );
                    for (ei, e) in out.edges().iter().enumerate() {
                        if e.start == i as u32
                            || e.end == i as u32
                            || e.start == j as u32
                            || e.end == j as u32
                        {
                            eprintln!(
                                "    edge {ei}: {} -> {} curve {:?}",
                                e.start,
                                e.end,
                                std::mem::discriminant(&e.curve)
                            );
                        }
                    }
                }
            }
        }
    }
    // #146 inc-3c diagnosis probe (read-only, env-gated):
    // `KV2_OUT_VERT_PROBE=x,y,z,r` dumps every yang OUTPUT B-Rep vertex
    // within radius r of the target, with incident edges (curve + endpoint
    // coords) and the faces whose loops carry them — localizes a defective
    // output-face boundary (e.g. an arc chain crossing a wall edge) to the
    // emitting yang stage before the arena assembly / render gate runs.
    if let Some(spec) = std::env::var_os("KV2_OUT_VERT_PROBE") {
        let nums: Vec<f64> = spec
            .to_string_lossy()
            .split(',')
            .filter_map(|s| s.trim().parse().ok())
            .collect();
        if let [x, y, z, r] = nums[..] {
            let mut hits: Vec<u32> = Vec::new();
            for (i, v) in out.vertices().iter().enumerate() {
                let q = v.point.as_array();
                let d = [q[0] - x, q[1] - y, q[2] - z];
                if (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() <= r {
                    eprintln!(
                        "[out-vert-probe] out vert {i}: ({},{},{})",
                        q[0], q[1], q[2]
                    );
                    hits.push(i as u32);
                }
            }
            for &vi in &hits {
                for (ei, e) in out.edges().iter().enumerate() {
                    if e.start == vi || e.end == vi {
                        let sp = out.vertices()[e.start as usize].point.as_array();
                        let ep = out.vertices()[e.end as usize].point.as_array();
                        eprintln!(
                            "[out-vert-probe]   edge {ei} v{}→v{} {:?}\n\
                             [out-vert-probe]     start ({},{},{}) end ({},{},{})",
                            e.start, e.end, e.curve, sp[0], sp[1], sp[2], ep[0], ep[1], ep[2]
                        );
                        for (fi, f) in out.faces().iter().enumerate() {
                            if f.outer_loop.contains(&(ei as u32))
                                || f.inner_loops.iter().any(|l| l.contains(&(ei as u32)))
                            {
                                eprintln!(
                                    "[out-vert-probe]     in face {fi} surface {:?}",
                                    std::mem::discriminant(&f.surface)
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    // #195 inc-3 diagnosis probe (read-only, env-gated):
    // `KV2_OUT_TOPO_PROBE=1` scans every yang OUTPUT face for the two
    // phantom-handle fingerprints (#188 inc-4a/inc-5): a vertex repeated
    // WITHIN the outer loop (pinched ring) or shared between the outer and
    // an inner loop (spliced annulus — renders as a handle, χ −2). Dumps
    // per-face loop stats so a silent χ defect can be localized to the
    // emitting face before the render mesh flattens the structure away.
    if std::env::var_os("KV2_OUT_TOPO_PROBE").is_some() {
        for (fi, f) in out.faces().iter().enumerate() {
            let loop_verts = |edges: &[u32]| -> Vec<u32> {
                let mut vs = Vec::new();
                for &ei in edges {
                    let e = &out.edges()[ei as usize];
                    vs.push(e.start);
                    vs.push(e.end);
                }
                vs.sort_unstable();
                vs.dedup();
                vs
            };
            let outer = loop_verts(&f.outer_loop);
            let mut flags: Vec<String> = Vec::new();
            // Pinch: an outer-loop vertex incident to >2 outer-loop edges.
            let mut use_count: std::collections::BTreeMap<u32, usize> = Default::default();
            for &ei in &f.outer_loop {
                let e = &out.edges()[ei as usize];
                for v in [e.start, e.end] {
                    *use_count.entry(v).or_default() += 1;
                }
            }
            let pinched: Vec<u32> = use_count
                .iter()
                .filter(|&(v, &c)| {
                    // A closed single-edge loop (full circle) legitimately
                    // uses its seam twice; anything above 2 uses is a pinch.
                    c > 2 || (c == 2 && f.outer_loop.len() == 1 && *v == u32::MAX)
                })
                .map(|(&v, _)| v)
                .collect();
            if !pinched.is_empty() {
                flags.push(format!("PINCHED outer at {pinched:?}"));
            }
            for (li, inner) in f.inner_loops.iter().enumerate() {
                let iv = loop_verts(inner);
                let shared: Vec<u32> = iv
                    .iter()
                    .copied()
                    .filter(|v| outer.binary_search(v).is_ok())
                    .collect();
                if !shared.is_empty() {
                    flags.push(format!("inner {li} SHARES outer verts {shared:?}"));
                }
            }
            if !flags.is_empty() || !f.inner_loops.is_empty() {
                eprintln!(
                    "[out-topo-probe] face {fi} {:?}: outer_edges={} inner_loops={} {}",
                    std::mem::discriminant(&f.surface),
                    f.outer_loop.len(),
                    f.inner_loops.len(),
                    flags.join("; ")
                );
            }
        }
    }
    // The operands' vertex positions (bit-exact), so output-curve recovery
    // can anchor re-minted seams at surviving ORIGINAL vertices.
    let operand_points: std::collections::BTreeSet<[u64; 3]> = ya
        .vertices()
        .iter()
        .chain(yb.vertices().iter())
        .map(|v| {
            let p = v.point.as_array();
            [p[0].to_bits(), p[1].to_bits(), p[2].to_bits()]
        })
        .collect();
    let (out_solid, out_face_ids) =
        from_yang_brep_indexed_with_operands(arena, &out, &operand_points, operand_provenance)?;
    // F1 (design review 2026-07-12): PRODUCTION planarity gate for the
    // assembled boolean output. The strict-tier tripwire in `validate_solid`
    // (debug / `strict-validation` only, compiled out of production)
    // rests on "planar by construction", which is false for yang re-entry —
    // the F0064/R0051 class shipped planar faces with off-plane loop
    // vertices that evaded the (averaged) Newell orientation checks. Loud
    // typed reject at the boundary; never a snap or repair (P9).
    crate::validate::validate_boolean_output_planarity(arena, out_solid)?;
    // K6 (remediation 2026-10-28, ledger N100 item 3): a straight edge of a
    // curved output face must lie on it — a chord neither yang's emission
    // typing nor `recover` turned back into its curve is a loud reject.
    crate::validate::validate_boolean_output_chords(arena, out_solid)?;
    // N6 / §4.5.4 (task #173): PRODUCTION self-intersection gate at render
    // resolution — the layer where sub-sagitta B-Rep-level penetrations
    // (the C0116 cyl×cyl graze class) become observable. Loud typed
    // reject; never a snap or trim repair (P9). See `validate::selfx`.
    // Output-curve census (read-only, env-gated; P0007, 2026-09-29): every
    // straight edge shared between a PLANAR face and a CURVED one is a
    // plane × quadric boundary the output carries as a chord — the render
    // sampler then draws the planar side along the 3D chord and the curved
    // side along its chart, and the two meshes cross by the chord's
    // sagitta (the selfx gate's finding on P0007). Names each such edge by
    // its faces and endpoints so the op that minted it can be found.
    if std::env::var_os("KV2_OUT_CURVE_CENSUS").is_some() {
        let is_plane = |f: FaceId| {
            matches!(
                arena.face(f).ok().and_then(|ff| ff.surface),
                Some(Surface::Plane(_))
            )
        };
        let mut chords = 0usize;
        for fid in out_face_ids.iter().flatten() {
            let Ok(f) = arena.face(*fid) else { continue };
            if !is_plane(*fid) {
                continue;
            }
            for lp in std::iter::once(f.outer_loop).chain(f.inner_loops.iter().copied()) {
                for h in arena.loop_half_edges(lp).unwrap_or_default() {
                    let Ok(he) = arena.half_edge(h) else { continue };
                    if !matches!(he.curve, Curve::LineSegment) {
                        continue;
                    }
                    let Ok(tw) = arena.half_edge(he.twin) else {
                        continue;
                    };
                    let Ok(tl) = arena.loop_(tw.loop_id) else {
                        continue;
                    };
                    if is_plane(tl.face) {
                        continue;
                    }
                    let o = arena.vertex(he.origin).map(|v| v.point.as_array());
                    let d = arena
                        .half_edge(he.next)
                        .and_then(|n| arena.vertex(n.origin))
                        .map(|v| v.point.as_array());
                    chords += 1;
                    eprintln!(
                        "[out-curve] {op:?} plane {fid:?} × curved {:?} chord {:?} -> {:?}",
                        tl.face,
                        o.ok(),
                        d.ok()
                    );
                }
            }
        }
        let mut kinds: std::collections::BTreeMap<&'static str, usize> = Default::default();
        for fid in out_face_ids.iter().flatten() {
            let Ok(f) = arena.face(*fid) else { continue };
            for lp in std::iter::once(f.outer_loop).chain(f.inner_loops.iter().copied()) {
                for h in arena.loop_half_edges(lp).unwrap_or_default() {
                    let Ok(he) = arena.half_edge(h) else { continue };
                    let k = match he.curve {
                        Curve::LineSegment => "Line",
                        Curve::SurfacePair { .. } => "SurfacePair",
                        Curve::Circle { .. } => "Circle",
                        Curve::Arc { .. } => "Arc",
                        Curve::EllipseArc { .. } => "EllipseArc",
                        Curve::HyperbolaArc { .. } => "HyperbolaArc",
                    };
                    *kinds.entry(k).or_insert(0) += 1;
                }
            }
        }
        eprintln!("[out-curve] {op:?} plane×curved chords: {chords}; half-edge kinds {kinds:?}");
    }
    crate::validate::validate_boolean_output_self_intersection(arena, out_solid)?;
    // D0 item 1b: re-stamp the output faces from CONTENT before the journal
    // records them, so the edge the journal writes is `(operand pid → the
    // content id)` and the two agree.
    reseed_boolean_output_pids(arena, &out, &out_face_ids, &a_faces, &b_faces)?;
    // KV13 F2: record the boolean's per-face lineage in the journal.
    record_boolean_evolution(arena, op, &out, &out_face_ids, &a_faces, &b_faces);
    Ok(out_solid)
}

/// Each output face paired with the pid of the operand face it descends
/// from, via yang's per-output-face attribution. `None` where the operand
/// cannot be resolved — yang attributes every patch, so that is a genuinely
/// new surface (or a face the operand never stamped), and both the journal
/// and the D0 item 1b reseed treat it as having no ancestor rather than
/// guessing one.
///
/// Shared by [`record_boolean_evolution`] and [`reseed_boolean_output_pids`]
/// precisely so the lineage the journal records and the lineage the pid is
/// derived from cannot drift apart.
fn output_face_sources(
    arena: &BrepArena,
    out: &yang_rs::BRep,
    out_face_ids: &[Option<FaceId>],
    a_faces: &[FaceId],
    b_faces: &[FaceId],
) -> Vec<(FaceId, Option<crate::arena::Pid>)> {
    let attr = out.face_attribution();
    let mut sources = Vec::with_capacity(out_face_ids.len());
    for (yidx, out_fid) in out_face_ids.iter().enumerate() {
        let Some(out_fid) = out_fid else { continue };
        let operand_pid = attr
            .get(yidx)
            .and_then(|a| {
                let faces = match a.input {
                    yang_rs::InputId::A => a_faces,
                    yang_rs::InputId::B => b_faces,
                };
                faces.get(a.face as usize).copied()
            })
            .and_then(|fid| arena.face_pid(fid));
        sources.push((*out_fid, operand_pid));
    }
    sources
}

/// D0 item 1b: give the boolean's own output faces content-seeded pids.
///
/// `from_yang.rs` has already stamped them from the arena counter (it
/// withdraws the construct seed around its `finalize_solid`, so a feature
/// that extrudes and then auto-unions does not hand the union's faces role
/// indices under the extrude's seed). A counter id is allocation order,
/// which is a function of editing history: `specs/drawings_and_mbd.md` §4
/// "Implementation notes (D0 item 1b)" has the measured two-pocket case
/// where a reopen re-mints one face's number onto another. So the ids are
/// replaced here, from `(this feature's seed, the face's lineage root, a
/// rank among the patches sharing that root)` — see
/// [`crate::pid::boolean_output_face_pids`].
///
/// # Why here, and why before the journal
///
/// The root is `face_lineage(operand pid)`, which needs the journal as it
/// stands BEFORE this boolean appends to it — the operand's own history —
/// so this runs after the output is assembled and validated but before
/// [`record_boolean_evolution`]. The journal edge then points at the
/// content id, and `pid::solid_face_pids` walking back from it reaches the
/// same root this derivation used.
///
/// # When it does nothing
///
/// With no construct seed installed (a raw kernel-v2 test, or any caller
/// that never calls `Kernel::set_construct_seed`) there is no step identity
/// to seed from and the counter ids stand — the pre-item-1b behaviour,
/// unchanged. An output face with no attributable operand ancestor keeps
/// its counter id too; the two halves of the number space are disjoint, so
/// a mixed solid cannot alias.
/// The operand's shells, and per shell the yang face indices it owns.
fn operand_shell_groups(
    arena: &BrepArena,
    solid: SolidId,
    faces: &[FaceId],
) -> Result<(Vec<ShellId>, Vec<Vec<u32>>), KernelV2Error> {
    let shells = arena.solid(solid)?.shells.clone();
    let mut groups = vec![Vec::new(); shells.len()];
    for (i, &fid) in faces.iter().enumerate() {
        let sh = arena.face(fid)?.shell;
        let Some(k) = shells.iter().position(|&s| s == sh) else {
            return Err(KernelV2Error::BooleanFailed(format!(
                "operand face {fid:?} belongs to shell {sh:?}, which is not one of its solid's"
            )));
        };
        groups[k].push(i as u32);
    }
    Ok((shells, groups))
}

/// Spec `untouched_shell_passthrough.md` §4 (inc-1). `Ok(None)` unless EVERY
/// shell of both operands is CLEAR of the other operand's exact surface —
/// then the boolean is set algebra on whole shells:
///
/// | op | A shell kept when | B shell kept when |
/// |---|---|---|
/// | Union | outside B | outside A |
/// | Subtract | outside B | inside A — COMPLEMENTED (the cavity) |
/// | Intersect | inside B | inside A |
///
/// Kept shells are copied verbatim (every curve and surface bit-identical,
/// a complemented shell's loops walked backwards) into one new solid;
/// nothing kept is the existing [`KernelV2Error::EmptyBooleanResult`].
fn clear_operands_set_algebra(
    arena: &mut BrepArena,
    (a, ya, a_faces): (SolidId, &yang_rs::BRep, &[FaceId]),
    (b, yb, b_faces): (SolidId, &yang_rs::BRep, &[FaceId]),
    op: BoolOp,
    provenance: crate::arena::GeometryProvenance,
) -> Result<Option<SolidId>, KernelV2Error> {
    let (a_shells, a_groups) = operand_shell_groups(arena, a, a_faces)?;
    let (b_shells, b_groups) = operand_shell_groups(arena, b, b_faces)?;
    // A census that cannot decide (an operand without Stage-1 face lineage,
    // a non-integer winding number) leaves the boolean to the pipeline,
    // exactly as before — it never produces an answer of its own.
    let (va, vb) = match yang_rs::shell_contact_census(ya, yb, &a_groups, &b_groups) {
        Ok(v) => v,
        Err(e) => {
            if std::env::var_os("KV2_SHELL_CONTACT_PROBE").is_some() {
                eprintln!("[shell-contact] census declined: {e}");
            }
            return Ok(None);
        }
    };
    if std::env::var_os("KV2_SHELL_CONTACT_PROBE").is_some() {
        eprintln!("[shell-contact] op={op:?} A {va:?} B {vb:?}");
    }
    let inside = |v: &yang_rs::ShellContact| match *v {
        yang_rs::ShellContact::Clear { inside_other } => Some(inside_other),
        yang_rs::ShellContact::Contact => None,
    };
    let (Some(a_in), Some(b_in)) = (
        va.iter().map(inside).collect::<Option<Vec<bool>>>(),
        vb.iter().map(inside).collect::<Option<Vec<bool>>>(),
    ) else {
        return Ok(None);
    };
    let mut picks: Vec<(ShellId, bool)> = Vec::new();
    for (&sh, &in_b) in a_shells.iter().zip(&a_in) {
        let keep = match op {
            BoolOp::Union | BoolOp::Subtract => !in_b,
            BoolOp::Intersect => in_b,
            // Not a kernel-v2 op (yang refuses it, typed); left to that wall.
            BoolOp::Xor => return Ok(None),
        };
        if keep {
            picks.push((sh, false));
        }
    }
    for (&sh, &in_a) in b_shells.iter().zip(&b_in) {
        let (keep, complement) = match op {
            BoolOp::Union => (!in_a, false),
            BoolOp::Subtract => (in_a, true),
            BoolOp::Intersect => (in_a, false),
            BoolOp::Xor => return Ok(None),
        };
        if keep {
            picks.push((sh, complement));
        }
    }
    // The peripheral (outward) shells first, cavities after.
    picks.sort_by_key(|&(_, complement)| complement);
    if picks.is_empty() {
        return Err(KernelV2Error::EmptyBooleanResult);
    }
    copied_shells_as_boolean_output(arena, &picks, op, provenance, a_faces, b_faces).map(Some)
}

/// A boolean whose answer is whole operand shells: copy `picks` into one new
/// solid ([`crate::transform::copy_shells`] — fresh entities, the operands
/// untouched) and name and journal its faces as a boolean output. Shared by
/// the strictly-disjoint union and the clear-shell set algebra.
///
/// The journal edge of a carried-through face is `(operand pid → output
/// pid)`; where the two are equal no edge is recorded
/// ([`record_boolean_evolution`], "A carry-through under D0 item 1b").
fn copied_shells_as_boolean_output(
    arena: &mut BrepArena,
    picks: &[(ShellId, bool)],
    op: BoolOp,
    provenance: crate::arena::GeometryProvenance,
    a_faces: &[FaceId],
    b_faces: &[FaceId],
) -> Result<SolidId, KernelV2Error> {
    let (out, copied) = crate::transform::copy_shells(arena, picks, provenance)?;
    let sources: Vec<(FaceId, Option<crate::arena::Pid>)> = copied
        .iter()
        .map(|&(src, dst)| (dst, arena.face_pid(src)))
        .collect();
    // Pids exactly as a yang output face is numbered: `finalize_solid`'s
    // assignment, then the D0 seed scope's re-derivation.
    arena.assign_face_pids(out)?;
    reseed_output_pids_from_sources(arena, sources.clone())?;
    record_evolution_from_sources(arena, op, sources, a_faces, b_faces);
    Ok(out)
}

fn reseed_boolean_output_pids(
    arena: &mut BrepArena,
    out: &yang_rs::BRep,
    out_face_ids: &[Option<FaceId>],
    a_faces: &[FaceId],
    b_faces: &[FaceId],
) -> Result<(), KernelV2Error> {
    let sources = output_face_sources(arena, out, out_face_ids, a_faces, b_faces);
    reseed_output_pids_from_sources(arena, sources)
}

/// [`reseed_boolean_output_pids`] over an explicit `(output face, operand
/// pid)` list — shared with the clear-shell set-algebra path, whose output
/// faces are copies rather than yang faces.
fn reseed_output_pids_from_sources(
    arena: &mut BrepArena,
    sources: Vec<(FaceId, Option<crate::arena::Pid>)>,
) -> Result<(), KernelV2Error> {
    let Some(scope) = arena.face_seed else {
        return Ok(());
    };
    let rooted: Vec<(FaceId, crate::arena::Pid)> = sources
        .into_iter()
        .filter_map(|(face, operand)| {
            operand.map(|p| (face, crate::journal::face_lineage(&arena.journal, p).root))
        })
        .collect();
    let ids = crate::pid::boolean_output_face_pids(arena, scope.seed, &rooted)?;
    for (face, pid) in ids {
        arena.face_pids.insert(face, pid);
    }
    Ok(())
}

/// KV13 F2: append the boolean's [`Evolution`] to the arena journal. Each
/// output face descends (via yang's per-face attribution) from an operand
/// face → a `modified` edge `(operand_pid → output_pid)`; the first output
/// face from a given operand face is `Same`, additional ones are `Split`.
/// Operand faces that produced no output are `deleted`. An output face with no
/// resolvable operand lineage is `generated` (defensive — yang attributes
/// every patch, so this is normally empty). Infallible: a missing Pid simply
/// drops that edge (no false lineage).
///
/// # A carry-through under D0 item 1b records NO edge
///
/// Since item 1b an output face's pid is `H(op seed, root, rank)`, which is
/// independent of WHICH boolean of a chain produced it: two booleans of one
/// feature — a cut against several bodies, a multi-tool combine — hand the
/// face at one site the same id in the intermediate body and in the final
/// one. That is correct (it is the same conceptual face: same feature, same
/// root, same rank), but the lineage edge would then be `(P → P)`, and
/// [`crate::journal::face_lineage`] walking a self-loop spins until its
/// corruption budget runs out and reports `P` as its OWN root — which would
/// silently detach every edge pid seeded from that root (D0 items 2–3).
///
/// So an edge whose input and output pid are equal is simply not recorded:
/// the face already carries the name the earlier operation gave it, and its
/// ancestry is already in the journal from that operation. The operand still
/// counts as `sourced` (it was not deleted) and still consumes its `Same`
/// claim, so a SECOND output face from the same operand is still a `Split`
/// with a real edge.
fn record_boolean_evolution(
    arena: &mut BrepArena,
    op: BoolOp,
    out: &yang_rs::BRep,
    out_face_ids: &[Option<FaceId>],
    a_faces: &[FaceId],
    b_faces: &[FaceId],
) {
    let sources = output_face_sources(arena, out, out_face_ids, a_faces, b_faces);
    record_evolution_from_sources(arena, op, sources, a_faces, b_faces);
}

/// [`record_boolean_evolution`] over an explicit `(output face, operand
/// pid)` list (see [`reseed_output_pids_from_sources`]).
fn record_evolution_from_sources(
    arena: &mut BrepArena,
    op: BoolOp,
    sources: Vec<(FaceId, Option<crate::arena::Pid>)>,
    a_faces: &[FaceId],
    b_faces: &[FaceId],
) {
    use crate::arena::Pid;
    use crate::journal::{EvoKind, Evolution, OpTag};
    use std::collections::BTreeSet;

    let mut generated: Vec<Pid> = Vec::new();
    let mut modified: Vec<(Pid, Pid, EvoKind)> = Vec::new();
    let mut claimed: BTreeSet<Pid> = BTreeSet::new();
    let mut sourced: BTreeSet<Pid> = BTreeSet::new();
    for (out_fid, operand_pid) in sources {
        let Some(out_pid) = arena.face_pid(out_fid) else {
            continue;
        };
        match operand_pid {
            Some(opid) => {
                sourced.insert(opid);
                let kind = if claimed.insert(opid) {
                    EvoKind::Same
                } else {
                    EvoKind::Split
                };
                if opid != out_pid {
                    modified.push((opid, out_pid, kind));
                }
            }
            None => generated.push(out_pid),
        }
    }
    let mut deleted: Vec<Pid> = a_faces
        .iter()
        .chain(b_faces.iter())
        .filter_map(|&fid| arena.face_pid(fid))
        .filter(|pid| !sourced.contains(pid))
        .collect();
    deleted.sort_unstable();
    deleted.dedup();
    arena.journal.push(Evolution {
        op: OpTag::Boolean(op),
        generated,
        modified,
        deleted,
    });
}

/// Cluster a solid's shells into BODIES: one cluster per outward shell (a
/// lump), each inward shell (a void) filed with the innermost lump that
/// ENCLOSES it. Returned in the order the lumps appear in `shells`
/// (deterministic).
///
/// A shell is a lump or a void by its orientation: the sign of the volume
/// it encloses (`mass::shell_signed_volume`, the exact arm where a face has
/// one and render triangles otherwise). Two outward shells are two bodies
/// no matter how their boxes sit (R0052; spec
/// `kv2_multishell_boolean_operands` Amendment 3).
///
/// A void belongs to the lump it lies inside, and that is read as
/// containment, not off a box ([`lump_encloses`]): the shells of a valid
/// solid do not meet, so a void is wholly inside or wholly outside each
/// lump, and one point of it decides. Boxes only rule lumps OUT: a lump's
/// conservative box (`introspect::conservative_shell_aabb`) bounds its
/// surface, so a void with a vertex outside it is not inside that lump; a
/// lump with no cheap box is ruled out by nothing. Of several lumps that
/// enclose the void (a lump inside a cavity of another, with a cavity of
/// its own) the innermost is the one that encloses the least volume.
///
/// The boxes were once the whole test — vertex hulls first (a cavity in a
/// cylinder boss clustered with nothing, P0041), conservative boxes next —
/// and both read containment off a proxy: a void went to the smallest box
/// that held its own, so a clamp around the arm of a larger body took that
/// arm's cavity, and of two lumps with no cheap box the first took every
/// void (seed 6 `X00000006-00121`, found by the OCCT oracle: the union of a
/// cavity body with a disjoint body filed the cavity under the wrong one).
///
/// One lump holds every void without a test: a valid solid encloses each
/// void in some lump. A solid with no outward shell at all is one body. A
/// void no lump encloses is not a solid and is refused, never filed by a
/// guess.
fn shell_body_clusters(
    arena: &BrepArena,
    shells: &[ShellId],
) -> Result<Vec<Vec<ShellId>>, KernelV2Error> {
    // (index into `shells`, enclosed volume) per lump; index per void.
    let mut lumps: Vec<(usize, f64)> = Vec::new();
    let mut voids: Vec<usize> = Vec::new();
    for (i, &sh) in shells.iter().enumerate() {
        let volume = crate::mass::shell_signed_volume(arena, sh)?;
        if volume > 0.0 {
            lumps.push((i, volume));
        } else {
            voids.push(i);
        }
    }
    if lumps.is_empty() {
        return Ok(vec![shells.to_vec()]);
    }
    let mut groups: Vec<Vec<ShellId>> = lumps.iter().map(|&(i, _)| vec![shells[i]]).collect();
    if voids.is_empty() {
        return Ok(groups);
    }
    if lumps.len() == 1 {
        groups[0].extend(voids.iter().map(|&v| shells[v]));
        return Ok(groups);
    }

    let mut boxes = Vec::with_capacity(lumps.len());
    for &(l, _) in &lumps {
        boxes.push(crate::introspect::conservative_shell_aabb(
            arena, shells[l],
        )?);
    }
    let mut meshes: Vec<Option<Vec<[[f64; 3]; 3]>>> = vec![None; lumps.len()];
    for &v in &voids {
        let points = shell_vertex_points(arena, shells[v])?;
        // Lumps a box does not rule out.
        let mut candidates: Vec<usize> = (0..lumps.len())
            .filter(|&g| match &boxes[g] {
                Some((lo, hi)) => points
                    .iter()
                    .all(|p| (0..3).all(|k| lo[k] <= p[k] && p[k] <= hi[k])),
                None => true,
            })
            .collect();
        let host = if candidates.len() == 1 {
            candidates[0]
        } else {
            if candidates.is_empty() {
                candidates = (0..lumps.len()).collect();
            }
            let mut host: Option<usize> = None;
            for g in candidates {
                if meshes[g].is_none() {
                    meshes[g] = Some(shell_triangles(arena, shells[lumps[g].0])?);
                }
                let mesh = meshes[g].as_deref().unwrap_or(&[]);
                if lump_encloses(mesh, &points)? && host.is_none_or(|h| lumps[g].1 < lumps[h].1) {
                    host = Some(g);
                }
            }
            host.ok_or(KernelV2Error::InvalidBooleanOutput(
                "a void shell is enclosed by no outward shell of its solid",
            ))?
        };
        groups[host].push(shells[v]);
    }
    Ok(groups)
}

/// The B-Rep vertices of `shell`, each once per use by a loop (the points a
/// containment vote is taken at).
fn shell_vertex_points(arena: &BrepArena, shell: ShellId) -> Result<Vec<[f64; 3]>, KernelV2Error> {
    let mut points = Vec::new();
    for &f in &arena.shell(shell)?.faces {
        let face = arena.face(f)?;
        for lid in std::iter::once(face.outer_loop).chain(face.inner_loops.iter().copied()) {
            for h in arena.loop_half_edges(lid)? {
                points.push(arena.vertex(arena.half_edge(h)?.origin)?.point.as_array());
            }
        }
    }
    Ok(points)
}

/// The render triangles of every face of `shell`: a closed mesh of it.
fn shell_triangles(arena: &BrepArena, shell: ShellId) -> Result<Vec<[[f64; 3]; 3]>, KernelV2Error> {
    let mut tris = Vec::new();
    for &f in &arena.shell(shell)?.faces {
        let mesh = crate::tessellate::tessellate_face(arena, f)?;
        let point = |i: u32| -> [f64; 3] {
            let i = i as usize * 3;
            [
                mesh.positions[i],
                mesh.positions[i + 1],
                mesh.positions[i + 2],
            ]
        };
        for t in mesh.indices.chunks_exact(3) {
            tris.push([point(t[0]), point(t[1]), point(t[2])]);
        }
    }
    Ok(tris)
}

/// How many times the closed mesh `tris` winds about `p` (the solid angle
/// it subtends over 4π, Van Oosterom & Strackee 1983): ±1 inside a simple
/// closed mesh, 0 outside, and an integer wherever `p` is off the mesh.
fn winding_number(tris: &[[[f64; 3]; 3]], p: [f64; 3]) -> f64 {
    let sub = |a: [f64; 3]| [a[0] - p[0], a[1] - p[1], a[2] - p[2]];
    let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    let norm = |a: [f64; 3]| dot(a, a).sqrt();
    let mut omega = 0.0;
    for tri in tris {
        let (a, b, c) = (sub(tri[0]), sub(tri[1]), sub(tri[2]));
        let (la, lb, lc) = (norm(a), norm(b), norm(c));
        let cross = [
            b[1] * c[2] - b[2] * c[1],
            b[2] * c[0] - b[0] * c[2],
            b[0] * c[1] - b[1] * c[0],
        ];
        let num = dot(a, cross);
        let den = la * lb * lc + dot(a, b) * lc + dot(b, c) * la + dot(c, a) * lb;
        omega += 2.0 * num.atan2(den);
    }
    omega / (4.0 * std::f64::consts::PI)
}

/// Whether the lump whose closed render mesh is `lump` encloses the shell
/// whose vertices are `points`.
///
/// Every vertex votes with the mesh's winding number about it. The shells
/// of a solid do not meet, so the votes agree; a vertex within the mesh's
/// chord error of the lump's surface can read the wrong side, and a vertex
/// on the mesh reads no integer and does not vote. Votes that disagree, or
/// no vote at all, are refused loudly: the mesh cannot tell which side the
/// shell is on, and a body is not filed by a guess.
fn lump_encloses(lump: &[[[f64; 3]; 3]], points: &[[f64; 3]]) -> Result<bool, KernelV2Error> {
    let (mut inside, mut outside) = (0usize, 0usize);
    for &p in points {
        let w = winding_number(lump, p);
        if (w - w.round()).abs() >= 0.25 {
            continue;
        }
        if w.round() == 0.0 {
            outside += 1;
        } else {
            inside += 1;
        }
    }
    match (inside, outside) {
        (0, 0) => Err(KernelV2Error::InvalidBooleanOutput(
            "a void shell cannot be placed: no vertex of it is clear of an outward shell's mesh",
        )),
        (_, 0) => Ok(true),
        (0, _) => Ok(false),
        _ => Err(KernelV2Error::InvalidBooleanOutput(
            "a void shell cannot be placed: its vertices lie on both sides of an outward shell's mesh",
        )),
    }
}

/// Decompose a solid into separate body solids: one body per outward shell
/// (a lump), each void shell filed with the lump that encloses it
/// (`shell_body_clusters`). Returns the original `solid` first (rewritten to
/// hold the first body's shells), then one fresh solid per additional body.
///
/// Returns `vec![solid]` unchanged when there is ≤1 shell or every shell is
/// one body (one lump, possibly with internal voids). The splitter never
/// over-splits — a void it cannot place by containment stays with a lump —
/// because under-splitting is a display artifact while over-splitting
/// invents bodies, and a void handed to the engine as a body of its own is
/// the operand of its next boolean inside-out (P0041).
pub fn split_solid_into_bodies(
    arena: &mut BrepArena,
    solid: SolidId,
) -> Result<Vec<SolidId>, KernelV2Error> {
    let shells: Vec<ShellId> = arena.solid(solid)?.shells.clone();
    if shells.len() <= 1 {
        return Ok(vec![solid]);
    }

    let groups = shell_body_clusters(arena, &shells)?;
    if groups.len() <= 1 {
        return Ok(vec![solid]);
    }

    // First cluster stays in the original solid; the rest get fresh solids.
    // A split does not place geometry, so every piece keeps the parent's tier.
    let mut result = Vec::with_capacity(groups.len());
    let provenance = arena.solid(solid)?.provenance;
    let mut clusters = groups.into_iter();
    let first = clusters.next().expect("groups.len() > 1");
    arena.solid_mut(solid)?.shells = first;
    result.push(solid);
    for cluster in clusters {
        let new_id = SolidId(arena.solids.len() as u32);
        arena.solids.push(Some(Solid {
            shells: cluster.clone(),
            provenance,
        }));
        for sh in cluster {
            arena.shell_mut(sh)?.solid = new_id;
        }
        result.push(new_id);
    }
    Ok(result)
}

/// Map a yang-rs pipeline error to the kernel-v2 typed error contract.
///
/// The structurally-recognized cases are the M8 boundary:
/// - yang-rs's own Stage-1 NEAR-coplanar input gate (PR-YR24),
///   `YangError::CoplanarFacesUnsupported { .. }` — coplanar within the
///   sub-model-resolution band, per Yang 2025 §4.5.5 / roadmap M8;
/// - the cherchi-rs arrangement's bit-EXACT coplanar-pair deferral, nested
///   as `YangError::MeshBooleanFailed(NativeBooleanError::Arrangement(
///   ArrangementError::CoplanarPairDeferred { .. }))`.
///
/// Both map to the typed [`KernelV2Error::UnsupportedCoplanar`]. Everything
/// else is a loud [`KernelV2Error::BooleanFailed`] carrying the full
/// Display text.
fn map_yang_error(e: yang_rs::YangError) -> KernelV2Error {
    if let yang_rs::YangError::CoplanarFacesUnsupported { .. } = &e {
        return KernelV2Error::UnsupportedCoplanar;
    }
    if let yang_rs::YangError::MeshBooleanFailed(src) = &e {
        if let Some(yang_rs::NativeBooleanError::Arrangement(
            yang_rs::ArrangementError::CoplanarPairDeferred { .. },
        )) = src.downcast_ref::<yang_rs::NativeBooleanError>()
        {
            return KernelV2Error::UnsupportedCoplanar;
        }
    }
    KernelV2Error::BooleanFailed(e.to_string())
}

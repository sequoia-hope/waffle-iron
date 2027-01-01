//! `KernelV2Adapter` — legacy `waffle_types::kernel::Kernel` + `waffle_types::kernel::KernelIntrospect`
//! over a kernel-v2 arena (PR-KV4, Phase 4a EXIT).
//!
//! ## Purpose
//!
//! The app's dispatch path (feature-engine + wasm-bridge) drives the
//! `Kernel`/`KernelIntrospect` traits from `waffle_types::kernel`. kernel-v2
//! has its own, cleaner internal API. This adapter is the bridge — since the
//! Phase 6 migration (2026-06-11) it IS the production kernel behind the
//! traits (moved here from test-harness, where it was built at PR-KV4). It
//! maps trait calls onto kernel-v2 operations, and returns
//! `KernelError::NotSupported` LOUDLY for anything kernel-v2 does not yet
//! implement. The adapter MAPS; it never repairs or stubs a result (no fake
//! revolve). The two deliberate, documented exceptions are sampled-polygon
//! gear extrudes (KV12 — arc/spline profiles carry their own chord samples)
//! and polygonizing a circle RIM only when it carries holes (KV14 — a holed
//! circle needs a polygon outer); plain circles stay exact.
//!
//! ## Per-method coverage table
//!
//! | Legacy trait method | Status | Mapping |
//! |---|---|---|
//! | `make_faces_from_profiles` | SUPPORTED (polygon + circle + exact arc + spline-via-polygon + holed regions) | `ClosedProfile` polygon → `kernel_v2::Profile::new`; `CircleProfile` → `Profile::circle` (staged); arc-annotated single loops → `Profile::arc_polygon` with EXACT cylinder side patches (KV12 Tier 2, E4 — arc runs reconstructed into minor sub-arcs), falling back LOUDLY to the Tier-1 `vertex_ids` chord polygon when reconstruction / simplicity declines; an arc-segment profile with NO `vertex_ids` polygon names its loop by `entity_ids` (solved point ids) and stages from that exact line/arc loop alone — consecutive run vertices joined by the minor arc, as outer, as hole of a polygon / circle / arc outer, or standalone — and where the loop is not an exact line/arc loop the call is `KernelError::Other` saying why (INVALID INPUT; no chord fallback exists to take); spline-annotated profiles (gears) extrude via their chord polygon; inner (`is_outer=false`) loops are grouped into the strictly-larger outer that contains them → one holed `Profile` (KV14). Typed wall: a spline-segment profile WITHOUT a `vertex_ids` polygon → `NotSupported` (its exact edge is a B-spline curve, its sweep a B-spline surface; roadmap F5b) |
//! | `extrude_face` | SUPPORTED | staged profile → `kernel_v2::extrude` (sweep vector = `direction · depth`, exactly the legacy semantics); circle profiles → cylinder solids (PR-KV5a) |
//! | `revolve_face` | SUPPORTED (PR-KV6a incl. KV6a-tilted non-alternating profiles; cones PR-KV6c incl. increment-5 partial patches) | staged polygon profile → `kernel_v2::revolve` (degrees → radians; world-space in-plane axis). Oblique edges sweep `Surface::Cone`: frustum bands on a FULL-turn revolve (KV6c) and arc-bounded cone patches on a PARTIAL turn (KV6c increment 5, spec `kv6c_partial_revolve_cone_patch.md`). Full-turn profiles need NOT alternate wall/annulus edges (KV6a-tilted, spec `kv6a_nonalternating_full_revolve.md` — an all-oblique tilted-axis rectangle builds the capless cone-frustum ring); only consecutive ANNULAR edges keep a typed `NotImplemented`. A PARTIAL-turn circle profile sweeps a `Surface::Torus` (a bent solid tube, KV6d); a FULL-turn circle profile builds the CLOSED genus-1 torus (off-axis) or the CLOSED sphere (on-axis, KV6d increment 2, spec `kv6d_sphere_revolve.md`). A HOLED polygon profile revolves with one more lateral shell per hole loop: on a PARTIAL turn each hole is a tunnel between the two caps (two cap rings + its walls, shell genus +1); on a FULL turn each hole is a closed toroidal VOID shell of the solid (`BREP_WITH_VOIDS` in STEP). Typed refusals: a profile with ARC edges (`ArcPolygon` — an arc sweeps a torus / sphere patch the revolve does not build) → `NotSupported` (`ArcPolygonProfileUnsupported`); the axis touching/crossing the outer loop or a hole loop, and out-of-range angles → `KernelError::Other` (INVALID INPUT — the F0073/F0074 expected-rebuild-error path, never the NotSupported marker) |
//! | `pipe` | SUPPORTED (spec `b2_pipe_sweep.md`, checkpoint 1) | sketch-plane line/arc chain → `kernel_v2::pipe` (ONE directly assembled solid: shared rim circles, binormal seams; solid or hollow). Typed walls: closed loops → `NotSupported`; a non-G1 joint, a bend tighter than the tube, a bad radius → `KernelError::Other` (invalid input) |
//! | `boolean_union` / `_subtract` / `_intersect` | SUPPORTED (non-coplanar; cylinder×box class PR-KV5b) | `kernel_v2::boolean_op` (yang-rs native pipeline); coplanar input face pairs → `NotSupported` (Yang Stage 0 / roadmap M8); curved partial-patch RESULT operands re-enter through the KV14 patch path (ellipse / hyperbola / M5 K11 surface-pair boundary edges included); the remaining shapes → `NotSupported`; cone-frustum, apex-cone (C0063) and conic-bounded cone-patch operands SUPPORTED (KV6c increment 5c, the apex-cone operand and the KV14 ellipse/hyperbola re-entry); cylinder×cylinder (KV9 special cases and the general degree-4 surface-pair curve, M5) SUPPORTED; a yang STOP on specific geometry (Stage-3 `AmbiguousCurve`, Stage-4 `LocalRefinementRequired` / `OffCurveBeyondChordBand`, Stage-5 non-2-manifold reassembly, CDT ring reject) → `BooleanFailed` carrying the typed wall text |
//! | `boolean_*_multi` | default impl | delegates to the single-body methods |
//! | `fillet_edges` / `chamfer_edges` / `shell` | NOT SUPPORTED | deferred indefinitely (root CLAUDE.md) |
//! | `tessellate` | SUPPORTED | `kernel_v2::validate_solid` + `kernel_v2::tessellate` (exact-rational, planar) → legacy `RenderMesh`; the tolerance argument is ignored (planar tessellation is exact) |
//! | `extract_edges` | SUPPORTED | arena half-edge walk (canonical = lower-id twin) → legacy `EdgeRenderData` |
//! | `export_step` / `export_step_bodies` | SUPPORTED | `kernel_v2::step_export::write_step` — ISO 10303-21 AP214 text, every surface and analytic curve written with its exact STEP counterpart (plane, cylinder, cone, sphere, torus; line, circle, ellipse, hyperbola), the M5 procedural surface-pair curve as its certified sample polyline; millimetres; per-body `RigidPlacement` (assembly export); a mesh-backed imported body → `NotSupported` naming it |
//! | `list_faces` / `list_edges` / `list_vertices` | SUPPORTED | arena walk, tagged `KernelId` encoding |
//! | `face_edges` / `edge_faces` / `edge_vertices` / `face_neighbors` | SUPPORTED | arena adjacency |
//! | `compute_signature` / `compute_all_signatures` | SUPPORTED | face type/area/centroid/normal/bbox for EVERY arena surface ([`crate::signature`], N0), edge length/centroid/bbox, vertex point |
//!
//! ## Handle / id scheme
//!
//! - `KernelSolidHandle` raw ids index `solids: HashMap<u64, SolidId>`
//!   (constructed via the `KernelSolidHandle::from_raw` seam added for
//!   external trait implementations).
//! - `KernelId` is tag-encoded (`tag << 40 | index`): 1 = vertex
//!   (`VertexId`), 2 = edge (canonical = lower-id half-edge of the twin
//!   pair), 3 = face (`FaceId`), 4 = staged profile (from
//!   `make_faces_from_profiles`, consumed by `extrude_face`, mirroring the
//!   legacy standalone-face lifecycle).
//!
//! ## Error mapping
//!
//! - `KernelV2Error::UnsupportedCoplanar` → `NotSupported` ("coplanar")
//!   — the declared Yang Stage 0 / M8 boundary, not a bug.
//! - `KernelV2Error::EmptyBooleanResult` / `BooleanFailed` / reassembly
//!   errors → `KernelError::BooleanFailed` (loud, full text).
//! - Profile/extrude validation errors → `KernelError::Other` (loud).
//! - Nothing is masked, retried, or repaired (P9/P10).

use std::collections::{BTreeSet, HashMap};

use crate::arena::Curve;
use crate::{BrepArena, FaceId, HalfEdgeId, KernelV2Error, SolidId, Surface, VertexId};
use cad_primitives::{BoolOp, Point2, Point3, Vector3};
use waffle_types::kernel::{
    AxisKind, ClosedProfile, ConstructSeed, EdgeRange, EdgeRenderData, EntityAxis, FaceRange,
    KernelError, KernelId, KernelSolidHandle, PipePathSegment, ProjectOpts, ProjectionBody,
    RenderMesh, StepExportBody, SweepSection, TopoKind, TopoSignature, ViewFrame, ViewGeometry,
};
use waffle_types::kernel::{
    ContactEvidence, Distance, DistanceOpts, EdgeLength, EntityRef, Interference, InterferenceBody,
    Kernel, KernelIntrospect, KernelMeasure, LengthMethod, MassProperties, MeasureEntity, Method,
    Thickness, ThicknessBin, ThicknessDeclines, ThicknessMethod, ThicknessOpts, ThicknessSite,
    DEFAULT_DENSITY_KG_M3,
};

mod finite;
mod profile_convert;
use profile_convert::*;

// ── KernelId tag encoding ──────────────────────────────────────────────────

const TAG_SHIFT: u64 = 40;
const TAG_MASK: u64 = !((1u64 << TAG_SHIFT) - 1);
const IDX_MASK: u64 = (1u64 << TAG_SHIFT) - 1;
const TAG_VERTEX: u64 = 1 << TAG_SHIFT;
const TAG_EDGE: u64 = 2 << TAG_SHIFT;
const TAG_FACE: u64 = 3 << TAG_SHIFT;
const TAG_PROFILE: u64 = 4 << TAG_SHIFT;

fn encode_vertex(v: VertexId) -> KernelId {
    KernelId(TAG_VERTEX | v.0 as u64)
}

pub(crate) fn encode_edge(canonical: HalfEdgeId) -> KernelId {
    KernelId(TAG_EDGE | canonical.0 as u64)
}

pub(crate) fn encode_face(f: FaceId) -> KernelId {
    KernelId(TAG_FACE | f.0 as u64)
}

fn decode(id: KernelId) -> (u64, u32) {
    (id.0 & TAG_MASK, (id.0 & IDX_MASK) as u32)
}

// Imported (STEP) mesh-backed bodies live beside the arena (module docs in
// `crate::imported`). Their entities get their own tag namespace so they can
// never collide with arena ids; the 32-bit index packs the body slot (upper
// 12 bits) with the entity index (lower 20 bits).
const TAG_IMPORTED_FACE: u64 = 5 << TAG_SHIFT;
const TAG_IMPORTED_EDGE: u64 = 6 << TAG_SHIFT;
const TAG_IMPORTED_VERTEX: u64 = 7 << TAG_SHIFT;
const IMPORTED_SLOT_SHIFT: u32 = 20;
/// Max entities per imported body (2^20) and max imported bodies per
/// session (2^12) — enforced loudly at `import_body`.
const IMPORTED_MAX_ENTITIES: usize = 1 << IMPORTED_SLOT_SHIFT;
const IMPORTED_MAX_BODIES: usize = 1 << (32 - IMPORTED_SLOT_SHIFT);

fn encode_imported(tag: u64, slot: usize, idx: usize) -> KernelId {
    KernelId(tag | ((slot as u64) << IMPORTED_SLOT_SHIFT) | idx as u64)
}

fn decode_imported(idx: u32) -> (usize, usize) {
    (
        (idx >> IMPORTED_SLOT_SHIFT) as usize,
        (idx & ((1 << IMPORTED_SLOT_SHIFT) - 1)) as usize,
    )
}

// ── Adapter ────────────────────────────────────────────────────────────────

/// [`KernelV2Adapter::arena_footprint`]: slot counts (live and killed alike —
/// a killed slot is still memory), the next persistent id, the journal
/// length and the number of live solid handles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArenaFootprint {
    pub solid_slots: usize,
    pub face_slots: usize,
    pub next_pid: u64,
    pub journal_len: usize,
    pub live_handles: usize,
}

/// Legacy-trait adapter over a kernel-v2 `BrepArena`. See module docs.
#[derive(Default)]
pub struct KernelV2Adapter {
    arena: BrepArena,
    /// Staged profiles from `make_faces_from_profiles`, consumed by
    /// `extrude_face` (legacy standalone-face lifecycle).
    staged: HashMap<u64, crate::Profile>,
    /// Live solids by legacy handle raw id.
    solids: HashMap<u64, SolidId>,
    /// Imported (STEP) mesh-backed bodies, appended-only; a handle maps to
    /// its slot here via `imported_handles`.
    imported: Vec<crate::imported::ImportedBody>,
    imported_handles: HashMap<u64, usize>,
    next_staged: u64,
    next_handle: u64,
    /// Q7: the live section cuts by handle, each with the arena marks that
    /// let `release_section_cut` rewind it.
    section_cuts: HashMap<u64, SectionCutMark>,
}

/// One live section cut: its solid, and where the arena ended just before
/// and just after it was copied in.
struct SectionCutMark {
    solid: SolidId,
    before: crate::arena::ArenaMark,
    after: crate::arena::ArenaMark,
}

impl KernelV2Adapter {
    /// Fresh adapter with an empty arena.
    pub fn new() -> Self {
        Self::default()
    }

    /// How much arena and persistent-id space this adapter has used — the
    /// narrow read a leak test needs (Q7 of the 2026-10-28 remediation: a
    /// section view minted one solid per drawing evaluate). Concrete-type
    /// only: it is not on the `Kernel` traits, so no consumer can come to
    /// depend on the arena's shape through them.
    pub fn arena_footprint(&self) -> ArenaFootprint {
        ArenaFootprint {
            solid_slots: self.arena.solids.len(),
            face_slots: self.arena.faces.len(),
            next_pid: self.arena.next_pid,
            journal_len: self.arena.journal.len(),
            live_handles: self.solids.len(),
        }
    }

    fn not_supported(operation: &str) -> KernelError {
        KernelError::NotSupported {
            operation: operation.to_string(),
        }
    }

    fn alloc_handle(&mut self, solid: SolidId) -> KernelSolidHandle {
        let raw = self.next_handle;
        self.next_handle += 1;
        self.solids.insert(raw, solid);
        KernelSolidHandle::from_raw(raw)
    }

    fn imported_slot_of(&self, handle: &KernelSolidHandle) -> Option<usize> {
        self.imported_handles.get(&handle.raw()).copied()
    }

    /// Concatenate an imported body's per-face meshes into one `RenderMesh`
    /// with per-face pick ranges.
    fn imported_render_mesh(&self, slot: usize) -> RenderMesh {
        let body = &self.imported[slot];
        let mut mesh = RenderMesh {
            vertices: Vec::new(),
            normals: Vec::new(),
            indices: Vec::new(),
            face_ranges: Vec::new(),
        };
        for (fi, face) in body.faces.iter().enumerate() {
            let base = (mesh.vertices.len() / 3) as u32;
            let start = mesh.indices.len() as u32;
            mesh.vertices
                .extend(face.positions.iter().map(|&c| c as f32));
            mesh.normals.extend(face.normals.iter().map(|&c| c as f32));
            mesh.indices.extend(face.indices.iter().map(|&i| base + i));
            mesh.face_ranges.push(FaceRange {
                face_id: encode_imported(TAG_IMPORTED_FACE, slot, fi),
                start_index: start,
                end_index: mesh.indices.len() as u32,
            });
        }
        mesh
    }

    /// Imported edges as pair-expanded polyline segments (the render layer
    /// draws edge ranges as line segments two vertices at a time).
    fn imported_edge_render(&self, slot: usize) -> EdgeRenderData {
        let body = &self.imported[slot];
        let mut vertices: Vec<f32> = Vec::new();
        let mut edge_ranges: Vec<EdgeRange> = Vec::new();
        for (ei, edge) in body.edges.iter().enumerate() {
            let start_vertex = (vertices.len() / 3) as u32;
            for w in edge.polyline.windows(2) {
                for p in w {
                    vertices.extend_from_slice(&[p[0] as f32, p[1] as f32, p[2] as f32]);
                }
            }
            let end_vertex = (vertices.len() / 3) as u32;
            if end_vertex > start_vertex {
                edge_ranges.push(EdgeRange {
                    edge_id: encode_imported(TAG_IMPORTED_EDGE, slot, ei),
                    start_vertex,
                    end_vertex,
                    curve: None,
                });
            }
        }
        EdgeRenderData {
            vertices,
            edge_ranges,
        }
    }

    fn solid_of(&self, handle: &KernelSolidHandle) -> Result<SolidId, KernelError> {
        self.solids
            .get(&handle.raw())
            .copied()
            .ok_or_else(|| KernelError::Other {
                message: format!("unknown solid handle {}", handle.raw()),
            })
    }

    /// All faces of a solid, in shell walk order.
    fn solid_faces(&self, solid: SolidId) -> Vec<FaceId> {
        let mut out = Vec::new();
        let Ok(solid_ref) = self.arena.solid(solid) else {
            return out;
        };
        for &sh in &solid_ref.shells {
            if let Ok(shell) = self.arena.shell(sh) {
                out.extend(shell.faces.iter().copied());
            }
        }
        out
    }

    /// All half-edges of a face (outer loop + rings), in walk order.
    fn face_half_edges(&self, face: FaceId) -> Vec<HalfEdgeId> {
        let mut out = Vec::new();
        let Ok(f) = self.arena.face(face) else {
            return out;
        };
        let mut loops = vec![f.outer_loop];
        loops.extend(f.inner_loops.iter().copied());
        for lid in loops {
            if let Ok(hes) = self.arena.loop_half_edges(lid) {
                out.extend(hes);
            }
        }
        out
    }

    /// Canonical (lower-id of the twin pair) undirected edges of a solid,
    /// in deterministic id order.
    fn solid_canonical_edges(&self, solid: SolidId) -> Vec<HalfEdgeId> {
        let mut set = BTreeSet::new();
        for face in self.solid_faces(solid) {
            for h in self.face_half_edges(face) {
                if let Ok(he) = self.arena.half_edge(h) {
                    set.insert(h.min(he.twin));
                }
            }
        }
        set.into_iter().collect()
    }

    /// Unique vertices of a solid, in deterministic id order.
    fn solid_vertices(&self, solid: SolidId) -> Vec<VertexId> {
        let mut set = BTreeSet::new();
        for face in self.solid_faces(solid) {
            for h in self.face_half_edges(face) {
                if let Ok(he) = self.arena.half_edge(h) {
                    set.insert(he.origin);
                }
            }
        }
        set.into_iter().collect()
    }

    fn edge_endpoints(&self, canonical: HalfEdgeId) -> Option<(Point3, Point3)> {
        let he = self.arena.half_edge(canonical).ok()?;
        let start = self.arena.vertex(he.origin).ok()?.point;
        let end = self
            .arena
            .vertex(self.arena.half_edge(he.next).ok()?.origin)
            .ok()?
            .point;
        Some((start, end))
    }

    fn vertex_signature(&self, v: VertexId) -> TopoSignature {
        let Ok(vertex) = self.arena.vertex(v) else {
            return TopoSignature::empty();
        };
        let p = vertex.point.as_array();
        TopoSignature {
            centroid: Some(p),
            bbox: Some([p[0], p[1], p[2], p[0], p[1], p[2]]),
            ..TopoSignature::empty()
        }
    }

    fn edge_signature(&self, canonical: HalfEdgeId) -> TopoSignature {
        let Some((a, b)) = self.edge_endpoints(canonical) else {
            return TopoSignature::empty();
        };
        let (a, b) = (a.as_array(), b.as_array());
        let length = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
        TopoSignature {
            length: Some(length),
            centroid: Some([
                (a[0] + b[0]) / 2.0,
                (a[1] + b[1]) / 2.0,
                (a[2] + b[2]) / 2.0,
            ]),
            bbox: Some([
                a[0].min(b[0]),
                a[1].min(b[1]),
                a[2].min(b[2]),
                a[0].max(b[0]),
                a[1].max(b[1]),
                a[2].max(b[2]),
            ]),
            ..TopoSignature::empty()
        }
    }

    /// The face's geometric fingerprint — every surface the arena holds, not
    /// just planes (N0 of `specs/agent_mechanical_design.md` §5.1). See
    /// [`crate::signature::face_signature`] for what each field carries.
    fn face_signature(&self, fid: FaceId) -> TopoSignature {
        crate::signature::face_signature(&self.arena, fid)
    }

    /// KV15b diagnosis probe (read-only, env-gated `KV2_SUBFLOOR_TWIN_PROBE`):
    /// census DISTINCT vertex pairs of `solid` closer than MIN_FEATURE_SIZE,
    /// flagging sub-TAU_MODEL pairs and direct edge connections — localizes
    /// which op MINTS a sub-floor twin pair into a chained B-Rep (the
    /// R0076/R0007/R0071/R0053 class). Never set in production/WASM.
    fn subfloor_twin_probe(&self, solid: SolidId, label: &str) {
        if std::env::var_os("KV2_SUBFLOOR_TWIN_PROBE").is_none() {
            return;
        }
        let verts = self.solid_vertices(solid);
        let pts: Vec<(VertexId, Point3)> = verts
            .iter()
            .filter_map(|&v| self.arena.vertex(v).ok().map(|vr| (v, vr.point)))
            .collect();
        let floor2 = cad_primitives::MIN_FEATURE_SIZE * cad_primitives::MIN_FEATURE_SIZE;
        let tau2 = cad_primitives::TAU_MODEL * cad_primitives::TAU_MODEL;
        for i in 0..pts.len() {
            for j in (i + 1)..pts.len() {
                let (p, q) = (pts[i].1.as_array(), pts[j].1.as_array());
                let d2 = (p[0] - q[0]).powi(2) + (p[1] - q[1]).powi(2) + (p[2] - q[2]).powi(2);
                if d2 == 0.0 || d2 >= floor2 {
                    continue;
                }
                let connected = self.solid_canonical_edges(solid).iter().any(|&h| {
                    self.edge_endpoints(h).is_some_and(|(s, e)| {
                        (s == pts[i].1 && e == pts[j].1) || (s == pts[j].1 && e == pts[i].1)
                    })
                });
                eprintln!(
                    "[subfloor-twin-probe] {label}: verts {:?}/{:?} dist={:e} sub_tau={} edge={}\n  ({},{},{})\n  ({},{},{})",
                    pts[i].0,
                    pts[j].0,
                    d2.sqrt(),
                    d2 < tau2,
                    connected,
                    p[0],
                    p[1],
                    p[2],
                    q[0],
                    q[1],
                    q[2]
                );
            }
        }
    }

    fn run_boolean(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
        op: BoolOp,
        op_name: &str,
    ) -> Result<KernelSolidHandle, KernelError> {
        let solid = self.run_boolean_solid(a, b, op, op_name)?;
        Ok(self.alloc_handle(solid))
    }

    /// Like `run_boolean`, but splits a disjoint result into one handle per
    /// body (lump). A single body returns a one-element vec.
    fn run_boolean_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
        op: BoolOp,
        op_name: &str,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        let solid = self.run_boolean_solid(a, b, op, op_name)?;
        let bodies = crate::split_solid_into_bodies(&mut self.arena, solid).map_err(|e| {
            KernelError::BooleanFailed {
                reason: format!("kernel-v2 {op_name} body split failed: {e}"),
            }
        })?;
        Ok(bodies
            .into_iter()
            .map(|sid| self.alloc_handle(sid))
            .collect())
    }

    fn run_boolean_solid(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
        op: BoolOp,
        op_name: &str,
    ) -> Result<SolidId, KernelError> {
        // STEP-import SI1 wall: imported bodies are mesh-backed and cannot
        // enter the exact boolean pipeline. The mesh-path boolean is
        // roadmapped (docs/step_import_roadmap.md SI2).
        if self.imported_slot_of(a).is_some() || self.imported_slot_of(b).is_some() {
            return Err(Self::not_supported(&format!(
                "{op_name}: imported (STEP) body operand — booleans with imported bodies are \
                 STEP-import roadmap SI2 (mesh-path boolean, docs/step_import_roadmap.md)"
            )));
        }
        let sa = self.solid_of(a)?;
        let sb = self.solid_of(b)?;
        self.subfloor_twin_probe(sa, &format!("{op_name} operand A"));
        self.subfloor_twin_probe(sb, &format!("{op_name} operand B"));
        match crate::boolean_op(&mut self.arena, sa, sb, op) {
            Ok(result) => {
                self.subfloor_twin_probe(result, &format!("{op_name} OUTPUT"));
                Ok(result)
            }
            Err(KernelV2Error::UnsupportedCoplanar) => Err(Self::not_supported(&format!(
                "{op_name}: coplanar input face pair (Yang Stage 0 coplanar preprocessing — roadmap M8 — not yet implemented)"
            ))),
            // PR-KV5b: a curved RESULT solid (partial cylinder patches from
            // a previous boolean) cannot re-enter yang-rs Stage 1 — a
            // declared boundary, not a bug (see kernel-v2 boolean.rs docs).
            Err(KernelV2Error::UnsupportedCurvedBoolean { face, reason }) => {
                // KV14 re-entry census (2026-09-04): `KV14_REENTRY_CENSUS=1`
                // prints the refusing face's structure — surface, outer loop
                // curve pattern, inner loops — so the remaining walls can be
                // designed against what the B-Rep actually carries.
                if std::env::var_os("KV14_REENTRY_CENSUS").is_some() {
                    eprintln!(
                        "[kv14-reentry] case={} op={op_name} face={face:?} reason={reason:?}\n{}",
                        std::env::var("ASSAY_CASE").unwrap_or_else(|_| "-".into()),
                        reentry_census(&self.arena, face)
                    );
                }
                Err(Self::not_supported(&format!(
                    "{op_name}: curved partial-patch operand face {face:?} [{reason}] (a previous \
                     curved boolean's result cannot re-enter yang-rs Stage 1 — no partial-patch \
                     tessellation yet)"
                )))
            }
            // Spec `cut_consumes_body`: an empty result is a CORRECT boolean
            // conclusion (the tool consumed all material), surfaced typed so
            // the engine can apply body-lifetime policy instead of recording
            // an operation error. kernel-v2 itself still has no empty solid.
            Err(KernelV2Error::EmptyBooleanResult) => Err(KernelError::BooleanEmptyResult),
            Err(e) => Err(KernelError::BooleanFailed {
                reason: format!("kernel-v2 {op_name} failed: {e}"),
            }),
        }
    }
}

impl Kernel for KernelV2Adapter {
    fn extrude_face(
        &mut self,
        face: KernelId,
        direction: [f64; 3],
        depth: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::vec3("extrude_face.direction", direction)?;
        finite::scalar("extrude_face.depth", depth)?;
        let (tag, idx) = decode(face);
        if tag != TAG_PROFILE {
            return Err(KernelError::EntityNotFound { id: face });
        }
        if !(depth.is_finite() && depth > 0.0) {
            return Err(KernelError::Other {
                message: "extrude depth must be positive".to_string(),
            });
        }
        // Legacy semantics: sweep vector = direction · depth (the legacy
        // kernel does NOT normalize the direction).
        let w = [
            direction[0] * depth,
            direction[1] * depth,
            direction[2] * depth,
        ];
        let dist = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        if !(dist.is_finite() && dist > 0.0) {
            return Err(KernelError::Other {
                message: "extrude direction is zero or non-finite".to_string(),
            });
        }
        let profile = self
            .staged
            .remove(&(idx as u64))
            .ok_or(KernelError::EntityNotFound { id: face })?;
        let result = crate::extrude(
            &mut self.arena,
            &profile,
            Vector3::new(w[0], w[1], w[2]),
            dist,
        )
        .map_err(|e| match e {
            // Capability walls: typed NotSupported, as revolve and sweep
            // report theirs. An oblique sweep of a circle or an arc is an
            // elliptic cylinder, which the kernel does not represent.
            KernelV2Error::ExtrudeObliqueCircleUnsupported => Self::not_supported(
                "extrude_face: a circle profile extruded obliquely to its plane sweeps an \
                 elliptic cylinder (kernel-v2)",
            ),
            KernelV2Error::ExtrudeObliqueArcUnsupported => Self::not_supported(
                "extrude_face: a profile with arc edges extruded obliquely to its plane \
                 sweeps elliptic-cylinder patches (kernel-v2)",
            ),
            KernelV2Error::ExtrudeArcHolesUnsupported => Self::not_supported(
                "extrude_face: a profile with arc edges and hole loops (kernel-v2 KV12 E4)",
            ),
            // Invalid input: plain errors, never the NotSupported marker.
            other => KernelError::Other {
                message: format!("kernel-v2 extrude failed: {other}"),
            },
        })?;
        self.subfloor_twin_probe(result.solid, "extrude OUTPUT");
        Ok(self.alloc_handle(result.solid))
    }

    fn revolve_face(
        &mut self,
        face: KernelId,
        axis_origin: [f64; 3],
        axis_direction: [f64; 3],
        angle: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::vec3("revolve_face.axis_origin", axis_origin)?;
        finite::vec3("revolve_face.axis_direction", axis_direction)?;
        finite::scalar("revolve_face.angle", angle)?;
        let (tag, idx) = decode(face);
        if tag != TAG_PROFILE {
            return Err(KernelError::EntityNotFound { id: face });
        }
        let profile = self
            .staged
            .remove(&(idx as u64))
            .ok_or(KernelError::EntityNotFound { id: face })?;
        // Legacy trait convention: angle in DEGREES (modeling-ops passes
        // RevolveParams.angle through unchanged).
        let result = crate::revolve(
            &mut self.arena,
            &profile,
            Point3::new(axis_origin[0], axis_origin[1], axis_origin[2]),
            Vector3::new(axis_direction[0], axis_direction[1], axis_direction[2]),
            angle.to_radians(),
        )
        .map_err(|e| match e {
            // Capability walls: typed NotSupported (assay UNSUPPORTED).
            KernelV2Error::RevolveCircleProfileUnsupported => Self::not_supported(
                "revolve_face: full-turn circle profile sweeps a CLOSED torus (kernel-v2 roadmap KV6d; PARTIAL-turn circle revolve → torus is supported)",
            ),
            KernelV2Error::ArcPolygonProfileUnsupported => Self::not_supported(
                "revolve_face: a profile with arc edges — an arc swept about the axis is a \
                 torus or sphere patch, which the revolve does not build (kernel-v2)",
            ),
            // Invalid input: plain errors — the message must NOT carry the
            // NotSupported marker (F0073/F0074 pin expect_rebuild_error).
            KernelV2Error::RevolveAxisIntersectsHole { hole } => KernelError::Other {
                message: format!(
                    "kernel-v2 revolve failed: hole loop {hole} of the profile touches or \
                     crosses the revolve axis"
                ),
            },
            // A shape the revolve does not build yet, by name: the same
            // wall sweep reports for its own `NotImplemented`.
            KernelV2Error::NotImplemented(what) => {
                Self::not_supported(&format!("revolve_face: {what} (kernel-v2)"))
            }
            other => KernelError::Other {
                message: format!("kernel-v2 revolve failed: {other}"),
            },
        })?;
        self.subfloor_twin_probe(result.solid, "revolve OUTPUT");
        Ok(self.alloc_handle(result.solid))
    }

    fn boolean_union(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.run_boolean(a, b, BoolOp::Union, "boolean_union")
    }

    fn boolean_subtract(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.run_boolean(a, b, BoolOp::Subtract, "boolean_subtract")
    }

    fn boolean_intersect(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<KernelSolidHandle, KernelError> {
        self.run_boolean(a, b, BoolOp::Intersect, "boolean_intersect")
    }

    // Multi-body variants: a boolean can yield spatially-disjoint lumps (e.g.
    // a union of far-apart bodies). Split them so each renders/selects as its
    // own body instead of collapsing into one.
    fn boolean_union_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.run_boolean_multi(a, b, BoolOp::Union, "boolean_union")
    }

    fn boolean_subtract_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.run_boolean_multi(a, b, BoolOp::Subtract, "boolean_subtract")
    }

    fn boolean_intersect_multi(
        &mut self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Vec<KernelSolidHandle>, KernelError> {
        self.run_boolean_multi(a, b, BoolOp::Intersect, "boolean_intersect")
    }

    fn fillet_edges(
        &mut self,
        _solid: &KernelSolidHandle,
        _edges: &[KernelId],
        _radius: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        Err(Self::not_supported(
            "fillet_edges (deferred indefinitely; not in kernel-v2)",
        ))
    }

    fn chamfer_edges(
        &mut self,
        _solid: &KernelSolidHandle,
        _edges: &[KernelId],
        _distance: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        Err(Self::not_supported(
            "chamfer_edges (deferred indefinitely; not in kernel-v2)",
        ))
    }

    fn shell(
        &mut self,
        _solid: &KernelSolidHandle,
        _faces_to_remove: &[KernelId],
        _thickness: f64,
    ) -> Result<KernelSolidHandle, KernelError> {
        Err(Self::not_supported(
            "shell (deferred indefinitely; not in kernel-v2)",
        ))
    }

    fn pipe(
        &mut self,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
        path: &[PipePathSegment],
        radius: f64,
        inner_radius: Option<f64>,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::vec3("pipe.plane_origin", plane_origin)?;
        finite::vec3("pipe.plane_normal", plane_normal)?;
        finite::vec3("pipe.plane_x_axis", plane_x_axis)?;
        for (i, seg) in path.iter().enumerate() {
            finite::pipe_segment(&format!("pipe.path[{i}]"), seg)?;
        }
        finite::scalar("pipe.radius", radius)?;
        finite::opt_scalar("pipe.inner_radius", inner_radius)?;
        // Same frame convention as `make_faces_from_profiles`: y = n × x.
        let n = plane_normal;
        let x = plane_x_axis;
        let y = [
            n[1] * x[2] - n[2] * x[1],
            n[2] * x[0] - n[0] * x[2],
            n[0] * x[1] - n[1] * x[0],
        ];
        let origin = Point3::new(plane_origin[0], plane_origin[1], plane_origin[2]);
        let ux = Vector3::new(x[0], x[1], x[2]);
        let vy = Vector3::new(y[0], y[1], y[2]);
        let edges: Vec<crate::ProfileEdge> = path
            .iter()
            .map(|seg| match *seg {
                PipePathSegment::Line { a, b } => crate::ProfileEdge::Line {
                    a: Point2::new(a.0, a.1),
                    b: Point2::new(b.0, b.1),
                },
                PipePathSegment::Arc {
                    a,
                    b,
                    center,
                    radius,
                    ccw,
                } => crate::ProfileEdge::Arc {
                    a: Point2::new(a.0, a.1),
                    b: Point2::new(b.0, b.1),
                    center: Point2::new(center.0, center.1),
                    radius,
                    ccw,
                },
            })
            .collect();
        let map_err = |e: KernelV2Error| {
            match e {
            // Capability walls: typed NotSupported (assay UNSUPPORTED).
            KernelV2Error::PipeClosedPathUnsupported => Self::not_supported(
                "pipe: closed path loops (a genus-1 ring) are a later slice (spec b2_pipe_sweep.md)",
            ),
            // Invalid input: plain errors — never the NotSupported marker.
            other => KernelError::Other {
                message: format!("kernel-v2 pipe failed: {other}"),
            },
        }
        };
        let path = crate::PipePath::new(origin, ux, vy, edges).map_err(map_err)?;
        let result = crate::pipe(&mut self.arena, &path, radius, inner_radius).map_err(map_err)?;
        self.subfloor_twin_probe(result.solid, "pipe OUTPUT");
        Ok(self.alloc_handle(result.solid))
    }

    fn sweep(
        &mut self,
        section: &SweepSection,
        path: &waffle_types::sketch3d::Chain3d,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::sweep_section("sweep.section", section)?;
        finite::chain3d("sweep.path", path)?;
        // Same frame convention as `make_faces_from_profiles` and `pipe`:
        // y = n × x. The section is a polygon in that frame's (u, v).
        let n = section.plane_normal;
        let x = section.plane_x_axis;
        let y = [
            n[1] * x[2] - n[2] * x[1],
            n[2] * x[0] - n[0] * x[2],
            n[0] * x[1] - n[1] * x[0],
        ];
        let origin = Point3::new(
            section.plane_origin[0],
            section.plane_origin[1],
            section.plane_origin[2],
        );
        let ux = Vector3::new(x[0], x[1], x[2]);
        let vy = Vector3::new(y[0], y[1], y[2]);
        let to_pts = |loop_: &[(f64, f64)]| -> Vec<Point2> {
            loop_.iter().map(|&(u, v)| Point2::new(u, v)).collect()
        };
        let outer = to_pts(&section.outer);
        let holes: Vec<Vec<Point2>> = section.holes.iter().map(|h| to_pts(h)).collect();
        let map_err = |e: KernelV2Error| match e {
            // Capability walls: typed NotSupported (assay UNSUPPORTED). The
            // roadmap items are named in `specs/b6_general_sweep.md` §2/§11.
            KernelV2Error::SweepSectionUnsupported { reason } => {
                Self::not_supported(&format!("sweep: {reason} (spec b6_general_sweep.md S4)"))
            }
            KernelV2Error::SweepObliqueEdgeOnBend { segment, edge } => {
                Self::not_supported(&format!(
                    "sweep: section edge {edge} is oblique to the bend axis of path segment \
                     {segment} — an arc-bounded cone patch (spec b6_general_sweep.md S3)"
                ))
            }
            KernelV2Error::SweepClosedPathTwisted => Self::not_supported(
                "sweep: the closed 3D path's transported frame does not return to its start \
                 (spec b6_general_sweep.md §5)",
            ),
            KernelV2Error::NotImplemented(what) => {
                Self::not_supported(&format!("sweep: {what} (spec b6_general_sweep.md)"))
            }
            // Invalid input (the pierce rule, a bad chain, a corner that
            // does not fit): plain errors — never the NotSupported marker.
            other => KernelError::Other {
                message: format!("kernel-v2 sweep failed: {other}"),
            },
        };
        let profile = crate::Profile::new(origin, ux, vy, outer, holes).map_err(map_err)?;
        let sweep_path = crate::SweepPath::new(path, &profile).map_err(map_err)?;
        let result = crate::sweep(&mut self.arena, &sweep_path).map_err(map_err)?;
        self.subfloor_twin_probe(result.solid, "sweep OUTPUT");
        Ok(self.alloc_handle(result.solid))
    }

    fn transform_body(
        &mut self,
        solid: &KernelSolidHandle,
        placement: &waffle_types::kernel::RigidPlacement,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::placement("transform_body.placement", placement)?;
        if self.imported_slot_of(solid).is_some() {
            return Err(Self::not_supported(
                "transform_body: imported (STEP) mesh-backed body — placing an imported \
                 body is STEP-import roadmap SI2 (docs/step_import_roadmap.md)",
            ));
        }
        let sid = self.solid_of(solid)?;
        let copy = crate::transform::transform_solid(&mut self.arena, sid, placement).map_err(
            |e| match e {
                KernelV2Error::TransformNotRigid { reason } => KernelError::Other {
                    message: format!("transform_body: {reason}"),
                },
                other => KernelError::Other {
                    message: format!("kernel-v2 transform_body failed: {other}"),
                },
            },
        )?;
        Ok(self.alloc_handle(copy))
    }

    fn mirror_body(
        &mut self,
        solid: &KernelSolidHandle,
        plane: &waffle_types::kernel::MirrorPlane,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::vec3("mirror_body.plane.point", plane.point)?;
        finite::vec3("mirror_body.plane.normal", plane.normal)?;
        if self.imported_slot_of(solid).is_some() {
            return Err(Self::not_supported(
                "mirror_body: imported (STEP) mesh-backed body — placing an imported \
                 body is STEP-import roadmap SI2 (docs/step_import_roadmap.md)",
            ));
        }
        let sid = self.solid_of(solid)?;
        let copy =
            crate::transform::mirror_solid(&mut self.arena, sid, plane).map_err(|e| match e {
                KernelV2Error::TransformNotRigid { reason } => KernelError::Other {
                    message: format!("mirror_body: {reason}"),
                },
                other => KernelError::Other {
                    message: format!("kernel-v2 mirror_body failed: {other}"),
                },
            })?;
        Ok(self.alloc_handle(copy))
    }

    fn import_body(
        &mut self,
        data: &waffle_types::kernel::ImportedBodyData,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::imported_body("import_body", data)?;
        if data.is_empty() {
            return Err(KernelError::Other {
                message: "import_body: no faces to import".to_string(),
            });
        }
        if self.imported.len() >= IMPORTED_MAX_BODIES {
            return Err(KernelError::Other {
                message: format!(
                    "import_body: imported-body slots exhausted ({IMPORTED_MAX_BODIES} per session)"
                ),
            });
        }
        let body = crate::imported::ImportedBody::from_data(data);
        let entities = body
            .faces
            .len()
            .max(body.edges.len())
            .max(body.vertices.len());
        if entities >= IMPORTED_MAX_ENTITIES {
            return Err(KernelError::Other {
                message: format!(
                    "import_body: body has {entities} entities of one kind (max {IMPORTED_MAX_ENTITIES})"
                ),
            });
        }
        let slot = self.imported.len();
        self.imported.push(body);
        let raw = self.next_handle;
        self.next_handle += 1;
        self.imported_handles.insert(raw, slot);
        Ok(KernelSolidHandle::from_raw(raw))
    }

    /// SI5 C6: an exact analytic shell enters the arena through
    /// [`crate::ingest_analytic`] and comes back as an ordinary arena solid —
    /// every branch keyed on `imported_slot_of` is bypassed, so the body
    /// renders through the kernel's own tessellator, integrates exactly,
    /// exports analytically and is a boolean operand. A refusal is the
    /// ingest's own typed finding, forwarded verbatim: the caller falls back
    /// to the mesh tier and names the reason.
    fn import_analytic_shell(
        &mut self,
        shell: &waffle_types::kernel::AnalyticShellData,
    ) -> Result<KernelSolidHandle, KernelError> {
        finite::analytic_shell("import_analytic_shell", shell)?;
        let solid =
            crate::ingest_analytic(&mut self.arena, shell).map_err(|e| KernelError::Other {
                message: format!("exact ingestion refused: {e}"),
            })?;
        Ok(self.alloc_handle(solid))
    }

    fn export_step(
        &mut self,
        solid: &KernelSolidHandle,
        file_name: &str,
    ) -> Result<String, KernelError> {
        self.export_step_bodies(
            &[StepExportBody {
                handle: solid.clone(),
                name: "Body".to_string(),
                placement: None,
            }],
            file_name,
        )
    }

    fn export_step_bodies(
        &mut self,
        bodies: &[StepExportBody],
        file_name: &str,
    ) -> Result<String, KernelError> {
        for (i, b) in bodies.iter().enumerate() {
            finite::opt_placement(
                &format!("export_step_bodies[{i}].placement"),
                b.placement.as_ref(),
            )?;
        }
        let mut solids = Vec::with_capacity(bodies.len());
        for b in bodies {
            // A mesh-backed imported body never entered the exact arena;
            // there is no analytic geometry to write (its own STEP text is
            // the document's source). Loud, named — never a faceted stand-in.
            if self.imported_slot_of(&b.handle).is_some() {
                return Err(KernelError::NotSupported {
                    operation: format!("export_step of the imported mesh-backed body `{}`", b.name),
                });
            }
            solids.push(crate::step_export::StepSolid {
                solid: self.solid_of(&b.handle)?,
                name: b.name.clone(),
                placement: b.placement.unwrap_or_default(),
            });
        }
        crate::step_export::write_step(&self.arena, &solids, file_name).map_err(|e| {
            KernelError::Other {
                message: format!("STEP export: {e}"),
            }
        })
    }

    fn tessellate(
        &mut self,
        solid: &KernelSolidHandle,
        _tolerance: f64, // planar tessellation is exact; tolerance is moot
    ) -> Result<RenderMesh, KernelError> {
        if let Some(slot) = self.imported_slot_of(solid) {
            return Ok(self.imported_render_mesh(slot));
        }
        let sid = self.solid_of(solid)?;
        // Defense in depth: a solid that fails kernel-v2 validation must
        // never be silently rendered.
        crate::validate_solid(&self.arena, sid).map_err(|e| KernelError::Other {
            message: format!("kernel-v2 validate_solid failed before tessellation: {e}"),
        })?;
        let mesh =
            crate::tessellate(&self.arena, sid).map_err(|e| KernelError::TessellationFailed {
                reason: format!("kernel-v2 tessellation failed: {e}"),
            })?;
        Ok(RenderMesh {
            vertices: mesh.positions.iter().map(|&c| c as f32).collect(),
            normals: mesh.normals.iter().map(|&c| c as f32).collect(),
            indices: mesh.indices,
            face_ranges: mesh
                .face_ranges
                .iter()
                .map(|r| FaceRange {
                    face_id: encode_face(r.face),
                    start_index: r.start,
                    end_index: r.start + r.count,
                })
                .collect(),
        })
    }

    fn extract_edges(
        &mut self,
        solid: &KernelSolidHandle,
        _tolerance: f64,
    ) -> Result<EdgeRenderData, KernelError> {
        if let Some(slot) = self.imported_slot_of(solid) {
            return Ok(self.imported_edge_render(slot));
        }
        let sid = self.solid_of(solid)?;
        // Curved edges export as their render polylines (the SAME chord-bound
        // samples `introspect::extract_edges` reports); before this they were
        // exported as bare endpoint chords, so a rounded outline projected as
        // straight lines (the step_extrude.waffle offset regression).
        // Circular edges additionally carry their analytic descriptor so
        // sketch projection can mint TRUE arcs.
        let n_seg =
            crate::tessellate::circle_segment_count(crate::tessellate::RENDER_CHORD_TOLERANCE_REL);
        let mut vertices: Vec<f32> = Vec::new();
        let mut edge_ranges: Vec<EdgeRange> = Vec::new();
        for canonical in self.solid_canonical_edges(sid) {
            let Ok(polyline) = crate::introspect::edge_polyline(&self.arena, canonical, n_seg)
            else {
                continue;
            };
            if polyline.len() < 2 {
                continue;
            }
            let Ok(he) = self.arena.half_edge(canonical) else {
                continue;
            };
            let curve = match he.curve {
                Curve::Circle {
                    center,
                    normal,
                    radius,
                } => Some(waffle_types::kernel::EdgeCurve::Circle {
                    center: center.as_array(),
                    normal: [normal.x, normal.y, normal.z],
                    radius,
                }),
                Curve::Arc {
                    center,
                    normal,
                    radius,
                } => Some(waffle_types::kernel::EdgeCurve::Arc {
                    center: center.as_array(),
                    normal: [normal.x, normal.y, normal.z],
                    radius,
                }),
                _ => None,
            };
            let start_vertex = (vertices.len() / 3) as u32;
            for p in polyline {
                let p = p.as_array();
                vertices.extend_from_slice(&[p[0] as f32, p[1] as f32, p[2] as f32]);
            }
            edge_ranges.push(EdgeRange {
                edge_id: encode_edge(canonical),
                start_vertex,
                end_vertex: (vertices.len() / 3) as u32,
                curve,
            });
        }
        Ok(EdgeRenderData {
            vertices,
            edge_ranges,
        })
    }

    fn make_faces_from_profiles(
        &mut self,
        profiles: &[ClosedProfile],
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
        positions: &HashMap<u32, (f64, f64)>,
    ) -> Result<Vec<KernelId>, KernelError> {
        finite::vec3("make_faces_from_profiles.plane_origin", plane_origin)?;
        finite::vec3("make_faces_from_profiles.plane_normal", plane_normal)?;
        finite::vec3("make_faces_from_profiles.plane_x_axis", plane_x_axis)?;
        for (i, profile) in profiles.iter().enumerate() {
            finite::closed_profile(&format!("make_faces_from_profiles.profiles[{i}]"), profile)?;
        }
        // Legacy frame convention: y axis = normal × x axis.
        let n = plane_normal;
        let x = plane_x_axis;
        let y = [
            n[1] * x[2] - n[2] * x[1],
            n[2] * x[0] - n[0] * x[2],
            n[0] * x[1] - n[1] * x[0],
        ];

        // Build the plane frame once (shared by every staged profile).
        let origin = Point3::new(plane_origin[0], plane_origin[1], plane_origin[2]);
        let ux = Vector3::new(x[0], x[1], x[2]);
        let vy = Vector3::new(y[0], y[1], y[2]);

        // A profile's planar shape, classified before staging so KV14 can group
        // inner loops into the outer that contains them.
        enum Shape {
            Circle {
                center: Point2,
                radius: f64,
            },
            Polygon {
                pts: Vec<Point2>,
                is_outer: bool,
            },
            /// KV12 Tier 2: an exact line/arc loop reconstructed from
            /// `arc_segments`. `chord_pts` are the loop's vertices: with an
            /// authored `vertex_ids` polygon, the Tier-1 chord polygon — kept
            /// for hole grouping and as the loud fallback if `arc_polygon`
            /// validation rejects the loop. `exact_only` marks a loop with NO
            /// authored chord polygon behind it: `chord_pts` are then its
            /// corner vertices alone, read for a hole's witness and nothing
            /// else — the loop stages exactly or the call is an error.
            ArcPolygon {
                edges: Vec<crate::ProfileEdge>,
                chord_pts: Vec<Point2>,
                is_outer: bool,
                exact_only: bool,
            },
        }

        // ── pass 1: classify each profile (capability walls fire here) ──────
        let mut shapes: Vec<Shape> = Vec::with_capacity(profiles.len());
        for profile in profiles {
            // PR-KV5b: circle profiles (legacy semantics: center in (u, v),
            // radius in meters).
            if let Some(circle) = &profile.circle {
                shapes.push(Shape::Circle {
                    center: Point2::new(circle.center_u, circle.center_v),
                    radius: circle.radius,
                });
                continue;
            }
            // PR-KV8: a spline-annotated profile (gears) extrudes its
            // authored `vertex_ids` polygon. Without one, the profile's exact
            // edge is the B-spline itself and its sweep a B-spline surface —
            // geometry this kernel does not represent (its curves and
            // surfaces are analytic; roadmap F5b builds the parametric
            // interface). A typed wall, never a polygon through the control
            // points.
            if !profile.spline_segments.is_empty() && profile.vertex_ids.is_empty() {
                return Err(Self::not_supported(
                    "make_faces_from_profiles: spline-segment profile without a vertex_ids \
                     polygon — its exact edge is a B-spline curve and its sweep a B-spline \
                     surface, which kernel-v2 does not represent (analytic curves and \
                     surfaces only; roadmap F5b)",
                ));
            }
            // An arc-segment profile WITHOUT a `vertex_ids` polygon stages
            // from its exact geometry: its loop is `entity_ids` read as
            // solved point ids (the same fallback a polygon profile has),
            // and its arc segments index that loop. The kernel cannot read
            // sketch ENTITY ids, so a loop named only by those is no loop.
            let bare_arcs = !profile.arc_segments.is_empty() && profile.vertex_ids.is_empty();
            if bare_arcs
                && !profile.entity_ids.is_empty()
                && !profile
                    .entity_ids
                    .iter()
                    .all(|id| positions.contains_key(id))
            {
                return Err(KernelError::Other {
                    message: "make_faces_from_profiles: arc-segment profile names no vertex \
                              loop — vertex_ids is empty and entity_ids are not solved point \
                              ids, so its arc segments index nothing"
                        .to_string(),
                });
            }

            // Vertex key selection: prefer vertex_ids, fall back to entity_ids,
            // then sorted position keys.
            let keys: Vec<u32> = if !profile.vertex_ids.is_empty()
                && profile
                    .vertex_ids
                    .iter()
                    .all(|id| positions.contains_key(id))
            {
                profile.vertex_ids.clone()
            } else if !profile.entity_ids.is_empty()
                && profile
                    .entity_ids
                    .iter()
                    .all(|id| positions.contains_key(id))
            {
                profile.entity_ids.clone()
            } else {
                let mut k: Vec<u32> = positions.keys().copied().collect();
                k.sort();
                k
            };

            // A loop with an arc in it closes on two vertices (a chord and
            // its arc, or two arcs); a polygon needs three.
            if bare_arcs && keys.len() < 2 {
                return Err(KernelError::Other {
                    message: format!(
                        "Need at least 2 vertices for an arc loop, got {}",
                        keys.len()
                    ),
                });
            }
            if !bare_arcs && keys.len() < 3 {
                return Err(KernelError::Other {
                    message: format!("Need at least 3 vertices for a polygon, got {}", keys.len()),
                });
            }

            // Every position the polygon actually reads, checked where it is
            // read: `keys` may be the profile's own ids or (legacy) every
            // position the sketch has, and an unread construction point is
            // not this profile's geometry.
            let pts2: Vec<Point2> = keys
                .iter()
                .map(|k| {
                    let (pu, pv) = positions[k];
                    finite::uv(
                        &format!("make_faces_from_profiles.positions[{k}]"),
                        (pu, pv),
                    )?;
                    Ok(Point2::new(pu, pv))
                })
                .collect::<Result<_, KernelError>>()?;

            // KV12 Tier 2: if this profile carries arc segments over an
            // authored `vertex_ids` polygon, reconstruct an exact line/arc
            // loop (arc edges → cylinder side patches). The chord polygon is
            // retained as the loud fallback if reconstruction or simplicity
            // validation declines the exact form. The arc-segment indices are
            // into `vertex_ids`, which is exactly `keys` here.
            let used_vertex_ids = !profile.vertex_ids.is_empty()
                && keys.len() == profile.vertex_ids.len()
                && keys.iter().zip(&profile.vertex_ids).all(|(a, b)| a == b);
            if !profile.arc_segments.is_empty() && used_vertex_ids {
                match reconstruct_arc_polygon_edges(&pts2, &profile.arc_segments) {
                    Ok(edges) => {
                        shapes.push(Shape::ArcPolygon {
                            edges,
                            chord_pts: pts2,
                            is_outer: profile.is_outer,
                            exact_only: false,
                        });
                        continue;
                    }
                    Err(reason) => eprintln!(
                        "kernel-v2 KV12: arc-segment reconstruction declined ({reason}); \
                         falling back to the Tier-1 chord polygon"
                    ),
                }
            }
            // No authored chord polygon: the same reconstruction over the
            // loop's own vertices, and nothing to fall back to — a segment
            // that is not an exact arc of its loop is an error, never a
            // chord.
            if bare_arcs {
                let edges = reconstruct_arc_polygon_edges(&pts2, &profile.arc_segments).map_err(
                    |reason| KernelError::Other {
                        message: format!(
                            "make_faces_from_profiles: arc-segment profile without a \
                             vertex_ids polygon is not an exact line/arc loop: {reason}"
                        ),
                    },
                )?;
                shapes.push(Shape::ArcPolygon {
                    edges,
                    chord_pts: pts2,
                    is_outer: profile.is_outer,
                    exact_only: true,
                });
                continue;
            }
            shapes.push(Shape::Polygon {
                pts: pts2,
                is_outer: profile.is_outer,
            });
        }

        // ── pass 2 (KV14): assign each inner loop to its containing outer ───
        // A single sketch's holed region arrives as an `is_outer` outer plus
        // `is_outer=false` inner loops. Attach each inner to the SMALLEST outer
        // whose interior contains it (witness vertex). Grouping is an f64
        // heuristic — `Profile::new` validates containment/disjointness/nesting
        // exactly and CCW-normalizes every loop, so a mis-assignment fails loud.
        let shape_is_outer = |s: &Shape| match s {
            Shape::Circle { .. } => true,
            Shape::Polygon { is_outer, .. } | Shape::ArcPolygon { is_outer, .. } => *is_outer,
        };
        let shape_area = |s: &Shape| -> f64 {
            match s {
                Shape::Circle { radius, .. } => std::f64::consts::PI * radius * radius,
                Shape::Polygon { pts, .. } => polygon_area_abs(pts),
                // No chord polygon to measure: the loop's own area.
                Shape::ArcPolygon {
                    edges,
                    exact_only: true,
                    ..
                } => arc_loop_area_abs(edges),
                Shape::ArcPolygon { chord_pts, .. } => polygon_area_abs(chord_pts),
            }
        };
        // `p` is the hole's witness; `hole_vertices` stand in for it where
        // the exact arc-aware test finds its ray degenerate.
        let outer_contains = |s: &Shape, p: Point2, hole_vertices: &[Point2]| -> bool {
            match s {
                Shape::Circle { center, radius } => {
                    let dx = p.x() - center.x();
                    let dy = p.y() - center.y();
                    dx * dx + dy * dy < radius * radius
                }
                Shape::Polygon { pts, is_outer } => *is_outer && point_in_polygon_2d(p, pts),
                // No chord polygon: the exact line/arc region itself.
                Shape::ArcPolygon {
                    edges,
                    is_outer,
                    exact_only: true,
                    ..
                } => {
                    *is_outer
                        && std::iter::once(p)
                            .chain(hole_vertices.iter().copied())
                            .find_map(|w| crate::profile::point_in_arc_region(w, edges))
                            .unwrap_or(false)
                }
                Shape::ArcPolygon {
                    chord_pts,
                    is_outer,
                    ..
                } => *is_outer && point_in_polygon_2d(p, chord_pts),
            }
        };
        // outer index → indices of the inner loops it contains.
        let mut holes_for: std::collections::HashMap<usize, Vec<usize>> =
            std::collections::HashMap::new();
        for i in 0..shapes.len() {
            // An inner (`is_outer == false`) polygon or arc loop is a hole;
            // group it by its vertices' centroid.
            let inner_pts: Option<&Vec<Point2>> = match &shapes[i] {
                Shape::Polygon {
                    pts,
                    is_outer: false,
                } => Some(pts),
                Shape::ArcPolygon {
                    chord_pts,
                    is_outer: false,
                    ..
                } => Some(chord_pts),
                _ => None,
            };
            if let Some(pts) = inner_pts {
                // Witness = centroid (robustly interior, unlike a vertex which
                // can sit on a coincident outer's boundary).
                let n = pts.len() as f64;
                let cx = pts.iter().map(|p| p.x()).sum::<f64>() / n;
                let cy = pts.iter().map(|p| p.y()).sum::<f64>() / n;
                let witness = Point2::new(cx, cy);
                let hole_area = shape_area(&shapes[i]);
                // Candidate outers must STRICTLY enclose the hole — a real hole
                // has strictly smaller area. This rejects the app's redundant
                // same-loop pairing (a loop emitted as both outer and hole),
                // which would otherwise build a degenerate hole == outer.
                let container = (0..shapes.len())
                    .filter(|&j| {
                        j != i
                            && shape_is_outer(&shapes[j])
                            && shape_area(&shapes[j]) > hole_area * (1.0 + cad_primitives::TAU_EVAL)
                            && outer_contains(&shapes[j], witness, pts)
                    })
                    .min_by(|&a, &b| {
                        shape_area(&shapes[a])
                            .partial_cmp(&shape_area(&shapes[b]))
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                if let Some(j) = container {
                    holes_for.entry(j).or_default().push(i);
                }
            }
        }

        // A hole loop's Tier-1 chord polygon (for Profile::new holes).
        let shape_chord_pts = |s: &Shape| -> Vec<Point2> {
            match s {
                Shape::Circle { center, radius } => polygonize_circle(*center, *radius),
                Shape::Polygon { pts, .. } => pts.clone(),
                Shape::ArcPolygon { chord_pts, .. } => chord_pts.clone(),
            }
        };
        // A hole loop's exact `ProfileEdge` loop (for Tier-2 arc_polygon holes):
        // an arc hole keeps its arcs, a polygon/circle hole becomes line edges.
        let shape_edges = |s: &Shape| -> Vec<crate::ProfileEdge> {
            match s {
                Shape::ArcPolygon { edges, .. } => edges.clone(),
                Shape::Polygon { pts, .. } => pts_to_line_edges(pts),
                Shape::Circle { center, radius } => {
                    pts_to_line_edges(&polygonize_circle(*center, *radius))
                }
            }
        };

        // A loop with no chord polygon behind it: it stages as exact edges or
        // not at all, and so does any outer that carries it as a hole.
        let exact_only = |s: &Shape| {
            matches!(
                s,
                Shape::ArcPolygon {
                    exact_only: true,
                    ..
                }
            )
        };
        let exact_error = |e: KernelV2Error| KernelError::Other {
            message: format!(
                "kernel-v2 arc profile without a vertex_ids polygon rejected: {e} \
                 (its arcs are not replaced by chords)"
            ),
        };

        // ── pass 3: stage one profile per input index (profile_index contract)
        // An outer's index → its holed face; an inner's index → that inner as a
        // standalone face (so selecting just the hole region still extrudes).
        let no_holes: Vec<usize> = Vec::new();
        let mut out = Vec::with_capacity(shapes.len());
        for (i, s) in shapes.iter().enumerate() {
            let hole_idx: &Vec<usize> = holes_for.get(&i).unwrap_or(&no_holes);
            let kv2_profile = match s {
                Shape::Circle { center, radius } => {
                    if hole_idx.iter().any(|&h| exact_only(&shapes[h])) {
                        // An exact arc hole needs an exact outer to sit in:
                        // the rim as four quarter arcs.
                        let holes = hole_idx.iter().map(|&h| shape_edges(&shapes[h])).collect();
                        crate::Profile::arc_polygon(
                            origin,
                            ux,
                            vy,
                            circle_arc_edges(*center, *radius),
                            holes,
                        )
                        .map_err(exact_error)?
                    } else if !hole_idx.is_empty() {
                        // A circle rim with holes needs a polygon outer to carry
                        // them (a true holed circle): polygonize the rim.
                        let holes = hole_idx
                            .iter()
                            .map(|&h| shape_chord_pts(&shapes[h]))
                            .collect();
                        crate::Profile::new(
                            origin,
                            ux,
                            vy,
                            polygonize_circle(*center, *radius),
                            holes,
                        )
                        .map_err(|e| KernelError::Other {
                            message: format!("kernel-v2 holed circle profile rejected: {e}"),
                        })?
                    } else {
                        crate::Profile::circle(origin, ux, vy, *center, *radius).map_err(|e| {
                            KernelError::Other {
                                message: format!("kernel-v2 circle profile rejected: {e}"),
                            }
                        })?
                    }
                }
                Shape::Polygon { pts, is_outer }
                    if *is_outer && hole_idx.iter().any(|&h| exact_only(&shapes[h])) =>
                {
                    // An exact arc hole in a polygon outer: the outer's
                    // straight edges and the hole's arcs in one exact loop set.
                    let holes = hole_idx.iter().map(|&h| shape_edges(&shapes[h])).collect();
                    crate::Profile::arc_polygon(origin, ux, vy, pts_to_line_edges(pts), holes)
                        .map_err(exact_error)?
                }
                Shape::Polygon { pts, is_outer } => {
                    let holes = if *is_outer {
                        hole_idx
                            .iter()
                            .map(|&h| shape_chord_pts(&shapes[h]))
                            .collect()
                    } else {
                        Vec::new()
                    };
                    crate::Profile::new(origin, ux, vy, pts.clone(), holes).map_err(|e| {
                        KernelError::Other {
                            message: format!("kernel-v2 profile rejected: {e}"),
                        }
                    })?
                }
                Shape::ArcPolygon {
                    edges,
                    chord_pts,
                    is_outer,
                    exact_only: own_exact_only,
                } => {
                    let holes_here: &[usize] = if *is_outer { hole_idx } else { &[] };
                    // Tier 2 (E4 + E4b): the exact arc loop with exact arc
                    // holes — `Profile::arc_polygon` is the exact gate (cylinder
                    // walls on the outer AND arc holes). On ANY decline (failed
                    // simplicity / containment, or a malformed loop) fall back
                    // LOUDLY to the Tier-1 chord polygon, so no input regresses.
                    let hole_edge_loops: Vec<Vec<crate::ProfileEdge>> = holes_here
                        .iter()
                        .map(|&h| shape_edges(&shapes[h]))
                        .collect();
                    let tier2 =
                        crate::Profile::arc_polygon(origin, ux, vy, edges.clone(), hole_edge_loops);
                    // With no chord polygon behind the loop, or behind one of
                    // its holes, there is no Tier 1: the decline is the answer.
                    let must_be_exact =
                        *own_exact_only || holes_here.iter().any(|&h| exact_only(&shapes[h]));
                    if must_be_exact {
                        tier2.map_err(exact_error)?
                    } else if let Ok(p) = tier2 {
                        p
                    } else {
                        eprintln!(
                            "kernel-v2 KV12: arc profile declined Tier 2 (simplicity / \
                             containment) → Tier-1 chord polygon"
                        );
                        let holes = holes_here
                            .iter()
                            .map(|&h| shape_chord_pts(&shapes[h]))
                            .collect();
                        crate::Profile::new(origin, ux, vy, chord_pts.clone(), holes).map_err(
                            |e| KernelError::Other {
                                message: format!("kernel-v2 profile rejected: {e}"),
                            },
                        )?
                    }
                }
            };
            let idx = self.next_staged;
            self.next_staged += 1;
            self.staged.insert(idx, kv2_profile);
            out.push(KernelId(TAG_PROFILE | idx));
        }
        Ok(out)
    }

    fn make_face_from_region(
        &mut self,
        region: &waffle_types::Region,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
        plane_x_axis: [f64; 3],
    ) -> Result<KernelId, KernelError> {
        finite::vec3("make_face_from_region.plane_origin", plane_origin)?;
        finite::vec3("make_face_from_region.plane_normal", plane_normal)?;
        finite::vec3("make_face_from_region.plane_x_axis", plane_x_axis)?;
        finite::region("make_face_from_region.region", region)?;
        // Legacy frame convention: y axis = normal × x axis (matches
        // make_faces_from_profiles).
        let n = plane_normal;
        let x = plane_x_axis;
        let y = [
            n[1] * x[2] - n[2] * x[1],
            n[2] * x[0] - n[0] * x[2],
            n[0] * x[1] - n[1] * x[0],
        ];
        let origin = Point3::new(plane_origin[0], plane_origin[1], plane_origin[2]);
        let ux = Vector3::new(x[0], x[1], x[2]);
        let vy = Vector3::new(y[0], y[1], y[2]);

        // Tier 2: recovered arc edges → exact cylinder walls (Profile::arc_polygon
        // is the exact gate). On ANY decline, fall back LOUDLY to the tessellated
        // polygon so no region regresses to "unsupported".
        if !region.outer_edges.is_empty() {
            let outer = region_edges_to_profile(&region.outer_edges);
            let holes: Vec<Vec<crate::ProfileEdge>> = region
                .hole_edges
                .iter()
                .map(|h| region_edges_to_profile(h))
                .collect();
            match crate::Profile::arc_polygon(origin, ux, vy, outer, holes.clone()) {
                Ok(profile) => {
                    let idx = self.next_staged;
                    self.next_staged += 1;
                    self.staged.insert(idx, profile);
                    return Ok(KernelId(TAG_PROFILE | idx));
                }
                Err(e) => {
                    // Tier 2b (MIXED). The full arc profile declined — typically
                    // the OUTER loop (e.g. a non-simple gear-tooth polyline /
                    // spline), NOT the holes. If a HOLE is a clean arc (a bearing
                    // bore circle), retry with the OUTER as the tessellated
                    // POLYGON (line edges — the same simple loop Tier 1 accepts)
                    // while keeping the HOLES as arc edges → EXACT cylinder bore
                    // walls. This preserves a bore as a true cylinder so it welds
                    // with a coincident cylinder-bore solid (the gear-flange
                    // union), instead of a polygon-vs-cylinder mismatch that
                    // self-intersects. On any decline here, fall through to the
                    // full polygon Tier 1 (LOUD, no regression).
                    let holes_have_arc = region.hole_edges.iter().any(|h| {
                        h.iter()
                            .any(|e| matches!(e, waffle_types::RegionEdge::Arc { .. }))
                    });
                    if holes_have_arc && !region.outer.is_empty() {
                        let outer_poly: Vec<crate::ProfileEdge> = region
                            .outer
                            .iter()
                            .zip(region.outer.iter().cycle().skip(1))
                            .map(|(&(ax, ay), &(bx, by))| crate::ProfileEdge::Line {
                                a: Point2::new(ax, ay),
                                b: Point2::new(bx, by),
                            })
                            .collect();
                        match crate::Profile::arc_polygon(origin, ux, vy, outer_poly, holes) {
                            Ok(profile) => {
                                let idx = self.next_staged;
                                self.next_staged += 1;
                                self.staged.insert(idx, profile);
                                return Ok(KernelId(TAG_PROFILE | idx));
                            }
                            Err(e2) => {
                                eprintln!(
                                    "kernel-v2 region: mixed poly-outer+arc-hole also declined ({e2})"
                                );
                            }
                        }
                    }
                    eprintln!(
                        "kernel-v2 region: arc_polygon declined ({e}) → tessellated polygon fallback"
                    );
                }
            }
        }

        // Tier 1: tessellated polygon. Profile::new is the exact gate (simplicity,
        // disjointness, containment) and normalizes loop winding.
        let outer_pts: Vec<Point2> = region
            .outer
            .iter()
            .map(|&(u, v)| Point2::new(u, v))
            .collect();
        let hole_pts: Vec<Vec<Point2>> = region
            .holes
            .iter()
            .map(|h| h.iter().map(|&(u, v)| Point2::new(u, v)).collect())
            .collect();
        let profile = crate::Profile::new(origin, ux, vy, outer_pts, hole_pts).map_err(|e| {
            KernelError::Other {
                message: format!("kernel-v2 region profile rejected: {e}"),
            }
        })?;

        let idx = self.next_staged;
        self.next_staged += 1;
        self.staged.insert(idx, profile);
        Ok(KernelId(TAG_PROFILE | idx))
    }

    /// D0 item 1: install the step's identity seed on the arena, so the
    /// faces the next constructor stamps are named from content rather than
    /// from the arena's counter.
    ///
    /// The returned value is the previous SEED, not the previous scope — the
    /// contract speaks only of seeds, and a restored seed restarts its
    /// output ordinals. That is safe because the engine's nesting is one
    /// level deep (a feature, possibly running a script child): a step whose
    /// seed is restored has already finished every construct call it was
    /// going to make. A kernel-internal caller that needs the ordinals back
    /// as well uses `BrepArena::restore_face_seed`, which the boolean path
    /// does.
    fn set_construct_seed(&mut self, seed: Option<ConstructSeed>) -> Option<ConstructSeed> {
        let prev = self
            .arena
            .set_face_seed(seed.map(|s| crate::arena::FaceSeed { origin: s.origin }));
        prev.map(|scope| ConstructSeed {
            origin: scope.seed.origin,
        })
    }
}

/// `UnitVector3` as a plain array (the kernel contract speaks arrays).
fn unit_array(v: crate::arena::UnitVector3) -> [f64; 3] {
    [v.x, v.y, v.z]
}

impl KernelIntrospect for KernelV2Adapter {
    /// Exact unless the handle is a mesh-backed imported slot.
    fn solid_is_exact(&self, solid: &KernelSolidHandle) -> bool {
        self.imported_slot_of(solid).is_none()
    }

    /// ICR-1: the exact-rational B-Rep volume (`geom::signed_volume`). An
    /// imported STEP body is mesh-backed and has no exact integral; a curved
    /// configuration outside `signed_volume`'s validated vocabulary errors.
    /// Both are errors, never approximations.
    fn solid_volume(&self, solid: &KernelSolidHandle) -> Result<f64, KernelError> {
        if self.imported_slot_of(solid).is_some() {
            return Err(KernelError::NotSupported {
                operation: "exact volume of an imported (mesh-backed) body".to_string(),
            });
        }
        let sid = self.solid_of(solid)?;
        crate::geom::signed_volume(&self.arena, sid).map_err(|e| KernelError::Other {
            message: format!("exact volume unavailable: {e:?}"),
        })
    }

    /// Remediation plan O1: raw boundary-to-surface distances per face
    /// (`crate::conformance`). A mesh-backed import has no surface to
    /// measure against.
    fn surface_conformance(
        &self,
        solid: &KernelSolidHandle,
    ) -> Result<waffle_types::kernel::SurfaceConformance, KernelError> {
        if self.imported_slot_of(solid).is_some() {
            return Err(KernelError::NotSupported {
                operation: "surface conformance of an imported (mesh-backed) body".to_string(),
            });
        }
        let sid = self.solid_of(solid)?;
        let faces = crate::conformance::surface_conformance(&self.arena, sid)
            .map_err(|e| KernelError::Other {
                message: format!("surface conformance unavailable: {e:?}"),
            })?
            .into_iter()
            .map(|d| waffle_types::kernel::FaceConformance {
                face: encode_face(d.face),
                samples: d.samples,
                max_distance: d.max_distance,
                at: d.at.as_array(),
            })
            .collect();
        Ok(waffle_types::kernel::SurfaceConformance { faces })
    }

    fn mesh_conformance(
        &self,
        solid: &KernelSolidHandle,
    ) -> Result<waffle_types::kernel::MeshConformance, KernelError> {
        if self.imported_slot_of(solid).is_some() {
            return Err(KernelError::NotSupported {
                operation: "mesh conformance of an imported (mesh-backed) body".to_string(),
            });
        }
        let sid = self.solid_of(solid)?;
        let faces = crate::conformance::mesh_conformance(&self.arena, sid)
            .map_err(|e| KernelError::Other {
                message: format!("mesh conformance unavailable: {e:?}"),
            })?
            .into_iter()
            .map(|d| waffle_types::kernel::FaceMeshConformance {
                face: encode_face(d.face),
                triangles: d.triangles,
                max_vertex_distance: d.max_vertex_distance,
                vertex_at: d.vertex_at.as_array(),
                max_centroid_distance: d.max_centroid_distance,
                centroid_at: d.centroid_at.as_array(),
                chord_radius: d.chord_radius,
            })
            .collect();
        Ok(waffle_types::kernel::MeshConformance { faces })
    }

    /// `specs/b4_balanced_union.md` §2.2: the conservative box
    /// (`introspect::conservative_aabb`). An imported (mesh-backed) body IS
    /// its mesh, so its vertex hull is exact.
    fn solid_aabb(&self, solid: &KernelSolidHandle) -> Option<([f64; 3], [f64; 3])> {
        if let Some(slot) = self.imported_slot_of(solid) {
            let mut lo = [f64::INFINITY; 3];
            let mut hi = [f64::NEG_INFINITY; 3];
            for face in &self.imported[slot].faces {
                for p in face.positions.chunks_exact(3) {
                    for k in 0..3 {
                        lo[k] = lo[k].min(p[k]);
                        hi[k] = hi[k].max(p[k]);
                    }
                }
            }
            return lo[0].is_finite().then_some((lo, hi));
        }
        let sid = self.solid_of(solid).ok()?;
        crate::introspect::conservative_aabb(&self.arena, sid)
            .ok()
            .flatten()
    }

    /// The true extent along `direction` (`extent::extent_along`): vertices,
    /// each edge curve's critical points, and sphere / torus / cone-apex
    /// face-interior critical points. An imported (mesh-backed) body IS its
    /// mesh, so its vertex interval is exact. Falls back to the vertex
    /// interval if a face cannot be tessellated for the membership test.
    fn solid_extent_along(
        &self,
        solid: &KernelSolidHandle,
        direction: [f64; 3],
    ) -> Option<(f64, f64)> {
        if let Some(slot) = self.imported_slot_of(solid) {
            let len = (direction[0] * direction[0]
                + direction[1] * direction[1]
                + direction[2] * direction[2])
                .sqrt();
            if !len.is_finite() || len <= 0.0 {
                return None;
            }
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for face in &self.imported[slot].faces {
                for p in face.positions.chunks_exact(3) {
                    let s = (p[0] * direction[0] + p[1] * direction[1] + p[2] * direction[2]) / len;
                    lo = lo.min(s);
                    hi = hi.max(s);
                }
            }
            return lo.is_finite().then_some((lo, hi));
        }
        let sid = self.solid_of(solid).ok()?;
        match crate::extent::extent_along(&self.arena, sid, direction) {
            Ok(r) => r,
            Err(_) => crate::extent::vertex_extent_along(&self.arena, sid, direction)
                .ok()
                .flatten(),
        }
    }

    /// ICR-1: the exact-rational B-Rep surface area
    /// (`introspect::surface_area`); same contract as `solid_volume`.
    fn solid_surface_area(&self, solid: &KernelSolidHandle) -> Result<f64, KernelError> {
        if self.imported_slot_of(solid).is_some() {
            return Err(KernelError::NotSupported {
                operation: "exact surface area of an imported (mesh-backed) body".to_string(),
            });
        }
        let sid = self.solid_of(solid)?;
        crate::introspect::surface_area(&self.arena, sid).map_err(|e| KernelError::Other {
            message: format!("exact surface area unavailable: {e:?}"),
        })
    }

    fn list_faces(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        if let Some(slot) = self.imported_slot_of(solid) {
            return (0..self.imported[slot].faces.len())
                .map(|i| encode_imported(TAG_IMPORTED_FACE, slot, i))
                .collect();
        }
        let Ok(sid) = self.solid_of(solid) else {
            return Vec::new();
        };
        self.solid_faces(sid).into_iter().map(encode_face).collect()
    }

    fn list_edges(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        if let Some(slot) = self.imported_slot_of(solid) {
            return (0..self.imported[slot].edges.len())
                .map(|i| encode_imported(TAG_IMPORTED_EDGE, slot, i))
                .collect();
        }
        let Ok(sid) = self.solid_of(solid) else {
            return Vec::new();
        };
        self.solid_canonical_edges(sid)
            .into_iter()
            .map(encode_edge)
            .collect()
    }

    fn list_vertices(&self, solid: &KernelSolidHandle) -> Vec<KernelId> {
        if let Some(slot) = self.imported_slot_of(solid) {
            return (0..self.imported[slot].vertices.len())
                .map(|i| encode_imported(TAG_IMPORTED_VERTEX, slot, i))
                .collect();
        }
        let Ok(sid) = self.solid_of(solid) else {
            return Vec::new();
        };
        self.solid_vertices(sid)
            .into_iter()
            .map(encode_vertex)
            .collect()
    }

    fn face_edges(&self, face: KernelId) -> Vec<KernelId> {
        let (tag, idx) = decode(face);
        if tag == TAG_IMPORTED_FACE {
            let (slot, fi) = decode_imported(idx);
            return match self.imported.get(slot).and_then(|b| b.faces.get(fi)) {
                Some(f) => f
                    .edge_indices
                    .iter()
                    .map(|&e| encode_imported(TAG_IMPORTED_EDGE, slot, e as usize))
                    .collect(),
                None => Vec::new(),
            };
        }
        if tag != TAG_FACE {
            return Vec::new();
        }
        let mut set = BTreeSet::new();
        for h in self.face_half_edges(FaceId(idx)) {
            if let Ok(he) = self.arena.half_edge(h) {
                set.insert(h.min(he.twin));
            }
        }
        set.into_iter().map(encode_edge).collect()
    }

    fn edge_faces(&self, edge: KernelId) -> Vec<KernelId> {
        let (tag, idx) = decode(edge);
        if tag == TAG_IMPORTED_EDGE {
            let (slot, ei) = decode_imported(idx);
            return match self.imported.get(slot).and_then(|b| b.edges.get(ei)) {
                Some(e) => e
                    .face_indices
                    .iter()
                    .map(|&f| encode_imported(TAG_IMPORTED_FACE, slot, f as usize))
                    .collect(),
                None => Vec::new(),
            };
        }
        if tag != TAG_EDGE {
            return Vec::new();
        }
        let h = HalfEdgeId(idx);
        let mut out = Vec::new();
        let mut push_face_of = |he_id: HalfEdgeId| {
            if let Ok(he) = self.arena.half_edge(he_id) {
                if let Ok(lp) = self.arena.loop_(he.loop_id) {
                    out.push(encode_face(lp.face));
                }
            }
        };
        push_face_of(h);
        if let Ok(he) = self.arena.half_edge(h) {
            push_face_of(he.twin);
        }
        out.dedup();
        out
    }

    fn edge_vertices(&self, edge: KernelId) -> (KernelId, KernelId) {
        let (tag, idx) = decode(edge);
        if tag == TAG_IMPORTED_EDGE {
            let (slot, ei) = decode_imported(idx);
            return match self.imported.get(slot).and_then(|b| b.edges.get(ei)) {
                Some(e) => (
                    encode_imported(TAG_IMPORTED_VERTEX, slot, e.endpoints.0 as usize),
                    encode_imported(TAG_IMPORTED_VERTEX, slot, e.endpoints.1 as usize),
                ),
                None => (KernelId(0), KernelId(0)),
            };
        }
        if tag != TAG_EDGE {
            return (KernelId(0), KernelId(0));
        }
        let h = HalfEdgeId(idx);
        let Ok(he) = self.arena.half_edge(h) else {
            return (KernelId(0), KernelId(0));
        };
        let Ok(twin) = self.arena.half_edge(he.twin) else {
            return (KernelId(0), KernelId(0));
        };
        (encode_vertex(he.origin), encode_vertex(twin.origin))
    }

    fn edge_polyline(&self, edge: KernelId) -> Vec<[f64; 3]> {
        let (tag, idx) = decode(edge);
        if tag == TAG_IMPORTED_EDGE {
            let (slot, ei) = decode_imported(idx);
            return match self.imported.get(slot).and_then(|b| b.edges.get(ei)) {
                Some(e) => e.polyline.clone(),
                None => Vec::new(),
            };
        }
        if tag != TAG_EDGE {
            return Vec::new();
        }
        // The SAME per-curve sampler as `extract_edges` (the app's edge
        // overlay), at the canonical render density, so a consumer's face
        // footprint and the rendered seams agree.
        let n_seg =
            crate::tessellate::circle_segment_count(crate::tessellate::RENDER_CHORD_TOLERANCE_REL);
        match crate::introspect::edge_polyline(&self.arena, HalfEdgeId(idx), n_seg) {
            Ok(pl) => pl.iter().map(|p| p.as_array()).collect(),
            Err(_) => Vec::new(),
        }
    }

    fn face_neighbors(&self, face: KernelId) -> Vec<KernelId> {
        let (tag, idx) = decode(face);
        if tag == TAG_IMPORTED_FACE {
            let (slot, fi) = decode_imported(idx);
            let Some(body) = self.imported.get(slot) else {
                return Vec::new();
            };
            let Some(f) = body.faces.get(fi) else {
                return Vec::new();
            };
            let mut neighbors = BTreeSet::new();
            for &e in &f.edge_indices {
                if let Some(edge) = body.edges.get(e as usize) {
                    for &other in &edge.face_indices {
                        if other as usize != fi {
                            neighbors.insert(other as usize);
                        }
                    }
                }
            }
            return neighbors
                .into_iter()
                .map(|n| encode_imported(TAG_IMPORTED_FACE, slot, n))
                .collect();
        }
        if tag != TAG_FACE {
            return Vec::new();
        }
        let fid = FaceId(idx);
        let mut set = BTreeSet::new();
        for h in self.face_half_edges(fid) {
            if let Ok(he) = self.arena.half_edge(h) {
                if let Ok(twin) = self.arena.half_edge(he.twin) {
                    if let Ok(lp) = self.arena.loop_(twin.loop_id) {
                        if lp.face != fid {
                            set.insert(lp.face);
                        }
                    }
                }
            }
        }
        set.into_iter().map(encode_face).collect()
    }

    /// The analytic axis of a rotational face or a circular/elliptical edge,
    /// read straight off the arena's stored surface/curve (the contract's
    /// only door out for an axis — `TopoSignature::normal` on a cylinder is
    /// radial). Planar faces, straight edges, surface-pair and hyperbola
    /// pieces have none.
    ///
    /// An IMPORTED body reports `None` even for a face the importer tagged
    /// `Cylindrical`: `ImportedSurface` carries no axis parameters, only the
    /// mesh, and fitting an axis to the tessellation would be a guess dressed
    /// as analytic geometry.
    fn entity_axis(&self, entity: KernelId, kind: TopoKind) -> Option<EntityAxis> {
        let (tag, idx) = decode(entity);
        match (kind, tag) {
            (TopoKind::Face, TAG_FACE) => {
                let surface = self.arena.face(FaceId(idx)).ok()?.surface?;
                match surface {
                    Surface::Plane(_) => None,
                    Surface::Cylinder {
                        axis_point,
                        axis_dir,
                        radius,
                        ..
                    } => Some(EntityAxis {
                        kind: AxisKind::Cylindrical,
                        origin: axis_point.as_array(),
                        direction: unit_array(axis_dir),
                        radius: Some(radius),
                    }),
                    Surface::Cone { apex, axis_dir, .. } => Some(EntityAxis {
                        kind: AxisKind::Conical,
                        origin: apex.as_array(),
                        direction: unit_array(axis_dir),
                        radius: None,
                    }),
                    Surface::Torus {
                        center,
                        axis_dir,
                        major_radius,
                        ..
                    } => Some(EntityAxis {
                        kind: AxisKind::Toroidal,
                        origin: center.as_array(),
                        direction: unit_array(axis_dir),
                        radius: Some(major_radius),
                    }),
                    // A sphere is isotropic; the arena's canonical frame is
                    // world-z-up (poles at `center ± radius·ẑ`), so that is
                    // the axis reported rather than an invented one.
                    Surface::Sphere { center, radius, .. } => Some(EntityAxis {
                        kind: AxisKind::Spherical,
                        origin: center.as_array(),
                        direction: [0.0, 0.0, 1.0],
                        radius: Some(radius),
                    }),
                }
            }
            (TopoKind::Edge, TAG_EDGE) => {
                let curve = self.arena.half_edge(HalfEdgeId(idx)).ok()?.curve;
                match curve {
                    Curve::Circle {
                        center,
                        normal,
                        radius,
                    }
                    | Curve::Arc {
                        center,
                        normal,
                        radius,
                    } => Some(EntityAxis {
                        kind: AxisKind::Circular,
                        origin: center.as_array(),
                        direction: unit_array(normal),
                        radius: Some(radius),
                    }),
                    Curve::EllipseArc {
                        center,
                        normal,
                        major_radius,
                        ..
                    } => Some(EntityAxis {
                        kind: AxisKind::Elliptical,
                        origin: center.as_array(),
                        direction: unit_array(normal),
                        radius: Some(major_radius),
                    }),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    fn compute_signature(&self, entity: KernelId, kind: TopoKind) -> TopoSignature {
        let (tag, idx) = decode(entity);
        match (kind, tag) {
            (TopoKind::Vertex, TAG_VERTEX) => self.vertex_signature(VertexId(idx)),
            (TopoKind::Edge, TAG_EDGE) => self.edge_signature(HalfEdgeId(idx)),
            (TopoKind::Face, TAG_FACE) => self.face_signature(FaceId(idx)),
            (TopoKind::Face, TAG_IMPORTED_FACE) => {
                let (slot, fi) = decode_imported(idx);
                self.imported
                    .get(slot)
                    .map(|b| b.face_signature(fi))
                    .unwrap_or_else(TopoSignature::empty)
            }
            (TopoKind::Edge, TAG_IMPORTED_EDGE) => {
                let (slot, ei) = decode_imported(idx);
                self.imported
                    .get(slot)
                    .map(|b| b.edge_signature(ei))
                    .unwrap_or_else(TopoSignature::empty)
            }
            (TopoKind::Vertex, TAG_IMPORTED_VERTEX) => {
                let (slot, vi) = decode_imported(idx);
                self.imported
                    .get(slot)
                    .map(|b| b.vertex_signature(vi))
                    .unwrap_or_else(TopoSignature::empty)
            }
            _ => TopoSignature::empty(),
        }
    }

    fn compute_all_signatures(
        &self,
        solid: &KernelSolidHandle,
        kind: TopoKind,
    ) -> Vec<(KernelId, TopoSignature)> {
        if let Some(slot) = self.imported_slot_of(solid) {
            let body = &self.imported[slot];
            return match kind {
                TopoKind::Face => (0..body.faces.len())
                    .map(|i| {
                        (
                            encode_imported(TAG_IMPORTED_FACE, slot, i),
                            body.face_signature(i),
                        )
                    })
                    .collect(),
                TopoKind::Edge => (0..body.edges.len())
                    .map(|i| {
                        (
                            encode_imported(TAG_IMPORTED_EDGE, slot, i),
                            body.edge_signature(i),
                        )
                    })
                    .collect(),
                TopoKind::Vertex => (0..body.vertices.len())
                    .map(|i| {
                        (
                            encode_imported(TAG_IMPORTED_VERTEX, slot, i),
                            body.vertex_signature(i),
                        )
                    })
                    .collect(),
                _ => Vec::new(),
            };
        }
        let Ok(sid) = self.solid_of(solid) else {
            return Vec::new();
        };
        match kind {
            TopoKind::Face => self
                .solid_faces(sid)
                .into_iter()
                .map(|f| (encode_face(f), self.face_signature(f)))
                .collect(),
            TopoKind::Edge => self
                .solid_canonical_edges(sid)
                .into_iter()
                .map(|h| (encode_edge(h), self.edge_signature(h)))
                .collect(),
            TopoKind::Vertex => self
                .solid_vertices(sid)
                .into_iter()
                .map(|v| (encode_vertex(v), self.vertex_signature(v)))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// KV13 F5: a face's persistent id + its lineage root (walked back through
    /// the boolean journal). `None` for a non-face id or an untagged face.
    fn face_provenance(&self, face: KernelId) -> Option<waffle_types::kernel::FaceProvenance> {
        let (tag, idx) = decode(face);
        if tag != TAG_FACE {
            return None;
        }
        let pid = self.arena.face_pid(FaceId(idx))?;
        let root = crate::journal::face_lineage(&self.arena.journal, pid).root;
        Some(waffle_types::kernel::FaceProvenance {
            pid: pid.0,
            root_pid: root.0,
        })
    }

    /// D0 (`specs/drawings_and_mbd.md` §4 item 4). Faces answer through the
    /// journal (identical to [`Self::face_provenance`]); edges and vertices
    /// answer with their content-seeded id from [`crate::pid`], which is its
    /// own root. An entity the derivation refuses (a solid with unstamped
    /// faces, an ambiguous group) answers `None` — never a guessed id.
    ///
    /// Mesh-backed imported bodies have no persistent identity: they are a
    /// triangle soup with no construction history to seed from, so they
    /// answer `None` rather than a face-index-derived number that would
    /// silently change on re-import.
    fn entity_pid(
        &self,
        entity: KernelId,
        kind: TopoKind,
    ) -> Option<waffle_types::kernel::EntityPid> {
        use waffle_types::kernel::EntityPid;
        let (tag, idx) = decode(entity);
        match (kind, tag) {
            (TopoKind::Face, TAG_FACE) => self.face_provenance(entity).map(EntityPid::from),
            (TopoKind::Edge, TAG_EDGE) => crate::pid::edge_pid(&self.arena, HalfEdgeId(idx))
                .ok()
                .map(|p| EntityPid::rooted(p.0)),
            (TopoKind::Vertex, TAG_VERTEX) => crate::pid::vertex_pid(&self.arena, VertexId(idx))
                .ok()
                .map(|p| EntityPid::rooted(p.0)),
            _ => None,
        }
    }

    fn all_entity_pids(
        &self,
        solid: &KernelSolidHandle,
        kind: TopoKind,
    ) -> Vec<(KernelId, waffle_types::kernel::EntityPid)> {
        use waffle_types::kernel::EntityPid;
        if self.imported_slot_of(solid).is_some() {
            return Vec::new();
        }
        let Ok(sid) = self.solid_of(solid) else {
            return Vec::new();
        };
        // Faces answer from the face pass alone: their identity has been the
        // kernel's since KV13 F5 and must not be withdrawn because an EDGE
        // group two kinds away is ambiguous.
        if kind == TopoKind::Face {
            let Ok((faces, roots)) = crate::pid::solid_face_pids(&self.arena, sid) else {
                return Vec::new();
            };
            return faces
                .iter()
                .filter_map(|(&f, &pid)| {
                    let root = roots.get(&f)?;
                    Some((
                        encode_face(f),
                        EntityPid {
                            pid: pid.0,
                            root_pid: root.0,
                        },
                    ))
                })
                .collect();
        }
        let Ok(pids) = crate::pid::solid_pids(&self.arena, sid) else {
            return Vec::new();
        };
        match kind {
            TopoKind::Edge => pids
                .edges
                .iter()
                .map(|(&h, &pid)| (encode_edge(h), EntityPid::rooted(pid.0)))
                .collect(),
            TopoKind::Vertex => pids
                .vertices
                .iter()
                .map(|(&v, &pid)| (encode_vertex(v), EntityPid::rooted(pid.0)))
                .collect(),
            _ => Vec::new(),
        }
    }
}

/// The arena and solid id behind a handle, for the crate's own tests.
///
/// The projection's D1a contract — "the nth curve is the nth listed edge" —
/// is a statement about [`crate::projection::project_edges`], which takes the
/// arena directly; since D1c the adapter's `project` splits and merges on top
/// of it, so a test of the edge pass has to reach the edge pass. Test-only on
/// purpose: a production caller goes through the traits.
#[cfg(test)]
impl KernelV2Adapter {
    pub(crate) fn arena_of(
        &self,
        handle: &KernelSolidHandle,
    ) -> Result<(&crate::arena::BrepArena, SolidId), KernelError> {
        Ok((&self.arena, self.solid_of(handle)?))
    }
}

/// Drawing projection (`specs/drawings_and_mbd.md` §5, increments D1a + D1b):
/// `project` / `project_bodies` over [`crate::projection::project_solid`] —
/// every edge, then every curved face's silhouette — and `export_dxf` over
/// [`crate::dxf_export`]. `section_with_plane` keeps its typed `NotSupported`
/// default — that is D1d.
///
/// A mesh-backed imported body is refused by name, for the same reason
/// `export_step_bodies` refuses it: it never entered the exact arena, so there
/// are no analytic edges to project, and a silhouette of its triangles would
/// be a faceted stand-in for a drawing — exactly the degradation Invariant
/// A15 forbids.
impl waffle_types::kernel::KernelProjection for KernelV2Adapter {
    fn project(
        &self,
        solid: &KernelSolidHandle,
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<ViewGeometry, KernelError> {
        self.project_bodies(
            &[waffle_types::kernel::ProjectionBody::solo(solid.clone())],
            view,
            opts,
        )
    }

    fn project_bodies(
        &self,
        bodies: &[ProjectionBody],
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<ViewGeometry, KernelError> {
        finite::view_frame("view", view)?;
        finite::opt_scalar("opts.rel_chord_tolerance", opts.rel_chord_tolerance)?;
        for (i, body) in bodies.iter().enumerate() {
            finite::opt_placement(&format!("bodies[{i}].placement"), body.placement.as_ref())?;
        }
        let basis = view.basis().ok_or_else(|| KernelError::Other {
            message: format!(
                "degenerate view frame: dir {:?}, up {:?} (up must not be parallel to dir)",
                view.dir, view.up
            ),
        })?;
        let rel_tol = opts
            .rel_chord_tolerance
            .unwrap_or(crate::tessellate::RENDER_CHORD_TOLERANCE_REL);
        if !(rel_tol.is_finite() && rel_tol > 0.0) {
            return Err(KernelError::Other {
                message: format!("projection chord tolerance must be positive, got {rel_tol}"),
            });
        }
        let mut out = ViewGeometry::default();
        for body in bodies {
            if self.imported_slot_of(&body.handle).is_some() {
                return Err(KernelError::NotSupported {
                    operation: format!("project of the imported mesh-backed body `{}`", body.name),
                });
            }
            let sid = self.solid_of(&body.handle)?;
            // A placed body is projected through the view expressed in its own
            // coordinates, so no geometry is copied or transformed.
            let body_basis = match &body.placement {
                Some(p) => basis.in_body_frame(p),
                None => basis,
            };
            out.extend(
                crate::projection::project_solid(&self.arena, sid, &body_basis, rel_tol).map_err(
                    |e| KernelError::Other {
                        message: format!("projection of `{}`: {e}", body.name),
                    },
                )?,
            );
        }
        // D1c classifies each body against its OWN tessellation, so a curve
        // hidden behind a DIFFERENT body is still reported visible. That is
        // the one projection decline that over-reports, so it is counted
        // rather than left to be discovered from a wrong drawing.
        if bodies.len() > 1 {
            out.declines.cross_body = out.declines.cross_body.saturating_add(bodies.len() as u32);
        }
        Ok(out)
    }

    /// D1d (`specs/drawings_and_mbd.md` §5.2 increment 4). The cut runs the
    /// real Intersect against a half-space box in a scratch arena and the
    /// result is copied back into the live one, so the caller gets a solid it
    /// can project while the box and the boolean's journal never touch the
    /// live persistent ids — see [`crate::projection::section`].
    ///
    /// The cap edges that cannot stay analytic are sampled at the RENDER chord
    /// band: the trait method takes no [`ProjectOpts`], and a section's cap is
    /// a hatch boundary rather than a dimensioned outline, so the density the
    /// rest of the kernel draws at is the right default. A caller that needs
    /// another density calls `kernel_v2::projection::section::section_with_plane`.
    fn section_with_plane(
        &mut self,
        solid: &KernelSolidHandle,
        plane_origin: [f64; 3],
        plane_normal: [f64; 3],
    ) -> Result<waffle_types::kernel::projection::SectionResult, KernelError> {
        use waffle_types::kernel::projection::SectionResult;
        finite::vec3("section_with_plane.plane_origin", plane_origin)?;
        finite::vec3("section_with_plane.plane_normal", plane_normal)?;
        if self.imported_slot_of(solid).is_some() {
            return Err(KernelError::NotSupported {
                operation: "section_with_plane of an imported mesh-backed body".to_string(),
            });
        }
        let sid = self.solid_of(solid)?;
        // Q7: the cut body is transient, so where the arena ended BEFORE the
        // cut is kept with its handle — `release_section_cut` rewinds to it.
        // Every arm that keeps no new body rewinds right here: a refusal, and
        // the misses (which still advanced the pid allocator past the scratch
        // arena's range).
        let before = self.arena.mark();
        let cut = crate::projection::section::section_with_plane(
            &mut self.arena,
            sid,
            plane_origin,
            plane_normal,
            crate::tessellate::RENDER_CHORD_TOLERANCE_REL,
        )
        .map_err(|e| match e {
            // The Stage-0 coplanar wall is a CAPABILITY boundary, named the
            // same way every other consumer of the boolean names it.
            KernelV2Error::UnsupportedCoplanar => Self::not_supported(
                "section_with_plane: coplanar input face pair the Yang Stage-0 overlay could not \
                 resolve (roadmap M8)",
            ),
            KernelV2Error::UnsupportedCurvedBoolean { face, reason } => {
                Self::not_supported(&format!(
                    "section_with_plane: curved partial-patch operand face {face:?} [{reason}] \
                     cannot re-enter yang-rs Stage 1"
                ))
            }
            // Everything else — an invalid plane, an unboundable solid, a
            // containment-net STOP, a Stage-3/4/5 wall — is a loud failure
            // naming the kernel's own error, never an empty section.
            other => KernelError::Other {
                message: format!("kernel-v2 section_with_plane failed: {other}"),
            },
        });
        let cut = match cut {
            Ok(cut) => cut,
            Err(e) => {
                self.arena.truncate_to(&before);
                return Err(e);
            }
        };
        // The "nothing was cut" arm hands back the INPUT solid id, so it must
        // hand back the input HANDLE too rather than minting a second handle
        // for the same body.
        let cut_solid = match cut.cut_solid {
            None => {
                self.arena.truncate_to(&before);
                None
            }
            Some(s) if s == sid => {
                self.arena.truncate_to(&before);
                Some(solid.clone())
            }
            Some(s) => {
                let handle = self.alloc_handle(s);
                self.section_cuts.insert(
                    handle.raw(),
                    SectionCutMark {
                        solid: s,
                        before,
                        after: self.arena.mark(),
                    },
                );
                Some(handle)
            }
        };
        Ok(SectionResult {
            cap_loops: cut.cap_loops,
            cut_solid,
            plane_basis: cut.plane_basis,
            cap_shared_with_model: cut.cap_shared_with_model,
        })
    }

    /// Q7: drop a cut body [`Self::section_with_plane`] minted.
    ///
    /// Released in the reverse of the order the cuts were made, with nothing
    /// built in between — what every caller does — the arena is REWOUND to
    /// where it was before the cut, so it compares equal to an arena that was
    /// never sectioned: no slot, no pid, no journal entry left behind, and
    /// the next identical section mints the identical pids. Released out of
    /// that order, the body is killed in place instead
    /// ([`BrepArena::discard_solid`]): its geometry and its reachability go,
    /// its slots' length and its spent pids stay.
    fn release_section_cut(&mut self, cut: &KernelSolidHandle) -> Result<(), KernelError> {
        let mark = self
            .section_cuts
            .remove(&cut.raw())
            .ok_or_else(|| KernelError::Other {
                message: format!(
                    "release_section_cut: handle {} is not a live section cut",
                    cut.raw()
                ),
            })?;
        self.solids.remove(&cut.raw());
        if self.arena.mark() == mark.after {
            self.arena.truncate_to(&mark.before);
            Ok(())
        } else {
            self.arena
                .discard_solid(mark.solid)
                .map_err(|e| KernelError::Other {
                    message: format!("release_section_cut: {e}"),
                })
        }
    }

    fn export_dxf_with_declines(
        &self,
        bodies: &[ProjectionBody],
        view: &ViewFrame,
        opts: &ProjectOpts,
    ) -> Result<(String, waffle_types::kernel::projection::ProjectionDeclines), KernelError> {
        let geometry = self.project_bodies(bodies, view, opts)?;
        let text =
            crate::dxf_export::write_dxf(&geometry, crate::dxf_export::DEFAULT_POLYLINE_SAGITTA);
        Ok((text, geometry.declines))
    }
}

#[cfg(test)]
mod tests;

/// The KV14 re-entry census line for a face: its surface, every loop's
/// half-edge curve pattern (with start/end points), for `KV14_REENTRY_CENSUS`.
fn reentry_census(arena: &crate::BrepArena, face: crate::FaceId) -> String {
    use crate::arena::{Curve, Surface};
    let mut out = String::new();
    let Ok(f) = arena.face(face) else {
        return "  (face not in arena)".into();
    };
    let surf = match f.surface {
        Some(Surface::Plane(_)) => "Plane".to_string(),
        Some(Surface::Cylinder {
            axis_point,
            axis_dir,
            radius,
            ..
        }) => format!("Cylinder axis_point={axis_point:?} axis_dir={axis_dir:?} r={radius:.6e}"),
        Some(Surface::Cone {
            apex,
            axis_dir,
            half_angle,
            ..
        }) => format!("Cone apex={apex:?} axis_dir={axis_dir:?} half_angle={half_angle:.6e}"),
        Some(Surface::Torus {
            center,
            axis_dir,
            major_radius,
            minor_radius,
            ..
        }) => format!(
            "Torus center={center:?} axis_dir={axis_dir:?} R={major_radius:.6e} r={minor_radius:.6e}"
        ),
        Some(Surface::Sphere { .. }) => "Sphere".to_string(),
        None => "None".to_string(),
    };
    out.push_str(&format!(
        "  surface={surf} inner_loops={}\n",
        f.inner_loops.len()
    ));
    let curve_name = |c: &Curve| -> String {
        match c {
            Curve::LineSegment => "Line".into(),
            Curve::SurfacePair { a, b } => format!("SurfacePair({a:?}|{b:?})"),
            Curve::Circle { radius, .. } => format!("Circle(r={radius:.4e})"),
            Curve::Arc { radius, .. } => format!("Arc(r={radius:.4e})"),
            Curve::EllipseArc { .. } => "EllipseArc".into(),
            Curve::HyperbolaArc { .. } => "HyperbolaArc".into(),
        }
    };
    let loops =
        std::iter::once(("outer", f.outer_loop)).chain(f.inner_loops.iter().map(|&l| ("inner", l)));
    for (kind, lid) in loops {
        let Ok(hes) = arena.loop_half_edges(lid) else {
            continue;
        };
        out.push_str(&format!("  {kind} loop {lid:?}: {} edges\n", hes.len()));
        for h in hes {
            let Ok(he) = arena.half_edge(h) else {
                continue;
            };
            let p0 = arena.vertex(he.origin).map(|v| v.point).ok();
            let p1 = arena
                .half_edge(he.next)
                .and_then(|n| arena.vertex(n.origin))
                .map(|v| v.point)
                .ok();
            let twin_face = arena
                .half_edge(he.twin)
                .and_then(|t| arena.loop_(t.loop_id))
                .map(|l| l.face)
                .ok();
            out.push_str(&format!(
                "    {h:?} {} from={p0:?} to={p1:?} twin_face={twin_face:?}\n",
                curve_name(&he.curve)
            ));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// KernelMeasure (Q1 of `specs/agent_mechanical_design.md` §4.1)
// ---------------------------------------------------------------------------

impl KernelV2Adapter {
    /// A measurement operand as a [`crate::measure::Target`] over this
    /// adapter's arena.
    ///
    /// Typed `NotSupported` for the two operand kinds Q1 does not measure: an
    /// infinite axis (the pair kernels carry triangles, segments and points,
    /// not unbounded lines) and a mesh-backed imported body (its triangles
    /// live outside the arena). Never a substituted operand.
    fn measure_target(
        &self,
        entity: &MeasureEntity,
    ) -> Result<crate::measure::Target, KernelError> {
        let unsupported = |what: &str| KernelError::NotSupported {
            operation: format!("distance to {what} (Q1 measures solid/face/edge/vertex/point)"),
        };
        match entity {
            MeasureEntity::Solid(handle) => {
                if self.imported_slot_of(handle).is_some() {
                    return Err(unsupported("a mesh-backed imported body"));
                }
                Ok(crate::measure::Target::Solid(self.solid_of(handle)?))
            }
            MeasureEntity::Face(id) => match decode(*id) {
                (TAG_FACE, idx) => Ok(crate::measure::Target::Face(FaceId(idx))),
                (TAG_IMPORTED_FACE, _) => Err(unsupported("an imported body's face")),
                _ => Err(KernelError::EntityNotFound { id: *id }),
            },
            MeasureEntity::Edge(id) => match decode(*id) {
                (TAG_EDGE, idx) => Ok(crate::measure::Target::Edge(HalfEdgeId(idx))),
                (TAG_IMPORTED_EDGE, _) => Err(unsupported("an imported body's edge")),
                _ => Err(KernelError::EntityNotFound { id: *id }),
            },
            MeasureEntity::Vertex(id) => match decode(*id) {
                (TAG_VERTEX, idx) => Ok(crate::measure::Target::Vertex(VertexId(idx))),
                (TAG_IMPORTED_VERTEX, _) => Err(unsupported("an imported body's vertex")),
                _ => Err(KernelError::EntityNotFound { id: *id }),
            },
            MeasureEntity::Point(p) => {
                finite::vec3("distance.point", *p)?;
                Ok(crate::measure::Target::Point(Point3::new(p[0], p[1], p[2])))
            }
            MeasureEntity::Axis { origin, direction } => {
                finite::vec3("distance.axis.origin", *origin)?;
                finite::vec3("distance.axis.direction", *direction)?;
                Err(unsupported("an infinite axis"))
            }
        }
    }

    fn encode_on(on: Option<crate::measure::On>) -> Option<EntityRef> {
        on.map(|on| match on {
            crate::measure::On::Face(f) => EntityRef {
                entity: encode_face(f),
                kind: TopoKind::Face,
            },
            crate::measure::On::Edge(h) => EntityRef {
                entity: encode_edge(h),
                kind: TopoKind::Edge,
            },
            crate::measure::On::Vertex(v) => EntityRef {
                entity: encode_vertex(v),
                kind: TopoKind::Vertex,
            },
        })
    }
}

impl KernelMeasure for KernelV2Adapter {
    fn distance(
        &self,
        a: &MeasureEntity,
        b: &MeasureEntity,
        opts: &DistanceOpts,
    ) -> Result<Distance, KernelError> {
        if let Some(along) = opts.along {
            finite::vec3("distance.along", along)?;
        }
        let (ta, tb) = (self.measure_target(a)?, self.measure_target(b)?);
        let r = match opts.along {
            None => crate::measure::distance(&self.arena, ta, tb),
            Some(dir) => crate::measure::distance_along(&self.arena, ta, tb, dir),
        }
        .map_err(|e| KernelError::Other {
            message: format!("distance measurement: {e}"),
        })?;
        Ok(Distance {
            value: r.value,
            points: [r.points[0].as_array(), r.points[1].as_array()],
            on: [Self::encode_on(r.on[0]), Self::encode_on(r.on[1])],
            method: if r.exact {
                Method::Exact
            } else {
                Method::Mesh {
                    chord_bound: r.chord_bound,
                }
            },
        })
    }

    /// Q2: the Intersect boolean as a query (`crate::interference`).
    ///
    /// `&self`: the Intersect runs on copies in a scratch arena, so a query
    /// leaves neither this arena nor its provenance journal changed.
    fn interference(
        &self,
        a: &KernelSolidHandle,
        b: &KernelSolidHandle,
    ) -> Result<Interference, KernelError> {
        for handle in [a, b] {
            if self.imported_slot_of(handle).is_some() {
                return Err(Self::not_supported(
                    "interference: a mesh-backed imported body operand — the exact Intersect \
                     needs a B-Rep (STEP-import roadmap SI2)",
                ));
            }
        }
        let (sa, sb) = (self.solid_of(a)?, self.solid_of(b)?);
        let answer = crate::interference::interference(&self.arena, sa, sb)
            .map_err(Self::map_interference_error)?;
        Ok(match answer {
            crate::interference::Interference::Interferes {
                volume,
                bodies,
                exact,
                chord_bound,
            } => Interference::Interferes {
                volume,
                bodies: bodies
                    .into_iter()
                    .map(|r| InterferenceBody {
                        volume: r.volume,
                        centroid: r.centroid,
                        aabb: r.aabb,
                    })
                    .collect(),
                method: Self::tier(exact, chord_bound),
            },
            crate::interference::Interference::Contact { evidence, closest } => {
                Interference::Contact {
                    evidence: match evidence {
                        crate::interference::ContactEvidence::EmptyIntersectionAtZeroDistance => {
                            ContactEvidence::EmptyIntersectionAtZeroDistance
                        }
                        crate::interference::ContactEvidence::SliverIntersection { volume } => {
                            ContactEvidence::SliverIntersection { volume }
                        }
                    },
                    closest: self.wire_distance(closest),
                }
            }
            crate::interference::Interference::Disjoint { distance } => Interference::Disjoint {
                distance: self.wire_distance(distance),
            },
        })
    }

    /// Q3: volume, area, centroid and the inertia tensor (`crate::mass`).
    fn mass_properties(
        &self,
        solid: &KernelSolidHandle,
        density: Option<f64>,
    ) -> Result<MassProperties, KernelError> {
        finite::opt_scalar("mass_properties.density", density)?;
        if self.imported_slot_of(solid).is_some() {
            return Err(Self::not_supported(
                "mass properties: a mesh-backed imported body — its triangles live outside the \
                 arena the moment integrator reads (STEP-import roadmap SI2)",
            ));
        }
        let sid = self.solid_of(solid)?;
        let density = density.unwrap_or(DEFAULT_DENSITY_KG_M3);
        let m = crate::mass::mass_properties(&self.arena, sid, density).map_err(|e| {
            KernelError::Other {
                message: format!("mass properties: {e}"),
            }
        })?;
        Ok(MassProperties {
            volume: m.volume,
            surface_area: m.surface_area,
            centroid: m.centroid,
            inertia_at_centroid: m.inertia_at_centroid,
            principal_moments: m.principal_moments,
            principal_axes: m.principal_axes,
            density: m.density,
            mass: m.mass,
            method: Self::tier(m.exact, m.chord_bound),
        })
    }

    /// Q6: the arc length of one edge (`crate::measure::edge_length`).
    ///
    /// An IMPORTED body's edge is answered, unlike every other `KernelMeasure`
    /// method: a mesh-backed edge arrives as a polyline, and the chord sum of
    /// that polyline is a real number the importer already computed — so it
    /// is reported at the `Chords` tier with NO chord bound, because the
    /// tolerance the source was tessellated at is not ours to know. Refusing
    /// here instead would hide a length we have; inventing a band would be
    /// worse than having none.
    fn edge_length(&self, edge: KernelId) -> Result<EdgeLength, KernelError> {
        match decode(edge) {
            (TAG_EDGE, idx) => {
                let r = crate::measure::edge_length(&self.arena, HalfEdgeId(idx)).map_err(|e| {
                    KernelError::Other {
                        message: format!("edge arc length: {e}"),
                    }
                })?;
                Ok(EdgeLength {
                    value: r.value,
                    curve_type: r.curve_type,
                    closed: r.closed,
                    method: match r.tier {
                        crate::measure::LengthTier::Exact => LengthMethod::Exact,
                        crate::measure::LengthTier::Quadrature { residual } => {
                            LengthMethod::Quadrature { residual }
                        }
                        crate::measure::LengthTier::Chords { chord_bound } => {
                            LengthMethod::Chords {
                                chord_bound: Some(chord_bound),
                            }
                        }
                    },
                })
            }
            (TAG_IMPORTED_EDGE, idx) => {
                let (slot, ei) = decode_imported(idx);
                let e = self
                    .imported
                    .get(slot)
                    .and_then(|b| b.edges.get(ei))
                    .ok_or(KernelError::EntityNotFound { id: edge })?;
                Ok(EdgeLength {
                    value: e.length,
                    curve_type: "polyline",
                    closed: e.endpoints.0 == e.endpoints.1,
                    method: LengthMethod::Chords { chord_bound: None },
                })
            }
            _ => Err(KernelError::EntityNotFound { id: edge }),
        }
    }

    /// Q5: sampled wall thickness (`crate::measure::thickness`).
    ///
    /// A site that produced no thickness is COUNTED, not dropped, and a body
    /// where no site produced one at all is an error rather than a `min` of
    /// zero — see the module docs. The `method` the caller receives is
    /// `Sampled` and there is no other arm: a wall found by casting from a
    /// finite set of sites is an upper bound on the body's true minimum, and
    /// nothing downstream may present it as more than that.
    fn thickness(
        &self,
        solid: &KernelSolidHandle,
        opts: &ThicknessOpts,
    ) -> Result<Thickness, KernelError> {
        finite::opt_scalar("thickness.spacing", opts.spacing)?;
        if self.imported_slot_of(solid).is_some() {
            return Err(Self::not_supported(
                "wall thickness: a mesh-backed imported body — the sampler needs the arena's own \
                 faces to take an inward normal from and to refine a hit on (STEP-import roadmap \
                 SI2)",
            ));
        }
        let sid = self.solid_of(solid)?;
        let r =
            crate::measure::thickness::thickness(&self.arena, sid, opts.spacing).map_err(|e| {
                match e {
                    // A bad `spacing`, or a body no cast could measure: the
                    // caller's request or the caller's geometry, not a capability
                    // wall it must stop asking about.
                    KernelV2Error::MeasureInvalidRequest { reason } => KernelError::Other {
                        message: reason.to_string(),
                    },
                    other => KernelError::Other {
                        message: format!("wall thickness: {other}"),
                    },
                }
            })?;
        let face = |f: crate::arena::FaceId| EntityRef {
            entity: encode_face(f),
            kind: TopoKind::Face,
        };
        let site = |s: crate::measure::thickness::Site| ThicknessSite {
            thickness: s.thickness,
            point: s.point.as_array(),
            opposite: s.opposite.as_array(),
            from: face(s.from),
            to: face(s.to),
            faces_share_an_edge: s.faces_share_an_edge,
        };
        Ok(Thickness {
            min: r.min,
            min_wall: r.min_wall,
            mean: r.mean,
            max: r.max,
            thinnest: site(r.thinnest),
            thinnest_wall: r.thinnest_wall.map(site),
            histogram: r
                .histogram
                .iter()
                .map(|b| ThicknessBin {
                    lo: b.lo,
                    hi: b.hi,
                    count: b.count,
                })
                .collect(),
            chord_bound: r.chord_bound,
            refined: r.refined,
            declines: ThicknessDeclines {
                no_hit: r.declines.no_hit,
                below_self_band: r.declines.below_self_band,
                no_surface: r.declines.no_surface,
            },
            method: ThicknessMethod::Sampled {
                samples: r.samples,
                spacing: r.spacing,
            },
        })
    }
}

impl KernelV2Adapter {
    fn tier(exact: bool, chord_bound: f64) -> Method {
        if exact {
            Method::Exact
        } else {
            Method::Mesh { chord_bound }
        }
    }

    fn wire_distance(&self, r: crate::measure::DistanceResult) -> Distance {
        Distance {
            value: r.value,
            points: [r.points[0].as_array(), r.points[1].as_array()],
            on: [Self::encode_on(r.on[0]), Self::encode_on(r.on[1])],
            method: Self::tier(r.exact, r.chord_bound),
        }
    }

    /// A pipeline refusal stays a capability wall, and a STOP stays a
    /// boolean failure. Neither is ever folded into an answer about the
    /// geometry — see `crate::interference`'s module docs.
    fn map_interference_error(e: KernelV2Error) -> KernelError {
        match e {
            KernelV2Error::UnsupportedCoplanar => Self::not_supported(
                "interference: coplanar input face pair (Yang Stage 0 coplanar preprocessing — \
                 roadmap M8). The kernel cannot tell a touching pair from an overlapping one \
                 here, so it refuses rather than report either",
            ),
            KernelV2Error::UnsupportedCurvedBoolean { face, reason } => {
                Self::not_supported(&format!(
                    "interference: curved partial-patch operand face {face:?} [{reason}] (a \
                     previous curved boolean's result cannot re-enter yang-rs Stage 1)"
                ))
            }
            KernelV2Error::InterferenceRegionOutsideOperands { bounds } => {
                KernelError::BooleanFailed {
                    reason: format!(
                        "interference: the Intersect returned a region that is not inside both \
                         operands, so it is not their intersection — {bounds}"
                    ),
                }
            }
            other => KernelError::BooleanFailed {
                reason: format!("interference: Intersect failed: {other}"),
            },
        }
    }
}

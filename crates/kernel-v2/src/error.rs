//! Typed errors for kernel-v2 topology construction and validation.
//!
//! Per the crate hard rules (crates/kernel-v2/CLAUDE.md):
//! - No `panic!` in production paths — every failure is a `Result` with a
//!   variant from this enum.
//! - Operations that would produce non-manifold topology return
//!   [`KernelV2Error::NonManifoldTopology`]. No silent repair.

use crate::arena::{FaceId, HalfEdgeId, LoopId, VertexId};

/// Error type for all kernel-v2 topology operations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KernelV2Error {
    /// An entity id does not refer to a live arena slot. `kind` names the
    /// entity class ("vertex", "half_edge", "loop", "face", "shell", "solid").
    InvalidId { kind: &'static str },

    /// The requested operation would produce (or constitutes) non-2-manifold
    /// topology. The payload describes the violated condition.
    ///
    /// Per hard rule 3 (crates/kernel-v2/CLAUDE.md): no silent repair —
    /// the arena is left unmodified.
    NonManifoldTopology(&'static str),

    /// `mef` was given two half-edges that do not lie in the same loop.
    /// Connecting vertices in different loops is the province of other Euler
    /// operators (Stroud 2006 §F.4: same loop → MEF; different loops of the
    /// same face → MEKH; different objects → MEKFB; anything else is an
    /// incorrectly specified operation).
    MefDifferentLoops,

    /// The operation would create an edge from a vertex to itself.
    DegenerateEdge,

    /// The operation would create a face whose outer-loop Newell normal is
    /// (numerically) zero, so the `face.normal ≡ Newell(outer_loop)`
    /// invariant could not be established (hard rule 2).
    DegenerateFaceNormal,

    /// `mev_lone` was applied to a loop that already has edges. The lone-vertex
    /// entry point is only valid on the empty loop produced by `mvfs`.
    LoopNotLone,

    /// `kfmrh` was given the same face as both kill and receive argument.
    KfmrhSameFace,

    /// `kfmrh` requires the face being killed to have no inner loops
    /// (Stroud 2006 §F.9: "the presence of hole-loops in the face to be
    /// killed is treated as an error condition").
    KfmrhFaceHasRings,

    /// `kfmrh` (KV1 slice) requires both faces to lie in the same shell —
    /// the genus-increasing case of Stroud 2006 §F.9. Shell-merging and
    /// object-merging interpretations are out of scope.
    KfmrhDifferentShells,

    // ----- profile validation (produced by `Profile::new`) ----------------
    //
    // Loop indexing convention for the variants below: `loop_index == 0` is
    // the outer loop; `loop_index == k + 1` is hole loop `k`.
    /// A profile coordinate, the plane origin, or a basis vector contains a
    /// non-finite component (NaN or ±∞).
    ProfileNotFinite,

    /// The profile plane's basis vectors do not span a plane: `u × v` is
    /// (numerically exactly) zero. See `profile::BASIS_MIN_SQ_CROSS_NORM`.
    ProfileDegenerateBasis,

    /// A profile loop has fewer than 3 vertices.
    ProfileTooFewVertices { loop_index: usize },

    /// A profile loop repeats a vertex consecutively (exact coordinate
    /// equality, including last == first — the closing edge is implicit).
    ProfileRepeatedVertex { loop_index: usize },

    /// A profile loop is not a simple polygon: two of its edges intersect,
    /// touch, or overlap (decided EXACTLY via dashu rational arithmetic —
    /// see the `profile` module docs for the simplicity-validation
    /// decision). Also covers degenerate zero-area loops: a loop that
    /// passes the simplicity check provably encloses nonzero area.
    ProfileNotSimple { loop_index: usize },

    /// Two distinct profile loops intersect or touch (exact check).
    ProfileLoopsIntersect { loop_a: usize, loop_b: usize },

    /// A hole loop does not lie strictly inside the outer loop
    /// (exact point-in-polygon on a witness vertex; valid because loop
    /// disjointness has already been established).
    ProfileHoleNotInsideOuter { hole_index: usize },

    /// One hole loop lies inside another (exact check); nested holes are
    /// not a meaningful profile.
    ProfileHolesNested {
        outer_hole: usize,
        inner_hole: usize,
    },

    // ----- circle profile validation (produced by `Profile::circle`) ------
    /// A circle profile's radius must be finite and strictly positive.
    ProfileCircleNonPositiveRadius,

    /// A circle profile's plane frame `(u, v)` must be orthonormal
    /// (`|u| = |v| = 1`, `u · v = 0` within
    /// `profile::CIRCLE_FRAME_ORTHONORMALITY_TOLERANCE`): the embedding
    /// `origin + x·u + y·v` maps the plane-coordinate circle to a true 3D
    /// circle of the same radius **only** for an isometric frame — a skewed
    /// or scaled frame would silently turn the circle into an ellipse
    /// (elliptic cylinders are out of the KV5a vocabulary).
    ProfileCircleFrameNotOrthonormal,

    // ----- constructor argument validation (extrude) -----------------------
    /// `extrude` distance must be finite and strictly positive.
    ExtrudeNonPositiveDistance,

    /// `extrude` direction is zero or non-finite, so it has no direction.
    ExtrudeDegenerateDirection,

    /// `extrude` direction is (numerically) parallel to the profile plane:
    /// `|d̂ · n̂| < construct::EXTRUDE_MIN_NORMAL_COSINE`. Sweeping within
    /// the plane produces no volume.
    ExtrudeDirectionInPlane,

    /// `extrude` of a circle profile along a direction oblique to the
    /// profile-plane normal (`|d̂ × n̂| > construct::CIRCLE_EXTRUDE_MAX_AXIS_SINE`)
    /// would produce an **elliptic** cylinder, which is out of the KV5a
    /// surface vocabulary — typed and loud, never approximated. (Corpus
    /// check 2026-06-11: all 339 extrudes across the 53 circle-bearing assay
    /// cases carry `direction: null` — i.e. along the sketch-plane normal —
    /// so right cylinders are corpus-complete.)
    ExtrudeObliqueCircleUnsupported,

    /// `extrude` of an `ArcPolygon` profile (KV12 Tier 2) along a direction
    /// oblique to the profile-plane normal: an arc swept obliquely is an
    /// elliptic-section cylinder, out of the Tier-2 v1 vocabulary (mirror of
    /// [`KernelV2Error::ExtrudeObliqueCircleUnsupported`]). Perpendicular
    /// sweep only.
    ExtrudeObliqueArcUnsupported,

    /// An `ArcPolygon` profile edge is malformed: an arc whose endpoints are
    /// not at `radius` from its center (beyond the import band), a
    /// non-positive / non-finite radius, a degenerate (≈0 or ≥π) sweep, or a
    /// broken edge chain (`edge[i].b != edge[i+1].a`). KV12 Tier 2 supports
    /// MINOR arcs only (sweep `∈ (0, π)`); a half-or-greater arc must be
    /// split. Loud and typed — never approximated.
    ProfileArcEdgeInvalid,

    /// A line/arc loop of an `ArcPolygon` profile encloses an area below
    /// `profile::ARC_LOOP_AREA_RESOLUTION` of its own terms, so which way
    /// round it winds is not decided by the input: a sliver thinner than the
    /// band its arcs are held to. `loop_index` is 0 for the outer loop,
    /// `k + 1` for hole `k`. Loud and typed — never wound by rounding.
    ProfileArcLoopAreaUnresolved { loop_index: usize },

    /// `extrude` of an `ArcPolygon` profile that carries hole loops, which
    /// the KV12 Tier-2 increment E1/E2 assembler does not yet wire (holed
    /// arc caps land in increment E4). Loud and typed.
    ExtrudeArcHolesUnsupported,

    /// An operation other than `extrude` (a zero-height lamina, or `revolve`)
    /// was handed a `ProfileRegion::ArcPolygon` profile, which only the KV12
    /// Tier-2 extrude path consumes. Loud and typed.
    ArcPolygonProfileUnsupported,

    // ----- constructor argument validation (revolve, PR-KV6a) -------------
    /// `revolve` angle must be finite and in `(0, 2π]` radians (2π = the
    /// full-revolution branch; anything larger would self-overlap).
    RevolveInvalidAngle,

    /// The revolve axis must lie IN the profile plane: a degenerate / zero
    /// direction, a direction with a component along the plane normal, or
    /// an axis origin off the plane (beyond
    /// `construct::REVOLVE_AXIS_IN_PLANE_TOLERANCE`).
    RevolveAxisNotInPlane,

    /// The profile touches or crosses the revolve axis, so sweeping it
    /// self-intersects (crossing) or pinches to a non-manifold seam
    /// (touching). This is INVALID INPUT, not a capability gap: the adapter
    /// maps it to a plain rebuild error (the F0073/F0074 assay cases pin
    /// `expect_rebuild_error`), never `NotSupported`.
    RevolveAxisIntersectsProfile,

    /// Revolving a circle profile produces a TORUS — out of the KV6a
    /// surface vocabulary (roadmap KV6d).
    RevolveCircleProfileUnsupported,

    /// Hole loop `hole` of the profile touches or crosses the revolve axis
    /// (a vertex within `construct::REVOLVE_MIN_AXIS_CLEARANCE_REL` of it, or
    /// beyond it). A hole lies strictly inside the outer loop, so this is a
    /// hole within rounding of an outer loop that itself reaches the axis:
    /// swept, its wall would pinch on the axis. INVALID INPUT, like
    /// [`Self::RevolveAxisIntersectsProfile`] — never `NotSupported`.
    RevolveAxisIntersectsHole { hole: usize },

    // ----- constructor argument validation (pipe, spec b2_pipe_sweep) -----
    /// `PipePath::new` was given no segments.
    PipePathEmpty,

    /// Path segment `segment` does not end exactly where segment
    /// `segment + 1` starts.
    PipePathNotChained { segment: usize },

    /// The path returns to its start: a closed pipe (a genus-1 ring) is a
    /// later slice.
    PipeClosedPathUnsupported,

    /// Path segment `segment` is malformed: non-finite endpoint, a
    /// zero-length line, an arc with a non-positive radius, an endpoint off
    /// its circle, or a full-circle arc.
    PipePathEdgeInvalid { segment: usize },

    /// The tangents meeting at interior joint `joint` disagree beyond
    /// `construct::PIPE_TANGENT_TOLERANCE`: the chain is not G1. A mitred
    /// (non-tangent) joint is a later slice.
    PipeJoinNotTangent { joint: usize },

    /// `pipe` radius must be finite and strictly positive.
    PipeNonPositiveRadius,

    /// `pipe` inner radius must be finite and in `(0, radius)`.
    PipeInnerRadiusInvalid,

    /// Arc segment `segment` bends tighter than the tube radius (bend
    /// radius `ρ ≤ r + clearance`): the inner side of the tube would pinch
    /// to a non-manifold seam. Invalid input, like the revolve
    /// axis-clearance rule.
    PipeBendRadiusTooSmall { segment: usize },

    // ----- sweep path validation (B6 S1, spec b6_general_sweep) -----------
    /// `SweepPath::new` was given a chain with no segments.
    SweepPathEmpty,

    /// Path segment `segment` does not end exactly where segment
    /// `segment + 1` starts. A `Chain3d` walked out of a sketch shares its
    /// joint coordinates bit-for-bit (a fillet trims both sides to the same
    /// tangent points), so this is a malformed hand-built chain, not
    /// rounding.
    SweepPathNotChained { segment: usize },

    /// Path segment `segment` is malformed: a non-finite endpoint, a
    /// zero-length line, an arc with a non-positive radius, an endpoint off
    /// its own circle or out of its arc plane, or a full-circle arc.
    SweepPathEdgeInvalid { segment: usize },

    /// The tangents at joint `joint` double back (`t̂ₒᵤₜ = −t̂ᵢₙ`): the mitre
    /// bisector is undefined. Spec §4.
    SweepCornerReversal { joint: usize },

    /// Joint `joint` is a mitre (not tangent-continuous) with an ARC on at
    /// least one side. A mitre plane cuts a bent member in a different curve
    /// than it cuts a straight one, so the two sides have no shared rim and
    /// their true meeting curve is outside the analytic surface vocabulary
    /// (`construct::sweep` module docs, correction 2 to spec §4). Bends
    /// enter a path tangentially — as sketch fillets — so this is loud
    /// rather than approximated.
    SweepMitreAtCurvedJoint { joint: usize },

    /// Mitring segment `segment` at both ends leaves some point of the
    /// section with no material at all: the corner is tighter than the
    /// section is wide. Spec §4's `SweepCornerTooTight` — the real limit on
    /// a fat section round a tight corner, said rather than approximated.
    SweepCornerTooTight { segment: usize },

    /// The section touches or crosses arc segment `segment`'s revolve axis,
    /// so the bend would pinch to a non-manifold seam (touching) or
    /// self-intersect (crossing) — the revolve axis-clearance rule, and what
    /// `PipeBendRadiusTooSmall` says for a round section.
    SweepSectionCrossesBendAxis { segment: usize },

    /// The section's plane is not perpendicular to the path's start tangent
    /// (spec §8's pierce rule). Nothing auto-rotates the section: a member's
    /// orientation is the author's.
    SweepProfileNotPerpendicular,

    /// The path's start point does not lie in the section's plane (spec §8's
    /// pierce rule). Nothing auto-centres the section: a member offset from
    /// its centreline is the normal case in a frame, and moving it silently
    /// would destroy that.
    SweepPathDoesNotPierceProfile,

    /// The section's `(u, v)` basis is not orthonormal, so reading section
    /// coordinates in the transported frame would skew the swept solid.
    SweepSectionBasisNotOrthonormal,

    /// The sweep assembler (B6 S2) takes a POLYGON section without holes.
    /// A circle section is `pipe`; holed and arc-bearing sections round a
    /// bend are increment S4 (`specs/b6_general_sweep.md` §2, §11).
    /// `reason` names the unsupported shape.
    SweepSectionUnsupported { reason: &'static str },

    /// Section edge `edge` is neither parallel nor perpendicular to arc
    /// segment `segment`'s revolve axis, so sweeping it round the bend is an
    /// arc-bounded CONE patch — increment S3 (KV6c increment 5). A section
    /// drawn with its edges along and across the path plane's normal (a
    /// rectangle, an L, a stepped rim) never hits this.
    SweepObliqueEdgeOnBend { segment: usize, edge: usize },

    /// A CLOSED path whose parallel-transported section frame does not
    /// return to its start (a 3D ring with holonomy): the last segment's
    /// far rim and the first segment's near rim would be different curves,
    /// so the ring cannot close without a twist. A planar closed path has
    /// no holonomy and never hits this (spec §5.2 / S5).
    SweepClosedPathTwisted,

    /// Slice under construction: the named entry point is specified (RED
    /// oracles pin its contract) but not implemented yet.
    NotImplemented(&'static str),

    /// `transform_solid` was given a placement that is not a proper rigid
    /// motion (non-orthonormal rotation, a reflection, or non-finite
    /// entries). Refused rather than producing a scaled or inside-out copy.
    TransformNotRigid { reason: &'static str },

    // ----- boolean delegation (PR-KV3, `boolean::boolean_op`) -------------
    /// The boolean inputs contain a coplanar face pair (touching or
    /// overlapping on a shared plane). The cherchi-rs arrangement defers
    /// coplanar pairs (`ArrangementError::CoplanarPairDeferred`); handling
    /// them is Yang 2025 §4.5.5 Stage-0 coplanar preprocessing — roadmap
    /// milestone M8, not yet implemented. Typed and loud so callers can
    /// distinguish this KNOWN Phase-3/M8 boundary from a pipeline bug.
    UnsupportedCoplanar,

    /// The yang-rs boolean pipeline failed for a non-coplanar reason. The
    /// payload is the yang error's full Display text — loud, no masking,
    /// no retry, no tolerance fallback (P9/P10).
    BooleanFailed(String),

    /// STEP export could not represent the solid (a surface-pair edge whose
    /// certified sampling failed, a solid with no shell, a non-finite
    /// coordinate, …). Loud: no partial file is ever produced.
    StepExportFailed { reason: String },

    /// The boolean result is empty (e.g. intersection of disjoint solids).
    /// kernel-v2 has no empty solid; callers treat this as "no body".
    EmptyBooleanResult,

    /// A yang-rs output face carries a surface outside the KV5b reassembly
    /// vocabulary (`Plane` and `Cylinder` are supported; `Sphere`/`Cone`
    /// arrive with their kernel-v2 constructors). Carries the yang output
    /// face index.
    UnsupportedBooleanOutputSurface { face: usize },

    /// A yang-rs output edge carries a curve outside the KV5b reassembly
    /// vocabulary. Supported: `LineSegment` and `Circle` arcs
    /// (`start != end`, minor sweep). Named loudly here:
    /// `Ellipse`/`Parabola`/`Hyperbola` (oblique conic sections — no
    /// kernel-v2 curve type yet), full (`start == end`) circles in an
    /// output (never observed; outputs are mesh-cycle based), and
    /// near-half-circle arcs whose minor/major side is ambiguous. Never a
    /// silent chord approximation (P9).
    UnsupportedBooleanOutputCurve {
        /// The unsupported curve, named (e.g. "Ellipse").
        curve: &'static str,
    },

    /// The yang-rs output B-Rep could not be reassembled into a kernel-v2
    /// solid: a structural defect (open or discontinuous loop, an
    /// undirected edge not used by exactly two opposite directed edges,
    /// a degenerate or plane-disagreeing loop normal, non-integral genus).
    /// This is a REAL pipeline finding — surfaced loudly, never repaired
    /// silently (P9). The payload names the violated condition.
    InvalidBooleanOutput(&'static str),

    /// A boolean input solid contains curved geometry that cannot re-enter
    /// the yang-rs pipeline. Since PR-KV5b, CANONICAL cylinder solids
    /// (full-circle rims + full laterals, the KV5a constructor shape)
    /// convert and run; what remains walled is the PARTIAL-patch vocabulary
    /// a previous curved boolean produced (arc edges, partial cylinder
    /// faces) — yang-rs Stage 1 has no partial-patch tessellation
    /// (`BRep::new` rejects laterals without exactly 2 full circle rims),
    /// so chained curved booleans are rejected loudly at conversion rather
    /// than mistranslated.
    /// `reason` names the specific partial-patch sub-branch that walled
    /// (holed lateral, non-4-edge loop, non-canonical edge pattern, seam
    /// twin mismatch, degree-4 boundary) for the assay census / diagnostics.
    UnsupportedCurvedBoolean { face: FaceId, reason: &'static str },

    // ----- exact analytic ingestion (SI5 C3, `crate::ingest`) --------------
    /// An imported analytic face carries a surface outside the ingestion
    /// vocabulary of the current SI5 checkpoint (C3: planes only). `face`
    /// indexes the shell's own face table and `surface` names the
    /// classification ("cylindrical", "conical", …), so a corpus census can
    /// group refusals by the capability they are waiting on. A roadmap row,
    /// not a defect: the caller falls back to the mesh-backed tier.
    AnalyticIngestUnsupportedSurface { face: usize, surface: &'static str },

    /// An imported analytic edge carries a curve outside the ingestion
    /// vocabulary of the current SI5 checkpoint (C3: lines only). Indices and
    /// naming as in [`KernelV2Error::AnalyticIngestUnsupportedSurface`].
    AnalyticIngestUnsupportedCurve { edge: usize, curve: &'static str },

    /// An imported analytic shell carries topology outside the ingestion
    /// vocabulary with no single index to name — today only a `VERTEX_LOOP`
    /// boundary (a cone apex or sphere pole; the arena represents it, the
    /// planar tier does not).
    AnalyticIngestUnsupported(&'static str),

    /// An imported analytic shell contradicts itself or the file's own
    /// declarations: a loop that is discontinuous, open, zero-area or wound
    /// against the face's declared sense; an edge not shared by exactly two
    /// oriented edges, or shared in the same direction twice; a disconnected
    /// shell; a non-genus-representable Euler characteristic; an
    /// inward-oriented shell. This is a REAL finding about the exchange file,
    /// surfaced loudly and never repaired (P9/P10) — the payload names the
    /// violated condition and `KV2_INGEST_PROBE` dumps the site.
    InvalidAnalyticShell(&'static str),

    /// A boundary vertex of an imported analytic face lies further off that
    /// face's own surface than the import band (`TAU_EVAL·(1 + ‖p‖∞)`) — the
    /// import-tier on-surface gate (SI5 spec §8 oracle 4). `face` indexes the
    /// shell's face table; the residual and the band are dumped by
    /// `KV2_INGEST_PROBE`, since the error type is `Eq` and carries no floats.
    /// A refusal, never a snap: the exact tier's whole claim is that the file
    /// is already closed to better than this.
    AnalyticVertexOffSurface { face: usize },

    /// The CENTRE of a circle or ellipse bounding an imported analytic PLANAR
    /// face lies further off that face's own plane than the import band —
    /// the curve half of the on-surface gate, of which
    /// [`KernelV2Error::AnalyticVertexOffSurface`] is the vertex half.
    /// `face` indexes the shell's face table; `KV2_INGEST_PROBE` dumps the
    /// residual and the band.
    ///
    /// A loop vertex and its curve are two separate claims the file makes, and
    /// passing the vertex gate says nothing about the curve: ABC
    /// `00009298_f8dbe7d6802d4f918bc23332_step_002` writes an arc whose two
    /// endpoints are on the face plane to 1e-16 and whose `CIRCLE` centre is
    /// **1.364e-9 m off it** (the centre's x is written at 12 significant
    /// digits where the rest of the file carries 15). Until this gate existed
    /// that claim was only checked by the strict-tier tripwire in
    /// [`crate::validate`], which compiles out of a release build without
    /// `strict-validation` — so the shipping app ingested the face as *exact*
    /// while the test tier refused the same file, and an arc centre a full
    /// MICRON off its plane was accepted (measured 2026-10-03). A production
    /// gate here makes the verdict the same in every build.
    AnalyticCurveOffSurface { face: usize },

    // ----- render tessellation (PR-KV3, `tessellate`) ----------------------
    /// Planar-face tessellation failed: the exact ear-clipping pass could
    /// not find a valid hole bridge or a clippable ear. Unreachable for the
    /// valid (weakly simple) loops a validated solid carries; surfaced
    /// loudly instead of looping or guessing (P9). The payload names the
    /// failing step.
    TessellationFailed { face: FaceId, reason: &'static str },

    // ----- validation findings (produced by `validate_solid`) ------------
    /// A face reachable from the validated solid has no surface descriptor.
    /// Finished solids must have `Some(Surface)` on every face.
    FaceWithoutSurface { face: FaceId },

    /// A face's stored plane normal does not match the Newell normal of its
    /// outer loop (hard rule 2 violation).
    NewellMismatch { face: FaceId },

    /// An inner loop (ring) of a face does not wind opposite to the face's
    /// outer loop (its Newell normal is not antiparallel to the face normal).
    RingWindingMismatch { face: FaceId, ring: LoopId },

    /// `twin(twin(he)) != he`, or `he.twin == he`, or the twin is dead.
    TwinPairingBroken { half_edge: HalfEdgeId },

    /// A loop's `next` cycle does not close back on its representative
    /// half-edge, or `prev`/`next` are not mutually consistent, or a member
    /// half-edge does not point back at the loop.
    LoopNotClosed { loop_id: LoopId },

    /// The half-edges leaving a vertex do not form a single radial fan
    /// (2-manifold vertex condition). `point` is the vertex's position as
    /// formatted text (this enum is `Eq`), so the STOP names WHERE — a
    /// vertex id alone cannot be compared across a minimized document and
    /// its lineage (prospector seed 5, 2026-10-13).
    NonManifoldVertex { vertex: VertexId, point: String },

    /// Euler–Poincaré bookkeeping failed: `V − E + F − R != 2(S − G)`
    /// (Stroud 2006 §4, rule 4; written there as v − e + f − h = 2(b − g)).
    EulerFormulaViolation { lhs: i64, rhs: i64 },

    /// A vertex of a face's loop is further from the face plane than the
    /// applicable band. Two producers:
    /// - CONSTRUCTOR path: debug-tier tripwire only
    ///   (`validate::PLANARITY_DEBUG_TOLERANCE`, `debug_assertions`) —
    ///   planarity is guaranteed by construction there.
    /// - BOOLEAN path: PRODUCTION gate
    ///   (`validate::validate_boolean_output_planarity`, design review
    ///   2026-07-12 F1) — yang re-entry noise is real, and the
    ///   F0064/R0051 off-plane class must wall loudly at the boundary.
    NonPlanarFace { face: FaceId },

    /// A half-edge's curve disagrees with its twin's: twins must describe
    /// the same undirected edge in opposite directions (both `LineSegment`,
    /// or both `Circle` with identical center/radius and exactly negated
    /// normals), and a `Circle` half-edge must close on its own origin
    /// vertex (`origin(next(h)) == origin(h)`).
    CurveTwinMismatch { half_edge: HalfEdgeId },

    /// A face's curved orientation/consistency invariants failed — the
    /// curved analog of [`KernelV2Error::NewellMismatch`]. Production-tier:
    /// e.g. a planar cap's circle half-edge normal does not equal the face
    /// normal (outer) / its negation (ring); a cylinder face is not bounded
    /// by exactly two full-circle rims; a rim circle's normal is not along
    /// the cylinder axis, its radius disagrees with the surface, or its
    /// traversal axis does not point toward the opposite rim (outward
    /// orientation). The payload names the violated condition.
    CurvedGeometryMismatch { face: FaceId, reason: &'static str },

    /// Debug-tier finding only: a loop vertex of a curved face is further
    /// from the analytic surface than the documented debug tolerance —
    /// the curved analog of [`KernelV2Error::NonPlanarFace`]. See
    /// `validate::CURVED_SURFACE_DEBUG_TOLERANCE`.
    VertexOffSurface { face: FaceId },

    /// A straight (`LineSegment`) edge of a CURVED boolean-output face leaves
    /// that face's surface between its endpoints — a chord standing in for
    /// an arc (remediation K6, ledger N100 item 3). PRODUCTION gate
    /// (`validate::validate_boolean_output_chords`); `KV2_CHORD_GATE_PROBE`
    /// dumps the edge, the residual and the band.
    ChordOffCurvedSurface { face: FaceId },

    /// `introspect::face_plane` was asked for the plane of a face whose
    /// surface is not planar.
    FaceNotPlanar { face: FaceId },

    /// N6 / §4.5.4 (task #173): triangles of two different faces of a
    /// boolean output penetrate each other beyond the grazing band at
    /// render resolution — the emitted shell self-intersects. PRODUCTION
    /// gate (`validate::validate_boolean_output_self_intersection`), the
    /// render-resolution layer of the two-layer N6 detector (spec
    /// `specs/yang_173_selfx_detector.md`): sub-sagitta B-Rep-level
    /// penetrations (the C0116 cyl×cyl graze class) are invisible in the
    /// coarse Stage-4 mesh and only observable where the true surfaces
    /// are sampled finely. A loud typed STOP — never a snap, trim repair,
    /// or tolerance widening (P9/P10).
    SelfIntersectingBooleanOutput {
        face_a: FaceId,
        face_b: FaceId,
        penetrations: usize,
    },

    /// Q1 of `specs/agent_mechanical_design.md` §4.2
    /// ([`crate::measure::distance`]): the query cannot be answered as
    /// asked — an operand with no geometry to measure, or a degenerate
    /// `along` direction. The payload names the condition. A REQUEST
    /// error, not a geometry one: nothing about the model is wrong.
    MeasureInvalidRequest { reason: &'static str },

    /// Q3 of `specs/agent_mechanical_design.md` §4.2
    /// ([`crate::mass::mass_properties`]): the moment integrator and
    /// [`crate::geom::signed_volume`] both claim an exact volume for this
    /// solid and they DISAGREE. The two derive a curved lateral's material
    /// sense differently — `signed_volume` from the rim normals and traversal,
    /// the moment integrator from `Surface::reversed` — so a mismatch is an
    /// orientation defect in one of them. It STOPs: a wrong sense moves the
    /// centroid and the inertia far more than it moves the volume, so a
    /// volume that merely looked plausible would ship a wrong centroid.
    ///
    /// The two volumes are carried as formatted text because this enum is
    /// `Eq` and an `f64` field would break that for every variant.
    MassIntegratorDisagreement {
        solid: crate::arena::SolidId,
        volumes: String,
    },

    /// Q2 of `specs/agent_mechanical_design.md` §4.2
    /// ([`crate::interference::interference`]): the Intersect returned a
    /// region that does NOT lie inside both operands.
    ///
    /// Every point of `A ∩ B` is in `A` and in `B`, so the region's bounding
    /// box lies inside the intersection of the operands' boxes. That is a
    /// containment PROOF, not a tolerance: when it fails the boolean handed
    /// back something that is not the intersection of what it was asked
    /// about, and the only honest answer is a STOP.
    ///
    /// A P10 net, and it has a live customer: two cubes meeting along one
    /// edge, flush in the third axis, come back from `Intersect` as a copy of
    /// operand A (measured 2026-10-03 — the live `Union` of the same pair
    /// drops an operand too, so the defect is in the boolean, not in Q2).
    /// Without this check Q2 reports a phantom 1000 mm³ collision between two
    /// bodies that only touch, which is the one wrong answer a clearance
    /// query must never give.
    ///
    /// The boxes are carried as formatted text because this enum is `Eq`.
    InterferenceRegionOutsideOperands { bounds: String },

    // ----- planar section (`crate::projection::section`, D1d) ------------
    /// D1d ([`crate::projection::section::section_with_plane`]): the cut
    /// plane's normal is zero-length or non-finite, or its origin is
    /// non-finite. There is no plane to cut with — an invalid input, refused
    /// before any arena work.
    SectionDegeneratePlane,

    /// D1d: the relative chord tolerance a cap's sampled edges would be
    /// written at is zero, negative or non-finite. The density only reaches a
    /// `HyperbolaArc` or `SurfacePair` cap edge, but the module function is
    /// public and a nonsense density there is a nonsense loop.
    SectionChordToleranceInvalid,

    /// D1d: the solid cannot be BOUNDED, so there is no scale to derive the
    /// half-space box's margin from.
    ///
    /// [`crate::introspect::conservative_aabb`] answers `None` once an edge
    /// carries an unbounded-bulge curve (a hyperbola piece or a surface-pair
    /// curve). A section could still be attempted with a box sized from the
    /// vertex hull, but that box would not provably enclose the solid, and a
    /// box that clips the solid at its own lateral face produces a cap that
    /// is a sub-region of the true section — a silently wrong drawing. So the
    /// section declines instead (P9/P10).
    SectionSolidUnbounded { solid: crate::arena::SolidId },

    /// D1d, P10: the Intersect against the half-space box returned material
    /// on the DISCARDED side of the cut plane.
    ///
    /// Every point of `solid ∩ halfspace` satisfies
    /// `(p − origin)·normal ≤ 0` by definition, so a result vertex beyond
    /// that is a containment PROOF of failure, not a tolerance miss. The live
    /// customer is deviation N69's class: a box that meets the solid along an
    /// EDGE comes back from `Intersect` as a bit-for-bit COPY of an operand
    /// (measured 2026-10-03), and a copy of the solid has vertices on both
    /// sides. Without this net a grazing section would be drawn as a cap
    /// around the solid's whole silhouette.
    ///
    /// Carried as formatted text because this enum is `Eq`.
    SectionCutOutsideHalfSpace { detail: String },

    /// D1d, P10: a face the lineage attributes to the cutting box is not the
    /// cap.
    ///
    /// Two shapes of failure, both loud:
    /// - the face descends from a WALL or the far face of the box rather than
    ///   its base, which means the box did not enclose the solid and the
    ///   margin derivation is wrong;
    /// - the face's plane is not the cut plane, which means the lineage and
    ///   the geometry disagree about what the cap is.
    ///
    /// Carried as formatted text because this enum is `Eq`.
    SectionCapNotOnCutPlane { detail: String },

    // ----- persistent identity (`crate::pid`, D0) -------------------------
    /// A face of the solid whose persistent ids were requested carries no
    /// stamped `Pid`, so there is nothing to seed its edges and vertices
    /// from. Produced only by a raw Euler-operator arena that never reached
    /// a constructor's `finalize_solid` (every public constructor stamps).
    PidMissing { face: FaceId },

    /// Two edges (or two vertices) of one solid agree on BOTH their content
    /// key — the adjacent faces' lineage roots, respectively the incident
    /// edge pids — and the geometric key that breaks that tie. Their
    /// persistent names cannot be told apart, so the kernel refuses instead
    /// of picking one (P9/P10): a silent choice would rebind an annotation
    /// to the wrong edge on the next rebuild. `kind` is `"edge"` or
    /// `"vertex"`.
    PidAmbiguous { kind: &'static str },

    /// Two DISTINCT content keys hashed to the same 64-bit persistent id.
    /// Astronomically unlikely and never repaired by re-salting (a salt that
    /// depends on the colliding set is not stable across edits, which is the
    /// one property these ids exist for). `kind` is `"edge"`, `"vertex"` or
    /// `"face"`.
    PidCollision { kind: &'static str },

    /// The monotonic persistent-id counter reached
    /// [`crate::arena::PID_CONTENT_BASE`], the first id of the
    /// content-seeded half of the number space (D0 item 1). Crossing it
    /// would let a counter id alias a hash id, so the allocator refuses.
    /// Needs 2^63 allocations in one arena to reach.
    PidSpaceExhausted,

    // ----- Q6 arc length (`crate::measure::edge_length`) ------------------
    /// Q6 of `specs/agent_mechanical_design.md` §4.2: an edge's own curve
    /// cannot be parameterized at its endpoints, so its arc length has no
    /// value to report — an arc endpoint with no radial direction, an
    /// ellipse endpoint that projects onto the centre, a hyperbola endpoint
    /// with no parameter. A GEOMETRY error (the model is wrong, or the
    /// curve/endpoint pair is inconsistent), unlike
    /// [`Self::MeasureInvalidRequest`]: the chord is NOT substituted for the
    /// arc, because a plausible wrong length is worse than a refusal.
    EdgeLengthDegenerate {
        half_edge: HalfEdgeId,
        reason: &'static str,
    },
}

impl core::fmt::Display for KernelV2Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for KernelV2Error {}

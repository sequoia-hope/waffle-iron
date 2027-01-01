# Kernel Design Review — 2027-01-01

Review of the kernel stack (`cad-primitives`, `nurbs-rs`, `ssi-rs`,
`cherchi-rs`, `waffle-types::kernel`, `yang-rs`, `kernel-v2`) at `85eb0446`
plus the working tree, looking for design issues ahead of kernel 1.0
(`docs/kernel_1_0.md`).

**What this is not.** It is not a paper audit: faithfulness to Yang 2025 is
tracked in `docs/yang_deviations.md`, the audit matrix and the roadmap, and
nothing here grades code against the paper. It does not repeat the
2026-07-12 design review or the 2026-10-28 review except to say where one of
their findings is still open and has changed size.

**How it was done.** Nine read-only passes, one per area (contract and
errors, B-Rep core, yang seam and render, pipeline driver, Stages 0–3 and the
surface interface, Stage 4, Stage 5, cherchi-rs, numerics and robustness).
Nothing was compiled or run, so every harm below is read from code, not
observed. Each finding says how far it was checked:

- **checked** — the cited lines were re-read for this write-up and say what
  the finding claims;
- **reported** — read by the area pass only;
- **inferred** — the code is as cited, but whether a real input reaches it
  was not established.

A visual companion (layering, size map, one boolean end to end, the data
models, the error funnel, the tolerance ladder, the gate scoreboard) is
`app/static/share/kernel-design.html`, served by the dev server at
`/share/kernel-design.html`.

## 1. Summary

The kernel's correctness discipline is strong and should be kept as it is:
loud typed stops, a failure set that is never adopted unless empty, ordered
containers throughout, exact predicates with no epsilon in the arrangement,
pids that refuse rather than guess. Section 5 lists what to preserve.

The design issues are concentrated at four seams, and most of them bear on
gate 3 (capable) and on the consumer contract rather than on gate 1:

1. **Surfaces and curves are closed by-value enums, defined five times, with
   no identity and no parameter interval.** Gate 3.2's B-spline instance is
   a data-model migration across yang-rs and kernel-v2, and the kernel-v2
   half has no plan or owner.
2. **The render tessellator decides modelling verdicts.** A boolean fails
   when its valid output cannot be meshed for display, and body and void
   structure are read from render triangles.
3. **The yang → kernel-v2 output contract is unwritten and unchecked by the
   producer.** The consumer re-derives what the producer knew, and two
   validations that read as checks are not (Euler on boolean output;
   orientation on sphere and torus faces).
4. **Stage 4/5 state is a dozen index-keyed tables kept in step by hand
   inside one 4,434-line function.** One of those tables now decides which
   triangles are kept and is guarded only by a `debug_assert`.

Around them: failures are typed at the source and flattened to one string
three times on the way out; the model-resolution band grows with distance
from the origin and no size envelope is stated; the gates are measured on a
stricter build than the one that ships; and the arena is append-only for the
session.

Six small defects were found on the way (§2). They are independent of the
design work and can land now.

## 2. Defects to fix now

Small and local. Four are fixed with a pin (D1, D2, D4, D6's error mapping); two
turned out not to be what the review said (D3, D5) and say so in their rows.
Corpus after the fixes: 359C / 0W / 10E / 5EE / 0T, no case changing category.

| # | Defect | Where | Status |
|---|---|---|---|
| D1 | The strictly-disjoint union shortcut records every face as its own ancestor `(pid, pid, Same)` and builds the result from the operands' own shells, rewriting their back-pointer. The ordinary recorder refuses exactly this edge (`if opid != out_pid`) and its comment says why: `face_lineage` then spins for the length of the journal and returns the face as its own root, which renames every edge and vertex pid derived from that root. feature-engine calls this union as its "do these bodies touch?" probe and keeps the operands. | `kernel-v2/src/boolean/mod.rs:216-245`, `:776-793`, `:835`; `journal.rs:87-113`; `feature-engine/src/rebuild/combine.rs:451-468` | **FIXED** — the shortcut copies its operands through the routine the clear-operand set algebra uses; pin `disjoint_body_split::a_disjoint_union_copies_its_operands_and_journals_no_self_edge` (red without the fix). A disjoint union's faces now carry output pids, as an overlapping union's carried faces do. |
| D2 | `rebuilt_with_all_overrides_and_constraints` returns `from_topology(…)` when the composed overrides are empty, which resets `face_refine` to empty; the non-empty path carries it. The driver calls it for both operands whenever either has overrides, so a §4.5.2 rung can run one operand at natural density while the loop believes it is refined. Loud (a false `RefinementExhausted`) and slow, not wrong. | `yang-rs/src/brep.rs:1384-1391` against `:1400,1414`; `boolean.rs:1428-1441` | **FIXED** — the empty case carries `face_refine`; pin `s452_face_refine::a_rebuild_with_no_overrides_keeps_the_refinement` (red without the fix). Corpus: no case changes category. |
| D3 | After the keep, `if let Ok(k) = cancel_subresolution_pleats(..)` drops the `Err` that the other call site treats as a stop ("everything else stays loud"). The gate behind it runs only `if stage4_ran` and tests directed-edge balance, which a coincident opposite-winding pair satisfies. | `yang-rs/src/stage5_topology.rs:591`; `boolean.rs:2582-2588` | **OPEN, not a one-commit fix.** Measured by making the `Err` a stop for one corpus run: P0036 moves CORRECT → ERROR. Its pair is one vertex triple kept from A's face (outside B) and from B's face (inside A), opposite windings, a needle 2.1e-4 long and about 1e-6 high — six orders above the pleat band. The case is CORRECT under every oracle with the pair kept, so a later step absorbs it; which one was not traced. Landing the stop is a named dip for the owner; recorded under N80 in the ledger. |
| D4 | Nothing checks a mesh at the Stage-2 door. A non-finite coordinate is either converted to exact zero (`to_r … None => RBig::ZERO`) or hits `expect("finite f64 → FBig is total")`, depending on which converter meets it first; a bad triangle index is a slice panic before the typed `VertexIndexOutOfRange` can be returned. yang's on-surface postcondition `if d > band` is false for NaN, so it does not stop one either. | `cherchi-rs/src/arrangements/soup.rs:204-212, 469-476`; `predicates/orient.rs`; `yang-rs/src/boolean/failures.rs:114-116`; `kernel-v2/src/boolean/canonicalize.rs:108` | **FIXED** — `mesh_arrangement` refuses a coordinate array that is not whole triples, a non-finite coordinate and an out-of-range index with typed errors (pin `soup::tests::malformed_input_is_refused_at_the_door`); a NaN distance is an off-surface site (pin `t8_off_surface::t8_a_nan_vertex_is_a_site_on_every_face_it_bounds`). `to_r`'s zero fallback and `canonicalize.rs:108` are unchanged, now behind the door. Still no NaN source shown. |
| D5 | The refined CDT ignores `cdt.refine(..)`'s completion flag and uses the f64 point-in-polygon hole test its own module documents as wrong for sliver centroids; its siblings use the exact test. | `cherchi-rs/src/triangulation/mod.rs:928, 974, 1335` | **Half fixed; the other half was misdiagnosed.** The hole test is now the exact one (no pin of its own: no sliver fixture). The completion flag is not the gap: it was `true` in all 611 refinements of a corpus run, and it is `true` when the bound is not met at all — a unit square asked for 1e-6 returns four triangles of 0.25, because a circumcentre on or encroaching a kept constraint edge is skipped. `max_area` is a target; the seed grid is what bounds chord length. The doc comment now says so. Whether a caller needs a guaranteed bound is F5b's question (§4.1.1 grid + one CDT). |
| D6 | Adapter doors flatten typed walls: extrude maps every inner error to `Other`, including the three typed `Extrude…Unsupported` refusals; revolve maps `NotImplemented` to `Other` where sweep maps it to `NotSupported`. `Kernel::tessellate(tolerance)` ignores its tolerance, so STL export is always 71 segments per circle. | `kernel-v2/src/adapter.rs:564-566, 615, 819-820, 996` | **Error mapping FIXED** — the three typed extrude refusals and revolve's `NotImplemented` are `NotSupported`; invalid input stays `Other`; pin `kv2_edge_render_curves::an_oblique_circle_extrude_is_not_supported_and_a_bad_direction_is_an_error`. **`tessellate(tolerance)` still ignores its argument** — it moves to the trait-freeze item (§4 item 5). |

## 3. Design findings

Ordered by how much they constrain 1.0. Each names the gate it bears on and
what is already tracked.

### 3.1 The geometry model cannot carry gate 3.2 — HIGH

*Gate 3.1, 3.2; roadmap F5b, F6. Checked: the enum shapes, the single
`ParamSurface` impl, the census script's failure. Counts are reported.*

- `Surface` and `Curve` are closed `Copy` enums stored inline per face and
  per half-edge, compared by value as identity (`kernel-v2/src/arena.rs:245,
  382`; `yang-rs/src/geom.rs:37, 85`). The five-surface vocabulary is
  defined five times — kernel-v2 `Surface` and `PairSurface`, yang
  `Surface`, `ssi_rs::QuadricSurface`, `waffle_types::AnalyticSurface` —
  with hand-written conversions and real differences: a plane is
  point + normal in one and `n·x + d = 0` in the other; a cone is one nappe
  or two; the material sense lives on the surface in kernel-v2 and on the
  face in yang; yang can emit `Parabola`, which the arena refuses.
- The F5a "interface" is one `impl ParamSurface for Surface` that matches on
  the five variants (`param_surface/analytic.rs:212`). There is no second
  implementor and no holder that could take one. Outside it, yang-rs has
  480 direct `Surface::Variant` sites in 125 functions against about 50
  interface calls (37 of them a plane test), and 474 `Curve::` sites that no
  inventory counts. kernel-v2 has 294, 451 and 52 (`PairSurface`).
- An edge carries a curve but no parameter interval. Which arc of a conic an
  edge is rests on the convention "the minor side", enforced separately by
  four caps in two crates (`emit.rs:38-40`, `stage5_seam_merge.rs:51`,
  `stage5_output_refine.rs:753`, `kernel-v2/src/recover.rs:52`). A
  `SurfacePair` edge is "the piece between the endpoints" with its interior
  re-minted by Newton at render time (`arena.rs:388-400`). So a closed curve
  must be cut into three or four edges at mesh sample points, V and E counts
  follow d_ε, and F6's "one edge per curve" cannot be represented.
- There are no parameter-space trim curves and no stored (u, v) in the
  arena. The per-vertex (u, v) that F5a carries in yang is written on every
  boolean and read by one function as a membership bit; it is derived from
  the closed-form inverse, which is backwards for a NURBS.
- `Curve::LineSegment` means both "exact straight edge" and "no curve
  known": seven `unwrap_or(Curve::LineSegment)` defaults in emission.

**Why it matters now.** Adding a sixth surface breaks `Copy` at every
holder, so the roadmap's single checkbox "first non-analytic instance" is a
migration of both crates. On the kernel-v2 side nothing inventories the
sites, `ParamSurface` is `pub(crate)` in yang, and the only B-spline
substrate for the arena is the unmerged `agy/loft-l1b-kv2` branch, 333
commits behind. The census that is meant to measure "no stage reaches a
surface except through the interface" (`scripts/f5a_surface_matches.py
--check`) fails today with stale and unclassified rows, is called by no hook
or CI job, and does not count curves.

**Direction.** Before F5b adds more sites: (a) a surface table with ids in
the yang `BRep` and in the arena, so faces and pair curves hold a handle —
result-neutral, and it makes same-surface identity exact, which removes the
plane re-clustering at 1e-12 on every boolean entry; (b) decide the edge
representation (parameter interval and direction for conics, a certified
sample chain or p-curve for procedural curves, closed edges legal) before
either public type freezes; (c) an explicit `Untyped` curve; (d) put the
census in the pre-commit hook, extend it to `Curve::` and to kernel-v2, and
put its count on the 1.0 scoreboard; (e) land or delete the L1b branch and
name an owner for the arena side of gate 3.2.

### 3.2 A display mesh decides modelling verdicts — HIGH

*Gates 1, 3.1, 3.5. Checked: `selfx.rs:64` and the error path. The refusal
inventory is reported.*

- The boolean output self-intersection gate begins
  `let mesh = tessellate(arena, solid)?;` (`kernel-v2/src/validate/selfx.rs:64`,
  called at `boolean/mod.rs:549`). Any of the render tessellator's 80
  refusal sites therefore fails the boolean, including f32 presentation
  limits (two vertices equal after f32 rounding, a `4·max|c|·f32::EPSILON`
  floor, a body-scale sub-resolution gate). The checkpoint log already
  names losses to it (`pm_06` intersect, `C0056` motion 0, seed-6
  candidates, `P0007` motion 3).
- The same triangles are the kernel's only point-in-face test. Body and void
  structure is read from them (lump or void by a volume sign that falls to
  render triangles for spheres and tori; a void's host by winding number,
  `boolean/mod.rs:891-1051`), and so are `extent`, parts of `mass`,
  `measure`, `signature` and `conformance`.
- `tessellate_face` and the whole-solid `tessellate` do not use the same
  density rule, so a face can mesh inside its solid and be refused alone.
- There are two tessellators with almost nothing shared: yang's Stage 1 now
  has one routine per trimmed face on a chart; kernel-v2 dispatches twelve
  loop-vocabulary routines, one of them a 2,238-line function. The crate's
  own rule 5 says tessellation is a single canonical implementation.

**Why it matters now.** The corpus score and the pair matrix measure the
renderer as well as the boolean; a valid B-Rep that STEP export and the
exact mass arms could use gets no handle; and the verdict depends on
distance from the origin (see 3.6).

**Direction.** Split the gate's two outcomes: "penetration found" stays a
refusal; "could not discretize" becomes a typed outcome that keeps the
solid. Move the f32 tests to the f64 → f32 cast with a per-body origin (the
2026-10-28 review's deferred item; it has no id or owner). Longer term,
render a face with the Stage-1 routine at a finer bound.

### 3.3 Stage 4/5 state is loose parallel tables inside one function — HIGH

*Gates 1, 4.2. Checked: the dropped remap at `stage5_topology.rs:619`, the
keep reading `side_labels.labels[t]`. Sizes are by script.*

- One run's working state is `cherchi_rs::Mesh { verts, tris }` plus
  per-triangle `attribution`, `side_labels`, `tri_bounds`, per-vertex
  `VertexParamMap`, and vertex-id tables (`relocations`, `tangential`,
  `pinch_sheets`), plus thirteen vertex-keyed local maps inside the
  function, plus a thread-local. They are kept in step at each call site.
  The compact → re-key → recompute block is pasted five times; there are
  eight compaction sites where a comment says four.
- Lockstep is a release `assert_eq!` for some tables (a worker trap on
  wasm) and only a `debug_assert_eq!` for `side_labels` — the table that,
  since F1's flip, decides the kept set
  (`stage5_topology.rs:568`). A pass that drops a triangle and misses that
  column leaves a same-length shifted table and keeps the wrong triangles.
  That is a silent-wrong class, and F5b will add columns.
- `stage4_relocate_and_correct_inner` is 4,434 lines with 78 `let mut` and
  61 env reads; its pass order exists only as position in the body, split
  across three files. `boolean_once_timed`, `stage0_preprocess`,
  `stage1_tessellate_once` and `emit_topology` are each 1,700–2,150 lines.
  The vertex-keyed maps are valid only because no pass inside the function
  renumbers vertices, an invariant written nowhere. Two pasted §4.5.1 apply
  blocks already differ.
- Triggers T1–T9 have no registry: producers are 19 call sites in 11 files.
- Mint identity crosses stages as float bits (`minted_junction_keys:
  BTreeSet<[u64; 3]>`), resting on "mint coordinates are never mutated".

**Direction.** One owning mesh type whose only mutators (drop, collapse,
split, compact) move every column and return the remap, with a debug
`check()` between passes; then split the function along its existing
`s4_lap` tags into passes listed in one ordered table with their
postconditions. Both are result-neutral and provable by the geometry hash,
the way F5a's increments were. Do it before F3 and F5b add state.

### 3.4 The pipeline's output contract is unwritten and unchecked at the source — HIGH

*Gates 1, 3.5; consumer contract 3a.3. Checked: the genus solve and the
Euler check; the sphere and torus validator signatures.*

- yang returns its result in the same `BRep` struct it takes as input, with
  several fields empty. Its postconditions on an `Ok` body are on the mesh
  (T4), crossings (T3b, T3c) and loop vertices on their surface (T8). Loop
  closure, twin pairing, curve agreement and Euler parity are first checked
  in kernel-v2's `from_yang`, after `recover_output_curves` has rewritten
  the lists. So a defect made by a B-Rep-level Stage-5 pass surfaces as one
  of 50 `InvalidBooleanOutput(&'static str)` sites, outside the §4.5.2 loop.
- `recover.rs` has grown from 1,126 to 2,101 lines since the July review
  called it a consumer-side repair layer. `try_recover` is one function with
  21 `return None` sites, and any of them returns the whole output
  unrecovered, silently: one anomaly on one face switches retag, fuse and
  seam canonicalization off for every face.
- Two validations are weaker than they read. `from_yang` solves each
  shell's genus from V − E + F − R and stores it; `validate_solid` then
  checks Euler–Poincaré with that genus, so only parity and `lhs ≤ 2` can
  fail (`from_yang.rs:1059-1065`, `validate.rs:637-644`). And sphere and
  torus faces get no orientation or boundary check in any build: their
  validators are not passed `reversed` (`validate.rs:614-632`).
- Emission order and the outer-loop label on strips, spheres and tori come
  from vertex and triangle indices, and kernel-v2's patch tessellation is
  sensitive to loop rotation (a comment records a zero-merge reorder
  flipping a render verdict). Gate 4.3 measures same-input repeatability,
  not invariance to renumbering.
- kernel-v2 reads a torus band's direction from the output mesh using a key
  (input, input face) that is shared by every patch of a split face
  (`recover.rs:696-781`). *Inferred:* two bands of one torus face can be
  confused.
- The owner's line-pinch ruling (one copy per sheet, bit-identical
  positions) meets pids that rank edges by bit-exact endpoints and refuse
  ties. *Inferred:* a `C0056`/`F0060`-class body loses every edge and
  vertex pid.

**Direction.** A distinct `BooleanOutput` type whose constructor runs the
structural checks inside yang, so a failure becomes a recorded site the
loop can refine; write the contract once on that type (directed copy per
loop use, arc convention, legal pinch copies, what "outer" means on a
periodic face, who groups shells). Have the producer state genus per
component. Per-face recovery outcomes, counted. A harness metric that
permutes face order and rotates loops of a yang output and requires the
same kernel-v2 result.

### 3.5 Failures are typed at the source and flattened three times — HIGH for the consumer contract

*Gate 3.5; contract 3a.1, 3a.2; remediation A1, A2 (open). Checked:
`KernelError`'s shape; the `BooleanFailed { reason: format!(..) }` arm.*

- `RefinementExhausted` is formatted to a string in yang
  (`boolean.rs:722-740`), again by `map_yang_error`
  (`BooleanFailed(e.to_string())`), again by the adapter, and reaches the
  engine as `KernelFailure { kernel: "BooleanFailed" }`. 18 of 19
  `YangError` variants and 98 `KernelV2Error` variants collapse into 9
  `KernelError` variants, 7 of them string-only.
- A1 cannot be met by adding kinds alone. The structured failure
  (`FailureSite { trigger, faces, detail }`) exists and is discarded two
  lines before the return; only one variant carries which operand a face
  index belongs to; `MalformedTopology(String)` has about 116 raise sites
  mixing bad input, capability walls and internal invariants;
  `NonManifoldOutput` is a unit variant with 26 raise sites whose detail
  goes to a thread-local; cherchi-rs errors cross as
  `Box<dyn Error>`; `KernelV2Error`'s `Display` is its `Debug`, so toast
  text and the harness's own categorizer depend on Rust field names.
- A run's verdict is split between `Result` and a thread-local:
  `boolean_once` returns `Ok(brep)` for a body that `boolean` then refuses
  by reading `FAILURE_SITES`.
- Stage 0's control flow matches string tags
  (`"disc-poly-nonconvex" | "disc-crossing" | … => {}`); a renamed tag
  reroutes a pair. ssi-rs's return type cannot say what contact it found:
  `Ok(vec![])` is both disjoint and point-tangent. Gate 3.7 wants every
  refusal to name its contact class; today none does.
- `KernelIntrospect` cannot fail: an unknown handle is an empty `Vec`, a
  bad edge is `(KernelId(0), KernelId(0))`, and `solid_extent_along` falls
  back to the vertex interval when the true extent errors — the fallback
  feature-engine's cut direction logic was written to avoid.

**Direction.** `boolean_once` returns `{ result, sites }`;
`RefinementExhausted` carries `Vec<FailureSite>`; a structured site type
(`InputId`, operand face index) at yang raise sites, translated to operand
face pids inside `boolean_op`; split `MalformedTopology`; one class
(invalid input, not supported, refused geometry, internal) on
`KernelV2Error` with an exhaustive match and no wildcard arm. Make the
introspection answers `Result` before the trait freezes.

### 3.6 The resolution band grows with distance from the origin — HIGH

*Gates 1, 3, 4.3. Checked: three of the four formulas.*

- "Same point at model resolution" has four formulas:
  `TAU_MODEL·(1 + ‖x‖∞)` at 34 sites, `TAU_MODEL·scale` with no `1 +`,
  absolute `TAU_MODEL`, and `TAU_MODEL.max(scale·TAU_WORK)`. The first uses
  the largest absolute coordinate, so it is a function of where the part
  sits: at 9 m from the origin d_p reaches `MIN_FEATURE_SIZE`. For a 10 mm
  part the first two differ by 100×.
- No size or position envelope is stated or enforced; the adapter's gate
  checks finiteness only. The rigid-motion sweep draws translations from
  the document's own characteristic length, so far-from-origin placement is
  never exercised. The f32 render floor (3.2) is the same defect in the
  render channel.
- Lengths are used as angles: `sin θ < TAU_MODEL` decides "same line" in
  Stage 3, Stage 4, Stage 0 and ssi-rs; `cos`, determinants and
  `1 − d²` are tested against `MIN_FEATURE_SIZE`; `ANG_TOL = 1e-6` is
  defined three times. "Parallel" has at least four thresholds from 1e-12
  to 1e-6, so two axes 5e-8 rad apart are coincident for Stage 0 and
  distinct for the constructors.
- Chart seams and azimuth origins are seeded from the world axis with the
  smallest component, with a tie-break that jumps at 45° poses
  (`loop_geometry.rs:38-44`); sphere poles sit at world ẑ. This is the
  mechanism behind the sweep's pose-dependent lines.
- `waffle_types::BooleanOptions::for_scale` advertises an extent-relative
  tolerance policy that no crate reads.

**Direction.** Separate the two quantities: a rounding band may scale with
`|x|`; the resolution band is one value per boolean, computed once and
passed down. State a supported envelope and refuse outside it at the
adapter, typed. Add an angular tier beside the four length tiers in
`cad-primitives`. Store a reference direction on periodic surfaces and
transform it with the body. Add far-from-origin motions to the sweep before
relying on it for 1.0. Changing any of this after 1.0 moves every verdict.

### 3.7 The gates measure something slightly different from what ships — MEDIUM-HIGH

*Gates 1, 3.2, 4. Checked: the Cargo features; the census failure.*

- test-harness builds kernel-v2 with `strict-validation`; wasm-bridge and
  waffle-host do not. About twenty on-surface checks for cylinder, cone,
  sphere and torus faces exist only in the measured build. This is
  deliberate and documented as a cost choice, and production gates were
  added after each escape — each found by escape. A constructor or
  transform output the corpus would refuse is a success in the app.
- feature-engine constructs `MockKernel` 245 times and the real kernel
  never. The mock's subtract returns a copy of A, its intersect a fixed
  box, its booleans never return two lumps, never fail, and the three
  deferred operations succeed. The disjoint-lump branch of D1 cannot be
  reached under it.
- Gate 4 measures fresh arenas; the session's arena is append-only (3.8).
- Gate 4.2's count (K7: `unwrap`/`expect` in yang-rs) is 73, up from about
  60, and cannot see 20 release asserts, 47 `unreachable!`, slice indexing
  or the other crates (3.9).
- The trend of gate 2's own numbers: ledger debt was 65 at adoption, 79
  after the November re-audit, 72 now; matrix rows not faithful were 132,
  157, 152. The contact matrix was 19 of 74 cells on 2026-11-26 and is 19
  of 74 now. Since the re-audit the rate is about one ledger entry a week.
  The structural items in 3.1, 3.3 and 3.4 are prerequisites for the
  milestones that close most of the rest (F5b, F6), which is an argument
  for doing them first rather than beside.

**Direction.** For 1.0, run the corpus once without the feature and diff
the verdicts, or ship the strict tier and record its cost. A conformance
suite run against both kernels, and the mock's refusals made to match.

### 3.8 Identity and lifetime at the adapter — MEDIUM-HIGH

*Contract 3a.4; gate 4. Reported, except D1.*

- One adapter lives for the session and nothing is freed. A rebuild
  re-executes into the same arena and orphans the previous solids; every
  boolean mints a new solid; a boolean that fails a late gate leaves its
  assembled solid live. The journal is never trimmed and `face_lineage` is
  a linear scan of it per hop.
- Only `section_with_plane` is transactional (mark, then truncate).
- Ids are bare slot indices. `truncate_to` reuses them, so a `KernelId`
  held across a section release names a different entity; entity queries
  take no solid.
- "All mutation goes through the Euler operators" is stated and not true:
  205 direct slot writes outside `euler.rs` and `arena.rs`, and the
  operators are called only from extrude. The real enforcement is
  `validate_solid` at every producer exit, which is sound; the doc
  misleads, and each producer is a hand assembler.
- Constructor output gets no self-intersection check (sweep and pipe end in
  `finalize_solid` only). *Inferred:* a path whose non-adjacent runs pass
  within a section width yields a validated self-intersecting operand.
- Persisted signatures are stringly typed (`surface_type: Option<String>`
  compared to `"planar"`), and an edge signature uses endpoints only, so a
  full circle has length 0.

**Direction.** Run each mutating door in mark/rewind or a scratch arena (as
`interference` already does); add a release door to the trait; index the
journal by output pid; add a generation or a solid scope to ids, or state
the invalidation rule and check it; make arena footprint a gate-4 metric.

### 3.9 "No panics" is not measurable as defined — MEDIUM-HIGH

*Gate 4.2; remediation K7. Reported.*

- Production panic sites by crate (`unwrap` / `expect` / `unreachable!` /
  release `assert!`): yang-rs 25 / 48 / 10 / 20; kernel-v2 9 / 15 / 9 / 0;
  cherchi-rs 6 / 26 / 28 / 0. No kernel crate configures a panic lint, and
  K7's exit test would pass with more than 80 sites left.
- `catch_unwind` exists only in the bridge's tessellation runner and is
  inert on wasm32; waffle-host has none, so a panic kills the process.
- NaN handling has no policy inside the pipeline (D4): three float-ordering
  conventions, ten panicking copies of one f64 → exact conversion.
- The §4.5.2 loop's cost is bounded in runs (one natural plus at most
  eight) and each run re-tessellates both whole operands, but nothing
  bounds triangles or memory; at density 64 on wasm32 the failure would be
  an allocation trap, not `RefinementExhausted`.

**Direction.** Restate the gate as containment plus a wider deny list: one
`catch_unwind` at each adapter entry on native returning a typed internal
error; deny `panic`, `unreachable`, `indexing_slicing` on chosen modules;
one typed finiteness postcondition at Stage 1 → Stage 2 and at yang →
`from_yang`; a triangle budget with a typed stop.

### 3.10 cherchi-rs: silent no-ops where the reference asserts — MEDIUM-HIGH

*Gate 1. Code reported; reachability inferred.*

- Arrangement invariant violations degrade to `continue`: an endpoint that
  fails to intern is skipped and the constraint segment dropped
  (`aux_structure.rs:420-465`); the ear loop can exit with the polygon
  unfinished and no count check (`enforce.rs:711, 248-255`). The ledger
  already names this silent exit as the amplifier of one real defect (N99).
  There is no conformity postcondition before labeling, so a missing fence
  segment lets a patch flood across an intersection curve: watertight,
  plausible, wrong.
- Output points are rounded independently to f64 with no check for
  collapsed or flipped triangles; yang compensates with tolerance welds.
- Reference parity in CI covers twelve small polyhedra in generic position.
  Real-mesh parity tests are `#[ignore]`d, so the independent oracle for
  Stage 2 never sees curved, dense or chained operands in CI.
- Superlinear scans remain on the production path (`GlobalVerts::intern`
  is a linear search per sub-triangle vertex; K10's named item has landed,
  these have not).

**Direction.** Typed errors at those sites plus an O(E) postcondition
before patch computation; an emission check under exact orientation on the
rounded coordinates; a nightly job that dumps Stage-2 inputs from the
corpus and diffs native against the sidecar.

### 3.11 Code that reads as live and is not — MEDIUM

*Maintainability; remediation K4, K5, K11 (open). Reported.*

- Production env reads: 325 in yang-rs, 71 in kernel-v2, 16 in cherchi-rs —
  412 against 212 in October. About 14 % of yang-rs production source is
  probe or census code, interleaved with mechanisms and shipped in the
  WASM. `docs/kernel_probe_registry.md` omits 111 names. Two switches
  still change results in release (`YANG_S1_SELF_CONTACT`, `…_CHART`), and
  two in cherchi-rs (`CHERCHI_GRAZE_AWARE_RAY`, `CHERCHI_SCE_SHORTCIRCUIT`).
  Mechanisms live in census files (the production d_ε is in
  `deps_census.rs`; the §4.5.1 planner's predicates in `domain_census.rs`),
  so K4 cannot gate by module.
- The retired classify-first order is kept as runtime branches:
  `CLASSIFY_AFTER_UPDATE = true` with about 45–63 production branch sites
  on the other arm, reachable only from a test thread-local. Every Stage-4
  edit maintains two orders.
- Retirement debris: about 1,000 lines of `#[cfg(test)]` functions of
  retired mechanisms inside production files; 44 dead-code allowances in
  yang-rs (27 in October); test-facing wrappers that feed `NaN` bounds
  production never sees, so unit pins of §4.4.1 certify a configuration the
  pipeline does not run.
- Three chart stacks are live in Stage 4, not one.
- Crate and module headers misstate what is wired (`yang-rs/src/lib.rs`
  still describes PR-YR5; `param_surface/mod.rs` says nothing calls it).
  Dead legacy types sit in the contract (`BooleanOptions`, `BooleanError`,
  `BooleanDiagnosticsSummary { perturbation_attempts, recovery_level }`)
  and read as a live tolerance-escalation path.

**Direction.** One `Probes` struct read once per boolean and passed down;
mechanisms moved out of census files, then K4. Delete the `false` arms of
the retired order or freeze them in a test-only module. Delete the dead
contract types before the trait freezes.

### 3.12 Capability is non-local — MEDIUM

*Gate 3. Reported.*

The pre-Stage-1 conformity passes are mutually exclusive: coincident
cylinders run only when planar Stage 0 returned nothing; rim-junction
insertion only when neither ran; P3a sampling only when none of those did
(`boolean.rs:1229-1339`; the comment says overrides "do not compose across
rebuilds yet"). One flush face anywhere turns junction sampling off for
every other pair in the operation, so a case that is CORRECT alone can
ERROR once an unrelated coplanar pair is added. The root is that `BRep` is
topology plus an eagerly built tessellation plus standing override fields
passed through eight rebuild constructors (D2 is one of them dropping a
field).

**Direction.** Split `BRep` (topology) from a Stage-1 plan that every
producer contributes to, with one `tessellate(&topology, &plan)`.

### 3.13 One relocation, written once per curve type — HIGH

*Gates 2, 3.2. Added 2027-01-01 after the owner asked whether
`stage4_relocate_and_correct_inner` is a repair function. Checked by
reading the function's block structure and header comments against
`specs/yang_faithful_cleanup.md` §2b; line shares are approximate; not
every line was read.*

- The function is not the repair blob it was. The cleanup spec describes
  it (then about 5,500 lines) as "eight POST-HOC repair passes that
  relocate first and mend the damage afterwards"; since October the weld
  (N47), the fan-cluster repair (N58), the corner fold-merge, absorb /
  rehome (N113), the doubled-membrane cancellation (N41) and the
  triangle-unzip loop are deleted. It is 4,434 lines now.
- About two-thirds of what is left is one operation — §4.3.2, move an
  intersection point to the closest point where its surfaces meet —
  written once per curve type and per junction combination:
  - about 1,700 lines (`:1441-3143`) sort each intersection vertex into
    one of fourteen maps: `vert_circle`, `vert_ellipse`,
    `vert_cone_ellipse`, `vert_parabola`, `vert_cone_hyperbola`,
    `vert_line`, `vert_line_junction`, `vert_surface_pair`,
    `vert_ell_junction`, `vert_circle_junction`, `vert_pp_planes`,
    `vert_junction`, `vert_pp_circle_junction`, and the torus pair
    `vert_torus` / `vert_partners`;
  - about 1,300 lines (`:3144-4468`) run one relocation loop per map,
    each with its own failure arms, plus a separate Newton path for tori
    "kept SEPARATE from the conic bookkeeping";
  - `stage4_relocate.rs` (3,224 lines) holds the per-type solvers
    (`project_onto_circle`, `project_onto_ellipse_nearest`,
    `project_onto_ellipse_via_cylinder`, `project_onto_cone_section`,
    `pp_line_circle_junction`, `ruling_circle_coplanar_junction`, …) and
    the per-type distance bands that gate them.
- The general operation already exists beside them:
  `relocate_onto_implicit_pair(p, s0, s1)` and
  `relocate_onto_implicit_triple` (`stage4_relocate.rs:319, 453`) take any
  two or three surfaces. Today they serve only the surface-pair map and
  the torus path.
- The enumeration is repeated downstream: §4.5.1's repair re-derives the
  type per vertex (`step_of` → `SectionStep::{Circle, Ellipse, Cone, Line,
  Pair}`, `stage4_correct/s451.rs:897`), and the no-skip audit exists
  because fourteen maps can drop a vertex between them.
- This is the standing rule "never enumerate surface types or curve maps
  inside a general geometric rule" broken at the largest site in the
  crate, and it is finding 3.1 seen from the algorithm's side: a sixth
  surface means a new set of maps, loops, bands and junction pairings
  here, not an implementation of an interface.

**Consequence.** Every F3/F4 item edits several of these loops in step
(the 2026-12-31 item typed an edge after convergence in Stage 3 *and* in
the Stage-4 line arm; the held line-step work reads one of the remaining
distance bands and leaves ten). A mechanism proven on one curve type is
not proven on the others, which is how a band can have a customer on one
map and none on the rest.

**Direction.** One `relocate(point, incident surfaces) → step` over the
surface interface — two surfaces give a curve point, three a corner —
with the step's own certificate (did it leave a face: §4.5.1) in one
place. The closed forms stay as fast paths *behind* that function, each
pinned equal to the general solve within roundoff, not as separate
control flow. The maps reduce to what emission needs: the typed curve and
its parameter, assigned after convergence (which F4 has already started).
Order: census first (for every corpus and sweep relocation, general solve
against the typed one, as a print-only mode in one binary), then one map
at a time, result-neutral by the geometry hash where the two agree and a
named reading where they do not. This is F4's own work order, not a
separate project; it wants the owning Stage-4 state type (3.3) first,
because that is what the fourteen maps are standing in for.

## 4. Suggested order

1. **Now, independent of milestones:** D1–D6. Done for D1, D2, D4 and D6's
   error mapping; D3 waits on an owner ruling (a named dip, P0036) and D5's
   area bound goes to F5b.
2. **Before F5b's next increment** (result-neutral, provable by the
   geometry hash): the owning Stage-4 mesh type (3.3), then the one
   relocation behind the surface interface (3.13); the surface table
   and the edge-representation decision (3.1); the census in the hook and
   on the scoreboard.
3. **Before F6:** the `BooleanOutput` type with producer-side checks (3.4);
   the two-outcome self-intersection gate (3.2).
4. **Non-kernel lanes, in parallel:** structured failure sites and A1
   (3.5); transactional doors and a release door (3.8); containment and
   the wider lint (3.9); the envelope and far-from-origin motions (3.6);
   one corpus run without `strict-validation` (3.7); the cherchi-rs
   postcondition and the nightly parity job (3.10).
5. **Before the trait freezes:** introspection answers as `Result`; the
   ignored tessellation tolerance; units of `revolve_face`'s angle;
   `#[non_exhaustive]` on `KernelError`; the dead contract types.

Items 2 and 3 compete with the one-owner rule for F5a → F2 → F1 (decision
D-2). They are the same owner's work: they change the types F5b and F6 are
about to build on.

## 5. Healthy — preserve

- **Loud ceiling.** Only an empty failure set is adopted; a body with a
  surviving site never ships (`boolean/failures.rs:1737-1752`).
- **Determinism by construction.** Ordered containers dominate (1,402
  `BTree*` lines against 105 `Hash*` in yang-rs); every hash iteration
  found feeds a probe or an ordered set. No violation found in any area.
- **History-free pipeline.** yang-rs's statics are probe counters and its
  thread-locals are reset per boolean; yang-rs has no cargo features, so
  the WASM runs the yang code the assay measures.
- **Exactness in cherchi-rs.** Filtered f64 → interval → rational; no
  epsilon predicate found; recursion depth bounded; the `parallel` feature
  is bit-identical by construction and not enabled in shipped builds;
  generated predicates are guarded byte-for-byte in CI.
- **Stage 4's relocation never skips silently**: every decline goes through
  a stop recorder, closed by a no-skip audit; plan read-only then apply,
  with a stale-plan check; Fig. 12 seating runs on a copy.
- **Provenance is carried, not re-fitted.** Faces are grouped by Stage-1
  provenance; face lineage and pids share one source function.
- **Watertight render edges by bit identity**: samples computed once on the
  lower-id half-edge and reversed for the twin; no weld.
- **Pids refuse rather than invent**; ingest validates before its first
  mutation; queries run in scratch arenas; the mass and measure tiers are
  reported, never silent; one finiteness gate at every adapter door.
- **nurbs-rs and ssi-rs** have no panic sites, typed errors and validated
  constructors.

## 6. Not covered

No tests were read for what they pin. Not read line by line: the bodies of
`recover.rs`, `to_yang.rs`, `developable.rs`, `stage4_tangency.rs`,
`stage4_small_loop.rs`, `stage4_boundary_curve.rs`, `stage0/reloc.rs`,
`rim_chords.rs`, `mesh_build.rs`, `coplanar_overlay.rs`, `gauss_map.rs`,
`stage5_envelope.rs`, the revolve and pipe constructors, `projection/`,
most of `pid.rs`, the indirect predicates beyond their guards, and
`predicate-gen`. About 110 env names were classified by suffix. Seven loops
without an explicit budget were listed and their exits not read
(`coplanar_overlay.rs:953`, `stage4_construct.rs:3506, 3656`,
`stage4_chain_decimate.rs:1154, 1195`, `stage5_topology/construct.rs:323`,
`kernel-v2/src/recover.rs:1817`). Whether D2, D3 and the inferred harms of
3.4 occur on the corpus needs a run.

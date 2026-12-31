# kernel-v2 — CDT triangulation core for render tessellation (sliver root fix)

**Status:** spec (FIP Phase 1). **Change class:** bug fix (modeling-related).
**Crate:** `kernel-v2` (`tessellate.rs`), plus a mechanical re-export in
`yang-rs`. Follow-up of `kv2_patch_render_degeneracy_gate.md` §6b (the
measured sliver root-cause chain) — this is the "dedicated cycle" that spec
scoped out.

## 1. Goal

The render triangulation cores must not MINT sub-f32 slivers from healthy
boundaries. Today both f64 triangulation cores do:

- **Cylinder patch** (`tessellate_cylinder_patch` passes 3–4): greedy exact
  ear-clip keeps a femto-off-collinear corner as a sliver ear; the f64
  `delaunay_flip` cannot reliably remove it (its incircle is plain f64 —
  catastrophically ill-conditioned exactly on slivers); LEPP refinement then
  propagates it into dozens of B2 twins. Measured on F0047-with-canon
  (§6b): 64 degenerate triangles; today the loud render-degeneracy gate
  correctly rejects the face, so the CASE fails loudly instead of building.
  The failing 27-half-edge boundary ring (healthy: min pair 7.2e-3) is
  banked as a fixture (this cycle's instrumentation, 2026-07-02).
- **Planar face** (`tessellate_planar_face`): the same greedy exact
  ear-clip emits a triangle spanning three near-collinear boundary vertices
  (f64 height 5.4e-13 across a ~647-unit gear profile). No refinement
  cascade and NO gate on this path today → ONE silently degenerate render
  triangle. Measured on R0064-with-canon: FaceId(289), a 280-vertex
  all-segment planar gear loop at coordinate scale ~572, banked as a
  fixture. This is §6b item 5's "different tessellation path", now measured.

Both slivers are triangulation-AVOIDABLE (the boundary rings are healthy;
triangulations without f32-degenerate triangles exist — the baseline
ear-clip found one before the femto perturbation). The root fix replaces
the greedy-ear-clip + f64-flip core with **constrained Delaunay
triangulation** (`cherchi_rs::triangulation::cdt_polygon_with_holes`,
spade-backed): CDT is the max-min-angle triangulation of the constrained
point set, so if any triangulation avoids the sliver, CDT avoids it; its
flip decisions use exact predicates (`robust` incircle), not f64.

This unblocks the re-wire decision for the banked world-space vertex
canonicalization (`m8_shared_boundary_identity` §8a): with both minting
paths fixed, F0047/R0064-with-canon should tessellate CORRECTLY rather
than fail (F0047) or silently wreck (R0064).

## 2. Parameters

No new user-facing parameters. Internal: the CDT primitive consumes the
same 2D rings the ear-clip consumed (unrolled (u,h) for the patch;
dominant-axis projection for planar), with hole loops passed NATIVELY
(no bridge corridors — corridor-doubled vertices would be rejected by the
CDT as coincident). `n_seg` / chord tolerance semantics unchanged (LEPP
refinement of the patch is untouched).

## 3. Branch table

| # | Configuration | Behavior |
|---|---|---|
| C1 | Cylinder patch, 0 wrapping loops, no holes | CCW outer ring → CDT → LEPP refinement (unchanged) → emit |
| C2 | Cylinder patch, 0 wrapping loops, hole loops | Holes passed natively to CDT (bridge corridors deleted from this path) |
| C3 | Cylinder patch, 2 wrapping loops (barrel seam) | Seam-cut ring assembly UNCHANGED; cut ring + remaining chains as native holes → CDT |
| C4 | CDT rejects the ring (coincident verts / crossing constraints / zero area) | Loud typed `TessellationFailed` (new reason string), never a fallback |
| P1 | Planar face, no holes | Projected polygon → CDT → emit (winding follows the ring, as today) |
| P2 | Planar face with holes | Native CDT holes (no bridging) |
| P3 | Planar CDT rejects | Loud typed `TessellationFailed` |
| G1 | Planar emitted triangle B2/B3-degenerate at f32 | Loud `TessellationFailed { reason: "planar triangle collapsed at render precision" }` — the cylinder gate's predicate applied to the planar path (the §6 "follow-up sweep" of the gate spec), always-on |
| G0 | (existing) cylinder-patch B2/B3 gate | UNCHANGED — still the loud boundary for input-forced sub-f32 features |

## 4. Invariants

- I1 (root fix): the banked F0047 patch ring and R0064 planar ring
  tessellate successfully with ZERO f32-degenerate triangles (B2+B3 = 0
  under the gate predicate) and a watertight per-face triangulation
  (every boundary edge exactly once, interior edges exactly twice, in the
  local index space).
- I2 (conformality): the CDT stage adds no Steiner points and does not
  split constraint edges — the boundary vertex set in = vertex set out.
  Patch LEPP splits keep the existing chord-safe kind rules (untouched).
- I3 (exact partition): triangle areas sum exactly (rationally) to the
  polygon-with-holes area — CDT without Steiner points is an exact
  partition, same as ear-clip; the existing KV3 area/volume oracles keep
  passing unchanged.
- I4 (winding): emitted triangle winding follows the ring (planar normals
  ≡ face Newell normal; patch fold tripwire unchanged).
- I5 (determinism): byte-identical output for identical input (the CDT
  primitive canonicalizes its output; ring assembly order unchanged).
- I6 (input-forced degeneracy stays loud): a boundary carrying a genuine
  sub-f32 feature still fails the gates loudly — the existing cylinder
  gate suite must pass unchanged, and the new planar gate gets the
  equivalent twin-vertex RED case.
- I7 (regression gates): rewrite + fast tiers green; full assay category
  counts unchanged with 0 WRONG (quiet box; 30s-cap flips long-cap
  verified per the M8 campaign protocol).

## 5. Oracles

- Unit RED (root fix, cylinder): the banked 27-half-edge F0047 FaceId(17)
  ring (EllipseArc + Line curves, oblique axis, n_seg=71) — today fails
  with the render-degeneracy gate; after the fix must return `Ok` with
  B2+B3 = 0 and a closed local boundary (edge-pairing scan).
- Unit RED (root fix, planar): the banked 280-vertex R0064 FaceId(289)
  gear loop — today `Ok` with exactly one f32-zero-cross triangle
  (silent); after the fix must return `Ok` with zero.
- Unit RED (planar gate G1): a planar loop with two vertices spaced below
  f32 resolution at its coordinate magnitude (the planar analogue of
  `build_cylinder_patch(true)`) — today tessellates silently degenerate;
  after: loud typed failure.
- Unit guards: every existing tessellation test (kv5b patch fixtures,
  the cylinder gate suite incl. its adversary block, planar/KV3 suites,
  torus patch) passes unchanged.
- E2E: full assay per I7. The with-canon configurations of F0047/R0064
  are re-measured in the Phase-4 re-wire experiment (separate increment,
  decision recorded in `m8_shared_boundary_identity` §8a).

## 6. Failure modes

- A ring the CDT cannot triangulate (self-intersecting projection,
  coincident vertices — e.g. loops touching at a vertex, previously
  silently tolerated by bridging): loud typed `TessellationFailed`. If the
  full assay shows a population of such cases, the increment stops and the
  population is recorded (P10) — no silent fallback to ear-clip.
- Hole/exterior classification in the CDT primitive is f64 centroid
  parity: a pathologically slit-thin region could misclassify and DROP
  triangles (a slit). Residual risk documented; gated corpus-wide by the
  assay watertightness/volume oracles, and locally by the fixture
  edge-pairing scans. (The refined variant's flood-fill emit exists in the
  primitive if this ever fires — not wired in this cycle.)
- Input-forced sub-f32 boundaries: unchanged loud gates (G0 existing, G1
  new).
- Dead code after the swap (`bridge_hole`, `ear_clip`, `delaunay_flip` if
  no callers remain): deleted in the same increment as their last caller,
  with their test coverage retargeted at the new core where the property
  still applies (tests are permanent; property-level, not
  implementation-level).

## 6a. GREEN-phase finding (2026-07-03, Manager adjudication): KV9-F3 seam femto-twin

The new G1 planar gate unmasked a pre-existing B-Rep OUTPUT defect: the
parallel cyl×cyl secant subtract (kv9 fixture r1=0.30, r2=0.22, d=0.35)
emits a cap loop with TWO adjacent vertices at the tool cylinder's seam
point — (0.13, 0) exact and (0.13, 5.38844591624835605e-18) — bridged by a
degenerate 5.4e-18 Arc edge (measured, `KV2_G1_DUMP`). Any triangulation of
that forced boundary edge is f32-degenerate; the old ungated path emitted
it silently, the gate now rejects it loudly (correct per I6/P9). The two
kv9 unit tests are quarantined `#[ignore = "KV9-F3 …"]`; the fix is
output-side vertex identity (the `m8_shared_boundary_identity` follow-up
class), NOT a gate exception.

Corpus spot-check vs the pre-cycle baseline (same box): F0041/F0045/F0058
fail identically at baseline (pre-existing walls), F0043 passes both,
**F0042 improved** (baseline Errored "no active features with solids" →
Passed 9 oracles under the CDT core). No corpus regression in the class;
the Phase-4 full-assay per-case diff is the binding gate.

## 6b. Phase-4 assay findings (2026-07-03, measured) — AMENDMENT: three follow-up mechanisms

The full-assay per-case diff vs the pre-cycle baseline (same box; TIMEOUT
34↔34 identical = environment, not a slowdown) measured 13 regressions and
1 improvement (F0042 ERROR→CORRECT), in exactly three classes:

- **Boundary-chord slivers** (F0016/18/19/24/25/48/49, R0041, F0046
  CORRECT→WRONG; R0040/R0084 CORRECT→ERROR via the G0 gate): boolean-output
  rings carry near-collinear boundary runs (subdivided arrangement edges);
  Delaunay prefers the on-line chord diagonal, minting a triangle flatter
  than the render weld grid (`max_abs·TAU_TESS_GRID_FACTOR`, the
  waffle-types constant the watertight oracle welds at — ~100× coarser than
  f32 ulp, so the bitwise gates cannot see the F0016 class). The old
  ear-clip tiled the same wedges with off-line thin triangles by accident.
- **Parity slitting** (F0047 CORRECT→WRONG, 95 boundary-unpaired): the §6
  documented residual risk fired — `cdt_polygon_with_holes`'s f64
  centroid-parity interior classification drops interior triangles on the
  barrel cut ring's near-collinear runs.
- **Pinch rings** (F0055 CORRECT→ERROR): a weakly-simple ring visiting one
  geometric point twice (two arena vertices, bitwise-identical positions —
  tangent contact; measured pool[11]≡pool[16]=(0,−1500)) → spade
  `DuplicateVertex`. Ear-clip tolerated weakly-simple rings.

Mechanisms (round 2; each is a branch-table extension):

| # | Configuration | Behavior |
|---|---|---|
| M1 | Post-CDT triangle flatter than the weld grid whose long edge is an interior diagonal with a flippable neighbor (exact-orient2d-valid flip that reduces the grid-degenerate count) | Flip, deterministic order, budgeted fixpoint — BOTH cores, before LEPP (patch) / before emit (planar) |
| M1b | Grid-degenerate triangle with no valid reducing flip (input-forced) | Emitted as today (silent, baseline behavior); the bitwise G0/G1 gates remain the loud floor |
| M2 | Interior/exterior classification of the boundary-only CDT | Flood-fill from the convex hull across non-constraint edges (the `_refined` §6a mechanism) in a new cherchi-rs boundary-only variant KEEPING the no-Steiner guard; both kernel-v2 cores switch to it. Hole classification unchanged (centroid) |
| M3 | Ring with two indices at bitwise-identical 2D positions, non-consecutive (pinch) | Split the weakly-simple ring at the pinch into two sub-rings, recurse (budgeted); each sub-ring must be exactly CCW (shoelace) else loud `TessellationFailed`. Consecutive duplicates stay loud (zero-length edge) |

The M1 predicate uses the SAME shared constants as the oracle
(`TAU_TESS_GRID_FACTOR`/`_MIN` from `waffle_types::kernel::units`,
solid-wide max |coord|), heights computed on the 3D positions — no new
tolerance is invented (A3.3 single ownership).

**M3 amendment (2026-07-03, measured after round-2 GREEN):** F0055's pinch
ring is a KEYHOLE — the split yields one CCW sub-ring (the square) and one
CW sub-ring (a tangent disc-lobe, i.e. a HOLE touching the outer boundary
at the pinch; verified from the banked pool walk). Round-2's both-CCW rule
correctly rejected it loudly ("pinch sub-ring is not CCW"); the complete
dispatch is:

| # | Sub-ring orientations after a pinch split | Behavior |
|---|---|---|
| M3a | CCW + CCW | Two material lobes: CDT each separately (round-2 behavior) |
| M3b | CCW + CW | Keyhole: outer = the CCW sub-ring, hole = the CW sub-ring; CDT via the flood-fill variant with SHARED-VERTEX WELDING (below). Triangulated area = outer − hole |
| M3c | CW + CW | Invalid winding → loud `TessellationFailed` (unchanged reason) |

Shared-vertex welding (cherchi-rs, flood-fill variant ONLY): coincident
caller positions weld to one spade handle instead of `DuplicateVertex`; a
constraint whose endpoints weld to the same handle (consecutive
duplicates) stays `DegenerateInput` (the loud guard); the no-Steiner guard
counts DISTINCT welded handles. Rationale: a tangent hole shares exactly
one geometric point with the outer ring; spade supports meeting-at-a-vertex
constraints, and hole exclusion stays centroid-parity per hole (the
flood-fill cannot see into a constraint-enclosed lobe). The plain
`cdt_polygon_with_holes` keeps its strict `DuplicateVertex` contract
(yang-rs Stage-1 unchanged).

Round-2 oracles: banked F0016 FaceId(61) 6-vertex ring (planar, M1) → zero
grid-degenerate triangles; banked F0055 FaceId(9) 96-vertex pinch ring
(M3) → tessellates, exact partition, both sub-rings emitted; cherchi-rs
primitive test for M2 (a ring whose centroid parity misclassifies —
flood-fill keeps all interior faces, watertight edge pairing); E2E = the
full-assay diff returns to baseline-or-better: the 13 regressions clear,
F0042 improvement retained, and the round-1 RED suite (F0047/R0064 rings,
G1 twin) stays green.

## 6c. Phase-4 close-out (2026-07-03, round-3 HEAD 7587d6f0)

Full assay on a quiet box, per-case diff vs the pre-cycle baseline:
**exactly one difference — F0042 ERROR→SUPPORTED_CORRECT** (improvement).
82 CORRECT / 0 WRONG / TIMEOUT 34↔34 identical. All 13 round-1 regressions
cleared by M1 (8f6f44af), M2 (ae9401ae), M3a (22022297), M3b
(98f5b109 + 7587d6f0). I7 satisfied. The KV9-F3 quarantine (two kv9 unit
tests, output seam femto-twin) remains open as an m8_shared_boundary_identity
§8b target — it is an upstream output-identity defect, not a CDT-core issue.

### 6c-i. Adversary correction to the M1 attribution (682bbd51)

Measured: the M1 flip pass fires ZERO times on the banked F0016/R0040
rings — that regression class was cleared by the M2 flood-fill variant
swap, not by M1 (spec §6b's attribution was wrong; recorded here rather
than rewritten — P10 honesty). M1's reachable arm is COCIRCULAR DELAUNAY
TIES (4+ concyclic points, spade tie-breaks onto the flat chord — a
plausible standing hazard for circular-rim cap projections), now pinned by
`killer_m1_flip_concyclic_tie` (neuter-verified RED once, by the
adversary) plus a 2000-polygon winding/manifoldness sweep. The flip-pass
budget error is unreachable (each accepted flip strictly reduces the
global grid-degenerate count) — defensive only. Residual E2E-only risk:
per-face vs mesh-wide max_abs in the grid predicate (100× headroom
argument); the full-assay diff remains its binding gate.

## 6d. M3d — the SLIT (2026-09-17, C0056)

| # | Ring shape | Behavior |
|---|---|---|
| M3d | A pinch split whose sub-ring has exactly TWO vertices (`p → q → p'`, `p` and `p'` bitwise-identical in 2D) — a zero-width SPUR into the face interior | Peel it: keep the twin copy in the ring, record `[p', q]` as an interior constraint, recurse (a longer spur peels one segment per level — its tip is always a two-vertex sub-ring). The leaf CDT is `cherchi_rs::cdt_polygon_with_holes_floodfill_constrained` (M2 flood-fill + M3b welding + interior constraint edges; empty constraints ⇒ byte-identical to the plain variant). A spur is an edge of the result on BOTH sides and its tip a vertex; no zero-area triangle is emitted. Under M3a each slit follows the sub-ring holding its anchor; a slit anchored on an M3b hole lobe is out of scope → loud |

Why a spur exists: a solid whose surface is tangent to another sheet along a
LINE (C0056's outer wall, touched by its blind hole's wall along one
generator) carries that line as a spur of the containing face's loop — the
honest Mäntylä form yang emits (two twin edge pairs, the line's top as two
per-sheet vertices), which kernel-v2's manifold validator accepts. The
neighbouring sheet carries the same line as a SEAM.

Two companions in `developable.rs`:

- **pass 1.5** canonicalizes same-position copies across chains; a match
  within ONE chain a whole window apart (`k ≠ 0`) is a seam duplicate (the
  hole wall's loop: top circle, down the line, bottom circle, up the line —
  the seam vertex visited on both sides of the cut) and is skipped, not
  merged. The former path merged it and then walled the loop's second
  duplicate as "pinched loop spans inconsistent seam windows".
- **`SPUR_FACET_FRACTION = 0.5`**: triangles with a corner on a spur node
  refine to half the facet width. Two inscribed renders of internally tangent
  cylinders cross next to the tangent line unless the spur owner's first
  chord is shorter than the neighbour's (a chord at angular step φ lies
  `s·φ/2` below the shared tangent plane at tangent distance `s`, on any
  radius; the per-face relative sagitta gives both the same step). Measured
  before the rule: `SelfIntersectingBooleanOutput`, four ~1e-4 penetrations —
  crossings of the render, not the B-Rep. Not a band: an unresolved crossing
  still trips the loud gate (thin walls, `r ≳ 0.9 R`, remain a STOP).

Oracles: `m3d_slit_ring_tessellates_with_the_spur_as_a_constrained_edge`,
`m3d_two_vertex_subring_is_a_slit_and_emits_no_degenerate_triangle` (the
former "stays loud" guard, rewritten — the loud contract now lives on the
consecutive-duplicate guard and on `DegenerateInput` for a constraint whose
endpoints weld), cherchi-rs
`floodfill_constrained_keeps_the_interior_and_the_constraint_edge`.

## 6e. M1c — the flip pass never mints a gate-refused triangle (2026-09-22, R0085)

| # | Configuration | Behavior |
|---|---|---|
| M1c | A candidate M1 flip whose replacement pair contains a refused triangle: `f32_render_degenerate`, or lower than 4 f32 ulps of the face's coordinate scale (§6h: the emit gates' SUB-RESOLUTION rule without its area clause) | REFUSED. Acceptance is the lexicographic severity pair `(refused count, below-grid count)` over the two triangles, which must strictly decrease; each accepted flip lowers the global pair, so the fixpoint still terminates |

**Measured mechanism (R0085 op 3, cone face 1761, chart dumped with
`KV2_SUBRES_DUMP` and replayed through `cdt_polygon_with_holes_floodfill`
offline — `tests/subres_dump_replay.rs`).** The face's outer loop carries a
plane∩cone GENERATOR the arrangement split 69 times (consecutive vertices
2.6e-6 … 1.1e-2 apart, chart azimuth `u = ±1e-16` — collinear up to
rounding) fanned by the raw CDT from one apex beside the run's end
(`(0,1,71) (1,2,71) (2,3,71) (3,4,71) …`, a legal Delaunay fan; the chart is
67× anisotropic on this 89.15° cone, so the fans are fat in 2D and 6e-6
high in 3D against a 1.9e-5 weld grid). The M1 objective — the below-grid
COUNT — accepted `(2,3,71)+(3,4,71) → (2,3,4)+(2,4,71)`: two flat-but-legal
fans for one above-grid triangle plus the EAR over three consecutive
collinear vertices (height 1.3e-8, area 1.5e-13, render sub-resolution),
"2 → 1". The developable emit gate then refused the face:
`patch triangle below render resolution` — the R0085 STOP the 2026-09-18
ledger row attributed to "surface-pair samples bunched at a near-tangential
crossing". That reading was a MISATTRIBUTION: the offending triple lies on
the LineSegment run, every edge has `n_samples = 0`, and the raw CDT has no
such ear. The pair-curve density is a real (separate) defect — owned by the
yang-rs Stage-5 chain decimation of the same date.

Pin: `cdt_core_m1c_tests::m1c_flip_never_mints_a_subresolution_ear` — the
planar analogue (an isotropic chart cannot reproduce the anisotropic fans,
so the fixture is a thin strip whose every apex is flat: a six-vertex run
at 4.4e-4 with alternate two-ulp outward bulges, apices 2e-3 aside over a
0.069 reach), certified RED on the count objective (the flip minted the
ear; the planar G1 gate refused the face) and GREEN on the pair;
`m1c_keeps_the_concyclic_tie_flip` re-asserts the §6c-i killer's premise
(a below-grid, NOT sub-resolution tie still flips: `(0,1) → (0,0)`).

Dev probes added: `KV2_SUBRES_PROBE` (the refused triangle's corners with
pool/split provenance, then the face's boundary loops edge by edge: curve
kind, twin face and surface, vertex valence, length, interior sample count,
tightest consecutive spacing) and `KV2_SUBRES_DUMP=<path>` (the chart
polygon, holes and CDT triangles for offline replay).

## 6f. P0008 — the planar-neighbor chord criterion (2026-09-30, prospector seed 1 index 19)

**Finding.** The developable patch (`tessellate/developable.rs`) refines its
boundary-only CDT by two criteria — the chord bound in Δu and the
orientation-faithful lift (KV9-F2b). Neither sees this: a boundary curve
that is a PLANAR section of the surface (an `EllipseArc` / `HyperbolaArc`
/ an oblique `Arc` against a planar neighbor) is locally convex in the
chart, so the ear clip emits triangles over three consecutive samples of
it and, one level up, interior diagonals between two of its samples. Three
points of a planar curve span a triangle IN that curve's plane; two span a
segment in it. Such a triangle has zero lift off the NEIGHBOR (it renders
the neighbor's sheet, not this surface) and coincides with the neighbor's
own ear over the same samples — P0008: six render edges with FOUR
incident triangles, a 0.085-rad cone's ellipse-arc ears ≡ a gear flank's
ears; with the ears split, one chord survived as an interior diagonal of
BOTH faces. The watertight oracle sees it only when the neighbor's CDT
happens to clip the same ear (rounding-dependent); otherwise the overlap
is silent. yang Stage 1's own CDT does the same (P0009,
`yang_stage1_curved_holed_patch.md` Slice H).

**Rule (combinatorial; no constant, no band).** Every boundary node
carries the planar face(s) across the half-edge(s) it lies on (`node_nbr`:
loop origins two, interior samples one; a boundary sub-edge split inherits
the tags common to its ends; interior splits none). The THIRD refinement
criterion, `coplanar_edge`: an `Interior`-kind chart edge whose two ends
share a tag. It is split at its chart midpoint lifted onto the surface —
directly, with no LEPP walk, because only an interior split lifts the edge
(a `Chord`/`ArcSample` split lerps on the 3D chord and stays in the
plane). Both incident triangles split (conforming). The minted node is
untagged, so the criterion fires once per such edge and terminates; the
chord and fold criteria are evaluated first and unchanged.

**Visible-lift gate (R0085, same day).** The split earns its keep only when
the on-surface midpoint clears the chord's own 3D midpoint by more than the
render height floor (`render_height_floor`, the emit gate's f32-ulp floor —
no new constant). The first corpus run STOPped R0085 op 3 at face 1764
"patch triangle below render resolution": the flagged chord ran along the
seam generator u = 0 of a near-flat cone (three nodes on one straight
surface line), so its lift was zero and the split minted the collinear
needle the emit gate rejects. A chord that lies ON the surface overlaps
the neighbor by less than render resolution already; it stays, and the
emit gate remains the loud check.

**Why not a triangle rule.** "All three corners tagged" is the ear; the
surviving chord a–b (cone [a,y,b] + [z,a,b] against plane [b,x,a] +
[P,b,a]) has an untagged apex on each side and is still a segment of the
neighbor's plane inside the neighbor's face. The edge rule subsumes the
triangle rule (an all-tagged triangle has three tagged edges).

**Non-cases.** A boundary sub-edge between two tagged nodes IS the shared
boundary (kept). A chord whose ends lie on two DIFFERENT planes (a flank
corner) is a legitimate diagonal. A cylinder's rim circle is straight in
the chart — no ear, no chord. Two branches of one hyperbola bound a cone
face from the same plane, and a chord between the branches lies in the
plane between them — inside the cone, outside the plane's kept region — and
is split anyway (harmless: one extra on-surface node).

**Pins.** `tests/p0008_coplanar_neighbor_edge.rs` — the exact P0008
document through the `Kernel` trait (square boss, 300° pentagon revolve,
symmetric 10-tooth gear on a 7.6°-tilted plane); no exact-bit render edge
used by more than two triangles (RED before the criterion, mutation-checked;
GREEN with it). Corpus smoke pin `P0008 → SupportedCorrect`. Torus and
sphere patches (`surfaces/`) are outside this criterion — their planar
sections are quartic / chart-curved and have shown no double cover; a
count-4 residue there is its own finding.

**Generalized to ANY neighbor — 2026-10-11 (P0034, prospector seed 3
index 71).** The tag was the twin face only when that twin was PLANAR;
the planarity was the first customer's reason the chord lies in the
neighbor's sheet, not the criterion's. P0034's cylinder × cylinder pair
edge meets its twin at an 8.6° dihedral near a near-tangent pinch (the
solid is a wedge 1.7e-7 thick there, below the render sagitta), and both
faces ear-clip the same concave dip of the shared curve with the SAME two
diagonals over the SAME twin-canonical samples: a triangle with all three
corners on the shared curve is the same flat triangle whichever surface
claims it, so the render carried two coincident opposite triangles and
two edges with four incident triangles (`ASSAY_WATERTIGHT_PROBE`, after
the yang-rs Case-V pinch guard had made the curve topology right — spec
`yang_172_case_iii_graze_guard.md` §3). `twin_face` now tags every
boundary node with its twin face whatever the surface (a seam's twin,
this face, carries none); the visible-lift gate is unchanged and is what
makes the two faces' splits DISTINCT — each lifts the chord midpoint onto
its OWN surface, 3e-8 apart here, above the oracle grid and the f32
floor. One extra on-surface node per such diagonal on curved-neighbor
boundaries; the corpus run is the cost verdict. Pin:
`tests/p0034_pinch_wedge_render.rs` (P0034's four operations through the
`Kernel` trait; render edges used by at most two triangles).

## 6g. P0035 — a seam bridge clears the boundary by render resolution (2026-10-12, prospector seed 3 index 90)

**Finding.** A barrel segment (branch C3 — two opposite-winding
axis-wrapping loops) is cut open along a seam bridge pair anchored at a
node of the +wrap loop, and the anchor search takes the FIRST node whose
two bridges no boundary edge blocks (`exact2d::bridge_blocked_by`: proper
crossing, a foreign endpoint on the bridge, a bridge endpoint inside an
edge, full coincidence). P0035 is a circular boss standing through a thin
diamond slab: the slab's −Y tip EDGE pierces the boss wall (a triangular
window, 1.7e-4 tall, the face's second hole) and the slab's +X cap meets
the wall along one GENERATOR. The union's cylinder face is a barrel whose
outer loop happened to START at that generator's bottom, so the first
anchor's left bridge ran from the top rim straight down the generator's
supporting line, and the boundary generator ran back up it to its top
vertex — one line in 3D, two edges in the chart kept apart only by the
generator top's accumulated-u roundoff: `u` is summed edge by edge from
`atan2` deltas, and the top vertex (Stage 4's {cap, flank, cylinder}
corner) differs from the bottom one (the {cap, cylinder cap, cylinder}
corner) in its last bits, giving `u = 5.08e-20` against a
`render_height_floor` of 6.9e-10. The exact crossing predicate cannot see
a corridor open by one ulp: the ring was weakly simple, the CDT tiled the
corridor with ears whose three corners all lie on the same 3D generator
(the generator's two ends and the bridge's LEPP split nodes, measured
`KV2_SUBRES_PROBE`: `p2.x ∈ {0, 2.5e-20, 5.1e-20}`), and the emit gate
STOPped them as "patch triangle collapsed at render precision" (B3: the
f32 cross product is exactly zero) — the app's auto-union failure. Not the
tiny window, which tessellates fine; and not the §6a seam femto-twin,
whose two vertices are a B-Rep output defect — here every vertex is
honest and the CHOICE of cut created the sub-resolution region.

**Rule.** A seam bridge is a cut through the face INTERIOR, and the
corridor it opens must be one the render channel can represent. In the
anchor search, a candidate bridge that passes any boundary node — ring or
hole, at the hole's window image, other than the bridge's own two
endpoints by exact `p2` equality (as `bridge_blocked_by` keys them) —
closer than `render_height_floor` over the face's nodes is rejected like a
crossing one. The floor is the emit gate's own f32-ulp floor (§6e's
visible-lift yardstick), not a new constant; the test is a chart-space
point-to-segment distance. On P0035 the anchor moves one node up, to the
generator's top (`[pass-probe] … seam anchor xi=1 x=node1 y=node131
dpr=-5.082e-20 floor=6.909e-10`), the left bridge leaves the boundary at
the ellipse's angle, the right bridge continues the generator upward with
nothing folded back onto it, and the union renders. Why not canonicalize
the generator's `u` to exactly zero instead: the top rim's bridge partner
carries its OWN accumulated residue (the −wrap chain's `u` is summed
around the whole rim), so an exactly-zero generator still leaves a 1e-19
corridor against the bridge; the clearance belongs to the cut, which is
the only free choice here. Not a band: nothing is accepted that was
refused, no geometry moves, and a face whose EVERY anchor fails stays
loud ("no unblocked seam bridge for the wrapping patch loops").

**Probes.** The bitwise gate now shares `KV2_SUBRES_PROBE` with the
sub-resolution gate (corner provenance, boundary loops edge by edge),
and `KV2_PATCH_PASS_PROBE` prints the accepted seam anchor with both
bridges and the floor.

**Pins.** `tessellate/seam_bridge_clearance_tests.rs`: a hand-built
barrel whose outer loop starts at the bottom of a seam-azimuth generator
with its top `1e-17` rad off the seam (sub-f32 at scale 1) — RED under
the old search (the corridor ear STOPs at the sub-resolution gate), GREEN
with the rule (no f32-degenerate triangle, edge-manifold partition); and
the same barrel with the top 0.3 rad off, where the first anchor is
accepted exactly as before. The assay case's own operands do not
reproduce through `kernel_v2::extrude` + `boolean_op` (the output loop
starts at the generator's TOP there — the configuration is the loop
rotation yang's assembly happens to emit), so the app-level pin is the
`assay_kv2` smoke row. The un-minimized index-90 lineage no longer
raises the auto-union STOP.

## 6h. M1c reads "refused" at the render channel's scale (2026-12-31, R0044 under F5b)

The emit gates' sub-resolution rule is the corpus oracle's: area < 1e-12
AND height < 4 f32 ulps of the coordinates. The area is absolute. On a
body thousands of units across no triangle is under it, so M1c, which
borrowed the rule, never refused a flip there.

**Measured (R0044, scale 4e3, with its cone bands meshed on the §4.1
grid — `specs/yang_f5b_stage1_one_cdt_per_face.md` §5c).** The second
operation's union leaves a plane∩cone hyperbola as 16 arcs where the
landed Stage 1 leaves 2 (a finer cone mesh, more curve samples). Its last
arc, 0.31 long, is sampled 0.063 apart; the body's weld grid is 0.082, so
a fan triangle over one sample step is below the grid. The emitted mesh
held the ear over three consecutive samples — 6.6e-7 high, area 4.1e-8,
where four f32 ulps of the coordinates are about 3e-3 — on both faces of
the edge: the chord under the ear is used by four triangles.
`watertight_mesh`: one non-manifold edge, Euler 1 for 0, a silent WRONG.
No gate reads it: the area is above 1e-12, and the fold tripwire skips a
normal that short.

The flip pass now counts as refused any triangle lower than the height
floor, whatever its area. R0044 on that build is CORRECT with no ear.

**On the landed Stage 1 the rule moves no corpus case** (359C / 0W / 10E
/ 5EE, one digit of R0098's mesh volume). Render triangles lower than
their body's floor, counted over every tessellated body of the corpus:

| | triangles | cases | of them facing against their surface |
|---|---|---|---|
| area clause in M1c | 920 | `F0067` 2, `P0005` 56, `R0003` 75, `R0053` 7, `R0085` 775, `R0098` 5 | 7 (`R0003` 5, `R0085` 2) |
| height alone | 806 | `P0005` 49, `R0003` 40, `R0085` 717 | 0 |

What the 806 are is not read here. The emit gates keep the oracle's
rule: read by height alone they would refuse those three CORRECT cases.

Pin: `cdt_core_m1c_tests::m1c_flip_never_mints_an_ear_below_the_height_floor_at_any_scale`
— §6e's strip at a scale of thousands with bulges of two f32 ulps, RED
with the area clause (two ears minted), GREEN without.

## 7. Research basis

- Constrained Delaunay triangulation and its max-min-angle optimality:
  REFERENCES.md #10 (Lévy 2025, exact-predicate mesh CSG with CDT), #12
  (Barki 2015, regularized booleans on CDT), #11 (Cherchi 2020 §"three-
  phase algorithm" — per-triangle CDT of arrangements; the in-repo
  `cherchi-rs` triangulation module is this cycle's primitive and is
  already the production CDT for yang-rs Stage-1 and the torus UV patch).
- Exact predicates for the Delaunay flip decision: #4 (Shewchuk 1997) —
  spade's `robust` backend implements exactly these; the defect being
  fixed is a plain-f64 incircle making wrong flip decisions precisely on
  near-degenerate slivers.
- LEPP/longest-edge bisection quality preservation from the initial mesh
  (Rivara 1984, cited in-module): unchanged; the fix improves its INITIAL
  mesh from "greedy ear-clip output" to "max-min-angle CDT", which is the
  hypothesis under which Rivara's angle bound is meaningful.
- Ear clipping as a boundary-sliver liability is already project doctrine
  for the exact pipeline (`docs/yang_deviations.md` D1 forbids it in
  yang-rs Stage-1); this cycle aligns kernel-v2's render cores with it.

### 7a. Analytical vs approximate

No SSI involved. The change is confined to the 2D triangulation of
exactly-sampled boundary rings for the RENDER channel; surface geometry,
boundary sampling, and modeling truth are untouched. Method: exact
constraint insertion + exact-predicate Delaunay (spade/robust), f64
coordinates in = f64 coordinates out.

## 8. Architecture note (dependency path)

kernel-v2 must not depend on cherchi-rs directly (crate rule 1). yang-rs
already re-exports cherchi backend types and hosts the torus UV-CDT
consumer; this cycle adds a mechanical re-export
(`pub use cherchi_rs::triangulation::{cdt_polygon_with_holes, CdtError}`)
in yang-rs — same pattern as `NativeBoolean`. The module-doc decision
record in `tessellate.rs` (ear-clip was chosen because "yang-rs does not
re-export the CDT") is superseded and must be updated in the same PR.

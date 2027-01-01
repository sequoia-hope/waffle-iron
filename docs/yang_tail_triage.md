# Yang Compliance Endgame — Failure-Tail Triage Ledger

**Created 2026-07-16 (Phase 1 of the compliance endgame plan — see
`docs/yang_functional_roadmap.md` §0.0).** One row per non-CORRECT assay case
at baseline **240C / 0W** (commit 6d6141ef). Every row names a root cause and a
fix vehicle; rows marked **PROBE** have an unconfirmed root cause and form the
probe work-queue — no machinery may be built against a PROBE row until its
diagnosis is confirmed (the machinery-first detours of #168/#169 Phase B are
the cautionary tale).

**Maintenance:** when a case flips CORRECT, strike its row (do not delete).
When a probe confirms a diagnosis, replace PROBE with CONFIRMED + source.
Re-generate the baseline column only from a committed `results.json`.


## 2026-12-31 (`C0056` moved rigidly: three stops between the emitted B-Rep and its render, and the oracle's reading of a line pinch inside one shell)

A blind hole that touches the wall of the cylinder it is cut in. The B-Rep
of the cut is exact at every rigid motion; the unmoved document has the
line of tangency on an azimuth of the render's sampling grid, and a moved
one does not. Rotation sweep motions 0, 1 and 2 stopped; all four are OK
now (pin `rigid_motion_sweep::a_hole_tangent_to_its_cylinder_moved_rigidly_is_the_unmoved_body`).

- **Motion 0 — the rim of the hole stayed 7,852 one-segment arcs**
  (`TessellationFailed { "ring rejected by CDT" }` on the cap). The rim
  is a circle pinched at the point where it touches the cylinder's rim: an
  OPEN run that leaves one copy of the pinch vertex and arrives at the
  other a whole turn later. `stage5_seam_merge::decide_run` declined an
  open run whose sweep reached 2π; it declines past a turn only. §4.4.2
  restores every boundary curve (`:593-595`). Ledger N81 item 5; matrix
  `4.4-23`. `F0055` motion 3 was the same refusal and now builds, to the
  volume motions 0 and 1 build to (the unmoved `F0055` is an ERROR, so the
  sweep still reads the line as DIFF).
- **Motion 2 — two rims of one face sharing a chord** (the same refusal).
  Two circles that touch at a shared vertex, sampled on one azimuth grid,
  are images of each other about that vertex: the smaller's first vertex
  lies on the larger's first chord. Each circle's grid samples now go into
  the conforming pool of a circle that is not coaxial with it
  (`kernel-v2` `tessellate::sampling::other_circle_grid_samples`); the
  pool's window decides which insert a sample, as it does for vertices.
- **Motion 1 — the wall's first facet off the tangent line deeper than
  the hole's** (`SelfIntersectingBooleanOutput`, one pair). The wall is
  slit along the line and took half a facet width off it, on the reading
  that the hole's wall takes a whole one; off the grid the hole's first
  sample was a fifth of a facet away. The step the tangent sheet takes is
  measured from the first render sample of each edge that ends at the
  slit's ends (`tessellate::developable::tangent_sheet_step`).
- **The oracle.** With the rim inserts the wall's copy of the line is no
  longer subdivided, and the unmoved case's render mesh holds the line as
  ONE edge used four times — the image of the ruling that a line pinch is
  one copy of the line per sheet. `oracle::line_pinch_sheets` read a
  four-use edge as two sheets only for four different faces in two
  components (`F0060`). Here each sheet is one face on both sides of its
  copy (the wall's slit, the hole wall's seam), backed by the B-Rep edge
  that has that face twice, and both sheets are one component: the second
  copy is told apart by a midpoint vertex of its own. `C0056` was CORRECT
  before only because its two copies were subdivided differently. The
  reading needs the owner's sign-off with the other pinch readings.

- **Corpus:** 359C / 0W / 10E / 5EE / 0T, no mover, `C0056` differs in
  detail.
- **Rotation sweep:** 1,386 OK / 95 ERR / 11 DIFF for 1,383 / 99 / 10 over
  1,865 lines: the four movers above and no other; 41 lines of 17 cases
  with another mesh hash.
- **Seed 6:** 190C / 7E / 3T, every candidate the same.
- **Tiers:** rewrite tier passed; CI's always-on harness 759 passed, 0
  failed over 107 binaries.

The same three pieces are what `C0056` on the §4.1 grid reached after its
line loop (F5b spec §5c). What stops it there now is the line loop's
travel budget alone; measured in scratch, a step that leaves its face in
place of the budget holds the corpus and the sweep (no mover; `P0013` and
`P0055` differ in mesh hash) and builds `C0056` on the grid in 10 s.

## 2026-12-31 (F5b item 3 increment 2: cylinder and cone chart faces as the §4.1.1 grid and one triangulation — N61 RESOLVED; a render refusal at the body's scale)

A cylinder or cone face outside the structured families is charted from
its loops, its rectangle split four ways to Theorem A.2's bound, and its
nodes triangulated once with the boundary
(`stage1_tessellate::face_mesh::mesh_face_on_chart`;
`refs/text/yang2025_hybrid_boolean.txt:316-321`, `:404-408`). Ledger N61,
N125; matrix `4.1-10`, `4.1-16`; `specs/yang_f5b_stage1_one_cdt_per_face.md`
§6 item 2.

- **Corpus:** 359C / 0W / 10E / 5EE / 0T (release, 8 jobs, 900 s). No
  category mover, 33 detail strings.
- **Rotation sweep:** 1,383 OK / 99 ERR / 10 DIFF for 1,384 / 98 / 10 over
  1,865 lines, 257 with another mesh hash. One mover, `P0007` motion 3:
  `TessellationFailed { "render triangle collapsed at the body's render
  precision" }` at the union. The refusal is new in kernel-v2 and holds
  on the Stage 1 before this increment as well: that build's render mesh
  already held a triangle under its body's f32 floor, and the sweep reads
  bodies, Euler numbers and volumes, not triangles.
- **Seed 6:** 190C / 7E / 3T for 185C / 12E / 3T, 0 WRONG.
  - Gained: 51 (`no seam wedge`), 105 and 144 (`cone periodic strip not
    yet supported`) — walls of the deleted chart; 78
    (`RefinementExhausted`, `IllegalIntersection`); 102
    (`RelocationCrossedCarrierVertex`); 97 (past the budget).
  - 107: `RefinementExhausted` at 140 s → past the 600 s budget. Loud
    both ways; F3's §4.5.2 loop.
  - 176: CORRECT → ERROR at the render refusal. Without the refusal it
    is WRONG (`no_degenerate_triangles`, 8 of 9,489): a boolean-output
    cylinder face reaching 6.3 mm in a body reaching 16.7 mm holds pairs
    of render nodes 1.3e-8 apart, triangles 7.3e-9 tall, over the face's
    floor (3.0e-9) and under the body's (8.0e-9). The pairs are there on
    the Stage 1 before this increment, 3.6e-8 apart and 2.0e-8 tall. The
    B-Rep is the same either way (exact volume equal to ten digits);
    customer of kernel-v2's render tessellation
    (`specs/kv2_patch_render_degeneracy_gate.md` §6c), not of a Yang
    milestone.

## 2026-12-30 (F5b item 1: d_ε from the model's bounding box — N85 RESOLVED; F0064 a named dip)

`d_ε = 10⁻² · d`, `d` the diagonal of the B-Rep model's AABB
(`refs/text/yang2025_hybrid_boolean.txt:391-395`), is one bound per operand
(`brep_curved_chord_bound` → `BRep::stage1_chord_bound`), read by Stage 1 and
by every Stage 3 / 4 / 6 readback. Ledger N85 and N38, matrix `4.1-18`,
`specs/yang_41_deps_from_bbox.md` §6.

- **Corpus:** 359C / 0W / 10E / 5EE / 0T (release, 8 jobs, 900 s). One
  category mover, 53 detail strings.
- **Rotation sweep:** 1,384 OK / 98 ERR / 10 DIFF for 1,389 / 97 / 6 over
  1,865 lines. No silent mismatch: four of the DIFF lines are `F0064`'s
  motions against a reference that now stops — three build the one body
  they built, the fourth builds it where it stopped on the coplanar wall.
- **Seed 6:** 185C / 12E / 3T for 189C / 9E / 2T, 0 WRONG.

| case | before → after | error | milestone |
|---|---|---|---|
| `F0064` | CORRECT (723 s, at ×64) → ERROR (342 s) | `RefinementExhausted`, `MissedIntersection` ×3 at ×64; first site faces (A, 595) × (B, 6), touch within 2.7e-7 | F3 §4.5.2: the loop's ceiling `FACE_REFINE_MAX` = 64 (N67, unsigned) and local refinement (L3, N62). The bound is 2.56 × coarser, so ×64 is two thirds of a rung short of where the case closed |
| `F0067` motion 1 | OK → ERR | typed `coplanar input face pair` wall | F6 Stage 0 (N25) |
| `P0045` motion 3 | OK → ERR | `NonManifoldMesh faces=[(A, 2)]`, 3 unpaired edges on an operand's own chart face after an earlier op adopted at ×16; then `reassembled output would be non-2-manifold` | F5b item 3 (Stage 1's chart mesh) |
| `R0059` motion 3 | OK → ERR | kernel-v2 `VertexOffSurface { FaceId(20) }` | F6 (N82 / N86): read from the error texts, not instrumented — the Stage-1 check that refused a surface-pair chain override admits it under the wider bound |
| `R0059` motion 0 | ERR → OK | — | gained |
| `R0059` motion 1, `R0085` motion 2 | ERR → ERR, new text | kernel-v2 `VertexOffSurface` where Stage 1 refused the chain override | F6 (N82 / N86) |
| `X00000006-00130` | CORRECT → ERROR | `Stage-1 mesh of one operand self-intersects`, faces 1 and 1 (a torus face, rim count 8 at `d_ε` 17.8); four guard rounds leave the mesh as it was | F5b item 3: the face is rim-sampled and has no bound of its own |
| `X00000006-00102` | CORRECT → ERROR | `Stage-4 relocation region around vertex 168 is invalid: RelocationCrossedCarrierVertex`, no loop rung after it | F3 L2b |
| `X00000006-00007` | CORRECT → ERROR | kernel-v2 `TessellationFailed { FaceId(43), "patch triangulation folded" }` on a cone patch (tan α = 2.70); every boolean of the build ends without a failure | kernel 1.0 gate 3 (kernel-v2's developable render tessellator) |
| `X00000006-00097` | CORRECT (553 s) → TIMEOUT (600 s budget) | none: alone and unbudgeted it builds in 529 s, every mesh oracle passing | cost |

Slower with it: `R0019` 221 → 340 s, `R0085` 260 → 340 s, `R0003` 84 → 164 s,
`R0032` 25 → 54 s; the 24 cases of CI's smoke gate 105 → 136 s in total.

`assay_metamorphic` `P0016` compared the text of two `exact volume
unavailable` errors; both builds lack a closed form on the same face, one
meeting an ellipse arc first and the other a hyperbola arc. It compares the
error's kind.

In the same commit, unwired: `stage4_patch_chart::face_chart` charts a face
from its loops alone (spec `yang_f5b_stage1_one_cdt_per_face.md` §5b).
On the corpus (21,720 curved-face rows, `YANG_S1_FACE_LOOP_CENSUS`) the loops' chart is the triangles' chart on all 21,641 disc, azimuth-band and cap rows, every hole on the period copy its outer loop encloses; torus tube bands (70) and loop-less spheres and tori (9) are refused by name. Nothing meshes a face from it yet.

## 2026-12-30 (gate 3.7: the contact matrix's four lost runs, each to its commit)

Against the 2026-11-26 report four runs of `assay_contact_matrix` went
from CORRECT to a loud ERROR. Bisected over the 15 kernel commits between
`87466f69` and `298fb8f9` (one binary per commit, every case flips once,
each first-bad commit next to a tested good one). None is WRONG. The
readings of *why* below are from the commits' diffs and are not
instrumented.

| run | first bad | error | milestone |
|---|---|---|---|
| `cm_05_cylinder_cylinder_tangentcurve_internal_union` | `5777b0b7` (the §4.3.4 refinement made in Stage 4) | kernel-v2 `TessellationFailed { FaceId(6), "ring rejected by CDT" }` | F6 emission |
| `cm_05_cylinder_cylinder_coincident_overlap_intersect` | `48734fd4` (the cylinder arm of the patch merge deleted, N111) | `RefinementExhausted`, `OffSurfaceVertex` ×14 (×20 since `77d8b91b`) on one cylinder | F6 Stage 0 (N103) |
| `cm_05_cylinder_cylinder_edgeinface_through_intersect` | `77d8b91b` (F1's flip) | `Stage-4 relocation region around vertex 126 is invalid: DegenerateTriangle` | gate 3.7, with F0055 |
| `cm_10_cone_sphere_edgeinface_through_intersect` | `77d8b91b` (F1's flip) | `RefinementExhausted`, `IllegalIntersection` ×4: the §4.4.1 update refuses a patch whose cycles cross | gate 3.7, with F0055 |

- **The tangent hole** is the class the refinement's landing named on
  C0056 under motion 0: a cap whose hole circle touches its outer circle at
  one point. The hole is an intersection curve and is refined; the outer
  circle is an original boundary and keeps its Stage-1 polygon; the two
  chord polygons cross beside the touch and the render triangulation
  refuses the ring. That face 6 is that cap was not checked.
- **The coincident band** is two coaxial cylinders of one radius that
  share their lateral surface over part of their height. The deleted arm
  joined the band's fragments, attributed to A and to B, into one lateral
  face; without it each is a face of its own whose corners lie on the
  operands' flat facets. The corpus and the rotation sweep N111 was
  measured on hold no such pair (its two customers stack on a rim). The
  off-surface distances were not measured.
- **The edge in a face** puts three surfaces on one whole curve (a ruling
  of both cylinders and A's flat; the rim circle of both cones and the
  sphere). Classifying first, only the two kept sheets reached §4.3 there;
  in the paper's order all of them do.
- **Gains, not narrowed:** `cm_04_plane_torus_tangentpoint_saddle_cut` and
  `_union` and `cm_07_cylinder_sphere_tangentcurve_nested_union` became
  CORRECT between `ddd04755` and `3a3c0a73`;
  `cm_06_cylinder_cone_sharededge_through_union` between `77d8b91b` and
  `c6e32ae1`.

## 2026-12-30 (F3, N90: a region that declines goes to refinement on its own)

`:659-667` chooses between §4.5.1 and §4.5.2 "for each erroneous region".
`s451_plan_repairs` discarded every plan of a relocation when one region
declined, and recorded every failure for refinement. It now returns the
declined regions' failures beside the plans; only those are recorded
(ledger N90 amendment, spec `yang_451_optimize_across_boundaries.md` §21).

- **Corpus:** 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical.
  Six relocations have a declined region (P0015 ×3, P0029, P0045, C0065);
  in two of P0015's, four and two regions are planned beside it. P0015's
  natural build records 4 failures for 8 and adopts the same body.
- **Rotation sweep:** 1,865 lines identical; 22 relocations with a
  declined region, ten (P0015's five builds) with 31 regions planned
  beside.
- **Left to L3 (N62):** the answered regions are planned again on the
  next rung, because the refinement rebuilds the meshes.

## Vehicles (see roadmap §0.0 for ordering rationale)

| Vehicle | What it is |
|---|---|
| **P2-M5** | Degree-4 SSI solvers in `ssi-rs` (torus×torus, cyl×cyl lateral) |
| **P3a-#146** | Conformal junction sampling at Stage 1 (RE-SCOPED 2026-07-17 per `docs/yang_junction_research_findings.md` Q4: the near-dup mint is Stage-1 independent sampling near shared junctions; Stage 2/3 arrangement exonerated) |
| **P3b-#137** | Grazing-corner exact junction insert + stitch + local §4.5.2 refinement |
| **P3c** | Curved-seam re-CDT (real micro-scale features; R0072 class) |
| **M8** | Stage-0 coplanar residue (task #130) + rim-projection class (task #144) |
| **#153** | Off-plane planar-face emission wall (3e-8 @ 2m NonPlanarFace) |
| **KV6/scope** | Revolve & profile capability tail |
| **PROBE** | Diagnosis unconfirmed — goes to the probe queue first |

## Reconciliation 2026-09-04 (code review) — the ledger vs the committed results.json

The ledger had drifted from the corpus: 25 rows were still ACTIVE for cases
the committed `results.json` history shows CORRECT (each struck below with
the date and commit of its last flip to `SUPPORTED_CORRECT`), R0007 is
`EXPECTED_ERROR` by its meta, R0040 was ERROR since 2026-08-08 and never
ledgered (added as a PROBE row), and **R0004 was an AUTHORED-INVALID
document** — its generated rectangle crossed its revolve axis, so the
kernel's `RevolveAxisIntersectsProfile` was correct and the ERROR grade was
bookkeeping; the generator's axis-offset rule is fixed (`1.5 · bounding
radius`, pinned by `generated_revolve_axes_clear_their_profiles`), the
document re-authored to it, and the case is CORRECT end-to-end. Canonical
after the reconciliation run (release, 8 jobs, 360 s; wall 577 s, F0085
317.1 s honest): **275C / 0W / 31E / 4EE / 0T** — exactly one row moved
(R0004). The 31 ERROR rows are all ACTIVE rows below; no CORRECT → ERROR
regression since 2026-08-01 is outstanding (checked over every commit of
`results.json`).

## 2026-12-30 (kernel-v2, a WRONG found by the OCCT oracle) — **a cavity was filed under the wrong body: the splitter read containment off boxes; it now reads it off the shells**

Spec `specs/kv2_multishell_boolean_operands.md` Amendment 4; no Yang
mechanism (the ledger does not move). Seed 6 `X00000006-00121`, boolean
steps 9, 10, 15 and 16: the union of a body with a cavity and a disjoint
body. The STEP file wrote `BREP_WITH_VOIDS` on the body that does not
contain the void; OpenCASCADE read three solids. Total volume was right.

- **Cause, read from the code and reproduced.** `shell_body_clusters`
  filed a void with the lump whose conservative box was the smallest that
  held the void's box, and a shell with no cheap box (an edge on a
  hyperbola or a surface-pair curve) was "contained by and containing
  everything": of two such lumps the first took every void. Both lumps of
  the reported union have such edges.
- **The same rule misfiles with honest boxes.** A frame standing round one
  arm of a bar has the smaller box and holds that arm's cavity's box
  (`a_cavity_stays_with_its_bar_when_a_frame_stands_round_it`, RED on the
  old rule with exact volumes).
- **The rule now.** A void belongs to the lump it is inside: its B-Rep
  vertices vote with the winding number of the lump's closed render mesh;
  of several enclosing lumps the one that encloses the least volume is the
  innermost. A box only rules a lump out. Votes that disagree, or a void
  no lump encloses, are `InvalidBooleanOutput` — never a guess.
- **Not a Yang mechanism — no deviation.** The paper ends at the output
  B-Rep's faces and curves (§4.4.2–§4.4.3); sorting its shells into bodies
  is kernel-v2's own step after the pipeline, and its rule is containment.
- **Other rows.** The oracle's report holds no other result with a void
  outside its body (11 kept STEP files with a void, all this case; over
  the 2,000 rows only these four export N solids and read back M).
- **Measured.** The case under the oracle again
  (`ASSAY_CASE=X00000006-00121 … assay_occt_parity single_case`): steps 9,
  10, 15 and 16 AGREE, the other 13 rows as they were. Corpus 360C / 0W /
  9E / 5EE / 0T, `results.json` byte-identical; kernel-v2's
  `disjoint_body_split` 7 passed (two of its three new tests RED on the
  old rule); rewrite tier and always-on harness (107 binaries, 723 passed)
  pass.

## 2026-12-30 (a WRONG ahead of F4: §4.3.3's "only one point left") — **`pm_06_cylinder_cone_cut_s1` returned one body for two; a curve the removals reduce to one point is now read as a point on a small loop and refined; the corpus holds**

Ledger N91's 2026-12-30 amendment (and N29's); spec
`specs/yang_43_tangency_newton.md` §6; matrix row `4.3-18`. Found by the
OCCT parity oracle's first run (kernel 1.0 gate 1.4): the project's own
oracles pass a result that lacks a 743 mm³ sliver body.

- **Anchored before any fix.** My first reading — T6's one-ring capture
  hides a Case III miss — was wrong, and a tracer built on it found
  nothing: the arrangement HOLDS the sliver, as a 15 mm wedge at one corner
  (four lateral × cone intersection points). The mesh dump per Stage-4 tag
  showed 392 triangles after the relocation and 374 before the second
  merge; the same-point census showed the wedge's two rim crossings joined
  at one exact triple point (`same-curve join`, diameter 4e-15); the repair
  census showed two out-and-back removals. The curve of the two faces was
  then one point, and §4.3.3's next sentence (`:540-548`) had no reader.
- **Read from one place.** The curves are listed when the relocation is
  done and read again when the last removal is done
  (`stage4_correct::loop_seed`), so the same-point merge, the removal at
  the model tolerance and the out-and-back removal are all covered, and a
  curve a merge alone reduces (a wedge with no interior point) is too.
- **The face is read at its exact edges.** With the chords of the cap's
  mesh for its rim, the cap × cone arc read as zero at Stage-1 density
  (the whole sliver is inside the sagitta); with the rim's divider it reads
  0.2360 m.
- **The paper's redundancy rule is needed** (`:502-506`). Without it
  `R0050` recorded a loop for a six-point run lying beside a curve the mesh
  holds.
- **Corpus:** 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical.
  Seven reduced curves in four cases: one loop (`R0032`, at a rung with 20
  other failures), one redundant (`R0050`), five with no arc inside their
  faces (`R0099`, `F0060` ×4).
- **Rotation sweep:** 1,865 lines identical.
- **Pair matrix (3 seeds):** 134 CORRECT / 0 WRONG / 1 ERROR. All three
  operations of `pm_06` seed 1 held the same silent wrong (the OCCT
  oracle's per-type areas agree to the digit across them). Cut: two
  bodies. Union: CORRECT with the sliver's faces. Intersect: the lens face
  is built and kernel-v2's render tessellation refuses it
  (`TessellationFailed`, "patch triangulation folded") — its
  lateral × cone edge is eight uneven points of a degree-4 curve (two pairs
  3e-5 m apart, chords of 0.09 m), and the needle triangle between such a
  pair inverts when a boundary chord is split in 3D and its neighbour on
  the surface. **Named dip → F4, §4.3.4 refinement for every curve**: the
  refinement that evens a polyline covers periodic conics only.
  **Corrected by measurement the same day → F6 (§4.4.2 restoration), not
  F4 alone:** with §4.3.4 applied to the open curves (counted, then
  applied, one binary; not landed) the pair's degree-4 curves take 18,274
  points, the build 93 s for 20 s, and the intersect stops at the same
  check on the large cone face (18,685 → 295,809 render triangles). Every
  polyline point of a surface-pair curve is a B-Rep vertex (matrix
  `4.4-23`, N94), so refinement makes the boundary denser, not the edge
  better. The answer is one fitted edge per curve; the refinement comes
  after it.
  **The fold itself, read with a seed probe** (`tessellate/developable.rs`):
  the lens is a fan from one tip, and every diagonal of the fan joins two
  nodes of the same neighbour's boundary, so the P0008 rule splits each at
  its on-surface midpoint. Two B-Rep vertices 1.2e-4 m apart give a
  diagonal that runs 3e-6 m beside a boundary chord; the triangle between
  them stands on edge against the cone (the cone's sagitta over the chord
  is 2e-5 m), the walk splits the boundary chord at its 3D midpoint, and
  that midpoint is 4e-5 m off the surface the diagonal's midpoint is on.
  A curve handed over as one edge is sampled evenly by kernel-v2 itself
  and has no such pair.
- **Seed 6:** 189 CORRECT / 9 ERROR / 2 TIMEOUT, case for case as before.
- **Contact matrix:** 117 CORRECT / 0 WRONG / 27 TIMEOUT / 81 ERROR / 21
  NotSupported / 9 blocked over 255 runs; 19 of 74 cells. It had not been
  run since 2026-11-26, and against that report eight runs changed
  category: `cm_04` plane × torus saddle (union, cut), `cm_06` shared edge
  through (union) and `cm_07` nested tangent curve (union) became CORRECT;
  `cm_05` coincident overlap (intersect), `cm_05` edge in face through
  (intersect), `cm_05` internal tangent curve (union) and `cm_10` edge in
  face through (intersect) became ERROR; 14 errors became timeouts (the
  §4.5.2 ceiling of 2026-12-22). None of the four losses holds a reduced
  curve (`YANG_S433_LONE_POINT_LOG` empty), so they are not this change's:
  **four contact-matrix losses of the last month are unattributed** — the
  matrix is not in any gate that runs per commit.

## 2026-12-30 (F3, N90: one planner) — **the recorded failures take the same region planner as the points that left their face; the cone + plane and torus arms are deleted; no case moves**

Spec §20; ledger N90's third 2026-12-30 amendment. Print-only A/B in one
release build over the 374 cases: the region planner gives the old
planner's survivor and point on all 42 regions it planned (P0005 18,
R0003 11, P0009 5, P0008 4, R0004 3, R0049 1), declines where it declined
(P0015 and P0029 at a boundary point, P0045 with the three points out of
order), and plans Fig. 12 on C0065's two regions; the torus arm planned
nothing anywhere. Switched: corpus 360C / 0W / 9E / 5EE / 0T,
`results.json` byte-identical; 10 seats, 5 declines at the mesh (C0065's
new one refines as before); rotation sweep's 1,865 lines identical. No
tail case is a customer.

## 2026-12-30 (F3, N90: the seating's window) — **the eight declined seatings read from the mesh: four were windows the primitive could form, four a continued point outside S1's face; 10 corpus regions seat, no case moves**

Spec §19; ledger N90's second 2026-12-30 amendment. Dumped before any
change: P0007 and P0037 ×2 have both crossings on crease vertices (to
1e-14); one R0032 region's strip reaches the crease at the chain's end
vertex only; P0045 ×2 and one R0032 region have `p` on S1's surface past
the crease, and one R0032 region has it 1.4 into a face 1.0 wide, past
S1's far edge (its first row a sliver). The first two forms are built,
with S1's part of the window grown along the arc; the rest is a decline
with its own message ("the continued point is outside
the neighbour's triangles"). Corpus 360C / 0W / 9E / 5EE / 0T,
`results.json` byte-identical. Seated: P0037 2 (natural-run failures
6 → 1), P0007 1 (4 → 2), R0032 4 of 6 (22 → 20), P0046 2, P0047 1.
Rotation sweep 1,389 OK / 97 ERR / 6 DIFF, every line identical; 51
regions seat over its builds, 27 decline (C0065 8, P0045 8, R0032 11).
The recorded-failure planner over the corpus: 41 regions planned in 10
cases; declines P0015 ×3 and P0029 (open chain end), C0065 and P0045
(pair not cone + plane). No tail case is a customer.

## 2026-12-30 (F3, N90: Fig. 12 wired) — **a midpoint whose step leaves its face is truncated at the crease, continued on the neighbouring face and seated with its two crossings; 6 corpus regions seat, 8 decline at the mesh, no case moves**

Spec `specs/yang_451_optimize_across_boundaries.md` §18; ledger N90's
2026-12-30 amendment has the table. Corpus 360C / 0W / 9E / 5EE / 0T,
`results.json` identical but P0046's detail. Seated: P0047 (1; its ×2 run
is adopted with 0 failures where the baseline needed ×4), P0046 (2; the
×2 run's failures 3 → 1), R0032 (3 of 6; 6 → 3). Declined by the mesh and
left to §4.5.2: P0037 ×2 and P0007 (a crossing on a crease vertex),
P0045 ×2 and one of R0032's (the window is not a disc), two of R0032's (no
triangulation of a polygon on a cone flank). Rotation sweep 1,389 OK /
97 ERR / 6 DIFF on both builds, 12 lines differing in hash only. No tail
case is a customer: every region here was cleared by §4.5.2 before.

## 2026-12-28 (F3, N90: Fig. 12's population read; nothing landed) — **16 of 17 declined regions are Fig. 12 as drawn: the midpoint continues onto the neighbouring face, q1 and q2 exist, and the mesh curve runs one triangle layer from the crease**

Spec `specs/yang_451_optimize_across_boundaries.md` §17 has the tables
and the seating design. Census at the planner's "midpoint's step leaves
its face" decline (scratch build, tree restored), corpus: P0007 1 region,
P0037 2, P0045 2, P0046 2, P0047 1, P0049 1, R0032 8.

- Continuation on S1 ∩ S_other converges inside both faces in 16; q1 and
  q2 solve distinct in all 17; R0032's one exception has a bound at q1.
- `|q1 q2|` against the bounds' chord: 99 % in P0007, P0037, P0047 —
  nearly the whole region is on the face the mesh curve never touches.
- Mesh: the region's points are on S2 only, one edge from the S2 / S1
  crease chain, two triangles of each operand per polyline edge; q1 and
  q2 fall on one crease edge in 9 of 16.
- Under rotation the same holds for these cases; C0065's regions differ
  (the continued point leaves the other operand's face in half, and two
  cross a crease with no neighbour surface).

P0047's region (k = 1, two planes and a cylinder, one crease edge, dip
1.4e-6 on a 2.6e-5 chord) is the anchor for the first build.

## 2026-12-28 (F3, N90: the first strategy on every surface pair) — **a point that left its face between two converged points is replaced by their midpoint, on any pair; R0026 adopts at natural density; q1/q2 has its first measured population**

Ledger N90 has the full record. Census first (scratch build, tree
restored): every T1 stop and T2 fire of every run, corpus and sweep, read
against `:652-660`.

| corpus, 181 certificate fires in 41 runs of 23 cases | points | cases |
|---|---|---|
| boundary points (§4.5.2's) | 79 | 15 |
| interior, bounded on one pair, midpoint stays | 7 | P0007, P0046, P0057, R0026, R0095 |
| interior, bounded on one pair, midpoint leaves its face (Fig. 12) | 32 | P0037, P0045, P0047, P0049, R0032 |
| interior, bounds on no single pair | 63 | R0019, R0032 |

No exhausted run in the corpus or the sweep names a certificate fire.

Landed: `s451_plan_domain_repairs`, between the §4.5.3 sweep and the
same-point merge. It repairs 29 regions in 7 corpus cases
(P0007 1, P0017 2, P0020 1, P0053 5, R0026 2, R0070 17, R0095 1); only R0026's are in runs that had no other failure.

- **Trap, measured: the same pass ahead of the sweep loses two cases.**
  There the fires include the sweep's own reversed points (P0005 5
  regions, P0020 24); two twin regions were put on one point and both
  cases went to a loud non-manifold ERROR. A fire read before §4.5.3 is
  not yet a failure.
- **R0070's unresolved reversals are strategy-1 regions.** The 17 points
  the sweep leaves in place (removal > 2·d_ε) are interior points outside
  their face between two converged points. Repaired, the natural run's
  illegal intersections go 40 → 4; the T7 records still send it to one
  rung (in the sweep's reference build that rung is 4 where it was 2:
  the natural stop's under-resolution certificate reads the stop the
  repair leaves).
- **A stopped run hides its fires.** R0070, P0053, P0017 and P0020 have
  such regions only in runs that stop later in Stage 4, so the
  end-of-stage certificate never reads them and a census taken there
  misses them.

## 2026-12-23 (F3 L3, measured; nothing landed) — **a local recompute has no outcome customer and would not lower the ceiling's cost: at ×64 the refined region is the mesh**

Ledger N62, `specs/yang_452_cp_region.md` §5. A print-only line per loop
rung (scratch binary, tree restored): region share of faces and triangles,
run time, failures naming no face of the region just refined. Corpus
360C / 0W / 9E / 5EE under the census binary; sweep lines identical to the
recorded sweep (1,389 OK / 97 ERR / 6 DIFF without R0025).

| | in the loop | rungs | loop time | weighted outside the region | failing rungs | failure outside the region |
|---|---|---|---|---|---|---|
| corpus | 61 cases | 170 | 1,368 s | 211 s (15 %) | 88 | 0 |
| moved builds | 270 builds, 76 cases | 636 | 5,573 s | 987 s (18 %) | 359 | 3 (R0046 m3 ×2, P0026 m2) |

By density, corpus: ×2 28 % outside, ×4 15 %, ×8 28 %, ×16 31 %, ×32
0.8 %, ×64 0.1 %. Cost customers: R0019 (78 % outside; Stage 4 on 42,000
triangles per run) and F0067 (62 %; 9–12 s before Stage 2 and 5–6 s in it
per run on a 918-face operand, the natural run's own cost). The three
outside failures follow runs that ended at their first stop (N84).

**Also read, not acted on:** F0067 spends 9–12 s before Stage 2 on 3,800
triangles and P0028, P0029 and P0031 spend 35–77 s per run on meshes of
150 to 9,000 triangles. Neither is the recompute's breadth; neither is
attributed.

## 2026-12-23 (F3, N83 measured; nothing landed) — **the updated mesh is not yet valid enough to trigger on: 68 CORRECT cases adopt a mesh with improper triangle pairs, and none of those meshes is one the §4.4.1 update rebuilt whole**

Ledger N83 has the full record. Scratch census (tree restored):
`detect_improper_contacts` on the Stage-5 mesh of every run, pairs
classified, adopted runs marked, the update census written to the same
file. 366 of 374 cases; F0064 left out, seven stopped by a 14 GB cap in the
pair census (P0005, P0025, P0028, P0029, P0031, P0043, P0056).

| adopted meshes (365 cases) | clean | with improper pairs |
|---|---|---|
| every intersected patch planned without a refusal | 89 | 0 |
| a patch not rebuilt | 288 | 70 |
| no update census printed | 623 | 72 |

Pairs: 1,223,556 inside one face (F0055 1.11 million, C0043 83 thousand),
307,148 between the operands on two different surfaces, 183 between two
faces of one operand, none on a shared surface. Largest between-operand
counts: P0055 89,989, F0060 31,650, R0038 27,491, C0058 26,368, F0056
25,956, F0057 24,538. F0024's two pairs are a vertex of A on an unsplit
edge of B, one ulp off.

**Trap:** two runs of this census ended on an out-of-memory kill while
the task reported success with a third of the cases unrun. The pair census
allocates 16 GB on seven small cases. Cap each job (`ulimit -v`) and count
the outcome lines.

## 2026-12-22 (F3: the loop's ceiling; I2's customers read) — **F0064 converts at ×64 and C0117 under rotation at ×32: both were stopped by the density-16 ceiling and nothing else; R0025's moved builds cost 43 minutes of CPU**

**The ceiling's customers** (ledger N67 amendment, `specs/yang_f3_i2_case_iv_filter.md` §4).
One tree, two binaries (`FACE_REFINE_MAX` 16 and 64, first rung capped at 16
in both), release, 900 s:

| Build | ceiling 16 | ceiling 64 |
|---|---|---|
| F0064 (op 4's auto-union) | `RefinementExhausted`, 252 natural failures, 36 s | adopted at ×64 on A's faces 594–611: one body, χ = 5, exact volume 2.672882161029e-1; 446 s alone (564 s inside the 12-job corpus run) CPU, 3.1 GB |
| F0064 motions 0–2 | bodies = 1, χ = 5, the same exact volume (read DIFF against the failed reference) | identical bodies, now OK |
| F0064 motion 3 | ERR (two bodies, χ 3 and 4) | identical |
| C0117 motions 0–3 | `RefinementExhausted` at ×16 with 160 failures | adopted at ×32, exact volume 6.2825569886e-4 |
| C0107, C0109, P0026 | ERROR, about 0.1 GB | ERROR; 1.4, 1.8, 1.0 GB; 26, 41, 40 s |

Corpus 360C / 0W / 9E / 5EE / 0T: F0064 is the only mover. No actionable ERROR row is
left; F0064's motion 3 is the open build of that case, outside the corpus.

**C0117 is the paper's Case V** (ledger N68, spec §4): its 12 phantom runs
end on converged points of the circle the bore cuts in each cap, and the
bore's lateral outside the boss is one 17,692-triangle patch through that
circle's six gaps. The Case-IV filter would not have built it.

**R0025's four moved builds cost 2,600 s of CPU between them** (80 MB;
the same at either ceiling, all four OK with the same hashes; the unmoved
case takes 18 s in the corpus run). A stack read 75 s into the first is
`boolean::failures::record_missed_intersections` → `shell_contact::contact_pairs`
→ `pieces_cross_point`, more than 20 levels deep: the T6 near-miss check
splitting a piece pair on the revolve cut of the 2.2e3-scale gear. Unread
past that one stack: where the rest of the time goes is not measured. If
it is T6, it is a cost of the detection floor (roadmap F4, N89 item 2),
not of the loop. In a full sweep it holds its worker for the whole run.

**The rotated tail by stop** (ceiling 64; 98 moved builds end in an error,
read from the sweep's own lines). 20 are the five EXPECTED_ERROR cases, 27
the eight loud-by-design rows, 2 are F0055. The other 49:

| Stop | Builds | Cases |
|---|---|---|
| kernel-v2 extrude `NonPlanarFace` (no boolean reached) | 14 | C0038 ×4, C0040 ×3, F0071 ×2, F0072 ×3, F0084, R0081 |
| Stage 0 `coplanar input face pair` | 7 | F0075 ×4, F0027, F0064, F0070 |
| kernel-v2 `TessellationFailed` | 6 | C0056 ×3, R0003 ×3 |
| Stage 1 chain / rim-crossing override | 6 | R0085 ×3, R0059 ×2, C0048 |
| `RefinementExhausted` | 5 | C0010 ×4 (`NonManifoldMesh`), F0072 (`MissedIntersection`) |
| Stage 4 relocation region, `LocalRefinementRequired` | 5 | F0060 ×2, F0094 ×2, R0081 |
| Stage 3 `AmbiguousCurve` | 3 | C0043 ×2, F0060 |
| kernel-v2 `SelfIntersectingBooleanOutput` | 3 | F0094, R0047, R0077 |

**The ten Stage-4 builds' ladders, read** (`YANG_452_PROBE`, ceiling 64).
None is a ceiling customer: every one carries the same failure at every
rung from ×2 to ×64.

| Build | Failure at every rung | Stop site (`YANG_LRR_PROBE`) |
|---|---|---|
| C0010 motions 0–3 | `NonManifoldMesh` ×1–2, the same unpaired edges; every named face is a plane, so a rung changes no mesh | — |
| F0072 motion 0 | `MissedIntersection` ×1 (T6) | — |
| F0060 motions 0, 1 (and 3, which ends `AmbiguousCurve`) | `RelocationDiverged` ×1 | `stage4_correct.rs:3057`, the ellipse no-skip audit: v99 / v102 / v91 / v178 are on an ellipse and on a circle or line, faces (A,2), (B,0), (B,2). The triple-corner block passed them over with 2 distinct surfaces; at the rungs where it counted 3, its Newton diverged |
| F0094 motions 1, 2 | `RelocationDiverged` ×1 (plus T6 and §4.5.4 records at some rungs) | `:2689`: a circle vertex on a plane-pair line whose two planes are parallel (`pp_line` has no line). Faces (A,0), (B,0), (B,2): the two caps. N108, Stage 0 (F6) |
| R0081 motion 1 | `RelocationDiverged` ×1 on v3901 and one `MissedIntersection` (T6, tris 4862×140 within 2.0e-7), both identical at all six rungs | `:3018`, the line∩line residue audit: v3901 is on two Stage-3 lines of different direction and on FOUR distinct surfaces (faces A 4, 170, 171 and B 422, 423). The triple-corner block admits exactly three |

So the first-fire stops roadmap F3 L2b names have three rotated customers,
at three sites, and none is answered by density: F0094 belongs to Stage 0;
F0060 and R0081 are points where the number of distinct surfaces is not
three (two and four). The triple-corner gate counts incidences and admits
three (§4.5.1, Fig. 13's "corner point where more than two surfaces
meet", `:641-643`); the audits that stop these two are per-curve-type.
Read further with the bail probe printing its surfaces (scratch build):

- **R0081 v3901 is an exact four-surface point.** Two planes 1.9° apart
  and two near-flat cones (half-angles 89.15° and 88.95°, opposite axes,
  apexes 9.5e-3 apart); each plane holds a cone's apex, so Stage 3 types
  two generator lines. The lines pass 4.0e-12 from each other, their
  meeting point lies on all four surfaces within 7e-14, and the mesh
  vertex is 9e-13 from it. Nothing has to move: the stop is the audit
  alone. Which operand owns which surface is unread (five faces, four
  surfaces: one surface is carried twice).
  **Answered the same day (N124):** the pre-scan exactness freeze exists
  for exactly this vertex and refused it, because it read the second
  cone's radial residual (2.3e-12 = the distance 4.2e-14 × sec 88.95°)
  against the 1.0e-12 distance band. Reading the distance, motion 1 is OK:
  one body, χ = −4, the unmoved build's exact volume. Its T6 record went
  with the stop.
- **F0060's two surfaces are two r = 0.3 cylinders whose axes meet at a
  right angle** — the pair whose intersection is two ellipses crossing
  where the cylinders are tangent. In the unmoved build v99 and v102 sit
  on one ellipse 0.06 either side of that crossing, are passed over the
  same way and the build is CORRECT. Moved, v99 carries a third surface
  at the natural run and the triple Newton diverges. **Read:** the third
  surface is B's cap plane, and it is tangent to A's cylinder — A's axis
  is parallel to the plane and 0.3 from it, the radius, to 1e-16. That is
  the line contact of N74 (the owner's per-piece ruling of 2026-12-10).
  v99 is on A's cylinder and on the cap plane exactly and 9.2e-3 inside
  B's cylinder: a point of B's rim circle beside the place it touches A.
  There the three surfaces meet tangentially, so the triple system is
  singular and no Newton step exists; the vertex falls through to the
  ellipse audit. A tangential triple point is §4.3's tangency ground
  (`:489-492`), with N74, not a first-fire stop to collect. Why the cap
  plane joins the vertex's incidence only when moved is unread.

## 2026-11-28 (F2 sub-step split: the classes read the intersection loop, N55/N47) — **F0059 under motion 3 and F0055 under motions 0 and 1 convert; the rotated tail has three quiet mismatches**

Corpus 360C / 0W / 9E / 5EE / 0T (one detail string, F0060). Rotation sweep
1,386 OK / 102 ERR / 8 DIFF for 1,383 / 103 / 10: three lines move, none
worse.

**F0059, motion 3** (ERROR → OK). At each point where its two ellipses
cross the build holds one vertex per branch, a few 1e-16 apart, that no
mesh edge joins (spec `yang_f2_fig11b_cdt_input_merge.md` §8.6; loud at
kernel-v2's render gate, "patch triangle collapsed at render precision"). The two branches are one connected run
of intersection edges, so each pair is two points of one loop at one
position — §4.3.3's removal — and one class
(`stage4_fig11b::same_point_classes`; 2 such merges in the build). Its
motions 0, 1 and 2 are unchanged.

**F0055, motions 0 and 1** (quiet mismatch → OK). The builds came out with
Euler characteristic 2 for the unmoved 3. 8 and 5 pairs of intersection
points on one loop that no mesh edge joins are merged in them now, and the
count is the unmoved one. Motions 2 and 3 are loud as before.

Of 1,440 rotated runs of the 360 CORRECT cases, 57 do not reproduce the
unmoved result: 54 loud, 3 quiet (F0094 motions 0 and 3, R0057 motion 0).

## 2026-11-28 (F2 sub-step split: the junction-twin collapse retired, N121) — **F0060 under motion 2 turns from a quiet three bodies for four into a loud ERROR; the rotated tail has five quiet mismatches**

Corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical. Rotation
sweep 1,383 OK / 103 ERR / 10 DIFF: one line moves.

**F0060, motion 2** (the line pinch moved rigidly; read 2026-11-15 below).
Rotated, the pinch does not reach Stage 4 as the chain of four-triangle
edges the unmoved case has: it has two such edges, one with the certificate
and one refused. The Stage-4 entry split used to separate every vertex
whose star is two closed fans as well, made 4 copies there, and the build
came out as three bodies (one cap a whole disc). The entry call now
separates line-pinch vertices only (1 copy), and the §4.5.3 sweep does not
settle: `Stage-4 relocation region around vertex 9 is invalid:
LocalRefinementRequired`, the stop its motions 0 and 1 already report. The
ruled answer for a line pinch is one copy of the line per sheet, four
bodies (kernel 1.0 gate 3.7, 2026-11-26), so the quiet line was a wrong
count. Customer: a line pinch that is not handed over as an exact chain
(gate 3.7, tangency along a curve).


## 2026-11-25 (F2 item 3, measured; nothing landed) — **the sub-τ edge collapse is not the update's to retire: one of its four populations is twins of ONE operand's own mesh, a Stage-1 defect**

Kernel unchanged; corpus 360C / 0W / 9E / 5EE / 0T as before. Ledger N89
item 1 and N55 hold the record; this is the per-case reading.

**Where `collapse_subtauwork_mesh_edges` acts** (`4a8ec737`,
`YANG_REPAIR_CENSUS`): in no corpus build; in 10 of the 1,496 rotated
builds. Every edge it takes is 3e-20 to 2e-13 long.

| build | site | with the pass off | what the edge joins |
|---|---|---|---|
| F0059 motions 0, 1 | Stage 4 | OK → ERROR: `TessellationFailed`, "ring rejected by CDT" on a face loop with two vertices 1e-16 apart | two intersection points: an operand's rim vertex beside the other operand's lying on it, or two arrangement points of one junction. In the mesh at Stage-4 entry |
| F0059 motions 2, 3 | Stage 4 (and Stage 5 on motion 2) | ERROR either way (§4.5.2 exhausted on a crossing patch) | the same, and cylinder × cylinder arrangement points 2e-15 to 1e-14 apart |
| F0055 motion 2 | Stage 4 | ERROR either way, same line | two arrangement points of one plane × cylinder loop, 2.3e-13 apart at scale 4.7e3 |
| P0041 motion 0 | Stage 4 | same line | two arrangement points of one cylinder × plane loop, one of them on the plane's edge |
| C0043 motions 1, 2 | Stage 5 (no Stage 4 runs: the kept mesh has no intersection curve) | OK either way; motion 2's mesh hash differs | A's rim vertex and a vertex of B's cap rim that the Stage-0 overlay left inside A's cap. No output edge holds the pair |
| C0043 motion 3 | Stage 4 | ERROR either way, same line | the same pairs, and A's rim vertex beside B's rim vertex lying on A's lateral |
| R0015 motion 1 | Stage 5 | OK either way, hash differs: the body leaves with an edge 3.1e-20 long | two points of A's rim that the boundary-curve relocation, which runs after the update, brings to one point |

Outside the corpus and its motions:
`yang-rs/tests/stage6_arc_orientation.rs::pocket_operand_reenters_plain_boolean`
(a cylinder minus a channel, then that result minus a sunk tool). Read at
the Stage-2 boundary, every sub-band edge joins two vertices on faces of A
alone: A's lateral and A's caps sample the shared rim an ulp apart, and
the arrangement mints lateral × cap points of A beside them. Without the
pass the build stops as `NonManifoldMesh` on A's own faces at every
density. This is the #194 class the pass was written for, in a test the
corpus, the sweep, seed 6 and the always-on harness do not hold.

**The replacement that was tried.** A merge with the paper's domain (§4.3
`:535-536`, Fig. 11(b) `:562-563`): a vertex joined by an edge to an
intersection point and within the same band merges with it; before the
update, and again after the boundary-curve relocation; the pass deleted at
both sites. Measured on that code: `results.json` byte-identical; 1,864 of
1,870 sweep lines identical — C0043 motion 2 (hash; the rim-to-interior
pair is not merged), F0059 motion 0 (hash), F0059 motions 2 and 3 (ERROR
either way: the natural run now passes the update and the build stops on
`InvalidBooleanOutput`, "twin output edges carry inconsistent ellipse-arc
curves", and on the render tessellator), P0041 motions 0 and 2 (hash; on
motion 2 the merge removes, before validation, the twin that had stopped
the natural run, and the natural run is adopted); seed 6 189C / 0W / 9E /
2T with no verdict or signature moved; always-on harness 105 binaries,
none failing. The rewrite tier stopped on the pocket test: the paper's
domain leaves out two points of one operand's mesh by construction. Backed
out.

**The fold that was tried with it.** Making the N55 merge and the new one
ONE merge (every N55 merge has an intersection point at one end): F0060
becomes a non-manifold body, WRONG (2 unpaired render-mesh edges, χ 6 for
4), and the unmoved bodies of P0005, P0017, P0027, P0040 and P0059 change.
On F0060 the one merge takes two pairs the N55 scan never takes. The order
of index-rewriting merges decides the result at a pinch (ledger N55).

**Where each population goes.** The intersection-point pairs and the rim
pairs: F2's Fig. 11(b) item, as points of the update's CDT input, and the
split of Stage 4 that puts every relocation before the update (N81). The
operand-self twins: F5b (one operand's patches share their boundary
samples). The pass stays until then.

**Seen along the way, not read further.** F0059 moved rigidly fails under
motions 2 and 3 at HEAD (§4.5.2 exhausted on a plane patch whose cycles
cross): an open row of the rotated tail. F0055's four motions are as read
on 2026-11-15.

## 2026-11-24 (F2 item 3) — **`repair_fan_cluster` is deleted: the §4.4.1 update replaces triangles a point merge left lapping over each other**

Corpus 360C / 0W / 9E / 5EE / 0T before and after, `results.json`
byte-identical. Whole-corpus rotation sweep: 1,870 of 1,870 lines
identical, geometry hash included. Prospector seed 6 189C / 0W / 9E / 2T,
every verdict and signature as before; the fold rebuild ran in none of its
200 candidates. No named dip.

**The fold, read where it is made.** P0020 (a cylinder intersected with a
12-tooth gear prism), the run the §4.5.2 loop adopts, with the old pass
switched off and the over-covered edges censused after each Stage-4 pass
(`YANG_NM_EDGE_PROBE=1`): none after relocation; one after the moved×mint
weld, which the §4.5.3 sweep removes; four after
`trim_beyond_corner_phantoms`. The trim merges 152 relocated points into
Stage-1 mints in that run. 16 of the merges carry the point across a
neighbour it shares with the mint, and three edges between two mints end
with four triangles of the cylinder A:2 each, two one way and two the
other (0.012 to 0.068 long; a tooth crease grazes the cylinder there and
crosses it at the two mints). The old pass re-triangulated a cluster
around each such edge before the sweep. Without it the update refused the
cylinder patch (`NotManifold`), the lapping triangles reached the emitted
mesh, and the build stopped at every density to the ceiling
(`NonManifoldMesh`, 3 to 5 over-covered edges).

**The mechanism.** The paper merges the points of the curve and then
triangulates the patch by CDT (`:557-562`); it never holds lapping
triangles. The patch chart now develops a folded patch (an edge covered as
often one way as the other), so the whole-patch CDT replaces the lapping
triangles with the rest. P0020's cylinder patch is one the d(T) budget
refuses whole (N106: 3.8e-2 against 1.9e-3), with or without a fold; its
fold was made by the beyond-corner collapse and went with it (N112,
2026-11-28). The part rebuild that replaced the lapping triangles alone
there (`rebuild_patch_folds`) is deleted (2026-11-29, N2).

**Measured with the old pass switched off** (one release binary, the
corpus unmoved and under four rigid motions): 1,870 of 1,870 sweep lines
identical to the baseline, hash included. The part rebuild ran in P0020
unmoved and under motion 3 (the two builds where the old pass repaired an
adopted run) and in R0050 under motions 1 and 2, on a torus patch in natural runs the
loop discards: rebuilt under motion 2 (517 → 515 triangles), refused under
motion 1 (`patch-boundary-mismatch`: the rebuilt part and the carried
triangles do not close to the patch's boundary; the fold there appears
after the Fig. 11(b) merge, beside four seam edges that each operand
covers twice; not read further). The old pass's
six repairs in P0044 under motion 2 were in a run the loop discards
(iteration 0; iteration 1 is adopted): P0044 builds the same body without
the pass and without the rebuild.

**P0020 moved rigidly is an open tail row.** Under motions 0, 1 and 2 it
stops loudly, before this change and after it: every refined run ends
`ReassemblyStop … s6-boundary-walk-no-start` on gear face B:333, with no
over-covered edge in the run, and the loop reaches its ceiling. Not read
further. It belongs to no milestone yet; the anchoring step is the
boundary walk's input on B:333 under motion 0.

## 2026-11-22, later (F2 item 3) — **the Stage-5 corner merge is deleted: the §4.4.1 update reads a boundary chain the relocation put out of order as Fig. 11(a)**

Corpus 360C / 0W / 9E / 5EE / 0T before and after. One detail string of
`results.json` moved: F0064's message counts 18 unresolved sites for 20.
Whole-corpus rotation sweep: 1,864 of 1,870 lines identical, geometry hash
included; 6 differ in the hash and, in five, the late digits of the
render-mesh volume, with the same verdict, body count, Euler
characteristics and distance to the unmoved body (P0027 under motions 0, 1
and 3, R0050 under 3, R0070 under 0 and 3). Prospector seed 6 189C / 0W /
9E / 2T, every verdict and signature as before. No named dip.

**The site, read at entry to the update.** P0027 under motion 0, fourth
operation: the junction `q` of the crease of A:1 (cylinder) and A:2 (plane)
with operand B is relocated 0.0661 past the crease vertex `p`, on a chain
edge 0.3327 long. Every holder's boundary cycle then walks `q → p → b` on
one line, with `q` inside `(p, b)`. No triangle collapses, so the update's
Fig. 11(a) split map held nothing for it; the Stage-5 pass merged `p` into
`q` afterwards.

**The mechanism.** "We locate the constrained edge containing q (the red
edge) and split it using q" (`:561-562`). The constrained edge that
contains `q` is `(p, b)`; `seed_fig11a_chain_folds` seeds that split, and
the split's hairpin cancel leaves `q → b` in every holder. A plane holder
is rebuilt by the patch CDT. A curved holder the d(T) budget refuses (N106)
takes the local fan re-CDT, written as one whole-patch plan.

**Measured over the corpus unmoved and under four rigid motions (1,870
builds), census lines:** 32 splits seeded (F0064 15, F0067 5, P0027 5,
R0050 1, R0070 6); 16 chain folds whose split a collapsed triangle had
already seeded (F0064 6, F0067 6, R0050 2, R0051 2); 9 fan arms, all
applied (P0027 5, R0070 4). With the update reading the chain, the Stage-5
pass applied in none of the 1,870 builds, and was deleted with its selector
and the construct/merge alternation.

**Five natural runs the loop used to refine are adopted as built.** The
update refused those chains before (`its cycles cross`) and the §4.5.2 loop
answered at density 2: P0027 under motion 0 (one run) and motion 3 (two),
R0050 under motion 3, R0070 under motion 0. R0070 under motion 3 keeps one
`MissedIntersection` of four sites. These are the five sweep lines whose
mesh volume moved. On P0027 every emitted body has the same face loops with
the same areas to four digits. In runs the loop still discards the same
sites go: F0064 under motions 0 and 1 (10 for 8, 13 for 10), F0067 unmoved
(5 for 4).

**F0064, the one moved message.** In its natural run the update refused
five plane patches on z = 0.7339: two because their cycles crossed (two
`IllegalIntersection` sites), three on a boundary mismatch. The chain
reading seeds three splits in that call and all five are rebuilt. The
remaining 18 sites are the ones the run had before; F0064 stays an ERROR.

**Not read.** A curved chain. A chain fold whose inside point the pass did
not relocate: 16 census lines in F0072 under motions 0, 1 and 3, C0043
under motion 3 and R0051 unmoved. F0072's builds are the ones in which T3c
reads 12 straight folds, in runs the loop discards.

## 2026-11-22 (F2 item 3) — **the fold the Stage-5 corner merge hides is now read on the emitted body (T3c, adjacent edges); refinement does not remove it, so the merge stays**

Corpus 360C / 0W / 9E / 5EE / 0T before and after, `results.json`
byte-identical; every line of the whole-corpus rotation sweep identical,
geometry hash included; prospector seed 6 189C / 0W / 9E / 2T, every verdict
as on 2026-11-21. No named dip.

**The body, read.** P0027 under motion 0 without the merge: the fourth
operation's result walks 0.0661 out and back along a straight crease edge
0.3327 long, in both crease faces (A:1, A:2). The sine of the angle between
the two edges is 7.0e-15.

**The reading's quantity, censused before it was a trigger** (print-only):
1,870 builds, 4,396 emitted bodies. About 660,000 loop corners have two
straight edges leaving the vertex within 1e-3 of each other; 46 are at or
below 4e-12, the rest at or above 1e-2.

| the 46 | what | where |
|---|---|---|
| 34 | crack: out and back to one model point, an exact tangential contact | C0056 (5 builds), F0055 (4 motions) |
| 12 | fold, with the merge on | F0072 motions 0, 1, 3, in runs the loop discards |

Below one model band there are also 18 corners with a sub-band edge and a
real angle (P0047, F0069, F0070): a distance band would have fired on them,
the angle does not. No conic corner folds; P0034's 18 `SurfacePair` corners
are off-tangent chords, undecided by N76's own floor.

**With the merge off** the reading finds a fold in eleven builds (F0064
unmoved and motions 0–2, F0067 unmoved, P0027 motions 0, 1, 3, R0050 motion
3, R0070 motions 0, 3). Two are adopted: P0027 motion 0 (the known quiet
difference) and P0027 motion 1, whose final body is nonetheless
bit-identical because a later operation removes the shape — the sweep
compares final bodies and did not show it.

**As a trigger with the merge off** P0027 stops under motions 0 and 1 as
`RefinementExhausted` with two fold sites; every other build is line for
line production. A finer crease gives the junction more vertices to pass,
so §4.5.2 is not the answer and the paper does not say it is: Fig. 11(b)
merges the vertex inside the §4.4.1 update. That is the next step.

**The merge's on-curve arm, retired the same day.** Traced over the six
customers under rotation, the merge applies 113 times: 26 on a crease of one
operand (the straight folds above) and 87 on the intersection curve, one
holder on each operand (R0070 80, F0064 4, R0095 3). The second kind is the
on-curve arm (§I13c), and it is deleted. Its sites are curve vertices that
§4.5.3 left in place and recorded as `ReversalUnresolved`: without the arm
T3c reads 176 conic folds, all in eleven natural runs of those three cases
(R0070 34 / 28 / 32 / 32 / 34 over its five builds, R0095 2 in three, F0064
6 unmoved and 2 under motions 0 and 1), and the fold count equals the
reversal count in ten of the eleven. On F0064 unmoved the coordinates were
read: the fold vertices are the two the reversal step refused to remove
(1.393e-2 and 1.503e-2 against a 2·d_ε bound of 1.086e-2). Every one of
those runs is discarded by the loop, so no body moves: all 1,870 sweep lines
identical, corpus and seed 6 verdict for verdict the same. F0064's message
now counts 20 unresolved sites for 14. The crease arm is what Fig. 11(b)
inside the update has to answer.

**What the rewrite tier showed that the corpus could not.** With the
parameter-order rule read on parabolas and hyperbolas too, 13 tests of six
`yang-rs` files stop (`yr21_*`, `yr22_*`, `yr23_*`). Each drives a
hand-built mock arrangement whose ring of section points is closed by one
more edge typed as the section curve: for an open conic that is a loop of
23 short parabola edges and one long one covering them all, which bounds
nothing. The tests have asserted `Ok` on it since PR-YR22. The reading is
right; the open conics stay unread (a named gap, N83) until those fixtures
close on the cone's base instead.

**Harness trap found on the way.** A one-core `reserve` booking sets
`RUST_TEST_THREADS=1`; libtest then prints `test <name> ... ` before the
test runs, the child's outcome line follows on the same line, and the
prospector driver, which looked for the outcome at the start of a line,
reported a panic. The three drivers that parse a child's outcome line
(assay, prospector, SI5 gate) now find it anywhere in the line.

**Method note.** The first cut of the reading used a distance (the shorter
edge's far end within the model band of the longer edge). The census showed
two populations it mixed: sub-band edges at real angles, and cracks. Print
the quantity over everything before choosing the rule.

## 2026-11-21 (F2 item 3, repair retirement) — **run absorption, group absorption and corner re-homing DELETED (N113); the Stage-5 corner merge has a customer only rotation shows (P0027 motion 0) and stays; the sub-τ collapse fires under rotation**

Corpus 360C / 0W / 9E / 5EE / 0T before and after, the hash file identical
on all 374 cases. No named dip.

**Method.** One release binary carried a census of every repair pass that
changed the mesh (`YANG_REPAIR_CENSUS`) and a temporary off-switch per pass.
It ran the corpus, four rigid motions of every case (the sweep now prints a
geometry hash and keys the census by motion) and prospector seed 6. The
switches were deleted before the commit.

**Where each pass changes the mesh** (cases; builds under rotation are of
1,870 = 374 unmoved + 1,496 moved):

| pass | corpus, unmoved | under rotation | seed 6 (200) |
|---|---|---|---|
| construct pass (seam replacement) | 89 cases | 442 builds, 94 cases | 132 candidates |
| corner fold-merge | F0064, F0067, R0070, R0095 | 17 builds: those four, P0027, R0050 | 00126, 00156, 00168, 00176 |
| corner re-homing | R0003 | R0003, all 5 builds | — |
| run / group absorption | — | — | 00180 |
| `repair_fan_cluster` (N58) | P0020 | 3 builds: P0020, P0044 | 00065, 00070 |
| pinch split | F0058, F0060, P0057, R0050 | 17 builds: those four, P0053 | — |
| sub-τ collapse (N89 item 1) | — | 10 builds: C0043, F0055, F0059, P0041, R0015 | — |

On 2026-11-06 the construct pass fired in 230 corpus cases and the
fold-merge pass in 6 (5 today, R0003 included); the per-patch update takes
most of that work now.

**Each pass switched off on its own customers** (geometry hash against the
same binary with it on):

- **Absorption and re-homing: nothing moves.** R0003 unmoved and under its
  four motions, and seed-6 00180, are bit-identical. Deleted (ledger N113).
  The landed code re-measured: corpus hash file identical, the seven
  fold-merge customer cases identical under rotation (35 builds), the five
  seed-6 customers identical.
- **Corner merge: one rotated body moves.** The unmoved corpus and the
  seed-6 customers are bit-identical. Of 372 cases run under rotation
  (F0085 and R0081 not finished; the merge applies in neither) every build
  is bit-identical except P0027 motion 0, which builds three bodies with the
  unmoved χ and mesh volume and a shape 8.06e-3 of the diagonal off, from the
  fourth operation on, with no error. The merge stays (ledger N2); the pin is
  `rigid_motion_sweep.rs::p0027_moved_rigidly_is_the_unmoved_body`.
- **Pinch split:** F0058, F0060 and P0057 stop with typed errors
  (`NonManifoldVertex`, `BooleanFailed`) without it; R0050 is bit-identical.
- **`repair_fan_cluster`:** P0020 stops with a typed `BooleanFailed`.
- **Sub-τ collapse:** not switched off. Its 0 fires on the corpus were the
  case for retiring it; ten rotated builds use it.

**Rotation baseline, 2026-11-21.** Of 1,440 rotated runs of the 360 CORRECT
cases, 65 do not reproduce the unmoved result: 59 loud and the same six
quiet ones as on 2026-11-15 (F0055 motions 0 and 1, F0060 motion 2, F0094
motions 0 and 3, R0057 motion 0). Seed 6 at a 900 s budget: 189C / 0W / 9E /
2T (187C / 0W / 10E / 3T on 2026-11-06).

**P0027 motion 0, read from one trace** (ledger N2 has the detail): the
body without the merge carries what fits a zero-area spur along a crease of
operand A, 0.066 long. The Boolean concerned runs once with an empty failure
set: its update refuses the cylinder patch holding the overrun crease vertex
on the d(T) budget (N106), which records nothing. No output trigger reads a
spur. Over the corpus the update refuses 1,281 of 16,368 patch updates on
that budget (170 cases) and 349 as crossing cycles (37 cases, recorded as
T3 sites).

**Unread.** Why R0003 no longer needs re-homing. Why one motion in four of
P0027 reaches the refusal, and where the other corner-merge customers sit.

## 2026-11-15 (F0094, F0060, F0055 moved rigidly, read) — **F0094 is a Stage-0 gap: two discs whose rims cross get no §4.5.5 overlay, and the arrangement sees their caps as coplanar only on an axis-aligned plane (N108, an F6 item). F0060 and F0055 are authored exact tangencies; how a pinch is grouped is discontinuous in the input**

No kernel change; the corpus figure does not move. With R0057 (entry
below) all six quiet rotation mismatches are read.

**F0094 (motions 0, 3: two bodies; motions 1, 2: a failed auto-union).**
Two cylinders (r 0.5 and 0.42, centres 0.603 apart) extruded opposite ways
from one sketch plane; their base discs overlap on a lens.
- **Stage 0 finds the pair in both orientations** (`YANG_COPLANAR_PROBE`):
  moved, the two planes are bit-for-bit opposite, gap 0.
- **It builds nothing on it.** `build_disc_disc_containment` handles one disc
  inside the other and two equal discs; for crossing rims it returns `Empty`
  and leaves the lens to "cherchi's coplanar arrangement". The meshes handed
  to the arrangement (`YANG_STAGE0_DUMP_DIR`) are each cylinder's own fans:
  no lens corner, no vertex in common.
- **Unmoved, the plane is z = 0.** Every cap vertex has z = 0 exactly, the
  fans are coplanar in exact arithmetic, and the arrangement returns a
  22-triangle patch on both operands' surfaces (`YANG_KEEP_PROBE`): one body.
- **Moved, the cap vertices are within 1.7e-16 of the plane and not on it.**
  The arrangement splits nothing (96 triangles in, 96 kept), yang returns
  both cylinders whole with an empty failure set, and the engine keeps two
  bodies with the warning `remain disjoint from the tool`.
- **This is the case §4.5.5 opens with** (`:718-731`: discretization "does
  not maintain coplanarity in triangle meshes because of floating-point
  error"; hence the 2D Boolean and "identical meshes … for both models").
  Ledgered **N108** (OPEN); matrix row 4.5.5-07 FAITHFUL → PARTIAL; roadmap
  F6 has the item. The corpus case is CORRECT only in the orientation it
  was authored in.
- **Also seen, not acted on:** Stage 1 gave the same cylinder 13 segments
  unmoved and 12 moved (`[stage1-nseg]`: d_ε 1.5e-2 against 1.86e-2). d_ε is
  1e-2 of the operands' AXIS-ALIGNED bounding-box diagonal (N5), which a
  rotation changes. Every curved case's mesh therefore differs under
  rotation, before any mechanism runs.

**F0060 (motion 2: three bodies for four; the other three motions fail
loudly).** A cylinder r 0.3 along z, z ∈ [−0.3, 0.3], cut by a cylinder
r 0.3 along y: the tool is tangent to both cap planes along a diameter
(tool radius = half the body's length). Unmoved, each cap is two half discs
(0.1414 = π·0.3²/2) and the four lumps are four bodies; moved, one cap is a
whole disc (0.2827) and its two lumps, which meet only along the tangent
line, are one body. Volume 2.5646e-2 in both (the cylinder less the
Steinmetz solid, 0.16965 − 16·0.3³/3).

**F0055 (motions 0, 1: 13 and 11 faces for 8; motions 2, 3 fail loudly).**
A 3000 × 3000 × 2000 box cut from above by a cylinder r 1500 on its axis:
the tool is inscribed in the box, tangent to all four walls along vertical
lines. Unmoved, the top face (9e6 − π·1500² = 1.9314e6) is one face pinched
at four points; moved, it is four faces of 4.8285e5.

**Reading of the two.** Both documents place a cylinder exactly tangent to
planes. At a tangency the count of faces and bodies is discontinuous in the
input: an infinitesimally larger tool splits, a smaller one does not. A
rotation keeps the tangency only to rounding, so either grouping is an
answer to the moved document; the material is the same (exact volumes equal,
`geo` 2.8e-4 and 3.1e-4). Not attached to a milestone. What the sweep shows
that is worth a milestone's attention is the other motions of both cases:
five of eight fail loudly.

## 2026-11-15 (R0057 moved rigidly, read; the sweep probe reads place) — **R0057's moved build is the unmoved solid: every edge lies on the unmoved build's curves to 7e-14. Its torus face is rebuilt without a seam, which the exact-volume chain does not read. None of the 262 sweep verdicts that had only a mesh volume is off by more than 1.2e-3 of its body**

No kernel change; the corpus figure does not move.

**R0057 (motion 0).** A box extruded from a rectangle and a 67° torus
segment revolved from a circle on the same sketch plane; the rectangle lies
inside the circle (corners 0.88 inside a radius of 34.79), so the union is a
face contact on the start disc.
- **Edges.** Each of the moved build's 20 edges, carried back by the inverse
  motion, was read against the curves of the unmoved build's 15 (segments,
  and circles fitted through three of an edge's own samples, residual
  ≤ 1e-13). The 12 box edges coincide; the other 8 are four arcs of each rim
  circle, closing it. Worst distance 7.3e-14. The unmoved build's fifteenth
  edge — the torus seam, an arc of radius 86.97 about the revolve axis — has
  no counterpart.
- **So** V 10 → 16 and E 15 → 20 are six split points on two circles and one
  seam removed; the seven planar faces agree to ten digits; the eighth face
  is the same torus between the same two circles. The meshes stand 2.1e-4
  of the body apart (below), the render band.
- **Why there is no exact volume.** `signed_volume` reads a torus patch as a
  region of the parameter plane; without the seam the face is a band whose
  two loops each wind the tube (`CurvedGeometryMismatch … torus patch loop
  winds around the axis or the tube`). A kernel-v2 measurement gap on an
  output the kernel itself emits; not attached to a milestone.
- **Not read:** what makes motion 0 rebuild the torus face where the unmoved
  build and motions 1–3 carry the operand's own (seam kept). The natural run
  is adopted in both (`YANG_452_PROBE` prints no `[s452]` line). It is the
  only CORRECT case whose exact volume is lost under one of its four
  motions.

**The probe now reads place** (`rigid_motion_sweep.rs`, `geo=`): the moved
render mesh carried back, and the largest distance from a vertex of either
mesh to the other's surface, over the unmoved mesh's bounding-box diagonal.
Whole corpus, four motions a case, verdicts unchanged from this morning's
run (1,375 `OK` / 110 `ERR` / 11 `DIFF`):
- 1,113 `OK` rows with exact volumes agreeing: at most 9.1e-4 (C0104); 694
  of them under 1e-6 (the same triangles).
- 262 `OK` rows that had only a mesh volume, compared at 1e-2 (69 cases):
  at most 1.18e-3 (P0014), the same distribution, no outlier.
- The six quiet mismatches of CORRECT cases — F0055 ×2, F0060, F0094 ×2,
  R0057 — read 2.1e-4 to 3.1e-4: each is the unmoved solid in place, and
  differs in how it is grouped into bodies, faces or vertices.
- **Limit.** The floor is the render chord band: the adapter ignores the
  tolerance it is given and renders every circle at a sagitta of 1e-3 of its
  radius. F0076's wrong build held a 0.649 mm overhang on a body 1.21 m
  across — 5.4e-4, inside that band, though six times that case's own
  9.2e-5; this reading would not have singled it out across the corpus. `OK` now also requires
  `geo ≤ 2e-3`, which moves no verdict today.

## 2026-11-15 (T9 refused a correct build: a hole beside a rounded corner) — **the certificate read a face's side of a curved divider from its mesh vertices; the mesh is its triangles. Corpus and sweep unchanged; the red test-harness board test is green**

The 2026-11-14 change below went in on the rewrite tier, the corpus and the
whole-corpus rigid-motion sweep, and CI's `Rust tests` went red on it:
test-harness `board_shape_kv2`
`board_with_arc_corners_cutouts_keepouts_cw_winding_and_thickness_expr`
(the always-on harness job; neither the rewrite tier nor the push gate runs
test-harness). The build it refused is correct.

- **The site.** A 60 × 40 × 1.6 mm board with 5 mm rounded corners; the
  operation subtracts a mounting hole of r 1.5 mm centred 3 mm in from a
  corner arc's centre on both axes (4.24 mm from it). The hole's circle on
  each cap is typed correctly — cap ∩ hole cylinder.
- **What fired.** `the curve on edge (48,49) leaves A:12 across edge 26 by
  1.221e-3`: A:12 is the cap, edge 26 the corner arc. 21 `CurveLeftDomain`
  sites at the natural run, then 42, 82, 160 and 320 at densities 2 to 16 —
  the samples of the same circle — and the loop ended at its ceiling.
- **Why.** A circle crease on a planar face has the circle's cylinder as its
  divider (`crease_divider_for`). `face_sides` took the side on which every
  mesh vertex of the face lies. The cap's vertices are its boundary's: all
  on or outside the corner's cylinder. The cap covers that cylinder's whole
  disc, and the part of the hole's circle inside it (to 2.26 mm deep) is on
  the cap. Vertices on one side put a face on that side only when that side
  is convex: true of a plane's two sides, false of a cylinder's outside.
- **The change (yang-rs, N107 corrected).** The vertices name the candidate
  side; the face's mesh triangles confirm it. `divider_range_on_triangle`
  gives a divider's least and greatest distance over a whole triangle (a
  plane: its corners; a cylinder: the corners for the greatest, the nearest
  approach to the axis for the least; a cone: declined). A mesh that extends
  to the other side by more than the face's margin has no side; a smaller
  extent (`reach`: a hole's chords dip inside its cylinder by their sagitta)
  is added to the depth a sample must pass. It only withdraws certificates.

**Measured.**
- `board_shape_kv2`: 5 of 5 pass (the red one had 625 fire lines; now none).
- Corpus: 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical to the
  committed one; the certificate's 129 fire lines are the same 129.
- Rigid-motion sweep, whole corpus, four motions a case: all 374 verdict
  files identical to the 2026-11-14 run (1,375 `OK` / 110 `ERR` / 11
  `DIFF`), the 597 fire lines the same 597. F0076 reproduces in 4 of 4.
- Pins, both red with the triangle reading switched off:
  `crates/kernel-v2/tests/s43_curve_domain_rounded_corner_hole.rs` (the
  site at kernel level, exact volume) and
  `tests_unit/s43_curve_domain.rs::a_face_that_covers_a_cylinder_its_corners_are_all_outside_gets_no_side`.
- CI's always-on harness job (`cargo test --release -p test-harness --no-fail-fast -- --skip smoke_corpus_boundary_categories`): 105 binaries, 675 passed, 0 failed. Rewrite tier green.

**What this does not do.** The certificate is narrower still (N107 item
1 b, d): no side against a cone divider, and none where the mesh is on both
sides. R0057 and the five quiet rotation mismatches are untouched.

## 2026-11-14 (F0076 moved rigidly: cause found, the silent body is now a §4.5 site) — **the Stage-1 junction mints turned a crossing into a touch, and Stage 3 typed the touching chord as an arc that leaves the cylinder face; trigger T9 holds an intersection curve's interior to its faces' domains, and the loop builds the right solid at every rim phase**

Both questions of the entry below are answered. The corpus figure does not
move (360C / 0W / 9E / 5EE / 0T; release, 900 s budget, wall 739 s run
beside the sweep). Under the rigid-motion sweep F0076's motion 2 now
reproduces the unmoved build, and no other verdict changes.

**What the meshes hold in the wrong phase** (`YANG_S2_MESH_DUMP` on the
first three operations with the circle's sketch spun 15° about its normal —
the build `f0076_union_volume_is_the_same_at_every_rim_phase` makes; angles
about the cylinder's axis, from the wall's normal).
- The base circle is outside the wall over 173.917°…186.083° (12.17°, 0.649 mm
  deep). The P3a conformal sampling (ledger N82) inserts those two
  rim ∩ wall-plane points as rim samples of the cylinder and as interior
  vertices of the wall, and the two crease ∩ cylinder points (the triple
  points) into the lateral face and the crease.
- The regular rim samples are every 30°. In the right phase one of them
  (179.976°) is inside the window, and the rim polygon steps outside the
  wall. In the wrong phase the nearest are 165.024° and 195.024°, so the
  rim polygon's edge between the two mints is the chord IN the wall plane.
- The meshes therefore touch along that chord and nowhere cross. The lateral
  triangle above it leans outward (the axis is 0.902° off the wall), so the
  mesh union keeps it whole, drops the wall above the chord and keeps the
  wall below: topologically the right result, with the base sliver as a face
  of zero area — the disc's mesh ends at the chord.

**Question 1 — why §4.2.1 admits nothing.** Not the planar pair's 2e-7 reach
(the candidate named below): the wall × lateral pairs are within reach, at
distance zero. A temporary probe past T6's zero-distance shortcut read every
one of them (wall triangles 30–37 against the lateral triangles at the site)
as `pieces_cross_point = None`: the mints lay the cylinder's mesh edges along
the crossing curve itself, so each exact piece lies wholly on one side of
the wall face and none straddles it. T6's test is a crossing of two pieces;
this contact has none to find. It is not N100 item 1's path either.

**Question 2 — which stage typed the long arc.** Stage 3
(`build_intersection_curves`): the chord between the two rim mints is a mesh
boundary edge between a wall triangle and a lateral triangle, both its ends
are exact points of wall ∩ cylinder, and it takes that ellipse. The two short
edges from the triple points down to the mints take it too, and the three
merge into the one emitted edge. Between the mints the ellipse's arc dips to
41.26 mm below the base rim. The paper's §4.3.4 point between two optimized
points is itself an optimized intersection, held to both parametric domains
(§4.3.3, `refs/text/yang2025_hybrid_boolean.txt:528-532`); the code's is a
closed-form evaluation that nothing tested. This is Fig. 12 (`:626-637`):
the mesh intersection "shifted onto S2, completely bypassing S1".

**The change (yang-rs, ledger N107, trigger T9).**
`stage4_correct::curve_domain_postcondition` samples the arc each typed
intersection edge will carry and reads it against the creases of the input
faces on that edge; a sample beyond a crease, on the side its face does not
occupy, by more than the face's own d_ε, is a `CurveLeftDomain` site for the
§4.5.2 loop. On F0076 it names the wall and the lateral (`the curve on edge
(36,37) leaves B:2 across edge 0 by 3.662e-2`), the loop refines ×2 — which
puts a rim sample in the window — and adopts at the first rung with an empty
failure set.

**Measured.**
- The spin repro: 72 of 72 phases (5° steps) build 16 faces and exact volume
  0.02937489612616 (36 were wrong).
- Rigid-motion sweep, whole corpus, four motions a case, against the same
  binary with the site not recorded: one verdict of 1,496 changes — F0076
  motion 2, `DIFF` (5.722947861629e-2) → `OK` (5.722930392685e-2). Totals
  over all 374 cases: 1,374 `OK` / 110 `ERR` / 12 `DIFF` → 1,375 / 110 / 11;
  over the 360 CORRECT cases: 1,371 / 62 / 7 → 1,372 / 62 / 6.
- Corpus: every case's result line (category, exact and mesh volume,
  on-surface maxima) is identical to main's but F0064's error text, which
  names four more sites (it was and is the open ERROR row).
- The certificate also fires elsewhere: in the corpus run, in some run
  (natural or refined) of seventeen cases — F0064, F0082, P0003, P0031,
  P0044, P0045, P0047, P0050, P0056, P0057, P0061, P0062, R0003, R0019,
  R0025, R0070 (69 of the 129 fires), R0095. None of them changes its
  case's result line, and none changes a sweep verdict; which of those
  runs carried another site already was not read.
- Pins: `crates/yang-rs/tests/s43_curve_domain.rs` (the site rebuilt at yang
  level, 72 rim phases; red at phase 10° with the record line removed),
  `tests_unit/s43_curve_domain.rs`, and
  `rigid_motion_sweep::f0076_union_volume_is_the_same_at_every_rim_phase`
  (the document's own volume, computed outside the kernel).

**What this does not do.**
- It is a certificate, not domain membership: an arc that leaves its face by
  less than that face's chord bound, or across a crease its face is not
  convex toward, is not seen (N107; F5a's parameter domain replaces it).
- The mints still turn this crossing into a touch (N82, F2). The loop answers
  by refining; the paper's first answer is to continue the curve across the
  boundary onto the base disc (§4.5.1), which the code does not have for an
  edge's interior.
- R0057 and the other five quiet mismatches of the entry below are untouched.

## 2026-11-14 (the seven quiet rotation mismatches read) — **F0076 moved rigidly is a silent wrong model: it holds material that neither operand has. R0057's moved build is not shown equal. The other five keep their exact volume and differ in faces or bodies; which grouping is right is not determined**

The seven builds the rotation sweep marked quiet (no error, different result;
entry below) were read with the probes of `docs/TESTING.md` §"Running the
rigid-motion sweep" and a scratch test over `KernelIntrospect`. The corpus
figure does not move: every case is CORRECT as authored. This entry replaces
the first reading (`a59fafe0`), which called F0076 a lost crossing and counted
R0057 as volume-equal.

**F0076 (motion 2; exact volume 5.9e-6 too large; no error, no warning).**
- **Where.** Operation 3, a cylinder extruded from the top of the second box
  and merged. Radius 0.115293 against a box half-width of 0.114630; the axes
  are 2.448° apart and the base disc is centred on the box top. On one side
  the disc dips below the box top, and there a 1.0583e-5 sliver of it lies
  outside the box's side wall.
- **The unmoved build is right.** 16 faces, exact volume 0.02937489612616. An
  independent value (inclusion–exclusion of the convex pieces, the cylinder a
  circumscribed polygon extrapolated over its side count; scipy) is
  0.029374896126156.
- **The moved build is wrong by an identified solid.** 15 faces, exact volume
  0.02937507081560. Against the right build: the sliver face is absent, the
  wall face is 6.7258576e-4 smaller, the cylinder face is larger, the volume is
  1.7468944e-7 larger; every other face area is equal. Those are the numbers
  of the UNBOUNDED cylinder below its own base disc and outside the wall,
  integrated in closed form from the document: volume 1.746894e-7, area cut
  from the wall plane 6.725858e-4. The emitted wall face carries one curved
  edge on the cylinder between the two points where cylinder, wall and box top
  meet, and that edge runs to 41.26 mm BELOW the base disc (axial height
  −4.12559e-2 to +2.30263e-3), where the cylinder's face does not exist. In the
  right build the same two points are joined through the base rim: two short
  edges down to the disc plane, the sliver's two arcs and its 24.4 mm chord.
- **It depends on where the rim samples fall.** Spinning only the circle's
  sketch about its own axis (`plane_x_axis` in 5° steps, geometry unchanged)
  flips the result with a period of 30°: right at 25°–35° (mod 30°), wrong at
  10°–20°. The cylinder's regular chords span 30° (T6 prints their deviation,
  3.9287e-3 = r·(1 − cos 15°)), and the base circle is outside the wall over a
  window of about 12°; the two readings agree with "right when a regular sample falls
  in the window", which is an inference, not a measurement of the Stage-1 mesh.
- **Nothing is recorded.** In the wrong phase `YANG_452_PROBE` prints no
  `[s452]` line: the natural result has an empty failure set and is adopted,
  so the §4.5.2 loop never runs. `YANG_T6_PROBE` admits no pair, and
  `YANG_N100_CENSUS` (items 1, 2, 4, 5) prints nothing in either phase, so
  this is not N100's zero-distance skip as that census defines it.
- **Found.** Both open questions (why §4.2.1 admits nothing; which stage
  typed that edge) are answered in the entry above, with the change that
  makes the body a §4.5 site.

**R0057 (motion 0) — not shown equal; unread.** The moved build has no exact
volume (`CurvedGeometryMismatch … torus patch loop winds around the axis or the
tube`), so the sweep compared render meshes at 1e-2. V 10 → 16, E 15 → 20,
χ 3 → 4, 8 faces in both. The seven planar faces agree to ten digits; the
toroidal face reads 1.338177e4 against 1.338230e4; the mesh volumes differ by
4.4e-6 (2.842617e5, 2.842605e5). An error of F0076's size would pass this
comparison.

**The other five (exact volume equal to the printed twelve digits).**
- F0055 (motions 0, 1): V 40 → 21 / 20, E 45 → 32 / 29, F 8 → 13 / 11, χ 3 → 2.
  One face of 1.9314e6 is four of 4.8285e5 (two of those and one of 9.6571e5
  under motion 1); one of 1.05998e7 is three (two) faces whose areas sum 8e-6
  (6e-6) short. Which faces, and whether the shortfall is the area of a curved
  boundary read from samples, is not read.
- F0060 (motion 2): four bodies of 6.4115e-3 unmoved; three moved, one of them
  two of the four joined (planar face 0.2827 = 2 × 0.1414, cylinder face
  0.3599 = 2 × 0.1800). Whether the two pieces share more than a line, and so
  which body count is right, is not determined.
- F0094 (motions 0, 3): two cylinders whose end discs overlap on a lens of
  0.1518 are one body unmoved and two bodies moved, with the engine warning
  `Add: target body(ies) … remain disjoint from the tool; kept as separate
  bodies`. The moved build does not find the face contact. Why is not
  measured (the coplanar pair is Stage 0's, §4.5.5).
- None of the five is attached to a milestone yet.

**What the probe cannot see, found here.**
- Where either build has no exact volume the verdict falls back to the render
  mesh at 1e-2, which a wrong sliver of F0076's size passes (R0057 above).
- The verdict counts a failed auto-union as loud but not the `remain
  disjoint` warning, so F0094 prints `DIFF`.
- Equal bodies, χ and volume do not imply equal faces; the probe compares no
  face areas.

## 2026-11-13 (rotation sweep at main's tip; the rim boost's cost under rotation NAMED) — **C0117 passes only in the orientation it was authored in: a named dip of the rim boost removal (`d4c658b4`), customer of F3 item I2**

`crates/test-harness/tests/rigid_motion_sweep.rs` (recipe: `docs/TESTING.md`
§"Running the rigid-motion sweep"), run on the whole corpus after the rim
boost, the Stage-1 folds and the transits were deleted and `extent_along`
was fixed: 360 CORRECT cases, four rigid motions each.

| | reproduce the unmoved result | do not | cases |
|---|---|---|---|
| base `723c0283`, before the four changes | 1,373 | 67 | 31 |
| main's tip | 1,371 | 69 (62 loud, 7 quiet) | 30 |

What moved between the two rows, each attributed by switching one mechanism
on `exp/paper-skeleton`:

- **C0117, 4 of 4 motions lost: the rim boost.** With the boost on, all
  four motions pass; with it off, all four stop with `§4.5.2 local
  refinement ended with 36 unresolved failure site(s)`. The unrotated case
  adopts only at the loop's ceiling (density 16), so it had no margin, and
  the corpus could not show the loss. Typed error, never a wrong body. It
  is the roadmap's own customer of F3 item I2 (Case-IV rule-out on the full
  arrangement), now on record as failing under rotation until I2 lands.
- **R0019, 2 motions lost, and R0032, 1 gained: the rim boost and the
  folds together** (kernel-v2 `TessellationFailed` either way; R0019 already
  failed 1 of 4 on the base).
- **P0054, 3 gained:** the `extent_along` fix (entry below).
- **The transits: nothing.** 1,440 verdicts identical with and without.

The 7 quiet differences at the tip: F0055 ×2, F0060, F0094 ×2, R0057 (same
volume, different body count or vertex/edge count) and F0076 (volume 3e-6
off). None has been examined.

## 2026-11-13 (kernel-v2 `extent_along`: a circle measured along its own axis) — **a wrong model with no error, found by rotating the corpus: P0054 moved rigidly kept material its last cut should have removed**

Not a Yang mechanism; the booleans were right. P0054 is an extrude and three
cuts with no authored direction. The feature engine sweeps such a cut toward
the material, read from `KernelIntrospect::solid_extent_along`. After the
second cut the body is 0.9 thick along the cut axis, in any orientation. In
three of four rigid motions the kernel measured it 2.3 thick, the third cut
swept away from the body, and the document built with volume 0.917 where
the unrotated one gives 0.311. No error, no warning.

- **Cause:** `extent::edge_extremes`, the circle and arc case. It took the
  direction of steepest ascent as `unit(d̂ − n (d̂ · n))`. With `d̂` along the
  circle's axis that remainder is zero in an axis-aligned frame and rounding
  noise in an oblique one; normalized, the noise is an arbitrary direction,
  and the "critical point" `c ± r s` lands up to one radius off the rim's
  plane.
- **Fix:** the critical points are taken in the circle's own frame,
  `t* = atan2(d̂ · e2, d̂ · e1)`, so every candidate is a point of the
  circle whatever `d̂` is. The torus arm had the same pattern (it could only
  miss its flat circles, and no failing case was found); it now treats a
  `d̂` within `1e-8` of the axis as axial.
- **Pins:** `crates/kernel-v2/tests/extent_along.rs`
  `an_oblique_cylinder_along_its_own_axis_is_its_two_caps` (off by 1.4, one
  radius, before the fix) and
  `an_oblique_torus_along_its_own_axis_is_one_minor_radius_either_side`.
- **Rotation sweep after the fix:** P0054 reproduces in all four motions.

## 2026-11-13 (the crease and corner transits DELETED; ledger N87 RESOLVED) — **toward the paper: §4.5.1's first strategy "only applies to the interior points", and a corner where more than two surfaces meet goes to the second (`refs/text/yang2025_hybrid_boolean.txt:635-657`); corpus 360C / 0W / 9E / 5EE / 0T over 374, no case moved, no output changed**

`solve_crease_transit` re-seated a triple junction that had left its face
across a crease; `corner_transit_apply` re-routed a corridor across a model
corner. Both are deleted with their planner, emission chain and census
(about 15,000 lines with tests).

- **What answers their cases:** the detection they sat on. The triple block
  certifies each relocation against its face's creases, the stage-end
  postconditions record a junction that left its face, and
  `boolean::refine_loop` refines until the failure set is empty.
- **Corpus:** every output bit-identical, including the ten cases where a
  transit acted (F0082, P0040, P0050, P0053, R0003, R0011, R0019, R0044,
  R0074, R0095). In each the run at natural density fails with or without
  the transit and the loop's refined run is the one adopted.
- **Rotation:** all 360 CORRECT cases under four rigid motions each, with
  and without the transits: 1,440 verdicts, none different.
- **Named dip:** none. Seed 6 verdict-identical (188C / 0W / 10E / 2T).

**What the rotation sweep measured about the kernel itself** (transits on,
base `723c0283`; kernel-level verdict: errors, auto-union warnings, body
count, Euler characteristic, exact volume, against the same document
unrotated). Of 1,440 rotated runs of the 360 CORRECT cases, 1,373 reproduce
the unrotated result and 67 do not, in 31 cases. The corpus holds each case
in the orientation it was authored in, so none of this shows in its score.

- 57 are typed errors or failed auto-unions: 13 kernel-v2
  `extrude: NonPlanarFace` (C0038, C0040, F0071, F0072, F0084), 6 the
  coplanar wall (F0075, F0027, F0070: faces coplanar only to rounding once
  rotated), the rest yang-rs stops and kernel-v2 output refusals (R0003 in
  3 of 4 motions, P0020 in 3, F0060 in 3, C0010 in 4).
- 3 are a wrong model with no error: P0054, whose last cut removes nothing.
  Cause and fix: `kernel_v2::extent` (the entry above this one).
- 7 return the same volume with a different body count or vertex/edge
  count (F0055, F0060, F0094, R0057), or a volume 3e-6 off (F0076).
  Unexamined.

These are measurements, not customers of this removal: the same 67 fail
with the transits off.


## 2026-11-13 (the two a-priori Stage-1 folds DELETED) — **toward the paper: §4.1 discretizes each patch independently (`refs/text/yang2025_hybrid_boolean.txt:397-402`) and §4.5.4 detects an illegal intersection and refines; corpus 360C / 0W / 9E / 5EE / 0T over 374, no case moved**

`cyl_pair_phantom_n` (two of a solid's own cylinders closer than their chord
bands) and `face_rim_pair_phantom_n` (two rims of one face closer than the
outer rim's sag) raised the solid's shared rim count before the first
Stage-1 pass. Both are deleted (ledger N88 amendment).

- **What answers their configurations:** the chart-crossing re-run. A hole
  0.0115 from a plate wall under a rim chord: the cap's chart reports two
  crossings and the solid re-runs at N = 25 (natural 14). A thin cone band:
  the first pass reports its interleaving rims and demands N = 60, the count
  the fold pre-computed; the second reports the spike under the rim chord.
  Both pinned in `yang-rs` (`m5_case_iv`, `s1_chart_crossing`).
- **Corpus:** thirteen outputs change, all CORRECT (F0087, F0088, F0090,
  P0014, R0003, R0019, R0032, R0038, R0044, R0047, R0053, R0054, R0081) —
  the same thirteen as the `s1fold` run of `specs/yang_paper_path.md`.
- **Named dip:** none. Seed 6 verdict-identical (188C / 0W / 10E / 2T).

## 2026-11-13 (the cross-operand rim boost DELETED) — **toward the paper: §4.1 discretizes each patch independently (`refs/text/yang2025_hybrid_boolean.txt:397-402`), and a mesh intersection the surfaces do not have is a §4.3 solving failure (`:528-532`) answered by §4.5.2; corpus 360C / 0W / 9E / 5EE / 0T over 374, no case moved**

`phantom_min_rim_segments` rebuilt both operands at a rim count derived from
the gap of each disjoint cylinder pair, before Stage 0. It is deleted (ledger
N68 amendment; owner ruling on named dips, roadmap §1 item 4).

- **Corpus:** eight outputs change, all CORRECT (C0061, C0069, F0044,
  F0087–F0090, R0021); canonical hashes equal the `s1.rim` run of
  `specs/yang_paper_path.md` on all 374 cases.
- **Its two customers of 2026-10-15:** F0088 fails once at natural density
  (`RelocationDiverged`) and adopts at density 2. C0117 fails with 36 sites
  (§4.4.1 refusals and off-surface vertices), then 72, 144 and 256 as the
  density doubles, and adopts at density 16 with none. The loop's ceiling is
  what answers C0117.
- **Named dip:** no corpus case. One kernel pin: a coaxial tube with a 1e-5
  wall at r = 0.5 no longer assembles and stops as `RefinementExhausted`
  (`s434_typed_rim_seam_mint.rs::a_1e5_coaxial_wall_stops_loudly_at_the_refinement_ceiling`).
  Walls of 1e-3, 5e-4 and 1e-4 still assemble. Customer of roadmap F3 item
  I2 (the Case-IV rule-out on the full arrangement).
- **Seed 6** (200 candidates, 900 s): 188C / 0W / 10E / 2T with the boost,
  and with it and the three other customer-less mechanisms switched off;
  identical verdict and signature on every candidate.

## 2026-11-04 (Stage-3 pair-curve membership reads the shared surface distance) — **faithful, no deviation: §4.3 maps each mesh intersection edge to the surface intersection curve it lies on (`refs/text/yang2025_hybrid_boolean.txt:430-460`); membership on a surface-pair curve is the point lying on BOTH surfaces**

The gate-3 pair matrix (`assay_pair_matrix`) found every sphere × cylinder /
cone / torus boolean an ERROR on all three ops: `AmbiguousCurve { candidates:
1, matched: 0 }`. `curve_contains_point`'s surface-pair arm read each surface's
distance through a per-kind closure with no sphere arm, so a sphere operand
never matched. It now reads `stage4_relocate::surface_value_and_normal` — the
one signed distance Stage-4 relocation and the kernel-v2 endpoint check
already use — for every kind (same forms as the old arms; the only difference,
no reading on an axis, cannot change a match). Pins
`kernel-v2/tests/sphere_pair_curves.rs` (sphere × off-centre oblique cylinder,
union / cut / intersect): red on main with exactly the matrix's error, green
here. Corpus geometry hashes identical to main on all 374 cases; rewrite tier
green.

## 2026-11-03 (kernel 1.0 step 0) — **HEAD a1932058 holds 360C / 0W / 9E / 5EE / 0T over 374 (release, 12 jobs on the second build machine, wall 761 s); prospector seed 6 (first seed with O1/O3 in force): 178 C / 6 W / 12 E / 4 T — all six WRONG rows are the HARNESS or the ENGINE, none the kernel**

Seed 6: `PROSPECT_SEED=6 PROSPECT_COUNT=200 PROSPECT_JOBS=8 PROSPECT_BUDGET_SECS=900`,
1092 s. ERROR rate 6 % (seed 5: 5.5 %). Each WRONG row was judged one prefix
at a time (every document truncated after each solid-bearing feature) to find
the first op whose verdict is WRONG:

| row | ops | first WRONG prefix | mechanism | who is wrong |
|---|---|---|---|---|
| 00112 | `circle:boss convex6:boss circle:∩` | the ∩ | the hex boss (`merge`, sketched on the cylinder's cap plane, origin 3.6e-6 outside the rim) is truly DISJOINT from the cylinder: after two ops the kernel has two solids, 1.198e-11 (= πr²h exactly) + 1.235e-11, and the exact chain agrees. The ENGINE's `Add` keeps the cylinder as a leftover body (disjointness proved by the multi-lump union, `rebuild/combine.rs:433-440`); the EXACT CHAIN folds it into the boss's body because their bounding BOXES overlap (`exact_membership.rs` §"Bodies and combine modes"), so its ∩ intersects the cylinder too. Kernel output = untouched cylinder + (hex ∩ B3) | oracle (body membership by bbox) |
| 00024 | `star8:boss circle:cut ×3 circle:∩` | the ∩ | same step, same oracle path — inferred, to confirm when the oracle fix lands | oracle (inferred) |
| 00134 | `… convex8:∩ convex5:cut` | the ∩ | same — inferred | oracle (inferred) |
| 00021 | `circle:boss convex4:cut …` | op 2, the first cut | cut AUTO-REVERSAL: the engine reads the target's extent along n from its B-Rep VERTICES — a cylinder has only its seam ⇒ `[-10.74, -7.34]` vs the true `[-11.8, 8.4]` — and reverses (`FE_CUT_TRACE`), the chain does not (`EXACT_CUT_TRACE`) | ENGINE (`solids_projection_range` ignores curved extent) |
| 00122 | `circle:boss circle:boss convex3:boss circle:cut star3:cut` | op 5, the second cut | first read as the 00021 mechanism; **re-traced after the engine fix: the ORACLE.** The engine's TRUE extent `[-0.79, 0.95]` along x matches the kernel mesh after op 4 (`x ∈ [-0.788, 0.951]`); the chain's box `[-2.54, 1.06]` still holds material op 4's cut removed (stale box) | oracle (stale extent box) |
| 00100 | `star6(0.14):boss circle:boss` | op 2 | `volume_composition` rel 3.497e-4 vs band 3.379e-4; `ORACLE_DEBUG`: the composed residual (8.8e-2) is SMALLER than operand 0's own (4.09e-1) — the band does not carry operand residuals through the composition | oracle band (probable; confirm at a finer grid) |

The cut-reversal rows are the seed-4/5 mechanism, now traced to its cause: the
engine's direction rule measures a curved body by its vertices, so a user's
direction-less cut can sweep the wrong way. The kernel computed what it was
asked in every row. ERROR / TIMEOUT rows: triage delegated (report only,
`agy/seed6-triage`).

**Engine fix (2026-11-03, this branch's landing commit).** A cut's
auto-reversal and a `ThroughAll` depth now read ONE measurement, the kernel's
true support interval along the axis (`KernelIntrospect::solid_extent_along`,
`kernel_v2::extent`: vertices, each conic edge's own critical points in closed
form, and sphere / torus / cone-apex interior extremes that lie in their face).
**00021 → CORRECT.** 00122, 00112, 00024, 00134 and 00100 are oracle defects
(test-harness task `agy/oracle-extent`). One corpus case moved on the first
run and moved back: **R0020** (303.7° revolve about an axis in its sketch
plane, then two direction-less cuts on that plane). The true extent is
symmetric about the plane, so the mid-extent rule was a TIE and rounding
reversed both cuts → kernel STOP. Ties now sweep the authored normal
(`rebuild/depth.rs::cut_sweeps_reversed`, band 1e-9 of scale) — R0020's
authored behaviour, CORRECT again; corpus 360C / 0W / 9E / 5EE / 0T over 374
(sequoia, 12 jobs, wall 742 s).

**New kernel tail customer (not in the corpus): R0020 with both cuts
REVERSED.** A valid document; the kernel refuses it loudly —
`§4.5.2 local refinement ended with 2 unresolved failure site(s):
MissedIntersection×2; first on faces [(A, 2), (B, 2)]: tris 78×424 touch
within 3.296e-7 at (-52.58, 36.64, -54.71); the arrangement joins no triangle
pair of their one-rings`. Reproduce by giving R0020's two cuts an explicit
`direction` opposite their sketch normal. Owner: F3 (§4.5 near-miss /
collection), to be anchored before promotion.

## 2026-10-30 (R0015 / R0026 / R0050 CONVERTED) — **the on-surface WRONG rows are typed at Stage-5 emission (ledger N60 amendment, N104); corpus 360C / 0W / 9E / 5EE / 0T over 374, on-surface oracle in force**

Anchored with a temporary per-edge conformance probe and a decline-reason
probe in `restore_carried_edge_curves` (both removed). Three mechanisms, one
fix site:
- **R0050** (and R0015's torus face): cross-input torus(B) × plane(A)
  chords of the PERPENDICULAR section, which Stage 3 skips on purpose
  (`torus_plane_is_perpendicular_section`); the second boolean only carried
  them. Worst 6.0e-2 m off on a 2.2 m chord.
- **R0015** (cylinder face): every chord of one rim declined as AMBIGUOUS —
  the rim's circle on its two input faces, centres one ULP apart.
- **R0026**: the cylinder and box are extruded from one sketch plane, so
  their bottoms are coplanar (Stage 0); the torus (A) crossing the box bottom
  (B) is an A×B curve on a face attributed to A, so Stage 3's same-input skip
  leaves it untyped. Stage-1 meshes have no vertex there — the chords are
  Stage-2 arrangement edges. The carried A torus∩cap pair matched, but the
  pair arm declined three chords 2.0–2.7× the Stage-1 chain bound.
Fix: every 2-use chord between two different surfaces (one curved) is typed
from a carried curve, else from `ssi_rs::intersect` of its owner surfaces;
candidates equal within the band are one; pair chords are certified by
Stage 1's own bisection. Exactly the three cases moved; worst on-surface
reading 3.5e-10 of scale (unchanged).

## 2026-10-30 (Roadmap F2 Step 2 / N2, 4.4-12 DEVIATES → FAITHFUL) — **Fig. 11(a) boundary-edge splitting applied inside `update_patches_ex`; post-hoc `(3d)` triangle-unzip loop retired (`R0063` I3b customer #1 green); corpus 360C / 0W / 9E / 5EE / 0T over 374**

- **Mechanism (`refs/text/yang2025_hybrid_boolean.txt:605-609, :546-572`, Fig. 11(a) `:555-562`; ledger `N2` amendment, `N80`; matrix `4.4-12 DEVIATES → FAITHFUL`):**
  1. In `crates/yang-rs/src/stage4_construct.rs` (`collect_fig11a_edge_splits` `:3275`, `local_fig11a_patch_plans` `:3615`, `update_patches_ex` `:3878`, plus band-boundary orientation in `rebuild_patch_planar_bounded_ex` `:733-764`), `update_patches_ex` scans `moved` vertices lying strictly interior (`0 < t < 1`, off-line `< 1e-9 · len`) to directed patch-boundary edges, orders multiple splits along one edge strictly monotonically (`Δt ≤ 1e-9` declines so `validate_relocated_triangles` raises a loud `DegenerateTriangle` STOP), subdivides touched boundary cycles before parametric CDT (`rebuild_patch_planar_bounded_ex`), and falls back to `local_fig11a_patch_plans` across internal and cross-patch boundary sides when whole-patch CDT refuses, committing each coupled component atomically only if every touched patch is fold-free, eliminates all `moved` degenerate triangles, and preserves component boundary multiplicity (`YANG_441_UPDATE_CENSUS` records `fig11a_cdt_applied` / `fig11a_local_applied` / `fig11a_component_declined`).
  2. Deleted the post-hoc `(3d)` §4.4.1(a) triangle-unzip block in `crates/yang-rs/src/stage4_correct.rs` (~545 lines) and `MutualPair`, `mutual_pair_candidate`, `resolve_simple_degenerate_split`, `resolve_synchronized_degenerate_split`, `resolve_mutual_degenerate_pair`, and `mutual_pair_tests` (`4` tests on retired unzip helpers) in `crates/yang-rs/src/stage4_correct/collapse.rs`; updated `validate_relocated_triangles` (`crates/yang-rs/src/stage4_correct/validate.rs:182`) to name a `moved` vertex on `DegenerateTriangle`.
  3. Added direct `update_patches_ex` pins `stage4_construct.rs::tests::update_patches_fig11a_splits_mutual_quad_and_rejects_tied_and_same_apex` (`:6266`, carrying all `edge_incidence` assertions from retired `mutual_pair_tests` plus loud `DegenerateTriangle` checks on tied parameters and `R0038` same-apex fans) and `::update_patches_fig11a_splits_r0063_planar_crease_opposite_winding_pair` (`:6535`, including reversed vertex-numbering invariance), and migrated `tests_unit/s442_side_labels.rs` (`side_labels_survive_splits` `:244`, `synchronized_four_triangle_degenerate_split_keeps_both_operands_conformal` `:1247`).
- **Reproducible uncommitted I3b Trial (`R0063` customer #1 + `b2_pipe` customer #3):** routing full welded `la.mesh`, full-mesh `TriangleAttributionMap`, and `TriangleSideLabel::from_arrangement_with_sheet` into full-arrangement Stage 4 before `keep_for_op_with_membrane(op)` + `flip_winding_for_op(op)`:
  - `ASSAY_CASE=R0063 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture` → **`R0063: SUPPORTED_CORRECT (4.3s) — all checks passed`** (`finished in 4.33s`; previously `ERROR` at `v = 4294967295`).
  - `cargo test --release -p kernel-v2 --test b2_pipe` → **`17 passed; 0 failed; 0 ignored` (`finished in 0.37s`)**.
  - `cargo test --release -p test-harness --test assay_kv2 smoke_corpus_boundary_categories` advances past `R0063` (`assay_kv2.rs:904`) to `F0060` (`:943`, perpendicular equal-radius cylinder Steinmetz cut: `expected SUPPORTED_CORRECT, got SUPPORTED_WRONG — watertight_mesh: 3 unpaired edges out of 11 total (0 boundary, 3 non-manifold); mesh_euler_characteristic: V(3245+2 pinch) - E(9728) + F(6486) = 5 (expected 4 for 2 shell(s))`), exposing a full-arrangement Steinmetz line/point-pinch interaction (`split_pinch_vertices`, `N74`/`N78`), while `cargo test --release -p yang-rs --test tangency_pinch_split c0058_authored_geometry_union_mints_its_tangent_points -- --exact` remains `NonManifoldOutput` (`2.30s`, pre-CDT 2D `collapse_vertex` relabelling).
- **Canonical gate (2026-10-30):** `yang-rs` 76 targets (`1588 passed; 0 failed; 9 ignored`), `kernel-v2` 87 targets (`899 passed; 0 failed; 11 ignored`), `clippy --all-targets` + `fmt --check` clean, canonical release corpus (`ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900`) **360C / 0W / 9E / 5EE / 0T** over 374 (`wall 557.3s`, 0 moved cases).

## 2026-10-28 / 2026-10-30 (Roadmap F2 Step 1 / N81, N58 reopened, N105 ledgered) — **Stage-5 polyline chain decimation re-sited into §4.4.1 (`stage4_chain_decimate`, forward §4.3.4), operand-anchored conic merge made vertex-index-free (`b2_pipe` I3b customer #3 green), and retained index rule (open debt) recorded on `0`-operand-vertex closed intersection circle phase (`R0021`); corpus 360C / 0W / 9E / 5EE / 0T over 374**

- **Mechanism (`refs/text/yang2025_hybrid_boolean.txt:546-598`, §4.4.1 / §4.4.2, §4.3.4 `:575-593`; ledger `N58` reopened / `N80` / `N81` / `N105`):**
  1. Deleted `crates/yang-rs/src/stage5_chain_decimate.rs` and re-sited polyline chain decimation into `crates/yang-rs/src/stage4_chain_decimate.rs::decimate_patch_chains_441` (`stage5_topology.rs:1037` before `emit_topology`, updating `mesh.tris`, `attribution`, `side_labels`, and `stage4_relocations` conformally). Uses **forward** §4.3.4 endpoint subdivision (`kept_positions`, walk-direction-independent on open chains) on class-(a) intersection runs and `TAU_WORK·(1+scale)` collinearity on class-(b) straight operand-edge runs (`N105`); splits closed runs at surviving authored operand `BRepVertex`es when present and retains a `point_cmp` start-sample + antipode tie-breaker (world-frame residue) only on `0`-operand-vertex closed loops; skips `Surface::Sphere` patches under `DecimateStats::declined_sphere_unsupported` (`SurfaceChart` has no sphere arm, regression vs deleted `stage5_chain_decimate.rs`); and raises `YangError::Stage4ChainDecimateFailed` on broken invariants (`s434_chain_decimate` `13/13` pins).
  2. Made open conic runs and operand-`BRepVertex`-anchored closed conic runs in `merge_conic_seam_runs_with_operand_verts` (`crates/yang-rs/src/stage5_seam_merge.rs`) vertex-index-independent (preserving `>= 2` operand vertices on a conic as split anchors and anchoring `1`-operand-vertex closed `2π` rims at that operand vertex oriented by `signed < 0.0`; `stage5_seam_merge` `12/12` active pins). Unbundled and reverted `stage1_tessellate.rs` (`open_curved_arc_twin_maps`) and `sphere.rs` to `main` (zero customers), while retaining and hardening `kernel-v2/src/tessellate/developable.rs` (`Result` propagation on `Curve::Circle` / `< 2` / on-axis with zero silent `None` fallback, pinned red-first by `pinched_ring_patch_tests::holed_barrel_unroll_is_invariant_under_loop_swap_and_rejects_circle_loudly`) for its measured customer `boolean_chains::curved_holed_lateral_reentry` (`v1 = 8.877923989677653, v2 = 8.698015991659124`, `|v1 - v2 - 0.18| = 9.20e-5 > 1e-9` when dropped; `b2_pipe` passed `17/17` without it).
- **Retained index rule (open debt) on `R0021` (`0`-operand-vertex minted closed intersection circle phase):**
  - Command: `ASSAY_CASE=R0021 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`
  - On `R0021` Op 2 (`Subtract`), `chain 23` is a freshly minted 24-chord cylinder×plane intersection `Circle` carrying **zero** surviving operand `BRepVertex`es (`v77` happens to have the lowest `u32` vertex index on that loop).
  - With `min_by_key` anchor retained on `0`-operand-vertex closed conics:
    `[oracle] R0021 composed=1.162121e-3 (resid 2.02e-8)  output=1.162219e-3 (resid 1.50e-9)` → `R0021: SUPPORTED_CORRECT (0.8s) — all checks passed` (`1.0s` in full-gate replay).
  - Replacing `min_by_key` by 3D `point_cmp` on `0`-operand-vertex closed conics rotates `chain 23`'s 4 quarter-arc split points off `v77`:
    `[oracle] R0021 composed=1.162121e-3 (resid 2.02e-8)  output=1.162220e-3 (resid 1.74e-10)` → `R0021: SUPPORTED_WRONG (1.2s) — volume_composition: output differs from the union of the operations' isolated solids (rel=8.489e-5 > band=8.005e-5)` (and `output=1.162221e-3 (resid 2.37e-10)`, `rel=8.605e-5 > band=8.026e-5` under an isolated closed-only swap).
  - Root cause: rotating `chain 23`'s representational 4-arc split points changes the output `RenderMesh` volume by `< 1 ppm` (`1.162219e-3 → 1.162220e-3`), while `composed` carries a fixed `-85 ppm` chord-sagitta deficit (`1.162121e-3` vs `1.162220e-3`). Under `min_by_key`, `R0021` passes by noise (`rel = 8.489e-5` vs `band = 8.55e-5`): `volume_oracle_doc`'s XY-grid residual on `output` happens to be `1.50e-9`, lifting `band = 5e-5 + 3*(2.02e-8 + 1.50e-9)/1.162121e-3 ≈ 8.55e-5` barely above `rel`; rotating `chain 23` makes the output mesh's XY-grid estimate *more* accurate (`resid = 1.74e-10`), shrinking `band` to `8.005e-5 < 8.489e-5`. There is no runtime STOP here — `canonical_closed_chain` retains the `u32` `min_by_key` index rule as open debt (`#[ignore]`d pin `stage5_seam_merge::tests::closed_unanchored_ring_is_invariant_under_vertex_permutation`), and `volume_composition`'s chord-sagitta deficit is what needs adjudicating (do not tune for it).
- **Reproducible uncommitted I3b Trial (`b2_pipe` customer #3):** routing `la.mesh`, full-mesh `TriangleAttributionMap`, and `TriangleSideLabel::from_arrangement` into `reconstruct_topology_stage4_full_arrangement` in `crates/yang-rs/src/boolean.rs` (`stage4_relocate_and_correct_ex(..., true)` + `decimate_patch_chains_441(..., true)?` before `side_labels.keep_set(op)`), `~/.claude/bin/reserve -c 4 -l "b2_pipe" -- cargo test --release -p kernel-v2 --test b2_pipe` passes **`17 passed; 0 failed; 0 ignored` in `0.41s`** (even with `developable.rs` at `main`; `developable.rs` is kept for `boolean_chains::curved_holed_lateral_reentry`); `R0063` (Step 2's customer) and `c0058` (`NonManifoldOutput`, pre-CDT 2D relabelling) remain as expected.
- **Canonical gate (2026-10-30):** `yang-rs` 76 targets (`1590 passed; 0 failed; 9 ignored`), `kernel-v2` 87 targets (`899 passed; 0 failed; 11 ignored`), `clippy --all-targets` + `fmt --check` clean, canonical release corpus (`ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900`) **360C / 0W / 9E / 5EE / 0T** over 374 (`wall 524.8s`, 0 moved cases).

## 2026-10-25 (LANDED, user-signed) — **the §4.5.2 loop no longer stops on a repeated failure set, and its ceiling is density 16 (ledger N67 amendment); F0067 / P0056 / P0061 ERROR → CORRECT, corpus 360C / 0W / 9E / 5EE / 0T over 374**

- **Sign-off** (user, 2026-10-25): "i am open to a slow and correct kernel. once it is correct we can create optimized deviations". The signature-repeat convergence monitor (`refine_loop`, spec §6.0.1) is deleted and `FACE_REFINE_MAX` is 8 → 16. The loud ceiling (N66 amendment) and `REFINE_LOOP_ITER_CAP = 8` are unchanged.
- **Corpus** (release, 8 jobs, 900 s, wall 930.9 s): **360C / 0W / 9E / 5EE / 0T**, exactly the experiment's three moves with zero detail drift. CPU: F0067 672.2 s (75 % of budget, the slowest case in the corpus), P0061 103.9 s, F0064 135.4 s (still ERROR: 10 sites, MissedIntersection / ReversalUnresolved), P0026 8.3 s.
- **Open actionable tail:** F0064 only. The loud-by-design / adjudicated rows are the six C-series walls, P0026 and R0023.

## 2026-10-25 (measurement, no kernel change) — **P0056 and F0067 are not refinement-futile: each converges at k = 16, past both the k = 8 ceiling (N67) and the signature-repeat convergence monitor (spec `yang_452_refinement_loop.md` §6.0.1), which ends both loops at k = 4.** Experiment (no monitor, ceiling 16): **360C / 0W / 9E / 5EE / 0T**, F0067 / P0056 / P0061 ERROR → CORRECT, zero regressions, zero detail drift. SIGNED and LANDED (see the entry above)

- **P0056 anchor.** The lineage `X00000005-00059` (5 ops) fails the same way at HEAD (9 sites: BoundaryDomainFire×2 IllegalIntersection×7), so the failure is not minimizer-minted. A temporary dump of the three refused §4.4.1 patches (2, 7, 9; planes P1 `n = (−0.44, −0.56, 0.70)`, P2 `n = (0.83, −0.55, 0.08)`, cutter cap Pc `x = 365`) gives one chart crossing each, all among v16 / v17 / v18 / v34 / v35 / v40. Geometry: A's edge E = P1 ∩ P2 enters the r = 3600 cutter's lateral at v40 and leaves through the cap at the real corner q = P1 ∩ P2 ∩ Pc, which lies **0.727 inside the rim**, 34.5 from v40. No mesh vertex sits at q. The mesh instead mints rim points v17 (rim ∩ P1) and v35 (rim ∩ P2), whose exact relocations leave their faces across E by 1.410 and 0.846 (the two T2 fires), and the P1 ∩ Pc curve runs v18 → v17 straight through q (the patch-2 crossing). This is a feature inside the rim's chord sagitta: §4.5.2's own case.
- **Loop trace** (`YANG_452_PROBE`). HEAD: the identical 9-site set at the natural run, k = 2 and k = 4, so the monitor ("returned to an earlier one twice") ends the loop. With the monitor and ceiling lifted: 9 / 9 / 9 at k = 2 / 4 / 8, then **0 at k = 16, adopted, SUPPORTED_CORRECT (5.0 s)**. The failure set is a STEP function of density, flat until the chord sag drops below q's 0.727 clearance. The monitor's premise (§6.0.1: an identical set after a doubling is "the observable negation" of `:668-670`'s convergence) is refuted, the same shape as N67's lesson (a prediction read as a futility proof).
- **F0067** (monitor kept, ceiling 16): stopped by the monitor at k = 4. (Monitor off, ceiling 8): 5 / 5 / 3 failures at k = 2 / 4 / 8, then the ceiling. It needs both, like P0056. P0061 is the k = 8 ceiling pin, which converts at 16.
- **Corpus experiment** (release, 8 jobs, 900 s, wall 807.8 s; monitor disabled, `FACE_REFINE_MAX = 16`): 360C / 0W / 9E / 5EE / 0T. Moves: F0067, P0056, P0061 ERROR → CORRECT; no other category or detail moved. CPU cost: F0067 213.5 → 585.6 s (65 % of the case budget), P0061 14.5 → 104.8 s, F0064 45.0 → 134.1 s (still ERROR), P0026 0.8 → 6.7 s, the C-series walls < 1.3 s. Corpus CPU sum 5341 → 5148 s (load noise dominates).
- **Not landed:** the ceiling is N67's budget and the monitor is the loop spec's economy, next to the user-signed loud ceiling (N66 amendment). Both changes await sign-off. Experiment reverted; `crates/` is at HEAD.

## 2026-10-25 (P0045 CONVERTED) — the torus band chart's seam bridge is a SEGMENT: tested against every window loop's edges, not the window's u-interval at its foot (ledger N5 amendment); **corpus 357C / 0W / 12E / 5EE / 0T over 374**

- **Anchor** (`YANG_TORUS_PATCH_PROBE=1`, `ASSAY_CASE=P0045 single_case`): face 2's band (261-point boundary, 4 holes, `R = 9.067`, `r = 5.433`) declined at `cdt_polygon_with_holes_refined_seeded` (`TriangulationFailed`, outer 54 pts, 3 holes). An offline segment test of the dumped ring against the holes: the left bridge (outer 39 → 53, `su` 9.190 → 8.534 across the band) crosses hole 2 (30 pts, `su ∈ [8.698, 9.350]`) at two edges. `straddles_window(base_x)` read only the foot `8.534`, outside that interval, and took the anchor. This is the defect the 2026-10-24 entry named; the fix here is the bridge's own contract (crosses no trim loop), not an interval widening.
- **Fix** (`band_seam_bridge` + its band caller): window loops' edges join the bridge test at every period image in `su` and `sv`, with closed contact (the bridge in `torus_band_window_on_seam_render` runs exactly through two window vertices); the window-crossing fallback is deleted; each hole lands in the period image the ring contains (nearest-centre image first).
- **Corpus** (release, 8 jobs, 900 s, wall 913.6 s at load ~38): **357C / 0W / 12E / 5EE / 0T**, exactly one move (P0045 ERROR → SUPPORTED_CORRECT, 2.0 s), zero detail drift. yang-rs + kernel-v2 suites green. The actionable tail is P0056, F0064, F0067.

## 2026-10-25 (re-promotion) — **P0045 re-promoted from its un-minimized 7-op lineage; P0061 ADJUDICATED minimizer-minted.** Corpus score unchanged (356C / 0W / 13E / 5EE / 0T); the actionable tail is P0045, P0056, F0064, F0067

- **Correction to the 2026-10-24 entry below:** at HEAD `8c112a49`, `try010.waffle` (the un-rounded 3-op reduction) does **not** fail. It is `SUPPORTED_CORRECT` under the corpus categorizer (2.1 s, `ASSAY_CASE=P0045` with it in place) and `replay_waffle_env` (18,154 tris, volume 7.7177e3). Only the 7-op original `X00000004-00088.waffle` fails at HEAD. The 2026-10-24 line claiming both failed is wrong for `try010`.
- **P0045** is now `X00000004-00088.waffle` (7 ops, meta re-derived by `prospect_derive_meta`). Verdict ERROR (0.6 s): two `boolean_subtract` engine errors, `yang-rs rejected the converted input B-Rep: … face 2: torus patch UV-CDT declined (a seam-crossing / longitude-wrapping loop, or a lone loop bounding the torus's complement — KV14 Slice F later sub-slice)`. This failure is real: it sits in the un-minimized document, not in the minimizer's rounding. The minted 3-op minimum it replaces (`try011.waffle`, Stage-4 `OffCurveBeyondChordBand`) leaves the corpus.
- **P0061** stays in the corpus as a loud pin of the k = 8 ceiling (N67), adjudicated minimizer-minted like P0026: `try005` and `try011` replay clean at HEAD (24,482 / 24,457 tris); `try014` (= P0061) fails with the `RefinementExhausted` text. Its lineage P0062 is CORRECT. It is no longer an actionable tail row.

## 2026-10-24 (lineage anchor: P0045 and P0061 vs their un-minimized originals) — both Stage-4 `RefinementExhausted` STOPs at `k=8` are minimizer-minted shallow crown grazes hitting N67 (`FACE_REFINE_MAX = 8`)

Before designing any Stage-4 mechanism for `P0045` or `P0061`, both cases were anchored in `--release` against their un-minimized originals and minimizer step histories (`target/prospect/seed-{4,5}/`), and two uncommitted explorations from a prior session (`window_clearance` / `best_clean` in `patch_tessellators.rs` and `relocate_onto_implicit_triple_grazing` in `stage4_relocate.rs`) were reverted so `crates/yang-rs/` stays 100% clean at `HEAD` (`14b2679f`).

- **P0045 vs `X00000004-00088.waffle` (`try010.waffle` → `try011.waffle`):**
  - Commands:
    - `ASSAY_CASE=P0045 YANG_452_PROBE=1 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`
    - `WAFFLE_PATH=target/prospect/seed-4/candidates/X00000004-00088.waffle YANG_452_PROBE=1 cargo test --release -p test-harness --test user_case_probe replay_waffle_env -- --ignored --exact --nocapture`
    - `WAFFLE_PATH=target/prospect/seed-4/findings/error-boolean-operation-failed-kernel-v-boolean-union-failed-tessellatio-ce9b/work/try010.waffle YANG_452_PROBE=1 cargo test --release -p test-harness --test user_case_probe replay_waffle_env -- --ignored --exact --nocapture`
  - Measurement:
    - In the un-minimized 7-op original `X00000004-00088.waffle` AND the 3-op reduction `try010.waffle` (before Step 1 was rounded to 3 significant digits in `try011.waffle`), Step 1's torus (`A#0`) has `cz = 3.97966364, r = 5.43272005`, so its crown `z_crown = cz + r = 9.41238369` protrudes **`2.474e-3`** above Step 2's prism ridge line `L = B#0 ∩ B#2` at `(x_L, z_L) = (11.69344564, 9.40990947)` (two pierce points on `L` at `y = 3.1829` and `y = 3.9790`, separated by `Δy = 0.796`). **Stage 4 (`§4.5.2 refine_loop`) already resolves `X00000004-00088.waffle` and `try010.waffle` at `iter 1 (k=4)` with 0 failures.**
    - At clean `HEAD`, `X00000004-00088.waffle` and `try010.waffle` fail only in kernel-v2's post-boolean torus face tessellator (`band_seam_bridge` in `crates/yang-rs/src/stage1_tessellate/patch_tessellators.rs:712-716`, deviation N5 / KV14) because `straddles_window(base_x)` checks only scalar `base_x = 8.5337` (ignoring `dpr = 0.6564`), missing that the slanted seam bridge `[8.5337, 9.1901]` ends inside `hole2 = [8.6977, 9.3502]`. With only the 9-line interval span check `straddles_window(base_x, dpr)` (no window-clearance ranking heuristic), both `X00000004-00088.waffle` (`4256 tris`) and `try010.waffle` (`18154 tris`) pass all replay oracles 100%.
    - In `try011.waffle` (= `P0045.waffle`), rounding Step 1 to 3 significant digits (`cz = 3.98, r = 5.43` → `z_crown = 9.410000`) while keeping Step 2 unrounded (`z_L = 9.40990947`) shrank the crown protrusion 27× to **`9.05e-5`** (`sin_theta = 2.354e-3`, roots `q_- = 3.483948` and `q_+ = 3.635201` separated by `0.151`, extremum at `y_crit = 3.558945`). At `k=8` (`FACE_REFINE_MAX = 8`, deviation N67), the torus meridian chord sagitta (`2.48e-3`) is still 27× larger than `9.05e-5`; a single skewed Steiner triangle pokes above `z_L` with both mesh pierce points (`v=4939` at `y = 3.560719` and `v=4942` at `y = 3.575444`) on the `y > y_crit` side of the extremum. Standard §4.3.1 Newton (`relocate_onto_implicit_triple`, `:480-483`) converges both to `q_+ = 3.635201`, `weld_coincident_relocated` welds them, and the lower branch `v=4858 -> v=4939` crosses `L` at `q_-` (T3c `IllegalIntersection` on `output face 6`, `edges 493 × 553`).
- **P0061 vs `P0062` / `X00000005-00091.waffle` (`try005..try011.waffle` → `try014.waffle`):**
  - Commands:
    - `ASSAY_CASE=P0062 YANG_452_PROBE=1 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`
    - `ASSAY_CASE=P0061 YANG_452_PROBE=1 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`
    - `WAFFLE_PATH=target/prospect/seed-5/findings/error-boolean-operation-failed-kernel-v-boolean-union-failed-tessellatio-d850/work/try011.waffle YANG_452_PROBE=1 cargo test --release -p test-harness --test user_case_probe replay_waffle_env -- --ignored --exact --nocapture`
  - Measurement:
    - The un-minimized 7-op original `X00000005-00091.waffle` (promoted as `P0062`) is **already `SUPPORTED_CORRECT` (6.2 s) at clean `HEAD`**, resolving all 9 natural Stage-4 failures at `iter 0 (k=2)` (`0 failures`).
    - In the minimizer work history (`try005.waffle` 3-op unrounded; `try008.waffle` Step 0 rounded to 3 sig. digits; `try009.waffle` Step 1 rounded to 3 sig. digits; `try010.waffle` Step 2 rounded to 3 sig. digits; `try011.waffle` Step 0 rounded to 2 sig. digits `r_0 = 1.7, depth_0 = 3.2`), **every step `try005..try011` passes 100% at clean `HEAD`** (`try011.waffle` adopts at `iter 1 (k=4)` with 0 failures, `24457 tris`).
    - In `P0062` / `try005`, Step 1's cylinder (`A#4` / `A#3`) has `cx = -0.69136518, cy = -0.06441931, r_1 = 1.43629625` (`x_west = -2.12766143`), protruding **`1.119e-3`** past Step 2's hexagonal prism ridge line `L = B#6 ∩ B#7` at `x_L = -2.12654219, z_L = 0.38315685` (`2*dy = 0.113382`). Rounding Step 1 (`cx = -0.691, cy = -0.0644, r_1 = 1.44` → `x_west = -2.131000`) and Step 2 (`x_L = -2.13078819`) in `try009..try010` shrank the protrusion 5.3× to **`2.118e-4`** (`sin_theta = 1.715e-2`, roots `q_- = -0.08909742` and `q_+ = -0.03970258`, extremum at `y_crit = cy = -0.06440000`), which `refine_loop` still resolved at `k=4` in `try010` and `try011`. Then in `try014.waffle` (= `P0061.waffle`), rounding Step 0 to 1 significant digit (`r_0 = 2.0, depth_0 = 3.0`) shifted `A#3`'s Stage-1 UV-CDT Steiner vertices (`tessellate_cylinder_band`) so that at `iter 2 (k=8)` (`FACE_REFINE_MAX = 8`, N67), only one skewed triangle pokes past `x_L = -2.13078819` with both mesh pierce points (`v=3090` at `y = -0.04251525` and `v=3097` at `y = -0.06375948`) on the `y > y_crit` side. Standard §4.3.1 Newton converges both `v=3090` and `v=3097` to `q_+ = -0.03970258`, `weld_coincident_relocated` welds `3097` into `3090`, and the lower ellipse branches `3093 -> 3097` (`B#6`) and `3096 -> 3097` (`B#7`) cross `L` at `q_-` (T3c `IllegalIntersection` on `output face 2` `edges 602 × 600`, `output face 11` `edges 542 × 609`, and `output face 12` `edges 543 × 610`).
- **Paper mechanism & uncommitted status:** In Yang 2025 (§4.5 `:646-670`, §4.5.2 `:659-676`, Fig. 13/14), when coarse mesh discretization places boundary-curve intersection points in the wrong §4.3.1 Newton basin, the paper's mechanism is **§4.5.2 local refinement** (not a surface-type-enumerating grazing solver on `Plane × Plane × Quadric/Torus`, and not a Stage-1 seam-anchor window-clearance ranking heuristic). Both un-minimized originals (`X00000004-00088.waffle` and `P0062`) and pre-rounded 3-op reductions (`try010` and `try011`) already clear Stage 4 within `FACE_REFINE_MAX = 8` (deviation **N67**); only the minimizer's decimal rounding shrank their crown protrusions (`9.05e-5` and `2.12e-4`) past the `k=8` ceiling. Nothing is left uncommitted in `crates/`.

## 2026-10-22 / 2026-10-23 (N97 §4.3.2 cone ∩ plane step + N90 §4.5.1 midpoint repair) — **corpus 356C / 0W / 13E / 5EE / 0T over 374, R0049 / P0015 / P0029 ERROR → CORRECT**

- **N97 (2026-10-22, commits `0a98ce14` / `b552755b`):** `stage4_relocate::project_onto_cone_plane_section` previously kept the vertex's cone azimuth `r̂` and slid along that generator into the cutting plane (`h = (d − c·n_p) / (u_r · n_p)`). Wherever the generator turned nearly parallel to the plane (`u_r · n_p → 0`), the step slid along the conic section by 12–43× the chord band despite the vertex sitting 5 µm–0.28 mm from the curve. Replaced with Yang §4.3.2 (`refs/text/yang2025_hybrid_boolean.txt:503-511`): `x₁ = closest_point_on_line(v, P_cone(v) ∩ P_plane)`, followed by conic projection (`project_onto_ellipse`, `project_onto_parabola`, `project_onto_hyperbola`). Release corpus (8 jobs, 900 s, wall 764.8 s): **356C / 0W / 13E / 5EE / 0T over 374**, **R0049, P0015 and P0029 ERROR → SUPPORTED_CORRECT**, zero regressions, zero detail drift (`smoke_corpus_boundary_categories` updated in `b552755b`).
- **N90 increment (2026-10-23, commits `258f8fc4` / `021ed473`):** `stage4_correct/s451.rs` (`s451_plan_repairs`) records cone ∩ plane `OffCurve` / `OnAxis` interior failures instead of aborting Stage 4 at the first vertex, brackets the failing chain span on `C_{A,B}` between converged neighbours `p_f` and `p_b`, and re-optimizes from the section's parameter midpoint `C((t_f + t_b)/2)` via §4.3.2 when the midpoint lies inside every incident carrier face's domain. P0005's op-3 subtract (`v=425`, `ρ/band = 43.3`) repairs on the unrefined mesh (`1.003e-9 m` from the exact hyperbola, zero T1/T2/T3 failures, no §4.5.2 round needed). Continuation onto the secondary surface (`continue_onto_secondary`) is implemented and unit-tested (`tests_unit/s451_midpoint_repair.rs`); `q1`/`q2` truncation and mesh insertion remain open under N2.

## 2026-10-18 (crease arcs) — the §4.5 domain certificate bounds a curved crease by the edge's ARC (ledger N96); **corpus 353C / 0W / 16E / 5EE / 0T over 374, P0005 / P0020 / R0070 ERROR → CORRECT**

Anchored on P0020 before choosing a mechanism (`YANG_452_PROBE`,
`YANG_S45_BOUNDARY_DOMAIN=census`, `YANG_T145_SWEEP_PROBE`, a temporary
dump of the face's loop): the four surviving T2 fires all name A:0, the
cylinder lateral of a circle boss ∩ 12-tooth gear, bounded by 226 short
flank-ellipse arcs. Each fire vertex lay between its two converged
neighbours in parameter order (no §4.5.3 reversal) and crossed a flank
plane 4.4 – 9.5 cm from that flank's 0.08 – 1.7 mm arc. `boundary_crease_crossed`
tested a conic crease on its whole conic (`CreaseExtent::Whole`) and a
circle crease on its whole circle; bounded by the arc, no fire remains on
P0020. On P0005 and R0070 the arc bound removes 22 / 245 off-arc crossings,
and their real in-arc failures (3 T2 + 3 T3; 90 T2 + 21 T3 + 34 T7) clear in
the §4.5.2 loop — at the third and first rung.
Release, 8 jobs, 900 s, wall 829.8 s: exactly three moves, the loud
ceiling's T2 rows P0005 (×6), P0020 (×4) and R0070 (×81); zero regressions,
zero detail drift. kernel-v2's P0025-corner pin (`#[ignore]`d 2026-10-16 as
"the missing §4.5.1 interior truncation") passes un-ignored. The open ERROR
tail is now P0015, P0029, P0045, P0056, P0061, R0049, F0064, F0067 (plus
the six C-series walls C0046 / C0107–C0109 / C0111 / C0113, P0026 and
R0023 — 16 rows).

## 2026-10-17 (C_p region, L1) — collected T1 failures and every T2 fire name the faces their C_p span traverses; **corpus 350C / 0W / 19E / 5EE / 0T, zero moves**

Spec `specs/yang_452_cp_region.md` §3 (matrix M-1's third gap): a
breadth-first walk from the failing point along the intersection polyline
(edges whose live triangles carry both inputs) through points that are not
successfully optimized, to the nearest ones that are (p_f, p_b). Wall
817.6 s; zero moves, zero detail drift. Active (`[cp-span]`,
`YANG_452_PROBE`): R0070 149 of 215 fire regions grew, P0005 9 / 63, R0049
3 / 3, P0056 6 / 6; P0020, P0061, P0045 none. The loud-ceiling worklist's
failures survive the paper's region at density 8 — their open mechanism is
the §4.5.1 boundary class (M-2 / M-3), not the region. *(Retracted
2026-10-18 for the T2 rows: the certificate read a curved crease as its
whole conic, ledger N96; with the arc bound P0005, P0020 and R0070 convert —
P0020's fires all false, P0005's and R0070's real fires cleared by the loop
once the false ones were gone.)*

## 2026-10-17 (Stage-2 complexity) — cherchi-rs detection and input prep at the reference's complexity (ledger N95); **corpus 350C / 0W / 19E / 5EE / 0T over 374, R0044 TIMEOUT → CORRECT, zero drift**

Measuring R0044's cost before designing §4.5.2 locality (matrix M-1) found
that the whole-op recompute was not what cost: `YANG_STAGE_TIME_PROBE=1`
(new, `boolean.rs` + `[s4-lap]` in Stage 4) and `CHERCHI_TIME_PROBE=1` (new,
`[cherchi-time]` / `[cherchi-lap]`) put 75 % of every run in cherchi-rs
Stage 2 — an O(n²) broad phase, every neighbour pair of the 100k-triangle
gear reported and re-certified in rationals (the reference reports only
`INTERSECT`, cinolib `ignore_if_valid_complex`), and two O(n²) linear
interners in input prep. All four now match the reference (N95).

| R0044 op 1 | Stage 2 before | after |
|---|---|---|
| natural, 100k tris | 39.2 s (detection 26.7 s, 604,277 pairs) | 3.0 s (detection 0.22 s, 542 pairs) |
| ×4 rung, 399k | 161 s | 33 s → interners (merge 4.85 s, dedup 22.9 s) removed |
| ×8 rung, 796k | 652.8 s | 162.7 s before the interners |

Two corpus runs (release, 8 jobs, 900 s): detection alone 350C / 0W / 19E /
5EE / 0T, wall 925.0 s, exactly one move (R0044 TIMEOUT → CORRECT, 664.5
s); with the interners the same score, wall 870.3 s, zero moves and zero
drift against the first, R0044 469.0 s. The yang-rs, kernel-v2 and
cherchi-rs suites and the sidecar parity oracles (`r0046_patch_label_parity`,
`stage0_operand_inputcheck`) pass.

**What is left on R0044** (natural run, 100k triangles; ×4 rung 396k): Stage
4 ≈ 20 s / 76 s, of which the §4.5.3 sweep is 22.0 s / 62.9 s — one
whole-mesh `compute_phase_a` per removal (0.17 s / 0.66 s each, ~100
removals). And the §4.5.2 region is every face of the gear (a planar cap
traversed by C_p has every flank in its one-ring), so each rung refines the
whole operand. Both are M-1 work (N62 OPEN).

## 2026-10-17 (F-2, F-3) — the §4.4.1 crossing refusal and the §4.5.3 exits name faces; **corpus 349C / 0W / 19E / 5EE / 1T over 374**

Compliance matrix F-2 and F-3 (`docs/audits/yang_2025_audit.md`): two places
where a known failure left Stage 4 without a site the §4.5.2 loop could
refine.

- **F-2.** `update_patches` refused a patch and `continue`d. Of its refusal
  classes (census 2026-10-17, `YANG_441_UPDATE_CENSUS`, verdict-identical
  run: ok 13,777 · `ChordDegradation` 2,302 / 151 cases · CDT
  `TriangulationFailed` 231 / 37 · `DegenerateInput` 77 / 38 · torus 81 /
  20 · mixed attribution 22 · boundary changed 15 · `ThetaUnwrap` 7 ·
  `DuplicateVertex` 4 · sphere 2) only `TriangulationFailed` — the patch's
  cycles CROSS in its chart — is the §4.5.4 illegal-output condition (spec
  `yang_441_phase2b_patch_update.md` §3); it now records a T3 site. The rest
  are gaps in the update itself (N2) that refinement cannot close.
- **F-3.** The §4.5.3 sweep's three exits: a reversal the 2·d_ε gate leaves
  in place at the fixed point records a new trigger T7 `ReversalUnresolved`
  (faces at p_r and the survivor); a removal that drops nothing records T7
  before its loud STOP; the `max_passes` STOP names the last reversed point
  instead of `u32::MAX` (T1).

**The site must name the faces C_p traverses, not the patch's own face.**
First form (own face only): 347C — R0011 and R0074 CORRECT → ERROR, the same
four planar-patch crossings returning every iteration while operand A's
region stayed empty (the crossing is made of intersection points both
meshes place). Corrected form: the faces at every vertex of the patch's
intersection edges — R0011 converges 4 → 2 → 0 sites and is adopted at ×8,
R0074 2 → 0; both CORRECT (probes, `YANG_452_PROBE=1`).

**Corpus (release, 8 jobs, 900 s; wall 1136.2 s): 349C / 0W / 19E / 5EE /
1T** — versus 350C one move: **R0044 SUPPORTED_CORRECT → TIMEOUT**. Alone it
is CORRECT in **1194.5 s CPU** (was ≈ 515 s): its natural run already fired
the loop (T6 ×6, T1 ×1), and the crossing sites add one rung (adopted at ×8
instead of ×4) — a whole-op recompute of a large region. That is the cost
of matrix M-1 (N62: the refined op is recomputed WHOLE, not "only in the
refined regions"), named here as M-1's first cost customer, not a
correctness move. T7 fired on one case (F0064, already ERROR); five ERROR
rows changed text only (F0064, F0067, P0056, P0061, R0049 — more sites
named).

## 2026-10-16 (the loud ceiling) — the §4.5.2 loop adopts only an EMPTY failure set; **corpus 350C / 0W / 19E / 5EE / 0T over 374, eight recorded failures that used to ship now STOP**

User sign-off ("yes, stop loudly at the ceiling"). Found by the
paper-ordered compliance matrix (`docs/audits/yang_2025_audit.md` F-1);
ledger N66 amendment. `refine_loop` no longer lets a natural body keep its
inventoried failures, and no longer adopts a refined body that still has
failures. Release, 8 jobs, 900 s, wall 1199.9 s.

| case | new verdict | surviving failure set | worklist pointer |
|---|---|---|---|
| P0005 | ERROR `RefinementExhausted` | T2 ×6 (`v226 left A:3 across edge 242`) | §4.5.1 interior half / §4.5.2 locality (matrix M-1, M-2) |
| P0020 | ERROR `RefinementExhausted` | T2 ×4 | same |
| R0049 | ERROR `RefinementExhausted` | T2 ×1 (`f_post=7.2e-6`) | gear corridor family (certificate spec §7) |
| R0070 | ERROR `RefinementExhausted` | T2 ×81 | gear corridor family |
| F0064 | ERROR `RefinementExhausted` | T6 ×2 + T2 ×2 (tris 3.3e-7 apart, exact surfaces crossing) | M-3 (tangency / sub-band contact) |
| F0067 | ERROR `RefinementExhausted` | T6 ×4 (2.0e-7 apart) | M-3 |
| P0015 | ERROR `RelocationCrossedCarrierVertex` | natural STOP, formerly masked by a refined body with failures | §4.5.2 locality |
| P0029 | ERROR `RelocationCrossedCarrierVertex` | same | same |

*(2026-10-18: the P0005, P0020 and R0070 rows' surviving T2 sets held
false fires — a curved crease tested on its whole conic, not the edge's arc,
ledger N96 — and all three are CORRECT again; their worklist pointers were
wrong.)*

Text drift, all three already ERROR, all now naming the yang-side cause:
P0045 (`OffCurveBeyondChordBand`, was kernel-v2 torus UV-CDT), P0056 and
P0061 (`RefinementExhausted` with T3 illegal intersections, were kernel-v2
loop / CDT ring rejections). The open P tail is now P0005, P0015, P0020,
P0029, P0045, P0056, P0061, plus R0049, R0070, F0064 and F0067.

Suites: two pins had relied on the old policy. yang-rs
`yr9_stage3_ssi::t5_stop_path_coincident_planes_is_loud` had a FIXTURE
bug the rule surfaced: its cube helper wound every loop clockwise about the
outward normal, the disjoint-union passthrough returned those faces
verbatim, and T3c reported all twelve inside-out. The helper was rewound;
all seven yr9 tests pass. kernel-v2 `s4_ellipse_pair_corner_chain` (P0025's
corner) leaves one T2 fire that shrinks at chord rate (1.7e-1 → 3.8e-2 →
1.0e-2). Measured with the plateau break disabled, Stage 1 then refuses the
×8 rebuild (chart chord budget), so the STOP is the loop's honest answer,
not a monitor artefact. The corner pin is `#[ignore]`d with that reason,
and `a_surviving_boundary_domain_fire_stops_at_the_ceiling` pins the loud
STOP.

## 2026-10-16 (Phase 2b, the band chart) — cylinder / cone bands rebuild through a cut-open periodic chart; **corpus 358C / 0W / 11E / 5EE / 0T, zero moves**

`ThetaUnwrap` refusals 392 → 7; rebuilt patches 14,797 → 15,141. First
measurement moved F0064 / F0067 CORRECT → ERROR at kernel-v2's loop pairing;
anchored (spec `yang_441_phase2b_patch_update.md` §9) to two latent defects
the band chart exposed — area-vector orientation of a closed band (noise) and
a construct-pass seam batch that changed its outer boundary — both fixed in
their own code; both cases CORRECT again. The yang-rs suites then caught a third the corpus did not: the rebuild's d(T) budget was the replaced triangles' max (a relocated band at d(T) 0.86 on a unit cylinder admitted a secant rebuild, −7 % volume on the corner-in-band pin) — now `min(old max, d_ε)`; corpus unchanged 358C (P0056 / P0061 face-id drift).

## 2026-10-16 (Phase 2b increment 1) — the §4.4.1 per-patch re-CDT is LIVE; **corpus 358C / 0W / 11E / 5EE / 0T, zero moves**

Every intersected patch the rebuild accepts (14,983 over the corpus) is
re-triangulated in its chart against its own cycles before the Stage-4
repairs (spec `yang_441_phase2b_patch_update.md` §7). The first measurement
moved F0064 and F0067 CORRECT → ERROR — a rebuilt patch exposed an edge its
neighbour did not pair (F0064: edge (1208, 1408) used twice in one direction
by B-faces 1 and 4) — and the directed-boundary postcondition (the paper's
"maps boundary curves to boundary curves") recovers both. Drifts, open tail:
P0056 now reads kernel-v2's `bounded cylinder patch must have exactly one
material-CCW loop` (FaceId 32; was `NonManifoldVertex` at vertex 40), P0061
the same CDT-ring text on FaceId 30. Wall 1079.3 s (was 1111.2 s).

## 2026-10-16 (Phase 2a-ii + Phase-0 knobs) — every §4.3 collapse carries CONTAINMENT; 32 kill switches deleted; **P0048 CONVERTED; corpus 358C / 0W / 11E / 5EE / 0T over 374**

Two changes, one run (release, 8 jobs, 900 s, wall 1111.2 s). (a) The Phase-0
knob policy (`specs/yang_faithful_cleanup.md` §4): the kill switches of 32
landed mechanisms and two gated-off experiments deleted with their
off-branches (net ≈ −775 lines; `docs/kernel_probe_registry.md`) — by
construction byte-identical. (b) The N47 coincident relocated-vertex weld
(`weld_coincident_relocated`) gains §4-I8 CONTAINMENT, the rule `subres`
(N56) and kernel-v2's KV15b already carry: the band alone never identifies
two vertices; the victim's carried surfaces must be contained in the
survivor's (the richer one survives; a mint is never the victim), and two
points neither of whose sets contains the other are two DISTINCT exact
points, both kept. Yang §4.3 removes a point "too close to another point on
the same loop" (`:535-536`) — a redundant sample of ONE curve.

Versus the Phase 2a-i run: **P0048 ERROR → SUPPORTED_CORRECT** and R0044
TIMEOUT → CORRECT (the 2a-i loaded-host TIMEOUT; the hoisted rank read is
in this build), nothing else moved, no detail drift. Attribution
(`YANG_MOVED_WELD_PROBE`, replay of `P0048.waffle`): the weld DECLINES two
pairs — `0/1` at 4.96e-8 (three surfaces each, neither set containing the
other) and `0/56` at 7.54e-8 (2 vs 3, not contained) — exactly the P0060
shape at the Stage-4 weld instead of the KV15b collapse; with containment
forced off (a temporary uncommitted switch) the replay returns P0048's
committed STOP, `output ellipse-arc endpoint does not lie on its ellipse`.
N55's `subfeature` merge is unchanged: its criterion is `TAU_WORK·(1+scale)`
— numerical IDENTITY, under which both positions lie on every surface either
carries, so containment holds by construction.

## 2026-10-16 (Phase 2a-i) — the §4.5.3 sweep takes the paper's ORDER; the victim ranking DELETED; **corpus 357C / 0W / 12E / 5EE / 0T, no case moved**

Cleanup Phase 2a, first half (`specs/yang_faithful_cleanup.md`; ledger N29
amendment 2026-10-16). The sweep walks each intersection curve C from an
endpoint and removes points in the paper's order (`:746-751`): `p_n` once a
later point of C is known to resolve the reversal, else `p_r`. C's endpoints —
a curve / pair change, a run end, or a vertex on ≥ 3 surfaces or a Stage-1
mint — are exact and never removed; that one definition replaces the
§3 / §3c / §3d / §3e ranking (`reversal_collapse_direction_ranked`,
`YANG_453_RANK`, deleted with the `YANG_453_PAIR` / `_SPAIR` / `_OVERTAKE`
kill switches).

Corpus (release, 8 jobs, 900 s, wall 1303.5 s on a host loaded by a parallel
test suite): every verdict and detail identical to canonical except **R0044
CORRECT → TIMEOUT (928.3 s CPU)**. Alone it measured 1003.7 s: the first draft
re-read every vertex's incidence rank by scanning the whole incidence map, per
loop vertex, per pass — quadratic on R0044's large loops. The rank is now read
once per pass; R0044 alone is **SUPPORTED_CORRECT in 515.5 s**, against
**510.2 s** at canonical HEAD (`ef5e7449`, a clean worktree) the same hour. The
rank read is the same set the draft computed, so every other verdict stands.
No case converted: the order matters only where a reversal's bad point is
`p_r` itself or two removals compete, and no canonical case had such a site
outcome change.

## 2026-10-15 (measurement: the Case-IV phantom boost OFF) — **355C / 0W / 14E**: it protects C0117 and F0088; Stage 3's solving failure now names its faces (F0088 recovers through the loop), C0117 waits for Phase 2

`phantom_min_rim_segments` (cross-operand cylinder pairs, `boolean_once`'s
rim boost) switched off for one corpus run (wall 1065.0 s): exactly C0117
and F0088 CORRECT → ERROR, nothing else moved.

- **F0088** — `Stage-3 SSI refinement failed for intersection edge (2, 292):
  AmbiguousCurve { candidates: 0, matched: 0 }`: two analytically disjoint
  cylinders whose chord bands overlapped, the paper's Case IV verbatim —
  "if there is no solution in one of the two parametric domains, we regard
  it as a solving failure" (§4.3 `:528-532`). The STOP was faceless, so the
  loop had nothing to refine. Stage 3's `SsiRefinementFailed` now names the
  faces of the triangles on its edge (`failures::note_ssi_failure`, pending,
  read only when the run ends in that error on that edge — T1); with the
  boost off F0088 is adopted at the loop's first ×2 (A:2, B:2). With the
  boost on it is a no-op on F0088 and costs C0109 (a loud-by-design wall
  with the same text) two cheap refinements before the monitor stops it.
- **C0117** — kernel-v2 `output face plane normal disagrees with its
  outer-loop Newell normal`. T3c names twelve output faces (loops winding
  against their material side, loops crossing) and the loop refines all
  three faces per operand — and the site count GROWS, 12 → 24 → 48 → 64,
  to the ceiling. The arm demands N = 315 on natural rims 10 / 8 (sagitta
  ∝ 1/N², so ≈ 32–40× density) against the loop's ceiling of 8 (raised to
  64 once in Phase 1a, cut back when P0005's gear climbed there on a
  CORRECT body). Refining further is not the paper's remedy anyway: its
  optimization RULES OUT a phantom (no point is added to the curve) and its
  in / out labels are per B-Rep patch, so a phantom mesh overlap never cuts
  a patch. Our exact arrangement cuts along the phantom before Stage 3
  sees it; the faithful replacement is Phase 2 (§4.4.1): a mesh curve with
  no SSI solution is not a patch boundary. The boost stays until then.

Canonical with the Stage-3 site (boost ON; release, 8 jobs, 900 s; wall
1081.2 s; case CPU 7,213 s): **357C / 0W / 12E / 5EE / 0T over 374** —
byte-identical categories and details to retirement 3.

## 2026-10-15 (retirement 3) — the rim × plane graze arm and its detect-then-refine retry DELETED; every non-manifold STOP names faces; T3c reads every face's edges; the pair / triple Newton floor reads the surface anchor; **P0042, P0043, P0053, P0055 CONVERTED; corpus 357C / 0W / 12E / 5EE / 0T over 374**

Cleanup step 2's third retirement. **Arm OFF, first measurement: 349C /
0W / 20E** — the arm protected four cases, and none of them was a gap in
the loop's refinement, all four were gaps in what the failure set NAMES:

| case | arm-off STOP | why the loop could not act | the faithful piece |
|---|---|---|---|
| P0029 | Stage-4 gate `s4-shell-euler`, χ = 1: rim chord (20,21) lying in the partner's cap plane, used 2 + 2 by A:1, B:0, B:2 | T4 named only UNPAIRED edges; a balanced over-covered edge is the gate's OTHER condition, so the site was faceless | T4 names an impossible-χ shell's over-covered edges' faces (`failures::euler_sites`) — refined ×4, adopted |
| P0017 | Stage-6 `s6-boundary-walk-deadend` | every Stage-5/6 `NonManifoldOutput` was faceless | T5 with faces: a raise names the input face of the patch being walked / emitted (`NonManifoldScope`, read only when the run ENDS in that error, so a recovered walk leaves nothing) — adopted at iter 2 |
| P0020 | Stage-6 `s6-wedge-walk-not-outgoing` | same | same — adopted watertight |
| R0032 | none in yang — kernel-v2 `TessellationFailed "surface-pair Newton projection did not converge"` | T3c skipped the non-chart (torus / cone) face, and on chart faces a failed projection was "undecided" | (i) T3c reads every face's EDGES, chart or not; (ii) the failed projection was a FLOOR bug in both crates: a torus × cone point converged in two steps then oscillated with the cone residual at 4.0e-13 against `8·ε·|seed|` = 3.0e-13 — the residual is measured from the apex 8.4e3 away, so it rounds at `max(|x|, |apex|)`. The floor is now `8·ε·max(|x|, |anchor|)` per residual in `relocate_onto_implicit_pair` / `_triple` and kernel-v2's `surface_pair_project` — the scale kernel-v2's strict on-surface checks already read (`validate::eval_floor_linear`); a SUM `|x| + |anchor|` was measured first and over-accepted a torus vertex kernel-v2's validator refused (`VertexOffSurface`, 6.6e-13 linear vs 5e-13) |

**Arm OFF with the three pieces: 357C / 0W / 12E / 5EE / 0T** (wall
1074.2 s) — the four hold and four more convert, zero regressions, zero
detail drift: P0042 and P0043 by the floor alone (their natural runs are
now clean, no loop entered — P0042's pinned STOP was literally
`relocate_onto_implicit_pair` returning None; P0043's endpoint-mix decline
attributed by elimination: unmoved in the first arm-off run, and the other
two pieces only ADD sites), P0053 and P0055 by T5's face (P0053's natural
run now STOPs at `s6-wedge-walk-not-outgoing` on B:2, adopted at iter 1;
P0055 `s6-boundary-walk-deadend` on B:2, adopted at iter 0).

Deleted: the retry in `boolean()` (gate, natural/refined improper counts,
adoption rule), `boolean_once`'s `refine_rim_plane` parameter and both arm
forms, and everything only they reached in `rim_junction.rs`
(`rim_plane_graze_n`, `rim_plane_graze_min_segments`,
`rim_plane_graze_local_rim_overrides`, `rim_plane_lens`, `RimAngleOverrides`,
`coaxial_rim_closure`, …; `YANG_195_LOCAL` gone), the unit tests of those
functions (`s195_rim_plane_graze.rs`, two `RimAngleOverrides::finish` tests,
the inline `coaxial_rim_closure` test), and a misplaced stale doc block.
Outcome pins stay; kernel-v2's §5k steep-tilt reproducer
(`s195_rim_plane_local_graze.rs`, `#[ignore]`d since 2026-10-09 at Stage-4
`split_cycle`) now BUILDS through the loop and is un-quarantined.
`n2_rim_mint_adversary`'s calibration read the retry's refined ring (az
31.62°); the baseline union now builds at its natural ring (az 34.62°) —
recalibrated, all nine adversary tests green.

Canonical (release, 8 jobs, 900 s; wall 1080.4 s; case CPU 7,267 s against
6,959 s): **357C / 0W / 12E / 5EE / 0T over 374** — identical to the arm-off
measurement; against the retirement-2 canonical exactly P0042 / P0043 /
P0053 / P0055 ERROR → CORRECT, zero regressions, zero detail drift. The 12
ERROR rows: the six C-series walls (C0046, C0107, C0108, C0109, C0111,
C0113), P0026 (adjudicated), R0023 (open, kernel-v2 cap segment face) and
the open tail P0045, P0048, P0056, P0061. **Cost follow-up (named):** R0019
341.6 → 735.8 s and R0044 282.0 → 544.5 s (both CORRECT both ways; the
retry paid ONE body-wide boost where the loop now iterates region by
region — stable over three runs, 715–748 s for R0019, 82 % of the budget;
R0085 829 → 538 s the other way). The F0064 convergence-monitor question
(the loop climbing to the ceiling on a failure it cannot resolve) is the
same family.

## 2026-10-15 (retirement 2) — the cylinder-pair graze / pinch arm and its N75 extent ladder DELETED; a refined run's faceless STOP re-refines the same region; **C0118 and P0051 CONVERTED; corpus 353C / 0W / 16E / 5EE / 0T over 374**

Cleanup step 2's second retirement: `graze_min_rim_segments` (Case-III
graze, Case-V pinch, the N75 finite-extent ladder, and the
`SubSagittaGrazeIntersection` STOP it raised) is removed from
`boolean_once`'s rim-density boost, with everything only it reached and the
unit tests of those functions (net −647 lines in `rim_junction.rs`, twenty
tests in `m5_case_iii.rs`; `YANG_172_EXTENT` gone; the error variant stays
for API stability, no longer raised). Outcome pins stay: kernel-v2's two
P0021 pins (default path / ladder on) are now one, the fused body.

**One loop rule had to change.** kernel-v2's two-op P0034 pin (boss −
skew cutter, two curve loops 5.3e-6 apart) failed with the arm gone: T3c
named the bridging pair edges, ×2 still bridged, ×4 reassembled
non-manifold with NO face named — and the loop stopped ("nothing to
refine"), leaving the natural body for kernel-v2 to refuse. A refined run
that STOPs without naming a face is the failure PERSISTING in the region
being refined — "repeated if optimization failure persists" (`:650-652`) —
so it now refines that region again; ×8 is adopted. The natural run's
faceless STOP still has nothing to refine.

Corpus (release, 8 jobs, 900 s; wall 1037.8 s; case CPU 6,959 s): 353C /
0W / 16E / 5EE / 0T — against the T3c-pair canonical exactly C0118 and
P0051 ERROR → CORRECT and P0026's text drift (still its loud minted-tangency
STOP); the loop rule moves no corpus case. **C0118 leaves the seven
loud-by-design C walls**: its oracles expect a successful rebuild (χ 2,
volume 2.5604 ± 5 %) and now get it — one fused lump, not the feared
unfused two. Smoke pins C0118 / P0051 → SupportedCorrect.

## 2026-10-15 (T3c, surface-pair edges) — T3c reads `SurfacePair` edges as kernel-v2 does; with it the cylinder-pair graze / pinch arm OFF reads **353C / 0W / 16E** — P0034 holds through the loop, C0118 and P0051 convert

T3c's named gap closes for `SurfacePair` edges: `sample_output_edge` bisects
a pair edge's chord, Newton-projecting each midpoint onto BOTH surfaces
(`relocate_onto_implicit_pair`), and the edge is a site when a projection
moves at least the chord's length or the sag never falls within 16
bisections — its two ends lie on different branches (kernel-v2's "surface-
pair projection left the chord neighborhood" / "refinement depth cap
exceeded"); faces carrying pair edges now get the crossing and orientation
checks too. Anchor: P0034 with the arm off — `output face 2, edge 30: a
surface-pair edge leaves its chord neighbourhood (chord 1.384e-4,
projection 2.470e-4)`; the loop's ×2 run is adopted.

| run | score | wall | moves vs the retirement canonical (351C) |
|---|---|---|---|
| arm ON (canonical) | 351C / 0W / 18E / 5EE / 0T | 1045.4 s | none, zero drift |
| arm OFF (temporary switch) | 353C / 0W / 16E / 5EE / 0T | 1032.5 s | C0118 ERROR → CORRECT (its oracles: rebuild succeeds, χ 2, volume 2.5604 ± 5 % — all pass; its "must reject loudly" was the wrong-topology graze, which the arm's own boost produced), P0051 ERROR → CORRECT, P0026 drift (still the minted tangency's loud STOP); P0034 stays CORRECT |

Case CPU 7,023 s (on) / 6,954 s (off). The arm's retirement is next.

## 2026-10-14 (measurement) — the cylinder-pair graze / pinch arm (`graze_min_rim_segments`) OFF: 352C / 0W / 17E — it protects ONE case (P0034) and BLOCKS two (C0118, P0051); not retirable until yang sees P0034's class

**Measurement, not a change** (a temporary uncommitted switch dropping
`graze_min_rim_segments` — Case III graze, Case V pinch, the N75 extent
ladder — from `boolean_once`'s rim-density boost; release, 8 jobs, 900 s,
wall 1028.3 s), against the canonical 351C / 0W / 18E:

| case | arm on | arm off | reading |
|---|---|---|---|
| P0034 | CORRECT | ERROR — kernel-v2 `TessellationFailed { FaceId(27), "surface-pair projection left the chord neighborhood" }` | the pinch verdict's own conversion (two loops of one cylinder × cylinder curve 5.3e-6 apart; the natural chord mesh bridges them). With the arm off yang emits a `SurfacePair` edge whose chord bridges the two branches and its failure set is EMPTY: T3c skips `SurfacePair` edges (named gap). |
| C0118 | ERROR (a "loud-by-design" C wall: perpendicular cylinders grazing 1e-8 deep, "must reject loudly") | CORRECT, all checks passed | the arm's boost was what produced the loud wall; without it the sub-resolution graze passes. Needs adjudication: is the emitted body the right answer to a 1e-8 graze (below TAU_MODEL)? |
| P0051 | ERROR (open tail) | CORRECT | converts with the boost gone |
| P0026 | ERROR | ERROR, new text (`LocalRefinementRequired` at vertex 9) | the minted tangency, still loud |

Next increment: T3c's `SurfacePair` gap — read a pair edge as kernel-v2
does (samples Newton-projected onto both surfaces) and fire when they leave
the chord neighbourhood or the edge's two ends lie on different branches.
Then this arm's retirement converts P0051 and (after adjudication) C0118.

## 2026-10-14 (retirement) — the §4.3.3 arm cluster (wedge, pierce dip, segment-face graze, edge graze) is DELETED; corpus **351C / 0W / 18E / 5EE / 0T over 374**, identical to the arms-off measurement

Cleanup step 2, the first retirement (`specs/yang_faithful_cleanup.md`
§2a). The T3c measurement showed the corpus at 351C with the cluster off;
this commit removes it: the `boolean_once` call, the entry
`edge_graze_local_rim_overrides`, its sites, the pierce-dip demand, the
wedge risk intervals and azimuth spans, the test-only segment-face demand
and cylinder clearance, the kill switch `YANG_433_GUARD`, and the unit tests
of those functions (net −1,376 lines). The outcome pins stay and now pass
through the loop: kernel-v2's P0021 pins, test-harness's P0013 pin (its
switch-setting removed), the smoke categories.

Corpus (release, 8 jobs, 900 s; wall 1092.4 s, with the yang-rs and
kernel-v2 suites running beside it): 351C / 0W / 18E / 5EE / 0T — against
the arms-off run zero moves and zero detail drift; against the arms-on T3c
run one detail drift (P0048, open tail, as measured). Summed case CPU
7,419 s, inflated by the concurrent suites (median per-case ratio against
the quiet arms-off run 1.028; the arms-off run, the same production path,
read 6,957 s and wall 1034.1 s).

**Follow-up — F0064's rebuild doubled under T6 (open).** F0064's last union
carries two real T6 crossings at B's cap rim (radius 0.1691) that the loop
cannot resolve by the ceiling (density 8); its failure set changes shape
every iteration, so the convergence monitor (set recurrence) never stops it
early and the natural body stands after three full re-runs: native 47.7 s →
~97 s. In WASM that put the relay GUI test `agent-authoring.spec.js` G2
(which waits for this rebuild) at its 240 s limit — it failed on three CI
runs of five from the T6 landing on; the wait now doubles with the cost.
The open question is the loop's, not the test's: whether a site pinned in
place through two doublings is the paper's "optimization failure
persists" (refine on) or a non-convergence the monitor should name.

## 2026-10-14 (T3c) — the output-level §4.5.4 check WITHIN one face; the rim × plane retry may no longer adopt an invalid body; with the §4.3.3 arm cluster OFF the corpus now holds at **351C / 0W / 18E / 5EE / 0T over 374** — the cluster protects nothing

**What the arms-off measurement asked for.** P0044 and P0047 failed with
the §4.3.3 arms off while yang's failure set was empty: kernel-v2 alone
rejected their emitted B-Reps. Anchored with kernel-v2's own probes: P0047's
prism side carries the cut cylinder's ellipse arc, which bulges past the
face's own straight edge and crosses back — a self-intersecting loop
(`KV2_RING_PROVENANCE`, `KV2_RING_REJECT_PROBE`); P0044's cut-cylinder
patch has ONE loop that winds against its material side
(`KV2_CYLPATCH_PROBE`: wrap 0, area2 < 0, no material-CCW loop). Both are
§4.5.4 (`:752-758`) inside one face — T3b only compares two faces.
`failures::output_loop_crossings` (spec `yang_452_refinement_loop.md` §3
"T3c") reads every emitted face's loops on their exact curves in the face's
chart (plane, unrolled cylinder) and fires on a crossing or a mis-wound
loop. P0044 additionally needed the rim × plane graze retry (`boolean()`,
before the loop) to stop adopting a body with output-level sites: it had
returned the very body kernel-v2 rejected and pre-empted the loop.

| run | score | wall | moves vs the T6 landing (351C) |
|---|---|---|---|
| arms ON (canonical) | 351C / 0W / 18E / 5EE / 0T | 1040.5 s | none; detail drift P0056 (same `NonManifoldVertex` point, renumbered — the retry's body is refused, the natural stands) and P0061 (`InvalidBooleanOutput` χ → `ring rejected by CDT`: T3c names five crossing faces, the loop reaches the ceiling, the natural stands) |
| arms OFF (`YANG_433_GUARD=0`) | 351C / 0W / 18E / 5EE / 0T | 1034.1 s | none vs arms ON; P0044 and P0047 convert through T3c + the loop; detail drift P0048 (open tail, a new wall text) |

Summed case CPU 6,840 s → 6,901 s (+0.9 %). The cluster — wedge, pierce
dip, segment-face graze, edge graze (cleanup §2a) — is now redundant on the
corpus; its retirement is the next commit, with its own corpus run.

## 2026-10-14 (Phase 1f) — T6, the §4.3 near-miss check, lands as a §4.5.2 loop trigger; P0049 CONVERTED through it; R0023 moves UNSUPPORTED → ERROR one op earlier (anchored, open); corpus **351C / 0W / 18E / 5EE / 0T over 374** (wall 1035.9 s)

**The paper's detection after the arrangement** (`refs/text/yang2025_hybrid_boolean.txt:525-530`:
"if the two meshes do not intersect but are within the distance tolerance
d_ε, there is a tangent point, or a small loop, or no intersection"), as
the arm measurement above asked. Spec `specs/yang_452_refinement_loop.md`
§3 "T6 as built": a cross-operand pair of DISJOINT mesh triangles whose
exact surfaces cross deeper than the model band (refined, size-matched leaf
pieces intersect and reach past each other's exact surfaces on both sides),
which the arrangement joined nowhere in the two triangles' one-rings, is a
missed intersection naming both faces; the loop refines them. The one-ring
capture runs FIRST.

Corpus (release, 8 jobs, 900 s; wall 1035.9 s) against the Phase 1c
canonical 350C / 0W / 18E / 5EE / 0T + 1U (wall 967.6 s):

| case | before | after | reading |
|---|---|---|---|
| P0049 | ERROR `SelfIntersectingBooleanOutput { 31 × 34 }` | CORRECT | T6 names two missed crossings (faces A6×B6, A7×B6) on the natural subtract; the loop's ×2 run adds three domain fires, its ×4 run clears everything and is adopted |
| R0023 | UNSUPPORTED (coplanar wall at op 3) | ERROR at op 2: kernel-v2 `TessellationFailed { FaceId(9), "outer loop has fewer than 3 vertices" }` | T6 names a real crossing at the 0.131-deep sliver; the loop's ×4 body carries each cap's sliver as TWO coplanar circular-segment faces on the r = 150.39 rim (chord 12.56) where the natural body had one, and kernel-v2's planar tessellator samples one to its two chord endpoints. Loud. Open: a correct split or a duplicated region, and why kernel-v2 drops a 4.8° arc's interior samples |

Zero detail drift elsewhere. Summed per-case CPU 6,468 s → 6,840 s (+5.8 %),
led by R0085 751.8 → 818.8 s (its gear × 289° tube census is 19.5 s per run)
and F0064 47.7 → 97.3 s (two real crossings at B's cap rim, shallower than
A's chord sagitta: the loop climbs to the ceiling, cannot resolve them, and
the natural body stands — faithful, and paid).

Six drafts were measured wrong on the way and are recorded in the spec's
table (metric capture, circumradius deviation bound, refining intersecting
pairs, within-band contact, capture after the search, plane-extension
depth), plus a T4 extension (overloaded edges / pinched vertices on the
emitted body) that regressed F0060 with 446 sites on a legitimately
edge-doubled tangency-seam mesh and was removed. Kernel-v2's P0021
default-path pin now asserts the fused body: with the N75 extent arm off,
T6 names the razor lens and the loop fuses the pair.

**The arms-off run (measured the same day, `YANG_433_GUARD=0`, wall
1048.1 s): 349C / 0W / 20E / 5EE / 0T** — against the arms-on 351C, exactly
P0044 and P0047 move CORRECT → ERROR, with the same kernel-v2 texts as the
morning's measurement (`CurvedGeometryMismatch … exactly one material-CCW
loop`; `ring rejected by CDT`). R0023 reads ERROR either way, so its morning
false green is gone. **T6 does not see them, and by construction should
not:** on each failing subtract the census refines NOTHING (`YANG_T6_COST_PROBE`:
every candidate is coarse-rejected, coarse-intersecting, or captured in its
one-rings — P0044 16–18 skipped, P0047 6–21). The meshes DID meet there and
the arrangement joined them; the defect is a MIS-joined intersection whose
Stage 4–6 output is a B-Rep yang-rs emits with an empty failure set and only
kernel-v2's patch / ring checks reject. That is not §4.3's near-miss but an
invalid output region — the paper's remedy is the same §4.5.2 loop, the
missing piece is a yang-side trigger that sees the invalid region (T3b's
output-level curve crossings do not fire here). The wedge / pierce-dip /
edge-graze arms therefore cannot retire on T6 alone; the next increment is
that trigger, anchored on P0044 (cylinder patch with ≠ 1 material-CCW loop)
and P0047 (a CDT-rejected ring).

## 2026-10-14 (arm measurement) — the §4.3.3 edge-graze cluster off with the loop on protects exactly TWO cases (P0044, P0047); R0023's apparent conversion is the pre-P0057 false green; the class the arms predict is a mesh that MISSES an intersection, for which yang has no trigger — the paper's §4.3 near-miss check (T6) is the next increment

**Measurement, not a change** (`specs/yang_452_refinement_loop.md` §3 "T6",
§7). Corpus (release, 8 jobs, 900 s; wall 972.7 s) with `YANG_433_GUARD=0`
— the wedge, pierce-dip, segment-face-graze and edge-graze arms off — and
the loop on, against the Phase 1c baseline 350C / 0W / 18E:

| case | with the cluster | without it | reading |
|---|---|---|---|
| P0044 | CORRECT | ERROR `CurvedGeometryMismatch … exactly one material-CCW loop` (kernel-v2) | the wedge class: yang emitted a wrong solid with an empty failure set |
| P0047 | CORRECT | ERROR `TessellationFailed … ring rejected by CDT` (kernel-v2) | same |
| R0023 | UNSUPPORTED (honest, P0057) | "CORRECT, all checks passed" | FALSE GREEN: its oracles are watertightness, Euler 2, positive volume and monotonicity — no exact volume; the N = 11 mesh swallows the 0.131-deep sliver again |
| P0013, P0031, P0054, P0057, P0058, … | CORRECT | CORRECT | recovered by the loop (T1 / T2 fire) |

`YANG_452_PROBE` on the three movers prints NOTHING: the loop never ran,
because the natural run's failure set was empty. The defect of this class is
a mesh that misses an intersection the exact surfaces have — nothing fails
in Stages 2–6, the output is a valid B-Rep of the wrong solid, and only
kernel-v2's render-resolution gate (or no gate at all, R0023) notices. Every
Stage-1 arm in cleanup §2a is a PREDICTION of this class made before the
arrangement. The paper's own mechanism is a DETECTION after it: §4.3,
*"If the two meshes do not intersect but are within the distance tolerance
d_ε, there is a tangent point, or a small loop, or no intersection between
the surfaces. We use Newton's method to solve such cases"* (`:525-530`).
That is **T6**: for every cross-operand triangle pair within d_ε that the
arrangement left disjoint, the two faces' exact surfaces (closed form —
N7's substitution for the Newton) say whether their intersection passes
within d_ε of the pair inside both faces' domains; if so the mesh missed a
real intersection there, and the site names both faces for the loop. The
project already has the pieces: `shell_contact::triangle_distance` (the
§4.3.1 2d_ε shell census of P0030), `ssi_rs::intersect`, the boundary
domain certificate's face-side test. **Phase 1f builds T6; the nine arms
retire after it, one per corpus run (§7).** No arm was removed today; the
canonical corpus stays 350C / 0W / 18E / 5EE / 0T + 1U over 374.

## 2026-10-14 (Phase 1c) — the ONE §4.5.2 refinement loop lands and replaces both whole-op ladders and the lens; P0046, P0050, P0052, P0062 CONVERTED through it; N62 RESOLVED; corpus **350C / 0W / 18E / 5EE / 0T + 1U over 374** (wall 967.6 s, below the baseline's 971.5 s)

**The paper's mechanism replaces three substitutes.** Phase 1c of
`specs/yang_faithful_cleanup.md`; spec `specs/yang_452_refinement_loop.md`
§6 (the rule), §6.0.1 (the convergence monitor), §6.3 (T3b). *"The failed
areas will undergo local intersection handling or local mesh refinement
until all the failures are resolved"* (`:309-312`); *"we increase the mesh
resolution of the parametric surfaces associated with the erroneous
regions … and the neighbors of a ring of them … repeated if optimization
failure persists"* (`:646-668`).

- **`boolean::refine_loop`.** The natural run's failure set (T1 Stage-4
  non-convergence, T2 boundary-domain fires, T4 non-manifold mesh — at the
  gate and on the emitted body — T5 reassembly STOPs, T3b two faces' exact
  boundary curves crossing on one quadric) names input faces; those faces
  plus one ring are refined — density ×2 per face (`BRep::refined_by`), the
  under-resolution certificate naming the first rung (`density_for_demand`,
  k = next power of two ≥ √f) — and the op re-runs until the set is empty.
  Convergence monitor: a failure set that RETURNS to any earlier one is
  non-convergence (first return tolerated — P0031 clears at ×4 — second
  ends the loop); the ceiling is density 8, the old d_ε/64 expressed as a
  density. A natural body that emitted stands when the loop cannot better
  it; a natural STOP is replaced by the first watertight refined body.
- **Deleted:** `refine_452` (the whole-op STOP ladder), `refine_452_domain`
  (the domain ladder), the apex-centred lens (`domain_fire_local_rim_overrides`,
  `coaxial_circle_closure_with_arcs`, `LOCAL_452_STEP_DIVISORS`,
  `LOCAL_452_MAX_SAMPLES_PER_N`, `RimAngleOverrides::retain_closures`), the
  rung tables (`refine_452_rounds*`, `REFINE_452_ROUNDS`,
  `REFINE_452_MAX_FACTOR`), the op-wide rung (`with_refined_chord`,
  `BRep::retessellated_at_current_d_eps`), the unread half of the
  domain-fire channel, the knobs `YANG_452_REFINE` / `YANG_452_LOCAL` /
  `YANG_452_ROUNDS`, and the pins of those mechanisms (`s452_chord_refine.rs`,
  `s452_domain_lens.rs`). The rim×plane retry pass stays before the loop
  until its own arm step. **N62 → RESOLVED.**
- **Converted, each attributed with `YANG_452_PROBE`:** P0046 (2 fires,
  adopted at the second iteration), P0050 (2 fires, third), P0052 (1 fire,
  first), P0062 (3 fires, second) — three of them the "CDT ring reject" rows,
  P0052 the `surface-pair Newton projection did not converge` row; all four
  are boundary-domain fires the old domain ladder's fixed `[2, 4]` and the
  lens's one closure could not clear and the loop's per-face doublings do.
  P0061's first op converts the same way (adopted at the third iteration);
  a later op of its chain still STOPs (`InvalidBooleanOutput`, Euler
  characteristic) — the detail drift.
- **Three corpus runs to land it, each a rule learned.** Run 1 (wall
  1154.9 s): the same four moves, but P0026's minted tangency climbed to
  the then-ceiling for 483 s (was 3.3 s) and P0042 / P0043 for 38 s each —
  a STOP whose failure set never changes is the paper's non-convergence as
  much as an emitted body's: the monitor now applies to both paths and
  compares the SET (triggers + faces), so P0039's site moving from tooth
  corner to tooth corner still counts as progress. Run 2 (wall 985.2 s):
  P0005's second op oscillated between two sets of gear-tooth fires for
  81.9 s — the monitor compares against EVERY earlier signature. And the
  ceiling I had written in Phase 1a, `FACE_REFINE_MAX = 64`, read the old
  d_ε/64 divisor as a density; d_ε/64 is density √64 = 8 — corrected, no
  new constant. Run 3 is the landing. Two pins did their job on the way:
  `n2_rim_mint_adversary`'s ×1e-2 fixture caught the loop adopting a body
  that passed the Stage-4 gate and emitted 18 unpaired half-edges (T4 is
  now read on the emitted body too), and kernel-v2's P0031 geometry pin
  caught the first monitor stopping one plateau too early.

**Corpus (release, 8 jobs, 900 s; wall 967.6 s): 350C / 0W / 18E / 5EE / 0T
+ 1U over 374** — versus 346C / 0W / 22E exactly FOUR moves, P0046 / P0050 /
P0052 / P0062 ERROR → SUPPORTED_CORRECT, zero regressions, one detail drift
(P0061). Per-case wall sum 6429 → 6468 s (+0.6 %); the largest costs R0085
+37.6 s and R0070 +19.0 s (gear fires refined to the ceiling, then the
natural body stands). yang-rs 1518 / 0, kernel-v2 865 / 0, cherchi-rs
687 / 0. The 18 ERROR rows are the seven C-series walls, P0026 and the open
tail P0042, P0043, P0045, P0048, P0049, P0051, P0053, P0055, P0056, P0061.
Next: the Stage-1 arms retire one per corpus run, wedge first
(`specs/yang_452_refinement_loop.md` §7).

## 2026-10-14 (Phase 1e) — the §4.5.4 census is affordable on every result and is NOT a loop trigger yet: a shared AABB octree is its broad phase, and the real measurement shows every improper pair on CORRECT outputs is a transversal chord crossing the paper's §4.4.1 would have retriangulated away; corpus byte-identical **346C / 0W / 22E / 5EE / 0T + 1U over 374**

**Faithful, no deviation; byte-identical by construction.** Phase 1e of
`specs/yang_faithful_cleanup.md`, spec `specs/yang_452_refinement_loop.md`
§3 (T3 row) and §10 step 4.

- **Landed.** `cherchi_rs::aabb_tree::AabbTree` — the labeling octree's
  deterministic rules (depth 8, leaf split 16, duplication budget 2, fixed
  octant order, inclusive overlap, sorted deduped queries) as ONE shared
  implementation; `labeling::TriOctree` is now a wrapper over it.
  `detect_improper_contacts` takes `AabbTree::overlapping_pairs()` as its
  broad phase; the pre-1e sweep on min-x is kept under `#[cfg(test)]` as the
  oracle (`tree_and_sweep_broad_phases_agree`: identical improper and
  unresolved pair sets on three seeded soups), plus the `#[ignore]`d
  `broad_phase_cost_census`. The report gains `kinds` (`ImproperKind::
  {Transversal, Coplanar}` per pair). cherchi-rs 687 / 0 over 18 binaries;
  the reference-parity suites unchanged.
- **Measured (release).** Synthetic soups: tree ≈ sweep (0.067 s vs 0.092 s
  at 60 000 triangles) — the sweep was NOT the cost. Real outputs
  (`YANG_SELFX_COST_PROBE=1`, a print-only probe): F0090's 30 subtracts grow
  82 → 11 642 triangles and the census 0.001 → 1.50 s per op (≈ 18 s on a
  184.6 s case); R0019 14 674 triangles 0.043 s; R0081 105 752 triangles
  0.537 s. **An always-on §4.5.4 scan is affordable.**
- **The finding that re-sequences T3.** Those SUPPORTED_CORRECT outputs carry
  improper pairs — R0019 217, F0090 1–2 per op — and EVERY one is a
  TRANSVERSAL crossing: cross-face pairs (plane cap × cylinder / cone chord,
  R0019 ×197, all of F0090's) are the Stage-4 mesh's own chords crossing
  beside a relocated intersection curve; same-face pairs (R0019 ×20, one
  relocated vertex pulled a triangle across its own fan) are folds the mesh
  takes because §4.4.1 never retriangulates after relocation. The B-Rep is
  correct because its emission does not rest on the mesh's local validity.
  The project measured this once before — `yang_173_selfx_detector.md` §6
  (2026-07-17): 53 cases, 33 CORRECT — and built kernel-v2's
  render-resolution gate as the output-level layer. Consequence, now written
  into the loop's rule: the mesh census stays a RECORD until Phase 2 (§4.4.1)
  makes the mesh valid; the class the Stage-1 arms protect (two faces'
  exact boundary curves crossing on one surface — P0057's lens, the wedge
  trio) gets an OUTPUT-level check **T3b** in 1c: planar section × planar
  section on one quadric is a line × quadric root pair, illegal iff strictly
  inside both edges' parameter spans.

**Corpus (release, 8 jobs, 900 s; wall 971.5 s): 346C / 0W / 22E / 5EE / 0T
+ 1U over 374** — versus the Phase 1b baseline ZERO category moves and ZERO
detail drift. yang-rs 1528 / 0. Next: 1c, the loop on T1 / T2 / T4 / T5 +
T3b, replacing the three remedies in `boolean()`.

## 2026-10-14 (Phase 1b) — the §4.5 failure SET with faces: `boolean::failures` records every trigger where it is detected, with the input faces at its site; corpus byte-identical **346C / 0W / 22E / 5EE / 0T + 1U over 374**

**Faithful, no deviation; record-only.** Phase 1b of
`specs/yang_faithful_cleanup.md`, spec `specs/yang_452_refinement_loop.md`
§3–§4 and §10 step 2. The paper refines "the parametric surfaces associated
with the erroneous regions … those traversed by C_p and the neighbors of a
ring of them" (`:659-668`), so every failure must name FACES — and today's
STOPs name a vertex (`Stage4RegionInvalid`), a triangle
(`FaceResolutionFailed`) or nothing (`NonManifoldOutput`), on a mesh that is
gone by the time `boolean` sees the error. The remedy is the channel the
boundary-domain certificate already uses for its `DomainFire`s: a
thread-local record, reset at every `boolean_once`, pushed to at the point of
DETECTION with mesh and attribution in hand.

- **T1** (§4.5 `:646-648`): the Stage-4 wrapper records the STOP'd vertex's
  incident faces (`faces_at_vertex`) on the mesh as the inner pass left it; a
  sentinel vertex records no face.
- **T2**: every `DomainFire` is a site with its `incident` faces.
- **T4** (§4.4.3): the watertightness gate records each non-manifold seam
  region's attribution keys (`detect_nonmanifold_seams`).
- **T3** (§4.5.4 `:752-758`): computed on an EMITTED body —
  `illegal_intersection_sites` maps every improper triangle pair of
  `detect_improper_contacts` to the two triangles' input faces.
- `failures(result)` = recorded ∪ T3, or one faceless `ReassemblyStop` for
  an error nobody recorded — a STOP is never silently an empty set.
- `region(sites, a, b)` = the named faces plus every face sharing a B-Rep
  VERTEX with one (yang's `LineSegment` edges are one copy per loop, so edge
  adjacency would miss straight-edge neighbours).

Pins `tests_unit/s452_failure_sites.rs` (seven). yang-rs release suite
1528 / 0; clippy and fmt clean. The 1e design (a tree broad phase so T3 can
run on every result; the sweep-on-x census degenerates on F0090 / R0019 /
R0081) is recorded in the spec.

**Corpus (release, 8 jobs, 900 s; wall 971.8 s): 346C / 0W / 22E / 5EE / 0T
+ 1U over 374** — versus the Phase 1a baseline ZERO category moves and ZERO
detail drift. Next: 1e (the census broad phase), then 1c (the loop).

## 2026-10-14 (Phase 1a) — the §4.5.2 refinement UNIT lands as a standing per-face map: `BRep::face_refine` / `refined_at` (density ×2 per face, the paper's own iteration step); corpus byte-identical **346C / 0W / 22E / 5EE / 0T + 1U over 374**

**Faithful, no deviation; no production reader yet.** Phase 1a of
`specs/yang_faithful_cleanup.md`, spec `specs/yang_452_refinement_loop.md`
§5 and §10 step 1. The paper refines "the parametric surfaces associated
with the erroneous regions" (`:659-663`) by the same step its discretization
uses — *"each iteration of our method increases the mesh density by 2×"*
(`:365-366`). Stage 1 now carries that step as a STANDING per-face density
multiplier `k` (`FaceRefine`, a power of two, ceiling `FACE_REFINE_MAX = 64`),
and a face at factor `k` has chord bound `d_ε / k²`:

- every circle rim's ring is `n_seg · k_e`, `k_e` the max over the edge's
  incident faces (`edge_refine_factors`) — a shared rim takes the finer
  face's ring, and the band between two rims of different `k` is the
  azimuth zipper's (P0044's primitive is what makes per-face refinement
  legal geometry); arcs and ellipse chains follow the same rule;
- the cylinder chart reads `demand = min(self-contact demand, budget / k²)`
  and a rim step of `2π / (n_seg · k)`; the torus patch and the sphere read
  their own bound `/ k²`;
- the map is threaded through every `from_topology*` rebuild and Stage 0's
  ring readers (`stage1_tessellate_with_rim_overrides_refined`), so a
  refined rim stays conformal across a coplanar overlay;
- `BRep::refined_at(faces)` doubles the named faces and saturates at the
  ceiling; an empty request is the byte-identical identity.

Not yet covered, named in the spec: the holed-cone chart (reads no budget
at all today) and the hyperbola chain. Pins `tests_unit/s452_face_refine.rs`
(six). yang-rs release suite 1521 / 0 across 76 binaries; clippy and fmt
clean.

**Corpus (release, 8 jobs, 900 s; wall 962.5 s): 346C / 0W / 22E / 5EE / 0T
+ 1U over 374** — versus the Phase 0 baseline ZERO category moves and ZERO
detail drift, as the landing sequence requires of a primitive with no
production reader. Next: 1b, the trigger set `failures(out)` (T1–T5) with
face attribution; 1c, the loop.

## 2026-10-14 (Phase 0) — the faithful cleanup begins: governance A15.7, forty-five deviations re-graded DELEGATED, eleven gated-off experiments and the dead machinery behind them deleted (net −7,216 lines); corpus byte-identical **346C / 0W / 22E / 5EE / 0T + 1U over 374**

**No mechanism changed; faithful, no deviation.** This is bookkeeping and
deletion only, Phase 0 of `specs/yang_faithful_cleanup.md` (the plan of
record, written today under the user's directive *"ad hoc patches will
destroy a kernel like this. the fixes must be principled. the principles
are the paper"*).

- **Governance.** `ARCHITECTURAL_INVARIANTS.md` A15.7 "a delegation is not
  a signature": the 2026-07-17 "no opinion on A B C" batch that made
  forty-three ledger entries PERMANENT was a delegation; those entries plus
  N57 and N62 are now `DELEGATED` (open debt) in `docs/yang_deviations.md`,
  whose status index reads 2 OPEN + 45 DELEGATED + 1 PROPOSED. The ledger's
  catch-up table maps every conversion of 2026-10-08 → 10-14 to the entry it
  amended or marks it faithful with a paper cite.
- **The P2 same-commit rule is now mechanical.** `.githooks/pre-commit`
  check 3 blocks a commit touching `crates/yang-rs/src` or kernel-v2's
  boolean unless `docs/yang_deviations.md` is staged or this ledger gains a
  "faithful, no deviation" line (`SKIP_LEDGER_CHECK=1` for a mechanism-free
  refactor).
- **Deleted** (every unset path kept verbatim): the gates
  `YANG_MESHUP_ENABLE`, `YANG_MESHUP_RECDT`, `YANG_N2_RECDT_ENABLE`,
  `YANG_441_BOUNDARY_EXIT` / `_INPUT_REFINE` / `_CORNER_MERGE` / `_RIM_TRIM`,
  `YANG_S4_FIG11_MERGE`, `YANG_452_REQUIRE_CLEAN`, `YANG_S4_FOLD_RISK`, and
  with them `replan_degenerate_cylinder_patches`,
  `remesh_nonmanifold_patches`, `run_meshup_splice_passes`,
  `weld_f32_render_twins` (+ `n50_f32_render_twin.rs`), the `stage4_splice`
  loop, all of `stage4_update` but `Patch`, the I2c input-edge refinement,
  and the N2-3a fold-risk PLANNER (`rank_fold_risks`, `classify_folds`, …);
  the selector layer the live Fig-11 merge reads (`fold_merge_sites_censused`,
  `run_absorption_sites`, `RehomeCandidate`, …) stays. Ten gates kept as
  print-only probes. 71 tests on deleted code removed, none added; yang-rs
  lib 1076 / 0, 75 integration binaries 0 failed; clippy clean with two
  pre-existing `dead_code` allowances gone.
- **Phase-1 design written:** `specs/yang_452_refinement_loop.md` — one
  §4.5.2 loop with one trigger set (T1 Stage-4 non-convergence, T2
  boundary-domain fires, T3 §4.5.4 illegal intersections, T4 non-manifold
  output, T5 Stage-6 STOPs), regions of named faces plus one ring, per-FACE
  chord factors (per-RIM N; the P0044 zipper makes unequal rims legal),
  adoption only on an empty failure set; the nine Stage-1 pre-emptive arms
  retire one per corpus run, wedge first.

**Corpus (release, 8 jobs, 900 s; wall 999.4 s): 346C / 0W / 22E / 5EE / 0T
+ 1U over 374** — versus the committed 346C / 0W / 22E baseline ZERO
category moves and ZERO detail drift on non-CORRECT rows. The 22 ERROR rows
are unchanged: the seven C-series walls, P0026 and the open tail P0042,
P0043, P0045, P0046, P0048–P0053, P0055, P0056, P0061, P0062.

## 2026-10-13 (wedge) — P0044, P0054, P0058 CONVERTED (the wedge-arm follow-up): `segment_risk_intervals` cuts at the surface's own roots; Stage 1's azimuth-merge band is a ZIPPER of two sorted rings (unequal rims accepted); one rim sample per model-scale point (`RimAngleOverrides::finish`, `merge_rim_points`); P0047 holds

**The follow-up named at the P0057 landing, in three parts (spec
`stage1_azimuth_merge_unequal_rings.md`).**

1. **`segment_risk_intervals` cuts at SURFACE roots (§3).** The wedge arm's
   localization cut a segment only at the roots of ρ = r − thresh and
   classified each window once at its midpoint; a segment that also pierces
   the surface's infinite extension changes the predicate's value at the
   piercing, so the window straddling it was classified on the wrong side
   and the span came out too wide or absent. The surface's own roots
   (cylinder `l0 = radius`, cone `l0 = 0`, the same affine `l1`) join the
   breakpoints; the classification is unchanged. Pin
   `risk_span_of_a_piercing_segment_is_the_shallow_run_inside` (ρ 0.5 → 1.5
   through a unit cylinder at thresh 0.1: the at-risk run is exactly
   t ∈ (0.4, 0.5); before, the one window (0.4, 1.0) read "outside" at its
   midpoint and nothing was at risk).
2. **The azimuth-merge band is a zipper (§2).** With the corrected spans
   P0047 moved onto `azimuth-merge rims have mismatched / too-few samples
   (23 vs 24)`: `tessellate_band_azimuth_merge` paired the two sorted rings
   POSITIONALLY and refused unequal counts or any pairwise disagreement
   past `tol`. It now walks both rings in azimuth order from the aligned
   start pair, closing a quad (split along b0→t1, the old strip's own
   split) when the next samples agree within `tol` and a triangle against
   the other ring's current sample otherwise — `m + n` triangles, every rim
   edge once, every diagonal twice, a closed annulus for ANY two rings;
   equal azimuth-matched rings produce the byte-identical triangle list.
   The uniform cylinder tube and cone frustum paths route unequal rings to
   it instead of refusing. Pins in `s1_azimuth_merge_unequal_rings.rs`
   (byte-identity, one extra sample, arbitrary unequal sets, phase offset,
   start partner across the wrap, uniform-tube routing).
3. **One rim sample per model-scale point (§3b).** Parts 1 + 2 alone moved
   P0047 (and P0044's seed-4 lineage) onto the inc-4e junction splice's
   `interior junction … within the weld band of 2 (3) distinct grid edges`.
   Probed (`YANG_SPLICE_PROBE`, new, lists the near edges, the grid
   vertices at the junction's azimuth and the earlier faces referencing
   them; `YANG_SPLIT_PROBE` now lists each ring's override points): the
   junction sat EXACTLY on a ruling, and the rim carried two samples at
   that azimuth — two §4.3.3 arms spelling one point 1 ULP apart
   (`0.000121` vs `0.00012099999999999999`; the span endpoint of a piercing
   segment IS the piercing's azimuth, where the exact junction sits), and
   at the next site two sites' span endpoints 7.5e-4 rad apart on a 9e-5
   radius (6.8e-8 of arc, below `TAU_MODEL`) — so the plain cap fan held a
   1-ULP sliver and the lateral two coincident rulings, both within the
   splice's band. Two A14.2 rules: `RimAngleOverrides::finish` emits one
   sample per `TAU_MODEL·(1 + scale)` of arc and drops a request within the
   band of a point the rim already carries; `merge_rim_points` (standing ∘
   incoming) lets an incoming point within `TAU_WORK` of a standing one
   take its slot, each standing point at most once and incoming points
   never absorbing each other — `TAU_WORK`, not the model band: the first
   corpus run (345C / 23E, wall 998.3 s) converted the three customers but
   regressed **R0072** CORRECT → ERROR (`an undirected output edge is not
   used by exactly two directed edges`): `[merge-rim]` showed four standing
   rim points replaced by incoming points ≈ 6e-8 away — R0072's ~1e-7
   micro-scale edge is REAL geometry below `TAU_MODEL`, exactly the class
   the P3c row always named; at `TAU_WORK` R0072 holds. A first cut put a `TAU_WORK` twin rule in the ring
   builder itself; the E-C1 pins refuted it (a Stage-0 crossing twin pair
   is carried by the cap overlay and must stay a pair) — reverted, the
   composition is the right layer. Pins
   `finish_merges_sample_requests_within_the_model_band`,
   `finish_drops_a_free_sample_the_rim_already_carries`,
   `merge_rim_points_replaces_a_standing_twin_once`.

**Result.** `single_case`: P0044 (2.8 s), P0054 (0.5 s), P0058 (2.4 s),
P0047 (1.0 s) SUPPORTED_CORRECT; guards P0031, P0057, P0013, P0029
SUPPORTED_CORRECT; P0048 ERROR at its committed text (its junction lands
at a grid CORNER, a different site). Lineages: P0047's (seed-4 #159) and
P0058's (seed-5 #69) complete; P0044's (seed-4 #37) STOPped at the same
weld-band text before part 3 and completes after it; P0054's (seed-5 #55)
is the P0055 row, its own first complaint. yang-rs 1586 / 0, clippy
`--all-targets -D warnings` (yang-rs, test-harness) and fmt clean.
Canonical corpus **346C / 0W / 22E / 5EE / 0T + 1U over 374** (release, 8 jobs, 900 s; wall 977.7 s) — versus 343C / 0W / 25E exactly THREE moves, P0044 / P0054 / P0058 ERROR → SUPPORTED_CORRECT, zero regressions (R0072 holds at `TAU_WORK`), one detail drift (P0052's face id under the same `surface-pair Newton projection did not converge` text); the 22 ERROR rows are the seven C-series walls, P0026 and the open tail P0042, P0043, P0045, P0046, P0048–P0053, P0055, P0056, P0061, P0062. Smoke pins P0044 / P0054 / P0058 →
SupportedCorrect.

## 2026-10-13 (P0059) — P0059 CONVERTED: the inc-4c fan rebuild's winding reference had Plane and Cylinder arms only and read ZERO on a cone, so both rebuilt cone regions shipped the chart's CDT winding against the cone; the reference is now the surface's own normal field for every surface type, and the repair's postcondition checks DIRECTED edge pairing

**Hypothesis tested (`YANG_P3B_FANFIX_PROBE` orientation census, added to
`repair_fan_cluster`'s emission).** The anchor below named the inc-4c fan
rebuild at the welded equator mint as the suspect: a triangle wound against
its cone. The census confirms it in a stronger form — not one triangle at
the mint but EVERY rebuilt cone triangle, in BOTH clusters, by construction:

```
[p3b-fanfix] region (A, 0) cone: dir_at ref_sign raw 0.000e0; pre-repair tris vs surface normal +1/-5; raw CDT tris vs surface normal +4/-0
[p3b-fanfix] region (A, 1) cone: dir_at ref_sign raw 0.000e0; pre-repair tris vs surface normal +1/-5; raw CDT tris vs surface normal +4/-0
[p3b-fanfix] region (B, 2) cylinder: dir_at ref_sign raw 2.487e-7; pre-repair tris vs surface normal +6/-0; raw CDT tris vs surface normal +6/-0
```

The winding step (spec `yang_169_p3b_inc4c_fan_retriangulation.md` §2 item
5) measured each triangle's area vector against a per-type reference
direction — the plane's normal, the cylinder's radial at the centroid — and
`_ => [0, 0, 0]` for everything else. Cones ARE chartable (the I13a cone
chart has been always-on since 2026-08-25), so the cone regions reached the
emission with a ZERO reference: the pre-repair net sign read 0 (taken as +),
every new triangle's test read 0 (never `< 0`, so never swapped), and the
2D CDT's chart winding shipped as-is. On this revolve the cone faces are
oriented AGAINST the gradient of `|radial| − |h|·tan α` (5 of the 6
pre-repair triangles; the sixth is the fold being dissolved) while the chart
CDT emits WITH it (+4/−0) — so all four new triangles of each cone region
were wound against their neighbours. The undirected `nm-edge` census cannot
see this (every stacked edge still totals 2; "0 over-2 edges after
fan-retriangulation" was true and irrelevant), and the first consumer that
reads DIRECTION is Stage 6's boundary walk, which met tri 257 = [6, 11, 10]
(a rebuilt triangle; v11 the welded mint) and tri 2 = [1, 6, 8] (untouched)
both running INTO v6 — the deadend three triangles from the repair.

**Fix (`stage4_correct.rs`, `repair_fan_cluster`).** The reference is the
SURFACE's own normal field at the triangle centroid, `geom::surface_normal_at`
(the gradient, every surface type — the same function the §4.5.3 reversal
test already uses), for the pre-repair net sign and for every emitted
triangle alike; Plane and Cylinder are byte-equivalent to the old arms (the
old vectors were the same directions unnormalized). Fail-closed lines: an
undefined gradient (a centroid on the apex or axis) bails the cluster, a
region whose net oriented area is exactly zero bails ("no net orientation"),
a new triangle tangent-degenerate against its surface bails. And the
postcondition gains the check that would have caught this at the repair
itself: every edge of a new triangle is traversed at most once in each
direction across the candidate mesh (the manifold-orientation condition; an
undirected count cannot express it). The spec's §2 item 5 is rewritten
accordingly, with the lesson named: enumerating surface types inside an
orientation rule is the same defect shape as the Stage-4 `n_maps` gate
replaced on 2026-10-13 — the rule is "the surface's normal", not a list.

**Pins.** `cone_fan_fold_is_rebuilt_in_the_region_sense` and
`…_reversed` (`tests_unit/p3b_fan_retriangulation.rs`) lift the existing
folded-strip fixture onto a 45° cone through the chart's own `lift` (chart
(θ, z) := (0.3·x, 2 + y), away from the apex) in both windings; the repair
reads only `faces()[key.face].surface`, so the planar carrier B-Rep is
re-labelled with the cone (a one-face cone B-Rep with line edges cannot pass
`BRep::new`'s Stage-1 construction). Against the pre-fix emission the
reversed sense FAILS exactly as P0059 — `post-repair cone edge (5, 9) has
profile n=2 fwd=2 rev=0` — and the forward sense passes by the coincidence
the chart's handedness supplies; both pass with the fix. yang-rs suite
1137 / 0, clippy `--all-targets -D warnings` and fmt clean.

**Result.** The minimum (`YANG_P3B_FANFIX_PROBE`: `4 CDT tris emitted, 4
flipped to match` on each cone region, 0 on the cylinder) and the
un-minimized seed-5 index-115 lineage (one cluster, the same shape) both
complete with every replay oracle PASS; `single_case` P0059 reads
SUPPORTED_CORRECT in 0.9 s. Canonical corpus **343C / 0W / 25E / 5EE / 0T + 1U over 374** (release, 8 jobs, 900 s; wall 952.6 s) — versus 342C / 0W / 26E exactly ONE move, P0059 ERROR → SUPPORTED_CORRECT, zero regressions, zero detail drift; the 25 ERROR rows are the seven C-series walls, P0026 and the open tail P0042–P0062 less P0047, P0057, P0059, P0060. Smoke pin P0059 →
SupportedCorrect.

## 2026-10-13 (P0059 anchor) — P0059 ANCHORED, not converted: a Stage-6 boundary-walk deadend on the diamond revolve's bottom RIDGE circle, where two patch-boundary edges meet head-on with opposite windings after the moved×mint weld and the inc-4c fan retriangulation

**Anchor (`replay_waffle_env`, `NONMANIFOLD_SITE_PROBE` + `YANG_NM_EDGE_PROBE`
+ `YANG_MOVED_WELD_PROBE` + `YANG_P3B_TRIM_PROBE` + `YANG_BREP_PROBE`).** A is
a DIAMOND (the square profile rotated 45°) revolved 360° about ẑ — four 45°
cones meeting at an outer equator ridge (z = −0.0023, r 0.00889), an inner
equator ridge (r 0.00349) and a top / bottom ridge (z = 0.0004 / −0.005,
r 0.00619); B is a cylinder r 0.0121 along x̂. Op 3's auto-union STOPs
`s6-boundary-walk-deadend: vertex 6 has incoming boundary but no outgoing`.
Vertex 6 = (−0.00627, −0.003805, −0.005) lies ON the bottom ridge circle
(r 0.00619 about the axis, z = −0.005) and is a Stage-1 ring vertex of that
B-Rep edge, not a mint; the ridge's cylinder crossings are the mints v1 and
v10 on either side of it. The two directed boundary edges at v6 are (1→6)
from tri 2 = [1, 6, 8] and (10→6) from tri 257 = [6, 11, 10] — both INTO v6,
so the patch boundary along the ridge arc 1 … 6 … 10 is traversed in
opposite senses by its two triangles: one of them is wound against the
cone. Tri 257 spans from the bottom ridge (6, 10) up to v11 = the OUTER
equator mint (−0.00379, −0.00493, −0.0023) — a weld SURVIVOR
(`[moved-weld] victim=7 survivor=11`, one of seven moved×mint welds). The
`nm-edge` census reads 0 over-2 edges at s4-entry and after relocation,
**2 over-2 edges after the moved×mint weld** — (4, 11) and (27, 29), both on
the outer equator ridge, each shared by FOUR triangles of cones A:0 and A:1
(the two cones folded over their ridge at the welded mints) — and 0 after
`retriangulate_collapsed_fan_regions` (inc-4c), which dissolves the fold but
leaves the pinch at v6 three triangles away. Scale-free (×1e-3 / ×1e3
identical), the 5-op lineage the same deadend at vertex 69.

**Hypothesis to test first (not yet tested):** the inc-4c fan rebuild at the
welded equator mint emits a triangle wound against its cone (tri 257's
radial normal sign against the orient target), so the cone patch's boundary
reverses sense at the next ridge vertex. A probe printing each rebuilt
triangle's orientation against `radial_outward_normal` at the inc-4c site
decides it; if confirmed the remedy belongs in inc-4c's emission (spec
`yang_169_p3b_inc4c_fan_retriangulation.md`), not in Stage 6.

## 2026-10-13 (P0057) — P0057 CONVERTED: a prism edge piercing a cylinder twice dips less than the chord sagitta between its piercings, so the chord mesh never carved the lens and the two remaining cylinder faces overlapped; the §4.3.3 guard gains the Case-III piercing-edge DIP arm (local rim samples over the dip's span), and the §4.5.3 sweep ranks a Stage-1 mint as a corner

**Anchor (`replay_waffle_env`, `KV2_SELFX_SITE_PROBE` + `YANG_BREP_PROBE` +
`YANG_V_PROBE` + `YANG_T145_SWEEP_PROBE` + `YANG_P3B_TRIM_PROBE` +
`YANG_433_GRAZE_PROBE`, minimum AND the un-minimized seed-5 index-5 lineage).**
The failing op is the third, a heptagon prism B (r ≈ 3.5 mm, depth 11.9 mm)
cut from a cylinder boss A (r 1.1 mm, length 5.7 mm, oblique axis; the square
boss of op 1 is a separate body). kernel-v2 reports 51 render penetrations
between output faces 20 × 19 — BOTH on the same cylinder: 19 the piece
between the start rim and the f6∩cylinder ellipse, 20 the band from the
f5/f4 ellipses to the end rim. Mapping every output vertex into cylinder
coordinates (θ, h) and intersecting the prism's edge lines with the cylinder
in closed form: the edge **f5∩f6 pierces the cylinder TWICE**, T1 at θ = −8.7°
(present as output vertex v43) and T2 at θ = 25.4° (**absent**); between them
the f5 and f6 ellipses swap order (a lens up to 2.8e-4 wide, OUTSIDE the
prism — the generator θ = 5.7° is nowhere inside it), so the two removed
lobes pinch to zero width at T1 and T2 and the kept lateral is ONE connected
face through the bridge. The output instead had face 19 following the f6
ellipse straight through T1 and face 20 following the f5 ellipse straight
through both corners — the topology of a single removed band — and their
loops overlap in the lens. In the mesh, T2 is vertex 20, a Stage-1 junction
mint EXACT on the cylinder, f5 and f6 to 1e-18 (`[p3b-minted] v20`), with
only f6 and cylinder triangles touching it; the f5∩cylinder trace never
reaches it.

**Two mechanisms, one necessary and one sufficient.**

1. **§4.5.3 (necessary — the corner was being DELETED).** `YANG_V_PROBE`:
   `reversal collapse: p_b=27 p_r=20 p_n=23 victim=20 survivor=23` — the
   task-#145 shared-conic arm found the genuine parameter reversal
   (`d1=3.42e-1 d2=−3.67e-2`) at the mint and applied its rule "victim = p_r,
   the vertex whose relocation overshot"; p_r was the mint (never moved) and
   p_n the RELOCATED chord vertex v23 (in `moved`, 4e-5 off f5) that had
   overshot the corner. §3d's incidence rank could not object: it counts the
   loop EDGES' carried surfaces and no f5 triangle touches v20, so the exact
   corner read 2 — a tie. Fix: `incidence_rank` reads Stage-1 mint PROVENANCE
   (`minted_junction_keys`, by position bits; mints never move): a mint ranks
   as a corner (≥ 3) on both the direction rule and the #145 arm, so the
   parameter-nearer neighbour (the one out of order) collapses onto it. Spec
   `yang_453_junction_protected_collapse.md` §3e; pin
   `s453e_minted_junction_outranks_an_edge_carried_tie`. Measured: the sweep
   now reads `victim=23 survivor=20` and the case STOPs on the SAME triangle
   pairs — the lens was never in the mesh.
2. **§4.3.3 Case III (sufficient — the lens was never in the mesh).** The
   Stage-1 cylinder mesh is N = 8 (d_ε 8.43e-5, natural for r 1.1 mm); the
   prism edge dips **4.84e-5** inside the true cylinder between T1 and T2,
   less than the natural sagitta **8.37e-5**, so the inscribed chord mesh can
   pass entirely outside the edge: the arrangement sees no piercing, Stage 1's
   exact mints T1/T2 bound no mesh region, and relocation onto the exact
   ellipses makes them cross where the topology says they do not. The §4.3.3
   wedge guard declines this configuration by design ("a real pierce of THIS
   face — the Case-III direction, out of scope"), and `cyl_pair_graze_demand`
   is cylinder × cylinder. Hypothesis test: a debug build with
   `YANG_NSEG_FLOOR=16` (the dev knob is compiled out of release) completes
   the op with every oracle green (volume 1.2618e-8). Fix: the guard gains a
   **piercing-edge DIP arm** (`segment_face_pierce_dip_demand`): a straight
   edge with exactly two in-band roots inside the segment, inside the surface
   between them, whose maximum depth (exact for a cylinder — the radial
   distance is a convex quadratic along the segment — a certified sampled
   bound otherwise) is below the face's natural sagitta, is a `GrazeSite` of
   its own with `sag(r_max, n) ≤ depth/2`; the existing LOCAL form pays it as
   rim samples on the face's coaxial closure over the dip's azimuth span
   (`segment_risk_intervals` now also cuts at the SURFACE roots, which a
   piercing segment needs and a non-piercing wedge never had). On P0057:
   `[s433-dip] depth=4.836e-5 thresh=8.373e-5 n=15` → **3 samples on each
   rim** (`rims_a=2 pts_a=6`), the union of the natural ring and the span
   (`ring_len=11`); the op completes, volume 1.2617e-8, **SUPPORTED_CORRECT
   0.8 s**; the 7-op lineage fires the same arm (`depth=4.53e-5 thresh=6.72e-5
   n=16`) and completes. Spec `yang_433_case_iv_corner_phantom.md` §10; pin
   `pierce_dip_arm_derives_a_local_site_on_the_pierced_face` (site, n = 45 on
   a unit chord dipping 5e-3, both rims sampled inside the span only;
   self-limiting above the sagitta; silent on a miss).

**What the first corpus run taught (release, 8 jobs, 900 s; wall 946.5 s):
344C / 0W / 24E / 5EE / 1U — FIVE moves and four detail drifts, three of them
mine to fix before landing.**

- **P0044, P0054, P0058 ERROR → SUPPORTED_CORRECT with NO dip site firing**
  (`YANG_433_GRAZE_PROBE` on each) — and NOT from §3e either: the third run,
  with the shared `segment_risk_intervals` change reverted (next bullet),
  read all three ERROR again at their committed texts. The first cut's
  SURFACE-root cuts had changed the pre-existing WEDGE sites' spans on these
  documents (a wedge segment that pierces the surface's infinite extension
  OUTSIDE the band has its one window classified at a midpoint on the wrong
  side, so the span is wrong — too wide or absent), and the corrected spans
  convert them. That is a real latent in the wedge arm's localization, left
  OUT of this landing because the same change moved P0047 onto an
  unequal-rim Stage-1 STOP (below); it is the named follow-up, with these
  three rows as its customers. Re-tested after the landing with the cuts
  alone on top of the landed form: P0044 / P0054 / P0058 complete, P0031 and
  P0057 hold, and P0047 STOPs in a DIFFERENT op (engine id c8c804cf, not its
  committed 578065d2) with `azimuth-merge rims have mismatched / too-few
  samples (23 vs 24)` — that op's rims carry 14 and 15 override points in
  both forms (the LOCAL graze samples, equal per closure, plus a per-rim
  mint source), which the uniform band path tolerates; the cuts move a
  Stage-0 disc-rim crossing onto a rim, `inserted_rims` selects
  `tessellate_lateral_azimuth_merge`, and that path still pairs the two rings
  POSITIONALLY after sorting, so unequal rings are refused. The remedy is a
  true azimuth MERGE of two rings of unequal sample sets in
  `tessellate_band_azimuth_merge` (a monotone strip between two sorted
  polylines) — then the cuts land and the three rows convert.
- **R0023 SUPPORTED_CORRECT → UNSUPPORTED(coplanar-boolean).** Not a
  regression of the kernel's ANSWER: with the guard off, op 2 reads `cut
  consumed the entire target body (no material remains)`; with the dip arm
  (`depth=1.3125e-1 thresh=6.09 n=107`, r 150.4, N = 11) the cutter box's
  edge is seen to dip 0.131 into the cylinder and op 2 keeps the REAL sliver
  it cuts — a 4-face body (two caps, the lateral, the box plane, ≈ 0.131 deep
  × 12.5 wide × 213.7 long, ≈ 2.3e2 m³ of material the N = 11 chord mesh had
  silently discarded; the authored `volume_monotonicity` oracle cannot see
  a 1e-5 relative loss). Op 3 then unions a box onto that sliver with a
  COPLANAR cap pair and Stage 0 declines: `disc-crossing-same-normal` →
  `mixed-arc-lateral-unpaired`, the M8 n-ary residue whose comment reads
  "declines loudly (…; zero corpus customers)" — R0023 is its first. A silent
  sliver drop became a loud capability wall one op later; the UNSUPPORTED
  bucket, empty since 2026-09-22, has one honest customer again, and the
  arc-bounded coplanar lateral is the named follow-up.
- **P0047 ERROR → ERROR with a NEW Stage-1 text** `azimuth-merge rims have
  mismatched / too-few samples (23 vs 24)`: my first cut taught the shared
  `segment_risk_intervals` to split at SURFACE roots, which changed the
  pre-existing WEDGE sites' spans on P0047 (a segment piercing the surface's
  infinite extension outside the band) and the rebuilt rims disagreed by one
  sample with another override source. Reverted; the dip site now carries
  the DIP CHORD as its own segment, so the shared function is byte-identical
  for wedges. Re-probed: the dip arm then fires on P0047 itself (a star-tip
  edge, `depth=7.60e-7 thresh=3.08e-6 n=38`) and **P0047 converts**
  (SUPPORTED_CORRECT 0.5 s).
- **`n2_rim_mint_adversary`:** `near_tangency_sweep_valid_or_loud` read
  χ = 2 where the pin allowed only χ = 4 at δ = 1e-4·r — the dip arm now
  resolves the sub-sagitta penetration and the ONE-shell union is the exact
  answer; the pin accepts both readings for the sub-sagitta rows (the arm
  fails closed below the coincidence band and above its cap).
  `extreme_magnitudes_valid_or_loud` ×1e-2 (a 2 µm cylinder grazed 1.6e-8
  deep) reached Stage 4 as a resolved lens with three vertices 1.6e-8 off
  their surfaces on an Ok output — SILENT-WRONG — so the arm fails closed at
  `depth ≤ TAU_MODEL·(1 + scale)`: a dip within the model-coincidence band is
  touching, not a feature.
- **Drifts (all ERROR → ERROR), re-probed on the landed form:** P0048's
  junction "within the weld band of 4 grid edges (was 2)" and P0052's face id
  992 → 993 were artifacts of the first cut (no dip site, no local sample and
  no sweep collapse on P0048; P0052 fires the dip arm but its closure takes
  no sample) — both read their committed text again. P0053's first complaint
  moved from `geometric face resolution failed for kept triangle 1724` to
  `reassembled output would be non-2-manifold` and stays moved: the §3e
  survivor choice at its three reversal sites changes the mesh the labeling
  resolves, and the same op fails one site later. The same loud wall.

- **The closure filter was tried and REVERTED.** Keeping only the azimuths
  every arc rim of a closure admits (so a dip span straddling an arc rim's
  endpoint cannot leave rings unequal) regressed **P0031** — its §4.5.2
  domain lens commits ARC rims and relies on each rim's own inside-sweep
  subset — and was not needed once the dip site carries the chord. P0031
  reads SUPPORTED_CORRECT again on the landed form.

**Measurement (landed form: dip chord as the site segment, noise floor, §3e;
the shared span function and `finish` byte-identical; release, 8 jobs, 900 s;
wall 1004.7 s): 342C / 0W / 26E / 5EE / 0T + 1 UNSUPPORTED over 374** —
versus the committed 341C / 0W / 28E exactly THREE moves: **P0047 and P0057
ERROR → SUPPORTED_CORRECT**, **R0023 SUPPORTED_CORRECT → UNSUPPORTED(coplanar-boolean)**
(the honest move above), and ONE detail drift, P0053 (above). P0031 reads
SUPPORTED_CORRECT as committed. yang-rs 1574 / 0 (the §3e pin, the dip-arm pin
and the re-pinned adversary sweep included), clippy `--all-targets -D warnings`
(yang-rs, test-harness) and fmt clean. The 26 ERROR rows are the seven
C-series walls, P0026 and the open tail P0042–P0062 less P0047, P0057, P0060.

## 2026-10-13 (P0060) — P0060 CONVERTED: the KV15b sub-resolution collapse merged two DISTINCT exact junctions on a count-only "tie" — a prism corner 1.47e-8 through the partner's cap plane mints three triple points no single position can join; the collapse now applies §4-I8 CONTAINMENT and keeps the exact 3.4e-8 edge

**Anchor (`replay_waffle_env`, `KV2_PLANARITY_PROBE` + `YANG_BREP_PROBE` +
`YANG_KV15B_PROBE` + `YANG_EDGE_IN_PLANE_PROBE`, minimum AND the un-minimized
seed-5 index-11 lineage).** The failing op is the third: a hexagon prism B
(axis x, from x = 2.858e-4 to 3.110e-3) auto-unioned onto A = two square prisms.
kernel-v2's gate names output face 52 (B's lateral f5, normal (0, 0.563,
0.826)): FOUR loop vertices, ONE on the plane and THREE off it by the SAME
2.389e-8 — the plane is anchored at the one, so the one is what moved. It is
B's own corner v9 = {f1 start cap, f5, f6} (sketch point (7.7e-5, 1.031e-3)),
and in the output it sits 2.76e-8 away ALONG B's cap edge v9→v8, exactly where
that edge crosses A's second-prism end cap f8 (`n·p + d` = 0.0 to the last
digit). v9 itself is **1.469e-8** on f8's inner side — Stage 0's §4.5.5
edge-in-plane census reads it: `B v9 vs partner face 8: gap 1.469e-8 in the
STOP window (band 1.000e-7) — not identified`, so the exact arrangement kept
the true geometry: the corner pokes through the cap and f8 cuts B's three
corner edges at three triple points — {f1, f6, f8} (mesh v29), {f5, f6, f8}
(v31, 1.94e-8 along the generator), {f1, f5, f8} (v32) — 1.9e-8 … 3.4e-8
apart. v9 is inside A and is correctly gone from a union.

**Mechanism.** The KV15b emission-hygiene pass (spec
`kv15b_mint_site_subresolution_collapse`) collapses intersection segments
shorter than `TAU_MODEL·(1+scale)`; its I1b rule ranks the two endpoints by
the COUNT of carried surfaces and, on a tie, keeps the min-index survivor's
coordinates. `YANG_KV15B_PROBE`: `(29,32) len 2.682e-8 … cs=3 cv=2` — v32 is
a 2-surface sample ON v29's junction line and merges rightly; then `(31,29)
len 3.372e-8 … cs=3 cv=3` — a 3–3 TIE between {f1, f6, f8} and {f5, f6, f8},
two DISTINCT exact junctions whose union is FOUR planes through no common
point. The tie kept v29's coordinates, the merged vertex closed f5's loop
2.389e-8 off f5, and kernel-v2 rejected the emission — correctly, since the
emitted B-Rep WAS inconsistent, but blaming the wrong stage.

**Fix (yang-rs `collapse_subresolution_intersection_segments`, spec I1c).**
The richness test is now the containment rule §4-I8 of
`yang_441_trim_cdt_construction.md` already states for Fig-11 merges and
`carried_surfaces`'s own doc names ("two sets of equal size that differ are
two DISTINCT model points, which no merge can join"): collapse only when one
endpoint's carried-surface set contains the other's (strict ⇒ the survivor
adopts the richer position; equal ⇒ keeps its own); otherwise the segment is
KEPT, exact. Yang §4.3's "remove a point too close to another on the same
loop" governs samples of ONE curve; the corners of three different curves are
not its subject. The output now carries a 3.37e-8 exact edge between two
exact triple points; kernel-v2 accepts it (every vertex on every incident
plane), and the model's sub-resolution geometry is what it is — a downstream
op that cannot consume it will say so loudly (I5 narrowed accordingly). On
P0060: `(31,29) … two DISTINCT junctions (§4-I8) — segment kept`, the union
succeeds (volume 1.380e-8), **SUPPORTED_CORRECT 0.5 s**; the lineage (4 ops,
a convex6 revolve) completes by the identical trace. Pin
`kv15b_i1c_keeps_a_segment_joining_two_distinct_junctions` (RED under the
count rule); the I1b adoption pin stays green.

**Measurement (release, 8 jobs, 900 s; wall 987.8 s): 341C / 0W / 28E / 5EE /
0T over 374** — versus the committed 340C / 0W / 29E exactly ONE move, P0060
ERROR → SUPPORTED_CORRECT, zero regressions, zero detail drift on any ERROR /
EXPECTED_ERROR row: on every other case the containment rule collapses exactly
the pairs the count rule collapsed. yang-rs suite + the new pin green, clippy
`--all-targets -D warnings` (yang-rs, test-harness) and fmt clean. The 28
ERROR rows are the seven C-series walls, P0026 and the open tail P0042–P0062
less P0060. P0057 and P0059 (same 1.16e-3 scale bucket) are NOT this
mechanism — re-probed after the change, both STOP unchanged (P0057 is a §4.5.3
reversal-sweep collapse of an EXACT Stage-1-minted corner whose f5 triangles
the labeling did not keep, so the §3d incidence rank read 2; P0059 a Stage-6
boundary-walk deadend) — next in the queue.

## 2026-10-13 (seed 5) — prospector seed 5 adjudicated: the 10 ERROR rows are nine kernel STOPs at ten sites plus one harness hole; both WRONG rows are the kernel RIGHT (one the cut-auto-reversal disagreement, one a sliver the magnitude band cannot judge); one TIMEOUT is a NEW text unbudgeted; promoted **P0053–P0062**; corpus re-measured: **340C / 0W / 29E / 5EE / 0T over 374** (release, 8 jobs, 900 s; wall 1046.9 s) — versus 340C / 0W / 19E over 364 exactly the TEN new ERROR rows and nothing else moved; the one detail drift is C0046's `NonManifoldVertex` now naming its vertex (0, 0, 1), the 0-D contact wall; the 29 ERROR rows are the seven C-series walls, P0026 and the open tail P0042–P0062

`PROSPECT_SEED=5 PROSPECT_COUNT=200 PROSPECT_JOBS=8 PROSPECT_BUDGET_SECS=900`
on `f73635d9` returned **185 SUPPORTED_CORRECT, 10 ERROR, 3 SUPPORTED_WRONG,
2 TIMEOUT** in 930 s (the section below). `prospect_minimize` over the
whole report (one invocation, 4 h 52 min — seed 4's parallel-per-signature
form is the faster way) reduced 11 of 13 signatures to 2–4 ops. Every
minimum was anchored against its un-rounded lineage by SITE
(`replay_waffle_env` under the probe its text names), judged at ×1e-3 and
×1e3 through a rescaled `.recipe.json`, and the WRONG rows were read
independently.

### The two SUPPORTED_WRONG rows: the kernel is right in both

**Index 95, `wrong[exact_volume]`** (min 5→4 `circle:boss gear16:sym
convex4:boss convex4:cut`; kernel 2.396e-2 vs exact 2.684e-2): the ledgered
cut-auto-reversal disagreement, by the seed-4 mechanism — `FE_CUT_TRACE=1`
shows the engine sweeping +n from a vertex projection `[−0.208, 0.265]`
against a sketch projection 0.0263 (`reverse=false`) while
`EXACT_CUT_TRACE=1` shows the chain reversing on the box `[−0.356, 0.389]`.
Authoring the engine's traced `direction` leaves the kernel volume
**byte-identical** (2.3959069478e-2) and the document reads SUPPORTED_CORRECT;
the opposite sign reads CORRECT at 2.6815e-2, the chain's own number to
0.1 %. Not promoted — the engine + harness follow-up stands (seed 4).

**Index 39, `wrong[volume_magnitude]`** (min 5→3 `circle:boss convex8:boss
nonconvex5:∩`, scale 2.8e-4; volume 1.12e-17 against a band floor of
8e-17): a NEW oracle text. The pentagon tool's sharpest vertex clips the
octagon boss's upper corner: the exact intersection is a sliver ~6.7 × 3 ×
3.7 µm. An independent lattice over the overlap box alone (pure-Python
membership, 120/200/300 cells: 1.129e-17 / 1.121e-17 / **1.125e-17**) agrees
with the kernel's **1.124e-17** to 0.1 %. The kernel is right; the magnitude
band (`[1e-8, 1e8]·scale³`) assumes a result of the operands' order, and an
Intersect between operands that barely touch legitimately breaks it. Two
harness changes landed with this seed: the exact chain now COMPOSES
`BooleanCombine` Subtract and Intersect (`a − b`, `a ∩ b` in anchor order;
it had typed them out — "only Union composes"), and a `volume_magnitude`
failure is WITHDRAWN when the exact chain covers the document and AGREES.
This document still reads WRONG: the whole-model lattice cannot converge on
a 2 µm sliver (64 / 128 / 256 cells read 1.19e-17 / 8.5e-18 / 1.11e-17 —
4, 23, 238 cells), so the verdict is NotCovered and the heuristic stands.
Not promoted; ledgered as an oracle limitation (a sub-lattice sliver needs
a LOCAL integration over the expression's box — `expr_bbox` of an `Inter` is
that box).

### Ten promotions, at ten sites

All ERROR-class pins with `derived_meta: true`. Site probes:
`NONMANIFOLD_SITE_PROBE`, `KV2_SELFX_SITE_PROBE`, `KV2_RING_REJECT_PROBE`,
`KV2_PLANARITY_PROBE`, `YANG_KEEP_PROBE`, `YANG_BREP_PROBE`; kernel-v2's
`NonManifoldVertex` now carries the vertex's POSITION (as text — the error
enum is `Eq`), because an id alone cannot be compared between a minimum and
its lineage.

| case | source | ops | error text | SITE | ×1e-3 / ×1e3 |
|---|---|---|---|---|---|
| ~~**P0053**~~ CONVERTED 2026-10-15 (retirement 3) | #77, already minimal `gear17:boss circle:cut` (scale 122.8) | 2 | `boolean_subtract` `yang-rs: geometric face resolution failed for kept triangle 1724 (centroid off all face surfaces …)` | `boolean.rs` face resolution after the subtract's labeling (`YANG_KEEP_PROBE`: 5 patches, 3612 of 5722 kept, then a second pass 3882 of 6388); the minimum IS the lineage | same / same (tri 1726) |
| ~~**P0054**~~ CONVERTED 2026-10-13 (wedge) | #55, min 8→4 `convex4:sym convex5:cut circle:cut circle:thru` | 4 | `boolean_subtract` `reassembled output would be non-2-manifold` | Stage-6 wedge orbit: `s6-boundary-walk-deadend: vertex 47 has incoming boundary but no outgoing` → legacy fallback `NonManifoldOutput` — the wedge arm's span classification (§"2026-10-13 (wedge)") | same / same |
| ~~**P0055**~~ CONVERTED 2026-10-15 (retirement 3) | #55 **UN-MINIMIZED** 8 ops (23 s) | 8 | the same text | the same orbit but a DIFFERENT first complaint: `s6-wedge-succ-collision: edge (79, 105) claimed by 2 strands`, then a deadend at vertex 79 — the P0042/P0043 rule, both halves | — |
| **P0056** | #59, min 5→4 `convex4:boss convex4:solo convex5:boss circle:cut` (scale 899) | 4 | `boolean_subtract NonManifoldVertex { vertex 42, point (3.533e2, −5.999e2, −2.052e1) }` | kernel-v2 `validate.rs` invariant 3 (single radial fan) on the output of a circle cut r 3600; the lineage (stars where the minimum has squares) STOPs at the same op on vertex 114 at (3.514e2, −6.089e2, −2.966e1), 13 units away | same / same (vertex 42) |
| **P0057** | #5, min 7→3 `convex4:boss circle:boss convex7:cut` (scale 1.16e-3) | 3 | `boolean_subtract SelfIntersectingBooleanOutput { 20 × 19, penetrations: 51 }` | two ADJACENT output faces around (−2.6e-3, −5.0e-4, 4.9e-3 … 5.1e-3); the lineage's 156 × 155 at the same coordinates | CORRECT / same |
| ~~**P0058**~~ CONVERTED 2026-10-13 (wedge) | #69, rounding only `star7(0.29):boss circle:sym circle:cut` (scale 7.7e-3) | 3 | `boolean_subtract` `ring rejected by CDT` FaceId 63 | a 75-point outer ring with one 52-point hole (`outer_len=75 holes=1 npts=127`), identical on the lineage — another locus of the P0002 / P0013 / P0036 / P0046 / P0047 / P0050 text — the wedge arm's span classification (§"2026-10-13 (wedge)") | STOPs earlier (`output ellipse-arc endpoint does not lie on its ellipse`) / same |
| ~~**P0059**~~ CONVERTED 2026-10-13 (P0059) | #115, min 5→3 `convex4:boss convex4:rev circle:boss` (scale 1.16e-3) | 3 | auto-union `reassembled output would be non-2-manifold` | `s6-boundary-walk-deadend` vertex 6; the lineage the same deadend at vertex 69 — the inc-4c fan rebuild's winding reference read zero on a cone (§"2026-10-13 (P0059)") | same / same |
| **P0060** | #11, min 4→3 `convex4:boss convex4:boss convex6:boss` (scale 1.16e-3) | 3 | auto-union `NonPlanarFace { face 52 }` | kernel-v2's planarity gate: a planar face, normal (0, 0.563, 0.826), whose loop vertices sit **2.389e-8** off its plane against a 1.0e-12 band — the same face, plane and offset on the lineage (face 71 after a convex6 revolve). Three prisms. | input feature floor / CORRECT |
| **P0061** | #91, min 7→3 `convex4:boss circle:boss convex6:boss` (scale 1.67) | 3 | auto-union `ring rejected by CDT` FaceId 33 | a 49-point hole-free ring along a curve | same / same (FaceId 28) |
| **P0062** | #91 **UN-MINIMIZED** 7 ops (12.7 s) | 7 | the same text, FaceId 41 | a DIFFERENT ring: 30 points whose first run is COLLINEAR along y = 3.3109 — both halves | — |

### Not promoted, with reasons

| rows | why |
|---|---|
| index 32 `GeomRef resolution failed: Output key Main not found` (`convex4:boss circle:cut convex4:∩ convex4:−`) | the known harness hole: a disjoint Intersect annihilates the body silently and the next op references it (seeds 1–4) |
| index 166 `yang-rs rejected the converted input B-Rep: face 0 is degenerate (zero-area / collinear)` (min `star7(0.14):boss convex7:cut convex4:cut`, scale 4.7e-3) | the **A14.2 INPUT feature-floor wall**, one op late: the first cut's plane passes 1.77e-6 from a star needle's tip and the exact result includes that tip as a sliver body (`YANG_BREP_PROBE`: op-2 output face f7 = three vertices 1.87e-6 / 2.7e-7 / 1.9e-6 apart, area ≈ 2.5e-13 m² < `MIN_FEATURE_SIZE²`); the body splitter makes it a body and the NEXT cut rejects it as input (Stage 1's absolute floor, `stage1_tessellate.rs`). Identical on the lineage; ×1e3 CORRECT, ×1e-3 `NonPlanarFace` — a floor shape. Whether a boolean should EMIT a sub-floor body is a design call (the paper has no floor); today's loud STOP is the contract. |
| index 37 TIMEOUT (`convex5:boss nonconvex6:boss convex6:boss gear24:rev nonconvex6:∪`, 5 ops, 2 examples) | unbudgeted it completes in **366 s wall** as an ERROR with a NEW text: `boolean_union TessellationFailed { face 1378, "patch triangle below render resolution (area < 1e-12, height < 4 f32 ulps)" }` (cherchi-rs runs rayon, so CPU exceeds wall and the 900 s budget). The minimizer kept nothing because the report's signature was `timeout`. **Re-minimized 2026-10-13 (P0057 session)** against the real signature (report row rewritten, `PROSPECT_REDO=1 PROSPECT_SIGNATURE='patch triangle below render resolution' PROSPECT_BUDGET_SECS=2400 PROSPECT_MIN_STEPS=40`; 20 verdicts, 3 h 13 min): **5 → 3 ops, `convex4:boss gear24:rev nonconvex6:boss`**, the same text on FaceId 1345 (`findings/…-tessellatio-1cf1/X00000005-00037-min`). **NOT promoted:** judged alone under the corpus's 900 s CPU budget the minimum reads ERROR at **12 min 50 s wall / ≈ 915 s user CPU including cargo** — at the budget's edge, where an 8-job corpus would flip it to a spurious TIMEOUT. The cost is the 24-tooth gear REVOLVE's (the index-44 shape); the finding is real and reproducible from the stem above, and lands when the gear-revolve cost comes down. |
| index 44 TIMEOUT (build phase, `steps: 0`, no document materialized) | regenerated and judged unbudgeted (`PROSPECT_INDEX=44 prospect_judge`): **SUPPORTED_CORRECT in 2627 s wall** — 3 ops `nonconvex8:boss gear20:rev circle:boss`, scale 9.8, a 20-tooth gear REVOLVE; the seed-4 index-64 shape, an honest CORRECT whose cost exceeds the budget by a wide margin (the gear revolve's cost is itself worth a look, but it is not a finding) |
| index 95 `wrong[exact_volume]`, index 39 `wrong[volume_magnitude]` | above — the kernel is right in both |

The fresh-geometry ERROR rate by seed (same generator): **30 → 10.5 → 16 → 7 →
5 %**, the honest seed-5 histogram being **186 C / 11 E / 3 W / 0 T** once both
TIMEOUT rows are read unbudgeted (index 37 an ERROR, index 44 a CORRECT).

## 2026-10-13 (later) — P0040 GENERALIZED to every planar conic (the crease's OTHER surface is the divider); the crease index's neighbour pairing was blind on real outputs; prospector SEED 5: 185 C / 10 E / 3 W / 2 T; canonical 340C / 0W / 19E / 5EE / 0T over 364, byte-identical

**The generalization.** The audit named P0040's two certificates as
circle-only arms. `crease_divider_for` now takes the crease's other surface
and applies ONE rule — the divider of a crease seen from the planar face that
CONTAINS it is the crease's other surface (a circle's own coaxial cylinder; a
conic's cylinder or cone; declined when a conic has none) — for every planar
curve; the triple arm's incidence creases gain oblique `{cylinder, cone} ×
plane` sections from the ssi-rs solver (`crease_curve_from_pair`); the
neighbour-side certificate matches any planar conic sense-free. Found on the
way: `CreaseIndex::build` paired neighbours by EXACT curve equality, which
two half-edge copies with opposite normal sense never satisfy, so on real
boolean outputs every planar crease had `s_other = None` — now
`curves_coincide`. Spec `yang_451_corner_transit.md` §3ak,
`yang_45_boundary_point_domain_certificate.md` §10.

**Anchor sweep (P0040's numbers, cap tilted 0.15 / 0.3):** the mirrored
corner is CORRECT and silent under the census probes — no engine-level
customer for the conic arm today; pinned at unit level on real output
topology (tilted cylinder ∩ box). The sweep's one failing window,
y ∈ [−167.4, −159.9], is a graze family — the skew small cylinder's far
generator tangent to the big lateral from inside at y = −160.807 — present
with a FLAT cap too (`reassembled output would be non-2-manifold`), three
STOP texts with the oblique cap; follow-up reproducer
`s4_conic_crease_in_plane_chain.rs::an_internal_skew_cylinder_graze_window_stops_loudly`
(`#[ignore]`d). Anchor against the Case-III guard's demand before any remedy.

**Measurement (release, 8 jobs, 900 s; wall 947.3 s): 340C / 0W / 19E / 5EE /
0T over 364** — ZERO category moves, ZERO detail drift versus the committed
baseline. yang-rs 1571 / 0, kernel-v2 865 / 0, clippy + fmt clean.

**Prospector seed 5 (200 candidates, 930 s at 8 jobs, run on f73635d9 — the
incidence-count gate, before this generalization): 185 C / 10 E / 3 W / 2 T.**
The fresh-geometry ERROR rate by seed, same generator v3: 30 % (seed 1,
n = 40) → 10.5 % → 16 % → 7 % → **5 %**. The 10 ERROR rows are TEN distinct
signatures (one per text), one of them the known harness hole (`GeomRef …
Output key Main not found`: a disjoint `∩` annihilates the model); the others
are kernel STOPs — `face # is degenerate (zero-area)` on a converted input
(star7(0.14) boss), `geometric face resolution failed for kept triangle`
(gear17 boss, circle cut, 2 steps), two `reassembled output would be
non-2-manifold`, `NonManifoldVertex`, `SelfIntersectingBooleanOutput`, two
`ring rejected by CDT`, `NonPlanarFace`. The 3 WRONG rows: two
`wrong[exact_volume]` (to adjudicate against the cut-auto-reversal oracle
hole, the seed-4 mechanism) and one **`wrong[volume_magnitude]`** (index 39,
5 steps ending in a non-convex `∩` — a NEW oracle text, adjudicate first).
The 2 TIMEOUTs are BUILD-phase (`steps: 0`). Minimization and promotion are
the next curated step (`PROSPECT_SEED=5 … prospect_minimize`); nothing from
seed 5 is in the corpus yet.

## 2026-10-13 — the Stage-4 triple-corner gate admits by INCIDENCE COUNT; the seven-times-reopened junction-map enumeration is RETIRED; canonical 340C / 0W / 19E / 5EE / 0T over 364, byte-identical

**Not a conversion — a structural replacement, measured.** The audit of
2026-10-13 asked whether the campaign was hardening the kernel or carving
special cases, and the triple block's admission gate was the clearest
special-casing archetype in the stack: `n_maps` counted the vertex's
membership in seven single-curve maps and admitted it at ≥ 2, OR when one of
six predicates held — `same_type_junction` (KV16), `circle_pair_corner`
(C0067), `pp_conic_corner` (R0070, P0004), `torus_conic_mix` (R0050),
`ell_pair_corner` (P0025), `line_pair_corner` (P0027) — each predicate a
session spent on a corner one map "counted zero" for. One statement after the
gate the block fetched `vert_surfs[v]` and required exactly three distinct
surfaces: Yang §4.5.1's own predicate, already computed.

**Change:** the enumerated gate and its six predicates are deleted; admission
is `surfs.len() == 3` alone. The candidate set (`cand`: every vertex of every
curve map plus the torus edge set), the Newton, the displacement gate, the
§4.5.1 domain certificate and the bookkeeping that pulls a resolved vertex out
of every single-curve map are unchanged. `YANG_ELL_PAIR_CORNER` is deleted
(`stage4_relocate::ellipse_pair_coplanar` survives `#[cfg(test)]` for its unit
pins); `YANG_LINE_PAIR_CORNER` governs only the line arm's routing of a second
record. The P0025 / P0027 kernel-v2 chain pins and P0004 / C0067 / R0050 /
R0070 corpus rows now guard the general gate.

**Measurement (release, 8 jobs, 900 s; wall 935.4 s): 340C / 0W / 19E / 5EE /
0T over 364** — versus the committed Amendment-3 baseline, per-case diff over
all 364: ZERO category moves, ZERO detail drift on any ERROR / EXPECTED_ERROR
row. yang-rs 1568 passed / 0 failed (8 ignored), kernel-v2 864 / 0 (7
ignored), clippy `--all-targets -D warnings` and fmt clean.

**Reading:** on every case the corpus holds, the incidence count admits
exactly the vertices the thirteen-predicate gate admitted, or admits more and
resolves them identically. Whether it converts anything NEW (a corner carried
by a curve-type combination no case has yet exhibited — the eighth map) is
what the next prospector seed measures; by construction there is no eighth
map left to count zero.

## 2026-10-12 (seed 4, P0041) — P0041 CONVERTED: not a yang STOP — kernel-v2's body splitter clustered shells by their B-Rep VERTEX hull, a cylinder boss's hull is its seam, and a cavity sunk into the boss became a "body" of its own

**Anchor.** P0041 is seed 4's index-42 lineage minimized 8 → 3 ops
(`circle:boss convex4:cut convex4:cut`), and `KV2_SHELL_CONTACT_PROBE=1` /
`KV2_PLANE_TRACE=1` show the same two-stage shape on the minimum and on the
lineage. The boss is an x-axis cylinder r 110, x ∈ [0, 210]. The first cut is a
square of half-diagonal 40 on the plane x = 200 — 10 below the top cap — with no
`direction`, and the auto-reversal (both the engine's and the chain's) sweeps
it INTO the body, x ∈ [100, 200]: a wholly enclosed subtract. The clear-operands
census reads `A [Clear] B [Clear inside]`, the set-algebra path mints the
2-shell solid (boss + complemented cavity) correctly — and then the adapter's
`boolean_subtract_multi` calls `split_solid_into_bodies`, whose clusters are by
the hull of each shell's loop VERTICES. A plain cylinder has exactly two,
both on its seam, so the boss's "box" was a line segment on its lateral, the
cavity's box (y ∈ [−27.7, 39.7], z ∈ [36.3, 103.7]) met nothing, and the
engine received TWO bodies. The second cut — a diamond of half-diagonal 200
on the plane x = 100, swept x ∈ [100, 200], sharing the cavity's floor AND
ceiling planes and reaching past the lateral on three sides — then ran as two
subtracts (the two `A [Contact] B [Contact]` census lines): the boss alone,
which completes, and the inside-out cavity shell alone, whose Stage-0
overlay pairs the cavity's floor and ceiling with the diamond's caps and
whose output keeps both squares as faces with every edge used once —
`InvalidBooleanOutput("an undirected output edge is not used by exactly two
directed edges")`. The lineage does the same from a cavity at x ∈ [39.8,
150.6] (its `input A` is six planes with inward normals and no cap of the
body — the signature of this shape).

This is the seed-4 WRONG rows' mechanism (the engine's `solids_projection_range`
measuring a cylinder's "bulk" on its two seam vertices) with a KERNEL
customer: the splitter's docstring promised "a void shell (its AABB nested
inside the lump's) stays with its lump", true for planar lumps, whose vertex
hull IS their box, and false for every curved one.

**Fix (kernel-v2, structural).** `shell_aabb_clusters` now clusters by
`introspect::conservative_shell_aabb`, the per-shell form of the solid bound
`conservative_aabb` already computes (vertex hull grown by each conic edge's
circle box, cylinder and cone faces by their slab, sphere and torus by the
centre box); a shell with no cheap bound (an unbounded-bulge edge curve)
overlaps everything — the splitter never over-splits. Spec
`kv2_multishell_boolean_operands.md` Amendment 2; prospector spec §8 lesson 4.

**Follow-up (2026-10-13, CI on the push).** The honest boxes exposed the other
half of the proxy: box OVERLAP union-find glued two DISJOINT lumps into one
body once their boxes were real — R0052 (a gear revolve beside an oblique gear
extrude that never meet) went from two bodies to one, and the wasm-bridge
`render_view_parity` golden caught it (the corpus did not move: the assay
checks volume, not body count). The splitter now clusters by ORIENTATION and
CONTAINMENT: an outward shell (`mass::shell_signed_volume` > 0) is a body; a
void files with the innermost lump whose conservative box contains its own;
never over-split (an unplaceable void stays with the lump it overlaps most).
Spec Amendment 3; pins `disjoint_body_split.rs` (two new, one RED under box
overlap); parity golden unchanged and green. Corpus re-measured: **340C / 0W /
19E / 5EE / 0T over 364** (wall 943.6 s), zero category moves, one detail
drift — P0046's `FaceId(60)` → `FaceId(82)` in the same `ring rejected by CDT`
text: its convex3 cut severs the boss into two outward pieces, which box
overlap had kept as one body and orientation now makes two, so the circle
boss auto-union runs three times (`KV2_SHELL_CONTACT_PROBE=1`: two `Clear`
disjoint sums and the one `Contact` union that STOPs) and the STOP's arena
numbering moved with it; same site, same class.

**Measured.** With the void kept with its boss the second subtract sees the
2-shell operand (`A [Contact, Contact] B [Contact]`), yang's cavity-agnostic
in/out labelling opens the cavity into the cut, and P0041 reads
**SUPPORTED_CORRECT 0.9 s** (mesh volume 4.6694e6 against the exact
π·110²·210 − 100·33078.13 = 4.6750e6, the 0.12 % being the render mesh's
chord deficit; kernel-v2's analytic volume on the B-Rep is within 5e-4 of the
exact value in the pin). The un-minimized 8-op lineage completes with no
engine error. Corpus (release, 8 jobs, 900 s): **340C / 0W / 19E / 5EE / 0T over 364** (wall 973.2 s) — versus 339C / 0W / 20E exactly ONE move, P0041 ERROR → SUPPORTED_CORRECT, zero regressions, zero detail drift; the 19 ERROR rows are the seven C-series walls, P0026 and the open seed-4 tail P0042–P0052.

**Pins.** kernel-v2 `tests/void_shell_stays_with_its_lump.rs` (the boss +
cavity solid splits to ONE body — RED before: 2; the P0041 chain completes
as one shell with the exact volume); smoke pin `P0041 → SupportedCorrect`.
The spec's planar disjoint-lump and void tests are unchanged.


## 2026-10-12 (seed 4, later) — P0040 CONVERTED: a circle crease seen from the PLANAR face that contains it divided nothing, and the §4.5.1 transit could land its corrected junction OUTSIDE the face it transited onto

**Anchor.** P0040 is seed 4's index-190 lineage truncated to its first two
ops with the lineage's own coordinates (no rounding), and its
`KV2_OUT_TWIN_PROBE` / `YANG_451_CORNER_PROBE` output is identical to the
lineage's, so the site is honest. Two plain cylinder bosses: z-cylinder
r 450.896 × h 540.379; x-cylinder r 290.089, x ∈ [−271.499, 39.046], axis at
(y −112.404, z 370.941), whose start cap pokes out of the big lateral and
above the big top cap. The exact big rim clears the small cylinder's
footprint on the top cap by 12.1 at the corner where the small start cap
meets the top cap; the big rim's Stage-1 chord (sagitta 10.7) runs 3.5 INSIDE
it. So the arrangement holds two mesh triple points the exact topology does
not have, and Stage 4 solved both exactly on the extended surfaces:
v50 → {top cap, big lateral, small lateral} at (−286.87, −347.87, 540.38),
15.4 outside the small lateral's x-range; v53 → {top cap, big lateral,
start-cap PLANE} at (−271.50, −359.99, 540.38), 9.9 outside the start cap's
disc (300.0 from its axis against r 290.09). The §3t certificate fired on
v50, the §3u transit re-solved it ON the start-cap plane — at v53's phantom —
and the emission wrote it (`[s451-apply] WRITTEN`); v53's own step, within the
cap plane from inside the rim to outside it, fired nowhere. The top cap's
output loop ran the rim circle and the rectangular hole through that one
vertex and kernel-v2 refused the body (`an undirected output edge is not
used by exactly two directed edges`).

**Two certificate gaps, one cause.** (1) Both certificates divide a face's
domain by the crease circle's PLANE, which for a planar face that CONTAINS
the circle is the face's own plane — a zero residual at both ends of any
in-plane step. The domain boundary of a cap is RADIAL: `crease_divider_for`
now presents the rim's cylinder to such a face (the plane stays the divider
for a curved face), and the postcondition's `CreaseExtent::Circle` arm reads
the crossing's axial offset against it. (2) The transit solver's
neighbour-domain postcondition asks whether `p_trunc → j` crosses one of the
neighbour's creases, but `p_trunc` lies ON `C_b` by construction and an
on-crease start is exempt from the sign-change test — so for `C_b` itself it
could never fire. `transit_lands_inside_neighbour` certifies the SIDE `j`
lands on against the B-Rep face (a planar face is inside its OUTER-loop
circle and outside an inner one; a curved band is on the side of the circle's
plane where its other loop vertices are; no carrying face ⇒ undetermined,
today's behaviour, said in the census). Spec `yang_451_corner_transit.md`
§3aj and `yang_45_boundary_point_domain_certificate.md` §9.

**Measured.** `ASSAY_CASE=P0040 single_case` with
`YANG_S45_BOUNDARY_DOMAIN_LOG`: both transits decline, the postcondition
records TWO fires (`v50 B:2 f_pre −2.401 f_post +15.374`, `v53 B:0 f_pre
−2.839 f_post +9.928` — the second is the radial divider's), and the LOCAL
§4.5.2 ladder's first rung (`step/2`, 12 extra rim samples on A, 6 on B)
emits 194 triangles, 0 unpaired, 0 improper, 0 fires and is adopted:
**SUPPORTED_CORRECT 0.9 s**. Corpus (release, 8 jobs, 900 s): **339C / 0W / 20E / 5EE / 0T over 364** (wall 938.8 s) — versus the post-promotion 338C / 0W / 21E exactly ONE move, P0040 ERROR → CORRECT, zero regressions, zero detail drift; the 20 ERROR rows are the seven C-series walls, P0026 and the open seed-4 tail P0041–P0052.

**Pins.** yang-rs `tests_unit/s451_crease_domain.rs` ×2 (the radial divider
in both certificates on a cap fixture; a hand-built closed unit cylinder
B-Rep for the crease index and the transit certificate, inside / outside /
on-rim / below / above / undetermined); kernel-v2
`tests/s451_transit_neighbour_side_chain.rs` (P0040's two bosses: one shell,
Euler balanced, proper volume, no output vertex on the phantom corner); smoke
pin `P0040 → SupportedCorrect`.

## 2026-10-12 (seed 4) — prospector seed 4 (200 candidates) adjudicated: the 14 ERROR rows are **eleven** texts at **thirteen** distinct STOP sites; all **three** `wrong[exact_volume]` rows are the cut-auto-reversal disagreement (kernel right every time); promoted P0040–P0052; **corpus re-measured: 338C / 0W / 21E / 5EE / 0T over 364** (release, 8 jobs, 900 s; wall 926.3 s — the thirteen new ERROR rows and nothing else moved; every new case is 0.1–78 s)

`PROSPECT_SEED=4 PROSPECT_COUNT=200 PROSPECT_JOBS=8 PROSPECT_BUDGET_SECS=900`
(spec `specs/assay_prospector.md`) returned **182 SUPPORTED_CORRECT, 14 ERROR,
3 SUPPORTED_WRONG, 1 TIMEOUT** in 968 s at 8 jobs — 16 report signatures, 0
UNSUPPORTED. Every verdict was measured on HEAD `8bc9007e` (P0039 CONVERTED).
The seed-3 lessons were applied as written: minimize per signature in
PARALLEL (thirteen `prospect_minimize` invocations at once, each restricted
with the new `PROSPECT_SIGNATURE=<substring>` knob; the whole minimize phase
took ~25 min wall instead of hours), probe every row for its SITE, compare the
minimum's site with its lineage's, and open the `wrong[exact_volume]` bucket
by prefix-judging.

### The three SUPPORTED_WRONG rows: the kernel is right in every one

All three are the ledgered cut-auto-reversal disagreement, and this seed names
its mechanism precisely. The exact chain decides a direction-less cut by the
target's **bounding-box** mid-extent along the sketch normal; the engine
(`feature-engine/src/rebuild.rs`, `solids_projection_range`) decides it from
the target's **B-Rep vertices** — and a plain cylinder has exactly TWO, both on
its seam. On index 115's 2-op prefix (a cylinder r 99.5 along x, a circle cut
on an oblique plane) the engine's vertex range along the normal is
`[78.1, 93.7]` against a sketch projection of 42.3 ⇒ sweep +n, while the
chain's box range is `[-128.6, 142.6]` (mid 7.0 < 42.3) ⇒ sweep −n
(`EXACT_CUT_TRACE=1`, a knob added this session next to `FE_CUT_TRACE=1`).
The two sides modelled different solids.

| candidate | first diverging op | kernel | exact | explicit `direction` = the engine's traced sweep | the other sign |
|---|---|---|---|---|---|
| index 115 (3 ops → 2-op prefix `circle:boss circle:cut`) | op 2 | 1.053496e6 | 7.209688e5 | **SUPPORTED_CORRECT**, volume byte-identical | CORRECT at 7.146650e5 — the chain's own reading to 1 % |
| index 36 (7 ops, 2 bodies) | op 7 (`convex3:cut`; prefixes 2..6 all CORRECT) | 4.203393e5 | 5.373347e5 | **SUPPORTED_CORRECT**, byte-identical | CORRECT at 5.394454e5 |
| index 137 (5 ops, 9 bodies) | op 3 (a cut that ANNIHILATES one of 8 bodies) | 1.346343e-2 | 1.201897e-2 | **SUPPORTED_CORRECT**, byte-identical | CORRECT at 1.206463e-2 |

Independent reading for index 115: integrating the authored cylinder against
the authored oblique cut cylinder exactly in x on a 1200 × 1200 (y, z) grid
gives a remaining volume of **1.054589e6** against the kernel's 1.053496e6
(0.1 %, the chord deficit) and the chain's 7.21e5. So the kernel is right, the
chain modelled the wrong sweep, and — this is new — the ENGINE's proxy is the
weak one: "the measured body's mid-extent along the axis — a bulk property"
(its own comment) is measured on vertices that, for a curved body, do not
represent its bulk at all. The oracle hole and the engine proxy are the same
defect seen from two sides; neither is kernel, and neither is promoted. The
engine side is now a named follow-up (spec `assay_prospector.md` §8): measure
the TRUE extent along the direction (tessellation or curved-edge extremes),
and give the chain the same definition.

### Thirteen promotions, one per distinct STOP site

All thirteen are ERROR-class pins with `derived_meta: true` — the pin IS the
expectation and a conversion moves it. Site probes: `KV2_OUT_TWIN_PROBE`
(the `from_yang.rs` edge-pairing gate, dumps every once-used key and the loops
touching it), `YANG_LRR_PROBE`, `KV2_SELFX_SITE_PROBE`, `KV2_RING_REJECT_PROBE`,
`KV2_CYLPATCH_PROBE`, `YANG_451_CORNER_PROBE`. Feature floor: the tightest is
P0047 at 87 × `MIN_FEATURE_SIZE` (8.71e-5), then P0048 at 117 ×; every other
promotion is ≥ 1.4e3 ×. Scale: judged at ×1e-3 and ×1e3 through a rescaled
`.recipe.json` (`PROSPECT_RECIPE`); the column records what changed.

| case | source | ops | error text | SITE | ×1e-3 / ×1e3 |
|---|---|---|---|---|---|
| ~~**P0040**~~ | #190, min 8→2 by TRUNCATION ONLY (`circle:boss circle:boss`, the lineage's coordinates) | 2 | auto-union `InvalidBooleanOutput("an undirected output edge is not used by exactly two directed edges")` | `from_yang.rs` pairing: the top cap's 42-edge loop runs the rim circle AND the rectangular hole through ONE vertex, v50 at (−271.50, −359.99, 540.38) = the {top cap z = 540.38, big lateral r 450.9, start-cap PLANE x = −271.50} triple point — which is **10 units (3.4 %) outside the start cap's disc** (300 from the small axis, r 290.09), so no exact edge ends there. The true corner is {top cap, start cap, small lateral} at (−271.50, −347.87, 540.38), 12 units away; the rim chord sagitta is 10.7 and `YANG_451_CORNER_PROBE` shows the triple gate (d_ε 13.85) accepting the mesh vertex's relocation onto the phantom (`v=50 rho=17.8 gate=124.9 metric=slab`). Same probe output on the lineage | **CORRECT / CORRECT** — scale-sensitive in BOTH directions. ~~ERROR 0.1 s~~ **CONVERTED 2026-10-12 (seed 4, later)** → SUPPORTED_CORRECT 0.9 s (the radial divider + the transit's neighbour-side certificate; see the section above) |
| ~~**P0041**~~ | #42, min 8→3 `circle:boss convex4:cut convex4:cut` | 3 | `boolean_subtract` the same text | Seg edges of a planar cap loop (yang face 0 at x = 100) used once; the lineage: the same on its plane x = 124.88 | same / same — ~~ERROR 0.1 s~~ **CONVERTED 2026-10-12 (seed 4, P0041)** → SUPPORTED_CORRECT 0.9 s (the body splitter's vertex-hull box; see the section above) |
| ~~**P0042**~~ CONVERTED 2026-10-15 (retirement 3) | #11, min 5→3 `convex4:boss convex5:rev circle:boss` | 3 | auto-union Stage-4 `LocalRefinementRequired` | `stage4_correct.rs:13243` — `relocate_onto_implicit_pair` returned None (v29). **Not the lineage's site** | CORRECT / same |
| ~~**P0043**~~ CONVERTED 2026-10-15 (retirement 3) | #11 **UN-MINIMIZED** `circle:boss circle:cut circle:∪ convex5:rev circle:∪` | 5 | the same text | `stage4_correct.rs:13236` — `surface_pair_endpoint_mix` (P0026's site, there a minted tangency; here generic): v38 on a cylinder (r 487.5, axis x) × cone (half-angle 0.019) pair edge whose endpoint also lies on the cylinder's cap plane, `n_inc_surfs=3 {A cone, B plane, B cylinder}`, `cone_ell=true`, no junction map claims it | — (unminimized) |
| ~~**P0044**~~ CONVERTED 2026-10-13 (wedge) | #37, min 6→4 `convex4:boss convex4:boss star6(0.45):sym circle:cut` | 4 | `boolean_subtract CurvedGeometryMismatch "bounded cylinder patch must have exactly one material-CCW loop"` | kernel-v2 `validate/faces.rs`: the cut cylinder's lateral (r 0.133, axis y) keeps ONE loop, wrap 0, mean_h 8e-4, NEGATIVE area2 (LineSegment + Arc + EllipseArc …) — zero material-CCW loops; identical face on the lineage — the wedge arm's span classification (§"2026-10-13 (wedge)") | same / CORRECT |
| **P0045** | #88, min 7→3 `convex4:boss circle:rev convex3:boss` | 3 | auto-union `TessellationFailed "torus patch UV-CDT failed …"` | P0003's text on P0030's recipe shape, with a prism that TOUCHES the torus (so the whole-shell passthrough does not apply); same text on the lineage (FaceId 21) | same / same |
| **P0046** | #108, min 6→4 `convex4:boss convex7:rev convex3:cut circle:boss` | 4 | auto-union `ring rejected by CDT` | a FOURTH locus of the P0002 / P0013 / P0036 text (lineage FaceId 1394) | same / same |
| **P0047** | #159, min 8→4 `star7(0.66):boss circle:cut convex4:rev-cut circle:cut` | 4 | `boolean_subtract` `ring rejected by CDT` | a 32-point hole-free planar ring at scale 1.7e-4 (`cdt_err=TriangulationFailed outer_len=32`), the same ring on the lineage (FaceId 210) | same / same |
| ~~**P0048**~~ CONVERTED 2026-10-16 (Phase 2a-ii) | #158, min 5→3 `convex4:boss convex6:boss circle:boss` | 3 | auto-union `malformed B-Rep topology: face 2: interior junction (…) is within the weld band of 2 distinct grid edges — ambiguous edge-split (consumed postcondition)` | `stage1_tessellate.rs` inc-4e splice: a Stage-1 junction mint landing at a cylinder-grid CORNER; same point to 3 digits on the lineage. **Index 139** (`convex4:boss ×3 circle:cut`, subtract, scale 2e-3, 1.4e3 × floor, same class at ×1e-3, CORRECT at ×1e3) raises the same return and is NOT promoted separately | same / CORRECT |
| ~~**P0049**~~ CONVERTED 2026-10-14 (Phase 1f, T6) | #175, min 7→3 `convex4:boss circle:cut nonconvex9:rev-cut` | 3 | `boolean_subtract SelfIntersectingBooleanOutput { 31 × 34, penetrations: 3 }` | two PLANAR faces (the lineage: 67 × 71, 12 penetrations, the same triangle pair to 3 digits). Not P0021's cylinder × cylinder nor P0031's cylinder × plane | same / same |
| **P0050** | #193, min 5→4 `convex4:boss circle:rev circle:sym gear22:∪` | 4 | explicit-Union `ring rejected by CDT` | a FIFTH locus (lineage FaceId 1156), a 22-tooth gear | CORRECT / same |
| ~~**P0051**~~ CONVERTED 2026-10-15 (retirement 2) | #188, min 7→4 `convex8:boss convex4:− circle:cut circle:boss` | 4 | auto-union `Stage-1 chart triangulation of face 14 cannot meet the face's chord budget after 4 domain-grid round(s) (worst interior edge 1.765× the budget)` | a NEW text: the seeded chart path's domain-grid refinement converges 1.77× over budget | stops earlier / same |
| **P0052** | #84, min 8→3 `gear12:boss circle:cut convex7:rev-cut` | 3 | `boolean_subtract TessellationFailed "surface-pair Newton projection did not converge"` | kernel-v2 `tessellate/sampling.rs`; the lineage (686 s under the prospector) raises it on FaceId 1370, the minimum on FaceId 992 | — |

**Two of seed 4's minima are NOT the lineage's finding.** #11's 3-op minimum
STOPs seven lines away from its lineage in the same function but at a
different return — `relocate_onto_implicit_pair` failing (P0042) versus the
endpoint-mix decline (P0043) — so, as for P0026/P0027 and P0028/P0029, both
halves are promoted. Every other minimum reproduces its lineage's probe output
(same loop, same triangle pair, same ring, same face shape).

### Duplicates and retirements, with reasons

| rows | why not promoted |
|---|---|
| `cone periodic strip (2 encircling rims) not yet supported (KV14 Slice E holed frustum band — later sub-slice)` ×1 (index 41, auto-union) | the DOCUMENTED deferred sub-slice, as in seeds 1 and 3 |
| `interior junction … within the weld band of 2 distinct grid edges` ×1 (index 139) | P0048's site on a subtract — one case per site (recipe above) |
| `wrong[exact_volume]` ×3 | the cut-auto-reversal disagreement (above); the kernel is right in all three |
| TIMEOUT ×1 (index 64, `steps: 0`, a BUILD-phase timeout) | re-run with NO budget per the seed-3 rule it completes in **1341 s wall** and reads **SUPPORTED_CORRECT** (8 ops `convex8:boss nonconvex6:cut gear9:rev nonconvex7:cut convex4:cut nonconvex5:cut convex7:− convex6:solo`, scale 5.9, a 9-tooth gear revolve) — an honest CORRECT whose cost exceeds the 900 s budget, the seed-3 index-48 shape without the silent wrong. Not a finding; the honest histogram is **183 C / 14 E / 3 W / 0 T** |

### Tooling that landed with this seed

- `prospect_minimize` takes `PROSPECT_SIGNATURE=<substring of the signature or
  its slug>` and skips a signature whose `findings/<slug>/README.md` exists
  (`PROSPECT_REDO=1` to redo) — seed 3's lesson 5, built in. Thirteen
  minimizers ran side by side.
- `EXACT_CUT_TRACE=1` prints the exact chain's auto-reversal inputs (targets,
  box, projection range, sketch projection, basis normal, decision) at every
  direction-less cut — the twin of the engine's `FE_CUT_TRACE=1`.
- Minimizer hazard, operational: a `cargo` build that rewrites the `prospect`
  test binary while a minimizer is running makes its next verdict children
  fail to spawn (`driver: cannot spawn`); the README then records `final
  signature: error[driver: cannot spawn …]` and the `-min.waffle` is not
  written — re-judge the `-min` stem through `PROSPECT_RECIPE` to materialize
  it (P0052 was recovered this way).

## 2026-10-12 (latest) — P0039 CONVERTED: the §4.5.2 STOP ladder ended at the fixed `[2, 4]` when the natural certificate was satisfied — each rung's denser mesh crossed the NEXT tooth corner, and the op converges at the ceiling

**Anchor (`replay_waffle_env` on the un-minimized index-42 lineage,
2026-10-12).** The lineage raised the signature verbatim (`Stage-4 relocation
region around vertex 197 is invalid: RelocationCrossedCarrierVertex` on the
gear's auto-union; the minimum reads v139), so the site was honest. The body
A is a non-convex 9-gon boss ∪ a circle boss (cylinder A:7, r 8.4678e-3,
Stage-1 chord band d_ε = 2.654530e-4); B is a 23-tooth gear boss (644-vertex
profile, smallest segment 2.3862e-5). `YANG_S4_CARRIER_DOMAIN=census`: the
gear's cap∩flank edge pierces the cylinder 1.5e-4 below its chord facet, the
relocation along the edge travels 1.6258e-4 and crosses the still tooth
corner v1200 {cap, flank 285, flank 286} by 1.2602e-4; the corner clears the
cylinder by 1.185749e-4, demand **2.24**, inside the fixed `[2, 4]` ladder.
The corner-transit planner's corrected triple {A:7, cap, 286} converges on the
cap∩286 edge (t 0.9716, in-segment) but that edge is not corner-incident to
v1200 (`q_end 1.19e-4` — the flank facets here are shorter than the overrun),
so the plan is `NoRealCandidate`: Fig. 13's excluded shape, the paper's own
hand-off to §4.5.2. The ladder ran d_ε/2 (`LocalRefinementRequired` v149) and
d_ε/4 (`RelocationCrossedCarrierVertex` v161, re-read demand **14.6** at the
NEXT corner along the tooth, clearance 4.5466e-6, whose real transit walks
into `AmbiguousExit(5)`) and ended: `BUDGET EXHAUSTED`.

**The measured ladder (`YANG_452_ROUNDS=2,4,8,16,32,64`).** d_ε/8 crosses a
third corner (demand 7.3); d_ε/16 and d_ε/32 STOP `LocalRefinementRequired`;
**d_ε/64 converges** — 9100 tris, 0 unpaired, 0 improper — and the case reads
SUPPORTED_CORRECT on every oracle. The lineage walks the same ladder and
converges at the same rung (volume 3.711713e-4). The certificate read at the
natural resolution names the rung that places the corner the NATURAL mesh
crossed; it cannot see the corner the refined mesh will cross. "The fixed
ladder satisfies the demand" was true of the natural site and said nothing
about the rungs the ladder stopped short of — the mirror image of P0015
(2026-10-03), where a demand past the ceiling ran NO rung.

**Fix (yang-rs `boolean.rs`, `refine_452_rounds_for`).** The
no-certificate / satisfied-certificate arm now returns the whole doubling
budget `[2, 4, 8, 16, 32, 64]`: the fixed ladder is the FLOOR of the
sequence, never its end; the certificate still picks the START (R0085's
18.19 ⇒ `[32, 64]` bit-for-bit) and nothing below the ceiling ends the ladder
but convergence, the Q3 strict-decrease monitor or the budget — the paper's
"repeated if optimization failure persists" (`refs/text/yang2025_hybrid_boolean.txt:665-670`).
The boundary-domain ladder keeps its fixed `[2, 4]` deliberately (it runs on
ops that EMITTED; the gear cases keep fires at every rung and would pay six
whole ops each while CORRECT). Blast radius: only ops that failed BOTH fixed
rungs change behaviour, and every such op previously failed its boolean —
P0039 converts, P0026 (the adjudicated minted tangency) keeps
`LocalRefinementRequired` at every rung including d_ε/64 and stays loud
(2.8 s). Spec `yang_452_local_refinement` §11. Pins:
`yang-rs/tests_unit/s452_under_resolution_ladder.rs`
(`no_certificate_runs_the_fixed_budget_then_on_to_the_ceiling`,
`resolved_sites_start_the_fixed_budget`,
`p0039_demand_inside_the_fixed_ladder_still_reaches_the_ceiling`) and the
smoke pin `("P0039", Category::SupportedCorrect)` — a kernel-v2 chain test is
deliberately not added: the 644-vertex gear at six rungs is a release-only
workload the CI smoke gate already runs.

**Measured.** P0039 → SUPPORTED_CORRECT 54.6 s (six rungs, the last on an
11 496-triangle cylinder operand; before: ERROR 6.8 s). P0026 → ERROR 2.8 s,
unchanged text. Smoke pin flipped.

**Corpus (release, 8 jobs, 900 s; wall 956.6 s): 338C / 0W / 8E / 5EE / 0T + 0 UNSUPPORTED over 351 — versus the 2026-10-12 (late) canonical exactly ONE move, P0039 ERROR → CORRECT, zero regressions, zero detail drift. The 8 ERROR rows: seven C-series walls + P0026 (the adjudicated minted tangency); the P-series tail is EMPTY.**

## 2026-10-12 (late) — P0038 CONVERTED: a cylinder lateral SHEARED past a full turn has no seam meridian — the chart is the universal cover

**Anchor (`replay_waffle_env` on the un-minimized index-129 lineage;
`YANG_T145_PROBE` unwrapped walk, 2026-10-12).** The lineage raised the
signature verbatim (its face 328, 6.9927 rad; the minimum now reads face 15,
7.5551 rad after the P0036/P0037 conversions renumbered its body), so the
site was honest. Face 15 is the unit cylinder boss's lateral (axis +x,
x ∈ [−0.6, 0.8]) in the union of the three bosses: two OBLIQUE diamond prisms
meet it on both sides, their plane∩cylinder ellipses carrying the loop from
rim to rim. The walk: bottom rim arc −51° → 295° at v = 0, up the ellipse
walls 293° → 335° → 382° to the top rim at v = 1.4, top rim arc 382° → 54°,
down the far walls 87° → 41° → −7° → −51°. Winding zero, unwrapped range
432.8° = 7.5551 rad. The complement wedge is (295°, 309°) at the bottom and
(22°, 54°) at the top — it rotates ~290° between the rims, so no generator
meridian misses the face, which is why Slice A's single-sheet unroll
(seam in the complement wedge) had no wedge to put its seam in. Yet every
circle of latitude meets the face in under a full turn: the ledger's "a
cylinder patch whose own boundary wraps past a full turn" is a SHEARED band,
an embedded disc, not a helix.

**Fix (yang-rs only, `stage1_tessellate.rs` holed-lateral path +
`chart_crossing.rs`).** An embedded disc bounded by a null-homotopic loop
lifts homeomorphically to the cylinder's universal cover, so the loop's
unwrapped polyline is a simple chart polygon there: when a bounded patch's
outer loop unwraps to ≥ 2π the chart IS the cover — `cover_theta` holds each
boundary vertex's cover azimuth, the seam is the unwrapped minimum,
`project_at` reads the cover angle instead of `rem_euclid`, and Steiner
points lift back by `θ = cut + u/r mod 2π` unchanged. Windows are placed at
the one copy of their first vertex inside the outer chart polygon (even-odd;
none/several is a typed STOP). Certificate: the lifted polygon and its 2πr
translate are disjoint (no crossing, no nesting) — a face wider than a turn
on some latitude is refused; a cone is admitted only while its developed
angle stays under 2π. Every face below 2π keeps the Slice A seam
bit-for-bit. Gate `YANG_S1_COVER_UNROLL=0|off`. Spec
`yang_stage1_curved_holed_patch` §"Slice I". Pins:
`yang-rs/tests_unit/s1_cover_unroll.rs` (a hand-built 380° sheared band:
the verbatim STOP with the arm off, on-surface / quarter-turn-chord / area /
wedge-free with it; `unwrap_loop`; `chart_point_in_polygon`) and
`kernel-v2/tests/s1_cover_unroll_chain.rs` (P0038's four ops through
`extrude` + `boolean_op`: RED under the gate with the verbatim STOP, GREEN
with the arm).

**Measured.** P0038 → SUPPORTED_CORRECT 4.6 s (face 15 span 7.5551 rad, no
windows; chart census interior_max 0.756 of the bound). The un-minimized
index-129 lineage builds through all eight ops (before, the cut was an
engine error). Smoke pin flipped.

**Corpus (release, 8 jobs, 900 s; wall 1053.5 s): 337C / 0W / 9E / 5EE / 0T + 0 UNSUPPORTED over 351** — versus the 2026-10-12 (night) canonical exactly ONE move, P0038 ERROR → CORRECT, zero regressions, zero detail drift. The 9 ERROR rows: seven C-series walls + P0026 + P0039.

## 2026-10-12 (night) — P0037 CONVERTED: the Stage-1 self-contact guard halved the rim N while the chart path's census bound never moved — a cylinder lateral now halves its CHART bound

**Anchor (`replay_waffle_env` on the un-minimized index-189 lineage;
`YANG_SPLIT_PROBE` + `YANG_S1_CHART_PROBE`, 2026-10-12).** The lineage raised
the minimum's signature verbatim (faces 0 and 2, four rounds), so the site was
honest. The body is a cylinder boss (r 36.1 along +y, 64 tall) cut by an
equal-radius cylinder along x at (y 31.2, z 37.2), x ∈ [9, 36]: the cut's
start-cap plane x = 36 passes 0.1 inside the boss wall, leaving a LENS of
material at most 0.1 thick beyond the plane and a sliver of cap between the
boss rim (z = ±2.685 at x = 36) and the cutter circle (z ≥ 1.1) — the ledger's
"a face's chord band reaches another face of the SAME solid", exactly, and far
above the feature floor (0.1 against 1e-6). Face 0 is the boss lateral, face 2
the cutter lateral; both take Stage 1's seeded CHART path, whose interior
census enforces `sag_bound = min(budget, demand)` with the OPERAND budget
1.496 (the rim AABB × 1e-2 on a 36.1 radius) and `demand: None`. A chord
leaving the lens corner (azimuth 4.27°) for a grid row more than 8.54° away
ends at x < 36 and passes through the cutter lateral. The guard's cylinder
channel is the shared rim N, which only CAPS the chart's seed-grid step
(32.7° → 7.66° over N 11 → 47); the census bound stayed 1.496, and the chord
from the corner to the nearest grid row spanned 13°, 15°, 10.2°, 13°, 8.87°
— the grid's phase against the corner, never a halving (contact deviations
0.145 / 0.17 / 0.098 / 0.133 / 0.086). The derived rule was being applied to a
channel the chart path does not read.

**Fix (yang-rs only, `stage1_tessellate/self_contact.rs`).** `refine_face`'s
cylinder arm records, besides the rim-N demand, a per-face chart bound: half
the bound in force (`current_face_bounds[f]`, else the operand budget — the
same `curved_chord_bound` / `ellipse_rim_chord_bound` value the chart receives
as `budget`). `cylinder_seed_step` already reads `min(budget, demand)`, so the
seed step and the interior census tighten together, and the halving converges:
at bound 1.496/16 every interior chord spans ≤ 8.26° < 8.54°, whatever the
grid phase. The tube path ignores the chart budget (inert there); every
operand that already meets §4.1.1 is byte-identical (the guard's fast path).
Gate `YANG_S1_SELF_CONTACT_CHART=0|off`. Spec `yang_stage1_self_contact_guard`
§7. Pins: `yang-rs/tests_unit/s1_self_contact.rs`
(`a_cylinder_face_halves_its_chart_bound_and_asks_the_shared_rim_n`, five
branches; the pocket pin now expects the lateral's chart entry) and
`kernel-v2/tests/s1_chart_self_contact_chain.rs` (P0037's boss − cutter ∪
prism through `extrude` + `boolean_op`: RED under the gate with the verbatim
STOP, GREEN with the channel — the union validates).

**Measured.** P0037 → SUPPORTED_CORRECT 2.7 s (three rounds, face bounds
0.748 → 0.374 → 0.187 on faces 0 and 2). The un-minimized index-189 lineage
builds through all five ops with no auto-union warning (Main volume 1.368e6,
every oracle PASS — before, the refused union left the body standalone at
1.142e6). Smoke pin flipped.

**Corpus (release, 8 jobs, 900 s; wall 971.6 s): 336C / 0W / 10E / 5EE / 0T + 0 UNSUPPORTED over 351** — versus the 2026-10-12 (later) canonical exactly ONE move, P0037 ERROR → CORRECT, zero regressions, zero detail drift. The 10 ERROR rows: seven C-series walls + P0026 + P0038–P0039.

## 2026-10-12 (later) — P0036 CONVERTED: a relocated rim × cutter corner overtook an unmoved rim chord vertex along a CARRIED circle — the §4.5.3 overtake arm now reads carried conic runs by parameter order

**Anchor (`KV2_RING_REJECT_PROBE` + `KV2_RING_PROVENANCE` + `YANG_FACE_CENSUS`
+ `YANG_S6_CYCLE_DUMP=all` + `YANG_V_PROBE=5,7,9`, 2026-10-12).** The
un-minimized seed-3 index-102 lineage raised the minimum's signature verbatim
(`FaceId(51)`; the minimum's `FaceId(12)`), so the site was honest. The ledger
row filed it as "the text of P0002 AND P0013 — a third locus"; it is neither
family. Face 12 is the revolve's START cap (a disc of radius 4e-4 in the plane
z = −1e-4) minus the cut cylinder (radius 1.25e-3): a lune with two exact rim ∩
cutter corners, A at −12.124° and B at 178.369° on the rim. The ring kernel-v2
refused has ONE crossing, at A: the loop kernel-v2 was handed runs … rim `Arc`
→ a vertex at **−6.923°** → rim `Arc` → A — the vertex at −6.923° lies on the
rim and **3.4e-5 INSIDE the exact cutter**. Stage 1 renders the cap rim as a
13-gon (that vertex is v7) and the cutter as a 12-gon whose sagitta is 4.26e-5,
so v7 is OUTSIDE the cutter's chord polygon and Stage 2 keeps it; the
arrangement's corner v9 sits at −5.864°, 1° past v7, and Stage 4 relocates v9
in closed form onto the exact A — 6.3° back along the rim, OVER v7. The cap
cycle then walks v5 (−34.6°) → v7 (−6.9°) → A (−12.1°), forward and back along
one circle. kernel-v2's grid sampler emitted the same −10.141° azimuth from both
arcs, its sweep-dedup removed the spike's duplicate together with v7, and the
exact CDT saw the remaining crossing: a correct refusal of a wrong loop. The
§4.5.3 sweep never tested the site — the rim edges are solid edges of operand A
with no Stage-3 curve, so the both-untyped branch handed them to the PAIR arm,
which needs both inputs on the edge; the §4.5 domain certificate is silent (A
glides within the cap plane, crossing no crease — the boundary-point class the
paper exempts from §4.5.1).

**Fix (yang-rs only; spec `yang_453_line_overtake.md` §6).** The straight-run
OVERTAKE arm (R0059: a junction relocated along its run over unmoved run
vertices, certified by its own displacement) now has a CARRIED-CURVE sibling:
a both-untyped site whose two edges carry the same two surfaces of ONE input is
a run on that operand's own typed B-Rep edge (`carried_edge_curve`: the edge
shared by the two faces, through `p_r`, bit-exact surface identity); for a
periodic conic the paper's progression test is the curve's exact parameter
order (`conic_param_deltas`, the #145 arm's criterion) and the certificate is
`p_r` strictly inside the junction's displacement arc; a carried `LineSegment`
keeps the straight arm's geometry. Victim `p_r` collapses onto the junction;
every declining branch is byte-identical. Gate shared with the straight arm
(`YANG_453_OVERTAKE=0|off`). Pins: `yang-rs/tests_unit/s453_carried_curve_overtake.rs`
(4 functions — the P0036 run on a unit rim both ways, nine fail-closed
branches, the edge lookup, the straight geometry) and
`kernel-v2/tests/s453_carried_rim_overtake_chain.rs` (P0036's tube − cylinder
through `revolve` + `boolean_op`: RED under `YANG_453_OVERTAKE=0` with the
verbatim STOP, GREEN with the arm, no cap rim vertex inside the cutter).

**Measured.** P0036 → SUPPORTED_CORRECT 0.7 s (`YANG_V_PROBE`: exactly the one
predicted collapse, v7 onto v9 = A). The un-minimized index-102 lineage now
builds through all seven ops (Main volume 3.007e-9, every oracle PASS — before,
the failed cut was skipped and Main measured 3.635e-9). Smoke pin flipped.

**Corpus (release, 8 jobs, 900 s; wall 1089.5 s): 335C / 0W / 11E / 5EE / 0T + 0 UNSUPPORTED over 351** — versus the 2026-10-12 canonical exactly ONE move, P0036 ERROR → CORRECT, zero regressions, zero detail drift. The 11 ERROR rows: seven C-series walls + P0026 + P0037–P0039.

## 2026-10-12 — P0035 CONVERTED: a barrel patch's seam bridge hugged a boundary generator one f64 ulp away — the cut must clear the boundary by render resolution

**Anchor (`replay_waffle_env` on the un-minimized index-90 lineage,
`YANG_BREP_PROBE`, `KV2_PATCH_CHAIN_PROBE=16`, `KV2_SUBRES_PROBE`,
`KV2_PATCH_PASS_PROBE`).** The un-minimized lineage raises the minimum's
signature verbatim (auto-union `TessellationFailed "patch triangle
collapsed at render precision"`), so the site is honest. The failing face
is the boss cylinder of a circular boss standing through a thin diamond
slab: the slab's −Y tip EDGE pierces the boss wall (a triangular window
1.7e-4 tall bounded by a generator segment and two ellipse arcs — the
face's second hole) and the slab's +X cap meets the wall along one
GENERATOR. The ledger row had guessed the window; the probe says
otherwise. The bitwise gate had no diagnostic, so it now shares the
sub-resolution gate's `KV2_SUBRES_PROBE`, which names the collapsed
triangle: three nodes with chart `u ∈ {0, 2.5e-20, 5.1e-20}` — the
generator's top vertex and two LEPP split nodes of the SEAM BRIDGE, all on
one 3D generator. The union's cylinder face is a barrel segment (its
bottom boundary wraps the axis once, the top rim is the second wrapping
loop), which `tessellate_developable_patch` cuts open along a seam bridge
pair anchored at the first node of the +wrap loop that no boundary edge
blocks. That first node was the generator's BOTTOM, so the left bridge
ran from the top rim straight down the generator's supporting line and
the boundary generator ran back up it: one line in 3D, two chart edges
kept apart only by the generator top's accumulated-u roundoff (`u` is
summed from `atan2` deltas; the top vertex is Stage 4's {cap, flank,
cylinder} corner and differs from the bottom's {cap, cylinder cap,
cylinder} corner in its last bits — 5.08e-20 against a 6.9e-10 render
floor). The exact crossing predicate cannot see a corridor open by one
ulp; the CDT tiled it; the emit gate STOPped the ears (B3, zero f32
cross). Not P0001's §4.5.5 class despite the shared text, and not the
§6a seam femto-twin (every vertex here is honest — the CHOICE of cut made
the sub-resolution region).

**Remedy (kernel-v2 `tessellate/developable.rs`, the anchor search).** A
seam bridge is a cut through the face INTERIOR, and the corridor it opens
must be one the render channel can represent: a candidate bridge that
passes any boundary node (ring or hole at its window image, other than
the bridge's own endpoints) closer than `render_height_floor` — the emit
gate's own f32-ulp floor, no new constant — is rejected like a crossing
one. On P0035 the anchor moves one node up, to the generator's top
(`seam anchor xi=1 x=node1 y=node131 dpr=-5.082e-20 floor=6.909e-10`),
and the union renders. Canonicalizing the generator's `u` to exactly zero
was considered and declined: the top rim's bridge partner carries its OWN
accumulated residue, so an exact generator still leaves a 1e-19 corridor;
the clearance belongs to the cut, the only free choice. Not a band:
nothing refused is now accepted, no geometry moves, and a face with no
clearing anchor stays loud. Spec `kv2_cdt_triangulation_core.md` §6g.

**Pins.** kernel-v2 `tessellate/seam_bridge_clearance_tests.rs`: a
hand-built barrel whose outer loop starts at the bottom of a
seam-azimuth generator with its top 1e-17 rad off the seam — RED under
the old search (the corridor ear STOPs at the sibling sub-resolution
gate), GREEN with the rule — plus the 0.3-rad companion where the first
anchor is accepted as before. The case's own operands through
`kernel_v2::extrude` + `boolean_op` do NOT reproduce (yang's assembly
starts that loop at the generator's top there), so the app-level pin is
the smoke row: P0035 → SUPPORTED_CORRECT (0.5 s). The un-minimized
index-90 lineage no longer raises the auto-union STOP (its Main-body
oracles were, and remain, all PASS).

**Corpus (release, 8 jobs, 900 s; wall 939.9 s): 334C / 0W / 12E / 5EE /
0T + 0 UNSUPPORTED over 351** — versus the 2026-10-11 (night) canonical
exactly ONE move, P0035 ERROR → CORRECT, zero regressions, zero detail
drift. P0036 ("ring rejected by CDT", a candidate sibling of the exact
overlap this rule's predicate already refuses) did NOT move. The 12 ERROR
rows: seven C-series walls + P0026 + P0036–P0039.

## 2026-10-11 (night) — P0033 CONVERTED: a re-entering body's cylinder × cone curve left the second boolean as a Stage-1-density chord — the §4.4.2 carried-edge restoration now re-types onto EVERY typed input curve (`Hyperbola` and `SurfacePair` join `Circle`/`Ellipse`)

**Anchor (`KV2_PATCH_FOLD_PROBE` + `KV2_CHORD_DEPTH_CENSUS`,
`KV2_PATCH_CHAIN_PROBE=45`, `YANG_BREP_PROBE`, `YANG_K11_CHAIN_PROBE`,
`KV2_OUT_CURVE_CENSUS`).** The seed-3 row read "kernel-v2's render
tessellator, the signature the un-minimized P0004 lineage was left on".
The fold probe classifies it as **KV9-F2a**, the deep-chord family of
spec `yang_434_output_chord_refinement.md`, by the `dev`/`sag`
discriminator: the folded triangle's node is a boundary `Chord` split
sitting 6.203e-6 off the cone's development — exactly its parent chord's
sagitta — beside an on-surface interior split 1.7e-6 away, on a face whose
render facet band is 2.4e-7 (`w_facet` 2.15e-5, `r_unroll` 2.43e-4): a
chord 25× deeper than the band the tessellator keeps its split on. The
chain probe names the chord: half-edges 275/276 of face 45, `LineSegment`,
twin face 53 a **Cylinder** — the circle boss. A cylinder × cone boundary
is never straight, and yang's own output of the PREVIOUS boolean (op 3's
auto-union, `[brep-probe] OUT e106 74->93 SurfacePair { Cylinder, Cone }`)
had typed it. The subtract's Stage-1 pre-pass sampled the re-entered pair
edge correctly — `[k11-chain] edge=37 chord=1.214e-4 sag=9.24e-7
d_eps=1.2427e-6 accept=true`, one chain chord inside the paper's `1e-2·r`
bound — and the emission typed the carried chord `LineSegment`, because
the §4.4.2 restoration's candidate vocabulary was `Circle` and `Ellipse`
("Circle today; the census names any further kinds if they appear"). The
kernel-v2 census makes the loss whole-body: the union carried 26
`SurfacePair` and 24 `HyperbolaArc` half-edges (the revolve's end caps
against its cones); the subtract's output carried **0 and 0**, and 112
`Line` half-edges against the union's 32. Every re-entered pair curve and
every re-entered plane × cone section had left as mesh-density chords;
P0033 is merely the one whose chord met a sliver.

**Remedy (yang-rs `stage5_output_refine.rs`, the general feature).**
`restore_carried_edge_curves` gains the two missing arms with the same
eligibility and the same one-candidate rule, each with its own domain
certification: a **`SurfacePair`** chord's endpoints on BOTH defining
surfaces within `TAU_EVAL·(1 + coord)` (never looser than kernel-v2's K3
import band), its midpoint Newton-projected onto the pair
(`relocate_onto_implicit_pair`) converging with its foot strictly inside
the chord, a sag below the chord and within `surface_pair_chain_bound` —
the Stage-1 pre-pass's OWN bound, so the chord is one the chain would hold
and no new tolerance enters — and the projected point on both owner
surfaces; a **`Hyperbola`** chord certified in its own injective parameter
(`asinh`, no wrap, no sweep guard) with the mid-parameter point on both
owners. Both arms copy the input descriptor to both twins bit-for-bit
(`from_yang` demands it). `Parabola` has no producer. Spec
`yang_434_output_chord_refinement.md`, the P0033 section.

**Pins.** yang-rs `tests_unit/s434_output_restore.rs` +7 (pair chord
typed / off-curve identity / past-the-chain-bound decline / owner-miss
decline; hyperbola typed / off-branch / owner-miss); kernel-v2
`kv9_cyl_cyl_special::unequal_perpendicular_union_reenters_with_far_pocket`
asserts the saddle's pair edges survive re-entry as `SurfacePair`
(measured RED under `YANG_434_OUT=off`: 0 after vs 112 before) and
`kv16_hyperbola_boolean::hyperbola_bounded_reentry_chain` the section's
hyperbolas as `HyperbolaArc` (RED: 0 vs 22). P0033 → SUPPORTED_CORRECT
(3.6 s); the un-minimized seed-3 index-166 lineage (five ops, previously
KV9-F2 on `FaceId(40)` plus an auto-union KV9-F2 on `FaceId(68)`)
completes with every mesh oracle passing (volume 3.0646e-9); index 85, the
ledger's other KV9-F2 row, already read CORRECT on the pre-fix kernel
(71 s). Smoke pin → `SupportedCorrect`.

**Probe trap.** `YANG_434_OUT=census` switches the restoration OFF while
it measures (`restore_gate_enabled()` is false under it): P0033 then STOPs
one wall earlier (`Stage-1 chart triangulation of face 14 cannot meet the
face's chord budget`). Ask kernel-v2 (`KV2_OUT_CURVE_CENSUS=1`,
`KV2_PATCH_CHAIN_PROBE=<face>`) what kind an edge left as.

**Corpus (release, 8 jobs, 900 s; wall 988.1 s): 333C / 0W / 13E / 5EE /
0T + 0 UNSUPPORTED over 351** — versus the 2026-10-11 (later) canonical
exactly ONE move, P0033 ERROR → CORRECT, zero regressions, zero detail
drift. The 13 ERROR rows: seven C-series walls + P0026 + P0035–P0039.

## 2026-10-11 (later) — P0034 CONVERTED: a skew-axis cylinder pair's near-tangent PINCH is Yang's Case V — the chord mesh bridged the two exact loops (Stage-1 pinch guard), and the two faces then rendered coincident ears across the knife-edge wedge (kernel-v2's neighbor-chord criterion generalized)

**Anchor (`KV2_PAIR_SAMPLE_PROBE`, `YANG_BREP_PROBE`, a plain-Python
trace of the exact curve).** The 2026-10-10 (night) note had named this
family "a near-tangent pinch chord-midpoint bisection cannot resolve —
a tangent-following march can". The march would have been wrong. The
failing pair edge's two endpoints (both on both cylinders to 1e-19) sit
on the SAME generator of the boss cylinder (r 2.88e-4, axis +y): they
are that generator's two roots against the skew cutter (r 4.27e-4), and
marching along the curve from either one never reaches the other
(closest approach 1.37e-4 ≈ the chord). Every generator of the boss has
two roots: the axes are 1.336e-4 apart against |r_a − r_b| = 1.389e-4, so
the boss passes WHOLLY through the cutter and the exact curve is TWO
separate loops whose far-generator clearance is 5.26e-6. yang-rs's own
output carried THREE bridge edges across that gap (157→58, 138→140,
138↔162), each joining an upper-loop vertex to a lower-loop one. The
Stage-1 chord mesh (natural rim N 12 / 13, sagitta above the clearance)
resolved ONE loop with a turnaround at the pinch generator — Yang Fig. 8
**Case V**, "both intersect, but the intersected mesh patches do not
correspond" — and Stage 4 converged every vertex of it exactly; no
pointwise certificate can see a bridge whose ends both converge.

**Remedy 1 — yang-rs (spec `yang_172_case_iii_graze_guard.md` §3, the
Case-V pinch row).** The Case-III guard already derives a pre-Stage-1
rim-N demand from a cylinder pair's closed-form penetration, and already
carried the INTERNAL graze term `d − |r_a − r_b|` — for PARALLEL axes
only. For skew axes the same quantity is the pinch clearance (two loops
when the smaller cylinder stays inside, one loop with a thin bridge when
it pokes through; either sign is the hazard), and it was missing.
A SECOND verdict, `cyl_pair_pinch_demand`, now derives from
`clearance = ||r_a − r_b| − d|` alongside the unchanged external one and
returns `GrazeDemand::Pinch(N)` (P0034: N 37; render-observability line
1.4e-6 cleared; a sub-cap clearance derives nothing — kernel-v2's sampler
stays the loud tripwire). (A first cut folded the pinch INTO the external
verdict as "the binding term names the variant"; it diverted P0021's deep
external demand away from the N75 ladder and that pin went red — the two
hazards are independent and are judged independently.)
A pinch demand is exempt from the phase-aware filter (its natural meshes
DO intersect — wrongly) and subject to the STOP arm's face-extent witness
(the pinch sits AT the common perpendicular; P0021's pair has its foot
1.97 lengths off the boss and its clearance 6.0e-5 would otherwise have
boosted a CORRECT case to N 22 — dropped). Measured: with the guard
alone, P0034 ERROR → `wrong[watertight_mesh]`, two render edges with
four incident triangles, and the output's cylinder × cylinder edge graph
became two clean components. (A debug body-wide `YANG_CHORD_REFINE` at
×4 / ×16 / ×64 had reached the same WRONG — the density diagnosis held
and the residue was elsewhere.)

**Remedy 2 — kernel-v2 (spec `kv2_cdt_triangulation_core.md` §6f,
generalized).** `ASSAY_WATERTIGHT_PROBE` put the four-use edges at the
upper loop's concave dip (θ 0.07–0.13, y −3.43e-4) and named the owners:
the boss lateral (FaceId 28) and the cutter's hole wall (FaceId 29),
which meet there at 8.6° (sin θ 0.15) over a wedge 1.7e-7 thick — below
the render sagitta. Both faces ear-clipped the dip with the SAME two
diagonals over the SAME twin-canonical samples, and a triangle whose
three corners lie on the shared curve is the same flat triangle whichever
surface claims it: two coincident opposite triangles. This is P0008's
double-cover class with a CURVED neighbor; the P0008 criterion (split an
interior chart edge whose two ends lie on one neighbor's boundary at its
on-surface midpoint, when the lift is visible) had tagged nodes with
their twin face only when that twin was PLANAR — the first customer's
reason, not the rule's. `twin_face` now tags every boundary node with its
twin whatever its surface (a seam's twin, the face itself, carries none);
the visible-lift gate is what makes the two faces' splits distinct (each
lifts onto its OWN surface, 3e-8 apart here, above the oracle grid and
the f32 floor). P0034 → **SUPPORTED_CORRECT** (2.2 s); the un-minimized
seven-op lineage (seed-3 index 71) completes with every mesh oracle
passing (volume 8.554466e-10). Pins: yang-rs `m5_case_iii`
(`graze_demand_p0034_skew_pinch_is_a_pinch_demand` → `Pinch(37)`, the
poke-through sign, exact internal tangency silent, off-face pinch dropped
by the witness, on-face pinch boosts past the phase filter; the external
pins `Boost(5)` are untouched and the two deep skew pairs additionally
read `Pinch(7)` / `Pinch(22)` from the pinch arm),
kernel-v2 `tests/p0034_pinch_wedge_render.rs`, smoke pin `P0034 →
SupportedCorrect`.

**Corpus (release, 8 jobs, 900 s; wall 941.5 s): 332C / 0W / 14E / 5EE /
0T + 0 UNSUPPORTED over 351** — versus the 2026-10-11 canonical exactly
ONE move, P0034 ERROR → CORRECT, zero regressions; one detail drift,
P0026 (the adjudicated minted tangency) names Stage-4 vertex 19 instead
of 9 under the same `LocalRefinementRequired` STOP — its cylinder pair
now carries a pinch demand, and its verdict is unchanged. The 14 ERROR
rows: seven C-series walls + P0026 + P0033, P0035–P0039.

## 2026-10-11 — Torus × plane increments 3a + 3b LANDED: a pair chain on a planar loop is Stage-0 overlay vocabulary, a torus-bearing edge selects at the torus owner's band; the six arm-on movers convert

**3a diagnosis (`YANG_COPLANAR_PROBE`, `YANG_SPLIT_PROBE`, `YANG_LRR_SITE`,
`YANG_TORUS_PROBE`).** With the emission armed, R0026 / R0050 / R0059 /
R0085 hit `face-unsupported` on a planar face whose loop carried 6–690
`SurfacePair` edges (histogram `other=`, now `pair=`). Admitting the chain
as a MIXED-class curved run alone converted R0050; R0026, R0059 and R0085
then walled at a new loud tag, `mixed-pair-chord-subdivided` — the
overlay's trapezoidal sweep splits EVERY chord at every event column, so a
pair chord is subdivided as a matter of course, exactly as a disc's rim
chords are, and needs the same exact-curve minting. Built it (spec
`m5_surface_pair_curve.md` "Increments 3a + 3b"): the mint context carries
`RimCurve::{Circle, Pair}`; a crossing is the curved operand's root along
the other input's edge line, a column point the root along the chord's own
normal within 2× its sagitta (the 3D nearest-point Newton jumped branches
on R0026: 1.1e-3 on a 2e-4-sagitta chord, and the move folded a triangle);
the points join the pair edge's shared Stage-1 chain. Two residues on the
way: (i) the kernel-v2 pin's crossing mint — the exact {torus, cap plane,
box side} corner — STOPped in Stage 4's torus block
(`triple_newton_none`): the coplanar pair's two faces, the same plane with
opposite normals, were listed as two partners, rank-deficient; the block
now dedups coincident planes (`geom::planes_coincide`). (ii) R0026's
crossing mint sat 2.6e-3 along a GRAZING host line, folded its triangles,
every fold-ladder region arm was rejected and the revert left the chord
point, which the strict pair-chain import refused — the rim circle's
on-chord radial band is the precedent: an on-sub-chord point within the
chain's `d_ε` is admitted and Stage 4 relocates it exactly.

**3b diagnosis (`YANG_S3_AMBIG_PROBE`).** R0077's (109,110): a R 2051 /
r 1367 torus × plane edge with one endpoint 37.3 off the torus at
tol 1e-12 — the selection chain had no torus arm, so a torus × PLANE edge
sat at the planar `TAU_WORK` (torus × cylinder had been borrowing the
cylinder's band). `torus_chord_tol_for_owner` adds the torus owner's
`input_curved_chord_bound` (Stage 4's own single source); the producer
fault is raised only past the torus gate so untyped edges stay
byte-identical.

**Measured per case (arm-on, release `single_case`, 900 s):** P0032
0.7 s, R0050 17.1 s, R0059 4.5 s, R0077 1.8 s, R0025 23.2 s, R0026 5.6 s,
all SUPPORTED_CORRECT — R0025 (filed as 3c, the planar ring CDT reject)
converts without a sampler change: its ring was the chord-mesh region
Stage 0 handed down before the pair chain was admitted. 3c's remaining
customer is P0034 itself. Pins: yang-rs
`tests_unit/s0_pair_chain_mixed_admission.rs` (7), kernel-v2
`tests/m5_torus_plane_spiric.rs` (4, every test arms the knob).

**Arm-ON corpus (release, 8 jobs, 900 s; wall 939.6 s): 331C / 0W / 15E /
5EE / 0T + 0 UNSUPPORTED over 351** — versus the 2026-10-10 (later)
canonical (330C/16E) the per-case diff is **exactly ONE move, P0032 ERROR →
CORRECT, zero regressions, zero detail drift** (the six checkpoint-1 movers
all back at CORRECT). **FLIPPED DEFAULT-ON** (`YANG_TORUS_PLANE_PAIR=0|off`
is the off-knob); P0032's smoke pin → `SupportedCorrect`. The DEFAULT-ON run (knob unset; wall 973.3 s) is the committed canonical: 331C / 0W / 15E / 5EE / 0T, the same single move, zero detail drift.
The 15 ERROR rows: the seven loud-by-design C-series walls + P0026 (minted
tangency) + P0033–P0039.

## 2026-10-10 (night) — P0032 ANCHORED and its remedy LANDED GATED: torus × PLANE joins the surface-pair vocabulary; the arm-on corpus names three more planar-loop sites before the flip

**Diagnosis (`KV2_SELFX_SITE_PROBE`, `YANG_V_PROBE_NEAR`, `YANG_BREP_PROBE`).**
The 266° revolve's ring torus (R 0.02504, r 0.0194) crosses the pentagon
prism's end cap x = 0.03. The cap∩torus curve is a SPIRIC section (degree
4); the M5 torus arm's own scope note had left torus × plane on the
`LineSegment` path ("increment 3"), so the cap's loop there was a 9.2e-3
straight chord between two points exactly on the torus while the true
curve bulges 7e-4 past it, and the torus face's render triangles followed
the surface into the cap's chord-bounded region — 9–11 penetrations. Chain
vertices `incident_curves=[]`; the output's 76 edges were 74 LineSegment +
2 Circle. Same text and site on the un-minimized lineage.

**Remedy (spec `m5_surface_pair_curve.md` "Torus × plane", checkpoint 1).**
`Plane` is a pair operand in yang-rs (`quadric_to_surface`, membership,
chain bound, K11 re-entry band) and kernel-v2 (`PairSurface::Plane`,
residual / scales / key / transform / to-from yang); the oblique section
emits `SurfacePair { torus, plane }` through ssi T2 (the perpendicular T1
circles stay untyped); the K8 "never on a planar face" rule reads "only
when one operand IS that plane" in `validate.rs`, `faces.rs`, the planar
ring sampler (the same twin-canonical certified points as the torus
patch), the planar signed area, and the planar `convert_loop` re-entry.
**Arm-on: P0032 ⇒ SUPPORTED_CORRECT** (46 SurfacePair edges; volume
2.125826e-5 vs a 2e8-sample exact-membership Monte-Carlo 2.12567e-5 ±
1.7e-9, pinned); the lineage's re-entry refusal is gone and its remaining
STOP is P0034's text.

**Arm-ON corpus (release, 8 jobs, 900 s; wall 893.9 s): 325C / 0W / 17E /
5EE / 0T + 4U** — P0032 converts and SIX CORRECT cases move, each the new
TAG reaching a site with no planar-loop pair vocabulary: R0026 / R0050 /
R0059 / R0085 → `CoplanarFacesUnsupported` (Stage 0's
`overlay_face_supported`), R0077 → Stage-3 `AmbiguousCurve { 1, 0 }` (the
plane-pair candidate measured against the planar owner's 1e-12 band),
R0025 → kernel-v2 planar `ring rejected by CDT` (eight spiric pair edges
with 0–1 samples at a near-pinch — P0034's family). **So the Stage-3
emission is GATED OFF** (`YANG_TORUS_PLANE_PAIR=1` arms it; the kernel-v2
pin `tests/m5_torus_plane_spiric.rs` arms it itself), P0032's pin stays
`Error`, and the flip owes 3a (Stage-0 mixed admission of pair chains), 3b
(the plane-pair Stage-3 band), 3c (with P0034). **Gated-default corpus
(release, 8 jobs, 900 s; wall 930.1 s): 330C / 0W / 16E / 5EE / 0T over 351
— byte-identical to the 2026-10-10 (later) canonical, zero moves.**

**P0034 ANCHORED on the way** (`KV2_PAIR_SAMPLE_PROBE`, new): its
`surface-pair projection left the chord neighborhood` is a cylinder
(r 2.88e-4) × cylinder (r 4.27e-4) pair edge whose chord midpoint, at the
recursion cap (depth 12, chord 1.38e-4), projects 2.47e-4 away — the chord
straddles a near-tangent pinch of the quartic; chord-midpoint bisection
cannot resolve it, a tangent-following march from p0 to p1 can.

## 2026-10-10 (later) — P0031 CONVERTED: a cut's START CAP inside a cylinder; the chord mesh resolved a quadruple point as the WRONG pair of triple corners

**Diagnosis (`KV2_SELFX_SITE_PROBE`, `YANG_V_PROBE_NEAR`,
`YANG_S45_BOUNDARY_DOMAIN=census`, `YANG_452_PROBE` + `YANG_452_ROUNDS`).**
Same `SelfIntersectingBooleanOutput` on the un-minimized seed-3 index 57
lineage, so the minimum is faithful. The star cut is sketched on
x = −10.2, 1.0 INSIDE the circle boss (r 11.052), and extruded +x — that
plane is the cut's start cap, and one star edge crosses the floor z = 0 at
y = −4.2335, 2.2e-2 from the cap∩cylinder line y = −4.2559. Four surfaces
(cylinder, cap, floor, star side face) within 0.04 of one point. The
exact result has the corners C = {cylinder, star face, cap} at z = 0.0306
and T₃ = {star face, cap, floor}, 0.039 apart. The chord cylinder (sag
0.276 at the natural N 14) meets the star-face∩floor line INSIDE the cap
(x = −10.149), so the mesh topology was the OTHER pair — {cylinder, star
face, floor} at x = −10.209, beyond the cap and outside the tool, and
{cylinder, cap, floor} — and Stage 4 completed both wrong crossings
exactly: the cylinder patch ended with no edge on the cap and pierced the
cap face by the sliver. P0003's mechanism (spec §1) at a quadruple point.
The §4.5 domain certificate ALREADY fired twice (`v21 … f_post=9.3e-3`,
`v22 … f_post=1.8e-2`); the body-wide §4.5.2 ladder answered
`d_ε/2 → fires 2`, `d_ε/4 → fires 2` and stood down; `YANG_452_ROUNDS=
2,4,8,16,32` clears at **d_ε/16** — a resolution deficit past the budget.

**Fix (spec `yang_45_boundary_point_domain_certificate.md` §8).** The
paper's §4.5.2 refines "the parametric surfaces associated with the
erroneous regions" and a ring of neighbours, not the body. Each fire now
carries its site (`DomainFire`: pre/post, the crease, the incident faces)
and `refine_452_domain` runs a LOCAL ladder first
(`LOCAL_452_STEP_DIVISORS = [2, 4, 8, 16]`): an apex-centred lens of extra
rim samples (the #195 sampler) on every cylinder / cone face a fired
vertex sits on, over the face's coaxial rim closure WITH ARCS admitted
(`coaxial_circle_closure_with_arcs` — a chained operand's cylinder is an
arc-bounded strip whose two chains pair index-for-index;
`RimAngleOverrides::finish` clips an arc to its sweep). Same adoption
clause (watertight, no fire). Budget `LOCAL_452_MAX_SAMPLES_PER_N = 4`
per closure, learned from the first corpus run: R0070 (a revolved gear,
90 fires on N 13) went CORRECT → 900 s TIMEOUT because a rim lens
propagates along the whole coaxial closure; gated, it derives nothing and
keeps its path (35 s). No lens (P0003's torus) ⇒ the body-wide rungs
exactly as before. Knob `YANG_452_LOCAL=0|off`.

**Measured.** P0031 ⇒ SUPPORTED_CORRECT at rung 1 (`local step/2
pts_a=12 → fires=0`); the output carries C and T₃ joined by a line and the
star-face ellipse ends at C. Volume adjudicated: 2e8-sample Monte-Carlo
over the exact membership **3312.71 ± 0.40** vs kernel 3311.11 (render
inscribed-chord deficit 4.8e-4) — pinned `expected_volume`, tol 3e-3.
P0032–P0039 unchanged at their sites. Pins: `tests_unit/s452_domain_lens.rs`
(5), kernel-v2 `tests/s452_domain_lens_corner.rs` (mutation-checked RED
with the knob off), smoke pin `P0031 → SupportedCorrect`.

**Corpus (release, 8 jobs, 900 s; wall 936.7 s; R0085 589.9 s, F0072
550.8 s, F0085 386.5 s): 330C / 0W / 16E / 5EE / 0T + 0 UNSUPPORTED over
351** — versus 2026-10-10 (329C/17E) exactly ONE move (P0031 ERROR →
CORRECT), zero regressions, zero detail drift on the 16 ERROR rows (the
seven C-series walls, P0026, P0032–P0039). The ungated first run is on
record too: 329C/16E/1T, R0070 the timeout.

## 2026-10-10 — P0030 CONVERTED: a whole closed torus has no boundary to segment along

**Diagnosis (`NONMANIFOLD_SITE_PROBE`, now with an `s6-curved-empty-cycles
detail:` line).** P0030's auto-union is a tilted square prism (B) and a
CLOSED ring torus (A; R 4.88e-4, r 2.5e-4). All 7 Stage-6 patches were
WHOLE input faces — the prism's six 4-edge quads and the torus — and no
triangle was split: the operands never meet. Exact clearance, closed form
over the nearest prism face: **3.2028e-5** at one prism corner (13 % of the
tube radius); the meshes' gap is 4.79e-5. Their AABBs overlap, so #134's
disjoint-union arena merge did not fire, and a closed torus is a single
face with NO mesh boundary edge — `patch_boundary_cycle` returns no cycle
and the empty-cycles guard refuses it. Not a Stage-4 or arrangement
defect: the pipeline reported its input faithfully and Stage 6 had no
vocabulary for a face no curve bounds.

**It is a family.** A throwaway sweep of AABB-overlapping, surface-disjoint
pairs (torus/sphere/box/cylinder × {∪, −, ∩}) STOPped on **12 of 21** at
this one text — the hollow ball (sphere − inner box), the box with a
spherical or toroidal cavity, a ball unioned with a box in its AABB corner.
Common factor: a sphere or torus face surviving WHOLE (a whole cylinder or
planar face has rims, so it reassembles).

**Fix (spec `specs/untouched_shell_passthrough.md`, inc-1).** Yang 2025
§4.4.2 segments along "the original boundary curves or the intersection
curves" and restores each patch's surface; a face no intersection reaches
is restored AS IT WAS, and a closed sphere/torus face is a whole shell on
its own. So the unit is the shell. New `yang_rs::shell_contact_census`
decides, per operand shell, whether the other operand's EXACT surface may
reach it — the paper's §4.3.1 conservative check (Fig. 10a, "triangles
closer than 2dε are filtered"): a triangle pair is a contact when its
distance (0 on an exact edge×triangle crossing) is within both triangles'
surface-deviation bounds plus the YR24 weld band, and a pair that fails
the chord test is REFINED by §4.1's four-way subdivision onto the exact
surface until it clears or its bounds drop under the band. A clear shell
is placed by the other operand's generalized winding number. When NO shell
of either operand is reached, kernel-v2 answers with set algebra on whole
shells (∪: each outside the other; −: A outside B, B inside A
COMPLEMENTED — the cavity; ∩: inside), copying them verbatim into one
validated solid with `Same` lineage. Any contact ⇒ the pipeline,
byte-identical.

The refinement is what P0030 needed: the one-shot chord bound on the
coarse torus (7.46e-5 per triangle) cannot see a 3.2e-5 clearance; four
levels can. And it is what keeps the rule honest: a box face 1e-4 INSIDE a
radius-3 sphere — meshes 6.0e-3 apart, exact surfaces crossing — is a
CONTACT (`a_sub_sagitta_graze_is_a_contact`), while the mirror 1e-4 gap is
certified clear.

**Measured.** P0030 ⇒ SUPPORTED_CORRECT (0.6 s). The 21-pair sweep is now
all correct and is pinned (`kernel-v2/tests/untouched_shell_passthrough.rs`),
with a multi-shell chain (a ball floating in a hollow ball's cavity reads
OUTSIDE: winding 1 − 1 = 0). Corpus (release, 8 jobs, 900 s; wall 935.9 s):
**329C / 0W / 17E / 5EE / 0T + 0 UNSUPPORTED over 351** — versus 2026-10-09
(328C/18E), the per-case diff is **exactly ONE move, P0030 ERROR →
CORRECT, with zero regressions and no detail drift on any remaining ERROR
row**. (How many CORRECT cases now take the set-algebra path instead of
the pipeline was NOT measured; their verdicts did not move.)

**Named follow-up (inc-2, spec §5):** a clear closed shell BESIDE a touched
one — a box with a spherical cavity notched on its outer skin — still
reaches the Stage-6 guard. Reproducer `#[ignore]`d with the spec's tag:
`a_cut_on_the_outer_skin_keeps_the_spherical_cavity`.

## 2026-10-09 — P0029 CONVERTED: the grazing rim's chord lay IN the plane it was supposed to cross

**Diagnosis (`NONMANIFOLD_SITE_PROBE` `s4-dc-attr`, `YANG_NM_EDGE_PROBE`'s
`s4-entry` census, `YANG_SPLIT_PROBE`, `YANG_REFINE_PROBE`, then closed
form).** The doubled directed edge `(18,19) fwd=2 rev=2` carried FOUR
triangles in two pages — `(A,1)` twice (the prism's bottom cap plane
`z = −17.155745`, on BOTH sides) and `(B,0)` + `(B,2)` once each (the cut
cylinder's bottom cap plane and its lateral). **The census finds it already
at `s4-entry`, both endpoints exact: not a Stage-4 relocation artefact —
the arrangement is reporting its input faithfully.**

The input: the cut cylinder's bottom cap RIM (axis
`(0.20220, 0.45582, 0.86680)`, r 24.128865) crosses A's bottom cap plane by
**1.4550e-2** — the signed-distance span is `−12.017439 ± 12.031989` — a
relative 6.0e-4, about a third of the #195 arm's render-observability line.
v18/v19 reproduce the two closed-form crossings to 1.5e-13: they are the
exact {A-plane, B-cap-plane, B-cylinder} triple corners, already seated by
the junction machinery, and **ADJACENT rim samples** (0.0984 rad apart at a
natural N of 9). A straight segment between two points that each lie in
BOTH planes lies in both planes — so the rim's chord between them IS the
plane∩plane line: the polyline runs ALONG A's cap plane instead of dipping
1.455e-2 past it, the tessellated B touches A's cap along a segment instead
of crossing it, and three sheets share one edge. The sliver the exact
solids trade there is 2.3725 × 3.3662e-2 (3.4e4 × `MIN_FEATURE_SIZE`) and
the exact result is an ordinary manifold solid with a shallow notch, so the
STOP is a capability gap, not P0026's loud-by-design tangency.

**Fix (spec `yang_195_seal_neighborhood_self_overlap` §5k, inc-6).** The
#195 rim×plane arm computed the demand correctly — `sag(r,N) ≤ depth/2`
⇒ **N = 128** against a natural 9 — and refused it at the render line,
because a body-wide rim-N floor is what the corpus has twice rejected
(§5h's R0021; the §4.3.3 global form's 10.8× triangle explosion). Lowering
the line converts P0029 (measured) but its refined output carries
improper=80. So the demand is now paid LOCALLY, in the complement of the
body-wide arm's scope: `rim_plane_graze_local_rim_overrides` spends it as
apex-centred samples `{apex + j·step : |j|·step < half_span}` on the grazed
arc of the demanding rim's own coaxial closure — THREE points for P0029,
refined output improper=1. The crossings are deliberately not re-minted:
emitting them made one rim of a closure dedup a §4.3.3 generator mint
bit-for-bit where its partner did not, and the positional band merge
refused the operand (`azimuth-merge rims have mismatched / too-few samples
(21 vs 22)` — P0029's first wiring). Knob `YANG_195_LOCAL=0|off`.

**Measured.** P0029 ⇒ SUPPORTED_CORRECT (1.5 s); the knob off restores the
STOP. **Generality: a 60-fixture sweep of the family (prism cut by a tilted
cylinder whose cap rim grazes the prism's bottom cap; 3 radii × 5
sub-render depths × 5 tilts) is RED on all 60 at the natural density and
builds 53 with the rule on.** The residual 7 are all on the two steepest
tilts and STOP at a DIFFERENT site — `YANG_LRR_STOP site=split_cycle`,
`stage4_correct.rs:14628`, `LocalRefinementRequired` — so the arm removes
the doubled edge there too and a second wall is behind it. **That residual
is a NAMED FOLLOW-UP with a live reproducer**, not part of this conversion:
kernel-v2 `tests/s195_rim_plane_local_graze.rs`
`a_steeply_tilted_grazing_rim_still_stops_at_split_cycle`, `#[ignore]`-tagged
with that site — un-quarantine it in the commit that lands the wall. Pins: yang-rs
`tests_unit/s195_rim_plane_graze.rs` (four new, incl. a swept family
invariant over radius × depth × tilt), kernel-v2
`tests/s195_rim_plane_local_graze.rs` (mutation-checked RED with the knob
off), smoke pin `P0029 → SupportedCorrect`. Corpus: see the roadmap refresh
blockquote of the same date.

## 2026-10-08 (night) — P0028 CONVERTED: the §4.5.3 sweep removed the corner instead of the chord vertex that overshot it

**Diagnosis (`NONMANIFOLD_SITE_PROBE`, `YANG_S6_NONPLANAR_PROBE` +
`YANG_S5_FOLD_PROBE` provenance columns, `YANG_V_PROBE` with a new
collapse-direction trace, and a new `YANG_V_PROBE_VERTS=…` Stage-4 ENTRY
dump; the un-minimized lineage `X00000003-00109` is P0029's own site and
was not the anchor — the 2-op minimum IS the finding).** The off-plane
vertex (face 5 v0, 3.604e-1 off the side plane −x + y = 21) was a cap
chord vertex of the cap∩cylinder ellipse, relocated along its centre ray by
1.2 to the exact ellipse — OUTSIDE the prism (−x + y = 21.51) — and then
given the side plane's incidence by a §4.5.3 collapse that merged the
exact corner J = {cap, side, cylinder} (Stage-1 mint v2, the closed-form
target of the arrangement's E-crossing v1, welded into it) INTO v0. The
sweep's site was real: the ellipse exits the prism through its top edge E
almost tangentially, so the chord polyline (inside the ellipse by its
sagitta) dips back inside the prism 3.5 along E past J, the cap keeps a
two-triangle sliver bounded by that one ellipse on three sides, and after
relocation the sliver is the 3-cycle (v0, J, v3) with the SAME ellipse on
every edge — p_r = v0 overshoots J. The victim rule (spec
`yang_453_junction_protected_collapse` §3) reads "p_n is a junction" off
`curve(p_r,p_n) ≠ curve(p_n,p_after)`; on that loop both are the cap
ellipse, so the paper default removed J.

**Fix (spec §3d).** `reversal_collapse_direction` ranks the pair by
INCIDENCE first — `distinct_surfaces_at` over the Phase-A map: a vertex on
≥ 3 surfaces outranks a two-surface chord vertex and is never the victim;
equal ranks keep the curve test byte-identically. Knob `YANG_453_RANK=0|off`.
With it, v0 collapses onto J, the second reversal on the side-ellipse chain
(v41, 0.027 past J in parameter) collapses onto J as well, and the sliver
vanishes.

**Measured.** P0028 builds to completion with every render oracle green
(2098 tris, volume 4.3803e3); the seed-3 index-98 duplicate builds (175
tris). Pins: yang-rs `s453d_incidence_rank_protects_the_corner_on_a_same_curve_loop`,
kernel-v2 `tests/s453_edge_corner_overshoot_chain.rs` (mutation-checked
RED with the knob off), smoke pin `P0028 → SupportedCorrect`. P0029 (the
un-minimized 109) still STOPs at its own `s4-dc-attr` site — unmoved, as
promoted. Corpus: see the roadmap refresh blockquote of the same date.

## 2026-10-08 (later) — P0027 CONVERTED: the line-pair corner; P0026 adjudicated a MINTED exact tangency whose exact result is non-2-manifold

**Diagnosis (probes `YANG_LRR_PROBE`, `YANG_SAMETYPE_PROBE`, `[triple-gate]`,
`[triple-bail]`; the un-minimized lineage `target/prospect/seed-3/candidates/
X00000003-00054.waffle` replayed with the BUILT `user_case_probe` binary).**
P0027's STOP site `line_line_junction` named "a vertex claimed by two
DIFFERENT plane-pair line relocations" — the two records were not plane-pair
lines but two GENERATORS: cylinder A's (axis ŷ, r 2.81841; `dir ŷ` through
z = 0.96496) and cylinder B's (axis −ẑ, r 2.97256; `dir −ẑ` through
y = 1.24459), both in the pentagon cut's lateral plane x = −2.64808. The
vertex (v50 = (−2.64808, 1.25085, 0.94292), on the plane exactly and off both
cylinders by their facet chords) is the point where the cylinder×cylinder
CREASE of the previous circle-cut pierces a face PARALLEL to both axes —
`{plane, cyl_A, cyl_B}`, exactly three incident surfaces, the plain triple
corner the Stage-4 triple block resolves (R0035's, P0025's shape). It never
reached the block: the line arm STOPped on the second record, so
`vert_line`'s one slot was the **seventh junction map counting ZERO toward
`n_maps`** (spec `yang_stage4_conic_triple_junction.md`, top blockquote).
The lineage's FIRST STOPping cut (op 3, v8/v47) is the same corner one op
earlier.

**Fix.** The arm routes the second record into a new `vert_line_junction`
(identity by `stage4_relocate::same_line`, the arm's own test hoisted) and
keeps the first in `vert_line`; the block admits `line_pair_corner`; the
bookkeeping tail removes a resolved vertex; a residue audit right after the
block re-raises the SAME `line_line_junction` STOP for any pair it bailed on
(≠ 3 surfaces, diverged Newton, over-gate move). A THIRD distinct line is
still the loud STOP. Knob `YANG_LINE_PAIR_CORNER=0|off` = pre-flip. v50
moves ρ 2.2911e-2 against the slab gate 1.4008 to (−2.64808, 1.24459,
0.96496) — the closed-form crossing of the two generators to the printed
digits.

**Measured.** P0027 ⇒ SUPPORTED_CORRECT (1.1 s). The un-minimized index 54
builds to completion with every render oracle green (both STOPping cuts
clear). Pins: `yang-rs tests_unit/s4_line_pair_corner.rs`, kernel-v2
`tests/s4_line_pair_corner_chain.rs` (two perpendicular bosses ∪, then a box
whose near face is parallel to both axes −: mutation-checked RED/GREEN with
the knob), smoke pin `P0027 → SupportedCorrect`. Corpus: see the roadmap
refresh blockquote of the same date.

**P0026 is NOT the same finding, and not a kernel capability gap.** The
un-minimized lineage's cut circle (centre height 2.69286, r 2.97256) crosses
A's cap y = 0 at y = −0.280; the minimizer rounded the boss depth, the cut
centre height and the cut radius ALL to 3.0 — the seed-1 hazard (rounding
MINTS a contact) in its purest form: A's cap plane is now exactly TANGENT to
the cut cylinder along the generator x = −0.05. Its STOP vertex (v9 =
(−0.05, 0, −2.9403), on that generator exactly) is the {cap, cyl_A, cyl_B}
corner where the crease TOUCHES the cap; the cap's normal is parallel to
cyl_B's there, so the triple Newton's rank check returns None
(`[triple-bail] v=9 newton diverged`, every refinement round) and the
vertex falls through to the pair loop's `surface_pair_endpoint_mix` STOP
(now `stage4_correct.rs:13165`). The exact result of that subtract is two
lobes `|x + 0.05| ≥ √(6y − y²)` joined only along the tangent segment in
y = 0 — not 2-manifold — so the loud STOP is the correct verdict for the
document as authored. Its pin stays `Error` with the diagnosis in its
description; the generic family (a cut cylinder CROSSING the cap) is P0027,
converted above. Lesson for the prospector (spec §8): a minimum whose
rounded values make two authored quantities EQUAL (depth = centre height =
radius) is a tangency candidate — check the equality before promoting the
minimum as the site's representative.

## 2026-10-08 — P0025 CONVERTED: the coplanar ellipse-pair corner; all 14 seed-3 rows at `stage4_correct.rs:12318` move

**Diagnosis (probes `YANG_V_PROBE=3`, `YANG_LRR_PROBE`, `[triple-gate]`).**
P0025's STOP named "two cutting planes PARALLEL" — true, and misleading: the
two planes were the SAME plane (bit-identical `plane_n`, `plane_d`), and the
two ellipses were sections of two DIFFERENT cylinders (A: axis ŷ r 30; B:
oblique axis r 60) by the triangle prism's lateral face. The vertex is the
point where the cylinder×cylinder CREASE of the previous union (two bosses)
pierces the other operand's planar face — `{cyl_A, cyl_B, plane}`, exactly
three surfaces, the plain triple corner the Stage-4 triple block resolves
(R0035 v194/195's shape). It never reached that block: `insert_ellipse_or_
junction` demoted it into `vert_ell_junction` (two different ellipse
records), the KV9 ellipse×ellipse closed form `(plane₁ ∩ plane₂) ∩ cylinder`
is for two DISTINCT planes of ONE cylinder, and the junction map counted
ZERO toward the block's `n_maps` — the sixth such exclusion (spec
`yang_stage4_conic_triple_junction.md`, top blockquote).

**Fix.** The block scans `vert_ell_junction` and admits a COPLANAR pair
(`stage4_relocate::ellipse_pair_coplanar`, orientation-free, the
`circles_coplanar` identity band with the eligibility inverted); the
non-coplanar pair keeps the KV9 closed form byte-identically; a resolved
vertex leaves the junction map. Knob `YANG_ELL_PAIR_CORNER=0|off` = pre-flip.
v3 moves ρ 7.3033e-2 against the slab gate 6.0690e1.

**Measured.** P0025 ⇒ SUPPORTED_CORRECT (1.4 s). The un-minimized index 126
and all 13 sibling seed-3 lineages at this site replayed
(`user_case_probe replay_waffle_env`):

| seed-3 index | after the fix |
|---|---|
| 126 (P0025's lineage), 0, 56, 66, 86, 87, 100, 103, 112, 153 | build to completion, every render oracle green (112: 200 s) |
| 3, 36 | advance to an auto-union `TessellationFailed "ring rejected by CDT (degenerate/self-intersecting)"` (face 871 / 152) — P0036's text, a later wall |
| 156 | advance to a subtract `ring rejected by CDT` (face 44) — same text |
| 159 | advance to the M8 `coplanar input face pair` NotSupported wall |

Pins: `yang-rs tests_unit/s4_ellipse_pair_corner.rs`, kernel-v2
`tests/s4_ellipse_pair_corner_chain.rs` (mutation-checked RED/GREEN), smoke
pin `P0025 → SupportedCorrect`. Corpus: see the roadmap refresh blockquote
of the same date.

## 2026-10-03 (late night) — prospector seed 3 (200 candidates) adjudicated: the 32 ERROR rows are **twelve** families at **fifteen distinct STOP sites**; all **three** `wrong[exact_volume]` rows are ORACLE defects (one of them NEW); promoted P0025–P0039; **corpus not re-measured this session**

`PROSPECT_SEED=3 PROSPECT_COUNT=200 PROSPECT_JOBS=8 PROSPECT_BUDGET_SECS=900`
(spec `specs/assay_prospector.md`) returned **164 SUPPORTED_CORRECT, 32 ERROR,
3 SUPPORTED_WRONG, 1 TIMEOUT** in 1291 s at 8 jobs — 17 report signatures, 0
UNSUPPORTED. Every verdict in this section was measured with test binaries
built at **HEAD `cd2f067f`** (another session's yang-rs edits reached the
working tree at 20:54, after the 19:55 build, so none of them is in these
numbers); the fifteen promoted cases were then re-measured on the tree that
included that session's committed P0020 / N78 work and all fifteen are still
ERROR, so nothing here depends on which of the two kernels you read it against.

**The one TIMEOUT is not a timeout** — see the last section: run with no CPU
budget it completes and reads SUPPORTED_WRONG, so the seed's honest histogram
is **164 C / 32 E / 4 W / 0 T**.

Grouped by error TEXT with the boolean VERB and the "Body created as
standalone" suffix stripped, the 32 ERROR rows are **twelve** families — the
seed-2 lesson again, and this time the signature string also split one family
three ways purely by where it was TRUNCATED. But the families are not the unit
of promotion: probing each row for its raising SITE (`YANG_LRR_PROBE`, which
prints `loc=<file>:<line> reason=… v=<vertex>` at every Stage-4
region-invalid return; `NONMANIFOLD_SITE_PROBE`; `KV2_SELFX_SITE_PROBE`) split
the twelve families into **fifteen distinct sites**, and that is what was
promoted — one case per site.

### The three SUPPORTED_WRONG rows are all ORACLE defects — the kernel is right in every one

This is the opposite of seed 2, where all three were real engine defects
(P0010–P0012). The lesson stands either way: `wrong[exact_volume]` is a bucket
to open, not a finding, and the oracle invalidates in both directions.

| candidate | kernel | exact | rel | verdict |
|---|---|---|---|---|
| index 29 (3 ops, `star4(0.71):boss convex6:boss circle:cut`) | 4.880578e-9 | 4.584818e-9 | +6.451e-2 (band 5.825e-2) | **ORACLE** — the ledgered cut-auto-reversal hole |
| index 146 (5 ops, `gear17:boss gear26:boss nonconvex8:cut nonconvex8:boss convex7:cut`) | 5.709784e-6 | 7.246707e-6 | −2.121e-1 (band 8.830e-2) | **ORACLE** — the same hole, on the second of two cuts |
| index 76 (8 ops, `circle:sym convex4:solo convex8:cut circle:thru nonconvex9:thru convex7:boss circle:cut circle:cut`) | 3.336931e-6 | 3.959683e-6 | −1.573e-1 (band 5.121e-2) | **ORACLE** — a NEW harness defect, reduced to 4 ops |

**Indices 29 and 146 — the cut auto-reversal hole, caught by the chain's own
note.** Both documents make `ExactChain::from_waffle` emit
`Extrude: cut auto-reversal decided on the merged body (reverse=false); if the
previous merge's solids never met, the engine measures the tool body alone and
decides reverse=true`, which is the harness defect seed 2 ledgered (the chain's
bbox proxy for a B-Rep-vertex decision, `exact_membership.rs`, "cut
auto-reversal decided on the merged body"). `FE_CUT_TRACE=1` shows the engine
traced `reverse=true` on index 29's only cut and on the SECOND of index 146's
two cuts, i.e. the opposite of the chain's choice in both. Authoring that cut's
`direction` explicitly — the engine's own traced direction, so neither side
auto-reverses — leaves the kernel's volume **byte-identical** (4.8805777621034e-9
and 5.70978370927196e-6) and flips both documents to **SUPPORTED_CORRECT**.
Authoring the opposite direction on index 29 gives 4.596457e-9, which is the
chain's own reading to five digits (4.5962e-9 at 512 cells): the two sides were
modelling different solids, and the chain was modelling the one the engine did
not build.

**Index 76 — a NEW oracle defect: after a cut ANNIHILATES a body, the exact
chain applies the next cut to the dead body.** Localized by judging every
prefix of the document on its own (kernel) against the exact prefix ladder at
256 and 384 cells:

| prefix | kernel | exact | |
|---|---|---|---|
| 0..4 | 1.536624e-6 (1 body) | 1.535010e-6 | agree |
| 0..5 | 1.442368e-6 | 1.535010e-6 | **first divergence**, −6.0 % |

The op-5 cut is a ThroughAll, so the obvious suspect was depth resolution —
refuted: re-authoring op 5 as a **Blind** cut with an explicit direction and
the oracle's own resolved depth (0.010775) keeps the disagreement exactly
(kernel 1.442026e-6 vs exact 1.535010e-6, the exact reading bit-identical to
prefix 4 at two resolutions, so its cut removes literally zero cells).

Who is right was then settled **independently of both**, because the geometry
is closed-form: the prefix-4 body is op 1 alone (a circle r = 7.807911916073907e-3
on z = 0 extruded symmetrically to |z| ≤ 4.016843214343727e-3 — kernel 1.536624e-6
= πr²·2d to six digits, and ops 3 and 4 leave it untouched), and the op-5 tool
is a nonconvex-9 prism whose kernel mesh and oracle reading AGREE on placement
(volume 3.060112e-7 vs lattice 3.067886e-7; centroid (−3.525e-3, −5.021e-3,
−3.711e-3) vs (−3.525949e-3, −5.025476e-3, −3.712651e-3)). Ray-cast
integration of that prism against the analytic cylinder (one ray per (y, z)
sample on a 400 × 400 grid, exact x-intervals) gives the overlap as
**9.463250e-8**, against the kernel's removal of **9.4598e-8** — 0.04 % apart,
the residual being the mesh's chord deficit on the cylinder. The oracle's zero
is wrong.

The mechanism, reduced to **4 ops** (each judged on the current kernel):

| document | verdict |
|---|---|
| cylinder + the same explicit blind cut (2 ops) | **SUPPORTED_CORRECT** — the oracle removes the 9.46e-8 |
| cylinder + standalone box + that cut (3 ops) | **SUPPORTED_CORRECT**, 2 bodies |
| cylinder + standalone box + the ThroughAll cut that ANNIHILATES the box + that cut (4 ops) | **SUPPORTED_WRONG** — the oracle removes nothing |

The chain's body list keeps the annihilated body (its prefix-4 readout is
`bodies=2 body_volumes=["1.5350e-6","0.0000e0"]`) and the next cut lands on it.
This is the same shape as the already-ledgered "a disjoint Intersect leaves no
solid and reads CORRECT" hole: a dead body left in the chain's list. Not
promoted — it is harness, not kernel. The reproducer documents are in the
session scratchpad (`X76A/B/C.waffle`); re-create them by truncating
`target/prospect/seed-3/candidates/X00000003-00076.waffle` to features
[0,1,2,3,6,7,8,9] and authoring feature 9's `direction` and a Blind depth.

### Fifteen promotions, one per distinct STOP site

All fifteen are ERROR-class pins with `derived_meta: true` — the categorizer
returns before any oracle runs, so **the pin IS the expectation** and a
conversion moves it. Every one was re-judged under the corpus runner
(`ASSAY_CASE=<id> single_case`) and is CHEAP: 0.1 s to 10.2 s.

| case | source | ops | error text | SITE (the thing that distinguishes it) | single_case |
|---|---|---|---|---|---|
| ~~**P0025**~~ | #126, min 5→4 `convex4:boss circle:boss circle:boss convex3:∩` | 4 | Stage-4 `LocalRefinementRequired` | `stage4_correct.rs:12318` — the PR-KV9 ellipse×ellipse junction relocation, whose two cutting planes are PARALLEL, so `|n₁ × n₂| < MIN_FEATURE_SIZE` and the plane-pair line is underivable. **14 of the 32 ERROR rows raise here** | ~~ERROR 4.5 s~~ **CONVERTED 2026-10-08** → SUPPORTED_CORRECT 1.4 s (coplanar ellipse-pair admission to the triple block; see the 2026-10-08 section) |
| **P0026** | #54, min 5→3 `circle:boss circle:cut convex4:cut` | 3 | Stage-4 `LocalRefinementRequired` | `stage4_correct.rs:13065` — the `surface_pair_endpoint_mix` decline | ERROR 0.8 s — **ADJUDICATED 2026-10-08 (later): a MINTED exact tangency** (depth = centre height = radius = 3.0; the cap is tangent to the cut cylinder, the exact result is two lobes joined along a line, non-2-manifold); loud by design for the document as authored, not P0027's finding |
| ~~**P0027**~~ | #54 **UN-MINIMIZED** `circle:boss circle:cut convex5:thru circle:cut convex8:thru` | 5 | Stage-4 `LocalRefinementRequired` | `stage4_correct.rs:10805` — `line_line_junction`, a vertex claimed by two DIFFERENT plane-pair line relocations, which the comment there calls out of scope | ~~ERROR 5.2 s~~ **CONVERTED 2026-10-08 (later)** → SUPPORTED_CORRECT 1.1 s (the two "plane-pair lines" were two cylinders' GENERATORS in one plane — the {plane, cyl_A, cyl_B} corner; line-pair admission to the triple block) |
| ~~**P0028**~~ | #109, min 5→2 `convex4:boss circle:cut` | 2 | `reassembled output would be non-2-manifold` | `s6-planar-loop-nonplanar` — face 5 vertex 0 sits **3.604e-1** off its own plane against a **3.500e-6** band | ~~ERROR 0.2 s~~ **CONVERTED 2026-10-08 (night)** → SUPPORTED_CORRECT (the §4.5.3 sweep had collapsed the three-surface corner into the chord vertex that overshot it; victim selection now ranks by incidence — spec `yang_453_junction_protected_collapse` §3d; see the 2026-10-08 (night) section) |
| ~~**P0029**~~ | #109 **UN-MINIMIZED** `convex4:sym convex8:cut convex3:∪ circle:cut nonconvex6:rev-cut` | 5 | the same text | `s4-dc-attr` — a doubled directed edge (17,18) **fwd=2 rev=2** between an A plane and a B plane | ~~ERROR 1.4 s~~ **CONVERTED 2026-10-09** → SUPPORTED_CORRECT (sub-render rim×plane graze; regressed when the Stage-1 graze arm retired 2026-10-15, and **RE-CONVERTED 2026-10-22 by N97**, the §4.3.2 cone ∩ plane step) |
| ~~**P0030**~~ | #72, min 7→3 `convex4:boss circle:rev convex4:boss` | 3 | the same text, auto-union | `s6-curved-empty-cycles: face 0` — a curved face whose reassembly cycle set is EMPTY. A third site for one text | ~~ERROR 0.3 s~~ **CONVERTED 2026-10-10** → SUPPORTED_CORRECT (the prism and the closed torus never meet; a whole torus has no mesh boundary to segment along. The §4.3.1 contact census certifies both shells clear and the host answers with set algebra on whole shells — spec `untouched_shell_passthrough`; see the 2026-10-10 section) |
| **P0031** | #57, min 3→3 `circle:boss nonconvex6:boss star3(0.15):cut` | 3 | `SelfIntersectingBooleanOutput { penetrations: 3 }` | `FaceId(32)` **CYLINDER** × `FaceId(55)` **PLANE**. Not P0021's family (cylinder × cylinder) and not P0007's (the cylinder's rim here IS an `EllipseArc`, so §4.4.2 carried it) | ERROR 1.6 s |
| **P0032** | #80, min 6→2 `convex5:boss circle:rev-cut` | 2 | `SelfIntersectingBooleanOutput { penetrations: 9 }` | `FaceId(10)` **PLANE** × `FaceId(13)` **TORUS** — the torus arm of the output gate | ERROR 0.3 s |
| ~~**P0033**~~ | #166, min 5→4 `convex4:boss convex8:rev circle:boss convex4:cut` | 4 | `TessellationFailed "patch triangulation folded (inverted triangle) — KV9-F2"`, `FaceId(45)` | kernel-v2's render tessellator. **This is the signature the un-minimized P0004 lineage was left STOPping on (2026-09-28) with no corpus customer since** | ~~ERROR 2.0 s~~ **CONVERTED 2026-10-11 (night)** → SUPPORTED_CORRECT 3.6 s (KV9-F2a: the deep chord was the previous boolean's cylinder × cone `SurfacePair` edge, re-entered and emitted as a Stage-1-density `LineSegment`; the §4.4.2 restoration now re-types onto every typed input curve — see the 2026-10-11 (night) section) |
| **P0034** | #71, min 7→4 `convex4:boss convex6:rev circle:boss circle:thru` | 4 | `TessellationFailed "surface-pair projection left the chord neighborhood"`, `FaceId(29)` | — | ERROR 1.1 s |
| ~~**P0035**~~ | #90, min 6→2 `convex4:sym circle:boss` | 2 | auto-union `TessellationFailed "patch triangle collapsed at render precision"` | P0001's error text (CONVERTED 2026-09-27 by the §4.5.5 edge-in-plane rule) at a new locus — **two plain bosses** | ~~ERROR 0.1 s~~ **CONVERTED 2026-10-12** → SUPPORTED_CORRECT 0.5 s (the boss wall's barrel seam bridge was anchored at the bottom of the slab cap's boundary generator and ran along it one f64 ulp away; a seam bridge now clears every boundary node by the render floor — spec `kv2_cdt_triangulation_core` §6g; see the 2026-10-12 section) |
| ~~**P0036**~~ | #102, min 7→3 `convex4:boss circle:rev circle:cut` | 3 | `TessellationFailed "ring rejected by CDT (degenerate/self-intersecting)"`, `FaceId(51)` | the text of P0002 AND P0013, both CONVERTED — a third locus | ~~ERROR 0.4 s~~ **CONVERTED 2026-10-12 (later)** → SUPPORTED_CORRECT 0.7 s (neither family: the revolve cap's rim kept a Stage-1 chord vertex 3.4e-5 inside the exact cutter, and Stage 4 relocated the rim × cutter corner past it along the rim; the §4.5.3 overtake arm now reads carried conic runs — spec `yang_453_line_overtake` §6; see the 2026-10-12 (later) section) |
| ~~**P0037**~~ | #189, min 5→3 `circle:boss circle:cut convex4:boss` | 3 | input rejection `Stage-1 mesh of one operand self-intersects: 17 improper triangle contact(s) (0 unresolved; first between faces 0 and 2) after 4 refinement round(s)` | a face's chord band reaches another face of the SAME solid | ~~ERROR 1.1 s~~ **CONVERTED 2026-10-12 (night)** → SUPPORTED_CORRECT 2.7 s (a 0.1 lens between the cut's cap plane and the boss wall; the guard halved the rim N while the chart path's census bound stayed at the operand budget — a cylinder lateral now halves its chart bound, spec `yang_stage1_self_contact_guard` §7; see the 2026-10-12 (night) section) |
| ~~**P0038**~~ | #129, min 8→4 `convex4:boss convex4:boss circle:boss convex4:cut` | 4 | `malformed B-Rep topology: face 328: bounded lateral patch spans 6.9927 rad of azimuth unwrapped (≥ 2π): no seam wedge for a single-sheet unroll` | a cylinder patch whose own boundary wraps past a full turn | ~~ERROR 7.8 s~~ **CONVERTED 2026-10-12 (late)** → SUPPORTED_CORRECT 4.6 s (a SHEARED band between two oblique prisms — its complement wedge rotates 290° from rim to rim, so no generator meridian misses it, yet every latitude meets it in under a turn; the chart is now the universal cover, spec `yang_stage1_curved_holed_patch` §"Slice I"; see the 2026-10-12 (late) section) |
| ~~**P0039**~~ | #42, min 7→3 `nonconvex9:boss circle:boss gear23:boss` | 3 | `RelocationCrossedCarrierVertex` | `stage4_correct.rs:8605` — P0015's error text (CONVERTED 2026-10-03 evening by letting the §4.5.2 ladder run past its ceiling) with a residual customer on the AUTO-UNION path | ~~ERROR 10.2 s~~ **CONVERTED 2026-10-12 (latest)** → SUPPORTED_CORRECT 54.6 s (the natural certificate's demand 2.24 sat inside the fixed `[2, 4]` ladder, but each rung crossed the NEXT tooth corner — 14.6 at d_ε/4 — and the op converges at d_ε/64; the STOP ladder now runs from wherever it starts to the ceiling, spec `yang_452_local_refinement` §11; see the 2026-10-12 (latest) section) |

**Adjudication, per case** (spec §8): each minimum re-judged on the current
kernel; its smallest authored 2D segment measured against `MIN_FEATURE_SIZE`;
the recipe re-judged at ×1e-3 and ×1e3; and the minimum's SITE compared against
the un-minimized lineage's.

Feature floor — **every promotion is above it**, the tightest being P0039 at
23.9 × `MIN_FEATURE_SIZE` (2.3862e-5): P0025 2.83e7×, P0026 4.24e6×, P0027
4.24e6×, P0028 2.97e7×, P0029 2.97e7×, P0030 424×, P0031 4e6×, P0032 2.35e4×,
P0033 153×, P0034 100×, P0035 1.28e3×, P0036 141×, P0037 2.83e7×, P0038 9.9e5×,
P0039 23.9×. No seed-3 finding is an A14.2 input-floor artifact.

Scale — **×1e3 keeps the class on all fifteen**. ×1e-3 keeps it on P0025,
P0026, P0027, P0028, P0029, P0031, P0032, P0033, P0038 and P0039; it changes
class on four, and on three of those four the change is explained by the input
itself dropping through the floor (P0030 4.2e-7 ⇒ `face 0 is degenerate
(zero-area / collinear)`, the A14.2 wall by contract; P0034 1.0e-7 ⇒ `OnAxis`;
P0036 1.41e-7 ⇒ Stage-3 `AmbiguousCurve`). The fourth is **P0035 at 1.28e-6,
1.3× the floor** ⇒ `malformed B-Rep topology: interior junction`, a genuine
near-floor sensitivity. **P0037 reads SUPPORTED_CORRECT at ×1e-3** with its
smallest segment at 2.83e-2, far above the floor — a scale-SENSITIVE contact,
recorded, not explained. (CONVERTED 2026-10-12 (night); the ×1e-3 reading
is moot and still unexplained.)

**Two minima changed SITE, so both halves are promoted.** The minimizer keeps a
reduction when the signature string is byte-identical, and a signature string
does not see the raising site:

- #54's un-minimized lineage STOPs at `10805` (`line_line_junction`); its
  3-op minimum STOPs at `13065` (`surface_pair_endpoint_mix`). Promoted as
  **P0027** (un-minimized, 5 ops / 5.2 s) and **P0026** (minimum) respectively.
- #109's un-minimized lineage STOPs at `s4-dc-attr` (fwd=2 rev=2); its 2-op
  minimum STOPs at `s6-planar-loop-nonplanar`. Promoted as **P0029** and
  **P0028**. (#98's own minimum also lands on the `s6-planar-loop` site —
  face 15 vertex 44, 7.482e-3 off plane against a 1.129e-7 band — so #98 is a
  duplicate of P0028, not a sixteenth site.)

This is the minimizer hazard from a new direction: seed 1's lesson was that
ROUNDING can mint a contact that keeps a number-stripped signature; here
DROPPING STEPS kept the signature and moved the site. **Probe the minimum's
site, not just its text, before calling it the same finding.**

### Duplicates and retirements, with reasons

| rows | why not promoted |
|---|---|
| Stage-4 `LocalRefinementRequired` ×13 (indices 0, 3, 36, 56, 66, 86, 87, 100, 103, 112, 153, 156, 159) | every one raises at `stage4_correct.rs:12318`, P0025's site, measured per row. Three report signatures (subtract ×7, union ×7, intersect ×1) and one site. Index 112 is also the run's most expensive honest ERROR at 861 s CPU — a second reason not to promote it |
| `patch triangulation folded — KV9-F2` ×1 (index 85) | P0033's site; 621 s CPU, so the 4-op minimum is the representative |
| `cone periodic strip (2 encircling rims) not yet supported (KV14 Slice E holed frustum band)` ×2 (indices 84, 130; minimum `convex4:boss convex4:rev convex4:cut convex4:cut`, same class at ×1e-3 and ×1e3) | a DOCUMENTED deferred sub-slice — retired for the same reason on seeds 1 and 2 |
| `Stage-1 boundary loop of face N touches itself … (a PINCHED face …)` ×2 (indices 53, 197; minimum 4→3 `gear11:boss circle:∩ convex4:cut`, same class at ×1e-3 and ×1e3) | **P0020's family** — N74's new typed net reaching generic geometry. P0020 is an open corpus ERROR with a conversion session in flight (N78), so this is a duplicate, not a new finding. Worth re-judging when that lands: a 3-op reproducer is much cheaper than P0020's five |
| reassembly non-2-manifold ×1 (index 98; minimum 7→6, budget exhausted) | its minimum lands on P0028's `s6-planar-loop-nonplanar` site |
| `wrong[exact_volume]` ×3 | all three ORACLE defects (above) |
| TIMEOUT ×1 (index 48) | **not a retirement** — it is a fourth SILENT WRONG whose cost exceeded the budget (below) |

### The TIMEOUT is NOT a hang — it is a FOURTH silent wrong, clipped by the budget

Index 48 burned the whole 900 s CPU budget, and the first reading looked like
seed 2's pair: unlike them it left a full lineage AND document (the tooling fix
from that session — `judge_generated` writes the lineage BEFORE the build) and
the lineage records `steps_applied: 5, stopped_by: null`, so the build
completed; `YANG_FACE_CENSUS=1` shows a **250-cone-face** gear revolve operand
tessellated twice (156 tris/face = 39,812 triangles, then 1,026 tris/face =
**259,052 triangles**) against a **12-triangle**, 6-plane body, and
`YANG_INPUT_SELFX_PROBE=1` completes (`A: tris=259052 improper=0 unresolved=0`,
`B: tris=12`) with nothing printing after it — and that scan is the last step
before `backend.labeled_arrangement(mesh_a, mesh_b)`
(`crates/yang-rs/src/boolean.rs`, "(1) Stage 2: full labeled arrangement"). At
705 s CPU it was still in there.

**Then it finished.** Run without a CPU budget it completes twice over, in
1255.4 s and 1276.0 s wall on this loaded box, with a verdict:

```
SUPPORTED_WRONG — no_degenerate_triangles: 3 of 12440 triangles are degenerate
(3 bodies, χ 4, volume 6.555629199576313e-4)
```

So Stage 2 is merely EXPENSIVE on a gear revolve's conical bands, not stuck,
and seed 3's `timeout` row was a budget artifact over an honest **fourth silent
wrong** — three degenerate triangles in a 12,440-triangle render mesh, which no
loud check caught. This is the F0072 / R0085 rule arriving from a new
direction: **re-run a lone TIMEOUT with NO budget before recording it as a
TIMEOUT**, not merely as `single_case`. The seed-2 pair deserves the same
re-reading; its "still inside that call at 2 542 s CPU" may likewise have been
a cost, not a hang.

The row is therefore a WRONG, not a TIMEOUT, and the seed's honest histogram is
**164 CORRECT / 32 ERROR / 4 WRONG / 0 TIMEOUT**.

**NOT promoted, and what is owed.** Its judging cost sits between the 705 s CPU
observed mid-flight and the ~1276 s the two complete runs took in wall time on
a box at load 40–66 (no `/usr/bin/time` on this box, so the exact CPU total was
not captured) — above the 900 s assay budget and far above the smoke gate's
300 s, so the un-minimized document is not a corpus case. Bisecting it by
prefix got as far as **ops 1, 2 and 3 all SUPPORTED_CORRECT** — including the
250-cone-face 248° gear revolve, whose body reads 3 bodies / χ 4 / volume
3.4400650555974064e-5 — so the degeneracy enters at **op 4 or op 5**, the two
plain extrude bosses onto that body. Prefixes 4 and 5 were still running when
the box reached load 84 and were stopped; finishing that bisection and
minimizing is the first thing the next session should do. The minimizer needs
one trick to work on it: the report row's signature is the literal string
`timeout`, which no verdict can reproduce once the budget is lifted, so rewrite
the one-row `report.jsonl` to `{"category":"SUPPORTED_WRONG","signature":
"wrong[no_degenerate_triangles]"}` (keeping the id, so the lineage still
resolves) and run `prospect_minimize` against that with
`PROSPECT_BUDGET_SECS=3000`.

### One instrument added

`assay_exact_membership::one_case_ladder` now takes `EXACT_STEM=<absolute
stem>` (reads `<stem>.waffle` + `<stem>.meta.json` from anywhere instead of the
corpus, so a prospector candidate can be laddered without being copied into the
count-pinned corpus directory) and `EXACT_PREFIX=all` (every prefix in one run,
which is how a chain's first divergent op is NAMED rather than guessed). Both
are read-only and the default behaviour is unchanged.

## 2026-10-03 (night) — **P0017 CONVERTED**: the output loop of a cone sliver traversed ONE intersection curve TWICE — a zero-width outward spur the straight-edge backtrack normalizer could not see, because its collinearity test is written for `LineSegment` (deviation **N76**) — **corpus not re-measured this session**

### The anchor — written before any code changed

P0017's second wall, left by the N71 conversion earlier the same day:

```
P0017: ERROR (0.5s) — … kernel-v2 boolean_subtract failed:
TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT (degenerate/self-intersecting)" }
```

**The rejected ring, verbatim** (`KV2_RING_REJECT_PROBE=1`): `cdt_err=TriangulationFailed
outer_len=9 holes=0 npts=9`. Its nine chart points `(u, v) = (θ·r_unroll, h)` and
their provenance (`KV2_RING_PROVENANCE=1`, `KV2_PATCH_CHAIN_PROBE=28`):

| idx | u | v = h | from |
|---|---|---|---|
| 0 | −0.0 | 3.606374095271683e-4 | **vertex**, `he 136` `Arc` |
| 1 | −2.1436197861787477e-5 | 3.606374095271683e-4 | arc sample |
| 2 | −6.020997132069559e-5 | 3.606374095271683e-4 | arc sample |
| 3 | −6.225928245302919e-5 | 3.606374095271683e-4 | **vertex**, `he 137` `SurfacePair` |
| 4 | −9.705704479206982e-5 | 3.623893913367232e-4 | `he 137` sample |
| 5 | −1.314211032937001e-4 | 3.653686419195428e-4 | **vertex**, `he 138` `SurfacePair` |
| 6 | −9.897271106909461e-5 | 3.625226161582151e-4 | `he 138` sample |
| 7 | −6.612664036429792e-5 | 3.60769818881806373e-4 | `he 138` sample |
| 8 | −3.3069199778134375e-5 | 3.601379926151848e-4 | `he 138` sample |

**FOUR proper self-crossings** (exact `orient2d` over the nine points):
`1–2 × 7–8`, `3–4 × 6–7`, `3–4 × 7–8`, `4–5 × 6–7`.

**It is not a chord artifact, and no density can fix it.** Every one of the nine
points lies on face 28's cone to machine precision — the residual `r − h·tanα`
reads `0`, `−1.08e-19` or at worst `6.93e-16` (`rel 1.6e-12`, node 5), so the
chart image of each is EXACT and the arc, a constant-`h` circle, is a straight
chart line exactly. The crossing is in the geometry the loop declares, not in
its sampling.

**What the geometry says.** The loop is `Arc(136) + SurfacePair(137) +
SurfacePair(138)`, and **137 and 138 carry the SAME pair, field for field** —
`Cylinder { axis_point: [-4.709225775969472e-4, -4.215112535003616e-4,
1.366432516812921e-4], axis_dir: +ŷ, radius: 8.322345964738464e-4 }` ×
`Cone { apex: [-2.4969834927697054e-4, 5.17e-4, -2.7e-5], axis_dir: +x̂,
half_angle: 0.8757228702119423 }`. On the cone's upper nappe that pair curve is
a single-valued graph `h₊(θ)`: substituting the cone's own `(θ, h)`
parametrization into the cylinder gives `(A + h)² + (B + h·tanα·cos(θ − φ))² = R²`
with `A = 2.2122422831997665e-4`, `B = −1.6364325168129212e-4`,
`φ = −3.0705437195527816`, whose other root sits at `h₋ ≈ −7.03e-4` — the FAR
nappe, 1.06e-3 away, never a candidate. Solved at each node's own θ, `h₊`
reproduces nodes 0, 3, 4, 5, 6, 7, 8 to `0`, `−6e-19`, `6e-15`, `2.7e-17`,
`3.3e-19` (nodes 1 and 2 are the arc's own samples and miss it by 4.53e-7 and
6.39e-8, as they must). So:

```
θ:        0        0.1420979        0.2999498
          node 0   node 3           node 5
he 137 spans  [0.1420979, 0.2999498]
he 138 spans  [0,         0.2999498]   ⊃ 137
```

**Half-edge 138 double-covers half-edge 137.** The excursion
`node3 → node5 → node3` is a ZERO-WIDTH SPUR, and it points OUT of the material:
`h₊(θ) − h_arc` has simple zeros exactly at `θ = 0` and `θ = 0.1420979` (both
EXACT — `h₊(θ₃) = 3.606374095272e-4 = h_arc` to the bit), dips to
**−5.0010e-7** at `θ ≈ 0.0712`, and is positive beyond. The face's material
region is therefore the LENS between the rim arc and `h₊` over
`θ ∈ [0, 0.1420979]`, chart area ≈ 7.3e-8 — which is the `+7.175427296555491e-8`
N71's canonical measure read, so the N71 sign is confirmed by an independent
integral. Beyond `θ = 0.1420979` the lens is empty and the curve bounds the
NEXT band up, not this one.

**One locus, two loops.** `twin_face` on each half-edge (the chain probe,
extended this session): `he 136`'s twin is in `FaceId(29)`, a **Cone** (the
band above, sharing the rim); `he 137`'s twin `he 181` and `he 138`'s twin
`he 180` are **both in `LoopId(30)` of `FaceId(30)`, a Cylinder** — the cut
face, carrying the mirror of the same spur. So exactly two loops double-cover
this curve, and both exhibit the backtrack at node 5.

**Why the P0013 rule did not fire, and why it must not.**
`kernel_v2::tessellate::loop_conformity_segment_count` scopes itself to PLANAR
faces with inner loops and a circular boundary edge (`yang_p0013_tip_land_under_the_chord.md`
§4 P4, "Scope: planar faces"); face 28 is a CONE patch with ONE loop and no
inner loop, so `loop_conformity_n_for` is never consulted. That is correct, not
a gap: density is the wrong instrument here. Measured in debug with
`YANG_NSEG_FLOOR` (natural rim N = 25, `[stage1-nseg]`):

| forced rim N | verdict |
|---|---|
| 25 (natural) | ERROR — `TessellationFailed … ring rejected by CDT` |
| 35 | SUPPORTED_CORRECT (11.1 s) |
| 50 | ERROR — `BooleanFailed("yang-rs: reassembled output would be non-2-manifold")` |
| 66 | SUPPORTED_CORRECT (14.6 s) |
| 71 | SUPPORTED_CORRECT (15.6 s) |
| 100 | SUPPORTED_CORRECT (17.7 s) |
| 200 | SUPPORTED_CORRECT (50.0 s) |

N = 35 already passes while N = 50 fails DIFFERENTLY — the dependence is not
monotone, so driving a §4.5.2 ladder off this would be squeaking a case through
a resolution lottery, exactly the posture `feedback_stop_band_tuning_build_mesh_updating`
forbids. The rim sagitta model does not explain it either (at N = 35 the
sagitta is 1.7389e-6, still 3.5× the 5.0010e-7 graze).

### The un-minimized lineage — the same locus, plus ANOTHER one

`PROSPECT_CANDIDATE=target/prospect/seed-2/candidates/X00000002-00027` (the
17-op original P0017 was truncated from) does **not** reproduce the
`ring rejected by CDT` signature any more — it moved when N71 landed, and now
reads a DIFFERENT render-CDT wall:

```
TessellationFailed { face: FaceId(25), reason: "pinch sub-ring is not CCW" }
```

— the M3c arm of `kv2_cdt_triangulation_core` §6b/§6d. **N76 does not move it:**
measured with the predicate neutered and with it live, the lineage reads that
same wall verbatim both ways, while `[n76] op=Subtract merged 2 curved
backtrack spike(s)` fires on two of its ops. So the lineage carries this
locus AND a second one, and the second is a NEW signature to re-minimize —
the same pattern P0004's lineage showed when it advanced to
`patch triangulation folded — KV9-F2`. It is not a regression and not
something this cycle claims.

### The fix — the curved twin of a normalization the crate already performs

`BRep::normalized_without_backtrack_spikes` (task #146, F0064) already removes
exactly this shape when both edges are straight: a consecutive loop pair
`(a→v, v→b)` that is collinear AND reverses (`dot(v−a, b−v) < 0`) is merged into
one edge `a→b`. Its collinearity test is written for `LineSegment` — whose
`PartialEq` is kind-only, so collinearity has to be MEASURED
(`|d1×d2| ≤ 1e-9·|d1||d2|`) — and it is applied to the INPUT operands only.
A curved intersection edge needs neither: `Curve::SurfacePair`'s `PartialEq`
compares both defining surfaces, so `e1.curve == e2.curve` already means ONE
curve, and the curve's tangent at the shared vertex is exact, `T = n̂_a × n̂_b`
(`surface_distance_and_normal`, the same unit normals
`relocate_onto_implicit_pair` Newtons on; `|n̂_a × n̂_b|² = sin²θ` is that
operator's own `det`, reused as the transversality guard — no new constant).
Two arcs of one smooth curve leaving `v` either take OPPOSITE tangent
directions (a plain split of one boundary — kept) or the SAME one (a double
cover — merged), and the discriminant is the sign of
`((v−a)·T) · ((b−v)·T)`. Measured on P0017 at node 5:
`T = [-0.10359312964056333, -0.9892792304044337, -0.10293234565327337]`,
`(node3−node5)·T = 6.895072e-5` (cos **0.998741**) and
`(node0−node5)·T = 1.296938e-4` (cos **0.995439**) — same side, product
negative, nowhere near the fail-closed decisiveness floor.

`BRep::normalize_output_curve_backtracks` runs this at the END of
`boolean_once`, on the OUTPUT, rewriting loops and the edge table only (the
mesh, the tessellation map and both attribution maps are the boolean's result,
not a tessellation of this topology, and are untouched). Deviation **N76**.

Face 28's loop becomes the two-edge LENS `Arc(node0→node3) +
SurfacePair(node3→node0)` — the exactly-correct region — and `FaceId(30)`
merges the mirror pair to the same undirected edge, so the twin pairing (keyed
on `(vertex pair, CurveKey)`, never on edge index) closes. `from_yang_brep`
already admits that loop: its `lens_bigon` arm wants two non-`Seg` edges on
DISTINCT curves, which an `Arc` + a `SurfacePair` are. The three developable
`loop with fewer than 3 edges` walls (`tessellate/developable.rs`,
`validate/faces.rs`, `validate/faces/cone.rs` — the mirrored TRIPLE, all
relaxed together so no twin is silenced) go to `< 2`: a patch bounded by two
distinct curves meeting at two vertices bounds a real area, and N71 is what
made it MEASURABLE there (the vertices-only shoelace of a bigon is identically
0; the canonical chart polygon is not). A same-curve bigon stays the loud
reject one crate upstream.

### Verdict, pins and sharers

```
P0017: ERROR (0.5s) — … TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT (degenerate/self-intersecting)" }
P0017: SUPPORTED_CORRECT (1.2s) — all checks passed
[n76] op=Subtract merged 2 curved backtrack spike(s) in the output loops
```

Exactly TWO merges — `FaceId(28)`'s loop and `LoopId(30)`'s mirror, the two
the twin probe named, and nothing else.

**Meta adjudicated, `derived_meta` cleared.** The exact-membership lattice
(`assay_exact_membership one_case_ladder`, `EXACT_CELLS=128,256,512,1024
EXACT_PHASE=0.5,0.25 EXACT_KERNEL=1`) is stable on all eight rungs:
`components = 2`, `chi_solid = 2`, `boundary_chi = 4`, two bodies
**6.4059e-11** and **8.0718e-11**. So `expected_solid_count: 2`,
`expected_volume` = the 1024-cell two-phase mean **1.4476685e-10** (phase 0.5
1.447774e-10, phase 0.25 1.447563e-10) with `expected_volume_tol_rel` **3e-3**;
the runner reads **1.446021896e-10**, rel **−1.14e-3**, the inscribed-mesh
chord deficit. The Euler oracle grades ONE body's mesh, so `euler_target: 2`
with `expected_shell_count: 1`. Three independent mutations, verbatim:

```
expected_solid_count 2 → 99  ⇒ P0017: SUPPORTED_WRONG (1.2s) — solid count: 2 bodies (meta expects 99)
tol_rel 3e-3 → 1e-9           ⇒ P0017: SUPPORTED_WRONG (1.0s) — expected_volume: 1.446021896e-10 vs expected 1.447668500e-10 (rel tol 1.0e-9)
euler_target 2 → 4            ⇒ P0017: SUPPORTED_WRONG (1.3s) — mesh_euler_characteristic: V(826) - E(2468) + F(1644) = 2 (expected 4 for 1 shell(s))
```

**Pins.** `crates/yang-rs/src/brep.rs` `n76_curve_backtrack_tests` — five: the
double cover with its measured cosines and the strict-inside ordering; the
plain monotone split that must NOT merge; the loop-level merge to the lens
plus its fixpoint; the two fail-closed arms (a coaxial-cylinder tangency, an
off-tangent chord); the whole-loop spur. End-to-end
`crates/test-harness/tests/n76_output_curve_backtrack.rs`, mutation-checked:
with `is_curve_backtrack_pair` forced to `false` it fails with the verbatim
`TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT
(degenerate/self-intersecting)" }` and N71's
`p0017_cone_patch_sliver_is_material` fails with it too — that test's
`ring rejected by CDT` assertion carried an explicit "un-quarantine when that
family lands" note and is un-quarantined here, in the same change. Smoke pin
`("P0017", Category::SupportedCorrect)`.

**Sharers re-judged — zero moves, and `[n76]` fired on NONE of them.** Release
`single_case` at 900 s: P0013 1.1 s, P0018 2.6 s, R0100 1.6 s, F0086 1.8 s,
F0087 12.6 s, F0088 78.2 s, C0056 0.7 s, R0038 1.6 s, P0014 11.0 s,
P0015 21.6 s, P0016 0.3 s, P0006 5.8 s — all **SUPPORTED_CORRECT** — plus
P0019, P0020 and P0021 holding their own ledgered walls verbatim
(`cone face with inner loops is outside the KV6c vocabulary`;
`Stage-1 boundary loop of face 0 touches itself`;
`SelfIntersectingBooleanOutput { … penetrations: 3 }`).

A second set, the `SurfacePair`- and ring-reject-heavy R- and C-series rows
whose own ledger text names this locus, all **SUPPORTED_CORRECT** too:
R0011 2.5 s, R0016 111.5 s, R0025 33.1 s, R0028 5.1 s, R0049 4.5 s,
R0050 30.2 s, R0059 6.1 s, R0074 13.5 s, R0077 2.0 s, C0065 3.1 s,
R0004 4.8 s, R0070 53.7 s, R0032 121.5 s, R0020 1.6 s, R0044 462.9 s.
**27 cases, zero category moves, and `[n76]` fired
on NONE of them** — which is what makes the byte-identity STRUCTURAL rather
than sampled: a loop that does not double-cover a curve is not rewritten at
all. (CPU times run high across the board because the box sat at load 25–42
on 24 cores; the budget is CPU-based, so the verdicts are load-insensitive.)

`smoke_corpus_boundary_categories` PASSES in **538.9 s** with the P0017 row
re-pinned to `SupportedCorrect`. `cargo test -p yang-rs --release` is green
(76 binaries, 1509 passed, 0 failed, 8 ignored) and `cargo test -p kernel-v2
--release` likewise (65 binaries, 821 passed, 0 failed, 5 ignored); clippy
`--all-targets -p yang-rs -p kernel-v2 -p test-harness -- -D warnings` and
`cargo fmt --check` are clean.

**Still open, recorded not fixed.** WHY Stage 5/6 emitted the spur: the
arrangement at natural rim N = 25 cannot resolve a 5.0010e-7 lens whose own
rim chord sagitta is `4.3247e-4·(1 − cos(π/25)) = 3.41e-6`, 6.8× the graze —
Yang §4.5's Case V ("both the meshes and surfaces intersect, but the
intersected mesh patches do not correspond to the intersected surfaces",
`refs/text/yang2025_hybrid_boolean.txt:440-446`). And `edge_graze_sites` is
STRUCTURALLY blind to it: its wedge signature enumerates a vertex with ≥ 2
incident **`LineSegment`** edges buried under the other operand's curved face,
and the grazing feature here is a full rim CIRCLE with no such vertex at all.
That is a real gap in the §4.3.3 / §4.5.2 site vocabulary — but the N-lottery
above means it has no monotone remedy to reach for here, and extending the
guard to circle edges is the broad form its own §7 corpus measurement
REFUSED for segments. Its own cycle, with its own corpus run.

## 2026-10-03 (late) — **P0018 CONVERTED, P0017 HALF-CONVERTED**: the developable-patch material-CCW postcondition measured its chart winding on CHORDS, so a sliver bounded by a bulging curve read as a hole and the kernel rejected its own correct face (deviation **N71**) — **corpus not re-measured this session**

### The anchor — written before any code changed, both arms, un-minimized lineage first

The two walls are the same postcondition written twice
(`crates/kernel-v2/src/validate/faces.rs:1203` and
`crates/kernel-v2/src/validate/faces/cone.rs:419`), so the twin lesson applied:
anchor both, fix once.

The diagnostic probe `KV2_CYLPATCH_PROBE` existed only on the WRAPPING-COUNT
wall; it (and a new cone twin `KV2_CONEPATCH_PROBE`) now also dump the
per-loop `wrap` / `mean_h` / `area2` at the material-CCW wall and for EVERY
developable patch validated. What they said, verbatim:

```
[cylpatch-probe] face FaceId(27) MATERIAL-CCW wall: radius=89 axis_point=[-235.0, 130.0, 88.0] axis=[1.0, 0.0, 0.0] reversed=false sense=1 positive=0 loops=1
  loop LoopId(31) wrap=0 mean_h=146.13306178905623 area2=-4.575297817481767
[conepatch-probe] face FaceId(28) MATERIAL-CCW wall: apex=[-0.00024969834927697054, 0.000517, -2.7e-5] axis=[1.0, 0.0, -0.0] half_angle=0.8757228702119423 reversed=true sense=-1 positive=0 loops=1
  loop LoopId(28) wrap=0 mean_tau=0.0003622144869912931 area2=-0.0000006722980363191853
```

So in BOTH cases the patch has **exactly one** loop, `wrap = 0`, and its
`area2` is NEGATIVE — every loop reads as a hole, `positive = 0`. Not two
loops (a face that should have been split), not a misread winding at the seam
(`wrap = 0`, Δθ = 0.30 and 0.86 rad, nowhere near π).

**The un-minimized lineage says the same thing** (`PROSPECT_CANDIDATE` on
`target/prospect/seed-2/candidates/X00000002-00027` and `-00076`): one loop,
`positive = 0`, `reversed = true` / `false`, `area2 = −6.047495055939783e-7`
and `−4.023620827512482`. The minimizer minted no contact — the same locus at
both ends of the lineage.

**One locus, not two.** The two arms then look like opposite defects — P0017 is
`reversed = true` with a loop winding CCW in the true θ frame, P0018
`reversed = false` with one winding CW — but that is the single statement "the
loop's measured winding disagrees with its surface sense" seen through the
mirror `sense`. The `(θ, h)` chart's standard orientation has
`∂S/∂θ × ∂S/∂h = R·r̂` (outward), so `reversed = false` ⇒ the material loop
must measure positive; the mirrored frame is the `reversed` case. The
convention is right. What was wrong is the MEASURE.

### The measure — chart CHORDS where the paper's domain is bounded by CURVES

Both arms push ONE chart point per half-edge (`us.push(u_cur); hs.push(hp)`)
and shoelace them: every boundary edge is implicitly a straight chart segment.
Four of the six `Curve` variants a boolean-output patch can carry have chart
images that are not straight, and the bulge is unbounded relative to the
patch's own width.

P0018's `FaceId(27)` is the proof. Its eight chart vertices:

| θ | h |
|---|---|
| 0 | 147.874 |
| 0.859 | 147.874 |
| 0.830 | 147.293 |
| 0.744 | 145.883 |
| 0.587 | 144.296 |
| 0.429 | 143.791 |
| 0.212 | 144.761 |
| 0.029 | 147.293 |

One `EllipseArc` from the first to the second, then seven `LineSegment`
chords back. The chord shoelace is −4.575297817481767. But that ellipse is the
oblique section of the radius-89 cylinder by a plane through
`(114.02162587571001, 130, 88)` with normal
`(0.3732147969789698, −0.9277449624309184, 0)`, and its chart image is exactly

```
h(θ) = 349.0216 − 221.2497 · cos(θ − 0.42957)
```

which reaches **127.77 at θ = 0.4296** — twenty chart units below BOTH of its
own endpoints, and sixteen below the lowest point of the return polyline. The
arc is the region's LOWER boundary traversed left-to-right, the polyline its
UPPER boundary right-to-left: counter-clockwise, material, positive. The chord
replaced a 20-unit dip with a flat lid and inverted the sign.

The planar arm of the same crate never had this gap —
`geom::planar_loop_signed_area` takes the ring points AND the curves and adds
each arc's exact circular-segment area, which is why "a ring winds CW about
the face normal: exact area < 0" is exact there. The developable arms were the
crate's only orientation rule measured on chords. Paper side: §4.1 triangulates
a trimmed surface's PARAMETRIC DOMAIN, and that domain is bounded by the images
of its boundary curves; nothing licenses the chord. Deviation **N71**.

### The fix — one shared rule, the canonical chart polygon, both arms

`developable_chart_edge_samples` (`crates/kernel-v2/src/validate/faces.rs`,
shared by the cylinder and cone arms) returns one boundary edge's interior
chart points in walk order. It takes the caller's own `u_p`, `theta_p` and
`delta` and never re-derives them, so the net-winding analysis, the integrality
check and the wrap counts are byte-identical; `mean_h` still averages loop
VERTICES only, so the band and apex-cap rules do not move either. The samples
come from the SAME per-kind samplers `tessellate/developable.rs` pass 1 uses
(`arc_interior_samples_frac`, `ellipse_interior_samples`,
`hyperbola_interior_samples`, `surface_pair_edge_samples`) at the canonical
chord density `tessellate::RENDER_CHORD_TOLERANCE_REL` — so the winding is read
off the very polygon the render CDT triangulates (crate hard rule 5, one
engine). A `LineSegment` contributes nothing: a chord is a straight chart
segment in the tessellator (`PatchEdgeKind::Chord`) and here alike.

This is not exact the way the planar arm is: a quartic `SurfacePair` chart
image has no closed form. The conic arms do — `h(θ) = C − A·cos(θ − φ)` on a
cylinder, `τ(θ) = D/(n·â + tanα·B·cos(θ − φ))` on a cone, both exactly
integrable — and promoting those two to exact bulge areas is recorded as the
open refinement in N71, not done here.

### What moved

| case | before | after |
|---|---|---|
| P0018 `FaceId(27)` area2 | −4.575297817481767 | **+18.30465761273355** |
| P0017 `FaceId(28)` area2 | −6.722980363191853e-7 | **+7.175427296555491e-8** |
| P0018 verdict | `ERROR … "bounded cylinder patch must have exactly one material-CCW loop"` | `SUPPORTED_CORRECT (3.6s) — all checks passed` |
| P0017 verdict | `ERROR … "bounded cone patch must have exactly one material-CCW loop"` | `ERROR (0.5s) … TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT (degenerate/self-intersecting)" }` |

P0017's new wall is an **unmasked latent**, not a regression: validation used
to STOP before the render tessellator ever saw that face, and the sliver whose
canonical chart area is 7.175e-8 is exactly what the CDT declines. Its own
×1e3 scale judgement had ALREADY read a CDT ring reject — the scale-dependence
the promotion flagged was pointing at this all along, and the class is now the
same at its own scale. It belongs to N68's family (P0013) and is its own
session.

The cut's nine other cone-band remnants in P0017 (`FaceId(22..27, 29)`) and the
ten bands of the first boolean were all positive under BOTH measures. The
defect is specific to the sliver — which is how a 310-CORRECT corpus carried it
unseen.

### Meta adjudicated, `derived_meta` cleared (P0018)

The exact-membership lattice (`assay_exact_membership one_case_ladder`,
`EXACT_CELLS=128,256,512,1024 EXACT_PHASE=0.5,0.25`) is stable and resolves
something the ERROR never let anyone see: the 7-vertex non-convex cut **severs
the body**. `components=2` at every rung, the small piece ≈ 4.4e3 at all four
resolutions (268 / 2004 / 15744 / 124866 cells — not sub-cell, ~50 cells
across), so the result is ONE body with TWO shells and χ = **4**, not the
authored 2.

The kernel keeps BOTH: welding `target/topo_sidecar/P0018/kernel.obj` by exact
coordinate gives 2 components with divergence-theorem volumes
**6.730121e6** and **4.297951e3**, sum 6.734419e6 — and the small one matches
the lattice's speck (4.37–4.49e3) directly. So the 0.065 % piece is not
dropped; the whole gap to the exact total is the inscribed-mesh chord deficit.

Pinned: `euler_target` 2 → **4**, `expected_shell_count: 2`,
`expected_solid_count: 1`, `expected_volume` = the 1024-cell two-phase mean
**6.738844e6** (phase 0.5: 6.735358e6, phase 0.25: 6.742330e6; the 512 rung
reads 6.731887e6 / 6.725275e6) with `expected_volume_tol_rel` **3e-3**. The
runner reads 6.734419240e6 — rel **−6.57e-4**, which is the chord deficit on
its radius-89 and radius-100 cylinders (~1.3e-3 of their own volume at the
canonical 1e-3 tolerance), not a missing piece.

### Pins (mutation-checked)

The corpus pair carries the rule end to end, both in
`smoke_corpus_boundary_categories`: `("P0018", Category::SupportedCorrect)`
and `("P0017", Category::Error)` on its new wall. Three independent mutations
of P0018, verbatim:

```
expected_solid_count 1 → 99   ⇒ P0018: SUPPORTED_WRONG (2.5s) — solid count: 1 bodies (meta expects 99)
tol_rel 3e-3 → 1e-9           ⇒ P0018: SUPPORTED_WRONG (3.6s) — expected_volume: 6.734419240e6 vs expected 6.738844000e6 (rel tol 1.0e-9)
euler_target 4 → 2            ⇒ P0018: SUPPORTED_WRONG (4.6s) — mesh_euler_characteristic: V(3731) - E(11150) + F(7423) = 4 (expected 2 for 2 shell(s))
```

And the two arms get one end-to-end test each,
`crates/test-harness/tests/n71_developable_chart_winding.rs`, RED→GREEN and
mutation-checked together: neutering `developable_chart_edge_samples` to
return an empty vector (the pre-N71 chord measure) makes BOTH fail with the
verbatim walls —

```
test p0018_cylinder_patch_sliver_is_material ... FAILED
test p0017_cone_patch_sliver_is_material ... FAILED
  … CurvedGeometryMismatch { face: FaceId(27), reason: "bounded cylinder patch must have exactly one material-CCW loop" }
  … CurvedGeometryMismatch { face: FaceId(28), reason: "bounded cone patch must have exactly one material-CCW loop" }
```

— and both pass with it in place. The cone arm needs this pin because P0017
stays an ERROR row either way: its CATEGORY cannot detect a cone-arm revert,
only its error TEXT can.

### Sharers re-judged — 71 cases, zero category moves

`single_case` at `ASSAY_CASE_TIMEOUT_SECS=900`, reconciled against the
committed `results.json`: the previous customer of this exact error text
(R0091 — the case P0012's reverted multi-target union measurement had flipped
into it), the KV14 strip-seam customers (R0063, P0006), the §4.5.1 corridor
customers (R0003, R0004, R0032, R0049, R0070-adjacent R0038/R0100), every open
P-series ERROR row (P0013, P0016, P0019, P0020, P0021 — all still ERROR, all
still their own text) and the whole cone/cylinder-patch-heavy C- and R-series
(R0002/5/9/11/18/19/20/25/26/27/34/44/45/46/47/50/51/53/54/57/59/60/62/63/65/
69/71/74/77/80/81/87/91/93/94/96/99/100, C0059–C0070, C0104, C0105, F0073–
F0075, P0005/6/8/9/13/15/16/19/20/21/22). **Zero moves.** The single
difference against the snapshot is `P0015 ERROR → SUPPORTED_CORRECT`, which is
this morning's own merge (the snapshot is equally stale for it). The string
`material-CCW` appears in NONE of the 71 verdicts.

Cost: the heaviest re-runs (R0019 429.7 s, R0081 299.0 s, R0054 236.9 s,
R0005 124.9 s, R0003 89.6 s, R0032 87.1 s) sit inside the session-to-session
load spread for those cases, so the validator's added per-patch sampling has
no measurable cost at corpus scale. `smoke_corpus_boundary_categories` passes
in 390.0 s with both rows re-pinned; `cargo test -p kernel-v2 --release` is
green across 40 test binaries; clippy `--all-targets -p kernel-v2
-p test-harness -- -D warnings` and `cargo fmt --check` are clean.
**The corpus was NOT re-measured** (another assay held the box), so the
committed `results.json` is stale for P0018.

## 2026-10-03 (night, later) — the §4.3.3 guard-ON corpus run was TAKEN and REFUSED the flip; the refusal is the guard's APPLICATION, not its derivation: a per-site density demand was collapsed into one body-wide rim-N floor forced on BOTH operands. The demand is now spent LOCALLY — the demanding face's own rim closure, over the at-risk arc span. **Corpus not re-measured this session**; the canonical score stands at the 2026-10-03 (night) **314C / 0W / 16E / 4EE / 0T + 0 UNSUPPORTED over 334 cases**

**The measurement the previous session asked for** (release, 8 jobs, 900 s;
wall 1489.4 s), verbatim: **312C / 0W / 15E / 4EE / 3T**. P0013 and P0015 read
CORRECT, and then:

* **R0085 REGRESSED CORRECT → ERROR** — `ERROR (515.9s) — 1 auto-union
  failure(s): Revolve 3: Auto-union failed: … kernel-v2 boolean_union failed:
  TessellationFailed { face: FaceId(1761), reason: "ring rejected by CDT
  (degenerate/self-intersecting)" }. Body created as standalone.`
* **R0003 / R0054 / R0081 TIMED OUT at 900 s CPU** — all three CORRECT in
  ≤ 385 s with the guard off.

So the flip was refused on corpus evidence a second time (its 2026-08-27
broad form was refused the first).

### The anchor: one root cause, not three

`YANG_433_GUARD=1 YANG_433_GRAZE_PROBE=1 YANG_SPLIT_PROBE=1
YANG_FACE_CENSUS=1`, release `single_case`:

| case | clusters that fire | distinct faces | max demand, and where | operand triangles natural → boosted |
|---|---|---|---|---|
| P0013 | 14 | **1** (face 2, the boss cylinder) | 152 — `g = 9.280774694829519e-6`, `g/r = 4.2912e-4` | 52 → 604 (N = 152) |
| R0003 | **620** | **286** | 1438, face 415 (cone) — `g = 9.500940338353914e-4`, `g/r = 4.7744e-6` | 42 836 → **464 516** (10.8×) |
| R0054 | **590** | **321** | 946, face 23 — `g = 5.996420817348525e-4`, `g/r = 1.1043e-5` | 87 244 → **587 324** (6.7×) |
| R0081 | **121 085** | **559** | 1002, face 579 — `g = 1.6626112637706508e-6` | 98 780 → **673 844** (6.8×) |
| R0085 | 1 | 1 | 559, `natural=(14,13)` | 7 328 → 9 312, **and the innocent partner 124 → 2 732 (22×)** |

Hypotheses (b) "R0085's knife-edge chain decimation" and (c) "the gear facet
fan in Stage 2" are **not independent causes** — (c) is the symptom of the one
cause and (b) is the same cause on a different victim:

* **The demand is a MAX over hundreds of independent sites, forced on every
  rim of BOTH operands.** `edge_graze_min_rim_segments` returned one `usize`
  that `boolean_once` folded into the global `req` and spent through
  `rebuilt_with_min_rim_segments`. In a gear every tooth corner of one operand
  is "buried under the flank" of a few hundred cone faces of the other, so the
  scan fires 620 / 590 / 121 085 times and the single largest demand is paid
  by the whole model. Yang §4.5.2 refines "the mesh resolution of the
  parametric surfaces associated with the **erroneous regions**"
  (`refs/text/yang2025_hybrid_boolean.txt:665-670`) — the region, not the
  model.
* **R0085's regression is that same spend on an operand the demand was never
  about**: `[stage1-nseg] n_seg=559 min_n_seg=Some(559) max_r=1.0481976311549068`
  and `… max_r=3.8637594814222456` — a 22× refinement of a 124-triangle body,
  after which the union dies in the render CDT.

### The local form (landed)

`edge_graze_sites` enumerates the clusters; `edge_graze_local_rim_overrides`
spends each demand as extra RIM SAMPLES where it was derived. Three nested
localizations, each measured:

1. **To the face owner** — the demand keeps the FACE's inscribed mesh clear of
   the wedge; the operand that merely owns the corner is rebuilt for nothing.
2. **To the face's own rim closure** (`coaxial_rim_closure`) — a rim sample
   changes that rim's ring length and every incident band pairs its two rings
   POSITIONALLY (`tessellate_band_azimuth_merge` refuses unequal rings), so
   the unit is the transitive closure of "faces sharing a full-circle rim",
   and it must be coaxial or the site fails closed. **Measured: P0013's
   closure is `2/2` rims — exactly the boss's own band. Every firing face in
   R0003 / R0054 / R0081 / R0085 has closure `0/0`: those gear-revolve bands
   are bounded by ARCS and the body owns no full-circle rim at all**, so the
   rim-N vocabulary has no local form there and the site derives NOTHING. A
   body-wide boost was the only thing it could ever have spent, and spending
   it is exactly what cost those cases their verdict; their loud downstream
   STOPs stay their tripwire.
3. **To the at-risk arc span** — `segment_risk_intervals` +
   `segment_azimuth_interval`, both exact and both resting on structure, not
   sampling: clearance along a segment is CONCAVE for a cylinder
   (`radius − ρ(t)`) and a cone (`(h(t)·tanα − ρ(t))·cos α`) because `ρ` is
   the norm of an affine function of `t`, so the at-risk set is the complement
   of one interval — at most the segment's two ends, never scattered; and
   azimuth is strictly monotone along the segment (`dθ/dt` has the sign of the
   constant `q0 × dq`), so the arc is exactly the endpoints' arc. **P0013:
   `sweep = 1.0127e-1 rad`, `k_samples = 3`.**

No band is widened. A chord running from the last natural sample into the span
terminates AT the span boundary, so its deviation peaks strictly outside the
span, where the clearance is ≥ the face's natural sagitta ≥ that deviation;
inside the span consecutive samples are `2π/n` apart, so the sagitta is the
`g/2` the site derived. Fail-closed edges: an unboundable span, a demand the
natural density already meets, a closure with no full rim or a non-coaxial
one, and a site needing more than `LOCAL_REFINE_MAX_SAMPLES = 4096` samples
all derive nothing.

### Verdicts, guard-ON local form vs guard-OFF

Both columns measured in the SAME session on the same box load (the ledger's
earlier guard-off figures were taken under a different one), release
`single_case`, `ASSAY_CASE_TIMEOUT_SECS=900`:

| case | guard-ON, LOCAL | guard-ON, GLOBAL (the refused form) | guard-OFF | ratio |
|---|---|---|---|---|
| P0013 | `P0013: SUPPORTED_CORRECT (0.9s) — all checks passed`, `[edge-graze-guard] LOCAL rims_a=2 pts_a=12 rims_b=0 pts_b=0` | SUPPORTED_CORRECT (1.6 s) | ERROR (CDT reject, FaceId(19)) | — |
| R0003 | `R0003: SUPPORTED_CORRECT (95.3s) — all checks passed` (operands byte-identical, census 42 836) | TIMEOUT 900 s CPU | `R0003: SUPPORTED_CORRECT (115.6s) — all checks passed` | 0.82× |
| R0054 | `R0054: SUPPORTED_CORRECT (219.2s) — all checks passed` | TIMEOUT 900 s CPU | `R0054: SUPPORTED_CORRECT (262.7s) — all checks passed` | 0.83× |
| R0081 | `R0081: SUPPORTED_CORRECT (348.3s) — all checks passed` | TIMEOUT 900 s CPU | `R0081: SUPPORTED_CORRECT (384.3s) — all checks passed` | 0.91× |
| R0085 | `R0085: SUPPORTED_CORRECT (762.8s) — all checks passed` | `ERROR (515.9s)`, FaceId(1761) | `R0085: SUPPORTED_CORRECT (749.0s) — all checks passed` | 1.02× |

All four regressions are closed and every one is inside 1.5× its guard-off
CPU — the three gear cases are FASTER guard-on than guard-off (their operands
are byte-identical and the scan's own cost is under the run-to-run spread).

**Pins.** `yang-rs` `edge_graze_tests` (11, four new):
`risk_span_is_a_tip_fraction_not_the_whole_edge`,
`risk_span_is_empty_when_no_chord_can_reach_the_land`,
`azimuth_interval_is_exact_and_endpoint_order_free`,
`coaxial_rim_closure_is_the_band_and_refuses_a_skew_rim`; the three P1 pins and
the four R0100 cone pins are unmoved. `cargo test -p yang-rs --release --lib`
1049 passed, `kernel-v2` `loop_conformity` 6 passed, and the end-to-end
`test-harness/tests/p0013_tip_land_conformity.rs` green unchanged.

### The sharer set re-judged with the guard ON and the LOCAL form — zero moves

The same thirteen cases the P0014 session listed (every §4.5.1 corridor
customer, every case in the boundary-point certificate's fire inventory, the
§4.5.2 ladder's own customers and the sentinel-STOP case), plus R0054 / R0081
and the P-series rows, each `YANG_433_GUARD=1` release `single_case` at 900 s:

| case | guard-ON, local form | reference |
|---|---|---|
| R0003 | SUPPORTED_CORRECT 95.3 s | CORRECT (115.6 s guard-off, same session) |
| R0004 | SUPPORTED_CORRECT 5.3 s | CORRECT |
| R0011 | SUPPORTED_CORRECT 2.7 s | CORRECT |
| R0019 | SUPPORTED_CORRECT 388.8 s | CORRECT |
| R0032 | SUPPORTED_CORRECT 93.4 s | CORRECT |
| R0038 | SUPPORTED_CORRECT 1.7 s | CORRECT |
| R0044 | SUPPORTED_CORRECT 394.6 s | CORRECT |
| R0049 | SUPPORTED_CORRECT 5.2 s | CORRECT |
| R0050 | SUPPORTED_CORRECT 24.2 s | CORRECT |
| R0054 | SUPPORTED_CORRECT 219.2 s | CORRECT (262.7 s guard-off, same session) |
| R0070 | SUPPORTED_CORRECT 43.4 s | CORRECT |
| R0074 | SUPPORTED_CORRECT 12.4 s | CORRECT |
| R0081 | SUPPORTED_CORRECT 348.3 s | CORRECT (384.3 s guard-off, same session) |
| R0085 | SUPPORTED_CORRECT 654.3 s | CORRECT (749.0 s guard-off, same session) |
| C0065 | SUPPORTED_CORRECT 2.6 s | CORRECT |
| P0013 | **SUPPORTED_CORRECT 0.9 s** | ERROR guard-off — **the conversion** |
| P0015 | SUPPORTED_CORRECT 17.4 s | CORRECT |
| P0014 | ERROR 27.9 s — `LocalRefinementRequired`, vertex 4294967295 | its own ledgered wall, detail identical |
| P0016 | ERROR 0.2 s — `AmbiguousCurve { candidates: 0, matched: 0 }` on edge (6, 13) | its own ledgered wall, detail identical |

Seventeen CORRECT, two unchanged loud walls, **zero moves and one
conversion**. R0085's row is the re-run on the FINAL binary (the
post-refactor one), so no verdict here rests on an intermediate build.

**READY TO FLIP — but it needs a full-corpus run, and this session did not
take one.** The local form is proven on P0013, on the four cases the global
form broke, and on the thirteen sharers; the other ~317 cases are unmeasured
against it. The flip is the orchestrator's call: run guard-off first (it must
come back byte-identical — with the gate closed the overrides are empty before
any work is done and the guard no longer appears in `boolean_once`'s `req`
fold), then guard-on.

**Still open: P3, the flip itself.** The guard remains `YANG_433_GUARD`-gated
off. What the local form has NOT yet been measured against is the other 329
corpus cases — this session re-judged only P0013 and the sharer set. The flip
needs its own full-corpus run, guard-off (byte-identical by construction: with
the gate closed `edge_graze_local_rim_overrides` returns empty maps and the
`req` fold no longer carries the guard at all) then guard-on.
## 2026-10-03 (night) — **P0014 CONVERTED**: the Stage-2 arrangement minted an LPI PENCIL at a gear tessellation vertex 2 ULP off the boss plane, and no existing weld could see it — the producer now records the generator incidence and the I6 weld fuses the pencil inside its own band — **corpus not re-measured this session**

`ASSAY_CASE=P0014 … single_case --release`: **ERROR 28.4 s →
SUPPORTED_CORRECT 7.9 s**, oracles adjudicated and `derived_meta` cleared.
Spec: `specs/yang_p0014_arrangement_lpi_pencil_weld.md`.

### The producer anchor — one layer above the evening's twin (written before any code changed)

The evening anchor stopped at *"a 2.73e-13 un-relocated ARRANGEMENT twin pair,
owner = the producer-side weld"*. `CHERCHI_VERT_PROVENANCE=1e-12` names the
producer and the mechanism exactly, verbatim:

```
CHERCHI_VERT_PROVENANCE pair out(143,145) d=2.730e-13 d_exact=2.822e-13 @(-650.066898747,251.102507487,94.659033900)
CHERCHI_VERT_PROVENANCE   out 143 soup 10217: LPI line[B#8119→B#8153] plane[A#1,A#0,A#7] sin_inc=2.552e-1
CHERCHI_VERT_PROVENANCE   out 145 soup 10219: LPI line[B#8187→B#8153] plane[A#1,A#0,A#7] sin_inc=6.220e-2
out 146 soup 10220: LPI line[B#8153→B#8188] plane[A#1,A#0,A#7] sin_inc=9.152e-2
out 147 soup 10221: LPI line[B#8153→B#8154] plane[A#1,A#0,A#7] sin_inc=9.615e-1
out 148 soup 10222: LPI line[B#8153→B#8120] plane[A#1,A#0,A#7] sin_inc=2.868e-1
out 8296 soup  8163: EXPLICIT B#8153
```

**Stage 2 (`cherchi-rs`, the native arrangement) is the producer, and it is
RIGHT.** A single Stage-1 tessellation vertex on the gear's cone flank
(`B#8153`) lies on the boss plane `[A#1,A#0,A#7]` to within ~2.7e-13 at
coordinate scale 651 — relative 4.2e-16, ≈ 2 ULP — but not exactly. The exact
arrangement therefore mints **one LPI per incident mesh edge**, each on its own
edge, plus the operand vertex itself: six output vertices for one geometric
point. All four sub-floor twins in that mesh have the identical signature (one
shared line endpoint, one pierced plane triple): `B#7501` / `A#2,A#6,A#5` (out
114,116,119 + explicit 7644), `B#7530` / `A#2,A#6,A#5` (121,122,130 + 7673),
`B#8153` / `A#1,A#0,A#7` (143,145,146,147,148 + 8296).

**Not a port divergence, so no sidecar arrangement diff is owed.** Every
pair's EXACT separation is non-zero (`d_exact` 2.822e-13, 2.002e-13, …,
7.410e-15 — rationals from the soup's own `VertexCoords`, the probe's
documented discriminator: `d_exact = 0` is a dedup gap, `> 0` is a true twin).
A reference arrangement that de-duplicates *exactly* coincident implicit
points cannot fuse exactly-distinct points, so the C++ reference emits the
same multiplicity; the cherchi-rs port is faithful here and the remedy belongs
at the boundary, not inside the arrangement. (The topology sidecar was not
needed for the lattice either — see the adjudication below.)

**Why all three existing welds skipped it, each by design:** the I6 weld takes
the BIT-EXACT path for curved operands (it did fuse the two members that round
identically — `out(143,148) d=0.000e0`, `out(147,8296) d=0.000e0` — and KV15's
per-vertex near-weld requires every incident triangle to be planar, which a
gear-cone-incident vertex is not); (3c) §4.4.1(b)'s degeneracy DETECTOR is the
triangle AREA, and the twin triangle is a needle (`area_d=2.489e-11` ≥
`floor² = 1e-12`); (3b′)'s N47 weld is `moved`×`moved` only and both twins are
`moved=false`. The (3b′) comment had already named this population and its
owner: *"un-relocated arrangement verts needing the Stage-0 fix"* (R0012 /
R0098 precedent).

### The fix — exact provenance at the producer, the band unchanged

`cherchi-rs` records `LabeledArrangement::lpi_through_vertex`: ascending,
deduplicated `(lpi_vertex, explicit_vertex)` pairs, one per emitted LPI whose
generating LINE ends at an emitted explicit vertex. Bit-exact on the scaled
soup coordinates, **no tolerance** — the per-VERTEX analog of the per-TRIANGLE
`source` and the per-EDGE `intersection_edges`, with the same "empty from a
producer that does not track it" contract (the sidecar oracle and every
hand-built fixture pass `Vec::new()`, so their behaviour is byte-identical).
`yang-rs`'s `boolean()` step (2b) then welds each recorded pair that is inside
the **unchanged** per-pair KV10 band `TAU_WORK·(1+max|coord|)`, survivor = the
explicit operand vertex's root.

That exact membership is what makes it safe where the blanket near-weld is
not: the near-coincidences KV10 deliberately preserves for curved operands
(cyl × cyl ruling-line / tangency junctions, "one copy per incident surface's
chord ring") are generated by DIFFERENT surfaces and never stand in the
relation "this LPI's own generating line ends at that vertex". It is also not
the reverted hazard — the M8 holed-disc increment-3 revert (R0091, Euler → −4)
was an ABSOLUTE `MIN_FEATURE_SIZE` criterion applied globally in Stage 4;
this is scale-relative, provenance-gated, and at the producer, which is that
revert's own recorded exit condition ("a twin merge must be scale-aware or
live at Stage-0").

Nine welds fire on P0014, exactly the four clusters the provenance probe
named (`YANG_PENCIL_WELD_PROBE=1`, verbatim):

```
[pencil-weld] lpi=114 explicit=7644 d=5.859e-14 band=6.316e-10 root 114 -> 7644
[pencil-weld] lpi=143 explicit=8296 d=6.355e-14 band=6.511e-10 root 143 -> 147
[pencil-weld] lpi=145 explicit=8296 d=2.530e-13 band=6.511e-10 root 145 -> 147
```

### Meta adjudicated, `derived_meta` cleared

Exact-membership lattice (`ASSAY_CASE=P0014 EXACT_CELLS=192,256,384,512
EXACT_PHASE=0.5,0.27 … one_case_ladder`): `boundary_chi = 2`,
`components = 1`, `bodies = 1` on **all eight rungs** — stable, so
`euler_target 2` and `expected_solid_count 1` stand with no sidecar needed.
The volume does NOT converge tightly (the gear's thin teeth): the eight rungs
read 2.674841e8 … 2.719138e8, and the two finest (512 cells) read 2.682918e8
and 2.719138e8 ⇒ **`expected_volume` 2.701028e8 with `tol_rel` 7e-3**, the
finest-rung half-spread (6.71e-3 measured) rounded up — the P0003/P0015 3e-3
would have been tighter than the oracle's own resolution here. The kernel
reads **2.702750856e8**, rel **+6.38e-4** — an eighth of the oracle's
uncertainty.

### Pins

`crates/cherchi-rs/src/labeling/native.rs`:
`lpi_pencil_through_a_near_plane_vertex_is_recorded` (a tetrahedron apex 2 ULP
below a box's top plane: all three apex edges' LPIs recorded against the
apex's own output vertex, each a sub-1e-12 twin of it, AND far pairs recorded
too — the record carries no tolerance) and
`a_generic_transversal_pair_records_no_sub_band_pencil` (two transversal
boxes: every recorded pair is OUTSIDE the band, so the consumer welds
nothing). `crates/yang-rs/src/tests_unit/p0014_lpi_pencil_weld.rs`: the
measured twin's separation/band/ULP-order, the in-band weld's survivor rule
(the explicit vertex is deliberately the HIGHEST index, as in P0014's own
cluster), an out-of-band pierce left alone, the empty record as a no-op, and
the weld array's flatness through the one chain shape that can arise.
Mutation-checked: removing the band check reddens the out-of-band pin; a
min-index survivor reddens two; dropping the re-flatten reddens the chain pin;
band-gating the cherchi record reddens the pencil pin.

### Sharers re-judged — 27 cases, ALL unchanged SUPPORTED_CORRECT, zero moves

No corpus run (another held the box). The blast radius is "any operand pair
with an in-band LPI pencil", so the set is the task's named gear/§4.5.1
customers PLUS every ledger row whose text mentions a twin, a weld, KV10/KV15
or the I6 guard (release `single_case`, `ASSAY_CASE_TIMEOUT_SECS=900`, 4 at a
time):

| case | s | case | s | case | s |
|---|---|---|---|---|---|
| R0085 | 818.4 | R0003 | 97.3 | R0074 | 13.1 |
| F0072 | 756.2 | F0082 | 55.6 | R0098 | 13.3 |
| R0044 | 536.0 | F0064 | 51.6 | R0004 | 6.3 |
| R0019 | 487.6 | R0070 | 41.6 | R0049 | 4.8 |
| F0085 | 455.7 | R0025 | 26.2 | F0060 | 4.6 |
| R0081 | 347.8 | R0050 | 18.8 | R0095 | 3.0 |
| R0053 | 342.2 | R0012 | 18.6 | C0065 | 2.8 |
| R0032 | 113.7 | | | R0011 | 2.3 |
| | | | | R0100 | 1.6 |
| | | | | R0017 | 1.3 |
| | | | | R0038 | 1.1 |
| | | | | R0099 | 0.8 |

Every row reads `SUPPORTED_CORRECT — all checks passed`. CPU times run above
their historical figures across the board (R0085 818.4 s vs 608.7 s on
2026-10-03 evening, R0003 97.3 s vs 78.7 s, R0032 113.7 s vs 82.6 s) because
the box was at load ≈ 34–44 on 24 cores; the per-case budget is CPU-time-based
so the VERDICTS are load-insensitive, and none came near the 900 s budget.

`smoke_corpus_boundary_categories` passes with P0014 newly pinned
(`test result: ok. 1 passed`, 460.70 s release).

### Open, recorded rather than changed

- **The §4.5.2 ladder's inertness on this operand pair** (`b 15116 -> 15116`
  triangles at BOTH rungs, measured in the evening anchor) is real and
  unexplained: either a legitimate per-face segment FLOOR on a 10-tooth gear
  or a chord-bound plumbing gap in `retessellated_at_current_d_eps`. It moved
  zero cases for P0014 either way and is NOT touched here.
- **TPI pencils.** The same degeneracy is possible for a three-plane
  intersection point near an operand vertex. No corpus case exhibits it (every
  sub-band pair in P0014's mesh is an LPI), so the record covers LPI only; a
  TPI pencil would surface as the same loud `degenerate_no_longedge` STOP with
  `CHERCHI_VERT_PROVENANCE` printing `TPI`.
- **The §4.4.1(a) `t ≈ 0 | 1` refusal.** P0014's unzip split at `t ≈ 1` (the
  off-vertex coincided with the long edge's endpoint), which Fig-11(b)/(c)
  says to MERGE instead. With the pencil welded at the producer no corpus case
  reaches that arm, so it is left as the loud STOP it is rather than being
  given a merge path with zero customers.

## 2026-10-03 (evening) — the Stage-4 relocation family, seed 2: **P0015 CONVERTED** (the §4.5.2 under-resolution certificate vetoed its own ladder — a demand past the ceiling was read as a PROOF of futility and ran ZERO rungs; the op converges at `d_ε/32`), **P0014 ANCHORED and still ERROR** (a different locus: a sub-ULP ARRANGEMENT twin pair the §4.4.1(a) unzip cannot act on) — **corpus not re-measured this session**

Two seed-2 ERROR rows, same error-text FAMILY (`Stage-4 relocation region
around vertex # is invalid`), **two different loci**. Both anchored against
their un-minimized lineage first.

### P0015 — anchor (written before any code changed)

`ASSAY_CASE=P0015 … single_case --release`, verbatim before the fix:

```
[451-transit] fires=[(149, 150), (1278, 150), (1280, 152), (1282, 154)] verts=1448
[451-transit] REFUSE (verts=1448): site v149: NoRealCandidate — the standing §4-I9 STOP applies
[451-transit] fires=[(155, 156), (1280, 156)] verts=1446
[451-transit] REFUSE (verts=1446): assembly declines: 1 — the standing §4-I9 STOP applies
P0015: ERROR (5.8s) — … BooleanFailed("yang-rs: Stage-4 relocation region around vertex 149 is invalid: RelocationCrossedCarrierVertex")
```

The vertex id moved 85 → 149 since promotion (it moves with the mesh); the
un-minimized lineage (`PROSPECT_CANDIDATE=target/prospect/seed-2/candidates/X00000002-00054`)
still reproduced the promoted text at **v85**, so the minimizer minted
nothing.

**Site (`YANG_S4_CARRIER_DOMAIN=census`): the §4.5.1 corner-crosser anatomy,
verbatim, on a 27-tooth gear facet FAN — six fires, one far surface.** The
traveller rides A's model edge `A:6 ∩ A:157` chasing the revolve-cut's single
lateral face `B:2`, and its exact triple lands past the still corner
q = `A:6 ∩ A:157 ∩ A:158`:

| fire | q | travel | overrun | far | next | shared | `d_far(q)` | plan |
|---|---|---|---|---|---|---|---|---|
| v149 | v150 | 2.7249e-2 | 2.2774e-2 | B:2 | A:158 | A:6, A:157 | 5.512022e-3 | DECLINE `NoRealCandidate` |
| v1278 | v150 | 7.8377e-3 | 6.3804e-3 | B:2 | A:6 | A:157, A:158 | 5.512022e-3 | DECLINE `NoRealCandidate` |
| v1280 | v152 | 8.2030e-3 | 3.8301e-3 | B:2 | A:6 | A:158, A:159 | 3.309429e-3 | DECLINE `NoRealCandidate` |
| v1282 | v154 | 8.5919e-3 | 6.6204e-4 | B:2 | — | — | 5.721696e-4 | `Transit { cand: 1 }` |
| v155 | v156 | 8.3965e-3 | 2.0287e-3 | B:2 | — | — | 5.721696e-4 | `Transit { cand: 0 }` |
| v1280 | v156 | 2.7962e-3 | 6.6204e-4 | B:2 | — | — | 5.721696e-4 | `Transit { cand: 1 }` |

At v149 BOTH corrected triples CONVERGE in-hull (`next_hull=Some(true)`) and
both are refused as not REAL by the corner-incident-edge rule: `{B:2, A:6,
A:158}` hosts on edge 275 at `q_end = 1.81e-2` (`not-corner-incident`), and
`{B:2, A:157, A:158}` sits exactly on edge 2143's line (`off_line = 1.226e-15`)
at `t = 1.0120` — 6.3804e-3 PAST the corner, outside the segment
(`on-line-past-end`). That is R0085 §8.1's WALKING CHAIN: each phantom
overshoots its own corner by one facet, so the corrected junction is one
corner further along than the single-hop corridor can route. The corridor
family remains open for those three sites.

**The certificate, and the bug it caused.** `B:2`'s Stage-1 chord band is
`d_eps_far = 9.118876e-2`; the TIGHTEST crossed corner clears it by
`5.721696e-4`, so `under_resolution_ratio` — a max over every fire — reports
**159.3736669947812**. That is past `REFINE_452_MAX_FACTOR = 64`, and
`refine_452_rounds_for` read a demand past the ceiling as a proof that no
affordable rung resolves the corner:

```
[refine] op=Subtract natural=Err(Stage4RegionInvalid { vertex: 149, reason: RelocationCrossedCarrierVertex, under_resolution: Some(159.3736669947812) }) broken=true graze=Some(57)
[s452] op=Subtract trigger v149 RelocationCrossedCarrierVertex adopt=true under_resolution=Some(159.3736669947812) rungs=[]
[s452]   BUDGET EXHAUSTED: no rung converged — the Stage-4 STOP stands
```

**The proof is false, measured** (`YANG_452_ROUNDS=2,4,8,16,32,64
YANG_452_PROBE=1`, release). `d_far(q)` is a property of the corner and does
not move under refinement, so the re-measured demand is exactly `demand / f`
at every rung — and the op CONVERGED at `d_ε/32` while the certificate still
called it 9.96× under-resolved:

| rung | B tris | re-measured demand |
|---|---|---|
| natural | 126 | 159.3736669947812 |
| d_ε/2 | 166 | 79.6868334973906 |
| d_ε/4 | 236 | 39.8434167486953 |
| d_ε/8 | 316 | 19.92170837434765 |
| d_ε/16 | 446 | 9.960854187173824 |
| **d_ε/32** | **626** | **Ok tris=5310 unpaired=0 improper=0** |

So the certificate is SUFFICIENT ("this rung places that corner"), never
NECESSARY: the three sites that set the 159 demand are exactly the three the
§4.5.1 corridor already plans as `Transit`, and the demand they set vetoed
the rungs the DECLINING sites needed. The paper's own loop is iterative and
unconditional — *"The above procedures are repeated if optimization failure
persists. The algorithm is guaranteed to terminate since the mesh
intersections converge to the spline surface intersections under
refinement"* (`refs/text/yang2025_hybrid_boolean.txt:665-670`, §4.5) — it
skips no rung on a prediction. The predictive SKIP was added as an ECONOMY
(spec `specs/yang_452_local_refinement.md` §8); the CEILING VETO turned the
economy into a wall.

**Fix** (`crates/yang-rs/src/boolean.rs`, `refine_452_full_budget`): a demand
the ceiling cannot reach narrows nothing, so the ladder runs the whole
doubling budget it can afford — `[2, 4, 8, 16, 32, 64]` — under the unchanged
Q3 guard shell (a rung is adopted only when it emits a watertight 2-manifold
body; every downstream oracle applies). Demands BELOW the ceiling keep
today's skip bit-for-bit, so the change touches only the bucket that was
previously guaranteed to error: a demand ≥ 64 ran no rung at all, the natural
`Err` stood, and the op failed. No CORRECT case can be in that bucket, and
none of the seven canonical C-series ERRORs carries a `Stage4RegionInvalid`
at all (checked in the committed `results.json`).

**Re-judged, verbatim:**

```
P0015: SUPPORTED_CORRECT (16.2s) — all checks passed
```

Its un-minimized lineage converts with it (`X00000002-00054`:
SUPPORTED_CORRECT, 1 body, χ 2, volume 8.088612e-1), and so does the
**seed 2 index 169 auto-union row** that carried the same error text and was
ledgered rather than promoted (`X00000002-00169-min`: SUPPORTED_CORRECT, 2
bodies, χ 4, volume 1.516515e-7) — that retirement row is now closed.

**Oracles adjudicated at the conversion** (`derived_meta` cleared;
`assay_exact_membership one_case_ladder`, cells 192/256/384/512 × phases
0.5/0.27): ONE body on every rung; `boundary_chi = 2` on five of the eight
rungs (`chi_solid` jitters 0…2 on 1–5-cube specks — the known
grazing-operand lattice instability), so `euler_target` 2 and
`expected_solid_count` 1 stand; the two finest rungs read volume 9.929906e-1
and 9.942010e-1, mean **9.935958e-1** pinned with `expected_volume_tol_rel`
3e-3 (the P0003 precedent). The kernel reads 9.935467e-1 — **rel −4.9e-5**.

### P0014 — anchor: a DIFFERENT locus, still ERROR

`YANG_LRR_PROBE=1`, verbatim and reproduced on every one of the four Stage-4
invocations (natural + the §4.5.4 retry + both ladder rungs):

```
YANG_LRR_ACTION simple d=142 n=143 a=140 c=141 b=139 area_d=2.489e-11 l_ac=1.918e2 height_b=2.595e-13 h_over_l=1.352e-15 area_n=1.362e4 band=1.0e-9
YANG_LRR_DEGEN_SURF tri=385 surface=Some(Cone { apex: [50.0, -3000.0, 2510.8647932634995], axis_dir: [0, 0, -1], half_angle: 0.9424777960769377 })
YANG_LRR_DEGEN tri=385 verts=[38, 139, 141] long_edge=(38,139) off=141 inc_count=4 nbr_degen=true moved_a=true moved_c=false moved_b=false
YANG_LRR_DEGEN_SURF tri=388 surface=Some(Plane { normal: [-0.9838084507032624, 0.0, 0.17922313557363745], d: -656.5063973754494 })
YANG_LRR_DEGEN tri=388 verts=[141, 139, 38] long_edge=(139,38) off=141 inc_count=4 nbr_degen=true
YANG_LRR_STOP site=degenerate_no_longedge ndeg=2
YANG_LRR_SITE loc=crates/yang-rs/src/stage4_correct.rs:14388 reason=LocalRefinementRequired v=4294967295
```

* **The site is a TRIANGLE PAIR, not a vertex** — the `u32::MAX` in the error
  is honest: the §4.4.1(a) degenerate-triangle unzip raises it, so no
  traveller is named, there is no fire list, and the STOP carries
  `under_resolution: None`. The §4.5.2 certificate cannot speak for this
  family at all, which is why P0015's fix does not touch it (re-judged after
  the fix: ERROR, 27.4 s, identical detail).
* **The two degenerates are the SAME vertex triple with opposite winding**
  ({38, 139, 141} on B:225, a gear-flank Cone; {141, 139, 38} on A:6, a
  pentagon-boss Plane), so neither the simple arm (which needs a 2-incident
  long edge and a non-degenerate neighbour) nor the mutual arm (which needs
  the two off-vertices to DIFFER — `nb == b` here) is even defined.
* **The root is a sub-ULP ARRANGEMENT twin.** `YANG_TWIN_SCAN=1`:
  `edge (139,141) len=2.730e-13 exact_j=(false,false) moved=(false,false)`
  — v139 and v141 are the same point to 2.73e-13 at coordinate scale 651
  (relative 4.2e-16, ≈ 2 ULP; `TAU_WORK` is 1e-12), so EVERY triangle using
  both is a needle. Neither is relocated and neither is a minted exact
  junction, so `weld_coincident_relocated` — the §4.3 "remove a point too
  close to another point on the same loop" merge, deliberately restricted to
  `moved`×`moved` so it never touches arrangement geometry kept for
  watertightness — skips the pair by design. Three further sub-floor twins
  sit in the same mesh: (110,112) 2.583e-13, (110,113) 5.859e-14,
  (114,115) 3.281e-13, two of them WITH an exact-junction member. This is the
  "un-relocated arrangement verts needing the Stage-0 fix" population the
  `weld_coincident_relocated` comment already names (R0012 / R0098 precedent).
* **The 4-incidence is MINTED by the loop's own single action.**
  `[nm-edge before-3d] 390 tris, 0 open edge(s), 0 over-2 edge(s)` — the mesh
  enters the loop a clean 2-manifold. The one simple action splits
  N = [140, 141, 38] at b = 139, but b is not interior to the long edge
  (140, 141) at all: it coincides with c = 141, so the half [139, 141, 38] is
  itself a zero-area needle and the mirror of the pre-existing B:225 one.
  Fig-11(a)'s precondition ("the vertex OFF the longest edge lies ON it", a
  redundant intersection point) holds on the collinearity test
  (`h/l = 1.35e-15`) but NOT on the parameter: an unzip must refuse an
  off-vertex at `t ≈ 0` or `t ≈ 1` and weld instead.
* **The §4.5.2 ladder is INERT on this operand pair**, measured: at both
  rungs `operands a 16 -> 16 tris …, b 15116 -> 15116 tris` — identical
  counts, so two full extra ops bought zero triangles and the paper's remedy
  was never actually applied. Whether that is a legitimate per-face segment
  FLOOR (10 teeth × many narrow cone bands) or a chord-bound plumbing gap in
  `retessellated_at_current_d_eps` is the first question for P0014's own
  session.

**Owner:** not the §4.5.2 ladder and not the §4.5.1 corridor — the producer.
P0014 is the first corpus customer for the sub-feature-floor arrangement-twin
weld, with the §4.4.1(a) `t ≈ 0 | 1` unzip refusal as its loud safety net.

### Sharers re-judged (no corpus run; `ASSAY_CASE_TIMEOUT_SECS=900`, release `single_case`)

Every §4.5.1 corridor customer, every case in the boundary-point
certificate's fire inventory, the §4.5.2 ladder's own customers and the
sentinel-STOP case — **thirteen cases, all unchanged SUPPORTED_CORRECT, zero
moves**:

| case | before | after |
|---|---|---|
| R0003 | CORRECT | SUPPORTED_CORRECT 78.7 s |
| R0004 | CORRECT | SUPPORTED_CORRECT 3.7 s |
| R0011 | CORRECT | SUPPORTED_CORRECT 1.9 s |
| R0032 | CORRECT | SUPPORTED_CORRECT 82.6 s |
| R0038 | CORRECT | SUPPORTED_CORRECT 1.0 s |
| R0044 | CORRECT | SUPPORTED_CORRECT 359.7 s |
| R0049 | CORRECT | SUPPORTED_CORRECT 3.8 s |
| R0050 | CORRECT | SUPPORTED_CORRECT 18.0 s |
| R0070 | CORRECT | SUPPORTED_CORRECT 39.9 s |
| R0074 | CORRECT | SUPPORTED_CORRECT 12.4 s |
| R0085 | CORRECT | SUPPORTED_CORRECT 608.7 s |
| C0065 | CORRECT | SUPPORTED_CORRECT 2.3 s |
| R0019 | CORRECT | SUPPORTED_CORRECT 311.3 s |

A first sweep at the DEFAULT 300 s budget reported `R0085: TIMEOUT (300.6s)` —
the documented spurious-timeout artifact (CLAUDE.md: the budget on this box is
≥ 900 s); re-run at 900 s it is CORRECT in 608.7 s. The remaining P-series
rows were re-judged too: P0013 (0.2 s), P0014 (27.4 s) and P0016 (0.2 s) keep
their own ledger rows' error text verbatim.

**Corpus NOT re-measured this session** (another corpus run held the box). The
canonical score stands at the 2026-09-30 **310C / 0W / 7E / 4EE / 0T over 321
cases** plus the 2026-10-03 promotions and conversions, un-re-measured.

## 2026-10-03 (later) — P0012 CONVERTED: a `ThroughAll` depth was measured along the UNREVERSED sketch normal and padded by an ABSOLUTE 1 m, so a cut whose body lay behind its plane swept a 1 m cutter into empty space; the depth is now measured along the direction the extrude ACTUALLY sweeps, with a RELATIVE overshoot — **corpus not re-measured this session** (178 ThroughAll / direction-less-cut cases re-judged singly: 2 moves, both conversions, 0 regressions)

**Anchor (written before any code changed).** `ASSAY_CASE=P0012 … single_case
--release`, verbatim:

```
[fe-cut] Extrude: target verts=8 proj=[-1.174176e1, 3.803527e1] sketch_proj=4.370543e1 reverse=true
P0012: SUPPORTED_WRONG (0.4s) — exact_volume: kernel 7.201600e4 vs exact 6.214623e4 (rel +1.588e-1 outside band 3.979e-2)
```

The mechanism is the one the seed-2 adjudication read off the code, confirmed
here at the call site:

1. `resolve_depth(DepthMode::ThroughAll, …)` measured `compute_solid_extent`
   along the **unreversed** sketch normal. That function returned the far end
   of the body's projection **clamped at `0.0`**, so a body lying entirely
   behind the plane and a body touching it both read "extent 0" — the
   information the depth needed had been thrown away before the depth was
   computed.
2. The depth was then `extent + 1.0`, floored at `max(blind, 1.0)` — an
   **absolute 1 m** in a kernel whose unit is the metre.
3. `should_reverse_for_cut` ran AFTERWARDS and flipped the sweep to `−n̂`. The
   1 m cutter spanned projection [42.71, 43.71]; the body's far side is at
   38.04. It removed nothing, watertight, no error, no warning.

**A second defect found at the anchor: the "exact" 62 146 was wrong too.** The
oracle (`exact_membership`) mirrored the engine's formula but measured the
exact chain's **bounding box** instead of its vertices, so its
`extent_past_plane` read 14.5 where the engine read 0, its cutter was 15.5
long instead of 1.0, and it clipped a 9 870 slab off the box. Both sides were
wrong; the case surfaced because they were wrong by different amounts. The
true swept volume, computed independently of both (pure-Python slice
integration of the two convex prisms at 4e3 / 2e4 / 1e5 slices, converged to
70 276.3477): the cutter removes **70 276.35 — 97.6 % of the big box**, leaving
1 723.65 + the untouched 16. So neither the ledger's 13.7 % nor the kernel's
0 % was the answer.

**Fix (structural, one metric).** `solids_projection_range` measures the FULL
interval the material occupies along the extrude axis — on the feature's
PRIMARY target (its first combine target; the most recent solid when it has
none) — and feeds BOTH gates that ask that question:

- the cut-direction reversal (unchanged rule, unchanged body: reverse when the
  primary target's mid-extent lies behind the plane) is decided FIRST, and
- `ThroughAll` / `UpTo` are then resolved along the direction the extrude
  ACTUALLY sweeps (`swept_primary` / `swept_second`, the interval re-expressed
  in the sweep frame), never along the authored normal.
- The through-all overshoot is `THROUGH_ALL_OVERSHOOT = 1e-2` of the
  material's own reach along that axis. No absolute margin anywhere: the old
  `+1.0` and the no-target `max(blind, 100.0)` are both gone (no target body
  now falls back to the authored depth, which is at least at the model's
  scale, and refuses when that is non-positive).
- A `ThroughAll` whose material lies entirely behind the sweep is a LOUD
  `ResolutionFailed` ("…entirely behind the sketch plane along the sweep
  direction…"), not a cutter that silently misses — P10.

The oracle was corrected in the same commit and the same way (it still reads
the bbox, but a bbox depth is now an OUTER bound of the vertex depth, and both
clear the body entirely, so the swept volumes agree by construction).

**One gate was NOT widened, because the corpus refused it.** Measuring the
UNION of a multi-target cut's bodies — the cutter does have to clear every
target it acts on — was implemented first, and it flipped **R0091**
(`revolve(circle) + box boss + circle cut`, a disjoint revolve sausage
standing beside the box) from `SUPPORTED_CORRECT` to
`CurvedGeometryMismatch { face: FaceId(16), reason: "bounded cylinder patch
must have exactly one material-CCW loop" }`: with DISJOINT targets the union's
mid-extent belongs to neither body, so the cut aimed between them. Reverted to
the primary target, R0091 reads `SUPPORTED_CORRECT (1.4s) — all checks passed`
again and P0012's own numbers are unchanged (its first target is the big box,
which dominates both readings). **Open, ledgered, not fixed here:** a
multi-target `ThroughAll` cut is measured on its primary target only, so its
cutter may stop short of a second, farther target — a silent partial cut with
no corpus customer today. Fixing it needs a per-target depth (one cutter per
target) or a loud refusal, not a longer shared cutter.

**After:**

```
[fe-cut] Extrude: targets=2 proj=[-1.174176e1, 3.803527e1] sketch_proj=4.370543e1 reverse=true
P0012: SUPPORTED_CORRECT (0.4s) — all checks passed
```

with the kernel's live volume `1.739652e3` against the independent
`1739.6523` — six digits, from a model of the geometry that shares no code
with either side.

**The reversal rule was NOT changed, and here is why** (the ledger asked
whether the bbox mid-extent proxy is wrong in general). With the depth fixed,
the mid-extent rule can no longer produce a no-op: `mid < plane` implies
material behind, `mid ≥ plane` implies material ahead, and the depth now
clears whichever side was chosen. The alternative rule — "follow the authored
normal unless it provably removes nothing" — is arguably better CAD (it is
what would fix the documented ring trap, `memory`
`session_2026_09_30c_pendant_faithful_rebuild`: a blind cut from inside a bore
outward reverses on the ring's centre and removes nothing), but it is a
*one-sided* predicate, and the harness oracle measures a BOUNDING BOX: its
`hi` exceeds the body's true `hi` on every tilted plane, so engine and oracle
would disagree on the reversal itself (on P0012's own geometry the bbox says
"material ahead", the vertices say "none") and the corpus would fill with
spurious WRONGs. Changing that rule therefore needs an exact support function
in the oracle first — a separate, ledgered piece of work, not a side effect of
this conversion. The blind-cut ring trap stands until then.

**Pins.** `crates/test-harness/tests/through_all_depth_kv2.rs` (kernel-v2, at
×1e-3 / ×1 / ×1e3 each — RED on the pre-fix engine, verified by reverting
`rebuild.rs` and re-running):

| pin | pre-fix reading | post-fix |
|---|---|---|
| `through_all_cut_reaches_a_body_entirely_behind_its_sketch_plane` | left `1.000000e3` of 1000 s³ — removed NOTHING (P0012's own shape) | 640 s³ |
| `through_all_cut_from_the_top_face_pierces_the_body` | left `9.640000e2` at ×1 — the everyday top-face hole was cut **1 m deep**, not through | 640 s³ |
| `through_all_boss_overshoots_by_a_relative_margin` | column ended at `1009.9999904632568 s` at ×1e-3 (the absolute 1 m) | the scale-invariant 10.15 s |

plus `feature-engine` unit pins on the extracted arithmetic
(`depth_mode_tests`: scale invariance, the loud refusal, far-side-not-span,
the authored-depth fallback, `UpTo` along the sweep) and
`through_all_aimed_away_from_the_body_is_loud` in `engine_tests.rs`.

**Moves.** All 178 corpus cases whose document carries a `ThroughAll` depth or
a cut with no explicit direction were re-judged singly (release, `single_case`,
900 s budget, 6 at a time; the whole sweep was run twice — once on the union
measurement, which is how R0091 was caught, and once on the landed fix)
against the committed `results.json`: of the 169 cases the baseline covers,
**169 unchanged and 0 regressions**; of the 9 promoted after that baseline, 7
match their just-committed pins and two moved, both conversions — P0012
`SUPPORTED_WRONG → SUPPORTED_CORRECT`
and **P0022 `ERROR → SUPPORTED_CORRECT`**. P0022 (`convex5:boss circle:boss
circle:cut convex4:boss circle:thru`) was promoted hours earlier as the
smallest example of `malformed B-Rep topology: face 2: interior junction …
not contained by any lateral triangle`; its last op is a through-all cut, so
with the depth corrected the document's real geometry no longer reaches that
wall (its own ×1e3 row already read CORRECT). That loud family has **no
corpus customer again** — the next document that reaches it must re-promote
one.

## 2026-10-03 — prospector seed 2 (200 candidates) adjudicated: **three SILENT WRONGs** (two of them refuted by arithmetic alone), ten loud families with no corpus customer, two Stage-2 arrangement hangs; promoted P0010–P0022; **corpus not re-measured this session**

`PROSPECT_SEED=2 PROSPECT_COUNT=200` (spec `specs/assay_prospector.md`) returned
172 SUPPORTED_CORRECT, 21 ERROR, 3 SUPPORTED_WRONG, 2 TIMEOUT and 2
UNSUPPORTED(coplanar-boolean) in 991 s at 8 jobs — 17 finding signatures.
`prospect_minimize` (1572 s, 16 of 17 signatures; the `timeout` row had no
lineage to minimize — see "The two TIMEOUTs" below) reduced them to 2–5 steps
each. Grouped by error TEXT with the boolean VERB stripped, the 21 ERROR rows
are **twelve** families, not fifteen — and ten of those twelve have no
current corpus customer.

### The three SUPPORTED_WRONG rows are three different silent wrongs

All three were localized by bisecting the chain: each prefix of the document
was judged on its own and the exact-membership lattice read at 192/256/384/512
cells on two lattice phases, so the first op at which kernel and oracle part
is named, not guessed. The lattice is stable to < 1 % across all eight rungs
in every case, so the 10–29 % gaps are not its noise.

| candidate | first divergent op | kernel | exact (stable) | rel | promoted |
|---|---|---|---|---|---|
| seed 2 index 159 (8 ops) | op 6, an explicit `BooleanCombine` Union | 6.664371e-7 | 1.490760e-6 | −55.3 % | **P0010** (hand-reduced to 4 ops) — **CONVERTED 2026-10-03** |
| seed 2 index 89 (8 ops) | op 7, the THIRD chained `BooleanCombine` Union | 3.798833e4 | 4.421668e4 | −14.1 % | **P0011** (hand-reduced to 5 ops) — **CONVERTED 2026-10-03** |
| seed 2 index 129 (7 ops) | op 6, a `ThroughAll` cut | 9.721746e4 | 7.580963e4 | +28.2 % | **P0012** (minimized to 3 ops) — **CONVERTED 2026-10-03** |

**P0010 / P0011 — a `BooleanCombine` whose operand is a MULTI-BODY output
emits only one body's worth of material.** Neither needs an oracle: the
live-volume total DROPS across a union, which is arithmetically impossible.

- P0010 (4 ops): two square bosses that never meet (`merge: true`, so the
  engine keeps two bodies — 1.273494e-6 and 7.830e-8), a standalone circle
  boss (6.4706e-7), then a Union of the SECOND boss's `Main` with the
  standalone. Live set: **3 non-empty bodies totalling 1.998854e-6 → 2
  totalling 7.253601e-7**, which is exactly the union's own two operands
  (7.830e-8 + 6.4706e-7). The UNINVOLVED first body — 64 % of the model — is
  gone, watertight, χ 4, no error and no warning.
- P0011 (5 ops): box boss (1114.81), standalone box boss (3468.21), Union of
  the two (they are DISJOINT, so the output is still two bodies and the total
  is unchanged at 4583.02 — CORRECT), standalone box boss (9563.76; 3 bodies,
  14146.78 — CORRECT), then a second Union anchored on the FIRST union's
  `Main`. Result: **2 bodies, 10678.57 = 1114.81 + 9563.76 exactly** — boss 1
  ∪ boss 3. The second body of the first union's output (3468.21, 25 %) is
  silently dropped.
- Both are byte-identical in `rel` at ×1e-3 AND ×1e3, and their smallest
  authored lengths are 1.24e-3 (1 240× `MIN_FEATURE_SIZE`) and 3.74
  (3.7e6×) — pure combinatorics, no tolerance in sight.

#### P0010 / P0011 **CONVERTED 2026-10-03** — ONE cause, in the engine's body bookkeeping, not the kernel

ANCHOR (measured, both cases, by dumping each feature's output keys and its
`consumed` flag): `Operation::BooleanCombine` names exactly ONE output per
operand — `body_a` / `body_b` are `GeomRef`s carrying an `OutputKey` — while
`find_consumed_feature_ids` (`crates/feature-engine/src/rebuild.rs`) marks both
operand FEATURES consumed WHOLE. Consumption is tracked per feature, so every
other live output of either operand feature was hidden with no boolean ever
touching it. The two rows differ only in how the operand came to hold two
bodies:

- P0010: the operand feature is the second extrude, `merge: true` but disjoint
  from its target, so the Add fold re-emitted the target as its `Body{1}`
  (`outputs = [Main, Body{1}]`, `Body{1}` = the first boss, 1.273494e-6). The
  Union named only `Main` ⇒ `Body{1}` dropped. Live total went
  7.253601e-7 → **1.998854e-6 over 3 bodies** after the fix.
- P0011: the operand feature is the FIRST `BooleanCombine`, whose two operands
  were disjoint, so the kernel's own boolean returned two shells
  (`outputs = [Main, Body{1}]`, `Body{1}` = 3468.21). The second Union named
  only `Main` ⇒ `Body{1}` dropped. Live total 10678.57 → **14146.78 over 3
  bodies** (14146.779977 measured).

This is the SAME custody rule the legacy most-recent path has followed since
the 2026-08-08 R0090/R0030 base-drop (`find_most_recent_solid_outputs`) and the
explicit-target combines since F9
(`docs/notes/agent_bicycle_session_failures_2026_09_14.md`,
`feature-engine/tests/combine_sibling_outputs.rs`) — it had simply never been
applied to the pair-boolean op. `UnionAll{Selected}` had the identical hole
(it names a body list and consumes those features whole) and was fixed in the
same change; `UnionAll{All}` folds every live body, so it names nothing it does
not already hold.

FIX (structural, one place): `rebuild::named_custody_outputs(feature,
feature_results)` is now the single answer to "which outputs does this feature
take custody of BY NAME" — explicit-target extrude/revolve/pipe/sweep,
`BooleanCombine`, `UnionAll{Selected}`. Both the sibling CARRY
(`carry_untargeted_named`, with its existing "not targeted; kept unchanged as a
separate body" warning, so the survival is LOUD) and the body-NAME inheritance
(`Engine::inherit_source_body_id`, F9b) read that one list, so they can no
longer disagree. Pins: `feature-engine/tests/boolean_combine_custody.rs`
(5 tests, all five RED before the fix — including the invariant itself,
`boolean_output_set_is_inputs_minus_operands_plus_result`, over 1–4 extra
bodies) and `test-harness/tests/boolean_combine_custody_kv2.rs` (3 tests on
real kernel-v2 geometry; the two P0010/P0011 shapes RED before, the
single-output invariance pin green both ways).

ORACLE finding on the way, needed to reach CORRECT on P0010 and worth keeping:
the assay fed `check_no_self_intersection` the MERGE of every body of the last
feature. P0010's restored first boss legitimately OVERLAPS the union result —
kernel-measured intersect volume **8.237708e-8 m³, one shell**, while each of
the three bodies is individually watertight and penetration-free (two live
bodies the document never unioned may overlap; that is legal multi-body CAD).
On the merge that reads as one solid penetrating itself. The check now runs per
BODY (`ModelBuilder::tessellate_last_bodies_with_tol`), which is identical for
a single-body result. STILL OPEN (recorded, not fixed): the exact-volume oracle
compares a per-body volume SUM against exact MEMBERSHIP, so on an overlapping
multi-body model it is off by exactly the overlap — here 1.998854e-6 summed vs
1.922222e-6 membership, +3.99e-2, inside the case's 5.277e-2 band only by luck.

VERDICTS after the fix (`ASSAY_CASE=<id> … single_case --release`):
`P0010: SUPPORTED_CORRECT (0.5s) — all checks passed`;
`P0011: SUPPORTED_CORRECT (0.3s) — all checks passed`. Every other corpus case
whose recipe contains a `BooleanCombine` was re-run and none moved category:
`C0084: SUPPORTED_CORRECT`, `P0001: SUPPORTED_CORRECT`,
`P0007: SUPPORTED_CORRECT`, `P0020: ERROR` (its own ledger row's text,
unchanged: `holed lateral CDT failed: duplicate (coincident) loop vertex`). No
corpus case uses `UnionAll`. `smoke_corpus_boundary_categories` (release,
472.6 s) is green with both rows moved to `SupportedCorrect`.
**Corpus not re-measured this session.**

METAS: P0011's is HARDENED and adjudicated independently of the kernel — its
three live bodies are polygonal prisms, so `shoelace(profile) × depth` gives
1114.8138596839553 + 3468.2063661270504 + 9563.76033938299 =
**14146.780565193996**, which the kernel meets to rel 4.2e-8 (pinned at
`expected_volume_tol_rel` 1e-6, `expected_shell_count` 3, `euler_target` 6,
`expected_solid_count` 1, `derived_meta: false`). P0010's KEEPS `derived_meta`
deliberately: there is no kernel-independent volume SUM for it — the restored
boss overlaps the union result by a term only the kernel can supply, and its
third body is a TRUE circle whose tessellated prism sits 1.1e-3 below πr²h by
the chord deficit. Its expectation stays the in-line exact-membership lattice,
which is kernel-independent and now passes.

**P0012 — a `ThroughAll` cut whose target lies entirely behind its sketch
plane removes nothing. Root cause CONFIRMED BY CODE READING, not inferred.
CONVERTED 2026-10-03 (see the dated section below) — and the "9 870" figure
in the next paragraph was itself an artifact: the true swept volume is
70 276.35, 97.6 % of the box, which NEITHER side computed.**
The 3-op minimum is a 2×2 box boss at the origin (16), a 42.4-side box boss at
[10, 20, 30] depth 40 (72 000, disjoint from the first), and a ThroughAll cut
with a 69-side square on a plane at [25, 49, 53], normal [0.67, 0.72, −0.16].
The kernel reads **72 016 = 72 000 + 16 exactly**; the lattice says the cutter
should sweep 9 870 (13.7 %) out of the big box.

- The target's projections on the cut normal are [−11.74, 38.04] and the
  sketch plane sits at 43.71 (`FE_CUT_TRACE=1`), so the body is ENTIRELY
  behind the plane and `should_reverse_for_cut` correctly decides
  `reverse = true`.
- But `resolve_depth(DepthMode::ThroughAll, …)`
  (`crates/feature-engine/src/rebuild.rs:1410`) measures
  `compute_solid_extent` along the **UNREVERSED** sketch normal — where the
  extent past the plane is ~0 — and returns `extent + 1.0` floored at an
  **ABSOLUTE 1.0 m**. The reversal is only computed afterwards
  (same file, ≈ line 881). The 1 m cutter therefore spans projection
  [42.71, 43.71] and never reaches 38.04.
- The scale behaviour matches the diagnosis exactly: ×1e3 keeps the WRONG
  (rel +1.280e-1), ×1e-3 reads **CORRECT** because the absolute 1 m margin
  then dwarfs the whole model. Smallest authored length 2.0 = 2e6×
  `MIN_FEATURE_SIZE`.

An oracle-side defect was found and excluded on the way: on index 159 the
exact chain's cut auto-reversal — a bbox mid-extent proxy for the engine's
B-Rep-vertex reading — disagreed with the engine on op 7 and SAID SO in a
note ("cut auto-reversal decided on the merged body … verify with
`FE_CUT_TRACE=1`"). Authoring that cut's `direction` explicitly, so neither
side auto-reverses, left the kernel's volume bit-identical and moved the
ORACLE from 3.479847e-6 to 3.657886e-6 — the gap WIDENED to −32.2 %. The
auto-reversal proxy is a real harness weakness (it should DECLINE, not flag,
when its own note says the two readings differ), but it is not the cause of
any of the three rows; the promoted prefixes all sit upstream of it.

### Ten loud families with no current corpus customer — P0013–P0022

Each is the smallest example of its error text, re-judged on the current
kernel at promotion, feature-floor checked, and judged again at ×1e-3 and
×1e3 (a rescaled `.recipe.json` through `PROSPECT_RECIPE`). CLAUDE.md records
the Stage-4 relocation walls, the Stage-3 `AmbiguousCurve` class and the
`ring rejected by CDT` family as having **no corpus customer left** — these
ten give those families customers again, at 2–5 ops.

| id | minimal recipe | ops | error text | ×1e-3 / ×1e3 | floor | cost |
|---|---|---|---|---|---|---|
| P0013 | `circle:boss star7(0.70):cut` | 2 | `TessellationFailed "ring rejected by CDT (degenerate/self-intersecting)"` — **NOT P0002's shape** (anchored 2026-10-03, see below); half-converted, the open step is the §4.3.3 guard flip | ERROR / ERROR (same class) | 5 180× | 0.6 s — **CONVERTED 2026-10-03 (late night)**: §4.3.3 LOCAL-form guard flipped ON after the full-corpus proof (318C/13E/0T over 336, one move, zero regressions) |
| P0014 | `convex5:boss gear10:rev-cut` | 2 | Stage-4 `LocalRefinementRequired` around vertex **4294967295** (u32::MAX — a sentinel, not a vertex): the §4.4.1(a) unzip at `stage4_correct.rs:14388`, rooted in a 2.73e-13 (2-ULP) un-relocated ARRANGEMENT twin pair — a DIFFERENT locus from P0015. **CONVERTED 2026-10-03 (night)**: the twin is an LPI PENCIL the Stage-2 arrangement mints when a gear tessellation vertex lies 2 ULP off the boss plane (one LPI per incident mesh edge + the vertex itself; exactly distinct, so no exact dedup can fuse them); `cherchi-rs` now records the generator incidence and the I6 weld fuses the pencil inside its own KV10 band (spec `yang_p0014_arrangement_lpi_pencil_weld.md`). Oracles adjudicated, `derived_meta` cleared | **CORRECT** / ERROR (same class) | 3.09e6× | 77.6 s → 7.9 s |
| P0015 | `convex4:boss gear27:boss convex5:rev-cut` | 3 | Stage-4 `RelocationCrossedCarrierVertex` (the R0085 family). **CONVERTED 2026-10-03 (evening)**: the §4.5.2 certificate's demand (159.37) sat past the ladder's ceiling and was read as a PROOF of futility ⇒ zero rungs; the op converges at `d_ε/32` (later exposed a cone ∩ plane `OffCurve` ceiling wall under the §4.5.2 loop, **RE-CONVERTED 2026-10-22 by N97**, the §4.3.2 cone ∩ plane step). Oracles adjudicated, `derived_meta` cleared | ERROR / ERROR (same class) | 648× | 13.9 s |
| P0016 | `convex4:boss convex4:rev-cut convex3:cut` | 3 | Stage-3 `AmbiguousCurve { candidates: 0, matched: 0 }` — **zero** candidates, so no curve was proposed at all. **CONVERTED 2026-10-03 (night)**: neither an ambiguity nor a producer fault — the CONE arms never read the owner's Stage-1 chord budget back, at BOTH stages (deviation N72, section below). Oracles adjudicated, `derived_meta` cleared | ERROR / ERROR (same class) | 3e4× | 0.4 s → 0.8 s |
| ~~P0017~~ | `convex4:boss nonconvex10:rev circle:cut` | 3 | ~~`CurvedGeometryMismatch "bounded cone patch must have exactly one material-CCW loop"`~~ ~~`TessellationFailed "ring rejected by CDT (degenerate/self-intersecting)"`~~ **CONVERTED 2026-10-03 in two steps.** (1) **N71**: the postcondition measured its chart winding on a VERTICES-ONLY shoelace and rejected a correct sliver (−6.723e-7 against a canonical-chart +7.175e-8); both arms fixed, and the case landed on a SECOND wall. (2) **N76** (the conversion, see the 2026-10-03 night section): that wall was NOT a chord artifact — all nine chart points of `FaceId(28)`'s ring sit on the cone to machine precision and its four proper self-crossings are in the declared geometry. Half-edges 137 and 138 carry the SAME cyl×cone `SurfacePair` and 138's span `[0, 0.2999498]` CONTAINS 137's `[0.1420979, 0.2999498]`: a zero-width spur pointing OUT of the material. `BRep::normalize_output_curve_backtracks` merges it — the curved twin of the straight backtrack spike task #146 already removes on the INPUT side — leaving the exactly-correct two-edge LENS | ERROR (a degenerate zero-area input face) / ERROR (a CDT ring reject) | 91× | 1.1 s → **SUPPORTED_CORRECT 1.2 s** |
| P0018 | `circle:boss circle:sym nonconvex7:cut` | 3 | the cylinder arm of the same postcondition. **CONVERTED 2026-10-03** (N71): chord shoelace −4.575 where the canonical chart polygon reads +18.305. Oracles adjudicated (one body, TWO shells, χ 4, volume 6.738844e6 ± 3e-3), `derived_meta` cleared | ERROR / ERROR (same class) | 8.9e7× | 1.0 s → 3.6 s |
| P0019 | `convex4:boss nonconvex5:rev convex4:cut` | 3 | `InvalidBooleanOutput "full-circle edge sense is underivable"` (the wall R0004 once hit). **HALF-CONVERTED 2026-10-03 (late night)** (deviation N73, section below): the body is a genus-1 ring of FIVE cone bands with NO planar cap, and the derivation had no `FaceSurf::Cone` arm at all — the rule `validate_cone_face`/`validate_cylinder_face` both ENFORCE ("toward the opposite rim") needs only the band's two rim centres. Sense wall gone; the case then landed one stage later on an UNMASKED LATENT — `CurvedGeometryMismatch "cone face with inner loops is outside the KV6c vocabulary"`, two of the five bands left ANNULAR by `recover.rs`'s greedy per-face seam anchoring in a rim CYCLE (15° = π/12 apart). **CONVERTED 2026-10-03 (night)** (deviation N77, section below) by the SI5 spec's own component-wise seam anchoring — PASS 1C fixes ONE seam direction per connected component of rims-joined-by-bands, from a pinned rim, else a coaxial already-anchored lateral, else the component's first natural seam — and all five bands seam (measured ruling offsets 0, 3.642e-17, 3.642e-17, 2.888e-17, 1.272e-17 against the 1e-12 `cyl-seam-not-ruling` bound), SUPPORTED_CORRECT in 0.3 s with fully adjudicated oracles. **GATED on `YANG_SEAM_COMPONENT=1|on`**: it moves minted seam feet corpus-wide, so the `full_corpus_categorized` proof and the flip to always-on are OWED and the category pin stays `Error`, which is what the default build measures | ERROR / **SUPPORTED_CORRECT with the gate on** (ERROR off) | 1.34e5× | 0.3 s — **CONVERTED 2026-10-03 (night UTC)**: gate flipped always-on after the two-gate corpus proof (324C/0W/22E/5EE/0T over 351, exactly two moves, zero regressions) |
| P0020 | `circle:boss gear12:∩ convex4:∩` | 5 | `malformed B-Rep topology: face 0: holed lateral CDT failed: duplicate (coincident) loop vertex in CDT input` — an INPUT rejection, so the first Intersect's OWN output is malformed. **CONVERTED 2026-10-03 (night, later) — deviation N78.** The 2026-10-03 night anchor (kept below) read the pinch as HONEST and the wall as `yang_tangency_pinch_split` §0b (per-SHEET faces). Both halves are REFUTED by measurement: the face's contact encloses EXACTLY zero chart area (`[holed-dup-census]`: `inner sub-loop 2 edges area2=0e0` / `4 edges area2=0e0` vs `outer … 1.7395573469680094e-2`) — a nested doubled polyline, a hairline SLIT into ONE region, so there is no second SHEET for §0b to split; and `YANG_NM_EDGE_PROBE` bisected across `after-reloc` → `before-3c-merge` reads **0 over-2 edges at `s4-entry` AND at `after-reloc`**, so the 4-valent edges are MINTED inside Stage 4 (by §4.5.3's `sweep_reversed_intersections` edge collapse), not handed over by the arrangement the way F0060's 14 are (spec §0a.1). The `(4a2)` call site therefore reads the §0a certificate at a placement the spec itself forbids twice. Restricting the arm to Stage-4 ENTRY (`YANG_EDGE_PINCH_ENTRY_ONLY=1`) gives **`P0020: SUPPORTED_CORRECT (12.3s)`** and converts the un-minimized lineage too, with the first Intersect's own volume unchanged to 2e-12 relative. GATED OFF pending the corpus flip; N74's corpus customer WITHDRAWN | ERROR (a different class: an interior-junction / weld-band ambiguous edge-split) / ERROR (same class) | 83× | 10.6 s — **CONVERTED 2026-10-03 (night UTC)**: gate flipped always-on after the two-gate corpus proof (324C/0W/22E/5EE/0T over 351, exactly two moves, zero regressions) |
| P0021 | `convex4:boss circle:boss circle:boss` | 3 | auto-union `SelfIntersectingBooleanOutput { face_a: FaceId(28), face_b: FaceId(32), penetrations: 3 }` — P0007's error TEXT but **not its family** (anchored 2026-10-03, see below): both faces are CYLINDERS and the curve census reads `plane×curved chords: 0` on every op. **ANCHORED + remediation BUILT and GATED 2026-10-03** (deviation **N75**, spec `yang_p0021_case_iii_finite_extent_depth.md`): the Case-III graze depth is measured at the two INFINITE axes' common perpendicular, whose foot lies 1.97 lengths off the end of one cylinder, so a razor lens reads "deep" and the demand is absorbed. Converts with `YANG_172_EXTENT=1` (SUPPORTED_CORRECT 2.0 s; the un-minimized lineage too); the always-on flip owes the full corpus assay (P10) so **this row stays E and its pin has not moved** | ERROR / ERROR (same class) | 710× | 0.4 s — **CONVERTED 2026-10-03 (evening UTC)**: `YANG_172_EXTENT` flipped always-on after the full-corpus proof (321C/10E over 336, one move, zero regressions); the meta's χ (kernel reads 1 body, χ 0 vs derived euler_target 2) still owes a sidecar adjudication |
| P0022 | `convex5:boss circle:boss circle:cut convex4:boss circle:thru` | 5 | `malformed B-Rep topology: face 2: interior junction … not contained by any lateral triangle — the mint would be silently dropped` | ERROR (same class) / **CORRECT** | 400× | 0.9 s |

### The §5 grazing ray — P0023 / P0024 (2026-10-03)

Not prospector finds: hand-authored from the Q2 reviewer's measurement. Two
10 mm cubes meeting along ONE EDGE, flush in the third axis — the pair shares
one edge and nothing else, and the faces normal to the flush axis are
coplanar. The kernel's answer was a SILENT WRONG in both ops (`Intersect` ⇒ a
copy of operand A at `1.0000000000000002e-6 m³`; `Union` ⇒ one operand, the
other dropped), in 2 of 3 orientations. ANCHORED to Cherchi 2022 §5 ray
selection: the +X ray from a patch vertex on the shared edge runs ALONG an
edge of the other operand and never crosses it, and the degenerate ring
resolution counts ONE hit where a graze must count 0 or 2 — so A's whole patch
is labeled inside B. The C++ reference `mesh_booleans` emits byte-identical
labels and the same operand-copy output on the same meshes, so the port is in
parity and the method has no answer there: deviation **N69**, remediation =
graze-aware ray selection. **LANDED 2026-10-03 (late), always-on with the
kill switch `CHERCHI_GRAZE_AWARE_RAY=0` — see the dated section below; the
corpus was NOT re-measured and the `full_corpus_categorized` flip proof is
OWED.** All three orientations now produce the honest answers
(`Intersect` ⇒ `EmptyBooleanResult`, `Union` ⇒ `InvalidBooleanOutput("an
undirected output edge is not used by exactly two directed edges")`).
`InsideOutError::InnerLabelOutsideInputBounds`, the containment proof that
netted the wrong answer LOUD meanwhile, stays armed as the fallback — it is
silent on all three orientations now, which is what the kernel-v2 pin
asserts.

The two corpus cases pin the HONEST answers; the silent wrong itself is pinned
at `crates/kernel-v2/tests/p0023_edge_contact_boolean.rs`, where the test owns
the operand vertex order that selects the unlucky ray (through the document
path Stage 1 happens to emit a clean origin — the defect is ray-origin
dependent, hence measure-zero and fuzz-invisible).

| id | shape | ops | adjudicated answer | measured verdict | cost |
|---|---|---|---|---|---|
| P0023 | two edge-touching 10 mm cubes, explicit BooleanCombine **Intersect** | 3 | ZERO live bodies — two solids meeting in a SEGMENT share no volume (`expected_solid_count: 0`, mutation-checked: set to 1 it reads `solid count: 0 bodies (meta expects 1)`) | SUPPORTED_CORRECT — labeling keeps 0 of 24 arrangement triangles, the Intersect leaves no solid (verdict UNCHANGED by the N69 flip, re-run 2026-10-03 late) | 0.0 s |
| P0024 | the same pair, explicit BooleanCombine **Union** | 3 | a LOUD refusal — `A ∪ B` is non-manifold at the shared segment, four faces along one edge, and kernel-v2 represents only 2-manifold solids (`expect_rebuild_error: true`); two bodies would also be honest, an operand drop never is | EXPECTED_ERROR — `InvalidBooleanOutput("an undirected output edge is not used by exactly two directed edges")`, the non-manifold edge said out loud (verdict UNCHANGED by the N69 flip, re-run 2026-10-03 late) | 0.0 s |

"floor" is the smallest authored length as a multiple of `MIN_FEATURE_SIZE`
(1e-6 m) — every promotion is at least 83× above it, so none is the A14.2
sub-floor wall that retired a seed-1 finding. "cost" is wall time in release
on this box. **P0014 was the only one NOT pinned in
`smoke_corpus_boundary_categories`**: at 77.6 s release (≈ 350 s in the debug
build that gate also runs in) it was beyond the "a pin must be CHEAP" policy,
the same disposition as R0044 and F0082; `full_corpus_categorized` and the
committed `results.json` carried its verdict. **Superseded 2026-10-03
(night):** its conversion dropped it to 7.9 s release, so it is now pinned
there as `SupportedCorrect` like every other converted P-row.

#### N69 RESOLVED-pending-corpus 2026-10-03 (late) — graze-aware §5 ray selection, always-on with a kill switch

Full write-up: `docs/yang_deviations.md` N69 (the "LANDED" section). The
explicit branch of `find_ray_endpoints` became a LADDER: a candidate ray is
rejected iff some candidate triangle of a DIFFERENT input label — "candidate"
by the prune's own exact `in_ray_aabb` filter, "different" by the prune's own
same-input skip — has `orient3d(tri, v0)` and `orient3d(tri, v1)` BOTH `Zero`,
i.e. its plane contains the ray's whole supporting line, so the ray cannot
cross it. The search then advances to the next non-border origin, then to the
Y and the Z axis, before the generated-ray branch and the rational path
(both UNCHANGED). Exact `orient3d`, no band — a transversal ray can never
satisfy it, and the walk order (axis-major, origin-minor, X first) makes the
first candidate the C++ choice, so a transversal first ray selects the
identical ray it always did.

Cherchi 2022 names the gap and leaves it open:
`refs/text/cherchi2022_interactive_robust_mesh_booleans.txt:470` ("rays may
also be tangent at a (coplanar) triangle") and `:481`; §5.3's classification
rests on the ray CROSSING (`:473-476`) and the `nextafter` perturbation
(`:484-491`) only reconducts a vertex/edge hit to an interior one.

Gate `CHERCHI_GRAZE_AWARE_RAY` — `0|off` kills it, `1|on` forces it, default
ON — read ONCE per `compute_inside_out` call and threaded as a parameter.

**Pins.** cherchi-rs unit oracle #8 (three N69 tests: the shared-edge ray is
rejected and the next origin taken; all three axes exhausted ⇒
`NoExplicitRayOrigin` ⇒ the rational path; a transversal first ray is
untouched — identical ray AND identical labels), plus
`octree_candidates_yield_identical_labels` now running both settings and
asserting byte-neutrality. `crates/kernel-v2/tests/p0023_edge_contact_boolean.rs`
asserts the honest answer per op and that the containment net stayed SILENT,
mutation-checked with `CHERCHI_GRAZE_AWARE_RAY=0` (both tests then fail with
"the P0023 containment net fired").

**Corpus NOT re-measured; the flip proof is OWED.**

##### Sharers re-judged (N69) — 28 cases, ZERO category moves, ZERO detail moves

No corpus run (another `full_corpus_categorized` held the box); release
`single_case`, `ASSAY_CASE_TIMEOUT_SECS=900`, host load ≈ 21–55 on 24 cores,
so wall times are inflated. The set: the two edge-contact rows themselves,
every M8 / Stage-0 coplanar customer, the three C-series non-manifold ERROR
walls the flip could plausibly disturb, and ten CORRECT cases sampled
deterministically from the committed `results.json`
(`random.seed(69)`). "after" is the assay's own per-case time.

| case | before | after |
|---|---|---|
| P0023 | SUPPORTED_CORRECT | SUPPORTED_CORRECT 0.0 s |
| P0024 | EXPECTED_ERROR | EXPECTED_ERROR 0.0 s (detail byte-identical) |
| F0064 | CORRECT | SUPPORTED_CORRECT 54.4 s |
| F0072 | CORRECT | SUPPORTED_CORRECT 747.3 s |
| R0070 | CORRECT | SUPPORTED_CORRECT 43.1 s |
| R0025 | CORRECT | SUPPORTED_CORRECT 26.8 s |
| R0053 | CORRECT | SUPPORTED_CORRECT 323.8 s |
| R0081 | CORRECT | SUPPORTED_CORRECT 329.5 s |
| C0044 | CORRECT | SUPPORTED_CORRECT 1.9 s |
| C0056 | CORRECT | SUPPORTED_CORRECT 1.3 s |
| C0065 | CORRECT | SUPPORTED_CORRECT 4.6 s |
| C0067 | CORRECT | SUPPORTED_CORRECT 1.9 s |
| R0015 | CORRECT | SUPPORTED_CORRECT 18.2 s |
| R0100 | CORRECT | SUPPORTED_CORRECT 1.7 s |
| F0086 | CORRECT | SUPPORTED_CORRECT 1.6 s |
| C0046 | ERROR | ERROR 0.0 s — `NonManifoldVertex { vertex: VertexId(17) }`, detail byte-identical |
| C0107 | ERROR | ERROR 0.1 s — `BooleanFailed("yang-rs: reassembled output would be non-2-manifold")`, byte-identical |
| C0108 | ERROR | ERROR 0.2 s — same text, byte-identical |
| C0020 | CORRECT | SUPPORTED_CORRECT 1.5 s |
| C0035 | CORRECT | SUPPORTED_CORRECT 0.7 s |
| C0051 | CORRECT | SUPPORTED_CORRECT 0.0 s |
| C0087 | CORRECT | SUPPORTED_CORRECT 0.4 s |
| F0057 | CORRECT | SUPPORTED_CORRECT 6.3 s |
| F0066 | CORRECT | SUPPORTED_CORRECT 1.8 s |
| P0009 | CORRECT | SUPPORTED_CORRECT 4.5 s |
| R0016 | CORRECT | SUPPORTED_CORRECT 102.4 s |
| R0061 | CORRECT | SUPPORTED_CORRECT 3.2 s |
| R0090 | CORRECT | SUPPORTED_CORRECT 1.6 s |

Cost is the other thing a ray-selection change can break — the ladder adds
one octree query plus a handful of `orient3d` calls per patch — and the
heaviest rows say it did not: F0072 747.3 s against a recorded 724.9 s run
alone (608.9 s at 8 jobs), R0053 323.8 s against 349.5 s, R0081 329.5 s
against 319.2 s, F0064 54.4 s against 48.8–60.2 s. All within the spread of
the recorded figures at this load.

Also green after the flip: `cargo test -p cherchi-rs --release` (581 lib +
17 integration targets, 0 failed) **including the 18-cell C++ reference
parity oracle** `parity_native_vs_sidecar` and `r0046_patch_label_parity` /
`stage0_operand_inputcheck` / `single_coplanar_edge_parity` with
`--include-ignored`; `cargo test -p yang-rs --release` (76 targets, lib 1065
passed / 0 failed); `cargo test -p kernel-v2 --release` (65 targets, lib 304
passed / 0 failed); clippy `--all-targets -D warnings` and `cargo fmt
--check` clean on all three crates.

#### P0021 — ANCHORED 2026-10-03; remediation BUILT and GATED (deviation **N75**)

Full write-up: `specs/yang_p0021_case_iii_finite_extent_depth.md`. **N75 is
reserved by this row** (N74 belongs to P0020's session).

**The triage line's family attribution was wrong.** P0021 carries P0007's
error TEXT but not its mechanism. `KV2_SELFX_SITE_PROBE` names both faces as
**CYLINDERS** (face 28 = the op-2 boss lateral, r 7.1e-4; face 32 = the op-3
boss lateral, r 2e-3), and `KV2_OUT_CURVE_CENSUS` reads
`plane×curved chords: 0` on **every** op of both the minimized case and the
un-minimized lineage, with half-edge kinds `{Arc, EllipseArc, Line}` and
**zero `SurfacePair`**. Nothing was left as a chord and nothing was restored
wrongly — the cylinder×cylinder curve was never derived at all. Face 28's
loops carry only prism-plane ellipse arcs and its own rim arcs; the union
trimmed each boss against the prism and the two bosses against each other not
at all. The penetration is a **true B-Rep self-intersection**, not a
render-sampler artefact: the probe's face-28 vertices sit exactly on that
cylinder's base rim (`t_a = ±2.7e-20`, radial deviation 0) and one of them is
`6.08e-6` INSIDE face 32's cylinder.

**Anchor.** The two finite solids overlap in a razor lens — 11 of 893 040
samples of solid A lie inside B, deepest interior point **`6.162267e-6`**, at
`s = 0` on A's axis and `t_b = 6.8e-6` on B's: pinched between the two bosses'
nearly coincident base cap planes. Max radial clearance of A's lateral inside
B within both extents: **`2.5714e-5`**. Natural Stage-1 densities 10 / 12,
combined chord sagitta `9.2e-5` — 3.6× the clearance, so the meshes are simply
disjoint. The Case-III graze guard measured exactly that and discarded it:
`[graze-guard] pair=(6,2) n=5 meshes_touch=false`. Its depth
(`r_a + r_b − d_lines = 1.480362e-3`) is read at the **infinite** axes' common
perpendicular, whose foot sits at `s* = −3.302106e-3` on a cylinder spanning
`[0, 1.68e-3]` — **1.97 lengths off the far end** — so it derives N = 5, the
self-limiting natural-N gate absorbs it, and the realized clearance's demand
of 33 is never made. Mutation-certified: ignoring A's own span in the new
finite-band witness returns `1.4803612303380738e-3`, bit-for-bit the number
the guard uses.

**Density IS the remedy here** (unlike #137's tangential class). Debug
`YANG_NSEG_FLOOR` sweep — and note the knob is `cfg!(debug_assertions)`-gated,
so a `--release` sweep is a silent no-op:

| floor | 11 | 12 | 13 | 14 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 24 | 33 | 48 | 71 | 96 | 128 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| verdict | E | E | **C** | E | E | **C** | E | C | C | C | C | C | C | C | C | C | C |

`meshes_touch == true` ⟺ CORRECT at all 12 floors measured both ways, so the
guard's own exact predicate is a perfect oracle and the ladder needs no sagitta
margin. (13 and 17 are chord-phase flukes; the ladder's rungs from base 12 are
24, 48, … and never land in the lottery band.)

**Measured.** P0021 gate-off ERROR 0.3 s → gate-on **SUPPORTED_CORRECT 2.0 s,
all checks passed** (one rung: `witness=Some(2.2238229344616594e-5) base=12`,
`rung=24 touched=true`). The un-minimized 8-op lineage
(`X00000002-00184`) gate-off ERROR (there the pair is face 56 cylinder ×
face 62 — the op-3 boss's base cap **PLANE**; 5 bodies, χ 8) → gate-on
**SUPPORTED_CORRECT**, 4 bodies, χ 6, volume `4.7617355307854375e-5`. The
minimizer minted no contact: its rounding only changed which of the big boss's
faces the leak surfaces through. Sharers re-judged under both gates with **zero
moves**: C0105 C/C, C0116 C/C (136.5 / 125.0 s), C0118 E/E (its designed
`SubSagittaGrazeIntersection`), C0057 C/C, P0007 C/C.

**Open:** the always-on flip (needs `full_corpus_categorized`, P10 — the cost
risk is a CORRECT case re-meshed by the ladder, unmeasured here); the §4.5.4
retry's trigger (`natural_broken` from `output_improper_count` on the
boolean-resolution mesh) provably cannot see this class — it read 0 improper
contacts, so the retry never ran; and the **χ adjudication**. Gated on, P0021
measures **1 body, χ 0, volume `3.922430276348064e-8`** — χ 0, NOT the meta's
derived `euler_target: 2`; "all checks passed" only because `derived_meta:
true` suppresses the χ comparison. Genus 1 is what the shape should have (the
three solids form an overlap CYCLE whose third edge IS the `6.162267e-6` lens
this fix resolves), but that is a hand argument: the flip PR owes an
independent reading before writing `euler_target: 0` and clearing the flag —
and the standing trap applies, the lattice's χ diverges on grazing operands
and this case is nothing but a graze, so use the sidecar
(`TOPO_SIDECAR=1 adjudicate_case`).

#### P0013 — ANCHORED 2026-10-03; HALF-LANDED, open step = the §4.3.3 guard flip

Full write-up: `specs/yang_p0013_tip_land_under_the_chord.md`. The headline
is that the triage line above was WRONG about the family: P0013 is **not**
P0002's shape, and nothing about the §4.3.3 own-root verdict touches it.

**Anchor.** The exact 7-point star is ENTIRELY INSIDE the exact boss
cylinder; the closest tip,
`T = (1.6307152271934494e-2, 1.4192650361907672e-2)`, clears the wall
`r = 2.1627665069443046e-2` by a **land of 9.280774694829519e-6**. The
correct output is the cylinder with a star through-hole and that 9.28 µm
land — no intersection curve at the tip at all. Two independent chord bands
each destroy it, and each has to be fixed on its own (measured: natural×128
and 128×71 both still ERROR; d_eps/128 × N=128 is **SUPPORTED_CORRECT,
1.5 s, all checks passed**):

- **Stage 1.** `YANG_FACE_CENSUS=1`: the boss mesh is 52 tris / 3 faces
  = `4N−4` ⇒ **N = 14**, sagitta 5.4220e-4 — 58× the land — so the 14-gon
  has the tip poking THROUGH the boss and Stage 2 mints the crossing. A
  Yang §4.3.3 Case IV. `YANG_433_PHANTOM=1` judges only half the minted
  wedge's four corners (`phantom=2 curved_edge=2`), and both refuted ones
  report `clearance=Some(0.0)`: the clearance is a 65-sample Lipschitz
  bound `min_d − len/128`, and `len/128 = 4.045e-5` SWAMPS a 9.28e-6 land
  on a 5.18e-3 edge. That is also why the §4.3.3 density guard
  under-derived (`req=Some(34)`, a demand from a different cluster
  entirely). Worse, the loop certificate is structurally blind here: the
  wedge's z = 0 corners continue into the star outline's REAL intersection
  curve, so `certify_phantom_loops`' CLOSED-component requirement never
  holds — **a phantom BUMP on a real curve, not an isolated loop.**
  Forcing `CURVED-EDGE → Phantom` as a diagnostic does not change it.
  Output: FaceId(19) carries one merged 88-point loop (75 circle + 13 star;
  the tip vertex is gone) and the relocation lands the two minted vertices
  1.57e-5 apart in INVERTED angular order, so the ring is a bow-tie
  (`KV2_RING_REJECT_PROBE=1`: four proper crossings, edges 0/13, 0/14,
  13/87, 14/87).
- **Render.** Refine the operands (`YANG_452_ROUNDS=128`/`256`, both
  ADOPTED with `unpaired=0 improper=0 fires=0`) and the B-Rep becomes
  CORRECT (`outer_len=71 holes=1`) — and the CDT still refuses it, because
  the render tessellation samples the boundary as the inscribed 71-gon
  whose sagitta 2.1169e-5 also exceeds the land, so the chord polygon cuts
  inside the hole and the rings cross.

**Landed.** (P1) `segment_cylinder_clearance` — the exact closed-form
segment↔cylinder distance (`ρ` convex ⇒ `min|ρ−r| = r − max(ρ(0), ρ(1))`),
wired into `segment_face_graze_n`; the guard now derives **N = 152**
(`[edge-graze-guard] req=Some(152)`), cones keep the sampled bound
byte-identically. (P4) `kernel_v2::tessellate::loop_conformity_segment_count`
— the render chord density derived from each planar face's own loop
clearance, `N = ⌊π/arccos(1 − clearance/r)⌋ + 1`, global (watertightness
needs a shared rim `N`), self-limiting, fail-closed at 4096
(`KV2_LOOP_CONFORMITY face=FaceId(19) clearance=9.280774694829519e-6
needed N=108`).

**Verdict now.** `YANG_433_GUARD=1` ⇒ **`P0013: SUPPORTED_CORRECT (1.6s) —
all checks passed`**; default path still the same loud ERROR. **Open step:
flipping that guard ON, which needs the full-corpus proof its 2026-08-27
broad-form flip was refused on (P1 changes what it derives, so neither
direction of that measurement transfers).** No full-corpus run was taken
this session (another assay held the box).

#### P0016 — CONVERTED 2026-10-03 (night): the CONE arms never read the operand's Stage-1 chord budget back, at BOTH stages

**Anchor, written before any code changed.** `AmbiguousCurve { candidates: 0,
matched: 0 }` has FOUR producers and one error text, and `Display` labels all
of them "Stage-3" (`errors.rs`): the selector itself (when `ssi_rs::intersect`
returns an empty candidate list), the cylinder-owner producer fault
(`chord_tol_for_curved_owner`), the cone-owner producer fault
(`cone_chord_tol_for_owner`), and the Stage-4 LineSegment relocation arm. Only
two of the four were covered by `YANG_S3_AMBIG_PROBE`, and the first run of
P0016 under the probe printed **nothing** — which was itself the measurement
that localized it to one of the two unprobed sites. With the probe extended to
all four (committed; the text alone cannot distinguish them):

```
[s3-ambig-probe] CONE BAND-LESS edge (6, 13): cone-owning input A has no own-band rim;
  cone faces=1 exact-surface matches=1 owner edges {"ellipse": 2, "hyperbola": 6, "seg": 10}
  band=Cone { apex: [0.065, -0.085, 0.9092057188818904], axis_dir: [-0, -0, -1],
              half_angle: 0.17300918301275803 }
```

The failing op is the THIRD (the triangle cut, feature `2b867e1e`), and its
operand A is the OUTPUT of the second (the square revolve-cut about an axis
0.115 away, which sweeps four cone bands). So A carries one `Surface::Cone`
face that is a cone PATCH trimmed by the first boolean: its rims are the
`cone ∩ plane` conics, **zero circles anywhere in the body**.
`cone_band_chord_bound` — the N38 per-band source — scans the band face's loop
for a `Curve::Circle` to take a height from, finds none, and returns `None`;
`cone_chord_tol_for_owner` called that a producer fault. It is not one:
`stage1_tessellate`'s `operand_chord_budget` (`curved_chord_bound`, else
`ellipse_rim_chord_bound`) HAD given that patch's chart a budget, and its own
comment there names the value "the operand's chord budget **as Stage 3/4 read
it back**". Two arms read it back — Stage 3's `chord_tol_for_curved_owner`
(with the KV14 ellipse/hyperbola and M5 K11 surface-pair rungs) and Stage 4's
`input_curved_chord_bound`. Neither cone arm did.

**The paper.** Yang §4.3.3 (`refs/text/yang2025_hybrid_boolean.txt:518-537`)
has exactly one disposition for a surface pair with no solution: "if there is
no solution in one of the two parametric domains, we regard it as a solving
failure and rule out the aforementioned Case IV where the meshes detect
intersections that do not exist between the surfaces." That is a statement
about a SOLVE that ran. Here no solve ran — `ssi_rs::intersect` was never
called — so the STOP was not Case IV, not an ambiguity, and not a capability
gap: it was a band the code declined to read from the source that holds it.
Nothing in §4.1–§4.5 makes a curved patch's chord guarantee conditional on the
patch retaining a full circular rim; §4.5's refinement contract is stated over
`d_ε`, the discretization bound itself.

**The twin.** Fixing the Stage-3 arm alone moved the STOP exactly one stage
down, to `LocalRefinementRequired` at vertex 6 — and `YANG_LRR_PROBE` named
the site `cone_ellipse_budget` (`stage4_correct.rs`'s cone+plane relocation
arm), whose `cone_chord_budget_from_owner` is the same rule written a second
time, with the same "a cone owner with no rim Circle is a producer fault"
comment. The §4.5.2 ladder could not help: its `[2, 4]` rungs re-ran the op at
`d_ε/2` and `d_ε/4` and the operand went 20 → 20 → 22 triangles, because the
missing band is not a resolution problem. One defect, two error texts; fixing
one arm alone only silences the twin (the mirrored-pair lesson).

**The fix** is one single source, `owner_stage1_chord_budget`
(`stage1_tessellate/normals_chord_bounds.rs`): Stage 1's own ladder plus the
K11 pair rung, which Stage 3's cylinder arm was already reading. Both cone
arms delegate to it when the band has no rim Circle of its own. The per-band
N38 bound still WINS wherever it resolves, so every circle-rimmed cone case —
including the multi-band gear revolve N38 was written for — is byte-identical;
and `chord_tol_for_curved_owner`'s loud producer fault survives for an owner
with no curved rim of any kind (an all-planar body carries no chord error, so
inventing a band for it would be the `TAU_WORK` default P9/P10 forbid).
Deviation **N71**.

**Verdict: `P0016: SUPPORTED_CORRECT (0.8s) — all checks passed`.**

**Meta adjudicated, `derived_meta` cleared.** Exact-membership lattice,
fourteen rungs (192/256/384/512 at phases 0.5 and 0.25; 768/1024 at 0.5, 0.25
and 0.75): `chi_solid=2`, `boundary_chi=4`, **two components** on every rung
(the stray size-1 speck at two rungs is lattice noise), one body. So the
composed solid is genuinely two disjoint pieces, each a sphere — authored as
`euler_target: 4` with `expected_shell_count: 2`, which makes the oracle
demand χ exactly 4 AND two shells instead of crediting extra shells. The
kernel's mesh reads `V(53) − E(141) + F(92) = 4` over 2 shells. Volume: the
six finest lattice readings are 4.884882e-5, 4.849210e-5, 4.869539e-5,
4.870851e-5, 4.838560e-5, 4.846998e-5 — mean **4.860e-5**, spread ±0.5 %,
which is what this oracle resolves on a thin slab with oblique conic faces, so
`expected_volume_tol_rel: 0.01`. The kernel's tessellated volume is
4.876074e-5, +0.33 % of the pinned mean. `expected_solid_count: 1`. All four
new pins mutation-checked: `euler_target: 2` ⇒ `V(53) − E(141) + F(92) = 4
(expected 2 for 2 shell(s))`; `expected_shell_count: 1` ⇒ `2 shell(s) !=
authored expected_shell_count 1`; `expected_volume: 4.95e-5` ⇒
`4.876073500e-5 vs expected 4.950000000e-5 (rel tol 1.0e-2)`;
`expected_solid_count: 2` ⇒ `solid count: 1 bodies (meta expects 2)`.

**Pins.** `yang-rs/src/tests_unit/n71_cone_band_readback.rs` — five tests on a
conic-bounded cone patch (two oblique section ellipses + two rulings, built
topology-only, because a boolean-output cone patch cannot be re-tessellated
from hand-authored topology: Stage 1 refuses a single encircling conic rim
outright and two is the deferred "KV14 Slice E holed frustum band"
sub-slice). Mutation-checked one arm at a time: reverting the Stage-4
delegation fails `n71_stage4_…` alone (4 passed / 1 failed), reverting the
Stage-3 delegation fails `n71_stage3_…` alone. The corpus pin flips to
`SupportedCorrect` in `smoke_corpus_boundary_categories` (0.8 s — well inside
the "a pin must be CHEAP" bar).

**C0109 does NOT share the locus** — the other open row carrying this exact
text. Probed: `candidates=0 matched=0 tol=1.732e-2`, `surf0=Sphere{[0,0,0.5],
0.5}`, `surf1=Sphere{[0.2,0,0.5], 0.3}`. Centre distance 0.2 = 0.5 − 0.3, so
the spheres are INTERNALLY TANGENT and `ssi_rs::intersect` correctly returns
nothing (the intersection is a single point, not a curve) — the
degenerate-tangency SSI vocabulary gap, the selector site, loud by design. It
stays ERROR, unchanged. The extended probe is what separates the two; before
it, the two rows looked like one family in the ledger.

**Sharers re-judged** (no corpus run; release `single_case`,
`ASSAY_CASE_TIMEOUT_SECS=900`). 29 cases: every cone / revolve / M5-degree-4
customer and every open C- and P-series ERROR row. **Zero moves besides
P0016** — the twelve CORRECT cone customers stay CORRECT (C0043 0.6 s, C0056
0.5 s, C0063 0.5 s, C0065 2.8 s, R0003 89.4 s, R0004 4.3 s, R0008 0.6 s,
R0026 5.3 s, R0032 121.8 s, R0049 4.4 s, R0070 35.6 s, R0038 1.1 s, R0100
1.6 s, P0014 8.1 s, P0015 17.2 s, P0022 1.7 s) and every ERROR row keeps its
own text verbatim (C0109, C0046, C0107, C0108, C0111, C0113, C0118, P0013,
P0017, P0018, P0019, P0020, P0021). `cargo test -p yang-rs --release` is green
(1055 lib + 76 binaries, 0 failed). Corpus NOT re-measured.

**Pre-existing, NOT this change:** `kernel-v2 --test q2_interference ::
an_intersect_region_outside_the_operands_stops_instead_of_answering` fails on
this branch at HEAD — two cubes sharing one edge now raise the N69 netting
`InnerLabelOutsideInputBounds` where that test expects `Ok`. Verified
pre-existing by reverting both N71 hunks and re-running (still FAILED); no
cone is involved. It belongs to today's P0023/P0024 landing.

#### P0019 — CONVERTED 2026-10-03 (night), GATED: the sense wall went first (N73), then the per-face seam anchoring behind it (N77)

**The body.** `convex4:boss nonconvex5:rev convex4:cut` revolves a 5-vertex
non-convex profile about an axis OUTSIDE the profile, so the revolve body is a
**genus-1 ring of five cone bands joined rim to rim** — five profile edges, all
oblique to the axis, five profile vertices, and **no planar cap anywhere on the
body**. Measured from the output (probe at the `n_for` STOP, release):

| rim (chain) | centre z | radius | band below | band above |
|---|---|---|---|---|
| 0 | 4.947118296366554e-1 | 4.5827019552722414e-1 | face 4 | face 0 |
| 1 | 3.2213284483034144e-1 | 6.257859458823911e-1 | face 0 | face 1 |
| 2 | 1.9201578365393923e-1 | 6.560855613540882e-1 | face 1 | face 2 |
| 3 | 1.4622513356322464e-1 | 5.202503820647403e-1 | face 2 | face 3 |
| 4 | 2.4463592544986093e-1 | 2.872488150108211e-1 | face 3 | face 4 |

All five faces are `Cone` (axis ẑ through x = −0.18, y = −0.92); every rim
circle's normal is `[0,0,1]`; every band's `tau`/`cone_radius_at` relation
checks out, so the output geometry is right.

**Anchor — the STOP.** The failing edge is rim 0. Its two uses are face 0 (a
cone, apex z = 9.668334357745698e-1, axis `[-0,-0,-1]`, half-angle
7.705115453504778e-1, `reversed = false`) in the **ANNULAR** form — outer loop
= rim 0 as a lone closed edge, inner loop = rim 1 as a lone closed edge — and
face 4 (a cone, apex z = −1.7539347042749598e-1, axis `[0,0,1]`, half-angle
5.998236058015911e-1, `reversed = true`) in the **SEAMED** form, one loop
`[rim 0, Seg, rim 4, Seg]`. Neither witness `n_for` had could speak:

- `derive_planar` needs a `FaceSurf::Plane` use, and this body has none;
- `derive_curved` — the leaving-edge reading — matches only
  `FaceSurf::Cylinder` and `FaceSurf::Torus`. **A cone falls into its
  `_ => return None`**, so it has never been able to read a cone band at all,
  seamed or not. And on face 0 there is nothing to read anyway: the annular
  form's loop IS the single closed rim, so the `m < 2` guard declines first.

So the cap requirement was never a requirement of the geometry — it was the
only route left once the cone arm was missing.

**The deviation (N73).** The rule is already stated and ENFORCED twice in this
repo and was simply not read at this site: `validate_cone_face` ("each rim's
traversal axis points TOWARD the opposite rim for an outward frustum
(`reversed == false`)") and `validate_cylinder_face` (the identical sentence) —
the same law the SI5 STEP ingest derives a rim's traversal from
(`specs/step_import_si5_exact_analytic_ingestion.md`, "Which way a rim circle
is traversed is derived, never read"). It needs nothing but the face's own two
rim centres. Derived that way the two uses of rim 0 come out exactly opposite:
face 0 → `−ẑ` (its other rim sits BELOW, `!reversed` ⇒ toward it), face 4 →
`+ẑ` (its other rim also sits below, `reversed` ⇒ away from it).

**Landed.** `derive_axis_band` in `crates/kernel-v2/src/boolean/from_yang.rs`,
appended to `n_for`'s ladder AFTER both existing readings so the increment is
purely additive — it fires only where the assembler used to STOP, and no
currently-passing output changes route. It reads the opposite rim from the
face's WHOLE rim inventory (either loop), which is what the annular form
requires; three or more rims, a rim whose axis disagrees with the face axis,
coplanar rim planes, and the single-rim APEX cone form all decline, loudly.
Pins: `crates/kernel-v2/tests/p0019_cone_rim_sense.rs` — a "barrel" (two cone
frustums meeting at a shared rim, a planar disc at each end), the smallest
closed solid with a rim whose two uses are both cone bands. Mutation-checked:
dropping the `FaceSurf::Cone` arm restores
`InvalidBooleanOutput("full-circle edge sense is underivable …")` verbatim, and
flipping the `reversed` sign fails as `CurvedGeometryMismatch { face:
FaceId(0), reason: "rim traversal axis disagrees with the cone's material
sense" }` — the validator's own sentence, so a wrong derivation here cannot
pass silently.

**Still ERROR — a NEW, honest wall one stage later.** The case now reads
`CurvedGeometryMismatch { face: FaceId(17), reason: "cone face with inner loops
is outside the KV6c vocabulary" }`. Faces 0 and 2 arrive ANNULAR and
`validate_cone_face` (like `validate_cylinder_face`) accepts only the seamed
band. They arrive annular because `recover.rs`'s canonicalization anchors seam
feet **greedily per face**, and these five rims form a **CYCLE** rather than a
chain. Measured (`KV2_RECOVER_PROBE=1`, release) — all five faces are valid
two-closed-chain candidates, each rim carrying 4 retained vertices, and PASS 1
decides:

```
pass1 face 0: daz=2.61799387799148686e-1 daz*r=1.63830377525321175e-1 band=2.57608556135408847e-9 -> UNPAIRED
pass1 face 1: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
pass1 face 2: daz=2.61799387799149130e-1 daz*r=1.71762798306361403e-1 band=2.57608556135408847e-9 -> UNPAIRED
pass1 face 3: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
pass1 face 4: daz=0.00000000000000000e0  daz*r=0.00000000000000000e0  band=2.57608556135408847e-9 -> paired
```

2.618e-1 rad is exactly **π/12 = 15°**, a whole lattice step: the two rims'
Stage-1 phases differ by one step, not by noise. Faces 1, 3 and 4 pair in
PASS 1 and in doing so pin all five rim anchors; faces 0 and 2 then reach
PASS 2 with BOTH anchors already fixed 15° apart, hit its "both anchors fixed
elsewhere and not a ruling … never move an anchor" refusal, and keep the
annular form.

The remedy is **already written down for the other copy of this rule**: the SI5
ingest does not anchor pairwise, it anchors **per connected component of
rims-joined-by-bands** ("pick one anchor direction per component and re-anchor
the rest to it. A component containing two *pinned* rims … whose directions
disagree is a refusal"), justified because a closed edge's anchor is pure
representation gauge — Stroud's fake edge — so sliding it along its own circle
changes no boundary point. None of these five rims is pinned by another edge,
so one azimuth for the whole component is admissible. That is the open step,
and it is **not** a one-session additive change: it moves minted seam feet, and
therefore render phase, for every canonical band in the corpus, so it needs a
full-corpus proof in its own cycle (the P0013 precedent).

One asymmetry worth recording on the way, because it is the reason the pin
cannot carry the exact P0019 shape: `yang_rs::BRep::new` **refuses** the annular
band as INPUT — `MalformedTopology("face 0: cone periodic strip (2 encircling
rims) not yet supported (KV14 Slice E holed frustum band — later sub-slice)")`
— while yang's own Stage-5 output emits it. The pin therefore feeds the seamed
form, which exercises the same derivation (the missing cone arm declines either
way).

**Sharers re-judged (release `single_case`, `ASSAY_CASE_TIMEOUT_SECS=900`; no
corpus run — another assay held the box).** The named historical customer of
this exact wall plus the cone/revolve rows and two plain revolve canaries. Zero
moves; every ERROR row keeps its text verbatim:

| case | verdict | cost | note |
|---|---|---|---|
| R0004 | SUPPORTED_CORRECT | 3.9 s | the wall this STOP "once hit" — unchanged |
| P0004 | SUPPORTED_CORRECT | 1.6 s | the {cone, plane, plane} corner |
| P0005 | SUPPORTED_CORRECT | 12.5 s | the cone × plane Stage-4 membrane |
| P0017 | ERROR | 0.4 s | same `TessellationFailed { face: FaceId(28), reason: "ring rejected by CDT (degenerate/self-intersecting)" }` |
| C0107 | ERROR | 0.1 s | same auto-union `"yang-rs: reassembled output would be non-2-manifold"` |
| C0108 | ERROR | 0.2 s | same |
| C0109 | ERROR | 0.2 s | same `AmbiguousCurve { candidates: 0, matched: 0 }` on edge (87, 88) |
| R0003 | SUPPORTED_CORRECT | 89.8 s | the §4.5.1 corridor customer (×42 relocations) |
| R0049 | SUPPORTED_CORRECT | 4.1 s | gear revolve |

`cargo test -p kernel-v2 --release` is green (60 binaries, 729 passed, 0
failed, 5 ignored), which covers the SI5 ingest fixtures, the KV6c/KV6d cone
and torus recovery suites, and `s434_typed_rim_seam_mint` — the other customer
of the seam-minting pass this cycle probed. Clippy `--all-targets -D warnings`
and `cargo fmt --check` clean. **Corpus NOT re-measured.**
#### P0020 — CONVERTED 2026-10-03 (night, later): the contact is a zero-area SLIT and the pinch is MINTED — deviation N78, not §0b

**The session was asked to implement `yang_tangency_pinch_split` §0b
(per-SHEET faces at Stage 6) with P0020 as its first corpus customer. It is
not that case.** Both halves of the night anchor below are refuted by
measurement, and the refutation is the conversion. Every number here comes
from a command that ran, in this worktree, `--release`.

**1. The structure: a SLIT, not two sheets (new census).** The night anchor
inferred "two closed regions meeting at a point" from the symptom — a
boundary loop visiting one position twice. The symptom has two possible
structures, and nothing had measured which. `YANG_HOLED_DUP_PROBE` now
reports, per coincident pair, BOTH sub-loops with their exact doubled
shoelace area (`sub_loop_area2` / `loop_self_contact`, pure, no tolerance):

```
[holed-dup-census] face 0 loop 0 (n=468) coincident at indices 82 and 86: inner sub-loop 4 edges area2=0e0, outer sub-loop 464 edges area2=1.739557346968009e-2, globals (41, 43)
[holed-dup-census] face 0 loop 0 (n=468) coincident at indices 83 and 85: inner sub-loop 2 edges area2=0e0, outer sub-loop 466 edges area2=1.7395573469680094e-2, globals (583, 584)
[holed-dup-census] face 0 loop 0 (n=468) coincident at indices 92 and 96: inner sub-loop 4 edges area2=0e0, outer sub-loop 464 edges area2=1.739557346968009e-2, globals (46, 48)
[holed-dup-census] face 0 loop 0 (n=468) coincident at indices 93 and 95: inner sub-loop 2 edges area2=0e0, outer sub-loop 466 edges area2=1.7395573469680094e-2, globals (588, 589)
```

FOUR coincident pairs, not two, and they NEST: the loop runs
`g41 → g583 → g42 → g584 → g43` with `g583 ≡ g584` and `g41 ≡ g43` (the
window probe confirms: `g582@2.227e-5 g41@3.077e-6 g583@0.000e0 g42@3.077e-6
g584@0.000e0`). Every inner sub-loop encloses **exactly zero** area while the
complement carries the whole `1.7395573469680094e-2`. That is a DOUBLED
POLYLINE — a hairline slit two mesh edges deep, out to the tip `g42` and
back — so the domain is ONE region with a cut, not two regions at a point.
**One region has no second SHEET, and §0b's "one face per sheet" has nothing
to split.** The (a)/(b) question the brief posed ("two faces sharing a vertex,
or a typed refusal") therefore has a third answer: neither — the premise is
wrong one layer earlier.

**2. The provenance: the pinch is MINTED inside Stage 4 (bisect).** §0a.1's
certificate rests on an explicit premise: "The pinch is already in the
ARRANGEMENT… no Stage-4 pass creates it; the exact mesh boolean hands it over,
which is the honest output for a line-pinched solid" — measured on F0060 as
**14 over-2 edges already at `s4-entry`**. `YANG_NM_EDGE_PROBE` gained three
checkpoints bisecting the `after-reloc` → `before-3c-merge` region (the only
unexamined stretch), and P0020 reads the exact inverse:

```
[nm-edge s4-entry] 3022 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge after-reloc] 3022 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge after-moved-mint-weld] 3020 tris, 0 open edge(s), 2 over-2 edge(s)
[nm-edge after-beyond-corner-trim] 2508 tris, 0 open edge(s), 4 over-2 edge(s)
[nm-edge after-fan-retriangulation] 2498 tris, 0 open edge(s), 0 over-2 edge(s)
[nm-edge before-3c-merge] 2488 tris, 0 open edge(s), 2 over-2 edge(s)
[nm-edge before-3c-merge]   (1012,1015) n=4 u=(0.042848983,0.087727423,0.035196288) v=(0.042847645,0.087726066,0.035197917) tris=[775, 780, 1974, 1978] attrs=[Some((A, 2)), Some((A, 2)), Some((B, 229)), Some((B, 229))]
[nm-edge before-3c-merge]   (1033,1036) n=4 u=(0.042714025,0.087589411,0.035359951) v=(0.042710553,0.087586539,0.035364144) tris=[785, 790, 1968, 1972] attrs=[Some((A, 2)), Some((A, 2)), Some((B, 228)), Some((B, 228))]
```

The arrangement hands over a MANIFOLD mesh. The moved×minted weld mints two
non-manifold edges elsewhere `(341,851)` / `(1192,1201)`; the beyond-corner
trim leaves four; the §4.4.1 fan re-triangulation clears **all** of them; and
`sweep_reversed_intersections` (§4.5.3, which corrects reversed points by
edge-COLLAPSING the offending next-point) mints the two that reach `(4a2)`.
They carry textbook-looking `2 × (A, 2) + 2 × (B, 22x)` certificates, so the
certificate cannot refuse them — and no band can either: at 2.507e-6 and
6.155e-6 they are 25× and 62× the paper's d_p
(`refs/text/yang2025_hybrid_boolean.txt:745-748`), exactly like F0060's honest
ones. **The discriminator is PROVENANCE, and provenance is what the
PLACEMENT encodes.**

**3. The deviation.** `specs/yang_tangency_pinch_split.md` fixes that
placement twice, both times by measurement — §0a.3 ("**Therefore the split
must run at Stage-4 ENTRY, before the §4.4.1(b) merge**") and §0b ("**The
placement.** It must run at Stage-4 ENTRY. Run at the existing (4a2) site it
is inert on F0060"). The code arms the edge-pinch arm at BOTH sites. The late
one is where P0020's minted pinch is split, cutting the slit into the output
face; Stage 6 emits it; the next boolean's Stage-1 chart has no
representation for a doubled boundary polyline and refuses it. Deviation
**N78** (N74's §0b claim on P0020 is withdrawn, and §0b is left with no
corpus customer: F0060 and C0058 are SUPPORTED_CORRECT with their pinches
tolerated downstream).

**4. The fix, gated.** `YANG_EDGE_PINCH_ENTRY_ONLY=1|on` restricts the arm to
entry — the spec's own conclusion, applied, with no new tolerance and no new
band. `(4a2)` then reads `v1012 edge (1012,1015) star-valence 4 — bail` and
splits 0 copies; the minted edges stay in the mesh (tolerated by the fwd=rev
pairing rule, §0's documented behaviour); no slit is emitted. Verbatim:

```
before: P0020: ERROR (7.9s) — … Stage-1 boundary loop of face 0 touches itself …
after:  P0020: SUPPORTED_CORRECT (12.3s) — all checks passed
```

The UN-MINIMIZED lineage converts with it (anchored first, per the minimizer
hazard — the minimum kept the mechanism, not a minted coincidence; its site
is a different one, vertices 672/673 at
`(-2.885406885814262e-2, 9.028477067277516e-2, 4.735247349739869e-2)`):

```
OFF: PROSPECT_OUTCOME {"category":"ERROR", … "chi":4, … "volume":0.0027313019490987807}   (X00000002-00196)
ON:  PROSPECT_OUTCOME {"category":"SUPPORTED_CORRECT","detail":"all checks passed","measurement":{"bodies":1,"category":"SUPPORTED_CORRECT","chi":2,"detail":"all checks passed","volume":0.0001479270400469786}}
```

**5. Adjudication of the CORRECT.** The independent topology oracles do not
cover this document: `[exact] P0020: NOT COVERED — feature 4 (Boolean
Combine): operation BooleanCombine ("Intersect" — only Union composes)`, and
the sidecar route is NotCovered for Intersect combines the same way. The
adjudication is therefore a DIFFERENTIAL on the first Intersect's own output
(`S453_KEEP_OPS=3`, OBJ dumped and integrated by the divergence theorem
outside the kernel):

| gate | kernel render topology | volume |
|---|---|---|
| OFF | `vertices: 1573, edges: 4713, faces: 3134, chi: -6, shells: 1, boundary_edges: 24, nonmanifold_edges: 0` | 2.967214873285e-04 |
| ON  | `vertices: 1569, edges: 4701, faces: 3126, chi: -6, shells: 1, boundary_edges: 24, nonmanifold_edges: 0` | 2.967214873279e-04 |

**2.0e-12 relative agreement** — summation-order noise. The gate deletes the
slit's 16 render vertices and 8 triangles and changes NO geometry, so the
downstream `SUPPORTED_CORRECT` (χ 2, one body, watertight, positive volume)
rests on the same solid the ERROR path was already building. The meta keeps
`derived_meta: true`: χ and volume stay un-adjudicated independently until the
exact-membership reader covers Intersect, and that is recorded rather than
papered over.

**6. The default path is still correctly localized.** With the gate OFF the
wall now names the measured structure instead of blaming §0b — the error
carries `inner_edges` and the exact `inner_area2` and branches on them:

```
[off] P0020: ERROR (13.3s) — … "yang-rs: Stage-1 boundary loop of face 0 touches itself — distinct vertices 583 and 584 occupy the same point (4.271228925179577e-2, 8.75879753493436e-2, 3.536204720973056e-2), so the unrolled chart is self-touching: a zero-width SLIT (2-edge sub-loop, exact chart area 0e0) cut into ONE region — the Stage-4 edge-pinch split ran on a pinch Stage 4 itself minted, not one the arrangement handed over (deviation N78; YANG_EDGE_PINCH_ENTRY_ONLY=1 restricts the arm to its spec'd Stage-4-ENTRY placement)"
```

**7. What is NOT fixed.** §4.5.3's edge collapse still mints a non-manifold
edge on a manifold mesh, and P0020's first Intersect still carries the two
tolerated over-2 edges. That is the §4.4.1 mesh-updating half, it is the next
session's work, and it is recorded in N78's "Remediation" as the second half.

**Sharers re-judged, BOTH gate states** (release `single_case`,
`ASSAY_CASE_TIMEOUT_SECS=900`; host load 38-76 across the window, so wall
times are inflated and are not comparable between the two columns). **Gate
ON: 25 cases, ZERO moves** — C0058 65.9 s, F0060 4.4 s (the two cases the
pinch split exists FOR, the decisive controls), R0063 17.7 s, P0006 4.2 s,
R0070 40.5 s, F0064 72.5 s, R0038 1.2 s, R0021 2.0 s, R0053 476.2 s, R0004
9.2 s, R0100 2.4 s, C0065 3.5 s, P0005 16.3 s, P0007 30.2 s, P0013 1.2 s,
P0022 7.5 s, F0058 6.0 s, C0063 0.6 s, R0026 16.8 s, R0046 1.5 s, R0051
2.3 s, R0074 19.8 s, R0095 5.2 s, **F0072 973.0 s**, **F0085 642.2 s** — every one
`SUPPORTED_CORRECT`, "all checks passed", plus P0020 itself
`SUPPORTED_CORRECT (12.3s)`. **Gate OFF (the committed default): 10 spot
cases, all unchanged** — C0058 109.7 s, F0060 6.4 s, R0063 57.6 s, P0006
8.3 s, R0038 1.6 s, R0021 3.3 s, P0013 1.6 s, P0022 2.9 s, C0065 4.3 s all
`SUPPORTED_CORRECT`, and P0020 `ERROR (13.3s)` with the new honest text. The
default path's only change is the wall's wording and the read-only probes.

`cargo test -p yang-rs --release --no-fail-fast`: **76 binaries, 1512 passed,
0 failed** (lib 1073 passed / 2 ignored). **Corpus NOT re-measured; the flip
is owed.**

**Pins.** `crates/yang-rs/src/tests_unit/s1_self_touching_loop.rs` — the
production classifier on both shapes it must tell apart: a doubled excursion
reads `(2 edges, area2 = 0.0)` with the complement carrying the whole square;
a figure-eight reads `(4 edges, |area2| = 2.0)`; a vertex off the loop reads
`None`; and the end-to-end spur fixture requires the wall's text to name the
SLIT. Mutation-checked — a classifier returning a constant area fails three of
the five (`a_doubled_excursion_classifies_as_a_zero_area_slit`,
`a_figure_eight_classifies_as_a_two_region_pinch`,
`a_loop_that_returns_to_one_point_is_a_typed_pinch_stop` all FAILED). The
corpus pin keeps `("P0020", Category::Error)` while the gate is off; the flip
moves it.


---

**The second half — N77, the per-face seam anchoring (2026-10-03 night).**
The "open step" above is closed, and the framing in it was slightly wrong in a
way worth correcting: the defect is **not** specific to a rim CYCLE. PASS 1
pins BOTH rims of every pair it resolves (a rim shared by two laterals must
emit ONE closed edge), and PASS 2 never moves a pinned anchor, so ANY band
reaching PASS 2 with both rims pinned at different azimuths keeps the annular
form — which happens whenever the pairing faces INTERLEAVE with the
non-pairing ones along a run of rim-sharing bands. P0019's five-band genus-1
ring is the extreme case; a four-band CHAIN reproduces it (the new pin's `ring`
fixture: PASS 1 pairs faces 0 and 2, pins four rims, and face 1 then sees
|Δaz| = 2.51327412287182916e-1 rad between two pinned anchors).

**PASS 1C** (`crates/kernel-v2/src/recover.rs`, inserted after PASS 2 as one
gated block, so with the gate off nothing above it changed):

1. **Union** the two rim chains of every lateral candidate whose rims are
   verifiably coaxial with its own axis — both rim normals ∥ the axis, both rim
   centres on one axis-parallel line. That is what makes "the component's seam
   direction" a well-defined radial direction for every rim in it; a band
   failing the check joins nothing and keeps the ordinary greedy path.
2. **One seam DIRECTION per component**, as a frame-free unit radial vector ⊥
   the component axis — not an azimuth, because the bands of one component may
   report their axis with EITHER sign (P0019's five cones alternate ±ẑ) and
   `ortho_basis(+ẑ)` / `ortho_basis(−ẑ)` are different frames. Chosen, in
   order: (1) a PINNED rim's anchor (PASS 0's torus bands), two pinned rims
   disagreeing being a component refusal, verbatim per the SI5 rule; (2) an
   already-anchored COAXIAL lateral of the same output, keeping PASS 2's C0117
   cross-lateral phase coherence; (3) the component's FIRST NATURAL SEAM — the
   lowest-face-index band whose rims already retain an azimuth-aligned vertex
   pair (PASS 1's own predicate), at that pair's rim-a vertex, so a band PASS 1
   would have paired keeps its own existing feet exactly; (4) else that scan's
   smallest-|Δaz| rim-a vertex.
3. **Anchor every rim of the component there** — an existing vertex within
   `band` (`existing_foot`'s own predicate) or the exact minted foot
   `c + r·dir`, which lies on the circle both adjacent surfaces declare.
4. **Per band, verify the ruling** to the validator's own
   `cyl-seam-not-ruling` bound (`SEAM_RULING_TOLERANCE` = 1e-12, the F11
   lesson). A band whose two rims still disagree is REFUSED and keeps the arc
   fallback: recovery is a pure rewrite with no error channel by design (P9 —
   `from_yang_brep` is the single authority on a malformed output), so the
   refusal is conservative here and loud one layer down where
   `validate_*_face` names the face. `KV2_RECOVER_PROBE` prints the measured
   offset and the component for every band either way.

Measured on P0019 (`KV2_RECOVER_PROBE=1 YANG_SEAM_COMPONENT=1`, release) — all
five bands seam, every one of them a ruling three orders inside the bound:

```
[recover-probe] pass1c component 4 face 0: off=0.00000000000000000e0 tol=9.99999999999999980e-13 -> seamed
[recover-probe] pass1c component 4 face 1: off=3.64200648169714843e-17 tol=9.99999999999999980e-13 -> seamed
[recover-probe] pass1c component 4 face 2: off=3.64200648169714843e-17 tol=9.99999999999999980e-13 -> seamed
[recover-probe] pass1c component 4 face 3: off=2.88796976369154685e-17 tol=9.99999999999999980e-13 -> seamed
[recover-probe] pass1c component 4 face 4: off=1.27195530643449169e-17 tol=9.99999999999999980e-13 -> seamed
P0019: SUPPORTED_CORRECT (0.3s) — all checks passed
```

**Oracles adjudicated** (`EXACT_CELLS=128,256,512,1024 EXACT_PHASE=0.5,0.25
EXACT_KERNEL=1 … one_case_ladder`): the lattice is stable at every rung and
both phases — components 2, `boundary_chi` 2, two bodies on all eight readings
— and the 1024-cell totals are 1.216869e0 (phase 0.5) and 1.216863e0 (0.25),
mean **1.2168660e0**, against the kernel's tessellated **1.214852e0** = rel
**−1.66e-3**, the inscribed-lathe chord deficit. `euler_target` is
hand-adjudicated to **0**, NOT the generator's 2: the χ oracle reads the MAIN
body's mesh only and Main IS the genus-1 cone-band ring (one shell,
V 355 − E 1065 + F 710 = 0) — the lattice's 2 is the SUM over both components
(0 + 2), which is what `expected_volume` compares against. `derived_meta`
cleared; `expected_volume` 1.216866 at `expected_volume_tol_rel` 3e-3.

**GATED on `YANG_SEAM_COMPONENT=1|on`** — it moves minted seam feet, and
therefore render phase, for every canonical band with a rim-sharing neighbour,
so the `full_corpus_categorized` proof and the flip to
always-on-with-a-kill-switch (the N75 shape) are OWED. The category pin in
`assay_kv2.rs` therefore stays `Error`, which is what the default build
measures; the flip moves it.

**Sharers re-judged, ONCE PER MODE** (release `single_case`,
`ASSAY_CASE_TIMEOUT_SECS=900`, through the compiled assay binary at 6-way
parallelism; **no corpus run** — the orchestrator owns the flip proof). The set
is EVERY revolve customer in the corpus (87 cases, `"kind": "revolve"` in the
metas), which already contains the whole named sharer set (R0004, P0004, P0005,
R0003, R0049, C0107, C0108).

| mode | SUPPORTED_CORRECT | EXPECTED_ERROR | ERROR |
|---|---|---|---|
| gate OFF | 81 | 2 (F0074, R0027) | 4 (C0107, C0108, C0109, P0019) |
| gate ON | 82 | 2 (F0074, R0027) | 3 (C0107, C0108, C0109) |

**Exactly one move: P0019 `ERROR → SUPPORTED_CORRECT`. Zero regressions, and
every ERROR row keeps its text verbatim.** Named rows, both modes:
R0004 SUPPORTED_CORRECT (6 s off / 4 s on), P0004 (2 / 2), P0005 (18 / 14),
R0003 (105 / 120), R0049 (9 / 5), C0107 ERROR (1 / 0), C0108 ERROR (0 / 0),
C0109 ERROR (0 / 0). The four heaviest rows sit inside the OFF run's own
spread — R0085 983 → 1083 s, R0044 760 → 714 s, R0019 604 → 575 s,
R0053 587 → 547 s at the same 6-way parallelism — so the component pass has no
measurable cost at corpus scale. Byte-identity with the gate off is **structural, not sampled**:
`component_mode` false leaves `in_component` all-false (PASS 1's loop
unchanged) and `seam_components` empty (PASS 1C does not execute).

**Pins.** `crates/kernel-v2/tests/n77_component_seam_anchoring.rs`. Both
fixtures are a lathe through a REAL boolean — an end-shave subtract of the
`axial < 0.1` slab — because a strictly AABB-disjoint union does NOT reach
recover at all: task #134's passthrough skips yang entirely, which is how an
earlier draft of this pin passed while proving nothing.

* `a_rim_run_that_defeats_the_greedy_order_converts_under_component_anchoring`
  — a 4-edge all-oblique closed profile revolved a full turn about an external
  axis. RED→GREEN: gate off it raises P0019's wall VERBATIM
  (`CurvedGeometryMismatch { face: FaceId(11), reason: "cone face with inner
  loops is outside the KV6c vocabulary" }`); gate on it assembles, validates,
  carries exactly ONE ring (the shaved cap's inner rim — a band still annular
  would add one), and its faceted volume sits just below the closed-form
  Pappus `21.5π − π·4.796296296296296e-2`.
* `a_rim_chain_the_greedy_order_already_handles_keeps_its_solid` — the barrel
  washer (two cone bands at a shared rim, inner cylinder, two annular caps),
  the rim-CHAIN no-regression half. Deliberately NOT bitwise: the component
  rule picks a different representational azimuth, so minted feet DO move.
  What may not move is the SOLID — identical V/E/F/R census, volume within
  1e-9 relative, both just below `(8/3)π − π·8.008333333333333e-2`.

Mutation-checked both ways: neutering `seam_component_mode()` to `false` fails
the GREEN half with the verbatim KV6c wall; widening the per-rim reuse band
from `band` to `1e9·band` (so a rim reuses a far-off vertex instead of minting
the exact foot) makes the step-4 ruling check refuse and BOTH fixtures fail
with the same wall — the designed refusal firing, not a silent pass.

`cargo test -p kernel-v2 --release` green (66 binaries, 823 passed, 0 failed);
`smoke_corpus_boundary_categories` PASSES in 646.4 s with the P0019 row still
pinned `Error`, which is the gate-off default this commit ships. Clippy
`--all-targets -p kernel-v2 -p test-harness -- -D warnings` and
`cargo fmt --check` clean. **Corpus NOT re-measured; the flip is owed.**
#### P0020 — ANCHORED 2026-10-03 (night): the face is honestly PINCHED; the wall is `yang_tangency_pinch_split` §0b, not a twin

**Anchor, written before any code changed.** The triage row's reading ("two
coincident loop vertices" ⇒ a twin / mirrored-split-point family, the M8
ULP-twin arc-mirror class the sprocket pin once hit) is **WRONG**. Nothing
here is a ULP twin, nothing is sub-resolution, and the sprocket
`sprocket_bore_with_coplanar_caps` pin does NOT share the mechanism — that one
was fixed by rim-override PROVENANCE on 2026-09-21
(`specs/m8_rim_override_provenance.md`), has been un-quarantined since, and is
a Stage-0 overlay story; this is a Stage-4/6 one.

Measured, with the probes named at the end of this section:

1. **The wall.** The SECOND Intersect rejects its own operand A — the first
   Intersect's output — inside `BRep::new`'s eager Stage 1,
   `tessellate_lateral_holed_cdt` on **face 0**: the cylinder lateral
   (`Cylinder { axis_point (0,0,0), axis_dir (0,1,0), radius
   0.05545100572570601 }`), a BOUNDED partial patch (Slice A: zero encircling
   loops, no inner loop) whose outer loop is **234 edges = 230 Ellipse + 4
   Circle** — the gear flank planes' sections of the cylinder.
2. **The duplicates (`YANG_HOLED_DUP_PROBE`).** TWO pairs, each coincident
   **bit-exactly in WORLD space (|Δ| = 0e0)**, not merely in the chart: loop
   vertices `g41`/`g43` at
   `(0.042710553480299125, 0.08758653930292547, 0.035364143668393674)` and
   `g46`/`g48` at
   `(0.042847645034476245, 0.08772606553522298, 0.03519791685585673)`. Both
   lie on the cylinder exactly (√(x²+z²) = 0.0554510057…). Their arc-chain
   midpoints (`g583`/`g584`, `g588`/`g589`) coincide too, because the two arcs
   are one curve traversed both ways.
3. **The structure is a SPUR, not a crossing.** The loop runs
   `g41 → g42 → g43(≡g41)` and `g46 → g47 → g48(≡g46)`; the loop-window probe
   measures the excursions at **6.155e-6** and **2.507e-6**, and loop edges
   41/42 carry the SAME `Ellipse` (same centre, major axis, both radii) with
   **opposite `normal` sign** — one curve traversed out and back. Edges 46/47
   likewise. So the face's boundary touches itself at a point and the chart
   carries two bit-identical `(u, v)` entries.
4. **The producer, bisected (`YANG_COINCIDENT_PROBE`, a new per-checkpoint
   census of distinct mesh vertices at bit-identical positions).** The
   emitting Stage-4 pass (the second one, 1513 verts — the §4.3.3 density
   guard re-runs the op) reads **0 coincident groups** at `s4-entry`,
   `after-reloc`, `after-453-sweep`, `after-3c-merge` and `before-validate`,
   and **2 groups** immediately after `(4a2)` `split_pinch_vertices` (1515
   verts). `YANG_EDGE_PINCH_PROBE` names both sites:
   `v1012 edge (1012,1015) CERTIFIED (len=2.507e-6)` and
   `v1033 edge (1033,1036) CERTIFIED (len=6.155e-6)`, then "4a2 split 2 vertex
   copies". The copies inherit the original's relocation `t` and survive
   compaction into the emitted `689`/`1081` and `704`/`1082`.
5. **So the split is RIGHT and the band hypothesis is REFUTED.** A
   sub-resolution refusal was written, measured and reverted: the pinch
   contacts are 2.507e-6 and 6.155e-6, i.e. **25× and 62× the paper's single
   distance tolerance** d_p = 1e-7 (`refs/text/yang2025_hybrid_boolean.txt:
   745-748`, §5: "The distance tolerance in our paper is uniformly set to 𝑑𝑝
   and is specified as 10⁻⁷ in our experiments"), so they are genuine
   tangential contacts of real extent and the §0a certificate is correct to
   split them. The gate did not fire and the case was unchanged — recorded so
   no later session re-tries it. The sub-`d_p` edge census reads **0** on the
   emitted mesh at every checkpoint, and `YANG_KV15B_PROBE` puts the shortest
   §4.3 candidate segment at **2.115e-7**, above its own band: there is
   nothing for a collapse to own.
6. **Where each contact point came from (`YANG_I1D_RELOC_PROBE`, now printing
   the Stage-4 ENTRY position next to the destination).** Each is reached by
   TWO relocations: the §4.5 ellipse arm (`stage4_correct.rs` L12277) finds a
   vertex ALREADY exactly on the section ellipse (`entry == pos`, so
   `rho ≤ TAU_WORK` and it does not move), and the PR-KV9 ellipse×ellipse
   junction arm (L12458) brings a second arrangement vertex **3.33e-6** away
   onto the exact junction. The `PR-KV9` junction-twin collapse cannot see the
   pair: its group is drawn only from `vert_ell_junction.keys()`, so the
   ellipse-arm occupant is not a "twin" by that population
   (`YANG_KV9_TWIN_PROBE`, new, reports exactly that — and reports it EMPTY
   here, because at that point the two are still ~5e-15 apart, not yet
   coincident). That narrowness is real and recorded, but it is not this
   defect: the two vertices are the two SHEETS of one pinch, and merging them
   would delete the pinch the solid actually has.

**Therefore P0020 is the FIRST corpus customer of
`specs/yang_tangency_pinch_split.md` §0b**, whose own text already names the
unfinished half: *"the next increment is Stage-6 emission, not more mesh work.
The split sheets have to become separate FACES with their own edges and
loops."* The mesh-level split is done and certified; Stage 6 still emits both
sheets into ONE face, so the emitted B-Rep face loop visits one position twice
— which kernel-v2's 2-manifold face model cannot carry and Stage 1's
polygon-with-holes chart cannot triangulate (the domain is two closed regions
meeting at a point, and the zero-width slit between them carries boundary
chains the neighbouring flank faces also use, so neither dropping the slit nor
paving it is faithful). §0c's "known fragility, named and not fixed" is the
render-side twin of this; P0020 is the B-Rep-side one, and §0b now has a
corpus case. Deviation **N74**.

**What LANDED (a P10 net, not a conversion).** The wall was `cherchi-rs`'s
`duplicate (coincident) loop vertex in CDT input` wrapped in
`MalformedTopology` — loud, but naming neither the pair, nor the pinch, nor
the producer, which is why the row read as a twin family for a day. Stage 1
now refuses the same input one layer earlier, typed:

```
Stage1SelfTouchingLoop { face, vertices: (u32, u32), point: [f64; 3] }
```

raised only when the two colliding chart entries are **bit-identical in world
space** (a chart-only collision keeps the old CDT path — no over-claiming).
Verbatim, before and after:

```
before: BooleanFailed("yang-rs rejected the converted input B-Rep: yang-rs: malformed B-Rep topology: face 0: holed lateral CDT failed: duplicate (coincident) loop vertex in CDT input")
after:  BooleanFailed("yang-rs rejected the converted input B-Rep: yang-rs: Stage-1 boundary loop of face 0 touches itself — distinct vertices 583 and 584 occupy the same point (4.271228925179577e-2, 8.75879753493436e-2, 3.536204720973056e-2), so the unrolled chart is self-touching (a PINCHED face: the Stage-4 edge-pinch split's sheets were emitted as one face, spec yang_tangency_pinch_split §0b)")
```

**Verdict: `P0020: ERROR (5.9s)`** — same category, honest text. It stays an
ERROR row until §0b lands.

**The remediation, and why it is NOT landed here.** The right wall is
producer-side: Stage 6 should either emit per-SHEET faces (§0b) or refuse to
emit a face loop that visits one position twice. The refusal alone would move
P0020's failure to the FIRST Intersect — more honest — but C0058 and F0060 are
SUPPORTED_CORRECT **because** the pinch is tolerated downstream, so a
producer-side gate is a corpus-wide flip that cannot be landed in a session
which may not run the assay (the same disposition N69 took the same day).

**Pins.** `yang-rs/src/tests_unit/s1_self_touching_loop.rs` — a bounded
unit-radius cylinder patch whose top boundary carries a generator spur out to
a tip and back. With the two spur bases bit-identical it must read
`Stage1SelfTouchingLoop { face: 0, vertices: (3, 5), point }`, the point
bit-equal to the shared base; mutation-checked — with the gate disabled the
fixture reproduces P0020's ORIGINAL text verbatim (`duplicate (coincident)
loop vertex in CDT input`), so the fixture is a faithful minimum and the gate
is what changes it. The companion pin moves the second base 5e-4 rad round — a
thin NOTCH, not a pinch — and requires it to tessellate with all seven
boundary vertices present, so the gate cannot become a proximity band. The
corpus pin in `smoke_corpus_boundary_categories` keeps
`("P0020", Category::Error)` with the anchor in its comment.

**Sharers re-judged** (no corpus run; release `single_case`,
`ASSAY_CASE_TIMEOUT_SECS=900`, host load ≈ 33-44 so wall times are inflated).
28 cases: every KV14 holed-lateral customer, every pinch-split customer, the
M8 coplanar rows, and every open P-series ERROR row. **ZERO moves.** The 24
CORRECT stay CORRECT — C0058 61.9 s, F0058 1.4 s, **F0060 4.5 s**, R0038
1.1 s, R0063 18.7 s, P0006 4.4 s, R0070 41.6 s, F0064 48.8 s, R0021 1.9 s,
R0026 4.5 s, R0046 0.6 s, R0051 1.5 s, R0053 349.5 s, R0074 17.7 s, R0095
3.9 s, R0085 797.1 s, R0004 4.7 s, R0100 1.6 s, C0065 2.8 s, C0063 0.5 s,
P0005 13.5 s, P0007 28.7 s, P0013 2.3 s, P0022 3.6 s — and the four ERROR
rows keep their own text verbatim (P0017 `ring rejected by CDT`, P0019
`full-circle edge sense is underivable`, P0021
`SelfIntersectingBooleanOutput { penetrations: 3 }`, P0020 the new typed
pinch text). C0058 and F0060, the two cases the pinch split exists FOR, are
the decisive controls: both still SUPPORTED_CORRECT, so the gate touches no
tolerated pinch that downstream actually survives. `cargo test -p yang-rs
--release` is green (1061 lib + 29 binaries, 0 failed); clippy
`--all-targets -p yang-rs -- -D warnings` and `cargo fmt --check` clean;
`cargo test -p kernel-v2 --release --no-fail-fast` green (40 binaries, 0
failed); `cargo test -p test-harness --test sprocket_kv2 --release` 4 passed /
0 failed, `sprocket_bore_with_coplanar_caps` included — the pin this row was
once suspected of sharing is green and un-ignored. **Corpus not
re-measured.**

**New instruments, kept** (read-only, byte-identical unset):
`YANG_COINCIDENT_PROBE` — per-checkpoint census of distinct mesh vertices at
bit-identical positions AND of sub-`d_p` mesh edges, wired at `s4-entry`,
`after-reloc`, `after-453-sweep`, `after-4a2-pinch-split`, `after-3c-merge`,
`before-validate`, the Stage-5 driver's `s453` / `fig11` / `fold-merge` /
`construct` / `kv15b` / `s194` sites, and `s6-emit`. It is the natural first
question for the whole coincident-output-vertex family — "which checkpoint
minted it?" — which here it answers in one line.
`YANG_HOLED_DUP_PROBE` — the colliding chart pair with owner edges, world
positions, |Δ|, and the loop WINDOW (neighbours and their distances) around
each, which is what separates a pinch from a doubled chain or a chart aliasing.
`YANG_KV9_TWIN_PROBE` — junction-arm twin groups plus any co-positioned
occupant OUTSIDE that population.
`YANG_KV15B_PROBE` — every §4.3 candidate segment within 10× its band, with
the verdict (`COLLAPSE` / `SKIP over band` / `SKIP exact-zero (B3)`).
`YANG_EDGE_PINCH_PROBE` now prints each certified/refused pinch edge's LENGTH,
and `YANG_I1D_RELOC_PROBE` each relocation's Stage-4 ENTRY position — two
relocations landing on one point are a defect only if they STARTED as two
distinct model points, and the destination alone cannot say so.

### Four findings RETIRED, with reasons

| finding | why it is not promoted |
|---|---|
| `cone periodic strip (2 encircling rims) not yet supported (KV14 Slice E holed frustum band)` ×3 (indices 61, 85, 105; minima `convex4:boss convex4:rev convex6:boss convex4:cut` and `convex4:boss convex4:rev-cut convex4:boss`) | a DOCUMENTED deferred sub-slice, retired for the same reason on seed 1 |
| `GeomRef resolution failed: Output key Main not found` ×1 (index 9; minimum `convex4:boss convex4:boss convex4:∩ convex4:∪`) | not kernel geometry. Its 3-op prefix (the two bosses and the Intersect) judges **SUPPORTED_CORRECT with ZERO bodies**: the Intersect's operands are disjoint, it annihilates the model, and the only loud symptom is the NEXT op's GeomRef failure. See the harness note below |
| `boolean_union … RelocationCrossedCarrierVertex` ×1 (index 169; minimum `convex4:boss nonconvex9:rev circle:boss`, 3 ops) | same error TEXT as P0015, reached through the auto-union path instead of an explicit subtract. Recorded here so a later session can promote it if P0015's conversion misses it. **CLOSED 2026-10-03 (evening): P0015's conversion carries it** — `PROSPECT_CANDIDATE=…/X00000002-00169-min prospect_judge` reads SUPPORTED_CORRECT (2 bodies, χ 4, volume 1.516515e-7) |
| `boolean_union … TessellationFailed "ring rejected by CDT"` ×2 (indices 86, 140; minimum `circle:boss convex7:cut convex6:boss`, 3 ops) | same error TEXT as P0013, reached through the auto-union path. Recorded for the same reason |

### The two TIMEOUTs are one shape: a 0.74 M-triangle operand in Stage 2

Indices 16 and 78 both burned the whole 900 s CPU budget and left **no
candidate files at all** — not even a lineage — so the report line carried
`steps: 0` and an empty summary and named nothing re-runnable. Re-running each
child by hand under `YANG_FACE_CENSUS=1` (so each tessellation prints) shows
the identical shape:

- a GEAR REVOLVE operand with **530 (index 16) / 586 (index 78) cone faces**
  is tessellated twice — once at ≈ 192 tris/face (≈ 0.10 / 0.16 M triangles),
  then again at ≈ 1 340 / 1 260 tris/face, giving **710 200 / 740 880
  triangles**;
- the other operand is a 9- or 6-face plane body of 24 / 12 triangles;
- `YANG_INPUT_SELFX_PROBE=1` completes on both (`A: tris=740880 improper=0
  unresolved=0`, `B: tris=12 improper=0 unresolved=0`), and then NOTHING else
  prints — no coplanar probe, no chart probe, no B-Rep probe.

That input self-intersection scan is the last step before
`backend.labeled_arrangement(mesh_a, mesh_b)` (`crates/yang-rs/src/boolean.rs`,
"(1) Stage 2: full labeled arrangement"), so **the spin is inside the Stage-2
exact labeled arrangement on a 0.74 M-triangle operand**. It is not merely
"slow by a constant": index 78 re-run with no CPU budget at all was still inside that
call at **2 542 s CPU** (43 min wall, this box) when it was stopped by hand —
2.8x the budget that reported it as a TIMEOUT.

Neither is promoted into the corpus: a case that cannot be judged inside 900 s
would add that cost to every assay run, and the right first step is the
cost of the arrangement on a gear revolve's conical bands, not a pinned
verdict. The TOOLING gap is fixed in the same commit:
`judge_generated` now writes `<id>.lineage.json` BEFORE the build, so a
build-phase timeout is re-playable through `PROSPECT_RECIPE` and minimizable
like any other finding.

### Two harness defects the run exposed (not kernel findings)

1. **An empty document reads SUPPORTED_CORRECT.** Censusing the live body
   count of all 172 CORRECT candidates (one `prospect_judge` measurement per
   candidate) found **4 with ZERO non-empty bodies**: indices 53, 84, 111 and
   199 — and every one of them ends in an `∩` (Intersect combine) whose
   operands are disjoint. 2.3 % of the CORRECT column is "the chain
   annihilated itself", which the categorizer cannot currently distinguish
   from a correct result. (Index 133 could not be measured inside 120 s.)
2. **The exact chain's cut auto-reversal is a bbox proxy for a B-Rep-vertex
   decision**, and when its own `tool_alone` reading would flip the verdict it
   emits a note and picks one anyway (`crates/test-harness/src/assay/
   exact_membership.rs`, "cut auto-reversal decided on the merged body").
   On seed 2 index 159 the engine's `FE_CUT_TRACE` said `reverse=true` and the
   chain had chosen `false`. It should DECLINE (`indeterminate`) in that case
   rather than flag a volume verdict it cannot stand behind.

## 2026-09-30 — P0008 / P0009 CONVERT: a curved face's boundary-only CDT may not carry an interior chord whose two ends lie on the same PLANAR neighbor (kernel-v2 render patch AND yang Stage 1); the seed-1 index-19 lineage re-minimized after P0005 was a SILENT WRONG plus its loud Stage-0 twin; canonical **310C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED** over 321 cases (release, 8 jobs, 900 s; wall 958.9 s; R0085 595.8 s, F0072 558.5 s, F0085 392.5 s; exactly two category moves — the new P0008 and P0009 rows — and zero detail moves; the first run's R0085 regression is closed by the visible-lift gate)

**The lineage.** P0005 was seed-1 index 19 minimized with a SQUARE revolve.
Re-minimized on the current kernel (26 verdicts) the same lineage is
`convex4:boss convex5:rev gear10:sym convex4:boss` (a PENTAGON revolve —
its cone faces have half-angle 0.085 rad; the gear plane is 7.6° off the
cone axis, so the flank planes cut the cone in ELLIPSE arcs), still
`reassembled output would be non-2-manifold` on the last auto-union, site
(`NONMANIFOLD_SITE_PROBE`) **`i6-edge-overuse` fwd=2 rev=1 on INPUT A**:
16 edges of the chained body's cone face against four gear-flank planes,
identical on the un-minimized document (no minted contact), ×1e-3
identical, ×1e3 a loud `LocalRefinementRequired`. Its 3-step PREFIX
(`convex4:boss convex5:rev gear10:sym`, another rounding of the same
steps; 19 verdicts) is a **silent `wrong[watertight_mesh]`** — six render
edges with FOUR incident triangles — and at other roundings reads CORRECT.
Index 30 (the old "patch triangulation folded — KV9-F2" lineage) is
CORRECT on the current kernel (3 bodies, χ 6, oracle-covered): closed.

**Anchored** (new: `ASSAY_WATERTIGHT_PROBE=1` prints, per unpaired residue
edge, the OWNER triangle and face — `HybridComplex::residue_owners`;
`KV2_PATCH_CHAIN_PROBE=300`, `KV2_EARCLIP_PROBE`, `KV2_OUT_CURVE_CENSUS`):
every count-4 edge is a chord a–b where a, m, b are three CONSECUTIVE
samples of one `EllipseArc` on cone face 300 (the revolve's cone remnant
by its end cap, one loop of eleven ellipse pieces) shared with a flank
plane (484/501/503/505). The cone's unrolled-chart ear clip emitted the
boundary-only ear [b,m,a] and the plane's CDT emitted [a,m,b] — three
points of a planar curve span a triangle IN that curve's plane, so the
cone's flat render of its sliver coincides with the plane's ear exactly.
Splitting the ears alone left ONE count-4 edge: the chord a–b survived as
an interior diagonal of BOTH faces' triangulations (cone [a,y,b]+[z,a,b],
plane [b,x,a]+[P,b,a]) — the rule is on EDGES, not triangles: an interior
chart edge whose two ends both lie on one planar neighbor renders as a 3D
segment inside that neighbor's face. Not the P0007 chord class: the
census shows 1018 `HyperbolaArc` + 26 `EllipseArc` half-edges and only
the ten revolve-cap generators as plane × curved `LineSegment` chords.
One boolean later yang Stage 1's own boundary-only cone CDT emits the
same ears/chords, and Stage 0's input check reports the doubled compact
triangle (`source [(A,232),(A,2481)]`) as `i6-edge-overuse`.

**Fix** — the same combinatorial rule in both tessellators, no constant,
no band. kernel-v2 `tessellate/developable.rs` (the P0008 refinement
criterion): every boundary node is tagged with the planar face across the
half-edge(s) it lies on (loop origins carry two, samples one, boundary
sub-edge splits inherit the tags common to their ends); an interior chart
edge whose ends share a tag is split at its `Interior` midpoint — the
on-surface lift — with no LEPP walk (a boundary split lerps on the chord
and stays in the plane), both incident triangles conforming; the minted
node is untagged, so one split per edge terminates. yang-rs
`stage1_tessellate/planar_neighbor_chords.rs`: `edge_planar_faces` (the
B-Rep's per-edge planar faces, computed once in the Stage-1 driver and
threaded through `tessellate_lateral_face` / `tessellate_cone_face`),
`vertex_planar_tags` from `loop_polyline_attributed`, and
`split_planar_neighbor_chords` on the holed-lateral CDT's final triangles
(both kinds, both paths) — the midpoint lifted with azimuth and axial
coordinate averaged and radius linear in the axial coordinate (exact for
cones and cylinders), a `BRepFace` source of the face. **Pins:** kernel-v2
`tests/p0008_coplanar_neighbor_edge.rs` (the exact 3-step geometry through
the `Kernel` trait; no exact-bit render edge used by more than two
triangles — RED before, six edges × 4), yang-rs
`tests_unit/s1_planar_neighbor_chords.rs` (the split, the two non-cases,
the tag tables), smoke pins `P0008 → SupportedCorrect`, `P0009 →
SupportedCorrect` (corpus 319 → 321). **Adjudicated** from the kernel
readout under the in-line exact-membership oracle: two bodies each (the
first boss never merges), main body one shell χ 2, volumes 8.5486e8 /
1.97727e9 (tol 2e-3). **First full run moved R0085 CORRECT → ERROR**
(`patch triangle below render resolution`, face 1764, `KV2_SUBRES_PROBE`):
the flagged chord ran along a near-flat cone's seam generator u = 0 —
three nodes on one straight surface line — so its on-surface midpoint had
zero lift and the split minted the collinear needle the emit gate rejects.
The kernel-v2 criterion now splits only when the lift exceeds the render
height floor (the emit gate's own floor; a chord ON the surface overlaps
the neighbor below resolution already); R0085 back to CORRECT. Torus and sphere patches have their own
tessellators and are NOT covered by the rule — a plane × torus section is
a quartic (`SurfacePair`), a plane × sphere section a circle straight in
neither chart; the next document that shows a count-4 residue there names
its customer.

## 2026-09-29 (later) — P0007 CONVERTS: the §4.4.2 carried-edge restoration admits `Ellipse` input edges, so a re-entered oblique plane × cylinder boundary leaves as an ellipse arc instead of mesh-density chords; canonical **308C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED** (release, 8 jobs, 900 s; wall 1206.8 s; R0085 729.4 s, F0072 713.0 s, F0085 466.7 s; exactly one category move — P0007 — and zero detail moves)

**Anchored** (`KV2_SELFX_SITE_PROBE` extended to print both faces' loop
curves; new `KV2_OUT_CURVE_CENSUS` per-op output curve census;
`YANG_STAGE0_DUMP_DIR`; `YANG_434_OUT=census`): the penetrated face 69 is
the hexagon boss's flank plane, whose boundary on cylinder 1 (face 47) is
a 4-chord `LineSegment` polyline where a plane × cylinder ellipse arc
belongs; the hexagon union's own output carried those boundaries as 22
`EllipseArc` half-edges, and the square union re-entered them (KV14
ellipse re-entry sampled them fine) but emitted them as 200 `Line`
half-edges — the `YANG_434_OUT=census` rows read `carried=none` for all
114 deep same-input Plane×Cylinder chords because the restoration's
candidate set was `Circle` only (the spec's own "the census names any
further kinds if they appear"). The render sampler drew the flank along
the 3D chord and the cylinder along its chart; they cross by ≈ 1.8e-6
against the 2.7e-7 band. **Fix** (spec `yang_434_output_chord_refinement.md`
"The ellipse arm"): `Ellipse` candidates with the circle branch's
certification in the ellipse's own parameter; circle branch byte-identical.
**Pins:** `tests_unit/s434_output_restore.rs` (ellipse typed / off-curve /
wide sweep), kernel-v2 `boolean_chains::ellipse_bounded_tunnel_reentry`
now asserts ellipse SURVIVAL (RED before: 0 of 16), smoke pin `P0007 →
SupportedCorrect`. **Harness:** the explicit Union `BooleanCombine` is a
`BodyMerge` in the exact-membership reader and a skipped operand in the
topology instrument (both were NotCovered); `truncate_ops` keys sketches
by the Sketch FEATURE id too. **Adjudicated:** exact-membership ladder
STABLE (one component, χ_solid 1; 6.4349/6.4465/6.4448e-9 at
256/512/1024) vs the kernel's one body, χ 2, 6.4452e-9; the Cherchi
sidecar certifies through the hexagon union (genus 0) and declines the box
union by its rational-evaluation limit. The un-minimized index-16 lineage
converts too. **The P-series ERROR tail is EMPTY**; next: new
`prospect_run` seeds, and re-minimize the index-19 / index-30 lineages.

## 2026-09-29 — P0006 CONVERTS: the periodic strip's seam meridian is now one the ribbon can OPEN at (one crossing per encircling loop, no window straddle, a simple ribbon), rescued widest-first when the window-gap scan's choice is not; canonical **307C / 0W / 8E / 4EE / 0T + 0 UNSUPPORTED** (release, 8 jobs, 900 s; wall 1143.4 s; R0085 694.8 s, F0072 659.3 s, F0085 435.1 s; exactly one category move — P0006 — and zero detail moves)

**Anchored** (`YANG_SPLIT_PROBE`, `YANG_T133_PROBE`, `YANG_T145_PROBE`, an
offline segment-crossing scan of the dumped chart polygons): face 11 of the
op-5 operand is the circle boss's cylinder lateral, a periodic strip whose
LOWER encircling loop is the bottom rim with gear-tooth excursions
(intersection curves that double back in θ) and whose one window is the
square boss on the far side. The seam was read off the WINDOW vertices'
widest gap alone; it landed inside an excursion the lower loop crosses
THREE times, the `rem_euclid` unroll wrapped the excursion's far vertex to
the other end of the strip (u 227 between neighbours at u 18427 and 18803),
and the chart polygon crossed itself eight times. The un-minimized six-op
lineage (seed-1 index 35) failed one clause later: face 13 crossed the
meridian once per loop, but the ribbon's seam closure — the chord from the
upper chain's first vertex (u 1189) to the lower chain's (u 491) — ran
through a serpentine wall beside the seam (two crossings, both against that
chord). **Fix** (spec `yang_stage1_curved_holed_patch.md` "Slice B seam —
P0006"): a seam candidate is valid iff every encircling loop crosses it
exactly once, no window edge crosses it, and the ribbon it opens is simple;
the scan's choice is judged first (byte-identical when valid), else every
boundary-azimuth gap widest-first, else a typed STOP. **Pins:**
`tests_unit/s1_strip_seam_crossing.rs` (tongue + step fixtures, both
mutation-checked), smoke pin `P0006 → SupportedCorrect`. **Adjudicated** by
the Cherchi sidecar (`adjudicate_case`, `TOPO_SIDECAR=1`): one shell, genus
0 (χ 2), the kernel agrees; the exact-membership ladder is STABLE here
(components 1, χ_solid 1 at 128…1024 cells; volume 6.1361/6.1364/6.1311e11
at 256/512/1024) — one body, `expected_volume` 6.1311e11, tol 3e-3 (kernel
6.1305e11). Open P-series tail: P0007.

## 2026-09-28 (late night) — P0005 CONVERTS: the §4.4.1(a) edge split wound its halves GEOMETRICALLY and inverted a needle half; the halves now inherit the parent's winding combinatorially; canonical **306C / 0W / 9E / 4EE / 0T + 0 UNSUPPORTED** (release, 8 jobs, 900 s; wall 923.3 s; R0085 575.1 s, F0072 530.9 s, F0085 364.8 s; exactly one category move — P0005 — and zero detail moves)

**Anchored** (`NONMANIFOLD_SITE_PROBE`, `YANG_V_PROBE_NEAR` + direct
residuals, `YANG_STAGE0_DUMP_DIR`, `YANG_MESH_DUMP=1` checkpoint diff,
`YANG_LRR_PROBE`; full chain in spec
`yang_n2_stage4_cdt_mesh_updating.md` §5c.15): the doubled directed edges
(328,539),(539,563) sit on A's cone face 4 where B's flank plane 114
crosses the diamond's z = 500 rim; 539 and 563 are 2.67e-7 apart, UNMOVED
by Stage 4 and exact on the cone AND the plane to 1.7e-13 — minted
upstream, not by relocation, and every Stage-0/1/3 insert off-knob leaves
the site byte-identical. A's input tessellation carries TWO rim mints
3.045e-3 apart (the flank plane's rim crossing and a neighbouring face's),
each with its seeded generator down to the z = 200 ring: a **3e-3 × 424
sliver quad** whose generator the plane crosses at 539 and whose diagonal
it crosses at 563. Legitimate geometry, three decades above
`MIN_FEATURE_SIZE`. Between `before-3d` and `before-validate` the
§4.4.1(a) simple arm dropped D = (539,562,563) (collinear by the 1e-9
identity, `h_over_l = 9.1e-10`) and split N = (328,563,562) at 539 on edge
(562,563); the half (539,563,328) is itself a needle (its inserted point
2.67e-7 from `c` on a 0.0087 edge) whose area normal is noise against
N's, and `orient_tri` inverted it — the fold the §4.4.3 gate stopped on.
**Fix** (`stage4_correct::split_tri_at_edge`): Yang Fig. 11(a) "split it
at q" is a topological operation — insert `b` into the parent's own
cyclic order between `a` and `c`; every other parent directed edge survives
verbatim, the split edge becomes the two-segment chain in the same
direction, the halves pair across `b–d`, watertight by construction with no
geometry consulted. Both arms (simple + `resolve_mutual_degenerate_pair`)
use it. **Pins:** `yang-rs tests_unit/s441a_split_winding.rs` (all six
parent rotations/windings; the P0005 needle at its measured coordinates
with the MUTATION CHECK that the retired proxy inverts it), smoke pin
`P0005 → SupportedCorrect`, meta adjudicated by the **Cherchi sidecar
reference** (`assay_topology_oracle adjudicate_case`, `TOPO_SIDECAR=1`):
one closed manifold shell, χ 0 — genus 1 (ring, gear and circle boss
overlap pairwise around a tunnel), matching the kernel's main body; both
lattice ladders are UNSTABLE on this grazing model (χ −6…+18 across rungs)
and are not the verdict. Two live bodies by the engine's merge rule (the
first boss never merges); volume = 6.4e6 exact + 2.6016e9 readout, tol
2e-3. **Harness repair on the way:** `volume_oracle_doc` keyed sketches by
the INNER sketch id — every prospector document read NotCovered by the
composition oracle and "operand 0 failed to build" in the topology
instrument; now keyed by the Sketch FEATURE id (as `rebuild.rs`), and
`isolate_operation_any_body` admits NewBody operands. **New signature, not
a customer of this fix:** the un-minimized seed-1 index 19 lineage STOPs
at a DIFFERENT site — `s4-halfedge-pairing` fwd=2 **rev=1**, a
three-valent edge on the slender pentagon-revolve cone between a
Line×Ellipse and an Ellipse×Ellipse junction; re-minimize it (the
number-stripped signature string does not separate it from P0005's).
Open P-series tail: P0006, P0007.

## 2026-09-28 (night) — P0004 CONVERTS: the Stage-4 conic × plane-pair corner joins the triple block's candidates; canonical **305C / 0W / 10E / 4EE / 0T + 0 UNSUPPORTED** (release, 8 jobs, 900 s; wall 926.6 s; F0072 534.2 s, F0085 370.7 s; exactly one category move — P0004 — and zero detail moves)

**Anchored** (`NONMANIFOLD_SITE_PROBE`, `YANG_S6_NONPLANAR_PROBE`,
`YANG_S5_FOLD_PROBE`, `YANG_V_PROBE=125..131`, `YANG_LRR_PROBE`; the
minimized P0004 and the un-minimized seed-1 index 30 lineage both): the
off-plane vertex of `s6-planar-loop-nonplanar` is a Stage-4 relocation of
a {A:Cone, A:Plane, B:Plane} corner — the crease of the previous union
(the revolve's cone against the second boss's y = 3 face) crossed by the
cutter's face. Its Stage-3 incidence is one cone × B-plane ellipse
(`vert_cone_ellipse`) plus one exact plane∩plane segment (`vert_pp_planes`,
counted zero toward the triple block's `n_maps`); the R0070 admission
paired the pp map with `vert_line` only, so the vertex scored one curve,
took the cone-ellipse arm and slid along the ellipse 1.23e-1 off A's plane
(pre-relocation it was ON the plane, `pre_dist = 0`). The P0003 boundary
domain certificate wrote nothing: a crease vertex that LEAVES its crease
is not a crease CROSSING. **Fix** (spec
`yang_stage4_conic_triple_junction.md`, top blockquote): `pp_conic_corner
= vert_pp_planes ∧ n_maps ≥ 1` admits the corner to the triple block
(exactly three surfaces, plane-pair line metric, domain certificate
unchanged); v128 relocates with ρ 2.83e-1 against gate 1.09. **Pins:**
kernel-v2 `tests/s4_conic_pp_corner_chain.rs` (RED without the admission —
mutation-checked — GREEN with it), smoke pin `P0004 → SupportedCorrect`,
meta adjudicated from the exact-membership readout (the reader now keys
sketches by the Sketch FEATURE id the way `rebuild.rs` resolves
`sketch_id`; prospector documents were silently NOT COVERED before).
**New signature, not a customer of this fix:** the un-minimized seed-1
index 30 (circle boss, non-convex 5-star revolve, square boss, 7-star cut
at scale 3.54) advances past the reassembly wall to kernel-v2
`boolean_subtract TessellationFailed { face 54, "patch triangulation
folded (inverted triangle) — KV9-F2" }` — the render tessellator, one
crate later; adjudicate it as its own finding (re-minimize under the new
signature from `target/prospect/seed-1/candidates/X00000001-00030.lineage.json`).

## 2026-09-28 (later) — the five un-promoted seed-1 prospector signatures ADJUDICATED: four PROMOTED as P0004–P0007 (loud kernel STOPs on generic geometry, each scale-invariant across three decades and, for the two reassembly STOPs, sited by `NONMANIFOLD_SITE_PROBE`), one RETIRED as an authored sub-floor gear (the A14.2 wall by contract; the generator now draws a circle below the floor); canonical **not measured separately — superseded by the night row above**

**Method** (spec `assay_prospector.md` §8, now written down there): each
finding re-judged on the current kernel (`PROSPECT_CANDIDATE=<stem>
prospect_judge` — none of the five moved with the P0001–P0003 fixes), its
smallest authored segment measured against `MIN_FEATURE_SIZE`, its recipe
judged at ×1e-3 and ×1e3 (a rescaled `.recipe.json` through
`PROSPECT_RECIPE`), and the reassembly STOPs run under
`NONMANIFOLD_SITE_PROBE=1` so the pin names a site, not a symptom.

| id | minimal recipe | STOP | site / scale behaviour |
|---|---|---|---|
| ~~**P0004**~~ | `convex4:boss convex4:rev(293°, oblique axis) convex4:boss convex4:cut` | ~~`boolean_subtract` "reassembled output would be non-2-manifold"~~ | ~~`s6-planar-loop-nonplanar`: face 13 vertex 127 off its plane by 1.2e-1 at scale 3.5 — a Stage-4 relocation left its planar face; identical at ×1e-3 / ×1e3~~ **CONVERTED 2026-09-28 (night)** — the conic × plane-pair corner (row above) |
| ~~**P0005**~~ | `convex4:boss convex4:rev(300°) gear10:sym circle:boss` | ~~auto-union "reassembled output would be non-2-manifold"~~ | ~~`s4-halfedge-pairing`: edge fwd 2 / rev 0 between A's cone face 4 and B's plane 114 — a Stage-4 membrane; ×1e-3 identical, ×1e3 ⇒ `LocalRefinementRequired`~~ **CONVERTED 2026-09-28 (night)** — the §4.4.1(a) split's geometric winding of a needle half (row above) |
| **P0006** | `convex4:boss convex4:boss circle:boss gear10:boss convex4:boss(oblique)` | auto-union rejects the INPUT: "Stage-1 chart polygon of face 11 crosses itself 8 time(s) (rim segment demand None)" | the accumulated body's face after the gear union cannot be charted; identical at ×1e-3 / ×1e3 |
| **P0007** | `circle:boss circle:boss nonconvex6:boss(oblique) convex4:∪` | `SelfIntersectingBooleanOutput { 47 × 69, penetrations: 4 }` | kernel-v2's output gate; identical at ×1e3, ×1e-3 hits the feature-floor wall |
| retired | `convex4:boss gear17:boss nonconvex9:boss convex4:boss` at scale 1.4e-4 | "face 602 is degenerate (zero-area / collinear)" | the 17-tooth gear at module 2.26e-5 m authors 2.6e-7 m segments — BELOW `MIN_FEATURE_SIZE`; the un-rounded 7-op candidate is SUPPORTED_CORRECT at ×100. Its ×10…×1000 form gives `NonManifoldVertex`, and that minimized to TWO SQUARE BOSSES whose 1-sig-digit coordinates put one box's lateral edge exactly in the other's cap: a 1-D contact, a legitimately non-manifold union (the 0-D-contact walls' class) — the minimizer's rounding MINTED it |

**Two harness defects closed / recorded:** `gen3::draw_profile` draws a
circle where a gear would author segments below 10 × `MIN_FEATURE_SIZE`
(`gear_draw_respects_the_input_feature_floor`; the rng stream is
untouched, so seeds reproduce); and the minimizer's 1-sig-digit rounding
can mint a coincidence that keeps a number-stripped signature — §8 step 1
now demands the cross-check against the un-rounded lineage.

**Corpus** (release, 8 jobs, 900 s): SCORE_DETAIL_PENDING

## 2026-09-28 — P0003 CONVERTED ⇒ 304C: two Stage-4 BOUNDARY-POINT relocations (B's end-cap rim across A's lateral face, A's top edge across B's torus) converged on exact roots OUTSIDE their faces' domains and nothing asked; the Yang §4.5 domain certificate (creases from the B-Rep edges, divider + extent, the §3t sign test) names both, the §4.5.2 ladder's d_ε/2 rung emits fire-free and is adopted (a hard STOP would convert five CORRECT gear cases the ladder cannot reach, so the certificate is trigger + inventory, not a wall); canonical **304C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED**

**Anchor** (`KV2_TORUS_PATCH_EDGES=22`, `YANG_MESH_DUMP=1`, a scratch
script over the exact geometry): output face 22's loop carried a vertex at
y = 0.0509928 — above the boss (y ∈ [0, 0.05]) — joined by a 1.8 mm
`LineSegment`. It is mesh v44, B's end-cap rim chord crossing A's lateral
face 4→5, which relocation moved from the chord (y 0.0497, on the lateral
plane) to the exact circle × lateral-plane root (on the torus to 7e-18, on
the 20° cap plane, y 0.051) — past the lateral face's top edge. Its
neighbour v15, A's top edge crossing B's torus facet at 20.29°, moved to the
exact line × torus root at 18.73° — inside the revolve's open (0°, 20°)
wedge, past the torus face's rim. The true junctions are J = rim circle ×
top cap (1.23 mm inside the top face from edge 4→5) and q₂ = top edge ×
end-cap plane; the B rim's chord sag is 1.15 mm, so at Stage-1 density the
rim appeared to leave the boss through the lateral face and the top edge
appeared to leave the cutter through the torus. `YANG_433_PHANTOM`:
CURVED-EDGE / UNSUPPORTED (no line × torus all-roots solver);
`YANG_451_*`: silent (the crossed corner is not a mesh vertex);
`YANG_S45_POP`: all zeros. `YANG_CHORD_REFINE` 2×, 4×, 8×, 16×: all
SUPPORTED_CORRECT.

**Fix** (spec `specs/yang_45_boundary_point_domain_certificate.md`, ledger
N66): the paper sends boundary points that fail "within their domains" to
§4.5.2 (Fig. 13's exclusion from §4.5.1); the missing piece was the
detection. `boundary_domain_postcondition` runs at the end of Stage 4 over
every moved vertex against every face it carries: creases from the
operand's B-Rep EDGES (`CreaseIndex::build` — plane×plane lines and
torus×plane rims, which the §3t surface-pair reconstruction could not
name), a divider plane + an extent per crease, the §3t sign test plus the
extent test (the step's crossing must lie on the crease within the step's
own reach). The fires are recorded; the op driver runs the §4.5.2 ladder
and adopts a rung that emits watertight with NO fire, else the natural
output stands (`stop` mode = the hard STOP, measured only: R0003 42 fires,
R0004, R0032, R0049, R0070 — gear operands whose sub-chord facet creases
are the §4.5.1 corridor family — would go CORRECT → ERROR for a defect they
survive; the certificate is trigger + inventory). Census on P0003:
v15 left B:2 across edge 1 (f −3.8e-4 → +1.6e-3), v44 left A:6 across edge
34 (f −3.0e-4 → +9.9e-4).

**Adjudication:** P0003 χ 2 (one ball), `expected_volume` = 2×10⁸-sample
Monte-Carlo over the exact membership, 1.2085e-4 m³ ± 1.3e-8 (the other
wedge convention cuts nothing, so the geometry certifies which wedge is
open); tol 3e-3 (the torus render mesh's inscribed-chord deficit, the P0002
precedent); `derived_meta` cleared; smoke pin moved to SupportedCorrect.

**Corpus** (release, 8 jobs, 900 s): canonical **304C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED**, wall 1163.3 s; exactly one category move (P0003 ERROR → CORRECT), zero detail moves. Inventory (every Stage-4 invocation): R0070 242, R0003 84, R0019 66, R0032 33, R0049 6, F0082 6, F0064 4, R0044 3, R0004 3, R0095 2, R0059 2, R0028 2, R0026 2, P0003 2, R0025 1 — fifteen firing cases, fourteen keep their natural CORRECT output. The `stop`-mode twin run: 299C / 12E (R0003, R0004, R0032, R0049, R0070 regress). Unit pins:
`tests_unit/s45_boundary_domain.rs` (7: the line divider, both P0003 fires,
the crease-rider exemption, an edge's extension on a non-convex face, the
opposite meridian of a rim plane, the crease index's neighbour pairing and
same-surface skip).

## 2026-09-27 (late) — P0002 CONVERTED ⇒ 303C: a Yang §4.3.3 Case-IV loop (a star tip clearing the cylinder by 0.24 mm under a larger facet sag) that inc-2 left MIXED because the per-claim verdict judged the EDGE (any root inside its segment) rather than the vertex's OWN root — the tip line's real far-side pierce vouched for its phantom near-side corner; judged on the own root the loop certifies and the §4.5.2 ladder converts it in one rung; canonical **303C / 0W / 8E / 4EE / 0T + 0 UNSUPPORTED**

Anchored before design: `KV2_RING_REJECT_PROBE=1` gave face 23's 16-point
ring (the cut's end cap), an offline clip of the star by the top cap gave the
true 9-gon — the ring's two extra wall-line vertices and its bow-tie at the
star tip were the defect's own quantity; `YANG_MESH_DUMP=1` (s4-entry /
after-reloc) showed v62 relocated from the facet crossing at x = −6.88 mm to
the exact root at −7.139 mm, BEYOND the cut's end cap at −6.970 mm, and
`YANG_433_PHANTOM=1` showed v62 VALID on the strength of the tip line's
other root (`t=0.101321(IN) t=1.010781(out)`). Spec
`specs/yang_433_case_iv_corner_phantom.md` §9; ledger N65 (RESOLVED).

**Fix:** `classify_claims` takes the post-relocation mesh positions; the
vertex's own root is the nearest exact root over every shared line edge, and
inside / endpoint are judged on it alone (`own_root_verdict`; two edge
records of one segment yield one root). No band: distinct roots are a chord
apart. The census rows now print `d=` per root and mark the own root `*`.

**Adjudication:** P0002 χ 2 (one ball), `expected_volume` analytic
2.221378153559351e-6 (π r² h minus a section integral of the notch,
Simpson-converged to 1e-8), kernel render mesh −1.09e-3 (the cylinder's
inscribed-chord deficit; tol 3e-3 keeps the 2.7 % notch observable);
`derived_meta` cleared; smoke pin moved to SupportedCorrect.

**Corpus** (release, 8 jobs, 900 s, wall 926.8 s): exactly one category move
(P0002 ERROR → CORRECT), zero detail moves. The ERROR rows are the seven
loud-by-design walls plus P0003 (`torus patch UV-CDT failed`, converted
2026-09-28). Unit pins: `stage4_phantom::ruleout_tests::own_root_decides_not_the_edge`,
`coincident_roots_across_edge_records_are_one_root`.

## 2026-09-27 — P0001 CONVERTED ⇒ 302C: Yang §4.5.5 applied one dimension DOWN — the needle star's tip edge was authored 4e-15 below the octagon's cap plane and ran inside the cap, nothing identified an EDGE into a partner plane, and the exact arrangement kept the 4e-15 wedge; `stage0::edge_in_plane` identifies the vertices onto the plane and makes the inside sub-segment one identically-sampled mesh edge in both operands (a CDT interior constraint); canonical **302C / 0W / 9E / 4EE / 0T + 0 UNSUPPORTED**

**Anchor** (`YANG_MESH_DUMP=1`, new; `YANG_S5_FOLD_PROBE=1`): kept triangle
`t66 = [22, 12, 14]` of B's upper flank has all three corners on the tip line
(v12 exact on the plane after a P3a mint collapse, v22 the authored femto-off
tip, v14 a cap-diagonal crossing); its boundary cycle folds 180°, the emitted
loop runs `7.85 → 0 → 3.04` on one line, kernel-v2's G1 render gate refuses the
zero-area ear. The gate is right; the defect is the missing identification.

**Class evidence:** the same document with the tip `u` set to exactly 0 is
SUPPORTED_CORRECT (χ 2, V 2747.7287); under 9 random rigid motions that
exactly-coplanar control converts 8 times and reassembles non-2-manifold once;
the femto-off original flips CORRECT under 4 of 6 rigid motions. Rounding luck
in both directions on oblique planes ⇒ the remedy must not depend on exact
coplanarity — it is the paper's own §4.5.5 remedy (identical sampling of the
shared part), one dimension down. Spec
`specs/yang_455_edge_in_plane_conformity.md`; deviation ledger N64 (extension,
paper silent).

**Change:** arm 1 (before the §4.3.3 generator tangency and Stage 0) moves a
vertex within the #178 coincidence line `band/100` of a partner planar face it
interacts with onto that plane (least-norm over every matched plane; Stage-0
cross-pair faces excluded); arm 2 (the P3a scope gate) mints each crossing of
the in-plane edge with the face's loop edges into every per-loop copy of both
crossed edges, inserts an inside endpoint as an interior Steiner point, and
supplies the inside sub-segment as an interior CONSTRAINT of the face's CDT
(new `FaceConstraints` channel through Stage 1, `standing_face_constraints`
on the B-Rep, `cdt_with_interior_constraints`). Planar-incident edges only:
the first corpus run regressed F0055 (a cylinder's seam line lying in a box
face — the lateral's strip tessellation takes no edge override), fixed by
declining curved-incident edges (counted by `YANG_EDGE_IN_PLANE_PROBE=1`).

**Adjudication:** P0001 χ 2 (one ball), `expected_volume` analytic
2747.72909531838 = V_oct + V_star − V_overlap (shoelace × depth and a section
integral, kernel-independent; the exact-membership reader does not cover
prospector documents, which reference the sketch FEATURE id), kernel agrees
to 1.4e-7; `derived_meta` cleared; smoke pin moved to SupportedCorrect.
After the identification the metamorphic driver reports every rigid-motion
and scale identity of P0001 as agreeing (6 seeds).

**Corpus** (release, 8 jobs, 900 s): exactly one category move (P0001
ERROR → CORRECT) and zero detail moves after the F0055 fix. The ERROR rows are
the seven loud-by-design walls plus P0002 / P0003 (both since converted).
Unit pins: `tests_unit/s455_edge_in_plane.rs` (8 tests: femto-off tip at the
control volume, identification moves only the tip pair, one crossing + one
constraint, oblique rigid motion at the same volume, an edge fully inside a
face, the identity on a plain crossing pair, the CDT constraint as an edge,
the curved-incident seam declined).

## 2026-09-22 (night) — F0072 CONVERTED: the exact position oracle answered for a SLID crossing mint with a femto-off-line rounded position, so the joint region relocation ear-clipped a self-overlapping ring into four zero-area station fans (the `i6-input-overuse` non-manifold INPUT); amendment 22 keeps a moved mint on its host line, the ladder tries every split candidate, and the slide splice selects C on the host line (spec `m8_stage0_multiclass_cavity_arm.md` §20); canonical **301C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED** — the ACTIONABLE ERROR TAIL IS EMPTY

Anchored, not designed against: `NONMANIFOLD_SITE_PROBE` put the "Stage-5/6
reassembly" wall at `i6-input-overuse` — the Stage-0 mesh of B was already
non-manifold on one gear-flank line of the cap coplanar with op 10's circle;
`YANG_STAGE0_DUMP_DIR` joined the overused edges to four BOnly fans from the
circle∩flank crossing mint 181 over the column lifts it had slid past
(174, 166, 158, 148 — the §13g pure-SLIDE form, four stale stations);
`YANG_SPLIT_PROBE` named the emitter: the amendment-6 joint region
relocation's BOnly polygon `[137,147,157,165,173,181,174,166,158,148]`,
ear-clipped as SIMPLE because the amendment-20 oracle answers for a moved
mint with its rounded projection, ~2e-17 off the oblique flank line (an
axis-aligned line — F0064's — rounds onto itself). Two more layers measured
after the oracle fix: the ladder tried only the first split candidate
(q = 173, a 2-incident chord — 181 never reached the split arm), and the
slide splice read rounded positions (`slide: mint off the chord line` for
the mirrored mints 186/795/800) and demanded the scan-order hint chord
contain the mint ((166,158) vs the landing span (148,137)).

Fix (`stage0/frame.rs`, `rim_chords.rs`, `mod.rs`, `nary.rs`, `reloc.rs`):
`ExactPos::host` — a circle∩line crossing mint records the other input's
exact edge it was minted on; a moved vertex with a host answers the exact
foot of its rounded projection on that line (`foot_on_line`, rationals;
collapse-group members inherit the target's host). `split_pairs` tries one
candidate per NonSimple mint of the folded triangle. `fig11_slide_splice`
reads positions through the oracle and re-selects C as the unique
side-class link edge on the hinted chord's line containing the mint. Four
`host_line_tests` pins (RED/GREEN on the oracle, the needle fans, the
polygon simplicity).

- **F0072**: ERROR → **SUPPORTED_CORRECT** (740.1 s single, probes on, host
  load ≈ 12; all in-line oracles) — sixteen `[fold-slide]` commits over op
  11, `NONMANIFOLD_SITE_PROBE` silent.

Corpus (release, 8 jobs, 900 s): **301C / 0W / 7E / 4EE / 0T + 0 UNSUPPORTED** — per-id diff
of the committed `results.json`: exactly ONE category move (F0072 ERROR →
SUPPORTED_CORRECT), ZERO detail moves. wall 907.0 s; F0085 359.7 s, F0065
191.8 s, F0072 517.0 s (too heavy for the smoke gate — pin stays R0050; the
≥ 600 s budget stands). Actionable ERROR tail after this: **EMPTY** — the
seven ERROR rows are the loud-by-design set (C0046, C0107, C0108, C0109,
C0111, C0113, C0118).

## 2026-09-22 (late night, later) — F0064 CONVERTED, F0072 UNSUPPORTED → ERROR: the propagated split table ordered a relocated rim-crossing mint by its PRE-relocation sweep parameter; it now orders by the RESOLVED position along the edge (spec `m8_stage0_multiclass_cavity_arm.md` §19, amendment 21); the N17 `coplanar input face pair` NotSupported boundary is EMPTY on the corpus; canonical **300C / 0W / 8E / 4EE / 0T + 0 UNSUPPORTED**

Anchored, not designed against: `YANG_COPLANAR_PROBE` put both walls at
`build-mesh-triangulate` (F0064 op 3 face 593 ring 11; F0072 op 11 face 3
ring 11), `YANG_RING_PROBE` showed each ring's subdivided chain reversing
direction twice, and `YANG_STAGE0_DUMP_DIR` on F0064's `pair=(590,0)`
located the culprit: overlay vertex v12, the rim-chord ∩ cap-edge crossing
(2D u = −0.15415), relocated by amendment 15's open-link slide to the true
circle ∩ line junction (x = −0.15936, bit-exact for r = 0.1691, y = −0.0566)
— sliding PAST the sweep's event-column lifts v5 (−0.15852) and v8
(−0.15811) on the same edge. The overlay face itself was coherent (its
post-splice chain is 2 → 12 → 5 → 8 → 16 with classes in order); only
`collect_edge_splits` still sorted the propagated splits by the 2D
parameter while storing the resolved point, so the neighbour lateral got
the chain in the order 2, 5, 8, 12, 16 with 12's resolved position — a
non-simple ring every fan and the B3 ear-clip refuse.

Fix (`stage0/mesh_build.rs`): the split table keys each entry on the exact
projection parameter of its RESOLVED point onto the 3D edge
(`exact_edge_param`, rationals over the f64 coordinates — a total order,
no band); membership is unchanged (the exact on-open-segment test plus the
R0053 identity / R0081 provenance arms); dedup is one entry per resolved
point (bits + parameter). Killer
`edge_split_order_tests::relocated_mint_slid_past_column_lifts_orders_by_resolved_position`
— RED under parameter order (measured `x = [0.5, 0.6, 0.45]`), GREEN
under resolved order. The inc-3.5 pin's "no-merge keeps both entries" half
now pins ONE entry (the position identity is general).

- **F0064**: UNSUPPORTED(coplanar-boolean) → **SUPPORTED_CORRECT** (37.8 s
  release single; all in-line oracles; too heavy for the smoke gate, which
  stays on R0050).
- **F0072**: UNSUPPORTED(coplanar-boolean) → **ERROR** — op 11 clears
  Stage 0 and STOPs at `reassembled output would be non-2-manifold`
  (166.9 s in the corpus run), its next honest typed wall. PROBE row: the
  20-op stacked-extrude chain's Stage-5/6 reassembly (anchor before
  assuming the R0025/R0026 region form).

Corpus (release, 8 jobs, 600 s): **300C / 0W / 8E / 4EE / 0T + 0
UNSUPPORTED** — per-id diff of the committed `results.json`: exactly TWO
category moves (F0064, F0072 as above), ZERO detail moves. wall 828.1 s;
F0085 340.1 s, F0065 191.1 s. Actionable ERROR tail after this: F0072
alone (the other seven ERROR rows stay the loud-by-design set C0046, C0107,
C0108, C0109, C0111, C0113, C0118). The UNSUPPORTED bucket is empty for
the first time.

## 2026-09-22 (late night) — R0085 CONVERTED: the "bunched pair samples" STOP was an ear MINTED by kernel-v2's M1 flip pass (M1c: a flip never mints a gate-refused triangle); the residual WRONG was output-chain DENSITY (yang Stage-5 §4.3.4 chain decimation, always-on); the authored euler_target 2 → 0 by Mayer–Vietoris on two stable exact readings; canonical **299C / 0W / 7E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)**

Three layers, each measured before the next was touched.

1. **The STOP was misattributed.** `KV2_SUBRES_PROBE` on face 1761 (the
   89.15° plate cone): the refused triangle spans three CONSECUTIVE pool
   vertices of a 69-edge `LineSegment` run — the plane∩cone GENERATOR the
   arrangement split 69 times (2.6e-6 … 1.1e-2 apart; every edge
   `n_samples = 0`, so no pair sample was involved) — all at chart azimuth
   `u = ±1e-16`. The chart replayed offline (`KV2_SUBRES_DUMP`,
   `kernel-v2/tests/subres_dump_replay.rs`): spade's raw CDT fans the run
   legally from one apex beside its end; the M1 grid-degeneracy flip pass
   then swapped two flat-but-legal fans (6e-6 high at a 1.9e-5 grid — the
   chart is 67× anisotropic on this cone, so 2D-fat fans are 3D-flat) for
   the sub-resolution EAR over the collinear triple plus one above-grid
   triangle, because its objective was the below-grid COUNT (2 → 1). Fix
   **M1c** (spec `kv2_cdt_triangulation_core.md` §6e): acceptance is the
   lexicographic `(gate-refused, below-grid)` pair; killer
   `cdt_core_m1c_tests::m1c_flip_never_mints_a_subresolution_ear` (RED on
   the count objective: the planar G1 gate refused the fixture). R0085 op 3
   then COMPLETES and grades SUPPORTED_WRONG: `watertight_mesh: 2 unpaired
   edges (2 non-manifold)`.
2. **The WRONG was output density.** `ASSAY_WATERTIGHT_PROBE` + the OBJ
   census: both 4-use edges sit on op-2 gear cap∩flank edges whose split
   points are 2.1e-5 / 2.5e-5 apart with NO intersection edge attached
   (valence 2 on both faces — the crossings that made them were ruled out,
   the splits stayed), and BOTH faces' CDTs formed the ear over the same
   triple (a zero-thickness pleat). Every emitted intersection run carried
   the arrangement's grazing density too (a torus × cone `SurfacePair`
   chain with vertices 3e-7 apart). The paper's polylines are exactly as
   dense as §4.3.4 makes them (`:586-592`), so **Stage-5 chain decimation**
   (`stage5_chain_decimate`, after the I5-1b merge; spec
   `yang_434_output_chord_refinement.md` "Stage-5 chain decimation";
   deviation N58 addendum) drops the interior vertices of `LineSegment` /
   `SurfacePair` INTERSECTION runs the ratified h/l/α test calls redundant
   (twin-conformant per canonical chain, 3-edge loop floor, sources
   retagged to the covering piece) and the sub-resolution SUBDIVISION
   points of straight operand edges (strict: on the line through their
   kept neighbours to `TAU_WORK·(1+scale)`, within the same chord bound —
   an operand corner never qualifies). R0085: op 2 drops 12 / op 3 666
   vertices; watertight clears; the case grades `mesh_euler_characteristic
   … = 0 (expected 2)`. The first corpus (before the target correction):
   exactly ONE category move (R0085 ERROR → SUPPORTED_WRONG), ZERO detail
   moves — no other case's emission changed at all.
3. **The authored target was the generator's guess.** The full-chain
   cubical ladder is out of scope here (−2 / 2 / −2 / −2 at 384 … 1024
   cells, phase ½; 0 / 2 / 4 / −2 at phase ¼ — the 0.85° near-tangential
   plate × tube crossing is a knife edge the lattice perforates at every
   cell size). Adjudicated by Mayer–Vietoris on two STABLE readings
   (`assay_exact_membership::r0085_reads_genus_one_by_mayer_vietoris`,
   8 s): ops 1–2 (gear ∪ 289° tube) read boundary χ 0 / 1 component on
   six rungs (384/512/768 × two phases — the tube leaves the gear at 0° and
   re-enters at 180°), and the plate ∩ that body reads χ_solid 1 at 256 …
   1024 cells on both phases (its 1–10-cube extra components flicker with
   phase: the knife-edge slivers), so χ_solid(union) = 0 + 1 − 1 = 0 —
   boundary χ 0, the kernel's own answer; exact volume 59.25 (stable to
   0.05 % over the ladder) vs the kernel's 59.16. `euler_target` 2 → 0
   (meta description carries the derivation; pinned in
   `assay_euler_consistency::historical_authoring_fixes_pinned`).
   R0085: **SUPPORTED_CORRECT** (517.6 s release — too heavy for the smoke
   gate, which stays on R0050).

Open PROBE (not chased): why op 2's gear cap∩flank edge keeps its
ruled-out crossing split points (valence-2, 2e-5 apart). The decimation
removes them; their origin is a Stage-4/5 cleanup gap.

Corpus (release, 8 jobs, 600 s): **299C / 0W / 7E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed `results.json`: exactly ONE category move (R0085 ERROR → SUPPORTED_CORRECT), ZERO detail moves. wall 827.8 s. Actionable tail after this: EMPTY — the seven ERROR rows are the loud-by-design set (C0046, C0107, C0108, C0109, C0111, C0113, C0118) and the two UNSUPPORTED are the N17 coplanar pair (F0064, F0072).

## 2026-09-22 (night, later) — §4.5.2 clause 4 retires the `improper == 0` demand (the natural path's own acceptance; strict clause = A/B knob `YANG_452_REQUIRE_CLEAN`) — R0050 CONVERTS at d_ε/2; canonical **298C / 0W / 8E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)**

The arm-on note "the ladder apparently does not run on the typed edge" is
refuted by probe: on R0050 op 3 the ladder runs both rungs of the
certificate's `[2, 4]` and BOTH complete (0 unpaired; 57 / 25 improper
contacts) — the only thing refusing them was clause 4's `improper == 0`
demand (added 2026-09-13, `specs/yang_452_local_refinement.md` §7),
justified then solely by "kernel-v2's render gate refuses the same body one
crate later". That was true while the torus edge was a `LineSegment` chord
polyline; with the M5 torus arm the render sampler resamples the
`SurfacePair` edge and the d_ε/2 body is **SUPPORTED_CORRECT on every
oracle** (render selfx gate, watertight, χ, exact volume, composition).
The 57 contacts are the Stage-4 mesh's own chords crossing in the strip
beside the 4.4° knife-edge void (A:5 torus facet vs B:2 torus facet, the
2026-09-22 (later) row's census) — the tool's artifact, not the B-Rep's.
Clause 4 now reads the natural path's own acceptance (unpaired == 0; every
downstream gate still applies); the improper count is a probe / relative
measure again, as `output_improper_count`'s contract always said. Spec §9.
Corpus: release, 8 jobs, 600 s; wall 809.8 s, F0085 325.4 s — per-id diff of the committed `results.json`: exactly ONE category move (R0050 ERROR → SUPPORTED_CORRECT), ZERO detail moves. **Wall 2 of the 2026-09-22 (later) row
is CLOSED by the torus arm** — the shared curved edge is sampled by the
render sampler, not the Stage-4 chords. Actionable tail after this: R0085.

## 2026-09-22 (night) — M5 TORUS ARM: `Torus` joins the pair-surface vocabulary in ssi-rs / yang-rs / kernel-v2 and torus × {cylinder, cone, sphere, torus} intersection edges emit as `Curve::SurfacePair` (default ON); the §4.5.3 sweep's cycle population gains the typed pair edge — R0019 CONVERTS; Stage 0's holed-lateral splice check learns the K11 kinds; canonical **297C / 0W / 9E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)**

**Wall 1 of the 2026-09-22 (later) row is closed at the vocabulary.** A torus
intersection edge no longer leaves Stage 3 as a `LineSegment` chord polyline:
`ssi_rs::QuadricSurface::Torus` (perpendicular plane section → circles; every
other torus pair → the `SurfacePair` descriptor; identical tori →
`DegenerateInput`), yang `surface_to_quadric` / `quadric_to_surface` /
membership / tangent torus arms, kernel-v2 `PairSurface::Torus` (signed tube
distance `√((ρ−R)²+h²) − r` with its unit gradient; band scale `r`, sag
scale `min(r, R − r)`; key / transform / re-entry / classify arms;
`surface_pair_project` public). Stage 4 still relocates such an edge through
the (2t) torus block — the M5 pair arm defers any torus-bearing pair — so
only the OUTPUT TAG changed: the B-Rep edge is now the procedural curve the
render sampler and STEP export refine to the render band (spec
`m5_surface_pair_curve.md` "Torus arm"). Torus × PLANE (the spiric section)
stays on the `LineSegment` path: it needs a `Plane` pair operand and a
revision of the K8 "never on a planar face" rule (increment 3).

**Checkpoint 1** (vocabulary + producer arms, Stage-3 emission gated OFF;
commit b6bd976e): corpus (release, 8 jobs, 600 s; wall 826.7 s)
byte-identical to the canonical — 296C / 0W / 10E / 4EE / 0T + 2U.

**Checkpoint 2 — the arm-on measurement** (`YANG_TORUS_PAIR=1`, same tree;
wall 822.4 s): 293C / 0W / 11E / 4EE / 0T + 4U — FIVE moves, three of them
CORRECT → not, every one the TAG changing which machinery sees the edge:

- **R0026 / R0051 → UNSUPPORTED(coplanar)**: Stage 0's holed-lateral splice
  check (`stage0/rim_chords.rs::arc_lateral_opposite`) predates K11 and
  refused any `SurfacePair` on a lateral loop (`mixed-arc-lateral-holed` →
  `CoplanarFacesUnsupported`) while Stage 1's holed-lateral CDT gate splices
  the same loop. It now lists exactly the open-chain kinds `loop_polyline`
  splices (conic arcs, hyperbola, surface-pair). Both CORRECT arm-on after
  (3.9 s / 1.1 s).
- **R0032 → ERROR** (kernel-v2 torus-patch UV-CDT, face 593): the §4.5.3
  reversal sweep's cycle qualification (`reversal.rs`, `any_intersection`)
  listed Circle / Ellipse / LineSegment; an UNTYPED torus edge qualified
  through the pair arm, but typed `SurfacePair` it left BOTH lists and its
  cycle was never swept. Measured on face 593 (torus × cone, R 45.6 / r 30.4):
  arm-off 146 loop edges, arm-on 154 — the eight extra vertices are the
  arrangement's own zig-zag crossings at the near-tangential crossing (one
  pair 0.002 apart) that the untyped sweep had collapsed; the 175-point
  (u, v) loop self-intersects at exactly those four sites and yang's
  `tessellate_torus_patch` declines. Refuted by probe on the way: the conic
  seam chain-merge (conic-only), the §4.3.4 seam insert
  (`YANG_434_INSERT=0`), the §4.3.3 tangent insert, the sweep's SPAIR
  switch, and the Stage-1 K11 chain pre-pass (`YANG_K11_CHAIN_PROBE`: zero
  prints — the curve is the op's own intersection). Fix: the typed
  `SurfacePair` joins the sweep population; the site test is the
  tangent-order arm (`conic_param_deltas`), never the angle band. Arm-on:
  170 reversals collapsed, 0 gate refusals, face 593 back to 146 edges,
  SUPPORTED_CORRECT (78.2 s).
- **R0085** arm-on had moved to the same UV-CDT decline (face 1631); after
  the sweep fix it is back on its canonical wall (face 1761 sub-resolution
  cone triangle, 250.2 s).
- **R0050** arm-on STOPs at `RelocationCrossedCarrierVertex` v389 in 2.9 s
  (canonical: v413 after the full §4.5.2 ladder). The ladder apparently is
  not consulted on the typed edge — unprobed; the case is ERROR either way
  and its real walls are the render band (row above).

**The sweep fix converts R0019 with the arm OFF too.** R0019's cylinder ×
cone pair chains (the M5 cone-pair producer, typed `SurfacePair` since
2026-07-08) were in the same never-swept population; swept, the Stage-4
fold vertices kernel-v2's CDT ring-reject refused (FaceId 651, the
2026-09-12 wall) are gone and the case grades CORRECT (314 s). A/B
`YANG_453_SPAIR=0` (sweep's pair action off, arm off) restores the ERROR at
289.4 s. Smoke pin `("R0019", SupportedCorrect)` added.

**Corpus after both fixes** (release, 8 jobs, 600 s): arm OFF (wall 818.6 s)
**297C / 0W / 9E / 4EE / 0T + 2U** — exactly one move vs the canonical,
R0019 ERROR → SUPPORTED_CORRECT; arm ON (wall 823.8 s) **297C / 0W / 9E /
4EE / 0T + 2U** — the R0019 conversion plus the R0050 detail move above,
nothing else. That meets the spec's flip bar: **the torus arm is the
default** (`YANG_TORUS_PAIR=0|off` is the dev A/B off-knob); the committed
`results.json` is the arm-on run. Remaining actionable tail: R0050, R0085
(R0050's wall 2 — shared curved edges sampled to the WELD band — is now
buildable, since the edge is a `SurfacePair` the render sampler can
refine).

## 2026-09-22 (later) — R0050 RE-DIAGNOSED: NOT a tangency but a 4.19° torus × torus crossing (R0038's class); the Stage-4 triple gates gain the THREE-SLAB junction bound (every ladder rung then completes but self-contacts); the torus / sphere patch tessellators gather every curve kind on their boundary; the two structural walls named — torus curves leave Stage 3 as chord polylines, and the render gate's band sits below a shared boundary chord's sag; canonical 296C / 0W / 10E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean) UNCHANGED

**The exact-tangency certificate (2026-09-13) was wrong.** For two tori
with parallel axes a tangent point must have its shared normal along the
axis or lie in the plane containing both axes (a torus normal lies in the
meridian plane through the point; two distinct parallel-axis meridian
planes meet in an axis-parallel line or coincide as the axes' plane), and
R0050's pair (A:5 R 3.9509 r 2.6339, B:2 R 3.7759 r 2.5173, axes
0.1749 = R_A − R_B apart) satisfies neither: in the axes' plane the four
meridian-circle pairs sit 0 / 0.35 / 7.55 / 7.90 apart against
r_A ± r_B = 0.117 / 5.15. A 1440² scan of A's torus against B's implicit
puts the minimum dihedral along the intersection curve at **4.19°** and the
nearest near-collinear-normal point 0.112 off B's surface; "min |d_B2|
refines to 0.0" was the transversal crossing itself. R0050 op 3 is the
R0038 shallow-crossing class on tori. Corrections recorded in
`specs/yang_452_local_refinement.md` §6.8 and
`specs/yang_433_tangent_point_mesh_update.md` §8; §4.3.3 has no torus
customer.

**What the ladder actually hits (re-measured today, `YANG_452_REFINE=census
YANG_452_ROUNDS=3,4,5,6,8,12,16` + `YANG_451=census` + `YANG_TORUS_PROBE`).**
The natural op STOPs at v413 (`RelocationCrossedCarrierVertex`, corner
transit `NoRealCandidate`, under-resolution certificate 3.38 → ladder
[2, 4]). d_ε/2 completes with 54 improper contacts; d_ε/3 … d_ε/16 ALL fail
`OffCurveBeyondChordBand` at ONE site type: the corner where B's boss torus
pierces A's torus∩cap-plane parallel circle (v324 / 547 / 595 / 685 / 775 /
1197 / 1254). Measured at d_ε/4 (v547): |t̂·n_B| = 0.0347 — B crosses the
circle at 2.0° — the chord vertex is exact on the cap, 1.98e-2 off A's torus
and 6.2e-3 off B's (d_ε 8.18e-2), and the exact junction (Newton on all
three; the only crossing of that circle within 6.7 of arc) lies 0.332 away,
0.327 of it ALONG the circle. The torus-block gate measured it against the
pair corridor `2·d_ε/sin θ` with θ between A's torus and its cap (0.567 →
0.289) and refused; ρ/d_ε climbed 4 → 11 across the rungs because the
along-curve error is the pierce angle's, not the density's — refinement can
never clear it. The bound the three chord slabs actually give is the
parallelepiped `{d : |n_k·d| ≤ d_ε}` (`d_ε·max_σ|N⁻¹σ|`), of which the
two-plane and line-curve arms are the zero-width-carrier special cases:
`stage4_relocate::junction_slab_divergence`, wired at both triple arms as
the line arms' fallback, taken only where it admits more than the pair
corridor (never below it; a move the slabs cannot explain stays a loud
STOP). Pins `tests_unit/s4_slab_junction_metric.rs`. Spec
`yang_stage4_conic_triple_junction.md` "the three-slab bound".

**With the slab bound every rung COMPLETES — and self-contacts** (improper
pairs 22 / 29 / 31 / 58 / 103 / 45 at d_ε/3 / 4 / 6 / 8 / 12 / 16; not
monotone), every pair an A:5 torus triangle against a B:2 torus triangle in
the strip adjacent to the 4.4° crossing, so the ladder's `improper == 0`
clause does not adopt and R0050's STOP stands byte-identical. Adopting
d_ε/2 anyway (diagnostic `YANG_452_ADOPT_IMPROPER=1`) hands kernel-v2 a body
its render gate refuses: `SelfIntersectingBooleanOutput { 27, 38,
penetrations: 1 }`. That penetration is NOT a B-Rep defect (measured from
the `KV2_SELFX_SITE_PROBE` pair): triangle a is exact on torus A, triangle b
exact on torus B, both kept regions on the correct sides (A's material is
OUTSIDE its cut tube, B's boss lies inside that void, so the union has a
4.4° knife-edge VOID between the tube wall and the boss); b's boundary
vertex b0 — a shared output vertex of both faces — sits 3.5e-3 under A's
boundary-adjacent facet (a0, a1, a2), a facet that does not own b0, and B's
sheet needs 3.5e-3 / sin 4.4° = 0.045 to climb clear, inside that facet's
footprint (an interior Steiner vertex a2 lies 0.08 from b0). Two structural
walls, both named, neither a band:

1. **Torus curves leave Stage 3 as chord polylines.** Every edge of face 27
   is `LineSegment` (probe `KV2_TORUS_PATCH_EDGES=<face>`): `stage3_ssi`
   skips any pair with a torus ("KV6d Tier B", no analytic curve), Stage 4
   relocates the ENDPOINTS onto the implicit pair, and the output B-Rep
   carries the Stage-4 mesh chords (0.3 long, 4.5e-3 of curve sag) as its
   edge geometry. The render tessellation cannot refine a `LineSegment`, so
   the shared boundary's sag is the boolean mesh's, not the render band's.
   The pair-surface vocabulary (`ssi_rs::QuadricSurface`, kernel-v2
   `PairSurface`, yang `Curve::SurfacePair`) has Cylinder / Cone / Sphere
   and no Torus, although the P8 procedural model (implicit-pair Newton,
   `project_onto_surface_pair`) needs only an implicit and its gradient,
   which `surface_value_and_normal` already has for a torus. Owner: the
   M5 surface-pair curve, torus arm — a B-Rep fidelity item in its own right
   (edges on the surfaces, not chords; STEP export of torus intersections).
2. **The render gate's band sits below a shared boundary chord's sag.** The
   penetration band is `max_abs·TAU_WELD_MAX` = 1.66e-3 here; the render
   chord bound is `1e-3·r` = 2.5e-3 on these tubes. At a knife edge the
   neighbour's sheet starts ON the shared curve, so a facet whose boundary
   chord sags more than the band shadows it by more than the band, and the
   depth test fires however dense the interior is; at a steep dihedral the
   climb-out lies inside the chord's own triangle (shared vertex, skipped),
   which is why the corpus's CORRECT cases never see it. The flag is
   avoided exactly when boundary chords along shared curved edges sag no
   more than the band (d ≤ 0.18 here) — i.e. shared curved edges sampled
   to the WELD band, not the render band — which needs (1) first, since a
   `LineSegment` cannot be resampled. Not a gate widening: the gate is the
   corpus-calibrated production net and stays as it is.

Also landed today, the canonical boundary sampler: the torus and sphere
patch tessellators gathered `Arc` samples ONLY on their loops, so a
surface-pair / conic boundary edge on a sphere patch stayed at the boolean
polyline while the developable across it refined to the render bound
(`tessellate::sampling::boundary_half_edge_samples`, one dispatcher for all
three patch paths). On today's tree torus patches carry only `LineSegment`
and `Arc` (wall 1 above), so the change reaches sphere patches with F10
pair edges; its corpus effect is in the run below.

Corpus (release, 8 jobs, 600 s; wall 816.3 s): **296C / 0W / 10E / 4EE / 0T +
2 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed `results.json`:
ZERO category moves, ZERO detail moves (the slab bound admits only what a
STOP had refused; the boundary sampler reaches no CORRECT case's mesh).
R0050's row moves from the §4.3.3 tangency vehicle to the two walls above
(M5 surface-pair curve, torus arm; shared-edge weld-band sampling).
Remaining actionable tail: R0019, R0050, R0085.

## 2026-09-22 — R0063 CONVERTED ⇒ 296C: the KV14 Slice B ribbon opened an encircling loop by a neighbour-u comparison that a generator-line wall at the anchor turns into a coin flip; the chain now takes its sense from the loop's winding and starts after its seam wrap; canonical 296C / 0W / 10E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

The 2026-09-18 (later) row named R0063's STOP a rounding-luck latent
("its CORRECT grade rode on one rounding of one cap normal") and left it.
Measured today from the `YANG_T133_PROBE` dump of Extrude 3's operand A
(the op-2 output: a cylinder r 4.54e-4 with a rectangular notch cut
6.39e-4 deep into its lateral), the mechanism is not in the geometry at all:

1. **The unroll.** `tessellate_lateral_holed_cdt`'s periodic-strip arm
   (spec `yang_stage1_curved_holed_patch` Slice B) opens each encircling
   loop into a u-ascending chain with `open_chain`: anchor at the global
   min-u vertex, then "walk toward whichever neighbour continues upward"
   (`succ <= pred` on the two neighbours' u). The lower loop's min-u vertex
   was v12, a notch corner on the bottom rim, and its loop successor v11 is
   the TOP of the notch's generator-line wall — the same azimuth, so the
   same u to within one ulp (1.0989040709823172e-4 vs …183e-4). The rule
   compared v11's u against the arc neighbour v33's (1.63e-4), took v11 as
   "continuing upward", and walked the loop in its stored (θ-DEcreasing)
   order: v12 → v11 → v32 (u 2.744e-3) → … → v33 → v12' (u + 2πr). Two
   chords ran the long way round the strip (at the notch height and at the
   rim), collinear with the notch's own arcs, and `chart_polygon_crossings`
   reported 2 — the loud `Stage1ChartCrossing`, `demand_n: None` because a
   cylinder's rim chords are straight in its strip (nothing to refine).
2. **Why the cap normal mattered.** Which of v12 / v11 rounds lower decides
   the anchor. With the pre-09-18 Newell cap the anchor was v11: its
   successor v32 sits at 2.744e-3, its predecessor v12 ties, `succ <= pred`
   is false, the walk went backward — ascending by luck. The exact
   `unit(u × v)` cap moved the corners by ~1e-16 and flipped the tie.
3. **The fix** (`stage1_tessellate.rs` `open_chain`): the chain's sense is
   the loop's WINDING sign (Σ wrapped Δθ ≈ ±2π, the quantity `encircles`
   already classifies on), and the chain starts just after the loop's ONE
   seam wrap (the single large descending u-step in the ascending
   traversal). A loop whose two anchor neighbours differ in u is opened
   identically to before. Pin: `yang-rs tests_unit/s1_ribbon_open_chain.rs`
   — a unit strip with a 25° notch whose wall rises from the min-u anchor
   (the seam forced there by making 182° → 209° the unique widest gap in
   the union of both rims' boundary angles — the rim splitter floors every
   arc at two pieces, so a bare notch never wins the gap), both loop
   senses; RED on the old rule in the descending sense (certified by
   stashing the fix: the chain opened v13 → v7 → v35 at u 0.24 → 0.24 →
   6.05 and Slice G's chord contract refused it), GREEN and
   sense-identical (same triangle count, boundary, area) with it.

Not a band, not a tolerance: the old rule was reading orientation off a
quantity that a generator line at the anchor makes exactly ambiguous.
R0063 then completes all three ops — SUPPORTED_CORRECT in 15.1 s release
(the gap at the feature-size floor, `r0063_reads_genus_one_below_its_gap`,
is unchanged and grades on the composition oracle as before).

Corpus (release, 8 jobs, 600 s; wall 819.3 s, F0085 338.3 s): **296C / 0W /
10E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)** — per-id diff of the
committed `results.json`: exactly ONE category move (R0063 ERROR →
SUPPORTED_CORRECT), ZERO detail moves. Remaining actionable tail: R0019,
R0050, R0085. Smoke pin `("R0063", SupportedCorrect)`.

## 2026-09-21 (late) — R0100 CONVERTED ⇒ 295C: the §4.3.3 Case-IV RULE-OUT lands at Stage 4 as a LOOP-level certificate (`PhantomIntersectionLoop`) feeding the always-on §4.5.2 op-level ladder; canonical 295C / 0W / 11E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

Spec `yang_433_case_iv_corner_phantom.md` §8. The 2026-08-27 anchor stood:
B's prism cap-corner wedge clears A's face-15 cone by 1.33 while the natural
mesh sags 2.29, the arrangement mints a 3-vertex loop [v62, v63, v64] the
surfaces do not have, relocation solves each corner to an exact-but-VIRTUAL
pierce (both roots of every edge×cone solve outside the edge's segment),
and the everted loop surfaced as a misnamed kernel-v2 face-15 CDT reject.
Both §7 refusals were about WHERE the certificate lives, and both dissolve
once it lives at the paper's own vantage:

1. **A Stage-1 density trigger cannot know whether a buried corner will
   mint a CLOSED junction loop** — 26 corpus cases share the geometry and
   most are CORRECT (six regressed under the gated guard). After
   relocation the question is exact: the inc-0 census's per-claim verdict
   (`classify_claims`, now shared) lifted to the loop — a connected
   component of A×B edges whose EVERY vertex is refuted (≥1 claim, all
   phantom), CLOSED within the refuted set and CYCLIC (degree ≥ 2, size
   ≥ 3). A MIXED loop is never certified (P10). The graph half is
   unit-tested (`closed_refuted_components`).
2. **"Ruling out leaves the B side bounded by phantom vertices whose
   missed Case-III crossings must be CREATED"** — that is Yang §4.5.2's job,
   not a mesh surgery: refine the surfaces of the erroneous region and
   re-run (`refs/text:659-670`). The op-level ladder has been always-on
   since 2026-09-17 and steered by the STOP's own under-resolution
   certificate since 2026-09-18 (R0085); the typed STOP
   `Stage4RegionInvalid { PhantomIntersectionLoop, under_resolution }` is
   its trigger. The certificate is `max d_ε(pierced owner) / g_edge` over
   the loop's claims, `g_edge` the certified lower bound on the claiming
   edge's distance to the pierced FACE (65 in-band samples minus the
   Lipschitz slack, the inc-1 guard's band superset) — in the ladder's own
   units (the operand-wide chord budget it divides): R0100 reads
   9.77 / 0.848 = 11.5 ⇒ first rung d_ε/16, A 156 → 604 tris, 0 unpaired /
   0 improper, adopted. SUPPORTED_CORRECT on all oracles in 1.3 s.

The §5 census population re-measured (the only cases that ever carried
phantom claims): R0004 3.6 s, R0011 1.8 s, R0044 263.2 s, R0049 1.6 s,
R0053 170.7 s — all SUPPORTED_CORRECT, no MIXED-loop certificate fires,
and the §7 R0011 silent-WRONG does not recur (the ladder adopts only on
the oracle). `YANG_433_RULEOUT=0|off` is the dev A/B off-knob; the inc-1
Stage-1 guard stays gated (`YANG_433_GUARD`), the census
(`YANG_433_PHANTOM`) now also prints the `[s433-ruleout]` verdict and each
phantom claim's clearance.

Corpus (release, 8 jobs, 600 s; wall 810.0 s, F0085 332.0 s): **295C / 0W /
11E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)** — per-id diff of the
committed `results.json`: exactly ONE category move (R0100 ERROR →
SUPPORTED_CORRECT), ZERO detail moves. Remaining actionable tail: R0019,
R0050, R0063, R0085. Smoke pin moved (`("R0100", SupportedCorrect)`).

## 2026-09-21 (night) — R0038 CONVERTED ⇒ 294C: the §4.3.3 crossing arm's checkpoint 3 (the OBLIQUE frame — the shared ruling segment made bit-identical in both meshes by STANDING on-ruling interior splices), and the answer adjudicated as TWO bodies, one holed by the torus cut; canonical 294C / 0W / 12E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

Spec `yang_433_tangent_point_mesh_update.md` §13.2. Three things landed
over the (later) row's checkpoints 1–2:

1. **The oblique frame.** On R0038's axis `(0.4034, 0.9150, 0)` the four
   rim samples of the minted ruling are collinear only to rounding. The
   planner now computes the overlap span's endpoints ONCE (`S_lo`, `S_hi`);
   the operand whose rim bounds the overlap already has them as its rim
   samples (same expression, same bits), and the other operand gets them as
   face-interior points on its lateral, where the P3b inc-4e splice does
   the conforming 2+2 split of its ruling edge. `[S_lo, S_hi]` is then ONE
   identical edge in both meshes. Coordinate axes keep the rim-only path
   (byte-identical); a rim within 64 chord margins of a bound but not at it
   declines (ambiguous split).
2. **Standing face-interior points** (`BRep::standing_face`, the
   `standing_rim` analog) carried by every from-topology rebuild AND Stage
   0's emitted-mesh builds (`build_stage0_mesh`, the coincident-cylinder
   build via `stage1_tessellate_with_standing_overrides`). Without this the
   Stage-0 rebuild dropped the splices.
3. **The adjudication.** All three ops complete; the first grade was
   SUPPORTED_WRONG — "χ 2, expected 4 for 2 shells" — because the meta's
   single `euler_target: 2` decodes as ONE shell. The geometry (the output
   B-Rep, and by construction): op 3's torus tube (minor 1.55) crosses the
   0.13–0.35-thick inner band at A-azimuth ≈ 15°, mid-height, entering
   from B's inner wall and leaving into A's bore with its end cap in the
   void — a clean through-hole, genus 1 (inner loops on both cylinder walls
   + the torus face); the crescent (r ≥ 13.29) is beyond the torus's reach
   (12.81). Two shells, total χ = 2. The cubical ladder cannot read the
   document (knife-edge crescent: 7–8 components at 128–512 cells), so the
   coordinate-frame replica carries the full chain with a deterministic 3D
   grid volume oracle (`r0038_replica_full_chain_is_a_holed_band_and_a_
   crescent`: band χ 0, crescent χ 2, volumes to 2e-2 / 5e-3). Meta:
   `expected_shell_count: 2` (the R0003 precedent, strict).

Corpus (release, 8 jobs, 600 s; wall 817.7 s): **294C / 0W / 12E / 4EE /
0T, 2 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed
`results.json`: exactly ONE category move (R0038 ERROR →
SUPPORTED_CORRECT), ZERO detail moves. Smoke pin R0038 added. Remaining
actionable tail: R0019, R0050, R0063, R0085, R0100.

## 2026-09-21 (later) — R0038 RE-DIAGNOSED as a grazing parallel-cylinder CROSSING ruling (not a plane tangency); the §4.3.3 mint gains its CROSSING arm (§13, checkpoint 1: coordinate-axis full tubes) and kernel-v2's planar-loop orientation oracle becomes an EXACT signed area; the reduced class converts end to end, R0038 itself byte-identical; canonical 293C / 0W / 13E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

**R0038 is not what the ledger said.** Its row (below, and N2 spec §5c.10)
reads "plane tangent to cylinder along one generator". Measured from the
document and the STOP probe's own vertex positions: the collapsed chain
lies exactly 13.418501 from A's revolve axis and 15.217519 from B's — A's
OUTER cylinder (`A#2`; the LRR probe's attribution tuple is `(is_a, face)`,
and a face at radius 13.4185 is not a plane) crossing B's outer cylinder
(`B#2`) on parallel OBLIQUE axes 1.9303 apart at a **2.81°** grazing angle,
along one ruling inside both sectors. Stage 0 is ACTIVE on the pair (both
revolves start on the same sketch plane — A#0 × B#0). Pin:
`s433_crossing_rulings_match_the_r0038_probe_vertex` (yang-rs).

**Mechanism.** Parallel axes ⇒ every facet-pair intersection is an
axis-parallel line, so the arrangement returns one chord per crossing of
the two cross-section POLYGONS, and at a grazing angle the chord sags
(`s(L−s)/2R`) outrun the surface separation (`sin α · s`): three chords for
one ruling (`n_degen=3`, six vertices at one θ over the full 7.5 span).
Stage 3 matches all of them to the ruling, Stage 4 relocates all onto it,
and the strips between collapse — `degenerate_no_longedge` →
`LocalRefinementRequired`. §5c.10's one-sided re-CDT refutation stands; the
owner is §4.4.1's rule a stage earlier — mesh the curve into BOTH operands
before the arrangement — i.e. §11's generator mint for a CROSSING ruling.

**Landed (spec `yang_433_tangent_point_mesh_update.md` §13).**
1. `cyl_cyl_crossing_generators` / `mint_crossing_rulings` (yang-rs
   `boolean/tangency.rs`): the two feet `a + x·m ± y·n`,
   `x = (R_A² − R_B² + δ²)/2δ`, minted as rulings of both tubes through the
   §11 rim channel; strictly transversal in δ (disjoint from the tangent
   band), same fail-closed gates (canonical tubes, exact coordinate axis,
   axial overlap, on-surface). Both routes (pre-Stage-0 boost, idle re-mint).
2. kernel-v2 `geom::planar_loop_signed_area` replaces the midpoint-sampled
   Newell polygon in `from_yang` 1d AND `validate_planar_face`: with the
   ruling minted the fixture COMPLETED in yang and kernel-v2 then refused
   the CORRECT 0.10-thick crescent cap ("plane normal disagrees with its
   outer-loop Newell normal") because one midpoint per 118° arc sags 0.13.
   Exact `½∮ n̂·(p×dp)`: shoelace + per-arc closed-form segment (circle,
   ellipse, hyperbola), signed by traversal sense; no sample, no tolerance.
   The 10.7° sweep member failed on this wall ALONE and converts on it alone.

**Measured** (`cyl_cyl_grazing_ruling_sweep`, A r 1 × B r 1.15 cut, z-axis):
offsets 0.16 / 0.18 / 0.20 / 0.22 (3.0° – 8.6°) `NonManifoldOutput` →
OK-exact; 0.25 (10.7°) Newell-refused → OK-exact; 0.30 – 0.50 byte-identical
OK. Fixture `cyl_cyl_grazing_ruling_kv2` (cut, union, 25.7° control) exact
volumes to 1e-9.

**R0038 itself: ERROR, byte-identical** — three named checkpoints remain:
its laterals are revolve SECTORS (arc rims + ruling edges, outside the
full-circle tube vocabulary; the samples would go on ARC edges), its axis is
oblique (the four rounded rim samples are not exactly collinear — the
remedy is to splice the overlap segment's endpoints into the OTHER lateral
as on-ruling interior points so the shared segment is bit-identical in both
meshes in any frame), and it is on the Stage-0 path whose from-topology
rebuilds carry `standing_rim` but no face-interior overrides.

**Checkpoint 2 (same day, later; spec §13.1) — SECTOR vocabulary +
crossing-angle rim-density demand; R0038 REPLICATED in a coordinate frame
CONVERTS.** `tube_axial_span` accepts the `[Arc, Line, Arc, Line]` sector
lateral with per-arc `ArcGate` containment (strictly inside both sweeps).
The replica (`r0038_replica_kv2`: R0038's two revolves on parallel z-axes,
Stage 0 ACTIVE) then STOPped at R0038's exact site with ONE collapsed
triangle, and the Stage-1 dump named why: A's uniform slot 0.118° past the
mint sits ON A's circle while B's next vertex is 6.87° away, so B's chord is
1.65e-3 deep against a 1.35e-3 separation — the polygons cross a second
time right after the mint. Sufficient condition for a single crossing:
chord steps adjacent to the mint with `sin(θ/2) < sin α` ⇒ shared rim
count `N ≥ π/α` (66 here), demanded at mint time through `forced_rim_n`
(`rebuilt_with_rim_overrides_at_least`), ceiling 512 (decline beyond).
The replica completes as TWO bodies (inner band 7.560, outer crescent
3.474 — exact to 2e-3 against the polar-grid components; each shell
watertight, χ = 2). Corpus: **293C / 0W / 13E / 4EE / 0T + 2
UNSUPPORTED**, results.json byte-identical (wall 803.8 s). R0038 still
declines at the coordinate-axis gate: checkpoint 3 = the oblique frame
(bit-identical shared segment via on-ruling face-interior splices, and a
STANDING face-interior channel through Stage 0's rebuild).

Corpus (release, 8 jobs, 600 s; wall 818.3 s; F0085 340.6 s, F0090
167.2 s): **293C / 0W / 13E / 4EE / 0T, 2 UNSUPPORTED(coplanar-boolean)** —
per-id diff of the committed `results.json`: ZERO category moves, ZERO
detail moves (the crossing arm found no full-tube grazing pair in the
corpus; the exact-area oracle changed no verdict). Remaining actionable
tail unchanged: R0019, R0038, R0050, R0063, R0085, R0100.

## 2026-09-21 — C0043 CONVERTED ⇒ 293C: the §4.3.3 GENERATOR mint on the STAGE-0 path — STANDING rim samples on the B-Rep + a TOUCHING-disc containment emission (shared fan + pinched crescent); canonical 293C / 0W / 13E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

C0043 (internally tangent cyl×cyl, r 1 / r 0.4 at x = 0.6, COPLANAR caps,
union == A by design; 0.1 s) carried the §11 signature — Stage 3
`AmbiguousCurve {1, 0}`, chords 4.5e-2 off the exact generator — because
every Stage-1 mint in `boolean()` is gated `stage0.is_none()`. Spec
`yang_433_tangent_point_mesh_update.md` §12; the short form:

1. **The naive wiring is one wall short (measured).** Pushing the §11 rim
   samples into Stage 0's `RimSplitMap` after the pair loop moves the STOP
   to the I6 `NonManifoldInput` backstop: both cap pairs are a lens
   (`DiscPair::Empty`, own fans, left to the arrangement), and with the
   ruling minted B's centre→tangent fan edge lies ON A's radial fan edge,
   so the arrangement splits both caps into ONE identical sub-triangle,
   single-labelled on each side. cherchi pocket-dedup merges identical
   INPUT triangles only; the membrane rule resolves multi-label sheets
   only. The paper's rule is the fix: mesh the overlap identically BEFORE
   the arrangement.
2. **STANDING rim samples** (`BRep::standing_rim`, the `forced_rim_n`
   precedent for points): the generator arm alone
   (`tangent_generator_rim_overrides`) now runs FIRST in `boolean()`,
   rebuilds both operands, and the inserted map is honored by every later
   from-topology re-tessellation — Stage 0's ring readers, the §4.5.2
   re-derivation, the phantom-guard boost, the spike normalization — and
   COMPOSED bit-deduped by later rebuilds (closing the "overrides do not
   compose across rebuilds" trap for rim samples; the P3a re-mint on the
   idle route is a no-op).
3. **Touching containment** in the disc∩disc builder: exactly one
   bit-identical shared ring vertex, the rest strictly inside ⇒ the inner
   fan to both caps + a CRESCENT to the outer cap (ear-clip of
   `[T, o₁…o_{n−1}, i_{m−1}…i₁]` plus the tip triangle, exact coverage
   certificate). Stage 0 then emits 24 bit-identical cap triangles, cherchi
   dedups them into `{A, B}` sheets, the union keeps A's copy; on the real
   kernel the exact volume is π to 1e-12, χ = 2.

**Scope, set by the FIRST corpus run:** with the boost admitting EXTERNAL
contact, C0042 (two equal cylinders touching from outside, coplanar caps,
union) regressed CORRECT → ERROR — the two-lobe union pinched along the
contact line is the pinch-edge family's output (Stage 5 handed kernel-v2
one shell with a 4-valent contact edge), whereas without the ruling the
tessellations never meet and the regularized two-lobe union is CORRECT.
The Stage-0 entry now declines external contact (`internal_only`); the idle
route keeps §11's full arm. **Named, not fixed:** the same internal pair as
a FULL-HEIGHT CUT (a pinch running cap to cap) completes in yang but Stage 5
emits both walls as closed tubes with a 4-vs-14 rim-chain mismatch on the
outer wall — kernel-v2 `InvalidBooleanOutput`, loud, one stage later than
before; quarantined in `cyl_cyl_tangent_union_kv2.rs`, owner the pinch-edge
family (F0060 / §11 `split_pinch_vertices`).

Corpus (release, 8 jobs, 600 s; wall 802.6 s): **293C / 0W / 13E / 4EE /
0T, 2 UNSUPPORTED(coplanar-boolean: F0064, F0072)** — per-id diff of the
committed `results.json`: exactly ONE category move (C0043 ERROR →
SUPPORTED_CORRECT), ZERO detail moves. (The first run, before the scoping:
292C with C0042 CORRECT → ERROR and C0043 ERROR → CORRECT.) Remaining
actionable tail: R0019, R0038, R0050, R0063, R0085, R0100; loud by design:
C0046, C0107, C0108, C0109, C0111, C0113, C0118.

## 2026-09-18 (later) — PLANE FIDELITY at both producers (assembler + extrude caps) clears R0085's op-3 intra-solid pair; op 3 then STOPs loudly on a SUB-RESOLUTION cone triangle at a near-tangential torus × cone crossing; R0063 surfaces as a rounding-luck latent; canonical 292C / 0W / 14E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

The morning row's next wall — "an output face must carry its INPUT's exact
plane" — had TWO producers, both storing a Newell recomputation where an
analytic plane was available (pins: kernel-v2 `kv10_plane_canonicalization::
output_planes_carry_input_normal_bits_exactly` and
`extrude_caps_carry_the_profile_normal_exactly`, both certified red without
the fix):

1. **`from_yang_brep` stored the outer loop's Newell unit normal** as the
   arena plane, not yang's stated normal (which Stage 5 inherits unchanged
   from the input face). A per-fragment Newell drifts by vertex-noise /
   fragment-size: R0085's op-2 output carried one gear flank as faces 227 and
   476 with normals differing by (6.0e-13, 1.3e-12, 2.0e-13) and `d` by
   2.1e-12 — past the KV10 sibling cluster band (`TAU_WORK` per component),
   inside yang's intra-solid detection band. Newell is now the ORIENTATION
   check only; the face stores the stated bits.
2. **The polygon extrude's caps** came from the Euler operators' Newell of
   the polygonal walk (`mvfs`/`mef`), carrying 1e-17 … 1e-15 tilts (a
   many-vertex gear cap: 1.48e-15). With producer 1 faithful, those tilts
   COMPOUND through a chained stack instead of being re-snapped at every
   op: F0067 (ten stacked Z extrudes) walled at Extrude 10 — Stage 0 ring
   triangulation of face 754 on pair (328, 0), A's cap normal
   `(1.48e-15, −2.78e-16, 1)` from the op-8 gear extrude. The caps now carry
   `±profile.unit_normal()` exactly (the arc-profile and circle paths
   already did). F0067 is CORRECT again.

**What op 3 of R0085 then does.** The op completes and its final mesh grades
SUPPORTED_WRONG under the intermediate tree (`no_degenerate_triangles: 1 of
29408`; `mesh_euler_characteristic … = 0 (expected 2)`). Measured from the
`ASSAY_DUMP_OBJ` mesh:

- 18 exactly-unpaired edges at THREE T-junction sites, all torus lateral
  (22 457 tris) × ring cone faces (the 0.85°-tilted rectangle revolve's
  walls): the developable refiner's `boundary chord split` (documented as
  closure-safe) against a torus that never splits its boundary. The corpus
  oracle HEALS collinear T-junctions (`subdivide_t_junctions` /
  `t_split_chain`, within 2 weld-grid cells) — F0048's CORRECT final mesh
  carries 51 such unpaired edges — so these are not the χ deficit. A
  `RigidTwin` STOP on any boundary split against a plane / torus / sphere
  twin was built and REFUTED on the corpus: 33 CORRECT cases fire it
  (261C / 45E), 43 such splits corpus-wide, every one healed by the oracle.
  Reverted; the census is in this row, not the code.
- The χ deficit is the oracle-degenerate triangle: on cone face 5089 three
  consecutive pair-curve samples within 2.4e-5 (area 1.5e-13 < 1e-12,
  height 1.3e-8 < 4 f32 ulps · 5.83 = 2.8e-6). The torus × cone crossing is
  near-tangential there (samples bunch to 1e-6 … 2e-5 spacing along the
  curve; the torus side mints the matching needles at h ≈ 1e-6 over 4e-2
  chords) and the oracle's 5.8e-5 weld grid fuses the cluster: χ short by 2.
- The exact-membership ladder cannot adjudicate this document: boundary χ
  reads −4 / 0 / 2 at 128 / 256 / 512 cells (phase 0.5), −4 / −8 / 2 at
  phase 0.25, and −2 / −2 (0.5), 4 / −2 (0.25) at 768 / 1024 — unstable
  (the gear teeth and the near-tangency are below its resolution).

**P10 safety net (the only band in this row):** the developable emit gate
gains the corpus oracle's own SUB-RESOLUTION rule (`render_subresolution_
triangle`: all-f32, area < 1e-12 AND height < 4 f32 ulps of the FACE's
coordinate scale — at most the mesh-wide scale the oracle uses, so never
stricter than the oracle), loud at the producing face. R0085 op 3 now STOPs
`TessellationFailed FaceId(1761): patch triangle below render resolution …
surface-pair samples bunched at a near-tangential crossing`. Owner of the
structural fix: the pair-curve sampler's bunching at a near-tangency (an
R0050-class geometry: exact/near tangency, §4.5.2 refuted there) and, behind
it, conformal cross-face boundary refinement (one split table per edge, both
faces) so the torus × cone T-junctions stop existing rather than being
healed by the oracle.

**R0063 CORRECT → ERROR (unmasked latent).** Bisected to producer 2 alone:
with the oblique sketch normal (−0.447, −0.278, 0.850) the cap normal moves
from the Newell rounding to the `unit(u × v)` rounding (a ~1e-16 change) and
Extrude 3's chained input then STOPs at yang Stage 1: `chart polygon of
face 1 crosses itself 2 time(s): boundary sampling coarser than the face's
feature size` (the holed cylinder lateral of the op-2 output). R0063 is the
"genus one below its gap" document (`assay_exact_membership::
r0063_reads_genus_one_below_its_gap`: its exact ladder is unstable below
1024 cells, h = 2.83e-6 at scale 1.74e-3) — a sub-resolution feature at the
`MIN_FEATURE_SIZE` floor whose CORRECT grade rode on one rounding of one
cap normal. Loud by design; not chased (`feedback_no_regression_chasing`).

Corpus (release, 8 jobs, 600 s; wall 831.8 s): **292C / 0W / 14E / 4EE /
0T, 2 UNSUPPORTED(coplanar-boolean: F0064, F0072)** — per-id diff of the
committed `results.json`: exactly TWO category moves (R0085 UNSUPPORTED →
ERROR, R0063 SUPPORTED_CORRECT → ERROR), ZERO detail moves. Intermediate
tree (producer 1 only): 292C / 1W / 12E + 3U — R0085 WRONG, F0067
UNSUPPORTED; producer 2 restores F0067 and R0063's row above is the price.
The coplanar UNSUPPORTED family is down to the N17 pair.

## 2026-09-18 — R0085 op 2 CONVERTED by Yang §4.5.2 with the ladder rung named by the STOP's own UNDER-RESOLUTION certificate (d_ε/32); the case advances ERROR → UNSUPPORTED(coplanar-boolean) on op 3's INTRA-SOLID near-coplanar pair; canonical 293C / 0W / 12E / 4EE / 0T + 3 UNSUPPORTED(coplanar-boolean)

The 2026-09-17 evening row read R0085's op-2 wall as a corner-transit
generalization to build (a rim-scan entry for the §4.5.1 corridor machinery
plus rider consumption). Measured under the corner probe, it is the paper's
Fig-13 EXCLUDED shape and the paper assigns it to §4.5.2 — and §4.5.2
resolves it (spec `specs/yang_452_local_refinement.md` §8):

1. **The site.** Gear extrude A ∪ torus B (R 1.5723 / r 1.0482, d_ε(far)
   2.6205e-2). The gear's tooth-root polyline at the crossed corner has rim
   edges 1.68e-3 … 1.85e-2, all shorter than the torus chord band; the exact
   torus∩cap curve exits the cap FIVE facets past the corner the mesh chain
   crossed (edge 232, t 0.354, 4.85e-2 from q) while the mesh chain hugs the
   rim just under the cap through six rider fires. Neither corrected triple
   is on a bounded face (`not-corner-incident` / `on-line-past-end`):
   `NoRealCandidate`, honestly — no transit exists to plan.
2. **The census ladder converges beyond the fixed budget.** d_ε/2 … d_ε/8
   reproduce `RelocationCrossedCarrierVertex` on the same chain, d_ε/16
   moves to an `OffCurveBeyondChordBand` rim junction on another tooth,
   **d_ε/32 converges** (b 312 → 9028 tris; 0 unpaired, 0 improper) and so
   does d_ε/64 — the monotone C0065 shape, not R0050's oscillation.
3. **The certificate names the rung.** The census `-RESOLUTION` verdict
   (`|d_far(q)| ≤ d_ε(far)` = UNDER-RESOLVED) is now a production quantity
   carried on the typed STOP (`Stage4RegionInvalid.under_resolution`,
   `under_resolution_ratio` over EVERY fire of the invocation — the STOP'd
   site reads 1.87 but the rider at the corner nearest the exact exit reads
   **18.19** with a 1.44e-3 clearance). `refine_452_rounds_for`: a demand
   above the fixed ladder's last rung starts the ladder at the first power
   of two strictly above it (18.19 → 32; d_ε/16 = 1.64e-3 is still over the
   clearance) and doubles to the new ceiling 64; a demand ≥ 64 yields an
   empty ladder (the STOP stands at once). No certificate, or a demand the
   fixed ladder already covers, keeps `[2, 4]` — R0038 (sentinel), R0050
   (3.38) and C0065 are byte-identical.
4. **Where it lands.** Op 2 completes (95 s release for the whole case); op 3
   (the rectangle revolve, `Revolve 3`) STOPs at Stage 0 on an
   **INTRA-SOLID near-coplanar pair of A** — `YANG_COPLANAR_PROBE`:
   `intra-solid input=A faces=(227,476)`, two planes equal to 1e-12 (the
   gear flank and a fragment of it that the op-2 output re-emitted with its
   own plane bits: the chained form errors.rs already names). NOT the F0064 /
   F0072 N17 cherchi deferral, and not an M8 overlay gap: a Stage-6 emission
   fidelity question (an output face must carry its INPUT's exact plane, one
   plane per input plane). Next wall, owner Stage 6.

Corpus (release, 8 jobs, 600 s; wall 760.2 s; F0085 330.8 s, R0019 317.7 s, R0044 294.0 s, R0085 162.4 s, F0065 111.4 s): **293C / 0W / 12E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed `results.json`: exactly ONE category move (R0085 ERROR → UNSUPPORTED(coplanar-boolean)), ZERO detail moves. A first run with the ladder consulted BEFORE the §4.5.4 retry moved TWO (R0044 CORRECT → ERROR, `TessellationFailed FaceId(458)`) — spec §8.5; the reorder restores it. The Stage-4 `RelocationCrossedCarrierVertex` family is down to R0050 (exact tangency).

Pins: `yang-rs tests_unit/s452_under_resolution_ladder.rs` (R0085 numbers,
strictness at a power of two, empty ladder beyond the ceiling).

## 2026-09-17 (night) — R0070 CONVERTED ⇒ 293C: two Stage-4 junction defects — the junction-line metric gains its LINE-CURVE arm, and the line × plane-pair CORNER joins the triple block; canonical 293C / 0W / 13E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

The "region-boundary walk" reading of R0070's Stage-4 wall (the evening
entry below) was wrong: `YANG_LRR_PROBE` names the site — `no_skip_audit`
(`stage4_correct.rs`, the conic-endpoint balance) firing because two
endpoints were RECORDED as §4.5.1 `OffCurveBeyondChordBand` failures at the
conic TRIPLE block's displacement gate (`[triple-gate]`, v88 / v476, a
mirrored pair). Anatomy (spec `yang_stage4_conic_triple_junction.md`, the two
2026-09-17 amendments):

1. **The generator pierce.** The cut cylinder's axis is parallel to the
   boss's annular cap, so cap ∩ cut-lateral is a GENERATOR line
   (`vert_line`); where the generator reaches the boss rim it pierces the
   boss lateral — {cap plane, boss lateral, cut lateral}. v88 sits EXACTLY
   on the generator (cap residual −3.5e-18, cut residual 0), 6.116e-4 inside
   the boss lateral (d_ε 7.3383e-4), and the exact junction lies 2.0014e-3
   ALONG the generator (zero off-line component) at |L̂·n_boss| = 0.3454.
   The gate measured the surface-pair corridor between the cap and the
   boss lateral — sin θ = 1, two surfaces the move slides within NEITHER
   of — 1.4677e-3, and refused; `junction_line_divergence` (the R0077
   two-plane line metric) declined because only ONE surface is a plane.
   The §4.5.2 ladder could not rescue it: the corridor halves with d_ε while
   the along-line offset shrinks no faster (rung 3: 4.54e-4 vs 3.67e-4).
   Fix: `stage4_relocate::junction_line_curve_divergence` — the line
   supplied by the vertex's exact Line curve, with a certificate (vertex on
   the line to 1e-9·(1+‖p‖); exactly two carriers, normals ⊥ L̂; one
   transversal third) — wired at both triple arms as the two-plane helper's
   fallback (probe `metric=line-curve`, gate 4.249e-3). Pin
   `tests_unit/s4_line_curve_junction_metric.rs`.
2. **The line × plane-pair corner** (the wall behind it: Stage 6
   `s6-planar-loop-nonplanar`, face 188 — a gear-flank plane — vertex
   8.455e-7 off-plane against 1.022e-7). The bottom∩boss-lateral generator
   ENDS where it meets the flank: a `vert_line` endpoint that also
   terminates the bottom∩flank plane∩plane segment (`vert_pp_planes`),
   sitting BEFORE Stage 4 exactly on both planes (9.3e-17 / −1.7e-18) and
   3.75e-6 inside the lateral. `vert_pp_planes` is the FIFTH map counting
   zero toward `n_maps` (after KV16 same-type, R0044 pair, M5 K11
   line×circle, C0067 circle-pair), so the vertex skipped the triple block
   and the Line arm relocated it to the generator's perpendicular FOOT — on
   the line's two carriers, off the third plane by the foot's along-line
   error (the wrong point of the right line; a sub-band foot would have
   passed Stage 6 silently). Fix: `pp_line_corner` joins the `n_maps < 2`
   bypass; the 3-surface Newton lands it (ρ 4.12e-6, line-corridor gate
   1.61e-3). Pin: kernel-v2 `tests/s4_line_pp_corner_chain.rs` (z-boss,
   TILTED slot, x-drilled hole; three flank corners + three generator
   pierces exact; RED `non-2-manifold` without the candidate,
   mutation-checked).

Corpus (release, 8 jobs, 600 s; wall 781.7 s; F0085 329.7 s, R0044 394.9 s,
R0019 318.4 s, F0065 112.3 s): **293C / 0W / 13E / 4EE / 0T, 2
UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed
`results.json`: exactly ONE category move (R0070 ERROR → SUPPORTED_CORRECT,
14.0 s), ZERO detail moves. R0070 struck (row below). The Stage-4 LRR
family is down to R0038 (tangency); RelocationCrossedCarrierVertex
R0050/R0085 unchanged.

## 2026-09-17 (evening) — R0070 advances UNSUPPORTED(coplanar-boolean) → ERROR: the M8 `disc-poly-holed` wall was a ROUTING gap; canonical 292C / 0W / 14E / 4EE / 0T + 2 UNSUPPORTED(coplanar-boolean)

R0070 (34 s; revolve(rectangle, 152°) boss + extrude(gear, cut) +
extrude(circle, cut), scale 1.7e-2) was the third coplanar residue case: op
3's cut cylinder puts its flat end ON the planar cap the gear cut left
behind — an all-`LineSegment` face with ONE inner loop (the gear outline).
Stage 0 classified the pair `disc_pair` and `build_disc_pair` returned
`Wall("disc-poly-holed")` (`disc_pair.rs:119`): the direct builder is a
CONVEX-containment construction and cannot express a hole. The dispatch
arm forwarded only `disc-poly-nonconvex` / `disc-crossing` to the general
overlay; every other tag raised `CoplanarFacesUnsupported`. But the
general path already consumes the shape (`face_polygon_2d` projects every
inner loop into the `PolygonWithHoles` the exact overlay segments; annular
caps and non-convex partners take that path today) — a routing gap, not a
missing algorithm (spec `m8_disc_holed_polygon_overlay.md`).

Fix: the `disc-poly-holed` tag joins the general-overlay arm
(`stage0/mod.rs`). Tests `tests/m8_disc_holed_polygon.rs` (8: a 4×4×1
plate with a square through-hole × a cylinder — containment union/cut,
hole-edge crossing union/cut, disc-over-hole union/counterbore, fixture
sanity, and a loud pin for a PRE-EXISTING boundary found on the way: a
tool with BOTH caps flush with the plate's caps while its rim crosses an
edge fails `azimuth-merge rims disagree` — also on an UNHOLED plate, so
not a hole effect; spec §7, owner `m8_rim_override_uniform_merge`). RED
5/8 without the routing change, GREEN with it.

With Stage 0 handling the pair (`disc-crossing-same-normal | pair=(133,0)`
— the cut disc crosses the gear outline) op 3 reaches Stage 4 and STOPs at
`Stage-4 relocation region around vertex 4294967295 is invalid:
LocalRefinementRequired` — the region-boundary walk in `stage4_correct.rs`
finding a boundary vertex of degree ≠ 2, the §4.4.1 mesh-updating region
class. That is R0070's honest next wall (row updated below).

Corpus (release, 8 jobs, 600 s; wall 772.1 s; F0085 321.2 s, R0044
395.6 s, F0065 112.9 s): **292C / 0W / 14E / 4EE / 0T, 2
UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed
`results.json`: exactly ONE category move (R0070 UNSUPPORTED → ERROR),
ZERO detail moves. The remaining UNSUPPORTED set is F0064/F0072 alone —
both the N17 cherchi `CoplanarPairDeferred` class (a disc rim crossing a
non-convex / gear outline reaches the general overlay, whose overlap
triangles are NOT identical on both solids), the genuine §4.5.5
identical-mesh gap.

## 2026-09-17 (later) — C0065 CONVERTED ⇒ 292C: Yang §4.5.2 op-level refinement FLIPPED ALWAYS-ON on its first MONOTONE customer, then KV14 Slice F-4 (a CLOSED torus carrying only WINDOW loops) for the body it emits; two stale adjudications overturned by re-running a 5 s ladder

Canonical corpus after the flip run (release, 8 jobs, 600 s; wall 776.9 s; F0085 327.9 s, R0044 390.2 s, F0065 112.5 s): **292C / 0W / 13E / 4EE / 0T + 3 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed `results.json`: exactly ONE category move (C0065 ERROR → SUPPORTED_CORRECT), ZERO detail moves. The other §4.5.2 customers (R0038, R0050, R0085 op 2) pay the ladder and keep their STOPs byte-identical.

**The two readings that were wrong.** (1) `yang_137_torus_plane_grazing_corner.md`
§3 (2026-07-15): "refinement alone converts a correct loud STOP into a silent
SUPPORTED_WRONG" — measured with `YANG_NSEG_FLOOR` on a tree that had no
Stage-1 junction mints; on today's tree the same knob (debug-only — release
silently ignores it) takes the case to a WATERTIGHT body and a kernel-v2
render wall. (2) `yang_452_local_refinement.md` §5 (2026-08-29): "R0015/C0065:
the torus near-tangency arm … the near-tangent loop-closure race is
invariant" — the x = 1.45 wall crosses the torus at ≥ 14.8° everywhere; the
pair has no tangency. What it has is a shallow crossing 0.05 deep under a
0.038 rim chord sag: the mesh loop reaches |y| = 0.22 of the true 0.38, never
crosses the |y| = 0.25 clip walls, and v8's relocation (0.165 = 3.85 d_ε,
the 1/sin 14.8° amplification of a within-contract mesh error) leaves the
bounded face. That is the paper's OWN refinement trigger (`:648-651`), and
§4.5.1 correctly refuses it first (FIRST_STRATEGY, owner-face hull refuses
the midpoint's projection — Fig-12(c)'s `p1`).

**The ladder is MONOTONE** (`YANG_452_REFINE=census`, release): /1.5 and /2
STOP on the same reason at a moved vertex, /3 and /4 converge (0 unpaired,
0 improper), /6+ re-opens an improper-pair wall on the denser chart. The
adopted d_ε/4 body carries all EIGHT torus∩wall∩wall corners exact
(`[1.45, ±0.25, 0.5 ± 0.12785]`, `[0.95, ±0.25, 0.5 ± 0.20646]` — closed
forms) with the wall loop clipped to |y| ≤ 0.25: #137's part (b) came free
from the Stage-1 junction mints (#146) once the mesh loop reached the walls.
§6.7's re-open criterion met verbatim ⇒ the pass is production
(`refine_452_mode()` unset = adopt; `YANG_452_REFINE=0|off` restores the
STOP-only behaviour). Clause 4 now demands unpaired == 0 AND improper == 0
(R0050's /2 body: unpaired 0, improper 55 — not adopted; STOP stands).
Deviation N62 (whole-op refinement in place of the paper's local splice —
strictly more refinement, paid only by an already-failed op). Cost on the
tangential members: R0038 0.4 s total, R0050 ≈ 3 s.

**The wall after the flip was kernel-v2's** — `TessellationFailed {
FaceId(7), "torus patch UV-CDT failed" }`: the output torus face is the
CLOSED tube minus two windows, no loop wrapping either period, the "outer"
loop bounding the complement (`YANG_TORUS_PATCH_PROBE`: "disk loop bounds the
complement"). `tessellate_torus_patch` knew a disk and a band; Slice F-4
lays one full period rectangle with both seam cuts in the largest
window-free gap (`seam_cut_in_largest_gap`), seam copies carrying the SAME
3D points, every loop a hole (`yang_stage1_curved_holed_patch.md` §"Slice
F-4"). Note for oracles: such a face has its own genus — a B-Rep
V − E + F − R reads 2 short per handle (kernel-v2 `validate_solid` says
genus 1 for this genus-2 solid); count χ from the welded render mesh, and
count only vertices some triangle references (UV-CDT pools carry orphan
Steiner points from dropped hole/exterior triangles — 395 here).

Pins: smoke `C0065`; kernel-v2 `tests/kv6d_c0065_through_slot.rs`
(genus 2 by welded χ, watertight, the eight corners as output vertices,
volume within 2 % of tube − bite); yang-rs
`torus_patch_tests::{torus_closed_with_two_windows_render,
seam_cut_in_largest_gap_clears_every_window}`.

Remaining actionable tail: 13 ERROR (R0038, R0050, R0100, R0019, R0085 and
the C-series/M8 residue rows below), unchanged but for C0065 struck.

## 2026-09-17 — C0056 CONVERTED ⇒ 291C: the §4.3.3 mint's GENERATOR arm (parallel-axis cyl×cyl), then three consumers that had never seen a line-pinched face — kernel-v2 M3d SLIT tessellation, the spur facet fraction at the render self-intersection gate, and per-FAN χ counting in the oracle; canonical **291C / 0W / 14E / 4EE / 0T + 3 U**, exactly one move

Canonical corpus after the flip run (release, 8 jobs, 600 s; wall 738.1 s; F0085 321.6 s, R0044 293.3 s, F0065 110.9 s): **291C / 0W / 14E / 4EE / 0T + 3 UNSUPPORTED(coplanar-boolean)** — per-id diff of the committed `results.json`: exactly ONE category move (C0056 ERROR → SUPPORTED_CORRECT), ZERO detail moves. Spec `yang_433_tangent_point_mesh_update.md` §11 and
`kv2_cdt_triangulation_core.md` §6d carry the measurements; the short form:

1. **The Stage-3 `AmbiguousCurve {1, 0}` was the point-form finding in line
   form.** The single candidate IS the exact generator; the arrangement's chords
   sit 4.9e-2 off it because A's 13-gon has no ruling at the tangent azimuth and
   B's 12-gon ruling there differs in the last bits between its two rims. Mint
   the generator as a RULING of both prisms (rim samples `p₀ + h·û`, identical
   non-axial bits; the axis must be exactly a coordinate axis, else decline);
   B's existing uniform slot takes the override's bits (#143). The pipeline then
   completes with the honest Mäntylä output: cusp as two vertices, the tangent
   line as two twin edge pairs, a SPUR of the outer wall / a SEAM of the hole
   wall; `validate_solid` accepts it.
2. **kernel-v2 tessellation read the spur as a 2-vertex pinch sub-ring** —
   M3d: peel it into an interior CDT constraint
   (`cdt_polygon_with_holes_floodfill_constrained`); developable pass 1.5 must
   not merge a same-loop seam duplicate.
3. **The render self-intersection gate then fired on four ~1e-4 crossings** —
   real crossings of the two RENDERS at an internal tangency (equal relative-
   sagitta steps ⇒ coincident first chords; r = R/2 is the midpoint-circle
   case). `SPUR_FACET_FRACTION = 0.5` halves the spur owner's facet width; the
   seam-carrying neighbour keeps its step. Not a band — the gate stays loud
   (thin walls r ≳ 0.9R remain a STOP).
4. **The χ oracle read V−E+F = 1**: the position weld fuses the cusp inside ONE
   shell, and the 2026-09-13 rule credited fused copies only across shells. That
   "as it must" was wrong: one B-Rep vertex per FAN is the representation, in
   one shell or two. `pinch_extra` = Σ (link components − 1).
5. **C0056's `expected_volume` was authored for a full-height hole**
   (0.75π); the cut spans 0.8 of the boss: 0.8π = 2.5133 (measured 2.5104).
   Generator knob + meta corrected (the R0004 precedent).

Named, not fixed: C0043 (same tangency, coplanar caps) takes the Stage-0 path
where the mint is not wired — M8. A slit with both ends interior (an inner
zero-area loop) is not peeled. The 2026-09-13 "4-valent exact line edge" case
still did not arise (the spur refinement subdivides only the outer copy).

Remaining actionable tail: 14 ERROR (R0038, R0050, R0100, C0065, R0019, R0085 and
the C-series/M8 residue rows below), unchanged but for C0056 struck.

## 2026-09-13 (night, latest+2) — F0060 CONVERTED ⇒ 290C: the χ = 6 was the assay ORACLE welding Mäntylä duplication, not the output; the edge-pinch split is ALWAYS-ON; canonical **290C / 0W / 15E / 4EE / 0T + 3 U**, exactly one move

Canonical after the flip run (release, 8 jobs, 600 s; wall 745.8 s at host load
< 1; F0085 328.3 s, R0044 294.7 s, F0065 111.2 s): **290C / 0W / 15E / 4EE /
0T + 3 UNSUPPORTED(coplanar-boolean)**. `git diff` of the committed
`results.json`: ONE category move (F0060 ERROR → SUPPORTED_CORRECT), ZERO
detail moves. Spec `yang_tangency_pinch_split.md` §0c has the measurements;
the short form:

1. **The previous entry's "the split never reached the B-Rep" is REFUTED one
   layer earlier.** `KV2_RECOVER_PROBE` on the raw yang output: 12 faces in
   FOUR closed shells (per lobe: cap half-disc, A-lateral triangle, B-lateral
   triangle), each lobe's tangent line its OWN `LineSegment` edge ending at
   femto-twin vertices the arrangement minted (6.3e-17 … 1.9e-16 apart), the
   tangent points (±0.3, 0, 0) as bit-identical per-sheet copies (v33/v86,
   v64/v87). χ = 2 per shell. `from_yang` pairs by vertex index and
   `recover_output_curves` fuses nothing (`loop_chains=[None]` ×12): the split
   reached the B-Rep intact. The "two valence-4 edges" were the previous
   entry's own 1e-12 weld fusing the femto-twins.
2. **The "twelve valence-1 edges" are not holes.** New `ASSAY_DUMP_OBJ`
   (per-face groups, full-precision f32) + an exact-bit census: four
   zero-width T-junctions, one per lobe corner — the A-lateral's boundary
   carries the exact chord MIDPOINT p2 of an ellipse chord p1p3 that the
   B-lateral sharing the arc does not. That is `tessellate/developable.rs`'s
   designed rule ("Boundary edges split ON their own straight 3D geometry …
   T-junction"), and `subdivide_t_junctions` in the oracle heals it. Not a
   defect.
3. **Where the 6 came from: the χ oracle counted shells as VERTEX-connected
   components of the welded render.** Bottom-left and top-left lobes share
   exactly one exact-bit vertex, (−0.3, 0, 0) (faces 340/341/342/345); the
   right pair likewise. Two spheres identified at a point read as ONE shell
   of χ = 3 ⇒ 2 shells, χ = 6, expected 4. The render has no vertex ids, so
   the position weld erases the per-sheet copies a manifold kernel must emit
   (spec §6, Mäntylä).
4. **Fix: `test-harness::oracle::shell_decomposition`.** Shells are
   EDGE-connected triangle components (exact keys where an edge pairs
   exactly; the T-subdivided cell keys on the residue path, so the walk
   crosses a one-sided chord split exactly as the pairing does); each welded
   vertex is counted once per shell it touches (`pinch_extra`). Both χ paths
   use it; details gain `+N pinch` only when N > 0 (every other detail string
   byte-identical — the zero detail moves above). It never demotes: for an
   old-correct verdict the fused-copy count P equals 2 × the extra
   edge-components Q, which is the new-correct condition. An EDGE shared by
   two sheets stays one non-manifold component (watertight still fails); a
   self-pinch inside one shell still reads one χ short. Four unit tests
   (`euler_characteristic_two_shells_touching_at_a_vertex_are_two_shells`,
   `…_on_the_hybrid_path`, `…_sharing_an_edge_still_fail`,
   `…_self_pinched_shell_still_fails`).
5. **Armed F0060 then grades CORRECT** (4 shells; V 1438 + 2 pinch, E 4292,
   F 2860, χ = 8 = 2 + 2·3; 2.0 s release) and the gate is flipped
   (`edge_pinch_split_enabled()` on unless `YANG_EDGE_PINCH_SPLIT=0`). Smoke
   pin added. The "one body or four?" adjudication: four closed shells of one
   solid — the only thing a manifold B-Rep can say about a line- and
   point-pinched point set.

**Named, not fixed:** the lobes' line edges are distinct in the render only
because their endpoints are arrangement femto-twins; a line pinch with
bit-identical per-sheet chain endpoints would render as one 4-valent exact
edge and fail the watertight oracle (no render-side per-sheet EDGE pairing).
No corpus case exercises it.

**Lesson (the third refutation of this family in one day):** every reading
that blamed a layer — "Stage 4 breaks it", "the emission loses it", "the
render loses it" — was made from a WELDED view of that layer's output.
Instrument at the layer's own identity (mesh vertex ids at Stage 4, B-Rep
vertex indices at emission, per-face groups + exact bits at the render)
before naming an owner; a weld is an oracle's model, not the object.

Remaining actionable tail: 15 ERROR (R0038, R0050, R0100, C0065, R0019, R0085
and the C-series/M8 residue rows below), unchanged but for F0060 struck.

## 2026-09-13 (night, latest+1) — F0060's EDGE-PINCH split BUILT and GATED OFF: the certificate and the placement are both proven (F0060 stops being a `NonManifoldOutput` and COMPLETES), but the answer it then gives is χ = 6 against an authored χ = 2, so the open question is the ADJUDICATION, not the machinery; default corpus UNCHANGED 289C / 0W / 16E / 4EE / 0T + 3 U, zero moves

Spec `specs/yang_tangency_pinch_split.md` §0b. `YANG_EDGE_PINCH_SPLIT=1` arms it;
OFF is the default and is byte-identical.

**The operation is an extension of the existing vertex-fan split, not a new
pass.** `split_pinch_vertices` already separates a vertex whose star falls into
≥ 2 closed fans; all it lacked was a way to PAIR the triangles on a 4-valent
star edge, where it bailed outright. `edge_pinch_sheets` supplies that from the
§0a certificate — four triangles, 2 + 2 by `InputId`, one forward and one
reverse within each operand ⇒ pair each operand's forward with the OTHER's
reverse — and the existing union-find separates the chain by itself. It returns
`None` for anything else, so a same-operand 4-valent edge, an operand with two
forward triangles, or an unattributed triangle all fall through to today's loud
gates. Four unit tests pin exactly those refusals; a fifth pins the armed
separation (the fixture's 4-triangle edge becomes two 2-triangle edges and each
sheet keeps one A and one B triangle), and a sixth pins the gate-OFF no-op.

**Placement is load-bearing, and measured.** At the existing (4a2) call site the
split is INERT on F0060: §4.4.1(b) has by then collapsed each chain, so only
`(3,76)` and `(22,48)` still certify while `(48,79)` is `4 × B#2` — and a
HALF-certified chain does not separate at all, because a chain-interior vertex's
fan ring needs BOTH of its pinch edges paired before it falls into two
components. Measured at (4a2): the certificate fires on two, refuses the third,
and the shell still reads χ = 3 with the same `v=45 e=128 f=86` as the baseline.
Moved to Stage-4 ENTRY it splits **18 vertex copies** and F0060 completes.

**Why it stays OFF, and WHERE the remaining gap is — measured, and it is
DOWNSTREAM.** Armed, F0060 grades `SUPPORTED_WRONG`
(`V(1438) − E(4292) + F(2860) = 6` over what the oracle groups as 2 shells,
against the authored `euler_target` of 2). The first reading of that number —
"the split is partial: the line contacts separate, the point contacts do not" —
is REFUTED by the mesh. `YANG_EDGE_PINCH_PROBE` reads *entry split 18 vertex
copies* (the two seven-edge line chains) and *4a2 split 2 vertex copies* (the two
lateral tangent POINTS, which the original vertex-fan rule handles once the
chains are out of its way): **all four contacts separate.**

The loss is after Stage 4. Dumping the assay's own final mesh
(`ASSAY_DUMP_STL`) and welding it independently at 1e-12 gives 2860 triangles,
V = 1434, E = 4294, χ = 0, with **two valence-4 edges and twelve valence-1
edges**. The two valence-4 edges are the tangent lines AT FULL LENGTH,
(0, −0.3, ±0.3) → (0, +0.3, ±0.3), each carrying two cap triangles (one per
side) and two lateral triangles — and the whole bottom tangent line carries
exactly **two** vertices in the render, its endpoints. kernel-v2's per-face
re-tessellation rebuilt the cap from its analytic surface and boundary loops as
geometry sharing ONE edge: the per-sheet split never reached the B-Rep. The
twelve valence-1 edges are four small triangular holes at the lobe corners by
the point tangencies — the same story at a vertex.

**So the next increment is Stage-6 EMISSION, not more mesh work**: the split
sheets must become separate FACES with their own edges and loops, and the point
split must close the loops it opens. Only then does the χ question (four lobes
joined at tangencies — one body or four?) even arise. A `SUPPORTED_WRONG` is
strictly worse than the honest `ERROR` it replaces and 0W is enforced, so the
gate does not flip before that.

Corpus gate-OFF (release, 8 jobs, 600 s; wall 752.9 s at host load ≈ 3):
**289C / 0W / 16E / 4EE / 0T + 3 U**, zero category and zero detail moves,
`results.json` byte-identical.

## 2026-09-13 (night, latest) — F0060 RE-LOCATED: its pinch is already in the ARRANGEMENT (14 over-2 edges at `s4-entry`), §4.4.1(b) REDUCES it rather than causing it, and the per-sheet split rule is FORCED by attribution + orientation; new `YANG_NM_EDGE_PROBE` census; corpus untouched

Spec `specs/yang_tangency_pinch_split.md` §0a. No behaviour change: the only
edit is a read-only, env-gated probe.

The morning's addendum put F0060's worklist at "A's cap FANS ACROSS the
generator … constrain the generator in A's cap and duplicate the generator's
shared vertices per sheet", reading the post-merge mesh. The new census — the
over-2 edge list with each incident triangle's `(input, face)`, printed at the
six Stage-4 checkpoints — reads the mesh EARLIER and moves the work:

| checkpoint | tris | open edges | **over-2 edges** |
|---|---|---|---|
| `s4-entry` | 272 | 0 | **14** |
| `after-reloc` | 272 | 0 | 14 |
| `before-3c-merge` | 272 | 0 | 14 |
| `after-3c-merge` | 172 | 0 | **3** |
| `before-validate` | 172 | 0 | 3 |

1. **The pinch is the ARRANGEMENT's output, not a Stage-4 artefact.** All 14
   over-2 edges are present before any Stage-4 pass, all of them on one of the
   two tangent lines and none anywhere else. That is the honest mesh for a
   line-pinched solid: B's lateral is tangent to BOTH of A's cap PLANES along a
   whole diameter (x = 0), and just above a cap the removed lens has half-width
   √(0.6ε), so the two halves of `A − B` meet only on the line. **§4.4.1(b)
   reduces 14 → 3; it is not the cause.** (This also retires the working
   hypothesis that a link-condition guard on the merge would fix it — built,
   measured, and it refuses exactly one pair in F0060 while the count still goes
   14 → 3; dropped unproven.)
2. **The split rule is FORCED — no radial sort, no dihedral, no tolerance.**
   Every one of the 14 carries exactly four triangles with the signature
   `2 × (A, cap face) + 2 × (B, lateral)`, one forward and one reverse per
   operand. A sheet is `cap ∪ lateral`, so pairing each A triangle with the B
   triangle of OPPOSITE orientation is the only consistent partition. That
   certificate is what replaces dihedral sorting, which is degenerate here by
   construction: the two B triangles are ZERO-AREA, lying in the cap plane,
   because the surfaces meet tangentially.
3. **So the split must run at Stage-4 ENTRY, before the §4.4.1(b) merge.**
   After the merge only two survivors still carry the discriminator —
   `(3,76) = 2×A#0 + 2×B#2` and `(22,48) = 2×A#1 + 2×B#2` — while `(48,79)`,
   the whole top diameter after the merge collapsed that chain into one edge,
   is `4 × B#2` with no A/B split left to read. The merge is not wrong to fuse
   ULP twins; it destroys evidence the split needs, so the split has to come
   first.
4. **Shape of the operation.** The over-2 edges form two CHAINS rim to rim
   along the tangent lines (bottom v1—v0—v20—v18—v16—v14—v11—v10, top
   v21—v22—v27—v29—v31—v33—v35—v36, seven edges each). Splitting a chain
   duplicates its INTERIOR vertices — the endpoints are where the two sheets
   genuinely rejoin around B's end cap and must stay shared — and re-points one
   sheet's triangles to the copies. The nest of zero-area triangles at the cap
   centre is the part that needs care.

**New instrument, kept:** `YANG_NM_EDGE_PROBE=1` prints, at each of the six
Stage-4 checkpoints, the open-edge and over-2 counts plus every over-2 edge
with its endpoints, their positions, the incident triangles and each
triangle's `(input, face)`. Byte-identical when unset. It is the natural
first question for the whole Stage-5/6 non-2-manifold family — "was the mesh
already like this when Stage 4 got it?" — which for F0060 it answers in one
line.

## 2026-09-13 (night, later) — the 30° fixture's quarantine diagnosis is REFUTED (it is NOT a boundary-walk sort), and the obvious relocation repair was BUILT, MEASURED and REFUTED too; corpus UNCHANGED at 289C / 0W / 16E / 4EE / 0T + 3 U, pipeline byte-identical

Spec `specs/yang_433_tangent_point_mesh_update.md` §7 (the relocation finding and
its refuted repair) and §8 (the re-diagnosis). No behaviour change landed: the
only pipeline edit is a read-only `KV11_PROBE` line.

**1. The quarantine note was wrong about its own cause — this is the load-bearing
finding.** The 30° symmetric fixture parked last night
(`tangency_pinch_split.rs`, r 0.4, h 4.0, hand-built `cylinder_brep`) recorded
"the four mutually tangent sheets degenerate first-order dihedral sorting,
awaiting a curvature-aware radial sort", and the memory carried that forward as
the NEXT increment. **It is not.** At `s4-entry`, `YANG_STAR_PROBE="0,-0.4,0"`
reads the minted node as a clean **12-triangle manifold vertex whose link is ONE
closed cycle** — 6 A triangles and 6 B triangles in four alternating A,B,A,B runs
of three, exactly the sector structure §6's mint was built to produce, and a
configuration `patch_boundary_cycle`'s wedge orbit already handles. The mesh
Stage 4 RECEIVES is correct; the mesh Stage 4 EMITS is not.

What actually breaks it: the two section polylines cross each other three MORE
times near the tangency — the polyhedral braid of what the exact geometry
resolves into a single node — so besides the mint there are three ellipse×ellipse
JUNCTION vertices (v34, v36, v49), each carrying one curve neighbour on each
branch. §4.5.3's junction relocation correctly sends all three to
`(plane₁ ∩ plane₂) ∩ cylinder` = the exact node, and `after-reloc` reads **four**
vertices at (0, −0.4, 0) (three of them at z = 4.441e-16). The P3b inc-4a
moved×minted weld then fuses them into the mint — but **none of the three is
adjacent to it**, so the fusion is a positional identification with no
topological path, and the union of their stars leaves edge (43, 44) — A's
generator ruling from the bottom rim to the node — with **four** incident
triangles. A 4-valent EDGE is not a vertex pinch: neither a wedge rotation nor
`split_pinch_vertices` can undo it, and `s6-wedge-walk-not-outgoing` fires at
vertex 44 on a wedge whose BOTH terminal boundary edges are incoming ((77,44) and
(64,44)). **Owner: the §4.4.1 junction mesh update (epic #169 phase 3 /
deviation N2)** — a braid collapsed onto a minted node must be RE-TRIANGULATED (a
local CDT constrained by the node's four curve arms), not relabelled. The test's
`#[ignore]` reason now carries this reading instead of the radial-sort one.

**2. The relocation band IS vacuous near tangency (defect stands), but the
obvious repair is REFUTED (not landed).** Last night's §5 guard put the R1/R2/R3
move check on the cyl×cyl arm and recorded the latent as closed. It is not: the
band is `gate = amp · budget` with `amp = 1/sin α`, and `sin α → 0` IS the
tangency. Measured (`KV11_PROBE`, extended here to print `rho`, `gate`,
`az_move` and the section's `plane_n` for every ellipse relocation): the gate
reaches **6.986e-1** at v53 and **1.302e0** at v77 — **1.7× and 3.3× the
cylinder's own radius** — and under it the azimuth closed form is accepted while
it slides v53 by **3.782e-1** (95 % of r) from one arm of its section to the
OPPOSITE arm, across the tangent point.

Taking `project_onto_ellipse_nearest` unconditionally on that arm was
implemented and measured: it does what it claims (v53 3.782e-1 → 9.765e-2, v77
1.317e-1 → 3.418e-2, both staying on their own arm) and it is **corpus-neutral**
— release, 8 jobs, 600 s, wall 745.7 s at host load ≈ 4: 289C / 0W / 16E / 4EE /
0T + 3 U with **zero category and zero detail moves** (`results.json` came back
byte-identical). But it **converts nothing** (the 30° fixture fails identically,
same vertex ids, same wedge continuations — its wall is the braid) and the
rewrite tier caught it turning `c0058_authored_geometry_union_mints_its_tangent_points`
**RED** (`NonManifoldOutput`; `s6-wedge-walk-not-outgoing` at v9 = (0, 0.4, 1),
plus an `s4-shell-euler` double-cover edge (9, 58)), A/B-confirmed. So it was
reverted.

**The lesson worth carrying: moving LESS is not the same as colliding less.** The
nearest point on a section near a tangency lies TOWARD the node, so minimizing
each vertex's move pulls more of them into the node's neighbourhood — feeding
exactly the braid of §1 above. A relocation operator cannot be judged by its move
length while the junction layer is missing.

Pins kept: `tests_unit::s433_tangent_relocation` (13, three new — the 30°
fixture's identity, the vacuity of the amplified band stated WITHOUT a budget,
and the arm-crossing invariant), all of which test the two projections directly
and so are independent of which one the pipeline picks. Remaining actionable tail
unchanged at **7** (R0038, R0050, R0100, F0060, C0065, R0019, R0085); loud by
design: 9.

**Recorded, not changed.** The ρ gate maps `cyl_cyl_point_amplification`'s
`None` — its documented "tangency-grade: no finite band" — to `f64::INFINITY`,
i.e. *everything matches*, the exact opposite of the contract
`surface_pair_point_amplification`'s own doc states for the same `None` ("the
caller keeps the flat band and the tangent-direction discriminator decides — the
SAFE fallback, never a silent everything-matches"). No vertex took that path in
either fixture (every gate was finite), so it is named here rather than changed:
it is a ρ-ACCEPTANCE change and needs its own corpus run.

## 2026-09-13 (night) — C0058 and F0058 CONVERTED by the §4.3.3 tangent-point Stage-1 MINT: the two tessellations never met at the tangent point, so give them the point — one exact vertex, identical bits, in BOTH meshes, and the arrangement resolves the four A,B,A,B sectors itself; NEW CANONICAL 289C / 0W / 16E / 4EE / 0T (+3 U), exactly two category moves and ZERO detail moves

Spec `specs/yang_433_tangent_point_mesh_update.md` §6. The earlier entries today
established the mechanism: two equal-radius cylinders whose axes cross touch at
two isolated points, the band between the section curves pinches to ZERO width
there, and the inscribed prisms therefore do not meet at all — at Stage-4 entry
NO mesh vertex lies within 1e-9 of the tangent point. Relocation moves geometry,
not CONNECTIVITY, so A's kept region stayed edge-connected across the band and
Stage 6 saw a Newell-cancelling 64-edge cycle (C0058) / a four-triangle edge
(F0058). No mesh resolution resolves a zero-width band, so refinement was never
the route (and yang2023 §5.4 certifies it does not converge near tangency).

**The fix is Yang's own sentence.** §4.4.1: *"we trim and update the meshes using
the intersection curves … **Then we set r_A = r_B = r**, so that the two
polylines in the meshes coincide with the intersection curve"* (`:552-570`), with
§4.3.3's collinear-normal test making the tangent point first class (`:518-570`).
The general pre-boolean re-trim is deviation N2's architectural closure and stays
out of scope — but the half this class needs can be done where the pipeline still
has freedom, at **Stage 1**: mint the exact tangent point into BOTH operands'
tessellations, with identical bits. Both inscribed surfaces then fall away from
that shared apex in the same normal direction with different second-order forms
(`d_A²/2r` vs `d_B²/2r`), so their intersection near the apex is the four rays
`|d_A| = |d_B|` — the four alternating A,B,A,B sectors the exact geometry has.
Nothing downstream needs a special case: A's kept region separates by ordinary
flood fill and both boundary cycles come out simple.

**`boolean::tangency` (new).** `cyl_cyl_tangent_points` is a closed form: a
cylinder's normal is radial, hence ⊥ to its axis, so a shared normal must be
`m = ±(û × v̂)/|û × v̂|`; expanding a candidate in `{û, v̂, m}` anchored at the
common perpendicular's foot `f_A` kills both axial components and leaves
`p = f_A + s_A·R_A·m`, admissible **iff** `s_A·R_A − s_B·R_B = δ` with
`δ = (b − a)·m` the signed axis offset. Equal radii + intersecting axes (δ = 0)
⇒ the TWO Steinmetz points; `δ = R_A − R_B` ⇒ one; unequal radii + intersecting
axes ⇒ none; parallel axes ⇒ `None` (generator tangency — the F0060 vehicle).
The mint uses BOTH Stage-1 channels and both are load-bearing: the face
interior carries the point, and rim samples carry its AZIMUTH onto the tube's two
rim rings so the grid has a full RULING through it and the interior splice lands
ON that ruling (a conforming 2+2 edge split) instead of fanning a mid-quad
Steiner point into three slivers. Measured face-channel-only: an operand whose
seam phase puts the tangency mid-quad produced an arrangement edge **1.35e-1 from
one exact branch and 1.88e-1 from the other** — on neither — and Stage 3 refused
it loudly (`AmbiguousCurve { candidates: 2, matched: 2 }`, both matching only
because `cyl_cyl_point_amplification` is unbounded at tangency grade, the same
weakness the morning's Stage-4 fix closed). `tangent_point_face_overrides` gates
each pair fail-closed: the canonical-TUBE
vocabulary `line_edge_cylinder_face_pierce` already uses (hole-free, outer loop
= exactly two full-circle rims, so axial containment is exact via the rim
planes); the tangency identity within the **`TAU_WORK·(1+scale)` ROUNDING band**
— never `TAU_MODEL`, which would fuse a real sub-resolution gap into a tangency
(R0053); an on-surface postcondition at `TAU_EVAL·(1+scale)`; and strict axial
containment inside BOTH tubes with the `TAU_MODEL·(1+scale)` rim margin. The
points ride the EXISTING P3a #146 / P3b inc-2 face-interior channel
(`junction_stage1_overrides` → `rebuilt_with_all_overrides` →
`splice_lateral_interior_points`, which consumes each as a 3-fan, a 2+2 edge
split if it lands on a ruling, or a loud error) and are registered in
`minted_junction_keys` like every other Stage-1 mint. A tangency is not a pierce
— no edge crosses a face — so it has no entry in `pierce` and the P3a arms
cannot see it; it is minted on the SURFACES alone.

Corpus (release, 8 jobs, 600 s; wall 762.0 s at host load ≈ 7): **289C / 0W /
16E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** — exactly TWO category moves
(C0058, F0058, both ERROR → SUPPORTED_CORRECT) and **ZERO detail moves**, so no
CORRECT case sees a different mesh. Solo: C0058 28.0 s, F0058 0.6 s release.
ALWAYS-ON; `YANG_433_TANGENT_INSERT=off|0` is the dev A/B disable. Both KV9-F1
steinmetz E2E oracles un-quarantined — the union's analytic
`V = 2·πr²h − 16r³/3` is RED gate-OFF (mutation-checked), while its subtract
twin passes gate-OFF too and is recorded as a STALE quarantine, not a
conversion. Smoke pin: F0058 (0.6 s); C0058 deliberately NOT pinned (28.0 s
release — the R0044 / F0082 debug-ratio rule), its conversion carried by the
committed corpus snapshot and the kv9 union oracle. Pins:
`tests_unit::s433_tangent_relocation` (10). **One cost, recorded:**
`tangency_pinch_split.rs`'s 30° symmetric fixture (r 0.4, h 4.0, hand-built
`cylinder_brep`) is QUARANTINED — the four sheets that now meet at its tangency
defeat the Stage-6 boundary walk (`s6-wedge-walk-not-outgoing` at vertex 44: one
wedge with BOTH terminal edges incoming, the legacy fallback also
`NonManifoldOutput`), the limitation `patch_boundary_cycle` already names as
awaiting a curvature-aware radial sort, now REACHABLE where the un-resolved
tangency kept it out of reach. Its C0058-authored twin passes a strictly
stronger oracle (no coincident-position vertex group at all). Net coverage rises:
two kernel-v2 E2E oracles un-quarantined against one fixture parked. Remaining
actionable tail: **7**
(R0038, R0050, R0100, F0060, C0065, R0019, R0085); loud by design: 9.

## 2026-09-13 (later, addendum) — the tangency family SPLITS into three owners, not one: the memory note "all six funnel to #169 phase 3" is too coarse

Measured with `YANG_STAR_PROBE` / `NONMANIFOLD_SITE_PROBE` / `YANG_LRR_PROBE`
on today's tree, no code change.

| case | tangency | does the MESH meet at it? | owner |
|---|---|---|---|
| **C0058**, **F0058** | cyl×cyl POINT | **NO** — no vertex within 1e-9 at Stage-4 entry; nearest 1.33e-1 / 2.92e-2 | §4.4.1 trim+CDT — the branches must be CUT into the mesh (`specs/yang_433_tangent_point_mesh_update.md`) |
| **R0038** | plane-tangent-cylinder GENERATOR | n/a — its degenerate caps ARE the conformal seam triangles | §4.4.1 too, and its remedy is already BANKED: `replan_degenerate_cylinder_patches` / `YANG_N2_RECDT_ENABLE` (task #168), which self-rejects at the degree-2 boundary gate (`yang_n2_stage4_cdt_mesh_updating.md` §5c.10) |
| **F0060** | plane×cyl LINE | **YES** — the generator carries mesh vertices (x = 0, z = −0.3 exactly) and `B#2` triangles lie IN it | NOT §4.4.1: a pinch-EDGE split (below) — and its ULP weld already works  **DONE 2026-09-13 (latest+2): split always-on, F0060 CORRECT** |
| **C0065**, **R0050** | torus | — | §4.5.2 REFUTED for R0050 (exact tangency, `specs/yang_452_local_refinement.md` §6); C0065 is the bounded-face containment class |

**F0060 measured.** A = cylinder r 0.3, caps at z = ±0.3; B = cylinder r 0.3 on
the y-axis (`axis_point (0, 0.3, 0)`, `axis_dir (0,−1,0)`), CUT. B is tangent to
BOTH caps along the generators x = 0, z = ±0.3. A−B near a generator is two thin
cusps (`−0.3 < z < −0.3 + x²/0.6`) meeting along it, so the solid is genuinely
LINE-pinched and its manifold B-Rep needs the tangent edge duplicated per
sheet — the sibling `yang_tangency_pinch_split.md` §0 named and deliberately
excluded ("an EDGE pinch the vertex-fan split cannot and must not touch").
Unlike C0058 the mesh DOES resolve the tangency: at Stage-4 entry the generator
point (0, 0, −0.3) carries **SIX** coincident vertices (v3, v11, v14, v16, v18,
v20, pairwise ≤ 3.673940e-17 apart, far below `TAU_WORK`) — and, measured
through the checkpoints, the existing §4.4.1(b) merge WELDS them. What survives
is the double cover: each `s4-shell-euler` edge along the generator carries 2
REAL cap triangles (off-vertices at x = ±0.15) and 2 ZERO-AREA triangles whose
three corners all lie ON the generator (e.g. tri 117 `[78, 0, 3]` =
(0, 0.3, −0.3), (0, −0.075, −0.3), (0, 0, −0.3), attributed
`B face 2 Cylinder`). **Full generator strip (`YANG_STAR_PROBE` at (0,0,−0.3), (0,−0.075,−0.3),
(0,±0.3,−0.3)).** The generator carries the chain v78 (y = 0.3) — v3 (y = 0) —
v0 (y = −0.075) — v43/v123 (y = −0.3). Three readings:

1. **The six ULP copies ARE welded** — by the existing (3c) §4.4.1(b) merge,
   which folds v11/v14/v16/v18/v20 into v3 between `before-3c-merge` and
   `after-3c-merge`. So "weld the copies" is NOT the worklist; that step already
   works. What survives is v3 with **14** triangles: the bottom cap's complete
   12-triangle fan (`A#0`, area 2.250e-2 each — correct, since B ∩ {z = −0.3} is
   the generator LINE, a measure-zero bite that removes nothing from the cap)
   plus **two ZERO-AREA `B#2` triangles** (tri 117 `[78,0,3]` area 3.840e-18,
   tri 127 `[43,78,3]` area 1.595e-17) whose three corners all lie on the
   generator. Those two are what make the cap's own fan spokes 4-valent.
2. **The zero-area triangles are LOAD-BEARING — do NOT just delete them.**
   Checked edge by edge: `(0,3)` pairs tri 117 with cap tri 1 `[2,3,0]`,
   `(123,0)` pairs tri 118 with cap tri 0 `[0,123,2]`, `(3,43)` pairs tri 127
   with cap tri 12 `[43,3,19]`, while `(78,123)` pairs 118 with B's real tri 119
   `[78,85,123]` and `(43,78)` pairs 127 with B's real tri 126 `[43,42,78]`
   (`(78,0)`/`(0,78)` cancel between 117 and 118). They are the degenerate
   STITCH that folds the surface from the cap plane onto B's lateral — zero-area
   because the two surfaces meet TANGENTIALLY there. Removing them alone leaves
   five unpaired directed edges.
3. **The real defect is that A's cap fans ACROSS the generator.** The cap's
   apex is v3, which lies ON the generator, so the spokes `(3,78)` and `(3,43)`
   run ALONG it and are used by cap triangles on BOTH sides (tri 6 `[3,8,78]`
   and tri 7 `[78,12,3]` for `(3,78)`) — i.e. the generator is an INTERIOR edge
   of the cap disc, not a constrained boundary. Add the stitches and each such
   spoke reaches four triangles: the `s4-shell-euler` double cover.
4. **The pinch-edge duplication is already PARTIAL.** At the generator's
   y = −0.3 end the cap rim vertex exists TWICE — v43 = (3.956656e-18, −0.3,
   −0.3) and v123 = (−5.906576e-17, −0.3, −0.3), 6.3e-17 apart — and the cap
   fan uses v43 on the x > 0 side (tri 12 `[43,3,19]`) and v123 on the x < 0
   side (tri 0 `[0,123,2]`). So one end of the chain is already split per sheet
   while v3, v0 and v78 are shared.

F0060's worklist is therefore a **pinch-EDGE split**: constrain the generator in
A's cap (splitting the disc into two half-discs along it), duplicate the
generator's shared vertices and edges per sheet — finishing what the y = −0.3
end already does — and let each half-disc pair with B's lateral on its own side,
so the tangential stitch stops being a four-triangle edge. None of it is the
§4.4.1 cut C0058 needs.

## 2026-09-13 (later) — C0058 and F0058 RE-DIAGNOSED: the cyl×cyl POINT-tangency pair; the meshes never meet at the tangent point, so no relocation can create the crossing the output needs — the owner is §4.4.1 mesh updating (deviation N2), NOT the Stage-6 boundary walk; a LATENT closed on the way (the cyl×cyl relocation arm had no bound on its MOVE and slid a vertex 0.4427); canonical UNCHANGED 287C / 0W / 18E / 4EE / 0T (+3 U), zero category and zero detail moves

Full measurement: `specs/yang_433_tangent_point_mesh_update.md`.

**The configuration.** Two equal-radius cylinders whose axes intersect touch at
two isolated points with COLLINEAR, same-sense normals, so the union boundary
there is the graph `y = r − min(d_A², d_B²)/2r` — a manifold point with FOUR
sectors A, B, A, B. On A's chart the region inside B is the band between the two
plane sections `z = 1 + k±·x`, and that band pinches to a single POINT at the
tangency; face A therefore splits into two faces meeting at that one vertex.

**What the meshes do (`YANG_STAR_PROBE`, the new position-keyed star dump).**
They do not meet there at all. A's seam RIDGE runs through the tangency
(v1 = (0, −0.4, 0), v17 = (0, −0.4, 2) at θ = −90°, N = 10) and the whole ridge
column survives in A's kept region while every nearby mesh crossing sits OFF the
ridge — so near z = 1 A's ridge is entirely outside B and the mesh-level
intersection detours around the tangent point (the standoff vertices read
3.80450e-1 from A's axis and 3.70751e-1 from B's, both inside the exact 0.4:
the crossing happens at FACET depth). At Stage-4 entry NEITHER case has a
vertex within 1e-9 of it; C0058's four nearest stand at 1.334403e-1 (×2) and
1.868510e-1 (×2), F0058's at 2.921888e-2 (×2) and 6.325992e-2 (×2) — the KV9-F1
standoff QUAD, √(2r·B). Stage 4 relocates the two `vert_ell_junction` vertices
onto the exact tangency, merges them (§4.4.1(b)) and `split_pinch_vertices`
splits the merged star apart again — and NONE of that touches the mesh's
CONNECTIVITY, which is what encodes "the branches do not cross". C0058's
A-lateral star keeps two triangles (`[32,33,1]` and its mirror `[32,79,17]`)
that reach from one branch ACROSS the band to the opposite seam rim; they are
the whole edge-connection between A's upper and lower sheets, so A stays ONE
patch with a 64-edge boundary whose Newell cancels (`|N|/extent² = 3.565e-17`)
→ `s6-curved-degenerate-loop`. F0058 is the same defect in perpendicular form:
all FOUR of v30's A-triangles fan onto the single lower seam vertex
v1 = (0, −0.2, −0.3), so the undirected edge (1, 30) carries four triangles —
exactly the `s4-shell-euler` χ = 3 double cover its row records.

**The boundary walk is EXONERATED.** `patch_boundary_cycle`'s wedge orbit
(#169 P3b inc-4a) resolves the crossing correctly and never falls back: at the
OTHER tangency, where the star really does present two A-fans, it pairs
(57,50)→(50,51) and (52,50)→(50,58), each within its own fan. The 64-cycle is
the honest boundary of the patch it is handed. `kv9_f1_tangency_inout_labels.md`
§2c.5a's named next increment — "junction-aware boundary-walk continuation" —
was an inference, never a measurement, and is superseded. (An angular re-fan of
the star DOES compute the right order — the 10 link vertices sort to
`86, 79, 1, 15, 36, 94, 33, 17, 31, 72`, differing from the mesh by exactly the
two link edges `(1,33)`/`(17,79)` vs `(79,1)`/`(33,17)` — but both are shared
with triangles OUTSIDE the star that carry the same mis-attachment, so it is a
strip up the seam, not a two-triangle repair.)

**Why it is §4.4.1 and not resolution.** The band has zero width AT the tangent
point, so no mesh resolution resolves it: a triangle of A adjacent to the seam
column always straddles it. Yang cuts instead — §4.4.1 *"we trim and update the
meshes using the intersection curves … we set r_A = r_B = r … through CDT we
obtain valid discretizations"* (`:552-570`) with Fig. 11 split/merge/insert, and
§4.3.3's collinear-normal test making the tangent point first-class. That is
open deviation **N2**, and this is a NEW instance of it: the 2026-08-06d census
concluded "the §4.4.1 mesh update is confirmed to be the wrong place" for the
F0067 class, whose crossings are MINTED by Stage 4. C0058/F0058 are the opposite
class — the crossing was never in the mesh — and for them §4.4.1 is the only
place. Concrete next increment, with the insert already located: for C0058's
`[32,33,1]` the `k₋` chord leaves through edge (1,33) at θ = −87.645
(z = 0.99560), 0.165° from v33, i.e. a Fig-11(b) MERGE into v33.

**Landed (a latent, zero corpus moves).** The ellipse relocation loop's cyl×cyl
arm SKIPPED the "move within band" check (`er.second_cyl.is_some() || …`) on the
reading that its amplified gate "already carries the KV9 gradient machinery". It
does not — that gate bounds the RESIDUAL, and `cyl_cyl_point_amplification` is
`INFINITY` at tangency grade, so the MOVE was unbounded. C0058's v33 slid
**4.427e-1** (22 % of the model's extent) onto a point where two other vertices
already sat, stacking three on one position; with the check applied it takes the
in-plane nearest point, move **1.1506e-1**, landing 6.78e-2 from the tangency.
Not a band and not new machinery — the R1/R2/R3 ladder the cylinder×plane path
already runs, with an unjustified exemption removed. Pinned by
`tests_unit::s433_tangent_relocation` (4 tests). Corpus (release, 8 jobs, 600 s;
wall 748.4 s): **287C / 0W / 18E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** —
ZERO category and ZERO detail moves (per-id diff against the committed
results.json). Remaining actionable tail: 9 (R0038, R0050, R0100, F0058, F0060,
C0058, C0065, R0019, R0085); loud by design: 9.

## 2026-09-13 — R0050 op 3 RE-DIAGNOSED: not the §4.5.1 corner-transit class and not a §4.5.2 resolution deficit, but EXACT TANGENCY between the two revolve tori (axis offset 0.1749237839 = R_A − R_B, exactly; min surface separation refines to 0.0); §4.5.2 gets its `d_ε` rung primitive + an op-level refinement pass under the Q3 guard shell, GATED OFF, and a SECOND adjudication (still zero customers); canonical UNCHANGED 287C / 0W / 18E / 4EE / 0T (+3 U), ZERO category and ZERO detail moves

The 2026-09-12 triple-block fix moved R0050 from op 2 to op 3, where it STOPs
`RelocationCrossedCarrierVertex v413` with `[451-transit] REFUSE
NoRealCandidate`. Full measurement in `specs/yang_452_local_refinement.md` §6.

**The site.** Two symmetric fires, `(413, 209)` and `(496, 228)`, identical
metrics (travel 6.9169e-2, overrun 3.7229e-2). `q = v209` is EXACTLY A's B-Rep
vertex 76 (nearest-vertex distance **0.0**), a true model corner of {A:5
Torus R=3.9509 r=2.6339, A:6 Plane ⊥ axis, A:9 Plane containing the axis}. A:9
is A's torus MERIDIAN DISC with three straight chords bitten out of it by
earlier ops (6-edge loop: three arcs of ONE circle at θ = [0, 1.9363],
[3.1416, 3.3033], [4.9162, 5.0779] alternating with three chords). Both
candidate corrected triples converge and both land OUTSIDE A:9's face — the
`{B:2, A:9, A:5}` one lands ON the meridian circle to 1.404e-15 but at
θ = 3.0597, inside the gap the chord v41–v76 cuts away. Bisection over all six
boundary edges finds the exact crossings of B:2 with A:9's boundary: TWO, at
t = 0.84306 on seg v76–v41 and t = 0.15694 on seg v40–v86, neither near q; the
corner q sits 1.863e-2 INSIDE B. So the mesh crossing at v413 is SPURIOUS —
B's mesh is 3.4e-2 off its own surface there, within its honest
`torus_chord_bound` 6.2932e-2 — and the transit planner is RIGHT to refuse:
there is no junction to transit to. **New instrument:
`YANG_451_CORNER_PROBE`** (census) — per §4-I9 fire, the nearest B-Rep vertex
to q and every loop edge of the far/shared/next faces with q's own reading
against it (endpoint residual, curve-aware distance, domain verdict); this is
what read A:9's topology.

**Why it is NOT §4.5.2.** The op-level ladder (`YANG_452_REFINE=census
YANG_452_ROUNDS=1.5,2,3,4,6,8,12,16`, release 2.9 s) converges at NO rung:
d_ε/2 emits a watertight body with **55** illegal self-intersections (the
kernel-v2 render gate rejects it), and d_ε/3 … d_ε/16 all fail on the SIBLING
reason `OffCurveBeyondChordBand` at a vertex that moves with the mesh. The
whole-case ladder OSCILLATES — f = 1 ✗, 2 ✗, 3 ✗ (CDT ring reject F34),
**4 ✓**, 5 ✗ (SelfIntersecting 27/38), **6 ✓**, 8 ✗ (CDT ring reject F29):
two lucky rungs out of seven with three different failure kinds between them,
the #137 "χ wanders under refinement" signature. **The certificate:** A:5 and
B:2 are EXACTLY TANGENT — parallel axes (axial offset 2.8e-16) perpendicularly
offset by 0.1749237839, which equals `R_A − R_B = 3.9508518457613926 −
3.7759280618729063` **exactly**; minimising |d_B2| over a 400×400 sample of
A's torus and refining gives **0.0000e+00** at (u, v) = (247.51°, 239.40°).
Yang's termination guarantee (`:668-670`) covers transversal intersections
only, and yang2023 §5.4 certifies refinement does not converge near tangency.
The v413 site itself IS transversal (88.23° / 29.72°), so a per-site
transversality gate would admit it — the non-convergence comes from the
tangency elsewhere on the same surface pair.

**Vehicle moves** from the §4.5.1 corner-transit epic (which correctly refuses
it) to the **§4.3.3 tangent-point insertion milestone** — the same owner the
§4.5.2 spec §5 already assigns to the R0015/C0065 torus near-tangency arm. And
§4.3.3's own disposition routes it one step further: v413 matches
`stage4_phantom.rs`'s Case-IV claim shape verbatim ({two same-input surfaces,
one other-input surface} = {A:6, A:9, B:2}), but
`specs/yang_433_case_iv_corner_phantom.md` §7 has ALREADY refused that route in
both directions — as a Stage-1 density guard (26 cases boosted, 2 converted, 8
regressed incl. R0011 ERROR → SUPPORTED_WRONG) and as a downstream rule-out
("ruling out the A-side loop leaves the B-side pieces … routes through geometry
that does not exist in the mesh and must be created. That is the phase-3
junction-layer conformal mesh update (epic #169)"). **R0050's structural owner
is epic #169's phase-3 junction layer**; expect no quick win. Note also that
`stage4_phantom`'s certificate as written does NOT flag v413 — the chord
v76–v41 HAS an in-segment root, at t = 0.84306; the honest per-CROSSING form is
"the exact root nearest THIS crossing is outside the segment and every
in-segment root is farther than the relocation budget", which
`RelocationCrossedCarrierVertex` + `NoRealCandidate` already certify together.

**R0085 op 2 re-measured on today's tree: PERSIST class.** Whole-case f=1 →
two failures (op 2 `CrossedCarrier v386`, op 3 non-2-manifold); f=2 → ONE
failure (op 3 clears, op 2 `CrossedCarrier` persists v386 → v388, the vertex
moving with the mesh). Its §4-I9 fire list is MIXED per SITE: 6 of 9 decline
`NoRealCandidate`, 3 classify and then decline at the corridor walk
(`AmbiguousExit(2)`).

**Landed (production byte-identical).** (1) `chord_rel()` is now
`CHORD_BASE / chord_refine_scale()` with a composable, panic-safe thread-local
rung set by `stage1_tessellate::with_refined_chord` — Yang §4.5.2's mesh-
resolution increase as the ONE quantity the paper uses, moving mesh density and
every derived Stage-3/4/6 band together; factors ≤ 1 clamped (coarsening while
loosening bands is P9 through the back door). Pinned by
`tests_unit::s452_chord_refine` (5 tests). (2)
`BRep::retessellated_at_current_d_eps()`. (3) `boolean::refine_452`
(`YANG_452_REFINE` unset = OFF, `census`, `1|on` dev A/B) under the Q3
guard shell: strict-decrease monitor on the unpaired-undirected-edge count
(|χ−2| is genus-0-only and would misjudge every handle-carrying union), rung
budget, output adopted only at functional zero; the transversality entry gate
is deferred (a bounded cost, not a correctness hazard). **The operand rebuild
inside the rung is load-bearing:** `boolean_once` consumes `a.as_mesh()`, so
wrapping it in the rung ALONE tightens every band against an unchanged mesh
and manufactures fresh `OffCurveBeyondChordBand` STOPs — measured.
(4) A REFUTED discriminator kept as evidence:
`YANG_S4_CARRIER_DOMAIN-RESOLUTION` reads `|d_far(q)|` against the far face's
own chord bound, and R0044 — a CONVERTED transit case — reads
`UNDER-RESOLVED` at all 6 sites (its far Cylinder's band is the whole-solid
rim AABB × 1e-2 = 72.67, a per-SOLID quantity that says nothing local).

Corpus (release, 8 jobs, 600 s; wall 749.0 s): **287C / 0W / 18E / 4EE / 0T,
3 UNSUPPORTED(coplanar-boolean)** — ZERO category moves and ZERO detail moves
against the committed results.json (per-id diff over all 312). Actionable tail
still 9, but R0050 now sits with the tangency arm rather than the relocation
walls: **R0038, R0100, F0058, F0060, C0058, R0019, R0085** (relocation /
reassembly / CDT) + **R0050, C0065** (§4.3.3 tangency).

## 2026-09-12 (night, latest) — R0081 CONVERTED: the Stage-0 emission's 2,001 asymmetric edges were the CLUSTERING's decision never written back into the solid (B's 584 gear-profile corners 4e-15 … 4e-14 from A's, identified in 2D, resolved to A's bits on the cap, emitted from B's own bits on the laterals) plus three sub-resolution-contracted rim splits below the relative identity band on 1e-4 edges; the union completes at χ = −4, which the exact-membership ladder confirms as the TRUE genus 3 (the roofed rim notch opens through four tooth gaps) — authored `euler_target: 2` corrected; NEW CANONICAL 287C / 0W / 18E / 4EE / 0T (+3 U)

R0081 (op 3: extrude(gear, 21 teeth) − rectangle notch, then a 205.46° gear
revolve of the SAME profile sketched on the cap; the 2026-09-07 PROBE row's
named next step). `YANG_STAGE0_DUMP_DIR` on op 3 + a directed-edge census of
the dumped operands: B's PRE-Stage-0 mesh is conformal (98,780 tris, 0
asymmetric edges); the emitted B carries **2,001** asymmetric directed edges
— 1,002 on cap face 0, one or two on each of ~500 cone/plane laterals —
and 3,462 of the cap's 3,466 vertices are NEW ids duplicating a B-Rep rim
vertex at 4e-15 … 4e-14 (bit-identical to an A mesh vertex: 50982 ≡ A 836,
50986 ≡ A 835 …). No overlay pair dump existed for the n-ary path; a
resolve-branch census added to `overlay_nary_group` (`YANG_COPLANAR_PROBE`)
read `corner_a=617 corner_b=4 lift=2988` against 588 B corner keys: B's
corners hit A's map because the §2b/§2c clustering (band 1e-7) had made
their keys one point (the snap-phase cross-weld is bit-equal and missed 584
of them — the fresh revolve's profile corners vs the same profile after one
boolean), the overlay resolved the shared key to A's bits, and every B
lateral tessellated from `vb` with the old bits. Same latent in the 1×1
path. Fix (spec `m8_shared_boundary_identity.md` §2d):
`stage0::nary::weld_shared_corners` — after the corner-key remap, a B
corner whose post-cluster key is an A corner key takes A's coordinates in
`vb` (the clustering's decision carried into the solid; bit-equal corners
count zero, byte-identical elsewhere). Pins
`tests_unit::s0_cluster_corner_weld` (frustum-on-box, corners nudged
4e-15; a box-on-box fixture cannot pin it — its side pairs' snap removes the
nudge; RED without the weld).

With the weld: 9 asymmetric edges at THREE cap rim edges (110,111)
(171,172) (223,224), 1.4e-4 … 4.1e-4 long. `YANG_SPLIT_PROBE`: each is a
`NEAR-MISS boundary=true identity_on=false` at 1.9e-13 … 4.3e-13 — a sweep
vertex on the edge that the sub-resolution contraction fused into a
survivor off the line by up to its band (≈ 1.3e-12 at scale 0.3), beyond
the R0053 relative identity `1e-9 · len` (1.4e-13 … 4.1e-13 on those
edges). The near-miss population on the boundary: 274 at 1e-17 … 1e-13,
none between 1e-13 and 8e-8. Fix (same spec section): `collect_edge_splits`
consults `overlay.fused` — a boundary survivor with a LOSER exactly on the
edge (exact test on the loser's position, interior parameter) is a split at
the loser's parameter, resolved at the survivor's position; provenance, no
band (an off-line vertex without a fusion record stays what it was). Pins
`edge_split_provenance_tests` (micro square 1.4e-4, survivor 3.5e-13 off:
split with a record, none without, none for an off-edge loser).

Both emissions conformal (0 asymmetric edges); op 3 completes for the first
time — `SUPPORTED_WRONG: V − E + F = −4 (expected 2)`. Adjudicated: the
in-line exact-volume oracle did not flag; the output STL's cap-plane
triangles are 12 (all facing INTO the notch — the revolve cap roofing the
rectangle notch at the rim), one boundary loop of 14 edges in 8 alternating
runs — 4 against the notch walls, 4 against the revolve's lateral = four
openings through the tooth gaps; one cavity with four openings is three
handles, χ = −4 exactly. The exact-membership ladder reads boundary χ −4 /
1 component at 256, 512 and 768 cells on phases ½ and ¼ (35 s). The
Cherchi sidecar union of the emitted operands read χ = 0 but with 3,400
edges of usage 3 — uncertified, not a verdict. `R0081.meta.json`
`euler_target` 2 → −4 (description amended); pins
`assay_exact_membership::r0081_reads_genus_three`,
`assay_euler_consistency::historical_authoring_fixes_pinned`. NOT
smoke-pinned (206 s release — the R0044 rule).

Corpus (release, 8 jobs, 600 s; wall 738.6 s at host load ≈ 1.3 → 4; F0085
323.5 s, R0044 292.7 s, R0019 318.7 s, R0081 206.3 s): **287C / 0W / 18E /
4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** — exactly ONE category move
(R0081 ERROR → SUPPORTED_CORRECT), ZERO detail moves (per-id category +
detail diff against the committed results.json). Rewrite tier green.
Remaining actionable tail: 9 (R0038, R0050, R0100, F0058, F0060, C0058,
C0065, R0019, R0085); loud by design: 9.

## 2026-09-12 (late) — C0044 CONVERTED: the flush SAME-RADIUS cylinder stack's two caps are ONE disc, which the disc∩disc builder classified by strict containment (false both ways) and then as a "lens" left to the arrangement — two rims differing by ulps (each cap samples the circle with its own seam phase); a stray cap fan triangle survived into a non-2-manifold reassembly. Stage 0 now emits one shared fan over the MERGED rim ring to both caps and the ring to both laterals (Yang §4.5.5's identical boundary sampling); NEW CANONICAL 286C / 0W / 19E / 4EE / 0T (+3 U)

C0044 (0.2 s; `extrude(circle r=1, h=1)` + the same on its top cap + an
r=0.3 bore through both — the M8-annular tube, χ=0) STOPped at op 2, the
union of the two stacked cylinders, `reassembled output would be
non-2-manifold`. `YANG_STAGE0_DUMP_DIR`: Stage 0 saw the pair (`face_a=1
face_b=0 opposite=true`, `cyl_pairs: 1`) and emitted nothing — both meshes
byte-identical pre/post. The two caps are the SAME circle (centre (0,0,1),
r=1, N=13 each) but their Stage-1 rims differ by ulps (A's top rim
`0.4647231720437686` vs B's bottom rim `0.46472317204376845`; A's own bottom
rim carries B's bits): Stage 1 samples each cap with its own in-plane basis
and seam phase (seam at (0,−1,·), φ₀ = −π/2 inexact). `build_disc_disc_
containment` tests STRICT containment (exact) — false both ways for identical
rims — then `convex_rings_overlap` (true: ulp-inside vertices) → the
"crossing rims / lens" `DiscPair::Empty`, whose comment delegated the lens to
cherchi. `NONMANIFOLD_SITE_PROBE`: `i6-edge-overuse (14,15) fwd=1 rev=0` —
output tri 13 = A's INPUT tri 13 `[(0,0,1), (0,−1,1), (0.4647,−0.8855,1)]`
(face 1's first fan triangle), single-labelled, whole; its rim edge carries
A's lateral and B's lateral correctly; the rim vertex is the weld cluster
`{14, 15, 18}`. Every other cap triangle was dropped by the sheet rule.

Harness reproduction: the historical `z_cylinder` fixture seams at +x
(sample angles exact multiples of 2π/N, both caps bit-identical) and PASSED;
seamed at −y like the corpus it reproduces: union `NonManifoldOutput`,
subtract `NonManifoldInput`.

Fix (spec `specs/m8_identical_disc_pair.md`, always-on): `stage0::disc_pair::
build_identical_discs`, tried before the containment tests — circle
identity within the KV10 rounding band `TAU_WORK·(1+scale)` (centres AND
radii; never `TAU_MODEL`, the R0053 lesson); the rings merged about A's
centre (a B sample within the band of its angularly nearest A sample is
FUSED — A's bits; otherwise INSERTED); one fan over the merged ring emitted
to BOTH caps (B swapped iff opposite) and the merged ring registered as a rim
override on BOTH circle edges, so each lateral samples what the fan carries
(the task-#143 slot merge takes A's bits on B's ulp-twin slots; insertions
route the azimuth-merge strip, and each inserted sample also gets its
exact `opposite_rim_image` on the lateral's OTHER rim — the strip pairs a
lateral's two rims 1:1 and refused `13 vs 26` on the mismatched-seam
fixture without it); B's rim seam vertex cross-welded onto the A
sample it fused with (the rim build refuses a seam slot whose bits differ
from the B-Rep vertex). A B sample beyond the band but inside the rim
build's absolute `TAU_MODEL` merge ceiling is refused loudly
(`disc-identical-subres`, the typed residue) — it would be merged away while
the fan still carried it. Pins: `tests/m8_disc_coplanar.rs` (union −y seams,
subtract keeps the body, mismatched +x/−y seams = the pure INSERT half; the
13 historical disc tests byte-identical), kernel-v2
`m8_identical_disc_stack::flush_same_radius_cylinder_stack_then_bore` (the
real extrude path, all three ops), test-harness
`smoke_union_flush_same_radius_cylinder_stack` + the C0044 pin. C0044 solo:
SUPPORTED_CORRECT 0.9 s.

Corpus (release, 8 jobs, 600 s; wall 742.3 s at load ≈ 4; F0085 327.6 s,
R0044 291.0 s, R0019 317.8 s, R0081 205.0 s): **286C / 0W / 19E / 4EE / 0T,
3 UNSUPPORTED(coplanar-boolean)** — exactly ONE category move (C0044
ERROR → SUPPORTED_CORRECT), ZERO detail moves (per-id category + detail
diff against the committed results.json). Remaining actionable tail: 10
(R0038, R0050, R0100, F0058, F0060, C0058, C0065, R0019, R0085, R0081);
loud by design: 9.

## 2026-09-12 (night, later) — R0019 advances a wall: the I6 backstop fired on a NEEDLE pleat (a B strip diagonal between two rim-junction mints lying in A's cap plane, sliced by A's cap triangles' slightly different exact planes into opposite-winding slivers 3.9e-4 long and 1.3e-18 high) that the I6.6 bunched-pleat test could not admit; the test is now "no f64 area" (height above the longest edge within the rounding band); R0019 STOPs one crate later at kernel-v2's ring-reject (FaceId 651, 348 s); R0085 op 3 moves the same way (backstop → Stage-6 non-2-manifold); canonical 285C / 0W / 20E / 4EE / 0T (+3 U) category-identical

The other STALE row. `NONMANIFOLD_SITE_PROBE`: three `i6-wedge-dedup:
REJECT(winding)` sites, each an A-cap sliver (input tri of the cylinder's
cap plane, face 0) and a B-cone sliver (face 128, half-angle 1.274, of the
243° gear revolve) on one welded triple with OPPOSITE windings; first site
compact `[148, 149, 150]` = raw `[161, 162, 163]` / `[161, 32136, 163]`,
weld cluster `149 = {162, 170, 171, 32136}`. Measured from the dumped
coordinates: all three points ON A's cap plane (|n·p + d| ≤ 8.7e-19),
163 at t = 0.806 along 161 → 162 (length 3.876e-4) and 1.288e-18 off the
line — area 2.5e-22, a NEEDLE. B's input triangle `[30923, 30924, 30691]`
has 161 and 162 as two of its vertices bit-exactly: the strip diagonal
between two rim-junction mints on adjacent rims of the cone band, both
minted ON A's cap, so the diagonal lies in the cap plane within rounding
(apex 30924 is 1.5e-4 below it). A's cap is planar only in f64 — its
triangles' exact planes differ at the 1e-18 order — so each A triangle
crosses the diagonal at its own exact point and the arrangement emits
slivers of exact area ~1e-22 along it, one per operand, welded onto one
triple. I6.6 (2026-09-07) tests all three pairwise separations against
the rounding band — the R0049 BUNCHED pleat — and a needle's separations
are macroscopic, so it fell to the backstop.

Rule (spec §7.1): "no f64 image" = "no f64 AREA" — the pair cancels iff
the triple's height above its longest edge is within `TAU_WORK·(1 +
scale)` (three coincident points count as degenerate). The bunched pleat
satisfies it trivially, the needle by its height; the a4 adversary
(macroscopic coincident faces) keeps a macroscopic height and stays loud,
as do same-winding pairs and ≥3-copy groups. Only a case that STOPped at
the backstop can move (the old test returned `Err` exactly where the new
one cancels). R0019: 3 needles cancel in the natural pass, 2 more in the
graze-refine pass; the boolean completes at Stage 6 and kernel-v2's render
CDT rejects output face 651's ring — the 2026-09-07 (night) wall restored
(then FaceId 649 at 318 s). Pins: `needle_pleat_cancels_and_compacts`
(the measured triple), `needle_with_feature_height_stays_loud` (middle
point lifted 1e-6).

Corpus (release, 8 jobs, 600 s; wall 848.7 s at host load ≈ 10; F0085
369.2 s, R0044 350.5 s, R0019 393.8 s): **285C / 0W / 20E / 4EE / 0T,
3 UNSUPPORTED(coplanar-boolean)** — category-identical, exactly TWO detail
moves, both backstop customers: R0019 (`input B-Rep is not 2-manifold` →
kernel-v2 `TessellationFailed FaceId(651) ring rejected by CDT`) and R0085
op 3 (`input B-Rep is not 2-manifold` → `reassembled output would be
non-2-manifold`; op 2's `RelocationCrossedCarrierVertex` v386 unchanged).
The `NonManifoldInput` family is EMPTY again.

R0019's NEW wall, probed the same night (`KV2_RING_REJECT_PROBE=1`,
`YANG_S5_FOLD_PROBE=1 YANG_S6_LOOP_SIMPLICITY=1`; 349 s): kernel-v2 rejects
A's cylinder LATERAL ring (750 vertices in the unrolled chart; 4 proper
crossings at (608,610) (608,611) (612,614) (686,688); the loop walks out
7e-7 … 1e-5 and straight back — turns of 175–180° at 283/284, 610/611,
613/614, 687/688). Stage 5's fold probe names the mints: junction vertices
relocated across their chain neighbours — face 1 (the lateral) k=196
`LineSegment×Ellipse` on `A:Cylinder+B:Cone`, apex MOVED 5.07e-4 over a
1.88e-7 pre-edge (turn 144.6° → 156.3°); k=343 `Ellipse×LineSegment`,
1.84e-5 over 1.97e-6; k=380 `LineSegment×Ellipse`, 2.09e-5 over 1.06e-5 —
and, in the natural pass, face 0 (A's cap) k=74 `Hyperbola×LineSegment` on
`A:Plane+B:Cone`, apex 1.30e-3 (`[s6-simplicity] class=MINTED_BY_S4
disp_over_min_seg=6459.58`, cross_pre=0). The graze-refine pass clears the
cap (planar loops simple) but not the lateral. That is the §4-I7 OFF-CURVE
GROSS class — displacement tens to thousands of local edges, which I7
assigned to §4.5.2 local refinement (and which the §4.5.1 corner-transit
epic owns for R0085/R0011) — not a per-case fix. Row updated to CONFIRMED.

## 2026-09-12 (night) — F0082 CONVERTED: the planar CDT path ran no §4.5.4 chart scan, so a re-entering cap whose plane∩plane∩wall corners sit 1.457e-3 inside its rim (under a 34.5° rim chord at N = 9) STOPped at the CDT's "failed to triangulate" one op after the corners were minted; the scan now runs on every planar curved-CDT face and derives the rim density that clears the corner (N = 38); NEW CANONICAL 285C / 0W / 20E / 4EE / 0T (+3 U)

F0082 (15 ops, off-axis chained extrudes, tilt 0–5°; each sketch plane at
the previous op's top centre). The ledger row (`near-duplicate junction
verts v588≈v601`, #169 Phase B) was STALE: the live STOP was op 12's INPUT
gate — `yang-rs rejected the converted input B-Rep: malformed B-Rep
topology: face 372: CDT triangulation failed: CDT backend failed to
triangulate` at 13.8 s.

**Anatomy (measured, `YANG_CDT_PROBE=372` + a fitted-circle script over the
dumped 3-D loop).** Face 372 is the base cap of op 11's cylinder
(r 0.212325, centre = op 10's top centre) as op 11's union left it: the cap
plane and the rectangle's top plane pass through the same point and differ
by ~2°, so they meet in a line L through the disc centre (azimuth 27.6°);
the cap survives above the rectangle top on one side of L plus the wall
overhangs. The loop (11 vertices, 6 edges): L as a diameter chord
`792 → 780`, the −x wall's 3e-3 stub `780 → 781`, three `Circle` edges
sampled 3–4 deep covering the 238° rim arc `781 … 786`, and the +x wall
`786 → 792`. Every rim chain vertex is on the fitted circle to 1e-16; the
two L∩wall corners `792` (27.6°) and `780` (207.6°) are exactly on the cap
plane and **1.457e-3 inside the rim** — a real feature (the 0.0019-wide
overhang sliver between the wall and the rim at the corner's height), not a
defect. The pass's shared N was 9 (`[stage1-nseg] n_seg=9 d_eps=1.38e-2`,
19 circles), so the rim chord `787 → 819` spans 34.5° with sagitta 1.3e-2
and passes 7.7e-3 INSIDE corner 792; both corner chords cross it (the 2-D
scan reports exactly `(792→780) × (787→819)` and `(787→819) × (786→792)`),
the ring is not simple, and the flood-fill CDT refused it. The 2026-09-05
thin-band section had recorded this exact gap: "The planar-CDT path has no
scan yet (no corpus case fails there; census first)."

**Fix (spec `yang_stage1_curved_holed_patch.md` "The planar path's scan").**
`tessellate_planar_curved_cdt_face` runs `chart_polygon_crossings` on its
projected boundary polygons before either CDT variant and, on a crossing,
returns the typed `Stage1ChartCrossing` with the rim demand from
`chart_rim_demand` — the cone rule made chart-generic (`RimChart {center,
ell, radius}`; the cone wrapper is byte-identical; in the plane the circle
IS its chart image, so the crossed corner's distance is its exact in-plane
radial gap). The driver's existing §4.5.4 retry re-runs the pass at that N.
Endpoint rule CHANGED on both charts: `d` is the smaller crossed-endpoint
distance among the endpoints OFF the rim (band `1e-9·(1 + ell)`) — the old
plain min measured a chord leaving a rim vertex as 0 and derived nothing,
although the crossing exists because of the chord's inside endpoint (the
rim chords must pass outside IT; near the rim vertex the chord departs the
circle more steeply than any shorter rim chord). Both-on-rim still derives
nothing. Measured: demand N = 38 (`sag(0.212325, 38) = 7.25e-4 ≤ 7.29e-4`;
N = 37 gives 7.65e-4); `[stage1-chart-refine] round 0: face 372
crossings=2 N 9 -> 38` on every re-tessellation of op 12's input; op 12
completes and so do ops 13–15: F0082 SUPPORTED_CORRECT 53.8 s, all in-line
oracles (genus 0, watertight, 15 monotone volume steps).

Pins: `tests_unit/s1_planar_chart_crossing.rs` (the measured face-372 shape
as one planar face — one pass reports 2 crossings with demand exactly 38,
RED without the wiring with F0082's verbatim failure text, mutation-checked;
the driver tessellates it fold-free within 1 % of the exact area with both
corners as output vertices; the planar demand measures from the circle's
centre) and the updated cone pin `rim_demand_halves_the_crossed_vertex_distance`
(a chord leaving the rim derives the inside point's N; both-on-rim ⇒ None).

Corpus (release, 8 jobs, 600 s; wall 845 s on a host at load ≈ 8 — F0085
376.2 s, R0044 355.5 s, F0082 61.7 s): **285C / 0W / 20E / 4EE / 0T,
3 UNSUPPORTED(coplanar-boolean)** — exactly one category move (F0082
ERROR → SUPPORTED_CORRECT), ZERO detail moves (a simple polygon costs one
scan; no other face crossed). NOT smoke-pinned: under the debug gate F0082 measured `TIMEOUT — timeout after 720s CPU` (the R0044 rule: a > 11× debug ratio; the snapshot + the yang-rs unit pins carry the conversion). Remaining actionable ERROR
tail: 11 (R0038, R0050, R0100, F0058, F0060, C0044, C0058, C0065, R0019,
R0085, R0081); loud by design: 9.

## 2026-09-12 (later) — R0050 advances a wall: a TORUS-edge endpoint that is also a conic endpoint with exactly three incident surfaces was the torus block's unconditional endpoint-mix STOP; the triple block now admits it (op 2 completes; op 3 STOPs at §4-I9 `RelocationCrossedCarrierVertex` v413, the §4.5.1 corner-transit class); canonical 284C / 0W / 21E / 4EE / 0T (+3 U) category-identical

R0050 (0.8 s; revolve(rectangle, boss) 345° + revolve(circle, cut) 115° +
revolve(circle, boss) 330°, scale 11.5; the ledger row said v58 / v125 —
STALE, live v122). Op 2 = the ring (cylinder r 2.5406 about A's axis)
minus a torus segment (R 3.9509, r 2.6339) about a PARALLEL axis. Probe
(`YANG_V_PROBE=122`, `YANG_LRR_SITE`): v122 has `line=true torus=true`
only — the endpoint of a `LineSegment` (121,122) = the segment's cap plane
(parallel to both axes) × A's cylinder RULING, and of the untyped
torus∩cylinder pair chain; the STOP site was `stage4_correct.rs:12444`,
the torus block's "torus-edge endpoint that is also a CONIC endpoint" guard
(`endpoint_set.contains(&v)`), which fires unconditionally (`endpoints` is
only ever pruned by the triple block). The vertex's `inc0` surfaces dedup to
exactly {Cylinder, Plane, Torus} — the three-surface corner the triple
block solves — but a torus edge populates no conic map, so `n_maps = 1`
and the block skipped it: the C0067 class again with a torus edge as the
uncounted second curve.

Fix (spec `yang_stage4_conic_triple_junction.md`, "Torus-edge candidates"):
`torus_edge_verts` joins the triple block's candidate chain; a torus vertex
that is a conic endpoint bypasses the `n_maps < 2` skip; resolved vertices
enter `triple_resolved` and the torus block skips them before its guard.
Monotone by construction (the mix always STOPped). Measured: v122 / v129
relocate with ρ 2.6422e-1 vs gate 1.5953 (d_ε 3.2714e-1, sin θ 0.41014,
curve corridor — one plane, no junction line); op 2 completes. Tests:
`tests_unit/s4_torus_conic_corner.rs` (2) and kernel-v2
`kv6d_closed_torus::partial_torus_cap_rulings_meet_the_tube_on_a_cylinder`
(a 40° torus segment cut from a cylinder about a parallel axis; RED at LRR
v25 without the admission — mutation checked — GREEN with it; its
watertightness pairing is T-junction-aware because the windowed lateral's
chart refinement subdivides its boundary one-sidedly, kernel-v2's PR-TH1
render contract).

Op 3's wall (`YANG_S4_CARRIER_DOMAIN=census`): the union with the second
torus relocates torus vertex v413 (patches {A:6, A:9, B:2}; pre exact on
both A planes, 3.4e-2 off the torus) by 6.9e-2 and CROSSES A's own corner
v209 (an A-only vertex on A:5/A:6/A:9) with overrun 3.7e-2 — the §4-I9
postcondition STOPs typed, and the §4.5.1 transit planner declines
(`[451-transit] REFUSE NoRealCandidate`, the standing STOP). Same class as
R0085 op 1 (v386) and the R0044/R0011 census rows: the corner-transit
epic's open increment (`specs/yang_451_corner_transit.md`), not a
per-case fix.

Corpus (release, 8 jobs, 600 s; wall 730 s; F0085 331.2 s, R0044 295.9 s):
**284C / 0W / 21E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** —
category-identical, exactly one detail move (R0050 op-2 LRR v122 → op-3
`RelocationCrossedCarrierVertex` v413).

## 2026-09-12 — C0067 CONVERTED: the polar notch's {sphere, wall, wall} corners are junctions of two NON-coplanar sphere-section circles; Stage 4 demoted each into the M8 disc∩disc (coplanar lens) junction map, whose closed form returned `None` → `LocalRefinementRequired`, and the triple block never scanned a junction map (the fourth "junction map counts zero toward `n_maps`" exclusion); NEW CANONICAL 284C / 0W / 21E / 4EE / 0T (+3 U)

C0067 (0.2 s; revolve(circle, boss) + extrude(rectangle, cut) — the sphere
r 0.4 at (0, 0, 0.5) via an on-axis circle revolve, cut by the polar notch
|x|, |y| ≤ 0.15 from z = 0.7 up through the pole). Picked as the fastest
actionable Stage-4 relocation wall. Anatomy (`YANG_V_PROBE=128`,
`YANG_LRR_PROBE`, 2026-09-12): v128 = (0.15, 0.15, 0.8315) is the endpoint of
two `Curve::Circle` edges — sphere ∩ {x = 0.15} and sphere ∩ {y = 0.15}, both
r 0.3708, normals x̂ / ŷ — with `circle_junction=true` and every other conic
flag false; its `inc0` surfaces dedup to exactly three {Sphere, Plane x,
Plane y}: the box EDGE piercing the sphere, i.e. the "two planes among the
three" corner the 2026-09-11 junction-line metric was written for.
`insert_circle_or_junction` had DEMOTED the vertex out of `vert_circle` into
`vert_circle_junction` (two distinct circles), so it sat in ZERO of the maps
the triple block scans (`n_maps = 0`), and the M8 disc∩disc arm's
`coplanar_circle_circle_intersection` — coplanar lens corners only —
returned `None` for the perpendicular pair → the LRR STOP. Same accidental
exclusion class as KV16 same-type, the R0044 surface-pair bucket and M5 K11's
line×circle (`specs/m5_surface_pair_curve.md` "The triple block never saw it
either"), each closed per map; this is the fourth.

Fix (spec `yang_stage4_conic_triple_junction.md`, "Junction-map candidates
amendment"): the triple block's candidate chain adds
`vert_circle_junction.keys()`; the `n_maps < 2` skip is bypassed when the
pair is NOT coplanar (`stage4_relocate::circles_coplanar`, factored out of
the closed form so both sites share one identity band); the bookkeeping tail
removes a resolved vertex from `vert_circle_junction`. A coplanar pair keeps
its closed form byte-identically; ≠ 3-surface junctions keep the block's
bails. Measured: all four corners relocate along the box edge — ρ 7.6544e-3 /
8.7163e-3 against the line-corridor gate 3.2688e-2 (d_ε 1.3856e-2, |L̂·n|
0.8478) — and every in-line oracle (exact volume, composition) passes.
Tests: `tests_unit/s4_circle_pair_corner.rs` (4) and kernel-v2
`kv6d_sphere_revolve::closed_sphere_boolean_polar_notch` (RED at LRR v156
without the wiring — mutation checked — GREEN with it: 6 faces, genus 0,
watertight, the four exact corners are output vertices, the pocket volume is
removed). Smoke pin C0067.

Corpus (release, 8 jobs, 600 s; wall 712 s; F0085 317.6 s, R0044 293.2 s):
**284C / 0W / 21E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** — exactly one
category move (C0067 ERROR → SUPPORTED_CORRECT), zero detail moves.

The remaining 21 ERROR rows: 9 are loud BY DESIGN (C0043/C0056 internal
tangency, C0046/C0107/C0108 0-D contact, C0109 point-tangent cavity,
C0111/C0113 sub-resolution gap, C0118 micro-graze — scope sign-off
candidates) and 12 are actionable: C0044 (M8 flush annular stack), C0058
(s6-curved-degenerate-loop), C0065 (#137 genuine escape), F0058/F0060
(s4-shell-euler χ=3), F0082 (input `face 372: CDT triangulation failed`,
Extrude 12 — its ledger row still says non-2-manifold), R0019 (`input B-Rep
is not 2-manifold`, 156 s — the row says ring-reject FaceId 649), R0038
(tangent-generator LRR), R0050 (LRR v122 — the row says v58 / v125), R0081
(Stage-0 emission of the fresh gear revolve), R0085 (op 1
`RelocationCrossedCarrierVertex` v386 + op 2 `input B-Rep is not
2-manifold`, 93 s), R0100 (§4.3.3 Case-IV corner phantom).

## 2026-09-11 (night, fourth) — R0070 advances ERROR → UNSUPPORTED(coplanar-boolean): Stage-6 labelled a bounded cylinder patch inside-out (outer = the MOST-EDGES cycle; its 226-edge ellipse-chain hole outnumbered the 14-edge outer rim), the next op's holed chart CDT emptied the face; outer loop now chosen by EXTENT on bounded cylinder/cone patches; canonical 283C / 0W / 22E / 4EE / 0T (+3 U)

R0070 (6 s; revolve(rectangle) + extrude(gear, cut) + extrude(circle, cut),
scale 1.7e-2) failed at op 3's INPUT conversion: `face 134: holed lateral CDT
failed: degenerate CDT input`. Anatomy (`YANG_T145_PROBE`, `YANG_T133_PROBE`,
offline polygon census): face 134 is a cylinder lateral (r 0.0228) of op 2's
output bounded by an outer loop of 226 two-point Ellipse arcs (the gear
flanks' sections) — chart area 3.7e-5 — and ONE hole of 14 edges — chart area
7.3e-4, twenty times larger. The labels were inverted: `stage5_topology`'s
curved branch chose the outer loop as the cycle with the MOST edges (tie →
lowest vertex), while the planar branch chooses the largest |Newell area|.
Edge count is sampling density, not extent; the Slice-A chart CDT dropped
everything inside the "hole" and emitted nothing (`tris.is_empty()` ⇒
`DegenerateInput`).

Fix: `select_outer_cycle` (stage5_topology.rs) — for a BOUNDED patch on a
cylinder or cone (no cycle winds the axis: the Slice-A/D shapes whose labels
the chart CDT consumes) the outer loop is the largest-|N| cycle, ties → most
edges → lowest vertex; a periodic STRIP (any encircling cycle) and every other
surface kind keep the historical most-edges choice byte-identically. Tests
`tests_unit/s6_outer_loop_by_extent.rs` (2).

**A latent found on the way (R0099):** the first cut applied the extent rule
to strips too; R0099's tube (two rims, equal edge counts, |N| within 0.13 %)
relabelled its rims and ONE OP LATER kernel-v2's import tripped
`VertexOffSurface` on FaceId(18) (`cylpatch-vertex`, a vertex 6.1e-2 off a
r = 3.125 cylinder, band 8e-9). A strip's rim labels carry no geometry
(Slice B classifies by winding), so kernel-v2's `from_yang_brep` has a label
SENSITIVITY on cylinder patches — unprobed; the guard restores the historical
labels (R0099 CORRECT again), and this row records the latent.

Corpus (release, 8 jobs, 600 s; F0085 335.0 s, R0044 290.7 s): **283C / 0W /
22E / 4EE / 0T, 3 UNSUPPORTED(coplanar-boolean)** — exactly one category move
(R0070 ERROR → UNSUPPORTED: with its face labels right, op 3 reaches the M8
Stage-0 boundary `disc-poly-holed | pair=(133,0)` — the cut disc against a
HOLED planar face of the gear-cut output, `YANG_COPLANAR_PROBE`; the same
bucket as F0064/F0072), zero detail moves.

## 2026-09-11 (night, third) — R0015 CONVERTED: an n-ary Stage-0 plane group stamped ONE `opposite` flag on every pair while A's sketch-plane fragments have MIXED orientation, and the §4.5.5 sheet rule matched a membrane to the FIRST pair on its plane — a STACKED membrane was kept as flush; NEW CANONICAL 283C / 0W / 23E / 4EE / 0T

R0015 (0.6 s; 3 ops at scale 1.1e-4: revolve(rectangle, 60°) + extrude(circle)
+ revolve(circle, 306°); the last op's auto-union) reached Stage-6
`reassembled output would be non-2-manifold` once R0026's false containment
STOP was cleared. Anatomy (`NONMANIFOLD_SITE_PROBE`, `YANG_STAGE0_DUMP_DIR`
metas + an offline winding census of `001_union_a/b.obj`):

- 21 `i6-edge-overuse` edges (fwd=2 rev=1 / fwd=1 rev=2), each pairing a
  multi-label sheet triangle sourced from BOTH inputs (`[(A,73),(B,26)]`)
  with a B-only cap triangle on the SAME side of a rim edge.
- Op 3's Stage 0 is an n-ary group: the torus's end cap (B#0, +n̂) overlays
  FOUR of A's faces on the sketch plane — A#0/A#1 wound +n̂ (10 tris, area
  1.36e-10 each) and A#7/A#8 wound −n̂ (9 tris, 4.14e-10 each), the mixed-
  orientation group `m8_mixed_orientation_nary.md` (task #147 slice h) was
  built to admit — with `A-dots=[(0,+1),(1,+1),(7,-1),(8,-1)]` in that spec's
  own words. B's cap is FLUSH with A#0/A#1 (union: keep the membrane once)
  and STACKED against A#7/A#8 (union: the membrane is interior — drop both
  copies). The meta printed `opposite=false` for all four pairs.
- `overlay_nary_group` computed `opposite` ONCE (side B vs the group frame)
  and stamped it on every `PairPlane`; `face_swap_a` handled the A faces'
  winding only. And `boolean()`'s (3b) sheet rule matched a sheet to the
  FIRST pair whose plane contains its centroid — all four share the plane —
  so every sheet read pair (0,0)'s flag: the (7,0) membrane was kept "flush",
  wound −n̂ as A#7's copy, and double-covered the rim edge with B's own cap
  triangle (edge (0,57): A tri 73 = B tri 26, opposite windings — the
  identical overlap copies; B tri 25 the B-only neighbour).

Fix (spec `m8_mixed_orientation_nary.md` §6): per-PAIR `opposite =
face_swap_a(face_a) != opposite_b` in the n-ary emission (uniform groups
byte-identical), and the sheet rule resolves a membrane by its OWN
(face_a, face_b) — `la.source` through the Stage-0 `tri_face_a/b` maps —
falling back to the plane match only when every pair on the plane agrees
(the 1×1 and uniform cases, unchanged). Test
`nary_mixed_orientation_union_keeps_flush_drops_stacked_membranes` (the
slice-h fixture unioned end to end: pairs carry both flags, watertight,
exact volume 4.125; RED with the group flag — mutation-checked).

Corpus (release, 8 jobs, 600 s; F0085 331.0 s, R0044 290.8 s): **283C / 0W /
23E / 4EE / 0T** — exactly one category move (R0015 ERROR →
SUPPORTED_CORRECT, 2.8 s, all in-line checks), zero detail moves. Smoke pin
R0015 added. C0044 (the M8 flush annular stack, `i6-edge-overuse` 0.2 s)
unchanged — its overuse is a 1×1 pair, not this class.

## 2026-09-11 (night, later) — R0026 CONVERTED: the partner-hull containment reading identified faces by bit-exact plane equality while the PR-YR27 patch merge (whose result the incidence names) identifies them within TAU_WORK on the unit (n̂, d̂) — one face, two identities; R0015 advances the same false STOP to Stage 6; NEW CANONICAL 282C / 0W / 24E / 4EE / 0T

After Slice G (section below) R0026 STOPped at `stage4_correct.rs:12483`,
the torus block's bounded-face containment, on v677. Anatomy
(`YANG_TORUS_PROBE` + a new `site=partner_hull` probe inside
`planar_partner_hull_contains`, `YANG_ATTR_TRACE`, offline dump census):

- v677 = the triple junction where the box's bottom edge (A base plane × B
  lateral plane, `pp_planes`) crosses A's torus tube — 0.0425 from the
  cylinder axis, OUTSIDE the 0.0358 base disk, on the box's bottom cap
  (B#1) in its B-only region. `YANG_ATTR_TRACE` at v677: A face 3 (torus)
  ×3, **B face 1** (bottom cap), B face 4 (lateral) — attribution correct.
  The torus triple relocation moves it 1.9e-4 along the planes' line onto
  the torus (`F_torus` 1.6e-15, gate 3.0e-3): correct.
- The incidence (built from PATCHES) names the plane partner `(A, Plane_A)`
  because `merge_same_plane_patches` (PR-YR27) folded B#1's edge-adjacent
  patch into A#0's on the same plane with the same orientation (its
  identity: unit-normalized `(n̂, d̂)` within `TAU_WORK`) and the merged
  patch inherits the lexicographically smallest member's surface. Stage 0
  snaps a coplanar pair's LOOP onto the canonical plane but never rewrites
  B's stored `Surface::Plane`: B#1's `d` differs from A#0's by 5.55e-17.
- `planar_partner_hull_contains` collected the faces "on the partner plane"
  by `face.surface != partner` — BIT-EXACT — so it saw only A#0 (hull
  y ∈ [0.0345, 0.1024]) and read v677 (y 0.0304, escape 4.15e-3 ≫ d_ε
  1.5e-3) as outside: a false STOP on a correct relocation. Not the #137 /
  C0065 grazing class at all (C0065's escape, 0.050 beyond the wall's
  ±0.25, is genuine and unchanged).

Fix: `unit_plane` + `unit_planes_coincide` (stage4_correct.rs) — ONE reading
of "is this face on that plane", used by the merge's `mergeable` Plane arm
AND the hull (and its probe). Opposite-normal faces never coincide; a
distinct parallel plane beyond `TAU_WORK` never coincides (the sub-resolution
wall class stays separate). Tests `tests_unit/s4_partner_hull_pair_plane.rs`
(3: the one-ULP pair face, the opposite-normal exclusion, the beyond-TAU_WORK
exclusion + the no-verdict arm).

Corpus (release, 8 jobs, 600 s; F0085 329.4 s, R0044 290.6 s): **282C / 0W /
24E / 4EE / 0T** — exactly one category move (R0026 ERROR →
SUPPORTED_CORRECT, 4.1 s, all in-line checks passed), one detail move
(R0015: the same false containment STOP cleared ⇒ Stage-6 `reassembled
output would be non-2-manifold`, `NONMANIFOLD_SITE_PROBE`: `i6-edge-overuse`
edge (0,57) fwd=2 rev=1 at scale 1e-4, a triangle sourced from BOTH inputs'
faces `[(A,73),(B,26)]` — unprobed further), zero other moves. Smoke pin
R0026 added.

## 2026-09-11 (night) — KV14 Slice G: the Stage-1 chart chord contract (Yang §4.1's domain triangulation); R0026 advances Stage 3 → Stage 4 (the C0065 containment class); 29 cylinder chart faces in 7 CORRECT cases had silently exceeded d_ε; canonical 281C / 0W / 25E / 4EE / 0T (category-identical)

R0026 (1.4 s; op 3 unions a box onto cylinder ∪ 357° torus, scale 0.13) had
sat at `Stage-3 AmbiguousCurve{2,0}` on edge (218,220) for the last 26
results commits (its row below still carried the 2026-07-18 OffCurve
diagnosis). Anatomy (`YANG_S3_AMBIG_PROBE`, `YANG_STAGE0_DUMP_DIR`, offline
exact census of `002_union_a.obj`):

- The box's lateral plane is parallel to the cylinder axis (0.0307 from it,
  r = 0.0358 — a secant); SSI correctly returns two generator lines. The
  arrangement points sit 4.4e-3 from the nearer generator in the plane; the
  N46 band `√(B_in² + tol²)` = 3.48e-3 (built for exactly this signature,
  task #164) refused them. The band was right.
- The body's cylinder lateral (face 2) is a KV14 Slice-B periodic strip: a
  139-vertex bottom loop (the base rim rising along the torus∩cylinder M5
  K11 chain to h = 0.033) and the 12-vertex top rim (N = 11, step 32.7°,
  sag 1.448e-3 ≤ d_ε 1.498e-3). Its boundary-only chart CDT
  (`cdt_polygon_with_holes_floodfill`, "no Steiner points") fanned a rim
  vertex at 96.7° onto the chain's 135.7°/136.0° vertices: of 151 interior
  edges ELEVEN span 39.0°–40.9°, sag up to 2.25e-3 = 1.50 × d_ε (zero
  boundary chords violate). The two arrangement points lie in those
  triangles, 2.05e-3 inside the true cylinder — beyond the budget every
  downstream band reads back.
- Yang §4.1 (`refs/text/yang2025_hybrid_boolean.txt:404-407`): "we first
  triangulate the rectangular u-v domain until reaching the given distance
  tolerance d_ε. Then, for each boundary curve, apply CDT". Slices A/B/D
  skipped the domain triangulation — the deviation, and the bug
  (`feedback_yang_only`; deviations ledger N61).

Fix (spec `yang_stage1_curved_holed_patch.md` §"Slice G",
`stage1_tessellate/chart_chord.rs`): the cylinder chart is seeded with the
paper's domain grid (`cdt_polygon_with_holes_refined_seeded`, step `h =
r·Δθ_seed`, `Δθ_seed = 2·acos(1 − sag_bound/r)` capped at the operand's rim
step, `sag_bound = min(operand budget, self-contact demand)`), the Steiner
points lift through the `eval_source` cylinder arm (`BRepFace{u=θ, v}`), and
a P10 postcondition censuses every INTERIOR edge against the bound — a
violating round halves the grid (≤ 3 halvings), then the typed
`Stage1ChartChordBound` STOP. Gate `YANG_S1_CHART_SEED=0`; probes
`YANG_S1_CHART_PROBE`, `YANG_S1_CHART_LOG=<file>` (per-case census; the
`pre_` fields are the boundary-only CDT's). Tests
`tests_unit/s1_chart_chord_seed.rs` (3). Cone chart faces (Slice E) stay
boundary-only — their deficit is not a function of Δθ alone — the next
sub-slice (2,275 cone faces in the corpus census vs 453 cylinder faces).

Corpus (release, 8 jobs, 600 s; wall 726.9 s, F0085 332.2 s, R0044 292.8 s):
**281C / 0W / 25E / 4EE / 0T, category-identical**; two detail moves —
R0026 Stage-3 → Stage-4 `OffCurveBeyondChordBand` v677 (below), R0015 v82 →
v107 (a renumbering: Steiner vertices precede it; same wall). Census over the
28 cases that reach the chart path: 453 cylinder faces seeded (245 at the rim
step, 208 after one halving, none STOPped), **29 faces in 7 CORRECT cases
(R0046 6.86×, R0061 6.57×, R0051 4.11×, …) had been emitting interior edges
beyond d_ε** — silent, absorbed by downstream bands on those geometries; they
now meet the contract. R0044's operand (thin-band rims N = 272 by
`face_rim_pair_phantom_n`) takes 13,083 grid points on face 6 (mean 202 per
face; the isotropic grid follows the rim step) — +18 s, within budget.

R0026's next wall is the OLD one: v677 — a triple junction where the box's
bottom edge (A base plane × B lateral plane, `pp_planes`) crosses A's own
base-plane∩torus edge — relocates 1.9e-4 along the planes' line onto the torus
(`F_torus(proj)` 1.6e-15, gate 3.0e-3) and then fails the planar partner
hull containment at `stage4_correct.rs:12483` (the C0065 / #137 class the
2026-07-18 row named; micro torus R 0.0214 / r 0.0143). Which partner's AABB
(+d_ε) it escapes is UNMEASURED — the containment reading has no probe yet.

## 2026-09-11 (late) — R0025 CONVERTED: the Stage-0 fold ladder ear-clipped an exactly collinear sweep chain into zero-area needles because its predicates ran on the f64 round trip of exact positions (amendment 20, `ExactPos`); NEW CANONICAL 281C / 0W / 25E / 4EE / 0T

R0025 (3.7 s; op 2 union, extrude(gear) × extrude(circle) sketched on the
gear's end cap ⇒ flush caps ⇒ Stage-0 overlay; scale 2.2e3) was the last
ACTIVE ULP-parse latent (section below). Anatomy (`NONMANIFOLD_SITE_PROBE`,
`YANG_STAGE0_DUMP_DIR` operand + pair dumps, `YANG_SPLIT_PROBE`, offline
exact-arithmetic census):

- The I6 backstop's coincident pair lives on the gear cap (face 1): nine
  face-1 triangles of |area| 1.5e-14 … 3.6e-12 (edges 0.08 … 70) over
  ELEVEN Stage-0 vertices on ONE line — gear flank (309, 310), 105.5 long,
  exact distance to the line ≤ 1.2e-13 — every needle exact-POSITIVE on
  the frame projections of the emitted f64 coordinates (+4e-15 …
  +3.8e-12), i.e. valid to every emission gate. cherchi's arrangement then
  split the overlapping needles against each other and welded two of the
  products onto one vertex triple with opposite windings.
- None of the eleven is in mesh B: B's circle (r 253.7) is centred EXACTLY
  on the flank's line (radial flank through the shared sketch origin;
  centre→line 1.2e-12) and lies inside the root radius (417). The eleven
  are the overlay's sweep-column splits of the flank (`[split-probe] f=1
  edge (309,310) … t = 0.022 … 0.687`, overlay verts 531 … 455, all `lift`)
  — legitimate conforming points.
- The needles occupy overlay slots 481/482, 491/492, 501/502, 511/512,
  521, interleaved with the sweep's emission order: an IN-PLACE cavity
  commit. The new `[reloc-poly]` probe named the owner: rim-column mint
  546's amendment-5 relocation, AOnly wedge polygon `[546, 540, 539(=309),
  531, 523, 515, 507, 499, 491, 483, 475, 466, 460, 455, 459, 465, …,
  552]` (29-triangle cavity — the tall sweep cells of the gear's left side
  connect rim-column points straight to flank-column points). The
  constrained ear-clip decided convexity by `orient_sign_exact` on
  `frame.project(coords)` — rational → f64 → 3D lift → f64 → 2D, ~1e-13
  of noise at |coord| 1e3 — and clipped the noise-positive collinear
  triples (531, 523, 515), (515, 507, 499), … first. Which sign the noise
  takes is what the input's last ULP decides: CORRECT under the old parse
  (22.9 s), ERROR under the exact one.

**Fix (always-on; spec `specs/m8_stage0_multiclass_cavity_arm.md` §18,
amendment 20):** `stage0::frame::ExactPos`, the ladder's exact position
oracle — the overlay's own rational coordinate for every vertex still at
its sweep resolution (`coords == lift(verts)`; a non-mint whose position
equals the resolve-step snapshot `coords0`, taken before the sub-floor
mint collapse), the rational of the rounded projection only for a MOVED
vertex (on-circle mint, Fig-11 merge target, absorbed sub-band lift, rim
snap). `gate_tri_valid_ex` = the f64 gate AND exact orientation +1;
`segments_cross_exact` on exact positions. Converted (the shared-metric
sweep): the amendment-4 flip products in both ladders, the carve's and
the wedge fans' validity, the ear-clip's convexity / emptiness / final
ear / ring CCW / ring simplicity, `first_ring_crossing`, the
amendment-14 split's bulge + remnant ear-clips (oracle over the extended
tables), the amendment-15 splice's side ear-clip + station fans. Kept on
the f64 mesh by design: the fold DETECTOR, the Fig-11 overshoot
measurement, the splice's area conservation, the twin / pinch identity
tests. No tolerance anywhere. Pins `stage0::reloc::exact_pos_tests` (3:
residency rules; the R0025 chain at predicate level — the historical
acceptance blesses ≥ 1 collinear triple, the oracle none; the wedge
end-to-end — n − 2 ears, none three chain vertices, exact areas
conserved). R0025 **SUPPORTED_CORRECT, 23.8 s**, all in-line oracles.
Smoke pin `R0025`. yang-rs 75 test binaries green, clippy `--all-targets`
clean.

**Corpus (release, 8 jobs, 600 s; release, 8 jobs, 600 s; wall 702.9 s, F0085 314.7 s honest, R0044 274.6 s, R0025 24.7 s): 281C / 0W / 25E / 4EE / 0T — NEW CANONICAL.** Exactly one category move (R0025 ERROR → SUPPORTED_CORRECT), ZERO detail moves on the other 311 rows (per-id category + detail diff against the committed results.json): the exact positions change no other case's ladder decisions. The ULP-parse latent set is now EMPTY.

## 2026-09-11 (night) — R0059 CONVERTED: Yang §4.5.3's collinear reversal on a coplanar overlay seam, after a junction relocated ALONG its line over unmoved run points (the straight-run OVERTAKE arm); NEW CANONICAL 280C / 0W / 26E / 4EE / 0T (the pre-regression score restored)

R0059 (0.7 s) was the last of the three ULP-parse latents (section above)
with a fast replay. Anatomy (`KV2_RING_REJECT_PROBE`, `KV2_RING_PROVENANCE`,
`YANG_S6_LOOP_PROV`, `YANG_V_PROBE_NEAR`, offline geometry):

- kernel-v2 rejects the op-3 output ring of face 29: a planar 5-gon
  `P0 → P1 → P2 → P3 → P4 → P0` whose P3, P0, P4 are collinear on the box's
  base edge (P0 at t = 0.831 of P3 → P4, off-line 8.9e-15). The face is the
  parallelogram `P3 → P0 → P1 → P2` (sides 91.7 / 115.1, both pairs
  parallel); P4 is an 18.6-unit spike past P0 on the same line.
- The box's base is sketched on the previous body's cap ⇒ a Stage-0 coplanar
  overlay of A's cap plane and B's base plane (`stage0=true`); the base edge
  L1 lies in the cap and the overlay subdivides it at every cap-triangulation
  crossing (417, 415, 413, 411, 409 — unmoved, exact on L1). Where L1 exits
  the cap the overlay crossed the rim CHORD: v20 (`line=true pp_planes=true
  endpoint=true`), the L1 × rim-circle junction, which Stage 4 relocates
  20.6 units ALONG L1 to the exact circle (pre (−355.70, 100.93) → (−371.04,
  114.67), z = 28.07 — a grazing rim crossing amplifies the chord sagitta
  along the line). Vertices 417 (−357.15) and 415 (−369.42) lie between v20's
  old and new positions, so the emitted loop walks 20 → 417 → 415 → 413
  forward-back-forward and self-overlaps. Yang §4.5.3 verbatim ("a reverse
  sequence of points after convergence … if the consecutive points that
  exhibit reversal are collinear, t̃ is almost degenerate. In such a case, we
  directly detect the reversal", `refs/text/yang2025_hybrid_boolean.txt:736-745`).
- Why the sweep could not see it: the run's edges are overlay seams between
  two COINCIDENT planes, so the exact tangent `n_A × n_B` vanishes and
  `is_reversed`'s branch 5 returns healthy before its collinear U-turn test
  (kept so Stage-0 crossing artifacts stay loud —
  `annular_cap_hole_crossing_stays_loud`); and the paper's remove-next
  cascade would need to collapse 417 → P3 (82 units) against the 2·d_ε
  resolution gate (d_ε = 5.92 here). Old parser: CORRECT (3.5 s) — an ULP
  changed how many overlay crossings landed inside the junction's corridor.

**Fix (always-on; dev off-knob `YANG_453_OVERTAKE=0|off`):** the straight-run
OVERTAKE arm (spec `specs/yang_453_line_overtake.md`,
`reversal::line_overtake_site`), evaluated before `is_reversed` at every
mixed-cycle site: on a straight run (both edges `LineSegment`, same unordered
pair) with `p_r` unmoved and exactly ONE neighbour `J` moved from a Stage-4
entry position (`s4_entry_pos`, the §4-I9 snapshot) by more than
`TAU_WORK·(1+scale)`, the paper's degenerate collinear reversal at `p_r`
(`|unit(p_r−p_b) + unit(p_n−p_r)| < TAU_WORK`) and `p_r` strictly inside
`[J_old, J_new]` on J's displacement line ⇒ collapse `p_r` onto `J`. The
collapse is bounded by `|J_new − J_old|`, a displacement Stage 4 already
certified through J's own junction gate, so the 2·d_ε resolution gate is not
the bound for this arm; the arm reads only the run's geometry (a coincident
seam is diagnosable); every other configuration — no / both / self moved, a
Stage-4 mint, J moved the other way, a corner, a pair change — falls through
to `is_reversed` byte-identically. Pins `tests_unit/s453_line_overtake.rs`
(the R0059-shaped run: both overtaken points collapse in sequence, the far
run point beyond J does not; every fail-closed branch). R0059: exactly the
two predicted collapses (`victim=420 survivor=20`, `victim=418 survivor=20`
at the junction; with the arm off the four pre-existing sweep collapses
still happen and the case still fails) ⇒ **SUPPORTED_CORRECT, 2.8 s**, all
in-line oracles. Smoke pin `R0059`. yang-rs 901 green, clippy
`--all-targets` clean (yang-rs, test-harness), rewrite tier green (174).

**Corpus (release, 8 jobs, 600 s; wall 719.7 s): 280C / 0W / 26E / 4EE / 0T — NEW CANONICAL.** Exactly one category move (R0059 ERROR → CORRECT), ZERO detail moves on the other 311 rows (per-id category + detail diff against the committed results.json): the arm fires on no other case. Of the three ULP-parse latents only R0025 (the Stage-0 overlay's gear-cap needle fan, M8 family) remains ACTIVE.

## 2026-09-11 (later) — R0017 CONVERTED: the rim-junction insertion's ULP-twin now collapses into its mint (one mint contract for every Stage-1 junction mint); NEW CANONICAL 279C / 0W / 27E / 4EE / 0T

R0017 (0.1 s) was the first of the three ULP-parse latents unmasked by the
2026-09-07 `float_roundtrip` loader change (section above). Anatomy
(`YANG_V_PROBE_NEAR`, `YANG_RIM_JUNCTION_PROBE`, `YANG_JUNCTION_MINT_PROBE`,
`YANG_LRR_PROBE`, `YANG_MOVED_WELD_PROBE`, the debug kill-switch
`YANG_RIM_JUNCTION_DISABLE`):

- The increment-4 §4a rim-junction arm (spec `yang_rim_junction_insertion`,
  the R0017 cone-rim × plane-face increment itself) inserts the exact
  junction `[409.575…, 1446.176…, 2287.530…]` on A's rim polyline (edge
  10) and the P3a face-side insertion is SKIPPED (`[p3a-wire] SKIP
  rim_junction=true` — the two override mechanisms do not compose across
  rebuilds), so B's plane facet is never split there. The exact
  arrangement then mints its OWN crossing of that polyline with the facet:
  v49 `[409.57526771368987, 1446.1760465055575, …]` against the mint v50
  `[409.57526771369, 1446.1760465055577, …]` — 2.4e-13 apart (two ULPs at
  magnitude 2.3e3), joined by a Hyperbola mesh edge. That is the hazard the
  §4a record itself names ("the inserted rim vertex ULP-twins the
  arrangement's own crossing vertex", measured on F0047/R0006/R0075/F0081
  when the arm was widened).
- Stage 4 certifies v50 exact (three surfaces, in no relocation map),
  relocates v49 onto its hyperbola (5e-11 from the mint), and the
  §4.4.1(a) unzip finds B face 2's fan `[49, 117, 50]` / `[50, 117, 49]`
  degenerate with the off vertex AT an endpoint of every long edge —
  `degenerate_no_longedge`, `LocalRefinementRequired` u32::MAX. The #194
  sub-TAU_WORK collapse (band 2.3e-9 here) would have eaten the twin but
  runs AFTER the unzip.
- With the arm disabled the case is SUPPORTED_CORRECT (15 s debug) with NO
  Stage-1 insertion at all: P3a enumerates no pierce here and the
  arrangement's single crossing relocates through the conic triple arm.
  The arm's one-sided mint is what manufactures the twin; under the
  best-effort parse the twin landed where #194 caught it.
- The shipped reconciliation for exactly this — "a relocated vertex
  converging onto a minted junction" — is the §4.3 pre-sweep moved×minted
  weld (P3b inc-4a, R0061; band `TAU_MODEL·(1+scale)`, pairs need a moved
  member, survivor = the mint, N54), which runs BEFORE the §4.4.1 passes
  and knows mints by bit-key from `minted_junction_keys`. The P3a path
  registers its mints there; the rim-junction path never did.

**Fix (always-on):** the rim-junction block registers every inserted point
(junctions and their §4b coaxial propagations alike — all exact ring
samples, the P3a rim-mirror precedent) in `minted_junction_keys` with
default provenance (no trim verdict; the P3b beyond-corner trim fails
closed on them). Spec `yang_rim_junction_insertion` "Mint registration";
smoke pins `R0017` + `R0077` in `assay_kv2`'s
`smoke_corpus_boundary_categories`. R0017: `[moved-weld] victim=49
survivor=50` at the mint ⇒ **SUPPORTED_CORRECT, 1.5 s**, all in-line
oracles. yang-rs 899 green, clippy `--all-targets` clean (yang-rs,
test-harness), rewrite tier green (174 binaries).

**Corpus (release, 8 jobs, 600 s; wall 788.8 s, F0085 350.4 s honest at load ≈ 8): 279C / 0W / 27E / 4EE / 0T — NEW CANONICAL.** Exactly one category move (R0017 ERROR → CORRECT), ZERO detail moves on the other 311 rows (per-id category + detail diff against the committed results.json): the registration changes nothing on any case where no twin converges onto a rim-junction mint. Remaining ULP-parse latents: R0025, R0059 (rows below).

## 2026-09-11 — R0077 CONVERTED (a plane-pair junction takes the KV11 LINE corridor, not the surface-pair corridor); the 2026-09-07 `float_roundtrip` file-format commit had SILENTLY regressed R0017 / R0025 / R0059 (ULP-parse latents, unmasked — ledgered ACTIVE below); NEW CANONICAL 278C / 0W / 28E / 4EE / 0T

**R0077** (0.2 s; the row below carried `Stage-4 LRR v3 pair_newton_none` from
2026-07-18 although the committed results.json shows `OffCurveBeyondChordBand
v154` since 2026-07-28 — never re-probed). Probed (`YANG_LRR_PROBE` +
`YANG_TORUS_PROBE`, offline Python on the printed positions): v154 and v161
are the two points where ONE lateral edge of the extrude operand (its two
faces `n₁ = [0.770, −0.638, 0]`, `n₂ = [−0.141, −0.171, −0.975]`) pierces
the 267° revolve torus (R 2051.25 / r 1367.50, scale 4.5e3). Each chord
point sits EXACTLY on both planes (residuals 0 — an arrangement crossing of
the box edge with a torus facet), 58.06 / 72.57 INSIDE the torus (Stage-4
band d_ε = 99.98), and the triple Newton's junction lies 258.96 / 370.85
along the edge with ZERO off-line component; the edge meets the torus at
16.9° / 17.9° (|L̂·n_torus| 0.291 / 0.308 at the junction, 0.153 / 0.079
at the chord point). The torus block's `[s1, s2]` arm gated that move at the
surface-pair corridor `2·d_ε / sin(n_torus, n₁)` = 251.2 / 243.3 (sin θ
0.796 / 0.822) — the bound for a vertex sliding within one surface toward
the pair's CURVE, which says nothing about a move ALONG A LINE — and
refused an exact junction (the §4.5.1 repair then declined, clause 1). The
cylinder ellipse-junction arm has gated the SAME configuration (a box edge
piercing a curved surface) at the line metric `2·d_ε / |d̂·r̂|` since
PR-KV11 (spec `kv9_f1_tangency_inout_labels.md` row J2); the two triple arms
(torus block, conic triple handler) were the odd ones out.

**Fix (always-on; measurement gate `YANG_JUNCTION_LINE=0` restores the
surface-pair corridor):** `stage4_relocate::junction_line_divergence` —
when exactly two of a triple's surfaces are transversal planes the
divergence is `|L̂·n₃|` (`L = n₁ × n₂`, `n₃` the third surface's unit normal
at the relocated point), i.e. the gate `2·d_ε / |L̂·n₃|` = 687.8 / 650.1
here; every other triple keeps `sin θ` byte-identical. Since each plane
normal is ⊥ L, `sin θ ≥ |L̂·n₃|` always (equality when the edge runs along
the surface normal): the line corridor never undercuts the curve corridor,
so this admits ONLY plane-pair junctions the curve metric mis-measured — a
metric correction shared with KV11, not a new band; a move the chord offset
cannot explain stays a loud `OffCurveBeyondChordBand` and the bounded-face
containment check below the gate is untouched. Spec
`yang_stage4_conic_triple_junction.md` "Junction-line amendment"; pins
`tests_unit/kv11_junction_line_metric.rs` (the two R0077 pierces: RED under
the curve corridor, GREEN under the line corridor; the φ = 0 coincidence;
the never-undercuts sweep; the `None` arms). yang-rs 899 green, clippy
`--all-targets` clean. R0077: **SUPPORTED_CORRECT, 1.0 s**, all in-line
oracles.

**Corpus (release, 8 jobs, 600 s; wall 721.8 s, F0085 honest): 278C / 0W /
28E / 4EE / 0T.** Category moves: R0077 ERROR → CORRECT; **R0017, R0025,
R0059 CORRECT → ERROR**; detail moves R0019 (`ring rejected` FaceId 649 →
`input B-Rep is not 2-manifold`, 318 s → 161 s) and R0085 (v387 → v386) —
both reproduced with `YANG_JUNCTION_LINE=off` (155 s / 87 s), so they are
the parser's too, not this increment's (R0019's `NonManifoldInput` family
is therefore NOT empty: re-vehicled to the I6 backstop, R0025 kin).
The three regressions are NOT this increment's: all three fail on PRISTINE
HEAD (`git stash` + rebuild, 2026-09-11) and with `YANG_JUNCTION_LINE=off`,
and their plane-pair vertices pass the curve corridor with room (R0017's
four `[triple-gate]` sites: ρ 0.5–24 against gates 257–311). `git bisect`
(R0017 as the oracle, 5 builds) names **d6909ee7 (2026-09-07 22:02, the
`.waffle` v4 file-format commit)** as the first bad commit — two and a half
hours AFTER the 280C run (18878173, 19:32) and never corpus-validated
(nor were the 24 app / file-format / feature-engine commits after it). Its
own message names the mechanism: serde_json's `float_roundtrip` feature
was enabled build-wide, so every corpus coordinate now parses EXACTLY
instead of one ULP off. **Proof:** with the feature toggled off on HEAD +
this increment, R0017 / R0025 / R0059 replay SUPPORTED_CORRECT (1.0 s /
22.9 s / 3.5 s) and R0077 stays CORRECT; toggled on, the three fail. They
are ULP-parse-sensitive LATENTS — a one-ULP input perturbation must never
flip a case — unmasked by a correct change that stays (the standing rule:
`feedback_regressions_can_be_unmasked_latents`). The honest ledger is:
HEAD's un-run corpus was 277C; this increment makes it 278C.

### Unmasked 2026-09-07 by exact float parsing (ULP-parse latents; measured 2026-09-11)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~R0017~~ | ~~Stage-4 `LocalRefinementRequired` u32::MAX at `degenerate_no_longedge ndeg=2`~~ **FLIPPED CORRECT 2026-09-11 (later): the rim-junction insertion's mints are now registered in `minted_junction_keys`, so the §4.3 moved×minted weld collapses the arrangement's ULP-twin into the mint — see the section above** (0.1 s; op 2 union, revolve(rectangle) × extrude(rectangle), scale 4.0e3) | The §4.4.1 unzip finds B face 2 (a plane) triangles `[49, 117, 50]` / `[50, 117, 49]` degenerate: vertex 50 — relocated by the conic triple arm (Cone A × plane B × plane B, a prism-edge pierce; ρ 0.5, gate 257, `metric=curve` and `=line` alike) — lands 4e-11 from the UNMOVED vertex 49 (a zero-length edge, `height_b 1e-12` over the 688-unit edge (48, 49)); the unzip's model is a vertex in an edge's INTERIOR, so no long edge qualifies. Two arrangement vertices for one junction — the "mint once, share by identity" contract. **MEASURED (later the same day): v50 is the increment-4 rim-junction mint (certified exact), v49 the arrangement's own crossing 2.4e-13 away; the moved×minted weld never saw the mint because the rim-junction path did not register it** | CONFIRMED (site + toggle + mint provenance) | ~~junction merge (I8 Fig-11 family)~~ mint registration — DONE |
| ~~R0025~~ | ~~`yang-rs: input B-Rep is not 2-manifold` = the I6 `NonManifoldInput` backstop~~ **FLIPPED CORRECT 2026-09-11 (late): the two overlapping gear-cap triangles were two of nine zero-area needles the Stage-0 fold ladder's cavity ear-clip made of an exactly collinear sweep chain (the flank's eleven event-column splits) by deciding convexity on the f64 round trip of exact positions — amendment 20 `ExactPos`, see the section above** (3.7 s; op 2 union, extrude(gear) × extrude(circle) whose sketch plane is the gear's end cap ⇒ flush caps ⇒ Stage-0 overlay) | `NONMANIFOLD_SITE_PROBE`: `i6-coincident-tris` compact `[765, 766, 768]` carried by input 0 (the gear) face 1 (a Plane) raw triangles 760 `[765, 768, 766]` and 799 `[765, 766, 808]`, OPPOSITE windings (`i6-wedge-dedup REJECT(winding)`), 768 ≡ 808 welded (`i6-cluster 768: [768, 808]`); 766–768 are 0.07 apart, 765 is 2.5 away — a MACROSCOPIC same-face fold, not the I6.6 sub-resolution pleat (band 1e-12·scale). A single input's plane face emitted two overlapping triangles: the Stage-0 overlay emission on the gear cap (R0053 / R0081 family) or the cap CDT — UNMEASURED which (next: `YANG_STAGE0_DUMP_DIR` on op 2). Old parser: CORRECT (22.9 s). **MEASURED 2026-09-11 (late): neither — the fold ladder's amendment-5 cavity ear-clip around rim mint 546 (`[reloc-poly]`), nine noise-positive collinear ears** | CONFIRMED (site + toggle + owner) | ~~Stage-0 overlay emission (M8) — PROBE first~~ amendment 20 `ExactPos` — DONE |
| ~~R0059~~ | ~~kernel-v2 `TessellationFailed { face: FaceId(29), reason: "ring rejected by CDT" }`~~ **FLIPPED CORRECT 2026-09-11 (night): a §4.5.3 collinear reversal on a coplanar overlay seam — the rim-exit junction relocated 20.6 along the box edge over two unmoved overlay vertices; the straight-run OVERTAKE arm collapses them onto the junction (spec `yang_453_line_overtake`) — see the section above** (0.5 s; op 3 union, extrude(rectangle) × (extrude(circle) ∪ revolve(circle) torus), scale 3.8e2) | PROBED + CONVERTED | DONE |

## 2026-09-06 — R0003 flipped back (the §I13(f) NEEDLE corner); canonical 276C / 0W / 30E / 4EE / 0T

R0003's density-sensitive latent is anatomized and closed (spec
`yang_441_trim_cdt_construction.md` §I13(f) "f2c-2 amendment — the NEEDLE
corner"). At N = 128 the rehome arm APPLIED at every pass but the batch
write refused it — `OverlappingBatch { tri: 36843 }` — because the dropped
corner's whole S_j fragment fan is ONE needle triangle (2.5° tip) holding
both the link chord and the kept-conic chain edge, so the f2c-2 chord
split and the seam insert claimed the same triangle; the bite's region is
that triangle's own tip. `stage4_construct::drop_needle_corner` replaces
the needle by the quad `[jc, chain_nb, link_nb, kept]` and drops the
corner (every other user of it — S_i fossil fan, plane fan — is in the
same batch; certified at the apply site, typed `HoleFillUnresolved`
otherwise). R0003 SUPPORTED_CORRECT 66.4 s. Corpus (release, 8 jobs, 600 s;
wall 661.5 s, F0085 305.2 s honest): **276C / 0W / 30E / 4EE / 0T**,
exactly one row moved (R0003 ERROR → CORRECT), zero detail changes.

## 2026-09-06 (later) — R0053 flipped back (Stage-0 overlay sub-resolution contraction); R0081 advances a wall; canonical 277C / 0W / 29E / 4EE / 0T

R0053 (the other 2026-09-05 regression) was NOT a chained-output re-entry:
the operand that fails the arrangement's I6 backstop is the FRESH gear
revolve (input B), whose Stage-0 coplanar overlay minted two crossing
vertices ~1e-16 apart (an input corner of the other side within rounding
distance of a cap edge, plus the sweep column's foot) that all survived the
rounding gate as `Positive` needles (the fused-emission repair's trigger is
rounded degeneracy only) and split the adjacent cone lateral one ulp apart
in 3D. Fix: `coplanar_overlay::sub_resolution_contract` (spec
`m8_overlay_fused_emission_collapse` §8, gate `YANG_S0_SUBRES_FUSE`) —
union-find over vertex pairs within the KV10 ROUNDING band `TAU_WORK·(1 +
scale)` (capped by TAU_MODEL), one representative per cluster (input
vertex wins), all-or-nothing contraction certified exact-positive and
within the band of the representative, before the rounding gate. Two
design refutations measured on the way: an EDGE-at-a-time trigger split
clusters into two survivor camps and stranded an input corner (the I3'
fused tiling broke on the femto-slab fixtures); an ABSOLUTE `TAU_MODEL`
band fused real tooth geometry on the micro model R0071 (scale 1.9e-3:
941 clusters up to 3.5e-7 wide, output non-manifold — the R0091 lesson one
order lower; the rounding band contracts nothing there and R0071 stays
CORRECT). R0053 SUPPORTED_CORRECT 173.7 s (72 clusters, max separation
2.2e-13). Corpus (release, 8 jobs, 600 s; wall 694.7 s, F0085 315.5 s
honest): **277C / 0W / 29E / 4EE / 0T**, exactly one category move
(R0053 ERROR → CORRECT); two ERROR rows changed wall: R0050 (same Stage-4
`LocalRefinementRequired`, vertex 125 → 122 — the overlay's vertex pool
renumbered) and **R0081** (its `input B-Rep is not 2-manifold` wall — the
R0053 class — CLEARED by the contraction (260 clusters, max 8e-13); it
now STOPs at Stage 6 `reassembled output would be non-2-manifold`, 189.5
s — the non-2-manifold INPUT-after-overlay family is down to R0019/R0049).


## 2026-09-07 (night) — R0049 CONVERTED: the I6 `NonManifoldInput` backstop was a ROUNDING PLEAT (two sub-band slivers sharing a curve edge, apexes welded bit-identically); I6.6 band-scoped membrane cancellation landed; R0019 advances a wall; NEW CANONICAL 280C / 0W / 26E / 4EE / 0T

Picked as the fastest member (1.2 s) of the family R0081's 209 s wall
belongs to. Probed with `NONMANIFOLD_SITE_PROBE` + `YANG_INPUT_SELFX_PROBE`
+ `YANG_STAGE0_DUMP_DIR`: op 2 (`revolve(rectangle)` 192° − `extrude(gear)`,
scale 4.3e-3) has NO coplanar pair (Stage 0 off), both operand meshes are
conformal and self-contact free — so the wall is NOT the R0053/R0081
Stage-0 emission class and not the ledger's "~97-run fragmentation". It is
the post-weld I6 coincident-triple backstop (`boolean.rs`, the a4 adversary
contract): compact triple `[63, 66, 87]` carried by `orig_t 139` raw
`[92, 70, 75]` (A face 2, a **Cone of half-angle 89.1°** — the tilted
rectangle's near-flat side) and `orig_t 2802` raw `[75, 92, 93]` (B face
198, a gear-flank Plane) with OPPOSITE windings (`i6-wedge-dedup:
REJECT(winding)`). All three compact vertices are within **4e-19 … 9e-19**
of one point (band `TAU_WORK·(1+scale)` = 1.0e-12, six orders above); the
bit-exact curved-input weld fused la-verts 70 ↔ 93 (identical after
rounding) and left 75, 92 distinct. Anatomy: the exact arrangement's two
slivers — one per operand — share the intersection-curve edge (92,75) and
their apexes are ONE exact point up to rounding: the **F0082 `s194`
zero-area-flap class** whose apex twins rounded identically, reaching the
I6 backstop before Stage 4's `collapse_subtauwork_mesh_edges` could cancel
it.

**Fix (always-on): I6.6 sub-resolution pleat cancellation**
(`cancel_subresolution_pleats`, spec `yang_146_collapsed_wedge_dedup.md`
§7). At the I6 guard, a duplicate group of EXACTLY two triangles with
OPPOSITE windings whose three vertices are pairwise within the KV10
rounding band cancels — both dropped — under the membrane rule
(`yang_collapse_membrane_cancellation` I1, edge-pairing preserved);
`tris`/`orig_tri` filter in lockstep, orphaned vertices are compacted out
and the welded→compact `remap` re-keyed. Same-winding pairs, ≥3-copy
groups and any macroscopic pair (the a4 adversary) keep the loud
`NonManifoldInput`; the curved-input weld stays bit-exact (KV9 lens-tip
contract untouched). 5 pins (`tests_unit/i6_subres_pleat.rs`). R0049: TWO
pleats cancelled ⇒ **SUPPORTED_CORRECT, 2.7 s**. yang-rs 1324 green,
clippy `--all-targets` clean.

**Corpus (release, 8 jobs, 600 s; wall 725.9 s, F0085 314.4 s, R0044
282.7 s, R0019 317.9 s): 280C / 0W / 26E / 4EE / 0T — NEW CANONICAL.** One
category move (R0049 ERROR → CORRECT) and ONE detail move: **R0019** —
whose row had carried "operand A is a 2-vertex/3-face revolve-primitive
B-Rep the yang input gate cannot accept (KV6/scope)" since 2026-07-17 — was
in fact STOPping at this same I6 backstop (its `input B-Rep is not
2-manifold` text is the backstop's `NonManifoldInput`), i.e. a second
pleat customer; it now clears the boolean and STOPs one crate later at
kernel-v2 `TessellationFailed { face: FaceId(649), reason: "ring rejected
by CDT (degenerate/self-intersecting)" }` (317.9 s, was 161 s) — the
developable / planar ring-reject family (R0100 kin). Its row is
re-vehicled below. The `NonManifoldInput` family is now EMPTY.

## 2026-09-07 (evening) — R0051 CONVERTED: its Stage-6 `s6-planar-loop-nonplanar` STOP was a Stage-4 PLUMBING defect — `remove_doubled_membranes` filtered `mesh.tris` but not the attribution vector; NEW CANONICAL 279C / 0W / 27E / 4EE / 0T

The row below carried `SUSPECTED #146 Newell-normal class` since 2026-07-16 and
was never probed (it runs in 0.3 s). Probed in five steps, each one layer
deeper than the wall's own words:

- `NONMANIFOLD_SITE_PROBE`: `s6-planar-loop-nonplanar: face 3 vert 116
  off-plane d=-1.187e-3 band=1.0e-7` — at model scale 3.4e-3 a THIRD of the
  model, not a tolerance. `YANG_INPUT_SELFX_PROBE`: both operands clean
  (0 improper contacts) — not the R0032 class.
- `YANG_S6_NONPLANAR_PROBE` + `YANG_S5_FOLD_PROBE`: the emitted face-3 loop is
  `[v3, v11, v10, v102, v100]`; v11 was NEVER relocated (`disp=0`, pre-Stage-4
  residual identical) and its offset is exactly B's rectangle side
  (1.1874e-3) along the plane normal. B (op 3, `revolve(rectangle)` 48.9°,
  COAXIAL with op 2's torus cut: 11 `Circle` + 17 `LineSegment` curves) is a
  12-vertex / 20-triangle Stage-1 mesh; `YANG_STAGE0_DUMP_DIR` + Python: v11
  is the inner-cylinder arc sample at the OTHER annulus height, incident to
  faces 4 and 5 only, in BOTH the pre- and post-Stage-0 meshes. B is valid.
- `YANG_S6_VERT_PROBE`: at emission the inner cylinder's triangle
  `(v3, v11, v10)` sits in a `face_idx 3` info (with two on-plane annulus
  triangles fanning around v10), face 4 is split into `{(v3,v2,v11)}` alone +
  the rest, and a `face_idx 5` info carries face-3 vertices. Phase A groups
  by attribution, so the triangle's ATTRIBUTION had changed.
- New instrument `YANG_ATTR_TRACE=x,y,z,r` (`stage4_correct::attr_trace`, a
  position-keyed per-triangle attribution dump at every `compute_phase_a`,
  labelled by `#[track_caller]` site): correct (`B face 4`) through Stage-6
  entry, the §4.5.3 reversal collapses (270 → 268 → 266 tris) and the chord
  split; WRONG (`B face 3`) at the recompute inside
  `insert_circle_or_junction` (262 tris). Bracketed: `pre-4a1` index 239
  `face 4` → `post-4a1(removed=4)` index 238 `face 3` → `post-4a2(splits=0)`
  unchanged.
- The code: `remove_doubled_membranes(mesh)` (spec
  `yang_doubled_membrane_removal.md`, whose own doc comment names "R0051
  op-3 membrane {116,117,132}") rebuilt `mesh.tris` without the fin slots and
  never touched `attribution.attributions` — every later triangle read the
  attribution of the slot k earlier (k = fins removed before it). One slot
  wide on R0051: the cylinder triangle took the annulus's face, Phase A
  grouped it into the planar patch, and the producer's own gross-planarity
  wall (`TAU_MODEL`) caught it at Stage 6. Every sibling mutator
  (`collapse_vertex`, the chord split, the splice write-back,
  `remesh_nonmanifold_patches`, `collapse_subtauwork_mesh_edges`) already
  filters in lockstep; `split_pinch_vertices` rewrites vertex slots in place
  (safe). This was the lone triangle-removing mesh-only mutator.

**Fix (always-on):** `remove_doubled_membranes(mesh, attribution)` filters
both vectors in one pass (spec I8 added); the production caller uses the
take/restore pattern of its siblings. Pin
`membrane_removal_keeps_attribution_in_lockstep` (RED-verified against the
mesh-only mutant: the survivors read `[B:3, B:3, A:0, A:1, …]`). yang-rs 891
green, clippy `--all-targets` clean. R0051: **SUPPORTED_CORRECT, 1.0 s**.

**Corpus (release, 8 jobs, 600 s; wall 701.7 s, F0085 316.7 s, R0044
278.6 s): 279C / 0W / 27E / 4EE / 0T — NEW CANONICAL.** Exactly one category
move (R0051 ERROR → CORRECT); ZERO detail moves on the other 311 rows
(per-id category + detail diff against the committed results.json). The
membrane pass fires on few cases (its anchors were F0064 op 4 and R0051 op
3) and every other row is byte-stable, so the desync had exactly one
corpus customer.

**R0081 (probed the same session, `NONMANIFOLD_SITE_PROBE` +
`YANG_INPUT_SELFX_PROBE`, 194.6 s):** NOT this class and NOT the R0032
class at Stage 1 (op-3 Stage-1 scan: A 0 / B 0 improper). The mesh handed
to the arrangement for op 3 is B = the FRESH gear revolve AFTER Stage 0
(1,476 → 104,518 tris): `i6-input-overuse` 4,004 asymmetric directed edges
on B (6 on A), `i6-edge-overuse` 8,240, and the post-Stage-0 SELFX scan
reports 579 improper contacts on B (1 on A). Its wall is a Stage-0 overlay
EMISSION that is neither conformal nor self-contact-free on a 205° gear
revolve — the R0053 family one layer further (the sub-resolution
contraction cleared its input wall on 2026-09-06). PROBE row stands:
next step is the Stage-0 per-pair dump (`YANG_STAGE0_DUMP_DIR` +
`overlay_*_pair*.txt`) on op 3's coplanar pair(s).

## 2026-09-07 (later) — R0032 CONVERTED: the Stage-6 double cover was a Stage-1 SELF-intersection of the re-entering body; Stage-1 self-contact guard landed; NEW CANONICAL 278C / 0W / 28E / 4EE / 0T

Provenance of the PROBE row below (`YANG_INPUT_SELFX_PROBE=1` with the loop
dump enriched to edge ids / curve kinds / owning faces; spec
`specs/yang_stage1_self_contact_guard.md` §1):

- Operand B (the op-2 body `torus − gear`) enters op 3 with a Stage-1 mesh
  that has NO double-cover edge but FIVE improper triangle contacts — torus
  triangle 152 = [337, 339, 340] (face 0) against cone 26 / 27 fan
  triangles around hub 973. The double cover is the Stage-2 arrangement
  resolving that SELF-intersection; vertices 341–347 are its crossing mints
  (not Stage-1 samples, not Stage-4 relocations — `YANG_I1D_RELOC_PROBE`
  printed nothing).
- B's B-Rep is VALID there. Cone 26 = chord run v135→v144(337) · rim e675
  (337→339, `own [26, 27]`, through the hub) · chord run v575→v582 · rim e674
  (`own [25, 26]`); cone 27 mirrors it with rim e676; torus face 0 (one
  650-vertex loop) turns at 337 from the cone-26 run onto the cone-27 run.
  Measured: the rim arc dips to −0.62 inside the torus (3.98°, r 178.03);
  band 26 runs −0.22 … −3.18 to e674 and band 27 −0.12 … −1.74 to e676 with
  no zero crossing; the torus normal at the hub (−83.6° in the profile plane)
  lies outside the tooth's material wedge (58.1° → 175.9°). The rim is a
  BURIED TOOTH TIP and face 0 is a 0.62-unit skin over it, tapering to zero
  at the two corners.
- The skin is thinner than face 0's chord sag: `tessellate_torus_band`
  budgets from `torus_chord_bound(R, r) = 0.76`; the 12.4-unit corner-to-corner
  chord dips 0.63 (measured), through the cone bands 0.12–0.62 below. Yang
  §4.2.1 Case IV INSIDE one operand; §4.1.1's "closed, watertight manifold"
  contract broken by the operand's own discretization.

**Fix (always-on): the Stage-1 operand self-contact guard**
(`stage1_tessellate/self_contact.rs`). After every completed Stage-1 pass,
`cherchi_rs::detect_improper_contacts` (the arrangement's own exact tri–tri
classification) scans the operand mesh; at each contact point the true gap
between the two surfaces is exactly the sum of the two chord deviations
there, so the DOMINANT face halves its chord bound (the paper's uniform 2×,
derived) — a torus patch face by a per-face bound threaded into
`tessellate_torus_band`, a rim-sampled face by the shared rim N
(`rim_n_halving_sagitta`) — and the pass re-runs, at most 4 rounds; then, or
when no face has a channel (two planar faces crossing), the typed
`Stage1SelfContact`. Coplanar planar pairs are Stage 0's and skipped;
pairs adjacent BY POSITION (twin rim vertices, the index rule extended) and
pairs with no PROPER crossing (endpoint / T-junction touches) are not
contacts — the rewrite tier's first cut STOPped the `stage6_arc_orientation`
pocket operand on 96 → 305 such twin-seam touches (a lineage-less re-entering
output samples its cap and lateral rims twice); index-sharing crossings stay
the downstream gates' tripwire. 9 pins (`tests_unit/s1_self_contact.rs`);
two invalid test fixtures the guard exposed were repaired (a plate with a
real through-hole; the KV15b two-cone carrier with disjoint frusta). R0032: ONE round (face 0's bound 0.76 → 0.38
at the shared N 118) ⇒ **SUPPORTED_CORRECT, 76–83 s**.

**Corpus (release, 8 jobs, 600 s; wall 700.2 s, F0085 315.7 s, R0044
278.1 s, R0053 191.3 s): 278C / 0W / 28E / 4EE / 0T — NEW CANONICAL.**
Exactly one category move (R0032 ERROR → CORRECT); ZERO detail moves on the
other 311 rows (per-id category + detail diff against the committed
results.json). Firing census (`YANG_S1_SELF_CONTACT_LOG`, second full run,
wall 704.7 s, same score): the guard fired on R0032's op-3 body ONLY (its
two Stage-1 passes, one round each) — no other operand in the corpus
self-contacts.

## 2026-09-07 — R0032's Stage-1 strip dispatch closed (the chord-sided band); canonical 277C / 0W / 29E / 4EE / 0T category-identical, R0032 advances to the Stage-6 corner-junction double cover

R0032's live wall was NOT the ledgered Stage-4 torus junction
(`gt2_partners` v7): the 2026-09-05 rim density had moved it, unledgered,
to an EARLIER Stage-1 STOP — `yang-rs rejected the converted input B-Rep:
face 3: partial-cone arc chains have mismatched sample counts (4 vs 3)`
(results.json since 338d18dd). Measured (`YANG_SPLIT_PROBE=1` + the STOP's
own loop print, spec `yang_stage1_curved_holed_patch` "The strip arm's
dispatch"): the op-2 output (torus − gear) re-enters op 3 carrying three
thin CONE bands at r ≈ 232.2 … 232.9 (rims 0.06 / 0.21 / 0.38 apart) that
raise the shared rim N 17 → 127; face 3 is an 8-edge loop
`[A(r=232.287, sweep 6.04°, chain 4), L, L, L, A(r=232.498, sweep 5.40°,
chain 3), L, L, L]` whose sides are 3-chord runs of the previous boolean's
torus∩cone polyline (Δθ ≈ 0.0021 … 0.0026 rad per chord). The partial-strip
arms (cone and cylinder) dispatched on "2 arcs + no full rims + all
Circle|Line" — never the branch table's 4-edge pattern — so at N = 17 both
arcs floored to 2 samples, the strip paired them and DROPPED the six
chord-run vertices: a cracked, non-conformal Stage-1 mesh that Stage 2
carried to Stage 4 (the `gt2_partners` row was measured on that input). At
N = 127 the chains carry 3 vs 2 segments and the arm STOPped.

Fix: the structured strip is the 4-edge `[Arc, Line, Arc, Line]` wall whose
arc chains pair index-for-index; every other 2-arc loop (extra chord runs; a
4-edge wall with single-chord non-ruling sides or a `ceil` tie, so its
chains cannot pair) is a bitten bounded patch and takes the Slice D/E chart
CDT, which splices every chain and chord vertex exactly. No band. Six
RED→GREEN fixtures (`yang-rs/src/tests_unit/kv14_chord_sided_band.rs`:
cone/cylinder 8-edge bands with unequal AND equal sweeps — the equal-sweep
pair is the silent-crack half, caught by an exact boundary-segment
conformality oracle — a 4-edge unpairable wall, and the ruling-sided control
that still takes the strip). R0032 SUPPORTED through Stage 1, ERROR at Stage
6 (81.5 s). Corpus (release, 8 jobs, 600 s; wall 687.8 s, F0085 309.7 s):
**277C / 0W / 29E / 4EE / 0T category-identical**; two detail moves —
R0032's wall advance, and R0015 (same `OffCurveBeyondChordBand` wall,
vertex 84 → 82: its band now takes the chart path).

### R0032's next wall — PROBE (2026-09-07, `NONMANIFOLD_SITE_PROBE=1`)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~R0032~~ | Stage 6 `reassembled output would be non-2-manifold` (76.6–81.5 s) | `s4-shell-euler`: shell root 1329 has χ = 4 (v = 1143, e = 3435, f = 2296) with NINE double-cover edges (each `fwd=2 rev=2`) among one vertex cluster 337–347 (+ 971–975) near (−137, 110, −170) — `(337,341) (337,342) (339,343) (339,346) (341,343) (342,345) (344,346) (344,347) (345,347)` — covered by two triangle sets — `s4-dc-attr`: 522–536 are B's TORUS face 0 (R 45.586 / r 30.391), 1491–1528 are B's CONE faces 26 (α 0.556) and 27 (α 1.499), every cone triangle fanning from ONE hub vertex 973. Measured surface distances: corners 337 and 339 lie on the torus AND both cones (≤ 2.5e-14 — genuine torus × cone26 × cone27 triple junctions); the hub 973 lies on BOTH cones (2e-14) but **0.62 INSIDE the torus** — a sample of B's own rim circle (the cone26 ∩ cone27 edge) where that rim dips inside the torus between the two corners; the torus triangles' vertices 341–347 are 0.61–0.63 OFF the torus, 1.7e-4 … 5.6e-2 off cone 26 and 1.2e-5 … 1e-2 off cone 27, within 0.019–0.065 of the hub (a tight cluster near the rim); 971/972 are on cone 26 (2.8 off the torus), 974/975 on cone 27 (1.5 off). The extrude operand A is ≈ 350 units away — no A ∩ B curve passes here: the double cover is minted on B's OWN torus-meets-rim corner (a re-entering body's cavity-edge corner), so the torus sheet carries off-torus vertices while both cone bands fan the same edge run from the rim sample. Same class as the 2026-08-19 row (then torus A × cones B191/B192). Vertex provenance (Stage-1 sample vs Stage-4 mint/relocation) UNMEASURED — the next probe | CONFIRMED (2026-09-07 later: provenance = Stage-2 mints of a Stage-1 SELF-intersection of B; B's B-Rep valid — a 0.62 torus skin over a buried tooth tip vs 0.63 chord sag) | **CONVERTED 2026-09-07 — Stage-1 self-contact guard (`yang_stage1_self_contact_guard`), NOT the #146 corner-junction family: the corner is B's own, exact; the defect was face 0's chord density** DONE |

## 2026-09-05 (later) — R0044 flipped (thin-band chart guard + §4.5.4 chart refine; genus adjudicated 1); R0003 / R0053 REGRESSED as unmasked density-sensitive latents; canonical 275C / 0W / 31E / 4EE / 0T

R0044's Stage-1 wall is closed by two layers (spec
`yang_stage1_curved_holed_patch` "The thin-band chart guard" + "The §4.5.4
detect-then-refine behind the guard"): `face_rim_pair_phantom_n` (two rim
circles bounding ONE face keep `sag_outer ≤ gap/2`) and a chart-polygon
crossing scan before the holed-lateral CDT whose typed `Stage1ChartCrossing`
carries a derived rim demand the Stage-1 driver retries at (bounded). The
case then surfaced χ = 0 against an authored `euler_target: 2`; the
exact-membership ladder adjudicated the composed solid genus 1 (the circle
cut bores through the two-revolve union), the target is corrected and
pinned (row below).

The rule raises the shared rim N of every solid with thin bands (all gear
revolves): total corpus case CPU 3070 s → 3833 s. Two previously-CORRECT
gear cases REGRESS to typed ERROR at their new N — density-sensitive walls
downstream of Stage 1 that the old density happened not to reach
(measured: R0003 passes at N = 41 and at the first-cut sum-of-sags rule's
≈ 181, fails at 128; R0053 fails at 131). Per the standing rule
(`feedback_regressions_can_be_unmasked_latents`, `feedback_no_regression_
chasing`) the correct rule is kept and the two are ledgered as ACTIVE rows
below. Corpus (release, 8 jobs, 600 s; wall 653 s, F0085 297.6 s honest,
R0044 279.6 s): **275C / 0W / 31E / 4EE / 0T** — three rows moved (R0044
ERROR → CORRECT; R0003, R0053 CORRECT → ERROR).

### Unmasked 2026-09-05 by the thin-band rim density (density-sensitive latents)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~R0003~~ | ~~kernel-v2 render `TessellationFailed { face: FaceId(903), … }` (58 s)~~ **FLIPPED CORRECT 2026-09-06** | Its gear revolve's thin bands raise the shared rim N 41 → 128; at that density the §I13(f) rehome arm's f2c-2 apply hit a NEEDLE corner (the dropped corner's whole fragment fan = one 2.5° triangle holding both the link chord and the chain edge) and the batch write refused the overlapping chord-split + seam-insert pair (`OverlappingBatch`). Closed by `drop_needle_corner` (spec §I13(f) "f2c-2 amendment") | CONFIRMED (anatomy measured from the refused batch's printed units) | ~~§I13(f) rehome census~~ DONE — 276C |
| ~~R0053~~ | ~~`Revolve 3: Auto-union failed: … yang-rs: input B-Rep is not 2-manifold` (44 s)~~ **FLIPPED CORRECT 2026-09-06 (later)** | **Re-anatomized 2026-09-06:** the operand failing the I6 backstop is the FRESH gear revolve (input B) — its Stage-0 coplanar overlay (flush cap, B face 0, 448-edge loop) minted two crossing vertices ~1e-16 apart on cap edge (295,296) (overlay verts 298/305, chord parameters 0.6249248295306975 / …73): an input corner of the other side within rounding distance of the edge, whose two incident edges cross it at two exact points, plus the sweep column's foot; all round to DISTINCT f64 points, so the rounding gate keeps them (`Positive`), `collect_edge_splits` splits the adjacent cone lateral (face 155) at both, and the 3D mesh carries a one-ulp needle (verts 49912/49918, both ≥ the Stage-1 count 49728) the arrangement rejects as coincident triangles. The thin-band N merely made the corner land there. Vehicle: sub-resolution cluster contraction at the overlay (spec `m8_overlay_fused_emission_collapse` §8, gate `YANG_S0_SUBRES_FUSE`) | CONFIRMED (site + provenance measured) | ~~Stage-0 overlay vertex identity (`sub_resolution_contract`)~~ DONE — 277C |


R0044's Stage-1 wall (a conical band whose rim chords crossed in the cone
chart) is closed by `face_rim_pair_phantom_n` — the Case-IV rim-density
statement for two rim circles bounding ONE face (spec
`yang_stage1_curved_holed_patch` "The thin-band chart guard"). The case
then surfaced χ = 0 against an authored `euler_target: 2`; the
exact-membership ladder adjudicated the composed solid genus 1 (the circle
cut bores through the two-revolve union), the target is corrected and
pinned (row below). Corpus after this flip: see the roadmap §0 refresh.

## 2026-09-05 — R0040 flipped (Stage-1 seam rule); canonical 276C / 0W / 30E / 4EE / 0T

R0040's PROBE row confirmed a DIFFERENT class from R0044's thin band: a
bounded cylinder patch whose seam wedge is narrower than its rim chord step
(row below). The branch-cut rule for non-encircling patches now reads the
outer loop's unwrapped azimuth range (spec `yang_stage1_curved_holed_patch`
"θ branch-cut", amended). Corpus (release, 8 jobs, 480 s; wall 562.3 s,
F0085 303.2 s honest): **276C / 0W / 30E / 4EE / 0T** — exactly one row
moved. The 30 ERROR rows are the ACTIVE rows below.

## The ledger (54 actionable cases; F0074 is EXPECTED_ERROR by design)

### LocalRefinementRequired (18)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~R0044~~ | ~~Stage-4 LRR ~~v11~~ v13~~ | ~~torus×torus (N52)~~ ~~**RE-DIAGNOSED (#172):** the surface-pair endpoint-mix STOP~~ **ENDPOINT-MIX LAYER RESOLVED 2026-07-28 (triple-block wiring):** the mix vertices (v8, v12) have exactly 3 incident surfaces `{cyl_A, plane_B, cone_B}` and relocate through the increment-5 triple block. R0044 now STOPs one layer deeper at `stage4_correct.rs:5646` — v13 is a **pure** surface-pair vertex (`n_maps == 1`, correctly not a triple) whose `relocate_onto_implicit_pair` NEWTON DIVERGES. Same family as the torus `pair_newton_none` cases | CONFIRMED (2026-07-28 `#[track_caller]` LRR-site trace) | M5 surface-pair Newton convergence (with R0025/R0032/R0077) **2026-08-19 (M5 spec §"2026-08-19"): the pair-Newton "divergence" was the cone step overshoot (sec α, KV16 fix missing from the pair solver) → FIXED; then the same-type SurfacePair junction (cyl×cone_B1 ∩ cyl×cone_B2, one-slot map) → FIXED via `same_type_junction`; then kernel-v2 K9 cone sag radius 0 → FIXED (`pair_surface_local_scale`); then the projector's bare 1e-13 tau at |x|≈6e3 → FIXED (8·ε·L floor). NOW: kernel-v2 render `ring rejected by CDT` FaceId(460) — ring-reject family; MEASURED (`KV2_RING_REJECT_PROBE`/`KV2_PATCH_PROV`): face 460 is a curved patch, 184-node ring, with a REVERSAL at idx 176→177→178 in the unrolled frame (177 sits ~3.8 units BEHIND 176 along the 176→178 direction at coordinate scale 3e3; twins 34907/34990/35000 — three different neighbour edges, i.e. the crease-adjacent chain vertices) — a §4.5.3 reversed-intersection on a PROCEDURAL (surface-pair) chain, which the conic-loop sweep does not cover; NOT the K9 samples (n_interior/positions are the ring's own vertices). Vehicle: §4.5.3 sweep over surface-pair chains / junction placement at the crease **2026-08-24: the pair-chain sweep LANDED always-on (N59) but R0044 is census-QUIET — no eligible pair site fires; the case now STOPs at §4-I9 `RelocationCrossedCarrierVertex` v8 (exact collinear crossing — the overshoot class I9's certificate CAN see). The crease reversal is junction-adjacent (the pair changes across the site), outside the arm's same-pair eligibility — junction-site handling is the recorded next increment** **FLIPPED CORRECT 2026-09-05 (thin-band chart guard + genus adjudication):** after K11 inc-1 the case STOPped in Stage 1 at `face 166: holed lateral CDT failed` — a CONE band whose two rim circles sit 1.07 apart along the axis (slant gap 2.02 at r ≈ 3682) sampled at N = 41 (sag 10.8): 20 chart crossings. Probed, the gear revolve carries SEVENTY such bands (rim pairs ≈ 2 apart at radii 1024…3870). `face_rim_pair_phantom_n` (the Case-IV statement for one face's own rims: `sag_outer ≤ gap/2`, gap = the in-chart separation) folds N = 131 into the shared rim N; the top band still crossed itself twice at that N (a 176-unit rim chord over the hyperbola × surface-pair junction vertex 0.5 inside the band — a vertex no rim-pair rule can see), so the §4.5.4 chart scan + bounded retry (`Stage1ChartCrossing`, demand N = 272, one round) lands it and every band tessellates. The chain then completed with χ = 0, which the authored `euler_target: 2` graded WRONG — the exact-membership ladder reads the composed solid at χ = 0 / 1 component on 128, 256 and 512 cells and two phases (the circle cut bores THROUGH the union: genus 1), so the target was the generator's guess (the R0011 protocol: meta corrected to 0, `r0044_reads_genus_one` + `historical_authoring_fixes_pinned`). SUPPORTED_CORRECT, 268 s (was 30 s to the Stage-1 STOP; the time is the re-entering union's boolean, not the rim density — 269 s at N = 185 and 268 s at N = 272) | CONFIRMED (2026-09-05) | DONE |
| ~~R0096~~ | ~~Stage-4 LRR v7~~ | ~~torus×torus~~ **FLIPPED CORRECT 2026-07-17 (#172):** torus×torus lateral∩lateral + torus×torus×plane junctions now relocate via the implicit-pair/triple Newton (torus-block scope lift) | — | ~~P2-M5~~ DONE |
| ~~R0038~~ | ~~Stage-4 LRR (u32::MAX)~~ **CONVERTED 2026-09-21 (night), spec §13–§13.2** | ~~plane tangent to cylinder along one generator~~ **RE-DIAGNOSED 2026-09-21 (later): A's outer cylinder r 13.4185 × B's outer cylinder r 15.2175, parallel OBLIQUE revolve axes 1.9303 apart, CROSSING along one mid-sector ruling at 2.81° — three arrangement chords for one exact ruling collapse under relocation. Owner: §4.3.3 §13 crossing-ruling mint — checkpoint 1 (coordinate-axis full tubes), 2 (sector vocabulary + `N ≥ π/α` rim demand), 3 (oblique frame: bit-identical shared segment via standing on-ruling interior splices). The answer is two bodies, one holed by op 3's torus: authored `expected_shell_count: 2`.** | CONFIRMED (#168 WIP4, 9f4cb604) | §4.3.3 §13 |
| ~~R0072~~ | ~~Stage-4 LRR (u32::MAX)~~ | ~~real ~1e-7 micro-scale edge (0.4% span); force-merge is the R0091 silent-wrong trap — needs curved re-CDT~~ **FLIPPED CORRECT 2026-07-28 (#195 inc-5):** the §4.5.4 detect-then-refine rim boost + §4.4.1 rim-snap, both now always-on, resolve it WITHOUT a curved re-CDT — the micro-scale edge was an under-sampled rim, not an irreducible feature | — | ~~P3c~~ DONE |
| ~~C0058~~ | **FLIPPED CORRECT 2026-09-13** (§4.3.3 tangent-point Stage-1 mint) — non-2-manifold (reassembly) | probe 2026-07-17: `NONMANIFOLD_SITE s6-curved-degenerate-loop` — Stage-6 curved face 2 emits a 64-vertex loop with \|Newell N\| = 2.3e-16 (degenerate junction loop). **2026-09-13 RE-DIAGNOSED (`specs/yang_433_tangent_point_mesh_update.md`):** the loop is the HONEST boundary of the patch — the wedge orbit pairs it correctly — and A stays one patch because two A-triangles reach across the zero-width band at the seam-coincident tangent point (0, −0.4, 1). The two meshes never meet there (no vertex within 1e-9 at Stage-4 entry; nearest 1.334403e-1 ×2, 1.868510e-1 ×2), so relocation cannot create the crossing; §4.4.1 trim+CDT must CUT the mesh along both branches | CONFIRMED (2026-09-13, `YANG_STAR_PROBE` star anatomy) | ~~P3a-#146~~ **§4.4.1 mesh update (deviation N2) / #169 phase 3** |
| ~~C0067~~ | ~~Stage-4 LRR v128~~ | **CONVERTED 2026-09-12: the two circles are NOT coplanar — a {sphere, wall, wall} three-surface corner the triple block now admits from the junction map (section above).** probe 2026-07-18 (#171 pass 2): v128 is a **circle×circle junction** (`circle_junction=true`, endpoint) — two sphere-section Circles (both r=0.371, centers [0.15,0,0.5]/[0,0.15,0.5], normals x̂/ŷ) meet at [0.15,0.15,0.83]; junction relocation region invalid. Needs two-curve junction relocation (mint-once contract) | CONFIRMED (#171 pass 2) | P3-junction |
| ~~R0008~~ | ~~Stage-4 LRR v42~~ | ~~probe 2026-07-18: `YANG_LRR_SITE site=lineseg_combo` edge (42,43) — LineSegment edge whose incidence is **Cone(A, half-angle 1.5525 rad ≈ 88.9°, near-flat) × Plane(B)**; the Stage-4 LineSegment arm has closed forms only for cyl×plane / cyl∥cyl / plane×plane — the **cone-generator line closed form is missing**~~ **FLIPPED CORRECT 2026-07-28 (cone-generator arm):** the closed form was never missing — `ssi_rs::plane_cone` has emitted `SsiCurve::Line` for through-apex cuts all along and Stage 3 already banded them via `cone_chord_tol_for_owner`. TWO wiring gaps, both in Stage 4: (a) the LineSegment pair match classified `Cone` as `other_curved` → STOP before selection; (b) once admitted, the tie-break called the R0072-only `select_disjoint_parallel_line`, whose parallelism precheck rejects the two CROSSING apex generators (`AmbiguousCurve{2,2}`). **#163/N45 was not a "residual theory" — it was CORRECT and already shipped, at Stage 3 only**; the two stages had been running different tie-breaks since 9fca8393 | — | ~~Stage-4 cone-generator LineSegment arm~~ DONE |
| ~~R0009~~ | ~~Stage-4 LRR (u32::MAX)~~ kernel-v2 `CurvedGeometryMismatch` FaceId(10) (op 2) + Stage-4 shell gate double-cover (op 3) | **FLIPPED CORRECT 2026-08-25 (863df468); reconciled 2026-09-04 from the committed results.json history** ~~probe 2026-07-17: `site=split_max_passes` — the chord-split loop exhausts its pass budget (§4.5.2 refinement demand, non-convergent)~~ **RE-DIAGNOSED + LAYER PEELED 2026-08-19 (spec `yang_n2_stage4_cdt_mesh_updating.md` §5c.13):** NOT a §4.5.2 demand — the §4.4.1(a) unzip loop's degeneracy test was the ABSOLUTE `MIN_FEATURE_SIZE²` area floor, which at this 1.05e-4 model scale flagged HEALTHY triangles (h/l 0.007–0.40) and ping-ponged a 4-action flip cycle to the pass cap. Fixed (scale-free collinearity identity + cycle certificate). Now advances to `s4-shell-euler double-cover edge (32,33) fwd=2 rev=2` — A cyl-2 ×2 + B plane-1/plane-5 ×2 on one intersection edge (the #146 double-cover family), pre-existing (zero unzip actions post-fix; connectivity untouched by Stage 4) | CONFIRMED (2026-08-19 `YANG_LRR_SITE` + shape census) | P3a-#146 double-cover (was P3-§4.5.2) |
| ~~R0020~~ | ~~Stage-4 LRR v44~~ TessellationFailed FaceId(21) | **FLIPPED CORRECT 2026-08-25 (c02aeb33); reconciled 2026-09-04 from the committed results.json history** ~~probe 2026-07-18: v44 is the surface-pair endpoint-mix STOP — the R0044 class exactly~~ **ENDPOINT-MIX LAYER RESOLVED 2026-07-28:** v44's incidence is exactly 3 (`{plane_A, cone_A, cyl_B}`) and relocates through the triple block. Two deeper layers now: a pure surface-pair Newton divergence at `:5646` (R0044's new class), and the fatal one — kernel-v2 **`surface-pair refinement needs a positive finite chord tolerance`**, i.e. the OUTPUT B-Rep now carries a `Curve::SurfacePair` edge that kernel-v2's render tessellation cannot band | CONFIRMED (2026-07-28) | kernel-v2 surface-pair render band + M5 pair-Newton **2026-08-19: the "needs a positive finite chord tolerance" wall was `pair_surface_scale(Cone)=0` feeding the K9 sag radius → FIXED (`pair_surface_local_scale`). NOW: KV9-F2 `patch triangulation folded (inverted triangle)` FaceId(21) — the unrolled patch CDT **2026-08-24b: probed — F2a deep-chord class: boundary-split node dev=0.250 off-surface, 0.031-thin sliver (dot=−0.13). Customer of `yang_434_output_chord_refinement.md`** |
| ~~R0025~~ | ~~Stage-4 LRR v1760~~ ~~VertexOffSurface(859)~~ ring rejected by CDT (FaceId 588) | **FLIPPED CORRECT 2026-08-24 (8461e823); reconciled 2026-09-04 from the committed results.json history** ~~probe 2026-07-18: `YANG_TORUS_STOP site=pair_newton_none` — torus×plane implicit-pair **Newton non-convergence** at v1760 (torus R=494/r=329, scale ~1300; siblings on the same op relocate fine). #131/N28 rim-crossing theory refuted~~ **TWO LAYERS PEELED 2026-07-28/29, both evaluation-floor defects:** (1) the pair-Newton `tau=1e-13` was below one ulp at scale ~1300 (3892080e — Newton had CONVERGED); (2) the strict-validation torus band (1e-12·minor length² ⇒ 5e-13 linear) was below the f64 evaluation floor — the "off-surface" vertex measured **8.6e-13 linear ≈ 4 ulps of its coordinates**, i.e. exact (floored via `eval_floor_linear`, with R0027). Now fails as a **ring-reject** (FaceId 588) — the ring-fold family | CONFIRMED (2026-07-29 `KV2_OFFSURF_PROBE`) | ring-reject family (re-probe with `KV2_RING_PROVENANCE` to sub-classify; was P3b-#137) **2026-08-24: FLIPPED SUPPORTED_CORRECT by the §4.5.3 pair-chain reversal sweep (N59, spec `yang_453_pair_chain_reversal.md`) — the fold was pair-relocated vertices out of order; all oracles pass; `YANG_453_PAIR=0` restores the ring-reject** |
| ~~R0032~~ | Stage-4 LRR v32 | probe 2026-07-18: `YANG_TORUS_STOP site=pair_newton_none` — **torus×Cone** implicit-pair Newton non-convergence (torus R=45.6/r=30.4 × cone half-angle 1.19 rad); sibling verts with cone partners relocate fine — v32's specific pair diverges | CONFIRMED (#171 pass 2) | P3b/M5-residual (torus×cone pair Newton) **2026-08-19: NOT a Newton limitation** — the torus×cone divergence was the cone step overshoot (α=1.19 rad, ratio −1.7 = 1−sec α; `YANG_PAIR_NEWTON_TRACE`) → FIXED. NOW: Stage-6 `reassembled output would be non-2-manifold` (unprobed) **2026-08-24: that wall PEELED by the §4.5.3 pair-chain sweep (N59) — out-of-order pair-relocated vertices; the chain now advances to the recognized curved partial-patch NotSupported boundary (FaceId 593) ⇒ UNSUPPORTED(curved-profile), a loud capability boundary** **2026-09-04: KV14 Slice F-3 (torus DISK re-entry) LANDED — FaceId 593's lone 57-chord loop tessellates through the UV-CDT disk branch; R0032 now STOPs in the Stage-4 torus block at `gt2_partners` v7 (a union-arrangement vertex with MORE than two partner surfaces on the torus; v67 `triple_newton_none` recorded first) ⇒ ERROR (LRR), the corner-junction family** **2026-09-07: that `gt2_partners` wall had been measured on a CRACKED Stage-1 input — the 2026-09-05 rim density moved the case (unledgered) to `face 3: partial-cone arc chains have mismatched sample counts (4 vs 3)`, a chord-sided cone band `[A,L,L,L,A,L,L,L]` the partial-strip arm dispatched on without counting edges (see the 2026-09-07 section). FIXED (strip = the 4-edge pairable wall; else the chart CDT). NOW: Stage 6 `reassembled output would be non-2-manifold` — `s4-shell-euler` double cover, PROBE row in the 2026-09-07 section (the #146 corner-junction family)** **2026-09-07 (later): CONVERTED — that Stage-6 double cover was the Stage-2 resolution of a Stage-1 self-intersection of the re-entering body (torus skin 0.62 over a buried tooth tip, chord sag 0.63); the Stage-1 self-contact guard refines face 0 (one round) ⇒ SUPPORTED_CORRECT; canonical 278C/0W/28E/4EE/0T** |
| ~~R0035~~ | ~~Stage-4 LRR v194~~ | ~~v194 is `ellipse=true + surface_pair=true + endpoint` — Ellipse endpoint also on `SurfacePair{Cylinder×Cylinder}` → surface-pair endpoint-mix STOP, R0044 class~~ **FLIPPED CORRECT 2026-07-28 (triple-block wiring):** v194/v195 have exactly 3 incident surfaces `{cyl_A, cyl_B, plane_B}` — the increment-5 conic triple junction, which had simply never counted `vert_surface_pair` as a curve-bearing map | — | ~~P3-junction~~ DONE |
| ~~R0047~~ | ~~Stage-4 LRR (u32::MAX)~~ reassembled output non-2-manifold (Stage 6) | **FLIPPED CORRECT 2026-08-19 (c10820b8); reconciled 2026-09-04 from the committed results.json history** ~~probe 2026-07-17: `site=split_max_passes` — same class as R0009~~ **RE-DIAGNOSED + LAYER PEELED 2026-08-19:** the R0009 absolute-floor class exactly (2.09e-4 scale; 5168 healthy-triangle unzips in 62 s before the cap). Post-fix zero unzip actions; advances to a Stage-6 reassembly non-2-manifold wall (unprobed) | CONFIRMED (2026-08-19) | Reassembly non-2-manifold family (was P3-§4.5.2) |
| ~~R0049~~ | ~~non-2-manifold (reassembly)~~ ~~ring rejected by CDT (FaceId 575)~~ **FLIPPED CORRECT 2026-09-07 (night): the live wall was the I6 `NonManifoldInput` backstop on a ROUNDING PLEAT (two sub-band slivers, cone × gear-flank plane, apexes welded bit-identically) — never fragmentation; I6.6 band-scoped membrane cancellation** | (history: ~~probe 2026-07-17: `s6-planar-loop-nonplanar` face 134 vert 337 off-plane 1.449e-6 (band 1.0e-7) — the F0064 class (N51)~~ **DRIFTED 2026-07-29:** now fails as a ring-reject on a **developable** patch (FaceId 575, `tessellate_developable_patch` — not planar). 214 origin nodes, 0 arc samples, folds at idx 1/45/46 (144.2°, 180.0°, 176.6°). **NOT counted as seam-class:** the ring breaks into **~97 adjacency runs**, so ~45% of ring indices are seams and "fold near seam" carries no information. The **fragmentation itself** is the signal — a boundary shattered into ~97 micro-chains against different neighbour faces, which reads as the near-coincident-surface incidence family (R0050/R0053 kin) and is consistent with the old `s6-planar-loop-nonplanar` diagnosis. **CAVEAT: the run-splitting heuristic (twin-id delta > 12 or sign change) is crude and may over-fragment on irregular id allocation — verify the 97 before building on it** | PARTIAL (builder + fragmentation measured 2026-07-29; mint unconfirmed) | Stage-2/3 incidence (near-coincident surfaces) — was P3a-#146) | CONFIRMED (i6-coincident-tris probe) | DONE |
| ~~R0050~~ **CONVERTED 2026-09-22 (night, later): §4.5.2 clause 4 reads the natural path's own acceptance; d_ε/2 adopted, SUPPORTED_CORRECT 9.2 s — row above** | ~~Stage-4 LRR v58~~ ~~LRR v122 (op 2, torus∩conic endpoint mix)~~ op 3 `RelocationCrossedCarrierVertex` v413 (§4-I9) | **2026-09-13 RE-DIAGNOSED — EXACT TANGENCY, not a transit and not a resolution deficit.** A:5 (Torus R=3.9509 r=2.6339) and B:2 (Torus R=3.7759 r=2.5173) have parallel axes (axial offset 2.8e-16) offset perpendicularly by 0.1749237839 = `R_A − R_B` EXACTLY; min |d_B2| over A's torus refines to **0.0**. q=v209 is EXACTLY A's B-Rep vertex 76, the {torus, cap plane, meridian-disc plane} corner; the exact crossings of B:2 with A:9's 6-edge boundary are TWO and both far from q (t=0.84306 on seg v76–v41, t=0.15694 on seg v40–v86), so the mesh crossing at v413 is SPURIOUS (B's mesh 3.4e-2 off its own surface, within its honest `torus_chord_bound` 6.2932e-2) and `[451-transit] REFUSE NoRealCandidate` is CORRECT — there is no junction to transit to. Both candidate triples land outside A:9's face (the `{B:2,A:9,A:5}` one ON the meridian circle to 1.404e-15 but inside the chord-bitten gap). §4.5.2 REFUTED: op-level ladder converges at NO rung (d_ε/2 emits 55 illegal self-intersections; d_ε/3…d_ε/16 all `OffCurveBeyondChordBand` at a moving vertex) and the whole-case ladder OSCILLATES (f=3 ✗, 4 ✓, 5 ✗, 6 ✓, 8 ✗). Full measurement: `specs/yang_452_local_refinement.md` §6. ~~2026-09-12 (later): op 2's wall was the torus block's endpoint-mix STOP on a {cylinder, cap plane, torus} corner — the triple block now admits torus∩conic mixes; op 3 is the §4.5.1 corner-transit class, R0085 kin.~~ probe 2026-07-18: `YANG_TORUS_STOP site=gt2_partners` with **partners=[] (EMPTY)** — the model's two near-identical revolve tori, now certified EXACTLY TANGENT. #131/N28 theory refuted | CONFIRMED (2026-09-13, exact-tangency certificate) | ~~P3a-#146 / Stage-2/3 incidence~~ **§4.3.3 tangent-point insertion** (the R0015/C0065 arm) |
| ~~R0063~~ **CONVERTED 2026-09-22 (Slice B `open_chain`: sense from the loop winding, start after the seam wrap — row above)** | ~~Stage-4 LRR (u32::MAX)~~ **2026-09-18 (later): CORRECT → ERROR, yang Stage-1 `chart polygon of face 1 crosses itself 2 time(s)` at Extrude 3 — a rounding-luck latent unmasked by the exact extrude-cap normal (a ~1e-16 change on the oblique sketch normal); the document's gap is at the `MIN_FEATURE_SIZE` floor (exact ladder unstable below 1024 cells). Loud by design.** | **FLIPPED CORRECT 2026-07-30 (1a9cee36); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-17: `site=split_max_passes` — same class as R0009 (the #145 zigzag residual resolves into the split-budget class) | CONFIRMED (#171 sweep) | P3-§4.5.2 |
| ~~R0077~~ | ~~Stage-4 LRR v3~~ OffCurve v154 (since 2026-07-28) | probe 2026-07-18: `YANG_TORUS_STOP site=pair_newton_none` — torus×plane implicit-pair Newton non-convergence at extreme scale (torus R=2051/r=1367, coords ~2700; the op's other two torus verts converge with rho ≈ 2e-13). Same class as R0025 | CONFIRMED (#171 pass 2) | ~~P3b-#137 (torus∩plane relocation family)~~ **FLIPPED CORRECT 2026-09-11: the pair-Newton wall was closed 2026-07-28 (ulp floor); the live wall was the torus block's `[s1, s2]` arm gating a box-edge × torus pierce (v154 / v161, 17° grazing, moves 259 / 371 along the edge) at the surface-pair corridor (251 / 243) instead of the KV11 LINE corridor (688 / 650) — `junction_line_divergence`, spec `yang_stage4_conic_triple_junction` "Junction-line amendment"; see the 2026-09-11 section** DONE |
| ~~R0091~~ | Stage-4 LRR (u32::MAX) | **FLIPPED CORRECT 2026-07-21 (92188eaa); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-17: `site=split_max_passes` — same class as R0009; STILL the historical silent-wrong trap: any fix must be re-CDT/refinement, never a merge | CONFIRMED (#171 sweep) | P3-§4.5.2 |

### OffCurveBeyondChordBand (6)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~C0065~~ | ~~Stage-4 OffCurve v8~~ | **CONVERTED 2026-09-17: Yang §4.5.2 op-level refinement flipped always-on (its first monotone customer) + KV14 Slice F-4 (closed torus with windows only) — section at the top.** torus∩plane grazing loop reaches \|y\|=0.384 outside the box face; ~~needs exact triple-junction corner insert + stitch (primitive proven, N-137.1)~~ the corners come out exact from the Stage-1 junction mints once the mesh loop reaches the clip walls | CONFIRMED (#137 spec) | ~~P3b-#137~~ §4.5.2 + Slice F-4 |
| ~~R0074~~ | ~~Stage-4 OffCurve v89~~ ring rejected by CDT (FaceId 593) | **FLIPPED CORRECT 2026-09-03 (eaf6aa51); reconciled 2026-09-04 from the committed results.json history** ~~torus∩plane grazing — same class as C0065~~ **DRIFTED + RE-DIAGNOSED 2026-07-29 (`KV2_RING_PROVENANCE`, 70ccf32c): this is no longer a #137 grazing case.** The OffCurve layer is gone; R0074 now fails as a ring-reject and is the **cleanest witness of the planar seam-overlap class**. PLANAR builder, 541 half-edges, **all LineSegment, ZERO interior samples** (sampler exonerated). 7 adjacency runs; all three crossings (111×113/114/115) sit on the run-B→run-C seam at idx 114, with folds of 179.90° / 156.70° / 177.15° against a ring median of 2.86°. The four fold points project onto the v111→v116 chord at t = 0.588, 0.590, 0.471, 0.263 — monotone **DESCENDING** where traversal demands ascending — and v112/v113 are **9.1e-6 apart (near-dup pair)** at the seam. **Control: the ring's OTHER seam (idx 58) turns a genuine 86.6°/80.9° corner and is clean** ⇒ seam does not imply fold; overlapping chain RANGES do. This is the "mint once exactly, share by identity" contract (`docs/yang_junction_research_findings.md`) violated in Stage-5/6 **OUTPUT** assembly, not the Stage-1 input sampling #146 chases | CONFIRMED (2026-07-29; mechanism settled by the positional oracle — 67/78 folds straddle the moved/still boundary, 329 of 2731 verts moved) | **Stage-4 partial relocation of a boundary chain** (with R0011, F0045). NOTE: the conic `relocations` oracle is BLIND here (torus arm records no `t` retag) — an earlier pass wrongly read `n_relocations=0` as "nothing moved" and re-vehicled this row to #146; RETRACTED |
| ~~R0003~~ | Stage-4 OffCurve v4233 | **FLIPPED CORRECT 2026-08-29 (e8127391); reconciled 2026-09-04 from the committed results.json history** multi-map over-band chain (v4233→v8508); needs ellipse×hyperbola junction handling, band-fixing exhausted (N45/N46). **§4-I12 2026-08-22: v4233 AND v10583 measured as §4.5.1's first confirmed customers** — interior, bounded 1 hop each side by converged vertices sharing cone+plane; the paper's first-strategy repair (midpoint + truncated cross-boundary re-optimize) is the owner, not more junction vocabulary | CONFIRMED (N51/N52; I12) | **§4.5.1 increment 1 (pin case)** — was P3-junction. **inc-2b 2026-08-22: repair landed gated; under `YANG_451=1` the Stage-4 wall clears (11/11 regions) and the case advances to the KV9-F2 developable fold (FaceId 435, cone tan 2.3961 — not a repaired cone ⇒ developable-ring family latent). Post-flip owner: that family** **2026-08-24b: the fold ANCHORED (extended `KV2_PATCH_FOLD_PROBE`): KV9-F2a deep-chord strip fold — a boundary Chord-split node keeps its ORIGINAL chord's sagitta as a permanent off-surface deviation (dev=0.242 vs facet band 0.188), the adjacent Interior splits are exactly on-surface, and a 0.044-thin sliver bridging the layers folds. The deep chords are yang-rs's pair-curve LineSegment polylines at MESH density = the §4.3.4 refine-after-repair debt (trigger fired). Owner: spec `yang_434_output_chord_refinement.md` (design checkpoint landed; R0100/R0020 same mechanism; R0017 is F2b — all-on-surface inversion, unanchored, NOT this fix's customer)** |
| ~~R0015~~ | ~~Stage-4 OffCurve v84~~ ~~Stage-6 non-2-manifold (`i6-edge-overuse`)~~ | **CONVERTED 2026-09-11 (night, third): the false partner-hull STOP (R0026's layer), then the n-ary group's per-pair `opposite` + the face-keyed sheet rule (section above).** probe 2026-07-18: N51 "no-curve-type" REFUTED — v84 IS in the torus map (`torus=true`); `YANG_TORUS_PROBE` shows the pair Newton relocates it EXACTLY (rho=0, F_torus(proj)=0) and it passes the displacement gate, so the STOP is the **bounded-face containment** check below the gate (`stage4_correct.rs:4225`) — the C0065 grazing-loop-outside-face signature, at MICRO scale (torus R=5.97e-5/r=3.98e-5, coords ~1e-4) | CONFIRMED (#171 pass 2) | P3b-#137 (C0065 containment class, micro-scale) |
| ~~R0026~~ | ~~Stage-4 OffCurve v218~~ ~~Stage-3 AmbiguousCurve{2,0} (218,220), 2026-08 → 2026-09-11~~ Stage-4 OffCurve v677 (partner-hull containment `:12483`) | **2026-09-11 (night): the Stage-3 layer was KV14 Slice G — the chart CDT's chord contract (section above), FIXED; back at the containment wall, partner AABB unprobed.** probe 2026-07-18: same as R0015 — v218 `torus=true`, pair Newton rho=9.65e-6 ≪ gate 3.0e-3, then bounded-face containment STOP; micro torus∩plane (R=0.0214/r=0.0143) | CONFIRMED (#171 pass 2) | P3b-#137 (C0065 containment class, micro-scale) **CONVERTED 2026-09-11 (night, later): Slice G + the shared plane identity (sections above).** |
| ~~R0070~~ **CONVERTED 2026-09-17 (night)** | ~~Stage-4 OffCurve v1028 (+op2 LRR v47)~~ ~~input `face 134: holed lateral CDT failed: degenerate CDT input`~~ ~~UNSUPPORTED(coplanar-boolean): M8 `disc-poly-holed` pair (133,0)~~ ~~ERROR: op 3 `no_skip_audit` LRR (u32::MAX) — the conic TRIPLE gate refused the cap∩cut-cylinder GENERATOR pierce at the surface-pair corridor; then Stage 6 `s6-planar-loop-nonplanar` on a line × plane∩plane corner relocated to the Line arm's FOOT~~ **SUPPORTED_CORRECT (14.0 s): junction-line metric line-curve arm + `pp_line_corner` triple candidate (2026-09-17 (night) entry)** | **2026-09-17 (evening): the `disc-poly-holed` wall was a ROUTING gap — the disc-pair convex builder cannot express a hole, but the general overlay already consumes a holed `PolygonWithHoles`; the tag now routes general like `disc-poly-nonconvex` (spec `m8_disc_holed_polygon_overlay`, 8 fixture tests). Stage 0 handles the pair (`disc-crossing-same-normal`: the cut disc crosses the gear outline) and the case advances to the Stage-4 wall at left.** **2026-09-11 (night, fourth): the input wall was Stage-6's most-edges outer-loop rule labelling a bounded cylinder patch inside-out (fixed, section above); now an M8 residue row — the cut disc vs a HOLED planar face — in the F0064/F0072 bucket.** probe 2026-07-18: v1028 sits on a micro Ellipse edge (1025,1028; major_r 0.028) AND a LineSegment edge (1028,1029) — an ellipse∩line conic junction endpoint whose ellipse relocation lands beyond band at micro scale. ~~**op2 v47** is the surface-pair endpoint-mix STOP, R0044 class~~ **op2's endpoint-mix layer RESOLVED 2026-07-28 (triple-block wiring)** — R0070 raises no LRR at all now; the surviving failure is the v1028 OffCurve half only | CONFIRMED (#171 pass 2; op2 half closed 2026-07-28) | P3-junction (v1028 OffCurve half only) |

### Reassembly non-2-manifold (8) — the #146 junction-mint bucket

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~F0082~~ | ~~non-2-manifold~~ ~~input `face 372: CDT triangulation failed`~~ **FLIPPED CORRECT 2026-09-12 (the planar chart scan, section above)** | ~~near-duplicate junction verts v588≈v601 (0.012 apart 3D, ~4e-4 in-plane = off-plane); spurious in-patch overlap triangle; re-CDT REFUTED as tool~~ the live wall (STALE row until 2026-09-12) was op 12's INPUT tessellation: op 11's base cap re-entered with its two plane∩plane∩wall corners 1.457e-3 inside the rim under a 34.5° rim chord at N = 9; the planar CDT path had no §4.5.4 scan. The scan derives N = 38, the driver retries, all 15 ops complete (53.8 s release) | CONFIRMED (2026-09-12 probe, `YANG_CDT_PROBE=372`) | ~~P3a-#146~~ DONE (Stage-1 planar chart scan) |
| ~~R0095~~ | ~~non-2-manifold~~ | ~~EVERY face has a ~1e-24-area boundary triple — upstream degenerate junction geometry~~ **FLIPPED CORRECT 2026-07-28 (#195 inc-5):** the always-on rim boost + rim-snap remove the degenerate boundary triples at the source | — | ~~P3a-#146~~ DONE |
| ~~C0044~~ | ~~non-2-manifold~~ | **CONVERTED 2026-09-12 (late): the two flush caps are ONE disc — the Stage-0 identical-disc pair (section above).** 3-patch junction fires the Stage-4 gate. **P3a increment-0 probe (2026-07-18): ZERO transversal pierce candidates — the junction is coplanar contact (flush annular stack), NOT the pierce-mint class** | CONFIRMED (#169 Phase 0 + #146 inc-0) | ~~P3a-#146~~ ~~Stage-0/M8 coplanar-seam family~~ DONE |
| F0064 | non-2-manifold | wall vert 0.083 off floor plane; minted in Stage-4 mutation window OR inherited via lineage-less chained B (4 hypotheses eliminated, N51 session) | PARTIAL (#146) | P3a-#146 |
| ~~R0051~~ | ~~non-2-manifold~~ | ~~in the #146 Newell-normal class per task~~ **FLIPPED CORRECT 2026-09-07 (evening): never a junction mint — `remove_doubled_membranes` desynced the attribution vector from `mesh.tris` (one slot), the inner-cylinder triangle took the annulus's face, Stage 6 caught the off-plane vertex; lockstep filter + pin** | ~~SUSPECTED~~ CONFIRMED (attr trace) | ~~P3a-#146~~ DONE |
| ~~F0058~~ | **FLIPPED CORRECT 2026-09-13** (§4.3.3 tangent-point Stage-1 mint) — non-2-manifold | probe 2026-07-17: `s4-shell-euler` shell root 106 χ=3 (v107 e314 f210) — Stage-4 shell-level Euler defect. **2026-09-13: same class as C0058** — all FOUR of v30's A-triangles (`[29,1,30] [30,1,31] [1,104,30] [1,30,103]`) fan onto the single lower seam vertex v1 = (0, −0.2, −0.3), so edge (1, 30) carries four triangles; at Stage-4 entry no vertex within 1e-9 of the tangency (0, −0.2, 0), nearest 2.921888e-2 ×2 / 6.325992e-2 ×2 | CONFIRMED (2026-09-13, `YANG_STAR_PROBE`) | ~~P3a-#146~~ **§4.4.1 mesh update (deviation N2) / #169 phase 3** |
| ~~F0060~~ | ~~non-2-manifold~~ | ~~probe 2026-07-17: `s4-shell-euler` shell root 118 χ=3 (v49 e150 f104) — same class as F0058~~ **FLIPPED CORRECT 2026-09-13 (night, latest+2):** a LINE-pinched `A − B` (B's lateral tangent to both of A's caps along a diameter, plus the two lateral point tangencies); the Stage-4-ENTRY edge-pinch split (attribution + winding certificate, spec `yang_tangency_pinch_split.md` §0a–§0c) separates all four contacts and yang emits FOUR closed shells of χ = 2; the χ = 6 that kept the split gated was the assay oracle counting shells as VERTEX-connected components of the welded render (Mäntylä per-sheet copies fused at the tangent points) — `shell_decomposition` now counts EDGE-connected components with per-shell vertices. 2.0 s | CONFIRMED (2026-09-13) | DONE |
| ~~F0085~~ | non-2-manifold | **FLIPPED CORRECT 2026-08-19 (a1adca26); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-17: `s4-halfedge-pairing` edge (5720,5731) fwd=1 rev=0, verts 0.043 apart — the R0038-type unpaired open seam (two-sided conformality) | CONFIRMED (#171 sweep) | P3b-#137 |

### CDT / tessellation failures (8) — mostly chained-input casualties

~~Chained models feed a yang boolean OUTPUT back in as an operand; degenerate
junction verts in that output then poison CDT. Suspected downstream of P3a.~~
**REFRAMED by #171 pass 2 (2026-07-18):** the defective rings are boolean
OUTPUT face boundaries rejected by kernel-v2's render CDT — chaining is not
required (F0045 fails at its FIRST boolean). ~~The mint is the boolean's own
Stage-5/6 output-ring assembly; two signatures: sample-misorder
zigzags/folds and #146 near-dup spikes (see per-row evidence).~~

**RE-REFRAMED 2026-07-29 (`KV2_RING_PROVENANCE` sweep, 70ccf32c) — this was
never ONE bucket.** Two facts reorganize it:

1. **The universal symptom is a near-180° FOLD, not a "zigzag" or a "closure".**
   Every rejected ring in the bucket carries a vertex whose turn angle is
   137–180° against a ring median of 0.00–3.8° (a 50×–4500× outlier). The
   self-intersection is the CONSEQUENCE; the fold is the defect. The three
   pass-2 signatures ("mid-ring zigzag", "closure fold", "fine arc doubling
   back over a coarse return") are the same shape at different ring positions.
   The density framing was a red herring — at the crossing the two segments are
   usually comparable in length (1.0×–10.9×).
2. **There are TWO ring builders, and the bucket splits across them.** Planar
   faces go through `sampled_loop_points` (`tessellate/mod.rs`); curved laterals
   go through `tessellate_developable_patch` (`tessellate/developable.rs`) in an
   unrolled (u,v) cut frame. They share nothing but the CDT call.

| Case | Builder | Ring composition | Runs | Folds | At a seam? |
|---|---|---|---|---|---|
| R0074 | planar | 541 LineSegment, 0 samples | 7 | 113–115 | **yes** |
| R0011 | planar | 380 LineSeg + 12 EllipseArc, 0 samples | 9 | 28 | **yes** |
| F0045 | planar | 8 Arc + 5 LineSeg, 8 samples | 4 | 12, 16 | **yes** (seam+1) |
| R0028 | developable | 25 origin + 121 arc samples | 3 | 0 | **no** (13 away) |
| R0049 | developable | 214 origin, 0 samples | ~97 | 1, 45, 46 | inconclusive |
| ~~R0040~~ | ~~`face 5: holed lateral CDT failed: CDT backend failed to triangulate` (Revolve 3 auto-union)~~ | **FLIPPED CORRECT 2026-09-05 (Slice A seam rule):** PROBED (`YANG_T145_PROBE` + `YANG_T133_PROBE`, offline chart analysis) — NOT the R0044 thin-band class. Face 5 is a bounded cylinder patch (r 33.5; 4 rim arcs per side + 2 generator lines) covering 199.7 of the 210.5-unit circumference; its true seam wedge (10.8, between the two lines) is NARROWER than its rim chord step (15.36), so the "widest gap between boundary vertices" branch-cut scan found every chord gap tied and winning, placed the cut INSIDE the face (v18 at u = 7.7 after its arc's last sample at u = 202.8) and the unrolled polygon crossed itself 6×. Fix: for a non-encircling patch the cut is the middle of the complement wedge read off the outer loop's UNWRAPPED azimuth range (bit-identical to the scan whenever the widest gap IS the wedge); pin `lateral_partial_patch_seam_lands_in_a_wedge_narrower_than_its_rim_chords` (RED under the old rule — as a SILENT-WRONG: the CDT succeeded and a triangle bridged the wedge). R0040 CORRECT end-to-end (1.3 s, all in-line oracles) | CONFIRMED (2026-09-05) | ~~PROBE~~ DONE (Stage-1 seam placement) |

**The three PLANAR cases are one confirmed mechanism** — the output loop joins
two boundary chains whose parameter ranges OVERLAP, so the ring walks the same
stretch forward-back-forward. Crucially **seam does NOT imply fold**, which is
what makes it a mechanism rather than a correlation: R0074's other seam turns a
genuine 86.6°/80.9° corner and is clean, and R0011 has six clean seams including
two ~85° corners. The fix site is yang's Stage-5/6 output-loop assembly.

### The mechanism, NAMED (2026-07-29, `YANG_S5_FOLD_PROBE`)

The "seam-overlap" framing above is the SYMPTOM seen through kernel-v2's twin
ids. Probing yang's own emission (`stage5_topology.rs`, right after `push_loop`)
names the cause: **the fold is already present in the loop Stage 5 emits, and it
sits exactly on the boundary between the vertices Stage 4 MOVED and the vertices
it left in place.** Stage 4 relocates a SUBSET of a boundary chain onto the exact
analytic geometry; the un-relocated remainder stays at its Stage-1/2 mesh
position; where the two stretches meet, the polyline retraces.

| Case | Complete oracle | Folds | Straddle a moved/still boundary | All moved | All still |
|---|---|---|---|---|---|
| F0045 | conic `relocations` (`has_torus=false`) | 4 | **4** | 0 | 0 |
| R0011 | conic `relocations` (`has_torus=false`) | 10 | **10** | 0 | 0 |
| R0074 | positional diff (`collapsed=false`) | 78 | **67** | 11 | **0** |

**81 of 92 folds straddle a moved/un-moved boundary; NONE lie entirely in
un-moved geometry.** That last column is the discriminator — a fold inherited
from an untouched Stage-2/3 boundary cycle would land there, and none do.

**Oracle warning — read before re-probing this class.** The `relocations` vector
returned by `stage4_relocate_and_correct` carries **conic `(vertex, circle-frame
angle t)` retags ONLY**. The torus arm (`stage4_correct.rs`, `vert_torus`,
~line 5674) relocates via `relocate_onto_implicit_pair` and mutates `mesh.verts`
but **never pushes to it** — every push site is upstream at 4793–5552, and torus
edges are degree-4 polylines with no analytic curve and no `t` retag. So on any
torus model `n_relocations=0` means "no conic retags", NOT "nothing moved":
R0074 reports 0 relocations while having **moved 329 of 2731 vertices**. A probe
keyed on `relocations` is BLIND there. Use the positional diff (`S4_MOVED`).
Conversely the positional diff is unavailable when a §4.5.3 collapse renumbers
vertices (F0045 89→88, R0011 853→847), which is why the two oracles are
complementary and each case above is settled by exactly one of them.

Two claims from the first pass are RETRACTED: (a) that R0074 was a different
class (#146 near-dup) — that rested on the blind oracle and is refuted by the
67/78 straddle; (b) that relocated vertices are systematically low-index and
un-relocated high-index — true in F0045/R0011, REVERSED in R0074 (moved 1140s,
still 1050s). The index ordering is incidental.

Open residual: the **11 all-moved folds on R0074** are not explained by partial
relocation — either those vertices were moved to mutually inconsistent targets,
or a second mechanism overlaps. Not blocking; worth its own probe.

### CORRECTION — "partial relocation" is a MISNOMER (2026-07-29, same probe)

Anchoring the fix revealed the framing above is still one step off, and in a way
that changes the VEHICLE. Two measurements:

**1. The un-moved vertices are not relocation candidates at all.** Per-vertex
incidence at every fold: `MOVED` vertices carry `Plane+Torus`, `still` vertices
carry **`Plane` only**. They sit on the planar face's own rim, not on the A∩B
intersection curve. **Stage 4 was RIGHT not to move them.** There is no
enumeration bug, and "relocate the rest" would be actively wrong — it would drag
rim vertices onto a curve they are not on.

**2. The relocation displacement is O(local edge length) and frequently larger.**

| max displacement / shortest incident edge | value |
|---|---|
| median | 0.42 |
| p90 | 6.74 |
| **max** | **101.4×** |
| folds where displacement ≥ shortest incident edge | **25 of 78 (32%)** |

Clinching row: `verts=(126,124,117)`, vertex 126 displaced **7.404e-4** while the
edge joining it to its un-moved neighbour 124 is **5.213e-4** long. Moving an
endpoint further than the edge is long **cannot** preserve local ordering — the
fold is not a tolerance accident, it is arithmetically forced.

**THE ACTUAL DEFECT: Stage 4 relocates intersection-curve vertices by
displacements up to 101× the incident mesh edge length and does not update the
incident mesh.** Yang §4.4.1 requires the mesh to be updated when vertices move;
§4.5.2 requires local refinement of the affected neighbourhood. Neither runs.
The rim edge that used to bracket the chain now crosses it.

**VEHICLE: the §4.4.1/§4.5.2 mesh-updating epic** (#169 / deviation N2; specs
already exist — `specs/yang_n2_stage4_cdt_mesh_updating.md`,
`specs/yang_mesh_updating_epic.md`). This is NOT a new bucket and NOT a
self-contained quick fix; the three cases are customers of the epic that is
already the default kernel priority. The measurement above gives that epic a
concrete **acceptance criterion it did not have: drive
`max_displacement / shortest_incident_edge` below 1 at every relocated
boundary-chain vertex** (equivalently, refine the incident edges until the
relocation fits inside them). `YANG_S5_FOLD_PROBE` measures it directly.

Retracted with this correction: the vehicle row "Stage-4 partial relocation of a
boundary chain" (committed 0a3d56b8) — the relocation SET is correct; what is
missing is the mesh update that must accompany it.

### SCOPED — the epic owns 16 of R0074's 78 folds, not all of them (2026-07-29)

Verifying the anchor before building the machinery split this bucket again. Two of
the previous section's load-bearing statements do not survive direct measurement,
and the third is confirmed with a corrected denominator.

**Probe upgrades** (`stage5_topology.rs`, all still env-gated print-only behind
`YANG_S5_FOLD_PROBE`): incidence is now **operand-qualified** (`A:Plane`,
`B:Torus`); a separate per-vertex oracle records which incident edges are actually
**keys of `intersection_curves`** (the map Stage 4 relocates onto); `S4_MOVED`
carries the displacement **vector**, giving both a tangential/normal split and the
**pre-Stage-4** turn angle and spacing; and the maps are **re-keyed after a
§4.5.3 / KV15b collapse**, without which their columns name the wrong vertices.

**1. The kind-only incidence signature could not support its conclusion.**
`incidence` is built from EVERY patch boundary-cycle edge (`compute_phase_a`), so
an operand's OWN rim — A's plane patch meeting A's torus patch — carries the same
`{Plane, Torus}` kind signature as a cross-input A×B edge, while only the latter
is a relocation candidate (`build_intersection_curves` skips `input0 == input1`).
Operand-qualified, the conclusion **holds for R0074** (77/78 fold apexes are
`A:Plane+B:Torus`, cross-input, 0/78 own-rim) but **fails for F0045**, whose
apexes are 4/4 own-rim — see §"F0045 is a different class" below.

**2. "Straddles a moved/still boundary" does NOT mean Stage 4 minted the fold.**
The 81-of-92 straddle statistic is a correlation; the direct measurement is each
fold's turn angle re-evaluated at the pre-Stage-4 positions. For R0074 (the one
case whose positional oracle is live):

| | folds | median &#124;turn − turn_pre&#124; |
|---|---|---|
| **MINTED** by Stage 4 (turn_pre ≤ 120°) | **16** | **179.84°** |
| **INHERITED** (turn_pre > 120°) | **62** | 1.25° |

The minted folds flip 0.00° → 179.9x°. The inherited 62 were **already folds
before Stage 4 ran** and it barely perturbed them (max 4.12°) — they come from the
Stage-2/3 boundary cycle and are NOT this epic's defect. All 78 have ≥1 moved
vertex, so the straddle test cannot separate them; only the pre/post turn can.
(Valid because a non-collapsing Stage 4 moves positions without changing topology,
so the same cycle adjacency exists before it.)

**3. The acceptance metric is confirmed, with the PRE-relocation spacing as the
denominator.** The previous section's "shortest incident edge" is measured after
the move; what the relocation actually had to respect is how far apart the
vertices were beforehand. That ratio separates the two populations cleanly:

| max displacement / min PRE spacing | MINTED (16) | INHERITED (62) |
|---|---|---|
| median | **3.85** | 0.22 |
| p90 | 14.16 | 0.94 |
| max | **81.35** | 3.55 |
| folds with ratio > 1 | **14 / 16** | 6 / 62 |

So `ratio < 1` is the right criterion — it is violated by 88% of the folds Stage 4
minted and respected by 90% of the ones it inherited. The clinching row is
sharper than the previous section's: pre-spacing **9.101e-6** against a
displacement of **7.404e-4** — a ratio of **81×**, and that pair is the known
near-duplicate. Its fold triple is 3 collinear vertices (turn_pre = 0.00°) all
relocated ~97% NORMAL to their chain; what inverts their order is not the
direction of the move but that its size dwarfs their separation. Two vertices
9.1e-6 apart cannot be independently projected 3e-4 onto the same curve and keep
their order. This is what Yang Fig-11 `merge` exists for (fuse a vertex within
`merge_tol` of a curve point instead of moving both) — the primitive is built and
unit-tested in `stage4_update::stage4_mesh_update`, still unwired.

**Consequence for scope: R0074 will NOT green from mesh-updating alone.** The epic
owns its 16 minted folds; the other 62 route upstream to the Stage-2/3 near-dup
boundary-cycle class (#146). Promise no conversion for this case.

**F0045 is a different class — the Fig-11 q, with a CYLINDER third surface.** Its
4 fold apexes are all own-rim (≥2 surfaces of one operand) and 3 of 4 also span
both operands: `A:Cylinder+A:Plane+B:Cylinder`. That is exactly Fig-11's point q
("an intersection point ON the boundary curve") — the F0083/v80 class. What is
measured is the incidence SIGNATURE (definitional for q); that F0045's q is
MIS-seated is not yet measured, since its collapse blocks the positional oracle.
Confirm it first with the apex's per-surface implicit residual (a static property of
the final position — no pre/post needed; this is what named F0083's defect). The
inc-3 machinery for it already exists (`plan_triple_point_reseats` +
`satisfies_all_surfaces`, gated `YANG_S4_TRIPLE_POINT_ENABLE`) but **skips these
vertices by construction**: it requires the other operand's surface to be a
`Plane` (`stage4_boundary_curve.rs:410`) because its closed form is circle∩plane.
The capability step is a rim-circle ∩ **cylinder** seat — for which
`relocate_onto_implicit_triple` (the ≥3-surface Newton) and the
`satisfies_all_surfaces` certificate both already exist.

**R0011 is a third signature:** 0/10 apexes own-rim, 6/10 `A:Cylinder+B:Plane` on
an `Ellipse` curve, 4/10 `B:Plane`-only with no curve.

**Blocking gap for two of the three cases.** F0045 and R0011 both take a §4.5.3
collapse (89→88, 853→847 verts), so the positional oracle is unavailable and
neither minting nor displacement can be measured for them at all — the probe now
reports `turn_pre=NaN` rather than a number that would silently equal `turn` and
read as "inherited". Making `S4_MOVED` survive a collapse (compose the
`compact_unreferenced_verts` remap) is the enabling increment for both.

⇒ **This bucket is three classes, not one.** Only R0074's 16 minted folds are a
direct §4.4.1/§4.5.2 customer. Do not build one machinery against all three.

### MEASURED — all three cases, collapse-aware oracle (2026-07-29, second pass)

The blocking gap above is closed: `S4_PRE_POS` now stores each vertex's
**pre-Stage-4 position** (not a displacement) and is re-keyed through **all four**
`compact_unreferenced_verts` sites (§4.5.3, KV15b, #194 sub-TAU collapse, N50 f32
weld — `YANG_S5_REMAP` reports each). Storing the position rather than the
displacement is what makes it survive: `pre = post − disp` is only valid if nothing
moves the vertex again, and the last three sites run **even when Stage 4 did not
collapse**.

**First result: R0074's earlier numbers were index-aligned after all** — no remap
site fires on it (`YANG_S5_REMAP` silent), so the 16/62 split stands as committed.
F0045 and R0011 each fire `site=s453` only (88 kept/1 dropped; 847/6 and 993/6).

| case | folds | MINTED | INHERITED | minted ratio >1 | minted apex |
|---|---|---|---|---|---|
| **R0011** | 10 | **10** | 0 | **10/10** (med 7.21, max 16.80) | 6/10 TANGENTIAL |
| R0074 | 78 | 16 | 62 | 14/16 (med 3.85, max 81.35) | 3/16 tangential (13 NORMAL) |
| F0045 | 4 | 1 | 3 | 1/1 (1.86) | 0/1 (NORMAL) |

**The `max_disp / min_pre_spacing < 1` criterion holds up across all three:**
violated by **25 of 27** minted folds (93%) and respected by **58 of 65** inherited
ones (89%). It discriminates rather than correlating.

**R0011 replaces R0074 as the epic's lead case — but NOT as a Fig-11 `merge`
customer.** It is the only case whose folds are 100% Stage-4-minted, so fixing the
mint could actually convert it (R0074 keeps 62 inherited folds regardless). But its
mechanism differs from R0074's: minted-fold displacements are **tangential**-dominant
(e.g. `apex_tan=324.1` vs `apex_nrm=51.3`; `316.0` vs `88.2`) and enormous in
absolute terms — up to **328 units on a ~5000-span model (~7%)**. A vertex sliding
7% of the model ALONG its own curve is not off-curve tessellation error being
corrected; it is the relocation choosing the wrong POINT on the curve. R0074's
minted folds are the opposite (~97% normal, `tan≈1e-5` vs `nrm≈3e-4`) — genuine
off-curve correction whose order breaks only because the move dwarfs a
near-duplicate spacing.

⇒ **Two different sub-mechanisms, one criterion.** Do NOT infer mis-relocation from
the printed `reloc(t=…)` values — a vertex on two curves carries one `t`, and `t`
from different curve frames is not comparable (adjacent verts 38/39 read `t=-0.428`
and `t=+2.182`, which proves nothing on its own). The decisive measurement is the
per-surface implicit residual, taken at BOTH the final and the pre-relocation
position — see the next subsection, which refutes the point-selection reading.

### REFUTED — R0011's relocations are EARNED; it is a §4.5.2 refinement case (2026-07-29)

The point-selection hypothesis above ("moved 7% of the model along its curve ⇒ wrong
root") is **refuted by measurement**. The probe now reports each fold vertex's
implicit residual against every incident surface at the final position AND at the
pre-relocation position (`resid=` / `resid_pre=`). On R0011, for every moved vertex:

| vertex | displacement | max&#124;resid&#124; PRE | max&#124;resid&#124; POST |
|---|---|---|---|
| v34 | 245.5 | **84.68** | 1.8e-12 |
| v38 | 245.2 | **107.5** | 9.1e-13 |
| v25 | 328.1 | **52.21** | 2.8e-14 |
| v24 | 179.9 | **46.82** | 9.1e-13 |
| v18 | 46.08 | **42.96** | 9.1e-13 |
| v74 | 22.21 | **10.31** | 9.1e-13 |

Still vertices have PRE ≡ POST at ~1e-13 throughout (they were already exact and
were correctly left alone). Every moved vertex was genuinely far OFF its surfaces
beforehand and is exactly ON them afterwards — **the destinations are correct and the
moves are earned.** A teleport to a different root of the same constraints would show
a SMALL pre-residual; none does.

So the tangential dominance has a different explanation: at a shallow-angle
intersection the mesh curve is offset from the true SSI curve substantially ALONG the
curve, so the nearest true-curve point lies mostly in the chain direction. That is
near-tangency — **exactly §4.5.2's target**. R0011's minted folds are therefore
genuine **local-refinement** customers: the mesh intersection curve approximates the
true curve so poorly that the per-vertex correction (245) exceeds the chain spacing
(34), and a correction larger than the spacing can reorder the polyline however
exact each individual destination is.

⇒ **Both sub-mechanisms are in scope for the epic, and the ratio criterion unifies
them:**

| case | sub-mechanism | spacing vs correction | fix |
|---|---|---|---|
| R0011 | mesh curve poorly approximates the true curve (near-tangency) | 34 vs 245 | **§4.5.2 local refinement** + re-intersect |
| R0074 | near-DUPLICATE vertices, small but relatively huge correction | 9.1e-6 vs 3e-4 | **Fig-11 `merge`** |

Both are `max_disp / min_pre_spacing > 1`; driving that ratio below 1 is the correct
shared acceptance criterion, and the two fixes are the two ways to do it (shrink the
correction by refining; or remove the sub-spacing pair by merging).

**⚠ The `merge` column above is REFUTED (same day).** Reading the built primitive
(`stage4_update.rs:176-234`): every Fig-11 case KEEPS existing mesh vertices in place
— a boundary-vertex merge snaps the CURVE POINT onto the vertex and holds the vertex
fixed (there is a regression test at `:901` because an earlier version dragged it and
broke area conservation). `merge` never fuses two mesh vertices, so it cannot address
R0074, whose fold is two MESH vertices 9.1e-6 apart each relocated ~3e-4. And the only
near-dup removal pass (#194, TAU_WORK = 1e-12) is seven orders away; widening it is the
barred tolerance tuning. Both cases therefore need the SAME thing — the relocated curve
re-derived as a proper monotone polyline (§4.3.4) with the patch re-triangulated
(§4.4.1) — which is a HYPOTHESIS by elimination, not a measurement. Full reasoning and
the verification it needs first: epic spec §8i.

**⚠ That hypothesis is now REFUTED FOR R0074 (epic spec §8j): it has no analytic curve
to re-sample, by design.** `stage3_ssi.rs:711-718` (KV6d Tier B) deliberately skips
ANY torus edge — "a TORUS intersection edge is degree-4 … Leave it as the
`Curve::LineSegment` fallback; Stage 4 relocates its endpoints via the implicit-pair
Newton" — which is exactly why R0074 reports `n_intersection_curves=0`. Promoting to
`Curve::SurfacePair` does not help: that variant explicitly has "no closed-form
parameterization" (`geom.rs:144`), and ssi-rs's SurfacePair producers are all
quadric-based (`surface_to_quadric` refuses a torus). A monotone re-sampling needs a
parameter to be monotone in. **⇒ R0074 leaves Phase C**; giving it one needs genuine
new capability (curve tracing/marching on the implicit plane∩torus pair), adjacent to
the KV6d torus scope, not a wiring of existing parts. **R0011 is the only viable
Phase-C target** — it carries real analytic `Ellipse` curves (28/45), which do have a
closed-form parameterization, and it is the only case whose folds are 100 %
Stage-4-minted. **⚠ Superseded: the re-sample was RUN on R0011 and is a NO-OP — see
below.**

### RUN + CORRECTED — re-sample is a no-op on R0011, and the own-rim counts were a probe artifact (2026-07-29)

**The monotone re-sample was tried on R0011 and does nothing.** `YANG_S5_CHAIN` walks
each loop's maximal runs of consecutive edges sharing a bit-identical ellipse and reports
every vertex's exact `ellipse_param` in traversal order (unwrapped across the atan2 seam
first). **All 31 ellipse chains are MONOTONE** (31/31, run lengths 2–7), so re-sampling
at the same vertex count reproduces the existing order and cannot clear a fold. It could
not have anyway: **not one R0011 fold has both incident edges on an ellipse** — the 10
split Line→Ellipse ×4, Ellipse→Line ×2, Line→Line ×4, so every apex is a chain JUNCTION,
never a chain interior. The §4.3.4 hypothesis is refuted for both cases; Phase C has no
grounded lead case left here. Full detail: epic spec §8k.

**CORRECTION to the own-rim rows above — the error was in my own probe.** Increment 1
stored per-vertex incidence as `BTreeSet<String>` keyed on the operand-qualified LABEL,
collapsing two DISTINCT surfaces that share a label (a vertex on two different
`A:Plane`s) into one entry. Increment 2 changed it to `Vec<(String, Surface)>`. Same
fold, same vertices: `inc=[B:Plane | B:Plane | A:Cylinder+B:Plane]` became
`inc=[B:Plane+B:Plane+B:Plane | B:Plane+B:Plane+B:Plane | A:Cylinder+B:Plane+B:Plane]`.

| case | apex own-rim | apex is Fig-11 q | previously published |
|---|---|---|---|
| R0074 | **67/78** | **66/78** (`A:Plane+A:Plane+B:Torus`) | "0/78" ✗ |
| R0011 | **10/10** | **6/10** (`A:Cylinder+B:Plane+B:Plane`) | "0/10" ✗ |
| F0045 | 4/4 | 3/4 | 4/4 ✓ |

**This UNIFIES the bucket** rather than splitting it in three: all three cases are
dominated by Fig-11 **q** points (on one operand's own rim AND the other operand's
surface) — the F0083/v80 class — consistent with every fold sitting at a
cross-chain/own-rim junction.

**Next measurement, sharply defined.** §8h already showed these q vertices satisfy all
their surfaces to ~1e-13, so a triple-point reseat is a no-op on them. What is NOT
established is whether each sits at the **nearest** valid root: `A:Cylinder ∩
(B:Plane₁ ∩ B:Plane₂)` has up to 2 roots and a vertex can be exactly on all three
surfaces at the WRONG one. Solve both roots in closed form and compare distances to the
pre-relocation position — the same test `circle_plane_nearest_root`
(`stage4_boundary_curve.rs:290`) already encodes for inc-3's geometry.

**METRIC CAVEAT — this inflates every fold count in this section.** `turn > 120°` is a
proxy for "self-intersecting ring", not the thing itself, and conflates legitimate sharp
corners with genuine retraces. R0074's turns are bimodal: 63 in a 120–146° cluster, 15
at ≥153°, 11 at ≥177°. And kernel-v2's ring probe found **ONE** proper self-crossing in
R0011's 392-point ring, not 10. Future increments should be scored against the ring
self-crossing count (`KV2_RING_PROVENANCE`), with turn angle used only to localize.

Recorded for whoever lifts the torus boundary: a second, redundant skip fires first.
The selection-tolerance ladder (`stage3_ssi.rs:559-593`) has arms for Cylinder, Sphere
and Cone but **none for Torus**, so `tol` falls through to `TAU_WORK = 1e-12` and the
on-both gate (`:615`) rejects every torus edge before the deliberate skip is reached.
Measured (`YANG_V_PROBE=125,123,126`): `tol=1.000e-12` against `d_s=(0.000e0,
3.472e-4)` — exactly on the plane, and off the torus by its Stage-1 chord error, which
the ladder is meant to admit. Those distances match this bucket's pre-residuals to
every digit, cross-validating both probes. Harmless today (the torus arm would skip
anyway) but it must be fixed BEFORE any torus curve is implemented, and the probe's
"on-both gate SKIP" line misattributes the cause for these edges.

**The earned-relocation result is UNIFORM across all three cases** — every moved
vertex in R0074 (37 sampled across its 16 minted folds) and F0045's single minted
vertex show the same shape: pre-residual comparable to the displacement, post-residual
at f64 noise (R0074 e.g. v125 disp 3.005e-4 / pre 2.883e-4 / post 4.2e-17; F0045 v68
disp 2.382e-2 / pre 1.027e-2 / post 0.0). **So there is no mis-relocation anywhere in
this bucket**: Stage 4's per-vertex destinations are all correct, and the entire
defect is the absent mesh update. This is what a0182010's original instinct claimed;
it is now measured rather than inferred, and the two intervening hypotheses
(partial-relocation set, then wrong-root selection) are both retired.

**The two DEVELOPABLE cases are NOT this class** and must not be folded into its
spec (R0028: fold at the ring CLOSURE, 13 from any seam; R0049: ~97 runs makes
the seam test vacuous). **And R0004, which the error-string grouping pulled into
this bucket, cannot convert from a ring fix at all** — its op1
`RevolveAxisIntersectsProfile` scope failure is independent and survives.

**Conversion target for the planar fix: 3 cases (R0074, R0011, F0045)** — not
the 4–6 this section previously implied.

Two dead ends, closed by measurement (do not re-walk them):
- **The SAMPLER is exonerated for the planar trio.** R0074 and R0011 carry ZERO
  interior samples, so `arc_interior_samples`' twin-reversal logic cannot be
  involved; kernel-v2 faithfully walks a loop that already folds.
- **`brep.rs` `clean_spike_loop` is the wrong fix site.** It requires
  LineSegment × LineSegment and collinearity to `1e-9` relative (5.7e-8°),
  which R0074's 179.90° fold misses by ~1.7e6× and F0045's 167.3° by ~2.2e8×.
  Widening that band would merge the fold away and leave the duplicated chain
  stretch underneath — the R0091 silent-wrong trap. **Structural fix only.**

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~F0045~~ | ring rejected by CDT (FaceId 9) | **FLIPPED CORRECT 2026-08-19 (f2842a9b); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-18 (`KV2_RING_REJECT_PROBE` + polygon analysis): 21-pt ring with ONE proper self-crossing (segs 10-11 × 12-13) — a fine-sampled arc that doubles back over itself via a coarse return chain (two different samplings of overlapping curve sections in one ring). **NOT chained-input**: F0045 is two primitive extrudes (parallel cyl boss+boss, gen.rs F0041-45) and this is the FIRST boolean — the defective ring is minted by THIS boolean's own Stage-5/6 output emission, then rejected by kernel-v2 render CDT (loud, correct). **CONFIRMED SEAM-OVERLAP 2026-07-29 (`KV2_RING_PROVENANCE`, 70ccf32c):** PLANAR builder (`sampled_loop_points`), 13 half-edges (8 Arc + 5 LineSegment, 8 interior samples), 4 adjacency runs. Folds at idx 12 (167.3°) and 16 (165.3°), each exactly seam+1; control seam idx 8 turns 4.2° and is clean. The "coarse return chain" framing was directionally right but named the wrong quantity — the crossing segments are only 4.7x apart in length; the defect is chain-range OVERLAP at the seam, not sampling density | CONFIRMED (#171 pass 2; mechanism 2026-07-29 — 4/4 folds straddle a relocated/non-relocated boundary) | **Stage-4 partial relocation of a boundary chain** (with R0074, R0011) |
| ~~R0011~~ | ring rejected by CDT (FaceId 407) | **FLIPPED CORRECT 2026-09-03 (eaf6aa51); reconciled 2026-09-04 from the committed results.json history** ~~probe 2026-07-18: 398-pt ring at scale ~2900 with 3 LOCAL zigzag crossings (each within a 4-index window: 23-27, 28-32, 390-394) — the #145 sample-misorder signature surviving in an output ring~~ **IMPROVED + RE-DIAGNOSED 2026-07-29 (`KV2_RING_PROVENANCE`, 70ccf32c):** the ring is now 392 pts with **ONE** crossing (26×28), down from 398/3 — something upstream between 07-18 and 07-29 removed two of them. PLANAR builder, 392 half-edges (380 LineSegment + 12 EllipseArc), **ZERO interior samples** ⇒ the sampler is exonerated; kernel-v2 walks a loop that already folds. 9 adjacency runs; fold at idx 28 (176.8°), seam+1. **Strongest control in the bucket:** six seams do NOT fold, including two genuine corners at 83.7° and 85.5°. "Sample-misorder" is the wrong name — ring order is monotone; two chain RANGES overlap | CONFIRMED (#171 pass 2; mechanism 2026-07-29 — 10/10 folds straddle a relocated/non-relocated boundary) | **Stage-4 partial relocation of a boundary chain** (with R0074, F0045) |
| ~~R0016~~ | ~~ring rejected by CDT (FaceId 1885)~~ | probe 2026-07-18: 646-pt micro-scale ring (r≈0.03) with **15 periodic near-dup pairs** at (i, i+2) ~1.1e-4 apart (spike/needle pattern repeating with period ~310) + 1 crossing — the #146 near-duplicate junction-vert mint materialized in an output ring | CONFIRMED (#171 pass 2) | P3a-#146 (near-dup junction mint) | **FLIPPED CORRECT 2026-08-19 (§5c.13 degeneracy identity):** its later "reassembled output would be non-2-manifold" wall was the §4.4.1(a) unzip flipping healthy sub-1e-12-area gear-tooth slivers under the absolute floor; post-fix zero unzip actions, all oracles incl. the in-line composition oracle pass |
| ~~R0028~~ | ring rejected by CDT (FaceId 32) | **FLIPPED CORRECT 2026-08-24 (8461e823); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-18: 146-pt ring, 2 crossings at the ring CLOSURE (segs 1×142, 4×138) — the chain tail folds back over the start (overlapping closure, not a mid-ring zigzag). **SPLIT OFF THE SEAM CLASS 2026-07-29 (`KV2_RING_PROVENANCE`, 70ccf32c):** FaceId 32 is **NOT planar** — it never calls `sampled_loop_points`; it is a **developable** patch (`tessellate_developable_patch`, unrolled (u,v) cut frame). Ring = 25 origin nodes + **121 arc-sample nodes**; only 3 adjacency runs (seams at 13, 71) and the single fold is at **idx 0 — the ring closure, 13 indices from any seam**. This is NOT the planar seam-overlap mechanism and must not be folded into its spec. Undiagnosed; the unroll cut at u≈0 is the obvious first suspect (idx 0 sits at x=4.3e-19) | PARTIAL (site + builder confirmed 2026-07-29; mint unknown) | **developable-patch ring (own row)** — was P3-junction S5/S6. **inc-3b 2026-08-22: R0028's Stage-4 OffCurve v64 wall is REPAIRED always-on (§4.5.1 torus arm, pair-Newton certificate 1e-18 + hull); the case now reaches THIS family's wall directly — VertexOffSurface FaceId 32 (same face as the recorded ring; gate differs — vertex-level anchor = next investigation)** **2026-08-24 (§4.5.1 inc-4 + §4.5.3 pair arm): the VertexOffSurface was the REPAIR'S OWN MINT — v64 is a torus∩plane∩cylinder q-point and the pair-Newton solved 2 of its 3 surfaces (spec `yang_451_optimize_across_boundaries.md` §14). inc-4 (always-on) repairs v64 onto all three via the triple Newton; the case then reaches the REAL fold: the torus-side ring's closure crosses because the torus-block pair-Newton relocated v66/v67 PAST the junction (entry cap −3.6e-5 → final +2.0e-4) — which RETRACTS this row's 'Stage 4 relocated NOTHING' exclusion (`n_relocations` is blind to torus-block moves, the 08-04 caveat materialized). The §4.5.3 pair-chain reversal sweep (spec `yang_453_pair_chain_reversal.md`, gated `YANG_453_PAIR`) collapses the two overshooters and R0028 goes SUPPORTED_CORRECT — all oracles pass.** |
| ~~R0017~~ | KV9-F2 folded patch triangulation | **FLIPPED CORRECT 2026-08-27 (3252c787); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-17: error class CHANGED — kernel-v2 `TessellationFailed` FaceId(14) "patch triangulation folded (inverted triangle)" (unrolled ear-clip fold), not the old holed-lateral CDT | CONFIRMED (#171 sweep) | kernel-v2 KV9-F2 **2026-08-24b: probed — F2b, NOT the deep-chord class: all three fold nodes ON-surface (dev ≤ 3e-12), dot=−0.998, r_unroll=4073 — a 2D-winding vs 3D-orientation disagreement (suspect development overlap / seam-copy connection); needs its own anchor, excluded from `yang_434_output_chord_refinement.md`** |
| ~~R0085~~ | **FLIPPED CORRECT 2026-09-22 (late night): M1c + Stage-5 chain decimation + euler_target 2 → 0 (Mayer–Vietoris adjudication) — see that section.** ~~op1: ring rejected by CDT (FaceId 566); op2: LRR v5~~ ~~op 2 `RelocationCrossedCarrierVertex` v386~~ ~~op 3 Stage-0 intra-solid pair (227, 476)~~ **2026-09-18 (later): op 3 intra-solid pair CLEARED by plane fidelity (assembler stores the stated normal; extrude caps exact); live: op 3 kernel-v2 `TessellationFailed FaceId(1761)` sub-resolution cone triangle at a near-tangential torus × cone crossing (pair-curve samples bunched to 1e-6 … 2e-5; P10 gate `render_subresolution_triangle`). Owner: pair-curve sampler near-tangency + conformal cross-face boundary refinement (3 torus × cone T-junction sites, oracle-healed).** **op 2 CONVERTED 2026-09-18 (Yang §4.5.2, ladder rung named by the STOP's under-resolution certificate: d_ε/32; spec `yang_452_local_refinement.md` §8). Live: op 3 (`Revolve 3`) Stage-0 `CoplanarFacesUnsupported` INTRA-SOLID A faces (227, 476) — the op-2 output emitted one gear flank as two faces whose planes differ at 1e-12; graded UNSUPPORTED(coplanar-boolean). Owner: Stage-6 output-face plane fidelity (carry the INPUT's exact plane), NOT M8 and NOT the F0064/F0072 N17 deferral** | probe 2026-07-18: TWO independent failures. **op1** (Revolve 2 union): 42-pt ring, 3 fold crossings (0×33, 6×32, 33×41) — output-ring fold, same family as R0028. **op2** (Revolve 3 union): ~~`YANG_LRR_SITE site=lineseg_combo` edge (5,550) — the missing cone-generator LineSegment closed form~~ **op2's lineseg layer RESOLVED 2026-07-28 (cone-generator arm)**; the case stays ERROR on op1 regardless, and op2 now STOPs one layer deeper: `YANG_V_PROBE` v5 = `line=true + torus=true + endpoint=true` → the TORUS block's `endpoint_set` guard (`stage4_correct.rs`, "a torus-edge endpoint that is also a CONIC endpoint mixes the implicit-pair and closed-form relocations — out of v1 scope"). A torus × cone-generator junction: the R0044 endpoint-mix class with a line instead of a conic | CONFIRMED (2026-07-28 probe) | op1: P3-junction (output ring); op2: P3-junction (R0044 endpoint-mix, torus×line) |
| ~~R0100~~ | ~~KV9-F2 folded patch triangulation~~ ~~kernel-v2 face-15 CDT ring reject~~ **CONVERTED 2026-09-21 (late): §4.3.3 Case-IV LOOP-level rule-out at Stage 4 (`PhantomIntersectionLoop`) + §4.5.2 ladder d_ε/16 — spec `yang_433_case_iv_corner_phantom.md` §8, section above** | probe 2026-07-17: error class CHANGED — kernel-v2 `TessellationFailed` FaceId(15) folded ear-clip, same class as R0017; **2026-08-27: ANCHORED as a Case-IV corner phantom (prism corner buried 2.12 under face-15's cone, mesh sag 2.29)** | CONFIRMED | §4.3.3 rule-out + §4.5.2 |
| ~~F0067~~ | converted-input CDT failed (face 272) | **FLIPPED CORRECT 2026-08-14 (17f83c21); reconciled 2026-09-04 from the committed results.json history** M8 opposite-rim projection class (#142/#143/#144) | CONFIRMED (task #144) | M8 |

### Stage-3 SSI (2)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~C0043~~ | ~~AmbiguousCurve {1, 0} edge (23,93)~~ **CONVERTED 2026-09-21 (§4.3.3 generator arm on the Stage-0 path: STANDING rim samples + touching-disc containment; spec `yang_433_tangent_point_mesh_update.md` §12; section above)** | probe 2026-07-18 (`YANG_S3_AMBIG_PROBE`): the two surfaces are **internally tangent cylinders BY DESIGN** (r=1.0 at origin, r=0.4 at x=0.6; axis distance 0.6 = 1.0−0.4; gen_complexity.rs: "the degenerate tangency is the test", union == operand A by design). The single candidate IS the exact tangent generator Line{[1,0,0], ẑ}; the mesh intersection chords sit 4.5e-2 off it (= tol, the near-parallel-surface amplification at tangency) so matched=0 — a correct loud STOP on 1D line-contact tangency. Same contact-degeneracy family as C0107–C0110 | CONFIRMED (#171 pass 2) | degenerate-tangency SSI vocabulary (C0109 family) or scope sign-off |
| ~~C0056~~ | ~~AmbiguousCurve {1, 0} edge (37,70)~~ **CONVERTED 2026-09-17 (§4.3.3 generator arm + M3d slit + spur facet fraction + per-fan χ; section above)** | probe 2026-07-18: same signature, also BY DESIGN — internal lateral tangency cut (r=1.0 origin × r=0.5 at x=0.5, axis distance 0.5 = 1.0−0.5; "wall thins to zero at the tangent line"); candidate = Line{[1,0,0], ẑ}, chords 4.9e-2 off. Output would be zero-thickness at the tangent line (C0114/C0115 kin) | CONFIRMED (#171 pass 2) | degenerate-tangency SSI vocabulary or scope sign-off |

### NonPlanarFace (3)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~F0069~~ | NonPlanarFace FaceId(6227) | **FLIPPED CORRECT 2026-07-22 (4a5f13a2); reconciled 2026-09-04 from the committed results.json history** off-plane planar-face emission 3e-8 @ 2m | CONFIRMED (task #153) | #153 |
| ~~F0072~~ | ~~NonPlanarFace FaceId(10329)~~ **CONVERTED 2026-09-22 (night): amendment 22 (spec `m8_stage0_multiclass_cavity_arm.md` §20) — the slid crossing mint's exact position on its host line; see that section** | same class (also the known assay-timeout artifact case) | CONFIRMED (#153) | #153 |
| ~~R0081~~ | ~~NonPlanarFace FaceId(666)~~ ~~non-2-manifold (reassembly)~~ **FLIPPED CORRECT 2026-09-12 (night, latest): Stage-0 cluster-band corner weld + provenance split identity (spec `m8_shared_boundary_identity.md` §2d); χ = −4 is the true genus 3, authored target corrected — see the section above** | ~~likely same class~~ **RE-DIAGNOSED 2026-07-28 (cone-generator arm): the #153 vehicle was wrong.** R0081's live failure was a Stage-4 LRR at v590, and `YANG_LRR_SITE site=lineseg_combo` edge (590,592) shows **Plane(A) × Cone(B, half-angle 0.954 rad ≈ 54.7°)** — the R0008 class, a THIRD case this bucket never identified (it was never probed; the row was `SUSPECTED` by proximity). With the arm wired, that layer is gone and R0081 STOPs at Stage-6 `reassembled output would be non-2-manifold` | CONFIRMED (2026-07-28 probe) | P3a-#146 (reassembly non-2-manifold) |

### Misc structural (5)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| C0046 | NonManifoldVertex(17) | probe 2026-07-18: **0D corner contact BY DESIGN** (gen_complexity.rs: two boxes sharing exactly one vertex, "legitimately non-manifold, loud rejection acceptable"); kernel-v2 `validate.rs` vertex-fan check rejects the union output — the DESIRED posture, same as C0107/C0108 | CONFIRMED (#171 pass 2, by construction) | none (scope boundary; sign-off candidate) |
| ~~C0048~~ | azimuth-merge rims mismatched (66 vs 69) | **FLIPPED CORRECT 2026-07-31 (2d88ef4a); reconciled 2026-09-04 from the committed results.json history** M8 rim-crossing/uniform-sample merge (#143 landed; residual = #144 snap-rounding) | CONFIRMED (#144) | M8 |
| ~~C0075~~ | ~~InvalidBooleanOutput (undirected edge ≠ 2 directed)~~ **CONVERTED 2026-08-19** | ~~probe 2026-07-18: two overlapping 12-tooth gear extrudes, union, BY CONSTRUCTION — the known non-convex gear-profile capability tail~~ **The real wall was the Stage-0 split collector's exact-collinearity test dropping rounding-perturbed boundary subdivisions (4 splits on this case) → T-junctions → the unpaired-edge reject. With the identity fix the union completes and measures χ=−2 — the two interleaved gears enclose TWO through-pockets (genus 2; independently derived); the authored `euler_target: 2` was the wrong one and is corrected + pinned.** | CONVERTED | SUPPORTED_CORRECT |
| ~~R0019~~ **CONVERTED 2026-09-22 (night): the §4.5.3 sweep's population gains the typed `SurfacePair` edge — row above** | ~~input B-Rep not 2-manifold~~ ~~kernel-v2 `TessellationFailed` FaceId(649) ring rejected by CDT (317.9 s)~~ ~~input B-Rep not 2-manifold (I6 backstop on a NEEDLE pleat, 164 s — re-walled between 2026-09-07 and 2026-09-12)~~ kernel-v2 `TessellationFailed` FaceId(651) ring rejected by CDT (348 s; 2026-09-12 night, I6.6 generalized to the f64-area form — spec `yang_146_collapsed_wedge_dedup.md` §7.1) | ~~probe 2026-07-17 … 2-vertex/3-face revolve-primitive B-Rep the yang input gate cannot accept (KV6-class)~~ **RE-DIAGNOSED 2026-09-07 (night): the live `input B-Rep is not 2-manifold` text was the I6 `NonManifoldInput` backstop on a rounding pleat (the R0049 class); cleared by I6.6, now a developable/planar ring-reject one crate later (R0100 kin)** | ~~CONFIRMED~~ ~~PROBE (next wall unprobed)~~ CONFIRMED (2026-09-12 night, `KV2_RING_REJECT_PROBE` + `YANG_S5_FOLD_PROBE` + `YANG_S6_LOOP_SIMPLICITY`): the rejected ring is A's cylinder LATERAL in its unrolled chart (750 vertices, 4 crossings, micro-spikes 7e-7…1e-5 with 175–180° turns); the folds are Stage-4 relocations of Line×Ellipse / Hyperbola×Line junction vertices on `A:Cylinder+B:Cone` / `A:Plane+B:Cone` moved 2e-5 … 1.3e-3 across pre-edges of 1.9e-7 … 2e-6 (natural pass: A cap loop `MINTED_BY_S4`, disp/min_seg 6459; refine pass: the cap is simple, the lateral keeps folds k=343/k=380) — the I7 OFF-CURVE GROSS class (displacement ≫ 10 × the local edge), §4.5.2's trigger, R0085/R0011 kin | ~~KV6/scope~~ ~~CDT ring-reject family~~ §4.4.1/§4.5.2 relocation-overrun epic (I7 GROSS half) |
| ~~R0053~~ | patch flood-fill LabelMismatch {seed 2, tri 3890} | **FLIPPED CORRECT 2026-09-03 (edd1bb57); reconciled 2026-09-04 from the committed results.json history** probe 2026-07-18 (new `CHERCHI_PATCH_PROBE`): the flood from a seed labeled `[InputId(0)]` reaches tri 3890 labeled `[InputId(1)]` after 956 triangles — **genuinely DISJOINT single labels** (not the L2a compatible coplanar-sheet case). An A-only region floods into a B-only region across 2-incident MANIFOLD edges ⇒ the A×B intersection curve is missing/unsplit there — a Stage-2 arrangement incidence gap (revolve×revolve op, kin to R0050's empty-partner signature) | CONFIRMED (#171 pass 2) | Stage-2/3 arrangement incidence (near-coincident revolve surfaces, R0050 kin) **2026-08-19: DRIFTED long before this date** — the live wall was the pure surface-pair pair-Newton at `:6097` (cyl×cone, ratio −2.6 cone overshoot) → FIXED with R0032/R0044. NOW: Stage-6 `reassembled output would be non-2-manifold` (unprobed) |

### Capability / scope (4)

| Case | Loud error | Root cause | Confidence | Vehicle |
|---|---|---|---|---|
| ~~R0007~~ | NotSupported: coplanar input pair | **EXPECTED_ERROR since 2026-09-03 (52a5401a, the exact-membership oracle's body model): the document's first op is a cut with no body to cut — an authored expected rebuild error, graded by its meta; reconciled 2026-09-04** Stage-0 M8 residue | CONFIRMED (#130) | M8 |
| ~~R0071~~ | NotSupported: coplanar input pair | **FLIPPED CORRECT 2026-07-22 (4a5f13a2); reconciled 2026-09-04 from the committed results.json history** Stage-0 M8 residue | CONFIRMED (#130) | M8 |
| ~~C0063~~ | NotSupported: curved partial-patch cone operand | **FLIPPED CORRECT 2026-09-04 (84068638); reconciled 2026-09-04 from the committed results.json history** curved-profile capability tail | CONFIRMED (scope) | KV6/scope |
| ~~R0004~~ | RevolveAxisIntersectsProfile **+ a second, independent ring-reject (FaceId 514)** | **RE-AUTHORED → SUPPORTED_CORRECT 2026-09-04 (code review): op-1's generated 0.287 × 0.924 rectangle CROSSED its axis by 0.032 (the generator offset the axis by `1.5·w` against a rectangle whose `h/2` exceeded it) — an authored-invalid document; the generator now offsets by `1.5·bounding radius` (`generated_revolve_axes_clear_their_profiles`), R0004's axis moved to that rule, and the 3-op chain passes end-to-end (275C)** self-intersecting revolve — capability boundary. **AMENDED 2026-07-29: R0004 is a TWO-FAILURE case** (like R0085). op1 still fails `RevolveAxisIntersectsProfile` — the scope boundary this row always named, unchanged. A *second* engine error is a `boolean_subtract` ring-reject whose ring carries the same fold signature (1 crossing 244×246, folds at v245/v246 = 136.2°/180.0°, plus a near-dup pair at (249,251) 9.6e-5 apart). **Consequence: R0004 cannot convert from any ring fix** — the revolve scope failure survives it. Do not count it in the ring bucket's conversion target | CONFIRMED (scope; second failure measured 2026-07-29) | KV6/scope (ring half is downstream noise) |

## Group-7 additions (task #176, 2026-07-17 — designed cases, root cause known by construction)

The junction-scenario corpus expansion (spec
`specs/assay_junction_scenario_corpus.md`, C0102–C0117, corpus 295→311) adds
7 non-CORRECT cases. Unlike the legacy tail these are self-triaged: each was
authored to exercise a named mechanism, so they enter CONFIRMED, not PROBE.

| Case | Category | Root cause (by construction + first-run evidence) | Vehicle |
|---|---|---|---|
| ~~C0105~~ | ~~SUPPORTED_WRONG~~ ~~ERROR (loud STOP, 2026-07-17)~~ **FLIPPED CORRECT 2026-08-25 (c02aeb33); reconciled 2026-09-04** | cone∩plane∩plane notch corners → WAS a silent non-watertight, self-intersecting shell; the #173/N6 render-level gate now rejects the subtract (`SelfIntersectingBooleanOutput`, 76 penetrations). #177 residual = the watertightness half (how 51 unpaired edges evaded a gate) + the eventual P3-junction fix | **#177 residual**, then P3-junction |
| C0107 | ERROR (loud ✓) | point-tangent sphere⊕cyl union — 0D curved contact, typed non-2-manifold reject is the DESIRED posture | none (scope boundary; sign-off candidate) |
| C0108 | ERROR (loud ✓) | externally tangent spheres — same 0D-contact reject | none (scope boundary; sign-off candidate) |
| C0109 | ERROR (loud ✓) | internal point-tangent sphere cavity — Stage-3 AmbiguousCurve{0,0}: no curve vocabulary for the degenerate sphere×sphere tangency | P2-M5-adjacent (degenerate SSI vocabulary) |
| C0111 | ~~SUPPORTED_WRONG~~ **ERROR (loud STOP, 2026-07-17)** | 1e-8 m wall (below MIN_FEATURE_SIZE) WAS silently dissolved (χ 0→2); the #178/N57 Stage-0 sub-resolution coplanar-gap STOP now rejects the subtract (`SubResolutionCoplanarGap`, gap=1e-8, spec `yang_178_subres_coplanar_gap_stop.md`). Terminal: out-of-contract input, loud by design | **#178 DONE** |
| C0113 | ~~SUPPORTED_WRONG~~ **ERROR (loud STOP, 2026-07-17)** | wall at exactly TAU_MODEL WAS silently dissolved — the R0091 hazard rung; the #178/N57 STOP now rejects it (`SubResolutionCoplanarGap`, gap=1e-7). Terminal: loud by design | **#178 DONE** |
| ~~C0116~~ | ~~SUPPORTED_WRONG~~ ~~ERROR~~ **SUPPORTED_CORRECT (2026-07-17)** | 0.01-deep cyl×cyl graze: WAS watertight/χ/volume-passing with a self-intersecting shell, then a loud #173/N6 render-gate STOP. ROOT-FIXED by the #172 Case-III graze guard (spec `yang_172_case_iii_graze_guard.md`): boolean-entry rim-N boost (derived N=29) makes the chord meshes sample the wedge; the shipped SurfacePair Stage-3/4 machinery refines it — all oracles green incl. the render selfx gate | **#172 DONE** |
| C0118 | ERROR **by design** (new case, 2026-07-17) | 1e-8-deep cyl×cyl micro-graze — the #172 guard's STOP arm: genuine intersection above authoring noise but below the rim-N-cap observability floor; typed `SubSagittaGrazeIntersection`. Terminal: loud by design (the silent failure is unfused two-lump emission below even the render gate's sagitta) | **#172 DONE** (designed STOP) |

The 4 SUPPORTED_WRONG entries change the corpus summary from 240C/0W to a
baseline that shows WRONG > 0 **by exposure, not regression** — the 295
pre-existing cases are byte-identical. The 0-WRONG ratchet (#174) applies to
the pre-existing set immediately and to the whole corpus once #177/#178/#173
convert these to loud STOPs (the ratchet may then never regress).

**2026-07-17 UPDATE: all four are now loud.** #173 converted C0105/C0116;
#178 (spec `yang_178_subres_coplanar_gap_stop.md`, deviation N57) converted
C0111/C0113. **C0116 subsequently ROOT-FIXED to SUPPORTED_CORRECT by the
#172 Case-III graze guard (same day).** Committed baseline
**250C / 0 WRONG / 55E / 3T on the 312-case corpus** (after #172 increment
2: C0116 ERROR→CORRECT, new designed-ERROR C0118; F0072/F0085/F0090 are
120s-budget-borderline TIMEOUT artifacts — F0090 solo-verifies
SUPPORTED_CORRECT at 115.6s, ~0.1% above its 115.4s pre-guard solo; both
states loud. Prior rungs: 250C/57E on 311 after the torus×torus lift;
249C/58E before it). The #174 ratchet may now bind corpus-wide. #178 follow-up scenarios
recorded in N57: coincident-CYLINDER sub-resolution radius gap (needs a
corpus case FIRST, coverage directive) and tilt-only sub-resolution wedges.

## Probe sweep 2026-07-17 (#171, first pass over the queue)

All 33 queue cases replayed with `YANG_LRR_PROBE` / `NONMANIFOLD_SITE_PROBE`
/ `YANG_S6_NONPLANAR_PROBE` / `YANG_COPLANAR_PROBE` (release, 180 s caps;
logs archived in the session scratchpad). 12 rows upgraded to CONFIRMED
above. Findings that shape the remaining queue:

- **`split_max_passes` is a 4-case class** (R0009, R0047, R0063, R0091) —
  every u32::MAX LRR in the queue shares the chord-split budget-exhaustion
  site. One mechanism, one future fix vehicle (the §4.5.2 guarded
  refinement shell).
- **The #169 "fails downstream" bucket resolves into named sites**:
  s4-shell-euler (F0058/F0060), s4-halfedge-pairing open seam (F0085,
  R0038-type), s6-planar-loop-nonplanar (R0049 = F0064 class),
  s6-curved-degenerate-loop (C0058).
- **Two error classes silently drifted since their rows were written**:
  R0017/R0100 now fail as kernel-v2 KV9-F2 folded ear-clip (not holed
  lateral CDT); R0019's non-2-manifold INPUT is the first boolean's
  revolve-primitive operand (2v/3f), refuting the chained-defect theory.
- **Still PROBE after the sweep** (no deeper probe light; each needs a
  targeted per-case dig, not another sweep): the identified-vertex LRR
  regions (C0067 v128, R0008 v42, R0020 v44, R0025 v1760, R0032 v32,
  R0035 v194, R0050 v58, R0077 v3, R0085-op2 v5; all with §4.5.1
  `n_over=0` — interior-bounded recovery inapplicable), the
  OffCurve trio (R0015/R0026/R0070), the CDT ring-rejects
  (F0045/R0011/R0016/R0028/R0085-op1 — need a kernel-v2 ring-geometry
  probe), Stage-3 AmbiguousCurve{1,0} (C0043/C0056 — need a candidate/
  match probe), C0046, C0075, R0053.
- All coplanar cross pairs in the queue cases are femto-class
  (max 1.1e-13, `subres=false`) — live confirmation of the #178/N57 line.

## Probe sweep 2026-07-18 (#171, pass 2 — targeted per-case digs; QUEUE EMPTY)

All 14 remaining PROBE rows upgraded to CONFIRMED (rows above carry the
evidence). New dev-only instrumentation shipped for the digs (all env-gated
print-only, production byte-identical): `YANG_LRR_SITE` tags at every
specific-vertex `Stage4RegionInvalid` STOP (classification combos in
`stage4_correct.rs` + relocate-math guards in `stage4_relocate.rs`),
`YANG_TORUS_STOP` tags at the torus-block pre-relocation STOPs
(pair/triple Newton `None`, partner-count arm), and `CHERCHI_PATCH_PROBE`
(labels at the flood-fill `LabelMismatch`). Key discoveries that reshape the
buckets:

- **The "identified-vertex LRR" group is NOT one class — it is five**:
  (a) ~~surface-pair endpoint-mix (R0020, R0035, R0070-op2 — all `conic +
  surface_pair + endpoint`, the exact R0044 class; now a **4-case bucket**)~~
  **CLOSED 2026-07-28.** Every vertex in the bucket had EXACTLY 3 incident
  surfaces — the plain triple point the increment-5 block already resolves.
  The bucket existed because that block's candidate set enumerated the six
  *conic* maps and not `vert_surface_pair`, so an ellipse × surface-pair
  junction scored `n_maps == 1` and fell through to the "out of v1 scope"
  guard. Same shape as class (d): **the capability existed and one map was
  unreferenced.** Two of the four turned out to be carrying deeper, unrelated
  causes underneath (see their rows);
  (b) torus×plane pair-Newton non-convergence (R0025, R0077);
  (c) torus×cone pair-Newton non-convergence (R0032);
  (d) ~~missing cone-generator LineSegment closed form (R0008 near-flat cone
  88.9°, R0085-op2 needle cone 0.85° — the Stage-4 lineseg arm only knows
  cyl×plane / cyl∥cyl / plane×plane)~~ **CLOSED 2026-07-28** — and the
  "missing closed form" framing was wrong: `ssi_rs::plane_cone` had the
  through-apex `Line` all along, Stage 3 had the band and (since N45) the
  crossing tie-break. Both gaps were Stage-4 WIRING. Lesson for the rest of
  this table: a row that names a *missing capability* deserves a check for
  whether the capability exists one stage over and is merely unreferenced —
  the cheapest fixes in this tail have all been of that shape;
  (e) circle×circle junction (C0067) and empty-partner incidence gap (R0050).
- **The OffCurve trio's N51 "no-curve-type" diagnosis is REFUTED**: R0015 and
  R0026 are torus-map vertices whose pair Newton relocates them exactly
  (rho=0 / 9.6e-6 ≪ gate) and then the bounded-face CONTAINMENT gate
  (`stage4_correct.rs:4225`) rejects — the C0065 #137 signature at micro
  scale. R0070 is a micro ellipse∩line junction + an R0044-class op2.
- **The CDT ring-reject bucket's "chained-input casualties" header is
  REFUTED for its lead case**: F0045 is two primitive extrudes and fails at
  the FIRST boolean — the self-intersecting ring is minted by that boolean's
  own Stage-5/6 output emission. Ring geometry splits the bucket into
  sample-misorder zigzags/folds (F0045, R0011, R0028, R0085-op1) vs periodic
  near-dup spikes (R0016, (i,i+2) pairs ~1.1e-4 — the #146 mint materialized
  in an output ring). kernel-v2's render CDT reject is the loud backstop.
- **C0043/C0056/C0046/C0075 are designed-degeneracy cases** (internal cyl×cyl
  tangency ×2, 0D corner contact, gear tail) — loud STOPs are the correct
  posture; the tangency pair + C0046 are sign-off candidates alongside
  C0107–C0110.
- **R0053 is a Stage-2 arrangement incidence gap**: disjoint-label flood
  ([A]-only region → [B]-only region across 2-incident manifold edges) ⇒ the
  A×B intersection curve is missing/unsplit there; kin to R0050's
  empty-partner torus edges (both are near-coincident revolve-surface pairs).

## Rollup (post pass 2 — Phase 1 triage COMPLETE, 0 PROBE rows)

| Vehicle | Cases |
|---|---|
| P2-M5 (SSI solvers) | 0 open (R0096 flipped CORRECT #172; R0044 → P3-junction) |
| P3a-#146 (junction mint / incidence) | 8 open (C0058, F0082, C0044, F0058, F0060, R0016, R0050, R0081) + F0064 partial + R0051 suspected; ~~R0095~~ FLIPPED CORRECT (#195 inc-5); ~~R0049~~ **re-vehicled 2026-07-29** → Stage-2/3 incidence (its error class drifted to a developable ring-reject) |
| P3b-#137 (torus∩plane + grazing/tangency Stage-4) | 6 confirmed (C0065, R0038, R0015, R0026, R0077, R0032-torus×cone) + F0085 (open seam, R0038-type); ~~R0074~~ **re-vehicled 2026-07-29** → planar output-loop seam-overlap (the OffCurve layer is gone; it is now a ring-reject and the lead witness of that class); ~~R0025~~ **re-vehicled 2026-07-29** → ring-reject family (both its STOPs were evaluation-floor artifacts, peeled by 3892080e + the `eval_floor_linear` validation floor) |
| P3c (curved re-CDT) | **0 open** — ~~R0072~~ FLIPPED CORRECT 2026-07-28 (#195 inc-5); the vehicle has no remaining case |
| P3-junction (other junction vocabulary) | 4 confirmed (R0003, C0067, R0070-v1028, R0085-op1) + R0085-op2 (torus×line endpoint-mix). **The R0044 surface-pair endpoint-mix sub-bucket is CLOSED 2026-07-28** — ~~R0035~~ CORRECT; R0044/R0020/R0070-op2 cleared this layer and re-vehicled to their deeper causes. ~~F0045, R0011, R0028~~ **split out 2026-07-29** into the two rows below |
| **§4.4.1/§4.5.2 MESH UPDATING after relocation** (new, 2026-07-29; supersedes the same day's "partial relocation" and "seam-overlap" framings) | **3 confirmed — R0074, R0011, F0045.** Stage 4 relocates a SUBSET of a boundary chain onto the exact analytic geometry and leaves the rest at their Stage-1/2 mesh positions; the moved↔still boundary retraces as a near-180° fold, which kernel-v2's render CDT loudly rejects. **81 of 92 folds straddle that boundary; ZERO lie entirely in un-moved geometry.** Measured at yang's own emission site (`stage5_topology.rs` `push_loop`), so the mint is Stage 4, not Stage 5 ordering and not kernel-v2. **CORRECTED same day:** the relocation SET is CORRECT — un-moved fold vertices carry `Plane`-only incidence and are genuinely not on the intersection curve. The defect is that Stage 4 displaces relocated vertices by up to **101x the incident mesh edge length** (25/78 folds displace further than their shortest incident edge) **without updating the incident mesh**, which Yang §4.4.1/§4.5.2 require. These 3 cases are therefore CUSTOMERS OF THE MESH-UPDATING EPIC (#169 / N2, specs already written), not a standalone fix site. **RE-SCOPED again 2026-07-29 (anchor verification, §"SCOPED — the epic owns 16 of R0074's 78 folds"): this row is THREE classes, not one.** Operand-qualified incidence + the pre-Stage-4 turn angle show R0074 = **16 folds MINTED** by Stage 4 (turn_pre 0.00° → 179.9x°) and **62 INHERITED** from the Stage-2/3 boundary cycle (already folds before Stage 4, which perturbed them by a median 1.25°) ⇒ the epic owns 16, the rest route upstream to #146, and **R0074 cannot green from mesh-updating alone**. F0045 is instead the **Fig-11 q triple point** with a CYLINDER third surface (`A:Cylinder+A:Plane+B:Cylinder`, 4/4 apexes own-rim) — the built inc-3 `plan_triple_point_reseats` skips it because its closed form requires a `Plane`. R0011 is a third signature. The acceptance criterion is CONFIRMED but with the **pre-relocation spacing** as denominator (not the post-move incident edge): `max_disp / min_pre_spacing` is >1 for 14/16 minted (median 3.85, max **81×**) and ≤1 for 56/62 inherited (median 0.22) — it separates the populations. Blocking gap: F0045 and R0011 both take a §4.5.3 collapse, so their positional oracle is unavailable and their minting is UNMEASURED. |
| **Developable-patch ring rejects** (new, 2026-07-29) | 2 open (R0028 closure-fold, R0049 ~97-run fragmentation) — different builder (`tessellate_developable_patch`), different mints, both PARTIAL. Do NOT fold into the planar seam-overlap spec |
| M5 surface-pair Newton convergence (new, 2026-07-28) | 2 confirmed (R0044 v13, R0020) — pure `vert_surface_pair` vertices whose `relocate_onto_implicit_pair` diverges; kin to the torus `pair_newton_none` trio (R0025, R0032, R0077) |
| kernel-v2 surface-pair render band (new, 2026-07-28) | 1 confirmed (R0020, fatal) — `surface-pair refinement needs a positive finite chord tolerance` on an output `Curve::SurfacePair` edge |
| Stage-4 cone-generator LineSegment arm | **0 open** — ~~R0008~~ FLIPPED CORRECT 2026-07-28; ~~R0085-op2~~ and ~~R0081~~ resolved at this layer but still ERROR one layer deeper. The vehicle has no remaining case. **It had 3 cases, not 2** — R0081 sat under `#153 / SUSPECTED` and was found only by re-probing after the fix |
| Stage-2/3 arrangement incidence (near-coincident surfaces) | 1 confirmed (R0053; R0050 kin, counted under P3a) + **R0049 PARTIAL** (2026-07-29: ~97 adjacency runs on one 214-edge ring — fragmentation consistent with this family, mint unconfirmed, run-count caveated) |
| P3-§4.5.2 (split budget) | 4 confirmed (R0009, R0047, ~~R0063~~ **CONVERTED 2026-07-30** (provenance inc-2 — its live failure had drifted to the silent off-surface class), R0091) |
| M8 residue | 4 confirmed (R0007, R0071, C0048, F0067) |
| #153 NonPlanarFace | 2 confirmed (~~R0081~~ re-diagnosed 2026-07-28 → P3a-#146; it was never a #153 case) |
| kernel-v2 KV9-F2 folded ear-clip | 2 confirmed (R0017, R0100) |
| KV6/scope + designed degeneracies | 7 (C0063, R0004, R0019, C0043, C0056, C0046, C0075 — the last four sign-off candidates). **R0004 amended 2026-07-29:** two-failure case — its op1 scope failure stands, and its second (ring-reject) failure means no ring fix can convert it |
| **PROBE queue** | **0** (was 26 → 14 after pass 1 → 0 after pass 2) |

**Reading:** Phase 1 (triage) is COMPLETE — every failing case has a confirmed
root cause and fix vehicle. The distribution vindicates the plan's ordering:
the junction layer (P3a + P3b + P3-junction ≈ 26 cases) is the dominant mass.
Within it, three sharply-defined sub-classes emerged that were invisible
before pass 2: the R0044 endpoint-mix bucket (4 cases, one STOP site), the
torus pair-Newton/containment family (6 cases), and the S5/S6 output-ring
assembly defects (4-5 cases, includes a first-boolean mint refuting the
chained-input theory). The cone-generator LineSegment arm (2 cases) is the
one small self-contained closed-form gap — a candidate quick win before the
junction epic. Sign-off batch candidate: C0043/C0056/C0046/C0075 designed
degeneracies (with C0107–C0110).

**AMENDED 2026-07-29 (ring-reject provenance sweep, 70ccf32c).** The "S5/S6
output-ring assembly defects (4-5 cases)" line above is superseded: that group
was assembled from ERROR-STRING similarity, and probing split it 3 / 1 / 1 / 1
across four different vehicles (planar seam-overlap ×3, developable closure-fold
×1, near-coincident incidence ×1, plus R0004 which cannot convert at all).
**The confirmed, self-contained conversion target is the 3-case planar
seam-overlap class** — one mechanism, one fix site, controls that hold.

Method note worth carrying forward: this is the **fourth** time a row grouped by
proximity or shared error text has split under a targeted probe (R0081 under
`#153/SUSPECTED`; the endpoint-mix group into five; the "chained casualties"
header; now this bucket). Two rows here had also silently DRIFTED to a different
error class since pass 2 (R0074 OffCurve → ring-reject, R0049 non-2-manifold →
ring-reject) and one had partially self-healed (R0011, 3 crossings → 1). **Re-run
the case before trusting any row's error class; group by measured mechanism,
never by error string.**

## The strict-validation VertexOffSurface tail is TWO classes, not one (2026-07-29)

The three cases 5b891ec2 exposed (F0083, R0027, R0099) plus R0025's post-3892080e
layer were all `VertexOffSurface` and looked like one "constructor/relocation
exactness" family. Probing each split them:

| Case | residual | linear equivalent | class | outcome |
|---|---|---|---|---|
| **R0027** | 3.725e-9 (length², torus minor 2137.7) | **9.1e-13 = 1 ulp of ρ(5344)** | validator false positive | **CONVERTED 2026-07-29** (ERROR → CORRECT, 257C) |
| **R0025** (layer 2) | 5.675e-10 (length², minor 329.5) | **8.6e-13 ≈ 4 ulps of coords ~1300** | validator false positive | layer peeled → ring-reject (see its row) |
| F0083 | 2.3046e-3 / 1.914e-3 | 3.3× / 2.76× the op chord band | REAL — unclaimed Fig-11 q + unbuilt cross curve | `specs/yang_s3_intersection_edge_provenance.md` |
| R0099 | 8.651e-2 (`cylpatch-vertex`) | **2.8% of r=3.125** | REAL — ~~F0083 family~~ **RE-DIAGNOSED 2026-07-30: Stage-0 fold-gate revert leak** (coplanar-only op, Stage 4 never runs; see the dated section below) | M8 overlay mesh-updating, multi-class cavity arm — `specs/m8_stage0_multiclass_cavity_arm.md` (inc-1/2 SHIPPED always-on 2026-07-30; residual = inc-3 region-form parity, wedge polygons NON-SIMPLE at the mints) |

**The false-positive mechanism:** the canonical strict-validation bands
(`CURVED_SURFACE_DEBUG_TOLERANCE` = 1e-12, absolute for cylinder/cone/planar-
anchor, ·minor for the length² torus form ⇒ **5e-13 linear** — the length²
convention silently HALVES the linear tolerance) sit BELOW the f64 evaluation
floor `8·ε·L` once coordinates reach L ≳ 1e3. A mathematically perfect vertex
cannot pass: the validator's own arithmetic rounds by more than the band. Fix:
`validate::eval_floor_linear` (8·ε·L, the yang-rs Newton convention) max'd into
all six canonical-band sites (torus, cyl vertex, cyl rim-center, cone with
tan(α) amplification, sphere, planar-circle-anchor). Unit-scale verdicts
unchanged (floor ~1.8e-15 ≪ every band); real defects unaffected (the tail's
smallest real residual is 1.9e-3, eight orders above the floor at its scale).
Witness regression tests: `kv6a_revolve.rs` §12 (R0027's authored revolve
verbatim — RED pre-fix, GREEN post; plus oracle-power and unit-scale guards).

**Corpus: 256C/0W/54E/0T → 257C/0W/53E/0T, exactly two deltas** (R0027
converted; R0025 error-string only). This is the 3892080e lesson at the next
gate down: **when a producer and a consumer share a metric, they must share its
floor** — Stage-4's Newton accepts at 8·ε·L, so a validator demanding 5e-13 at
L=6700 re-rejects the producer's own contract.

**The REAL-defect half (F0083/R0099) got its structural spec:**
`specs/yang_s3_intersection_edge_provenance.md` (N10's named durable target).
The §17 chain-discriminator lead is REFUTED at design review by the YR18
fixture itself — its seam ring is 45/46-exact yet must be skipped, while
F0083's chain is 1/3-exact yet must be admitted; chain health points the wrong
way, and admit-by-witness / which-surface-off each mis-handle a legitimate
vertex class. Sixth refuted discriminator on the thread, first one refuted
BEFORE building. Only the producer (the arrangement's constraint segments,
already computed in `cherchi-rs::group_constraint_segments` and enforced via
`set_edge_constr`) knows which edges are intersection-minted — Yang §4.2.3
assumes exactly this provenance.

## Provenance inc-2 SHIPPED ALWAYS-ON (2026-07-30) — +2 CORRECT (F0083, R0063), 259C/0W/51E/0T

`specs/yang_s3_intersection_edge_provenance.md` inc-2: provenance-first
classification (witness selection + single-candidate no-witness arm) plus
provenance-vouched exemptions on four Stage-4 band gates (circle, ellipse,
and both their junction loops — each destination is a closed-form point ON
the defining surfaces, a certificate the band cannot strengthen). Flip
measurement: OFF byte-identical (257C); ellipse-arms-only ON 258C (F0083);
with the circle arms **259C/0W/51E/0T — R0063 converts too** (its
6.9%-of-radius silently-off vertex, the case that motivated
strict-validation, now relocates onto its circle). Zero CORRECT→ERROR at
every step. Collateral: F0082 3→1 failing ops (Extrude-7/10 defects FIXED,
frontier = the known #130 Extrude-14 wall), F0085 2→1 (chain runs to op 20),
R0026 reclassifies to a loud Stage-3 stop.

- **~~F0083~~ CONVERTED** — the three provenance-confirmed edges the on_both
  gate refused are admitted; v118 nearest-point-relocates 1.914e-3 onto its
  ellipse; v73/v80 resolve through the `(plane∩plane)∩cylinder` junction.
- **~~R0063~~ CONVERTED** — circle-arm provenance relocation.
- **R0099 is NOT this class (measured):** its failing subtract has an
  arrangement with ZERO constraint edges and its producing boolean's 34
  confirmed edges all pass the gate — the 8.65e-2 vertex has a different,
  unprobed mint. Stays in the tail as its own row.

Permanent pins: yr18 oracle3 (closed provenance fixture — boolean succeeds,
the 2.9×-band drifted vertex is gone, its exact projection present;
stash-verified RED pre-inc-2); oracle1/2 hold the provenance-less path
byte-identical.

## R0099 producing-op probe COMPLETE (2026-07-30) — Stage-0 fold-gate REVERT leak, not the F0083 family

The 2026-07-29 "F0083 family" classification is RETRACTED — provenance
measured zero constraint edges at its failing op, and the producing-op probe
names a different mechanism entirely.

**The op:** Revolve 3's cut contacts the tube ONLY coplanarly — its θ=0 and
θ=180 profile rectangles lie exactly in the bottom-cap plane (Stage-0
cross-pairs, gaps 0 and 1.8e-15); everything else of B is outside and
dropped (`YANG_KEEP_PROBE`: 480 A tris kept, 308 B dropped, 52 shared-sheet
tris). Zero transversal intersections ⇒ `has_conic = false` ⇒ **Stage 4
never runs on this op** — no rim-snap, no relocation, nothing downstream
can rescue a mis-positioned vertex.

**The mint (`YANG_SPLIT_PROBE`, exact-position match to the failing loop):**
Stage-0's overlay mints exact on-rim-circle vertices where the wedge
rectangles cross the cap's rim chords (the rectangle u-extent ±3.1205 vs
r=3.1251 — crossings hug the rim). Moving those mints chord→circle folds
local overlay slivers; the repair ladder then fails end to end: flips
constraint-blocked (`class-boundary` / `domain-boundary` / `replacements
invalid`), amendment-5 cavity relocation rejects — **`multi-class cavity
with constraint-blocked fan`** (verts 4/9/116/153/182…) and `cavity polygon
not simple` (vert 120) — and amendment-2 REVERTS the mints to chord lifts,
deliberately loud ("observable via kernel-v2's vertex-on-surface tripwire —
never silently blessed"). `[fold-revert] vert=9 … -> chord (-2.24898,
-7.43299, 8.03287)` IS the `VertexOffSurface(18)` point digit-for-digit;
vert 120 is the loop's i7. Three reverted mints survive into face 18's
boundary at 6.1e-2/8.7e-2/9.1e-2 inside the cylinder (chord depths of the
13-gon rim).

**Vehicle: M8 Stage-0 overlay mesh-updating — the MULTI-CLASS cavity arm.**
The mints sit ON the intersection curve (class boundary), so their cavity
spans ≥2 region classes and a single-class re-fan is constraint-blocked by
construction. The amendment-5/6 machinery needs the two-sided form: carve
per class along the constraint polyline, move the boundary WITH the mint,
re-fan each side (Yang Fig 11 at the overlay level — same theme as #169).
Kin to, but distinct from, the transversal provenance relocation that
converted F0083/R0063 — that path never sees this op (no arrangement
constraints exist to vouch for anything).

Probe banked: `nary-fold-revert` (under `YANG_COPLANAR_PROBE`) mirrors the
1×1 path's `[fold-revert]` (under `YANG_SPLIT_PROBE`) so both fold-gate
leak sites are now observable; a corpus census of this class is one
env-gated full run away.

Spec written 2026-07-30: **`specs/m8_stage0_multiclass_cavity_arm.md`**
(amendment 12 — per-class WEDGE decomposition of the deferred cavity, the
two-sided Fig-11 form at the overlay level; the census above is its inc-0).

**inc-0 census COMPLETE same day (spec §7): 19 revert cases — 10 ERROR
(R0099 the only PROVEN revert-caused one; the rest name varied walls,
several with existing vehicles) + 9 SUPPORTED_CORRECT carrying 63
chord-lift revert events that pass every current check (the latent class —
includes freshly-converted R0063/R0072/R0021). ZERO n-ary events (inc-4
deferred, no customers). The `interior vertex` reject arm out-weighs
`multi-class` 616:139 event-wise — inc-1 instruments the class-transition
count at that reject site to measure the wedge arm's true coverage.
Sweep method: parallel `single_case` subprocesses with stderr captured
(the ASSAY_JOBS driver nulls child stderr); 312/312, zero verdict drift.**

**inc-1 + inc-2 SHIPPED 2026-07-30 (spec §8): the wedge arm is ALWAYS-ON.**
Corpus OFF/ON measured ZERO category changes (259C/0W/51E/0T both ways;
6 ERROR cases shifted detail only — R0025/R0026 now share an
`input B-Rep is not 2-manifold` signature worth an inc-3-era look). The
§7.2 transition census: interior rejects are **100% 2-transition**
(428/428 across R0099/R0085/F0067/C0048/R0088) — the arm structurally
covers the whole dominant class. **R0099 remains ERROR**: its folded wedge
polygons are NON-SIMPLE (interacting mints — a neighbor mint's collapsed
chord passes through v's minted position), the NonSimple propagation now
ARMS the amendment-6 joint path (R0085: region commits 0→6, fold-reverts
65→10), and the REGION form's guards are the residual wall (`crossing
edges ungrowable` / `region too small`) — **inc-3 region-form parity is
R0099's named vehicle** (census gate armed, spec §4/§8; conversion pin
`kernel-v2/tests/m8_r0099_multiclass_chain.rs` quarantined on it).**

**Amendment-13 inc-3.5/3.6 SHIPPED 2026-07-30 (spec §10d): the Fig-11
MERGE arm is ALWAYS-ON, protected by the rim-chain boundary-order settle
check.** The R0059 no-flip counterexample was anchored to a BOUNDARY-ORDER
inversion, not a guard gap: a kept junction mint (circle∩line — azimuthally
displaced from its chord anchor by up to the snap displacement) leapt past
a fold-reverted neighbor, so the cap overlay (chord-parameter order) and
the ring builder (azimuth order — the revolved lateral's arc-length
parameter) desynchronized on the shared rim chain. The settle check runs at
gate quiescence, reverts the displaced member of an exactly-inverted pair,
restores merge partners (merges now propagate through the revert path), and
re-runs the ladder; `collect_edge_splits` collapses a surviving merge's
duplicate same-position entries. Corpus flip: zero CORRECT→ERROR; new
canonical **259C/0W/49E/0T** — F0067 + F0072 recategorized ERROR →
UNSUPPORTED(coplanar-boolean) (their repaired meshes now reach the loud
typed M8 wall). The same-order inversion class existed MERGE-FREE in
canonical outputs (R0059 op 002, absorbed downstream by luck) and is now
policed everywhere. R0099 unchanged (merges fire, settle discriminates);
its conversion still awaits the inc-3.2 vertex-inserting split + inc-3
region-form parity.

**Amendment-14 SHIPPED 2026-07-30 (spec §11): the Fig-11(a)
vertex-inserting SPLIT is ALWAYS-ON and R0099 is CONVERTED — the corpus
flip's only category change was R0099 ERROR → SUPPORTED_CORRECT (i6
seam-free; new canonical 260C/0W/48E/0T).** Vert 9's true repair: A's
rim circle near-tangent to B's real wedge edge (bulge 2.23e-4 over a
4.2e-3 span, crossings at t_chain 0.9955/0.0026 — the Fig-11(b)
too-close form with BOTH merge directions constraint-deadlocked), so
q_a/q_b are minted with exact rational UVs ON B's edge (the
`collect_edge_splits` leg rides for free), the mint's star re-cuts into
side remnants + material (closed along C's sub-segment — the 2-incident
AOnly|Overlap boundary) + the AOnly bulge fanning the mint alone
(count = cavity + 1), and the subdivided chain propagates into A's rim
chains via the `ExtraRimPoint` side-channel with an unconsumed-extras
loud pair-fail. The build's double-cover misstep (material closed
THROUGH the mint) was caught by the i6 fwd/rev oracle before any
corpus exposure — the emission-side invariant again. The chain
fixture's strict `v3 < v2` oracle was corrected by deriving op 3 as a
MEASURE-ZERO cut (the 36.31° unswept sector's uncovered bound
tan(36.31°)·ρ⊥ ≥ 4.58 exceeds the tube height 1.95): true Δv = 0 and
the +0.069% is chord→circle mint volume restored toward the analytic.
The R0099 row above is CLOSED; inc-3 region-form parity keeps its
census gate but has lost its lead customer — re-census before building.

**inc-3 region-form parity RE-CENSUS (2026-07-30, post-amendment-14,
spec §12): NO PROVEN CUSTOMER — DEMOTED to census-armed.** 312-case
probe sweep, zero verdict drift vs the 260C canonical. R0099 (the only
proven revert-caused ERROR) is converted with ZERO residual reverts;
every remaining ERROR carrier of region rejects fails at a wall named
elsewhere (C0048 #144 azimuth-merge, F0064 TessellationFailed
collapsed-planar-tri, R0085 TessellationFailed CDT-ring, R0050 Stage-4
relocation, R0026 Stage-3 AmbiguousCurve, R0051 SelfIntersecting).
The split arm found two in-chain customers beyond R0099 (F0064 genuine;
C0048 femto-endpoint, watch); its reject census names the future §11
extension classes (open-link 74, crossing-count 48, class-pair 18,
chord-not-boundary 18). Latent chord-lift watch list: 5 CORRECT cases /
25 revert events (R0059 14). Next anchors in evidence order: F0064's
collapsed-planar-triangle, C0048's #144 family, split-open-link.

## Stage-4 STOP site census (2026-08-19, post-I5-2 flip) — permanent instrument + the absolute-floor anchor

Instrument: every `Stage4RegionInvalid` is now built through the
`#[track_caller]` constructor `YangError::stage4_region_invalid` (`errors.rs`);
under `YANG_LRR_PROBE` each construction prints `YANG_LRR_SITE
loc=<file>:<line> reason=… v=…`. Eager `.ok_or(YangError::…)` constructions
were converted to `.ok_or_else` so a printed site is a STOP that fired (the
first census run had 23–250 phantom sites per case from eager `ok_or`
arguments — the LAST line is the fatal one, but with lazy construction there
is exactly one). Line numbers are as of commit `a1adca26`+this change.

| Case | reason | site | mechanism (from the site's code) |
|---|---|---|---|
| R0009 | LRR u32::MAX | `stage4_correct.rs` (3d) unzip `split_max_passes` | ABSOLUTE area floor mis-firing at 1e-4 scale → FIXED (§5c.13); advances to double-cover |
| R0047 | LRR u32::MAX | same | same → FIXED; advances to Stage-6 non-2-manifold |
| R0038 | LRR u32::MAX | (3d) unzip `degenerate_no_longedge` give-up (`:7333`) | tangency (spec §5c.10, unchanged) |
| R0032 | LRR v10 | torus block, `[s1]` arm pair-Newton `None` (`:6190`) | torus×cone implicit-pair Newton non-convergence (ledger row unchanged) |
| R0044 | LRR v16 | pure surface-pair `relocate_onto_implicit_pair` `None` (`:6097`) | M5 surface-pair Newton (ledger row unchanged; vertex id drifted 22→16) |
| R0053 | LRR v0 | same site `:6097` | pure surface-pair Newton divergence — **NEW attribution** (ledger row said Stage-2 patch flood-fill / near-coincident revolve incidence; re-probe before building) |
| R0050 | LRR v125 | torus block partner set (`:6172`) | near-coincident revolve tori, empty/degenerate partner set (ledger row unchanged) |
| C0067 | LRR v128 | M8 disc∩disc circle×circle junction (`:5211`) | `coplanar_circle_circle_intersection` → None (ledger row unchanged) |
| R0003 | OffCurve v10583 | cone-ellipse loop residual (`:5801`) | multi-map over-band chain (ledger row unchanged; vertex 4233→10583 is the same chain) |
| R0015 | OffCurve v82 | torus bounded-face containment (`:6393`) | C0065 containment class, micro scale (unchanged) |
| C0065 | OffCurve v3 | same `:6393` | grazing loop outside the box face (unchanged) |
| R0028 | OffCurve v64 | torus corridor gate (`:6284`) | developable cap overshoot (2026-08-04 anchor) |
| R0077 | OffCurve v154 | same `:6284` | torus×plane at extreme scale (unchanged) |

Also measured (spec §5c.13): the 12 micro-scale CORRECT cases (scale
< 2e-3) — R0091 ×1, R0072 ×6, R0063 ×68 healthy-triangle unzips under the
old floor (silent edge flips inside CORRECT verdicts; gone post-fix, all
remain CORRECT); R0016 (5e-2 gear) ERROR→CORRECT.

## CDT ring-reject fold census (2026-08-19d) — every fold is MINTED_BY_S4

`YANG_S6_LOOP_SIMPLICITY` + `YANG_S5_FOLD_PROBE` over the nine `ring rejected by
CDT` cases, then the §4.4.1 Fig-11 merge selector
(`stage4_fold_risk::fold_merge_sites`) over the same set. Spec:
`specs/yang_441_trim_cdt_construction.md` §4-I6.

**Family-level result: `cross_inherited = 0`.** Every non-simple output loop the
planar scan can measure is `class=MINTED_BY_S4` with `cross_pre=0` — the loops
were simple before Stage 4 and are not after it. (R0053 and R0044's third op
fail on CURVED patches the planar scan does not cover, and are counted as
unmeasured, not as absent.)

| Case | minted loops | Fig-11 sites | outcome (gate ON) |
|---|---|---|---|
| **F0045** | 1 | 1 — `v71→v68`, `chord_t = −0.0920` | **ERROR → SUPPORTED_CORRECT** |
| **R0090** | 1 | 1 — `v41→v28`, `chord_t = +1.0289` | **ERROR → SUPPORTED_CORRECT** |
| R0011 | 6 | 1 | `FanNotSimple` on holder 186 — **not a pinch: see I8** |
| R0074 | 2 | 1 | `FanNotSimple` on holder 163 — **see I8** |
| R0085 | 40 | 1 per op | `FanNotSimple` (op1), fan-polygon `Cdt` (op2) — **see I8** |
| R0044 | 6 | 13 | every holder set includes a cone/torus patch (I2a scope) |
| R0025 | 3 | 0 | all 4 inversions are `apex_moved` |
| R0095 | 5 | 0 | all 20 inversions are `apex_moved` |
| R0053 | — (curved) | 0 | all 83 inversions are `apex_moved` |

**The mechanism, stated once (F0045 is the clean witness).** The arrangement puts
a crossing vertex where the two INSCRIBED meshes cross; Stage 4 relocates it onto
the exact analytic junction, which — because an inscribed polygon is smaller than
its circle — generally lies on the FAR side of the neighbouring rim grid vertex.
The relocation steps over its own neighbour, and the kept patch's boundary walks
out and back over it. F0045: junction moves 2.382e-2 across a 1.283e-2 spacing;
the neighbour's turn goes 27.69° (exactly the rim's 360/13 grid step) → 167.34°.
This is Yang Fig-11 verbatim, reached from the other side, and its remedy is
Fig-11(b)→(c): merge the overrun vertex into the relocated one.

**The residue is TWO defects, not one.** Every rejected inversion has an apex
that genuinely moved (`apex_minted = 0` family-wide). Split by whether BOTH of
the apex's incident cycle edges are intersection-curve edges:

* **ON-CURVE — R0044 (163/188, 96/109), R0053 (62/83, 12/12), R0095 (13/20):**
  two vertices of the SAME chain crossed each other = chain ORDER, owned by
  §4.3.4's `ReorderConic` (I2b). Their curves are `Hyperbola`/`SurfacePair`,
  which I5-1b already records as staying per-segment.
* **OFF-CURVE — R0011, R0025, R0074, R0085 (100 % of their inversions):** a
  RELOCATED vertex crossed a neighbour on a PLAIN boundary. **Anchored
  2026-08-19e (spec §4-I7) and it is TWO classes, both now owned.** The
  relocation itself is correct — the torus arm's gate
  (`tangent_plane_corridor(d_eps, sinθ)`) is satisfied with room to spare
  (worst ratios 0.69/0.32/0.23, sinθ 0.90–1.00) — but `d_eps` is 27–1000× the
  local segment there, so a move well inside the OFF-CURVE budget is still many
  local edges long. Splitting by displacement over the corner's own shorter
  edge:

  | case | corners | median | max | >2× | >10× |
  |---|---|---|---|---|---|
  | R0011 | 6 | 1.48 | 3.01 | 2 | 0 |
  | R0025 | 8 | 3.13 | 8.73 | 4 | 0 |
  | R0074 | 36 | 2.26 | 101.43 | 19 | 5 |
  | R0085 | 174 | 6.07 | 1737.00 | 144 | 74 |

  F0045 (the I6 case that CONVERTED) sits at 1.86. So **LOCAL** (R0011, most of
  R0074) is absorbable by a merge and needs only a survivor rule for the
  both-moved case (surface-incidence richness, the KV15b I1b rule); **GROSS**
  (R0085 median 6.07, 42 % beyond 10×) is §4.5.2 local refinement's own trigger
  — roadmap item 4, not an unowned class.

  Two hypotheses were retracted by measurement en route: the `(2s)` surface-pair
  arm's missing gate (probe fires 0 times — wrong arm) and a ballooning
  near-tangency corridor (sinθ is 0.90–1.00).

## Fig-11 merge preconditions (2026-08-20) — the fan of one, and carrier containment

Spec: `specs/yang_441_trim_cdt_construction.md` §4-I8. Instruments added:
`ConstructError::FanNotSimple { reason }` (`Degenerate` / `Pinch` /
`Split { runs, with_survivor }` / `Short { fan, link }`) and
`YANG_441_MERGE_SITE_PROBE` (per-holder attribution, fan, endpoint-to-holder
surface distance; plus the survivor's travel segment and each endpoint's
carried-surface set).

**The `FanNotSimple` declines were NOT pinches.** All three measure
`Short { fan: 1, link: 2 }` — the victim has a SINGLE triangle in the declining
patch, so the merge degenerates it and the correct rebuild is the EMPTY one
(`YANG_441_FAN_OF_ONE`). The 2026-08-19d "pinched victim" reading was an
inference from the variant's name.

**A merge may only IDENTIFY two positions when `carried(victim) ⊆
carried(survivor)`** (`YANG_441_MERGE_CARRIER`). Measured:

| case | victim carries | survivor carries | verdict |
|---|---|---|---|
| F0045 | `{B:0, B:2}` | `{A:2, B:0, B:2}` | ⊆ — merge APPLIES (still CORRECT) |
| R0090 | 2 surfaces | 3 surfaces | ⊆ — merge APPLIES (still CORRECT) |
| R0011 | `{B:1, B:180, B:181}` | `{A:2, B:1, B:181}` | differ — 3.43 off `A:2` / 0.42 off `B:180` |
| R0074 | `{A:0, A:162, A:163}` | `{A:0, A:162, B:2}` | differ — 1.98e-4 / 2.59e-5 |
| R0044 | cone carrier | (off that cone) | differ — 3 sites |
| R0085 | plane carrier | (off that plane) | differ — 2 sites |

Equal-size sets that DIFFER are a model CORNER and a curve∩edge junction, 5–7
local units apart — two distinct model points. A count-only richness test calls
them a tie.

**Residue reassigned.** The four blocked sites share one certificate: the victim
lies EXACTLY on the survivor's travel segment (off-travel 6.4e-13 / 1.4e-17 /
0.0 / 6.2e-17, at t = 0.67 / 0.30 / 0.38 / 0.04) versus 5.0 %–6.6 % of travel for
the two that converted. The relocation slid along a straight carrier — the model
edge shared by the two surfaces it stayed exactly on — and overshot that
carrier's own ENDPOINT. R0011: started 14.85 inside the edge, travelled 22.21,
ended 7.37 beyond the corner and 0.424 off the third face (the walls' own 3.3°
over 7.37 of travel). **The relocated position is outside its carrier's domain**,
so the mesh arrangement's local topology disagrees with the exact geometry —
§4.5.2 local refinement's trigger, not a merge and not `ReorderConic`.

## Relocation-domain census (2026-08-20) — §4-I9, armed

`YANG_S4_CARRIER_DOMAIN=census` over all 312 cases, run case-by-case (the corpus
runner nulls child stderr). Spec `specs/yang_441_trim_cdt_construction.md` §4-I9.

The certificate has two legs: (1) a still neighbour lies ON the traveller's
`pre → post` segment, strictly inside, at the shared 1e-9 relative collinearity
identity; (2) that neighbour carries a surface the relocated position is OFF, so
it is a domain ENDPOINT (a third face joins) rather than a plain sample of the
traveller's own carrier.

| case | verdict | leg-1 fires | leg-2 STOPs | armed detail |
|---|---|---|---|---|
| R0085 | ERROR | 11 | **11** | ring-reject → `RelocationCrossedCarrierVertex` |
| R0044 | ERROR | 7 | **7** | ring-reject → `RelocationCrossedCarrierVertex` |
| R0011 | ERROR | 4 | **4** | ring-reject → `RelocationCrossedCarrierVertex` |
| R0074 | ERROR | 1 | **1** | ring-reject → `OffCurveBeyondChordBand` v91 — **corrected 2026-08-20**, see below |
| R0004 | ERROR | 1 | **1** | unchanged (fires in a non-reported invocation) |
| R0051 | ERROR | 1 | 0 | leg 2 exempts it — a SAMPLE, so its self-intersection has another cause |
| F0064 | UNSUPPORTED(coplanar) | 2 | 0 | leg 2 exempts it — SAMPLEs; without leg 2 this case would have been pushed to ERROR |
| all others | — | 0 | 0 | — |

**Leg 2 is load-bearing, not decoration**: leg 1 alone would have claimed R0051's
self-intersection and demoted F0064 from a known capability gap to a failure.

Armed corpus: **265C/0W/43E/1EE/0T unchanged, four detail deltas, zero category
deltas** — no SUPPORTED_CORRECT case fires at all.

**The repair already exists for the minted half.** `trim_beyond_corner_phantoms`
(P3b inc-4b) collapses a relocated phantom into the corner it overran when that
corner is a Stage-1 MINT, guarded by a patch-subset test that is the face-level
sibling of §4-I8's surface-level containment. The I9 sites differ only in that
their corner is an INHERITED input model corner. Extending that trim to inherited
corners is the next increment, and it is a REPAIR.

> ### REFUTED 2026-08-20 — the trim extension does not fire (§4-I10)
>
> The census was extended with the face-level column the decision needed
> (`patches(v)`, `patches(q)`, and inc-4b's eligibility test
> `patches(v) ⊆ patches(q)`) and it refuses **24 of 24** sites. The blocker is
> not mint-ness; it is inc-4b's own patch-subset guard, and it is right to
> refuse.
>
> | | traveller `v` | crossed corner `q` |
> |---|---|---|
> | R0074 v129 / v127 | `{A:0, A:162, B:2}` | `{A:0, A:162, A:163}` |
> | R0011 v78 / v834 | `{A:2, B:1, B:181}` | `{B:1, B:180, B:181}` |
> | R0044 v8 / v991 | `{A:2, B:1, B:154}` | `{B:1, B:154, B:155}` |
> | R0085 v4165 / v388 | `{A:227, A:228, B:2}` | `{A:0, A:227, A:228}` |
> | R0004 v427 / v571 | `{A:5, B:0, B:289}` | `{B:0, B:288, B:289}` |
>
> `v` is always a CROSS-operand junction (its carrier model edge — two adjacent
> near-operand faces — plus the ONE far-operand face it is chasing); `q` is
> always a PURE single-operand model corner. `v` carries the far face, `q` never
> does, and that element is what fails the subset. **"Minted vs inherited" was a
> proxy for "does the corner carry the traveller's far-operand face?"** — a mint
> is cross-operand by construction and an inherited corner is single-operand by
> construction. Relaxing mint-ness relaxes the proxy and leaves the real guard
> refusing.
>
> **What the class IS.** Per-surface distances say the traveller never leaves its
> carrier edge (exactly on both near surfaces at `pre` and `post`), and chases
> the far surface from `d_pre` down to `d_q > 0` at the edge's endpoint, hitting
> 0 only beyond it. A linear extrapolation of that approach predicts the measured
> overrun to **0.3 %–3.6 %** — the arm solves the right equation and the answer
> is out of domain. That is the paper's §4.5 trigger word for word ("cannot
> converge to a distance of 0 **within their domains**",
> `refs/text/yang2025_hybrid_boolean.txt:652-656`), and §4.5.1 `:672-690`
> describes the defect verbatim.
>
> **Consequence.** `stage4_truncate.rs` implements §4.5.1's truncation mechanism
> and records that it borrows the mechanism under a non-paper trigger because
> "our relocations converge exactly". That premise no longer covers this class,
> so the borrow is unnecessary for it. **Next increment: measure the paper's own
> strategy-selection predicate** (`:740-744`) on the 24 sites — are the failure
> points bounded by two successfully optimized points on the SAME surface (⇒
> §4.5.1) or not (⇒ §4.5.2)? **Measured the same session — see the next block.**
> Full detail: `specs/yang_441_trim_cdt_construction.md` §4-I10.
>
> **Record correction (same session).** Re-measuring the four armed detail deltas:
> R0011 / R0044 / R0085 reproduce as `RelocationCrossedCarrierVertex`; **R0074
> does not** — its armed detail is `OffCurveBeyondChordBand` v91. `YANG_LRR_PROBE`
> shows that STOP fires in BOTH armed and off modes (pre-existing, independent of
> I9); arming adds the v129 postcondition STOP in another invocation of the same
> op, and the reported detail switches to the pre-existing STOP. Counts unchanged
> (four detail deltas, zero category deltas, 265C/0W/43E/1EE/0T). This is the
> second sighting of the R0004 open question — which invocation of a
> multi-invocation op the assay reports — and it is worth an instrument before the
> next armed-flip measurement.

### §4.5 strategy-selection census (2026-08-20) — §4-I10 (d), `YANG_S45_SELECT`

The paper picks between its two §4.5 strategies by a stated test
(`refs/text/yang2025_hybrid_boolean.txt:740-744`): the FIRST strategy (§4.5.1
optimize across boundaries) applies *"in cases where the failure points are
bounded by two successfully optimized points on the same surface"*; otherwise the
SECOND (§4.5.2 local refinement). `strategy_selection_census` takes that reading
on the §4-I9 fire list — walking the intersection curve outward along every
branch to the nearest vertex that is `converged && !failed`, then intersecting
the surface sets over ALL bounds so the choice of pair cannot decide the verdict.

| | measured, all 24 sites / 5 cases |
|---|---|
| erroneous region size | **one point** (every bound 1 hop away, every branch) |
| bounds converged | **all** (2–6 per site) |
| surface common to ALL bounds | **exactly 1** |
| traveller on that surface | **yes** |
| **verdict** | **FIRST STRATEGY (§4.5.1), 24/24** |

The common surface is the near-operand CARRIER face — the paper's `S2`, "the
surface where the point is initially located". R0011's four sites all name the
same `Cylinder{r = 6277.3}` (face `B:1`, the face the section curve runs across);
R0074's names its `Torus`. The FAR surface the traveller is chasing is not the
common one.

So the next build is §4.5.1 with `S2` = that measured common surface … **— NO.
See the correction immediately below; §4.5.1 does not apply to this class.**

> ### CORRECTED 2026-08-20 — §4.5.1 does NOT apply; the paper EXCLUDES this class
>
> The verdict above is wrong. §4.5's selector has TWO clauses and the census
> above implemented only the second. The first, one paragraph earlier
> (`refs/text/yang2025_hybrid_boolean.txt:637-651`): *"the first strategy only
> applies to the **interior points** but not to the **boundary points that glide
> along the boundary curves**. … `s` is a corner point where more than two
> surfaces meet … the points may glide toward `s` … after reaching `s`, it is
> difficult to predict in which direction each vertex goes … this may lead to
> **topology errors**, as illustrated in Fig. 13(c)."*
>
> Measured (`YANG_S45_SELECT`, the `carrier:` line): a traveller on TWO surfaces
> of one operand at BOTH ends of its step rides that operand's boundary curve; a
> crossed vertex on THREE is Fig-13's corner `s`. Uniform and unanimous over all
> 24 sites — `pre (A0,B2) → post (A1,B2)`, `q (A0,B3)` (R0011/R0004/R0044) and
> the mirrored `(A2,B0) → (A2,B1)`, `q (A3,B0)` (R0074/R0085). **24/24 EXCLUDED
> ⇒ SECOND STRATEGY (§4.5.2).** Not one site is an interior point.
>
> Fig-13(c) — "crossing the corner point causes a topological error" — IS
> §4-I9's `RelocationCrossedCarrierVertex`. The paper draws the failure that
> strategy 1 would cause here.
>
> **§4-I8 was right** to assign this class to §4.5.2; the selector census
> overrode it on half a rule. `stage4_truncate::max_in_domain_step` survives as a
> domain-exit MEASUREMENT (a fact §4.5.2 needs too) but is NOT a step of
> §4.5.1's continuation for these sites, and the §4-I9 STOP stays their answer.
> The selector now evaluates the exclusion FIRST. Full detail:
> `specs/yang_441_trim_cdt_construction.md` §4-I10 (f).

## §4.5.1 customer census (2026-08-20) — §4-I11, `YANG_S45_POP`

Does the paper's FIRST strategy have any customer here, or does §4.5.2 absorb the
whole §4.5 budget? Measured over all 312 cases, against **the paper's own failure
population** (`:652-656` — "point pairs that cannot converge to a distance of 0
within their domains"), classified by the Fig-13 discriminator at each point's
INITIAL location.

**The census had to be taken from BOTH exits of Stage 4.** A first pass measured
only from the end-of-stage postcondition and reported interior = 0 — a run that
STOPs never reaches the end, and the hardest cases all STOP. Even from a STOP the
population reads empty, because **the STOP'd vertex is never written**, so
"Stage 4 moved it" — the proxy for "the optimization ran on it" — is false for
exactly the vertex that failed. It is now classified directly.

Coverage (a zero is only as good as its denominator): 125 all-planar cases never
run Stage 4 at all (`if has_conic`); of 187 curved, 113 report from the
postcondition, 16 from a STOP, and 65 produce no conic output edge. **0 planar
cases report**, as predicted.

| population | members | INTERIOR | BOUNDARY | unlocated |
|---|---|---|---|---|
| completed Stage 4 — in-domain non-convergence | 12 | 0 | 12 | 0 |
| completed Stage 4 — out-of-domain (§4-I9) | 24 | **0** | 24 | 0 |
| **Stage-4 STOP vertices** | 12 | **6** | 5 | 1 |

over 30 287 curve vertices, 10 194 moved. The I9 half reproduces the known fire
list exactly (R0004 1 / R0011 4 / R0044 7 / R0074 1 / R0085 11 = 24), which is
what validates the instrument.

**Answer: §4.5.1 is NOT customer-less.** Among relocations that COMPLETE, 36 of
36 failure members are boundary points — §4.5.2's, extending §4-I10 (f) from the
I9 list to the whole completing population. But among the 12 STOP vertices, six
are interior, and five of those are candidates:

| case | vertex | STOP reason | carrier |
|---|---|---|---|
| C0065 | v3, v8 | `OffCurveBeyondChordBand` | `(A0, B1)` |
| R0003 | v4233, v10583 | `OffCurveBeyondChordBand` | `(A0, B1)` |
| R0028 | v64 | `OffCurveBeyondChordBand` | `(A0, B1)` |
| ~~R0050~~ | ~~v125~~ | `LocalRefinementRequired` | `(A1, B1)` — **not a customer** |

R0050 is excluded on inspection: `(A1,B1)` means it CONVERGED (one surface of each
operand) and its STOP is an explicit capability refusal (torus endpoint that is
also a conic endpoint, "out of v1 scope") — a scope wall, not a convergence
failure.

The other five are Fig-12(a) drawn: `(A0,B1)` = on one surface of one operand and
NONE of the other, interior to its own — *"the intersection of the meshes is
shifted onto `S2`, completely bypassing `S1`"*. C0065's STOP site is the
owner-face hull check, i.e. Fig-12(c) *"a full step takes `p0` to an
out-of-boundary location `p1`"*.

~~**Still untested, and it decides:** §4.5's SECOND clause ("bounded by two
successfully optimized points on the same surface") has not been run on these
five.~~ **RESOLVED 2026-08-22 (§4-I12) — the five SPLIT, see below.**

**Census cost:** under `census` the extra output pushes R0038 ERROR → TIMEOUT
(verified ERROR with census off and at default). Census-only overhead — a census
run's category spread is not a corpus score. Full detail:
`specs/yang_441_trim_cdt_construction.md` §4-I11.

### §4-I12 (2026-08-22): clause 2 run from the STOP vantage — R0003's two vertices are §4.5.1's first CONFIRMED customers; C0065 and R0028 fall to §4.5.2

The clause-2 bounding walk was extracted from `strategy_selection_census`
(`selector_clause2_walk`) and wired at the STOP exit, with "successfully
optimized" at that vantage = converged ∧ not the STOP vertex ∧ not an
out-of-domain crosser by §4-I9's two-leg reading
(`vertex_crossed_domain_endpoint`, cross-checked `true` at the postcondition's
own R0074 v129 fire site — `YANG_S45_XCHECK`).

| case | vertex | clause-2 walk | verdict |
|---|---|---|---|
| R0003 | v4233 | 3 distinct bounds, all 1 hop; common = cone+plane; traveller on 1 | **§4.5.1 CONFIRMED** |
| R0003 | v10583 | 2 bounds, both 1 hop; common = cone+plane; traveller on 1 | **§4.5.1 CONFIRMED** |
| C0065 | v8, v3 | 1 distinct bound each; other branches refuse at curve branch points (the two vertices are curve-ADJACENT — one region, two invocations; v3 is a degree-4 junction) | §4.5.2 |
| R0028 | v64 | 0 bounds — 64 hops both ways without a converged vertex | §4.5.2 |

Vantage caveat: the walk runs on the mesh frozen at the STOP (mid-sweep), not
at the paper's post-sweep selector vantage — the two NON-confirmations could
flip there; the confirmations cannot. Build order recorded in the spec:
(1) §4.5.1 gated at the refusal site, pin R0003; (2) refusal →
record-and-continue loop conversion (the paper's collect-then-repair);
(3) §4.5.2. Full detail: `specs/yang_441_trim_cdt_construction.md` §4-I12.


### §4.5.1 inc-0/inc-1 census (2026-08-22, later the same day): record-and-continue landed; at the PAPER's vantage the family is larger and MORE §4.5.1-shaped

`YANG_451=census` flips the 14 `OffCurveBeyondChordBand` gates from
abort-at-first-fire to record-and-skip; the sweep completes, the post-sweep
selector measures at the paper's own vantage (§4.5 collects failures AFTER
optimization), and the FIRST recorded error returns unchanged (default and
corpus byte-identical — R0074/R0003 details verified; yang-rs 1110/0).

| case | paper-vantage failures | verdicts |
|---|---|---|
| R0003 | ~45/invocation (regions len 1–12, v4233's = 8 verts bounded by v4167/v4241) | **100 % §4.5.1** (interior + own-conic bounds both ways) |
| C0065 | 6 across 2 invocations (2→6 unmasked) | 4 interior = §4.5.1 candidates (torus-carried); 2 boundary gliders = §4.5.2 (Fig-13) |
| R0028 | 1 (v64) | interior + all-curve bounds TRUE ⇒ §4.5.1 candidate (torus-carried) |

**I12's frozen-vantage non-confirmations FLIP at the paper's vantage** — as
I12 (c) predicted they could. The torus-carried candidates' `owncurve 0/0`
is an instrument limit (surface-pair vertices have no `curves0` conic), not
a verdict. Build order: conic repair (R0003 pin) → surface-pair region identity →
§4.5.2 for the genuine boundary gliders.

**inc-2b (same day): the DRIFT repair LANDED GATED (`YANG_451=1`), red-verified
by two mutations, and measured on the pin — R0003 repairs 11/11 regions
(k = 8/17/12 + eight k=1), the STAGE-4 WALL IS CLEARED, and the case advances
to the KV9-F2 developable unroll fold (FaceId 435, cone tan 2.3961 — NONE of
the repaired cones, so a masked latent of the developable-ring family, not a
mint). R0028/C0065 decline cleanly to their original errors (torus-carried).
**inc-3 preview (spec §12): the pair-Newton half certificates for the torus-carried candidates, and C0065 is measured OUT of §4.5.1 — its midpoint projections land at x=1.450, |y|≈0.35-0.37, outside the wall face's |y| ≤ 0.25: the #137 corner-insert diagnosis confirmed by the repair path itself. R0028 v64 stays a candidate pending the face-domain verdict — RESOLVED same day: the torus arm landed (k=1, pair-Newton + certificate + scale + the EXTRACTED hull reading), R0028 clears Stage 4 and its baseline row moves to VertexOffSurface FaceId 32 (its own recorded developable face); corpus otherwise byte-identical; C0065's repair is refused by the hull on the x=1.45 wall plane, keeping its exact error — #137 now triply anchored.** **FLIPPED ALWAYS-ON the same day (spec §11): default corpus = category-identical with exactly ONE explained detail delta (R0003 → the KV9-F2 fold it unmasks); every other case byte-identical; `YANG_451=0` restores the abort. Baseline results.json updated with R0003's new detail.** Full detail:
`specs/yang_451_optimize_across_boundaries.md` §7–11.

## Stage-6 non-2-manifold site census (2026-08-19, post-5c.13) — the second absolute-floor anchor

`NONMANIFOLD_SITE_PROBE` over the nine `reassembled output would be
non-2-manifold` cases (the largest remaining ERROR family):

| Case | site | mechanism |
|---|---|---|
| ~~F0058~~ **FLIPPED 2026-09-13** | `s4-shell-euler` double-cover χ=3, edge (1,30) on A cyl-2, four tris (two per x-side, apexes z=±0.0285) — preceded by `s6-wedge-walk-not-outgoing` at v30 | equal-R perpendicular cyl−cyl CUT: v30 = (0,−0.2,0) is the exact tangency point where A's seam passes; the kept upper/lower sheets both fan onto the LOWER seam segment (1,30) — the vertex-pinch construction defect (`yang_tangency_pinch_split.md` sibling class) |
| F0060 | `s4-shell-euler` double-cover χ=3 on both cap planes (z=±0.3) along the line x=0 | B (r=0.3, axis y through the origin) is TANGENT to both caps of A along a line — a line-pinch solid (two half-wedges per cap touching along the tangent line); not 2-manifold-representable  **FLIPPED CORRECT 2026-09-13 (latest+2):** it IS manifold-representable — by Mäntylä duplication (one vertex/edge per sheet): the Stage-4-entry edge-pinch split emits the four lobes as four closed shells, and the assay χ oracle now counts shells by EDGE adjacency (spec `yang_tangency_pinch_split.md` §0c) |
| R0032 | `s4-shell-euler` double-cover χ=3, edges (450,452)/(450,717) torus A ×2 + cones B191/B192 | torus × two-cone junction double cover (#146 family) |
| C0107 / C0108 | `s6-curved-empty-cycles: face 0` | designed 0D point-tangency (7b); loud reject IS the designed green |
| ~~C0058~~ **FLIPPED 2026-09-13** | `s6-curved-degenerate-loop` face 2 cycle len 64, ratio 5.9e-16 | ~~the tangency-neck figure-eight~~ **2026-09-13: NOT a walk defect** — the honest boundary of a patch the mesh never cut at the tangent point; §4.4.1 trim+CDT (`specs/yang_433_tangent_point_mesh_update.md`) |
| **R0047** | `s6-curved-degenerate-loop` face 367 cycle len 4, `\|N\|=4.9e-13` | **ABSOLUTE `MIN_FEATURE_SIZE²` Newell floor at 2.09e-4 scale on a HEALTHY 2.3e-6 × 1.2e-7 quad (ratio 8.6e-2) → FIXED (spec §5c.14, four gates moved to the identity); advanced to kernel-v2 `output ellipse-arc endpoint does not lie on its ellipse` (1.109e-9 vs 1e-9 band = 4.8e-6 RELATIVE off) → ANCHORED + FIXED same day: the Stage-6 KV15b sub-resolution collapse merged a CERTIFIED plane∩cone₁∩cone₂ crease junction (3 surfaces) into its cone₁∩plane neighbour (2 surfaces) at 5.3e-8, and the I1b "adopt the richer endpoint's coordinates" rule counted PLANES only (1–1 tie → survivor kept its own position, off cone₂'s ellipse). Generalized to surface-incidence (`kv15b_mint_site_subresolution_collapse.md` I1b-curved; pin `kv15b_i1b_adopts_surface_incidence_richer_junction_coordinates`, red-verified). Op 2 now emits every conic endpoint on-curve (`YANG_OUT_INCIDENCE_PROBE` 0 hits); then op 3's kernel-v2 `to_yang` wall — a 4-edge CONE lateral `[HyperbolaArc, Line, EllipseArc, Line]` (FaceId 499) fell to the typed pattern wall because the Slice-D/E CDT re-entry routed only non-4-edge/holed laterals — FIXED (routed by PATTERN, `four_edge_structured`; pin `four_edge_non_structured_cone_lateral_reenters`). **R0047 ERROR → SUPPORTED_CORRECT; corpus 262C/0W/46E/1EE/0T NEW CANONICAL.** |
| ~~C0044~~ | ~~`i6-edge-overuse` (14,15) fwd=1 rev=0 → `s4-halfedge-pairing`~~ | ~~M8 flush annular stack~~ **CONVERTED 2026-09-12 (late): the Stage-0 identical-disc pair** |
| R0053 | `i6-input-overuse`: input B edge (180,181) fwd=0 rev=1 — the STAGE-0 mesh of B (the FRESH gear revolve, not the chained body) is not conformal | ANCHORED (enriched probe: owning faces via the Stage-0 `tri_face` map): B's planar end cap f0 (448-gon) was overlay-triangulated with its boundary edge (180,181) subdivided at overlay vertex 1469 while the adjacent cone flank f270 kept the whole edge — `collect_edge_splits`' EXACT 2D collinearity test dropped the split at an 8.4e-16 rounding miss (`YANG_SPLIT_PROBE` census: 522 misses ≤1e-13 vs 216 ≥1e-4, nothing between). FIXED: a side-region BOUNDARY vertex collinear to the scale-free identity registers (spec `m8_stage0_inputcheck_clean_emission.md` addendum 2026-08-19; pin red-verified). Advances to kernel-v2 render-CDT `ring rejected` (FaceId 474). Side effect: **C0075 completed for the first time and exposed its authored `euler_target: 2` as wrong — the two interleaved gears enclose TWO pockets (genus 2, χ=−2, independently derived); meta corrected, pinned in `historical_authoring_fixes_pinned`; C0075 ERROR → SUPPORTED_CORRECT.** |


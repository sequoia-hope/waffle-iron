# F2 — the Fig. 11(b) merge as input of the §4.4.1 update's CDT

Status: increment 0 DONE, increment 1 landed with it (2026-11-25); §8 (2026-11-26): the classes sorted by paper statement; the line pinch RULED (§8.3) and read per sheet by the harness; **increment 2a LANDED (§8.6): the N55 scan is deleted and the classes are merged in its place, all at once**; increment 3 (the sub-τ collapse re-censused) is recorded with it. Increment 4 (the classes merged ahead of the §4.5.3 sweep) is MEASURED and not landed (§8.7): it moves one case, P0053, to a loud ERROR that the next sub-step of the Stage-4 split answers. **The beyond-corner trim is DELETED (§8.15, N112 RESOLVED). The removal at the model tolerance is made in Stage 4, right after the class merge and ahead of the §4.5.3 sweep (§8.16); its band is measured (§8.17: off, P0007 is WRONG and three cases stop loudly) and its reading as the paper's d_p is signed by the owner (2026-11-30, N56).** Then 2b (the classes as the update's CDT input, with N106). Roadmap: `docs/yang_faithfulness_roadmap.md`
F2, item "The Fig. 11(b) merge carries the paper's threshold". Ledger: N55
(the merge), N89 item 7 (threshold), N89 item 1 (the sub-τ collapse).
Matrix: rows 4.4-13, 4.3-17; finding 5.

## 1. The paper

§4.4.1 (`refs/text/yang2025_hybrid_boolean.txt:546-571`): the intersection
curves are mapped to both meshes, `r_A = r_B = r`, and "through CDT we obtain
valid discretizations of the trimmed meshes". Fig. 11 (`:556-564`):
"(a) We locate the constrained edge containing q and split it using q.
(b) If an endpoint p of the split edge is too close to q, we merge p with q
as shown in (c) to improve the mesh quality." The text then recomputes d(T)
for the new boundary triangles (`:569-571`).

Read literally, the merge acts on the CDT's INPUT: p and q are points of the
constrained boundary, and the triangulation is built after they are one point.
Nothing is rewritten one pair at a time, so there is no merge order.

**Who p and q are (the figure, read 2026-11-26).** The caption says "the blue
and yellow mesh patches are the discretizations of two adjacent surfaces from
one B-Rep model … point q is an intersection point on the boundary curve".
In the drawing q sits on the edge between the blue and the yellow patch, and
p is the next mesh vertex along that same edge. So Fig. 11(b) merges a vertex
of ONE operand's mesh, lying on a boundary curve of that operand, into the
intersection point on that curve. Two other statements cover the other close
pairs, and they are not Fig. 11(b):

- §4.3.3 (`:535-536`): "During optimization, we remove a point if it is too
  close to another point on the same loop" — two intersection points.
- §4.4.1 (`:563-564`): "we remove a mesh vertex if it is too close to the
  intersection curve on the mesh" — a vertex inside a face (matrix 4.4-15).

§8 sorts the classes of §3 by these three statements.

**Threshold (owner ruling, 2026-11-25, A15.7 prose sign-off):** "too close"
is *the same point within floating-point roundoff*,
`TAU_WORK·(1 + scale)` (`stage4_correct/collapse.rs` `is_relocation_coincidence`).
The paper gives no number. A quality threshold is a separate, later
increment that needs its own census (N89 item 7).

## 2. What the code does today

Two passes stand in for Fig. 11(b) and §4.3.3's removal, both as index
rewrites made ahead of, or after, the update's CDT:

| pass | site | domain | order |
|---|---|---|---|
| same-point class merge (N55) | `stage4_correct.rs` "(3c)" block, before `update_patches_ex_with_bounds` | the classes of `stage4_fig11b::fig11b_vertex_classes`: vertices joined by a mesh edge, one end an intersection point, the same point within `TAU_WORK·(1 + scale)` | none — every class is rewritten onto its survivor at once (`collapse::merge_vertex_classes_with_bounds`), and the classes are formed again until none is left |
| #194 sub-τ collapse | `stage4_correct.rs` before the §4.4.3 gate; `stage5_topology.rs` after KV15b | any mesh edge | `BTreeSet<(u32,u32)>` order |

Measured 2026-11-26 with the class merge in place (§8.6):

- The class merge makes 296 merges on the corpus and 846 over the sweep's
  1,870 builds, and no class reaches the update.
- The sub-τ collapse's edges are four populations, named by number below:
  (1) two intersection points an ulp apart at Stage-4 entry; (2) two rim
  points that the boundary-curve relocation brings together after the
  update; (3) a rim vertex beside a vertex Stage 0 left inside a face
  (harmless: the body is the same without the pass); (4) two points of ONE
  operand's mesh (`pocket_operand_reenters_plain_boolean`), a Stage-1
  conformity defect that belongs to F5b and is out of this spec.
- Population (1) is taken by the class merge. The Stage-4 site of the sub-τ
  collapse takes nothing on the corpus or the sweep; its Stage-5 site takes
  five pairs in three rotated builds — population (2) in R0015 m1 and
  population (3) in C0043 m1 and m2. The pass is kept for population (4).

## 3. Design

### 3.1 Domain

A pair `(p, q)` is eligible when:

1. a mesh edge joins `p` and `q`, after the Fig. 11(a) splits are applied
   (§4.4.1: "an endpoint p of the split edge");
2. `q` is an intersection point, i.e. a vertex of both operands' meshes. This
   is read from `VertexParamMap` (`params[v][i].face.input` names A and B)
   together with the triangle star (`stage4_fig11b::operand_bits` takes the
   union of the two; a mesh that carries no parameters has the star alone).
   This is the stashed trial's rule (`merge_points_into_intersection_points`);
3. `|pq| < TAU_WORK·(1 + scale)`, where `scale` is the largest coordinate
   magnitude of the pair. Two indices at ONE position (`|pq| = 0`) are
   eligible: the N55 scan merges them today (11 of its pairs, census
   2026-11-25), and §4.4.1 sets `r_A = r_B = r`.

Two vertices of one operand's mesh, with no intersection point between them,
are never eligible (that is population 4; the paper's update never merges two
original mesh vertices).

### 3.2 Classes, not pairs

The eligible pairs are the edges of a graph, and the merge is decided per
connected component (union-find). A partition does not depend on the order
the pairs are read in; that is the property the index-order scan lacks.

- **Survivor** of a component: an intersection point. Among several, the
  existing exactness rank decides (closed-form two-curve junction > conic
  endpoint > other intersection point, as `sub_feature_merge_direction`),
  then the lexicographically least position, then the lowest index (the
  index only separates two indices at one position). Each is a function of
  the component, so the survivor's position does not depend on order or on
  the numbering of the vertices.
- **Diameter guard.** If the component's diameter exceeds the band (a chain
  of close vertices), it is not merged. It is counted by the census as
  `fig11b_class_too_wide`. Leaving it alone is today's behaviour for such a
  chain (the trial's resolve-and-re-measure), and the §4.4.3 gate stays loud
  on whatever that leaves.

### 3.3 Where it is applied

Inside `update_patches_ex_with_bounds`, after Phase A gives each patch its
boundary cycles and the Fig. 11(a) splits are known, and before
`split_cycle_with_hairpin_cancel`:

1. Build the classes over the whole mesh (both operands, every patch), so the
   two faces of a shared boundary edge see the same merge.
2. Map every boundary cycle through the class map, and drop consecutive
   repeats. A cycle that folds onto itself is read by the existing hairpin
   cancel, as in Fig. 11(a).
3. Mark every patch that holds a merged vertex (its cycle OR its interior
   triangles) for rebuild, along with the patches the update already
   rebuilds (`has_isect`, `has_split_bd`, `has_moved_degen`). A patch whose
   only change is the merge is rebuilt by the same CDT from the mapped
   cycles. No triangle is rewritten in place, and nothing goes through
   `collapse_vertex` or its membrane cancellation.
4. Recompute d(T) on the rebuilt triangles (the update already does this,
   `stage4_dt`).
5. Map the boundary a plan must reproduce through the same classes. The
   update accepts a plan only when `plan_matches_boundary(new_tris, want_bd)`
   holds, where `want_bd` is the patch's old directed boundary (or
   `expected_boundary_after_splits`). Unmapped, that check would refuse every
   merged patch; mapped, the two faces of a shared edge expect the same
   merged boundary, which is what keeps the result conformal.

Interior victims (read 2026-11-25): a victim may be an INTERIOR vertex of
its patch (a mesh vertex beside the curve, not on the cycle). The update's
rebuild carries a patch's interior vertices (`rebuild_patch_domain`, "the
interior vertices carried") and already takes an `excluded_interiors` set;
an interior victim goes in that set, so the CDT neither keeps it as a
Steiner point nor needs its index mapped.

If the CDT refuses a patch the merge marked (a crossing, or the d(T) budget),
the refusal is the update's existing typed failure for that patch. It is
never a fallback to the index rewrite.

### 3.4 What it retires

- The N55 scan (the "(3c)" block, `stage4_correct.rs`) is DELETED
  (increment 2a, §8.6). N55 stays open until the merge is the update's CDT
  input (increment 2b).
- Two intersection points an ulp apart at Stage-4 entry have left the
  sub-τ collapse (§8.6). That pass stays, with its Stage-5 site, for two
  points of one operand's mesh until F5b.
- Two rim points that the boundary-curve relocation brings together run
  after the update (R0015 m1). They belong to the roadmap's next item (split
  `stage4_relocate_and_correct_inner` into relocate → §4.3 dedup → §4.5.3 →
  update → validate) and stay with the sub-τ collapse until then.

Fig. 11(c)'s interior-point insertion ("If there are no other mesh vertices
within an intersection loop, we insert one point") belongs to the same
roadmap item but is a separate increment; this spec does not touch it.

## 4. Increments

Each is a checkpoint, and run in this order: **`cargo test -p yang-rs`
before any corpus, sweep or seed run** (2026-11-25 trap: the rewrite tier
held the only customer for population 4).

0. **Census, print-only** (`YANG_FIG11B_CENSUS`). At the update's input,
   log the classes §3.2 would form (size, diameter, survivor rank, patches
   touched), alongside the pairs the N55 scan and the sub-τ collapse take in
   the same build. Run it on the corpus and the 1,496 rigid-motion builds.
   Anchor R0015 m1: name the step that brings its two rim points together,
   and where it sits relative to the update. Expected: every N55 pair and
   every population-1 pair falls in a class, and no class is too wide. A
   pair outside every class names a domain gap, and that stops the plan.
1. **Primitive, not wired.** `fig11b_vertex_classes(mesh, vertex_params,
   attribution) -> Fig11bClasses`, with unit tests:
   - the partition and survivors are unchanged under a permutation of vertex
     indices (the property the scan fails);
   - a one-operand pair is refused (population 4's fixture from
     `pocket_operand_reenters_plain_boolean`);
   - a component wider than the band is refused;
   - an F0060-like pinch fixture: two pairs where one lies on a membrane a
     single-pair merge would cancel; both merge, in either index order, to
     the same cycles.
   The stashed trial's tests (`tests_unit/s441_fig11b_merge.rs`,
   `git stash` "trial 2026-11-25") are the starting point.
2. **Wire the classes and delete the N55 scan.** Taken in two steps (§8.6):
   **2a, DONE** — the classes merged in the scan's place, all at once;
   **2b** — the classes as input of the update's CDT (§3.3), which waits on
   N106. Gates of each step, in order:
   - `cargo test -p yang-rs`;
   - `./scripts/test.sh rewrite`;
   - the release corpus (WRONG = 0; any loss is a named dip, roadmap §1
     item 4), with F0060 and F0058 read individually;
   - the 1,870-line rigid-motion sweep diffed against the baseline field by
     field (`results.json` details, not only the line);
   - seed 6;
   - CI's always-on harness
     (`cargo test --release -p test-harness --no-fail-fast -- --skip smoke_corpus_boundary_categories`).
   The ledger (N55, N89 items 1 and 7) and matrix rows 4.4-13 and 4.3-17 move
   in the same commit.
3. **Re-census the sub-τ collapse. DONE with 2a (§8.6):** its Stage-4 site
   takes nothing on the corpus or the sweep; its Stage-5 site takes the
   boundary-relocation pair (R0015 m1) and the Stage-0 pair (C0043 m1, m2).
   Recorded in N89 item 1.

## 5. Risks

- **The CDT refuses where the rewrite succeeded.** A rebuilt patch can fail
  the update's d(T) budget or crossing check, where the in-place collapse
  passed. Each such case becomes a typed ERROR, named against F2, and is
  allowed only as a named dip; never a WRONG.
- **Pinch topology.** F0060 is the known case where the outcome depends on
  merge order. The class merge takes both of its pairs at once; whether the
  update's cycles then read the pinch correctly is the point increment 2
  measures, and that result is unknown until then.
- **Rotated-only customers.** The N55 scan's corner customers (P0027, R0050
  under rotation) appear only in the sweep, so the sweep is a gate, not an
  afterthought.

## 6. Increment 0 result (2026-11-25)

Census `YANG_FIG11B_CENSUS=<file>` (`stage4_fig11b::census`), release
corpus plus the 1,870-line rigid-motion sweep (374 cases × (ref + 4
motions)). The census is print-only: corpus 360C/0W/9E/5EE/0T and all 1,870
sweep lines byte-identical to the 4a8ec737 baseline.

- **Every N55 merge is in a class formed before the scan**: 294/294 on the
  corpus, 884/884 over the sweep. The first run found 12 outside; 11 were
  exact duplicates (`|pq| = 0`), which the first draft refused (copied from
  the sub-τ collapse's `d2 == 0` skip) and the N55 scan merges, so §3.1
  admits them. The 12th was a census record that two children's appends
  interleaved (`writeln!` on a `File` is several writes; fixed to one
  `write_all`).
- **No component is wider than the band** (0 `too_wide`).
- **Sub-τ collapse:** 37 of its 46 sweep merges are classes at the
  update's input (population 1, which N55's triangle-area filter does not
  take). The other 9: C0043 #1/#2 (population 3), R0015 #1 (population 2),
  and F0059 #2's four Stage-5 merges, made after the construct passes
  (1.7e-15…1.1e-14), the same shape as population 2. None is answered by a
  merge at the update's input.
- **Classes no pass merges today** (new merges once wired): F0060 ×2
  (1.5e-16, 9.2e-17 — the pairs that made F0060 WRONG under the ordered
  merge), P0041 #2 (5.7e-14), R0032 #0/#1 (1.8e-12, 2.2e-12). R0032's pairs
  are an order of magnitude above every pair merged today and inside the
  band; increment 2 reads them by name.

## 7. Experiment: every class at once, by index rewrite (2026-11-25)

Question (§5 "Pinch topology"): is F0060's failure the ORDER of the merges,
so that an order-free index rewrite of every class already holds it, or is
something else needed? Uncommitted switch in the (3c) block: build the
classes there (the junction / conic-endpoint rank of the scan), rewrite every
`victim -> survivor` at once, drop the degenerate triangles, cancel
opposite-winding duplicate pairs once, then let the scan run (it finds
nothing). One release binary, switch off vs on. The diff is not kept in the
tree.

| case | scan (today) | all classes at once |
|---|---|---|
| F0060 | CORRECT | **WRONG**: 2 non-manifold edges, χ = 6 (want 4) |
| F0058, R0032, P0041, P0005, P0017, P0027, P0040, P0059 | CORRECT | CORRECT |

Reading F0060 (authored equal-radius perpendicular cylinders; the two
intersection ellipses cross):

- The scan makes 34 merges and two membrane cancellations; the class rewrite
  makes 36 merges (22 classes) and no cancellation. After either, the mesh
  has 172 triangles, no open edge and no edge used more than twice
  (`YANG_NM_EDGE_PROBE`, `after-3c-merge` and `before-validate`). The fault
  appears later, at reassembly.
- The survivor rule is not the cause: picking the scan's survivor (lowest
  index at equal rank) is still WRONG, the same two edges.
- **The cause is two pairs the scan never merges**: 9/10 at
  (0, 0.3, −0.3), 1.5e-16 apart, and 21/24 at (0, −0.3, 0.3), 9.2e-17 apart
  — the points where the two ellipses cross. Each is an intersection point
  pair joined by a curve edge (one A and one B triangle on it). In the scan,
  merging a neighbouring class first turns the triangle on that edge into
  half of an opposite-winding duplicate pair, which is cancelled, so the edge
  is gone before it is read. Leaving out either pair gives 1 non-manifold
  edge; leaving out both gives CORRECT.

So F0060 is not decided by merge order once the merge is order-free: it is
decided by whether 9/10 and 21/24 become one vertex. The scan avoids it by
accident of its cancellations, not by a rule. Building the merge into the
update's CDT does not change this by itself: the same two pairs are in the
same classes.

**Correction (2026-11-26): the two pairs are not at a crossing of the two
ellipses.** F0060 is A, a cylinder of radius 0.3 about z with caps at
z = ±0.3, minus B, a cylinder of radius 0.3 about y. The two intersection
ellipses lie in the planes y = z and y = −z and cross at (±0.3, 0, 0). The
pairs are at (0, 0.3, −0.3) and (0, −0.3, 0.3): the ends of the two lines
x = 0, z = ∓0.3 along which B's lateral face is tangent to A's cap planes
(`specs/yang_tangency_pinch_split.md` §0a; the ten four-triangle edges the
probe prints at `s4-entry` lie on those lines). `A − B` is pinched along
both lines and is emitted as four shells; at each end of a line one ellipse
touches both rims, and the solid's sheets there each need their own vertex
(the Stage-4 entry edge-pinch split, N74/N78). Merging 9 with 10 joins two
sheets at that point. The pair's two points lie on one ellipse, an ulp
either side of x = 0, so the question is not one curve against two: it is
what a point merge may do at a tangential contact, which the paper's
"regular" intersection curves (`:561-562`) do not include. §8 reads the pair
by the faces its two points lie on.

## 8. The classes by paper statement, and F0060 read (2026-11-26)

### 8.1 Census

`stage4_fig11b::pair_kind` reads which statement of the paper a close pair
falls under from the faces each point carries parameters on
(`VertexParamMap`, §4.2.3) — no surface type and no curve type. The census
prints it for every mesh edge inside a class and for every pair the N55 scan
takes. One release binary, corpus plus the 1,870-line rigid-motion sweep;
print-only (corpus 360C/0W/9E/5EE/0T, `results.json` byte-identical, every
sweep line identical to the 4a8ec737 baseline).

| paper statement | kind | N55 merges, corpus (294) | N55 merges, sweep (884) |
|---|---|---|---|
| §4.3.3 `:535-536`, two points of one loop (same faces) | `same-curve` | 245 | 631 |
| §4.3.3, at the loop's end (one point on every face of the other, and more) | `curve-end` | 14 | 100 |
| Fig. 11(b) `:562-563`, operand vertex on a boundary curve beside the intersection point on it | `fig11b` | 33 | 147 |
| §4.4.1 `:563-564`, operand vertex inside a face beside the curve | `near-curve` | 2 | 3 |
| none: each point on a face the other is not recorded on | `different-faces` | 0 | 3 |

- **Five of six merges the scan makes are §4.3.3's removal, not Fig. 11(b)**
  (259 of 294 on the corpus, 731 of 884 over the sweep). N55 and matrix row
  4.4-13 name the scan as Fig. 11(b); rows 4.3-17 and 4.4-13 now carry the
  split.
- Every `fig11b` pair (30 class edges on the corpus, 147 over the sweep) is a
  relocated intersection point beside an operand vertex the relocation did
  not move — the figure's q and p.
- Of the `same-curve` class edges, 195 of 205 on the corpus and 592 of 648
  over the sweep join two intersection points NEITHER of which was relocated:
  the arrangement hands Stage 4 two points of one curve within roundoff of
  each other. What mints them is not read here.
- `different-faces`, nine class edges in three rotated builds: C0043 motion 0
  (one, merged by the scan), F0060 motion 2 (two, both merged by the scan) and
  C0043 motion 3 (three, an A rim vertex beside a point on A's face and B's
  rim; the scan does not take them and they reach the update — population 3
  of §2). Each is one corner of both operands: A's rim on a face of B beside
  B's rim on a face of A, 7e-17…6e-16 apart. Each vertex is recorded only on
  the faces of the triangles the arrangement cut it from, so the record of
  two vertices at one corner can differ. At this band they are one point
  (`r_A = r_B = r`, `:550-554`); the survivor must take the union of the
  faces (`VertexParamMap::merged_into`).
- The survivor of §3.2 (exactness rank first) is not always the member on
  the most faces: in 10 corpus classes and 99 over the sweep a curve's end
  (three faces, rank 0) merges into the curve point beside it (two faces,
  rank 1 as a conic endpoint) — R0021, R0046. Positions agree within the
  band, so the rule stands for the POSITION; the wiring must leave the
  survivor on every face of its class, or the curve's end loses its boundary
  curve.
- Left at `before-441-update` (the sub-τ collapse's population 1): none on
  the corpus; over the sweep 21 `same-curve`, 15 `curve-end`, 3
  `different-faces`.

### 8.2 What this changes in the design

Nothing in §3.3: in this representation every one of the five kinds takes
effect the same way — the survivor replaces the victim in the CDT's input —
and §3.1's domain (a mesh edge, an intersection point at one end, the same
point within roundoff) holds all of them. What changes is what the merge is
called and where it sits:

1. It is three statements of the paper, and by count it is §4.3.3 first.
   §4.3.3's "too close" has no number either; its recorded threshold is
   `TAU_MODEL·(1+scale)` for relocated pairs (N47, N56, both DELEGATED). Every
   pair measured here is inside the roundoff band, which is inside that one,
   so wiring the classes needs no new threshold. Widening the §4.3.3 part to
   N47's band is a separate question and is not part of this spec.
2. §4.3.3 removes points "during optimization", before §4.5.3 and §4.4.1
   (N81). The classes are formed after the §4.5.3 sweep, where the scan sits
   today. Whether the sweep reads a pair of one class as a reversal is the
   measurement the roadmap's sub-step split starts from (F2, "split
   `stage4_relocate_and_correct_inner`"); increment 2 does not move the site.
3. The N55 scan retires into this merge whole; its ledger entry and the
   matrix name both statements.

### 8.3 F0060: correct today on two vertices an ulp apart

F0060's `A − B` is pinched along two lines (§7 correction) and is emitted as
four closed solids. Read with `ASSAY_WATERTIGHT_PROBE` on the §7 experiment
(every class merged):

- The two edges the watertight oracle reports are the half of each pinch
  line from its end to the cap centre: (0, −0.3, 0.3)–(0, 0, 0.3) and
  (0, 0, −0.3)–(0, 0.3, −0.3). Each is used by four render triangles of four
  different faces: a cap piece and a piece of B's lateral on the x > 0 side,
  and the same two on the x < 0 side. That is two closed sheets sharing an
  edge, which is what a solid pinched along a line is.
- The Euler oracle's figure agrees: four closed shells (χ = 8) that share two
  edges count V − E + F = 6, the value it printed.
- With the scan, the same body differs in one thing: at the end of each line
  the two sheets hold two different vertices, 1.5e-16 and 9.2e-17 apart
  (9/10, 21/24), which the scan never merges because an earlier merge's
  membrane cancellation removes the two zero-area triangles that joined them.
  The oracle pairs edges by exact f32 bits, so the two sheets' edges do not
  meet and all four shells read closed.

So F0060 is CORRECT today because the kernel leaves one model point as two
vertices, and it turns WRONG the moment that point is one vertex — by any
mechanism, this merge included. The harness pins the reading that fails it:
`oracle.rs::euler_characteristic_two_shells_sharing_an_edge_still_fail`
(two shells sharing an edge are non-manifold for the watertight oracle),
written beside the test that credits two shells sharing a VERTEX
(`yang_tangency_pinch_split.md` §0c). The two cannot both hold for a line
pinch whose ends are exact.

The paper does not cover tangency along a curve: its intersection curves are
regular (`:561-562`) and its tangent case is an isolated point (§4.3.3). What
the kernel emits for a line pinch, and what the oracle accepts, is the
owner's ruling (governance A15.7; `docs/kernel_1_0.md` gate 3.7, "tangency
along a curve"). Increment 2 is not wired before it: under either answer
F0060 changes category.

**Ruled by the owner, 2026-11-26 (prose sign-off, A15.7: "approved, go
ahead with your recommendation").** A solid pinched along a line is emitted
the way a solid pinched at a point already is: each sheet holds its own copy
of the line's vertices and edges, at identical positions, and each sheet is
a closed manifold shell. The paper is silent (its intersection curves are
regular, `:561-562`; its tangent case is an isolated point, §4.3.3), so this
is the recorded choice for `docs/kernel_1_0.md` gate 3.7's "tangency along a
curve". The harness reads it by the B-Rep, not by position alone: a mesh
edge used four times is two sheets only where its four triangles lie in four
faces and pair, in exactly one way, into two pairs that cross the edge in
opposite directions and whose faces share a B-Rep edge
(`oracle::line_pinch_sheets`, `check_watertight_mesh_with_sheets`,
`check_mesh_euler_characteristic_with_sheets`). A four-use edge without
that backing still fails
(`oracle.rs::euler_characteristic_two_shells_sharing_an_edge_still_fail`,
`::a_four_use_edge_the_brep_does_not_back_still_fails`).

### 8.4 Increments, restated

2. Wire the classes and delete the N55 scan: 2a DONE, 2b open (§8.6).
3. Re-census the sub-τ collapse: DONE with 2a (§8.6).
4. New, with the roadmap's sub-step split: measure whether the §4.5.3 sweep
   removes or reorders members of a class, and move the §4.3.3 kinds ahead of
   it if it does (N81). Measured (§8.5), tried on the patch-loop walk
   (§8.7), DONE on the chain walk (§8.10).

### 8.5 Which pass takes each pair today (census, 2026-11-26)

The same census at two more sites — `after-reloc` (the relocation done,
nothing merged yet: where §4.3.3 removes its points, "during optimization")
and `before-453-sweep` — follows every same-point pair of a Stage-4 run to
the last site that still holds it. Counts are per run (the §4.5.2 loop's
re-runs included): 568 runs on the corpus, 2,210 over the sweep. Print-only;
corpus and sweep unchanged.

| kind at `after-reloc` | corpus | taken before the §4.5.3 sweep | by the sweep | by the scan or the N47 weld after it | reach the update |
|---|---|---|---|---|---|
| `same-curve` | 280 | 42 | 0 | 238 | 0 |
| `curve-end` | 14 | 0 | 0 | 14 | 0 |
| `fig11b` | 36 | 0 | 12 | 24 | 0 |
| `near-curve` | 10 | 0 | 0 | 10 | 0 |

| kind at `after-reloc` | sweep | before the §4.5.3 sweep | by the sweep | by the scan or the N47 weld | reach the update |
|---|---|---|---|---|---|
| `same-curve` | 880 | 250 | 5 (+7 in runs that stopped there) | 597 | 21 |
| `curve-end` | 121 | 0 | 1 | 105 | 15 |
| `fig11b` | 179 | 0 | 78 | 101 | 0 |
| `near-curve` | 11 | 0 | 0 | 11 | 0 |
| `different-faces` | 6 | 0 | 0 | 3 | 3 |

- **§4.3.3's removal is made in three places before the update:** the passes
  ahead of the sweep (the PR-KV9 junction-twin collapse, the moved × minted
  weld, the beyond-corner trim — 15 % of the same-curve pairs on the corpus,
  28 % over the sweep), the N55 scan and the N47 weld behind it, and the
  sub-τ collapse after the update for the pairs that reach it.
- **The §4.5.3 sweep takes a third of the Fig. 11(b) pairs on the corpus and
  44 % over the sweep, and almost no other kind.** An operand vertex and the
  relocated intersection point within roundoff of it have no order along
  their curve, and the sweep reads the pair as a reversal and removes a
  point. That is Fig. 11(b)'s merge made by §4.5.3's rule.
- Pairs also APPEAR after `after-reloc`: 8 `fig11b` and 8 `same-curve` on the
  corpus are first seen at `before-3c` (41 and 24 over the sweep) — a
  removal by the sweep makes two points neighbours that were not.

For the sub-step split (N81): the classes exist as soon as the relocation is
done, the sweep's reading of a same-point pair as a reversal is a reading of
roundoff, and the paper's order puts the removal first. Forming the classes
at `after-reloc` and letting the sweep read each class as one point is the
change to measure; it is its own increment (§8.4 item 4) and it moves which
pass takes 12 corpus pairs and 78 over the sweep, so it is not result-neutral
by construction.

### 8.6 Increment 2a: the classes merged in the scan's place (2026-11-26)

**What landed.** The N55 scan is deleted. At its site, before the update,
`fig11b_vertex_classes` forms the same-point classes and
`collapse::merge_vertex_classes_with_bounds` rewrites every victim onto its
class's survivor in one step: triangles that lose an edge are dropped, and
the opposite-winding pairs the rewrite leaves on one vertex triple are
cancelled once, after every class is applied (within one side label when the
arrangement is whole). A merge can make two survivors neighbours, so the
classes are formed again until none is left; each round removes a vertex.
The survivor is the class's (`reversal::merge_rank`, then position, then
index), so neither the partition nor the result depends on an order of
pairs. The scan's sub-`MIN_FEATURE_SIZE²` triangle test, its `moved` set and
its per-merge membrane cancellation are gone with it.

**Why two steps.** §3.3's form — the classes mapped through the cycles and
`want_bd` of every patch that holds a victim, each such patch rebuilt by the
CDT, a refusal loud — needs the update to accept those patches. Today it
refuses 1,281 of 16,368 patch updates on the d(T) budget (N106), and a
refused patch keeps its old triangles. Under 2b a class touching a refused
patch would stop the build, and a d(T) refusal is decided by rounding on
gear cone patches (N106). So 2a removes the ORDER (the property F0060 and
the 2026-11-25 trial failed on) with the rewrite the scan already used, and
2b replaces the rewrite when N106 is answered (F5b). What stays unfaithful
after 2a is recorded in N55: the merge is an index rewrite ahead of the CDT,
and a survivor keeps its own face record instead of the union of its
class's.

**Measured** (release, 900 s; baselines of commit `1951452d`):

| | before | after |
|---|---|---|
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` moves in one detail string (R0099, on-surface figures at 2e-15) |
| merges at the site, corpus | 294 (245 / 14 / 33 / 2) | 296 (247 `same-curve` / 14 `curve-end` / 33 `fig11b` / 2 `near-curve`) — the two more are F0060's pinch-line ends |
| classes reaching the update, sweep | 38 | 0 |
| sub-τ collapse, sweep | 46 pairs in 10 builds | 5 pairs in 3 builds, all at its Stage-5 site |
| sweep, 1,870 lines | 1,378 OK / 107 ERR | 1,379 OK / 106 ERR |
| seed 6 | 189C / 9E / 2T | the same, no case moved |

- **F0060** is CORRECT with each pinch-line end one point per sheet, read by
  the harness's sheet reading (§8.3). F0058, P0041, R0032 and C0056 are
  CORRECT.
- **Sweep, read line by line.** 41 lines differ. 39 differ in the mesh
  hash, the mesh volume's sixth digit or the distance to the reference
  only (C0044, C0047, C0064, F0056, F0057, F0059 m0/m1, F0060, P0005,
  P0017, P0027, P0037, P0041, P0059, R0050, R0099): bodies, χ and the exact
  volume are identical. The class's survivor is the other vertex of the pair
  in 81 builds, and seven builds gain the merges the scan left to the sub-τ
  collapse or to no pass (C0043 m3, F0055 m2, F0059 m0/m1, P0041 m0, R0032
  m0/m1). P0041 m2 now finishes on the first §4.5.2 run: the scan left one
  pair there, and the loop refined.
- **F0059 m2: ERROR → OK**, at the reference's exact volume.
- **F0059 m3: ERROR → ERROR, another refusal.** Before, the scan left
  three pairs, the run failed two `IllegalIntersection` sites and the loop
  ended unresolved. Now all 13 classes merge, the first run validates, and
  kernel-v2's render gate refuses the result
  (`TessellationFailed … "patch triangle collapsed at render precision"`).
  The output holds, at each of the two points where F0059's two ellipses
  CROSS (equal cylinders, tangent there), two vertices 4.5e-16 and 4.3e-16
  apart, each on two ellipse edges (`KV2_OUT_TWIN_PROBE`,
  `KV2_SUBRES_PROBE`): the two branches pass the point as two touching
  curves instead of crossing at one vertex. No census site holds either
  pair in a class and the sub-τ collapse does not take them, so no mesh
  edge joins them: they are two intersection points of two different
  curves at one position, which neither §4.3.3's same-loop removal nor
  Fig. 11(b) names. The other four builds of F0059 hold one vertex there.
  This is the singular point of a tangent crossing — a customer of the
  degenerate-contact matrix (`docs/kernel_1_0.md` gate 3.7), loud today.

Gates: `cargo test -p yang-rs` 1,528 passed; clippy and fmt clean; the
rewrite tier; CI's always-on harness 683 passed, none failed.

### 8.7 Increment 4 tried on the patch-loop walk (2026-11-26)

**The trial** (one binary, switch `YANG_FIG11B_EARLY`; kept in `git stash`,
"experiment 2026-11-26", not in the tree). The merge of §8.6 also runs at
`after-reloc`, ahead of the junction-twin collapse, the moved × minted weld,
the beyond-corner trim and the §4.5.3 sweep; the merge before the update
stays for the pairs that appear later. A Stage-1 minted junction outranks
every other member as survivor (its bits are its identity across the two
operands, N54).

**Measured against §8.6's state** (`f9da3ccc`):

| | switch off | switch on |
|---|---|---|
| `cargo test -p yang-rs` | 1,528 passed | 1,528 passed |
| corpus | 360C / 0W / 9E / 5EE / 0T | 359C / 0W / 10E / 5EE / 0T — **P0053 CORRECT → ERROR** (`NonManifoldOutput`); P0055 one detail string |
| sweep, 1,870 lines | 1,379 OK / 106 ERR / 11 DIFF | 1,375 / 109 / 12 — P0053's reference and three rotations fail, its fourth is compared with a failed reference; 7 other lines (F0059, P0005, P0055, R0050) differ in mesh hash only |
| merges, corpus | 296 before the update | 385 after the relocation, 18 before the update (P0017, P0020, P0059, R0032, P0055) |
| merges, sweep | 846 | 1,334 and 79 |
| classes at `before-453-sweep` | 284 corpus, 878 sweep | 3 and 19 (made by the passes between) |

So the sweep no longer reads a same-point pair as a reversal, and one case
moves.

**P0053, read.** A gear flank of coplanar faces (A287…A294) cut by a
cylinder (B2). Its natural run fails with the switch off too: the
patch-boundary walk ahead of the sweep stops at vertex 913
(`s6-wedge-walk-not-outgoing`; 913 is a member of a same-point pair at
distance 0), the failure names (B, 2), §4.5.2 refines the cylinder and then
every face, and the second refined run is adopted. With the switch on that
pair is merged and the walk passes. The sweep then removes three points as
reversals; removing 899 and reconnecting to 898 turns the triangle
(899, 900, 890) on A288 — all three vertices on the one intersection curve
— into (898, 900, 890), with 898 lying between 890 and 900 along the curve:
it now lies folded over its neighbour (301, 890, 898), and both carry the
directed edge 890 → 898. The sweep of that date re-derived its loops from
every patch's boundary cycles after each removal (since §8.9 it walks
chains and no patch loop); that walk stops
(`s6-boundary-walk-no-start: vertex 890`) and names (A, 288) alone. A288 is a plane, refining it changes nothing (the same 14 classes at
each of the four density rungs), and the loop ends unresolved. The
boundary-domain certificate names nothing in the build.

**Reading.** The fold is one the §4.4.1 update rebuilds from the patch's
boundary. The STOP came from the sweep's reading of its curves at that
date: the paper walks each intersection curve C (§4.5.3 `:679-689`), and
the sweep read C out of the boundary cycles of every patch, so a patch that
was mid-repair stopped it, and the STOP named only that patch's face. P0053
passed before by accident of which walk stopped first (the earlier STOP
happened to name a curved face). The answer is §8.9: the sweep walks chains
and leaves patch loops to the update. On that walk increment 4 holds every
case and is landed (§8.10).

### 8.8 The sweep's curves read as chains of intersection edges: census (2026-11-26)

**The reading** (`stage4_chains::IntersectionEdges`, print-only beside the
sweep; `YANG_CHAIN_CENSUS=<file>`). An intersection edge is a mesh edge with
a triangle of each operand on it. A curve C is the chain of such edges one
face of A and one face of B share; it ends where that pair has one edge at a
vertex, or more than two. The reading uses the triangles' face attribution
only: no patch, no boundary walk, no surface type. An edge of one operand
lying in a face of the other is an edge of two curves.

**Measured** (kernel of `f9da3ccc` plus the census; corpus `results.json`
and all 1,870 sweep lines identical to §8.6's):

| | corpus | rotation sweep |
|---|---|---|
| cases that reach the sweep / sweep calls | 179 / 564 | 180 (882 lines) / 2,184 |
| intersection edges in the sweep's loops / in the chains | 117,628 / 114,644 | 461,195 / 447,002 |
| edges only the loops hold / only the chains hold | 3,720 / 736, in 15 cases (24 calls) | 17,572 / 3,379, in 17 cases (72 calls) |
| removals | 2,355 | 11,914 |
| — at an interior point of a chain, joined along a chain edge | 2,272 | 11,500 |
| — the two overtake arms, on an edge of one operand | 83, in 18 cases | 383, in 26 cases |
| — a §4.5.3 test on an edge of one operand | 0 | 31 (C0043, two rotations) |
| reversals the 2·d_ε gate leaves, all at interior points of a chain | 48 | 220 |
| at the fixed point, positions the sweep reads as points between C's endpoints: chain interior / off the chains / at a branch | 175,378 / 5,888 / 0 | 661,400 / 27,803 / 2 (R0070) |
| positions the sweep reads as endpoints and the chains as interior | 63, in 7 cases | 1,206, in 21 cases |

**The disagreements, read** (census detail lines on the 15 corpus cases and
C0043; each names the surfaces Phase A carries on the edge and the face of
every triangle on it).

- *Edges only the loops hold* (13 cases): both triangles on the edge belong
  to B — the edge is a crease of B — and Phase A names it A × B. One of B's
  two faces there is a plane that `merge_same_plane_patches` (PR-YR27) has
  merged with A's coplanar face, and the merged patch carries A's name. The
  5,888 off-chain positions and C0043's 31 removals are on these edges.
- *Edges only the chains hold*: one triangle of A and one of B, and no
  Phase-A incidence at all (13 cases) — the seam inside such a merged plane,
  which the merge makes patch-interior; or Phase A names one operand alone
  (P0029, R0015); or two triangles of each operand with nothing dropped
  between them (P0020, one edge) — the faces touch along the edge without
  crossing.
- *Endpoints*: where the sweep ends C and the chain runs through, the vertex
  is a Stage-1 mint or carries a third surface (`curve_endpoint_ranked`).

So on every case with no coplanar merge the two readings hold the same
edges, and every §4.5.3 removal is at an interior point of a chain.

**What the sweep took from this (§8.9).** It does not walk the face-pair
chains. It walks chains of patch-boundary edges, which keep four things the
face-pair chains do not hold:

1. *The overtake arms* (matrix 4.5.3-12) act on an edge of ONE operand — a
   relocated junction that passed points of that operand's own boundary
   curve (18 corpus cases). Those edges bound a patch and are chained too.
2. *Endpoints*: a mint or a third surface ends C though the face pair does
   not change; the endpoint rule (`curve_endpoint_ranked`) runs on the
   chains unchanged.
3. *Incidence and curves*: the surfaces and the typed curve of each edge are
   Phase A's.
4. *The coplanar merge*: a merged plane is one patch, as in Phase A.

The face-pair chains stay as the census reading.

### 8.9 The sweep walks chains (landed 2026-11-28)

**What the sweep reads** (`stage4_correct/reversal.rs::curve_chains`). The
patches are Phase A's — the same flood fill and coplanar merge — and so are
the edge incidence and `build_intersection_curves`, so the merged planes of
§8.8 and the overtake arms keep what they had. An edge is on a patch's
boundary when the patch's triangles along it do not cancel in direction (one
triangle, or a fold's two on one side). A CHAIN is the run of boundary edges
one set of patches shares, between the vertices where that set has one edge
or more than two (`stage4_chains::chains_by`); a run that returns to its
start is a closed ring. A chain is read when one of its patches has an
intersection edge somewhere on its boundary, which brings in the operand's
own edges beside each curve, where the two overtake arms act. The chains are
read again after every removal. No patch boundary is walked as a loop; the
`compute_phase_a` call is gone from the sweep, on the kept mesh and on the
full arrangement (whose overlap-sheet incidence is
`reduce_overlap_incidence`, shared with Phase A).

**The test is per site.** A site whose two edges are one planar conic
(`geom::curve_plane`, no curve-variant list) or one straight run takes
Fig. 15's angle band. Before, a conic site took the band only on a patch
loop that was all conic and exact parameter order on any other loop, so one
site could take both. Parameter order stays on a conic stored with opposite
normals on the two edges and on surface-pair curves; the progression sign
stays on untyped pair chains (matrix 4.5.3-07).

**The removals, read call by call.** `YANG_CHAIN_CENSUS` prints the mesh's
identity per sweep call, so one call is compared across the two builds. On
the corpus (179 cases reach the sweep; 568 sweep calls):

- 138 cases make the same removals in the same order. 31 make the same
  removals in another order, or under the band where parameter order made
  them before.
- 5 cases make the same number at other points (P0029, P0044, R0016, R0050,
  R0070): the chain is walked from its other end, and the paper's "remove
  its next point" then takes the points on the other side of the reversal
  (R0070: a run of ten collapses onto its far end instead of its near one).
  The walk's direction is §8.13's.
- 5 cases make more (P0020 15 → 73, P0053 5 → 28, R0061 2 → 20, P0055 3 → 6,
  P0007 4 → 8). In P0020, P0053, R0061 and P0055 the extra removals are all
  in one sweep call each, on a mesh the patch-loop walk refused outright
  (`NonManifoldOutput` from `patch_boundary_cycle`, before any point was
  tested): 58, 23, 18 and 3 reversed points the sweep now corrects. In the
  first three the build still fails later and §4.5.2 refines to the same
  next mesh as before; in P0055 the builds after it differ. P0007 is the
  walk direction (one curve entered from its other end), after which its
  builds differ.

**Measured** (kernel of this commit against the one before):

| | before | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,537 passed | 1,544 passed (7 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; three detail strings (F0064's stop lists 2 unresolved reversals for 4; P0007, P0055) |
| rotation sweep, 1,870 lines | 1,379 OK / 106 ERR / 11 DIFF | 1,383 / 102 / 11 — C0058 under one rotation and P0020 under three go ERR → OK; 11 lines differ in hash, mesh volume or deviation only (C0058 ×3, P0007 ×5, P0055 ×2, R0026); none is worse |
| test removals, corpus | 2,272: 50 by the angle band, 2,219 by parameter order, 3 by progression | 2,376: 812 by the angle band (613 on ellipses, 124 hyperbolas, 66 circles, 9 straight runs), 1,561 by parameter order — every one on a surface-pair curve — and 3 by progression |
| test removals, rotation sweep | 11,531: 185 by the angle band, 11,324 by parameter order, 22 by progression | 11,899: 6,024 by the angle band (4,664 on ellipses, 1,112 hyperbolas, 225 circles, 23 straight runs), 5,853 by parameter order — every one on a surface-pair curve — and 22 by progression |
| overtake removals | 83 corpus, 383 sweep | 85 (P0007, P0055) and 394 |
| curve points walked at the fixed points, corpus | 175,378 | 96,779: a point is walked once, not once per patch loop through it |
| prospector seed 6, 200 documents | 189C / 9E / 2T | the same, no document moves |

Every test removal is at an interior point of a face-pair chain of §8.8:
2,376 of 2,376 on the corpus, 11,868 of 11,899 over the rotation sweep (the
other 31 on C0043 under two rotations, as before).

**Pins.** `tests_unit/s453_curve_chains.rs`: a curve is one chain from end to
end; a patch whose boundary is not a loop is read like any other, and the
sweep corrects a reversal on it; a run that returns to its start is a closed
ring; `reduce_overlap_incidence`.

**Open here.** A conic stored with opposite normals on a site's two edges
still takes parameter order (no corpus removal). The walk direction of a
chain is §8.13; the early merge of §8.7, whose P0053 stop was the patch-loop
walk, is §8.10.

### 8.10 Increment 4: the classes merged right after the relocation (landed 2026-11-28)

**What runs** (`stage4_correct.rs::merge_same_point_classes`). §4.3.3 removes
too-close points "during optimization" (`:535-536`). The merge of §8.6 runs
as soon as the relocation is done — ahead of the junction-twin collapse, the
moved × minted weld, the beyond-corner trim and the §4.5.3 sweep — so the
sweep meets each class as one point and never as a reversal. It runs a
second time where it ran before, ahead of the update, for the classes the
passes in between leave: a collapse can join two points of one class by an
edge. A Stage-1 minted junction outranks every other member as survivor
(closed form, never moved; its bits are its identity across the two
operands, N54).

**Measured** (kernel of this commit against §8.9's):

| | §8.9 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,544 passed | 1,545 passed (1 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,383 OK / 102 ERR / 11 DIFF | the same, no line changes status; 6 differ in mesh hash only (F0059, P0005, P0020 ×3, R0050) |
| merges | 296 ahead of the update on the corpus, 846 over the sweep (measured at §8.6) | 334 after the relocation and 33 ahead of the update; 1,085 and 167 over the sweep |
| classes at `before-453-sweep` | 284 corpus, 878 sweep (§8.6) | 3 (P0017, P0055, R0061 — formed by the passes in between) and 19 |
| §4.5.3 removals | corpus 2,376 by the tests, 85 by the overtake arms; sweep 11,899 and 394 | corpus 2,375 and 71 (fewer in P0005, P0007, P0017, P0018, P0028, P0037, P0055, P0059; one or two more in P0020, R0061); sweep 11,836 and 306 |
| prospector seed 6 | 189C / 9E / 2T | the same, no document moves |

P0053, the case that stopped in §8.7, is CORRECT.

**What the passes ahead of the sweep still take** (`pass-took` lines of
`YANG_FIG11B_CENSUS`, corpus): the junction-twin collapse 8 vertices in 3 cases (F0058 2, F0059 4, F0060 2), the moved × minted weld 29 in 7 (P0005, P0007, P0017, P0020, P0053, P0055, R0061), the beyond-corner trim 464 in 14; over the rotation sweep 30, 147 and 2,693. A trial with the junction-twin
collapse and the moved × minted weld both left out (one binary, switches
since removed) failed `c0058_authored_geometry_union_mints_its_tangent_points`
and turned F0058 into a loud `NonManifold` ERROR; every other corpus case
held. So the junction-twin collapse keeps customers the classes do not
cover — exact twins of one junction in the tangent-crossing family (F0058,
F0059, F0060, C0058) — and the weld's band is wider than a class
(`TAU_MODEL·(1 + scale)`); neither is retired here. §8.11 reads the two apart.

**Open.** The two passes above; the second run of the merge (it takes what
later collapses join); the sweep's own removals of a Fig. 11(b) pair, now
only where a pass in between forms one.

### 8.11 The passes between the merge and the sweep, read apart; the junction-twin collapse retired (landed 2026-11-28)

**Method.** The junction-twin collapse and the moved × minted weld were
each switched off in one release binary (temporary switches, deleted), and
every pair a weld takes was printed (`weld-pair`: distance, one point
within roundoff or not, a mesh edge between the two or not), with the
vertex copies the Stage-4 entry split makes (`entry-pinch-split`).

| switched off | `cargo test -p yang-rs` | corpus | rotation sweep |
|---|---|---|---|
| the junction-twin collapse | 1,545 passed | F0058 → ERROR (kernel-v2 `NonManifoldVertex` at the pinch) | F0058: its reference and all four motions |
| the moved × minted weld | `c0058_authored_geometry_union_mints_its_tangent_points` fails | byte-identical | C0058: all four motions → ERR |
| the junction-twin collapse, with the entry split kept to line pinches | 1,545 passed | byte-identical | (the landed code, below) |

**The junction-twin collapse had two populations, and neither needs it.**

- *Point-pinch copies of the entry split* (F0058 2, F0060 2). The Stage-4
  entry split exists for the LINE pinch (spec `yang_tangency_pinch_split.md`
  §0a), but it also separated every vertex whose star is two closed fans.
  The junction arm relocated both copies to one point, the collapse made
  them one vertex again, and the (4a2) split separated them a second time.
  With the collapse off and nothing else changed the entry copies reach
  kernel-v2 as one non-manifold vertex (F0058). The entry call now splits
  a vertex only when one of its edges holds four triangles, so a point
  pinch is one vertex — one point of both curves through it — until (4a2).
  F0060's entry split makes 10 copies for 14.
- *Exact twins no mesh edge joins* (F0059, two pairs a run). The weld after
  the sweep takes them (`weld-pair`, d = 0).

**The moved × minted weld stays, and its customer is not its band.** Its 28
corpus pairs are two populations:

| pairs the weld takes (corpus) | ahead of the sweep | after the sweep |
|---|---|---|
| one point within roundoff, no mesh edge between them | 22 (17 onto a minted junction): P0005, P0020, P0053, P0055, R0061 | 8: F0059, P0061, P0062, R0050 |
| 1e-9 to 1e-7 apart, a mesh edge between them | 5, and 1 more with no edge: P0007, P0017 | 39: P0007, P0017, P0048, R0019, R0061, R0085 |

No pair is one point AND joined by an edge: the classes take all of those.
C0058 is the first row. At each of its two tangent points the relocation
puts a second vertex on the minted one (2.3e-16 and 2.1e-16 away) with no
mesh edge between them; left there, a removal of the sweep joins the two by
an edge, and that edge cannot be typed (`AmbiguousCurve`: both ellipses pass
through its one point).

**What this says about the classes.** §4.3.3 removes a point "too close to
another point on the same loop" (`:535-536`). The classes read the two ends
of a mesh edge (§3.1 item 1, Fig. 11(b)'s "endpoint p of the split edge"),
which is narrower: two points of one loop at one position with other points
of the loop between them are not read. That is the weld's first row, and it
is why the weld cannot retire into the classes as they stand.

**Landed** (kernel of this commit against §8.10's): the collapse deleted,
the entry call restricted.

| | §8.10 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,545 passed | 1,546 passed (1 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,383 OK / 102 ERR / 11 DIFF | 1,383 OK / 103 ERR / 10 DIFF: one line moves, F0060 under motion 2, from a quiet three bodies for four to a loud `LocalRefinementRequired` — what its other three motions already report |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

F0060 under motion 2 is the line pinch moved rigidly. Rotated, the pinch is
not handed over as §0a's chain of four-triangle edges: the entry call made
4 copies there, 3 of them at vertices with no four-triangle edge (of its
two such edges one carries the certificate and one fails it), and the build
came out as three
bodies, one cap a whole disc (`docs/yang_tail_triage.md`, 2026-11-15). With
the entry call kept to line pinches it makes 1 copy and the sweep does not
settle.
The ruled answer is four bodies (§8.3), so the quiet line was a wrong count
and the loud one names the open customer: a line pinch that is not handed
over as an exact chain (kernel 1.0 gate 3.7, tangency along a curve).

The first row is read by the paper's own statement in §8.12. The second
row is N47's band; §8.14 retires the weld's call after the sweep.

### 8.12 The classes read the intersection loop; the weld ahead of the sweep retired (landed 2026-11-28)

**Census** (print-only, a scratch build of §8.11's kernel; not landed).
Every pair of vertices that is one point within the band, holds an
intersection point, and that no mesh edge joins was printed at the four
census sites with its place along the intersection curves: on one chain of
the §4.5.3 sweep, on one connected run of intersection edges, on two runs,
or with one end on no intersection edge — and, for a connected pair, the
fewest edges between the two and how far that run strays from the point.

| the weld's same-point pairs no mesh edge joins | corpus | rotation sweep |
|---|---|---|
| ahead of the sweep, both on one connected run of intersection edges | 21 | 117 |
| ahead of the sweep, one end on no intersection edge | 1 (P0053) | 4 |
| ahead of the sweep, on two runs | 0 | 0 |
| after the sweep, on one run | 4 (F0059) | 21 |
| after the sweep, on two runs or one end on none | 4 (P0061, P0062, R0050) | 12 |

None of the pairs ahead of the sweep is joined through vertices that are
the same point: the two are 2 to 33 edges apart along the run on the
corpus, and the run between them leaves the point by more than 1e-7 in
every case, by more than 1e-4 in 19 of the 21. C0058's same-point pairs
under rotation are 3 to 8 edges apart, on one chain or across two.

**What the pairs are (P0005, read triangle by triangle).** A cylinder B2
passes through three creases of a gear, between faces A118 … A121. Each
crossing is a Stage-1 minted junction, and the mints are joined corner to
corner by one intersection edge per face: the curve A119 × B2 is the edge
from the mint on crease A118/A119 to the mint on A119/A120. The arrangement
holds a second strand of A119 × B2 beside it — a lens of two A119 triangles
with B2 on both sides, four vertices. The relocation puts each of them on
the one curve A119 × B2: the two tips of the lens land on the two mints
(1.4e-13 and 7.8e-13 away), and its two middle vertices land beyond the
second mint, on the curve past the end of the face. So the same curve is
covered three times, the tips are one point of the loop with the mints
although 5 and 12 edges of the loop lie between them, and the middle
vertices are solutions outside one parameter domain. The weld took the
tips; the beyond-corner trim (N112) takes the middle vertices. In the
paper the first is §4.3.3's removal and the second is its Case-IV rule-out
(`:528-536`).

**The reading.** §4.3.3 (`:535-536`): "we remove a point if it is too
close to another point on the same loop". The loops are the mesh
intersection's (§4 overview, `:303-309`: "the intersection loops from the
triangle meshes are mapped back to the B-Rep models"). So:

- an *intersection edge* is a mesh edge with a triangle of each operand;
- an *intersection loop* is a connected run of intersection edges;
- two intersection points that are one point within the band (§3.2's band,
  the owner's ruling of 2026-11-25) and lie on one loop are one class,
  whether or not a mesh edge joins them.

Fig. 11(b)'s pairs — an operand's vertex and the intersection point beside
it — are still the two ends of a mesh edge ("an endpoint p of the split
edge"). `stage4_fig11b::same_point_classes` forms both; one union-find, one
survivor rule (§3.2).

**At a line pinch.** The Stage-4 entry split holds one copy of each vertex
of a line pinch per sheet (`yang_tangency_pinch_split.md` §0a; owner ruling
2026-11-26). The loop passes such a point once per sheet, at one position,
so the reading above does not apply between the copies: two vertices of one
pinch point are never put in one class by it. A point of the loop that
lands on a pinch point (P0053: the tips of three lenses land on minted
junctions that are pinch points) joins one sheet's vertex — the first in
index order, which is the vertex the copies were made from. The paper has
no sheets; which sheet takes the point is this kernel's choice, signed by
the owner with the reading of "loop" on 2026-11-28 (ledger N55). C0056, F0055, F0060, P0053 and R0016 hold
a pinch vertex and its copy at one position at the sweep's entry on the
corpus (9 pairs), and none is merged.

**Retired:** the call of the coincident-vertex weld ahead of the §4.5.3
sweep (the "moved × minted" weld, `stage4_correct.rs`). Its same-point
pairs are classes now; its six band pairs on the corpus (P0007, P0017; 1e-8
to 1e-7 apart) had no customer ahead of the sweep (§8.11's table); the
Stage-5 sub-resolution collapse takes the segment between them (§8.14).

**Landed** (kernel of this commit against §8.11's):

| | §8.11 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,546 passed | 1,550 passed (4 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; in `results.json` one detail string moves (F0060) |
| rotation sweep, 1,870 lines | 1,383 OK / 103 ERR / 10 DIFF | 1,386 OK / 102 ERR / 8 DIFF: F0059 under motion 3 ERROR → OK, F0055 under motions 0 and 1 quiet mismatch → OK; three more lines change hash only (F0060 ×1, P0005 ×2); none worse |
| class merges, corpus | 334 after the relocation, 33 ahead of the update | 396 and 9; 88 of them between two vertices no mesh edge joins, in 9 cases |
| class merges, rotation sweep | 1,209 and 160 | 2,236 and 44; 951 between two vertices no mesh edge joins, in 18 cases |
| the weld ahead of the sweep | 28 pairs corpus | deleted |
| the weld after the sweep, corpus | 39 band pairs, 8 same-point pairs no edge joins | 43 band pairs, 3 same-point pairs (P0061, P0062) |
| the weld after the sweep, rotation sweep | — | 322 band pairs, 9 same-point pairs (P0045, P0061, P0062) |
| beyond-corner trim, vertices taken | 464 corpus, 2,693 sweep | 481 and 3,255 |
| a pinch vertex merged with its copy | — | none, corpus or sweep |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

F0059 under motion 3 is §8.6's named customer: at each point where its two
ellipses cross, one vertex per branch, a few 1e-16 apart, that no mesh
edge joins. The two branches are one connected run of intersection edges, so
each pair is one class (2 such merges in that build) and the build is the
unmoved body. F0055 under motions 0 and 1 came out with Euler
characteristic 2 for the unmoved 3; 8 and 5 same-loop merges are made in
those builds and the count is the unmoved one.

**Open.**

- P0061, P0062 and R0050 hold same-point pairs on two loops, or with one
  end on no intersection edge; no Stage-4 pass takes them (§8.14).
- The lens's middle vertices are still taken by the beyond-corner trim
  (N112), not by a rule-out of a solution outside a parameter domain.
- On the full arrangement a common-surface sheet holds triangles of both
  operands throughout, so its interior edges are intersection edges by the
  definition above; the production path runs on the kept mesh, where they
  are not present.

### 8.13 The direction of the walk along a chain (landed 2026-11-28)

**The paper.** "For a reversal point p_r, we remove its next point and
reconnect the curve" (`:746-751`): which point is next depends on the end C
is walked from, and §4.5.3 names no end. It names one direction along C —
the exact tangent `t_pr = n_A,pr × n_B,pr` — and says "if p_b, p_r, and p_n
progress along the intersection curve in sequence, t̃_pr is close to t_pr"
(`:736-742`). The band of the test (45° to 135°) reads the same from both
ends, so only "next" needs the direction.

**The reading (signed by the owner 2026-11-28; ledger N29).** The sequence along C is the one
`t_pr` points along, with `n_A` the normal of A's surface and `n_B` of B's.
On a transversal curve `n_A × n_B` never vanishes, so every chain of
intersection edges of one surface pair has one such direction end to end.

**The code.** `reversal.rs::chain_runs_along_tangent` takes the sign of
`Σ (q − p) · (t(p) + t(q)) / 2` over the chain's edges `p → q` that are
intersection edges of one surface pair; the edges of a reversal cancel
against the ones they double, so a chain with reversed points still has its
curve's direction. `curve_chains` turns a chain listed against it (a ring
keeps its first vertex). A chain has no direction when none of its edges is
such an edge (an operand's own edge, read for the overtake arms) or when
the sum is within Yang §5's angular tolerance of zero per unit length (the
two surfaces tangent along it); it is then walked from its lowest-numbered
end as before.

**Measured** (kernel of this commit against §8.12's; `YANG_CHAIN_CENSUS`
prints the four counts per sweep call):

| | corpus (568 sweep calls) | rotation sweep (2,221 calls) |
|---|---|---|
| chains listed along the tangent already | 7,484 | 30,937 |
| chains turned round | 5,352 | 25,142 |
| chains with an intersection edge and no direction | 625, in 10 cases | 2,995 |
| chains of an operand's own edges | 19,717 | 67,190 |
| removals | 2,412 for 2,414 | 12,091 for 12,070 |

| | §8.12 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,550 passed | 1,554 passed (4 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,386 OK / 102 ERR / 8 DIFF | the same; no line changes status, 7 change hash, mesh volume or deviation (P0041 ×4, P0045 ×2, R0026) |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

Of the 54 corpus cases that make a removal, 42 make the same removals in the
same order, 3 in another order, 8 the same number at other points (P0020,
P0029, P0034, P0044, P0055, R0032, R0050, R0070), and R0026 makes 8 for 10.

**The other direction, on the same binary** (a temporary switch, deleted):
walked against the tangent, the corpus and the sweep hold the same counts
with no line changing status — one detail string (P0007) and 10 sweep lines
in hash or mesh volume (P0007 ×5, R0026, R0050 ×4). No case decides between
the two directions.

**Open.** Which chain is read first (by patch set, `chains_by`) and the
vertex a ring with no endpoint starts at are still vertex numbering.

### 8.14 The weld's call after the sweep retired (landed 2026-11-28)

**Method.** The one call of the coincident relocated-vertex weld left
(§8.12) was switched off in one binary (a temporary switch, deleted).

| the weld's call after the sweep | on | off |
|---|---|---|
| pairs it takes, corpus | 43 band pairs (1e-9 to 1e-7 apart, joined by a mesh edge), 3 same-point pairs on two loops | 0 |
| pairs it takes, rotation sweep | 322 and 9 | 0 |
| `cargo test -p yang-rs` | 1,554 passed | 1,554 passed |
| corpus `results.json` | — | byte-identical |
| rotation sweep, 1,870 lines | — | every line identical, hash included |

**Who takes the band pairs.** A band pair is two consecutive points of one
chain closer than the model tolerance `TAU_MODEL·(1+scale)`. The Stage-5
sub-resolution collapse (`collapse_subresolution_intersection_segments`,
ledger N56) takes the segment between two such points at the same band
under the same containment rule. Read on R0085 (20 pairs), R0019 (11) and
P0007 (5): its probe prints two more lines per pair without the weld (40,
38 and 10 lines for 0, 16 and 0). Stage 4 leaves with the points in place
(R0019's first build: 12,968 triangles for 12,964), and the mesh is the
same from that collapse on. The same-point pairs on two loops (P0061 ×2,
P0062) are in builds whose result is the same without the weld; the step
that makes them one vertex was not read.

**Landed** (kernel of this commit against §8.13's): the call and its block
are deleted; `weld_coincident_relocated*` is test-only, for its pins.
Ledger N47 RESOLVED (debt 76).

| | §8.13 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,554 passed | 1,554 passed |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,386 OK / 102 ERR / 8 DIFF | every line identical |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

**What it leaves.** §4.3.3's removal is made by the same-point classes at
the roundoff band, right after the relocation, and by the sub-resolution
collapse at the model tolerance, at Stage 5 — after the §4.4.1 update, not
during optimization (N56, N81). The owner's ruling of 2026-11-25 reads "too
close" as the same point within roundoff and leaves a wider threshold to a
later, separately measured increment; the sub-resolution collapse is that
wider threshold as it stands today.

### 8.15 The beyond-corner trim retired (landed 2026-11-28)

The trim was the one pass left between the class merge and the §4.5.3
sweep, and the item was to make it the paper's out-of-domain rule-out
(§4.3.3, `:528-532`). Read take by take, it was not a rule-out.

**Method.** A print-only census in the kernel of §8.14 (deleted) printed,
for every collapse the trim made, whether the vertex was past the mint's
plane before its relocation and whether its relocation step crossed a
crease of a face it carries (`boundary_crease_crossed`, the test of the
T2 certificate). Then the trim was limited to the second kind, and switched
off, in one binary (switches deleted).

| what the trim took, corpus | collapses | cases |
|---|---|---|
| a vertex past the mint's plane before it was relocated | 427 | P0020 271, P0053 123, P0044 14, P0058 8, P0029 3, P0047 2, P0052 2, P0055 2, P0051, P0054 one each |
| a vertex its relocation step carried past the plane (every one a crease-crossing step) | 27 | R0061 19, P0005 5, P0055, P0057, R0016 one each |

The first row is points of the mesh intersection. In P0020, P0053 and
P0044 all 408 carry the face of the plane they lie on: read on P0020, `v280`
carries cylinder A2 and plane B86 and lies on their curve between the mints
on creases B85/B86 and B86/B87 — inside its face on both operands. The trim
collapsed it onto a mint because its verdict, resolved from the pierce-time
convexity and the boolean operation, allowed a collapse past that mint's
other plane. Why the verdict allowed it there was not read; the paper has
no step that reads the operation.

| | trim on | limited to the second row | off |
|---|---|---|---|
| corpus `results.json` | — | byte-identical | byte-identical |
| rotation sweep, 1,870 lines | 1,386 OK / 102 ERR / 8 DIFF | no status moves; 10 lines differ in hash | no status moves; 15 lines differ in hash, mesh or geometry distance (P0005, P0020, P0058, five each) |

**Who takes the second row.** The paper's own steps.

- R0061 (19): the §4.5.3 sweep makes 32 removals for 13. A point its step
  carried past a junction along the curve is a reversed point of its chain
  (`:746-751`).
- P0005 (5): the natural density records a failure (a degenerate triangle,
  `RelocationDiverged`), the first refinement fails again and the §4.5.2
  loop adopts at the second (`YANG_452_PROBE`); 4 sweep calls for 2, 16
  removals for 0, 5.0 s for 4.1 s.
- P0057 (1): the boundary certificate reads the step in the natural run
  (T2: `v22 left B:5 across edge 29`) and the §4.5.2 loop adopts at its
  first refinement, as it did before for another reason (an over-covered
  edge the trim left).
- R0016: 4 removals for 3. P0055 builds without a failure and with the same
  sweep removals; what takes its one point was not read.

P0020's natural run records one failure for two: the non-manifold mesh it
stopped on with the trim (13 over-covered edges) was made by the trim, and
the region the loop refines is 6 faces of B for 34.

**Landed** (kernel of this commit against §8.14's): `trim_beyond_corner_phantoms*`
and its call are deleted, with the per-mint plane data only it read
(`PierceProvenance`, `MintProvenance`, `resolve_trim_beyond`,
`owner_trim_planes`); the Stage-1 mints reach Stage 4 as a set of
positions. Its 10 unit tests are deleted with it
(`tests_unit/p3b_beyond_corner_trim.rs`). Ledger N112 RESOLVED (debt 75).

| | §8.14 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,554 passed | 1,544 passed (the 10 deleted) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,386 OK / 102 ERR / 8 DIFF | the same counts, no status moves; 15 lines differ in hash, mesh or geometry distance |
| §4.5.3 removals, corpus / sweep | 2,412 / 12,091 | 2,453 / 12,274 |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

**The folds.** The lapping triangles `rebuild_patch_folds` replaced inside the update
(ledger N2, 2026-11-24) were the trim's. On the kernel before, the part rebuild ran on P0020 unmoved and under each
of the four rigid motions, and was refused once on R0050 under one motion
(a natural run the loop discards). Now it rebuilds nothing on the corpus or
the rotation sweep; R0050's refusal is unchanged. `rebuild_patch_folds` has
no customer on those two nets (seed 6 was not censused); retiring it is its
own increment.

**What it leaves.** Nothing runs between the class merge and the §4.5.3
sweep. A step that leaves its face is read after Stage 4 by the T2
certificate and goes to the §4.5.2 loop (N65, N66); making that the
paper's collection during optimization (`:652-656`) and the Case-IV
rule-out are F3's.

### 8.16 The removal at the model tolerance moved into optimization (landed 2026-11-29)

§4.3.3 (`:535-536`): "During optimization, we remove a point if it is too
close to another point on the same loop." Two passes are this sentence: the
same-point class merge, at roundoff (the ruled threshold, §1), and the
sub-resolution collapse at the model tolerance `TAU_MODEL·(1+scale)` (N56,
unsigned), which ran at Stage 5 — after the §4.5.3 sweep and after the
§4.4.1 update. This section moves the second to the first one's place. It
does not touch the band.

**Method.** One release binary with a temporary switch (deleted) ran the
collapse at Stage 5 as before, at both sites, or in Stage 4 only, and
printed each removal with its site. Counts are sums over every Stage-4 run
of a case, the natural-density runs the §4.5.2 loop discards included.

| corpus removals | at Stage 5, as before | at both sites | in Stage 4 only (landed) |
|---|---|---|---|
| builds with a curved intersection, in Stage 4 | — | 284 (18 cases) | 284 |
| builds with a curved intersection, at Stage 5 | 254 (14 cases) | 1 (P0007) | — |
| builds whose intersection curves are all lines, at Stage 5 | 28 (7 cases) | 28 | 28 |
| corpus `results.json` | — | byte-identical | byte-identical |
| rotation sweep, lines whose status moves | — | 0 | 0 |
| rotation sweep, lines differing in hash only | — | 6 (R0095 ×5, R0070 ×1) | 11 (those, and P0007 ×5) |

**What the Stage-4 site takes that Stage 5 did not.** 30 removals in eight
cases (R0070 14, R0095 5, R0091 3, P0017 2, P0020 2, R0019 2, P0047 1,
R0061 1), and one in P0007 (8.518e-8): pairs that are within the band when
the relocation is done and are gone by Stage 5. Whether a pair was in a run the loop discards or was
taken by a §4.5.3 removal first was not read pair by pair; the emitted
B-Rep differs in R0095 and R0070 only (hash; status, mesh size and
geometry distance the same).

**What Stage 5 took that the Stage-4 site does not.** Two pairs, both in
P0007 (five removals at either site, three of them the same). The §4.5.3
sweep removes a reversed point beside a corner, and that joins the corner
to the next two points of the curve, 5.310e-8 and 9.796e-8 from it; Stage 5
took both into the corner. Stage 4 reads the curve before that edge exists:
it merges the two points with each other (4.486e-8), and the one left is
9.796e-8 from the corner when Stage 5 comes. No step of the paper removes a
point after §4.5.3 for being close; the pair stays, and P0007's result is
the same (its hash differs, unmoved and under each of the four motions).

**Builds with no optimization.** A build whose intersection curves are all
exact lines enters neither Stage 4 nor the construct pass (`has_conic`,
`stage5_topology.rs`), so it has no relocation, no sweep and no update for
the removal to be ahead of. Its 28 corpus removals (F0069 8, F0072 8,
R0012 4, R0098 3, P0060 2, R0076 2, R0081 1) are made at the driver, as
before.

**Landed** (kernel of this commit against §8.15's):
`remove_model_tolerance_curve_points` reads the curves from the mesh
(`curve_chains`) and is called in Stage 4 right after the same-point merge;
the Stage-5 call runs only for a build that did not enter Stage 4.
| | §8.15 | now |
|---|---|---|
| `cargo test -p yang-rs` | 1,544 passed | 1,548 passed (4 new) |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same; `results.json` byte-identical |
| rotation sweep, 1,870 lines | 1,386 OK / 102 ERR / 8 DIFF | the same counts, no status moves; 11 lines differ in hash only (P0007 ×5, R0095 ×5, R0070 ×1) |
| prospector seed 6 | 189C / 9E / 2T | the same; no document changes category or signature |

Rewrite tier and always-on harness (689 passed) green; WASM rebuilt.
`YANG_REPAIR_CENSUS` counts the removal per site
(`s433_model_tolerance_removal_s4`, `_s5`).

**What it leaves.** The band. "Too close" is ruled as one point within
roundoff (§1); the removal at `TAU_MODEL·(1+scale)` is wider, and its
reading as the paper's d_p is signed by the owner (2026-11-30, N56). With both removals at one site, what the wider band is
needed for can be measured by switching it off there. The lines-only
builds' removal is not an optimization step of the paper's.

### 8.17 The band of the removal at the model tolerance, measured (2026-11-29; nothing landed)

**Method.** One release binary of §8.16's kernel with a temporary switch
(deleted): the removal at `TAU_MODEL·(1+scale)` on as landed, off for the
builds that enter Stage 4, or off for every build. One line per removal.

**What it takes.** 312 corpus removals in 25 cases (284 in Stage 4, 28 at
the Stage-5 driver). 275 join two points that carry the same two surfaces,
37 join a two-surface point and a three-surface corner (the corner's
position is kept). By distance: 1 in
the 1e-10 decade, 17 in 1e-9, 263 in 1e-8, 28 in 1e-7, 3 above (cases far
from the origin, where `1+scale` widens the band); none is within the
same-point band.

| the removal | `cargo test -p yang-rs` | corpus | rotation sweep |
|---|---|---|---|
| on (landed) | 1,548 passed | 360C / 0W / 9E / 5EE / 0T | 1,386 OK / 102 ERR / 8 DIFF |
| off where Stage 4 runs | 1,548 passed | 356C / **1W** / 12E / 5EE / 0T | 1,377 OK / 111 ERR / 8 DIFF; two reference builds more in error |
| off everywhere | 1,548 passed | the same file as the row above | not run |

The four corpus cases, with the removal off:

- **P0007 — WRONG.** The body is emitted; 112 of its 38,734 render
  triangles are degenerate (`no_degenerate_triangles`). All four of its
  motions stop loudly.
- **P0005, R0085 — ERROR**, kernel-v2 `TessellationFailed`, "patch triangle
  collapsed at render precision". P0005 fails under all four motions too,
  R0085 under the one motion that passed (its other three stop already).
- **R0019 — ERROR**, kernel-v2 `TessellationFailed`, "patch triangle below
  render resolution (area < 1e-12, height < 4 f32 ulps)". Its five sweep
  lines hold with other hashes; why the sweep's build of it passes was not
  read.

No kernel test reads the removal's effect on a whole build: the suite is
the same with it off.

**The lines-only builds.** With the removal off for them as well the corpus
file is byte-identical to the row above: their 28 removals (F0069, F0072,
R0012, R0098, P0060, R0076, R0081) change no corpus result. That is not a
"no customer" finding — the rotation sweep and seed 6 were not run in that
mode.

**What the paper gives.** §4.3.3 does not say how close is "too close"
(`:535-536`). §5 says "The distance tolerance in our paper is uniformly set
to d_p and is specified as 10⁻⁷ in our experiments" (`:743-745`), and d_p is
where both optimizations stop (`:535-537`): two points of one curve closer
than d_p are not told apart by the optimization that placed them.
`TAU_MODEL` is 1e-7, and §4.3.4's bounds already read d_p as
`TAU_MODEL·(1+scale)` (N58). Read that way the band is the paper's own
tolerance and not a second, wider threshold beside the ruled one; the
ruling of 2026-11-25 (§1) was made on Fig. 11(b)'s "too close", the merge
"to improve the mesh quality" (`:562-563`). This reading is the owner's to
sign (N56).

### 8.18 The part rebuild of a folded patch retired (landed 2026-11-29)

`rebuild_patch_folds` replaced the lapping triangles of a patch the update
refused whole on the d(T) budget (N106), from that part's own boundary. Its
folds were the beyond-corner collapse's (§8.15). Censused on the kernel of
§8.16 (`YANG_REPAIR_CENSUS`):

| | part rebuilt | part refused | folded patch rebuilt whole |
|---|---|---|---|
| corpus, 374 cases | 0 | 0 | 0 |
| rotation sweep, 1,870 lines | 0 | 1 (R0050 under one motion, a natural run the loop discards) | 0 |
| prospector seed 6, 200 documents | 0 | 0 | 0 |

A refusal changes nothing, so the arm changes no build on the three nets.
**Landed:** the function, its call in `update_patches` and the helper only
it used (`chain_simple_cycles`) are deleted. A fold on a patch the update
does not rebuild stays for the §4.4.3 gate; `fold_left_on_unrebuilt_patch`
counts it. Deleted with the function: its own tests
(`stage4_patch_chart.rs::the_folded_part_of_a_patch_is_rebuilt_alone`;
`s441_fold_rebuild.rs` `the_fold_is_rebuilt_to_a_closed_complex`,
`a_patch_without_a_fold_is_not_rebuilt`, the two cone-fold tests;
`stage4_construct.rs` two `chain_simple_cycles` tests) and its sections of
two d(T) pins (`n106_dt_bound.rs`); the side-label pin reads the labels
after the stacked collapses (`s442_side_labels.rs`, renamed
`side_labels_survive_re_cdt_batch_and_stacked_collapses`).

**Measured against the commit before:** `cargo test -p yang-rs` 1,541
passed (1,548 less the seven tests of the deleted functions); corpus
360C / 0W / 9E / 5EE / 0T with `results.json` byte-identical; rotation
sweep 1,386 OK / 102 ERR / 8 DIFF with all 1,870 lines identical, hash
included; prospector seed 6 189C / 9E / 2T, no document moving; rewrite
tier green (3,597 passed, the same seven fewer); always-on harness 689
passed.

The new counter reads every patch the update leaves, not only the
d(T)-refused ones the deleted arm visited. It fires on no corpus case and
on four sweep lines: C0043 motion 3, F0060 motion 2 and P0026 motion 2,
which all end in a loud ERROR, and R0050 motion 1, which ends OK. Which
build of each line holds the fold was not read, and seed 6 was not run
with the census on this commit.

### 8.19 The construct pass read by action; its conic reorder retired (landed 2026-11-29)

The construct pass (`run_construct_passes`, Stage 5, once after Stage 4) is
the largest entry left in F2's "retire the repairs it subsumes". It was
censused per applied seam and action, then each action was switched off in
one release binary (temporary switch, deleted).

| action | corpus | rotation sweep | seed 6 |
|---|---|---|---|
| line seam collapsed to its two end points | 3,234 seams | 13,054 | 9,238 |
| conic seam given its §4.3.4 samples | 204 | 903 | 1,340 |
| conic seam reordered to curve parameter | 0 | 0 | 0 |
| open conic chains reaching the pass out of curve order | 0 | 0 | 0 |

| switched off | yang-rs tests | corpus | rotation sweep | seed 6 |
|---|---|---|---|---|
| line collapse | 1,541 passed | 360C / 0W / 9E / 5EE / 0T, ten details differ in their last digits | 1,386 OK / 102 ERR / 8 DIFF; P0055 motion 2 ERR → OK, R0085 motion 0 OK → ERR; 386 lines with another hash | 189C / 9E / 2T, no document moving |
| refinement | not run | 360C / 0W / 9E / 5EE / 0T, one detail differs (R0081) | not run on its own | not run |
| the whole pass | not run | the same results file as with the line collapse off | the line collapse's two moves and no other; 47 lines with another hash than with the collapse off alone | not run |

**The reorder** applied nowhere, and no open conic chain reached the pass
out of its curve's order, alone or ahead of a refinement. **Landed:** the
action and `stage4_splice::reorder_cycles_to_curve` are deleted with the
helper's five tests. A chain out of order is left as it is and not refined
(`construct_conic_chain_out_of_order` counts it); the order of a curve's
points is §4.5.3's, in Stage 4.

**The line collapse** stays. R0085 under motion 0, read step by step with
it off: the second operation's result keeps three collinear vertices on a
straight edge of a planar face; Stage 1 of the third operation
triangulates them into a zero-area triangle and the arrangement refuses
the operand (`NonManifoldInput`). The collapse makes a straight
intersection curve one edge between its junctions on the emitted body,
which is §4.4.2's restoration of the boundary curve by fitting (`:593-595`)
done on the mesh. It goes with F6. P0055 under motion 2 (an ERROR with the
collapse on, the same refusal at its fourth operation) was not read.

**The refinement** changes no status on the corpus or the sweep. It is the
paper's §4.3.4 at the wrong site (N81) and stays until it is made in Stage
4 ahead of the update, which is the open part of the sub-step split.

**Gates of the deletion**, against the commit before: `cargo test -p
yang-rs` 1,536 passed (1,541 less the five tests of
`reorder_cycles_to_curve`); corpus 360C / 0W / 9E / 5EE / 0T,
`results.json` byte-identical; rotation sweep 1,386 OK / 102 ERR / 8 DIFF,
all 1,870 lines identical, hash included; seed 6 189C / 9E / 2T, no
document moving; rewrite tier green (3,592 passed); always-on harness 689
passed. `construct_conic_chain_out_of_order` fires on no corpus build and
no sweep line; the per-action counts are those of the census above (3,234
/ 204 corpus, 13,054 / 903 sweep).

### 8.20 The §4.3.4 refinement at its paper site, measured (2026-11-29; a primitive landed, not wired)

§4.3.4 refines "two consecutive points p and q on the optimized
intersection line" (`:575-593`), in optimization, ahead of the §4.4.1
update. The kernel refines in the construct pass, after the update, and
only open `Circle`/`Ellipse` seams of three or more points whose owners are
planes, cylinders or cones (matrix 4.3-21).

**The primitive.** `stage4_correct/refine.rs::refine_intersection_curves`
reads the typed curves from the mesh (`curve_chains`), takes the paper's
midpoints for every edge that carries a closed-form conic
(`refine_conic_chain` on the pair) and splits the edge in the mesh: each
triangle on it becomes a fan from its opposite vertex, with its parent's
attribution, side label and `d(T)`. It needs no chart, so it has none of
the construct pass's limits: closed rings, two-point arcs and sphere and
torus seams are refined like any other. It is in the tree with its tests
(`tests_unit/s434_refine_curves.rs`, three; three more on the split) and is
called by nothing.

**Measured** in one release binary behind a temporary switch (deleted),
called after the second same-point merge and right before the update, with
the inserted points counted as relocated ones:

| | today | every conic edge | chains that close on themselves left out |
|---|---|---|---|
| points inserted, corpus | 1,322,115 (construct pass) | 3,892,194 | 3,135,543 |
| points inserted, rotation sweep | not counted | 11,256,216 | 8,757,320 |
| construct pass refinements left, corpus / sweep | 204 / 903 seams | 0 / 0 | 0 / 0 |
| construct pass line collapses, corpus / sweep | 3,234 / 13,054 | 3,312 / 13,595 | 3,320 / 13,600 |
| `cargo test -p yang-rs` | 1,536 passed | 1,534 passed, 5 failed | 1,539 passed |
| time in the test binaries (debug) | 251 s | 9,864 s | 3,193 s |
| corpus | 360C / 0W / 9E / 5EE / 0T | the same categories, 60 details differ | the same categories, 28 details differ |
| corpus wall time, 12 jobs | 7 min 27 s | 12 min 38 s | 9 min 3 s |
| rotation sweep | 1,386 OK / 102 ERR / 8 DIFF | 1,385 / 103 / 8: C0056 motion 0 OK → ERR; 408 lines differ in other fields | 1,385 / 103 / 8: the same line; 240 lines differ |

Seed 6 was run in neither mode.

- **The site holds.** With the refinement made in Stage 4 the construct
  pass has no conic left to refine on the corpus or the sweep, and every
  corpus category holds.
- **One sweep line is lost in both modes:** C0056 under motion 0 ends in
  kernel-v2 `TessellationFailed { FaceId(7), "ring rejected by CDT
  (degenerate/self-intersecting)" }`. Not read.
- **Five tests fail with every conic edge refined** (none with closed
  chains left out): `yr10_stage4_relocate::t1_relocate_on_curve_chord_decreases_watertight`,
  `yr11_stage4_ellipse::t1_oblique_relocate_on_ellipse_chord_decreases_watertight`
  and `::t3_oblique_chord_deviation_strictly_decreases`,
  `yr21_cone_ellipse::oracle2_offcurve_relocate_on_ellipse_watertight`,
  `yr9_adversary::adv2_conic_is_byte_identical_across_facet_counts`. The
  last was read: it asserts that a 16-facet mock gives a larger mesh than
  an 8-facet one, and both refine to the same 24,572 triangles. The other
  four were not read.
- **The cost is the density on unit-sized models.** `l < d_p·10³` with
  `d_p = TAU_MODEL·(1+scale)` is a point every 0.1 mm near the origin: a
  circle of radius 1 m takes about 12,000 points, one of radius 1 mm about
  60. The tests' mock cylinders have radius 1. On `adv2`'s box and cylinder
  the 32-triangle arrangement enters the update with 24,576 triangles; the
  update takes 28.9 s in a debug build and 1.0 s in release.
- **Where that time goes** (stack samples of the debug run): the patch CDT
  in `cherchi_rs::triangulation::cdt_with_interior_constraints`. Two costs,
  both quadratic in the points of a patch: a linear scan of the handle
  table for every inserted point, and spade's insertion of each point of a
  circle outside the hull of the ones before it (`insert_outside_of_convex_hull`
  → `legalize_edge`). **Landed:** the scan is replaced by a count of the
  triangulation's vertices before and after the insert, in the four CDT
  wrappers (28.9 s → 17.5 s on `adv2`; against the commit before,
  `results.json` is byte-identical, all 1,870 sweep lines are identical
  and no seed 6 document moves). **Tried, not
  landed:** loading the points at once (`bulk_load_cdt`) takes it to
  10.0 s; it changes which of several equal triangulations of cocircular
  points comes out, so every mesh hash downstream can move, and needs its
  own gates. What is left after it is spade itself in a debug build.

**What wiring it needs,** in order: the debug test time brought back
under CI's limit (the `Rust tests` job is cancelled at 120 minutes; §8.21);
C0056 under motion 0 and the four unread tests read; then the call ahead of
the update, the construct pass's refinement deleted with it, and the audit
rows 4.3-21 and 4.3-25 re-graded.

### 8.21 The cost of the refinement at its site, in debug builds (2026-11-29)

CI's `test` job runs the kernel crates' suites unoptimized. On `4646ce44`
it takes 61 minutes where `./scripts/test.sh rewrite` takes 1,169 s here on
12 cores. Measured with §8.20's switch back in the working tree (every
conic edge refined, the inserted points recorded with their curve
parameter), nothing of it committed:

| debug build | `cargo test -p yang-rs`, test binaries | rewrite tier, wall | rewrite tier, test binaries |
|---|---|---|---|
| as CI builds it today, refinement off | 251 s | 1,169 s | 1,154 s |
| the same, refinement on (§8.20) | 9,864 s | not run | not run |
| `cherchi-rs`, `spade`, `robust` optimized, refinement on | 1,228 s | 3,357 s | 3,329 s |
| every kernel crate optimized, refinement on | not run alone | 1,704 s (the rebuild included) | 1,613 s |

- **The CDT crates alone are not enough.** Optimized, they take the five
  tests of §8.20 from 38–226 s each to 8–18 s, and the tier still triples.
- **Where the rest went** (stack samples of kernel-v2's
  `s195_rim_plane_local_graze`, 512 s of the 3,329 and 322 s with every
  crate optimized): all in `stage4_patch_chart::seam_clear`. The chart of a
  band or a cap looks for the shortest seam that meets no cycle edge. It
  tested its candidates in vertex order, each against every cycle edge on
  every period copy, keeping the shortest clear one so far: a candidate was
  tested whenever it was shorter than the best found before it.
  **Landed:** the candidates are tried shortest first and the first clear
  one is taken. It is the same seam (the shortest clear candidate, the
  first in the search order on a tie); the test takes 31 s.
- **Landed with it:** `cad-primitives`, `nurbs-rs`, `cherchi-rs`, `ssi-rs`,
  `yang-rs`, `kernel-v2`, `spade` and `robust` are built at `opt-level = 3`
  in the `dev` profile (workspace `Cargo.toml`). Debug assertions and
  overflow checks stay on.
- **Not landed:** the next slowest binary, `yr14_through_hole` (140 s), is
  in the patch CDT: spade's insertion of each point of a circle outside the
  hull of the ones before it (7 of 12 stack samples) and the hole test of
  each triangle's centroid against the whole hole loop
  (`centroid_in_polygon_exact`, 4 of 12). Both are quadratic in the points
  of a patch; neither is changed.

**Gates of the landing** (the refinement not wired, as before): corpus
360C / 0W / 9E / 5EE / 0T with `results.json` byte-identical; rotation sweep
1,386 OK / 102 ERR / 8 DIFF, all 1,870 lines identical, hash included;
prospector seed 6 189C / 9E / 2T, no document's category or signature
moving; `YANG_REPAIR_CENSUS` counts on corpus and sweep unchanged; yang-rs
1,542 passed; rewrite tier green (3,598 passed) in 413 s on 12 cores, build
included, for 1,169 s; always-on harness 689 passed.

### 8.22 The §4.3.4 refinement is made in Stage 4 (2026-11-30)

`refine_intersection_curves` is called in Stage 4 for every build that
enters it, after the §4.3.3 removals and the §4.5.3 sweep and right before
the §4.4.1 update (`stage4_relocate_and_correct_inner`). Against §8.20's
measurement three things differ:

- **A refined point is recorded as an intersection point.** The primitive
  returns each new vertex with its parameter on the curve, and the driver
  adds it to the relocations it hands to emission, as it does a relocated
  point. Without that, emission gave a refined point the source of a
  vertex of an input face, and three of §8.20's five failing tests
  (`yr10` t1, `yr11` t1, `yr21` oracle 2) read exactly that source.
- **No limit on the points of an edge.** The paper names none. The
  construct pass's limit of 4,096 was carried into §8.20's primitive, where
  an edge over it was left unrefined beside refined neighbours and nothing
  said so — and it was binding: without it 4,018,808 points are inserted on
  the corpus for 3,892,194 with it, 11,463,459 on the rotation sweep for
  11,256,216. `l < d_p·10³` halves with each level, so the recursion ends: a
  step of 120° on a circle of radius 10 m takes 16,383 points (pinned,
  `a_long_step_takes_every_midpoint_the_bounds_ask_for`). The most points
  one edge takes: 13,226 on the corpus, 17,611 on the rotation sweep,
  19,366 on seed 6.
- **What is not refined is counted** (`YANG_REPAIR_CENSUS`): an edge on a
  curve with no periodic parameter — a parabola, a hyperbola, a degree-4
  curve — as `s434_refine_curve_not_periodic` (33,569 edges over the Stage-4 runs of 67 corpus cases, 138,167 over
  338 lines of the rotation sweep, 54,004 over 79 documents of seed 6); an edge
  of a circle or an ellipse whose points have no parameter on it as
  `s434_refine_edge_declined` (none on the corpus, the rotation sweep or seed 6). Neither stops the build. The
  first is the open part of N81 and the roadmap's F4 item.

**The other two tests of §8.20.** `yr11` t3 measures a vertex's distance to
an ellipse as the least over 200,000 samples of it, 3e-5 apart; a refined
vertex between two samples read 3.25e-6 off a curve it is on. The oracle
now closes the distance between the nearest sample's neighbours. `yr9`
adv2 checks that its fixture grows with the facet count by comparing the
vertex counts of two results; the refinement brings both rims to one
density, so the check reads the two input meshes.

**C0056 under motion 0, read.** The one line the wiring loses. The result
has a face whose hole meets its outer loop at exactly one point (the
cylinder is tangent to the face's boundary there). kernel-v2's render
tessellation takes each loop as the polygon of its edges' chords; with the
hole's circle refined, that polygon crosses the outer loop's two edges next
to the contact, and the CDT refuses the ring: `TessellationFailed
{ FaceId(7), "ring rejected by CDT (degenerate/self-intersecting)" }`.
C0056 under motions 1 and 2 stops with the same error before the wiring.
The boolean's own result passes its gates; the refusal is the render
tessellation of a tangent contact between two loops of one face (gate 3.7's
contact matrix, emission, F6).

**Measured** (one release build, `YANG_REPAIR_CENSUS`):

| | corpus | rotation sweep | seed 6 |
|---|---|---|---|
| points inserted (`s434_refine_s4`) | 4,018,808 | 11,463,459 | 6,185,601 |
| conics the construct pass refined (`construct_conic_refine`) | 0 (204 before) | 0 (903 before) | 0 |
| line seams the construct pass collapsed | 3,312 (3,234 before) | 13,595 (13,054 before) | 9,240 |
| result | 360C / 0W / 9E / 5EE / 0T | 1,385 OK / 103 ERR / 8 DIFF (1,386 / 102 / 8 before) | 189C / 9E / 2T |

The counts are sums over every Stage-4 run of a case, the natural runs the
§4.5.2 loop discards included. On the corpus 60 detail strings differ (the
on-surface maximum and where it is read). On the sweep one line changes
status, C0056 under motion 0; of the 408 other lines that differ, 136 differ in
`hash` alone, 268 in `mesh`, `geo` or `diag` as well or instead (one in the
last digit of `vol`), and 4 in the text of their error only. On seed 6 no document's category or signature moves. Against
§8.20's switch with the limit of 4,096, lifting the limit changes no corpus
detail string and one sweep hash (P0029 under one motion).

**One STEP fixture moved.** `step-import/tests/fixtures/analytic/drilled_block.step`
is the exporter's file for a block with a bore, pinned byte for byte
(`si5_analytic::analytic_fixtures_match_the_exporter`). The body has the
same seven faces; the bore's two circles are cut at another point (at
−89.3° of the bore, −79.1° before), and the faces are written in another
order. Where a closed circle with no vertex of an input on it is cut is
read from the ring's samples (N81, open), and the ring has other samples
now. Regenerated; the ingest tests that read it pass.

**Cost.** On 12 cores: the rewrite tier takes 1,233 s (413 s before, the
build included in both), the yang-rs test binaries 475 s (67 s), the
release corpus 540 s of wall (445 s). The slowest binaries are
`f6_ellipse_coplanar` (188 s), `m8_swiss_cheese_chain` (159 s) and
`yr14_through_hole` (142 s), in the patch CDT's two quadratic costs of
§8.21, which are not changed.

**Left for the next landing:** the construct pass's refinement
(`SeamAction::RefineConic`, `I5_INSERT_CAP`), which has no conic left to
refine; audit row 4.3-25 is re-graded with it.

**Gates of the landing:** yang-rs 1,543 passed (1 new); corpus, sweep and
seed 6 as in the table; WASM rebuilt; rewrite tier green (3,599 passed);
always-on harness 689 passed with the fixture regenerated (688 and the
fixture pin before).

### 8.23 The construct pass's refinement is deleted (2026-11-30)

With §8.22 landed, `run_construct_passes` refined no conic: zero applied
refinements (`construct_conic_refine`) on the corpus (204 before §8.22),
the rotation sweep (903), seed 6, and the test suites of yang-rs and
kernel-v2 (2,457 tests run with `YANG_REPAIR_CENSUS`). Stage 4 refines
every edge of a circle or an ellipse before the update, so each chain the
pass read already met the three bounds.

Deleted: the pass's conic action (`SeamAction::RefineConic`, the enum with
it), its limit of 4,096 points a seam (`I5_INSERT_CAP`), the truncation of
appended points whose batch did not apply, `stage4_splice::
splice_refined_run_into_cycles` (called by it alone), and the insert
budget of `refine_conic_chain` (its one caller, `refine_intersection_curves`,
passed none). The pass collapses line seams and leaves a seam on any other
curve alone. `construct_conic_chain_out_of_order` still counts an open
conic chain that reaches the pass out of its curve's order, read only when
the census is on.

Tests: the two tests of the deleted splice go with it
(`splice_replaces_the_run_forward_and_reversed`,
`splice_leaves_non_carriers_and_refuses_scattered_runs`).
`refine_declines_over_budget_and_skips_a_dense_chain` tested the budget
that is gone: it is now
`refine_takes_every_midpoint_of_a_quarter_arc_and_skips_a_dense_chain` — a
quarter of the unit circle takes 6,057 points and then meets the bounds
(between the full trees of twelve and thirteen halvings, `d_p` carrying
the largest coordinate of each three points).

Audit row 4.3-25 ("we continue to insert midpoints between pm and mq") is
FAITHFUL: no site leaves a seam at zero inserts above a limit. Matrix
not-faithful 157 → 156.

**Gates of the landing:** yang-rs 1,541 passed (1,543 less the two
deleted); corpus 360C / 0W / 9E / 5EE / 0T with `results.json`
byte-identical; rotation sweep 1,385 OK / 103 ERR / 8 DIFF, all 1,870 lines
identical, hash included; seed 6 189C / 9E / 2T, no document's category or
signature moving; `YANG_REPAIR_CENSUS` counts on corpus and sweep
unchanged; WASM rebuilt; rewrite tier green (3,597 passed, 1,237 s);
always-on harness 689 passed.

### 8.24 The update's outcomes with the refinement wired, censused (2026-11-30)

`YANG_441_UPDATE_CENSUS` over the corpus, every Stage-4 run of every case,
from the build before §8.22 (`3a3c0a73`) and the build after §8.23
(`51cf8aef`); both runs give the `results.json` of their gates.

| outcome of one patch update | before | after |
|---|---|---|
| patch updates | 16,371 | 16,575 |
| rebuilt | 14,711 | 14,887 |
| refused on the d(T) budget (N106) | 1,282 in 170 cases | 1,263 in 165 cases |
| refused, cycles cross (a recorded T3 site) | 349 in 35 cases | 376 in 37 cases |
| refused, mixed attribution | 22 | 22 |
| refused, boundary mismatch | 0 | 16, all F0072 |
| refused, CDT duplicate vertex | 5 | 5 |
| refused, plan keeps a moved degenerate triangle | 1 | 5 (F0072: 4) |
| refused, chart (lattice) | 1 | 1 |
| Stage-4 runs | 570 | 574 |

- **The d(T) refusals fall in 17 cases and rise in two** (F0072 10 → 14,
  P0049 7 → 8); five cases lose their last one (C0044, F0061, F0062,
  P0028, R0099).
- **Crossing cycles rise in six cases:** F0064 0 → 2, F0072 0 → 8, P0047
  1 → 2, P0061 6 → 16, P0062 3 → 8, R0070 19 → 20. All but F0064 (the open
  ERROR row) end CORRECT as before.
- **F0072 is the one case whose number of runs changes** (10 → 14, 302 s →
  322 s alone). Its union of 51 intersected patches was adopted from the
  natural run before; now the natural run has 21 failures — three plane
  patches at `z = 2.1237` whose cycles cross, and output loops folding back
  along one line — the §4.5.2 loop refines twice (6 failures, then none)
  and the result is adopted, CORRECT with every oracle. **Read**
  (temporary probes, deleted): the update reads 12 folds of a boundary
  chain in that plane in the natural run (32 over the case's runs), and
  each is one configuration. B's crease between its top face and a tooth
  flank is a straight line that crosses a circle of radius 0.16188 drawn
  on A's coplanar face (the boundary of two faces of an earlier result).
  The junction of the crease with that circle is made by the arrangement
  where the crease meets the circle's chord, and the relocation moves it
  onto the circle: more than 1.28 mm out along the crease, past two
  vertices of the crease that lie between the chord and the arc (0.58 mm
  and 1.28 mm inside the circle). The chain then runs junction → far
  vertex → near vertex → on outward through the junction's own position.
  The update's Fig. 11(a) chain reading (`seed_fig11a_chain_folds`)
  declines it as `not-a-relocated-point`: it reads a fold whose passed
  vertex is the relocated one, and here the relocated point is the end of
  the chain and has passed two vertices. The fold is made by the
  relocation, ahead of the refinement in the same run (the refinement only
  splits the circle's edge beside it; no triangle of the build has more
  than one refined edge, and keeping the refined points out of the
  update's set of relocated vertices changes nothing). The same build
  without the refinement has other vertex numbers at these faces: its
  operand is the result of the case's earlier booleans, which the
  refinement tessellates otherwise. That this is why the natural run
  passed before was not verified. A relocated junction that passes two or
  more chain vertices is a customer of this milestone's refusal-class
  item.

### 8.25 What the refinement costs a case, and the patch CDT's constraints (2026-12-01)

**Missed at the wiring.** §8.22 gave the corpus run's wall time on 12 jobs
(540 s for 445 s). Per case, release, on the dev box, the build before the
wiring against the one after:

| case | before | after |
|---|---|---|
| P0061 | 9.6 s | 222.8 s |
| P0062 | 5.5 s | 105.7 s |
| P0029 | 15.0 s | 78.8 s |
| P0028 | 0.6 s | 78.0 s |
| P0031 | 2.0 s | 71.1 s |
| P0050 | 19.7 s | 58.0 s |
| all 374, summed | 3,650 s | 4,489 s |

These are cases with circles a metre or two across (about 12,000 points a
circle of radius 1 m). The first five are pins of CI's smoke gate, which
allows 300 s of CPU a pin on cores about half as fast: P0061 passed on
5777b0b7 and 51cf8aef and timed out on the three docs-only pushes after
them. The five pins left the gate under its own rule that a pin is cheap
(97ea4387); CI's `test` job takes 87 of its 120 minutes.

**Where P0061's time goes.** Stack samples: 13 of 16 in the construct
pass's line collapse (`rebuild_patch_planar_bounded` →
`cdt_with_interior_constraints`), 3 in the §4.4.1 update's patch CDT. Timed
by phase inside the CDT wrapper, one cylinder patch of 21,138 outer and
8,884 hole points takes 1 s to insert, 0.3 s to classify and **10.6 s to
constrain**, twelve times over (the pass tries the patch in two passes, each
with two seeded retries, and declines it every time on the d(T) budget).
Of its 30,022 boundary edges two are not edges of the unconstrained
triangulation: the long straight sides the collapse has just made, with
densely sampled curves on both sides. Forcing one such edge through the
finished triangulation takes 7.2 s inside the CDT library (measured on the
dumped input, outside the kernel); the other 30,020 take 5 ms together.

**Tried, not the cause:** the order of insertion. Inserting a patch's
points in loop order is quadratic for two rows of collinear points (2.4 s
for 16,000 a row, 7 ms interleaved), and a spread-out order halves
P0061's small builds, but its large ones are unchanged.

**Landed:** `cdt_with_interior_constraints` adds each boundary edge as its
second end goes in — loop by loop, then the interior vertices, then the
interior constraints — so a constraint is added while its ends are
neighbours. The dumped patch builds in 0.5 s for 10.8 s. The checks on the
vertices (a coordinate the triangulation cannot hold; two indices at one
position) are made ahead of the build, in the order the vertices go in, so
they keep their place ahead of a constraint that cannot be added. The
triangulation is the constrained Delaunay triangulation of the same input;
where four or more points are cocircular the choice among equal
triangulations can differ from the one the old order made.

**Measured** against the commit before, one release build each: corpus
360C / 0W / 9E / 5EE / 0T with `results.json` byte-identical; rotation
sweep 1,385 OK / 103 ERR / 8 DIFF, all 1,870 lines identical, hash
included; seed 6 189C / 9E / 2T, no document's category or signature
moving; `YANG_REPAIR_CENSUS` counts unchanged. No triangulation the three
nets read changed. P0061 takes 63.0 s (222.8 s), P0062 34.7 s (105.7 s);
P0029, P0028, P0031 and P0050 are within a few seconds of where they were
(74, 68, 66 and 56 s), on a machine under other load.

**Not landed: the order of insertion.** Stack samples of P0028 after the
change: 9 of 10 in the update's patch CDT inserting vertices (spade's
`insert_outside_of_convex_hull` → `legalize_edge`, and its point location).
A second row of points marched along a first one re-flips the whole fan
between them at each step. Measured outside the kernel on the same
library: 16,000 points a row, 2.3 s in loop order; with four far corners
inserted first, 2.0 s (the growing hull is not the cause); with the
vertices in the order of their longer boundary edge and equal lengths
spread out, 0.46 s — and half the triangles differ, the two diagonals of a
rectangle being equal. On the two dumped patches of P0061 that order
gives the same triangulation in 0.2 s for 0.6 s; on a band with uneven,
wavy rows it gives the same triangulation in the same time. It changes
which of equal triangulations is made and is not a clear gain; it stays a
measured option. The five pins stay out of the smoke gate: three of them
are still over its 60 s.

**Gates of the landing:** cherchi-rs triangulation tests 35 passed (2 new);
yang-rs 1,541 passed; corpus, sweep and seed 6 as above; WASM rebuilt;
rewrite tier green (3,599 passed, 1,244 s); always-on harness 689 passed.

### 8.26 A point relocated past two or more chain vertices (2026-12-01)

§8.24's customer. The §4.4.1 update reads a boundary chain the relocation
put out of order as Fig. 11(a) (`:561-562`: "We locate the constrained
edge containing q (the red edge) and split it using q"): a chain that walks
`q → p → b` with the relocated `q` inside `(p, b)` has `(p, b)` split at
`q`, and the hairpin `q → p → q` cancels (`seed_fig11a_chain_folds`, N2).
F0072's junction passes two vertices: the chain walks
`q → p₁ → p₂ → b` with `q` inside `(p₂, b)`. The fold is at `p₁`; the
vertex inside the long edge `(q, p₁)` is `p₂`, which no relocation moved,
and the reading declined it.

**Built.** At a fold whose long edge ends in the relocated point, the
chain is followed on from the vertex inside it, vertex by vertex along the
same line, to the edge `(pⱼ, b)` that contains `q`. That edge is split at
`q`. The long edge `(q, p₁)` is split at the vertices it passes,
`p₂ … pⱼ`, in order. The walk out is then `q → pⱼ → … → p₂ → p₁` and the
walk back `p₁ → p₂ → … → pⱼ → q`: edge for edge the same, and the cancel
that was there takes all of it out, leaving `q → b` in every holder. Each
passed vertex is held to the rule of the single `p`: not relocated, its
edges straight boundary-curve edges, and a vertex of that one curve (no
third boundary edge at it). A split already in the map with other points
declines the reading (`other-split`).

**A reading, signed by the owner 2026-12-01** ("your fig 11a reading is
approved"). The paper's sentence names one edge, the one that
contains `q`. The split of `(q, p₁)` at the vertices it contains is the
same operation read on the edge the relocation moved: after the move that
constrained edge contains chain vertices, and it is split at them. Without
it the walk out and the walk back are not the same edges and nothing
cancels.

**Not built.** With three or more passed vertices the local fan arm of a
d(T)-refused holder (`rebuild_merge_fan`, N106) is not taken — its plan
removes one vertex an edge — and such a patch stops loudly as before. No
measured build has three.

**Measured.** F0072 alone, `YANG_441_UPDATE_CENSUS`: 12 chain folds seeded
and 12 found already split (the other holder of each), every intersected
patch of the union rebuilt but the d(T)-refused ones, the natural run
adopted: 10 Stage-4 runs for 14, CORRECT with every oracle. Against the
commit before: corpus 360C / 0W / 9E / 5EE / 0T, F0072's detail string the
one difference; rotation sweep 1,385 OK / 103 ERR / 8 DIFF, no line
changing status, four of F0072's five lines differing in `hash` (one in
`geo` too); seed 6 189C / 9E / 2T, no document's category or signature
moving.

**Gates of the landing:** yang-rs 1,544 passed (3 new); WASM rebuilt; rewrite tier green (3,602 passed); always-on harness 689 passed.

### 8.27 A patch of several input faces, updated one face at a time (2026-12-01)

The update's refusal classes after §8.26 (census of 51cf8aef, §8.24): the
next is the mixed attribution, 22 patch updates in 13 corpus cases (C0044,
C0048, F0073, F0075, R0015, R0021, R0026, R0059, R0063, R0072, R0079,
R0081, R0086). Each is a patch `merge_same_plane_patches` made of two to
five input faces: edge-adjacent faces on one plane with one orientation (20)
or coaxial cylinders of one radius and sense (2, N111). The update refused
such a patch whole, because its replacement triangles would have no one
face to inherit.

**The paper.** §4.4.1 updates the meshes `M_A` and `M_B`, whose patches are
the discretizations of their surfaces (Fig. 11: "two adjacent surfaces from
one B-Rep model", `:556-558`), and "the generated trimmed meshes are still
bijective to their corresponding surfaces" (`:559-560`). The update is made
per face; joining two faces into one output face is §4.4.2's segmentation
(`:586-588`), after it.

**Built.** For a patch whose triangles carry more than one attribution, the
update reads the patch's parts as the flood fill finds them (one per input
face), and for each part its own boundary cycles, the Fig. 11(a) splits
applied with the hairpin cancel as for any patch. A part with an
intersection edge on its boundary, a split boundary edge, or a degenerate
triangle at a relocated vertex is rebuilt on its own face's surface
(`rebuild_patch_update`); the line between two parts is a boundary edge of
both, so each rebuild keeps it. Every rebuilt part is held to the checks of
a whole patch (its boundary after the splits, no degenerate triangle at a
relocated vertex). The patch is taken when every such part is rebuilt: one
plan per part, so each new triangle inherits its part's face; a refused part
refuses the patch, recorded as `face-part:<refusal>`. The coupled-component
check reads the parts' plans as it reads a patch's.

**Measured** (`YANG_441_UPDATE_CENSUS`, every run of every corpus case). The
22 mixed attributions are gone: 20 patches rebuild (one to four parts each;
a part with no intersection edge is left as it is), and the two cylinder
merges (C0044, C0048) are refused on the d(T) budget in their parts (N106).
Corpus 360C / 0W / 9E / 5EE / 0T, R0086's detail string the one difference
(where its on-surface witnesses lie); rotation sweep 1,385 OK / 103 ERR /
8 DIFF, no line changing status, four R0079 lines and five R0086 lines
differing in `hash` (volumes identical); seed 6 189C / 9E / 2T, no
document's category or signature moving. The other eleven cases' results
and sweep hashes are unchanged (why their rebuilt parts emit the same body
was not read).

**Not changed.** `merge_same_plane_patches` still joins the parts into one
patch for Phase A and for emission (audit 4.4-21, unledgered planar half;
N111 for cylinders): the update now works under it, per face.

**Pin:** `stage4_construct::tests::a_patch_of_two_faces_on_one_plane_is_updated_face_by_face`.

**Gates of the landing:** yang-rs 1,545 passed (1 new); WASM rebuilt; rewrite tier green (3,603 passed); always-on harness 689 passed.

### 8.28 A boundary that passes one point more than once (2026-12-03; built, not wired)

The update's refusal classes after §8.27, by census of `be7fffce` (every
Stage-4 run of every corpus case, 16,371 patch updates): 14,737 rebuilt;
1,259 refused on the d(T) budget (N106) and 2 more in a face part; 367 as
crossing cycles (a recorded T3 site); 1 chart refusal (C0065, a torus
lattice); and **5 as `CdtError::DuplicateVertex`** — F0055 (2), C0056 (1),
P0040 (2). Corpus 360C / 0W / 9E / 5EE / 0T.

**The five, read** (a probe on the refused chart, deleted). Each is a plane
patch whose boundary cycle passes one chart point twice. The chart gives
every pass a polygon vertex of its own, and the CDT refuses two indices at
one position.

| case | patch | the point |
|---|---|---|
| P0040 | cap plane of the x-cylinder, 20 triangles | ONE mesh vertex (73) passed twice: the cap circle's crossing of the z-cylinder's ruling, which Fig. 11(a) split into the boundary edge (53, 69) |
| C0056 | cap plane, a crescent, 9,692 triangles | TWO mesh vertices (34, 71) at the tangent point of the cut's circle and the cap's rim: one copy per sheet of the line pinch |
| F0055 | top plane, 33,795 triangles | two vertices (19, 51) where the cut's circle touches the block's edge |
| F0055 | side plane, 7 triangles | the tangent line of the cut with the side wall, run down on one copy of its vertices (19, 36) and back up on the other (52, 51), the tip (37) one vertex: a line pinch through the patch |

**The paper.** §4.4.1 triangulates the trimmed patch by CDT "in the
parametric domain" with the intersection polyline as constrained edges
(`:556-561`). Its input is points of the domain and edges between them. A
point the boundary passes twice is one point of that input, and a line it
runs along both ways is one constrained edge with the patch on both sides.
The copies are ours: a pinch is one copy per sheet (owner, 2026-11-26).

**Built** (`stage4_patch_chart::weld_passes`, `DomainChart::pass_corners`).
Chart vertices of the loops at one position are read as the first of them;
a loop may then pass a vertex again and run along an edge both ways. The
CDT finds the outside of the outer loop from the hull, which does not reach
a hole that touches the loop, so the outer loop is cut at each point it
passes again and a part that turns clockwise is given to the CDT as a hole;
parts that turn with the loop, and a line run out along and back, stay in
it. Each pass is recorded with the two edges it arrives and leaves by.
After the CDT, the triangles round such a point lie in sectors, from one
constrained edge counter-clockwise to the next, and every corner of a
sector takes the vertex of the pass that leaves along the sector's first
edge — which must be the vertex of the pass that arrives along its last, or
the patch is refused (`DomainRefusal::Passes`). A loop edge between two
vertices at one position is refused (`ZeroEdge`).

**Pins** (`stage4_patch_chart::tests`):
`a_boundary_through_one_vertex_twice_is_one_point_of_the_polygon`,
`a_tangent_hole_keeps_one_vertex_per_sheet_at_the_tangent_point`,
`a_line_pinch_through_a_patch_is_a_constrained_edge_with_a_copy_per_side`,
`two_parts_meeting_at_a_point_stay_one_loop`. Each rebuild keeps the
patch's directed boundary edge for edge, so every corner is on the copy of
its own side.

**Measured wired** (`PASSES_WIRED = true`, the three customers as
`single_case`, release):

- **P0040: CORRECT, as before, in the same 4 Stage-4 runs.** With the point
  welded its polygon is two parts meeting at vertex 73, and its edge
  (73, 74) crosses its edge (49, 53): the cap circle's chord leaves the
  ruling at 73 and cuts the z-cylinder's top line at y ≈ −346.5, 13 units
  short of the rim corner 53. The two refusals are now `cdt-crossing`, a
  recorded T3 site, in runs the §4.5.2 loop was already discarding.
- **C0056: ERROR** (`RefinementExhausted`, `IllegalIntersection` on the cap
  plane; CORRECT unwired). The crescent's two loops cross in the chart. The
  cap's rim is a 12-gon (its next vertex after the tangent point (1, 0) is
  (0.935, 0.355)); the cut's circle of radius 0.5 is refined to 9,680
  points, the first at (1 − 1.2e-7, 3.4e-4) — outside the rim's chord,
  which is 6.3e-5 inside the rim there. A circle tangent to the rim from
  inside lies outside the rim's chord for the first `c·r/R` of arc from the
  tangent point (`c` the chord, `r`, `R` the radii), so no density the
  §4.5.2 loop reaches (16) uncrosses them: five runs, 9,692 → 9,988
  triangles, each crossing. Unwired, the refusal is silent, the crossing
  triangles stay in the Stage-4 mesh, and the emitted faces — analytic
  loops — pass every oracle.
- **F0055: ERROR** (`TessellationFailed`, "planar triangle collapsed at
  render precision", the top face; CORRECT unwired). The side patch
  rebuilds as designed: seven triangles, each side of the line on its own
  copies. The top patch's plan is refused for a degenerate triangle at a
  refined vertex (the cusp between the circle and the edge it touches).
  The stop is not made by the new triangles: with the weld off and the
  update's "something was applied" flag forced on, the build stops the
  same way on the same triangle. It is made by the path after an applied
  update, read in §8.29.

**Not wired.** Wired, the corpus would lose C0056 and F0055 to loud stops
with nothing gained, and neither stop is the weld's. Both are answered
first:

1. F0055 — a tangent contact the meshes do not find (§8.29): the cut
   touches three of the block's walls along lines that are no part of the
   emitted topology. A customer of the contact matrix (kernel 1.0 gate
   3.7) and of §4.2.2's near-miss test (`:505-507`, "If the two meshes do
   not intersect but are within the distance tolerance d_ε, there is a
   tangent point"), which is built for points and small loops and not for
   a line.
2. C0056 — a face boundary sampled at d_ε beside an intersection curve
   refined by §4.3.4 that is tangent to it. The rim is not an intersection
   curve, so §4.3.4 does not refine it; with the patch rebuilt the CDT
   reads the crossing the relocated triangles already hold. Uncrossing
   them takes a rim chord under `s·R/r` at the tangent point (`s` the
   circle's first step: 6.8e-4 for 0.52 today, ten halvings), which a
   refinement made at the failure site reaches and the loop's whole-face
   density (ceiling 16, N67) does not: a customer of §4.5.2's locality
   (F3, L3).

**Gates of the landing** (production unchanged: `PASSES_WIRED = false`
returns the chart as it was). yang-rs 1,549 passed (4 new); corpus 360C /
0W / 9E / 5EE / 0T with `results.json` byte-identical to the commit
before and the update census tallies the same (the five `DuplicateVertex`
refusals stand); WASM rebuilt; rewrite tier green (3,607 passed).

### 8.29 A build whose update applies nothing emits from the boundary read before the refinement (2026-12-03; measured, nothing landed)

**Found reading F0055 (§8.28).** `stage5_topology.rs` computes Phase A —
each patch's boundary cycles and the curve of every intersection edge —
ahead of Stage 4, and computes it again after Stage 4 only `if collapsed`,
the flag Stage 4 returns when a pass changed the mesh's topology. The
§4.3.4 refinement (§8.22) splits mesh edges and does not set it. A build
in which no other pass sets it — no merge, no §4.5.3 removal, no applied
patch update, no pinch split — is emitted from the cycles and curves of
the mesh as it was before the refinement.

**F0055 is such a build.** Its natural run applies no patch (the top and
side planes are the `DuplicateVertex` refusals of §8.28, the cylinder a
d(T) refusal). Phase A holds 28 intersection curves for a mesh that has
33,796 intersection edges after the refinement, and the top face's circle
is emitted as arcs between its Stage-1 vertices (its render ring holds 104
points for the 80 of the circle below): the refined points are in the mesh
and in none of the emitted loops.

**With the flag set by the refinement** (a temporary switch, one binary,
deleted): Phase A is read from the refined mesh, 33,796 curves; the conic
merge joins the circle into four arcs of a quarter turn each from the pinch
at (0, −1500), so three cuts fall at the first refined vertex past 0°, 90°
and 180° — 0.083, 0.166 and 0.25 from the three points where the circle
touches the block's other edges, on a circle of radius 1,500. The top face
is one region pinched to nothing at those three points, and the emitted
topology holds no vertex there: the cut is tangent to four walls and the
meshes find one of the four lines (the one through a Stage-1 vertex of the
circle). At (1500, 0) kernel-v2's arc sampler puts a grid sample on the
tangent point itself (azimuth 0 of its global grid) next to the cut vertex
0.083 away, which is 2.3e-6 from the edge: the triangle between them and
the block's corner is the one the render gate reads as collapsed at f32.
Any vertex of the circle that near a tangent point and not on it does the
same; the cusp is thinner than f32 resolves at this scale.

**Measured, switch on against off:**

- Corpus: 359C / 0W / 10E / 5EE / 0T for 360C / 0W / 9E / 5EE / 0T. F0055
  is the one entry of `results.json` that differs (CORRECT → ERROR,
  `TessellationFailed`, "planar triangle collapsed at render precision").
- Rotation sweep, 1,870 lines: 1,385 OK / 103 ERR / 8 DIFF off; no moved
  build changes its own outcome. Ten lines differ: F0055's five (its
  unmoved build errors, so its two OK motions read DIFF against it; its
  motions 2 and 3 are ERR either way, as they have been since 2026-11-15),
  F0056 motion 2 and F0057 motions 0–3 in `hash` and in the render
  mesh's volume past the fourth digit (F0057 motion 2 in `geo` too, 2.137e-4
  to 2.145e-4), exact volumes the same.

So on the corpus and the sweep the stale boundary decides one build's
outcome, F0055 unmoved, and changes the emitted body of five more (F0056,
F0057 moved).

**Not landed.** Setting the flag is the consistent reading — Stage 4
changed the mesh, and the output is the paper's only if it is built from
the refined line (`:575-593`, then `:556-561`) — and it costs F0055, whose
CORRECT rests on the stale boundary in the one orientation the corpus
holds it in (two of its four rigid motions fail today). That is a corpus
dip, the first; it is put to the owner with §8.28's.

**Ruled (owner, 2026-12-05): hold both.** `PASSES_WIRED` stays `false` and
the refinement does not set the flag until the owner says otherwise.

### 8.30 The patch merge and the Stage-1 mints, each switched off alone (2026-12-05)

One binary at `e2687aff` with a temporary switch per mechanism (deleted
after the runs), each off alone, on the corpus (360C / 0W / 9E / 5EE with
all on) and on the rotation sweep (1,386 OK / 104 ERR / 6 DIFF with all on).
No variant makes a WRONG on the corpus.

| off | corpus | rotation sweep | outcome |
|---|---|---|---|
| cylinder arm of `merge_same_plane_patches` (N111) | no category moves; `C0044`, `C0048` detail strings | no status moves; nine lines of those two cases differ in `hash` | DELETED — two stacked cylinders keep the rim between them (§4.4.2, `:586-590`) |
| plane arm of the same merge (N123) | no category moves; nine detail strings | 1,373 / 116 / 7: `R0015` ×4, `R0079` ×4, `R0021` m3, `R0023` m1 and m3, `C0043` m0 loud; `R0023` m2 a quiet body of Euler characteristic 4 for 2 | stays until F6 |
| rim-junction insertion (N82) | `F0059` loud (Stage 3 `AmbiguousCurve`) | `F0059` ×4 loud; `F0060` m3 a quiet body count of 2 for 4; `R0047` m1 loud → OK | stays |
| P3a conformal sampling (N82) | `P0029` loud (self-intersection gate) | `P0029` m0, m1, `F0057` ×4, `C0058` m0, `F0084` m0 loud; `R0009` ×4 quiet, exact volume off by up to 2e-7 of it; `P0055` m2 loud → OK | stays |
| tangent boost (N82) | `C0043` loud (Stage 3 `AmbiguousCurve`) | none against the boost-on run | stays; one loud case, a dip not taken |

A sweep line reads `DIFF` whenever the unmoved build fails, whatever the
moved build is, so each `DIFF` was read against the run with the mechanism
on: `C0043` motions 0–2 without the boost build the same body as before
(same `hash`), and `P0029` motions 2–3 without P3a build one with the same
body count, Euler characteristics and mesh volume; they are not counted
above.

`F0059` (two cylinders of radius 0.35 on crossing perpendicular axes) and
`C0043` (a cylinder of radius 0.4 touching one of radius 1 from inside along
a generator) are tangent configurations: with the mint the crossing point or
the tangent generator is a vertex of both operand meshes, and without it
Stage 3 cannot match the mesh edge there to a curve. Those are §4.3.3's
(`:522-530`, `:567-571`), not the update's.

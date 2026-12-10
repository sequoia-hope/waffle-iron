# §4.4.2 order — classify AFTER the update (ledger N80, matrix O-1)

**Status: DESIGN (2026-10-17).** No code yet. A prerequisite named by
`specs/yang_faithful_cleanup.md` Phase 2 before §4.4.1 (Phase 2b) widens
further. Survey of the live code: a read-only pass over `boolean.rs`,
`stage4_correct.rs`, `stage5_topology.rs`, `stage3_ssi.rs` and cherchi-rs's
labeling, 2026-10-17; cites below were opened when written (line numbers
drift, names are stable).

## 1. The paper's order

Yang 2025 (`refs/text/yang2025_hybrid_boolean.txt`):

1. §4.2 intersect the two meshes;
2. §4.3 optimize the intersection points onto the exact curves; a mesh
   intersection with no solution in one of the two parametric domains is a
   solving failure and Case IV — the meshes meeting where the surfaces do
   not — is RULED OUT (`:527-536`);
3. §4.4.1 trim and update BOTH meshes so they share the optimized curves,
   r_A = r_B = r (`:546-571`);
4. §4.4.2 "After trimming the meshes using the intersection curves, we
   directly apply a standard inside/outside classification step [Cherchi et
   al. 2022] to identify the triangles that need to be retained"
   (`:574-578`, right column); patches are segmented along the optimized
   boundary curves (§3 Fig. 2e, `:318-321`; `:581-594`).

## 2. What the code does

`boolean_once` (`boolean.rs`): (1) Stage 2 builds the exact labeled
arrangement; (2) welds; **(3) `la.keep_set(op)` keeps the op's triangles**;
(4) compacts the kept submesh and applies the per-op winding flip and the
§4.5.5 membrane side rule; (5) Stage 6 face resolution; (6)
`reconstruct_topology_stage4` → `stage4_relocate_and_correct_inner` runs §4.3
relocation, §4.5.3, the §4.4.1 update (`update_patches`) and the repairs on
the KEPT submesh.

**The labels** (`cherchi-rs` `labeling/native.rs`): `compute_all_patches`
floods across manifold edges, so a Cherchi patch stops at every
intersection edge (four triangles); one exact ray per patch
(`compute_inside_out`) labels it; every triangle copies its patch's bits.
Labels are therefore **per Cherchi patch, cut by the RAW mesh-intersection
curves** before any optimization, and computed in exact arithmetic on a soup
that is dropped when the `LabeledArrangement` is built — no ray-cast
structure survives into yang-rs. `keep_tri` reads `surface` / `inside` /
`num` only, no geometry.

(The N80 entry said "per arrangement CELL"; corrected with this spec.)

## 3. When does the order change the answer?

`keep_tri` reads no geometry, so **pure vertex motion cannot change the kept
set**, and neither can an edit whose new triangles inherit their parent's
label — an edge split, a Fig-11(a) split inside one patch, the re-CDT of one
patch. `collapse_vertex` drops slivers from every side alike. So today's
order gives the paper's kept set EXCEPT where a pass changes the patch
structure:

- **(a) Case-IV rule-out (N68).** The paper removes the phantom curve; the
  patches on its two sides become one patch, which needs ONE label — a new
  ray, because the old rays started from interior vertices relocation does
  not move and would repeat the old answer. Today: a closed refuted loop
  STOPs (`certify_phantom_loops`) and the §4.5.2 loop refines it away; an
  open phantom (a bump on a real curve) is not ruled out at all.
  *Watertightness catch:* after a rule-out, A's corner tip and B's sag sheet
  are both kept and still meet within d_ε; the paper rebuilds its B-Rep from
  patch segmentation and tolerates this, while our `emit_topology` and the
  Stage-4 gate need a 2-manifold mesh. A faithful rule-out therefore also
  needs the sag re-meshed locally — §4.5.2's "compute the intersections …
  only in the refined regions" (N62, M-1).
- **(b) §4.5.3 collapses** that shrink a loop below three vertices: if both
  bubble patches vanish, no relabel; if the sides merge, it is (a).
- **(c) A relocation across a third surface** (the §4-I9 corner-crossers):
  the cell structure itself is wrong; no relabel fixes it; it stays a STOP
  that names faces (T1) — §4.5.2.
- **(d) Pre-CDT 2D collapse / relocate-in-place (`N2`, `N81`) on dropped
  patches, plus Stage-5 vertex-index-dependent chain decimation (`N81`).**
  The argument above assumed Stage 4 updates every patch cleanly by
  parametric CDT (`update_patches`). In the paper, §4.3 (`:535-536`) and
  §4.5.3 (`:687-690`, `:718-721`, `:746-751`) edit the **1D intersection
  curve polyline** (`"removes the reversed point, and locally corrects the
  intersection curve"`), and §4.4.1 (`:550-562`, Fig. 11) then maps
  `r_A = r_B = r` onto $M_A, M_B$ and CDT-retriangulates every trimmed patch
  in parameter space before §4.4.2 (`:574-579`) classifies retained
  triangles. Today's Stage 4 instead runs 2D vertex-index relabelling
  (`collapse_vertex` in PR-KV9 junction-twin dedup, §4.5.3
  `sweep_reversed_intersections`, and §4.4.1(b) sub-feature merge) BEFORE
  `update_patches`, leaves refused/unhandled patches on relocate-in-place +
  post-hoc `(3d)` triangle unzipping (`4.4-03`, `4.4-12`, `N2`), and finishes
  with Stage-5 polyline chain decimation (`stage5_topology.rs:6796`, one of
  `N81`'s three §4.4.1 sites). Pre-Stage-4 `keep_set` masked all three on
  dropped patches; empirical `I3b` evaluation (2026-10-27) exposed them at
  three sites:
  1. `yang-rs` permanent pin `tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points`
     (matrix `4.4-06` pin; `la tris 360`: `A-out=105`, `A-in=77`, `B-out=109`,
     `B-in=69`): in dropped patch `A-in` (`inside = [false, true]`, a cap-free
     elliptical dome triangulated by cross-ellipse chords), `PR-KV9`
     (`41 -> 34`) + §4.5.3 (`43 -> 34` on `loop=[34, 43, 79, 78]`) relabel
     five vertices on one planar Steinmetz ellipse so triangles `[77, 34, 78]`,
     `[34, 77, 79]`, and `[77, 34, 46]` all share undirected edge `(34, 77)`
     (`3` incident triangles in `A-in`, `2` fwd / `1` rev), breaking
     `patch_boundary_cycle` (`s6-boundary-walk-deadend: vertex 77`) before
     `update_patches` runs and exhausting §4.5.2 at `16×`
     (`NonManifoldOutput`) — the exact `N2` mechanism documented on its
     quarantined twin (`tangency_pinch_split.rs:333-344`: *"a braid collapsed
     onto a minted node must be RE-TRIANGULATED, not relabelled"*).
     (`ASSAY_CASE=C0058` passes in `47.64s` as `SUPPORTED_CORRECT`.)
  2. Corpus case `R0063` (`Subtract`, `SUPPORTED_CORRECT → ERROR` in `8.88s`):
     on dropped cutter patches `(B, 1)` and `(B, 5)` (`B-out`), junction
     relocation seats `v31` at `t = 0.8026` on their shared planar crease edge
     `(177, 175)`, leaving a collinear opposite-winding degenerate pair
     `tri 426 = [177, 175, 31]` (`(B, 1)`) and `tri 503 = [31, 175, 177]`
     (`(B, 5)`). Because `(3d)` unzip (`4.4-12 DEVIATES`, `N2`) replaces
     Fig. 11(a)'s boundary-edge split inside per-patch CDT (`:555-562`) and
     cannot resolve two degenerate triangles sharing the same off-vertex
     `b = nb = 31`, Stage 4 STOPs with `LocalRefinementRequired` at sentinel
     `v = 4294967295` (`u32::MAX`, `faces = []`, `stage4_correct.rs:6214`).
     *(Resolved 2026-10-30 in Roadmap F2 Step 2: Fig. 11(a) boundary-edge
     splitting moved inside `stage4_construct::update_patches_ex` (`4.4-12
     DEVIATES → FAITHFUL`) and the post-hoc `(3d)` unzip block +
     `resolve_*_degenerate_*` helpers are deleted; under the uncommitted I3b
     trial, `ASSAY_CASE=R0063` converts `ERROR → SUPPORTED_CORRECT` in `4.33s`
     and `smoke_corpus_boundary_categories` advances past `R0063` at `:904` to
     `F0060` at `:943`, exposing a full-arrangement Steinmetz line/point-pinch
     `SUPPORTED_WRONG` alongside `c0058`.)*
  3. `kernel-v2` `b2_pipe` (`3` `s_bend()` tests:
     `"torus lateral missing its +axis seam arc"`): numbering vertices across
     the full arrangement shifts compact vertex-index parity between Bend 1's
     two closed 8-gon rims `chain 1` (`(0,0,0)`) and `chain 2` (`(0.3,0.3,0)`),
     so Stage-5 chain decimation (`N81`) keeps phases `{0, ±π/2, π}` on
     `chain 1` and `{±π/4, ±3π/4}` on `chain 2` (`anchor = Some(25)` at
     `z = +0.0354`), deleting the constructor's original `+π/2` seam vertex
     `(0.3, 0.3, +0.05)` on `chain 2`. *(Resolved 2026-10-28/30 in Roadmap F2 Step 1:
     `stage5_chain_decimate` deleted and re-sited to §4.4.1
     `stage4_chain_decimate::decimate_patch_chains_441` with forward §4.3.4
     endpoint subdivision and operand-anchored closed loops, and
     `merge_conic_seam_runs_with_operand_verts` preserves operand `BRepVertex`
     anchors; under an uncommitted I3b trial — routing `la.mesh`, full-mesh
     `attribution`, and `TriangleSideLabel::from_arrangement` into
     `reconstruct_topology_stage4_full_arrangement` in `boolean.rs` —
     `~/.claude/bin/reserve -c 4 -l "b2_pipe" -- cargo test --release -p kernel-v2 --test b2_pipe`
     passes `17 passed; 0 failed` in `0.41s`, even without `developable.rs`.)*

So O-1 is observable through (a)–(d): (a) is the paper mechanism the order
disables (C0117, cleanup §2a, and N68 trace to it), while (d) establishes
that Roadmap **F2** (`N2` / `N81`: decoupling 1D §4.3/§4.5.3 curve point
removal from 2D pre-CDT triangle relabelling, replacing post-hoc `(3d)` unzip
with Fig. 11(a) boundary-edge splitting in CDT, and retiring Stage-5 chain
decimation) is a prerequisite before `I3b` flips `boolean_once`.

## 4. What assumes "kept triangles only"

On the kept submesh an intersection edge has two triangles, one per
operand; on the full arrangement it has four (A-in, A-out on one
attribution; B-in, B-out on the other). Every consumer below reads the
two-triangle form:

| consumer | site | on the full arrangement |
|---|---|---|
| per-op winding flip, §4.5.5 membrane side rule | `boolean.rs` step (4) | must move after the keep |
| wedge dedup, coincident-triple guard | step (4) | could fuse a kept with a dropped triangle |
| `flood_fill_patches` (key = attribution) | `stage5_topology.rs` | **merges A-in with A-out across the curve** — the first break |
| `patch_boundary_cycle` | same | curve edges become patch-interior; cycles lose the curve |
| `build_intersection_curves` (`len != 2` skip) | `stage3_ssi.rs` | every curve edge has four entries — every curve dropped |
| `split_pinch_vertices`, `carrier_counts`, `vertex_on_curve` | Stage 4 | counts double |
| ~~§4.4.1(a) unzip ("the triangle on the other side")~~ | retired 2026-10-30 into `stage4_construct::update_patches_ex` (`4.4-12 → FAITHFUL`) | coupling discovered across all incident patches (`2..=4` owners) |
| `collapse_vertex` membrane cancellation (exactly-2 pairs) | same | wrong pairs |
| watertight gate (directed half-edge balance) | Stage 4 | passes VACUOUSLY (2 forward / 2 reverse) |
| `update_patches` (one attribution per patch) | `stage4_construct.rs` | patches merged by the flood |
| `certify_phantom_loops` (cross-input entries) | `stage4_phantom.rs` | works as is |
| `emit_topology` | `stage5_topology.rs` | must stay kept-only |

## 5. Increments

Each lands as the cleanup's method requires (primitive with pins → one
wired increment → corpus run → the substitute retires in the same series).

**I1 — carry the labels through Stage 4 (byte-identical).** A per-triangle
side vector `(cherchi patch, inside bits, surface)` threaded in lockstep with
`TriangleAttributionMap` through every mutator of `mesh.tris`
(`collapse_vertex`, the split helpers, `apply_rebuild_batch`,
`collapse_subresolution_intersection_segments`,
`collapse_subtauwork_mesh_edges`, `split_pinch_vertices`) — NOT a field of
`TriangleAttribution`, whose equality is the flood key. Acceptance: a debug
assertion that the carried labels re-derive today's kept set exactly;
corpus byte-identical. Restores no order by itself; it is the plumbing I2
and I3 both need.

*Landed 2026-10-27:*
- **Types (`crates/yang-rs/src/brep.rs`):** `TriangleSideLabel { cherchi_patch: u32, inside: [bool; 2], surface: [bool; 2] }` (`from_arrangement`, `keep_for_op`) and `TriangleSideLabelMap { labels: Vec<TriangleSideLabel> }` (`keep_set`), kept separate from `TriangleAttribution` so `flood_fill_patches` equality is untouched.
- **Origin (`crates/yang-rs/src/boolean.rs`):** After pre-Stage-4 submesh compaction (`kept_submesh` + `cancel_subresolution_pleats`, both maintaining `orig_tri` 1:1 with `submesh.tris`), `side_labels` is built 1:1 via `TriangleSideLabel::from_arrangement(&la, orig_t)` and passed `&mut side_labels` into `reconstruct_topology_stage4`.
- **Complete Stage-4/5 mutator inventory audited and threaded:**
  1. `apply_rebuild_batch` (`stage4_construct.rs`) — called from `update_patches` (`stage4_construct.rs`), `corner_transit_apply` (`stage4_correct/corner_transit.rs`), `run_construct_passes` (`stage5_topology/construct.rs`), and `run_fold_merge_passes` (`stage5_topology/fold_merge.rs`). Rebuilt patches assert uniform `TriangleSideLabel` in debug and stamp it onto replacement CDT triangles; non-replaced slots keep their labels.
  2. `transit_emission_write` (`stage4_boundary_curve.rs`) — called from `stage4_relocate_and_correct_inner` (`stage4_correct.rs`). Snapshots each fill polygon's `(InputId, face)` label from `fill.removed` before slot-stable overwrite + append.
  3. `collapse_vertex` (`stage4_correct/collapse.rs`) — called from §4.5.1 repair (`stage4_correct.rs`), the same-point class merge (`merge_same_point_classes`), `sweep_reversed_intersections` (`stage4_correct/reversal.rs`), §4.4.1(b) sub-feature merge (`stage4_correct.rs`), `collapse_subtauwork_mesh_edges`, and `collapse_subresolution_intersection_segments`. Drops degenerate and opposite-winding pleat slots in lockstep.
  4. `retriangulate_collapsed_fan_regions` / `repair_fan_cluster` (`stage4_correct/collapse.rs`) — called from `stage4_correct.rs`. Rebuilt region triangles inherit the region's `TriangleSideLabel`; removed region triangles drop in lockstep.
  5. ~~`resolve_simple_degenerate_split`~~ (`stage4_correct/collapse.rs`, extracted from inline §4.4.1(a) split in `stage4_correct.rs`) — dropped `(d_idx, n_idx)` and appended the two split children carrying `n_idx`'s `TriangleSideLabel` *(deleted 2026-10-30 in Roadmap F2 Step 2; superseded by `update_patches_ex` / `apply_rebuild_batch`)*.
  6. ~~`resolve_mutual_degenerate_pair`~~ (`stage4_correct/collapse.rs`) — dropped `(t1, t2, nl, nh)` and appended `nl`'s two children with `nl`'s label and `nh`'s two children with `nh`'s label *(deleted 2026-10-30 in Roadmap F2 Step 2; superseded by `update_patches_ex` / `apply_rebuild_batch`)*.
  7. `remove_doubled_membranes` (`stage4_relocate.rs`) — filters `side_labels` alongside `mesh.tris` and `attribution`.
  8. `split_pinch_vertices` (`stage4_relocate.rs`) and `compact_unreferenced_verts` (`stage4_correct/collapse.rs`) — rewrite vertex indices inside `mesh.tris` in place without adding, removing, or reordering triangle slots; take `&[TriangleSideLabel]` and `debug_assert_eq!(side_labels.len(), mesh.tris.len())`. (Vertex-only `&mut Mesh` helpers `apply_boundary_relocations` and `corner_transit_apply`'s rollback closure leave `mesh.tris` untouched.)
- **Hand-off assertion & pins:** In `reconstruct_topology_stage4` (`stage5_topology.rs`), immediately before `emit_topology`, `debug_assert_eq!` verifies `side_labels.len() == mesh.tris.len() == attribution.attributions.len()` and `side_labels.keep_set(op) == (0..mesh.tris.len()).collect::<Vec<_>>()`. Unit pins in `crates/yang-rs/src/tests_unit/s442_side_labels.rs` (plus `s451_crease_domain.rs` and `stage4_construct.rs` inline tests); debug `yang-rs` (1521 passed, 0 failed) and `kernel-v2` (869 passed, 0 failed) green; canonical release corpus `360C / 0W / 9E / 5EE / 0T` over 374 (0 moved cases, `928.7s` wall vs 2026-10-25 `~930s`).

### Pre-I3 cost measurement (2026-10-27)

Measured at `cae429f2` (post-I1, pre-I3) under booked isolation (`ASSAY_JOBS=1`,
`ASSAY_CASE_TIMEOUT_SECS=900`, `YANG_STAGE_TIME_PROBE=1`, `YANG_KEEP_PROBE=1`,
`cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`)
across six corpus cases spanning arrangement sizes (`344` to `804,340` triangles):

| Case (wall) | Op / rung | `la tris` ($T_{\text{full}}$) | `kept` | Stage-4 entry `tris` ($T_{\text{s4}}$) | $r = T_{\text{full}} / T_{\text{s4}}$ ($r^2$) | Verbatim `[stage-time]` & `[s4-lap]` | Projected $O(T^2)$ $\Delta t$ |
|---|---|---:|---:|---:|---:|---|---:|
| `C0058` (`56.84s`, 2 replays + check) | `Union` natural | `344` | `204` | `204` | `1.69×` (`2.84×`) | `total=0.05s pre_s2=0.00 s2=0.03 keep_resolve=0.00 s4_emit=0.02` (`441-update 0.00s`) | `+<0.1s` |
| `P0003` (`0.45s`) | `Subtract` natural | `584` | `96` | `96` | `6.08×` (`37.0×`) | `total=0.02s pre_s2=0.00 s2=0.02 keep_resolve=0.00 s4_emit=0.00` | `+<0.1s` |
| | `Subtract` `iter 0 k=2` | `1788` | `142` | `142` | `12.59×` (`158.5×`) | `total=0.04s pre_s2=0.00 s2=0.04 keep_resolve=0.00 s4_emit=0.00` | `+<0.1s` |
| `P0053` (`8.33s`) | `Subtract` natural (STOP) | `4740` | `3058` | `3058` | `1.55×` (`2.40×`) | `STOPped total=0.55s pre_s2=0.07 s2=0.38 keep_resolve=0.04` | `+0.1s` |
| | `Subtract` `iter 0 k=2` (STOP) | `4792` | `3062` | `3062` | `1.56×` (`2.45×`) | `STOPped total=0.56s pre_s2=0.07 s2=0.37 keep_resolve=0.04` (`before-3c-merge 0.02s 441-update 0.01s before-transit 0.01s`) | `+0.1s` |
| | `Subtract` `iter 1 k=2` | `5136` | `3196` | `3196` | `1.61×` (`2.58×`) | `total=3.46s pre_s2=0.07 s2=0.40 keep_resolve=0.04 s4_emit=2.96` (`phase-a 0.01s before-3c-merge 0.01s 441-update 0.01s before-transit 0.01s`; rest is `emit_topology`, which stays kept-only) | `+<0.2s` |
| `R0085` (`250.44s`, 2 replays of 2-op tree) | Op 1 `Union` natural (STOP) | `33395` | `27467` | `26838` | `1.24×` (`1.55×`) | `STOPped total=32.71s/37.42s pre_s2=4.61/4.95 s2=2.27/2.41 keep_resolve=18.50/20.63` (`before-3c-merge 7.11s/9.15s 441-update 0.06s/0.07s`) | `+4.5s`/replay |
| | Op 1 `Union` `iter 0 k=8` | `143800` | `137214` | `136484` | `1.05×` (`1.11×`) | `total=16.60s/19.37s pre_s2=6.22/6.98 s2=4.07/4.30 keep_resolve=0.84/0.92 s4_emit=5.47/7.15` (`phase-a 0.19s/0.20s before-3c-merge 3.85s/4.94s 441-update 0.26s/0.33s before-transit 0.31s/0.42s`) | `+0.8s`/replay |
| | Op 2 `Union` natural | `25968` | `19770` | `19230` | `1.35×` (`1.82×`) | `total=46.12s/47.55s pre_s2=28.43/29.69 s2=13.21/13.40 keep_resolve=1.99/1.97 s4_emit=2.50/2.49` (`phase-a 0.13s before-3c-merge 0.88s 441-update 0.18s before-transit 0.16s/0.15s`) | `+2.0s`/replay |
| `R0044` (`430.91s`) | `Union` natural (STOP) | `102588` | `100212` | `100212` | `1.024×` (`1.048×`) | `STOPped total=26.62s pre_s2=0.17 s2=1.29 keep_resolve=0.08` (`phase-a 0.15s before-3c-merge 23.91s 441-update 0.28s before-transit 0.26s transit 0.07s`) | `+1.2s` |
| | `Union` `iter 0 k=4` | `403684` | `396142` | `396142` | `1.019×` (`1.038×`) | `total=77.98s pre_s2=0.58 s2=5.10 keep_resolve=0.38 s4_emit=71.87` (`phase-a 0.66s before-3c-merge 61.46s 441-update 2.07s before-transit 1.42s transit 0.54s`) | `+2.7s` |
| | `Union` `iter 1 k=2` | `804340` | `789910` | `789910` | `1.018×` (`1.037×`) | `total=151.48s pre_s2=1.18 s2=35.10 keep_resolve=0.86 s4_emit=114.18` (`phase-a 1.55s before-3c-merge 81.70s 441-update 8.56s before-transit 4.07s transit 0.25s`) | `+4.2s` |
| `F0067` (`547.56s`, 2 replays of 9-op tree) | Ops 1–8 `Union` | `72..11108` | `72..11108` | `72..10528` | `1.00–1.06×` (`≤1.11×`) | Ops 1–7 `s4_emit=0.00..0.05s`; Op 8 `total=10.21s/10.33s s2=4.28/4.31 s4_emit=0.16/0.17` | `+<0.1s`/replay |
| | Op 9 `Union` natural + `iter 0..3 k=2` | `15450..17158` | `15450..17158` | `13544..15052` | `1.14×` (`1.30×`) | `total=42.92s..58.64s pre_s2=9.95..14.67 s2=29.66..40.89 keep_resolve=2.19..2.57 s4_emit=0.54..1.23` (`before-3c-merge 0.02..0.17s 441-update 0.09..0.16s`; `1906..2106` `[InputId(0), InputId(1)]` overlap-sheet tris retained through Stage 4 under I3) | `+1.7s`/replay |

**Feasibility verdict:** On the two slowest corpus cases (`F0067` at `547.56s`, dominated by Stage 2 `s2=29.66..40.89s`/rung with `s4_emit ≤ 1.23s`; `R0044` at `430.91s`, where `Union` already retains `98.2%` of the `804,340`-triangle arrangement so $r = 1.018\times$, $r^2 = 1.037\times$), even worst-case $O(T^2)$ scaling on every Stage-4 pass adds `< 9s` per case (`~551s` and `~439s`), leaving `> 340s` of headroom below the `900s` corpus timeout. Higher full/kept ratios occur on `Subtract` cases where a large cutter lies mostly outside the target (`P0003`: `12.59×` at `1788 / 142`; `P0053`: `1.61×` at `5136 / 3196`), where Stage 4 itself runs in `< 0.05s`. I3 is feasible within the `900s` budget without early-outs.

**I3 — Stage 4 on the full arrangement, keep afterwards.** Stage 4 receives
the welded full `la.mesh` with N4 attribution on every triangle and I1's
labels; the keep, the winding flip and the membrane rule run after it;
`reconstruct_topology_stage4` splits into Stage 4 (full mesh) and Phase A +
emission (kept mesh). Required: flood key `(attribution, cherchi patch)`;
curve incidence deduped by `(input, surface)`; the unzip's other side read
per operand; membrane cancellation and pinch splitting per operand; a
per-operand closed-manifold gate in place of the vacuous half-edge balance.
This restores §4.3 → §4.4.1 → classify literally: r_A = r_B = r through the
shared vertex index on two trimmed meshes. Cost: the full arrangement is
about 1.6–1.7× the kept submesh (P0053 5,722 vs 3,612; 6,388 vs 3,882;
two canaries 420/246, 840/480 — `YANG_KEEP_PROBE`), and Stage 4's
whole-list passes (§4.4.1(b) merge, the §4.5.3 sweep's `compute_phase_a`
per pass, the unzip) are up to O(T²) — about 2.7× worst case. Measure before
flipping. A "band" variant (keep a one-ring of dropped triangles) is
rejected: it leaves open boundaries that break the cycles and the gate.
*(I3a full-arrangement Stage-4 primitives and unit pins landed 2026-10-27,
unwired in `boolean_once`, including exact `TriangleSideLabel` scoping in
`collapse_vertex_scoped` / `remove_doubled_membranes_scoped`, CW-complex
per-patch interior-chord counting in `check_watertight_2manifold_per_operand`,
and `BoolOp::Xor` winding parity in `flip_winding_for_op` — 9 new pins in
`s442_side_labels.rs` + `stage4_construct.rs`, `yang-rs` `1530 passed; 0 failed;
8 ignored`. Empirical I3b evaluation wiring `boolean_once` across all 76
`yang-rs` targets (`1526 passed; 3 failed; 8 ignored` initially, with
`yr10_adversary` `4 passed; 0 failed` and `n2_junction_cluster` `5 passed; 0
failed` after the exact-`TriangleSideLabel` and CW-chord hardenings above, plus
`ASSAY_CASE=C0058` `SUPPORTED_CORRECT` in `47.64s`) and all 82 `kernel-v2`
targets (`80/82` targets pass, `865 passed; 4 failed; 10 ignored`) hit §3(d)'s
mandatory STOPs on `tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points`,
corpus case `R0063`, and `b2_pipe`'s 3 `s_bend()` tests. `I3b` `boolean_once`
flip is therefore sequenced immediately after Roadmap F2 retires pre-CDT 2D
relabelling, `(3d)` post-hoc unzip, and Stage-5 index-parity decimation.)*

**I2 — the Case-IV rule-out, re-keyed.** With I3 the phantom certificate
returns to `boolean_once` with `la` alive: merge the patches across the
phantom edges, relabel the merged patch by one new ray (a new f64 ray
caster against the updated other operand, or a cherchi-rs Stage-2
re-entry), and re-keep. Because of §3(a)'s watertightness catch it lands
WITH §4.5.2 locality (M-1): the sag is re-meshed in the refined region.
C0117 and N68 are its customers; the Case-IV phantom boost retires with it.

Order: I1, then I3, then I2 inside the M-1 work. I1 is safe to start now;
I3 waits for the measurement of §5's cost on the corpus at I1.

## 6. I3b built (2026-12-09), wired 2026-12-10 (§6.7)

**What is built.** `boolean::CLASSIFY_AFTER_UPDATE` (a constant, `false`)
selects §4.4.2's order (`:574-578`). With it on, `boolean_once` sends every
triangle of the arrangement to `reconstruct_topology_stage4` with its side
label, Stage 4 runs in its full-arrangement form (the I3a primitives; the
passes F2 added since were written to take the flag), and
`stage5_topology::keep_op_triangles_after_update` then keeps the op's
triangles, gives them the result's winding, and reads the kept mesh's
boundary again. The October trial was never committed and had to be
rebuilt; this is that trial as code, off, with pins
(`tests_unit/s442_classify_after_update.rs`: the keep by side label in every
op, the shell gate, the unresolved overlap sheet, the scoped pleat, and both
orders agreeing on three plain crossings in every op).

**Two kept-only reads §4's table did not list.** The coincident-triangle
guards ahead of Stage 4 — the collapsed-wedge dedup (I6.5) and the
sub-resolution pleat cancellation (I6.6) — pair an A triangle with a B
triangle on one triple by winding. On the whole arrangement those are two
sheets awaiting classification, so both are scoped to one side there, and
the pleat cancellation runs again on the kept mesh, where a sliver of each
operand is a pleat.

**A lines-only build is unchanged.** Stage 4 does not run on it, so nothing
is updated between the arrangement and the keep, and the two orders are the
same order. The pinch split and the shell gate of the kept mesh run only
where Stage 4 ran, as today (C0046's corner contact stays the wall it is;
C0055's tangent line stays CORRECT).

**Measured with the order switched on** (one release binary, a temporary
switch since replaced by the constant):

- yang-rs unit tests: 1,119 pass, none fail.
- yang-rs integration tests: 1,472 pass, 88 fail in 27 binaries. Most of the
  88 are the `yr8`–`yr23` files, whose hand-built arrangements hold only the
  kept triangles (not checked test by test). Three run the native producer:
  the C0058 pin below, `s43_curve_domain::union_holds_the_sliver_at_every_rim_phase`
  (the base disc is emitted as 1 face for 2) and
  `m8_disc_coplanar::disc_disc_crossing_subtract_is_loud_until_exact_arc_crossing`
  (returns a body). The last two are unread.
- Corpus: 356C / 1W / 12E / 5EE / 0T for 360C / 0W / 9E / 5EE / 0T
  (re-measured with the constant flipped in a scratch build, after §6.1's
  rule: the same four). The four that move:

| Case | Today | Switched on | What it is |
|---|---|---|---|
| F0060 | CORRECT | **WRONG** | The line pinch. The render mesh has three four-use edges on the two tangent lines, each between four distinct faces, and no pairing of the four that the B-Rep backs (`line_pinch_sheets` returns none; "3 unpaired edges … 3 non-manifold", 4 solids). At entry the arrangement holds 27 / 33 / 45 / 69 tangential-contact vertices on the four rungs; 8 survive to the keep. Three rungs split 6 with one edge refused as four-valent; the adopted rung splits 8 with none refused. Which pairing the B-Rep holds is unread. |
| R0061 | CORRECT | ERROR | A patch of the side the op drops is folded when the update reads it: two boundary half-edges run into vertex 215 and none out. The update's boundary walk refuses (`phase_a_err`), the update is declined, and the per-operand shell gate stops on the fold (double-cover edges around one vertex). The same on every rung. Today's order has the same refusal at natural density and the §4.5.2 loop repairs it at the next. |
| P0038 | CORRECT | ERROR | A zero-area triangle of the dropped side, `[14, 15, 11]`: three points on one line of the plane `z = 0` (height ratio 7.5e-17), vertex 11 relocated. `validate_relocated_triangles` stops. The update census reads its patch as rebuilt with the triangle kept (`ok+degen`). The same triangle on all five rungs. |
| F0055 | CORRECT | ERROR | The boundary is read on the kept mesh — it has to be: the keep renumbers every triangle — so the build is emitted from the refined mesh. That is `specs/yang_f2_fig11b_cdt_input_merge.md` §8.29's dip, same detail string, which the owner holds. |

**The C0058 pin** (`tangency_pinch_split::c0058_authored_geometry_union_mints_its_tangent_points`;
the corpus case C0058 is CORRECT in both orders), read to its cause. One
intersection point (entry `(0.1223, 0.3603, 0.9593)`) is relocated, in both
orders, 0.135 along its ellipse to `(−0.00198, 0.399995, 0.99260)`: 7.66e-3
past the minted tangent point `(0, 0.4, 1)`, across cylinder A's seam. The
§4.5.3 sweep removes its two chain neighbours onto the tangent point, which
leaves the curve running out to the point and back. In three of the four
patches around it the point's triangles are then two opposite pairs on one
triple and cancel. In the fourth (A inside B) they are a closed fan of three
around it, so it stays: a vertex in the interior of a patch, on no curve,
at a position across the seam. The refinement then gives it 2,049 uses, the
update leaves the patch as it is, and `boundary_domain_postcondition`
reports it ("left A:0 across edge 2, 1.98e-3"); the refined rungs stop
elsewhere and the build ends `RefinementExhausted`. Union keeps A outside
B, where the point is gone, which is why today's order passes. The paper
removes the point from the curve (`:746-751`) and rebuilds each patch from
the curve and the operand's own mesh (`:550-561`); a removed point is in
neither.

**Today's order fails the same pair in another op.** On the C0058 pin's two
cylinders today: `A ∪ B`, `A ∩ B` and `A − B` complete; `B − A` ends
`NonManifoldOutput`. Unread, and no corpus case holds it.

**What the four share.** Stage 4 ahead of the keep does not read the op, so
whatever it leaves on a patch is there for every op; today only the op that
drops the patch escapes it. Each of R0061, P0038 and the C0058 pin is a
state of a patch that the §4.4.1 update does not rebuild: a folded
boundary the walk refuses, a zero-area triangle, a removed curve point left
as a patch vertex. They are customers of the update, of the kind F2 worked
through on the kept side.

**What the flip waits on.** (1) ~~P0038's zero-area triangle~~ — answered,
§6.3 (R0061: §6.2). (2) ~~F0060's line pinch on the whole
arrangement~~ — built 2026-12-10 on the owner's option 1, §6.4. (3) ~~The owner's word on F0055's dip~~ — given 2026-12-09:
F0055's loud ERROR is a named dip of the flip, taken when it lands and not
before. (4) ~~The mock arrangements of `yr8`–`yr23`~~ — the whole
arrangement, labelled truthfully, §6.6. (5) ~~The two unread native tests~~ — read, §6.5: one
answered, one a pin to restate when the flip lands. All five answered,
the constant is `true` since 2026-12-10 (§6.7).

### 6.1 The removed curve point: a curve left running out and back (2026-12-09, landed)

**The paper.** §4.5.3: "For a reversal point p_r, we remove its next point
and reconnect the curve … If no such next point can be found, we remove p_r
and restart the correction from p_b" (`:746-751`). The test is on the
reconnected curve.

**The site the sweep could not read.** The sweep reads each curve from the
mesh as a chain of edges that bound a patch (`curve_chains`). A closed chain
of three points, one of them C's endpoint, becomes on a removal two points
joined twice: C runs out from its endpoint to the other point and back. By
the paper's test that point is reversed (the polyline's tangent turns
through π there) and its next point is the endpoint, so it is removed. But
the doubled edge bounds no patch — on each side its two triangles either
face each other or are one triple twice and cancel — so no chain holds it
and the sweep never visits the point. Where the triangles around it all
cancel the vertex goes with them; where one patch keeps a closed fan around
it, it stays, as a vertex of that patch on no curve. That is the C0058 pin's
vertex above.

**The rule, at the removal that makes the site.** When a removal leaves a
closed chain of three with two points, exactly one of them an endpoint of
C, the other is removed onto the endpoint, under the sweep's 2·d_ε gate (a
longer move is recorded as an unresolved reversal, loud). Nothing else
changes: an open chain, a longer one, two endpoints or none are left as
they are.

**Measured, today's order** (rule on against off, one binary, a temporary
switch since deleted):

- Corpus: `results.json` identical, 360C / 0W / 9E / 5EE / 0T. The rule
  removes a point in five cases (P0020 19 times, R0061 7, P0053 4, P0028 and
  P0052 once each).
- Rigid-motion sweep, 1,870 lines: 1,386 OK / 104 ERR / 6 DIFF. The rule
  removes a point in 38 builds of 11 cases (those five, and moved builds of
  C0058, P0002, P0035, P0046, R0016, R0020); every line of those 11 cases
  is identical with the rule off, hash included.

On these builds the points it removes change no emitted body.

**Measured, the order flipped:** the C0058 pin's pair completes in union at
natural density (pin
`s442_classify_after_update::a_curve_left_running_out_and_back_loses_its_point_on_the_whole_arrangement`;
without the rule it ends `RefinementExhausted` on "v70 left A:0 across edge
2"). The corpus is the four of the table.

**A reading.** The paper states the rule for a point of C with a next
point; applying it where the reconnected curve returns to the point it left
is this spec's reading of `:746-751`. The owner signed it 2026-12-09
(N29 amendment).

### 6.2 R0061: a refused operand shell named no face (2026-12-09, landed)

With §6.1 in, R0061's natural run on the whole arrangement ends at the
per-operand shell gate: one operand's shell reads χ = −1 (13 over-covered
edges around a gear-tooth corner about 1e-4 across, where the sweep removes
28 points). Today's order meets the same region at natural density, names
its faces and is adopted at the first refined rung. On the whole
arrangement the failure named no face (`ReassemblyStop faces=[]`), so the
§4.5.2 loop had nothing to refine and the natural stop stood.

The gate (`check_watertight_2manifold_per_operand`, I3a) counts an edge that
two side-label patches each cross as their own interior diagonal as two
edges of the glued surface. Its failure site was read by `euler_sites`,
which counts it once: the shell the gate refused at χ = −1 came out even
there, and no site was made. The site is now read with the gate's count
(`failures::euler_sites_with_patch_labels`, called only from that gate;
today's order does not reach it). R0061 on the whole arrangement: natural
`NonManifoldMesh faces=[(A, 2)]`, adopted at the first rung, CORRECT. Pin:
`s442_classify_after_update::a_refused_operand_shell_names_its_faces_by_the_gates_own_count`.

### 6.3 P0038: a curve whose two ends are one point (2026-12-09, landed)

P0038's third boolean unites a diamond prism (with a tilted prism on it)
and a cylinder. A's bottom plane cuts the cylinder along a ruling, and the
ruling ends on an edge of A. The cylinder's mesh holds the ruling as an
edge up to that end. One facet beyond it dips through the plane and meets
A's edge a second time, 0.02 off. Both meetings are the corner of A's two
faces and the cylinder; they relocate to one position and §4.3.3's
same-point merge makes them one vertex. The curve between them had one
point. After the merge it runs out from the corner to that point and back,
its two edges one mesh edge that bounds no patch — §6.1's site, made by a
merge and not by a removal. The point, relocated onto the ruling, lies
between the ruling's two ends, and the triangle of A's plane on those three
vertices has zero area.

**It was a defect of today's order.** That triangle is on the side of A's
plane inside the cylinder. Union drops it, so P0038 was CORRECT; `A ∩ B`
of the same two operands keeps it and stopped on
`Stage4RegionInvalid { DegenerateTriangle }` at every density (the failure
names A's plane alone, whose refinement changes nothing). No corpus case
holds that intersect.

**The rule.** `merge_same_point_classes` reads the chains ahead of each
merge (`reversal::out_and_back_after_merge`): an open chain `end, point,
end'` of intersection edges of one surface pair whose ends the merge joins.
After the merge the point is removed onto the end by the helper §6.1's
site uses (`reversal::remove_out_and_back_point`: the 2·d_ε gate, a longer
move recorded as an unresolved reversal).

**Only where the surfaces cross.** §4.5.3 judges a reversal against C's
tangent `n_A × n_B` (`:736-742`). Where the two surfaces are tangent at the
point the curve has no direction, and the two edges are the two sides of a
tangent contact: a cylinder touching a plane along a ruling, whose mesh
makes a lens of two rulings that close at both ends. The far end of the
lens is then the "point", at the same distance at every density. Read
without this condition the gate refused it loudly and F0055 moved rigidly
(motion 1) went from OK to ERROR, and P0026 (motion 1) from one ERROR to
another; with it both lines are this morning's.

**A chain that cannot be read ahead of the merge has no site.** Two points
of one class can leave an intersection edge matching two curves until they
are merged (C0058 moved rigidly: `AmbiguousCurve`). The merge is made and
the sweep reads the chains after it, as before.

**Measured, today's order.** Corpus 360C / 0W / 9E / 5EE, `results.json`
byte-identical. The rule removes a point in 8 corpus cases (P0005, P0020,
P0028, P0038, P0053, P0055, R0016, R0061) and 40 rigid-motion builds of 11
cases (those and F0049, P0035, P0051). The gate refuses a site in 13 sweep
builds of 4 cases (P0020, P0053, P0055, R0016). The sweep is 1,386 OK /
104 ERR / 6 DIFF as before, and 6 of its 1,870 lines change, all OK → OK
with the body count, χ and exact volume unchanged: P0055 motion 3, and
R0016 unmoved and under its four motions. In R0016 the refusal is new work:
the natural run and the first rung now record the reversal (the removal
would move 1.856e-3 against 2·d_ε = 1.3e-3) and the build is adopted at the
second rung, where it was adopted at natural density with the point left in
a patch.

**Measured, order flipped (scratch build).** 358C / 1W / 10E / 5EE: the
movers are F0060 and F0055. P0038 and R0061 are CORRECT.

Pins: `s442_classify_after_update::merging_the_two_ends_of_a_curve_removes_the_point_between_them`
(P0038's operands; red without the rule on `A ∩ B` classifying first) and
`a_merge_of_a_curves_two_ends_is_read_as_out_and_back` (the reader: a
crossing pair, a tangent pair, a longer chain, an operand's own edges).

**The reading.** The owner signed the out-and-back reading of `:746-751`
on 2026-12-09 as put for the removal-made site: "applied where the
reconnected curve returns to the point it left". This is that statement at
the second step that reconnects a curve; it is recorded under N29 as the
same reading at a second site and reported to the owner as such.

### 6.4 F0060: the line pinch on the whole arrangement — read 2026-12-09, built 2026-12-10

F0060 is A, a cylinder with caps at z = ±0.3, less B, an equal cylinder on
the y axis: B's side is tangent to both cap planes along a diameter, and
A's side to B's caps. The result is pinched along those lines. By the
owner's ruling (2026-11-26, `yang_f2_fig11b_cdt_input_merge.md` §8.3) each
sheet holds its own copy of the line.

**Today's order.** The kept mesh at Stage-4 entry has 14 edges used four
times, all on the tangent lines, each `2 × A + 2 × B` with one triangle of
each operand in each direction. That signature forces the pairing
(`edge_pinch_sheets`), the entry split makes one copy of each line vertex
per sheet (10 copies), and the same-point merge keeps the copies apart
(`pinch_sheets`). `yang_tangency_pinch_split.md` §0a.3 measured why the
split is at entry: after the merge the whole diameter is one edge that B's
side covers four times, "with no A/B split left to read".

**The order flipped.** At entry the mesh is the whole arrangement: 482
triangles, 113 edges used more than twice, because every intersection edge
there carries two triangles of each operand. A tangent line's edges are
told from a crossing's by the side labels — across a crossing each
operand's `inside` flips, across a tangent line it does not
(`detect_arrangement_tangential_contact_verts`) — but whether the RESULT is
pinched there depends on the op: all four triangles are kept by `A − B`
here, and only A's two by `A ∪ B`. The built code therefore records the
line's vertices at entry and splits after the keep.

Between the two the line is lost. Both of an operand's triangles on a
tangent-line edge carry one label, so on the whole arrangement the line is
INTERIOR to a patch of each operand, where today's entry split makes it the
boundary between an A patch and a B patch of each sheet. Stage 4's
same-point merge and the §4.4.1 rebuild treat its points as patch interior
and remove them: after them the mesh has three edges that ONE operand
covers four times and the other not at all — `(1,9)` the bottom diameter
(4 × B's side), `(24,36)` the top one, `(9,36)` A's side on B's cap plane —
which is what §0a.3 measured for a late split. The per-operand gate refuses
B's shell (χ = 3, edge `(1,7)`) at natural density and the first two rungs,
naming B's side alone. At the third rung the gate passes, the post-keep
split certifies what it finds, and the emitted body has three render edges
used four times that the B-Rep does not back: WRONG at the harness.

**What it needs.** The sheets have to exist before the same-point merge,
and a sheet is a pairing of triangles the op keeps. Two ways:

1. *Split at entry where the op keeps the line's four triangles.* Read the
   keep and the result's winding from the side labels at Stage-4 entry
   (`TriangleSideLabelMap::keep_set`), and run today's certificate and
   split on the lines the detector names and the op keeps whole; a dropped
   triangle at a line vertex goes with the copy it shares an edge with. The
   merges then have `pinch_sheets` as today, and an op that does not pinch
   the result there (`A ∪ B` above) leaves the line patch-interior, as it
   is. Stage 4 reads the op at this one place.
2. *Split at entry from the labels alone, weld back after the keep.* Pair
   the sheets by the `inside` flags for every op, and after the keep weld
   the copies of a line whose partner sheet the op dropped. Stage 4 stays
   blind to the op; the cost is a cut through an operand's face that the
   result does not have, carried through every relocation and rebuild and
   closed afterwards by position.

Either way the per-operand gate must read the copies of a pinch vertex as
one point, or an operand's own shell is cut along the line.

The paper has no line pinch (its curves are regular, `:561-562`; its
tangent case is a point, §4.3.3), so which of the two is built is this
kernel's choice under the owner's ruling. It is put to the owner, with (1)
recommended: it reuses the certificate, the split and the merge protection
today's order has, makes no cut the result lacks, and reads the op where
the ruling's "sheet" is defined.

A body the kernel's own gate passes and the harness finds wrong is a silent
WRONG for as long as it stands. It is reached only with the constant on.

**The owner's word (2026-12-10): option 1.** Built:

- *The entry split on the whole arrangement*
  (`stage4_relocate::split_kept_line_pinches`). At Stage-4 entry a vertex is
  separated where `op` keeps all four triangles of a four-triangle edge
  through it and the certificate holds, read in the RESULT's winding
  (`edge_pinch_sheets_wound`: B of `A − B` still carries its own winding on
  the whole arrangement). Every other edge through the vertex must be kept
  or dropped whole: a two-triangle edge pairs its two, a four-triangle edge
  the op drops entirely holds its four together. A vertex with an edge that
  carries kept AND dropped triangles is not separated here. That is a
  crossing curve, as at a line's END, and two things forbid separating
  there, both measured on the pin below. The two sides of a crossing must be
  one vertex, or the §4.4.1 update samples the curve once per side and the
  operand's shell opens (2,048 unpaired edges of A's side). And the dropped
  patch that meets a line's end between the two sheets (A's side inside B)
  would join them. A line's ends are therefore left to the point split
  after the keep, which reads the kept mesh. Today's order and this split
  make the same copies at a line's interior.
- *The per-operand gate reads a pinch vertex's copies as one point*
  (`check_watertight_2manifold_per_operand`, `pinch_sheets`): the split cuts
  the result's sheets apart, never an operand's own shell.
- *A one-operand line after the keep* (`edge_pinch_sheets_by_patch`, only in
  the post-keep split, only at vertices Stage 4 recorded as tangent-line
  vertices). Where an operand's tangent ruling and the other operand's
  points on it are separate edges in the arrangement (a facet of B's mesh
  lies on the ruling; the cap's points on the line make zero-area triangles
  of B against it), the same-point merge of a line end's two twins (5.5e-17
  apart, a `curve-end` class) folds the two sides of the ruling into one
  edge that B's patch on each side meets twice. On the kept mesh that is a
  pinch of B alone. Two triangles of one patch, one forward and one reverse
  on the edge, are one sheet. On today's order the end is split at entry
  and the twin joins its sheet's copy, so this pairing is not reached there.

Measured. F0060 under the flip: SUPPORTED_CORRECT, 4 shells. With the entry
split alone it is ERROR (`NonManifoldOutput`, the one-operand ruling); with
the patch pairing alone it is WRONG (3 non-manifold render edges): both are
needed. Pin: `a_line_pinch_the_op_keeps_is_split_before_the_merges_on_the_whole_arrangement`,
F0060's pair with B's seam on the top line. Union builds the same body under
either order. Subtract builds at natural density under the flip (before, its
shell was refused at natural density and the first two rungs, and the third
was adopted WRONG), with the same faces. The pin fails without the patch
pairing; the corpus case F0060 fails without the entry split. Today's
order is unchanged (yang-rs 1,571 / 0). Flipped: corpus **359C / 0W / 10E /
5EE**, the held figure less F0055 (the named dip); yang-rs 1,568 / 3, the
three pins the flip commit restates (the constant's own, `m8_disc_coplanar`'s,
and this pin's classify-first half).

**What remains on the pin's subtract** (not a WRONG, recorded). (a) B's
patches by the bottom line are rebuilt as fans from Stage-1 interior points
to the dense crossing curve: 9,444 triangles spanning about 10° about B's
axis, sag about 1.1e-3, inside the face's d_ε (natural density samples B at
30°) but coarser than the classify-first mesh. The flipped volume (0.02450)
is nearer the exact `πr²h − 16r³/3` = 0.02565 than classify-first's
(0.02400). (b) Three zero-area triangles of B on the bottom line survive in
the output mesh, and each sheet's bottom line keeps two interior points as
B-Rep vertices (42 edges against 36). Both are the zero-area triangles
B's ruling makes against the cap's points on the line, which today's order
removes and this order does not; they belong to F6 (emission) unless the
flip's measurement says otherwise. (c) `A ∩ B` of the pin's pair fails
under classify-first already (`NonManifoldOutput`, unread).

### 6.5 The two native tests the flip changes (2026-12-09)

**`s43_curve_domain::union_holds_the_sliver_at_every_rim_phase` — a
certificate read where the edge has no curve; answered.** A cylinder stands
on a box top with a 12° arc of its base rim outside the box's wall. With no
regular rim sample in that window the chord between the two minted samples
lies in the wall plane, the output types it wall ∩ cylinder, and that arc
leaves the cylinder face across its base rim: T9
(`curve_domain_postcondition`, ledger N107) refuses the body and the first
refinement rung builds the sliver. With the order flipped the union came
back with nine faces, the sliver missing, and an EMPTY failure set, at
phase 10° and its like.

The certificate was read at the end of Stage 4 on Stage 4's own typing. On
the whole arrangement the chord is also an edge of the cylinder's own base
rim: its four triangles are the wall twice, the cylinder's side and the
base disc, so the edge carries three surfaces and
`build_intersection_curves` (two entries, two operands) gives it no curve.
The keep then leaves the wall and the side on it, and emission types it.
The certificate reads the arc the OUTPUT will carry, so on that order it is
read on the kept mesh, from the typing emission uses
(`reconstruct_topology_stage4`, after `keep_op_triangles_after_update`);
today's order reads it where it did. All 72 phases build the ten-face body
under the flip; pin
`tests_unit/s442_classify_after_update.rs::a_curve_on_an_operands_own_rim_is_held_to_its_faces_after_the_keep`
(the same solids turned 10° about z; fails with the read left in Stage 4).
The flipped corpus is unchanged by it (358C / 1W / 10E / 5EE, F0060 and
F0055).

The other Stage-4 reads of a two-surface edge on the whole arrangement
(`collect_rim_curves`, the rim relocation) have the same blind spot and no
measured customer.

**`m8_disc_coplanar::disc_disc_crossing_subtract_is_loud_until_exact_arc_crossing`
— the flip builds the body the test waits for.** Two unit cylinders stacked
cap on cap, offset by one radius; `B − A` removes nothing. Today the lens
where the caps overlap is its own output face, its two corners are loop
vertices of B's side, and each stands where two rim CHORDS cross, 4.4e-3
off the cylinder: T8 refuses it at every density and the build is loud.
With the order flipped the corners are optimized on the whole arrangement,
where each is a point of both rims, and the kept top cap is one face: the
build returns B — three faces, every rim edge an arc of its own circle
between points on it, every side-triangle vertex within 1.1e-16 of the
cylinder, outward, with the mesh volume of the refined prism (6.0315
against 2π). The test's own text names that body as the right one ("B
unchanged") and says to restate the pin when the crossing is exact. It is
restated in the commit that flips the constant, as
`disc_disc_crossing_subtract_leaves_b_unchanged` (§6.7).

### 6.6 The mock arrangements: the whole arrangement, labelled as a backend labels it (2026-12-09)

The integration fixtures `yr8`–`yr23` drive `boolean()` through a mock
`MeshBoolean` that returns a hand-built `LabeledArrangement`. They held only
the triangles the op keeps. A backend returns the whole arrangement — each
operand's closed shell, subdivided along the intersection, in its own
winding — and the op's keep is the pipeline's. On the §4.4.2 order the
per-operand shell gate reads each operand's shell, and every kept-only mock
stopped there (`NonManifoldOutput`: 85 of the 87 failures the flip showed
in the yang-rs suite).

Each mock now holds both shells: the dropped part of each operand is added
on the kept part's own boundary rings, wound to its operand's outward
normal, and labelled by where it lies; each builder asserts every operand's
shell is closed. Assertions are unchanged.

Reading the labels against the geometry (a centroid-in-shell check, run
once, not kept) found that most of the cylinder and cone mocks were never
the op they were fed as. Their kept triangles — a cylinder band inside a box
and the box's discs inside the rim, or a cone tip inside a box and the box's
cap inside the cone — are the boundary of `A ∩ B`, labelled outside both and
fed as `A ∪ B`: an arrangement no backend returns. They are labelled
truthfully now and their mock-backed calls run `Intersect`, which keeps the
same triangles with the same winding (`yr8`, `yr9`, `yr10`, `yr11`,
`yr18_adversary`, `yr21`, `yr22_adversary`, `yr23_adversary`'s ellipse
mock). `yr18_attribution`'s provenance mock is the boundary of
`cylinder − box`; it runs that op, with the box-top disc in the box's own
winding (the pipeline flips it). Calls on the native backend are unchanged.

**Rebuilt: the θ = α parabola and the hyperbola mocks** (`yr21_cone_ellipse`
oracle6, `yr21_adversary`'s and `yr22_adversary`'s parabola tests,
`yr22_cone_parabola`, `yr23_cone_hyperbola`, `yr23_adversary`'s two). Each
kept a fan of the cone over a short arc of the conic closed by a chord, but
the plane meets the cone along the whole arc out to the base rim, so the
rest of the cone crossed the plane uncut and no boolean of the two operands
kept that set. Each now cuts the cone along the whole arc (the original arc
vertices, off-curve offsets included, unchanged; the extension sampled by
the same rule), cuts the base disc by the segment joining the arc's ends,
and splits the box face into the region inside the cone and the rest. The
hyperbola mocks are `cone ∩ box` (the box contains the apex) and run
`Intersect`; the parabola mocks are `cone − box` and run `Subtract`, the
box triangles in the box's own winding.

The arc's two ends are now corners where three faces meet, and the result
carries them as B-Rep vertices. Three round-trip tests required every end
of every conic edge to be a point of the curve (`yr23_cone_hyperbola`
oracle3, `yr22_cone_parabola` oracle3, `yr22_adversary` P2) — a premise of
the closing chord. Each accepts a vertex end only where it also ends an
output edge that is not the conic; every other end keeps the curve-point
round trip, and at least one relocated curve point is still required.

With the order flipped the yang-rs suite fails 2 (was 87): the pin that
the constant is off, and `m8_disc_coplanar`'s loud subtract (§6.5). Both
change in the commit that flips the constant.

Today's order: yang-rs 1,570 passed, 0 failed.

### 6.7 The flip (2026-12-10)

`boolean::CLASSIFY_AFTER_UPDATE` = `true`. The classify-first order stays
reachable from tests only (`ClassifyFirst` guard in
`tests_unit/s442_classify_after_update.rs`; the test switch is an
`Option<bool>` that overrides the constant either way). Pins restated with
it: the constant's own (`classify_after_update_agrees_with_classify_first_on_plain_crossings`
now builds the classify-first side under the guard), the F0060 pin's
classify-first half, and `m8_disc_coplanar`'s subtract, now
`disc_disc_crossing_subtract_leaves_b_unchanged` (Ok, three faces,
watertight and outward, volume within 6 % of 2π, every side vertex within
1e-9 of its cylinder).

Measured on the commit's tree:

- rewrite tier pass;
- corpus **359C / 0W / 10E / 5EE / 0T**: the held 360C / 0W / 9E / 5EE less
  F0055, the dip the owner took with the flip (its cause is
  `yang_f2_fig11b_cdt_input_merge.md` §8.29's, gate 3.7);
- always-on harness 689 passed, 0 failed;
- rigid-motion sweep, four motions a case: 1,385 OK / 102 ERR / 9 DIFF
  against 1,386 / 104 / 6 on the classify-first order. Five cases move.
  P0055 motion 2 and R0046 motion 3: ERR → OK. F0055: the dip — its
  unmoved build is now the loud one, so motions 0 and 1 read DIFF against
  it. C0043 motion 0: OK → ERR, loud. The union drops B's discs, which are
  now updated before the keep; at the rung the classify-first order adopted,
  the §4.5.2 loop stops on `LocalRefinementRequired` where the coplanar caps
  meet the tangent wall (faces A0, B0, B2) and exhausts at ×16. Motion 3
  was loud on the classify-first order already. Carried by F3. F0060
  motion 2: ERR → DIFF — 3 bodies for 4, the total exact volume equal to
  1e-9, `geo` 2.8e-4. No line is found at entry under that motion, and the
  split after the keep certifies the whole tangent line by its 2A + 2B
  certificate, pairing each operand's two sheets: the two pieces that touch
  along the line are one body. The unmoved build pairs per piece. One
  solid, two readings of one line contact; not a WRONG; carried by N74.

## 7. Ledger

N80 moves OPEN → RESOLVED when I3 lands (the order) — done 2026-12-10,
§6.7. I2 (the Case-IV rule-out the order enables) is F3's, and N68 resolves
with it; N80's subject is the order alone; N81's three §4.4.1 sites become
one under I3. Each increment amends the entries it touches in its own
commit (P2).

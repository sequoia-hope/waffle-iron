# Roadmap to a faithful Yang 2025 implementation

**Status: STANDING PRIORITY from 2026-10-27** (user directive: *"build a
roadmap to faithfulness and let's make that the standing priority"*).
Precedence: governance A15.7 → **this roadmap (sequence and finish line)** →
`specs/yang_faithful_cleanup.md` (substitution table, method, knob policy)
→ the per-mechanism specs each milestone names. Paper cites are line numbers
in `refs/text/yang2025_hybrid_boolean.txt` (`./scripts/extract-papers.sh`).

## 0. Why this is the priority now

The corpus is at **359C / 0W / 10E / 5EE / 0T over 374** (2026-12-31). No
actionable ERROR is left: eight are loud by design or adjudicated, F0055 is
the dip the owner took with F1's flip (kernel 1.0 gate 3.7), and F0064 is
the dip of the paper's d_ε (N85), named against F3's §4.5.2 loop under the
owner's 2026-11-13 ruling (§1 item 4) and not yet read by the owner. More
conversions can no longer measure progress. The code
still does a large share of the paper's work by substitute mechanisms:
Stage-1 arms that predict where the mesh will fail, Stage-4 passes that
repair what in-place relocation broke, a Stage-0 copy of Fig. 11, and an
order of operations the paper does not use. From here, progress means
**the debt goes down while the corpus holds**.

Working the tail is now SUBORDINATE to this roadmap (§4).

## 1. The finish line

The implementation is *faithful* when all four hold:

1. **Ledger:** the debt count at the foot of `docs/yang_deviations.md`'s
   status index (OPEN + DELEGATED + PROPOSED) is **0**. Every surviving
   divergence is PERMANENT, signed in prose with a rationale and a paper
   cite (A15.7 point 3), or HISTORICAL.
2. **Matrix:** every row of `docs/audits/yang_2025_audit.md` is FAITHFUL,
   N/A by a signed scope decision, SILENT with a recorded choice, or
   DEVIATES/PARTIAL with a PERMANENT ledger id. No row is MISSING or ORDER.
3. **Substitutes:** every entry in cleanup §2 (2a Stage-1 arms, 2b repair
   passes, 2c per-surface Stage 1, 2d matrix-found substitutes) is either
   RETIRED or re-graded "keep" because it *is* the paper's operation, with
   that row moved to FAITHFUL.
4. **Corpus held:** WRONG = 0. `SUPPORTED_CORRECT` is the start value (360)
   less the *named dips*, and the prospector per-seed ERROR rate does not
   rise apart from them. A named dip is a case that goes from CORRECT to a
   typed ERROR because a substitute, or a mechanism that is not the paper's,
   was removed (owner ruling 2026-11-13: a small drop in the score is
   acceptable when what was removed was not faithful or not a good
   implementation). Each dip is named in the commit and in §5, against the
   milestone whose mechanism answers it. A dip is never a WRONG, and never
   the price of a change that is not a move toward the paper. At the finish
   line each named case is CORRECT again or adjudicated loud-by-design.
   Slower is acceptable (N67 amendment, "slow and correct first").

## 2. Scoreboard

Report these numbers at every milestone checkpoint, in the commit message
and in §5's log. The corpus score is reported, but it does not count as
progress.

| metric | 2026-10-27 baseline | how measured |
|---|---|---|
| ledger debt | **64** = 18 OPEN (N2, N62, N68, N74, N80–N93) + 44 DELEGATED + 2 PROPOSED (N64, N94) | `./scripts/faithfulness_score.sh` (`docs/yang_deviations.md` status index) |
| matrix rows not yet faithful | **100** of 194: 46 PARTIAL, 37 DEVIATES, 11 MISSING, 6 ORDER (67 FAITHFUL, 12 SILENT, 15 N/A) | `./scripts/faithfulness_score.sh --check` (`docs/audits/yang_2025_audit.md` row status column) |
| live substitutes | Stage-1: `phantom_min_rim_segments`, self-contact guard, `rim_junction_overrides` + P3a + tangent boost (N82), cross-patch folds `cyl_pair_phantom_n` / `face_rim_pair_phantom_n` / `CHART_REFINE_ROUNDS` / P0008 chord split (N88); Stage 0: `stage0/reloc.rs` (N86); Stage 4/5: `collapse_subtauwork_mesh_edges`, `repair_fan_cluster`, `remove_doubled_membranes`, `merge_same_plane_patches`, `solve_crease_transit`, `corner_transit_apply` (N87) | cleanup §2 |
| corpus | 360C / 0W / 9E / 5EE / 0T over 374 (2026-10-30, on-surface oracle in force; 2026-10-29: 357C / 3W — N100 item 3 in R0015, R0026, R0050, converted by Stage-5 emission typing, N60 amendment / N104) | canonical assay, release, 900 s; since 2026-10-29 "held" includes the on-surface oracle (remediation O1) |

## 3. Milestones, in order

Each milestone lists what it builds, what it retires, the ledger entries it
resolves or must re-adjudicate, and its gate. Every increment follows the
cleanup method: spec → gated-off primitive with red/green pins → one wired
increment → corpus run → flip → **retire the substitute in the same
series**. The ledger and the matrix rows move in the same commit (P2).
The "home" of each DELEGATED entry is where its mechanism is next
touched. That is when it gets re-adjudicated (A15.7): resolved, or argued
for and sent to the user in prose for a signature. An entry whose home turns
out to be wrong is moved, not skipped.

**Order: F0 → F1 (I1, I3a) → F5a → F2 → F1's flip (I3b) → F3 → F4 → F5b →
F6 → F7.** The sections below are in that order. F5a comes before F2 because
§4.4.1 "can be totally operated in the parametric domain" (`:560-561`): the
per-patch update, the §4.3 optimization and the B-spline instance all need
the same substrate, and building F2 on charts derived from 3D positions
means building it twice.

**How the conversion is carried out: in place, in this order** (owner,
2026-11-16; reasons in `specs/yang_paper_path.md` §6). Each milestone lands
as wired increments on the production path. An increment holds the corpus
less its named dips (§1 item 4), runs the rigid-motion sweep of the cases its
mechanism touches first, and never admits a WRONG. The core changes tried
early each lost cases to a mechanism the paper puts in front of them (the
N85 d_ε scale and the I3b flip to F2/F3, the I2d retirement to F5b), so the
order above is what makes them land: F5a's substrate, then F2's update on
it, then I3b. The outer substitutes are retired in place on the same terms;
the rim boost, the cross-patch folds and the transits are gone, and
edge-in-plane arm 2 stays (it has a customer the corpus does not hold,
found by moving its anchoring case rigidly).

### F0 — Bookkeeping (no geometry change)

- [x] This roadmap, and CLAUDE.md priority #1 pointing at it.
- [x] Refresh the matrix's Summary table to the live row tallies (`./scripts/faithfulness_score.sh --check`, 2026-10-27).
- [ ] Fix the stale code and paper cites (matrix L-6, L-7) as each entry is
      touched. This is not a separate sweep.
- [x] A scoreboard script (`scripts/faithfulness_score.sh`) that prints §2's
      first two rows from the ledger and matrix, so checkpoints quote a
      computed number.

### F1 — Classify after the update (§4.4.2 order; N80, matrix O-1)

The deepest ORDER finding. The paper trims and updates BOTH meshes, then
classifies (`:572-578`). We classify the raw arrangement and update only
the kept submesh. Every §4.4.1 increment built before this is fixed lands
on the wrong substrate. Spec: `specs/yang_442_classify_after_update.md`.

- [x] **I1:** carry the per-triangle side labels through every Stage-4
      mutator (byte-identical; a debug assertion re-derives today's kept
      set). *(Landed 2026-10-27.)*
- [x] **Measure:** Stage 4 on the full arrangement costs 1.6–1.7× the
      triangles and up to ~2.7× on the O(T²) passes. Time it on the corpus
      before the flip (`YANG_STAGE_TIME_PROBE`, `ASSAY_JOBS=1`). *(Measured
      2026-10-27 across C0058, P0003, P0053, R0085, R0044, F0067 — largest
      cases R0044 430.91s at 1.018× and F0067 547.56s at 1.14× stay >340s
      below the 900s ceiling; see `specs/yang_442_classify_after_update.md` §5
      and N80.)*
- [x] **I3:** Stage 4 on the full welded arrangement; keep, winding flip and
      membrane rule after it. The flood key becomes `(attribution, cherchi
      patch)`, curve incidence is deduped per operand, and a per-operand
      closed-manifold gate replaces the vacuous half-edge balance. This
      gives r_A = r_B = r on two trimmed meshes. *(I3a full-arrangement
      primitives + 9 unit pins landed 2026-10-27; I3b `boolean_once` flip
      stopped per P9/P10 on `R0063`, `tangency_pinch_split`, and `b2_pipe::s_bend`
      — 2026-10-28/30 F2 Steps 1–2 cleared `b2_pipe::s_bend` (`17/17` in
      `0.37s`) and `R0063` (`SUPPORTED_CORRECT` in `4.33s`, advancing
      `smoke_corpus_boundary_categories` past `:904` to `F0060` at `:943`) under
      the reproducible uncommitted I3b trial; still gated on pre-CDT 2D
      `collapse_vertex` relabelling (`c0058`) and full-arrangement Steinmetz
      pinch (`F0060`, `N74`/`N78`); see
      `specs/yang_442_classify_after_update.md` §3(d) and N80/N81.
      2026-12-09: the order is in the tree, built and not wired
      (`boolean::CLASSIFY_AFTER_UPDATE`, spec §6). Switched on, the corpus
      reads 356C / 1W / 12E / 5EE: F0060 WRONG (the line pinch), R0061 and
      P0038 loud on a dropped-side patch the §4.4.1 update does not rebuild,
      F0055 loud on the owner-held dip; the C0058 pin is a removed curve
      point left as a patch vertex. The flip waits on those. The pin and
      R0061 are answered since (spec §6.1, §6.2), and P0038 (§6.3); the
      flipped corpus reads 358C / 1W / 10E / 5EE, F0060 and F0055.
      **F0055 is a named dip of
      the flip (owner, 2026-12-09): its loud ERROR is taken when the flip
      lands, not before.** **Wired 2026-12-10** (`CLASSIFY_AFTER_UPDATE` =
      `true`, after F0060's line pinch on the owner's option 1): corpus
      359C / 0W / 10E / 5EE, F0055 the named dip; N80 RESOLVED.)*
- **Resolves:** N80. **Consolidates:** N81's three §4.4.1 sites (finished
  in F2). **Unblocks:** F2 and F3's Case-IV rule-out (I2).
- **Gate:** corpus held, and the kept set equals today's set except where
  matrix §3(a)–(c) say the order changes the answer, with each such case
  anchored.

**CLOSED 2026-12-10, wired.** The gate is met: corpus held but for F0055,
the named dip the owner took with the flip; every case the order moved
(the C0058 pin, R0061, P0038, F0060) is anchored and answered in
`specs/yang_442_classify_after_update.md` §6. The flip's sweep movers are
carried: C0043 motion 0 by F3, F0060 motion 2's body count by N74.

### F5a — The parameter-domain substrate (D14 first half; matrix 4.2-24, 4.3-05, 4.4-09)

The paper's hybrid representation lives in the parameter domain. Every mesh
vertex has (u, v) on its surface (`:371-374`), every intersection point has
(u, v) on both surfaces by barycentric coordinates (§4.2.3, `:510-519`), the
optimization moves (u, v, s, t) (§4.3, Appendix C), and the update
triangulates in the parametric domain (`:560-562`). The code holds 3D points
and tests them against implicit surfaces (`stage4_relocate.rs`
`relocate_onto_implicit_pair`); it forms no parameter coordinates, and its
patch charts cover planes, cylinders and cones only. That was recorded as
moot while surfaces were analytic-only (D14). With a B-spline instance in
kernel 1.0 it is the first thing to build: a B-spline has no implicit form,
and reaching it by closest-point projection from 3D is the slow, non-unique
route the paper never takes.

Every item here is result-neutral: the gate is the canonical geometry hash
(`WAFFLE_GEOMETRY_HASH_OUT`) identical on all 374 corpus cases.

- [x] **Design session** — the choice in "How the conversion is carried
      out" above (made 2026-11-16: in place), and the spec for the items
      below (`specs/yang_f5a_surface_interface.md`).
- [x] **The surface interface.** One trait every stage reaches a surface
      through: evaluate s(u, v), first and second derivatives, normal, the
      parameter domain with its periodicity and seams, and the two bounding
      operations the paper's guarantees rest on — the control-net distance
      of the sub-patch over a parameter rectangle (Theorem A, Fig. 6,
      `:358-368`) and the normal cone of a sub-patch (Theorem 4.1,
      `:453-460`). Both come from a rational Bézier net, so the interface
      exposes a surface as rational Bézier sub-patches; `stage4_dt.rs`
      already builds exact nets for the quadrics and the torus, and
      `nurbs-rs` gives them for a B-spline by knot insertion. Pointwise
      evaluation alone cannot give a conservative bound. Closest-point
      projection is not part of the interface's required path.
- [x] **The five analytic surfaces are its instances.** No new code matches
      on the surface type inside a general geometric rule. The existing
      matches (686 uses of a `Surface::` variant in 47 non-test files of
      yang-rs, 2026-11-12) are inventoried by rule, and each is either an
      instance method or a recorded closed-form fast path under N7.
      *(Inventory 2026-11-17, increment 4: `docs/audits/f5a_surface_matches.md`;
      47 class-(b) sites converted to `is_affine()`, `affine_plane()` and
      `SurfaceChart::u_period()`; 22 functions keep a class-(b) part, each
      named against F2, F3, F4, F5b or F6.)*
- [x] **Parameter coordinates carried.** Each mesh vertex holds (u, v) on
      every face it lies on, assigned at Stage 1, interpolated at Stage 2
      from the implicit points' barycentric coordinates (§4.2.3), and kept
      in lockstep through every Stage-4/5 mutator, as the per-triangle
      bound already is (N106 groundwork). Nothing reads them yet.
      *(Built 2026-11-17, increment 3: `param_surface/carried.rs`; the
      coordinates the barycentric step starts from come from the closed-form
      inverse, N109; 4.2-24 DEVIATES → PARTIAL.)*
- **Resolves:** matrix 4.2-24 (the barycentric map). **Unblocks:** F2's
  charts, §4.3 seeded from parameter coordinates (4.3-05), F5b.
- **Gate:** corpus byte-identical by canonical hash; the rewrite tier green.

### F2 — §4.4.1 as one per-patch update (N2, N81, N82, N86)

Merge-with-retriangulation replaces relocate-then-repair. Specs:
`specs/yang_441_phase2b_patch_update.md` (increments 2–3) and cleanup
Phase 2b/2c. Per-patch re-CDT has been live since 2026-10-16 on 85 % of
intersected patches.

**CLOSED 2026-12-09 (owner), with every open box carried by a later
milestone or held.** The boxes below stay unchecked as the record of what
was carried; none of them is F2 work any more, and the ledger entries F2
was to resolve stay OPEN under their new homes.

| open box | carried by |
|---|---|
| refusal classes of `update_patch` | the d(T) budget → F5b (N106); a crossing cycle is a recorded T3 site (F3); the cycle that passes one chart point twice is built and held unwired (`PASSES_WIRED`, owner 2026-12-05: C0056 → F3's locality, F0055 → gate 3.7) |
| the patch chart is the parameter domain | done for the update, decimation and the fan rebuilds; the construct pass's line collapse goes with F6 |
| retire the repairs | the pinch split stays for line pinches (owner ruling 2026-11-26; N74); the sub-τ collapse's Stage-1 twins → F5b; the construct line collapse → F6 |
| Fig. 11(b) threshold | increment 2b (classes as CDT input) → F5b with N106; the survivor's face record stays open under N55, re-adjudicated on touch; two points of two curves at one position is a tangent crossing → gate 3.7 |
| sub-step split of Stage 4 | the Case-IV rule-out → F3 (I2) |
| Stage-1 junction mints | F0059 and C0043 → F4 (§4.3.3); P3a stays with its four customers, open under N82 |
| Stage-0 Fig-11 relocation | → F6's 2D Boolean on the curves (N86) |

- [ ] Every refusal class of `update_patch` is either built or named as a
      §4.5.2 site (F-2 did the crossing class). *(2026-10-31: the hole-first
      chart fixed; open — the self-touching split cycle (P0040) and the d(T)
      budget refusal, which is not the paper's operation at all — N106.
      Census 2026-11-21, every run of every corpus case, 16,368 patch
      updates: 14,675 rebuilt; 1,281 refused on the d(T) budget (170 cases,
      recorded nowhere); 349 as crossing cycles (37 cases, a recorded T3
      site); 25 boundary mismatches, 22 mixed attributions, 8 other CDT
      refusals, 7 plans keeping a moved degenerate triangle, 1 chart
      refusal. Where a d(T) refusal leaves in place a chain vertex that a
      relocated junction passed (P0027 moved rigidly), the update's chain
      reading takes it out by a local fan rebuild (N2). Census 2026-11-30
      with the §4.3.4 refinement ahead of the update (spec
      `specs/yang_f2_fig11b_cdt_input_merge.md` §8.24), 16,575 patch
      updates: 14,887 rebuilt; 1,263 refused on the d(T) budget (165
      cases); 376 as crossing cycles (37 cases); 22 mixed attributions, 16
      boundary mismatches and 4 of 5 moved degenerate triangles in F0072,
      whose natural run the §4.5.2 loop then refined — a junction relocated
      past two vertices of the other operand's crease. The Fig. 11(a) chain
      reading takes such a point since 2026-12-01 (N2, spec §8.26) and that
      run is adopted again; 5 CDT duplicate vertices, 1 chart refusal.
      Since 2026-12-01 (spec §8.27) a patch the same-surface merge made of
      several input faces is updated one face at a time: the 22 mixed
      attributions are gone, 20 rebuilt and 2 coaxial-cylinder merges
      (C0044, C0048) refused on the d(T) budget — merges no longer made
      since 2026-12-05 (N111: the cylinder arm is deleted). Census 2026-12-03 at
      `be7fffce`, 16,371 patch updates: 14,737 rebuilt; 1,261 on the d(T)
      budget; 367 crossing cycles; 1 chart refusal (C0065); 5 CDT duplicate
      vertices (F0055, C0056, P0040) — a cycle that passes one chart point
      twice. That class is built and pinned, not wired (spec §8.28,
      `PASSES_WIRED`): wired, C0056 and F0055 stop loudly on what the
      rebuilt patch uncovers — a d_ε-sampled rim crossed by the refined
      circle tangent to it (C0056, F3's locality), and a tangent contact
      the meshes do not find (F0055, gate 3.7). F0055 is CORRECT today
      because a build whose update applies nothing is emitted from the
      boundary read before the §4.3.4 refinement (spec §8.29, measured,
      not landed). The wire-up and that fix each cost a corpus case; the
      owner holds both (2026-12-05). The chart refusal is gone since
      2026-12-05: a torus with holes in it charts as its whole domain
      (`specs/yang_f2_patch_chart.md` §8) and C0065's patch meets the d(T)
      budget like the other torus patches. Every refusal of the update on
      the corpus is now the d(T) budget (N106, F5b), a crossing cycle (a
      recorded T3 site) or the unwired class above.)*
- [ ] **The patch chart is the face's parameter domain** (F5a's interface),
      for every surface: whole-patch sphere and torus charts exist, and a
      cone apex is a point of the domain, not an `ApexInPatch` refusal
      (matrix 4.4-09). *(2026-11-18, spec `specs/yang_f2_patch_chart.md`
      increments 0–2: `stage4_patch_chart::domain_chart` charts any patch on
      its `ParamSurface` domain — disc, azimuth band, tube band, a cap round
      an apex or pole, a sphere zone — and the update takes every patch the
      `SurfaceChart` rebuild cannot; N122. Corpus held, 360C/0W/9E/5EE/0T;
      83 domain charts, 7 rebuilt (P0050, R0032, R0038), the rest refused by
      the d(T) budget (N106 → F5b) or named. An interior vertex relocated
      past the curve is removed, §4.4.1's near-curve removal (P0049's two
      cylinder bands now rebuild; corpus held). 2026-11-20, increment 3:
      the update rebuilds EVERY patch on the domain chart — plane, cylinder
      and cone too — with the seeded retry and the coincident-simplex
      re-plan on it; `SurfaceChart` is out of the update. Corpus held,
      360C/0W/9E/5EE/0T, no category move, every oracle detail identical;
      cone patches rebuilt 2,357 → 2,519, torus 7 → 20. The chain
      decimation's whole-patch fallback is on the domain chart too, and its
      `Surface::Sphere` skip is gone (corpus held). 2026-12-05: a torus
      with holes in it — the one patch the chart still refused — charts as
      the whole domain rectangle, cut along one circle of each family
      (spec §8; corpus `results.json` and the rotation sweep identical).
      2026-12-05: the fan rebuilds — the chain decimation's fans and the
      update's chain-fold fan — run on the domain chart too
      (`rebuild_fan_domain`, spec §9; corpus `results.json` identical, no
      rotation-sweep status moving); `SurfaceChart::new_local` is
      test-only. Open: the construct pass, which goes with its pass.)*
- **Moved to F5b:** retiring the d(T) refusal (N106). It waits on Stage-1
  interior sampling, which is F5b's one CDT per face; F2 closes without it.
- [ ] Retire the repairs it subsumes, one per corpus run, cheapest proof
      first: ~~the §4.4.1(a) unzip~~ *(retired 2026-10-30/31: the split runs
      inside `update_patches_ex` by patch CDT; the unzip's local arms run
      ONLY for the d(T)-budget refusal (N106 — R0059, P0005 need them), every
      other declined component STOPs loudly into §4.5.2; `4.4-12 →
      PARTIAL` — its trigger is still a collapsed triangle, N2)*, ~~`repair_fan_cluster`
      (N58)~~ *(retired 2026-11-24: the update charts a folded patch, so
      the whole-patch CDT replaces lapping triangles; with the pass off,
      all 1,870 rotated builds are line-identical)*, ~~the part rebuild of
      a d(T)-refused folded patch (`rebuild_patch_folds`)~~ *(retired
      2026-11-29, N2: its folds were the beyond-corner collapse's, N112,
      and it rebuilt nothing on the corpus, the sweep or seed 6 since)*,
      ~~the fold-merge corner merge~~ *(retired 2026-11-22, N2: the update
      reads the out-of-order boundary chain as Fig. 11(a) and the Stage-5
      pass then applies in none of 1,870 rotated builds)*, ~~absorb / rehome~~ *(retired 2026-11-21,
      N113: the three arms applied in six measured builds — R0003 unmoved and
      under four rigid motions, one seed-6 candidate — and each emits a
      bit-identical body without them)*, the construct pass's seam replacement
      *(read by action 2026-11-29, N2: its conic reorder is deleted — no
      chain reached it out of curve order on the corpus, the sweep or seed 6;
      its line collapse makes a straight curve one edge of the emitted body
      and goes with F6 — off, R0085 under one motion stops on collinear
      vertices of its own earlier result; its §4.3.4 refinement is the
      sub-step split's: since 2026-11-30 the refinement is made in Stage 4
      ahead of the update, and the pass's own copy, left with no conic to
      refine, is deleted, spec §8.22, §8.23)*,
      ~~`remove_doubled_membranes` (N41)~~ *(retired 2026-11-06: the N106
      inc-2 separation subsumes it, with 0 removals on the corpus, seed 6
      and the refusal-off trial; a residual fin is a loud gate failure and a
      T4 site)*, `collapse_subtauwork_mesh_edges` (N89 item 1) *(censused
      2026-11-25: NOT this milestone's to retire whole. Its edges are four
      populations — two intersection points an ulp apart (merged before
      the update since 2026-11-26; the pass's Stage-4 site now takes nothing
      on the corpus or the sweep), two rim points the boundary-curve relocation
      brings together after the update (R0015), a rim vertex beside a
      vertex inside a face (C0043, harmless), and two points of ONE
      operand's mesh (`pocket_operand_reenters_plain_boolean`, the class it
      was built for). The first two are the Fig. 11(b) item below and the
      Stage-4 split; the last is a Stage-1 defect the paper's update has no
      merge for, and goes with F5b. A merge with the paper's domain in
      place of the pass held the corpus, 1,864 of 1,870 sweep lines, seed 6
      and the always-on harness, and stopped in the rewrite tier on the
      operand-self twins; backed out.)* *(Census 2026-11-06, `YANG_REPAIR_CENSUS`, main corpus: the
      construct pass fires in 230 cases, fold-merge in 6, rehome in 1
      (R0003), `repair_fan_cluster` in 1 (P0020), the pinch split in 4,
      absorb in 0; on seed 6 absorb fires once. Census 2026-11-21 at
      `7caa1a89`, after the one-chart update: the construct pass in 89 cases,
      the corner merge in 4 (F0064, F0067, R0070, R0095), rehome in 1,
      `repair_fan_cluster` in 1, the pinch split in 4, absorb and the
      sub-τ collapse in 0. The same census over four rigid motions a case
      (1,496 builds) names the customers the corpus does not hold: the
      corner merge acts in P0027 and R0050 too, `repair_fan_cluster` in
      P0044, the pinch split in P0053, and the sub-τ collapse in five cases
      (C0043, F0055, F0059, P0041, R0015 — 10 builds), so "0 fires on the
      corpus" does not retire it. Each pass switched off on its own
      customers: the pinch split and `repair_fan_cluster` are load-bearing
      (F0058, F0060, P0057 and P0020 become typed ERRORs without them); the
      corner merge changes no unmoved body and one rotated one — P0027
      motion 0 builds a quietly different body without it (N2, pinned), so
      it stayed until a trigger read such a fold on the emitted body and
      the update put the chain in order in Stage 4. Both landed 2026-11-22.
      T3c reads a loop that folds back over itself along one curve
      (`output_loop_spurs`, N83); §4.5.2 refinement does not remove the
      fold. The merge's sites were two populations (N2): 87 of 113 sat on
      the intersection curve (the on-curve arm, §I13c) and were curve
      vertices §4.5.3 had left in place and recorded, in natural runs the
      loop discards; 26 sat on a crease of one operand. Each of the 26
      arrives at the update as a chain that walks out and back, and the
      update now splits the edge that contains the relocated point
      (Fig. 11(a), `seed_fig11a_chain_folds`). The Stage-5 pass and its
      selector are deleted.)*
- [ ] The Fig. 11(b) merge carries the paper's threshold (N89 item 7; N55
      re-adjudicated), and Fig. 11(c) insert is real, not inherited (M-5).
      *(Spec: `specs/yang_f2_fig11b_cdt_input_merge.md`. Threshold RULED by
      the owner 2026-11-25: "too close" is the same point within roundoff,
      `TAU_WORK·(1+scale)`; a quality threshold is a later, separately
      measured increment. The same-point classes are three paper statements
      — §4.3.3's same-loop removal in five merges of six, the figure's pair
      in 33 of 296 on the corpus, the near-curve removal — and one merge
      serves them all. **Increment 2a LANDED 2026-11-26:** the ordered N55
      scan is deleted; the classes are merged in its place, all at once, so
      the result has no order of pairs. F0060 is CORRECT with each pinch-line
      end one point per sheet (line pinch RULED 2026-11-26, gate 3.7); the
      sub-τ collapse no longer sees an intersection-point pair. Open:
      increment 2b — the classes as input of the update's CDT, which waits
      on N106's d(T) refusals; the survivor's face record; two points of two
      different curves at one position, which no mesh edge joins (F0059
      under one rotation, loud at the render gate — a tangent crossing,
      gate 3.7). F0060 is also the named blocker of F1's I3b.)*
- [ ] Split `stage4_relocate_and_correct_inner` along the paper's
      sub-steps: relocate → §4.3 dedup → §4.5.3 → `update_patch` →
      validate. The §4.3 removals move into optimization (N81). *(Measured
      2026-11-26, `specs/yang_f2_fig11b_cdt_input_merge.md` §8.5: the
      same-point pairs the relocation leaves are merged in three places —
      ahead of the §4.5.3 sweep, by the N55 scan and N47 weld behind it, by
      the sub-τ collapse after the update — and the sweep itself removes a
      third of the Fig. 11(b) pairs as reversals. Since increment 2a the
      place behind the sweep is one order-free merge and no pair reaches the
      update. Landed 2026-11-28 (spec §8.9): the §4.5.3 sweep walks each
      curve as a chain of patch-boundary edges and no patch's boundary loop,
      so a patch folded by a reversal no longer stops the correction that
      unfolds it, and it takes the paper's angle band at every site on one
      planar conic. Landed 2026-11-28 (spec §8.10): the same-point classes
      are merged right after the relocation, so §4.3.3's removal is made
      ahead of §4.5.3 (334 of 367 corpus merges; the rest are classes the
      collapses in between form, merged ahead of the update as before) and
      the sweep meets a class as one point. Landed 2026-11-28 (spec
      §8.11): the PR-KV9 junction-twin collapse is deleted (N121 RESOLVED);
      it was collapsing point-pinch copies the Stage-4 entry split had just
      made, and that call now separates line pinches only. Landed
      2026-11-28 (spec §8.12): the same-point classes read §4.3.3's
      "another point on the same loop" — two intersection points of one
      connected run of intersection edges are one class with or without a
      mesh edge between them — and the weld that took those pairs ahead of
      the sweep is deleted (rotation sweep +3 OK: F0059 once, F0055 twice).
      The reading of "loop" and the sheet a point landing on a line pinch
      joins are signed by the owner (2026-11-28, N55). Landed 2026-11-28
      (spec §8.15): the beyond-corner trim is deleted (N112 RESOLVED) — 427
      of its 454 corpus collapses took points of the intersection inside
      their faces, and the 27 steps that left their face are reversed points
      of the §4.5.3 sweep or failures the §4.5.2 loop refines; no trim runs
      between the class merge and the sweep. Landed 2026-11-30 (spec
      §8.22): the §4.3.4 refinement is made in Stage 4, after the sweep and
      ahead of the update, on every mesh edge of a circle or an ellipse.
      Open: the Case-IV rule-out, still after the update. Landed
      2026-11-28 (spec §8.13): a chain of intersection edges is walked the
      way its curve's tangent `n_A × n_B` points, so "remove its next
      point" follows the two surfaces and no vertex number — a reading of
      `:736-742`, signed by the owner 2026-11-28 (N29); corpus and sweep hold either way. Landed
      2026-11-28 (spec §8.14): the weld's call after the sweep is deleted
      (N47 RESOLVED) — off, every corpus result and sweep line is the same,
      the sub-resolution collapse taking its band pairs (N56). Landed
      2026-11-29 (spec §8.16): that removal at the model tolerance is made
      in Stage 4, right after the class merge and ahead of the sweep and
      the update, for every build that enters Stage 4 (corpus and sweep
      hold); its band, read as the paper's d_p, is signed by the owner
      (2026-11-30, N56).)*
- [x] Re-site the Stage-5 `merge_conic_seam_runs` /
      ~~`decimate_intersection_runs`~~ into §4.4.1 *(2026-10-28/30:
      `stage5_chain_decimate` deleted and re-sited to
      `stage4_chain_decimate::decimate_patch_chains_441` with forward §4.3.4
      endpoint subdivision, operand-anchored closed loops, and `N105`
      class-(b) elision (the `Surface::Sphere` skip retired 2026-11-20);
      `merge_conic_seam_runs` open + operand-anchored closed runs made
      vertex-index-free; 2026-12-05: a closed circle with no operand vertex
      is cut from its first point by position, so the merge reads no vertex
      index — `R0021`, which held that back, is CORRECT under the rewritten
      volume oracle. The merge is §4.4.2's restoration of the boundary curve
      (`:593-595`) and stays at emission — closed on that reading by the
      owner 2026-12-09; see `N81` / `N58` / `N105`)*.
      `merge_same_plane_patches` reviewed 2026-12-05, each arm off alone:
      *the cylinder arm is deleted (N111 RESOLVED: no corpus category,
      rotation-sweep status or kernel test moved; two stacked cylinders keep
      the rim between them). The plane arm stays, ledgered as N123: the
      corpus holds without it and 13 rotation-sweep lines do not (`R0015`,
      `R0079`, `R0021`, `R0023`, `C0043`), one quietly; it goes with F6.*
- [ ] **Stage-1 junction mints retire** into §4.4.1 junction identification
      (N82: `rim_junction_overrides`, P3a, tangent boost). *Each has one
      corpus customer with the other two on: `F0059` (rim insertion), `P0029`
      (P3a), `C0043` (boost). Without the rim insertion `F0060` moved rigidly
      builds a quiet wrong body count, and without P3a `R0009`'s moved builds
      differ in exact volume, so neither goes as a loud dip (ledger N82,
      2026-12-05). `F0059` and `C0043` are tangent configurations — two
      equal cylinders with crossing axes, and a cylinder touching another
      from inside along a generator — and stop at Stage 3, so those two mints
      wait for §4.3.3 (F4), not for the update. `P0029` without P3a was a
      miss at §4.2.1, not in Stage 4: the cut's rim dips through the prism's
      cap where the meshes do not meet, and T6's capture test credited that
      near-miss to the neighbouring wall's crossing. The capture now reads
      the pair's own two faces (`:450-451`), and with P3a off `P0029` builds
      CORRECT; P3a's other customers (`F0057`, `C0058`, `F0084` loud,
      `R0009` quiet) are unchanged, so it stays.*
- [ ] **Stage-0 Fig-11 relocation retires** into the same update (N86,
      `stage0/reloc.rs`); the §4.5.5 overlay itself stays. *Measured
      2026-12-05 (`YANG_REPAIR_CENSUS`, lines `s0_*`): the ladder acts in
      24 of the 81 corpus cases that reach an overlay pair. 14 only
      re-triangulate what a moved vertex folded (flips, re-fans); 10 also
      merge, split, slide, revert or re-order (`F0064`, `F0067`, `F0072`,
      `F0088`, `R0026`, `R0051`, `R0059`, `R0063`, `R0072`, `R0099`),
      because the arc meets the other operand's edges differently from the
      chord it replaced. Both come from running the 2D Boolean on chord
      rings (N25). Since 2026-12-05 the first group is the update's: at
      the head of each pass of the ladder every folded region is rebuilt
      by `rebuild_patch_domain` on the pair's plane
      (`stage0/region_update.rs`), and in all 14 of those cases the ladder
      no longer acts (flips 272 → 79, re-fans 98 → 14, region
      re-triangulations 176 → 23, all in the second group). The second
      group, and with it `stage0/reloc.rs`, goes with F6's 2D Boolean on
      the curves (ledger N86); the item stays open until then.*
- **Re-adjudicate on touch:** N55, N56 (the weld band; N47 RESOLVED
  2026-11-28), N30, N31, N40, N41, N22.
- **Resolves:** N2, N81, N82, N86, N89 item 7 (item 1 retires with F5b).

### F3 — §4.5 failure handling complete (N62, N84, N68, N87, N90, N83)

The paper's answer to every failure is local refinement and a local
re-run. Specs: `specs/yang_452_cp_region.md` (L2, L3),
`specs/yang_442_classify_after_update.md` (I2), cleanup Phase 1 item 4.

- [x] **L2:** collect every T1 failure instead of returning at the first
      fire (N84; about 50 `LocalRefinementRequired` returns). Done
      2026-12-10 for the relocation phase: its 16 stops record the vertex
      and go on, one exit, one C_p span per collected vertex; corpus and
      sweep identical, 12 sweep builds now name 2–4 regions at once.
- [ ] **L2b:** the first-fire stops L2 left (N84): curve typing before
      optimization, the ambiguity and no-skip audits, the chord-band and
      three-tori stops, §4-I9 and `PhantomIntersectionLoop`. None is a
      point pair that failed after optimization, so each needs its paper
      answer read first (most are §4.3 typing, F4's ground), not a
      record-and-continue. *Measured 2026-12-22 on the rotated tail
      (`docs/yang_tail_triage.md`): three cases, three sites, every one
      with the same failure at every rung to ×64 — F0094 ×2 (parallel
      cap planes, N108, F6), F0060 ×2 (the ellipse no-skip audit; a
      tangential triple point of the N74 line contact — B's cap plane
      is tangent to A's cylinder — where the triple Newton is singular:
      §4.3 tangency, F4) and R0081 ×1 (the line∩line
      residue audit; four distinct surfaces at one vertex). R0081's is
      answered (N124): the vertex was exact on all four and the pre-scan
      freeze refused it, reading a near-flat cone's radial residual as a
      distance.*
- [ ] **L3:** recompute the intersections only in the refined region and
      splice the curve between p_f and p_b (`:659-671`; N62 locality).
      *Measured 2026-12-23 (`specs/yang_452_cp_region.md` §5): no outcome
      customer in the corpus or the sweep; at most 15 % of the corpus's
      loop time and 18 % of the moved builds' lies outside the refined
      region, 0.3 % at ×32 and ×64; R0019 and F0067 would save minutes.
      Unbuilt; N62's sign-off is asked of the owner.*
- [ ] **I2:** Case-IV rule-out on the full arrangement
      (`specs/yang_f3_i2_case_iv_filter.md`): a connected curve with no
      converged point is removed, the two patches it separated are merged,
      relabelled by one new ray and re-kept. Designed, not built: no corpus
      case, sweep build or pin has such a curve (D1 census). C0117 and the
      1e-5 coaxial wall, once named here, are Case V (Fig. 8, `:471-473`):
      their phantom runs end on converged points of the cap's circle, and
      the §4.5.2 loop clears them at ×32 and ×64.
- [x] **The loop's ceiling** (N67): `FACE_REFINE_MAX` 16 → 64, first rung
      still capped at 16. Done 2026-12-22: F0064 CORRECT at ×64, C0117
      under four of four rigid motions at ×32, the 1e-5 wall at ×64; the
      cases that never converge stay inside the wasm32 address space
      (1.8 GB at ×64, 5.4 GB at ×128). L3 does not change these numbers:
      at ×64 the refined region is 99.8 % of the triangles.
- [x] Retire the crease and corner transits into the loop (N87): the paper
      sends boundary and corner points to §4.5.2 (`:635-657`, Fig. 13).
      Deleted 2026-11-13; the detection stays and the loop answers every
      case they touched.
- [ ] Finish §4.5.1 for interior points (N90): truncation at C_b,
      continuation on S1 (pinned, unwired), and q1/q2. Every surface pair,
      not only cone+plane and torus.
      *Measured and half done 2026-12-28 (ledger N90). The first strategy
      now runs on every surface pair for a relocated point that left its
      face: a region between two converged points on one surface pair is
      replaced by their midpoint, stepped onto the region's own curve
      (`s451_plan_domain_repairs`, after the §4.5.3 sweep). Corpus
      identical but R0026, which adopts at natural density; no sweep
      status moves. Left: a midpoint whose step leaves its face — Fig. 12
      proper, truncation, continuation and q1/q2 — which the census gave
      its first population (32 corpus points in P0037, R0032, P0049,
      P0045, P0047; no outcome customer, §4.5.2 clears each). Read the
      same day: 16 of the 17 regions are Fig. 12 as drawn (continuation
      on S1 converges in its face, q1 ≠ q2), one triangle layer from the
      crease. The seating's mesh primitive is built and pinned
      (`s451_seat::seat_across_boundary`, spec §17.5).
      **Wired 2026-12-30** (spec §18): the planner truncates the midpoint's
      step at C_b, continues on S1 and solves q1 and q2
      (`s451_plan_seat`); the stage seats them on a copy of the mesh and
      keeps the copy only when every check passes. Corpus held, six
      regions seated (P0047, P0046, R0032; P0047 adopts one rung
      earlier); no sweep status moves. **The window forms, same day**
      (spec §19): the seating reads its window from the mesh — a
      crossing on a crease vertex is that vertex, a strip that reaches
      the crease at a vertex is closed through it, S1's part grows
      across the edges the arc crosses — and declines only a continued
      point outside S1's triangles. Ten corpus regions seat, four
      decline; `results.json` and the sweep identical. **One planner,
      same day** (spec §20): `s451_plan_region` plans a region for both
      collections of failures on every surface pair; the cone + plane
      arm, the torus arm and its three-surface solve at a boundary
      vertex are deleted (matrix `4.5.1-09` DEVIATES → FAITHFUL).
      `results.json` and the sweep identical. **Region by region,
      same day** (spec §21): a region the planner or the mesh declines
      is recorded for §4.5.2 on its own, and the regions the first
      strategy answers are not refined on its account (matrix
      `4.5.1-01` PARTIAL → FAITHFUL). `results.json` identical. Left:
      the owner's two readings.*
- [ ] §4.5.4 detection on the updated mesh for every surface type (N83).
      After F2 the mesh census stops being a record-only check.
      *Measured 2026-12-23 (ledger N83): it cannot be the trigger yet. 142
      of 1,142 adopted meshes carry improper pairs, in 68 CORRECT cases
      and F0055; every mesh whose patches were all rebuilt is clean, and
      51 of the 69 cases have a patch the update refused (mostly d(T),
      N106). N106 comes first, and N106 is F5b's (owner, 2026-11-06: the
      refusal stays until the one CDT per face), so this item waits for
      F5b; whether F3 closes without it is the owner's to say.*
- **Re-adjudicate on touch:** N57, N74, N6 (removal half).
- **Resolves:** N62, N68, N83, N84, N87, N90.

### F4 — §4.3 optimization complete (N91, N92, M-8)

- [x] Tangency by Newton (`:489-492`), small-loop tracing (`:598-601`),
      Fig. 10(c) seeding, and contacts below the model band (N91), with
      the §4.2.2 Gauss map (N92) as the small-loop admission test. The
      cylinder×cylinder Stage-1 tangent mint retires. *(Landed 2026-10-27
      in F4 Steps 1–4; N92 RESOLVED; cross-referenced Stage-1 non-cylinder
      0D tangent mesh insertion and post-collapse single-survivor census
      remain under N82 / N81.)*
- [x] ~~§4.2.2 Gauss-map overlap filter (N92)~~ — FOLDED into N91
      (user, 2026-10-27): built and measured on the parked branch
      `agy/f4-n92-gaussmap` (corpus byte-identical; it only pre-empts the
      exact crossing test), so it lands with N91 as the small-loop
      admission test, not as a standalone pruner. *(RESOLVED 2026-10-27 in
      F4 Step 3 with zero trim-boundary exemption.)*
- [ ] §4.3.4 refinement for every curve, optimizing from the surfaces'
      parameter midpoints, with no 4096 cap (matrix M-8, N7 amendment).
      *(Since 2026-11-30 the refinement is made in Stage 4 with no limit on
      the points of an edge; an edge on a parabola, a hyperbola or a
      degree-4 curve is not refined — 33,569 edges over the corpus runs,
      N81.)* *Measured 2026-12-30 (one binary, counted then applied, not
      landed): on `pm_06_cylinder_cone_intersect_s1` the refinement of the
      open curves inserts 18,274 points and the build still stops in
      kernel-v2's render tessellation, on a patch grown from 18,685
      triangles to 295,809 — every polyline point of a surface-pair curve
      is a B-Rep vertex (matrix `4.4-23`). This item waits for F6's
      "one edge per curve"; its other customer is the OCCT oracle's 237
      sampled-curve rows (gate 1.4), which differ by the chord error of
      such edges.*
- [ ] T6 detection floor from the paper's d_ε (N89 item 2).
- [ ] **An intersection edge is typed after its points converge**
      (§4.3 `:521-534`; N7 with N11, N39, N45, N46;
      `specs/yang_f4_type_after_convergence.md`). Stage 3 picked each
      edge's curve from the arrangement's positions, inside a band of
      d_ε / sin α that has no bound at a tangency, and by the edge's
      direction where two branches were both inside it. The paper
      optimizes each point onto the two surfaces and tests no mesh
      position against a band.
      *(Stage 3 converted 2026-12-31: `type_after_convergence` runs the
      geometric method, and Newton where the tangent planes are parallel,
      on the edge's points and takes the one closed-form curve that holds
      them within d_p. Bands, direction rule and the two line-only
      position rules are deleted from Stage 3, and the Stage-4 line
      relocation reads its line the same way; N39 and N45 RESOLVED.
      Measured first on 23,182,163 corpus edges: none named differently.
      Left: Stage 4 re-derives the line instead of carrying Stage 3's
      answer, and its bands still say how far a relocation may travel
      (N11, N46, the cylinder×cylinder ellipse gate); the converged point
      is not held to its faces' domains (matrix `4.3-14`); and F5b
      increment 3's two
      customers the conversion does not answer by itself — an edge of no
      length at a crossing of two branches (`F0059` on the grid: Fig.
      11(b)'s one point, lands with the increment) and a chain of chord
      points beside a line of tangency, typed and then refused by the
      line loop's travel budget (`C0056` on the grid).)*
- **Re-adjudicate on touch:** N11, N38, N39, N45, N46 (Stage-3 membership
  bands), N29 (exact conic parameters versus the tangent-angle proxy).

### F5b — Stage 1 as §4.1 on the interface (N5, N61, N85, N88, N93, N106, D14)

One parameter-domain CDT per face at the Theorem-A chord bound, built on
F5a's interface. Cleanup Phase 3 and 2c. This goes last among the mechanism
milestones because the cross-patch folds protect cases that F3's local loop
must absorb first.

- [x] d_ε from the B-Rep model's bounding box (`:391-395`, N85).
      *(Landed 2026-12-30: one operand-level bound, read by Stage 1 and
      every readback. Corpus 359C / 0W / 10E / 5EE: `F0064` is a named
      dip against F3's §4.5.2 loop — its last site closes two thirds of
      a rung past the ceiling on a bound 2.56 × coarser. The four losses
      of the October trial hold. Spec `yang_41_deps_from_bbox.md` §6.)*
- [ ] d(T) computed and d_ε certified at Stage 1 (`d_of_t`, N93).
- [ ] One CDT per face with interior sampling, replacing the per-surface
      dispatch (tube, frustum, chart, universal cover, azimuth zipper), with
      cones included (N61), built on F5a's interface.
      *(2026-12-30: the inventory, the order of conversion and the ten
      places the paper leaves to a reading are
      `specs/yang_f5b_stage1_one_cdt_per_face.md`; its first step, the
      §4.1.1 test and the uniform level — `param_surface::quad_bound`,
      `uniform_subdivision_level` — is built and pinned, unwired. The level
      every corpus face would take is measured (spec §5a): at most three,
      1.7 × today's curved triangles in total, and a coarser mesh than
      today's on a quarter of the rows. The face chart from a face's loops
      alone is built and unwired (`stage4_patch_chart::face_chart`; the
      update's chart reads the same `ChartFacts` off its triangles): on
      the corpus it is the triangles' chart on all 21,641 disc, azimuth-
      band and cap faces (spec §5b). 2026-12-31, increment 2 LANDED: every
      cylinder and cone face outside the structured families is the
      §4.1.1 grid and one constrained triangulation on its chart
      (`stage1_tessellate::face_mesh`); the seeded refinement, its halving
      ladder, the universal cover, the ribbon and the cone development
      are deleted, N61 is closed, and the readings the paper leaves open
      are N125, UNSIGNED. Corpus held with no mover. Increment 3, the
      band family: a face's edge lists read as loops and seams, the
      direction of a loop of one closed edge, held points and the seam
      cut are built, reached only by the faces the mesher already has;
      the corpus is the same. A scratch switch sending the whole band
      family through them gives 352C / 0W / 12E / 5EE / 5T (spec §5c):
      of its eight movers five are Stage 3 typing an intersection edge
      before its points converge — F4's item below — so the band family
      follows that item, not a reader of spec §3.)*
- [ ] **The d(T) refusal becomes the paper's per-triangle bound (N106):**
      accept the patch CDT, carry d(T) as each boundary triangle's d_ε(T)
      (§4.1.2 `:357-378`) into the consumers that read d_ε, retire I2d / I2e.
      *(2026-11-06: increment 2 LANDED — the owner-signed separation of an
      update simplex the other operand already holds; with the refusal off
      it converts all eight cases the refusal hid, corpus held. The
      retirement itself is BLOCKED: two pipeline-mesh volume pins lose
      20–23 % because a Stage-1 cylinder has no interior samples — the
      refusal stands in for §4.1 interior sampling, the item above; ledger N106.
      Owner ruling 2026-11-06: the refusal stays until the one CDT per
      face above lands; the retirement then re-runs from branch
      `n106-inc2-land`.)*
- [ ] **A first non-analytic instance** (a ruled / B-spline surface, P&T
      Ch. 10) passes through the pipeline end to end — the proof the
      interface is general, and the substrate for loft booleans
      (`specs/loft.md`, option (b)). Resolves D14.
- [ ] Retire the cross-patch folds (N88) and the self-contact guard (its
      switches go with it, cleanup §4) into the certificate and the loop.
- [ ] One operand's patches share their boundary samples bit for bit
      (§4.1.2 `:395-402`: "re-sample the boundary curves, and reconstruct
      the triangulation around the boundaries"), so its mesh holds no two points an ulp apart and
      the arrangement mints none of its own. Customer: the sub-τ collapse's
      operand-self twins (N89 item 1; pinned by
      `yang-rs/tests/stage6_arc_orientation.rs::pocket_operand_reenters_plain_boolean`,
      an operand that is the output of an earlier boolean);
      `collapse_subtauwork_mesh_edges` retires here.
- **Re-adjudicate on touch:** N5, N9, N27, N28, N34, N35.
- **Resolves:** N5, N61, N85, N88, N93, N106, D14.

### F6 — Stage 0 and output emission (§4.5.5, §4.4.2 restoration)

- [x] Stage-0 wall: the ellipse-bounded planar face (the paper's own Fig.
      24(b), N89 item 4 — resolved 2026-10-27).
- [x] Stage-0 wall: the coincident cylinder (N89 item 5 → **N103** PROPOSED 2026-10-27: audited against §4.5.5 in `specs/yang_455_cosurface_cylinder.md`; shared-frame axial extents and identical overlap meshes on both operands fixed and pinned in `f6_coincident_cylinder.rs`. Open: unify with planar Stage 0 — co-dispatch, pre-Stage-1 weld with the #178 refusal, a 2D (rθ, z) overlay).
- [x] Stage-0 coplanar scan bounds every curve by its own extent (N98 — RESOLVED 2026-10-27 via `geom::curve_aabb`).
- [ ] *(Low priority, user 2026-10-27.)* Unify the coincident-cylinder
      Stage 0 with planar Stage 0 (N103, OPEN — accepted in principle):
      co-dispatch, pre-Stage-1 weld with the #178 refusal (retire PR-6's
      post-arrangement weld and `zband` bucketing), and a 2D (rθ, z) overlay
      in place of the axial-containment special case.
- [ ] Stage-0 gap: two coplanar discs whose rims cross get no overlay
      (N108, found 2026-11-15). Build the lens through the §4.5.5 overlay:
      exact arc ∩ arc corners in both rims and their laterals, one mesh for
      both operands. Customers: F0094 moved rigidly (two bodies in 2 of 4
      motions, a failed auto-union in the other 2). (The subtract pin,
      loud on the classify-first order, builds B since F1's flip:
      `disc_disc_crossing_subtract_leaves_b_unchanged`.)
- [ ] §4.4.2 restoration of a surface-pair curve as ONE edge between its
      junctions, "by fitting the curve in the parametric domain"
      (`:593-595`; matrix `4.4-23`, N94). Today every point of the mesh
      polyline is a B-Rep vertex and every chord an edge. Customer:
      `pm_06_cylinder_cone_intersect_s1`, the named loud dip of
      2026-12-30 — its lens face's degree-4 edge is eight uneven points
      (two pairs 3e-5 m apart) and kernel-v2's render tessellation folds
      on the needle between such a pair. F4's §4.3.4 for every curve
      waits on this.
- [ ] R0023's coplanar cap residue (M8 follow-up; Stage 0's n-ary refusal, N25 — not N17, corrected 2026-10-27; it now fails first as a kernel-v2 cap segment face with < 3 vertices).
- **Re-adjudicate on touch:** N25, N26, N44, N64 (PROPOSED), N10, N12,
  N32, N36, N42, N43.

### F7 — Adjudicate what remains

A sign-off request is prose, with a paper cite and one recommendation,
never a menu (A15.7). One request may cover several entries when they share
one paper passage and one rationale; it names every ledger entry and matrix
row it covers, and each of them records the request it was signed under.
The classes expected: the corrections of bugs in the Cherchi reference
(N13–N24), and closed-form computation of an object the paper computes
numerically (the N7 family). Requests are drafted as each milestone lands,
so the signatures do not queue up behind F6. Expected: N13–N24 (corrections of
bugs in the Cherchi reference, parity-tested) signed PERMANENT, N33
(disjoint-sum passthrough, outside the paper's interacting-solid scope),
N7 already on the A15.1 basis. (D14 is no longer a scope signature: the
user reopened it 2026-10-27 and F5 resolves it; N94's p-curves are
re-adjudicated with F5's interface.) Entries still DELEGATED here are the ones F1–F6 did not touch.

### After the finish line — cost

Speedups come only after the finish line, each one a recorded deviation
measured against the faithful loop (N67 amendment). The §4.5.3 sweep's
whole-mesh `compute_phase_a` per removal (`yang_452_cp_region.md` §6) is
the first known item.

## 4. How the rest of the kernel work fits

- **A WRONG result always comes first.** A new silent-wrong is fixed or made
  loud (P10) immediately, in the paper's form.
- **New ERRORs (corpus, prospector, user files)** are anchored to their
  un-minimized lineage and attached to the milestone whose mechanism
  answers them, as that milestone's *customer*. A case-specific fix that no
  milestone names is not built (cleanup §3: "a substitute that would
  convert a case is not built").
- The loud-ceiling worklist is customers, not milestones. Record which
  milestone each one waits on in `docs/yang_tail_triage.md`.
- **Prospector seeds** keep running as the regression net. The
  "when the tail empties, run the next seed" loop no longer sets the work
  order.
- **Work order:** take the first unchecked item of the earliest open
  milestone in §3's order (F5a is the earliest open one). A milestone may
  start before the previous one closes only where this file says its items
  are independent. F0's items and F4 do not depend on F1.

## 5. Checkpoint log

| date | milestone step | debt | matrix not-faithful | corpus | commit |
|---|---|---|---|---|---|
| 2026-10-27 | roadmap adopted (baseline) | 64 | 100 | 360C / 0W / 9E / 5EE / 0T | — |
| 2026-10-27 | F0 scoreboard script; F1 I1 side labels through Stage 4 (byte-identical, wall 928.7 s) | 64 | 100 | 360C / 0W / 9E / 5EE / 0T | ed1c3658, 13f7fe05 |
| 2026-10-27 | F6 Stage-0 ellipse-bounded planar face (N89 item 4; 5.5-03 → FAITHFUL; Fig. 24(b) 4- and 24-cylinder unions closed solids, exact volume); N92 parked into N91 | 64 | 99 | 360C / 0W / 9E / 5EE / 0T | 8f538a57, 0943381b, d0bd7be4 |
| 2026-10-27 | D14 reopened by the user → OPEN, resolved by F5 (generic parametric-surface interface + first non-analytic instance); row 3-06 N/A → MISSING | 64 | 100 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-10-27 | Literature check: every matrix row re-read against the paper and the code, each change independently reviewed (not-faithful 100 → 139, no geometry changed); N13/N15/N17 RESOLVED; N89 item 3 REOPENED; N98, N99 (bugs) and N100 (eight possible silent paths, census needed) added | 64 | 139 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-10-27 | F5 Steps 1–2: Stage-1 d_ε census vs model AABB; d(T) computed and certified per triangle at Stage 1 (N93; 4.1-24 ORDER → FAITHFUL, 4.1-26 MISSING → PARTIAL). Step 3 (N85, d_ε from the model AABB) trialled and PARKED: it regresses P0046, R0032, P0007, F0084 until F2/F3/Stage-4 land | 64 | 138 | 360C / 0W / 9E / 5EE / 0T | 9919de2c, 9b76ad7d, 718d4f0c, 6240cf30 |
| 2026-10-27 | UL-02 / UL-06 silent-wrong FIXED in cherchi-rs ray cast (N101, N102 RESOLVED): the C++ eight one-ULP perturbations first, then coprime multi-ULP shells, then an exact full-disk certificate routes an unresolved crossing to the rational classifier; the generated ray now checks foreign-plane grazes | 64 | 138 | 360C / 0W / 9E / 5EE / 0T | 2cb63916 |
| 2026-10-27 | N99 FIXED: cherchi-rs projection-axis filter certified on edge differences with a doubled margin and subnormal guard, exact fallback otherwise; UL-04: every orient2d routes through the N24 exact-zero re-check | 63 | 138 | 360C / 0W / 9E / 5EE / 0T | 8b5072cf |
| 2026-10-27 | F6 coincident-cylinder Stage 0 audited against §4.5.5 and ledgered as N103 (PROPOSED, N89 item 5; spec `specs/yang_455_cosurface_cylinder.md`); three defects fixed and pinned — shared-frame axial extents, identical overlap meshes on both operands (revolved bores), exact flush-rim check | 64 | 138 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-10-27 | N98 RESOLVED: the Stage-0 coplanar scan bounds every loop edge by its own swept extent (`geom::curve_aabb`, all Curve variants), 4.5.5-01 → FAITHFUL; N89 item 3 re-resolved: §4.5.3 sweep admits cycles by incidence, open-conic loops now reversal-tested (sweep-level pins) | 63 | 137 | 360C / 0W / 9E / 5EE / 0T | 12bc1594,ea6ecf24 |
| 2026-10-27 | User sign-offs: N24 PERMANENT ("accept n24"); N103 accepted in principle, PROPOSED → OPEN with a low-priority F6 unification item | 62 | 137 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-10-27 | F1 Measure + I3a: full-arrangement Stage-4 primitives landed UNWIRED (side-label scoping, per-operand manifold gate, 4-owner seams; byte-identical production path). The I3b flip is blocked on two F2 items (the §4.4.1(a) unzip, N2; index-parity chain decimation, N81) — F2 agent at work. Corpus 360C held; F0067/F0072 confirmed CORRECT by 1800 s single_case, equal to main | 62 | 137 | 360C / 0W / 9E / 5EE / 0T | 20749329..HEAD |
| 2026-10-27 | F4 N91 + N92: §4.3 tangency Newton, Stage-1 cyl×cyl 0D mint retired, §4.2.2 Gauss-map small-loop admission (N92 RESOLVED) + Bajaj tracing + Fig. 10(c) seeding + curve redundancy | 61 | 132 | 360C / 0W / 9E / 5EE / 0T | agy/f4-n91-tangency |
| 2026-10-28 | F4: §4.3 tangency by Newton (pair optimization first, then compare normals), Stage-1 `cyl_cyl_tangent_points` retired (kept as a test oracle, 180-config sweep), §4.2.2 Gauss-map admission live for small loops (N92 RESOLVED), Bajaj loop tracing, Fig. 10(c) seeding, :502-505 redundancy; independent review fixes (no snap fallback, no type enumeration, failures recorded, C0118 sub-feature twin sheets declined). N100 item 9 found and ledgered (§4.5 adoption does not test loop vertices on surfaces) | 61 | 132 | 360C / 0W / 9E / 5EE / 0T (wall 636 s) | ..6714be2f |
| 2026-10-29 | Remediation Phase 2 (not a milestone step): the harness on-surface oracle (O1) — corpus "held" now includes geometry; N100 item 3 measured in R0015 / R0026 / R0050 (chords on torus/cylinder faces), now WRONG and first in line | 61 | 132 | 357C / 3W / 9E / 5EE / 0T | 647a4736 |
| 2026-10-30 | WRONG tail (not a milestone step): R0015 / R0026 / R0050 CONVERTED — Stage-5 output typing types every chord between two different surfaces (carried curve, else the surfaces' ssi intersection; twin candidates within band are one; pair chords certified by bisection). N60 amended; N104 ledgered OPEN (Stage 3 leaves the perpendicular torus×plane section and Stage-0 overlay A×B curves untyped) | 62 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-10-30 | F2 Step 1 + review fixes (N81; N58 reopened; N105 added): Stage-5 polyline chain decimation re-sited into §4.4.1 (`stage4_chain_decimate`, forward §4.3.4, `DecimateStats` + loud `Stage4ChainDecimateFailed`; `Surface::Sphere` non-decimation stated), operand-anchored conic merge vertex-index-free (`0`-operand-vertex closed circle retains `min_by_key` index rule as open debt on `R0021`), Stage-1/`sphere.rs` unbundled, `developable.rs` hardened with `Result` + red-first pin (`curved_holed_lateral_reentry`), `4.4-23`/`4.4-28` updated (`stage5_topology.rs:1037`), class-(b) elision ledgered as N105 | 64 | 132 | 360C / 0W / 9E / 5EE / 0T (wall 524.8 s, 0 moved) | 3d98d89b, 41d3e61a |
| 2026-10-31 | F2 Step 2 (Antigravity; reworked after independent review): Fig. 11(a) split inside `update_patches_ex` by patch CDT; the `(3d)` unzip deleted and its local arms (first moved into the update for every refusal) narrowed to the N106 d(T)-budget refusal — any other declined component STOPs loudly into §4.5.2; hole-first patch chart fixed; `4.4-12` DEVIATES → PARTIAL (first committed as FAITHFUL; trigger still a collapsed triangle); N106 ledgered (the d(T) refusal is not the paper's) | 65 | 133 | 360C / 0W / 9E / 5EE / 0T (O1+O3 in force, no case moved — see commit) | (this commit) |
| 2026-11-12 | Plan revised after review (user: *"update the 1.0 plan and roadmap with those recommendations"*): F5 split into F5a (parameter-domain substrate: surface interface with the Theorem-A and Theorem-4.1 bounds, parameter coordinates carried, result-neutral) and F5b; order now F5a → F2 → I3b → F3 → F4 → F5b → F6 → F7; the N106 d(T) retirement moved from F2 to F5b; the conversion method (in place or a second path) is F5a's first item; class sign-offs in F7. No geometry changed | 64 | 132 | not re-run (no kernel change) | (this commit) |
| 2026-11-12 | Ablation experiment for the F5a design session (`specs/yang_paper_path.md`, branch `exp/paper-skeleton`): outer substitutes off → 354C / 0W, losses additive but for P0020; transits (N87), rim boost, cross-patch folds (N88) and edge-in-plane arm 2 (N64) have no corpus customer. No kernel change on main; the in-place / second-path choice stays open for the core | 64 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-13 | Outer-layer retirement 1 (`specs/yang_paper_path.md` §6, owner ruling on named dips): the cross-operand rim boost `phantom_min_rim_segments` deleted. The §4.5.2 loop answers its cases (F0088 at density 2, C0117 at 16). Named dip: none in the corpus; one kernel pin, a coaxial tube with a 1e-5 wall, now stops loudly (customer of F3 item I2). Seed 6 verdict-identical, 188C / 0W / 10E / 2T | 64 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-13 | Outer-layer retirement 2: the two a-priori Stage-1 folds deleted (`cyl_pair_phantom_n`, `face_rim_pair_phantom_n`; N88 amended, still OPEN for the chart-crossing re-run and the P0008 chord split). The re-run detects both configurations (§4.5.4). No named dip; thirteen outputs change, all CORRECT; seed 6 verdict-identical | 64 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-13 | Outer-layer retirement 3: the crease and corner transits deleted (`solve_crease_transit`, `corner_transit_apply`, `stage4_transit.rs`, `stage4_corridor.rs`, about 15,000 lines with tests; **N87 RESOLVED**). The detection stays and the §4.5.2 loop answers every case they touched. No named dip; every corpus output bit-identical; seed 6 verdict-identical; 1,440 rotated corpus runs verdict-identical with and without them. Edge-in-plane arm 2 (N64) was to go too and stays: 68 of 640 rigid motions of its anchoring pair fail without it, which the corpus, the seed and the fast tier could not see. A rigid-motion sweep now precedes a removal. Measured on the way: 67 of 1,440 rotated runs of CORRECT cases did not reproduce the unrotated result before these changes (`docs/yang_tail_triage.md`, 2026-11-13) | 63 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-13 | Rigid-motion sweep committed (`crates/test-harness/tests/rigid_motion_sweep.rs`) and run on the whole corpus at this tip: 1,371 of 1,440 rotated runs of CORRECT cases reproduce the unmoved result, 69 do not (62 loud, 7 quiet). **Named dip, late: C0117 stops at the §4.5.2 ceiling in 4 of 4 rigid motions without the rim boost** (retirement 1; the corpus holds it in one orientation), customer of F3 item I2. A wrong model found and fixed on the way (P0054 rotated; kernel-v2 `extent_along`, not a Yang mechanism) | 63 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-14 | Not a milestone step — a silent wrong model preempts: F0076 moved rigidly held material neither operand has (the Stage-1 mints, N82, turn a crossing into a touch; Stage 3 typed the touching chord as an arc outside the cylinder face). Trigger T9, `curve_domain_postcondition`, holds each typed intersection edge's arc to its faces' creases (§4.3.3 `:528-532` at §4.3.4's points) and the §4.5.2 loop builds the right solid; a certificate, not domain membership — N107 OPEN, F5a's parameter domain replaces it. Sweep: 1,372 of 1,440 reproduce (62 loud, 6 quiet), one verdict moved | 64 | 132 | 360C / 0W / 9E / 5EE / 0T | `fe13dfaf` |
| 2026-11-15 | Not a milestone step — T9 refused a correct build (CI red on `fe13dfaf`: test-harness `board_shape_kv2`, a hole beside a rounded plate corner). `face_sides` read a face's side of a curved divider from its mesh vertices; it now confirms the side against the mesh triangles (`divider_range_on_triangle`) and gives none where they extend to the other side. Withdraws certificates only; corpus `results.json` and all 374 sweep verdict files identical. N107 corrected, still OPEN | 64 | 132 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-16 | F5a design session, the choice: the core converts in place, in roadmap order (owner: *"in place, go ahead"*). `specs/yang_paper_path.md` §6 records why — the combined core trial needs the uncommitted I3b and N85 trials rebuilt, and every recorded trial loss names an earlier milestone. The hold on wiring Stage-4 increments is lifted. No geometry changed | 65 | 133 | not re-run (no kernel change) | (this commit) |
| 2026-11-16 | F5a increments 1–2 (`specs/yang_f5a_surface_interface.md`): `param_surface` — the `ParamSurface` interface, the five analytic instances, d(T) and the Theorem 4.1 normal cone generic over rational Bézier patches; `stage4_dt` now runs on it and the closed-form Gauss maps are pinned against the net cone. Result-neutral: geometry hash identical on all 374 cases against a control | 65 | 133 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-17 | F5a increment 3: (u, v) carried on every mesh vertex on every face it lies on — operand vertices by the closed-form inverse (N109 OPEN), arrangement vertices by §4.2.3 barycentrics in their source triangles, kept in lockstep through every Stage-4/5 vertex mutator, `settle` by incidence. Result-neutral: geometry hash identical on all 374 cases against a control. Census (`YANG_UV_CENSUS`, 315 cases): complete at every stage; largest \|s(u,v) − p\| / d_ε 0.999 at Stage 1 (Stage-0 chord corners), 23.3 at Stage 2, 1.005 at the Stage-5 exit. 4.2-24 DEVIATES → PARTIAL | 66 | 133 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-17 | F5a increment 4: the `Surface::` match inventory (`docs/audits/f5a_surface_matches.md`, generated, `--check` gates an unclassified site); 47 class-(b) sites converted in three batches — planarity → `is_affine()`, planar rules that read the plane → `affine_plane()`, the fan-rebuild θ unwrap → `SurfaceChart::u_period()`. Geometry hash identical on all 374 cases after batch 1 and after batches 1–3. 22 functions keep a class-(b) part, each named against F2/F3/F4/F5b/F6 | 66 | 133 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-17 | Matrix re-audit (not a milestone step): every row re-read at `244bb484` by a read-only Gemini swarm, each proposed change reviewed against the code before landing; 27 rows changed, none to FAITHFUL — 13 N/A NURBS rows re-graded under the reopened D14, 9 FAITHFUL rows with a defect in their own statement, 3 §4.3 rows DEVIATES → PARTIAL; summary table re-tallied. No geometry changed | 66 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-17 | Ledger catch-up (not a milestone step): N110–N118 — the Stage-6 envelope prepass (F3), the cylinder patch merge, `trim_beyond_corner_phantoms`, `run_absorption_attempt` (F2), the I6.5 wedge dedup, and four Stage-0 reconciliation passes (F6) had no entry; N100 item 6 (`SurfacePair` creases outside T2) measured on the corpus; item 10 (cone interiors deaf to §4.5.2) added | 75 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-17 | Ledger catch-up (not a milestone step): N119–N121 — the I6.6 pleat cancellation, the KV10/KV15 post-Stage-2 near-welds (F5a/F2), the PR-KV9 junction-twin collapse; N113 amended (`rehome_attempt` admits sites by surface-type count), N116 widened to the circle arms, N117 (post-overlay rim snap), N25 (n-ary 3D `MIN_FEATURE_SIZE` collapse). Two leads dismissed: the planar `merge_same_plane_patches` half is cleanup §2b / N53, the n-ary collapse is N25. No geometry changed | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-15 | Not a milestone step — the quiet rotation mismatches read. R0057 moved is the unmoved solid (every edge on the unmoved curves to 7e-14; its torus face is rebuilt without a seam, which `signed_volume` does not read). The sweep probe reads place (`geo`): no mesh-only `OK` row is off by more than 1.2e-3 of its body. F0094 moved is two bodies because a crossing disc pair has no §4.5.5 overlay and the arrangement sees coplanar caps only on an axis-aligned plane — **N108 ledgered, OPEN, an F6 item**; matrix 4.5.5-07 FAITHFUL → PARTIAL. No kernel change | 65 | 133 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-18 | F2 item 2, increments 0–2 (`specs/yang_f2_patch_chart.md`): `stage4_patch_chart::domain_chart` charts a patch on its `ParamSurface` domain (disc, azimuth band, tube band, cap round an apex or pole, sphere zone); the update takes sphere and torus patches and cone caps on it. N122 ledgered. An interior vertex relocated past the curve is removed | 79 | 157 | 360C / 0W / 9E / 5EE / 0T | 150fc2f2, 1906b5e8 |
| 2026-11-20 | F2 item 2, increment 3: the update rebuilds every patch on the domain chart (plane, cylinder and cone too), with the seeded retry and the coincident-simplex re-plan on it. Both rebuilds compared on 16,249 patches first: plane and cylinder agree on every patch; of 563 cone differences 505 are rounding in the d(T) comparison (N106) and 58 are patches only the new chart rebuilds. No category move, every oracle detail identical, geometry hash identical on 364 of 374 | 79 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-20 | F2 item 2: the chain decimation's whole-patch fallback on the domain chart; the `Surface::Sphere` skip retired (N81, N122 amended). No category move, every oracle detail identical, geometry moved on R0019 and R0081 | 79 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-21 | F2 item 3, repair retirement: run absorption, group absorption and corner re-homing deleted (N113 RESOLVED; about 4,100 lines of code, 1,750 of tests; `stage4_rehome::classify`, a surface-type enumeration, gone). Measured first by a per-pass census and off-switch over the corpus, 1,496 rigid motions and seed 6. The corner merge stays: P0027 under one motion needs it (N2, pinned). Corpus hash file identical on all 374; seed 6 189C / 0W / 9E / 2T | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-22 | F2 item 3: the fold the Stage-5 corner merge hides is read on the emitted body — T3c's adjacent-edge reading (`output_loop_spurs`, N83 amended, N2 amended). Censused print-only first over the corpus and 1,496 rigid motions (4,396 emitted bodies): straight corners fall at or below 4e-12 or at or above 1e-2 in the sine of the fold angle. As a trigger with the merge off, P0027 stops loudly under two motions and refinement does not answer it; the merge stays. No category move, every sweep line identical, geometry hash included | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-22 | F2 item 3: the corner merge's on-curve arm (§I13c, `oncurve_terminal_overrun`) deleted. The merge's 113 applied sites over its six customers under rotation are 26 on a crease of one operand and 87 on the intersection curve; the 87 are curve vertices §4.5.3 left in place and recorded, in natural runs the loop discards, and without the arm T3c reads 176 conic folds in eleven such runs (R0070, R0095, F0064) and in no adopted body. Every sweep line identical; F0064's message reads 20 unresolved sites for 14. The crease arm stays (P0027, pinned) | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | c1e01769 |
| 2026-11-22 | F2 item 3: the Stage-5 corner merge (`run_fold_merge_passes`, `stage4_fold_risk`, the construct/merge alternation) deleted. Each of its 26 crease sites arrives at the §4.4.1 update as a boundary chain that walks out to a vertex and back: a point relocated past the next chain vertex. The update now splits the constrained edge that contains the relocated point (Fig. 11(a), `seed_fig11a_chain_folds`, N2); a curved holder the d(T) budget refuses takes the local fan re-CDT. Under rotation: 32 splits seeded, 9 fan arms, the Stage-5 pass then applied in none of 1,870 builds; 6 sweep lines differ in the hash and the late digits of the render-mesh volume, verdicts as before (P0027, R0050, R0070): five natural runs the update refused and the loop refined are adopted as built. F0064's natural run has five plane patches rebuilt that the update refused, and its message reads 18 unresolved sites for 20. Matrix 4.4-12 stays PARTIAL: straight chains only | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | 2888a53b |
| 2026-11-24 | F2 item 3: `repair_fan_cluster` (`retriangulate_collapsed_fan_regions`, its seam-run canonicalization and §4.3.4 sample drop) deleted (N58 amended). Its load-bearing folds are made by the beyond-corner trim's index-rewriting merges (N112; P0020: 152 merges, three edges left with four cylinder triangles each). The §4.4.1 update now holds them: the patch chart develops a folded patch, and a patch the d(T) budget refuses has its lapping triangles alone replaced by the CDT of their own boundary (`rebuild_patch_folds`, N2). With the pass switched off, 1,870 of 1,870 rotated builds line-identical, hash included; `results.json` byte-identical; seed 6 189C / 0W / 9E / 2T, every verdict and signature as before. P0020 moved rigidly stops under three of four motions before and after, on an unrelated face (open tail row) | 78 | 157 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-11-25 | F2 item 3, measured, nothing landed: `collapse_subtauwork_mesh_edges` censused (ledger N89 item 1). It acts in 10 of 1,496 rotated builds and in no corpus build; its edges are intersection-point pairs (F0059 needs it), rim points the late boundary-curve relocation brings together (R0015), a harmless rim-to-interior pair (C0043) and twins of one operand's own mesh (`pocket_operand_reenters_plain_boolean`). A merge with the paper's domain in its place held everything but the rewrite tier, which stopped on the operand-self twins: a Stage-1 defect, moved to F5b. Folding the N55 merge into the same domain makes F0060 a WRONG (the merges' order decides at a pinch); not done. The change was backed out | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (kernel unchanged) | (this commit) |
| 2026-11-26 | F2 Fig. 11(b), measured, nothing wired: every close pair read by the faces its points lie on (`stage4_fig11b::pair_kind`, print-only). The N55 scan is §4.3.3's removal in five merges of six (259 of 294 corpus, 731 of 884 sweep), Fig. 11(b) in 33 and 147. F0060 read with every class merged: four closed solids whose pinch-line edges coincide, which the watertight oracle counts as two non-manifold edges — it is CORRECT today on two vertices an ulp apart at each line end. A line pinch is put to the owner (spec §8.3) | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical; 1,870 sweep lines identical) | (this commit) |
| 2026-11-26 | F2 sub-step split (N81), measured, nothing wired: each same-point pair followed from the relocation to the update. §4.3.3's removal is made ahead of the §4.5.3 sweep (42 of 280 same-faces pairs on the corpus, 250 of 880 over the sweep), by the N55 scan and N47 weld behind it (238, 597) and by the sub-τ collapse (0, 21); the sweep removes 12 of 36 Fig. 11(b) pairs (78 of 179) as reversals | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical; 1,870 sweep lines identical) | (this commit) |
| 2026-11-26 | F2 Fig. 11(b), increment 2a: the ordered N55 scan DELETED; the same-point classes merged in its place, all at once (`collapse::merge_vertex_classes_with_bounds`). 296 merges on the corpus (the scan's 294 + F0060's two pinch-line ends); no class reaches the update; the sub-τ collapse's Stage-4 site takes nothing on corpus or sweep (46 pairs in 10 rotated builds → 5 in 3, at its Stage-5 site). Sweep 1,379 OK / 106 ERR (was 1,378 / 107): F0059 m2 converts, F0059 m3 fails at the render gate on two crossing-point vertices no mesh edge joins; 39 lines differ in mesh hash only. Seed 6 unchanged | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json`: one detail string, R0099) | (this commit) |
| 2026-11-26 | F2 sub-step split (N81), tried, not landed: the same-point classes merged right after the relocation (switch on against off in one binary). Classes at `before-453-sweep` 284 → 3 (corpus), 878 → 19 (sweep); yang-rs suite holds; one case moves — P0053 CORRECT → ERROR with its rotations, stopped in the §4.5.3 sweep's own patch-cycle walk on a fold the update rebuilds. Patch kept in `git stash` | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (unchanged; with the switch on 359C / 0W / 10E) | (this commit) |
| 2026-11-26 | F2 sub-step split (N81), measured, nothing wired: each intersection curve read as its chain of intersection edges (`stage4_chains`, `YANG_CHAIN_CENSUS`) beside the loops the §4.5.3 sweep walks. Every test removal is at an interior point of a chain (2,272 corpus; 11,500 over the rotation sweep, 31 others on C0043); the overtake arms' 83 / 383 removals are on one operand's own edge; the readings differ in edges on 15 corpus cases, all at a merged coplanar plane or a touch without crossing. Rotation sweep line for line identical; yang-rs 1,537 passed | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-27 | F2 sub-step split (N81), tried, not landed: the §4.5.3 sweep walking chains of patch-boundary edges instead of patch cycles (switch on against off in one binary). Same incidence and typed curve on every edge; yang-rs suite holds; rotation sweep 1,383 OK / 102 ERR for 1,379 / 106 (C0058, P0020 ×3 convert; none worse); test removals 2,272 → 2,376 on the corpus in five cases, not yet read site by site | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (unchanged with the switch on) | (this commit) |
| 2026-11-28 | F2 sub-step split (N81): the §4.5.3 sweep walks each curve as a chain of patch-boundary edges (`reversal.rs::curve_chains`) and no patch's boundary loop, on the kept mesh and the full arrangement; a patch folded by a reversal no longer stops the correction. The site test is per site: the paper's angle band on every site of one planar conic (N29) — 812 corpus removals by the band for 50, the 1,561 left on parameter order all on surface-pair curves. The removals read call by call: the extra ones (2,272 → 2,376) are on four meshes the patch-loop walk refused (P0020, P0053, R0061, P0055) and one changed walk direction (P0007). Rotation sweep 1,383 OK / 102 ERR (was 1,379 / 106): C0058 once and P0020 three times convert, none worse. yang-rs 1,544 passed; seed 6 189C / 9E / 2T unchanged; rewrite tier and always-on harness (689 passed) green | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json`: three detail strings — F0064, P0007, P0055) | (this commit) |
| 2026-11-28 | F2 sub-step split (N81): the same-point classes merged right after the relocation (`merge_same_point_classes`), ahead of the §4.5.3 sweep, and again ahead of the update for the classes the collapses in between form — §4.3.3's removal in the paper's place for 334 of 367 corpus merges (1,085 of 1,252 over the rotation sweep). Classes at the sweep's entry 284 → 3 (878 → 19); the sweep's overtake removals 85 → 71 (394 → 306). P0053, which this merge turned into an ERROR on the patch-loop walk, holds. Not retired: the junction-twin collapse (F0058 and the C0058 pin need it) and the moved × minted weld. yang-rs 1,545 passed; rotation sweep 1,383 OK / 102 ERR, no line changes status; seed 6 189C / 9E / 2T unchanged; rewrite tier and always-on harness (689 passed) green | 78 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-28 | F2 sub-step split (N81): the PR-KV9 junction-twin collapse DELETED (N121 RESOLVED). Read per pair, its corpus vertices were the point-pinch copies the Stage-4 entry split had just made (F0058, F0060 — collapsed back, then split again at (4a2)) and two exact twins of F0059; the entry call now separates line pinches only, and the N47 weld after the sweep takes the twins. The moved × minted weld stays: off, C0058 fails under all four rotations and its tangent-point pin fails; 22 of its 28 corpus pairs are one point that no mesh edge joins (§4.3.3's "another point on the same loop", which a class does not read), 6 are 1e-8 to 1e-7 apart. yang-rs 1,546 passed; rotation sweep 1,383 OK / 103 ERR / 10 DIFF — one line moves, F0060 under one motion, from a quiet three bodies for four to a loud ERROR (a line pinch moved rigidly, gate 3.7); seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | f08cc473 |
| 2026-11-28 | F2 sub-step split (N81): the same-point classes read the intersection loop (`same_point_classes`) — §4.3.3's "another point on the same loop": two intersection points of one connected run of intersection edges are one class with or without a mesh edge between them, never two sheets of one line pinch — and the N47 weld's call ahead of the §4.5.3 sweep is DELETED. Censused first: 21 of its 22 same-point corpus pairs (117 of 121 over the rotation sweep) were on one loop, 2 to 33 edges apart — the tips of a second strand of one curve that the relocation lands on a corner. Class merges 405 on the corpus (88 with no edge between the two) and 2,280 over the sweep (951). yang-rs 1,550 passed; rotation sweep 1,386 OK / 102 ERR / 8 DIFF (was 1,383 / 103 / 10): F0059 once ERROR → OK, F0055 twice quiet mismatch → OK, none worse; seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 | 157 | 360C / 0W / 9E / 5EE / 0T (one detail string in `results.json`) | 6f433a0b |
| 2026-11-28 | F2 sub-step split (N81): the §4.5.3 sweep walks a chain of intersection edges the way its curve's tangent `n_A × n_B` points (`reversal.rs::chain_runs_along_tangent`), so the "next point" of a reversal (`:746-751`) follows the two surfaces and no vertex number — a reading of `:736-742`, signed by the owner the same day (N29). Until now an open chain was walked from its lowest-numbered end. Corpus, per sweep call: 7,484 chains already ran along the tangent, 5,352 are turned, 625 have an intersection edge and no direction, 19,717 are an operand's own edges. 8 corpus cases remove the same number of points at other places and R0026 removes 8 for 10; no result changes. The opposite direction, run on the same binary, holds the corpus and the sweep too. yang-rs 1,554 passed; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status (7 change hash or mesh volume); seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | f7b7a512 |
| 2026-11-28 | F2 sub-step split (N81): the coincident relocated-vertex weld DELETED (N47 RESOLVED). Its one remaining call, after the §4.5.3 sweep, was switched off in one binary first: yang-rs 1,554 passed, corpus `results.json` byte-identical, all 1,870 rotation-sweep lines identical. Its 43 corpus band pairs (322 over the sweep) are two points of one chain 1e-9 to 1e-7 apart; the Stage-5 sub-resolution collapse (N56: the same band, the same containment rule) takes the segment between them — read on R0085, R0019, P0007. Its 3 same-point pairs on two loops (P0061, P0062) are in builds whose result is the same without it. `weld_coincident_relocated*` is test-only. The removal at the model tolerance is one pass now, at Stage 5, after the update (N56, N81). Seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 76 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-28 | F2 sub-step split (N81): the beyond-corner trim DELETED (N112 RESOLVED; spec §8.15). The item was to make it §4.3.3's out-of-domain rule-out; read take by take it was not one. 427 of its 454 corpus collapses took a vertex already past the mint's plane before relocation — a point of the mesh intersection, in P0020, P0053 and P0044 (408) inside the face it lies on, between two junctions — and its verdict read the boolean operation. The other 27 are steps that crossed a crease of their face: with the trim off the §4.5.3 sweep removes them as reversed points (R0061, 32 removals for 13), the §4.5.2 loop refines (P0005, adopted at the second refinement) or the boundary certificate reads them (P0057). Deleted with it: the per-mint plane data only it read (the mints are a set of positions) and its 10 unit tests. `rebuild_patch_folds` rebuilds nothing on the corpus or the sweep now (it ran on P0020 before). yang-rs 1,544 passed; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status; seed 6 189C / 9E / 2T, no document moving; rewrite tier green; always-on harness green (689 passed) | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-29 | F2 sub-step split (N81): the removal at the model tolerance moved into optimization (N56; spec §8.16). The sub-resolution collapse ran at Stage 5, after the §4.5.3 sweep and the §4.4.1 update; it runs in Stage 4 now, right after the same-point class merge, for every build that enters Stage 4 (`remove_model_tolerance_curve_points`). Measured first with a temporary switch: Stage 5 took 254 corpus pairs in curved builds; the Stage-4 site takes 284 and leaves one pair behind, in P0007, that a §4.5.3 removal makes (it stays; the result is the same). A build whose intersection curves are all lines has no optimization and keeps its removal at the driver (28 corpus pairs). The band `TAU_MODEL·(1+scale)` is unchanged and unsigned. yang-rs 1,548 passed (4 new); rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status (11 differ in hash only); seed 6 189C / 9E / 2T, no document moving; rewrite tier green; always-on harness green (689 passed) | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-29 | F2 sub-step split (N81), measured, nothing landed: the band of the removal at the model tolerance (N56; spec §8.17). Switched off in one binary for the builds that enter Stage 4, P0007 is WRONG (112 degenerate render triangles) and P0005, R0019, R0085 stop in kernel-v2 `TessellationFailed`; rotation sweep 1,377 OK / 111 ERR. Off for the lines-only builds too, the corpus is the same as that (sweep not run). The removal takes 312 corpus pairs in 25 cases. The paper names one distance tolerance, d_p = 1e-7 (`:743-745`), which `TAU_MODEL` equals; reading §4.3.3's "too close" as closer than d_p is put to the owner | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (no kernel change) | (this commit) |
| 2026-11-29 | F2 "retire the repairs it subsumes": the part rebuild of a d(T)-refused folded patch (`rebuild_patch_folds`) is deleted (N2, N106; spec §8.18). Its folds were the beyond-corner collapse's (N112); censused since, it rebuilt nothing on the corpus, the rotation sweep or seed 6, with one refusal (R0050 under one motion) that changed nothing. A fold on a patch the update leaves stays for the §4.4.3 gate and is counted (`fold_left_on_unrebuilt_patch`: no corpus case, four sweep lines). Sweep 1,870 lines identical, hash included; seed 6 no document moving; yang-rs 1,541 passed (seven tests of the deleted functions gone with them) | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-29 | F2 "retire the repairs it subsumes": the construct pass (`run_construct_passes`) read by action (N2, N81; spec §8.19). Per applied seam on corpus / rotation sweep / seed 6: line collapse 3,234 / 13,054 / 9,238; §4.3.4 refinement of a conic 204 / 903 / 1,340; reorder of a conic 0 / 0 / 0, and no open conic chain reached the pass out of its curve's order. The reorder and `stage4_splice::reorder_cycles_to_curve` are deleted (five tests of the helper gone with it). Kept: the line collapse — off, R0085 under motion 0 stops at its third operation on three collinear vertices of a straight edge (it makes a straight curve one edge of the emitted body, §4.4.2; F6) — and the refinement, the paper's operation at the wrong site (off, no status moves on corpus or sweep). Sweep 1,870 lines identical, hash included; seed 6 no document moving; yang-rs 1,536 passed; rewrite tier green; always-on harness 689 passed | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-29 | F2 sub-step split (N81; spec §8.20): the §4.3.4 refinement at its paper site, measured; a primitive landed, not wired. `stage4_correct/refine.rs::refine_intersection_curves` splits every mesh edge that carries a closed-form conic at the paper's midpoints. Called ahead of the update in one binary (temporary switch, deleted) it leaves the construct pass no conic to refine on the corpus or the sweep; corpus categories hold (60 details differ); sweep 1,385 OK / 103 ERR / 8 DIFF (C0056 motion 0 lost, unread); yang-rs 1,534 passed / 5 failed, its debug test binaries 9,864 s for 251 s. The time is the patch CDT, quadratic in the points of a refined circle (about 12,000 on a radius of 1). Landed with it: the CDT wrappers' duplicate check by vertex count. Gates of the landing (the primitive unwired, the duplicate check in force): sweep 1,870 lines identical, hash included; seed 6 no document moving; yang-rs 1,542 passed (6 new); rewrite tier green; always-on harness 689 passed | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-11-30 | F2 sub-step split (N81; spec §8.21, §8.22): the §4.3.4 refinement is made in Stage 4, after the §4.5.3 sweep and ahead of the §4.4.1 update. `refine_intersection_curves` splits every mesh edge on a circle or an ellipse at the paper's midpoints, with no limit on the points of an edge (the construct pass's 4,096 was binding: up to 13,226 on one corpus edge), and each new point is emitted as a point of its B-Rep edge. The construct pass has no conic left to refine (204 corpus / 903 sweep before). Not refined, counted: edges on a parabola, a hyperbola or a degree-4 curve (33,569 over the corpus runs). Sweep 1,385 OK / 103 ERR / 8 DIFF: C0056 motion 0 lost to kernel-v2's render tessellation of a hole tangent to its face's outer loop (gate 3.7, F6); seed 6 no document moving; one STEP fixture regenerated (the bore's circles cut at another point). Ahead of it (3a3c0a73, results unchanged): kernel crates optimized in debug builds and the patch chart's seam search shortest first, rewrite tier 413 s for 1,169 s; with the refinement 1,233 s. yang-rs 1,543 passed; rewrite tier green (3,599 passed); always-on harness 689 passed | 75 | 157 | 360C / 0W / 9E / 5EE / 0T (60 detail strings differ) | (this commit) |
| 2026-11-30 | F2 "retire the repairs it subsumes" (N81, N2; spec §8.23): the construct pass's §4.3.4 refinement DELETED — with Stage 4 refining every conic edge it refined none on the corpus (204 before), the sweep (903), seed 6 or the yang-rs and kernel-v2 test suites. Gone with it: its 4,096 limit, `splice_refined_run_into_cycles`, `refine_conic_chain`'s insert budget; the pass collapses line seams only. Matrix `4.3-25` PARTIAL → FAITHFUL. Sweep 1,385 OK / 103 ERR / 8 DIFF, all 1,870 lines identical, hash included; seed 6 no document moving; yang-rs 1,541 passed (two tests of the deleted splice go); rewrite tier green; always-on harness 689 passed | 75 | 156 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-12-01 | Not a milestone step — the wiring's cost (N81; spec §8.24, §8.25). Read per case, the §4.3.4 refinement made P0061 9.6 s → 222.8 s release and four more smoke-gate pins 71–106 s; CI went red on P0061's 300 s budget on three docs-only pushes and five pins left the gate (97ea4387). Cause measured: the construct pass's line collapse forces two long straight edges through a finished 30,000-point triangulation, 7 s an edge inside the CDT library. `cdt_with_interior_constraints` now adds each boundary edge as its second end goes in: P0061 63 s, P0062 35 s; `results.json` byte-identical, all 1,870 sweep lines identical, seed 6 no document moving. The insertion of dense rows is still slow (P0028, P0029, P0031; rewrite tier 1,244 s). Also: the update census with the refinement wired (§8.24) — F0072's natural run now fails and the §4.5.2 loop repairs it, a junction relocated past two vertices of the other operand's crease, which the Fig. 11(a) chain reading declines. Owner signed (2026-11-30): §4.3.4 after the §4.5.3 sweep (N81), and "too close" = closer than d_p (N56, now OPEN) | 75 | 156 | 360C / 0W / 9E / 5EE / 0T (`results.json` byte-identical) | (this commit) |
| 2026-12-01 | F2 refusal classes (N2; spec §8.26): the Fig. 11(a) chain reading takes a point relocated past two or more chain vertices (`seed_fig11a_chain_folds`) — the edge that contains it is split at it, the edge the relocation stretched over the passed vertices at them, and the hairpin cancel takes the walk out. Customer F0072: its union's natural run is adopted again (10 Stage-4 runs for 14). The second split is a reading, put to the owner and signed the same day. Only F0072 moves: its detail string and four sweep hashes; seed 6 no document moving. yang-rs 1,544 passed (3 new); WASM rebuilt; rewrite tier green (3,602 passed); always-on harness 689 passed | 75 | 156 | 360C / 0W / 9E / 5EE / 0T (F0072's detail differs) | 17797d1b |
| 2026-12-01 | F2 refusal classes (N2; spec §8.27): a patch `merge_same_plane_patches` made of several input faces is updated one face at a time, each part rebuilt on its own surface from its own boundary (`:559-560`), where the update refused it whole as a mixed attribution. Corpus census: the 22 mixed attributions (13 cases) are gone — 20 rebuilt, 2 coaxial-cylinder merges (C0044, C0048) refused on the d(T) budget (N106). Only R0079 and R0086 move: R0086's detail string, and the hash of four R0079 and five R0086 sweep lines; seed 6 no document moving. yang-rs 1,545 passed (1 new); WASM rebuilt; rewrite tier green (3,603 passed); always-on harness 689 passed | 75 | 156 | 360C / 0W / 9E / 5EE / 0T (R0086's detail differs) | (this commit) |
| 2026-12-03 | F2 refusal classes (N2; spec §8.28), built and not wired: a cycle that passes one chart point more than once — the five `DuplicateVertex` refusals (F0055 ×2, C0056, P0040 ×2) — is read as one point of the CDT's input (`weld_passes`, `pass_corners`; `PASSES_WIRED = false`). Measured wired on the three customers: P0040 CORRECT as before (its polygon crosses itself, now a recorded T3 site); C0056 ERROR, the cap's d_ε-sampled rim crossed by the §4.3.4-refined tangent circle; F0055 ERROR at render tessellation, made by the path after any applied update (the same stop with the weld off and the applied flag forced). Production unchanged: corpus `results.json` and update census identical. yang-rs 1,549 passed (4 new); WASM rebuilt; rewrite tier green (3,607 passed) | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-03 | Measured, nothing landed (N81; spec §8.29): a build whose update applies nothing is emitted from the Phase A read before the §4.3.4 refinement, which splits mesh edges and does not set Stage 4's topology flag. F0055's natural run is one (28 curves for 33,796 intersection edges). With the flag set by the refinement, one binary: corpus 359C / 0W / 10E / 5EE / 0T, F0055 alone moving, to a render stop beside a tangent contact the meshes do not find; rotation sweep 1,385 OK / 103 ERR / 8 DIFF with no moved build changing outcome (F0056 ×1 and F0057 ×4 in hash). The fix and §8.28's wire-up each cost a corpus case: put to the owner | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2 patch chart (N122; `specs/yang_f2_patch_chart.md` §8): a torus with holes in it charts as its whole parameter domain — the rectangle of both periods, cut along one circle of each family through no vertex and across no cycle edge, every cycle a hole (`DomainClass::Whole`). C0065's torus patch, the corpus's one chart refusal, is charted and then refused by the d(T) budget (N106). The owner holds §8.28's wire-up and §8.29's fix (2026-12-05). Corpus `results.json` identical; update census identical but that line; rotation sweep 1,870 of 1,870 lines identical; yang-rs suite green (2 new pins, 1 rewritten); WASM rebuilt; rewrite tier green | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2 conic merge (N81): a closed intersection circle with no operand vertex is cut from its first point by position; the vertex-index rule is deleted and no rule of the merge reads an index. R0021, which held it back, is CORRECT under the rewritten volume oracle (85 ppm against a measured 211 ppm band). The rewrite tier found, with the new cut points, a render-mesh defect outside the paper: the sphere and torus patch tessellators returned Steiner vertices no triangle uses (the CDT refines the whole hull of the chart polygon), and a tilted pole frame put 183 of them up to 39 µm outside a sphere patch — fixed, they return only referenced vertices (2 pins, red first). Corpus held with no category move, 17 detail strings moved; rotation sweep 1,386 OK / 104 ERR / 6 DIFF from 1,385 / 103 / 8 (R0057 motion 0 quietly different → OK; F0094 motion 0 quietly different → a named stop, N108); yang-rs 1,552 and kernel-v2 914 passed; WASM rebuilt; rewrite tier green | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2 patch merge reviewed, each arm switched off alone (N111, N123; `specs/yang_f2_fig11b_cdt_input_merge.md` §8.30). The cylinder arm of `merge_same_plane_patches` is deleted: a curved face keeps every boundary curve it has (§4.4.2, `:586-590`), and with the arm off no corpus category, rotation-sweep status or kernel test moved (two detail strings, C0044 and C0048; nine sweep hashes in the same two cases). Pin, red first: the union of two stacked coaxial cylinders keeps the rim between them (4 faces). The plane arm stays, ledgered as N123 (the audit had it unledgered): the corpus holds without it and 13 rotation-sweep lines are lost (R0015 ×4, R0079 ×4, R0021, R0023 ×3, C0043), R0023 motion 2 quietly; it goes with F6. The three Stage-1 mints (N82) measured the same way, nothing removed: one corpus customer each (F0059, P0029, C0043), two of them tangent configurations (§4.3.3, F4). Corpus held; rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 1,861 of 1,870 lines identical; always-on harness (106 binaries) and rewrite tier green; WASM rebuilt | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2 patch chart, the fan rebuilds (N122; `specs/yang_f2_patch_chart.md` §9), and the Stage-0 relocation measured (N86). The chain decimation's fans and the update's chain-fold fan are built by `rebuild_fan_domain` on the domain chart — the one chart and one triangulation the whole-patch update uses (§4.4.1, `:546-571`); the fan-local chart `SurfaceChart::new_local` and the older fan fill are test-only, kept as the second construction a pin compares against. A decimation fan is held to the replaced fan's largest d(T), with the centroid of the worst triangle added as an interior point, one per removed vertex at most; the chain-fold fan records d(T) and is not held to it (removing a boundary vertex of a curved face lengthens the boundary edge). A fan of no area in its chart is refused, and the whole-patch rebuild takes it (12 on the corpus, every polygon point collinear). On the corpus 5,924 of 5,997 decimation attempts are rebuilt by their fans; the whole-patch rebuild is reached 73 times and rebuilds 28. Corpus held, `results.json` byte-identical; rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 26 lines in 13 cases differ in mesh hash only (4 also in triangle count). N86, print-only (`YANG_REPAIR_CENSUS`, lines `s0_*`), nothing removed: 81 of 374 cases reach an overlay pair and the ladder acts in 24 — 14 only re-triangulate, 10 change regions. yang-rs 1,554 passed; always-on harness (106 binaries) and rewrite tier green; WASM rebuilt | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2 mints, and T6's capture test read per face (N82, N89 item 2; `specs/yang_452_refinement_loop.md` §3), found by reading `P0029` without the P3a junction mint. The capture test took each triangle's one-ring across face borders, so a join on a neighbouring face captured a touching pair of two faces the arrangement never joined: on `P0029` a rim that dips 1.4550e-2 into the other face over an arc 2.37 long was dropped that way. `RingCapture` takes each one-ring in the triangle's own face mesh (§4.2.1 Case III, `:450-451`: M_A and M_B are the meshes of the two surfaces); the §4.3.3 small-loop detector reads the same test. Pin, red first: a join on a neighbouring face does not capture the pair. With the mint off under this reading `P0029` and its four moved builds are CORRECT, but F0057 ×4, C0058 motion 0 and F0084 motion 0 stay loud and R0009 ×4 stay quietly different — P3a stays, nothing removed. With the mint on: corpus held, no category move (2 detail strings, P0027 and F0064's wording); rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 19 lines differ in hash or mesh volume only (F0067, P0027 ×5, P0059 ×3, R0019 ×5, R0025, R0032 ×4); new sites, all adopted by the loop: one on P0027, five face pairs on R0019, five on R0032. Cost: R0025 5.25 → 13.47 s CPU, every other timed case within 1 %. yang-rs 1,555 passed; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green (1,225 s) | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-05 | F2, Stage-0 overlay regions (N86, first group; `specs/yang_f2_patch_chart.md` §10). At the head of every pass of the Stage-0 relocation ladder, each same-class region with a folded triangle on a placed vertex is rebuilt from its boundary by `rebuild_patch_domain` on the pair's plane — the §4.4.1 update Stage 4 runs (`:552-561`). Vertices the overlay merged onto one position are one point of the polygon; a rebuild that would remove an interior vertex, or stands a triangle on three collinear points, is refused and the region kept for the ladder. Measured from one binary, off and on: 134 regions rebuilt in 20 cases; flips 272 → 79, single-vertex re-fans 98 → 14, region re-triangulations 176 → 23; merges 68, split 1 and settle 16 unchanged; slides 6 → 8 and reverts 199 → 195 (`F0072`). In all 14 cases whose ladder only re-triangulated it no longer acts; 140 regions are refused (106 at the CDT, 17 interior vertex, 17 collinear), all in the 10 cases where the placed boundary crosses itself. Nothing is deleted: the ladder's first arms still act in those 10 and the merge and split arms take candidates from the re-fan's refusal, so `stage0/reloc.rs` goes with F6. Later overlays of `F0087`–`F0090` place fewer rim vertices (67,800 → 66,122 over the corpus) with exact volumes unchanged: read on `F0087`, the cap's hole loop is written from a different arc and kernel-v2's curve recovery takes the hole wall's seam foot by vertex index among equally aligned rim vertices, so the next boolean samples that circle from a quarter turn away (F6's emission; ledger N86). The n-ary overlay's own flip and revert are unconverted: they act in no corpus case and in three moved builds of the rotation sweep (`R0046` motion 3, `R0015` motion 1, `R0063` motion 3), and are left for F6. Corpus held, no category move (4 detail strings: F0072, F0087, F0088, F0090); rotation sweep 1,386 OK / 104 ERR / 6 DIFF, no status move, 41 lines differ (hash; one mesh digit; one edge index in an error text). yang-rs 1,560 passed; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green | 75 | 156 | 360C / 0W / 9E / 5EE / 0T | (this commit) |
| 2026-12-09 | F1's flip (I3b) rebuilt and landed built, not wired (N80; `specs/yang_442_classify_after_update.md` §6). Every open F2 box is re-homed or owner-held, so the next item in order is the flip. `boolean::CLASSIFY_AFTER_UPDATE` (`false`) sends the whole arrangement through Stage 4 and keeps the op's triangles after the update (`keep_op_triangles_after_update`); the two coincident-triangle guards ahead of Stage 4 are scoped to one side there. Off: corpus identical. Switched on: 356C / 1W / 12E / 5EE for 360C / 0W / 9E / 5EE — F0060 WRONG (line pinch on the whole arrangement), R0061 (folded dropped-side patch, update declined), P0038 (zero-area dropped-side triangle), F0055 (the owner-held dip, forced: the boundary must be read after the keep). The C0058 pin is read to its cause: a curve point the §4.5.3 sweep removes stays as an interior vertex of the one patch whose triangles around it do not cancel. Stage 4 ahead of the keep does not read the op, so what it leaves on a patch is there for every op, and today's order escapes it only in the op that drops the patch (on the C0058 pin's pair `B − A` fails today; cause unread). Scoreboard unchanged. |
| 2026-12-09 | F1's flip, first customer: a curve a removal leaves running out and back (N29 amended; `specs/yang_442_classify_after_update.md` §6.1). §4.5.3 removes p_r when its next point is the curve's endpoint (`:746-751`). A closed chain of three that a removal reduces to the endpoint and one point is that site, and the sweep could not read it — the doubled edge bounds no patch — so the point stayed wherever one patch kept a closed fan around it. It is now removed at the removal that makes the site, under the 2·d_ε gate. Today's order: corpus `results.json` identical (360C / 0W / 9E / 5EE); the rule acts in 5 corpus cases and 38 rigid-motion builds of 11 cases, every sweep line identical with it off (1,386 OK / 104 ERR / 6 DIFF). Order flipped: the C0058 pin's pair completes at natural density; the corpus still reads 356C / 1W / 12E / 5EE (F0060, R0061, P0038, F0055). A reading, to be put to the owner. Scoreboard unchanged. |
| 2026-12-09 | F1's flip, R0061 (N80; `specs/yang_442_classify_after_update.md` §6.2–§6.3). On the whole arrangement R0061's natural run stops at the per-operand shell gate (χ = −1 at a gear-tooth corner) and named no face, so the §4.5.2 loop had nothing to refine: the failure site was read with a plain edge count where the gate counts a diagonal two side-label patches each cross as two. The site is read with the gate's count; R0061 is then adopted at the first refined rung, as today's order adopts it. The change is reached only on the unwired order. P0038 read: a dropped-side triangle of A's plane whose third vertex is relocated 0.021 onto the mesh edge joining the other two; the site names A alone and refining A repeats it. Left for the flip: P0038, F0060's line pinch, the owner's word on F0055, the mock arrangements. Scoreboard unchanged. |
| 2026-12-09 | Owner rulings, no code. Four questions put in prose with their paper cites and one recommendation each; the owner accepted all four ("yeah, I accept your recommendations"). (1) F0055's loud ERROR is a named dip of F1's flip, taken when the flip lands and not before (N80). (2) The out-and-back reading of §4.5.3 `:746-751` is signed (N29 amendment). (3) The conic seam merge stays at emission as §4.4.2's restoration of the boundary curve (`:593-595`); the F2 item closes (N81). (4) F2 is closed with every open box carried by a later milestone or held (table under F2). The earliest open milestone is F1's flip: P0038, F0060's line pinch, the mock arrangements. Scoreboard unchanged. |
| 2026-12-09 | F1's flip, P0038 (N29 second site, N80; `specs/yang_442_classify_after_update.md` §6.3). A plane cuts a cylinder along a ruling that ends on an edge of the first operand; a facet past the end meets that edge again, the two meetings merge as one corner (§4.3.3), and the curve between them is left running out to its one point and back. The point is removed at the merge, by the reading signed for the sweep's site, where the two surfaces cross (`:736-742`: a tangent contact has no direction — F0055 and P0026 moved rigidly). It was a defect of today's order: `A ∩ B` of P0038's operands stopped on the zero-area triangle union drops. Today's order: corpus `results.json` byte-identical; the rule removes a point in 8 corpus cases and 40 rigid-motion builds of 11; sweep 1,386 OK / 104 ERR / 6 DIFF, 6 lines changed, all OK → OK. Order flipped: 358C / 1W / 10E / 5EE — F0060 (WRONG, the line pinch) and F0055 (the named dip). Left for the flip: F0060, the mock arrangements, two native tests. Scoreboard unchanged. |
| 2026-12-09 | F1's flip, the two native tests and F0060 read (N80, N107; `specs/yang_442_classify_after_update.md` §6.4–§6.5). (a) The curve-domain certificate (T9) was read on Stage 4's typing; on the whole arrangement an edge of one operand's crease lying in a face of the other carries three surfaces and no curve, and the flipped order returned `s43_curve_domain`'s nine-face union with an empty failure set. On that order it is read on the kept mesh; all 72 rim phases build; today's order untouched. (b) `m8_disc_coplanar`'s loud subtract builds B unchanged under the flip (the body its text waits for); pin restated with the flip. (c) F0060: on the whole arrangement a tangent line is interior to a patch of each operand, so the same-point merge and the §4.4.1 rebuild reduce it to one edge of one operand before the post-keep split can pair its sheets; the sheets must exist before the merge. Put to the owner: split at entry where the op keeps the line's four triangles (recommended), or split from the labels for every op and weld back after the keep. Today's order: yang-rs lib 1,129 pass, rewrite tier pass, always-on harness 689 / 0; the changed code is reached only with the constant on. Flipped corpus (scratch) **358C / 1W / 10E / 5EE**, unchanged: F0060 (WRONG) and F0055 (named dip). |
| 2026-12-09 | F1's flip, the mock arrangements (N80; `specs/yang_442_classify_after_update.md` §6.6). The `yr8`–`yr23` mock backends returned only the kept triangles; they now return both operands' closed shells, labelled by where each triangle lies. Most cylinder and cone mocks were the boundary of `A ∩ B` labelled outside both and fed as `A ∪ B`; they run `Intersect` now, `yr18_attribution`'s mock `cylinder − box`. Assertions unchanged. Left: 13 θ = α parabola and hyperbola mocks whose arc stops short of the cone's base, to be rebuilt. | yang-rs today 1,570 / 0. Flipped (scratch) 1,555 / 15 (was 87): the 13 mocks, the constant's pin, `m8_disc_coplanar`. |
| 2026-12-09 | F1's flip, the conic mocks rebuilt (N80; spec §6.6). The θ = α parabola and hyperbola mocks cut the cone along the whole arc to its base rim and the base disc by the plane; hyperbola `cone ∩ box`, parabola `cone − box`. Three round-trip tests accept a B-Rep vertex at an arc end only where it ends a non-conic edge too. | yang-rs today 1,570 / 0; flipped (scratch) 1,568 / 2: the constant's pin and `m8_disc_coplanar`, both changed with the flip. |
| 2026-12-10 | F1's flip, F0060's line pinch built on the owner's option 1 (N80; `specs/yang_442_classify_after_update.md` §6.4). On the whole arrangement the line-pinch split runs at Stage-4 entry where the op keeps all four triangles of the line, the certificate read in the result's winding; a line's ends (on a crossing curve) are left to the point split after the keep. The per-operand gate reads a pinch's copies as one point. After the keep, at recorded line vertices only, a four-triangle edge of one operand pairs by patch: the merge of a line end's twins folds an operand's own tangent ruling. Both needed for F0060. Today's order unchanged: yang-rs 1,571 / 0. Flipped corpus (scratch) **359C / 0W / 10E / 5EE**: the held figure less F0055, the named dip; F0060 CORRECT. Nothing in the code holds the flip; the flip commit restates three pins (the constant's, `m8_disc_coplanar`'s, the new F0060 pin's classify-first half). |
| 2026-12-10 | **F1 complete: the flip** (N80 RESOLVED; matrix 4.4-17 ORDER → FAITHFUL; `specs/yang_442_classify_after_update.md` §6.7). `boolean::CLASSIFY_AFTER_UPDATE` = `true`: the whole arrangement goes through Stage 4 and the §4.4.1 update of both meshes, and the op's triangles are kept after it (`:574-578`). Pins restated: the constant's, F0060's classify-first half, `m8_disc_coplanar`'s subtract (now `disc_disc_crossing_subtract_leaves_b_unchanged`). Corpus **359C / 0W / 10E / 5EE / 0T** — the held figure less F0055, the dip the owner took with the flip (gate 3.7). Rewrite tier pass; always-on harness 689 / 0; sweep 1,385 OK / 102 ERR / 9 DIFF for 1,386 / 104 / 6: P0055 m2 and R0046 m3 ERR → OK, F0055 the dip, C0043 m0 OK → ERR (loud; a dropped disc updated before the keep exhausts the §4.5.2 loop where the coplanar caps meet the tangent wall; F3), F0060 m2 ERR → DIFF (3 bodies for 4, same exact volume; the line split pairs per operand — N74). Scoreboard: ledger debt 74 (36 OPEN + 36 DELEGATED + 2 PROPOSED); matrix not faithful 155 of 194 (6 ORDER). |
| 2026-12-10 | F3 L2: the relocation phase collects every stop (N84 progress; matrix O-5, 4.5-03 notes; `specs/yang_452_cp_region.md` §4). The 16 stops that ended Stage 4 at one vertex's relocation record it and go on; one exit, one T1 site with its C_p span per vertex; the returned error is still the first. Corpus **359C / 0W / 10E / 5EE / 0T**, every case identical to the flip's run; sweep identical line for line (21 collecting exits, 12 with 2–4 stops); rewrite tier pass; always-on harness 689 / 0. Scoreboard unchanged (debt 74; not faithful 155): N84 stays OPEN for L2b. |
| 2026-12-22 | **F3: the loop's ceiling 16 → 64; I2's two customers read as Case V** (N67 amended, N68 measured; `specs/yang_f3_i2_case_iv_filter.md`). C0117's cylinder×cylinder runs end on converged points of the circle the bore cuts in the cap, and the bore's lateral outside the boss is one patch through the circle's gaps: Fig. 8's last picture (`:471-473`), each run §4.5.2's C_p. Filtering them would leave a patch no ray can label; the paper's answer is the loop, which the ceiling stopped. `FACE_REFINE_MAX` = 64, the certificate's first rung held at `FIRST_RUNG_MAX` = 16, so a build that adopts at or below ×16 is unchanged. Corpus **360C / 0W / 9E / 5EE / 0T**: F0064 ERROR → CORRECT at ×64, no other case moved. Sweep, 374 cases, ceiling 16 against 64 from one tree: 1,385 OK / 102 ERR / 9 DIFF → 1,392 / 98 / 6, the 8 changed lines all C0117's (motions 0–3 ERR → OK at ×32) and F0064's; R0025's four moved builds are identical at both ceilings and cost 2,600 s of CPU between them (a stack read early in the first is in the T6 traversal, `shell_contact::pieces_cross_point`). The 1e-5 coaxial wall pin assembles at ×64 (restated). Rewrite tier pass; always-on harness 689 / 0. The Case-IV filter (I2) is designed and unbuilt: no measured build has a curve with no converged point. Scoreboard unchanged (debt 74; not faithful 155). |
| 2026-12-22 | **F3 L2b, first customer: a cone's distance in the pre-scan exactness freeze** (N124 added, OPEN; audit "code with no paper row"). The freeze of a vertex exact on three or more surfaces read a cone's radial residual `l − |h|·tan α`, the distance times sec α, against the roundoff band; on near-flat cones (86° … 89.97°) it refused vertices 3e-15 … 1.2e-12 from the surface. It and the on-crease test read the distance now. Census first, one tree: 888 flipped freeze readings in seven sweep cases, 36 on-crease in one. Corpus **360C / 0W / 9E / 5EE / 0T**, identical in category and detail; sweep 1,393 OK / 97 ERR / 6 DIFF: R0081 motion 1 ERR → OK, the other 39 lines of the eight cases keep their hashes. Rewrite tier pass; always-on harness 689 / 0. Stage 3's pair-curve membership reads the same residual (P0049, 82 points): recorded, left for F4. Scoreboard: debt 75 (N124 added); not faithful 155. |
| 2026-12-23 | **F3 L3 measured, not built** (N62; `specs/yang_452_cp_region.md` §5). Print-only census per loop rung, corpus and sweep, at ceiling 64: weighted by triangles outside the refined region, a local recompute could skip at most 211 of 1,368 s of the corpus's loop time and 987 of 5,573 s of the moved builds'; 0.3 % at ×32 and ×64, so it changes neither the ceiling's time nor its memory. Failures naming no face of the region just refined: 0 of 88 failing rungs in the corpus, 3 of 359 in the sweep, each after a first-fire stop (N84). No kernel change; corpus and sweep as recorded. Scoreboard unchanged: debt 75, not faithful 155. |
| 2026-12-23 | **F3, N83 measured: the mesh census cannot be the §4.5.4 trigger yet** (ledger N83). Print-only census of improper triangle pairs on every adopted updated mesh, 366 of 374 cases: 142 of 1,142 adopted meshes carry pairs, in 68 CORRECT cases and F0055; 1.22 million pairs inside one face, 307 thousand between the operands on different surfaces. No mesh whose patches were all rebuilt has one (89 of 89); 51 of the 69 cases have a patch the update refused, mostly on d(T) (N106). No kernel change. Scoreboard unchanged: debt 75, not faithful 155. |
| 2026-12-28 | **F3, N90: the first strategy on every surface pair** (ledger N90; `specs/yang_451_optimize_across_boundaries.md` §16). Census first: 181 certificate fires on the corpus, 79 at boundary points, 7 interior with a midpoint that stays in its faces, 32 interior with one that leaves (Fig. 12 proper — q1/q2's first measured population), 63 with bounds on no single pair; no exhausted run names one. Built: `s451_plan_domain_repairs` after the §4.5.3 sweep, one region at a time, the region's own curve step (`SectionStep`). Read ahead of the sweep it pre-empted the sweep's reversed points and lost P0005 and P0020 — not landed. `results.json` differs in R0026's detail only (natural adoption); sweep 1,856 of 1,865 lines identical, no status moving; yang-rs suite green with 8 new pins; rewrite tier green; WASM rebuilt. N90 stays OPEN (q1/q2). Scoreboard unchanged: debt 75, not faithful 155. Corpus 360C / 0W / 9E / 5EE / 0T. |
| 2026-12-30 | **F3, N90: Fig. 12 wired — truncation at C_b, continuation on S1, q1/q2 and the seating** (ledger N90; `specs/yang_451_optimize_across_boundaries.md` §18; matrix `4.5.1-04`, `-05`, `-07`, `-08` MISSING → PARTIAL, `4.5.1-06` MISSING → DEVIATES). A region whose midpoint's step leaves a face is planned (`s451_plan_seat`): the step is cut at the crossed crease and taken onto S2 ∩ S1, continued on the neighbouring face's surface, and the curve's two crossings of the crease are solved by Newton from the bounds. The stage collapses the region to one point and re-meshes the window on a copy (`seat_across_boundary`); a region the mesh does not take is left for §4.5.2. **Scoreboard: debt 75, not-faithful 155 of 194 (MISSING 14 → 9).** Corpus **360C / 0W / 9E / 5EE / 0T**, `results.json` identical but P0046's detail; 6 regions seated in P0047, P0046 and R0032, 8 declined by the mesh; P0047's ×2 run is adopted with 0 failures where it took ×4. Rotation sweep 1,389 OK / 97 ERR / 6 DIFF, 1,853 of 1,865 lines identical, no status moving. The side of the crease p lies on is read from the mesh, not the crease's divider (P0047's square edge puts S1 in the divider); an arc on S1 below the model tolerance is not seated — both readings unsigned. |
| 2026-12-30 | **F3, N90: the seating's window read from the mesh** (ledger N90, second amendment of the day; spec §19; matrix row `4.5.1-07`'s text). The eight regions the seating declined were dumped first: three had both crossings on crease vertices, one a strip reaching the crease at a vertex only, four a continued point outside S1's face (one of them past a first row thinner than the arc). Built: a crossing within roundoff of a crease vertex is that vertex; the strip is closed through the chain's end vertex; S1's part grows across the edges the arc crosses; `p` must lie in one of S1's triangles; a sheet triangle on both polyline edges is triangulated as a polygon (a straight arc leaves its cut corner no area). **Scoreboard unchanged: debt 75, not-faithful 155 of 194.** Corpus **360C / 0W / 9E / 5EE / 0T**, `results.json` byte-identical; 10 regions seat (6), 4 decline. Rotation sweep 1,389 OK / 97 ERR / 6 DIFF, all 1,865 lines identical; 51 regions seat over its builds (32). The recorded-failure planner measured over the corpus: 41 regions in 10 cases, two declines on a pair that is not cone + plane. |
| 2026-12-30 | **F3, N90: one planner for the first strategy** (ledger N90, third amendment of the day; `specs/yang_451_optimize_across_boundaries.md` §20; matrix `4.5.1-09` DEVIATES → FAITHFUL, rows `4.5-05`, `4.5.1-01` – `-03` re-read). `s451_plan_region` plans one erroneous region — bounds, one surface of each operand, the midpoint's §4.3.2 step, Fig. 12 when the step leaves a face — and both collections call it: the failures the relocation recorded (`s451_plan_repairs`, still one batch before the sweep) and the points that converged outside their face. Deleted: the cone + plane arm with its own chain walk, the torus arm, and its three-surface solve, which gave a boundary vertex a first strategy the paper excludes (`:635-638`). Print-only A/B first: same survivor and point on all 42 regions the old planner planned, same declines, Fig. 12 plans on C0065's two regions. **Scoreboard: debt 75 (unchanged); not-faithful rows 155 → 154.** Corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical; rotation sweep's 1,865 lines identical. |
| 2026-12-30 | **A WRONG ahead of F4: §4.3.3's "only one point left"** (ledger N91's amendment of the day and N29's; `specs/yang_43_tangency_newton.md` §6; matrix `4.3-18`). Found by the OCCT parity oracle: `pm_06_cylinder_cone_cut_s1` returned one body for two, and the union and the intersection of the same pair lacked the same sliver. The arrangement held the sliver as a wedge at one corner; its two rim crossings relocated to one triple point, the same-point merge joined them and the out-and-back removal took the rest, and nothing asked what a curve reduced to one point had been (`:540-548`). `stage4_correct::loop_seed` lists the curves the mesh holds when the relocation is done and reads them when the last §4.3.3 removal is done: from a lone point where the surfaces cross, their curve is followed inside the two faces — a face ends at its B-Rep edge's divider, not at the chord of its mesh — and a way that reaches a curve the mesh holds makes the point redundant (`:502-506`); an arc longer than d_p is a recorded `MissedIntersection` failure the §4.5.2 loop refines. Not the paper's yet: the loop is refined, not traced into the meshes, and two readings are unsigned (the face read from its mesh and edge dividers; d_p as the arc threshold). **Scoreboard: debt 75, not-faithful rows 154 (both unchanged; N91 stays OPEN).** Corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical; rotation sweep's 1,865 lines identical; pair matrix 134 / 135 CORRECT with 0 WRONG — `pm_06` intersect s1 is a **named loud dip against F6's §4.4.2 restoration (one edge per curve)**: its lens face is built and kernel-v2's render tessellation refuses the eight uneven points of its degree-4 edge. (First named against F4's §4.3.4; applying that refinement was measured the same day not to clear it — see F4.) |
| 2026-12-30 | **F3, N90: region by region** (ledger N90, fourth amendment of the day; `specs/yang_451_optimize_across_boundaries.md` §21; matrix `4.5.1-01` PARTIAL → FAITHFUL, `4.5-07` and `4.5.1-02` reworded). "For each erroneous region" the first strategy is tried, and the second is for the regions it cannot answer (`:659-667`): `s451_plan_repairs` returns the declined regions' failures beside the others' plans, each Fig. 12 seat is tried on its own copy, and only the declined failures are recorded for §4.5.2. **Scoreboard: debt 75, not-faithful rows 153 (154 → 153; N90 stays OPEN on its two unsigned readings).** Corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical; rotation sweep's 1,865 lines identical. Six corpus relocations have a declined region; two (P0015) have regions planned beside it, and its natural build records 4 failures for 8. |
| 2026-12-30 | **F5b item 1: d_ε from the model's bounding box** (N85 RESOLVED, N38 with it; matrix `4.1-18` DEVIATES → FAITHFUL; `specs/yang_41_deps_from_bbox.md` §6). One operand-level `d_ε = 10⁻² · d` of the B-Rep model's AABB (`:391-395`) sizes every Stage-1 chain, chart, grid and patch, and every Stage 3 / 4 / 6 readback is that value; no per-kind scale is read. **Scoreboard: debt 73 (75 → 73), not-faithful rows 152 (153 → 152).** Corpus **359C / 0W / 10E / 5EE / 0T**: `F0064` → ERROR (`RefinementExhausted`, `MissedIntersection` ×3 at ×64 — its last site closes two thirds of a rung past the ceiling on a bound 2.56 × coarser), a named dip against F3's §4.5.2 loop. Rotation sweep 1,384 OK for 1,389: three builds lost loudly (`F0067` m1 on the coplanar wall, N25 / F6; `P0045` m3 on an operand's own chart face, F5b item 3; `R0059` m3 on kernel-v2 `VertexOffSurface`, N82 / N86, F6), one gained (`R0059` m0). Seed 6: 185C / 12E / 3T for 189C / 9E / 2T, no WRONG — a torus face with no bound of its own (F5b item 3), a relocation stop the loop takes no rung after (F3 L2b), a cone patch kernel-v2's render tessellation refuses (gate 3), and one build at the 600 s budget's edge that completes alone in 529 s. In the same commit, unwired: a face charted from its loops alone (`stage4_patch_chart::face_chart`, the §4.4.1 chart split into what it reads from triangles and what it reads from loops; spec `yang_f5b_stage1_one_cdt_per_face.md` §5b). On the corpus (21,720 curved-face rows, `YANG_S1_FACE_LOOP_CENSUS`) the loops' chart is the triangles' chart on all 21,641 disc, azimuth-band and cap rows, every hole on the period copy its outer loop encloses; torus tube bands (70) and loop-less spheres and tori (9) are refused by name. Nothing meshes a face from it yet. |
| 2026-12-31 | **F5b item 3, increment 2: a cylinder or cone chart face is the §4.1.1 grid and one constrained triangulation** (`stage1_tessellate::face_mesh::mesh_face_on_chart`; N61 RESOLVED, N125 opened for the six readings §4.1.1–§4.1.2 leave to us, UNSIGNED; matrix `4.1-10`, `4.1-16` DEVIATES → PARTIAL; spec `yang_f5b_stage1_one_cdt_per_face.md` §6 item 2). The face is charted from its loops, the rectangle it covers is split four ways to Theorem A.2's bound at the face's d_ε, and the nodes inside go into one triangulation with the boundary. Deleted: the seed step and its halving ladder, `Stage1ChartChordBound`, the universal cover, the ribbon, the cone development (1,150 lines). A grid node beyond a chord as the surface sees it is left out as trimmed area; a triangle that faces against the surface between loop vertices re-samples its rim. **Scoreboard: debt 74 (73 → 74, N125), not-faithful rows 152 (PARTIAL 106 → 108, DEVIATES 35 → 33).** Corpus **359C / 0W / 10E / 5EE / 0T**, no case changes category; 3,718 face meshes in 66 cases. Rotation sweep 1,383 OK / 99 ERR / 10 DIFF for 1,384 / 98 / 10; seed 6 190C / 7E / 3T for 185C / 12E / 3T, 0 WRONG — six candidates gained, three of them on the deleted chart's own walls. Found by seed 6 and fixed in the same commit, kernel-v2, no Yang mechanism: a render triangle above its face's f32 floor and below its body's was a silent wrong mesh (candidate 176 on the new sampling; `P0007` motion 3 on the old one too); `body_subresolution_gate` refuses it typed at the face (`specs/kv2_patch_render_degeneracy_gate.md` §6c). Both are loud losses named against kernel-v2's render tessellation. |
| 2026-12-31 | **F5b item 3, increment 3, first pieces: loops, seams and held points** (`stage1_tessellate::face_boundary_loops`, `stage4_patch_chart::orient_undirected_loops`, `FaceInside`; N125 items 7 and 8 added, UNSIGNED; matrix `4.1-22` reworded; spec `yang_f5b_stage1_one_cdt_per_face.md` §6 item 3, §5c). A face's edge lists are read as its loops and the seams it is cut at, a loop of one closed edge takes the direction its face needs, a point the face holds is a vertex of its one triangulation, and a band is cut at the seam its face has. Only the faces the mesher already takes reach them: the band family is not wired. **Scoreboard unchanged: debt 74, not-faithful rows 152.** Corpus **359C / 0W / 10E / 5EE / 0T**, `results.json` identical but one digit of `R0098` (kernel-v2's flip rule, `a4e69fa9`: the render flip pass never mints a triangle under the f32 height floor at the body's scale); rotation sweep 1,383 OK / 99 ERR / 10 DIFF with four lines differing by mesh hash alone; seed 6 190C / 7E / 3T, every candidate the same. **Measured, scratch switch, the band family on the grid: 352C / 0W / 12E / 5EE / 5T.** `R0044`'s WRONG of the earlier trial is the flip rule's and is gone; of the eight movers five (`C0056`, `C0058`, `F0059`, `F0060`, `P0026`) stop in Stage 3, which types an edge from the arrangement's positions against a band — F4's new item — and three are named elsewhere (`C0063` N88, `R0019` the render refusal, `R0003` 77 failures at 6.5 times the triangles). `F0060` under the switch is WRONG once Stage 3 lets it through (the line pinch's first edge from each rim), so nothing wires until it is read. |
| 2026-12-31 | **F4: an intersection edge is typed after its points converge** (§4.3 `:521-534`; `stage3_ssi::type_after_convergence`, `converge_onto_pair`; spec `yang_f4_type_after_convergence.md`; N7 amended, N39 and N45 RESOLVED, N11 and N46 restated as Stage-4 travel budgets; matrix `4.3-02`, `-13`, `-14`, `-16` reworded, statuses unchanged). Stage 3 optimizes each point of an edge onto the two surfaces — the geometric method, Newton where the tangent planes are parallel — and the edge's curve is the one closed-form candidate that holds the converged points within d_p; no solution, or points that name no one curve, is the solving failure §4.5.2 already takes. The Stage-4 line relocation reads its line with the same function. Deleted from Stage 3: the d_ε / sin α membership bands, the 0.1-cosine direction rule, the two line-only position rules. Measured first, print-only, on all 23,182,163 intersection edges of the corpus: none named differently, 218 named where the band reading stopped. **Scoreboard: debt 72 (74 → 72), not-faithful rows 152.** Corpus 359C / 0W / 10E / 5EE / 0T, no mover; rotation sweep 1,383 OK / 99 ERR / 10 DIFF, no category mover (Stage 3 converted alone lost three moved builds of two tangent cylinders at the Stage-4 line arm; now pinned); seed 6 190C / 7E / 3T, every candidate the same. Left under the item: Stage 4 re-derives the line instead of carrying Stage 3's answer; the converged point is not held to its faces' domains. |
| 2026-12-31 | **§4.4.2 restoration: an open run of one whole turn is one circle** (`stage5_seam_merge::decide_run`; N81 item 5, matrix `4.4-23`; no state change). A circle pinched at one point runs from one copy of the pinch vertex to the other, a whole turn; declined as non-monotone it reached `kernel-v2` as 7,852 one-segment arcs. With two `kernel-v2` render rules (a touching circle's samples in the arc pool; the tangent sheet's step measured at a slit) `C0056` moved rigidly builds at every motion, and `F0055` motion 3 builds. **Scoreboard unchanged: debt 72, not-faithful rows 152.** Corpus 359C / 0W / 10E / 5EE / 0T, no mover; rotation sweep 1,386 OK / 95 ERR / 11 DIFF, four movers, all gains; seed 6 190C / 7E / 3T, every candidate the same. Measured for the F4 item's travel budgets: the line loop with a leaves-its-face test in place of its budget holds corpus and sweep. |

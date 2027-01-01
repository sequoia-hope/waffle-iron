# Kernel 1.0 — the definition and the way there

**Adopted 2026-11-03** (user: *"keep B-spline in 1.0, write the doc and start
step 0"*). Precedence: governance A15.7 → **this file (what 1.0 means)** →
`docs/yang_faithfulness_roadmap.md` (the F0–F7 sequence, which is gate 2) →
`docs/review/remediation_2026-10-28.md` (the oracle and robustness items gates
1 and 4 cite) → the per-mechanism specs.

## 0. Why a 1.0

The faithfulness roadmap says when the code matches the paper. It does not
say when the kernel is good enough to stop adding capability and start on
cost. 1.0 is that point. **No optimization work starts before 1.0**, except
result-neutral complexity fixes that a gate needs (an O(n²) pass that makes
a case TIMEOUT). After 1.0, each speedup is a recorded deviation measured
against the 1.0 loop (N67 amendment).

1.0 is reached when all four gates hold on the same commit. Every gate is a
number a script prints; none is a judgement made at the end.

## 1. The four gates

### Gate 1 — Correct

1. **WRONG = 0** on the canonical corpus and on **two consecutive fresh
   prospector seeds**, with every harness oracle in force as a verdict.
2. **No record-only oracles.** O2 (exact-versus-mesh volume) and O5 (volume
   monotonicity per op) are promoted from record-only to verdicts, with their
   current outliers adjudicated first (O2: F0054, R0042, and the 148
   unmeasurable cases — an integrator coverage gap; O5: the 35 R-series
   no-change steps).
3. **The silent-wrong census is closed:** every N100 item is either fixed,
   made loud with a typed error and a pin, or shown unreachable with a test.
4. **An independent B-Rep kernel agrees.** Every boolean the corpus and the
   two gate seeds categorize CORRECT is also run through OCCT as a black box
   (operands exported as STEP, the same policy as the Cherchi sidecar: a
   dev-only oracle whose source we do not read). Volume, surface area and the
   per-type face census agree within stated bands, and every disagreement is
   adjudicated in writing. The harness's own oracles are authored by the
   project; fresh seeds and the B-spline pairs have no authored expectation,
   and this is the check that does not share our assumptions.

### Gate 2 — Faithful

1. The roadmap's finish line (`docs/yang_faithfulness_roadmap.md` §1): ledger
   debt 0, no MISSING or ORDER matrix row, every cleanup §2 substitute
   retired or re-graded as the paper's own operation, corpus held.
2. **The audit is closed:** two consecutive independent re-reads of paper
   against code (§3 below), each by an agent that did not write the code
   under review, add no new not-faithful row. The 2026-10-27 re-read moved
   the count 100 → 139; a finish line whose denominator still moves is not
   a finish line.
3. Where the paper is silent, the choice is a SILENT row with a recorded
   rationale, signed in prose by the user (A15.7) — never DELEGATED.
4. **Sign-offs are requested by class where one rationale covers several
   entries** (roadmap F7). A request is still prose, with the paper cite and
   one recommendation (A15.7 point 3); it names every ledger entry and matrix
   row it covers. The gate needs every PARTIAL and DEVIATES row fixed or
   PERMANENT-backed (122 rows and 38 DELEGATED entries at 2026-11-12), so
   requests are drafted as their milestone lands, not saved for the end.

### Gate 3 — Capable

The supported envelope, each item with a corpus or pinned customer:

1. **Every surface pair.** The 21 pairs of {plane, cylinder, cone, sphere,
   torus, B-spline} each have at least one general-position boolean customer
   (union, cut, intersect) that categorizes CORRECT. Built as a pair-matrix
   test in `crates/test-harness/` (new).
2. **The generic parametric-surface interface and a B-spline instance end to
   end** (roadmap F5a and F5b; resolves D14). A B-spline face enters Stage 1,
   meets an analytic face in a boolean, and leaves as an exact B-Rep face.
   The hybrid representation is the paper's: every mesh vertex carries
   parameter coordinates on each face it lies on (§4.2.3), and no stage
   reaches a surface except through the interface.
3. **Profiles:** holed revolve profiles and arc/spline profiles without a
   chord polygon are supported, not `NotSupported`.
4. **Coplanar inputs:** R0023's Stage-0 n-ary case (N25) converts; the
   `coplanar input face pair` wall survives only for a refusal the paper
   itself does not cover, recorded as PERMANENT.
5. **Fresh-geometry ERROR rate ≤ 5 %** on each of the two gate-1 seeds (the
   seed-5 figure), and **every ERROR is typed and loud** — a `YangError` /
   `KernelError` variant the app and the MCP tools can tell apart without
   reading text (remediation A1).
6. **Out of scope for 1.0:** fillet, chamfer, shell (deferred indefinitely,
   CLAUDE.md). An attempt returns a typed `NotSupported`.
7. **Every degenerate contact has a stated answer.** The paper's test sets
   are randomly rotated pairs, so it covers general position, coplanar planes
   (§4.5.5) and isolated tangent points (§4.3.3). Mechanical models are mostly
   the other cases. The contact matrix (`assay_contact_matrix`,
   `docs/TESTING.md` §"Running the contact matrix") crosses
   each surface pair with each contact class that pair admits: coincident
   surfaces, tangency along a curve, tangency at a point, an edge lying in a
   face, a vertex lying on a face, a shared edge. Every cell categorizes
   CORRECT or returns a typed refusal that names the contact class. No cell
   is WRONG, untyped, or untested. A refusal the paper does not cover is a
   SILENT row with a signed rationale (gate 2.3).
   *Tangency along a curve, where the solid is pinched to zero thickness
   along it (owner ruling 2026-11-26, customer F0060): the kernel emits one
   copy of the line's vertices and edges per sheet, each sheet a closed
   shell, and the harness accepts a mesh edge used four times only where
   the B-Rep holds two edges there
   (`specs/yang_f2_fig11b_cdt_input_merge.md` §8.3).*

   *Measured (2026-11-26, kernel of f9da3ccc, release, 900 s CPU per
   document):* of the 90 analytic cells, 16 are not admitted by their pair
   (each prints its geometric reason) and 74 are authored as 85
   configurations, each checked with no kernel call to be the contact it
   claims (`verify_contact_geometry`). **19 cells are met, 55 hold a finding,
   none is untested, and no run is WRONG.** Of 255 boolean runs 117 are
   CORRECT; no failing run names its contact class — each is a general
   kernel STOP, read from its text because text is all the categorizer
   returns (gate 3.5 types it). The 138 failing runs by stop:

   | runs | configurations | stop | the contacts |
   |---|---|---|---|
   | 36 | 13 | Stage-4 `LocalRefinementRequired` | a circular edge shared by two coaxial bodies; a rim circle lying in a curved face; three tangencies (nested equal-slope cones, a torus seated on a cone, a pin in a torus's hole) |
   | 21 | 7 | `NotSupported`: a boolean-output sphere patch cannot re-enter Stage 1 | every cell that needs a spherical face with an edge; the trimmed sphere builds and is then refused as an operand, so the contact is never reached |
   | 20 | 16 | `reassembled output would be non-2-manifold` | the union of two solids that touch at one point of a sphere or a torus (14) and the cut there (3); a cylinder touching a larger one from inside along a ruling (cut); a sphere inscribed in a cone (cut, intersect) |
   | 15 | 5 | Stage-3 `AmbiguousCurve` (12), `IntersectFailed(DegenerateInput)` (3) | a rim circle on a coaxial cone or on a sphere; a sphere in a cylinder of its own radius; two frusta of one cone |
   | 13 | 5 | TIMEOUT | tangency along a circle of a torus (plane, cylinder, sphere, torus); a torus against the same torus trimmed |
   | 10 | 5 | §4.5.2 refinement exhausted | a rim circle on a sphere; a plane tangent to a torus at a saddle point; coincident cylinders (overlapping, pin in hole); a half torus's end circle on a second torus |
   | 10 | 4 | `torus patch UV-CDT failed` | nine runs blocked because the setup boolean that trims a torus along a parallel fails this way, and one contact run |
   | 13 | 7 | other | two identical spheres or tori: `geometric face resolution failed` (6); `input B-Rep is not 2-manifold` on two valid operands (2); Stage-4 `DegenerateTriangle` (2); `cone patch loop has zero developed area` (2); `InvalidBooleanOutput` (1) |

   No finding is attached to a roadmap milestone yet: each is read to its
   cause from its replay command first (roadmap §4). The corpus customers
   agree with the matrix: its configurations of the F0060, F0059 and C0056
   contacts are CORRECT in all three booleans.

### Gate 4 — Bounded, not fast

1. **No TIMEOUT** on the corpus or the gate-1 seeds at the canonical 900 s
   CPU budget. Gear revolves (prospector seed-5 indices 37 and 44, 900 s to
   2627 s) are the known customers. A result-neutral complexity fix (K10:
   BVH for `detect_improper_contacts`, no per-removal `compute_phase_a`) is
   allowed for this gate; anything that changes a result is not.
2. **No panics in kernel code:** remediation K7 (`expect`/`unwrap` in yang-rs
   become typed returns or carry an invariant comment; clippy deny), and the
   WASM build clean.
3. **Deterministic:** the O7 canonical geometry hash agrees across three runs,
   serial and `cherchi-rs/parallel` (already green; kept green).

## 2. Scoreboard

Printed by `./scripts/kernel_1_0_score.sh` (gates 1–4 from the latest corpus
report, prospector reports and the faithfulness script). Report it at every
roadmap checkpoint, next to the roadmap's own scoreboard.

| gate | metric | 2026-11-03 baseline | 1.0 target |
|---|---|---|---|
| 1 | corpus WRONG | 0 (HEAD a1932058: 360C / 0W / 9E / 5EE / 0T, 2026-11-03) | 0 |
| 1 | fresh-seed WRONG | seed 6: 6 → 5 after the engine cut fix (00021 CORRECT); the 5 left are oracle defects (body membership by bbox, stale extent box, composition band); 0 kernel | 0 on two seeds |
| 1 | record-only oracles | 2 (O2, O5) → **1 (O2)** — O5 a verdict 2026-11-05: 1171 corpus steps checked, 121 not covered, 0 violations | 0 |
| 1 | exact-chain coverage (`assay_exact_coverage`) | corpus 355 / 374; seed 6 195 / 198 (main 592c813f) | no lower than baseline; every decline justified |
| 1 | N100 items open | see ledger N100 | 0 |
| 1 | independent-kernel (OCCT) disagreements outstanding (not adjudicated + adjudicated KERNEL_WRONG or EXPORT) | oracle not built (2026-11-12) → 279 of 2,000 boolean steps (first judged, 2026-12-30) → 7 of 31 (the run adjudicated: 0 not adjudicated, 7 KERNEL_WRONG) → **1 of 24** (`assay_occt_parity`, OCCT 7.9.2, 2026-12-30: the run of commit 4d3ecdb7 over the corpus, seed 6 and the pair matrix, judged again (`rejudge`), with the 4 cases of its 7 KERNEL_WRONG rows replayed on the kernel of main at 77af5858 (`rerun_cases`): 1,744 AGREE, 231 AGREE_REFINED, 24 that do not agree over 1,999 steps, each with a written verdict in `docs/occt_parity_adjudication.md` — 11 OCCT_WRONG, 3 OCCT_INVALID_RESULT, 9 COMPARISON, and 1 OPEN: `C0118#0`, two unfused bodies for operands that overlap by 1e-8 m, the owner's to rule. Of the 7 KERNEL_WRONG rows 6 agree; the seventh, `pm_06_cylinder_cone_intersect_s1`, is a typed ERROR there and is not compared, which is not an agreement (F6). A second gate seed is not run, and 703 of the run's 707 cases are not replayed on the fixed kernel) | 0, over the corpus and two seeds |
| 2 | ledger debt | 75 | 0 |
| 2 | matrix not-faithful | 156 of 194 | 0 MISSING/ORDER; rest PERMANENT-backed |
| 2 | consecutive clean audits | 0 | 2 |
| 3 | surface pairs with a CORRECT customer | **15 of 21** (`assay_pair_matrix`, 3 seeds, 2026-12-30: 134 / 135 CORRECT, 0 WRONG, 1 ERROR, 131 with exact-volume agreement; the ERROR is `pm_06_cylinder_cone_intersect_s1`, a named loud dip against F6's §4.4.2 restoration, one edge per curve — until that day three of the 135 CORRECT were silently wrong, a sliver the volume band cannot see); the 6 B-spline pairs are not buildable (F5) | 21 of 21 |
| 3 | B-spline end to end | no | yes |
| 3 | profile forms that stage (gate 3.3) | **2 of 3** (2026-12-30): a holed polygon profile revolves (a tunnel between the caps on a partial turn, a void shell on a full one); an arc profile with no chord polygon stages from its exact line/arc loop. A spline profile with no chord polygon is `NotSupported` — its sweep is a B-spline surface (F5b) | 3 of 3 |
| 3 | parameter coordinates carried per vertex per face (F5a) | carried, unread: every vertex at every stage (2026-11-17, F5a inc 3); Stage 4 still projects 3D points (matrix 4.3-05) | yes |
| 3 | degenerate-contact matrix cells CORRECT or typed | **19 of 74** admitted cells (`assay_contact_matrix`, 2026-12-30: 255 boolean runs, 117 CORRECT, 0 WRONG, 0 refusals naming their class, 138 findings — 27 TIMEOUT, 81 ERROR, 21 NotSupported, 9 blocked; against the 2026-11-26 report four runs became CORRECT and four left it — each lost run bisected to one commit and named against a milestone, `docs/yang_tail_triage.md` 2026-12-30: the §4.3.4 refinement in Stage 4 (`5777b0b7`, one run, F6 emission), the cylinder arm of the patch merge deleted (`48734fd4`, one run, F6 Stage 0) and F1's flip (`77d8b91b`, two runs, F0055's class) — and 14 errors became timeouts); 16 cells not admitted by their pair; the 36 B-spline cells are not buildable (F5) | every admitted cell |
| 3 | fresh-seed ERROR rate | seed 6: 6 % (12/200; 2 are the empty-result harness verdict) | ≤ 5 %, all typed |
| 4 | corpus + seed TIMEOUTs | corpus 0; seed 6: 4 | 0 |
| 4 | undocumented panic sites in yang-rs (K7) | ~60 (review count; not yet gated) | 0 |

## 3. The way there

- **Step 0 — measure (2026-11-03).** Corpus on HEAD; prospector seed 6 with
  every oracle on; adjudicate the O2 and O5 outliers and promote both to
  verdicts. Output: the baseline column above, filled from computed numbers.
  - **O5 adjudicated (2026-11-03): all 41 corpus violations are AUTHORED-
    EXPECTATION defects, none kernel.** 39 are no-change steps (exact B-Rep
    volume identical, rel 0.0 — a tool that misses the body returns the
    operand; C0038/C0040 are 10 µm / 1 mm holes below the meta's resolution;
    C0043 is a union equal to A by design); 2 are wrong-sign (C0074, C0081:
    Intersect-combine bosses, which legitimately shrink). The generator writes
    "decrease" per cut and "increase" per boss without knowing reach, so O5
    cannot be promoted by reading `volume_monotonicity`. **Promotion path:**
    the expected direction per step (decrease / none / increase) comes from
    the exact chain's per-step volume where it covers the prefix, and a step
    is a violation only when the kernel's exact change disagrees with it —
    which still catches a silently dropped cut. Waits on the
    `agy/oracle-extent` review (same file).
- **Step 1 — the roadmap, in order.** F5a (the parameter-domain substrate:
  the surface interface and per-vertex parameter coordinates, result-neutral)
  → F2 (§4.4.1 on that substrate) → F1's flip → F3 → F4's open items → F5b
  (§4.1 Stage 1, one CDT per face, the B-spline instance) → F6 → F7. One
  owner holds F5a, F2 and F1's flip (D-2). Every milestone converts the
  production path in place, in this order (owner, 2026-11-16; reasons in
  `specs/yang_paper_path.md` §6).
- **Step 1, in parallel (non-kernel lanes).** Gate 1.4's OCCT oracle, gate
  3.1's pair matrix, gate 3.7's contact matrix, gate 4's K7 and K10, and the
  consumer contract (§3a). None of these waits for a milestone.
- **Step 2 — close the audit.** Two independent re-reads (gate 2.2).
- **Step 3 — declare 1.0** on the first commit where the script prints every
  target met, with the corpus and two fresh seeds run on that commit.

## 3a. The consumer contract — what the app, the MCP tools and Boardroom wait for

The app, the agent tools and the Boardroom integration do not wait for 1.0.
They need four things from the kernel, all in the remediation plan's lane A
and none of them a faithfulness milestone:

1. **Typed failures** (A1, the same work as gate 3.5): each Yang STOP class
   is a distinct `engine_error.kind` with face ids in `details`. No consumer
   parses error text.
2. **Typed no-ops** (A2): a boolean that changes nothing, and one that
   consumes its target, are typed outcomes, not successes with a warning.
3. **A validity answer** (A3, A4): `body_measure.closed` is right for boolean
   outputs, and `body_validate` reports closed, manifold, Euler and
   self-intersection.
4. **A stable trait**: `waffle_types::kernel::{Kernel, KernelIntrospect}` is
   the only kernel surface a consumer touches, and a change to it is an
   interface change (root `INTERFACES.md`).

When these four hold, consumer work proceeds against the kernel as it is. A
boolean the kernel cannot do yet is, to a consumer, a typed refusal it can
show or route around; kernel 1.0 raises how often the answer is a solid, it
does not change the contract.

**Outside the repo (user):** ask the paper's authors for their code and for
test sets A and B (the paper says both would be released; a search on
2026-11-12 found neither). A reference implementation would be a parity
oracle for the whole pipeline, as the Cherchi sidecar is for Stage 2.

## 4. Delegation to Antigravity (Gemini)

Gemini (`agy`, model `gemini-4-argon-high`) takes bounded tasks; the session
that owns the milestone reviews and lands. It reads `GEMINI.md`, not
CLAUDE.md, so each task carries a written brief.

**Good fits:** algorithmic primitives built gated-off with red/green pins
(isometric-chart CDT, closest-point projection, the parametric-surface
interface, the B-spline instance, BVHs); anchoring an ERROR to its
un-minimized lineage with the timing probes and naming its milestone
(report only); independent audit re-reads of one paper section at a time
(gate 2.2 — a different model family is the point); test-harness oracles
(gate 3's pair matrix and contact matrix, gate 1.4's OCCT sidecar).

**Not delegated:** owning a kernel milestone, grading a matrix row or ledger
entry FAITHFUL / RESOLVED, landing a kernel commit, running the canonical
corpus. Past runs over-graded their own work and moved substitutes instead
of building the paper's mechanism (memory, 2026-10-31).

**Protocol:**
1. A worktree `~/wt/agy-<task>` on branch `agy/<task>` from main, with
   `refs/` symlinked in (it is gitignored), and a private
   `CARGO_TARGET_DIR=target/wt-agy-<task>`.
2. A brief `AGY_BRIEF_<TASK>.md` in the worktree: paper lines, code sites,
   deliverables, pins, and the rules (no wiring, no knobs, reserve every
   heavy job, no ledger edits, a summary file with the exact test result
   lines and what is unfinished).
3. Run headless: `agy --model gemini-4-argon-high
   --dangerously-skip-permissions --print-timeout 0 -p "<prompt>"` from the
   worktree (`-p` takes the NEXT argument as the prompt — put it last).
4. Review the branch independently: re-run its tests, read every diff against
   the paper, check its claims against its own logs. Land through the normal
   gates, or send it back with the review.

## 5. Checkpoint log

| date | step | gate 1 | gate 2 (debt / not-faithful) | gate 3 | gate 4 | commit |
|---|---|---|---|---|---|---|
| 2026-11-03 | adopted; step 0 started | — | 65 / 132 | pair matrix not built | — | dc422b05 |
| 2026-11-03 | step 0: corpus on HEAD + seed 6 | corpus 0W; seed 6 6W (0 kernel) | 65 / 132 | ERROR 6 % | seed 6: 4 T | 38190e9b |
| 2026-11-03 | engine: cut direction + ThroughAll read the true extent | corpus 360C/0W (R0020 tie found and fixed); seed 6 5W, all oracle | 65 / 132 | — | — | 8dfcb8e8 |
| 2026-11-05 | step 0: O5 promoted to a verdict (direction AND bounds from a certified per-step interval of the exact chain, not the authored meta) | corpus 360C/0W/9E/5EE/0T held, O5 0 violations; record-only oracles 1 (O2) | 65 / 132 | — | corpus 0 T | (this commit) |
| 2026-11-06 | F2 / N106 increment 2: separate an update simplex the other operand holds (owner-signed); I2d retirement measured, blocked on two pipeline-mesh volume pins (needs F5 interior sampling) | corpus 360C/0W/9E/5EE/0T held (0 fires); refusal-off trial 360C/0W, 8 hidden cases convert | 65 / 132 | — | — | (this commit) |
| 2026-11-06 | F2: N41 doubled-membrane cancellation retired (0 fires on the corpus, seed 6 and the refusal-off trial, by the new `YANG_REPAIR_CENSUS`); a residual fin is a loud gate failure + T4 site, closing N41's even-χ silent hazard | corpus 360C/0W/9E/5EE/0T held; seed 6 187C/0W/10E/3T | 64 / 132 | seed 6 ERROR 5 % | seed 6: 3 T | (this commit) |
| 2026-11-12 | plan revised after review (user: *"update the 1.0 plan and roadmap with those recommendations"*): F5 split, F5a (parameter-domain substrate) ahead of F2; gate 1.4 independent OCCT oracle; gate 3.7 degenerate-contact matrix; class sign-offs (gate 2.4); consumer contract §3a not gated on 1.0. No geometry changed | corpus not re-run | 64 / 132 | contact matrix and F5a not built | — | (this commit) |
| 2026-11-13 | owner ruling: a retirement may cost a named dip (roadmap §1 item 4). First retirement under it: the Stage-1 cross-operand rim boost | corpus 360C/0W/9E/5EE/0T held; seed 6 188C/0W/10E/2T, verdict-identical | 64 / 132 | one kernel pin now loud: coaxial tube with a 1e-5 wall | — | (this commit) |
| 2026-11-13 | second retirement: the two a-priori Stage-1 folds (N88 amended) | corpus 360C/0W/9E/5EE/0T held; seed 6 verdict-identical | 64 / 132 | — | — | (this commit) |
| 2026-11-13 | third retirement: the crease and corner transits (N87 RESOLVED). Edge-in-plane arm 2 kept: a rigid-motion sweep found its customer | corpus 360C/0W/9E/5EE/0T held, every output bit-identical; seed 6 verdict-identical | 63 / 132 | rotation, at the tip after the `extent_along` fix: 69 of 1,440 rotated runs of CORRECT cases do not reproduce the unrotated result (62 loud, 7 a different body or vertex count; C0117 in 4 of 4, the rim boost's named dip) | — | (this commit) |
| 2026-11-14 | a silent wrong model under rotation found and closed: F0076 moved rigidly (extra material, no error). yang-rs trigger T9 holds an intersection curve's interior to its faces' domains (N107 OPEN: a certificate until F5a) | corpus 360C/0W/9E/5EE/0T held, every result line identical but F0064's error text | 64 / 132 | rotation: 68 of 1,440 rotated runs of CORRECT cases do not reproduce the unrotated result (62 loud, 6 a different body, face or vertex count); F0076 now reproduces in 4 of 4 | — | `fe13dfaf` |
| 2026-11-15 | T9 refused a correct build — a mounting hole beside a board's rounded corner (CI red on `fe13dfaf`, test-harness `board_shape_kv2`). The certificate now reads a face's side of a crease from its mesh triangles, not its vertices alone (N107 corrected, still OPEN) | corpus 360C/0W/9E/5EE/0T held, `results.json` byte-identical | 64 / 132 | rotation: all 374 sweep verdict files identical to 2026-11-14 (68 of 1,440 do not reproduce: 62 loud, 6 quiet) | — | (this commit) |
| 2026-11-15 | the quiet rotation mismatches read, no kernel change: R0057 moved is the same solid; F0094 moved is two bodies for want of a §4.5.5 overlay on a crossing disc pair (N108 ledgered, OPEN, roadmap F6; matrix 4.5.5-07 → PARTIAL) | corpus 360C/0W/9E/5EE/0T held | 65 / 133 | rotation: the sweep probe now reads where the moved body is (`geo`); the six quiet mismatches are all the unmoved solid in place, grouped differently | — | (this commit) |
| 2026-11-16 | owner decision: the core converts in place, in roadmap order (F5a → F2 → I3b → …). The combined core trial `specs/yang_paper_path.md` §6 proposed is not cheap (the I3b and N85 trials were never committed) and each recorded trial loss names a missing earlier milestone, not another core change | not re-run (no kernel change) | 65 / 133 | — | — | (this commit) |
| 2026-11-16 | step 1, F5a increments 1–2: the parameter-domain surface interface (`param_surface`), `stage4_dt` re-sited onto it | corpus 360C/0W/9E/5EE/0T, geometry hash identical on 374 | 65 / 133 | — | — | (this commit) |
| 2026-11-17 | step 1, F5a increment 3: parameter coordinates carried per vertex per face (N109 ledgered: from the closed-form inverse) | corpus 360C/0W/9E/5EE/0T, geometry hash identical on 374 | 66 / 133 | (u, v) carried, unread | — | (this commit) |
| 2026-11-17 | step 1, F5a increment 4: `Surface::` match inventory; 47 type tests converted to interface queries; 22 type-narrowed rules named against their milestones | corpus 360C/0W/9E/5EE/0T, geometry hash identical on 374 | 66 / 133 | — | — | (this commit) |
| 2026-11-17 | matrix re-audit at `244bb484`: 27 rows re-graded after review, none to FAITHFUL; the NURBS rows N/A → MISSING/PARTIAL/DEVIATES under the reopened D14 | not re-run (no kernel change) | 66 / 157 | — | — | (this commit) |
| 2026-11-17 | ledger catch-up: N110–N118, nine live mechanisms with no entry (found by the re-audit, each read in the code); N100 item 6 measured on the corpus, item 10 added | not re-run (print-only probes) | 75 / 157 | — | — | (this commit) |
| 2026-11-17 | ledger catch-up: N119–N121 (I6.6 pleat cancellation, KV10/KV15 post-Stage-2 near-welds, PR-KV9 junction-twin collapse); N113 (rehome enumerates surface types), N116 (circle arms), N117 (rim snap), N25 amended; the second Gemini pass's eight leads each read in the code | not re-run (diagnostic print gating only) | 78 / 157 | — | — | (this commit) |
| 2026-11-18 | step 2, F2 item 2 increments 0–2: the §4.4.1 patch chart on the face's parameter domain (`stage4_patch_chart`), taken by the update for sphere and torus patches and cone caps (N122 ledgered) | corpus 360C/0W/9E/5EE/0T held, no category move | 79 / 157 | — | — | 150fc2f2, 1906b5e8 |
| 2026-11-20 | step 2, F2 item 2 increment 3: one chart for the update — plane, cylinder and cone patches rebuild on the parameter domain too | corpus 360C/0W/9E/5EE/0T held, no category move, every oracle detail identical; geometry hash identical on 364 of 374 | 79 / 157 | — | — | (this commit) |
| 2026-11-20 | step 2, F2 item 2: the chain decimation's whole-patch fallback on the same chart; its sphere-only skip retired | corpus 360C/0W/9E/5EE/0T held, no category move, every oracle detail identical | 79 / 157 | — | — | (this commit) |
| 2026-11-21 | step 2, F2 item 3: run absorption, group absorption and corner re-homing retired (N113 RESOLVED); the Stage-5 corner merge measured and kept (P0027 under one rigid motion needs it, pinned) | corpus 360C/0W/9E/5EE/0T held, hash file identical on all 374; seed 6 189C/0W/9E/2T | 78 / 157 | seed 6 ERROR 4.5 % | seed 6: 2 T | (this commit) |
| 2026-11-22 | step 2, F2 item 3: T3c reads a loop that folds back over itself along one curve (the shape the Stage-5 corner merge hides); the merge measured again and kept — refinement does not remove the fold | corpus 360C/0W/9E/5EE/0T held; the rotation sweep line for line identical, hash included; seed 6 189C/0W/9E/2T, every verdict as on 2026-11-21 | 78 / 157 | seed 6 ERROR 4.5 % | seed 6: 2 T | (this commit) |
| 2026-11-22 | step 2, F2 item 3: the corner merge's on-curve arm retired (87 of its 113 sites under rotation: curve vertices §4.5.3 left in place and recorded, in natural runs the loop discards; no body moves); the crease arm stays | corpus 360C/0W/9E/5EE/0T held (F0064's message counts 20 unresolved sites for 14); the rotation sweep line for line identical, hash included; seed 6 189C/0W/9E/2T, every verdict as before | 78 / 157 | seed 6 ERROR 4.5 % | seed 6: 2 T | c1e01769 |
| 2026-11-22 | step 2, F2 item 3: the Stage-5 corner merge retired — the §4.4.1 update reads a boundary chain the relocation put out of order and splits the edge that contains the relocated point (Fig. 11(a)); the pass, its selector and the construct/merge alternation are deleted | corpus 360C/0W/9E/5EE/0T held (F0064's message counts 18 unresolved sites for 20: the update rebuilds five plane patches it refused); the rotation sweep differs in 6 of 1,870 lines (hash and late digits of the render-mesh volume; verdicts as before): five natural runs the loop refined are adopted as built; seed 6 189C/0W/9E/2T, every verdict as before | 78 / 157 | seed 6 ERROR 4.5 % | seed 6: 2 T | 2888a53b |
| 2026-11-24 | step 2, F2 item 3: `repair_fan_cluster` retired — the §4.4.1 update charts a folded patch and, where the d(T) budget refuses the whole patch, replaces the lapping triangles alone by the CDT of their own boundary; the pass and its seam-run canonicalization are deleted | corpus 360C/0W/9E/5EE/0T held, `results.json` byte-identical; the rotation sweep line for line identical, hash included (1,870 builds); seed 6 189C/0W/9E/2T, every verdict as before | 78 / 157 | seed 6 ERROR 4.5 % | seed 6: 2 T | (this commit) |
| 2026-11-26 | step 2, F2 Fig. 11(b): the merge classes sorted by paper statement (print-only census) — §4.3.3 in five merges of six; F0060's CORRECT read: it rests on two vertices an ulp apart at the ends of its pinch lines, and the oracle pins that two shells sharing an edge fail. Gate 3.7's "tangency along a curve" cell needs the owner's ruling before the merge is wired | corpus 360C/0W/9E/5EE/0T held, `results.json` byte-identical; the rotation sweep line for line identical | 78 / 157 | — | — | (this commit) |
| 2026-11-26 | gate 3.7, tangency along a curve — RULED by the owner: a line pinch is one copy of the line per sheet, each sheet a closed shell. The harness reads a mesh edge used four times as two sheets only where the B-Rep holds two edges there (`oracle::line_pinch_sheets`); unbacked, it still fails | corpus 360C/0W/9E/5EE/0T, `results.json` byte-identical; rotation sweep line for line identical; always-on harness 683 passed; F0060 with its pinch-line ends merged reads CORRECT (was WRONG by the oracle alone) | 78 / 157 | one contact class has a stated answer | — | (this commit) |
| 2026-11-26 | step 2, F2 Fig. 11(b) increment 2a: the ordered same-point scan (N55) deleted, the classes merged in its place all at once; the sub-τ collapse re-censused (its Stage-4 site takes nothing on corpus or sweep) | corpus 360C/0W/9E/5EE/0T held (`results.json`: one detail string); rotation sweep 1,379 OK / 106 ERR (F0059 m2 converts; 39 lines differ in mesh hash only); seed 6 189C/9E/2T unchanged; rewrite tier and always-on harness (683 passed) green | 78 / 157 | F0060 CORRECT with each pinch-line end one point per sheet; one new customer named for the contact matrix: two crossing-point vertices at a tangent crossing of equal cylinders (F0059 m3, loud) | — | (this commit) |
| 2026-11-26 | gate 3.7: the degenerate-contact matrix built and measured (`assay_contact_matrix`; 74 admitted cells as 85 configurations, each verified without the kernel; test-harness only, no kernel change) | 0 WRONG over 255 boolean runs | 78 / 157 | 19 of 74 admitted cells met; 55 with a finding (138 runs: 95 ERROR, 21 NotSupported, 13 TIMEOUT, 9 blocked); no failing run names its contact class | 13 TIMEOUT, all on a torus | (this commit) |
| 2026-11-28 | step 2, F2 sub-step split: the §4.5.3 sweep walks each intersection curve as a chain of mesh edges instead of every patch's boundary loop, and takes the paper's angle test at every conic site | corpus 360C/0W/9E/5EE/0T held (`results.json`: three detail strings); rotation sweep 1,383 OK / 102 ERR (was 1,379 / 106; C0058 once and P0020 three times convert, none worse); seed 6 189C/9E/2T unchanged; yang-rs 1,544 passed; rewrite tier and always-on harness (689 passed) green | 78 / 157 | a patch folded by a reversal no longer stops the correction that unfolds it; 812 corpus removals are made by the paper's test for 50 | — | (this commit) |
| 2026-11-28 | step 2, F2 sub-step split: the same-point classes merged right after the relocation, ahead of the §4.5.3 sweep (§4.3.3's removal in the paper's place) | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,383 OK / 102 ERR, no line changes status; seed 6 189C/9E/2T unchanged; yang-rs 1,545 passed; rewrite tier and always-on harness (689 passed) green | 78 / 157 | P0053 holds where the same merge failed it on the patch-loop walk; the junction-twin collapse and the moved × minted weld keep named customers | — | (this commit) |
| 2026-11-28 | step 2, F2 sub-step split: the junction-twin collapse retired (N121 RESOLVED) — it was collapsing point-pinch copies the Stage-4 entry split had just made; that call now separates line pinches only | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,383 OK / 103 ERR / 10 DIFF; yang-rs 1,546 passed; seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 / 157 | F0060 under one rotation turns from a quiet three bodies for four into a loud ERROR (a line pinch moved rigidly, gate 3.7); the moved × minted weld keeps C0058's tangent points as its customer | — | f08cc473 |
| 2026-11-28 | step 2, F2 sub-step split: the same-point classes read the intersection loop (§4.3.3's "another point on the same loop"); the weld ahead of the §4.5.3 sweep retired | corpus 360C/0W/9E/5EE/0T held (one detail string); rotation sweep 1,386 OK / 102 ERR / 8 DIFF; yang-rs 1,550 passed; seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 / 157 | rotation sweep +3 OK: F0059 under one rotation ERROR → OK (two crossing-point vertices no mesh edge joins), F0055 under two a quiet mismatch → OK; of 1,440 rotated runs of the CORRECT cases 57 do not reproduce (54 loud, 3 quiet) | the reading of "loop" and the sheet a point landing on a line pinch joins were signed by the owner 2026-11-28 (N55) | 6f433a0b |
| 2026-11-28 | step 2, F2 sub-step split: the §4.5.3 sweep walks each chain of intersection edges the way its curve's tangent `n_A × n_B` points, not from its lowest-numbered vertex | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status; yang-rs 1,554 passed; seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 77 / 157 | the points a correction removes no longer follow the vertex numbering; no case moves under this direction or its opposite | the reading of `:736-742` as the walk's direction was signed by the owner 2026-11-28 (N29) | f7b7a512 |
| 2026-11-28 | step 2, F2 sub-step split: the coincident relocated-vertex weld retired (N47 RESOLVED) — its one remaining call changed no measured result | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,386 OK / 102 ERR / 8 DIFF, every line identical; yang-rs 1,554 passed; seed 6 189C / 9E / 2T, no document moving; rewrite tier and always-on harness (689 passed) green | 76 / 157 | one pass fewer between the sweep and the update; points 1e-9 to 1e-7 apart on one chain are removed by the Stage-5 sub-resolution collapse alone (N56) | that removal runs after the update, not during optimization (N81) | (this commit) |
| 2026-11-28 | step 2, F2 sub-step split: the beyond-corner trim retired (N112 RESOLVED) — 427 of its 454 corpus collapses took points of the intersection inside their faces, and its verdict read the boolean operation | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status; yang-rs 1,544 passed (10 tests deleted with the function); seed 6 189C / 9E / 2T, no document moving; rewrite tier green; always-on harness green (689 passed) | 75 / 157 | nothing runs between the same-point merge and the §4.5.3 sweep; a step that leaves its face is a reversed point of the sweep or a failure the §4.5.2 loop refines | the fold rebuild inside the update has no customer on the corpus or the sweep | (this commit) |
| 2026-11-29 | step 2, F2 sub-step split: the removal at the model tolerance (N56) is made in Stage 4, right after the same-point merge and ahead of the §4.5.3 sweep and the update — the paper's place (`:535-536`) — for every build that enters Stage 4 | corpus 360C/0W/9E/5EE/0T held (`results.json` byte-identical); rotation sweep 1,386 OK / 102 ERR / 8 DIFF, no line changes status; yang-rs 1,548 passed (4 new); seed 6 189C / 9E / 2T, no document moving; rewrite tier green; always-on harness green (689 passed) | 75 / 157 | between the relocation and the §4.5.3 sweep run §4.3.3's two removals and nothing else | the band `TAU_MODEL·(1+scale)` is unsigned; a build with no curved intersection has no optimization and keeps the removal at the Stage-5 driver | (this commit) |
| 2026-11-29 | step 2, F2 sub-step split, measured, no kernel change: the removal at the model tolerance switched off in one binary | with it off: corpus 356C/1W/12E/5EE/0T (P0007 WRONG; P0005, R0019, R0085 loud), rotation sweep 1,377 OK / 111 ERR / 8 DIFF, yang-rs 1,548 passed either way | 75 / 157 | the band has corpus customers; the paper's one distance tolerance is d_p = 1e-7 (`:743-745`) | the owner's signature on reading §4.3.3's "too close" as closer than d_p (N56) | (this commit) |
| 2026-11-29 | step 2, F2 repair retirement: the part rebuild of a d(T)-refused folded patch (`rebuild_patch_folds`) is deleted | corpus 360C/0W/9E/5EE/0T byte-identical; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, all 1,870 lines identical; seed 6 189C/9E/2T; yang-rs 1,541 passed | 75 / 157 | it rebuilt nothing on the three nets since the beyond-corner trim went (N112) | the construct seam passes and the sub-τ collapse are the repairs left in F2's list | (this commit) |
| 2026-11-29 | step 2, F2 repair retirement: the construct pass read by action; its conic reorder is deleted | corpus 360C/0W/9E/5EE/0T byte-identical; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, all 1,870 lines identical; seed 6 189C/9E/2T; yang-rs 1,536 passed; rewrite tier green; always-on harness 689 passed | 75 / 157 | the reorder applied to no seam on the three nets and no open conic chain reached the pass out of order; the line collapse has a rotation-only customer (R0085 motion 0) and goes with F6; the §4.3.4 refinement changes no status on corpus or sweep | the refinement moves into Stage 4 ahead of the update (N81) | (this commit) |
| 2026-11-29 | step 2, F2 sub-step split: the §4.3.4 refinement built at its paper site as a split of the mesh edges ahead of the update (`refine_intersection_curves`), measured, not wired; the CDT wrappers' duplicate check made linear | corpus 360C/0W/9E/5EE/0T byte-identical; rotation sweep 1,386 OK / 102 ERR / 8 DIFF, all 1,870 lines identical; seed 6 189C/9E/2T; yang-rs 1,542 passed (6 new); rewrite tier green; always-on harness 689 passed | 75 / 157 | made in Stage 4 it leaves the construct pass no conic to refine and holds every corpus category; it costs one sweep line (C0056 motion 0, unread), five tests and 9,864 s of debug test time for 251 s, the patch CDT being quadratic in the points of a refined circle | the patch CDT's point insertion (bulk load, its own gates), then the wiring | (this commit) |
| 2026-11-30 | step 2, F2 sub-step split: the §4.3.4 refinement is made in Stage 4 ahead of the §4.4.1 update, on every mesh edge of a circle or an ellipse, with no limit on the points of an edge; ahead of it the kernel crates are optimized in debug builds and the patch chart's seam search tries the shortest candidate first | corpus 360C/0W/9E/5EE/0T (60 detail strings differ); rotation sweep 1,385 OK / 103 ERR / 8 DIFF (C0056 motion 0 lost); seed 6 189C/9E/2T, no document moving; yang-rs 1,543 passed; rewrite tier green (3,599 passed, 1,233 s for 413 s); always-on harness 689 passed, one STEP fixture regenerated | 75 / 157 | the construct pass has no conic left to refine; the 4,096 limit was binding (13,226 points on one corpus edge); 33,569 corpus edges on parabolas, hyperbolas and degree-4 curves are not refined; C0056 motion 0 stops in the render tessellation of a hole tangent to its face's outer loop (gate 3.7, F6) | delete the construct pass's refinement; then the F2 checklist: `update_patch` refusal classes, fan-local charts, the Stage-5 seam merge's site | (this commit) |
| 2026-11-30 | step 2, F2 repair retirement: the construct pass's §4.3.4 refinement is deleted (its 4,096 limit, its splice and `refine_conic_chain`'s insert budget with it) | corpus 360C/0W/9E/5EE/0T byte-identical; rotation sweep 1,385 OK / 103 ERR / 8 DIFF, all 1,870 lines identical; seed 6 189C/9E/2T; yang-rs 1,541 passed (two tests of the deleted splice go); rewrite tier green; always-on harness 689 passed | 75 / 156 | Stage 4 is the one site of the refinement; matrix `4.3-25` PARTIAL → FAITHFUL; CI's `test` job takes 76 minutes with the refinement wired (limit 120) | the F2 checklist: `update_patch` refusal classes, fan-local charts, the Stage-5 seam merge's site; the patch CDT's quadratic costs before CI's margin shrinks further | (this commit) |
| 2026-12-01 | step 2, the refinement's cost: CI red on the smoke gate (P0061 9.6 s → 222.8 s release), five pins out; the patch CDT adds each boundary constraint as its second end goes in | corpus 360C/0W/9E/5EE/0T byte-identical; rotation sweep 1,385 OK / 103 ERR / 8 DIFF, all 1,870 lines identical; seed 6 189C/9E/2T; yang-rs 1,541 passed; rewrite tier green (3,599 passed, 1,244 s); always-on harness 689 passed | 75 / 156 | the time was two long edges a patch forced through a finished triangulation (7 s each inside the CDT library); P0061 63 s, P0062 35 s; dense rows are still slow to insert (P0028/29/31, the debug suites; CI `test` 87 of 120 min); per-case times must be read after any change that adds points | F0072's customer: the Fig. 11(a) chain reading for a junction relocated past two chain vertices; then the F2 checklist | (this commit) |
| 2026-12-01 | step 2, F2 refusal classes: the Fig. 11(a) chain reading takes a point relocated past two or more chain vertices | corpus 360C/0W/9E/5EE/0T (F0072's detail differs); rotation sweep 1,385 OK / 103 ERR / 8 DIFF, four F0072 lines differ in hash; seed 6 189C/9E/2T; yang-rs 1,544 passed (3 new); WASM rebuilt; rewrite tier green (3,602 passed); always-on harness 689 passed | 75 / 156 | F0072's natural run is adopted again; the reading has one customer on the three nets; the split of the stretched edge is a reading, unsigned | the owner's word on that reading; then the F2 checklist: P0040's self-touching split cycle, fan-local charts, the Stage-5 seam merge's site | 17797d1b |
| 2026-12-01 | step 2, F2 refusal classes: a patch of several input faces on one surface is updated one face at a time | corpus 360C/0W/9E/5EE/0T (R0086's detail differs); rotation sweep 1,385 OK / 103 ERR / 8 DIFF, R0079 and R0086 lines differ in hash; seed 6 189C/9E/2T, no document moving; yang-rs 1,545 passed (1 new); WASM rebuilt; rewrite tier green (3,603 passed); always-on harness 689 passed | 75 / 156 | the mixed-attribution refusal class is gone (20 of 22 rebuilt; 2 coaxial-cylinder merges refused on the d(T) budget, N106) | the F2 checklist: CDT duplicate vertices (F0055, C0056, P0040 — the self-touching split cycle), fan-local charts, the Stage-5 seam merge's site | (this commit) |
| 2026-12-03 | step 2, F2 refusal classes: a cycle that passes one chart point more than once is built as one point of the CDT's input, and not wired | production unchanged — corpus 360C/0W/9E/5EE/0T, `results.json` and update census identical; yang-rs 1,549 passed (4 new); WASM rebuilt; rewrite tier green (3,607 passed) | 75 / 156 | wired, the five `DuplicateVertex` refusals go (P0040 CORRECT) and C0056 and F0055 stop loudly on what the rebuilt patch uncovers | F0055: the path after an applied update where the intersection circle touches an operand edge; C0056: a d_ε-sampled rim crossed by the refined circle tangent to it; then the wire-up | (this commit) |
| 2026-12-03 | step 2, measured, no kernel change: the §4.3.4 refinement setting Stage 4's topology flag, switched in one binary | with it corpus 359C/0W/10E/5EE/0T (F0055 → ERROR at render tessellation); rotation sweep 1,385 OK / 103 ERR / 8 DIFF, no moved build changing outcome | 75 / 156 | a build whose update applies nothing is emitted from the boundary read before the refinement; F0055 is CORRECT by it | the owner's word on two corpus dips: this fix (F0055) and the wire-up of §8.28 (C0056) | (this commit) |
| 2026-12-05 | step 2, F2 patch chart: a torus with holes in it charts as its whole parameter domain, cut along one circle of each family | corpus 360C/0W/9E/5EE/0T, `results.json` identical; update census identical but C0065's line; rotation sweep 1,870 of 1,870 lines identical; WASM rebuilt; rewrite tier green | 75 / 156 | no patch update on the corpus is refused by its chart; C0065's torus patch now meets the d(T) budget (N106) | the conic merge's vertex-index rule for a closed circle with no operand vertex; the fan-local charts | (this commit) |
| 2026-12-05 | step 2, F2 conic merge: a closed circle with no operand vertex is cut from its first point by position (no vertex-index rule left); sphere and torus patch render meshes carry only vertices a triangle uses | corpus 360C/0W/9E/5EE/0T, no category move (17 detail strings); rotation sweep 1,386 OK / 104 ERR / 6 DIFF from 1,385 / 103 / 8; yang-rs 1,552 and kernel-v2 914 passed; WASM rebuilt; rewrite tier green | 75 / 156 | the interference query's containment check had been reading orphan Steiner vertices of a sphere patch (up to 39 µm outside it with a tilted pole frame); two quiet rotation mismatches gone (R0057 → OK, F0094 → named stop) | what the Stage-1 junction mints (N82) and the cylinder patch merge (N111) still buy, each switched off | (this commit) |
| 2026-12-05 | step 2, F2 patch merge: the cylinder arm of the same-surface patch merge is deleted (N111 RESOLVED); the plane arm stays as N123; the Stage-1 junction mints (N82) measured, none removed | corpus 360C/0W/9E/5EE/0T, no category move (2 detail strings); rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 1,861 of 1,870 lines identical; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green | 75 / 156 | two stacked cylinders now keep the rim circle between them (pinned); without the plane arm 13 moved builds are lost, one quietly (R0023 motion 2); each mint has one corpus customer, and two of the three also change moved builds quietly | what P0029's Stage 4 lacks without P3a; fan-local charts; how often the Stage-0 relocation (N86) acts | (this commit) |
| 2026-12-05 | step 2, F2 patch chart: the decimation's fans and the update's chain-fold fan are rebuilt on the domain chart (`rebuild_fan_domain`); the fan-local chart is test-only; the Stage-0 relocation ladder (N86) measured, nothing removed | corpus 360C/0W/9E/5EE/0T, `results.json` identical; rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 26 lines differ in mesh hash only; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green | 75 / 156 | 12 corpus fans have no area in their chart (every polygon point collinear) and the older chart built them by rounding — refused now, taken by the whole-patch rebuild; the Stage-0 ladder acts in 24 of the 81 cases that reach an overlay pair, 14 of them by re-triangulating only | what P0029's Stage 4 lacks without P3a; the construct pass's chart (with F6); triangulating Stage-0 overlay regions after their points are placed | (this commit) |
| 2026-12-05 | step 2, F2 mints: `P0029` without the P3a junction mint read — T6's capture test took one-rings across face borders; it now reads each triangle's one-ring in its own face mesh (`RingCapture`, shared with the §4.3.3 small-loop detector). P3a measured again under it, not removed | corpus 360C/0W/9E/5EE/0T, no category move (2 detail strings); rotation sweep 1,386 OK / 104 ERR / 6 DIFF, 19 lines differ in hash or mesh volume only; yang-rs 1,555 passed; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green | 75 / 156 | a join on a neighbouring face had been hiding a missed intersection of two faces: with the mint off `P0029` is now CORRECT with all four moved builds; the mint's remaining customers are F0057 ×4, C0058 motion 0, F0084 motion 0 (loud) and R0009 ×4 (quiet); the reading newly fires on P0027, R0019 and R0032, all adopted; R0025 costs 5.25 → 13.47 s CPU | triangulating Stage-0 overlay regions after their points are placed (N86, first group); the construct pass's chart (with F6) | (this commit) |
| 2026-12-05 | step 2, F2 Stage-0 overlay regions: a region a placed vertex folded is rebuilt by the §4.4.1 update (`rebuild_patch_domain` on the pair's plane) before the relocation ladder (N86, first group); nothing deleted | corpus 360C/0W/9E/5EE/0T, no category move (4 detail strings); rotation sweep 1,386 OK / 104 ERR / 6 DIFF, no status move, 41 lines differ; yang-rs 1,560 passed; always-on harness 106 binaries green; WASM rebuilt; rewrite tier green | 75 / 156 | 134 regions rebuilt in 20 cases; ladder flips 272 → 79, re-fans 98 → 14, region re-triangulations 176 → 23; the ladder is idle in all 14 cases where it only re-triangulated; 140 regions refused, all in the 10 cases where the placed boundary crosses itself | the conic-seam re-site (owner's reading of §4.4.2 asked); the n-ary overlay's fold gate; the ladder's remaining arms go with F6 | (this commit) |
| 2026-12-10 | step 2, F1 complete: classify after the update wired (`CLASSIFY_AFTER_UPDATE` = `true`; N80 RESOLVED, matrix 4.4-17 FAITHFUL) | corpus **359C/0W/10E/5EE/0T** — F0055 loud, the dip the owner took with the flip; rotation sweep 1,385 OK / 102 ERR / 9 DIFF (was 1,386 / 104 / 6; C0043 m0 loud → F3, F0060 m2 3 bodies for 4 at equal volume → N74); always-on harness 689 / 0; rewrite tier green | 74 / 155 | — | F0055 (gate 3.7) | (this commit) |
| 2026-12-10 | step 2, F3 L2: Stage 4's relocation stops collect every failing vertex (N84 progress) | corpus **359C/0W/10E/5EE/0T**, identical case by case; rotation sweep identical; always-on harness 689 / 0; rewrite tier pass |
| 2026-12-22 | step 2, F3: the §4.5.2 loop's ceiling 16 → 64 (N67); C0117 and the 1e-5 coaxial wall read as Case V, not Case IV (N68) | corpus **360C/0W/9E/5EE/0T** — F0064 CORRECT at ×64, nothing else moved; rotation sweep 1,392 OK / 98 ERR / 6 DIFF (C0117 ×4 and F0064's reference convert; R0025's four moved builds cost 2,600 s of CPU at either ceiling); always-on harness 689 / 0; rewrite tier pass |
| 2026-12-22 | step 2, F3 L2b: the pre-scan exactness freeze and the on-crease test read a cone's distance, not its radial residual (N124) | corpus **360C/0W/9E/5EE/0T**, identical case by case; rotation sweep 1,393 OK / 97 ERR / 6 DIFF (R0081 motion 1 converts, nothing else moves); always-on harness 689 / 0; rewrite tier pass |
| 2026-12-30 | step 2, F3 N90: §4.5.1's truncation at C_b, continuation on S1 and q1/q2 wired, seated by a window re-mesh on a copy (matrix `4.5.1-04` – `-08` no longer MISSING) | corpus **360C/0W/9E/5EE/0T**, `results.json` identical but P0046's detail; rotation sweep 1,389 OK / 97 ERR / 6 DIFF, no status move (12 lines differ in hash); rewrite tier pass; always-on harness 689 / 0 | 75 / 155 (MISSING 14 → 9) | — | — | (this commit) |
| 2026-12-30 | step 2, F3 N90: the seating reads its window from the mesh — a crossing takes the crease vertex it lands on, a strip pinched at a crease vertex is closed through it, the neighbour's window grows along the arc, and the continued point must lie in one of the neighbour's triangles | corpus **360C/0W/9E/5EE/0T**, `results.json` byte-identical; rotation sweep 1,389 OK / 97 ERR / 6 DIFF, all 1,865 lines identical; yang-rs 1,158 passed; rewrite tier pass; always-on harness 689 / 0 | 75 / 155 | 10 of the corpus's 14 planned regions seat (was 6); over the sweep's builds 51 seat (was 32) | the 4 that decline hold a continued point outside the neighbour's triangles (P0045 ×2, R0032 ×2) | (this commit) |
| 2026-12-30 | step 1 in parallel, gate 3.3 (kernel-v2, no Yang mechanism): holed polygon profiles revolve; an arc profile with no chord polygon stages from its exact loop; revolving a profile with arc edges is now a typed `NotSupported` | kernel-v2 92 test binaries green (38 new tests: 18 holed revolve against Pappus, 20 chord-less arc profiles); rewrite tier pass; always-on harness 692 / 0 (three stale gear-extrude quarantines lifted); gui-relay tier 69 / 0 | 75 / 155 | gate 3.3 at 2 of 3 | the spline form waits for F5b's B-spline surface; `waffle_types::ArcSegment` carries no sweep sense, so an arc of a half turn or more needs a loop vertex inside it | 4020fd2d, 16d5732d |
| 2026-12-30 | step 2, F3 N90: one planner for §4.5.1's first strategy — the recorded failures and the points that left their face are planned by the same region planner on every surface pair; the cone + plane arm, the torus arm and its boundary-vertex solve are deleted (matrix `4.5.1-09` FAITHFUL) | corpus **360C/0W/9E/5EE/0T**, `results.json` byte-identical; rotation sweep's 1,865 lines identical; rewrite tier and always-on harness pass | 75 / 154 | unchanged | none | dbc7a58e |
| 2026-12-30 | step 1 in parallel, gate 1.4: the OCCT parity oracle built (`sidecars/occt`, `assay_occt_parity`; every boolean of a CORRECT case exported as STEP and run through OpenCASCADE as a black box, compared on bodies, volume, area and the per-type surface census) | 2,000 boolean steps over the corpus (971), seed 6 (894) and the pair matrix (135): **1,721 AGREE, 245 DISAGREE, 12 OCCT_FAILED, 22 EXPORT_MISMATCH, 0 KERNEL_ERROR**. 237 of the DISAGREE rows carry a sampled intersection curve and differ by 1e-6 to 1e-3 relative, which the 1e-6 band cannot decide; 8 differ in body count or surface census. One is read as a kernel WRONG: the pair matrix's cylinder × cone cut, seed 1, returns one body for two (a sliver the volume band cannot see) | unchanged | gate 1.4 measured for the first time: 279 rows to adjudicate | the WRONG preempts (§4.3.3's "only one point left", ledger N91); the adjudication of the other 278 rows is open; the second gate seed is not run | f5d24adc |
| 2026-12-30 | a WRONG ahead of F4 (found by gate 1.4's oracle): §4.3.3's "only one point left" — a curve the removals reduce to one point is followed from it inside its two faces; a way that reaches a curve the mesh holds makes it redundant, an arc longer than d_p is a loop the meshes lack and a recorded failure for §4.5.2 (`stage4_correct::loop_seed`, ledger N91, matrix `4.3-18`) | `pm_06` seed 1: cut two bodies, union with the sliver's faces (both were silently wrong); corpus **360C/0W/9E/5EE/0T**, `results.json` byte-identical (7 reduced curves in 4 cases, one loop, at a rung that already fails); rotation sweep's 1,865 lines identical; seed 6 189C/9E/2T case for case; rewrite tier and always-on harness pass | 75 / 154 | pair matrix 134 / 135 CORRECT, 0 WRONG, 1 ERROR: `pm_06` intersect s1 builds the lens face and kernel-v2's render tessellation refuses its eight-point degree-4 edge — named dip → F6, one edge per curve (§4.3.4 applied was measured not to clear it). Contact matrix re-run for the first time since 2026-11-26: 117 CORRECT, 0 WRONG, 19 of 74 cells; four runs gained and four lost against that report, the losses not this change's (no reduced curve in them) | none | 298fb8f9 |
| 2026-12-30 | a second WRONG found by gate 1.4's oracle (kernel-v2, no Yang mechanism): a void shell filed under a body that does not contain it. `shell_body_clusters` read containment from conservative boxes, and a shell with no cheap box (a hyperbola or surface-pair edge) counted as containing everything, so the first lump took every void. Containment is now the winding number of the lump's render mesh at the void's B-Rep vertices; a box only rules a lump out; votes that disagree are `InvalidBooleanOutput` (`specs/kv2_multishell_boolean_operands.md` Amendment 4) | corpus **360C/0W/9E/5EE/0T**, `results.json` byte-identical; seed 6's `X00000006-00121` under the oracle: steps 9, 10, 15, 16 DISAGREE → AGREE, its other 13 rows unchanged; rewrite tier and always-on harness pass | unchanged | gate 1.4: 4 of the 7 KERNEL_WRONG rows answered | none | fc470ccf |
| 2026-12-30 | step 2, F3 N90: §4.5.1's strategies are chosen region by region — a region the planner or the mesh declines is recorded for §4.5.2 on its own, and the regions the first strategy answers are not refined on its account (matrix `4.5.1-01` PARTIAL → FAITHFUL) | corpus **360C/0W/9E/5EE/0T**, `results.json` byte-identical; rotation sweep's 1,865 lines identical; P0015's natural build records 4 failures for 8 | 75 / 153 | unchanged | none | 297bbda0 |
| 2026-12-30 | step 3, F5b item 3 (Stage 1 as §4.1): the paper's sub-patch test and uniform level built in `param_surface` (`quad_bound`, `uniform_subdivision_level`; Fig. 3, Fig. 4, Theorems A.1 and A.2), unwired; the conversion's order, the consumers of today's mesh structure and ten places the paper leaves to a reading in `specs/yang_f5b_stage1_one_cdt_per_face.md` (matrix `4.1-11`, `4.1-12`, `4.1-13`, `A-03` MISSING → PARTIAL) | production unchanged; yang-rs 1,185 passed (8 new); rewrite tier and always-on harness (723 passed) green | 75 / 153 | unchanged | none | a96ef564 |
| 2026-12-30 | gate 3.7, no kernel change: the contact matrix's four lost runs bisected, each to one commit, and named — a hole tangent to its face's outer loop (`5777b0b7`, F6 emission), a coincident band of two coaxial cylinders (`48734fd4`, the deleted cylinder arm of the patch merge; F6 Stage 0), an edge of one operand lying in a face of the other (`77d8b91b`, F1's flip, two runs; F0055's class) | not re-run | 75 / 153 | gate 3.7: 19 of 74 cells; no run unattributed | none | (this commit) |
| 2026-12-30 | step 1 in parallel, gate 1.4: the first run's 279 rows adjudicated (`docs/occt_parity_adjudication.md`; table `crates/test-harness/corpora/occt_parity_adjudications.json`, counted by the run and the scoreboard). An entry records both operands and both results in absolute terms; it is stale when any is no longer that shape to 1e-6, and when nothing in it measures the kernel's result. The figure held against the target is `outstanding` = not adjudicated + KERNEL_WRONG + EXPORT. The harness reads a sampled curve as the curve it samples (`AGREE_REFINED`: a row's band is its own measured sampling error plus 1e-6; not for a row with a difference of shape as exported, nor for a chord beyond the measured regime, sagitta 0.0262 of the chord), tells a reader's seam split from a census difference by the file's own census, and replays named cases of a finished run on a later kernel (`rerun_cases`; a replay that failed, or of another document under the same id, replaces nothing) | the 2,000 steps judged again: 1,740 AGREE, 229 AGREE_REFINED, 31 that do not agree — 7 KERNEL_WRONG (the pair matrix's cylinder × cone seed 1 in all three ops, one sliver that only the area per surface type sees in the union and the intersection; `X00000006-00121` steps 9, 10, 15, 16, a void shell filed under a body that does not contain it), 11 OCCT_WRONG, 4 OCCT_INVALID_RESULT, 9 COMPARISON: 7 of 31 outstanding. With those 4 cases replayed on the kernel of main at 77af5858: **1,744 AGREE, 231 AGREE_REFINED, 24 that do not agree over 1,999 steps, 1 outstanding** — 6 of the 7 rows agree, the pm_06 intersection is a typed ERROR, not compared, and `C0118#0` is OPEN where it was entered OCCT_INVALID_RESULT: OCCT's checker rejects OCCT's result, and the kernel's is not the exact union either. `X00000006-00121#1` stays COMPARISON on a located difference, not on OCCT's tolerance bound: the whole 64.66 mm² (cone) and 8.57 mm² (cylinder) lies along one edge of OCCT's result that is 0.03 mm off both operands, where the kernel's edges are on them to 1e-8 mm. Every other row is the first run's (commit 4d3ecdb7), not replayed | unchanged | gate 1.4: 1 outstanding on one seed, of a run whose other 703 cases predate both fixes | the owner's ruling on `C0118` (two unfused bodies for operands that overlap by 1e-8 m, below `TAU_MODEL`); a full run at main's HEAD and the second gate seed; the two kernel-side changes that would retire the refined reading (`docs/occt_parity_adjudication.md` §5) | a22cda2f, e406a78a, ec111331, 6b55a127, 5d03702d, 9a030c6e, 2bdf0da6, a9662c25 |
| 2026-12-30 | step 3, F5b item 3, measured, no mesh change: the level and grid §4.1.1 would give every curved face of the corpus (`YANG_S1_LEVEL_CENSUS`, print-only; spec `yang_f5b_stage1_one_cdt_per_face.md` §5a) | production unchanged; 19,614 face rows: no face past three levels at the paper's d_ε; the grid holds 1.7 × today's curved triangles in total (per case median 6.2 ×) and is coarser than today's mesh on 4,826 rows — 775 of 1,690 whole-turn cylinders pass with four quarter-turn cells; yang-rs 1,186 passed; rewrite tier green | 75 / 153 | unchanged | none | (this commit) |
| 2026-12-30 | step 3, F5b item 1: `d_ε = 10⁻² · d` of the model's AABB, one bound per operand read by Stage 1 and every readback (N85 and N38 RESOLVED; matrix `4.1-18` FAITHFUL). With it, unwired: a face charted from its loops alone (`face_chart`), the base of §4.1.2's one triangulation per face | corpus **359C/0W/10E/5EE/0T** — `F0064` loud, a named dip against F3's §4.5.2 loop (owner's 2026-11-13 ruling; not yet read by the owner); rotation sweep 1,384 OK for 1,389, three builds lost loudly and one gained; seed 6 185C/12E/3T for 189C/9E/2T, 0 WRONG | 73 / 152 | one corpus case, three sweep builds and three seed-6 candidates fewer, each named (F3, F6, F5b item 3, kernel-v2 render tessellation) | seed 6 total CPU 5,991 s for 5,318 s; one candidate past the 600 s budget (529 s alone) | (this commit) |
| 2026-12-31 | step 3, F5b item 3 increment 2: a cylinder or cone chart face is meshed as the paper's grid and one constrained triangulation on its chart (`face_mesh`; N61 RESOLVED, N125 UNSIGNED readings); the seeded chart refinement, the universal cover, the ribbon and the cone development are deleted. With it, kernel-v2: the render sub-resolution rule is read at the body's scale as well as the face's (a silent wrong mesh found by seed 6) | corpus **359C/0W/10E/5EE/0T**, no case changes category; rotation sweep 1,383 OK for 1,384 (`P0007` motion 3 loud at the render refusal, on the old Stage 1 too); seed 6 190C/7E/3T for 185C/12E/3T, 0 WRONG | 74 / 152 | six seed-6 candidates gained, three on the deleted chart's own walls; one candidate and one sweep build lost loudly to the render refusal (kernel-v2 render tessellation) | seed 6 total CPU 6,354 s for 5,991 s on a shared machine; candidate 107 past the 600 s budget (140 s to its stop before) | (this commit) |
| 2026-12-31 | step 3, F5b item 3 increment 3, first pieces: a face's edge lists read as loops and seams, a loop of one closed edge given the direction its face needs, points a face holds as vertices of its one triangulation, a band cut at its own seam (`face_boundary_loops`, `orient_undirected_loops`, `FaceInside`; N125 items 7–8 UNSIGNED), reached by the faces the mesher already has. Before it, kernel-v2 (`a4e69fa9`): the render flip pass never mints a triangle under the f32 height floor at the body's scale. Measured, not wired: the whole band family through the mesher (spec §5c) | corpus **359C/0W/10E/5EE/0T**, `results.json` identical but one digit of `R0098`'s volume ratio (the flip rule); rotation sweep 1,383 OK / 99 ERR / 10 DIFF, four lines differ by mesh hash alone; seed 6 190C/7E/3T, every candidate the same; CI's always-on harness 755 passed, 0 failed | 74 / 152 | band family on the grid, scratch switch: 352C/0W/12E/5EE/5T — five of eight movers are Stage 3 typing an edge before its points converge (F4, new item), so the band family waits on it | — | (this commit) |
| 2026-12-31 | step 3, F4 item "an intersection edge is typed after its points converge" (§4.3 `:521-534`): Stage 3 optimizes an edge's points onto the two surfaces and takes the one closed-form curve that holds them within d_p (`stage3_ssi::type_after_convergence`); the Stage-4 line relocation reads its line the same way. Stage 3's membership bands, direction rule and two line-only position rules are deleted (N39, N45 RESOLVED; N7 amended; N11, N46 now name Stage-4 travel budgets only; three readings UNSIGNED, `specs/yang_f4_type_after_convergence.md` §6). Two yang-rs pins on `C0058`'s union volume now hold the exact figure 2.12879, not the corpus meta's 2.08193 | corpus **359C/0W/10E/5EE/0T**, no mover (`F0059` and `P0026` differ in detail only); rotation sweep 1,383 OK / 99 ERR / 10 DIFF, no category mover — with Stage 3 converted alone it lost `C0043` motions 1–2 and `C0056` motion 3 at the Stage-4 line arm, which nothing else saw (pinned: `a_line_of_tangency_moved_rigidly_is_the_unmoved_body`); seed 6 190C/7E/3T, every candidate the same; CI's always-on harness 756 passed, 0 failed | 72 / 152 | band family on the grid over this typing, scratch: 355C/0W/11E/5EE/3T — five movers left (`C0056`, `C0063`, `R0019`, `R0003`, `P0026`; F5b spec §5c run 5) | — | (this commit) |
| 2026-12-31 | step 3, `C0056` moved rigidly (rotation sweep motions 0–2), three stops between the emitted B-Rep and its render: an open conic run of one whole turn — a circle pinched at one point — is restored as arcs (`stage5_seam_merge`; N81 item 5, matrix `4.4-23`); a circle's grid samples go into the conforming pool of a circle it touches (`kernel-v2` `other_circle_grid_samples`); a wall slit along a line of tangency sizes its first facet from the tangent sheet's measured step (`tangent_sheet_step`). Harness: a line pinch inside one shell is read as two sheets where the B-Rep has an edge for each, a face paired with itself by an edge that has it on both sides (`oracle::line_pinch_sheets`; UNSIGNED reading) | corpus **359C/0W/10E/5EE/0T**, no mover (`C0056` differs in detail); rotation sweep **1,386 OK / 95 ERR / 11 DIFF**, four movers, all gains (`C0056` motions 0–2 OK; `F0055` motion 3 builds, read DIFF against its ERROR reference); seed 6 190C / 7E / 3T, every candidate the same; rewrite tier passed; CI's always-on harness 759 passed, 0 failed | 72 / 152 | scratch, the line loop with a leaves-its-face test in place of its travel budget: corpus and sweep held, `C0056` on the grid builds | — | (this commit) |

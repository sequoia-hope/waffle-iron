# Waffle Iron — Guide for Antigravity / Gemini sessions

You are sharing this repo with Claude Code sessions, which carry long-lived
memory you cannot see. This file is the part of that memory you need. It is
short on purpose; the authority is elsewhere.

## 1. Read these first (they are NOT auto-loaded for you)

1. **`CLAUDE.md`** — the project's session guide. Despite the name, it applies
   to every agent. It is ~27 KB (over your 24 KB rule cap), so read it with
   your file reader at session start. Everything below assumes you have.
2. `AGENTS.md` (auto-loaded) — directory ownership and document precedence.
3. For any `yang-rs` / `kernel-v2` boolean change, additionally:
   - `docs/yang_faithfulness_roadmap.md` — the STANDING PRIORITY (from
     2026-10-27): milestones in the order F5a → F2 → F1's flip → F3 → F4 →
     F5b → F6 → F7; take the first unchecked item of the earliest open
     milestone (F5a: the parameter-domain substrate). Tail cases are customers of a
     milestone, never work items of their own.
   - `specs/yang_faithful_cleanup.md` — the substitution table and method
     the roadmap's milestones follow. Read it BEFORE touching yang-rs.
   - The rows of `docs/audits/yang_2025_audit.md` for the paper section you
     are changing.
   - The paper section itself: run `./scripts/extract-papers.sh`, then read
     `refs/text/yang2025_hybrid_boolean.txt` and cite line numbers.

Precedence when rules conflict: `governance/*` > `agents/*` > `AGENTS.md` >
`CLAUDE.md` > this file.

## 2. The one principle for kernel work

The user's ruling (governance A15.7): *"ad hoc patches will destroy a kernel
like this. the fixes must be principled. the principles are the paper."*

- **The paper is the spec.** A change to Yang pipeline code implements a
  mechanism Yang 2025 describes, at the section it describes it. Name the
  section (and `.txt` line range) in the code comment AND the commit message.
- **Do not add a new arm, band, ranking, clearance heuristic or tolerance** to
  make a case pass. The cleanup plan exists to RETIRE those. If a case fails
  because a paper mechanism is missing, build the mechanism (multi-commit is
  fine; see CLAUDE.md "Structural Fixes First") or record the gap and stop.
  A band is legitimate ONLY to turn a silent-wrong into a loud STOP.
- **A deviation found mid-investigation halts the cycle.** The deviation is the
  bug; record it in `docs/yang_deviations.md`, do not debug its downstream
  symptoms.
- **If you can't explain why it fails, don't change code to make it pass**
  (P9/P10). Write what you learned in `docs/yang_tail_triage.md` instead.
- **Never enumerate surface types / curve maps inside a general geometric rule**
  (e.g. "if plane-plane-torus then …"). The paper's rules are by incidence and
  by `surface_normal_at`, uniform over surface types.

- **A fallback is an arm.** When the paper's mechanism refuses a case, do not
  route the refusal to the old repair code moved into a new function — that
  is the substitute relocated, not retired (F2 Step 2, 2026-10-30: the
  §4.4.1(a) unzip's arms moved into `update_patches_ex`). Let the refusal
  reach the loud STOP (the §4.5.2 loop refines it), measure what breaks, and
  build the mechanism for that.
- **"No customer" is a claim about the checks run.** Before deleting a kernel
  mechanism, run the whole-corpus rigid-motion sweep with it and without it
  (`docs/TESTING.md` §"Running the rigid-motion sweep") and diff the lines,
  `hash=` included. The corpus and a prospector seed hold each case in one
  orientation: the Stage-5 corner merge (deleted 2026-11-22, its sites now
  read by the §4.4.1 update) changed no unmoved body and one rotated one
  (P0027, 2026-11-21, ledger N2). And the sweep compares FINAL
  bodies: a wrong intermediate body that a later operation happens to erase
  reads as identical (P0027 motion 1, 2026-11-22). Census the defect's own
  quantity on every emitted body as well. A sweep line also carries no
  failure set: a mechanism that only acts in runs the §4.5.2 loop discards
  moves no line, and the one place it shows is a failing case's message in
  `app/tests/cases/assay/results.json` (the corner merge's on-curve arm:
  F0064 counted 14 unresolved sites with it and 20 without, 2026-11-22).
  Diff that file's detail strings before writing "moves nothing".
- **Read a differing sweep line field by field.** "Differs in the hash
  alone" was written from a line count; five of the six lines also moved
  `mesh=` (2026-11-22). And a moved line can mean a natural run is now
  adopted where the §4.5.2 loop refined before: compare the `[s452] op=`
  markers (`YANG_452_PROBE=1`) of both trees on every differing case.
- **A census verdict names what the code saw, not why.** Split a count by
  its cause before writing the cause down. The chain-fold census printed 48
  `already-split` lines; 32 of them were the same chain walked the other way
  by its second holder, after the seed, and only 16 were splits another
  collector had made (2026-11-22). Pair each line with the lines before it
  in the same call.
- **A plan that replaces part of a patch fails the §4.4.1 coupled-component
  check** (`update_patches_ex_with_bounds`): the check compares the
  component's old triangles with the plans' NEW triangles only. A local
  rebuild is written as one whole-patch plan, carried triangles included.
- **A new loud check also runs `./scripts/test.sh rewrite` before it is
  believed.** The corpus, 1,496 rigid motions and a prospector seed all held
  with T3c's fold reading; the rewrite tier stopped in 13 mock-arrangement
  tests whose output loop closes a ring on an open conic (ledger N83,
  2026-11-22). The mocks are older than every output check and emit bodies
  no real arrangement can.
- **Before replacing a repair, find what makes its input.** Switch the
  repair off, then census the defect at every checkpoint of the stage
  (`YANG_NM_EDGE_PROBE=1` prints the over-covered edges after each Stage-4
  pass). `repair_fan_cluster`'s folds on P0020 were absent after relocation
  and made by the beyond-corner trim's index-rewriting merges (152 merges,
  three folds, 2026-11-24, ledger N58). The trim is deleted (2026-11-28,
  N112): 427 of its 454 corpus collapses took points of the intersection
  that were never out of their face. Count what a pass takes by KIND before
  reading its name as its customer.
- **The d(T) budget refuses a part as it refuses the whole patch.** A local
  rebuild of triangles that lap over each other cannot be held to
  `min(old max, d_ε)`: the triangles it replaces certify nothing. Carry the
  recalculated d(T) instead (`rebuild_patch_domain_gated`, ledger N106).
- **Run `cargo test -p yang-rs` before the corpus when you retire a
  repair.** A pass's first customer can live only in a yang-rs integration
  test. `collapse_subtauwork_mesh_edges` was replaced by a merge with the
  paper's Fig. 11(b) domain; the corpus, 1,496 rigid motions, seed 6 and the
  always-on harness all held, and
  `tests/stage6_arc_orientation.rs::pocket_operand_reenters_plain_boolean`
  then stopped: its twins are two points of ONE operand's mesh, which the
  paper's update never merges (2026-11-25, ledger N89 item 1). The suite is
  minutes; the corpus, sweep and seed are hours.
- **The order of index-rewriting merges decides the result at a pinch.**
  The same-point merge before the §4.4.1 update is therefore applied per
  CLASS, every class at once (`stage4_fig11b::fig11b_vertex_classes`,
  `collapse::merge_vertex_classes_with_bounds`, ledger N55). Do not turn it
  back into a pair-at-a-time `collapse_vertex` scan, and do not reorder or
  re-scope the other `collapse_vertex` passes as a neutral refactor; measure
  F0060 and F0058.
- **§4.3.4 is made in Stage 4** (`stage4_correct/refine.rs`
  `refine_intersection_curves`, called right before the §4.4.1 update):
  every mesh edge on a circle or an ellipse is split at the paper's
  midpoints, with no limit on the points of an edge. A circle of radius 1
  takes about 12,000 points, so a Stage-4 test on unit cylinders is slow by
  design; do not add a cap or an early stop to speed it up (the old 4,096
  cap left corpus edges unrefined without saying so). A point the
  refinement adds must go into `relocations` with its curve parameter, or
  emission gives it the source of an input vertex. It is the one site of
  the refinement: the construct pass collapses line seams and nothing else
  (`specs/yang_f2_fig11b_cdt_input_merge.md` §8.22, §8.23).
- **A CDT constraint is added while its ends are neighbours.**
  `cherchi_rs::cdt_with_interior_constraints` inserts each boundary vertex
  and joins it to the one before it at once. Do not go back to "insert
  every vertex, then add the loops": one long edge beside a refined circle
  then takes seconds inside spade (7 s measured), and P0061 went from 10 s
  to 223 s that way. After any change that adds mesh points, compare the
  PER-CASE corpus times, not the run's wall time, and check the smoke
  gate's pins against their 60 s rule
  (`specs/yang_f2_fig11b_cdt_input_merge.md` §8.25).
- **Debug builds of the kernel crates are optimized** (`opt-level = 3` in
  the workspace `Cargo.toml` `dev` profile, for `cad-primitives`,
  `nurbs-rs`, `cherchi-rs`, `ssi-rs`, `yang-rs`, `kernel-v2`, `spade`,
  `robust`). Debug assertions and overflow checks are still on. Do not
  remove the block to get a faster compile: CI's debug suites depend on it
  to finish inside 120 minutes (spec §8.21). To step through unoptimized
  code, override one package locally and do not commit it.
- **The construct pass's line collapse looks neutral on the corpus and is
  not.** Off, every corpus category and seed 6 hold, and R0085 under one
  rotation stops at its third operation: its second result keeps collinear
  vertices on a straight edge, which the next boolean triangulates into a
  zero-area triangle (2026-11-29, ledger N2,
  `specs/yang_f2_fig11b_cdt_input_merge.md` §8.19). The collapse is what
  makes a straight curve one edge of the emitted body; it goes with the
  emission work (F6), not before.
- **F0060 is a solid pinched along two lines, emitted as one copy of each
  line per sheet** (owner ruling 2026-11-26,
  `specs/yang_f2_fig11b_cdt_input_merge.md` §8.3). The assay reads a mesh
  edge used four times as two sheets only where the B-Rep holds two edges
  there (`oracle::line_pinch_sheets`); a four-use edge the B-Rep does not
  back is still a failure. Do not widen that reading. Read a WRONG on F0060
  with `ASSAY_WATERTIGHT_PROBE` before reading it as a kernel fault.
- **A same-point class needs a mesh edge between its points.** Two
  intersection points of two different curves at one position (the crossing
  of F0059's two ellipses under one rotation) are joined by no edge and stay
  two vertices; the render gate refuses the face loudly. That is a tangent
  crossing, a customer of the degenerate-contact matrix — not a reason to
  merge by position alone.
- **The §4.5.3 sweep walks chains of mesh edges, never a patch's boundary
  loop** (`stage4_correct/reversal.rs::curve_chains`). A chain is the run of
  boundary edges one set of patches shares; the chains beside the
  intersection curves — edges of one operand — are read too, because the two
  overtake arms act there. Do not put a `patch_boundary_cycle` /
  `compute_phase_a` call back into the sweep: a patch folded by a reversal has
  no boundary loop, and the sweep is the pass that unfolds it. The site test
  is per SITE: two edges on one planar conic, or one straight run, take
  Fig. 15's angle band; do not key the test on a property of the whole chain.
  `stage4_chains::IntersectionEdges` (chains per face pair) is print-only
  census (`YANG_CHAIN_CENSUS`), not what the sweep walks. A chain of
  intersection edges is walked the way its curve's tangent `n_A × n_B`
  points (`chain_runs_along_tangent`; the paper's `:736-742`), so the
  "next point" of a reversal is a property of the two surfaces. Do not
  order a walk, a start or a survivor by vertex number where the geometry
  gives an order.
- **The same-point class merge runs twice in Stage 4**
  (`stage4_correct.rs::merge_same_point_classes`): right after the
  relocation — §4.3.3's removal, ahead of the §4.5.3 sweep — and again ahead
  of the §4.4.1 update for classes the collapses in between form. Two
  intersection points are one class when a mesh edge joins them OR when one
  intersection loop (a connected run of mesh edges with a triangle of each
  operand) holds both — §4.3.3's "another point on the same loop"
  (`stage4_fig11b::same_point_classes`). The weld that used to take those
  pairs is deleted altogether (N47 resolved): points wider apart than the
  same-point band and closer than the model tolerance are removed by the
  sub-resolution collapse alone (N56), in Stage 4 right after the first
  class merge (`remove_model_tolerance_curve_points`); a build with no
  curved intersection never enters Stage 4 and has it at the Stage-5
  driver. Do not add a position-only weld back. Two vertices of one LINE-pinch point (the entry split's per-sheet
  copies, `pinch_sheets`) are never put in one class: the loop passes that
  point once per sheet. Read what a pass takes pair by pair (`taken` lines
  of `YANG_FIG11B_CENSUS`) before proposing to retire it. Between the
  relocation and the §4.5.3 sweep run those two removals and nothing else;
  do not add a pass there.
- **The Stage-4 ENTRY pinch split separates line pinches only.** A vertex is
  split there only when one of its edges holds four triangles; a point pinch
  (two closed fans at one vertex) stays one vertex through Stage 4 and is
  split at (4a2). Splitting it at entry made two copies that a later pass
  had to collapse back (the deleted PR-KV9 junction-twin collapse, N121).
- **The contact matrix (`assay_contact_matrix`) reports findings; it does
  not fail on them.** A finding is read to its cause from its replay command
  and attached to a roadmap milestone before any kernel change answers it.
- **Grade a matrix row FAITHFUL only when the code does what the row's quote
  says,** including its trigger. A Claude session reviews every kernel commit
  independently before it lands; an overclaimed grade gets reverted.
- **Stage 0 rebuilds a folded overlay region with the §4.4.1 update before
  its own ladder** (`stage0/region_update.rs`, N86). Three traps: the update
  removes an interior vertex of a plane patch, and Stage 0's tables are
  indexed by vertex and triangle, so that rebuild is refused; merged overlay
  vertices keep their indices at one position and must go to the CDT as one
  point; and `git add` a new source file before `./scripts/build-wasm.sh`,
  or the fingerprint certifies a bundle without it.
- **A cap triangulation change moves the seam of a later operation.**
  kernel-v2's curve recovery (`recover.rs`, `recover_output_curves`) takes
  a hole wall's seam foot from the rim vertices by azimuth, then by vertex
  index, so the order yang writes a loop in decides where the next boolean
  samples that circle from. A change in mesh hash or in placed-vertex counts
  of a LATER operation with identical exact volume is this, not a geometry
  change (read on `F0087`, ledger N86). Run
  `cargo clippy --all-targets -p yang-rs -p kernel-v2 -- -D warnings` by hand
  before starting a gate chain: the chain does not stop at a failed lint and
  the fix changes the kernel fingerprint the rewrite tier recorded.
- **T6's capture test reads the pair's own two faces.** A contact pair is
  the arrangement's own when it joined some pair of the two triangles'
  one-rings, and each one-ring is taken in the triangle's own face mesh
  (`failures::RingCapture`; the paper's Case III is stated for the meshes of
  two surfaces, `:450-451`). Do not let a ring cross a face boundary: a
  prism cap is two triangles sharing their corners with every side wall, so
  a cut that crossed a wall hid a cap × lateral near-miss and the build
  emitted quietly (`P0029` without the P3a mint, N82). When a build emits
  with a crossing missing, dump T6's coarse filter for the pair before
  reading Stage 4 — the miss can be upstream of everything Stage 4 does.
- **Run the yang-rs suites before quoting a corpus result** for a Stage-4
  triangulation change: the suites (yr13/yr14 cavity pins, backend parity,
  corner-in-band volume) catch d(T)/CDT regressions the corpus misses.

### Anchor before you fix

- Work ONE tail case at a time, cheapest first (CLAUDE.md lists the open tail).
- Before designing a fix, anchor the case against its un-minimized lineage:
  `target/prospect/seed-{4,5}/candidates/` and `findings/`, or
  `WAFFLE_PATH=… cargo test --release -p test-harness --test user_case_probe replay_waffle_env`.
  The minimizer's rounding can MINT a contact that the real case never had.
  Neighbouring case IDs (P0061 / P0062) are NOT lineage of each other.
- Census the defect's OWN quantity on the case before calling it a mechanism.
  Several past "this is Fig. 12" readings were wrong; check before claiming.
- Never record a number you did not compute in this session.

## 3. Commits — the same-commit rule

Every kernel commit carries, in the SAME commit:
- `docs/yang_deviations.md` (new or amended ledger entry) — or a
  "faithful, no deviation" line in `docs/yang_tail_triage.md`,
- the touched rows of `docs/audits/yang_2025_audit.md`,
- the rebuilt WASM bundle (`./scripts/build-wasm.sh`, then `git add app/static/pkg/`).
  `git add` any NEW source files BEFORE building, or the fingerprint certifies
  a stale bundle.

The pre-commit hook enforces the ledger and WASM checks. **Do not use
`SKIP_LEDGER_CHECK=1` / `SKIP_WASM_CHECK=1` to get past it** — those are for a
mechanism-free refactor or a docs-only follow-up, nothing else.

Ledger language: if the user says "no opinion" / "I don't care" about a
deviation, record it as `DELEGATED` (open debt), never `PERMANENT`. Ask for
sign-off in prose with a paper cite, not as a multiple-choice menu. A fix you
proved SAFE is not thereby FAITHFUL.

Before committing: `cargo test -p <crate>`,
`cargo clippy --all-targets -p <crate> -- -D warnings` (`--all-targets` is
required; CI lints tests), `cargo fmt --check -p <crate>`.

Workflow: commit directly to `main`, then **`git push`** after each commit
(the user expects origin to be current). Don't commit the stray root files
(`*.waffle.json`, `*.step`, `pendant/`, a file named `1`) — those are the
user's scratch; leave them alone.

**Pushing to main is gated** (`.githooks/pre-push`, 2026-10-29). It refuses a
push when the latest completed `Rust tests` CI run on main is not green, or
when your commits change a kernel crate and no passing
`./scripts/test.sh rewrite` was recorded for exactly that kernel content (a
passing run records itself; editing a kernel file mid-run voids it). Run the
tier under `~/.claude/bin/reserve`; do not reach for `CI_GATE_OVERRIDE` /
`REWRITE_GATE_OVERRIDE` to get past a red result — they exist for pushing the
fix to a red main and for mechanism-free changes, and every use is logged.

## 4. Running things — traps that have bitten before

- **Assays run in `--release`.** Debug builds are ~10–50× slower, so a debug
  `single_case` "TIMEOUT" means nothing.
  `ASSAY_CASE=P0045 cargo test --release -p test-harness --test assay_kv2 single_case -- --ignored --exact --nocapture`
- **Never pipe cargo into `grep | head`.** `head` closing the pipe truncates
  the suite and can hang cargo. Write to a log file, then grep the file:
  `cargo test … > target/agy-logs/run.log 2>&1; grep -E '^test result' target/agy-logs/run.log`.
  Wait for `^test result` before reading a verdict.
- **Full corpus** (~13 min wall, run in background, log to a file):
  `ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900 cargo test -p test-harness --test assay_kv2 --release full_corpus_categorized -- --ignored --nocapture`.
  Report the five buckets (C / W / E / EE / T) over the case count, compared with the
  score in CLAUDE.md. It OVERWRITES `app/tests/cases/assay/results.json`.
  Re-run any lone TIMEOUT as `single_case` before believing it.
- **Do not run cargo in the main tree while a full corpus or `prospect_*` run
  is going** — it rebuilds the binary under the running job. Use a private
  target dir (`CARGO_TARGET_DIR=target/wt-agy`) for side work.
- **Timing:** `YANG_STAGE_TIME_PROBE=1` / `CHERCHI_TIME_PROBE=1` only make
  sense with `ASSAY_JOBS=1`. Time before designing for cost.
- **Probe env vars are documented** in `docs/kernel_probe_registry.md`. Don't
  invent tuning knobs (`KV2_…_EDGES=16`) to make a case pass; a knob that
  changes the answer is a deviation.
- Killing `cargo test` can leave the test binary burning a core — check
  `pgrep -a assay_kv2` and kill by PID. **Never `pkill -f`** (it matches your
  own shell).
- Test tiers: `./scripts/test.sh rewrite` after any low-stack (yang-rs,
  cherchi-rs, kernel-v2) change before you call it done.
- **The rewrite tier and the push gate do not run test-harness.** A kernel
  change that adds a check able to refuse a build (a trigger, a certificate,
  a postcondition) also runs CI's always-on harness job before the push:
  `cargo test --release -p test-harness --no-fail-fast -- --skip smoke_corpus_boundary_categories`.
  The corpus and the rigid-motion sweep hold no board or assembly shapes.
  So does a change that moves emitted geometry at all (where a closed curve
  is cut, a vertex order): `si5_analytic` compares the STEP exporter's output
  with committed fixtures byte for byte. Regenerate with
  `UPDATE_SI5_FIXTURES=1`, read the diff, commit it with the kernel change.
- **A refined CDT returns vertices no triangle uses.**
  `cherchi_rs::cdt_polygon_with_holes_refined_seeded` refines the whole
  convex hull and drops the triangles outside the polygon, but returns every
  Steiner point. A consumer that reads the vertex list (bounds, a hash) must
  keep only the referenced ones (`patch_tessellators::referenced_only`).
- **Edit no kernel source while a gate chain runs** (corpus → sweep → WASM →
  rewrite tier). Each step builds what is on disk when it starts, so a later
  step certifies a tree the earlier ones never saw.
- **Cross-browser GUI (Firefox / WebKit) reds are often the environment or
  the test, not the app.** Firefox on a GPU-less box has no WebGL unless it
  has an X display (`xvfb-run`) plus `webgl.force-enabled`; without WebGL
  every spec dies in the fixture at 60 s. WebKit truncates fractional
  `page.mouse` coordinates to whole pixels, so put sub-pixel targets on a
  whole pixel. Two `clickAt()` calls are not a double-click (use
  `doubleClickAt()`). `tests/gui/webgl-preflight.spec.js` checks WebGL in
  seconds. Never let a Worker open a WebSocket (e.g. by pulling in
  `/@vite/client` through a bare `import(expr)`): Playwright's Firefox
  driver asserts on it and closes the page — see the `importModule` note
  in `app/src/lib/engine/worker.js`.
- **Never call `getScreenCTM()` on a NESTED `<svg>`.** Firefox answers the
  parent's matrix, without the element's own `x`/`y`/`viewBox`, so the
  drawing sheet hit-tested every view as if it sat at the sheet's corner
  (real Firefox bug, 2026-11-02). Use `viewScreenCTM()`
  (`app/src/lib/drawings/viewCtm.js`) in the app, or the CTM of a
  transform-free child (`VIEW_USER_SPACE` in `tests/gui/helpers/drawing.js`)
  in a spec.
- **`stage4_patch_chart::PASSES_WIRED` stays `false` until the owner says
  otherwise.** Wired, the update rebuilds a patch whose boundary passes one
  chart point twice, and two corpus cases (C0056, F0055) then stop loudly on
  tangent contacts the rest of the pipeline does not answer yet
  (`specs/yang_f2_fig11b_cdt_input_merge.md` §8.28, §8.29). The same holds
  for making the §4.3.4 refinement set Stage 4's topology flag. The owner
  ruled on both on 2026-12-05: hold.
- **A fan of a patch is rebuilt on the parameter domain, like a patch.**
  `stage4_construct::rebuild_fan_domain` is the one fan rebuild (the chain
  decimation's fans, the update's chain-fold fan). `refill_fan_hole*` and
  `SurfaceChart::new_local` are test-only, kept as a second construction to
  compare against; do not call them from production. A fan whose polygon
  has no area is refused, and the decimation then rebuilds the patch whole.
  A fan that removes a boundary vertex on a curved face cannot be held to
  the replaced triangles' d(T): its new boundary edge is longer
  (`specs/yang_f2_patch_chart.md` §9).
- **A census file shared by parallel jobs takes one `write_all` per line.**
  `writeln!` on a `File` writes in pieces and the jobs splice each other's
  lines (`repair_census::log`, `log_update_census`).
- **A cone's `surface_value_and_normal` value is not a distance.** It is
  the radial residual `l − |h|·tan α`, the distance times sec α; on the
  near-flat cones of the gear revolves that factor is 50–1,700. Read a
  cone against a distance band with `surface_distance_and_normal`
  (ledger N124: the pre-scan exactness freeze refused vertices 4e-14 from
  the surface). Stage 3's pair-curve membership still reads the raw form.
- **Census a predicate change before you make it.** Log every decision the
  new reading would flip (print-only, one scratch binary, corpus + sweep);
  the list of cases it names is the whole A/B. N124's was eight cases.
- **The §4.5.2 loop's ceiling is density 64** (`FACE_REFINE_MAX`; the first
  rung stays capped at 16). A build that ends in a loud stop refines two
  rungs past the old ceiling, so a debug test that expects an error costs
  up to 16× what it did: compare the tier's per-binary times with the last
  green CI log before pushing a change that makes failing builds work
  harder (CI's crate-suite job went from 76 to 115–123 minutes).
- **A killed run is not a hang.** R0025's four rotated builds take 43
  minutes of CPU together; say "did not finish in N minutes", never "does
  not finish", until one run has been left to end.
- **The improper-pair census can take 16 GB on a small case.**
  `YANG_SELFX_PROBE` (and any `detect_improper_contacts` census) over the
  corpus ended twice on an out-of-memory kill, and the run reported
  success with a third of the cases unrun. Cap each job (`ulimit -v`), run
  at most six at once, leave F0064 out, and count the outcome lines before
  reading a total.
- **The updated mesh is not valid everywhere yet** (ledger N83, measured
  2026-12-23): 68 CORRECT cases adopt a Stage-5 mesh with improper
  triangle pairs, none of them a mesh whose patches the §4.4.1 update all
  rebuilt. Do not wire a mesh-level §4.5.4 trigger before N106.
- **A domain fire read before the §4.5.3 sweep is not yet a failure**
  (ledger N90, measured 2026-12-28). Right after the relocation loops the
  points that passed a junction along their curve are still in the mesh,
  outside their face; the sweep removes them as reversed. A §4.5.1 pass
  placed there repaired 24 such regions in P0020 and 5 in P0005 and turned
  both into loud non-manifold errors. Read failures after the sweep.
- **A crease's divider does not say which side the neighbouring face is
  on** (ledger N90, 2026-12-30). `FaceCrease::divider` is transverse to
  the face it bounds: the neighbour across a square edge lies IN that
  plane, and across an acute edge on the face's own side of it. A test
  "the continued point crossed the divider" refused P0047's Fig. 12
  region; the side is read from the mesh (the continued point must lie in
  one of S1's triangles under the crease).
- **A decline's message names the check that fired, not what the mesh
  holds** (ledger N90, 2026-12-30). "The window is not a disc" covered a
  window the seating should have formed AND a continued point outside
  S1's face; "no triangulation" was guessed to be a cone's normal and was
  neither. Dump the triangles, the border and the positions of every
  declined region before designing for its message.
- **A seam is not a crease.** `CreaseIndex` leaves out a loop edge whose
  neighbour has the same surface, so `CreaseCache::crossed` cannot see a
  point leave a FACE across one. (R0032 has a continued point 1.4 into a
  face 1.0 wide with no crease fired; whether that far edge is a seam was
  not read.) Stage 1 also puts tessellation vertices on crossings: a
  solved crossing can be an existing crease vertex to 1e-14.
- **A test binary that re-executes itself must not be rebuilt mid-run.**
  The assay runs each case as a subprocess of its own executable: run a
  long corpus or sweep from a COPY of the binary, and build baselines in a
  scratch worktree with its own `CARGO_TARGET_DIR` and
  `CARGO_BUILD_BUILD_DIR` (never `git stash` under a running tier).
- **The corpus run writes its report under the checkout's own `target/`.**
  In a scratch worktree whose `CARGO_TARGET_DIR` is elsewhere that
  directory does not exist: `full_corpus_categorized` panics at the very
  end and `results.json` is NOT rewritten, so a byte-compare then reads
  the checked-out file and says "identical". `mkdir <worktree>/target`
  before the run, and check the log for "UI results.json written".
- **A box is evidence against containment, never for it.** kernel-v2's
  body splitter filed a cavity with "the smallest box that holds its box",
  and treated a shell with no cheap box as holding everything: a union
  filed a cavity under the wrong body (seed 6 `X00000006-00121`, total
  volume right, found only by the OCCT oracle reading the STEP file).
  Containment is read from the shells (`lump_encloses`); a box only rules a
  lump out. Third time this splitter was wrong by a box proxy (P0041,
  R0052): do not add a fourth.
- **Before blaming a trigger for a feature the result lacks, check that the
  arrangement holds the feature at all.** `pm_06_cylinder_cone_cut_s1`
  dropped a sliver body; T6's census showed 36 skipped near pairs and I
  built a tracer for the capture rule. The arrangement held the sliver all
  along (a wedge at one corner) and Stage 4 removed it. Dump the
  intersection points near the feature and the triangle count per Stage-4
  tag (`YANG_MESH_DUMP`, `YANG_REPAIR_CENSUS`, `YANG_FIG11B_CENSUS`) first.
- **A chord is not the edge it samples.** A planar face's mesh ends at the
  chords of its curved edges, up to a sagitta inside them (65 mm on that
  case, against a 2.5 mm sliver); a plate's mesh covers the lens between a
  hole's chord and its rim. Read "inside the face" from the B-Rep edge's
  divider; the triangle only says which side (`loop_seed::FaceDomain`).
- **An edit that cuts a file at a marker cuts everything after it.** A
  scripted `s = s[:i] + new` on `reversal.rs` dropped 1,575 lines below the
  function it replaced; `git diff --stat` showing deletions you did not
  mean is the tell. Replace between two markers.
- **A stopped run hides its failures from an end-of-stage census.** The
  boundary-point certificate runs last in Stage 4; a run that stops
  earlier is never read by it (R0070's 17 out-of-face points were in no
  certificate census). Census at the pass you are changing, not at the end.
- **N106 is F5b's, by the owner's ruling of 2026-11-06.** The d(T) refusal
  stays until Stage 1 samples a face's interior; do not schedule its
  retirement, or N83's trigger behind it, inside F3.
- **A corpus run rewrites `app/tests/cases/assay/results.json`.** Commit it
  with the kernel change that moved it, or restore it; a detail string left
  uncommitted shows up as someone else's diff.
- **A rotation-sweep output file is empty until its process exits** (the
  per-case files are written through a block-buffered filter). An empty
  file means "still running", not a crash; do not start a second run.
- **`prospect_run` resumes a finished output directory.** A run that ends
  in 0 s read an old `report.jsonl`; give every measurement a fresh
  `PROSPECT_OUT`. A candidate that timed out has no `.waffle` — replay it
  from a run in which it built.
- **A comparison that is blind to position proves nothing about position.**
  The loop census compared ring areas and called a hole a full turn away
  from its face `eq`; only five corpus faces are discs with a hole. When a
  census says "equal", say what it compared.
- **A metamorphic test must not compare error text.** Which face or arc a
  build meets first is emission order (`assay_metamorphic` `P0016`).
- **An agent tool that changes the feature tree must be listed in
  `wasm_bridge::tools::mutates`**, or its answer carries no model and the
  page shows stale state until an unrelated update arrives (material tools,
  fixed 2026-11-02).
- **A hand-built yang-rs face must follow `BRepFace`'s loop orientation.**
  The outer loop runs counter-clockwise seen from outside and a hole
  clockwise; a band's two rims run against each other. The Stage-1 face
  chart reads direction and refuses loops that bound no face on the domain
  (`DomainRefusal::Cycles`). The chart it replaced read none, and fourteen
  fixtures that broke the contract passed on it.
- **A grid node the chart holds inside a face can lie beyond a chord in
  space.** A rim chord is straight in space and curved on the domain; on a
  cone its sag runs along the surface, and the triangle a node makes
  beyond it faces against the surface. Re-sampling the whole rim for it
  moves every mesh downstream (`P0046` stopped): the node is trimmed area
  and is left out (`face_mesh`, ledger N125).
- **A feature that adds to a body falls back when its union fails.**
  `Extrude: Auto-union failed … Body created as standalone` is a WARNING,
  and a replay then tessellates the standalone body: read the warnings
  before the triangle count.
- **The rotation sweep does not read triangles.** It compares bodies, Euler
  numbers and volumes, so a render mesh with a sub-resolution triangle is
  `OK` there. kernel-v2 refuses one at the body's scale
  (`body_subresolution_gate`); `P0007` motion 3 held one unseen.
- **`tar x` restores old modification times and cargo then rebuilds
  nothing.** After swapping a crate's sources back from an archive, `touch`
  them, or the next binary is the previous sources'.
- **A corpus meta's `expected_volume` is the authoring tool's figure, not
  an exact one.** `C0058`'s takes the whole lens of two infinite cylinders
  off; A's caps cut the lens's tips and the exact union is 2.12879, not
  2.08193. A coarse mesh under-fills past the difference, so a bound on the
  meta's figure fails only when the mesh gets finer. Derive the exact volume
  before reading a "volume too large" as a wrong body.
- **A probe's `eprintln!` does not reach the full-corpus log.** Each case
  runs in a child process whose stderr the runner keeps. Write a census to a
  file, one `write_all` per line, with `ASSAY_CASE` as its first field.
- **An endpoint at a crossing of two branches is on both curves.** A rule
  that wants one candidate strictly nearer than every rival at both ends
  decides nothing for the edges that end at the crossing (a trial of one
  turned six Steinmetz cases into errors). Ask which candidate holds every
  point.
- **Stage 3 and the Stage-4 line relocation read an edge's curve with one
  function** (`stage3_ssi::type_after_convergence`). Change how one of them
  chooses and the other refuses what the first typed: three moved builds of
  two tangent cylinders stopped that way, and only the rotation sweep saw
  them — the corpus, seed 6 and every tier passed. Run the sweep before
  calling a Stage-3 or Stage-4 selection change held.
- **The band family on the §4.1 grid is not wired** (2026-12-31). A scratch
  switch gives 352C / 0W / 12E / 5EE / 5T, and `F0060` is WRONG under it
  once Stage 3 lets it through. Read
  `specs/yang_f5b_stage1_one_cdt_per_face.md` §5c before touching it.
- **A render change is judged by the corpus AND the sweep.** The rotation
  sweep reads bodies, Euler numbers and volumes; only the corpus reads the
  render mesh's edges. A change to `kernel-v2`'s arc sampling passed every
  moved build and turned unmoved `C0056`'s mesh into an edge used four
  times, which the corpus oracle then called WRONG.
- **kernel-v2 samples every arc on one azimuth grid, so a vertex off the
  grid has a first step of any size.** A render rule that assumes the step
  beside a vertex is the facet width holds for the unmoved document only
  (the tangent line of `C0056` is on the grid there). Measure the step
  (`tessellate::developable::tangent_sheet_step`) or put the other curve's
  samples in the pool (`tessellate::sampling::other_circle_grid_samples`).
- **A line pinch inside ONE shell is one mesh edge used four times.** The
  harness reads it as two sheets where the B-Rep has an edge for each
  (`oracle::line_pinch_sheets`; a face is paired with itself by an edge
  that has it on both sides). `C0056` passed before that reading only
  because its two copies of the line were subdivided differently.
- **Run clippy after the last edit.** A gate chain prints `clippy exit 101`
  and goes on to hours of runs that the fix then voids.

## 5. Machine rules

- No ad-hoc servers (`python3 -m http.server 8000`) and no hardcoded ports.
  Projects are served via the host's `proj` registry (`proj up <name>` /
  `./serve.sh`); the app dev server is already managed — keep it running,
  don't restart it on a new port.
- Don't publish anything externally (pastebins, gists, hosted pages) to show
  results; write HTML/images into the project and point the user at them.

## 6. Hand-off

Claude sessions resume your work cold. At a stopping point (or when your
context is getting long), make sure the next agent can tell what you were doing:
- Commit finished, verified work (rules above).
- For unfinished work, leave a dated entry in `docs/yang_tail_triage.md` under
  the case: hypothesis, the paper section, what you measured (with the exact
  command), what is uncommitted and why. Don't leave a dirty tree with no
  explanation.
- Tell the user plainly what is verified, what is not, and what you skipped.

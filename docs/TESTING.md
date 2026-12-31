# Waffle Iron — Testing Guide

## Test Tiers

### Kernel Rewrite (`rewrite`, ~490s)

The kernel-stack inner loop — run after every meaningful kernel change:

- **cad-primitives, cherchi-rs, ssi-rs, yang-rs, kernel-v2** — the live
  kernel stack
- **cherchi-sidecar-rs, indirect-predicates-sidecar-rs** — dev-only parity
  oracle shims
- **predicate-gen** — guards that `generated.rs` (the clean-room exact
  predicate core) is byte-identical to generator output and that filter
  constants match the published FPG/Cherchi values

Note: the cherchi-rs suite includes the flagship reference-parity test
(`parity_native_vs_sidecar`), which **panics loudly if the C++ sidecar
binary is missing** — build it once with `scripts/build_sidecars.sh`.

### Parity (`parity`, ~20s)

The `#[ignore]`d "binding reference" sidecar oracles
(`r0046_patch_label_parity`, `stage0_operand_inputcheck`), run with
`--ignored`. Included in `full`; run standalone when touching cherchi-rs
coplanar/inputcheck paths.

### Rust Fast (`fast`, ~500s)

Rewrite tier + consumer crates:

- **waffle-types** (with `mock-kernel` feature) — kernel contract + MockKernel
- **sketch-solver** — Constraint solver logic
- **feature-engine** — Feature tree and rebuild pipeline
- **modeling-ops** — Modeling operation dispatching
- **wasm-bridge** (`--no-default-features`) — WASM API surface
- **file-format** — Serialization/deserialization
- **kicad-pcb** — `.kicad_pcb` reader + outline chaining (`specs/kicad_board_link.md`
  C1): unit tests plus the authored-fixture goldens in `tests/golden.rs`
  (`UPDATE_GOLDEN=1` regenerates; read the diff)
- **test-harness** — Fast binaries: `scenarios_mock`, `workflow_tests`,
  `oracle_tests`, `report_tests`, `scenarios_advanced`, `stl_tests`,
  `assay_euler_consistency`, `through_all_depth_kv2` (the P0012 depth pins —
  real kernel-v2 geometry, but 0.47 s in debug), `sketch_corpus` and
  `sketch_rank_oracle` (S4 — the sketch corpus and its independent rank
  oracle; pure arithmetic, 0.03 s together, see below)

### Rust Full (`full`, ~27min)

Everything: rewrite + parity + all consumer crates + the complete
test-harness suite.

### GUI Fast (~36 spec files, <2min)

Quick smoke tests for sketch drawing, UI chrome, and basic interactions:

- Sketch drawing (lines, rectangles, circles, arcs, polygons)
- Feature tree interactions
- Keyboard shortcuts and tool switching
- Snapping and grid behavior
- Dimension input and constraints
- Basic viewport interactions

### GUI Full (every spec file — 230 on 2026-10-29)

Everything in GUI Fast, plus heavy workflow and infrastructure specs:

- WASM engine integration (extrude, revolve, pipeline)
- Multi-feature workflow tests
- Infrastructure and dev tooling specs
- Advanced scenario tests

### Agent-link Relay (`relay`)

The Python relay of the agent link (`relay/`, `specs/waffle_mcp_server.md` §5
harness a): `uv run pytest`, then `uv run ruff check` and
`uv run ruff format --check`. It needs `uv` and `node` (one test regenerates
the tool manifest from `app/src/lib/agent/tools/` and diffs it against the
relay's committed copy). Runs standalone and as part of `all-fast` and `all`,
and in CI on every push and PR (`.github/workflows/relay-tests.yml`, job
`relay`).

The suite includes `tests/test_host.py`, the relay's `--kernel host` path
(`specs/waffle_server_mode.md` §3.5): a fake host in `tests/fake_host.py`
covers the frames, progress and the crash → restart → reopen contract; one
test drives the REAL `waffle-host` binary over MCP and is skipped unless it
is built (`target/release/waffle-host`, or `$WAFFLE_HOST_BIN`). The host
crate's own suite (`crates/waffle-host/tests/host_stdio.rs`, real kernel)
runs in the Rust fast and full tiers.

### GUI Relay (`gui-relay`, 9 spec files, ~1min)

The page side of the agent link: the `app/tests/gui/agent-*.spec.js` files
that spawn the REAL relay through `uv run waffle-mcp-relay` and drive it as
an MCP client over stdio (pairing, authoring, O3 parity, reconnect, tabs and
viewport, export/import). They need `uv`, which is why they are not in
`gui-fast`. `GUI_RELAY_SPECS` in `scripts/test.sh` is the list; every
`agent-*.spec.js` belongs either there or in `GUI_FAST_SPECS` (the two
`agent-rust-*` files drive the page's own executor and need no relay). Runs
in CI as the `gui-relay` job of `relay-tests.yml`.

## Running Tests

```bash
./scripts/test.sh rewrite    # Kernel-stack inner loop (~490s)
./scripts/test.sh parity     # Ignored sidecar reference oracles (~20s)
./scripts/test.sh fast       # Rewrite + consumer crates (~500s)
./scripts/test.sh full       # All Rust tests incl. parity (~27min)
./scripts/test.sh gui-fast   # Quick GUI smoke tests (also CI: .github/workflows/gui-tests.yml)
./scripts/test.sh gui-relay  # Agent-link GUI specs that spawn the real relay (also CI: relay-tests.yml)
./scripts/test.sh gui-rest   # Every GUI spec gui-fast and gui-relay do not run (CI nightly: gui-nightly.yml)
./scripts/test.sh gui-full   # All GUI tests, incl. the pixel baselines that only match the dev machine
./scripts/test.sh relay      # Agent-link relay: pytest + ruff (also CI: relay-tests.yml)
./scripts/test.sh all-fast   # Rust fast + GUI fast + GUI relay + relay
./scripts/test.sh all        # Everything
./scripts/test.sh assay      # Corpus replay + proptest assays
./scripts/test.sh profile    # Run timing profiler
```

## Tier Assignment Rules

### Rust Tests

| Condition | Tier |
|-----------|------|
| Kernel-stack crate (`cad-primitives`…`kernel-v2`, sidecars, `predicate-gen`) | Rewrite (and fast/full) |
| Uses `ModelBuilder::mock()` or `MockKernel` | Fast |
| Uses the real kernel (`KernelV2Adapter`) via test-harness heavy binaries | Full (slow) |
| `#[ignore]`d sidecar reference oracle | Parity (and full) |
| Pure type/logic tests (no kernel) | Fast |

### GUI Tests

| Condition | Tier |
|-----------|------|
| Tests pure UI (sketch drawing, feature tree, keyboard) | Fast |
| Tests involving WASM engine (extrude, revolve, pipeline, workflow) | Full |
| Infrastructure/dev tooling specs | Full |

## Adding New Tests

### New Rust Crate

Add the crate name to the appropriate array in `scripts/test.sh`:

- `FAST_CRATES` — for crates with only fast tests
- The full test run includes all crates automatically

### New test-harness Binary

Add the binary name to either:

- `FAST_HARNESS_BINS` — if it only uses MockKernel
- The full list runs all binaries automatically

### New GUI Spec File

- Add to the `GUI_FAST_SPECS` array in `scripts/test.sh` if it tests pure UI
- Otherwise it is included automatically in `gui-rest` (which CI runs nightly) and `gui-full`

## Layout overflow (nothing may leave the window)

The app page never scrolls (`html, body { overflow: hidden }`), so any chrome
that outgrows its box is clipped and unreachable — the failure mode where
toolbar buttons "fall off the screen". Two layers keep that from happening:

- **The layout rule.** Every chrome region scrolls, collapses, or is sized
  relative to the window. The toolbar measures its own in-flow content after
  every change (a `ResizeObserver` plus an effect over everything that alters
  its content) and walks a collapse ladder until it fits: file/export group
  → ⋮ menu, view toggles → ⋮ menu, hide brand, hide project name, Undo/Redo
  → ⋮ menu, then trailing tools one at a time into "More ▾" (priority+),
  ending at the single-dropdown mobile layout. Floating dialogs carry a
  `max-height` and `overflow-y: auto`; the overlay browsers are
  `min(300px, 40vw)` wide and sit below the toolbar; the side panels are
  clamped so the 3D view keeps ≥ 320 px, on drag and on window resize.
- **The oracle.** `tests/gui/layout-overflow.spec.js` (fast tier) drives the
  widest UI states — sketch mode with the constraints menu open, the extrude
  dialog in a short window, the overlay browsers, both side panels dragged
  to their limits — across desktop widths from 1920 down to 800 and asserts,
  with `findOutOfBounds()` in `helpers/layout.js`, that every visible
  `button`/`input`/`[data-testid]` lies inside the window (an ancestor that
  scrolls along that axis exempts it), that the document was never scrolled,
  and that the canvas keeps a usable size. The mobile projects run the same
  idea at 440×956 and 956×440 via `mobile/mobile-layout.spec.js`.

The mobile-only bounds checks in `helpers/mobile.js` measure the clipped
*container*, so they cannot see children that fell out of it; use
`findOutOfBounds` for anything new.

Because a button's home now depends on the window width, specs must reach
toolbar buttons through `clickTool(page, id)` (modeling/sketch tools) and
`clickToolbarAction(page, id)` (Save, Export…, Tests, Examples, Section,
Undo/Redo…) in `helpers/toolbar.js`, never by raw testid. `isToolOffered()`
is the width-independent form of "the button is visible".

## Profiling

Run profiling scripts to identify slow tests:

```bash
./scripts/profile-rust.sh    # Per-crate Rust timing
./scripts/profile-gui.sh     # Per-spec GUI timing
```

Results are saved to:

- `test-timings-rust.log` — Rust crate-by-crate timing data
- `test-timings-gui.json` — GUI spec-by-spec timing data

These files are gitignored and not committed.

## WASM Crash Detection in GUI Tests

### The WASM build is panic=abort — `catch_unwind` does NOT catch kernel panics

Do not write tests assuming `catch_unwind` works in WASM — it does not.

The WASM bundle is built with standard **stable** `wasm-pack` (see `rust-toolchain.toml` and the note in `.cargo/config.toml`).
On `wasm32-unknown-unknown` this forces `panic="abort"`: a panic emits a WASM
`unreachable` trap that kills the module, and `std::panic::catch_unwind` is a
no-op. (`Cargo.toml`'s `panic = "unwind"` profile setting applies to NATIVE
test targets only, where `catch_unwind` still works.)

The kernel-v2 stack is designed for this: it is **Result-based end to end** —
errors surface as typed `KernelError`/`YangError` values, not panics, so a
WASM trap indicates a genuine kernel bug, not a routine failure path. The
defenses, in order:

1. **Primary: typed errors.** Operations that fail return errors that cross
   the bridge as structured diagnostics (error toasts in the app).
2. **Safety net: worker auto-restart.** A trap raises
   `WebAssembly.RuntimeError` in the worker's `processMessage()`; the worker
   re-fetches the module and re-inits (see flow below).
3. **Test oracle: `collectCrashErrors` + `expectNoAnyCrash`** — any trap,
   recovered or not, fails the test.

### DO NOT use `engineReady` as a crash oracle

`getState().engineReady` is set `true` once at engine init and is only reset when the
bridge receives a `needsRestart: true` flag from the worker **and** the restart fails.
After a successful auto-restart, it stays `true` even though all features were lost.
This makes it unreliable for crash detection.

### Use `collectCrashErrors` + `expectNoAnyCrash`

Import from `helpers/state.js`:

```js
import { collectCrashErrors, expectNoAnyCrash } from './helpers/state.js';

test('my test', async ({ waffle }) => {
    const page = waffle.page;
    const crashTracker = collectCrashErrors(page);  // Set up BEFORE operations

    // ... do operations ...

    expectNoAnyCrash(crashTracker);  // Fails on ANY crash (strict)
});
```

`collectCrashErrors` returns a tracker with `all` (every crash) and `unrecovered`
(crashes where restart failed) arrays. Use `expectNoAnyCrash` (strict, zero crashes)
for new tests. `expectNoCrash` (tolerant of recovered crashes) exists for legacy tests.

### Worker crash recovery flow (safety net)

When the module traps (any kernel panic, or stack overflow beyond the 4MB
limit):

1. Boolean operation panics → WASM `unreachable` trap
2. Worker catches `WebAssembly.RuntimeError` in `processMessage()`
3. Worker fetches fresh JS module via blob URL (bypasses `import()` cache)
4. Worker calls `default(wasmBinaryUrl)` to instantiate new WASM module
5. Worker calls `init()` to create fresh engine state
6. Response includes `needsRestart: false` (recovery succeeded) or `true` (failed)

## Running the categorized assay (the kernel-v2 corpus score)

**You CAN run the full assay reliably, including in a sandbox / under other
compute load. Run it in `--release`.** The recurring "the sandbox can't run the
assay cleanly" belief is a **debug-mode artifact**, not a real limitation — see
the "why it's reliable" note below.

The corpus is 374 cases (canonical run of 2026-10-25). The runner is the `#[ignore]`d
`full_corpus_categorized` test in `crates/test-harness/tests/assay_kv2.rs`; it
prints the category table (CORRECT / WRONG / ERROR / UNSUPPORTED / …) and writes
`target/assay_kv2_report.json` + the committed `app/tests/cases/assay/results.json`.

```
# Compile once (~9s incremental), then run the full corpus:
cargo test -p test-harness --test assay_kv2 --release --no-run
ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=360 \
  cargo test -p test-harness --test assay_kv2 --release full_corpus_categorized \
  -- --ignored --nocapture
```

**The exact-volume oracle runs in-line (since 2026-09-04).** Every covered
case's result volume — the signed volume of its tessellated live bodies at the
volume oracle's tolerance, summed — is checked against the document's
closed-form solid on a 256-cell lattice (`assay::exact_membership`, the
per-body model described under "Topology adjudication" below). No mesh sits
on the reference side, so it sees what the composition oracle (all-boss chains
only) and the Euler oracle cannot: a cut that removes nothing, a wedge
tessellated as its complement (the 2026-09-03 sweep's classes, all
SUPPORTED_CORRECT until then). The band is the reading's own uncertainty — the
volume of the lattice's surface cubes, measured to cover both phase-dependent
quantisation and a thin slab's fixed layer rounding — plus a 0.5 % tessellation
floor; a document the lattice cannot resolve (surface cubes above a quarter of
the volume), one whose cut direction the document leaves indeterminate (a
sketch plane at the target's mid-extent), or one the parser types out is
NotCovered, never a verdict. A `Flag` reads
`exact_volume: kernel … vs exact … (rel … outside band …)` in the WRONG detail.
`ASSAY_EXACT_VOLUME=0|off` is the dev A/B knob. Proof of zero false flags:
the full corpus under the oracle is byte-identical to canonical (commit
message of the landing commit).

**The assay runs with `kernel-v2/strict-validation` ON** (declared in
`crates/test-harness/Cargo.toml`). kernel-v2's *geometric* tripwires — every
loop vertex on its face's analytic surface, at the scale-relative
`import_band` — are `cfg(debug_assertions)` by default, so before 2026-07-28 a
`--release` corpus verdict **could not see an off-surface loop vertex at all**:
a body scored SUPPORTED_CORRECT while carrying a vertex 6.9% of a cylinder
radius off its own surface (R0063, found via #195). The feature compiles those
checks into the optimized build so the ledger sees them. It is a cargo feature,
not an env var, per the probe-registry policy (validation strength must not be
runtime-switchable in a shipped build); the WASM bundle is built from
`crates/wasm-bridge`, which does not depend on `test-harness`, so it is
unaffected.

**Planar faces** (remediation O4, 2026-10-29): until then a PLANAR face's
loop vertices were tested against the plane only in debug builds, even with
`strict-validation` on. The check now runs whenever the strict tier compiles
(`crates/kernel-v2/src/validate/faces.rs`, `validate_planar_face`, band
`1e-12·(1+‖p‖∞)` floored at the SI5 provenance tier); enabling it moved no
corpus verdict (360C / 0W / 9E / 5EE / 0T over 374). Release production
builds still have no planar loop-vertex check in `validate_solid`; their
planarity walls are `validate_boolean_output_planarity` (yang boolean outputs,
`TAU_EVAL·(1+‖p‖∞)`) and STEP ingestion's `AnalyticVertexOffSurface`.

**What the strict tier does NOT check** (review 2026-10-28 §2.1): nothing at
the harness level puts an output vertex on its surface: `categorize` grades the render mesh's
topology and volume. Corpus case R0099 carried a loop vertex 7.3e-3 off its
surface and was graded CORRECT until yang-rs's own T8 check caught it on
2026-10-28. The harness on-surface oracle is remediation plan item O1
(`docs/review/remediation_2026-10-28.md`); until it lands, "corpus held"
certifies set topology and volume, not geometry.

Enabling it moved **three** cases that had been silently passing —
F0083, R0027 (a `revolve`, not a boolean), R0099 — from SUPPORTED_CORRECT to a
loud `VertexOffSurface` ERROR. That is the P10 posture: they were always broken;
the ledger just could not say so. **The honest baseline is 252C/0W/58E/0T**, not
the 255C that predates the fix.

**Why it's reliable (even under load):** every per-case timeout is budgeted on
**CPU time**, not wall time. A case starved by siblings or other machine load
accrues wall time but **not** CPU time, so its verdict is **load-insensitive** —
judged the same alone or under contention. Release mode slashes per-case CPU
time, so heavy cases finish well under budget. The debug-mode "~20 false
TIMEOUTs" episodes were unoptimized cases exceeding the CPU budget, *not*
contention.

Both replay paths are CPU-budgeted:
- `ASSAY_JOBS > 1` → `replay_case_subprocess`, a killable subprocess billed via
  `/proc/<pid>/stat`.
- `ASSAY_JOBS = 1`, `single_case`, and the in-binary smoke tests →
  `replay_case_with_timeout`, an in-process worker billed via
  `/proc/self/task/<tid>/stat` (**CPU-budgeted since 2026-07-28**; it used to be
  a plain wall deadline, and `smoke_corpus_boundary_categories` duly reported a
  phantom C0116 TIMEOUT at 120s wall while the case measures 49.5s solo / 67s
  in-binary — the exact artifact this section says the corpus runner avoids).

Each path also carries a **wall cap** — `max(4 × budget, budget + 120s)` — as a
safety net, because a genuinely BLOCKED case (deadlock, I/O wait) burns no CPU
and would otherwise never trip a CPU budget. A wall-cap `TIMEOUT` says its own
detail line: "blocked, not slow".

Caveat: the in-process path bills the worker **thread**, which is correct only
while the pipeline stays single-threaded (a hard rule for cherchi-rs and
yang-rs). If a stage ever fans out, that path under-counts and its wall cap
becomes the effective limit.

**Env knobs:**
- `ASSAY_JOBS` — parallel cases (default 4; 8 is fine on a ≥12-core box). CPU
  budgeting keeps verdicts stable; higher just risks a few borderline-slow cases
  needing a bigger budget.
- `ASSAY_CASE_TIMEOUT_SECS` — per-case **CPU**-time budget (default 30).
  **Use ≥360** for a clean full run — a too-tight budget flips genuinely-heavy
  cases to a spurious `TIMEOUT`. The heaviest true-completing corpus cases are
  the 20-op chained-boolean stacks: as the kernel improves and more of their
  ops succeed, they legitimately grind through more exact-boolean work before
  their (deeper) failure — measured 2026-07-23 at F0072 ≈ 132s (ERROR) and
  R0081 ≈ 142s gate-ON (ERROR); re-measured 2026-08-15 after the §4.4.1
  construct pass + I2d d(T) gate went always-on at F0065 ≈ 241s (CORRECT)
  and F0085 ≈ 242s (ERROR); re-measured 2026-08-19 after the I5-2 flip
  (§4.3.4 seam insert + §4.4.2 seam chain-merge always-on): **F0085 now
  COMPLETES — SUPPORTED_CORRECT ≈ 302s** (all 20 unions + the composition
  oracle's second full build) and F0065 ≈ 164s — a 300s budget clips F0085
  to a spurious `TIMEOUT`; 360s gives ~20% headroom over the slowest ON A
  QUIET HOST. Since 2026-09-22 (night) F0072 is the heaviest CORRECT case:
  ≈ 517 s CPU in an 8-job run (a 20-op gear/circle stack with eight
  Stage-0 slide splices per coplanar op) — the ≥ 600 s budget is NOT slack.
  Re-measured 2026-09-04: F0085 ≈ 317 s in a clean 8-job run
  (load ≈ 8 on 24 cores), but on the SAME kernel with the host loaded by
  other containers (load average ≈ 27 on 24 cores, none of it ours) the
  8-job run clipped it at 361 s and F0085 ALONE took 510 s CPU — CPU time
  inflates under hyper-thread contention, so the budget is load-sensitive
  at the margin even though the VERDICT is not. Check `uptime` before a run;
  **use ≥600 on a shared host**, and re-run a lone `TIMEOUT` as a
  `single_case` with a bigger budget before recording it. Their cost
  is the exact boolean core (Cherchi arrangement + Stage-1/4) plus the
  construct fixpoint's per-pass rebuild retries — the I2e interior seeding
  is the recorded path to shrinking the retry tail (declined curved
  rebuilds re-attempted every pass).
- `ASSAY_FAST=1` — skip only the un-judgeable (previously timed-out) slow-list
  cases for a quick partial baseline.
- `ASSAY_DUMP_STL=<dir>` / `ASSAY_DUMP_OBJ=<dir>` — write each case's FINAL
  render mesh (the one the oracles graded) to `<dir>/<ID>.stl` / `.obj`. The
  OBJ carries one `g face_<kernel id>` group per kernel face and the f32
  positions at full round-trip precision, so a non-manifold residue can be
  attributed to the face whose tessellation produced it and censused at exact
  bits — the STL has neither. (2026-09-13: this is how F0060's "twelve
  valence-1 edges" were read as the render's designed zero-width T-junctions
  and its "χ = 6" as the oracle's vertex-welded shell count; spec
  `yang_tangency_pinch_split.md` §0c.)

**Handling a budget `TIMEOUT`:** it means "exceeded the CPU budget," not a real
hang. Re-run that single case serially with a large budget to get its true
verdict:

```
ASSAY_CASE=<ID> ASSAY_CASE_TIMEOUT_SECS=280 \
  cargo test -p test-harness --test assay_kv2 --release single_case -- --ignored --nocapture
# or, avoiding a rebuild, invoke the built binary directly:
ASSAY_CASE=<ID> ASSAY_CASE_TIMEOUT_SECS=280 \
  ./target/release/deps/assay_kv2-<hash> single_case --ignored --nocapture
```

**Faster native runs (`cherchi-rs/parallel`):** add
`--features cherchi-rs/parallel` to any of the above to run the arrangement's
two per-pair maps (`detect_intersecting_pairs` + `classify_all`) over a `rayon`
pool. Byte-identical output (order-preserving map — verdicts unchanged), off by
default (WASM/production stay single-threaded). It cuts **wall-clock** on heavy
cases (measured F0072 132s → 49s on 24 cores) but not **CPU time**, so it does
NOT change a CPU-budgeted `TIMEOUT` verdict — use it for a faster single-case
debug loop, not to rescue a budget artifact. Cap `RAYON_NUM_THREADS` × jobs to
your core count on a full parallel corpus run to avoid oversubscription. See
`specs/cherchi_arrangement_perf.md`.

`ASSAY_CASE=<ID> … single_case` is also the go-to for debugging or
byte-stability spot-checks of one case (fast, deterministic, generous budget).

**Replaying a user's `.waffle` that is not a corpus case** (an error document
saved from the app — `error_oct4.waffle`, 2026-10-04):

```
WAFFLE_PATH=/path/to/doc.waffle \
  cargo test -p test-harness --release --test user_case_probe replay_waffle_env -- --ignored --nocapture
```

It prints every engine error and warning, the render-mesh volume and every
mesh oracle verdict (`oracle::run_all_mesh_checks`), so "it no longer errors"
and "the result is right" are read from one run. Add `YANG_SPLIT_PROBE=1` for
the Stage-0/1 ring-build and rim-crossing traces, `YANG_PLANE_WELD_PROBE=1`
for the near-coplanar plane weld. Capture with `> log 2>&1` — the traces are
on stderr.

**Zero-regression gate for a kernel change:** run the full `--release` corpus
before and after (or lean on the byte-stability argument for the unchanged
paths, then confirm on the full run). Compare the category table; investigate
any case that moved. A budget `TIMEOUT` is not a regression — resolve it to its
true verdict with `single_case` before comparing.

> ⚠️ The committed `app/tests/cases/assay/results.json` is overwritten by every
> full run and **auto-staged by the pre-commit hook** (below). If a run left
> budget-artifact `TIMEOUT`s in it, either re-run with a larger
> `ASSAY_CASE_TIMEOUT_SECS` to regenerate it clean, or
> `git checkout app/tests/cases/assay/results.json` before committing — don't
> commit artifact timeouts as if they were true verdicts.

## Running the sketch corpus (S4)

Spec: `specs/agent_mechanical_design.md` §10.4. `app/tests/cases/sketch/` holds
one real `.waffle` per case plus a `.meta.json` carrying the answer that case is
supposed to have, and `crates/test-harness/tests/sketch_corpus.rs` replays each
one through **three** computations:

| tier | what it is |
|---|---|
| pure | `sketch_solver::solve_sketch` on the sketch read out of the document, plus `compute_regions` |
| engine | `sketch_create` + `sketch_solve_state` — the S3 agent door — through `wasm_bridge::execute_tool` with a `MockKernel` |
| oracle | `test_harness::sketch_rank` — residuals from the published equations, finite differences, SVD — the only tier that can contradict the solver's own `rank` and `dof` |

All three must agree with the authored answer and with each other. It is in the
FAST tier and needs no arguments:

```
cargo test -p test-harness --test sketch_corpus
cargo test -p test-harness --test sketch_corpus -- --nocapture the_corpus_summary   # the census
```

**The expectations are authored, never captured.** Every number in a
`.meta.json` is written by hand in
`crates/test-harness/examples/sketch_corpus_gen.rs` with its arithmetic in a
comment, and the generator REFUSES to write a case whose expectations the solver
does not already meet:

```
cargo run -p test-harness --example sketch_corpus_gen -- --check   # verify, write nothing
cargo run -p test-harness --example sketch_corpus_gen             # regenerate the files
```

So generating the corpus is itself the first assertion. A disagreement is a
finding to adjudicate — fix the arithmetic, or record a solver defect with
`defect: Some(..)`, which keeps the wrong answer loud. **Never copy the solver's
number into an expectation**: a corpus whose answers come from running the
solver blesses whatever the solver does, and the two defects S3/S4 found on
2026-10-08 (a fillet extruding as a chamfer, a point-line dimension mirroring
its point) are exactly the kind a recording enshrines. The files are
byte-reproducible (the generator normalizes the document id, the tab id, the
timestamps and the `HashMap` key order `save_project` would otherwise vary), so
regenerating churns nothing.

The dev server serves the corpus at **`/api/sketch-cases`** (GET-only; `/<ID>`
for the document, `/<ID>/meta` for the expectations), beside `/api/assay-cases`.
Not the generic `/api/test-cases` slot §10.4 originally named: that is the CRUD
endpoint the Tests browser panel owns, and `test-case-browser.spec.js`
exercises its DELETE — one GUI run unlinked all thirteen committed `.waffle`
files and emptied the manifest (measured 2026-10-08, recovered from git). A
committed fixture cannot live behind a mutable endpoint a test clears.
`app/tests/gui/sketch-corpus-api.spec.js` pins the read-only contract and that
the corpus is NOT listed in the mutable slot.

Three things about the numbers, each of which cost a measurement to learn:

- **A region's `area_m2` is measured on the slicer's grid.** `compute_regions`
  slices with a library that snaps coordinates onto a fixed float grid, so an
  EXACT 0.06 × 0.04 m rectangle reads `2.4000000044703484e-3` — out by 2^-29
  relative. Never assert an absolute tolerance on an area; the corpus compares
  areas relatively (`area_rel_tol`, default 1e-7).
- **A curved loop's area is its CHORD POLYGON's.** A full circle is
  `ceil(π / acos(1 − τ))` = 71 chords at `DEFAULT_CHORD_TOLERANCE` = 1e-3, so
  its area reads 1.3e-3 LOW. A circle case therefore pins its `radii` exactly
  and its area loosely, rather than using a loose area as a weak proxy for both.
  The SOLID extruded from the same profile is analytic and exact — the two
  numbers about one rounded corner have different characters.
- **A region with a hole is not extrudable.** A plate with a bore reports its
  annulus with `boundary_entity_ids: Some([5,6,7,8,10])` and
  `profile_entity_ids: None`, because it is not one whole loop. The corpus keys
  regions on the BOUNDARY (the only identity every region has) and pins
  `extrudable` separately.

### The arc a re-derive used to drop

`crates/test-harness/tests/sketch_arc_rederive.rs` (FAST tier, kernel-v2,
0.01 s) is the floor under `Sketch::recompute_derived`: a sketch stored with NO
derived data — what a script, an agent, the KiCad board writer and any sketch
stored `Unsolved` (v4 §2.10) all look like — is extruded through the rebuild,
and the built solid must carry the arc.

Its oracle is the CAP FACE's area read off the solid, not the volume:
`0.060 × 0.040 − r²(1 − π/4)` is exact to the last bit on the face, where the
chord reading of the same loop is 1.9e-3 relatively smaller. The volume is
checked too, but only inside the band `mass_properties` reports for itself —
that answer comes back `Method::Mesh` here, because a PLANAR face with an arc
in its rim has no exact integration in the Q3 integrator and falls to the
tessellation (measured: 6.7e-6 relative low on this plate, which is honest
rather than wrong, and is why the face area is the sharp instrument).

## Running the assay prospector (searching for the next failing case)

Spec: `specs/assay_prospector.md`. The prospector draws candidate documents
the corpus has never seen, judges each with the SAME categorizer that scores
the corpus (`test_harness::assay::categorize` — lifted from `assay_kv2.rs`
on 2026-09-27), and reports every non-CORRECT verdict by signature. Nothing
it produces is committed; promotion into the corpus (a `P` series case) is
a curated step (spec §8).

```
# 200 candidates from seed 1, 8 verdict subprocesses, 600 s CPU each
PROSPECT_SEED=1 PROSPECT_COUNT=200 PROSPECT_JOBS=8 PROSPECT_BUDGET_SECS=600 \
  cargo test -p test-harness --test prospect --release prospect_run -- --ignored --nocapture
```

Output: `target/prospect/seed-<seed>/candidates/<id>.{waffle,meta.json,lineage.json}`
and `report.jsonl` (one line per verdict; the run is resumable — judged
ids are skipped). The summary at the end is a category histogram plus one
line per finding signature with its smallest example. Every verdict runs
in a killable subprocess (`prospect_judge`) under a `/proc` CPU budget,
like the corpus runner, so panics and hangs are isolated and load does not
manufacture TIMEOUTs. Do not run it during a full assay.

Three more entry points share the machinery (`--ignored`, same env knobs):

```
prospect_minimize     # shrink every finding of a report to its signature's minimum → findings/<slug>/
                      #   PROSPECT_SIGNATURE=<substring> restricts it to matching signature(s); a
                      #   signature with findings/<slug>/README.md is skipped (PROSPECT_REDO=1) —
                      #   run one invocation per signature in parallel; never rebuild mid-run
prospect_mutate       # one knob on a CORRECT corpus case per mutant (PROSPECT_MUTATE=<dir>, default the corpus)
prospect_metamorphic  # explicit-axis / rigid-motion / uniform-scale pairs per CORRECT case; ORACLE vs METAMORPHIC
prospect_promote      # PROSPECT_FROM=<absolute stem> PROSPECT_DESCRIPTION=… → next P case + manifest entry
```

A `METAMORPHIC` row is a kernel inconsistency between two congruent runs;
an `ORACLE` row is the reverse — the kernel runs agree on volume, χ and
body count but an in-line oracle flagged one of them (first seen on the
rotated revolve trackers: the exact-membership lattice, not the kernel).

A candidate's meta is DERIVED from its document (`prospect::derive_meta`):
its Euler target is unknown (`derived_meta: true` ⇒ χ must merely
be even) and the volume verdict comes from the in-line exact-membership
oracle, which reads the same document. A generated candidate whose build
stopped at a harness error still has the failing feature (and its engine
error) in the document — that is what the categorizer reads.

## Running the rigid-motion sweep (does a case survive being rotated?)

The corpus, the prospector seeds and the suites hold each case in the
orientation it was authored in. `rigid_motion_sweep` moves one corpus case
by seeded rigid motions and reads each moved build against the unmoved one,
at kernel level (engine errors, failed auto-unions, body count, per-body
Euler characteristic, volume), not through the categorizer, whose
exact-membership lattice is rotation-dependent on revolves.

```bash
SWEEP_CASE=P0054 SWEEP_N=4 cargo test -p test-harness \
  --test rigid_motion_sweep --release sweep -- --ignored --nocapture
```

One `SWEEP` line per motion: `OK`, `ERR` (loud: an engine error, or an
auto-union that failed), or `DIFF` (built without complaint and differs
from the unmoved build). A `DIFF` with a different volume is a wrong model;
read those first.

`hash=` is the canonical geometry hash of the build's live bodies, in the
build's own frame. It compares two KERNELS on one motion, never two motions:
a kernel change that moves nothing leaves every line, hash included,
identical. The sweep sets `ASSAY_CASE` to `<case>#ref` and `<case>#<k>` while
it builds, so a kernel census log (`YANG_REPAIR_CENSUS` and the other
`ASSAY_CASE`-keyed files) names the motion a line came from.

`geo=` on each line is where the moved body is: its render mesh carried back
by the inverse motion, and the largest distance from a vertex of either mesh
to the other's surface, as a fraction of the unmoved mesh's bounding-box
diagonal. It is the only reading of shape where a build has no exact volume
(262 of the 1,375 `OK` rows). Its floor is the render chord band, not zero —
kernel-v2 renders every circle at a sagitta of 1e-3 of its radius whatever
tolerance is asked for — so two builds of one solid read up to about 1e-3
(measured: 9.1e-4 with exact volumes agreeing, 1.18e-3 without), `OK` allows
2e-3, and a defect thinner than the band is not seen: F0076's wrong build
held a 0.649 mm overhang on a body 1.21 m across, 5.4e-4. `steps` (`SWEEP_K` picks the motion) builds the document
truncated after each operation to find the first one whose result differs.

The whole corpus, four motions a case, takes about ten minutes at 14 jobs.
Build once, then run the test binary per case:

```bash
cargo test -p test-harness --test rigid_motion_sweep --release --no-run
mkdir -p /tmp/sweep
BIN=$(ls -t target/release/deps/rigid_motion_sweep-* | grep -v '\.d$' | head -1)
ls app/tests/cases/assay/*.waffle | xargs -n1 basename | sed 's/\.waffle$//' \
  | xargs -P 14 -I{} sh -c \
    "SWEEP_CASE={} SWEEP_N=4 $BIN --ignored --nocapture sweep 2>/dev/null | grep '^SWEEP' > /tmp/sweep/{}.txt"
```

Motions are seeded by case id, so two trees draw the same ones. To judge a
kernel change, run the sweep from a tree with it and a tree without and
diff the lines. A removal of a kernel mechanism runs this first
(`specs/yang_paper_path.md` §6): edge-in-plane arm 2 moved nothing in the
corpus, a prospector seed or the fast tier, and 68 of 640 rigid motions of
its anchoring pair fail without it; the Stage-5 corner merge (since moved
into the §4.4.1 update) moved nothing in the corpus or seed 6, and P0027
under one motion built a different body without it.

A slow case holds its whole core booking while it finishes alone (R0081,
R0085, F0085 and F0072 take several minutes a build). Run those under their
own one-core `reserve` booking and the rest under the wide one.

Baseline, 2026-11-28: of 1,440 rotated runs of the 360 CORRECT cases, 57 do
not reproduce the unmoved result — 54 loud, 3 quiet
(`docs/yang_tail_triage.md`). The three quiet ones (F0094 ×2, R0057) are
the unmoved solid in place under a different count of bodies, faces or
vertices. Over all 374 cases: 1,386 `OK`, 102 `ERR`, 8 `DIFF`.

`p0027_moved_rigidly_is_the_unmoved_body`, in the same file, is a pin
rather than a probe: it holds P0027 to `OK` under its four motions, which is
what the §4.4.1 update's reading of an out-of-order boundary chain answers
(Fig. 11(a), ledger N2).
`f0076_union_volume_is_the_same_at_every_rim_phase` is the other pin: it spins one sketch of F0076 about its own normal
(same geometry, different rim samples) and holds the union to the
document's volume.

## Running the contact matrix (kernel 1.0 gate 3.7, degenerate contacts)

`crates/test-harness/tests/assay_contact_matrix.rs` crosses the 15 analytic
surface pairs of {plane, cylinder, cone, sphere, torus} with the six contact
classes of `docs/kernel_1_0.md` gate 3.7 — coincident surfaces, tangency
along a curve, tangency at a point, an edge lying in a face, a vertex lying
on a face, a shared edge — and runs `union`, `cut` and `intersect` on every
authored configuration through the corpus categorizer
(`test_harness::assay::categorize`) in CPU-budgeted subprocesses, like the
corpus run. The generator is `assay::contact_matrix`; its sibling for
general position is the pair matrix (`assay_pair_matrix`, gate 3.1).

```
# the whole matrix (about 280 documents)
ASSAY_JOBS=8 cargo test --release -p test-harness --test assay_contact_matrix contact_matrix -- --ignored --exact --nocapture

# one document, with its verdict and the contact in words
ASSAY_CASE=cm_05_cylinder_cylinder_tangentcurve_kiss_union \
  cargo test --release -p test-harness --test assay_contact_matrix single_case -- --ignored --exact --nocapture
```

Knobs: `ASSAY_CASE_TIMEOUT_SECS` (CPU seconds per document, default 900),
`CONTACT_MATRIX_FILTER=<text>[,<text>…]` (only the ids containing one of the
texts; writes `report.filtered.*` so a partial run does not replace the full
report), `CONTACT_MATRIX_DUMP=<dir>` on `single_case` (writes the `.waffle`),
`CONTACT_MATRIX_STRICT=1` (fail the test on any finding or untested cell).

A case id reads `cm_<pair index>_<a>_<b>_<class>_<configuration>_<op>`. A
cell may hold several configurations (`kiss`, `through`, `internal`,
`pocket`, …); each records how its two solids sit — they meet in the contact
only (kiss), one lies in the other (nested), they are the same solid
(identical), or the contact lies on the boundary of a real overlap. Most
documents take a second or a few; the tangencies along a circle of a torus
run to the budget, so the whole matrix takes about half an hour at 8 jobs.

Output: the grid on stdout (one letter per boolean, worst over the cell's
configurations), then one line per run, then the findings with their error
text and replay command and counted by kind; the same as `target/contact-matrix/report.json`
and `report.txt`, and every finding's document under
`target/contact-matrix/findings/`.

| letter | verdict | meets the gate |
|---|---|---|
| `C` | `SUPPORTED_CORRECT` | yes |
| `R` | an error or refusal whose text names the contact class | yes |
| `W` | `SUPPORTED_WRONG` | no — a finding |
| `T` | `TIMEOUT` | no — a finding |
| `E` | an `ERROR` (a kernel STOP, a crash) that does not name the contact class | no — a finding |
| `U` | an `UNSUPPORTED(…)` wall for something other than the contact class | no — a finding |
| `B` | blocked: the case's setup boolean is not CORRECT | no — a finding about the setup |
| `—` | the pair does not admit the class (the reason is printed) | n/a |

The measurement does not fail on a finding: the gate is open and a finding
is a result to read, as in the pair matrix. What the binary's always-on
tests hold instead is the authoring: every admitted cell has a case and
every other cell a reason; every case is the contact it claims
(`verify_contact_geometry` — the named surfaces meet in the named points to
1e-12, tangent or crossing as the class says, on the boundary of both
solids, the solids arranged as stated, all with no kernel call); every
primitive builds its surface in kernel-v2.

Reading a result:

- **"Names the contact class" is read from the error text**
  (`ContactClass::refusal_word_groups`), because text is all the categorizer
  returns. It errs toward "not named"; read the printed error before
  counting an `E` as untyped.
- **A trimmed operand is a setup step.** A sphere or torus has no edge and a
  full cylinder no vertex, so those cells use a half torus (a 180° revolve)
  where its end circle will do, and otherwise cut one primitive with another
  first. That setup runs alone as `…_setupa` / `…_setupb`; when it is not
  CORRECT the cell reads `B`, which says nothing about the contact. A
  trimmed sphere builds but is refused as a boolean operand, so its cells
  read `U`.
- **An empty result is authored as empty.** Where the solids only kiss, the
  intersection is empty by construction, and the meta says so
  (`expected_solid_count = 0`); the exact chain alone cannot tell empty from
  thinner than its lattice.
- The six B-spline pairs are not buildable (no B-spline face source), as in
  the pair matrix.

## Running the OCCT parity oracle (kernel 1.0 gate 1.4, an independent kernel)

`crates/test-harness/tests/assay_occt_parity.rs` runs every boolean a
CORRECT case asks the kernel for through OpenCASCADE as well, and compares
the two results. OCCT is a black box, under the Cherchi sidecar's policy: a
dev-only oracle whose source we do not read.

Build the sidecar once (system OCCT 7.9 runtime and `libocct-draw-dev`; no
network), and again after editing `sidecars/occt/occt_boolean.tcl`:

```
./scripts/build_occt_sidecar.sh          # → target/occt-sidecar/occt_boolean
```

`occt_boolean <union|cut|intersect> a.step b.step [--ours result.step]`
prints one JSON object: for each operand as read, for OCCT's result and for
the kernel's result as read — validity by OCCT's checker, volume, area,
solid / shell / face counts, faces and area per surface type, and the
boolean's own error status. `sidecars/occt/README.md` has the schema, and why
the program is a host for OCCT's Draw commands rather than a direct caller
of `BRepAlgoAPI`. The Rust wrapper is `test_harness::occt_sidecar`; without
the binary its tests and the parity run print a `SKIP` line and pass
(`OCCT_BOOLEAN_BIN` points at a binary elsewhere).

```
# the pair matrix, then the corpus
ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900 \
  cargo test --release -p test-harness --test assay_occt_parity occt_parity -- --ignored --exact --nocapture

# with a prospector seed as a third suite
OCCT_PARITY_SEED_DIRS=target/prospect/seed-6 ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900 \
  cargo test --release -p test-harness --test assay_occt_parity occt_parity -- --ignored --exact --nocapture

# one case: its category, then every boolean step with all its findings
ASSAY_CASE=F0031 cargo test --release -p test-harness --test assay_occt_parity single_case -- --ignored --exact --nocapture

# after a sidecar change: run the evidence again on an existing report's rows
# that are not AGREE (no kernel replay, no verdict changes), print the summary
cargo test --release -p test-harness --test assay_occt_parity evidence -- --ignored --exact --nocapture

# after a change to the judgement, the refinement or the adjudication table:
# judge an existing report's rows again (no kernel replay; one OCCT run for
# each row that takes the refined reading), rewrite the report
ASSAY_JOBS=8 cargo test --release -p test-harness --test assay_occt_parity rejudge -- --ignored --exact --nocapture

# print an existing report's summary again and apply the adjudication table
# as it is now (no OCCT, no kernel; rewrites the report's adjudication block)
cargo test --release -p test-harness --test assay_occt_parity summary -- --ignored --exact --nocapture

# table entries, as JSON, for the rows that have no matching one
cargo test --release -p test-harness --test assay_occt_parity adjudication_entries -- --ignored --exact --nocapture

# after a kernel fix: replay the named cases on this checkout's kernel and
# put their rows in the existing report in place of the ones it holds
OCCT_PARITY_CASES=X00000006-00121,pm_06_cylinder_cone_cut_s1 OCCT_PARITY_SEED_DIRS=target/prospect/seed-6 ASSAY_JOBS=8 \
  cargo test --release -p test-harness --test assay_occt_parity rerun_cases -- --ignored --exact --nocapture
```

Knobs: `OCCT_PARITY_SUITES` (comma list of `pair-matrix`, `corpus`, `seeds`;
default all, and `seeds` is empty without `OCCT_PARITY_SEED_DIRS`),
`OCCT_PARITY_DIR` (the corpus suite's directory), `OCCT_PARITY_OUT` (report
path; set it for a partial run so the full report is not replaced),
`OCCT_PARITY_KEEP=1` (keep the STEP files of AGREE rows),
`OCCT_PARITY_OCCT_TIMEOUT_SECS` (wall limit of one OCCT run, default 600),
`OCCT_PARITY_REFINE_DENSITY` (the refined reading's cubic pieces per
exported chord, default 4), `OCCT_PARITY_ADJUDICATIONS` (the adjudication
table, default `crates/test-harness/corpora/occt_parity_adjudications.json`),
`PAIR_MATRIX_SEEDS` (default 3).

How a run goes. Each case is replayed once, in a CPU-budgeted subprocess as
in the corpus run, on `test_harness::recording_kernel::RecordingKernel` — a
`Kernel` that passes every call to kernel-v2 and, around each boolean,
exports both operands and the result as STEP and takes the kernel's own
measures of them. That one replay gives the case's category and its
booleans; the suite's category line must read as the corpus score does. For
every CORRECT case the parent then runs `occt_boolean` on each step and
judges it (`assay::occt_parity::judge`).

Output: `target/occt-parity/report.json` — one row per boolean step (case,
step, feature, op, the kernel's measures, OCCT's, the differences, every
finding, the verdict), the counts per suite, and the distribution of every
relative difference taken. The summary lines start `OCCT_PARITY`; every row
that is not AGREE is printed with its findings, and its STEP files stay
under `target/occt-parity/work/<case>/step<NNN>_{a,b,ours}.step` to replay
by hand. `./scripts/kernel_1_0_score.sh` reads the report.

| verdict | meaning |
|---|---|
| `AGREE` | every comparison inside the band |
| `AGREE_REFINED` | not AGREE as exported; every comparison inside the band once the sampled curves of the three files are read as the curves they sample, no as-exported finding was a difference of shape, and every sampled curve lies in the regime the refinement was measured in (the refined reading, below) |
| `DISAGREE` | the two results differ: body count, volume, area, area per surface type, or the distinct surfaces per type |
| `OCCT_FAILED` | OCCT gave no usable result: an error alert, a result its own checker rejects, a timeout |
| `EXPORT_MISMATCH` | OCCT read an operand (or, when nothing else is wrong, the kernel's result) as another shape than the kernel measures — a STEP export or reading finding, not a boolean one |
| `KERNEL_ERROR` | the kernel's boolean failed inside a CORRECT case |

The run does not fail on a row that is not AGREE: gate 1.4 asks that each
be adjudicated in writing, and a disagreement is a finding to read.

**Adjudication.** `docs/occt_parity_adjudication.md` holds the written
verdict and evidence of every row that does not agree;
`crates/test-harness/corpora/occt_parity_adjudications.json` is the table
the run counts. An entry names a row (`case`, `step`), a verdict
(`KERNEL_WRONG`, `OCCT_WRONG`, `OCCT_INVALID_RESULT`, `EXPORT`,
`COMPARISON`, or `OPEN` for a row looked at and not decided), a note, and
what the row measured when the verdict was written (`measured`): the row's
verdict, what differs, and each shape in absolute terms — the kernel's own
counts and exact volume and area of both operands and of its result, and
those three files and OCCT's result as OCCT measures them (solids, volume,
area, area per surface type, faces and distinct surfaces per type, OCCT's
checker). An entry counts only while every one of them is still that
shape: the counts equal and each measure within the 1e-6 band of the
recorded one. (The kernel's own area per surface type is not held: a
curved face's is the area of its mesh, which moves with the tessellation
and not with the shape.) An entry must also HOLD the kernel's result: one
whose row has no exact kernel volume or area of the result and no reading
of it by OCCT — a kernel error, a result OCCT could not read — is stale
from the day it is written, because it would count whatever the kernel
returned next. It is each
side that is held, not the difference between the sides: on a row
adjudicated as OCCT's error the entry is all that holds the kernel's
result. Otherwise the entry is *stale* and the row counts as not
adjudicated, as a row with no entry or an `OPEN` one does. An entry whose
row now agrees is *obsolete*, one whose row the report does not hold is
*absent*; both are listed, to be removed.

**The figure the gate holds against its target** is `outstanding`: the
rows not adjudicated plus the rows adjudicated `KERNEL_WRONG` or `EXPORT`.
A written verdict that the kernel is wrong is a known defect, not a pass:
it stays outstanding until a run of a fixed kernel makes the row agree and
its entry obsolete. The summary line `OCCT_PARITY adjudication:` and the
scoreboard print the figure and its parts; the report carries them as
`adjudication`, and the scoreboard prints nothing that is not in that
block (`summary` rewrites it after a change to the table).
`adjudication_entries` prints an `OPEN` entry, measured values filled in,
for every row that needs one.

**A fix is measured by `rerun_cases`.** It replays the named cases on the
kernel of the checkout and replaces their rows in the report; the entry of
a row that now agrees is listed obsolete and is deleted from the table.
The report's `commit` stays the run's, and `reruns` names each replayed
case with the commit that replayed it, its category there and its rows
before and after — so a report that mixes two kernels says which rows are
whose. A case that is no longer CORRECT has no row (its booleans are not
compared; the assay's own category counts it), and its entry is listed
absent. A replay that FAILED is not that: a case that did not load (a seed
case without `OCCT_PARITY_SEED_DIRS`), whose files could not be written,
or whose worker was cut off also comes back `ERROR` with no rows, and
`rerun_cases` refuses it — and a case whose document is not the one the
report recorded (`documents`: a hash per case, written by the run and by
each replay) — before anything is replaced: the test fails and the report
is unchanged. The replay overwrites the case's STEP files under
`target/occt-parity/work/`.

Reading a result:

- **The band is 1e-6 relative** (`REL_BAND`), `|x − y| / max(|x|, |y|)`, on
  every volume and area. The report prints the measured distribution of each
  difference, analytic rows apart from rows that carry a sampled curve, so
  the band can be set from data. It is not widened to make a row agree.
- **Volume and area are the kernel's exact measure against OCCT's** where
  the kernel has one. `solid_volume` and `solid_surface_area` integrate
  exactly and refuse, typed, a face without a closed form (an oblique cone
  section, a torus patch, a quadric-pair curve, an arc-bounded curved face).
  Such a row carries the note `kernel has no exact …` and is judged by
  OCCT's measure of the kernel's result as read against OCCT's measure of
  its own result. The report counts those rows.
- **A sampled curve limits what the reading can show, and the refined
  reading removes the limit.** `step_export` writes the intersection curve
  of two quadrics as a polyline B-spline at render chord density, so OCCT's
  reading of such a file differs from the kernel's exact shape by the chord
  error. A row that does not agree as exported and carries a sampled curve
  is judged a second time (`assay::step_refine`): in a copy of each of its
  three files every sampled curve becomes a C¹ cubic B-spline through the
  exported points, tangent at each point to the intersection of the two
  surfaces the edge's faces lie on (`n₁ × n₂`), with further points placed
  on that intersection by Newton's method, so that each chord becomes
  `OCCT_PARITY_REFINE_DENSITY` cubic pieces. Points, surfaces and topology
  are the export's own; only the curve between two exact points changes,
  from a chord (error `θ²/8` of the radius for a turn of `θ`) to a cubic
  (`θ⁴/128` at one piece per chord, sixteen times less per doubling). OCCT
  then runs the boolean and the measures again on the copies, and the same
  `judge` with the same band decides. The row keeps both readings, and the
  change of each of OCCT's measures from one to the other — the sampling
  error of that row, measured (`refined.sampling`): the row's band is that
  error plus 1e-6. A row that still differs keeps its verdict and its
  refined findings, and is a row to adjudicate. A sample the refinement
  finds off its two surfaces (beyond `1e-9·(1 + |p|)` of the file's
  millimetres) is reported as an export finding and its curve is left as
  written; a curve whose faces do not name two distinct surfaces is left as
  written and counted. A file that carries a sampled curve gets its
  refined copy beside it (`step<NNN>_ours.refined.step`); a file without
  one is read as it is. The refined text is a function of the exported
  text alone (entities are walked in id order).
- **What a clean refined reading cannot make `AGREE_REFINED`**
  (`refined.withheld` on the row; the row keeps its as-exported verdict):
  - *A difference of shape as exported.* Chords can move a volume, an
    area and an area per surface type, and can make OCCT's checker reject
    the result OCCT built from chord-trimmed operands (their faces meet,
    as read, along chords that lie on neither surface, and OCCT carries the
    gap as edge tolerance); the refined run tests each of those again. A
    body count, a census of distinct surfaces, an empty result, an operand
    or a result OCCT read differently, a boolean OCCT could not run are
    not sampling: such a finding stays on the row whatever the refined
    reading finds (`sampling_can_cause`).
  - *A curve outside the regime the refinement was measured in.* The
    export bounds a chord's sag, not its turn, so each chord's sagitta is
    measured as a fraction of its length (`refined.max_sagitta_over_chord`
    on the row, per file in `refined.stats`; `tan(θ/4)/2` for a chord of a
    circle turning `θ`). The bound, `step_refine::MAX_SAGITTA_OVER_CHORD`
    = 0.0262 (12° per chord), is the largest ratio of the run of
    2026-12-30, in which 4 and 8 pieces per chord give every row one
    verdict; it is that measurement, not a margin over it. A file with a
    chord beyond it, or with a polyline that turns back on itself (two
    consecutive chords at more than a right angle; left as written), is
    flagged. Raising the bound takes a run that measures the same
    convergence on coarser chords.
- **A face the reader splits is not a different census.** `step_export`
  writes a periodic band (a cylinder, cone, sphere or torus face closed
  around its axis) as one face with two bounds and no seam edge, which is
  legal STEP; OCCT's reader cuts it along the surface's seam into two
  faces (a torus, periodic both ways, into up to four). The harness counts
  the kernel's file itself (`step_refine::file_census`, on every row as
  `recorded.file_census`: faces and distinct surfaces per type by the
  sidecar's own same-surface rule, and the faces with no seam edge). A
  face count as read that differs from the kernel's is a note
  (`reader_split_only`), not an `EXPORT_MISMATCH`, when the shape as read
  lies on exactly the file's distinct surfaces, type by type; no plane was
  gained or lost; and each curved type has at least the file's faces and
  at most one more per SEAMLESS face of that type in the file (three more
  on a torus). Two faces on one cylinder read as three faces on two
  cylinders is a mismatch, and so is one face more on a type whose faces
  all have a seam. The rule forgives a face count and nothing else — and
  it leaves little else checked: where the kernel has an exact volume or
  area the reading is still held to it, but of the 46 shapes forgiven on
  the run of 2026-12-30 none has an exact kernel area and 23 have no exact
  volume either. For those the comparison of the two results is what
  holds the shape. Also unchecked: that the extra faces ARE the halves of
  a seamless face. The rule counts per type; a face OCCT split for another
  reason (one that is not connected, say) on a type that has a seamless
  face elsewhere passes as that face's split.
- **Faces are not compared by count.** Two kernels split one surface into
  different faces. What is judged is the number of distinct surfaces per
  type (faces on one plane, or one cylinder, count once) and the area per
  type, both taken by OCCT on both results. Raw face counts and OCCT's own
  merged count are notes on the row.
- **Start with "non-AGREE rows by what differs".** The table groups the
  rows by the comparisons that failed. A row where only volumes and areas
  differ, with a sampled curve, reads as above; a row with `bodies` or
  `distinct surfaces per type` in its line is a different kind of finding.
- **Every row that is not AGREE carries evidence** from a second OCCT run
  (never part of the verdict; `evidence` runs it again on an existing
  report):
  - *Vertex distances* — the largest distance from a vertex of the kernel's
    result to the boundary of OCCT's, and the reverse. The kernel's vertices
    are exact points, the sample points of a sampled curve included, so
    `kernel → OCCT` at 1e-10 m says the kernel's corners and curves lie on
    OCCT's result. `OCCT → kernel as read` is limited by the chords of a
    sampled curve (their sagitta); a distance far beyond that is a place
    where OCCT's result has boundary and the kernel's has none. Two things
    inflate `kernel → OCCT` that are not the kernel's geometry: the STEP
    reader adds a vertex where an edge crosses its surface's seam (on a
    chord, when the edge is a sampled curve), and OCCT's result reaches a
    point only to within its own tolerance (`occt.result.max_tolerance` in
    the row: millimetres on some rows whose operands carry sampled curves).
  - *V(A ∩ B) three ways* — estimated by OCCT's point classifier on a
    20³-point lattice over the operands (no boolean involved), and as each
    result implies it (`V(A ∪ B) = V(A) + V(B) − V(A ∩ B)`,
    `V(A − B) = V(A) − V(A ∩ B)`). When two results differ by percents, the
    lattice says which one the operands side with; it cannot settle a
    difference smaller than a lattice cell, and it is no better than the
    classifier, which is wrong on some shapes as read (`P0050`, step 1:
    a column of points outside operand A classed inside it). The scripts
    of `sidecars/occt/adjudication/` ask the same question by ray parity
    on OCCT's point-to-face distance (`sidecars/occt/README.md`).
  - *The volume difference as a layer* — `|ΔV| / A`, a length to hold
    against OCCT's tolerances and a chord's sagitta.
- **Lengths.** `step_export` writes millimetres; the wrapper reports metres.

## Running the SI5 corpus gate (exact STEP ingestion over real CAD)

`crates/test-harness/tests/si5_c7_corpus_gate.rs` (SI5 checkpoint C7,
`specs/step_import_si5_exact_analytic_ingestion.md` §7) pins the exact STEP
tier's verdict over a **fixed sample of ABC chunk 0000**: 400 models,
stride-spaced over the chunk's ≤ 2 MB files, each ingested through
`parse_step_analytic` → `kernel_v2::ingest_analytic` in a killable child with a
CPU-time budget (the assay runner's pattern). Per shell it records `exact` with
volume, surface area and the validated `[V, E, F, rings, shells, genus]`, or
`mesh` with the refusal's class. The committed pin is
`crates/test-harness/corpora/abc_0000_si5_gate.json`; the corpus is
license-restricted and never committed, so each model is named by ABC id,
byte count and FNV-1a hash.

The gate is part of the full tier (release). It **skips with a note** when no
chunk is on disk (CI) or in a debug build. The chunk lives at
`~/.cache/waffle-iron/corpus/abc/step/0000` (`scripts/fetch-abc-corpus.sh`;
`ABC_DIR` / `WAFFLE_CORPUS_DIR` override).

```
# the gate (~2 min at 8 jobs)
cargo test -p test-harness --test si5_c7_corpus_gate --release -- --nocapture
# one model, by hand
SI5_GATE_CASE=/path/to/model.step cargo test -p test-harness \
  --test si5_c7_corpus_gate --release -- --ignored --nocapture --exact si5_gate_child
```

Knobs: `SI5_GATE_JOBS` (default min(cores, 8)), `SI5_GATE_CASE_CPU_SECS`
(default 120), `SI5_GATE_ALLOW_DEBUG=1`.

Any difference from the pin is red, and the message classifies it:

- **REGRESSION** — an exact shell now refuses, or its volume / area /
  topology moved, or a model stopped parsing. The pin is right; fix the kernel.
- **PROGRESS** — a refused shell now ingests, or a refused measurement is now
  delivered. The ratchet moved: regenerate with `UPDATE_SI5_GATE_PIN=1` and
  commit the pin **with the change that earned it**, as the assay smoke pins
  move with a conversion.
- **CLASS MOVED** — still refused, by a different wall. Recorded the same way.
- **CORRUPT** — the local file is not the pinned one. Re-extract the chunk; do
  not touch the pin.

A `timeout` outcome in the pin is a CPU-budget verdict, not a kernel one; the
ledger in the SI5 spec names the model and its measured solo cost before it is
pinned, so nobody mistakes it for a refusal.

## Running the drawing projection oracles (D1 of `specs/drawings_and_mbd.md`)

Two corpus-wide sweeps, both `#[ignore]`d and both STRIDE-SAMPLED, because the
expensive part of each is rebuilding the assay documents:

```bash
# §5.3's projection oracle: the projected bbox, sandwiched between the
# conservative AABB above and the render tessellation below, plus the
# half-turn length invariant.
cargo test -p test-harness --test projection_corpus_oracle --release \
  -- --ignored --nocapture
# §5.3's VISIBILITY oracle: a software orthographic depth buffer against which
# every classified curve's sixteen samples are checked.
cargo test -p test-harness --test projection_visibility_oracle --release \
  -- --ignored --nocapture
# Both honour the same knob; 1 is the exhaustive sweep.
PROJECTION_ORACLE_STRIDE=1 cargo test -p test-harness \
  --test projection_visibility_oracle --release -- --ignored --nocapture
# One case by id, for diagnosing a single disagreement; `VISIBILITY_ORACLE_DEBUG`
# prints where a sample fell outside the mesh's footprint, and
# `KV2_VISIBILITY_PROBE` dumps the kernel's own ray cast (candidates, the
# measured offset, the hit) for every query.
VISIBILITY_ORACLE_CASE=C0009 KV2_VISIBILITY_PROBE=1 cargo test -p test-harness \
  --test projection_visibility_oracle --release -- --ignored --nocapture
```

**Run them in `--release`.** In debug the rasterizer alone is minutes per case.

Both print a tally rather than only a pass, and the tally is the point: a sweep
where nothing built, nothing could be bounded, or nothing came back HIDDEN
would pass vacuously, so each asserts a floor on its own coverage. The
visibility sweep also sums the kernel's typed `ProjectionDeclines` over the
run and prints them by kind; `split_budget`, `cross_body` and
`depth_unliftable` must be zero, while `ray_grazes_face` and `split_tangency`
are configurations the corpus genuinely contains and are reported, not
asserted.

The cases the visibility sweep still contradicts are pinned in
`KNOWN_DISAGREEMENTS`, and each entry names the KINDS of complaint it covers
along with what un-quarantines it. That makes the pin a signature rather than a
blanket excuse for a case id: a pinned case failing a way its entry does not
name — a `project` that started refusing, a tessellation that broke — fails the
sweep like any other, `ProblemKind::Build` is never excusable, and a KIND a
case no longer exhibits must come off its entry in the commit that fixed it.
A per-primitive half of each oracle runs in the inner loop
(`cargo test -p kernel-v2 --release --lib projection`), where the answers are
known in closed form.

## Topology adjudication — the independent topology oracle

The corpus's `oracles.euler_target` is AUTHORED (genus 0 assumed), not
measured. When the kernel's output contradicts it, adjudicate before touching
either (R0011 precedent: genus 1 was TRUE and the meta was corrected):

```bash
# Lattice ladder over the SET UNION of the isolated operand solids (cheap first look;
# an UNSTABLE ladder across resolutions/phases means the operands GRAZE):
ASSAY_CASE=R0053 TOPO_GRIDS=256,1024 TOPO_PHASE=0.25,0.5,0.75 \
  cargo test -p test-harness --test assay_topology_oracle --release -- --ignored --nocapture adjudicate_case
# The REFERENCE: the Cherchi 2022 sidecar unions the operand tessellations (chained
# pairwise, the kernel's own order) and V − E + F / shells are read off its result;
# the kernel's output is read by the runner's Euler oracle alongside:
ASSAY_CASE=R0053 TOPO_GRIDS=16 TOPO_SIDECAR=1 \
  cargo test -p test-harness --test assay_topology_oracle --release -- --ignored --nocapture adjudicate_case
```

`TOPO_KEEP_OPS=k` truncates the document to its first `k` ops (a chain
prefix); gate env vars apply to the kernel side. An explicit Union
`BooleanCombine` (the prospector's `convex4:∪`) is skipped as an operand —
both of its inputs are already in the set union — and the exact-membership
reader folds it as a body MERGE (`BodyMerge`; Subtract / Intersect combines
stay NotCovered) — P0007, 2026-09-29. Needs the sidecar
(`scripts/build_sidecars.sh`). Cut chains are not covered (the tool is not
re-authored). Measured 2026-09-03: R0044's union reads genus 1 by reference
= the kernel's; R0053 read "genus 15" by reference vs the kernel's 1 under
`YANG_453_SPAIR` — and that reference reading was WRONG (spec
`yang_451_corner_transit.md` §3ah): the sidecar's mesh was a closed
manifold with 606 faces strictly inside the true solid. **A reference
mesh's χ is a verdict only once the mesh itself is certified** — closed,
manifold, and with no face inside the operands' exact union. The strongest
adjudication is therefore the one with no mesh in it:

```bash
# EXACT analytic membership (no tessellation anywhere): closed-form point
# predicates for the authored operands, cubical χ of their set union on a
# cell-size ladder with lattice-phase control. R0053's predicates are inline
# (`s453_r0053_exact_topology.rs`); a general analytic route for all-boss
# extrude/revolve chains is the next oracle increment.
EXACT_H=2,1,0.7,0.5,0.4 EXACT_PHASE=0.5,0.25 EXACT_SETS="ring,gear;ring,box,gear" \
  cargo test -p test-harness --release --test s453_r0053_exact_topology -- --ignored --nocapture r0053_exact_ladder
# The kernel's R0053 output to OBJ (for face-by-face classification against the predicates):
cargo test -p test-harness --release --test s453_r0053_output_obj -- --ignored --nocapture
```

Measured 2026-09-03 (§3ah): R0053's union is genus 1 at every rung and
phase (94.7 M cubes at the finest); the kernel's output carries no face
inside the exact solid beyond the root arc's chord band; the meta's
`euler_target` was corrected 2 → 0 and pinned
(`assay_euler_consistency::historical_authoring_fixes_pinned`).

The general, document-driven form of the same instrument
(`test_harness::assay::exact_membership`, landed the same day) parses any
corpus `.waffle` into closed-form predicates (polygon / circle / involute
gear profiles, holed regions grouped as the kernel adapter groups them;
extrude and revolve with the feature engine's semantics) and replays the
engine's BODY model — legacy `cut`/`merge` and explicit `combine` verbs
with explicit targets, `NewBody`, the disjoint-merge leftovers, a cut's
auto-reversal measured on its first target — reading χ, components and
volume PER BODY and summing (since 2026-09-04). It lays its lattice in the
document's sketch frame. Its scope and the sweeps' findings are in
`docs/audits/exact_membership_sweep_2026_09_03.md` (read the scope first —
tapered features, sub-cell gaps and 0-D contacts are outside it; the volume
converges long before the topology):

```bash
# Pinned adjudications (F0001, R0053, R0011, R0099, R0091's volume, C0075, C0065, R0026) — seconds:
cargo test -p test-harness --release --test assay_exact_membership
# One case on a ladder; EXACT_PREFIX=k reads the first k ops, EXACT_ONLY=k one operand as a boss
ASSAY_CASE=R0045 EXACT_CELLS=128,256,512 EXACT_PHASE=0.5,0.25 EXACT_KERNEL=1 \
  cargo test -p test-harness --release --test assay_exact_membership -- --ignored --nocapture one_case_ladder
# The whole corpus: exact χ / components / volume vs the authored oracles; EXACT_KERNEL=1 adds the
# kernel's tessellated result volume per case (runs the kernel in-process; ~hours with the 20-op stacks)
EXACT_CELLS=64,128,256 EXACT_KERNEL=1 \
  cargo test -p test-harness --release --test assay_exact_membership -- --ignored --nocapture corpus_sweep
# The kernel's result (or a chain prefix / one operand as a boss) to OBJ, for face-by-face comparison:
ASSAY_CASE=R0091 S453_KEEP_OPS=2 cargo test -p test-harness --release --test s453_r0053_output_obj -- --ignored --nocapture
ASSAY_CASE=R0045 S453_ONLY_OP=1 cargo test -p test-harness --release --test s453_r0053_output_obj -- --ignored --nocapture
```

## Assay UI snapshot (`results.json`) — a committed file served on GitHub Pages

The in-app **AssayBrowser** shows per-case pass/fail/error status by fetching
`/assay/results.json`. That file is a **committed snapshot**, not computed at
deploy time:

- Source of truth: `app/tests/cases/assay/results.json` (committed).
- The deploy's `prebuild` step (`app/scripts/sync-assay.mjs`) copies it into
  `app/static/assay/` → served at `/assay/results.json`. **The GitHub Pages
  deploy does NOT re-run the assay** — it just builds the committed files. So
  if the snapshot is stale, the published AssayBrowser disagrees with the
  shipped WASM.
- Regenerate after any kernel/engine change that moves the corpus (a FULL
  `--release` run writes the committed snapshot; a FAST/partial run does not):

  ```
  cargo test -p test-harness --test assay_kv2 --release -- --ignored --nocapture
  git add app/tests/cases/assay/results.json
  ```

A **pre-commit hook** (`.githooks/pre-commit`) auto-stages this file whenever it
has unstaged changes, so a fresh assay run's `results.json` is never left out of
a commit (we re-run the assay often; this guarantees the update rides along).
Enable it once per clone:

  ```
  ./scripts/setup-hooks.sh     # sets core.hooksPath -> .githooks
  ```

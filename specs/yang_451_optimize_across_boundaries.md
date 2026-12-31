# §4.5.1 "Optimize across boundaries" — design spec (increment 1 of the §4.5 build)

**Status: DESIGN v2 (2026-08-22).** inc-0's probe landed and its measurement
REVISED the design the same day — see §7. The headline: **repair-at-refusal is
refuted for the pin case** (the far bound is structurally invisible at the
refusal vantage because the sweep has not reached it yet), so the
record-and-continue conversion that v1 deferred to "§4.5 build step 2" is the
FRAME of increment 1. §§3–4 below are v1's design; §7 records the measured
revision and supersedes §3.1's interception model. Follows §4-I12
(`specs/yang_441_trim_cdt_construction.md`), which confirmed this strategy's
first customers by measurement. Pin case: **R0003** (two erroneous regions,
both `OffCurveBeyondChordBand` STOPs, both clause-confirmed §4.5.1).

## 1. What the paper says (the spec)

Yang 2025 §4.5.1 (`refs/text/yang2025_hybrid_boolean.txt:672-690`), given an
erroneous region bounded by two successfully optimized points `v0`, `v1` on
the same surface:

1. Remove the points in the erroneous region; replace with the midpoint `p0`
   of `v0` and `v1`.
2. Optimize `p0` with the §4.3.2 geometric method. Where a full step would
   leave the surface `S2` the point is initially on, TRUNCATE the step to land
   on the boundary curve `C_b` between `S2` and the neighbouring surface `S1`
   (Fig-12 (c)).
3. Next iteration continues using `S1`'s parameterization — a smooth transit
   across the boundary without reparametrization (Fig-12 (d)).
4. After `p` converges, solve the intersections `q1`, `q2` between the curve
   and `C_b` (Newton, Fig-12 (e)), then refine the curve per §4.3.4.

Selector (both clauses, per §4-I10 (f) + I12): the point must be INTERIOR
(Fig-13 excludes boundary-gliders) AND bounded by two successfully optimized
points on the same surface. *"If such bound cannot be found or after crossing
boundaries the optimization still fails"* → §4.5.2 (`:659-670`). The loop
repeats and terminates because mesh intersections converge to the true
intersections under refinement.

## 2. Measured facts the design builds on (§4-I12)

- **The STOP this repairs**: `OffCurveBeyondChordBand` fires in the Stage-4
  relocation sweep (`stage4_relocate_and_correct_inner`'s per-classification
  loops — ten gate sites, e.g. `stage4_correct.rs:6338` for the circle loop)
  when a vertex's CURRENT position is beyond the chord band `d_ε` from its
  assigned analytic curve, i.e. the discrete intersection point is too far
  off-curve to be a trustworthy initialization — the paper's §4.5 trigger
  verbatim. The gate fires BEFORE the arm writes anything.
- **R0003's two regions** (separate stage-4 invocations of the case's one
  boolean — the second invocation's trigger is NOT yet attributed (an earlier
  "composition oracle re-run" reading was an unverified inference) — and
  genuinely different cones):
  - v10583: degree-2 curve vertex, bounds `v10564`/`v10585` both converged at
    1 hop, common surfaces = {Cone, Plane}, traveller on one. The paper's
    Fig-12 picture exactly. **Erroneous region = ONE vertex.**
  - v4233: degree-4 curve junction; three branches bound at 1 hop
    (`v4167`/`v4169`/`v4183`), one refuses (further branch point); all bounds
    share {Cone, Plane}. Region again ONE vertex, but the bounds outnumber
    the paper's two — see §4 Q1.
- `i9_style_crossers_skipped = 0` — no out-of-domain converged vertices
  masquerade as bounds at these sites.
- Vantage: at the gate, earlier-swept neighbours are already relocated; the
  measured bounds are converged AT the refusal vantage. The design does not
  assume post-sweep state.

## 3. Design

### 3.1 Where the repair lives

A single choke-point helper called where the ten gates currently
`return Err(OffCurveBeyondChordBand)`:

```
try_451_or_stop(v, assigned_curve, ctx) -> Result<RepairOutcome, YangError>
```

Gated by `YANG_451` (`census` = selector + would-repair logging only, `1` =
repair on, unset/`0` = today's STOP — byte-identical). Every gate site routes
through the helper so the selector's two clauses are evaluated ONCE, the same
way, at every site (the fix-all-gates-sharing-a-metric rule).

The helper:
1. Runs clause 1 (Fig-13 interior/boundary discriminator at the vertex's
   CURRENT position — the I11/I12 `carrier_counts` reading).
2. Runs clause 2: the `selector_clause2_walk` bounding walk, restricted to the
   branches of the vertex's OWN assigned curve (§3.2), with the I12 `good`
   predicate (converged ∧ not `v` ∧ not `vertex_crossed_domain_endpoint`).
3. Both hold → repair (§3.3). Any clause fails → the existing STOP, unchanged
   (P10: §4.5.2's customers keep their loud refusal until §4.5.2 exists).

### 3.2 Region and bounds are defined along the vertex's OWN assigned curve

The sweep already knows which analytic curve `v` belongs to (its
classification-map entry — the very assignment whose residual the gate
checked). The erroneous region is the run of consecutive off-curve/failed
vertices along THAT curve's polyline, and `v0`/`v1` are the first converged
vertices past its two ends. At a curve-graph junction (v4233), branches are
paired by the edge-level conic assignment (`inc0`/`curves0`): the two
branches carrying `v`'s own conic are its chain; crossing chains belong to
their own map entries and are NOT part of this region. **This pairing is a
hypothesis inc-0 must confirm** (§5 Q1) — if edges at the junction do not
carry usable per-conic identity, the honest fallback is to repair only
degree-2 regions and keep the STOP at junctions.

### 3.3 The repair (mesh terms)

For a k-vertex region on one curve chain between bounds `v0`, `v1`:

1. **Region collapse to one survivor.** k = 1 needs NO topology change (the
   pin case). For k > 1, collapse region vertices onto the survivor using the
   existing §4.4.1 machinery (Fig-11 merge / `collapse_vertex`), honouring
   §4-I8's containment precondition per collapse. First increment may gate on
   k = 1 only — R0003 needs nothing more (§5 Q2).
2. **Reposition** the survivor to `midpoint(v0, v1)`.
3. **Re-optimize with truncated steps.** Iterate the existing relocation arm
   for the assigned surface pair from the midpoint. Each step is passed
   through `stage4_truncate::max_in_domain_step` (built + red-verified in
   §4-I10 (g)): `FullStepInDomain` → take it; `TruncateAtVertex{t, at}` → land
   EXACTLY on `at`'s stored position (the primitive's contract — never
   `lerp`), then continue the next iteration against the NEIGHBOUR face
   across that domain vertex (the paper's "using the parameterization of
   S1"): re-resolve the surface pair as (neighbour face's surface, far
   operand's surface) and step from there. Hard iteration budget (paper
   Fig-12 shows 2 legs; budget 8 with a counter print); on exhaustion or a
   step that fails to reduce the residual → restore nothing, return the
   original STOP (the paper's own "after crossing boundaries the
   optimization still fails" → second strategy).
4. **Acceptance is the SHARED certificate** — the converged position must lie
   on a surface of EACH operand at `junction_certificate_band` (the same
   `vertex_converged` reading the selector used). No new band, no widening
   (P10). Fail → original STOP.
5. **q1/q2 + refine.** If the transit crossed `C_b`, the true curve crosses
   the model edge there: mint the crossing point with the existing junction
   vocabulary (`vert_junction` / triple-point insert) and let §4.3.4's
   refine pass (seam insert / reorder) own the segment's density — do not
   hand-roll a second refine.
6. **Bookkeeping**: drop the repaired vertex's stale entries from the sweep's
   classification maps (or mark processed) so later loops neither re-gate nor
   double-relocate it; record the repair in `relocations` so the fold
   validation and §4-I9 postcondition see it. The §4-I9 postcondition runs
   unchanged at stage end — a repair that slid out of domain gets caught by
   the existing net.

### 3.4 What this increment does NOT do

- No record-and-continue sweep conversion (that is §4.5 build step 2 — it
  changes the selector's vantage to the paper's and re-adjudicates
  C0065/R0028; recorded in §4-I12 (d)).
- No §4.5.2 refinement.
- No repair where any selector clause fails, where the walk refuses
  (branches/64-hop), or where bounds do not pair along the assigned curve.

## 4. Increments (each lands separately, gated, measured)

- **inc-0 (probe, no behaviour):** at each OffCurve gate under `YANG_451=census`,
  print site (`#[track_caller]` pattern per `YANG_LRR_PROBE`), the assigned
  curve, the own-curve branch pairing at the vertex, and the selector verdict.
  DECIDES Q1 (v4233's pairing) and confirms the R0003 gate sites. Corpus
  census run to enumerate ALL would-repair sites (expected small; I12 found
  only R0003's two among STOPs, but gates that fire without being the FIRST
  STOP of a run are invisible in I12's data — this probe sees every fire,
  including ones currently masked behind earlier STOPs in other cases).
- **inc-1 (primitive):** `stage451_repair` as a pure-ish function on
  (mesh, region, bounds, assigned pair) implementing §3.3 steps 2–4, unit
  tests on synthetic cone∩plane fixtures + red-verify (mutate the truncation
  landing and the acceptance band; both must fail).
- **inc-2 (wiring):** the `try_451_or_stop` choke point behind `YANG_451=1`;
  `single_case` R0003 both invocations; then full corpus gated-on vs gate-off
  (expect: R0003 ERROR→? and byte-identical elsewhere; any other delta is an
  unmasked latent to census per the masked-vs-MINTED method).
- **inc-3 (flip):** always-on per the flip bar (byte-identical corpus or
  every delta explained), spec + ledger + roadmap updates.

## 5. Open questions (deciding measurements named)

- **Q1 (inc-0 decides):** does the edge-level conic assignment pair v4233's
  four branches into two chains, with `v`'s own conic bounding exactly two of
  the three measured bounds? If not → k=1 degree-2 only, junction STOP stands.
- **Q2:** are there k>1 regions anywhere? (inc-0's census answers; I12 saw
  only k=1.) If none, region collapse (§3.3.1) stays unbuilt — do not build
  machinery without a customer.
- **Q3:** does repairing invocation 1 of R0003 (v4233's region) expose further
  STOPs downstream in the same run? Expected and fine — each newly exposed
  site gets the same selector; count them in inc-2's measurement.
- **Q4:** cost — the walk + repair run only at would-STOP sites (today: run
  death), so budget impact is bounded by repair iterations; confirm on
  R0003's timing (~30s today).

## 6. Constraints carried from governance/memory

- P9/P10: no tolerance widening anywhere in the path; acceptance = the shared
  certificate band only; every non-confirmed configuration keeps its loud
  STOP. A repair that cannot certify restores the original error unchanged.
- The paper IS the spec: §4.5.1's steps in order, nothing invented; where our
  closed-form arms replace §4.3.2's tangent-plane iteration, the STEP comes
  from the existing arm — this spec adds only midpoint re-initialization,
  domain truncation, and the cross-boundary continuation.
- `feedback_stop_band_tuning_build_mesh_updating`: this is capability, not a
  band. `max_in_domain_step` is reused as built; no new thresholds.

## 7. inc-0 MEASURED (2026-08-22, same session) — Q1 answered, and the design revised

The probe (`offcurve_beyond_chord_band`, `#[track_caller]`, all **14** gate
sites — the v1 spec said ten; the audit grep was head-truncated — plus the
own-curve chain walk under `YANG_451=census`) ran on R0003/R0028/C0065:

| vertex | firing arm (site) | own-curve chains |
|---|---|---|
| R0003 v4233 | cone-ELLIPSE residual (`:6872`) | via v4167: ends at 1 hop (v4167 = chain end, converged). Via v4234: **≥32 further ellipse vertices, walk capped**, all ids > 4233 |
| R0003 v10583 | cone-HYPERBOLA residual (`:6969`) | both directions end at 1 hop (v10564 / v10585 = the segment's endpoints, both converged) |
| C0065 v3, v8 | owner-face hull check (`:7546`) | (see log) |
| R0028 v64 | `:7440` | (see log) |

### Q1 — ANSWERED: own-curve pairing works, and the I12 walk over-counted

Only TWO of v4233's four curve-graph branches carry a Phase-A curve
assignment, and both carry the SAME `Ellipse` (bit-identical params): v4167
and v4234. The I12 all-branch walk's three "bounds" (v4167/v4169/v4183) were
partly cross-curve artifacts of the patch-span adjacency — under the own-curve
reading the correct picture is ONE chain with one near bound (v4167) and a
long unadjudicated far side. v10583's own-curve bounds coincide with the I12
walk's — it stays confirmed unchanged.

### The revision: the refusal vantage cannot see a bound the sweep has not reached

Across every measured vertex the convergence pattern matches SWEEP ORDER
(BTreeMap per-classification loops, ascending id): v4167/v4169/v4183 (< 4233)
converged; v4234…v4268 (> 4233) not converged — not because the region is
30+ vertices of true failure, but because the sweep aborts at the FIRST gate
fire and never processes them. (v10585 > 10583 converged is the benign
exception: a chain-end vertex already within the certificate band at its
minted position.) **A repair at the refusal site therefore cannot evaluate
clause 2 for any region whose far bound sweeps later — the selector is not
well-posed mid-sweep.** This is WHY the paper collects failures after
optimization (§4.5 `:652-656`) and repairs region-by-region.

### Consequence — increment order revised (supersedes §3.1's interception and §4-I12 (d)'s order)

**Increment 1 = record-and-continue with post-sweep repair**, structured so
every existing pass's precondition is preserved:

1. Each of the 14 gates, via the shared choke point: gate OFF → return the
   error exactly as today (byte-identical). Census/on → RECORD
   `(v, site, error)` and SKIP the vertex's relocation (per-site skip
   semantics audited individually — the skip must target the per-vertex
   loop).
2. The sweep's classification loops complete: every non-failed vertex
   relocates.
3. Post-sweep, pre-everything-else: for each recorded failure, the selector
   (clause 1 + own-curve clause-2 walk, `converged` now at the paper's
   vantage) → §3.3's repair where both clauses hold.
4. Any failure unrepaired → return the FIRST recorded error (bit-identical
   category+detail to today — P10: the run still cannot complete with
   unrepaired failures). All repaired → the stage proceeds (fold validation,
   §4.4.1 passes, §4.3.4, §4-I9 postcondition all see a fully-relocated
   mesh, their precondition unchanged).

Census mode = steps 1–3 with the repair replaced by verdict prints, then
step 4's error unconditionally: corpus-neutral, and it re-adjudicates
C0065/R0028 (and v4233's far side) at the paper's vantage — the measurement
§4-I12 (c) wanted.

Open sub-questions folded in: Q2 (is v4233's region k>1 at the paper's
vantage?) and the per-site skip-semantics audit are answered by the census
increment before any repair code runs.

## 8. inc-1 census LANDED and MEASURED (2026-08-22, same session) — the paper-vantage population, and Q2 flipped

The record-and-continue census (§7's structure) is implemented behind
`YANG_451=census`: every OffCurve gate routes through `s451_stop`
(record-and-skip under census; byte-identical abort otherwise; the labelled
`continue 'torus_verts` covers the hull-check site whose plain `continue`
would have fallen through to the relocation write), the conic no-skip audit
subtracts recorded failures from its expectation (a recorded failure is the
paper's collected "cannot converge" state, not a silent skip — audit
byte-identical when the set is empty), and `s451_post_sweep_census` reports
clause 1, I12's all-curve clause-2 walk, and the own-curve region per
failure, then returns the FIRST recorded error unchanged. Default-path
neutrality verified: yang-rs 1110/0 twice, R0074 + R0003 gate-off details
byte-identical to canonical.

### The measurement (paper's vantage, three cases)

- **R0003 — unanimous §4.5.1, and the region is BIGGER than the frozen
  vantage showed.** ~45 failures per invocation (37 cone-ellipse + 8
  cone-hyperbola sites), 100 % INTERIOR, 100 % bounded both ways on their
  own conic: contiguous regions of len 1–12 (v4233's region =
  {v4233..v4240}, 8 vertices, bounds v4167/v4241 both converged —
  Fig-12(b) drawn). The final propagated error stays v4233
  OffCurveBeyondChordBand, byte-identical.
- **Q2 ANSWERED — k>1 regions exist (len up to ~12), so the repair's
  region-collapse step (§3.3.1) is REQUIRED, not optional.** The k=1
  shortcut is refuted.
- **R0028 v64 and C0065's interior failures are §4.5.1 candidates at the
  paper's vantage after all** — I12's frozen non-confirmations FLIP:
  `allcurve_clause2=true` (converged bounds on common surfaces exist once
  the sweep completes). Their `owncurve_bounds=0/0` is an INSTRUMENT
  LIMITATION, not a verdict: both fire in the TORUS block (rho gate /
  hull check), whose vertices relocate by implicit surface-pair Newton —
  their curve is no conic, so `curves0` carries no edges for them and the
  own-curve reading is structurally empty. The combined verdict line
  prints §4.5.2 for them only because of that conservative
  operationalization.
- **C0065's population splits**: 4 interior (v3, v8, v231, v399 — hull
  check) = §4.5.1 candidates; 2 boundary gliders (v362, v397, carrier
  `(A0,B2)`, torus rho gate) = Fig-13-excluded, genuinely §4.5.2.
- **Continuing past failures unmasks more of the family**: C0065 2→6
  failures, R0003 2→~90 across invocations. I12's STOP-vertex table was
  the first-fire tip of each run's iceberg, as predicted by inc-0's
  "masked behind earlier STOPs" note.

### Consequences for the build

1. The repair increment's first customer stays **R0003** (conic-assigned,
   fully measured, unanimous). Its regions are k ≤ ~12 → §3.3 step 1 uses
   the §4.4.1 collapse machinery from the start.
2. **Torus/surface-pair failures need their own region identity** (the
   surface PAIR, not a `Curve` value) before they can be repaired — a
   separate sub-increment after the conic one; until then their STOP
   stands (they are C0065/R0028's owners).
3. The corpus-wide census (every case, paper-vantage family enumeration +
   proof that the first-error propagation is byte-identical corpus-wide)
   is the next measurement. NOTE: the parallel assay runner nulls child
   stderr, so enumeration needs the per-case single_case loop (the I11
   pattern), while the plain corpus run verifies neutrality only.

## 9. inc-2a — the repair-variant PREVIEW (census columns; written 2026-08-22, awaiting the corpus run to build)

§8 left the repair increment with one unmeasured fork: for a bounded region,
does the paper's midpoint re-optimization stay on ONE surface pair, or must
it cross a patch boundary? The variants differ by an order of magnitude of
machinery:

- **DRIFT region** (both bounds carry the SAME far-operand surface): the true
  curve segment lies on the region's own pair; repair = collapse region to
  one survivor → move to `midpoint(v0, v1)` → the arm's own closed-form
  projection (`project_onto_cone_section` for cone+plane, callable from the
  bare `Surface` values — no map plumbing) → shared certificate. No boundary
  crossing, no q1/q2.
- **STRADDLE region** (bounds carry DIFFERENT far-operand surfaces, e.g. two
  adjacent gear-facet cones): Fig-12's full mechanism — truncation at the
  patch boundary, continuation on the neighbour pair, q1/q2 minted as triple
  points (`relocate_onto_implicit_triple` exists), §4.3.4 re-densifies.

The preview computes, per region (deduped by bound pair), with no repair
code: the bounds' `carrier_surface_sets` (split out of `carrier_counts`),
the shared far-operand surface count (`kind=DRIFT|STRADDLE`), and — when the
shared pair is cone+plane — the midpoint's projection and its certificate
verdict on both surfaces (`YANG_451_PREVIEW … simple_projection …
certificate=true|false`). A `certificate=true` DRIFT region is repairable by
the simple variant outright; the counts over R0003's ~14 regions decide
what inc-2b builds first.

Known preview limits, stated: `ca==0` picks the far operand (hull-check
failures within band on both operands default to B — both sets print);
non-cone+plane pairs get no closed-form preview (R0003 is all cone+plane;
the torus-carried candidates are out of the conic instrument's scope
regardless, per §8).

## 10. inc-2b — the DRIFT repair LANDED GATED (`YANG_451=1`) and measured on the pin (2026-08-22, same session)

**Status: BUILT, GATED, RED-VERIFIED, MEASURED. Default path untouched
(yang-rs 1110/0; targeted gate-off re-runs byte-identical; rewrite tier).**

`s451_plan_repairs` plans every region READ-ONLY (walks never see a
half-collapsed mesh; bounds may be shared between adjacent regions — they are
converged, never victims), then the hook applies: §4-I8-checked collapses of
victims onto the smallest-id survivor, survivor moved to the projected
midpoint, retag param pushed to `relocations`, `collapsed_any` seeded so
§4.5.3's Phase-A recompute covers the mutations. ALL recorded failures must
belong to a planned region and every plan condition must hold, or the FIRST
recorded error returns unchanged (P10 — no partial acceptance). Conditions:
clause 1 interior; exactly one own-conic; two distinct converged bounds;
shared cone+plane pair; midpoint projection within the shared certificate
band on BOTH surfaces; `|proj − mid| ≤ |bounds|` (scale sanity — a far-side
conic landing becomes a loud decline, never an acceptance); Ellipse/Hyperbola
retag computable.

**Red-verified by two mutations**, each returning the ORIGINAL v4233 error
bit-identically: (1) scale gate forced (`chord·0`) → DECLINE (and the real
margins measured healthy: `|proj−mid|` = 1.47e-1 vs chord 8.5, 1.75e-4 vs
1.7); (2) certificate forced impossible (`band·0`) → DECLINE on the cone.

**The pin measurement:** R0003 under `YANG_451=1` repairs **11/11 regions**
across both invocations (k = 8, 17, 12 and eight k=1 — the plan's full-region
k exceeds the census's capped per-direction prints), **the Stage-4 wall is
CLEARED**, and the case advances to a NEW downstream wall:
`TessellationFailed FaceId(435)` — the KV9-F2 developable unroll fold.
**Masked latent, not minted (direct hypothesis refuted):** the folded face's
cone has `tan = 2.396066`; the repaired regions' cones are
{1.4016, 1.8510, 2.6977, 3.2322, 4.0759, 4.8549} — none matches. The fold is
the developable-ring family's pre-existing wall (R0028/R0049's ledger class),
reachable for the first time now that Stage 4 completes. (Indirect
topological effects of the collapses on neighbouring faces are not fully
excluded; the direct sparse-arc-folds-its-own-face mechanism is.)

R0028 and C0065 under the gate DECLINE cleanly (`own-curve count 0` — the
torus-carried instrument limit, §8) and keep their exact original errors.

**Deliberately deferred, with reasoning recorded:** the paper ends §4.5.1
with q1/q2 + §4.3.4 refinement. No measured region crossed a boundary (all
DRIFT), so q1/q2 has no customer. The refine-after-repair density debt is
real but did not cause this fold (render tessellation samples the analytic
edges, and the fold is not on a repaired arc); it will be judged by the
witness-volume oracles the day R0003 completes, and the paper's step stays on
the books as the follow-on for that day.

**Flip bar (unchanged posture):** the gate stays OFF until the corpus-wide
default run is byte-identical and a gated corpus run's deltas are each
explained. Next measurements: (a) corpus default-neutrality proof; (b) gated
corpus run to enumerate what else repairs (any conic-carried OffCurve case
masked behind first-fire aborts).

## 11. FLIPPED ALWAYS-ON (2026-08-22, same session) — the flip bar was met with one explained delta

The corpus measurements that justified the flip, in order:

1. **Default-mode corpus (pre-flip commit stack):** 265C/0W/43E/1EE/0T in
   544s, and the run's freshly-written `results.json` left the git tree
   CLEAN — bit-identical to the committed canonical baseline, details
   included. All five of the session's commits were corpus-neutral.
2. **Gated corpus (`YANG_451=1`):** category-identical (265C/0W/43E/1EE/0T,
   535s), and the ERROR-detail diff against the default run shows **exactly
   one changed row: R0003** (Stage-4 OffCurve v4233 → the KV9-F2 fold,
   FaceId 435). Every other case — every torus-carried OffCurve fire, every
   other family — keeps its exact original error. R0003 is the corpus's
   only conic-carried §4.5.1 customer today, and the repair declines
   everywhere else.

Flip semantics: default = repair; `YANG_451=0|off` restores the historical
abort-at-first-fire; `census` still measures. Verified post-flip: default
R0003 repairs 11/11 and reports the fold; `=0` reproduces the old OffCurve
error byte-identically; yang-rs 1110/0.

The canonical baseline (`results.json`) is updated in the flip commit with
R0003's new detail — the recorded wall now names the true next owner (the
developable-ring fold family) instead of the repaired one. Canonical score
stays **265C/0W/43E/1EE/0T**.

## 12. inc-3 preview — the pair-Newton half for the TORUS-CARRIED candidates; C0065 measured OUT of §4.5.1 (2026-08-22, same session)

`selector_clause2_walk` now returns its bounds + common surfaces (prints
unchanged — R0074 census parity byte-identical), and the post-sweep census
previews own-curve-less failures via `relocate_onto_implicit_pair` from the
bounds' midpoint (pair = the two common surfaces, or the single common one
plus a traveller carrier surface). Certificate + region-scale sanity only —
the owner-face HULL half of acceptance is deliberately not previewed.

Measured:

- **R0028 v64**: pair-Newton certificates at ~1e-18 with scale_ok — a
  genuine repair candidate pending the face-domain verdict.
- **C0065 v8/v231/v399**: certificate=true, scale_ok=true — and the
  projections land at `x = 1.450000000` exactly, `|y| ∈ [0.348, 0.374]`,
  against the case's long-recorded anchor: the wall face at x=1.45 spans
  `|y| ≤ 0.25`. The pair-Newton answer is ON both surfaces and OUTSIDE the
  bounded face — the midpoint re-initialization does NOT rescue C0065; its
  true curve segment between the bounds runs outside the face, which is the
  #137 grazing-loop / corner-insert diagnosis its ledger row has carried
  since N-137.1. **C0065 is measured OUT of the §4.5.1 repair** (the hull
  acceptance would refuse), not merely deferred. v3 (degree-4 junction, 4
  all-curve bounds) and the boundary gliders decline the 2-bound preview.

Next increment, precisely scoped: extract the torus block's planar-hull
check for reuse → preview the hull verdict on the pair-Newton projections →
build the torus-region repair only where BOTH halves pass (expected
customer: R0028; expected decline: C0065 → #137).

## 13. inc-3b — the TORUS-REGION arm LANDED (2026-08-22, same session): R0028 clears Stage 4; C0065 refused by its own hull, as measured

The plan gained an own-curve-less arm: when the failure's pair traces no
`Curve` conic, region and bounds come from the intersection-curve graph
(`selector_clause2_walk`'s bounds — k = 1 only, both bounds must be DIRECT
curve neighbours; no measured k>1 torus customer) and the re-optimization is
`relocate_onto_implicit_pair` from the bounds' midpoint. Acceptance = the
SAME three-part reading the torus gate uses: shared certificate on both pair
surfaces + region scale + the owner-face hull —
`planar_partner_hull_contains`, EXTRACTED from the torus block's inline
check (pure refactor; C0065 + R0015 off-mode details byte-identical through
the extracted fn). Torus repairs carry `retag: None` (the torus arm records
no `t`; bookkeeping is `moved` only, mirroring the block).

Measured under the flipped default:

- **R0028**: v64 repairs (k=1), **Stage 4 CLEARS**, and the case advances to
  `VertexOffSurface { FaceId(32) }` — FaceId 32 is R0028's OWN long-recorded
  developable-ring face (ledger: "ring rejected by CDT (FaceId 32),
  developable patch, closure fold"). The masked latent is the case's known
  next wall, surfacing one strict-validation layer above the recorded CDT
  reject.
- **C0065**: v8's repair is REFUSED by the hull on the wall plane
  `Plane { normal: [1,0,0], d: -1.45 }` — §12's prediction, now enforced by
  the repair's own acceptance — and the case keeps its byte-identical
  original error. v3 declines separately (4 all-curve bounds — the degree-4
  junction). **C0065 → #137 is now triply anchored**: the ledger diagnosis,
  the §12 preview, and the live repair's decline.

Corpus proof (same day): **265C/0W/43E/1EE/0T with exactly ONE baseline
delta — R0028's detail row** (Stage-4 OffCurve v64 → VertexOffSurface
FaceId 32); every other case byte-identical, C0065 included. The new wall's
FACE matches R0028's recorded developable-ring defect; the gate differs
(strict-validation VertexOffSurface vs the recorded CDT ring reject), so the
family match is anchored by the face id and the vertex-level anchor (which
vertex, off which surface) is the case's next investigation — recorded, not
assumed. Baseline updated in the inc-3b commit.

## 14. inc-4 — the torus arm's repair was MINTING at the triple point: v64 is a q-point on C_b (2026-08-24)

> **Status: LANDED ALWAYS-ON same day, red-verified.** inc-4a (constraint-set
> certificate, both arms) + inc-4b (solve set = the failure's full inc0
> constraint set; 3 surfaces → `relocate_onto_implicit_triple`). Red proof:
> with the triple solve force-degraded to the pair, inc-4a DECLINES naming
> the cylinder and the case returns the original OffCurve v64 error
> bit-identically — the guard catches exactly the mint this section anchors.
> `YANG_451=0` still reproduces the historical abort. Measured default:
> **v64 repairs to the true junction (proj=(0.012870230,−0.008495216,
> −0.012324022), on all three surfaces), Stage 4 clears honestly, and R0028
> advances to `TessellationFailed FaceId(29)`** — the torus-side ring's
> closure fold, which §15 anchors as the case's REAL recorded family plus a
> §4.5.3 completeness gap. R0003 (11/11 conic repairs, fold FaceId 435) and
> C0065 (hull decline) byte-identical through inc-4.

**Anchor (vertex-level, per §13's recorded next investigation).** R0028's new
wall `VertexOffSurface FaceId(32)` is NOT the developable-ring latent — it is
the inc-3b repair's OWN output, anchored byte-for-byte:

- `KV2_OFFSURF_PROBE`: the failing vertex is loop 37's i=0,
  p=(1.22270491882620989e-2, −8.64770840179114424e-3, −1.35062389169124820e-2),
  `site=cylpatch-vertex`, residual **6.008e-4** vs band 1.014e-9 on FaceId 32's
  cylinder. Every other loop vertex sits at ≤1e-15.
- `YANG_451=census`: the repair's print `proj=(0.012227049,−0.008647708,
  −0.013506239)` — the SAME point to every printed digit.
- v64's inc0 edges carry THREE distinct surfaces: (64,65) torus×plane,
  (64,66) torus×**cylinder**, (64,274) plane×cylinder — and that cylinder is
  byte-identical to the probe's FaceId-32 cylinder. The pair completion
  (`common=[torus]` → `.find(first other carried)`) picked the plane and never
  consulted the cylinder; the acceptance certificates only `[s0, s1]`.

**What v64 IS (the paper's own vocabulary).** Edge (64,274) runs along the
rim circle = plane∩cylinder = the boundary curve **C_b** between B's cap and
lateral patches; the bounds v65/v66 sit on DIFFERENT B-patches (cap vs
lateral). v64 is the crossing point of the intersection curve with C_b — the
paper's **q-point** (`:665-668`: "we first solve the intersection points q1
and q2 on C_b using Newton's method"). Its correct position lies on ALL THREE
surfaces. §10's "cross-boundary half has no customer" was measured on R0003's
conic regions and was true there; the torus arm landed WITH a q-point customer.

**Confirming context.** v64's original OffCurve STOP is the `rho > gate`
corridor refusal at `stage4_correct.rs:8387` AFTER the sweep's own
`relocate_onto_implicit_triple{torus,plane,cylinder}` CONVERGED — the sweep
already computes the junction; it refuses the move because v64's mesh position
error (the 2026-08-04 cap-overshoot anchor, ~3.6e-4 beyond the cap) is not a
chord artifact. §4.5.1's midpoint re-initialization is the paper's answer to
exactly that bad initialization — the repair just solved 2 of the 3 constraints.

**inc-4a — the constraint-set certificate (both arms, the P10 guard).** A
repair may relocate a vertex only to a point that certificates on EVERY
surface its inc0 edges carry (for the conic arm: union over ALL region
members — collapse rewires victims' edges onto the survivor, so the survivor
inherits their constraints). Same `junction_certificate_band` reading, loud
DECLINE otherwise. This alone converts the mint into a clean decline (R0028
reverts to its OffCurve v64 error).

**inc-4b — the q-point solve (torus arm).** Derive the failure's constraint
set from inc0 (the `vert_surfs` dedup the sweep already uses): 2 distinct
surfaces → pair Newton (today's path); **3 → `relocate_onto_implicit_triple`
from the bounds' midpoint** — the paper's q-solve on C_b computed as 3
implicits (same solution set: C_b ∩ far surface; same primitive the sweep's
own triple block uses); ≥4 → decline. Acceptance: inc-4a's full-set
certificate + region scale + planar-partner hulls, unchanged.

Expected: v64 re-optimizes to the true torus∩plane∩cylinder junction, R0028
clears Stage 4 honestly; next wall = measure, don't assume (the recorded
ring-closure CDT fold is the standing candidate). C0065 v8/v3 keep their
byte-identical declines (v8's hull refusal fires regardless of arity; v3
declines at bounds). R0003 must re-measure 11/11 under inc-4a — if any conic
region member carries a third surface, the decline is HONEST (a straddling
region needing the q-solve) and gets its own row.


## 15. The wall behind the mint: relocation overshoot past the junction — a §4.5.3 completeness gap (2026-08-24, same session)

With v64 at its exact junction, face 29's band CDT rejects: hole0 (the
43-pt ring) self-crosses at its CLOSURE (segs 0×40, 40×42) — R0028's
long-recorded fold shape, on the torus side. Anchored vertex-by-vertex:

- Chain v118→v68→v67→v66→v64, ALL on the torus∩cylinder curve; cap-plane
  coords −5.5e-4 → −2.1e-4 → **+1.97e-4 → +2.02e-4** → 0 — the tail
  overshoots PAST the junction, and the closure folds back.
- **Minted by the torus-block pair-Newton, not Stage 2**: v66/v67 ENTERED
  Stage 4 at cap −3.6e-5 (inside the face); the relocation to the nearest
  point of the INFINITE pair curve moved them (ρ≈2.5e-4, within the
  corridor gate 6.9e-4) onto the far side of the junction. This also
  RETRACTS the 2026-08-04 "Stage 4 relocated NOTHING" exclusion for this
  case — `n_relocations` counts only conic moves, exactly the blindness
  that anchor's own caveat warned about.
- The paper's Fig-15 test fires at v66 (angle 91.4°, |t̃|=0.046) and reads
  ordered (177–179°) everywhere else — but `sweep_reversed_intersections`
  implements §4.5.3 for TYPED chains only; pair-relocated (untyped)
  edges have never been swept, and a fully-quartic cycle is not even
  collected.

The owner is the NEW spec `yang_453_pair_chain_reversal.md` (measured
design, gated `YANG_453_PAIR`): pair-site eligibility from Phase-A
incidence, progression-sign reversal along n₀×n₁, victim=p_r with the
tangent-nearer survivor, the existing resolution gate / collapse /
restart path unchanged. **Measured on the pin: census fires exactly at
v66; acting, the sweep collapses v66 then v67 and R0028 goes
SUPPORTED_CORRECT — all oracle checks pass — the first conversion of a
developable-ring fold case.**

## 16. Every surface pair: the certificate's fires as §4.5.1 failures (2026-12-28, ledger N90)

**Measured.** §9 selected the DRIFT repair because the cross-boundary half
had no customer, and the 2026-10-23 census found no bounded midpoint that
leaves its face — among the failures recorded at the relocation, which
are cone sections and torus-carried points. Every other pair's point that
leaves its face is moved anyway and found by the boundary-point
certificate at the end of the stage, which sends it to §4.5.2. Read
against `:652-660` (census, corpus): of 181 such fires, 79 are boundary
points, 7 are interior points between two converged points on one surface
pair whose midpoint stays in its faces, 32 are the same with a midpoint
that leaves (Fig. 12 proper), and 63 have bounds on no single pair.

**Design.**

- *The failures.* A relocated vertex whose step `entry → position` crosses
  a crease of a face it lies on (`CreaseCache::crossed`, the
  certificate's predicate). They are read after the §4.5.3 sweep: ahead of
  it they include the sweep's reversed points, and a pass there loses
  P0005 and P0020 (measured).
- *The region.* The C_p span of §4.5.2 (`IsectGraph::cp_span`): the
  failing points connected along the intersection polyline, ending on
  successfully optimized points — converged, not a failure, not a §4-I9
  crosser.
- *The clause.* Every point of the region interior (no operand carries it
  on two surfaces); exactly two bounds; one surface of each operand over
  every face of the region, and both bounds on both.
- *The restart.* The bounds' midpoint, stepped by the region's own curve
  (`SectionStep`: the circle, cylinder-ellipse, cone-section or line
  record its relocation loop used; the implicit pair where the curve has
  no record). The step must cross no crease of a face of the region — one
  that does is Fig. 12 proper and declines until q1/q2 is built.
- *Acceptance.* §9's readings, unchanged: the shared certificate on both
  surfaces, the region's own scale, §4-I8's containment per removed
  point. The new point takes the identity of a member whose own mesh
  position reaches it inside the region's faces, which is how the
  certificate will read it.
- *Per region.* A region that declines is left untouched for §4.5.2. This
  differs from §10's planner, which returns the first error when any
  recorded failure declines: its failures are unmoved points, and a stage
  cannot go on with one.

**Measured after.** Corpus `results.json` identical but R0026's detail
(natural adoption, no rung); sweep 1,856 of 1,865 lines
identical, no status moving. 29 regions repaired on the corpus, 132
declined.

**Next.** q1/q2: truncate the midpoint's step at C_b
(`max_in_domain_step`), continue on S1 (`cone_section_continue_across_crease`
is the cone ∩ plane form), solve q1 and q2 on C_b, and seat the three
points in S1's mesh. Customers: the 32 corpus points above. Then one
planner for the cone-section records and these.

## 17. Fig. 12 proper: the population read, and the seating designed (2026-12-28; nothing built)

### 17.1 Measured (print-only census at the planner's decline; tree restored)

For every region §16 declines because its midpoint's step leaves a face:
the crease crossed, the truncation point on it, the continuation on the
neighbouring surface S1 with the other operand's surface
(`relocate_onto_implicit_pair`), q1 and q2 as the three-surface points
reached from each bound (`relocate_onto_implicit_triple`), and the mesh
around the region.

**Geometry — corpus, 17 regions in 7 cases** (P0007 1, P0037 2, P0045 2,
P0046 2, P0047 1, P0049 1, R0032 8):

- In **16 of 17** the continuation converges on S1 ∩ S_other inside S1's
  face and inside the other operand's face, and q1 and q2 both solve as
  distinct points between the bounds. This is Fig. 12 as drawn: the mesh
  intersection runs on S2 and bypasses S1.
- The one exception (R0032, one region) has q1 equal to a bound and the
  continued point outside S1's face — a boundary point at the region's
  end; it stays §4.5.2's.
- The arc on S1 is not small against the region: in P0007, P0037 and
  P0047 `|q1 q2|` is 99 % of the chord between the bounds (the bounds sit
  1e-7 … 2e-2 from the crease crossings); elsewhere 34 – 93 %.
- The dip is small against the mesh: `|p_b p|` is 2.4e-7 on a 3.3e-4
  chord (P0007), 2.6e-3 on 21.2 (P0037), 1.4e-6 on 2.6e-5 (P0047).
- S1 by kind, of the 16: a plane 6 (cylinder caps, a block's side), a
  cone 10 (R0032's gear flanks, P0046, P0049).
- Rotation sweep, the same cases and motions: every region of this kind
  continues and solves q1, q2 the same way, except R0032's one and half of
  C0065's (the continued point leaves the OTHER operand's face; and two
  C0065 regions cross a crease with no neighbour surface — a
  `SurfacePair` edge).

**Mesh — the 16 regions.**

| fact | reading |
|---|---|
| faces of the crossed operand X on the region's points | S2 only, 16 of 16 |
| edge layers between the polyline and the S2 / S1 crease chain | exactly 1, 16 of 16 |
| triangles on a polyline edge | 2 of X and 2 of Y — the full arrangement |
| q1 and q2 on one mesh crease edge | 9 of 16; else 1 – 4 crease vertices between |
| the S1 triangle under p | read in 13: a crease edge in 12, a crease vertex in 1; 3 not found by the flat reading |
| mesh edge length there against the dip | 30 × … 6·10⁴ × (the 12) |

### 17.2 Design — seating q1, p, q2 (paper `:680-689`; Fig. 12 (e))

The paper inserts the three points into the curve and lets §4.4.1 rebuild
the face meshes. Here the curve is the arrangement's own edge chain, so
the seating is a change of the arrangement between the two bounds. With
X the operand whose crease is crossed, Y the other:

**Now** (after §16's collapse to one point m): `S2 far | polyline v0–m–v1
| S2 strip, one triangle deep | crease chain | S1`. Y's two sheets hang on
the polyline.

**After**: `S2 far | crease q1–q2 | S1 cap | curve q1–p–q2 | S1 rest`
between q1 and q2, and the present order outside them. Y's sheets hang on
`v0–q1–p–q2–v1`.

1. **Split** the polyline edges `(v0, m)` at q1 and `(m, v1)` at q2 — the
   §4.3.4 refinement's split (`refine::split_triangle`), every per-triangle
   array in step. New vertices a1, a2. Move m to p. This is all Y needs.
2. **Far side of X** (the S2 triangles round m away from the crease): m
   leaves them. Their lower boundary becomes the crease `a1 – C_mid – a2`,
   `C_mid` the crease vertices strictly between q1 and q2, kept so the
   crease keeps its sampling.
3. **The cap**: the fan from m over `a1, C_mid, a2`, attributed to S1 with
   the far side's label (cap and far side meet across the crease with no
   sheet of Y between them).
4. **S1's side**: the strip triangles round m outside the cap become S1's
   (the two wedges `(x, a1, m)` and `(a2, y, m)`, x and y the crease
   vertices next outside q1 and q2), and S1's own triangles on `C_mid` —
   or on the crease edge `(x, y)` when `C_mid` is empty — take m in place
   of the crease they lose.
5. m's entry position becomes the truncation point p_b on C_b, which is
   what the paper's step is (`:680-684`): the end-of-stage certificate
   then reads `p_b → p`, a step that starts on the crease.

Everything else is what the stage already does to a moved point: the
same-point merge, §4.3.4 on the three new arcs (typed by their face
pairs), the §4.4.1 update, the certificates.

**Transactional.** The seating is planned and applied on a copy of the
mesh and its arrays for one region; any check that fails leaves the
region as §16 leaves it today (declined, §4.5.2's).

**Checks, each a decline.** One point m with exactly two polyline
neighbours after the collapse; exactly one of m's two fans in X touches
the S2 / S1 crease chain; x is on v0's side of q1 and y on v1's side of q2
along the crease; p's continuation inside S1's face and the other
operand's (the census's reading); q1, q2 distinct and between the bounds;
every triangle written has positive area on its surface's normal.

### 17.3 Open, with the measurement that decides each

- **Q-a — ANSWERED (same day): no.** Census of the crease vertex each
  bound shares with its neighbouring region point, as a parameter t along
  q1 → q2 (x wants t ≤ 0, y wants t ≥ 1): both hold in 5 of 16 (P0037 one
  region, P0046 one, P0049, R0032 two). In the other 11 a rung reaches
  past a crossing: one crease vertex serves both bounds and lies beyond
  q2 (P0045 ×2 at t = 9.7, P0047 at 4.8) or before q1 (R0032, −1.8), or
  lies between the crossings (P0046, P0007, P0037, R0032 ×3). In 3
  regions (P0007, P0037 ×2) a mesh crease vertex already stands at q1 or
  q2 to three decimals of t. So steps 2 – 4 of §17.2 cannot be a
  substitution in m's own triangles: see §17.5.
- **Q-b.** Does Stage 5 type the two new junction points and the three
  arcs from the mesh alone? Build P0047's region (k = 1, two planes and a
  cylinder, one crease edge) and read the emitted edges against a build
  refined to ×64.
- **Q-c — counted.** Far-side vertices round the region's points: 0 in
  one region (P0049: S2 is one triangle deep on both sides there), 1 in
  5, 2 – 5 in 10. A single-apex fan is the minority; the far polygon needs
  a triangulation against the crease chain.
- **Q-d.** The dip is below `TAU_MODEL` in none of the 16 (smallest
  2.4e-7) but can be: a cap thinner than the model tolerance is a
  sub-τ feature, §4.3.3's to merge, not a face. Decide the reading before
  wiring.

### 17.4 Increments

1. `seat_across_boundary` as a pure mesh primitive, gated off, pinned on a
   synthetic strip (same edge; `C_mid` of one and of several; a far fan of
   two apexes). **LANDED 2026-12-28, unwired**
   (`stage4_correct/s451_seat.rs`, pins `tests_unit/s451_seat.rs`): the
   §17.5 window, on flat strips — one crease edge, a rung past both
   crossings, one crease vertex between the crossings, the border run
   from either bound. It declines a crossing on a crease vertex and a
   face one triangle deep on both sides. Unpinned: `C_mid` of several, a
   far fan of several apexes, a curved face.
2. Wire for the regions that pass every check, behind the transaction;
   corpus and sweep A/B. **WIRED 2026-12-30 (§18).**
3. The window forms the primitive declines (§18.3): a crossing on a
   crease vertex, a window that is not a disc, a polygon with no
   triangulation on its side. **LANDED 2026-12-30 (§19).**
4. Then one planner for the cone-section records and these (§16 "Next").

### 17.5 The seating as a window re-mesh (supersedes §17.2 steps 2 – 4)

The rungs of the strip do not line up with q1 and q2 (Q-a), so the
triangles to replace are not m's own. The window, on X:

- the crease chain from `x_L` to `x_R`, the ends of the crease edges that
  hold q1 and q2 (a crossing that stands on a crease vertex uses that
  vertex and splits nothing);
- the **strip**: the S2 triangles enclosed by the loop `v0, m, v1`, the
  rung `(v1, r1)`, the crease back to `r0`, the rung `(r0, v0)`, with
  `r0`, `r1` the crease vertices of v0 and v1 at or outside `x_L`, `x_R`;
- the **far fan**: the S2 triangles round m on the other side;
- **S1's first row**: S1's triangles on the crease edges from `x_L` to
  `x_R` and round the crease vertices strictly between q1 and q2
  (`C_mid`); p must lie in their union.

It is replaced by five polygons, each triangulated on its own surface and
checked for positive area triangle by triangle:

| polygon | boundary | surface, label |
|---|---|---|
| strip, left | `v0, a1`, crease from q1 back to `r0` | S2, the strip's |
| strip, right | `v1`, crease from `r1` back to q2, `a2` | S2, the strip's |
| far | `a1`, the far link of m, `a2`, `C_mid` reversed | S2, the far side's |
| cap | `a1, C_mid, a2, m` | S1, the far side's |
| S1 rest | `x_L, a1, m, a2, x_R`, the first row's outer chain reversed | S1, S1's |

Y changes by the two splits and the move alone. A window that is not a
disc, a strip or first row whose labels differ, a polygon with no
positive triangulation, or p outside the first row: decline, as today.

Increment 1 of §17.4 pins this on synthetic strips with the rungs in each
of the measured positions: outside both crossings, between them, one
vertex serving both bounds, a crease vertex on a crossing.

## 18. Fig. 12 wired: truncation, continuation, q1/q2 and the seating (2026-12-30, ledger N90)

### 18.1 The planner (`s451::s451_plan_seat`, called from `s451_plan_domain_repairs`)

A region that meets §16's clause and whose midpoint's step leaves a face
is no longer declined there. With `mid → stepped` the full step and the
crease it crosses read by the certificate's own predicate
(`CreaseCache::fire`):

1. **The crossed face.** Exactly one face of the region fires; it is S2,
   on operand X. The crease names its neighbour (`FaceCrease::face_other`,
   `s_other`) — that is S1; a crease with none declines. X has no other
   face on the region's points.
2. **Truncation** (`:680-683`). The step meets the crease's divider at
   `t = f_pre / (f_pre − f_post)`; that point, taken onto S2 ∩ S1
   (`relocate_onto_implicit_pair`), is `p_b` on C_b.
3. **Continuation** (`:683-686`). From `p_b`, §4.3.2 on S1 and the other
   operand's surface (`relocate_onto_implicit_pair`) gives `p`. It must be
   on both at the certificate band, inside S1's face (`p_b → p` crosses no
   crease of it) and inside the other operand's faces of the region.
4. **q1, q2** (`:688-689`). The three-surface point of S2, S1 and the
   other operand's surface, by Newton from each bound
   (`relocate_onto_implicit_triple`). Along the bounds' chord the order
   must be `v0 < q1 < p < q2 < v1`, each crossing reached from its bound
   inside the region's faces.
5. **Scale.** `|p − mid|` no larger than the bounds' chord (§9's reading).
6. **Q-d answered: an arc below the model tolerance is not seated.**
   `|q1 q2|` or `|p_b p|` at or below `TAU_MODEL·(1 + scale)` declines: the
   three points are one point of the curve by §4.3.3 (`:535-536`), not an
   arc on S1. The band is N56's (signed as d_p; its `(1 + scale)` factor is
   not), and applying it here is a reading of its own. No region measured is
   near it (smallest dip 2.4e-7 at scale 1e-4, band 1.0e-7); pinned on a
   crease 1e-9 inside the curve's crest.

**Which side of C_b is p on — not read by the planner.** The first build
required `mid → p` to cross the same divider. P0047 refuted it: its crease
is a square edge of a block, the divider (the plane through the edge along
S2's normal) is S1's own plane, and p lies in it. For an acute edge p is on
the region's side of it. The side is read from the mesh: the cap
`q1, p, q2` must triangulate positively on S1's own triangles (§17.5), which
a point on the wrong side of the crease cannot.

### 18.2 The apply (`stage4_correct.rs`, after the §16 repairs)

Per region, on a copy of the mesh and its per-triangle arrays: the
region's points collapse onto one (`collapse_vertex_scoped_with_bounds`),
`seat_across_boundary` re-meshes the window, and every triangle on `p`,
`q1` or `q2` is checked non-degenerate (`validate_relocated_triangles`). A
failure discards the copy: the region is as §16 left it, the certificate
fires at the end of the stage, and §4.5.2 refines (`:664-666`). On success
the copy replaces the mesh; q1 and q2 get parameter entries by incidence
(`push_bare`), p drops its S2 entry and is re-inverted
(`VertexParamMap::drop_face`, `move_vertex`); the three are `moved`; and
p's entry position becomes `p_b`, so the end-of-stage certificates read
the step the paper takes, `p_b → p`. A new triangle's `d(T)` is recomputed
on its face (`recompute_tri_bound_from_world`). The same-point merge, the
§4.3.4 refinement of the three new arcs (typed by their face pairs) and
the §4.4.1 update follow, as for any moved point — which is `:632-633`.

### 18.3 Measured (the seven Fig. 12 cases, baseline and wired from two binaries)

| case | regions planned | seated | declined by the mesh | effect |
|---|---|---|---|---|
| P0047 | 1 | 1 | — | the ×2 run emits with 0 failures for 5; adopted one rung earlier |
| P0046 | 2 | 2 | — | the ×2 run's failures 3 → 1 (the one left is a T6 touch elsewhere) |
| R0032 | 6 | 3 | 3 (2 no triangulation, 1 not a disc) | the ×2 run's failures 6 → 3 |
| P0037 | 2 | 0 | 2 (a crossing on a crease vertex) | none |
| P0045 | 2 | 0 | 2 (the window is not a disc) | none |
| P0007 | 1 | 0 | 1 (a crossing on a crease vertex) | none |
| P0049 | 0 | — | — | the planner declines: q2 is past its bound along the chord |

Every case is CORRECT before and after. **Q-b answered: yes.** Stage 5
types the two new junction points and the three arcs from the mesh alone —
P0047's seated ×2 run passes every oracle, the on-surface ones included,
and is the same solid the ×4 run gave. S1 is a plane in P0047 and a cone
in P0046 and R0032, so the seating holds on a curved face.

**Left (increment 3).** Eight regions the mesh primitive declines, by
reason: a crossing that stands on a crease vertex (3: use the vertex, split
nothing — §17.5 says so and the primitive does not do it yet); a window
that is not a disc (3); a polygon with no triangulation on its side of the
crease (2: both on R0032's cone flanks — the ear clipper triangulates
against one averaged normal). And P0049's region, whose bound sits on the
crossing.

## 19. The window read from the mesh: the declined forms (2026-12-30, ledger N90)

§18.3 left eight regions the primitive declined, under three messages. Each
was dumped (window triangles, border, positions) before anything changed.
What the messages hid:

| message (§18.3) | regions | what the mesh showed |
|---|---|---|
| a crossing stands on a crease vertex | P0007, P0037 ×2 | the crossing IS a vertex the crease already has, to 1e-14 of the edge (Stage 1 put a tessellation vertex there); both crossings in every one |
| the window is not a disc | R0032 ×1 | the strip's fan reaches the crease at the chain's end vertex only; one S2 triangle lies between it and the triangle on the crease edge |
| the window is not a disc | P0045 ×2 | the same pinch — and `p` is on S1's surface on the far side of the crease, where S1's face is not (a 60° edge: the midpoint's own target lay past the crease on S2, and its continuation lies past it on S1) |
| no triangulation on its side | R0032 ×1 | `p` on S1's surface on the far side of the crease (the cap was wound backwards) |
| no triangulation on its side | R0032 ×1 | S1's first row is a sliver; grown by its neighbour it is S1's whole width there, 1.0, and `p` is 1.4 in: past S1's far edge, where the next triangle is another face's. No crease of S1 fired on `p_b → p` (a seam of one surface is not in the crease index; the edge's kind was not read) |

So two messages named a window the primitive could not form, and under
them were two different things: windows it should form, and points that
are not in S1's face at all. Neither had to do with a cone flank's
normal (§18.3's guess).

### 19.1 Built (`s451_seat.rs`)

1. **A crossing within roundoff of a crease vertex is that vertex.**
   (`At::Vertex`; within `COLLINEAR_SIN` of the edge's parameter range and
   of its length.) The crease is not split there, no vertex is added, and
   the vertex is the chain's own end: the strip's polygon on that side is
   the border from the bound to it and may be empty. The other operand's
   triangles on the polyline edge are split at the crease vertex, which
   joins their sheets; a sheet triangle that already has it declines.
   `Seated` says which of q1, q2 it added; only those and `p` are
   `moved`, get bare parameter entries and are checked non-degenerate —
   the crease vertex did not move, and its other triangles are the
   relocation's, for the §4.4.1 update.
2. **A strip that reaches the crease only at an end of the chain is
   closed through that vertex.** From the S2 triangle on the chain's end
   edge, round the end vertex, the S2 triangles up to the first one of
   the strip's fan are the strip's. A walk that ends anywhere else adds
   nothing.
3. **S1's part grows across every edge the arc `q1, p, q2` crosses**
   (each triangle's own plane), at most `MAX_WINDOW_GROWTH = 16`
   triangles. It makes item 4 a reading of S1's face and not of its first
   row; no corpus region seats by it (R0032's sliver row grows by one
   triangle and `p` is past that too).
4. **`p` must lie in one of S1's triangles of the window.** This is the
   reading §18.1 left to "the cap must triangulate": said once, before
   any polygon is built, with its own message. It declines `p` on the far
   side of the crease and `p` past S1's far edge alike — in both the
   continuation left S1's face and "after crossing boundaries the
   optimization still fails" (`:664-666`), which is §4.5.2's.
5. **A sheet triangle on both polyline edges is triangulated as the
   polygon `v0, q1, p, q2, v1`.** The edge split cut its corner
   `q1, p, q2` off; where the arc on S1 is straight (a plane's section of
   a plane: P0007, P0037) that corner has no area. The polygon is ear-
   clipped about its own normal; one with no area declines.

Pins (`tests_unit/s451_seat.rs`, 15): a crossing on a crease vertex takes
the vertex; two crossings on crease vertices add no vertex; the strip
closed through the end vertex; the first row grown across the crossed
edge, and declined when there is nothing to grow into; the sheet polygon
on a straight arc; a point above the crease declined by item 4.

### 19.2 Measured

One release build against increment 2's (§18), single cases with the
§4.5.1 and §4.5.2 traces, then the corpus and the sweep.

| case | regions planned | seated (§18 → now) | declined by the mesh | the natural run's failures |
|---|---|---|---|---|
| P0037 | 2 | 0 → 2 | — | 6 → 1 (the four certificate fires and the illegal intersection go; a missed intersection elsewhere stays) |
| P0007 | 1 | 0 → 1 | — | 4 → 2 |
| R0032 | 6 | 3 → 4 | 2: `p` outside S1's triangles (one past the crease, one past S1's far edge) | 22 → 20 |
| P0045 | 2 | 0 | 2: `p` outside S1's triangles (past the crease) | unchanged |
| P0046 | 2 | 2 | — | unchanged |
| P0047 | 1 | 1 | — | unchanged |
| P0049 | 0 | — | — | the planner declines (§18.3) |

- **Corpus 360C / 0W / 9E / 5EE / 0T; `results.json` byte-identical.** 10
  regions seat, 4 decline, every decline with item 4's message. Each of
  the seven cases adopts at the rung it did and gives the same solid
  (geometry hash).
- **Rotation sweep** (373 cases × reference + 4 motions, R0025 out):
  1,389 OK / 97 ERR / 6 DIFF, all 1,865 lines identical to §18's build.
  Over its builds 51 regions seat (32 before: + P0037 10, P0007 5,
  R0032 4) and 27 decline (43 before): C0065 8, P0045 8, R0032 11.
- A corpus-wide trace of the planners (one `single_case` run per case,
  every rung): the recorded-failure planner `s451_plan_repairs` plans 41
  regions in 10 cases (P0005 23, R0003 12, P0009 6, P0008 5, R0004 4,
  P0015 3, R0049 2, C0065, P0029, P0045) and declines 6: four at an open
  chain end (P0015 ×3, P0029 — no second bound, §4.5.2's by `:664`) and
  two on a surface pair that is not cone + plane (C0065, P0045). Its own
  "the midpoint's step leaves its face" decline does not occur.

### 19.3 Left

1. **One planner** (§17.4 item 4). The recorded-failure planner is cone +
   plane and torus only; its two corpus declines on another pair are the
   measured customers, both CORRECT today through §4.5.2. Its step that
   leaves a face would go to `s451_plan_seat`; no corpus run takes that
   branch.
2. **`p` past S1.** The four declines are regions where the continuation
   leaves S1 again. The paper's Fig. 12 has one boundary; these are
   §4.5.2's (`:664-666`), and stay so.
3. The owner's two readings (§18.1: the side of C_b read from the mesh —
   now item 4's "in one of S1's triangles"; the arc below the model
   tolerance).

## 20. One planner (2026-12-30, ledger N90)

§19.3 item 1. The paper has one first strategy (`:652-660`, `:676-689`);
it does not ask how a failure was collected. The code had two planners:
`s451_plan_domain_repairs` for a relocated point that left its face (every
surface pair, Fig. 12 for a midpoint that leaves a face), and
`s451_plan_repairs` for the failures the relocation recorded — a
cone + plane arm that walked its own conic chain, a torus arm for one
unattributed vertex with a two- or three-surface solve, and a decline on
every other pair.

### 20.1 Built

- `s451_plan_region` is the first strategy for one region: its points, the
  converged points that end it, and the §4.3.2 step of its curve. It is
  the body `s451_plan_domain_repairs` ran per region, unchanged; both
  collections call it.
- `s451_plan_repairs` forms each recorded failure's region on the
  intersection polyline (`IsectGraph::cp_span`, the walk the other
  collection uses) and plans it there. A region whose midpoint's step
  leaves a face is a Fig. 12 plan. A decline sends that region's
  failures to §4.5.2 (`:664-667`; §21).
- The cone + plane arm, the torus arm, its three-surface solve at a
  boundary vertex and `s451_constraint_surfaces` are deleted. A point in
  two faces of one operand is a boundary point and has no first strategy
  (`:635-638`): the region planner declines it by the faces its triangles
  come from.
- At the recorded-failure site the seats are applied first, all on one
  copy of the mesh (`s451_seat_on`, `s451_seat_record`, shared with the
  other site); a seat the mesh does not take is a decline of its region
  (§21).

### 20.2 Measured

Print-only first, both planners in one release build over the 374 cases:
on all 42 regions the old planner planned (P0005 18, R0003 11, P0009 5,
P0008 4, R0004 3, R0049 1) the region planner gives the same survivor and
the same point; it declines where the old one declined (P0015 and P0029 at
a boundary point; P0045 with `q1, p, q2` out of order between the bounds);
and it plans Fig. 12 on C0065's two regions, which the old one refused as
"not cone + plane". The torus arm planned nothing in any case.

Switched: corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical
to §19's build; 10 regions seat and 5 decline at the mesh (the fifth is
C0065's recorded-failure seat, which then refines as before). Rotation
sweep: all 1,865 lines identical. Pins `tests_unit/s451_domain_region.rs`
(four on `s451_plan_repairs`).

### 20.3 Left

1. The owner's two readings (§18.1).

## 21. Region by region (2026-12-30, ledger N90)

§20.3 item 1. "For each erroneous region" the paper tries the first
strategy, and "if such bound cannot be found or after crossing boundaries
the optimization still fails" it refines (`:659-667`). The choice is the
region's.

### 21.1 Built

- `s451_plan_repairs` returns `S451DomainPlans` for every recorded
  failure: the plans of the regions that meet the clause, and in
  `declined` the recorded failures of the regions that do not.
- The stage seats each Fig. 12 region on a copy of the state the regions
  before it left. A seat the mesh refuses spoils only its copy; the
  region's points join `declined`.
- With `declined` empty the plans are applied as before (the seated copy,
  then the midpoint repairs). Otherwise nothing is applied: only the
  declined failures are recorded as §4.5.2 sites
  (`record_collected_spans(…, Some(&declined))` — the spans are still
  measured against every failure, so a declined region ends where it did)
  and the first of them is the stage's error.

### 21.2 Measured

Corpus 360C / 0W / 9E / 5EE / 0T, `results.json` byte-identical. Six
relocations have a declined region (P0015 ×3, P0029, P0045, C0065); in two
of P0015's, four and two other regions are planned beside it, and its
natural build records 4 failures for 8. Rotation sweep: all 1,865 lines identical; over its builds 22 relocations
have a declined region, ten of them (P0015's five builds, two each) with
regions planned beside it — 31 in all.

### 21.3 Left

1. The answered regions are planned again on the next rung, because the
   refinement rebuilds the meshes: §4.5.2's locality (N62, roadmap L3).
2. The owner's two readings (§18.1).

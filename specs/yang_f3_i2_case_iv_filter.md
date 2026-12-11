# F3 I2 — Case IV is filtered, not refined (ledger N68)

Status: DESIGN; the §3 reading SIGNED by the owner 2026-12-10. Roadmap F3 item I2.
Supersedes the I2 paragraph of `specs/yang_442_classify_after_update.md` §5
where they differ (that paragraph was written before §2 below was measured).

## 1. The paper

- §4.2.1 (`refs/text/yang2025_hybrid_boolean.txt:436-448`) names five cases
  of mesh detection against surface intersection. Case IV: "the meshes
  detect intersections that do not exist in surfaces". "Case III and Case
  IV can be filtered by the distance threshold d_ε and our
  optimization-based intersection line computation, respectively. Case V
  is handled by further correction of curve topology and locally increasing
  discretization resolution."
- §4.3.3 (`:528-531`): "For both methods, if there is no solution in one of
  the two parametric domains, we regard it as a solving failure and rule
  out the aforementioned Case IV where the meshes detect intersections that
  do not exist between the surfaces."
- §4.5 (`:656-666`): failures bounded by converged points go to §4.5.1;
  "if such bound cannot be found or after crossing boundaries the
  optimization still fails, we increase the mesh resolution locally"
  (§4.5.2, whose region is bounded by converged points p_f, p_b).

So Case IV is answered by the optimizer (filtered), and only Case V by
refinement. The paper does not say how the mesh pieces a filtered curve
split are put back together; that half is ours to design (§4).

## 2. What happens today (measured 2026-12-10)

Two customers, the same shape: a coaxial tube whose wall is thinner than
the chord sag, so the two cylinders' meshes cross although the surfaces
never meet.

| Case | Natural run | ×2 | ×4 | ×8 | ×16 | Outcome |
|---|---|---|---|---|---|---|
| C0117 (corpus) | 36 failures | 72 | 144 | 288 | 0 | CORRECT, adopted at the ceiling |
| `s434_typed_rim_seam_mint::a_1e5_coaxial_wall_stops_loudly_at_the_refinement_ceiling` (1e-5 wall, r = 0.5) | 36 | 72 | 144 | 288 | 576 | `RefinementExhausted` (pinned) |

- The failures are `IllegalIntersection` (the §4.4.1 update refuses the cap
  patches: their cycles cross in the plane chart) and `OffSurfaceVertex`.
  They double with every doubling: refinement adds more of the same
  phantom, it does not shrink it, until the sag drops below the gap.
- The §4.3.3 phantom census (`YANG_433_PHANTOM`) sees every phantom corner
  and judges none of them: 24 of 24 claims at density 1 (192 of 192 at
  ×8) are `CURVED-EDGE`: the claiming edge is the cap circle, and
  `certify_phantom_loops` declines a curved edge (N68 layer 2). The
  certificate's closed-loop rule (N68 layer 1) never gets to run.
- C0117 is CORRECT only because ×16 happens to clear its gap; the paper
  answers it at density 1.

## 3. The reading to be signed

A mesh intersection curve on which the §4.3 solve finds no solution in the
two faces' domains at ANY of its points (no converged point, so §4.5.1 has
no v0, v1 and §4.5.2 no p_f, p_b) is Case IV and is filtered: the curve is
not an intersection of the result. A curve with at least one converged
point is Case V and goes to §4.5 as today.

The distinction is the paper's own (§4.2.1 sends Case IV to the optimizer
and Case V to refinement); the "no converged point" test is how the two
are told apart without a constant. The risk is a genuine intersection the
solver misses at every point of a curve; the guard is that the solve is
seeded from the mesh point, which lies within d_ε of the surfaces, so a
real intersection within the faces is inside the solver's basin. The
certificate stays exact where it can be (a curve × surface solve with no
root on the edge's arc, N68 layer 2).

### 3.1 The unit is a surface-pair run (D1 census, 2026-12-10)

The §4.3 solve is per surface pair (S_A, S_B) (`:478-531`), so "a curve" in
the reading is a run of A×B mesh intersection edges carrying one pair: one
surface of A the other input does not carry, one of B likewise (a shared
coplanar plane is not a pair). Measured: grouping by connectivity alone
never fires, because the phantom pieces hang off real curves. In C0117 each
cylinder×cylinder phantom is a 3-vertex run whose two ends sit on the real
plane×cylinder circles where B's cylinder crosses A's caps (N68 layer 1, the
"phantom bump on a real curve"). By pair, the census
(`stage4_phantom::census_solve_components`, `YANG_433_PHANTOM` prints,
`YANG_I2_CENSUS_LOG` appends per `ASSAY_CASE`) reads:

- C0117: 12 cylinder×cylinder runs at density 1 (24 / 48 / 96 at ×2 / ×4 /
  ×8), none with a vertex on both cylinders; the smallest miss is 1.000e-4,
  the wall's gap. Every plane×cylinder run is on both surfaces to 5.6e-17.
  The adopted ×16 build has no Case-IV run.
- Corpus (359C / 0W / 10E / 5EE / 0T, unchanged): 185 cases reach the census
  site; C0117 is the only case with a Case-IV run (180 runs over its rungs,
  all cylinder×cylinder).

This is the signed reading applied at the paper's grain, not a new one.

## 4. Design (after the sign-off)

- **D1. Census (built, print-only, §3.1).** Each surface-pair run, with
  how many of its vertices lie on both surfaces within d_p. The curved-edge
  claim certificate (N68 layer 2) is not needed for the filter: the run's
  solve verdict is the paper's test.
- **D2. Run-level filter.** A surface-pair run none of whose vertices the
  solve put on both surfaces is Case IV and is removed from the
  intersection; its end vertices stay on the real curves they sit on. A run
  with a converged vertex is Case V (§4.5).
- **D3. Put the mesh back.** On the whole arrangement (classify-after-update,
  F1): merge the patches the filtered curve separated, label the merged
  patch by one ray from a triangle away from the curve, keep by the op.
  The sliver where the chord meshes cross is inside the merged patch; the
  §4.4.1 update re-meshes the merged patch from its own boundary on its
  surface, so the crossing chords are not in the output.
- **D4. Retire.** C0117 adopts at density 1; the pin's `RefinementExhausted`
  becomes the correct tube (restated, not deleted). N68 resolves with D1–D3.

## 5. Measurements each step owes

Corpus held (WRONG = 0), the rigid-motion sweep, the always-on harness, the
rewrite tier, and the census of §4 D1 before D2 moves anything.

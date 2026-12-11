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

## 4. Design (after the sign-off)

- **D1. Judge curved-edge claims.** The claim "edge E pierces surface S
  here" is refuted when the exact solve of E's curve against S has no root
  on E's arc within the faces' domains. Built on the ParamSurface interface
  (no surface-type enumeration in the rule). Census first: C0117, the pin,
  the corpus, the sweep — every claim's verdict, before any behaviour moves.
- **D2. Curve-level filter.** A connected component of A×B intersection
  edges every vertex of which failed the solve (refuted claim, or
  `OffSurfaceVertex` with no converged neighbour) is Case IV. Open
  components are allowed when every vertex fails (N68 layer 1: a phantom
  bump on a real curve stops at the first converged vertex, and the rest is
  §4.5's).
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

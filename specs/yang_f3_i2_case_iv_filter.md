# F3 I2 — Case IV is filtered, Case V is refined (ledger N68, N67)

Status: the §3 reading SIGNED by the owner 2026-12-10. The filter has no
measured customer (§5). Its two named customers, C0117 and the 1e-5 coaxial
wall, are Case V and are answered by the §4.5.2 loop once its ceiling lets
it run (§4). Roadmap F3 item I2.

## 1. The paper

- §4.2.1 (`refs/text/yang2025_hybrid_boolean.txt:436-448`) names five cases
  of mesh detection against surface intersection. "Case IV the meshes
  detect intersections that do not exist in surfaces; and Case V both the
  meshes and surfaces intersect, but the intersected mesh patches do not
  correspond to the intersected surfaces." "Case III and Case IV can be
  filtered by the distance threshold d_ε and our optimization-based
  intersection line computation, respectively. Case V is handled by further
  correction of curve topology and locally increasing discretization
  resolution."
- Fig. 8's caption (`:471-473`): "In the last case, the red and blue curves
  represent adjacent surfaces. The two blue surfaces do not intersect, but
  their meshes do."
- §4.3.3 (`:528-531`): "For both methods, if there is no solution in one of
  the two parametric domains, we regard it as a solving failure and rule
  out the aforementioned Case IV where the meshes detect intersections that
  do not exist between the surfaces."
- §4.5 (`:640-645`): "intersection appears on mesh patches that do not
  correspond to the two surfaces, the optimization often fails … this
  problem occurs when insufficient discretization resolution cannot provide
  a proper initialization for optimization."
- §4.5 (`:650-670`): failures bounded by two converged points on the same
  surface go to §4.5.1; "if such bound cannot be found or after crossing
  boundaries the optimization still fails, we increase the mesh resolution
  locally and re-optimize … The above procedures are repeated if
  optimization failure persists. The algorithm is guaranteed to terminate
  since the mesh intersections converge to the spline surface intersections
  under refinement."
- §4.5.2 (`:659-663`): "the erroneous region is bounded by two successfully
  optimized points p_f and p_b on boundary curves belonging to different
  patches. The intersection curve segment C_p between p_f and p_b …".

So Case IV is answered by the optimizer (filtered) and Case V by §4.5. The
paper does not say how the mesh pieces a filtered curve split are put back
together; that half is ours to design (§5).

## 2. The coaxial tube (measured)

Two builds of one shape: a boss of radius 0.5 (z 0…2) bored coaxially
(z −1…3), leaving a wall thinner than the chord sag. The cylinders never
meet; their meshes cross.

| Build | Natural run | ×2 | ×4 | ×8 | ×16 | ×32 | ×64 |
|---|---|---|---|---|---|---|---|
| C0117 (1e-4 wall), as authored | 36 failures | 72 | 144 | 288 | 0 | | |
| C0117 under each of four rigid motions | 36 | 72 | 144 | 288 | 160 | 0 | |
| `s434_typed_rim_seam_mint` 1e-5 wall | 36 | 72 | 144 | 288 | 576 | 1,152 | 0 |

- The natural meshes are a 10-gon (the boss, sag 2.4e-2) and an 8-gon (the
  bore). A rung doubles the rim count, so the sag falls by four, and the
  crossing clears when the boss's sag is below the wall: 9.6e-5 at ×16 for
  the 1e-4 wall, 6.0e-6 at ×64 for the 1e-5 wall. Turned, C0117 still has
  160 failures at ×16 and clears one doubling later.
- The failures are `IllegalIntersection` (the §4.4.1 update refuses the cap
  patches: their cycles cross in the plane chart) and `OffSurfaceVertex`.
  They double with each doubling until the sag is under the wall, then
  there are none: a step function of density (N67).
- The §4.3.3 phantom census (`YANG_433_PHANTOM`) sees every phantom corner
  and judges none: 24 of 24 claims at density 1 are `CURVED-EDGE`.

## 3. The reading (signed)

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
real intersection within the faces is inside the solver's basin.

### 3.1 The unit is the connected curve, not the surface-pair run

A curve here is a connected mesh intersection curve. Its pieces by surface
pair are finer than the reading: a piece with no converged point of its own
pair, ending on converged points of a neighbouring pair, has its v0, v1
and its p_f, p_b, and is §4.5.2's C_p (§4).

The D1 census (`stage4_phantom::census_solve_components`, `YANG_433_PHANTOM`
prints, `YANG_I2_CENSUS_LOG` appends per `ASSAY_CASE`) prints each
surface-pair run with how many of its vertices lie on both surfaces within
d_p. Over the corpus, 185 cases reach it and C0117 alone has a run with
none (12 at density 1, all cylinder×cylinder, the smallest miss the wall's
1.000e-4); over the rigid-motion sweep, only C0117's five builds. By
connected curve no build in either has a curve with no converged point.

## 4. C0117's runs are Case V, and the loop answers them

`stage4_phantom::census_case_iv_structure` (print-only, `YANG_433_PHANTOM`)
prints what such a run separates: its edges, the triangles on each by
(operand, face, Stage-2 patch, inside bits), and the other incidence edges
at its ends. C0117 at density 1:

- Each of the 12 cylinder×cylinder runs goes from the boss's bottom rim to
  its top rim, bowing 2.4e-2 inside both cylinders at mid height. Each end
  is a rim vertex of the boss (two `A:Plane, A:Cylinder` edges) that also
  ends one `A:Plane × B:Cylinder` piece of the circle the bore cuts in the
  cap. Those end points converge, onto that circle.
- The bore's circle on each cap is six pieces with six gaps: where the
  bore's 8-gon pokes outside the boss's 10-gon, no mesh edge follows it.
- The bore's lateral is six patches inside the boss and ONE patch outside
  it, of 17,692 triangles: the part below the boss, the part above it, and
  the six slivers between, joined through the gaps.

This is Fig. 8's last picture: the two cylinders (blue) do not intersect
and their meshes do, and the cap next to the boss's cylinder (red) is the
surface the bore does intersect. Each run is the C_p of §4.5.2, bounded by
converged points on the boss's two rims. By §3 as signed it is Case V.

Filtering the runs would not build the tube either. With the 12 runs gone
and the patches merged across them, the bore's lateral is one patch, which
no single ray can label (outside the boss below it, inside within its
height); the circle that would divide it is not in the mesh.

The paper's remedy for Case V is refinement, repeated until the failures
are gone. Measured with the loop's ceiling raised (first rung unchanged, so
a build that adopts at or below ×16 takes the same path):

| Build | ceiling 16 | ceiling 64 |
|---|---|---|
| C0117 as authored | adopted at ×16 | identical |
| C0117, four rigid motions | `RefinementExhausted` ×4 | adopted at ×32; exact volume 6.2825569886e-4 each, the unmoved body's to 12 digits |
| 1e-5 wall pin | `RefinementExhausted` | adopted at ×64 (39 s, 0.5 GB) |
| F0064 (the corpus's open ERROR row) | `RefinementExhausted` at 36 s | SUPPORTED_CORRECT, adopted at ×64 (446 s CPU, 3.1 GB) |
| C0107, C0108, C0109, P0026 (loud by design) | ERROR in 1–7 s, 0.1 GB | ERROR in 22–41 s; 1.4, 1.8 and 1.0 GB on C0107, C0109 and P0026 (C0108's peak unread) |
| R0023, F0055, C0046, C0111, C0113 | ERROR | identical (none reaches the ceiling) |

At a ceiling of 128 the four loud cases cost 67–86 s and 3.8–5.4 GB each,
past the wasm32 address space, and convert nothing more. So the ceiling is
`FACE_REFINE_MAX = 64`, with the certificate's first rung held at
`FIRST_RUNG_MAX = 16` (ledger N67). The locality of §4.5.2 (roadmap L3,
N62) is what makes a deeper climb cheap; the ceiling is revisited with it.

## 5. What the filter is left with

A connected curve with no converged point: a closed phantom loop away from
every real curve. For that shape the design stands.

- **D1. Census (built, print-only, §3.1, §4).**
- **D2. Curve-level filter.** A connected curve none of whose vertices the
  solve put on both surfaces is removed from the intersection.
- **D3. Put the mesh back.** On the whole arrangement (classify after
  update, F1): merge the two patches the filtered loop separated on each
  face, label the merged patch by one ray from a triangle away from the
  loop, keep by the op. The sliver where the chord meshes cross is inside
  the merged patch; the §4.4.1 update re-meshes it from its own boundary on
  its surface. A closed loop does separate two otherwise correct patches,
  which the open runs of §4 do not.
- **D4. Retire `certify_phantom_loops`' STOP** (N68 layers 1–2) for the
  filter.

No corpus case, sweep build or pin has such a curve by the solve's verdict
(§3.1), so D2–D4 are not built: a mechanism with no customer cannot be
measured (roadmap §4). The first build that shows one is their customer.

## 6. Measurements each step owes

Corpus held (WRONG = 0), the rigid-motion sweep, the always-on harness, the
rewrite tier, and the census of §5 D1 before D2 moves anything.

# F4 — an intersection edge is typed after its points converge

Roadmap F4 (`docs/yang_faithfulness_roadmap.md`), ledger N7 with N11, N39,
N45 and N46. Code: `crates/yang-rs/src/stage3_ssi.rs`
(`converge_onto_pair`, `type_after_convergence`,
`build_intersection_curves`). Tests:
`crates/yang-rs/src/tests_unit/s43_type_after_convergence.rs`.

## 1. The paper

§4.3 (`refs/text/yang2025_hybrid_boolean.txt:521-534`) takes the
intersection points of the two meshes and optimizes each onto the two
surfaces: the geometric method where the point is on an intersection loop
of the meshes (§4.3.2, `:493-505`), Newton's method where the tangent
planes are parallel (§4.3.3, `:518-527`). "If the distance between the two
points converges to zero during the optimization process, an accurate
intersection point is found that lies on both S_A and S_B." "If there is no
solution in one of the two parametric domains, we regard it as a solving
failure" (`:528-532`). The optimization stops at `d_p = 10⁻⁷` (`:535-537`).

Nothing in §4.3 tests a mesh position against a band. The mesh says where
to start; the surfaces say where the point is.

## 2. What Stage 3 did

Stage 3 names, for each intersection edge of the arrangement, the
closed-form curve of its two surfaces it lies on (N7: the curve is
`ssi_rs::intersect`'s, not a traced polyline). It chose among the returned
curves from the arrangement's own positions:

- a membership band around each candidate, the owner's `d_ε` multiplied by
  a factor per pair of surface kinds — a sphere section's projection
  (N11), `1 / sin α` for a cone and a plane (N39), an exact form for a
  cylinder's generators (N46), a per-point form for two cylinders — with no
  bound where the surfaces are tangent;
- where two candidates were both inside the band, the edge's direction
  against each candidate's tangent with a 0.1 cosine margin, then two
  position rules for lines only (parallel generators; generators crossing
  at an apex, N45).

Each was a `DELEGATED` reading. Each enumerates surface kinds or curve
kinds inside a general rule.

## 3. The mechanism

`converge_onto_pair(p, S_A, S_B)` optimizes a point onto the two surfaces
and reads nothing else: `relocate_onto_implicit_pair` is the geometric
method (the least-norm step onto the line of the two tangent planes; at a
point tangency it hands to the tangency Newton, as before), and where that
has no step — parallel tangent planes along a line —
`solve_parametric_pair_newton` is the paper's Newton on
`D(u, v, s, t) = S_A(u, v) − S_B(s, t)` (App. C). No solution is `None`.

`type_after_convergence(returned, S_A, S_B, points)` converges the edge's
points and returns

- `Curve(i)` — exactly one returned curve holds every converged point
  within `d_p` at the point's magnitude;
- `NoSolution` — the optimization has no solution from one of them;
- `HeldBy(n)` — the points converged and `n ≠ 1` curves hold them all.

`build_intersection_curves` takes `Curve(i)` and stops loudly on the other
two with the error it had (`AmbiguousCurve { candidates, matched }`, a T1
failure for the §4.5.2 loop). The on-both-surfaces gate before it and the
provenance arms around it are as they were: the points read are the edge's
two endpoints, or the one witness endpoint of a provenance-confirmed edge.

Deleted from Stage 3: the band closure and its four factors, the direction
rule, the two line-only position rules, the sphere radius carried for the
band. `curve_contains_point`, `surface_pair_point_amplification`,
`curve_tangent_at` and `select_disjoint_parallel_line` are test-only now:
the band reading the unit tests compare the converged typing against.

A point where two branches cross is held by both; the edge's other point
says which branch the edge is on. An edge with a point on each branch is
held by neither, and an edge with both points at the crossing by both:
both stop.

## 4. Measured before it was built

Print-only, in one scratch binary beside the band reading, over the whole
corpus on the landed Stage 1 (every density rung of every boolean:
23,182,163 edges).

| converged typing against the band reading | edges |
|---|---|
| both points converge by the geometric method, one curve holds them, the curve chosen today | 23,152,734 |
| a line of tangency: the geometric method has no step; with the paper's Newton both points converge and the curve chosen today holds them (`R0081` 27,242, `P0026` 1,642, `F0060` 249, `F0055` 32, `F0075` 18, `C0056` 2) | 29,185 |
| one curve holds the converged points where the band reading stops (`R0019` 104, `R0044` 100, `R0074` 12, `P0045` 2 — rungs the §4.5.2 loop then refines) | 218 |
| one point on each of two branches, the band reading chooses one (`F0059`) | 16 |
| no solution from one point where the band reading chooses the one candidate (`P0026`) | 4 |
| both stop (`C0109` 5, `F0088` 1) | 6 |
| a curve other than the one chosen today | 0 |

The direction rule decides 423 edges today that distance to the
arrangement's own positions cannot (all beside a crossing of two ellipses:
`F0056` – `F0060`, `C0058`); the converged points decide all but the 16.

## 5. What it leaves

- **Stage 4 derives the line again, and its bands say how far a vertex
  may travel.** The line relocation (`stage4_correct.rs`, the
  `Curve::LineSegment` arm) re-runs the closed form and reads its line
  with `type_after_convergence` on the same two endpoints — the same
  function on the same points as Stage 3, not Stage 3's answer carried.
  It has to be the same reading: with Stage 3 converted and that site
  still choosing by a band on the mesh positions, two parallel cylinders
  touching along a line stopped there under three rigid motions the
  corpus does not hold (`C0043` motions 1 and 2, `C0056` motion 3 — a
  chord point beside the line of tangency is 5.5e-2 from it), found by
  the rotation sweep after the corpus, seed 6 and every tier had passed.
  The crossing-line position rule has no reader left (N45 RESOLVED), nor
  has the cone∩plane factor (N39 RESOLVED). What stays: the generator
  band as the line loop's travel budget (N46), the circle relocation's
  guard on a sphere section (N11), and the per-point factor that gates
  the ellipse relocation of two cylinders. Those are §4.5.1's question —
  did the step leave its region — asked as a distance, and are F3's.
- **The parametric domain is not read.** The paper's solving failure is
  "no solution in one of the two parametric domains". The converged point
  is not tested against its faces here (matrix `4.3-14` stays PARTIAL): T2
  and T9 read a step that left its face after Stage 4, as before.
- **An edge of no length.** With the band family on the §4.1 grid
  (`specs/yang_f5b_stage1_one_cdt_per_face.md` §5c) the arrangement leaves
  edges 1e-15 long where two grids' rulings cross within roundoff, at a
  crossing of two branches: both curves hold both points. Its two points
  are one point by Fig. 11(b)'s threshold as the owner ruled it
  (2026-11-25), and such an edge is no edge of a curve. No build of the
  landed Stage 1 has one; the rule lands with its customer, F5b's
  increment 3.
- **A chain of chord points beside a line of tangency** (`C0056` on the
  §4.1 grid, measured on a scratch build with this typing at both
  stages): twelve points of the arrangement run beside the tangent
  generator of the two internally tangent cylinders, up to 0.07 from it.
  Each converges onto the line and its edge is typed; the line loop then
  refuses each move as farther than its travel budget
  (`OffCurveBeyondChordBand` × 13), and the §4.5.2 loop climbs to its
  ceiling on one `DegenerateTriangle` per rung. The landed Stage 1 has no
  such chain: its tangency mint puts a ruling of each cylinder on the
  generator. What the chain is on the grid — Fig. 8's phantom beside a
  tangency, or twelve points §4.3.3 removes as "too close to another
  point on the same loop" — is unread; it is F5b increment 3's, with the
  band family.

## 6. Readings the paper leaves to us (UNSIGNED)

1. **`d_p` at the point's magnitude.** The paper's `10⁻⁷` is stated for
   its own models; a curve holds a converged point within
   `10⁻⁷ · (1 + |q|∞)`.
2. **The closed form names the curve.** The paper has no curve to name;
   its intersection is the polyline of converged points. Naming the
   closed-form curve the converged points are on is N7's substitution,
   signed 2026-06-02, read here after convergence instead of before.
3. **Both ends decide.** A curve is the edge's when it holds both
   converged endpoints. The paper orders points along a loop and has no
   edge to type.

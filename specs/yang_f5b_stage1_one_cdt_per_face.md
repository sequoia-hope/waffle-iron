# Yang §4.1 — Stage 1 as one parameter-domain triangulation per face (roadmap F5b item 3; ledger N5, N61, N88, N93, N106)

## 1. What the paper prescribes

All line numbers are `refs/text/yang2025_hybrid_boolean.txt`.

- **The rule** (`:316-321`): "we create two triangles from the four corner
  control points, i.e. △p00 p0n pm0 and △p0n pm0 pmn, as an initial
  discretization of the surface. If the distance from the Bézier patch to
  these two triangles exceeds d_ε, it is subdivided into four sub-patches
  until the tolerance is fulfilled, while the mesh is updated throughout."
- **The test** (`:348-361`, Fig. 3; Theorem A.2 `:1193-1201`): the four
  corners are projected onto the plane through the four edge midpoints. If
  the projected quadrangle □w0 w1 w2 w3 is convex, the control points are
  held within ω of it, the quadrangle is within d of the two triangles, and
  the sub-patch passes when ω + d < d_ε. If it is concave (`:361-369`,
  Fig. 4), Theorem A.1 is applied with one of the two triangles.
- **Uniform** (`:375-383`): "Each iteration of our method increases the
  mesh density by 2×"; adaptive meshing is set aside for its "combinatorial
  problems caused by the unstructured discretization". Vertices are sampled
  from the refined patch, "so the u-v parameters for each vertex can be
  assigned accordingly" (`:371-374`).
- **Trimmed faces** (`:294-296`, `:397-407`): "discretize each surface
  patch independently without considering its neighbors, re-sample the
  boundary curves, and reconstruct the triangulation around the
  boundaries"; "for each boundary curve, apply … CDT … to retriangulate the
  two adjacent surfaces around the boundary, and remove the trimmed area".
- **d(T)** (`:354-390`, Fig. 6): for a triangle with a boundary sample, the
  control-net distance of the sub-patch over its covering rectangle;
  d_ε(T) = d_ε for an inner triangle, d(T) otherwise.
- **d_ε** = 10⁻² · d of the model's AABB (`:391-395`; ledger N85, spec
  `yang_41_deps_from_bbox.md`).

## 2. Stage 1 today

Two layers (`crates/yang-rs/src/stage1_tessellate.rs`, entry
`BRep::from_topology_with_rim_overrides`):

1. **Boundary chains**, one per B-Rep edge, shared by both incident faces:
   circles on ONE rim count N per operand, ellipses, hyperbolas and
   surface-pair curves on their own bounds, line segments with injected
   points. Rim overrides, junction mints, `min_n_seg` and the §4.5.2 loop's
   per-face factor k all act here. Every agreement between faces and
   between operands (shared samples, Stage 0's identical overlay meshes,
   coaxial propagation) lives in this layer.
2. **A per-face dispatch** of twelve paths: planar fan / CDT / cap; the
   uniform cylinder tube, the azimuth zipper, the partial strip and the
   chart CDT (with the universal cover and the ribbon); the cone's apex
   fan, frustum band, strip and boundary-only chart; the whole-sphere
   lat/lon grid; the torus's structured grid and UV-CDT patch.

Two loops wrap the pass (the chart-crossing re-run and the self-contact
guard, N88), and every triangle gets d(T) afterwards (`BRep::tri_dt`).

§4.1.2's "re-sample the boundary curves" is layer 1; §4.1.1 is what layer
2 stands in for. Converting layer 2 alone keeps every cross-face contract.

## 3. What reads Stage-1 structure

These are the places a mesh with interior rows or a different diagonal
breaks, found by reading the consumers:

- **Coincident-cylinder Stage 0** buckets a lateral's vertices by axial
  level and declines unless there are exactly two rings
  (`stage0/cylinder.rs`, `STAGE0_NONE reason=ring_count`). Interior rows
  would silently take a cylinder pair out of Stage 0.
- **`disc_rim_ring`** (`stage0/frame.rs`) reads a cap's ring as its fan's
  vertices minus the centre; **`edge_split_curved_face`**
  (`stage0/mesh_build.rs`) needs each split generator to be a mesh edge.
- **The §4.3.3 generator mint** (`boolean/tangency.rs`) inserts
  equal-azimuth samples on both rims so the tube strip joins them by a
  ruling edge. In a CDT that edge is a constraint; the constraint channel
  exists for planes only.
- **Coaxial propagation** (`boolean/rim_junction.rs`) exists because
  strips pair ring for ring.
- **kernel-v2's seam recovery** pairs rims that keep the Stage-1 lattice.
- **The d(T) refusal** (N106) takes its budget and seed spacing from the
  Stage-1 triangles of the patch (`stage4_patch_chart::domain_chart`).
- **Pins:** the two pipeline-mesh volume pins of N106, and the STEP
  fixtures compared byte for byte.

## 4. Fit of the F2 / F5a pieces

`stage4_patch_chart::domain_chart` charts a patch on its surface's
parameter domain and the §4.4.1 update triangulates it. Its classes cover
whole faces (a bounded patch, a band in u or in v, a cap round an apex, a
zone round the poles, a whole torus). What is reusable as it is: the CDT
with interior points, seeds lifted by `eval` and returned as new vertices,
the per-triangle bounds, the degenerate-edge handling.

What is not: `domain_chart` takes the patch's OLD triangles and reads from
them each vertex's place on the universal cover, the period lattice, the
interior vertices and the budget. A face that has no mesh yet cannot be its
input. The gaps a whole-face constructor has to close:

1. the chart from oriented B-Rep loops (today's Stage 1 does not trust loop
   orientation; it classifies loops by winding);
2. a face with no trim boundary (a whole sphere, a closed torus);
3. B-Rep seam edges, which are in the input loops and are not trim
   boundaries;
4. a boundary through an apex or a pole;
5. the diagonal of an untouched grid cell — Theorem A.2 certifies one pair
   of triangles, and a Delaunay triangulation of a co-circular cell picks
   either;
6. a grid point on, or within roundoff of, a boundary chord;
7. one metric for a chart whose scale varies (a cone's sector, a sphere);
8. boundary vertices that are not on the surface (Stage 0's chord mints).

`param_surface` gives the exact positive-weight net of any sub-rectangle
of the five analytic surfaces (`bezier_patches`). Since 2026-12-30 it also
holds the §4.1.1 test and the uniform level (`quad_bound`,
`uniform_subdivision_level`; §6 below). Still missing: a finite rectangle
for a face (the domains of a plane, a cylinder and a cone are unbounded in
v) and the subdivision driver.

## 5. Two facts that decide the order

- **A cylinder's interior rows come only from the literal four-way
  split.** A cylinder is ruled in v, so the test never asks for a v split;
  the paper splits into four regardless. That is what answers N106's
  blocker (a Stage-1 cylinder has no interior samples).
- **The paper's test is about twice a chord bound.** On a cylinder cell
  the corners are coplanar, d = 0 and ω = r(sec h − cos h) for a half span
  h — twice the chord's sagitta to first order (pinned). At the same d_ε
  every curved mesh gets denser once this sizes anything, so the §4.5.2
  ceiling of 64 (measured against today's density, 1.8 GB on wasm32) has
  to be measured again.

## 5a. Measured: the grid §4.1.1 would give the corpus

`YANG_S1_LEVEL_CENSUS=<file>` writes, for every curved face of every
initial operand, the parameter rectangle its Stage-1 mesh covers, a base
partition of it (spans of at most a quarter turn in an angular direction,
one span in a ruled one) and the level `uniform_subdivision_level` reaches
— at the paper's d_ε (1 % of the operand's AABB diagonal) and at the bound
the face is meshed to today. Corpus, 60 s a case (operands a case builds
after that are not seen): 19,614 face rows in the 237 cases that hold a
curved face, 13,005 distinct. The grid counted is the rectangle's, two
triangles a cell; a trimmed face keeps less of it.

| faces | rows | level at the paper's d_ε (0 / 1 / 2 / 3) | grid ÷ today's triangles, median (p10 – p90) |
|---|---|---|---|
| cylinder, whole turn | 1,690 | 775 / 167 / 419 / 329 | 0.29 (0.29 – 19.7) |
| cylinder, part of a turn | 176 | 27 / 23 / 88 / 38 | 2.9 (0.33 – 19.2) |
| cone | 17,631 | 72 / 3,456 / 12,508 / 1,595 | 1.8 (0.48 – 2.7) |
| sphere | 7 | 0 / 0 / 0 / 7 | 3.8 |
| torus | 110 | 0 / 1 / 22 / 87 | 4.7 (0.67 – 7.3) |

- **No face needs more than three levels** at the paper's d_ε, and no
  case more than three (77 cases stop at two).
- **Summed over the corpus** the grid holds 2.05 M triangles against
  today's 1.20 M (1.7 ×); at today's own bounds it would hold 4.66 M
  (3.9 ×) — the factor of two of §5 and the rows of the four-way split.
  Per case the median is 6.2 × (p90 19.7 ×): most cases are a plate and a
  few tubes, and a tube of N segments is 2N triangles today and
  2·(4·2^L)·2^L on the grid.
- **Nearly half the whole-turn cylinders pass at level 0.** A quarter-turn
  cell is within 0.71 r of its two triangles, so a hole of radius under
  1.4 % of its model's diagonal is certified as a square prism: the
  paper's d_ε is relative to the model, not to the feature. 4,826 of the
  19,614 rows get a coarser grid than today's mesh. What the coarsest mesh
  of a small feature is then rests on the base partition (§7 item 1) and
  on N85's d_ε; the §4.5.2 loop is what refines a face the booleans find
  too coarse.
- **The gear cases hold the cones** (54 cases, up to 1,792 rows in one):
  level 2 for most, 1.6 × today's triangles in total.

## 5b. Measured: what a face's B-Rep loops say

`YANG_S1_FACE_LOOP_CENSUS=<file>` reads, for every curved face of every
initial operand, its loops as cycles of mesh vertices against the boundary
of its Stage-1 triangles, walks each loop on the universal cover of the
domain, and asks the patch chart for the face's class from its triangles.
Corpus, 900 s a case: 21,720 rows.

- **Two kinds of face reach Stage 1.** A primitive's face carries its seam
  in its loop, as the paper's faces do: a tube and a frustum are
  `[circle, line, circle, line]` with the line listed twice, a torus the
  same with a circle for the line, a whole sphere one pole-to-pole arc
  (1,663 rows). A face a boolean produced carries none: its loops are its
  trim curves alone, and a band is two loops that each wind the period
  (20,057 rows, none with an edge run both ways).
- **Where the loops are trim curves alone they are the mesh's boundary, in
  the mesh's direction** — 20,056 of 20,057 rows. The
  one exception is a cone whose only loop is its closed base circle: a
  closed one-edge loop has no direction of its own, and only one side of
  it is bounded.
- **Which way a loop turns in the domain follows the face's `reversed`
  flag.** On a face that is not reversed the outer loop is counter-
  clockwise in (u, v) and a hole clockwise (9,938 single-loop rows, every
  one); on a reversed face the other way (9,861, every one). Half the
  curved faces that reach Stage 1 are reversed.
- **Classes from the triangles:** 19,804 discs (most of them cone patches
  of the gear cases), 1,836 azimuth bands, 70 tube bands of a torus, 7
  whole spheres, 2 whole tori, 1 cap. No chart refused a face.
- **The chart from the loops alone** (`stage4_patch_chart::face_chart`,
  below) **is the chart from the triangles** on all 21,641 disc, azimuth-
  band and cap rows: class, polygon sizes, new vertices, the area of each
  ring, and every hole inside its outer loop. A loop read from its own
  first vertex sits on that vertex's principal period, which can be a
  whole turn from the outer loop's; a disc's hole is read on the copy its
  outer loop encloses. Only five disc rows of the corpus have a hole, so
  the pin is a unit test (a disc across the branch cut with a hole on
  either side of it), not the corpus. It refuses the 70
  torus tube bands (their two loops bound two bands) and the 9 whole
  spheres and tori (no loop, so nothing to put a seam through): both are
  increment 4's.

So the chart of a face needs nothing its loops do not hold: the cycles,
the flag for which side of them the face is on, and the way they wind.
`stage4_patch_chart` is split accordingly: `ChartFacts` is what a chart
needs beyond the cycles (cover coordinates, the degenerate points covered,
the periods reached, the bound to meet); the §4.4.1 update reads it off the
patch's triangles (`ChartFacts::of_triangles`, unchanged in effect — corpus
`results.json` byte-identical), a face states it from its loops
(`ChartFacts::of_loops`, `face_chart`, unwired). A primitive's own loop
also draws its seam on the cover — the paper's case — and whether that
seam or the chart's own (N122) cuts the face is §7 item 7.

## 5c. Measured: the band family through the face mesher

A scratch switch (2026-12-31, not landed) sent every cylinder and cone
face — tube, zipper, strip, frustum, apex fan — to `mesh_face_on_chart`.
Nothing that reads Stage-1 structure (§3) was changed. Run three times,
each run adding one piece the run before named:

| run | what the driver and the chart do | corpus |
|---|---|---|
| 1 | a face's edge list is read as its closed loops | 342C / 1W / 22E / 5EE / 4T |
| 2 | + a loop of one closed edge takes the direction its face needs | 348C / 1W / 16E / 5EE / 4T |
| 3 | + the points a face already holds are carried by the chart; the chart cuts a band at the face's own seam | 351C / 1W / 12E / 5EE / 5T |

The landed build is 359C / 0W / 10E / 5EE / 0T. Of yang-rs's unit tests
60, 46 and 30 fail under the switch.

**What each piece is.**

- *Loops and seams.* A B-Rep lists a tube's two rims in one edge list,
  with the ruling that joins them passed out and back. An edge the list
  passes twice (or two line edges between the same two vertices) has the
  face on both sides: it is a seam, inside the face, and no part of its
  boundary. What is left closes into loops.
- *A loop without a direction.* A loop of one closed edge — a circle —
  is listed by that edge alone, and the same edge bounds the face on its
  other side; `BRepFace` carries no sense for it, and the chart read one
  from the circle's normal. Six cases (`C0044`, `C0048`, `P0016`,
  `P0019`, `P0047`, `P0059`) are bands whose two rims are drawn the same
  way and refused as `DomainRefusal::Cycles`. On a domain open across
  the band two loops round the axis bound one face however they are
  drawn; with a loop round the domain present a loop that goes round
  nothing is a hole; with none, the largest is the outer boundary. A
  torus band is not decided by this (two loops bound two bands): that
  needs the sense on the edge, increment 4.
- *Held points.* A junction mint is a point of the face made before the
  face is meshed. Spliced into the finished triangles it met a grid node
  or the chart's own cut (five cases: `C0058`, `F0056`, `F0057`,
  `F0058`, `F0060`). The chart already carries interior vertices for
  Stage 4 — on its cut as seam vertices, inside as input of the
  triangulation — and a face's held points take the same path; a grid
  node nearer one than the node clearance is left out. The loud rule of
  the splice stays: a held point within `TAU_MODEL·(1 + scale)` of
  another vertex of the face is refused.
- *The seam.* Where the face has a B-Rep seam the chart cuts the band
  there, so the seam edge is a chain of mesh edges; a seam's own samples
  are held points.

**Run 4** is run 3 with kernel-v2's flip rule
(`specs/kv2_cdt_triangulation_core.md` §6h): 352C / 0W / 12E / 5EE / 5T.
`R0044`, run 3's WRONG, is CORRECT: its one non-manifold render edge was
the flip pass minting one ear on both faces of a curved edge. With the
switch on the mesher makes 49,961 face meshes in 222 cases, for 3,718
in 66.

**What is left, eight cases, each read.**

| cases | what stops | whose |
|---|---|---|
| `C0058`, `F0059`, `F0060` (the last two as TIMEOUT: the loop climbs on the same stop) | Stage 3 `AmbiguousCurve { candidates: 2, matched: 2 }` on an intersection edge 1e-17 to 1e-15 long. Two equal cylinders whose axes meet; both grids count their columns from the pinned frame, so a ruling of one crosses a ruling of the other within roundoff and the arrangement leaves the two piercings as two vertices. Near the crossing of the two ellipses both are inside the band, and the edge has no direction to choose by (13 such edges on the three cases; none is decided, none wrongly) | F4: Stage 3 types an edge before its points converge (N45, N46 and the direction rule) |
| `C0056` (TIMEOUT, the same way) | Stage 3 `AmbiguousCurve { candidates: 1, matched: 0 }`: an intersection edge 0.073 from the tangent ruling of two internally tangent cylinders, band 0.049. The ruling is a mesh edge of both (with the chord below); beside it the two meshes are no longer two prisms, and where one is finer than the other they cross. At a tangency the band d_ε / sin α has no bound | F4, the same item; and §4.3.3 |
| `P0026` ERROR → TIMEOUT | `LocalRefinementRequired` at a minted exact tangency, at every rung | adjudicated row; F4 |
| `R0003` → TIMEOUT | 77 failures at the natural density (`CurveLeftDomain` ×27, `IllegalIntersection` ×25, `ReversalUnresolved` ×13, `BoundaryDomainFire` ×8, `MissedIntersection` ×4) and not cleared inside the budget; its first rung is 138 s on 71,276 triangles, the landed build's 21 s on 10,916 | the gear cases' §4.5.1 corridor family (F3), and the cost of the four-way split (§7 item 3, N67) |
| `C0063` | `Stage1SelfContact`, one operand's own mesh | N88, increment 5 |
| `R0019` | kernel-v2 render: `patch triangle below render resolution` | kernel-v2 render tessellation |

A face refined by k is meshed to d_ε / k², one more four-way split for
every doubling: 4× the triangles a rung, where a tube's two rings gave
2×. On `C0056` the loop reaches 523,394 triangles an operand at its
fifth rung.

**The generator's chord (measured, not in the tree).** The §4.3.3 mint
gives two tangent tubes one ruling by putting a sample on each rim at its
azimuth: a strip joins them. The mesher does not, and the ruling has to
be said: the mint records it as chords of the face between the points it
put on it, the chords ride the planar faces' constraint channel
(`FaceConstraints`, standing with the operand), and the mesher takes them
as constraint edges of its one triangulation, clear of grid nodes like a
boundary chord. Built on a scratch tree; with it `C0056` stops at the
same place, on the edge beside the ruling. It lands with the mechanism
that makes it enough.

**The edge with no length (measured, not in the tree).** The Stage-4
roundoff merge (`collapse_subtauwork_mesh_edges`, N89 item 1) takes any
mesh edge shorter than `TAU_WORK·(1 + scale)`: such an edge is no edge of
a curve. With Stage 3 leaving it untyped where it would stop on it,
`C0058` and `F0059` are CORRECT under the switch and **`F0060` is WRONG**
(four solids, six non-manifold render edges; the landed build's four
solids pass). `F0060` is the line pinch (N74): the six edges are the
last 0.075 of its four pinch lines `x = 0, z = ±0.3`, each under four
triangles of four faces, and the untyped edges are elsewhere, beside the
two points where the cylinders touch. So the WRONG reads as the pinch on
a grid mesh, not the rule. Stage 4 does split the lines: read with
`YANG_NM_EDGE_PROBE`, the arrangement hands over every edge of both lines
with the `2 × A cap + 2 × B lateral` signature, the six among them, and
no edge of either line is over-2 at any checkpoint after the entry split
(the landed build carries each line as one over-2 edge to the end of the
stage and passes).

Read in the render mesh (a print of every render edge on the two lines,
with its uses and faces): the kernel does emit one copy of each line per
piece, four solids, and the verdict is the oracle's reading of them. The
oracle reads a line pinch from render edges used four times, by four
faces that pair as the B-Rep backs (`line_pinch_sheets`). Under the
switch the lateral faces are sampled every 0.0375 along the line and the
caps every 0.075, so in the middle of each line the two pieces' lateral
faces pair with each other bit for bit, and the two caps with each other
— two-use edges across the two pieces, between faces that share no
B-Rep edge — and only the first edge from each rim, where all four
samplings agree, is used four times. The six are accepted as backed; the
sheets then joined across the middle are not the pieces, and each fails
alone. The landed build has the same T-junctions along the line (render
edges used once, which the quantized pairing closes) and no two-use edge
across the pieces. So this is an oracle rule to extend, in the harness,
with the wiring: a two-use edge whose two faces share no B-Rep edge is
two sheets' edges at one place, not a pairing, and the edges the exact
pairing leaves join only triangles of one face or of two faces that
share a B-Rep edge. Confirmed on a scratch build of the harness with
that rule: each of the four pieces reads closed and `F0060` is CORRECT
under the switch with every check passing, as it is on the landed
Stage 1. The rule can only split sheets, and every sheet must still
close alone.

**Run 5** is run 4 over the typing F4 landed
(`specs/yang_f4_type_after_convergence.md`: Stage 3 and the Stage-4 line
relocation read an edge's curve from its converged points), with the
edge of no length left untyped and the harness joining pinch sheets only
across edges the B-Rep backs: **355C / 0W / 11E / 5EE / 3T**. `C0058`,
`F0059` and `F0060` are CORRECT, and `R0044` with them. Five cases are
left:

| case | what stops | whose |
|---|---|---|
| `C0056` → TIMEOUT | twelve chord points beside the tangent generator are typed, then refused by the line loop's travel budget (`OffCurveBeyondChordBand` × 13); the loop climbs on one `DegenerateTriangle` a rung. Past the budget the build reached the render stops `C0056` moved rigidly reached, which are answered (2026-12-31, `docs/yang_tail_triage.md`); with a leaves-its-face test in place of the budget it builds in 10 s (scratch) | F4's travel budgets (the line loop's, N46) |
| `C0063` → ERROR | `Stage1SelfContact`, one operand's own mesh | N88, increment 5 |
| `R0019` → ERROR | kernel-v2 render: `patch triangle below render resolution` | kernel-v2 render tessellation |
| `R0003` → TIMEOUT | not cleared inside the budget | cost of a rung on the grid (below) |
| `P0026` ERROR → TIMEOUT | an adjudicated ERROR row either way | F4 |

**Position against direction (measured, not in the tree).** Of the
189,179 intersection edges of the landed corpus that more than one
candidate admits and Stage 3 then decides, 188,756 are decided the same by distance
alone — the candidate whose farther endpoint is nearer than every
rival's nearer one, read with `geom::ssi_curve_point_distance` for every
curve kind — and none differently; the other 423 lie beside a crossing of
two branches (`F0056` – `F0060`, `C0058`) and only the direction rule
decides them. That rule, read ahead of the direction rule and in place of the two
line-only position arms (N45 and the parallel-line arm), gives a `results.json` identical to
theirs, timings apart. It answers nothing the edge with no length does
not, so it is F4's to take when the bands are re-adjudicated, not this
increment's.

**Stage 0.** No corpus case reaches the coincident-cylinder overlay's
two-ring rule under the switch (`YANG_CYL_STAGE0_CENSUS`: two cases
detect a pair, `C0044` and `C0048`, both same-sense, and the overlay is
not entered). Its customers are three unit tests.

Of the 30 unit tests that fail under the switch, some pin the structured
arms' triangle counts or the splice (they move with the arms), three are
that Stage 0 overlay declining a lateral with interior rows (§3's first
reader), and the rest are unread.

**What this says about the order.** The structured arms are what the
Stage-1 mints lean on: a shared ruling, rings that pair. One
triangulation per face takes that away, and what the arrangement then
leaves beside a tangency or a branch crossing — vertices a rounding
apart, an edge with no length, a loop beside a tangent line — is what
§4.3 optimizes and Fig. 11(b) merges before anything is typed. Stage 3
types first, against a band. Five of the eight cases wait on that (F4's
"re-adjudicate on touch" list), not on a reader of §3.

## 6. Increments

Each lands on its own; 1 is result-neutral, everything after changes
meshes and is measured on the corpus, the sweep and a seed.

1. **Groundwork, hash-identical.**
   - a. *Built 2026-12-30:* `param_surface::quad_bound` (Fig. 3, Theorem
     A.2, the Fig. 4 fallback) and `uniform_subdivision_level`, generic
     over `bezier_patches`, unwired. Pins `param_surface/tests.rs`
     (`quad_bound_*`, `a_concave_projected_quadrangle_*`,
     `uniform_level_*`, `subdivision_cells_*`).
   - b. *Measured 2026-12-30 (§5a):* the level and grid every corpus
     face would take, against today's triangles
     (`YANG_S1_LEVEL_CENSUS`, print-only).
   - c. Sampled (u, v) (N109) is not a step of its own. The paths that
     would have to write their angles are the ones increments 2–4 delete;
     a grid vertex carries the (u, v) it was sampled at by construction,
     and a boundary sample keeps the closed-form inverse until the
     boundary curves are parameter-domain curves (N94).
   - d. The face chart from B-Rep loops, held on every corpus face to
     `domain_chart` fed today's triangles. *Built 2026-12-30 (§5b):*
     `stage4_patch_chart::face_chart`, unwired; equal to the triangles'
     chart on every disc, azimuth band and cap of the corpus. Pins
     `stage4_patch_chart::tests::a_face_charts_from_its_loops_as_from_its_triangles`,
     `loops_that_bound_no_face_are_refused`.
   - e. The uniform tube and the frustum band through the azimuth zipper
     (an equal, azimuth-matched ring pair gives the same triangle list):
     their index pairing is deleted, no mesh changes.
2. **The chart faces first** (the cylinder chart and the cone charts),
   boundary chains untouched. *Built 2026-12-31:*
   `stage1_tessellate::face_mesh::mesh_face_on_chart`, called by
   `tessellate_lateral_holed_cdt` for every cylinder or cone face that is
   not one of the structured families. The face is charted from its
   loops (`face_chart`); the rectangle of the domain it covers is split
   four ways until every cell passes Theorem A.2 at the face's d_ε
   (`uniform_subdivision_level`); the grid's nodes inside the face and
   the re-sampled boundary go into one constrained triangulation; a node
   takes the (u, v) it was sampled at as its source. The seed step and
   its halving ladder, `Stage1ChartChordBound`, the universal cover, the
   ribbon and its seam validation, and the cone development with its
   chart-crossing scan are deleted (1,150 lines of
   `stage1_tessellate.rs`). N61 is closed for cones. No cross-face
   contract moves.

   What the face is held to, each loud:
   - *Its loops are its oriented boundary* (`BRepFace`: the outer loop
     counter-clockwise seen from outside, a hole clockwise; a band's two
     rims run against each other). Loops that bound no face on the domain
     are refused (`DomainRefusal::Cycles`). The seeded path read no
     direction; fourteen hand-built test fixtures broke the contract and
     are oriented now. No corpus face does.
   - *Its loop vertices are on its surface*, within d_ε
     (`FaceMeshError::OffSurface`): the triangles' bound is a bound on
     triangles whose corners are on the surface.
   - *A disc is embedded*: its outer loop does not meet its own copy a
     period on (`DomainRefusal::SelfOverlap`).
   - *Its boundary does not return to a point it has left*
     (`Stage1SelfTouchingLoop`, N74 / N78, read on the chart).
   - *Its chords do not cross on the domain* (`Stage1ChartCrossing`,
     §4.5.4).
   - *Every triangle faces the way the face does.* A grid node the chart
     holds inside the boundary may lie beyond a chord as the surface sees
     it, because the chord is straight in space and not in the domain;
     the triangle it makes there faces against the surface. Such a node
     is outside the face's mesh boundary and is left out with the trimmed
     area (§4.1.2). A triangle that faces against the surface between the
     loops' own vertices is the boundary's sampling: where it stands on a
     rim circle's chord the rim is re-sampled until its sagitta is inside
     half the far vertex's distance (`flipped_rim_demand`, the rule the
     planar faces already hold), and otherwise the face stops.

   Measured on the corpus (`YANG_S1_FACE_MESH_LOG`; 359C / 0W / 10E /
   5EE, no case changes category against the build before it): 3,718
   face meshes in 66 cases — 2,923 cone discs, 575 cylinder azimuth
   bands, 220 cylinder discs. 15,141 nodes on 649 of them lay beyond a
   chord and were left out. 125 triangles on 79 of them join grid nodes
   of more than one cell (§7 item 5). The facing check asked for denser
   rims on 23 face meshes of six cases (`P0005`, `P0014`, `R0019`,
   `R0032`, `R0044`, `R0100`), all CORRECT. With a node kept wherever
   the chart holds it inside (no clearance), `P0049` stops at assembly
   (`reassembled output would be non-2-manifold`): §7 item 6.

   Rotation sweep: 1,383 OK / 99 ERR / 10 DIFF for 1,384 / 98 / 10 over
   1,865 lines; 257 lines carry another mesh hash. The one mover,
   `P0007` motion 3, is not the mesher's: its render mesh holds a
   triangle under its body's f32 resolution, which the sweep does not
   read and kernel-v2 now refuses
   (`specs/kv2_patch_render_degeneracy_gate.md` §6c) — on the Stage 1
   before this increment too. Prospector seed 6: 190C / 7E / 3T for
   185C / 12E / 3T, 0 WRONG. Six candidates build that did not: 51 (the
   deleted chart's `no seam wedge` wall), 105 and 144 (its `cone
   periodic strip not yet supported` wall), 78 (`RefinementExhausted`),
   102 (`RelocationCrossedCarrierVertex`), 97 (past the 600 s budget).
   Candidate 107 stops on the budget where it stopped on
   `RefinementExhausted`. Candidate 176 is lost loudly to the same
   render refusal as `P0007` motion 3: on this increment's sampling its
   render triangles stand 7.3e-9 tall under a floor of 8.0e-9, on the
   sampling before it 2.0e-8.
3. **The band family** (tube, zipper, frustum, strips) on the same chart.
   Cylinders get interior rows here, and §3's readers must move first:
   coincident-cylinder Stage 0 without the two-ring rule (N103's (rθ, z)
   overlay), a constraint channel for the generator ruling, the cap ring
   and the split generators read from chains. Coaxial propagation is
   deleted. Then N106's retirement re-runs from `n106-inc2-land`.

   *Built 2026-12-31, and reached only by the faces with holes the mesher
   already has:* a face's edge lists read as loops and seams
   (`face_boundary_loops`), the direction of a loop of one closed edge
   (`orient_undirected_loops`), the points a face holds carried by its
   chart and the chart's cut at the face's own seam (`FaceInside`). The
   corpus is the same row for row with them. §5c's switch, which sends
   the band family through them, is not in the tree; what it leaves is
   §5c's table. Five of its eight cases are Stage 3 typing an edge
   before its points converge, which is F4's: the band family follows
   that item.
4. **Sphere and torus** on the chart; trimmed spheres stop being a wall.
5. **N88 and the self-contact guard** retire into the certificate and the
   §4.5.2 loop.

## 7. Where the paper is silent

Each needs the owner's reading. An increment that had to take one took
the reading below and records it as UNSIGNED (ledger N125): open debt,
not an approval.

1. The base Bézier partition of an analytic surface (ours: spans of at
   most a quarter turn) and where u = 0 sits (the pinned frame, or the
   B-Rep's seam vertex). *Increment 2, UNSIGNED: quarter-turn spans from
   the pinned frame's u = 0.*
2. The finite "rectangular u-v domain" of a plane, cylinder or cone face.
   *Increment 2, UNSIGNED: the bounding rectangle of the face's loops on
   its chart.*
3. Whether a ruled direction is split with the other (the literal "four
   sub-patches"), and whether the level is one per face or one per base
   patch. *Increment 2, UNSIGNED: both directions split together, one
   level per face.*
4. The density at which the boundary curves are re-sampled. *Untouched by
   increment 2: the operand's rim count, raised where a rim chord passes
   beyond a vertex of the face.*
5. What "around the boundaries" keeps: which grid cells stay untouched,
   and whether an all-grid triangle the CDT made is "inner". *Increment
   2, UNSIGNED: one triangulation of every node with the boundary; a
   triangle of grid nodes from more than one cell is counted
   (`FaceMesh::wide_inner`) and carries its own d(T) like a boundary
   triangle.*
6. A grid point on, or within roundoff of, a boundary chord. *Increment
   2, UNSIGNED: a node nearer a chord than a quarter of a cell, in arc
   length, is left out (`NODE_CLEARANCE`), and so is a node that lies
   beyond a chord as the surface sees it (§6 item 2).*
7. B-Rep seam edges as the chart's seam, against N122's chosen seam; an
   apex or pole on a boundary. *Increment 3, UNSIGNED: an edge a face's
   list passes twice is a seam inside the face, and the chart cuts a band
   or a cap there when the cut is clear.*
8. Stage-0 crossings minted on chords as boundary vertices of a
   parameter-domain triangulation (until F6's 2D Boolean on the curves).
9. Whether the planar fan and the cap's centre vertex stay (N9).
10. The ceiling of the §4.5.2 loop once the base density doubles.
11. Which way a face walks a loop of one closed edge, which `BRepFace`
    does not record. *Increment 3, UNSIGNED: the way its face needs —
    two loops round the axis bound the band between them; a loop that
    goes round nothing is a hole beside a loop that does, and the
    largest is the outer boundary otherwise. A torus band needs the
    sense on the edge.*

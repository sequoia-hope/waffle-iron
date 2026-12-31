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

## 6. Increments

Each lands on its own; 1 is result-neutral, everything after changes
meshes and is measured on the corpus, the sweep and a seed.

1. **Groundwork, hash-identical.**
   - a. *Built 2026-12-30:* `param_surface::quad_bound` (Fig. 3, Theorem
     A.2, the Fig. 4 fallback) and `uniform_subdivision_level`, generic
     over `bezier_patches`, unwired. Pins `param_surface/tests.rs`
     (`quad_bound_*`, `a_concave_projected_quadrangle_*`,
     `uniform_level_*`, `subdivision_cells_*`).
   - b. A census of the level and grid every corpus face would take,
     against today's N — before any design for cost.
   - c. Stage 1 writes its sampled (u, v) on the pinned embedding (N109).
   - d. The face chart from B-Rep loops, held on every corpus face to
     `domain_chart` fed today's triangles.
   - e. The uniform tube and the frustum band through the azimuth zipper
     (an equal, azimuth-matched ring pair gives the same triangle list):
     their index pairing is deleted, no mesh changes.
2. **The chart faces first** (the cylinder chart and the cone charts),
   boundary chains untouched: the paper's grid plus one constrained
   triangulation replaces the seeded refinement. Deletes the seed step and
   its halving ladder, `Stage1ChartChordBound`, the universal cover, the
   ribbon and its seam validation. Closes N61 for cones. No cross-face
   contract moves.
3. **The band family** (tube, zipper, frustum, strips) on the same chart.
   Cylinders get interior rows here, and §3's readers must move first:
   coincident-cylinder Stage 0 without the two-ring rule (N103's (rθ, z)
   overlay), a constraint channel for the generator ruling, the cap ring
   and the split generators read from chains. Coaxial propagation is
   deleted. Then N106's retirement re-runs from `n106-inc2-land`.
4. **Sphere and torus** on the chart; trimmed spheres stop being a wall.
5. **N88 and the self-contact guard** retire into the certificate and the
   §4.5.2 loop.

## 7. Where the paper is silent

Each needs the owner's reading before the increment that depends on it.

1. The base Bézier partition of an analytic surface (ours: spans of at
   most a quarter turn) and where u = 0 sits (the pinned frame, or the
   B-Rep's seam vertex).
2. The finite "rectangular u-v domain" of a plane, cylinder or cone face.
3. Whether a ruled direction is split with the other (the literal "four
   sub-patches"), and whether the level is one per face or one per base
   patch.
4. The density at which the boundary curves are re-sampled.
5. What "around the boundaries" keeps: which grid cells stay untouched,
   and whether an all-grid triangle the CDT made is "inner".
6. A grid point on, or within roundoff of, a boundary chord.
7. B-Rep seam edges as the chart's seam, against N122's chosen seam; an
   apex or pole on a boundary.
8. Stage-0 crossings minted on chords as boundary vertices of a
   parameter-domain triangulation (until F6's 2D Boolean on the curves).
9. Whether the planar fan and the cap's centre vertex stay (N9).
10. The ceiling of the §4.5.2 loop once the base density doubles.

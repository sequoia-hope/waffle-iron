# occt_boolean — the OCCT parity sidecar

A dev-only oracle for kernel 1.0 **gate 1.4** (`docs/kernel_1_0.md` §1): one
boolean through OpenCASCADE (OCCT), as a black box, with the measures an
independent B-Rep kernel can be compared on. The policy is the Cherchi
sidecar's: we call OCCT's public entry points and do **not** read or vendor
its source. Nothing in the app, the WASM bundle or the kernel stack depends
on it.

How to run the parity oracle: `docs/TESTING.md` §"Running the OCCT parity
oracle".

## Build

    ./scripts/build_occt_sidecar.sh

Plain `g++` against the system OCCT (no network); about a second. Output:
`target/occt-sidecar/{occt_boolean, occt_boolean.tcl, DrawPlugin}` — the
binary reads the two files next to it (`OCCT_BOOLEAN_RESOURCES` overrides
the directory). `crates/test-harness/src/occt_sidecar.rs` looks there by
default (`OCCT_BOOLEAN_BIN` overrides); a test that finds no binary prints a
`SKIP` line and passes.

## Use

    occt_boolean <union|cut|intersect> <a.step> <b.step> [--ours <result.step>] [--evidence]

`cut` is `a − b`. One JSON object on stdout; everything OCCT prints goes to
stderr. Exit 0 whenever the object was produced — an OCCT boolean failure is
data (`boolean.has_errors`), not an exit code.

```
{ "occt_version": "7.9.2", "length_unit": "mm", "integration_eps": 1e-9, "op": "cut",
  "a":      { "read_ok": true, "read_message": "", "measures": <measures> },   operand A as OCCT read it
  "b":      { … },                                                             operand B as OCCT read it
  "boolean": { "attempted": true, "has_errors": false, "has_warnings": false, "messages": "" },
  "result": <measures> | null,                                                 OCCT's own result
  "ours":   { … } | null,                                                      --ours as OCCT read it
  "vertex_distance": null | { "ours_to_result": D, "result_to_ours": D },        --evidence
  "overlap_lattice": null | { "per_axis": n, "points": n, "box_volume": v,       --evidence
                              "volume": v, "both", "a_only", "b_only",
                              "neither", "on", "failed": n } }
D:           { "vertices": n, "shells": n, "unmeasured": n, "max": d | null }

<measures> = { "valid": bool, "check": "…",                BRepCheck_Analyzer
               "volume": x, "volume_rel_err": e,            BRepGProp, adaptive, and its error estimate
               "area": x, "area_rel_err": e,
               "solids": n, "shells": n, "faces": n, "wires": n, "edges": n, "vertices": n,
               "faces_by_type": { "plane", "cylinder", "cone", "sphere", "torus", "other" },
               "surfaces_by_type": { … },                   DISTINCT surfaces per type
               "area_by_type":  { … } | null,
               "unified_faces_by_type": { … } | null,       after ShapeUpgrade_UnifySameDomain
               "other_surface_classes": { "<OCCT class>": n },
               "max_tolerance": t }
```

Lengths are in OCCT's model unit, millimetres (OCCT converts a STEP file to
mm on reading; `kernel_v2::step_export` writes mm). The Rust wrapper converts
to the kernel's metres.

The operands are measured **as read**, so a STEP export defect (a shape OCCT
reads as invalid, or with another volume than the kernel's own) is told apart
from a boolean disagreement.

Three face censuses, because two kernels do not split a surface into the same
faces (a seam, a half-cylinder, a fragment a boolean left unmerged):

- `faces_by_type` — faces as the shape stands.
- `surfaces_by_type` — distinct surfaces: faces that lie on one surface in
  space count once. The script reads each face's surface geometry from
  Draw's `dump` (origin, axis, radii, half-angle; a
  `RectangularTrimmedSurface` counts as the surface it trims) and compares
  lengths within 1e-6 mm + 1e-9 of the coordinates and directions within
  1e-7 rad, an axis or a normal up to its sign. This is the census that does
  not depend on a kernel's face-splitting conventions.
- `unified_faces_by_type` — faces after OCCT's own merge. OCCT does not merge
  every pair of faces on one surface (two halves of a cone that would close
  into a periodic face stay two), so it is recorded for reading, not judged.

`--evidence` adds two measurements for whoever reads a row where the
results differ. Neither is a verdict.

- `vertex_distance` — for each of the two results, the largest distance from
  one of its vertices to the other's boundary (its shells: against a solid
  the distance of an interior point reads 0). The kernel's vertices are
  exact points of its result — the sample points of a sampled intersection
  curve included, because the STEP reader makes one edge of each chord — so
  `ours_to_result` reads at the precision of the geometry. Three limits,
  none of them the kernel's geometry: `result_to_ours` sees the export's
  chords (a polyline edge trims its faces along them, so an OCCT vertex on
  the true curve can lie a chord's sagitta outside); the STEP reader adds a
  vertex where an edge of the kernel's crosses its surface's seam — on a
  chord when the edge is a sampled curve, a point no kernel file holds —
  and `ours_to_result` then reads that sagitta too; and OCCT's result
  carries its own tolerances (`max_tolerance`, up to millimetres where an
  operand has sampled curves), inside which its faces need not reach a
  point that both operands' boundaries pass through. Read a small distance
  with those three in mind; a gross one stands.
- `overlap_lattice` — the volume the operands share, estimated without a
  boolean: a lattice of `per_axis`³ cell-centre points over the intersection
  of the operands' bounding boxes, each classified against both operands by
  OCCT's point classifier; `volume` = `box_volume` × `both` / `points`. With
  V(A ∪ B) = V(A) + V(B) − V(A ∩ B) and V(A − B) = V(A) − V(A ∩ B) it is a
  third measurement of the result's volume, taken by other means than either
  boolean. Its resolution is one cell (`OCCT_BOOLEAN_LATTICE`, default 20
  per axis): it settles a gross difference, not a fine one.

## Adjudication tools

`adjudication/` holds the scripts behind the verdicts of
`docs/occt_parity_adjudication.md`: each asks OCCT, as a black box, a
question the parity run does not ask, on the three STEP files of one boolean
step (`target/occt-parity/work/<case>/step<NNN>_{a,b,ours}.step`).

```
sidecars/occt/adjudication/run.sh <script.tcl> <union|cut|intersect> <a.step> <b.step> <ours.step>
```

`run.sh` runs a Draw script inside the sidecar's host; a script reads its
knobs from `ADJ_*` variables and names them in its header.

| script | question |
|---|---|
| `rays.tcl` | (sourced by the next three) is a point inside a shape — by ray parity on OCCT's point-to-face distance, three rays, no point classifier |
| `ray_parity.tcl` | given points: their class in A, B, the kernel's result as read and OCCT's result, and which result agrees with what the operands make of each |
| `ray_sample.tcl` | the same over random points of the operands' box |
| `difference_probe.tcl` | the same in balls around the vertices of one result that lie far from the other's boundary — where the two results differ |
| `skeleton.tcl` | do the two results have the same edges; each result's volume and area by OCCT's two integrators |
| `faces.tcl` | every face of both results: area, edge count, surface |
| `face_strip.tcl` | for one face of each result on one surface: along every edge, how far that result's trim lies outside the other's (the strip's width and area), how far the edge's 3D curve is from its curve on the surface, and from each operand's boundary |
| `edges_on_operands.tcl` | do each result's edges lie on the boundary of an operand — asked of each result alone |
| `plane_area.tcl` | each plane face's area from its boundary alone, beside OCCT's surface integrator |
| `tolerance_band.tcl` | the area OCCT's own tolerances leave undetermined, per surface type, beside the difference of the two results |
| `membership.tcl` | OCCT's other two booleans of the same operands, and random points by OCCT's point classifier |

Three Python scripts read the STEP files themselves and involve no OCCT:
`revolve_cylinder_overlap.py` (the overlap of a revolved solid and a
cylinder, by arithmetic on the operands), `cylinder_minus_box.py` (the
volume of a cylinder less a box, by quadrature) and `void_shells.py` (is
each void of a `BREP_WITH_VOIDS` inside its outer shell). `stepk.py` is
their reader.

Why ray parity. OCCT's point classifier (`bclassify`) is wrong on some
shapes as read: on corpus case `P0050`, boolean step 1, it reports operand A
as containing a column of points that runs out of A's bounding box. A point
count taken with it (`membership.tcl`, and the lattice of the parity run's
evidence) is evidence only where it is consistent with the rest; the ray
scripts do not use it.

## Why it goes through Draw

`occt_boolean.cpp` does not call `BRepAlgoAPI_*` directly. On the machine it
was written on (Ubuntu, OCCT 7.9.2) the runtime libraries and
`libocct-draw-dev` are installed, but the modeling headers are not
(`libocct-foundation-dev`, `libocct-modeling-data-dev`,
`libocct-modeling-algorithms-dev`, `libocct-data-exchange-dev`), so a program
that includes `BRepAlgoAPI_Fuse.hxx` does not compile there. The host
therefore starts OCCT's own Draw Test Harness in batch mode and runs
`occt_boolean.tcl`, which reaches the same algorithms through Draw's
documented commands:

| measure | Draw command | the OCCT facility it is the documented door to |
|---|---|---|
| read a STEP file | `testreadstep` | the STEP reader (`STEPControl_Reader`) |
| the boolean | `bfuse` / `bcut` / `bcommon`, default options | OCCT's Boolean Operations, the algorithm `BRepAlgoAPI_Fuse` / `_Cut` / `_Common` expose |
| validity | `checkshape` | the shape checker (`BRepCheck_Analyzer`) |
| volume, area | `vprops` / `sprops` with an epsilon and `-full` | global properties (`BRepGProp`), adaptive integration |
| counts | `nbshapes` | sub-shape counts |
| surface of a face | `explode`, `mksurface`, `dump` | the face's underlying `Geom_Surface`: class and geometry |
| faces merged per surface | `unifysamedom`, on a copy | `ShapeUpgrade_UnifySameDomain` |
| deep copy of a shape | `tcopy` | `BRepBuilderAPI_Copy` |
| largest tolerance | `tolerance` | the shape's tolerances |
| vertex to boundary distance | `distmini`, `dval` | `BRepExtrema_DistShapeShape` |
| bounding box | `bounding` | `BRepBndLib` |
| point in solid | `point`, `bclassify` | `BRepClass3d_SolidClassifier` |

Consequences worth knowing:

- The host re-declares three entry points (`Draw_Main`, `Draw::Commands`,
  `DBRep::BasicCommands`) with the signatures of the installed headers
  `Draw_Main.hxx`, `Draw.hxx` and `DBRep.hxx`, because those headers include
  others from the missing packages. An OCCT release that changes one of the
  three signatures fails at link time, not silently.
- The script reads Draw's printed reports (`Mass : …`, `This shape seems to
  be valid`, `Error: …`). The unit tests in
  `crates/test-harness/src/occt_sidecar.rs` pin the numbers on closed-form
  cases, so a changed report format fails them.
- `DrawPlugin` is the four-line plugin map `pload` needs; the stock one
  ships in the `occt-draw` package, which is not required.
- **The boolean's operands are touched by nothing but the boolean.**
  `unifysamedom` leaves its input changed: a `bfuse` run on an operand it
  has seen can come out different, and invalid (corpus case `R0050`,
  boolean step 1: valid with it untouched, `BRepCheck_NotClosed` and a fifth
  of the volume missing after). So each operand is read once, the boolean
  takes it as read, and every measure and every piece of evidence is taken
  on a deep copy (`tcopy`); `unifysamedom` gets a copy of its own.
  `crates/test-harness/tests/fixtures/occt/` holds that step's operands and
  a unit test pins the outcome.

With the four `-dev` packages installed, the same contract (command line and
JSON) can be met by a program that calls the modeling API directly; nothing
on the Rust side would change.

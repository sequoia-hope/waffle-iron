# OCCT parity — the rows that do not agree, adjudicated

Kernel 1.0 gate 1.4 (`docs/kernel_1_0.md`): every boolean of a CORRECT case
is also run through OpenCASCADE as a black box (`assay_occt_parity`,
`docs/TESTING.md` §"Running the OCCT parity oracle"), and every row on which
the two kernels do not agree is adjudicated in writing. This file is that
writing. The table the run counts is
`crates/test-harness/corpora/occt_parity_adjudications.json`. An entry
records both operands and both results of its row in absolute terms and
stops counting when any of them is no longer that shape, to 1e-6.

Adjudicated is not passed. The figure the gate holds against its target of
0 is the run's `outstanding`: the rows not adjudicated plus the rows
adjudicated KERNEL WRONG or EXPORT.

This file describes the run of 2026-12-30 — the kernel results of commit
`4d3ecdb7`, OCCT 7.9.2, 2,000 boolean steps — judged by the harness as it is
now (`rejudge`), with four of its cases replayed on a later kernel
(`rerun_cases`; below). Every other row is the run's: the kernel that
produced it is not the kernel of the commit this file is in. A run of a
later kernel is counted against the same table: an entry whose row has
moved goes stale, and the run names it.

| | rows |
|---|---|
| boolean steps compared (pair matrix 134, corpus 971, seed 6 894) | 1,999 |
| `AGREE` as exported | 1,744 |
| `AGREE_REFINED` — inside the row's derived band (§5) | 231 |
| do not agree (`DISAGREE` 20, `OCCT_FAILED` 4, `EXPORT_MISMATCH` 0, `KERNEL_ERROR` 0) | 24 |
| — KERNEL WRONG | 0 |
| — OCCT WRONG | 11 |
| — OCCT INVALID RESULT | 3 |
| — COMPARISON | 9 |
| — EXPORT | 0 |
| — OPEN, stale or without an entry | 1 |

**Outstanding against the gate: 1 of 24** — 1 not adjudicated
(`C0118#0`), 0 KERNEL WRONG, 0 EXPORT.

Two kernel defects were among the run's rows — 7 rows, KERNEL WRONG (§4,
§5) — and both are fixed on main: `298fb8f9` (`stage4_correct::loop_seed`)
and `fc470ccf` (`shell_body_clusters` reads containment). The 4 cases that
held those rows were replayed on the kernel of main at `77af5858` (`rerun_cases`),
and the report's rows of those cases are that kernel's; every other row is
still the run's (`reruns` in the report names each replayed case and the
commit that replayed it):

| case | category at the replay | rows that did not agree in the run | now |
|---|---|---|---|
| `pm_06_cylinder_cone_cut_s1` | CORRECT | #0 DISAGREE | #0 AGREE_REFINED |
| `pm_06_cylinder_cone_union_s1` | CORRECT | #0 DISAGREE | #0 AGREE_REFINED |
| `pm_06_cylinder_cone_intersect_s1` | ERROR | #0 DISAGREE | no row: not compared |
| `X00000006-00121` | CORRECT | #0 AGREE_REFINED, #1 DISAGREE, #9 DISAGREE, #10 DISAGREE, #14 AGREE_REFINED, #15 DISAGREE, #16 DISAGREE | #0 AGREE_REFINED, #1 DISAGREE, #14 AGREE_REFINED |

6 of the 7 rows agree and their table entries are deleted. The
seventh, the intersection of `pm_06_cylinder_cone_*_s1`, is a typed error
on that kernel: its case is no longer CORRECT, so its boolean is not
compared and the report holds 1 row fewer than the run did. That is
not an agreement. It is a loud failure the pair matrix counts (roadmap F6,
§4.4.2: one edge per curve), and this oracle will see the row again when
the case builds.

What is outstanding is `C0118#0`, OPEN (§4): the kernel's own answer there
is for its owner to rule. The figure is of this report: one seed where the
gate asks for two, and 703 of the run's 707 cases not replayed on the fixed
kernel.

The run as first judged had 279 rows that did not agree (245 `DISAGREE`,
12 `OCCT_FAILED`, 22 `EXPORT_MISMATCH`). Where they went:

| as first judged | rows | now |
|---|---|---|
| `DISAGREE` | 245 | 218 WITHIN DERIVED BAND; 11 OCCT WRONG; 9 COMPARISON; 4 KERNEL WRONG in the run, fixed (now `AGREE`); 2 KERNEL WRONG in the run, fixed (now `AGREE_REFINED`); 1 KERNEL WRONG in the run, now a typed error (not compared) |
| `OCCT_FAILED` | 12 | 9 WITHIN DERIVED BAND; 2 OCCT INVALID RESULT; 1 OPEN |
| `EXPORT_MISMATCH` | 22 | 19 COMPARISON, now `AGREE`; 2 WITHIN DERIVED BAND; 1 OCCT INVALID RESULT |

Every one of the 279 is listed with its verdict in the appendix.

Verdicts used here:

| verdict | meaning | counted by the run as |
|---|---|---|
| KERNEL WRONG | the kernel's result is not the boolean of its operands | table entry `KERNEL_WRONG`; outstanding until the row agrees |
| OCCT WRONG | OCCT's result, or OCCT's measure of a result, is wrong | table entry `OCCT_WRONG` |
| OCCT INVALID RESULT | OCCT's own checker rejects OCCT's result | table entry `OCCT_INVALID_RESULT` |
| EXPORT | the kernel's STEP export misstates the shape | table entry `EXPORT`; outstanding until the row agrees |
| COMPARISON | the two results are one shape to within what OCCT itself states; the 1e-6 band on OCCT's measures is tighter than that | table entry `COMPARISON`, or `AGREE` where the harness now makes the comparison right |
| WITHIN DERIVED BAND | the difference is the sampling error of the export's polylines, measured row by row | verdict `AGREE_REFINED` |
| OPEN | not decided | table entry `OPEN`, or no entry; outstanding |

## How to reproduce

```
./scripts/build_occt_sidecar.sh
# the run (replays every case; keeps the STEP files of rows that do not agree)
ASSAY_JOBS=8 ASSAY_CASE_TIMEOUT_SECS=900 OCCT_PARITY_SEED_DIRS=target/prospect/seed-6 \
  cargo test --release -p test-harness --test assay_occt_parity occt_parity -- --ignored --exact --nocapture
# judge a finished run again (refined reading included), and count
ASSAY_JOBS=8 cargo test --release -p test-harness --test assay_occt_parity rejudge -- --ignored --exact --nocapture
# replay some of its cases on this checkout's kernel, in place of their rows
OCCT_PARITY_CASES=pm_06_cylinder_cone_cut_s1,pm_06_cylinder_cone_union_s1,pm_06_cylinder_cone_intersect_s1,X00000006-00121 \
  OCCT_PARITY_SEED_DIRS=target/prospect/seed-6 ASSAY_JOBS=8 \
  cargo test --release -p test-harness --test assay_occt_parity rerun_cases -- --ignored --exact --nocapture
./scripts/kernel_1_0_score.sh
```

Every evidence command below is run from the repository root on the STEP
files of one boolean step, with

```
W=target/occt-parity/work
adj() { s=$1; shift; sidecars/occt/adjudication/run.sh sidecars/occt/adjudication/$s "$@"; }
step() { printf '%s/%s/step%03d_a.step %s/%s/step%03d_b.step %s/%s/step%03d_ours.step' $W $1 $2 $W $1 $2 $W $1 $2; }
```

so that `adj ray_sample.tcl union $(step P0042 0)` runs `ray_sample.tcl` on
step 0 of `P0042`. A row is named `case#step`; lengths in OCCT's output are
millimetres (the export's unit), the kernel's are metres. A row that took
the refined reading (§5) has a `.refined.step` beside each of its files
that carries a sampled curve. The ray scripts take seconds per point on a
shape of a thousand faces; the counts quoted are of the commands shown.

## What the oracle can and cannot see

- **A point classified by OCCT is not evidence by itself.** OCCT's point
  classifier (`bclassify`) reports operand A of `P0050#1` as containing a
  column of points that runs out of A's bounding box. The membership
  evidence of this file is therefore taken by ray parity on OCCT's
  point-to-face distance (`sidecars/occt/adjudication/rays.tcl`): three
  rays from the point to outside the shape's box, walked by the distance
  to the shape's faces; an odd number of meetings is inside. Where the
  operands are simple the verdict also rests on arithmetic that involves
  no OCCT at all.
- **Volume does not see a sliver; area per surface type does.** The
  mis-assigned region of `pm_06_cylinder_cone_*_s1` is 2.8e-8 to 3.5e-8 of
  the result's volume and 3.6e-6 to 2.5e-5 of its area; it is three faces,
  one per surface type, of 540 to 765 mm² each.
- **As exported, a sampled curve hides everything below its chord error.**
  The same three rows read 2.6e-5 to 7.6e-5 apart in volume as exported —
  all of it chord error, over a defect a thousand times smaller. The
  refined reading (§5) is what shows the defect.
- **Two results with one boundary can still differ**: a union returned as
  two interpenetrating solids has the faces of the right answer and the
  wrong volume (§1). The body count and the volume see it; the vertex
  distances do not.
- **OCCT's measures carry OCCT's tolerances.** A face of OCCT's result is
  where OCCT says to within the tolerance of its edges; on a model a few
  micrometres across, or where OCCT inflated a tolerance to 0.1 mm, the
  1e-6 band is tighter than that (§3).

## 1. Rows that differ in body count or surface census — OCCT WRONG

Nine rows, all with OCCT's result valid by its own checker: eight that
differ in body count or in the census of distinct surfaces, and `P0050#1`
(§2). In each the kernel's result is the boolean of its operands point for
point, and OCCT's is not. (`C0118#0` also differs in body count; OCCT's
checker rejects OCCT's result there, and it is in §4.)

How each was decided. `ray_sample.tcl` classes random points of the
operands' box, and `difference_probe.tcl` points in balls around the
vertices of one result that lie far from the other's boundary (balls that
hold none of the other result's boundary), against operand A, operand B,
the kernel's result as read and OCCT's result, by ray parity. A point that
the two results class differently is one where exactly one of them agrees
with what the operation makes of the operands. Across the nine rows the
operands side with the kernel alone at 117 points and with OCCT alone at
none. (A point whose three rays do not all give one answer is classed by
the majority and counted: 2 of the 400 on `P0042#0`, none on the other
samples.)

| row | op | kernel | OCCT | what OCCT's result is | points: kernel alone / OCCT alone / both / neither |
|---|---|---|---|---|---|
| `P0042#0` | union | 1 body, 7.6154e17 mm³ | 2 bodies, 7.8235e17 mm³ = V(A) + V(B) | the two operands, interpenetrating | sample of 400: 6 / 0 / 394 / 0 — the 6 are all the points inside both operands |
| `P0043#2` | union | 1 body, 7.3683e17 | 2 bodies, 7.6026e17 = V(A) + V(B) | the same | sample of 200: 3 / 0 / 197 / 0 (the 3 inside both) |
| `X00000006-00127#2` | union | 1 body, 8.7726e16 | 2 bodies, 8.9592e16 = V(A) + V(B) | the same | sample of 200: 2 / 0 / 198 / 0 (the 2 inside both); probe: 9 / 0 / 51 / 0 |
| `R0100#1` | union | 1 body, 2.7885e16 | 2 bodies, 2.9214e16 | the same | sample of 200: 4 / 0 / 196 / 0 (the 4 inside both) |
| `R0044#0` | union | 1 body, 1.01916e20 | 1 body, 9.7420e19 = V(B) | operand B alone: A's part outside B is missing, and 4 planes and 2 cylinders of the census with it | probe: 43 / 0 / 77 / 0 |
| `P0052#1` | cut | 2 bodies, 2.1953e17 | 2 bodies, 2.7361e17 = V(A) | operand A unchanged: nothing was cut | probe: 7 / 0 / 53 / 0 |
| `P0005#1` | union | 1 body, 2.6017e18 | 1 body, 2.6291e18 | a shell with faces up to 204 m from the union's boundary | probe: 15 / 0 / 45 / 0 |
| `R0032#0` | cut | 3 bodies, 7.5517e13 | 2 bodies, 6.8986e13 | the third body is missing (16 cones of the census with it) | probe: 17 / 0 / 63 / 0 |
| `P0050#1` | union | 1 body, 7.52915e13 | 1 body, 7.51616e13 | see §2 | probes: 3 / 0 / 7 / 0 and 8 / 0 / 32 / 0 |

```
ADJ_N=400 ADJ_SEED=20261230 adj ray_sample.tcl union $(step P0042 0)
ADJ_N=200 ADJ_SEED=20261230 adj ray_sample.tcl union $(step P0043 2)          # and R0100 1, X00000006-00127 2
ADJ_TOP=6 ADJ_N=10 ADJ_SEED=20261230 adj difference_probe.tcl union $(step R0044 0)   # and P0005 1, X00000006-00127 2
ADJ_TOP=6 ADJ_N=10 ADJ_SEED=20261230 adj difference_probe.tcl cut $(step P0052 1)     # and R0032 0
```

A union returned as two interpenetrating solids has the right faces: the
probe finds no vertex of either result away from the other's boundary on
`P0042#0`, `P0043#2` and `R0100#1`. Parity over all of a result's shells
counts a point inside two of its solids as outside it, which is how the
sample shows them.

For the three rows whose operands are a revolved polygon and a cylinder,
the overlap is also had by arithmetic on the operands' own numbers, with no
OCCT and no kernel boolean (`revolve_cylinder_overlap.py`, 4,000,000
points). It reproduces the kernel's exact V(A) to 1e-13, finds a non-empty
overlap — so the union is one body — and its V(A ∪ B) is the kernel's:

| row | V(A ∩ B), mm³ | V(A ∪ B) by arithmetic | kernel's result as read | OCCT's result |
|---|---|---|---|---|
| `P0042#0` | 2.08523e16 ± 5.3e13 | 7.615010e17 ± 5.3e13 | 7.615421e17 | 7.823533e17 |
| `P0043#2` | 2.34927e16 ± 5.4e13 | 7.367656e17 ± 5.4e13 | 7.368261e17 | 7.602583e17 |
| `X00000006-00127#2` | 1.86400e15 ± 6.2e12 | 8.772792e16 ± 6.2e12 | 8.772619e16 | 8.959193e16 |

```
python3 sidecars/occt/adjudication/revolve_cylinder_overlap.py $W/P0042/step000_a.step $W/P0042/step000_b.step 2.3257458015484026e17
python3 sidecars/occt/adjudication/revolve_cylinder_overlap.py $W/P0043/step002_a.step $W/P0043/step002_b.step 2.3257458015484026e17
python3 sidecars/occt/adjudication/revolve_cylinder_overlap.py $W/X00000006-00127/step002_a.step $W/X00000006-00127/step002_b.step 4.715000031426901e15
```

(The third argument is the kernel's exact V(A), `recorded.a.volume` of the
row in the report, in mm³. The kernel's result as read carries the chord
error of its sampled curves, 5e-5 here; the arithmetic's own error is the
± shown.)

OCCT's other two booleans of the same operands show how it read them
(`membership.tcl` prints the volume of its union, cut and intersection; no
classifier is involved in those three lines):

| row | OCCT's cut A − B | OCCT's intersection | what that says |
|---|---|---|---|
| `P0042#0`, `P0043#2`, `X00000006-00127#2` | V(A) | empty | it takes the operands for disjoint; the sample finds points inside both |
| `R0100#1` | V(A) | V(B) | its own answers contradict each other: disjoint by the cut, B inside A by the intersection |
| `R0044#0` | empty | V(A) | it takes A to lie inside B; the probe finds 43 points of A outside B |
| `P0052#1` | V(A) | empty, and its union is empty too | no interference found at all |

```
ADJ_POINTS=200 ADJ_SEED=20261230 adj membership.tcl union $(step R0100 1)
```

## 2. `P0050#1` — OCCT WRONG

A union of a 22-tooth gear prism with a revolve-bearing body. The two
results have one body each; as read the kernel's is 1.7e-3 larger in
volume, has 10.7 % more torus area and 0.6 % less plane area. Every vertex
of OCCT's result lies on the kernel's boundary (2.9e-7 mm), and vertices of
the kernel's lie up to 1,521 mm from OCCT's: the kernel's result has
boundary where OCCT's has none.

`difference_probe.tcl` around those vertices (ray parity, balls that hold
none of OCCT's boundary) finds two such neighbourhoods. In them the
operands side with the kernel alone at 8 of 40 points and with OCCT alone
at none (3 of 10 and none in the narrower run). One such point,
(−9406.91, 5473, −15696.1) mm, is inside operand A, outside operand B,
inside the kernel's result and outside OCCT's: OCCT's union lacks material
of A.

```
ADJ_TOP=6 ADJ_N=10 ADJ_SEED=20261230 adj difference_probe.tcl union $(step P0050 1)
ADJ_TOP=12 ADJ_N=20 ADJ_SEED=7 ADJ_FRACTION=0.02 adj difference_probe.tcl union $(step P0050 1)
ADJ_PTS="-9406.91 5473 -15696.1" adj ray_parity.tcl union $(step P0050 1)
#   (-9406.91 5473 -15696.1): A III B ooo kernel III OCCT ooo -> A union B is inside; agreeing: kernel
```

This row is where OCCT's point classifier fails: `bclassify` reports
operand A as read (25 sampled curves) as containing the point
(−4136.46, −3059.89, −23592.6) mm and the whole column of points below it
to beyond A's bounding box, and with it classes points near the kernel's
vertex (−1000, 2500, −23310.9) as inside A and outside both results — which
would be material missing from the kernel's union. By ray parity those
points are outside A, outside B and outside both results:

```
ADJ_PTS="-4136.46 -3059.89 -23592.6;-977.9632 2465.3786 -23309.6397;-987.2054 2462.5826 -23386.8579;-947.6964 2484.4204 -23371.6668" \
  adj ray_parity.tcl union $(step P0050 1)
```

## 3. The analytic rows

Eight `DISAGREE` rows carry no sampled curve. Two rows that do carry one
read the same way once it is refined, and are decided with them.

### Within what OCCT states of its own result — COMPARISON

`R0091#1`, `P0048#1`, `X00000006-00094#1`, `X00000006-00165#0`, `R0009#0`,
and — on their refined files (§5) — `P0034#0` and `X00000006-00121#1`.
The bound below says that OCCT cannot assert the difference; it does not
say the kernel is right. On `X00000006-00121#1`, where the difference is
65 mm², the difference is located and the kernel's side is measured
(further down).

In each the census agrees and one area per surface type differs by 1.3e-6
to 6.2e-6; volume and total area agree, except on `R0009#0` (below). The two
results have the same edges (`skeleton.tcl`: every edge point of each on
the other's boundary to 6e-12 mm on the analytic five). OCCT states a
tolerance on every edge and vertex of its result; a face's area is known to
OCCT to within its perimeter times that tolerance, and the difference is
inside it (`tolerance_band.tcl`):

| row | differs | difference, mm² | OCCT's bound for its own result, mm² | largest tolerance on OCCT's result |
|---|---|---|---|---|
| `R0091#1` | cylinder area, 1.3e-6 | 3.873e-9 | 2.009e-7 | 5.3e-7 mm |
| `P0048#1` | cylinder area, 1.8e-6 | 3.867e-7 | 1.368e-6 | 5.4e-7 mm |
| `X00000006-00094#1` | cylinder area, 2.1e-6 | 1.478e-7 | 1.896e-5 | 1.0e-5 mm |
| `X00000006-00165#0` | cone area, 1.8e-6 | 9.269e-9 | 1.356e-7 | 3.8e-7 mm |
| `R0009#0` | cylinder area, 6.2e-6 | 1.043e-9 | 3.292e-8 | 3.4e-7 mm |
| `P0034#0` (refined) | cone area, 3.9e-6 | 2.863e-9 | 8.736e-8 | 2.8e-7 mm |
| `X00000006-00121#1` (refined) | cone area, 3.1e-6 | 64.67 | 1,489 | 0.144 mm |

```
adj tolerance_band.tcl cut $(step R0091 1)        # union: P0048 1, X00000006-00094 1; cut: X00000006-00165 0, R0009 0
adj tolerance_band.tcl union $W/P0034/step000_a.step $W/P0034/step000_b.step $W/P0034/step000_ours.refined.step
adj tolerance_band.tcl cut $W/X00000006-00121/step001_a.refined.step $W/X00000006-00121/step001_b.step $W/X00000006-00121/step001_ours.refined.step
```

The first five are models micrometres across, where 1e-6 of a face is less
than OCCT's tolerance times its perimeter. The band is not widened for
them: the rows stay DISAGREE and carry a table entry.

`X00000006-00121#1` — one edge of OCCT's result. A cut on a model 5 m
across. The two results have the same 30 faces on the same 18 surfaces
(`faces.tcl`). 28 of them have one area in both to 0.33 mm² (6e-9 of the
face) or better; one cone face is 64.66 mm² larger in OCCT's result (of
1.54e6) and one cylinder face 8.57 mm² larger (of 6.53e6). Both are bounded
by the same edge of OCCT's result: the cone × cylinder intersection, one
edge 942.87 mm long that carries the largest tolerance of OCCT's result,
0.144 mm. `face_strip.tcl` measures, along every edge of each of the two
faces, how far that result's trim of the face lies outside the other's:

| face | areas differ by | OCCT's trim outside the kernel's | the kernel's outside OCCT's | where |
|---|---|---|---|---|
| cone (K 16, O 16) | 64.66 mm² | 64.88 mm² | 0.045 mm² | OCCT's 942.87 mm edge: up to 0.147 mm outside |
| cylinder (K 3, O 8) | 8.57 mm² | 8.59 mm² | 0.054 mm² | the same edge: up to 0.019 mm outside |

The strips are the difference. On that edge OCCT's two statements of the
curve — the 3D curve and the curve on the cone that trims the face — are
0.144 mm apart, and the 3D curve is 0.027 mm from operand A's boundary and
0.031 mm from operand B's, where an edge a cut makes lies on both. The
kernel's edges along the same curve are within 2e-8 mm of their curves on
the surface and 1.2e-8 mm of both operands; over the whole result every one of
9,843 points on the kernel's edges is within 8.7e-7 mm of an operand's
boundary, and 13 of 1,496 points on OCCT's edges are more than 1e-3 mm
from both (`edges_on_operands.tcl`). OCCT's result is inside the tolerance
it states and the kernel's trim is the one on the operands: COMPARISON.

```
F="cut $W/X00000006-00121/step001_a.refined.step $W/X00000006-00121/step001_b.step $W/X00000006-00121/step001_ours.refined.step"
adj faces.tcl $F
ADJ_KFACE=16 ADJ_OFACE=16 ADJ_M=64 adj face_strip.tcl $F
ADJ_KFACE=3 ADJ_OFACE=8 ADJ_M=64 adj face_strip.tcl $F
ADJ_M=16 adj skeleton.tcl $F
ADJ_M=16 ADJ_FAR=1e-3 adj edges_on_operands.tcl $F
```

The six other rows of this section rest on the bound and on one skeleton,
not on a located difference: `face_strip.tcl` has not been run on them.
Their differences are 1e-9 to 4e-7 mm², each 1e-6 to 6e-6 of one surface
type's area; this row's was 65 mm².

`R0009#0` — which side is right. The result is a cylinder (R 0.0142 mm,
height 0.0723 mm) less a box, 5.8e-6 m across; OCCT's has 13 faces to the
kernel's 12 (a cylinder face more, on the same surface) and a volume 2.6e-5
above the kernel's exact one. Quadrature on the operands' own numbers, with
no OCCT and no kernel boolean, gives the kernel's volume:

| | V(A − B), mm³ |
|---|---|
| quadrature, 2000 × 4000 | 1.991036477622e-7 |
| quadrature, 4000 × 8000 | 1.991036529975e-7 |
| kernel, exact | 1.9910365276608e-7 |
| OCCT's result | 1.99108836e-7 |

```
python3 sidecars/occt/adjudication/cylinder_minus_box.py $W/R0009/step000_a.step $W/R0009/step000_b.step
```

The kernel is right to 1.3e-9. OCCT's volume is inside what its tolerance
leaves open (result area × largest tolerance is 9e-4 of the volume), so the
row is a COMPARISON row, not an OCCT defect.

### OCCT's integrator on its own face — OCCT WRONG (`R0017#0`)

A union of two cones 5.5e6 mm across. The results have one skeleton
(5.3e-8 mm one way, 2.3e-4 mm the other) and differ in plane area by
4.3e-6. The plane face in question is bounded, in OCCT's result, by a
polyline of 38,977 poles. Its area from its boundary alone — the polygon
through 20,001 points of each edge, no surface integration — is the
kernel's face area to 1.6e-10; OCCT's surface integrator reads its own face
3.6e-5 (adaptive) and 9.8e-5 (fixed order) above that:

| | area, mm² |
|---|---|
| kernel's face as read, OCCT's integrator | 3.403910627762e12 |
| kernel's face, boundary polygon | 3.403910627785e12 |
| OCCT's face, boundary polygon | 3.403910628339e12 |
| OCCT's face, OCCT's adaptive integrator | 3.404034359510e12 |
| OCCT's face, OCCT's fixed-order integrator | 3.404244529109e12 |

```
adj plane_area.tcl union $(step R0017 0)
adj skeleton.tcl union $(step R0017 0)
```

OCCT's two integrators also give its own result's volume 1.0e-4 apart.
The two results are one shape; the number that differs is OCCT's measure of
its own face.

### OCCT's measure of the kernel's sphere face as read — COMPARISON (`C0104#0`, `pm_12_sphere_sphere_intersect_s1#0`)

The kernel has an exact volume on both rows and it is OCCT's own result's
volume to 1.3e-12 and 3.4e-13. The two results have one skeleton (every
edge point on the other's boundary to 2e-12 mm) on the same spheres.
`C0104#0`'s sphere area is 0.24π m² in closed form, 0.7539822368615503;
OCCT's own result has 0.7539822368624459.

What differs is OCCT's measure of the kernel's result *as read*: volume
2.8e-6 and 1.4e-6 high, sphere area 2.5e-6 and 1.2e-6 high, and OCCT's two
integrators disagree with each other on that shape (`C0104#0` volume:
84,823,203.29 fixed order, 84,823,240.24 adaptive, 84,823,001.65 true, in
mm³). The kernel writes the remainder of a sphere as one face with its
bounding arcs and no seam (on `C0104#0` OCCT's result holds the same
region as two faces). The export is legal and exact — its arcs lie on
OCCT's edges; the reading of that face is what OCCT mismeasures.

```
adj skeleton.tcl cut $(step C0104 0)
adj skeleton.tcl intersect $(step pm_12_sphere_sphere_intersect_s1 0)
```

The harness cannot make this comparison right: the kernel has no exact
area for an arc-bounded sphere face, so the area per type must go through
OCCT's reading. An exact kernel area for such faces would decide both rows
without OCCT's integrator.

## 4. OCCT's checker rejects OCCT's result; the reader's split; `X00000006-00121`

### OCCT INVALID RESULT — 3 rows

| row | OCCT's checker on OCCT's result | how the two results compare |
|---|---|---|
| `X00000006-00120#1` | `UnorientableShape`, `InvalidCurveOnSurface`, `InvalidSameParameterFlag` | analytic; volume agrees to 8e-13, area to 3.4e-11 |
| `X00000006-00044#3` | the same three | analytic; volume agrees to 6e-11, area as read to 1.1e-9 |
| `P0046#3` | the same three, on the refined files as on the exported ones | refined: volume agrees to 3.3e-10, area to 1.8e-9 |

On all three the booleans agree in every measure and only OCCT's checker
objects to OCCT's shape. (Without the reader-split rule below,
`X00000006-00044#3` reads as an `EXPORT_MISMATCH`, which outranks the
failure.)

### `C0118#0` — OPEN

OCCT's checker rejects OCCT's result here too (`BRepCheck_NotConnected`),
and that does not decide the row, because the kernel's result is not the
exact union either.

`C0118#0` is a union of two cylinders that interpenetrate by 1e-5 mm: A on
the z axis, R 500 mm, B on an axis parallel to x through y = 799.99999 mm,
R 300 mm; their overlap is a lens about 0.2 mm × 0.155 mm × 1e-5 mm,
1e-7 mm³. OCCT's result is one solid that its checker rejects and whose
volume reads V(A) − V(B), 0.5812 m³ for a union; its shells bound A ∪ B
point for point (ray parity, 200 of 200 sample points).

```
ADJ_N=200 ADJ_SEED=20261230 adj ray_sample.tcl union $(step C0118 0)
```

**The kernel's result on this row is not the exact union either.** It
returns two bodies, V(A) + V(B) = 2.560398012675681 m³, where the operands
overlap and the exact union is one body about 1e-16 m³ smaller. The
interpenetration, 1e-8 m, is below `TAU_MODEL` (1e-7 m), and the corpus
case is categorized CORRECT (its oracle admits `euler_target` 2 and a
volume within 5 %). Whether two unfused bodies is the right answer for a
contact below the model tolerance is the kernel owner's to rule. Until it
is ruled the row's entry is OPEN, and the row is outstanding.

### 10 further rows where OCCT's checker rejected its result as exported — WITHIN DERIVED BAND (9), OCCT INVALID RESULT (1)

`P0018#1`, `P0045#1`, `P0045#2`, `P0045#3`, `X00000006-00109#2`,
`X00000006-00149#3`, `X00000006-00149#4`, `X00000006-00164#1`,
`X00000006-00177#3`: an operand carries sampled curves, and OCCT's boolean
of the operands as exported — trimmed along chords — came out invalid by
its own checker, with tolerances of 3e-5 to 0.33 mm. On the refined files
(§5) OCCT's result is valid and every comparison is inside the band.
A rejection of this kind is one of the two things a refined reading is
allowed to answer (§5): the faces of a chord-trimmed operand meet, as read,
along chords that lie on neither face's surface between two samples, OCCT
carries that gap as edge tolerance, and its checker rejects what the
boolean builds from it. The refined run puts the same boolean and the same
checker to operands without the gap; the finding is tested again, not
excused. The
tenth, `P0046#3`, is in the table above.

### The reader's split — COMPARISON, fixed in the harness (22 rows)

All 22 `EXPORT_MISMATCH` rows of the run were one thing: the kernel writes
a face that winds around its surface (a band of a cylinder between two
circles) as one `ADVANCED_FACE` with two bounds and no seam edge — legal
STEP — and OCCT's reader cuts it along the surface's seam into two faces.
Across the run 46 shapes read with exactly one face more on a curved type
and the same distinct surfaces (35 on these rows, 10 on pair-matrix rows
that disagreed for their sampled curves, 1 on `P0018#1`). The shape is the
same; volume and area as read are held to the band as before.

The harness tells a seam split from another census difference
(`assay::occt_parity::reader_split_only`) by counting the kernel's file
itself (`step_refine::file_census`: faces and distinct surfaces per type,
the latter by the sidecar's own same-surface rule, and the faces with no
seam edge). A face count as read is a note, not a mismatch, when

- the shape as read lies on exactly the file's distinct surfaces, type by
  type — a cut makes no surface;
- no plane face was gained or lost; and
- each curved type has at least the file's faces and at most one more per
  seamless face of that type in the file (three more on a torus, which has
  two seams).

Two faces on one cylinder read as three faces on two cylinders is a
mismatch; so is one face more on a type whose faces all have a seam. All
46 shapes pass the rule. With it, 19 of the 22 rows are AGREE as exported,
2 agree on their refined files (`X00000006-00055#8`, `X00000006-00176#6`:
WITHIN DERIVED BAND), and `X00000006-00044#3` is the OCCT INVALID RESULT
row above.

What the rule leaves unchecked: it forgives a face count and nothing else,
and where the kernel has an exact volume or area the reading is still held
to it. But none of the 46 shapes has an exact kernel area, and 23 have no
exact volume either: for those the export check holds the shape as read to
its surfaces and its face counts only, and the comparison of the two
results is what holds the rest.

| now AGREE | rows |
|---|---|
| analytic (13) | `X00000006-00044#1`, `#2`; `X00000006-00093#3`, `#4`; `X00000006-00117#2`, `#3`, `#4`, `#5`, `#6`, `#8`; `X00000006-00176#2`, `#3`, `#4` |
| with sampled curves (6) | `X00000006-00055#7`; `X00000006-00070#4`; `X00000006-00121#2`, `#5`, `#6`, `#8` |

This is not a defect of the export. A reader that needs a seam builds one.

### `X00000006-00121#9`, `#10`, `#15`, `#16` — KERNEL WRONG in the run, fixed

On the run's kernel OCCT reads the kernel's result as 3 solids where the
kernel has 2 bodies and OCCT's own result has 2. The export is faithful;
the kernel's result is what is wrong. One body is written as a
`BREP_WITH_VOIDS` whose void shell lies outside its outer shell and inside
another body's: the kernel filed a void under a body that does not contain
it (`shell_body_clusters` read containment from boxes). The total volume
is right; the per-body membership is not.

```
# on the result file a replay of the case at the run's commit writes
python3 sidecars/occt/adjudication/void_shells.py $W/X00000006-00121/step009_ours.step
#   void shell #558 (4 faces) …: OUTSIDE its outer shell's box
#     it lies inside the box of shell #5739 (32 faces)
```

No other row of the run has it: every `BREP_WITH_VOIDS` among the kept
files has its voids inside its outer shell, and "N solids exported, M
read" is a finding of these four rows only.

Fixed in `fc470ccf` (`shell_body_clusters`: a void belongs to the lump it
is inside, by winding number). Replayed on that kernel, the four rows are
`AGREE` — 2 solids written, 2 read, 2 in OCCT's result — and the case's
other 13 rows keep the verdicts they had (`#1` still matches its
COMPARISON entry: every shape of the row within 1e-6 of what the entry
recorded on the run's kernel).

## 5. Rows that carry a sampled intersection curve

`kernel_v2::step_export` writes the intersection curve of two quadrics or a
torus as a polyline — a degree-1 B-spline through points that lie on both
surfaces — at render chord density. OCCT trims the faces along the chords,
so its reading of such a file differs from the kernel's shape by the
slivers between chord and curve: up to 3e-3 of a volume or an area. 237
of the run's DISAGREE rows carry such a curve, and so do 10 of its
OCCT_FAILED rows and 8 of its EXPORT_MISMATCH rows.

### The derived band

The band is not a number chosen for these rows. It is each row's own
sampling error, measured:

1. In a copy of each of the row's three files, every sampled curve is
   replaced by a C¹ cubic B-spline through the exported points, with the
   tangent of S₁ ∩ S₂ (`n₁ × n₂`) at each, S₁ and S₂ being the surfaces of
   the two faces the edge bounds — read from the file, nothing asked of the
   kernel. Each chord becomes 4 cubic pieces through 3 further points
   placed on S₁ ∩ S₂ by Newton's method (`assay::step_refine`). A chord's
   error on a turn of θ is θ²/8 of the radius; a cubic's is θ⁴/128, and
   1/256 of that at 4 pieces.
2. OCCT runs the boolean and all its measures again on the copies, and the
   same `judge` compares them at the same 1e-6.
3. The row's sampling error is how far each of OCCT's measures moved from
   the exported files to the refined ones (`refined.sampling` in the
   report). **The row's band on a volume or an area is that measured error
   plus 1e-6**: a row whose refined reading agrees at 1e-6 differs, as
   exported, by no more than its own sampling error plus the band.

A row inside its derived band has verdict `AGREE_REFINED`. A row outside
it keeps its verdict and is adjudicated by itself.

Two things a clean refined reading cannot answer, so that a row with either
keeps its as-exported verdict (`refined.withheld` in the report):

- **A difference of shape as exported.** Chords move a volume, an area, an
  area per surface type, and can make OCCT's checker reject OCCT's result
  (§4). They do not make a body, a surface or an empty result. A row whose
  as-exported reading has a body count, a census of distinct surfaces, an
  operand or a result that OCCT read differently, or a boolean OCCT could
  not run, is not `AGREE_REFINED` whatever the refined reading finds.
  No row is kept from `AGREE_REFINED` by this alone: the 12 rows of the run
  that carry such a finding (7 after the replays) also differ on their
  refined files.
- **A curve outside the regime the refinement was measured in.** The
  refinement rests on a chord turning a little: Newton from a chord then
  lands on the arc that chord samples, and a cubic follows it. The export
  does not promise that — it bounds a chord's sag (that of a 2π/n_seg step
  on the smallest local radius of the two surfaces), not its turn — so the
  turn is measured: each chord's sagitta as a fraction of its length,
  tan(θ/4)/2 for a chord of a circle that turns θ
  (`refined.max_sagitta_over_chord`). Over the 54,970 chords of the 39,723
  sampled curves in the 324 files the run kept that carry one, the largest
  is 0.0262, a turn of 12°. That measurement is the bound
  (`step_refine::MAX_SAGITTA_OVER_CHORD`), with no margin over it: it is
  the regime in which the density table below shows the reading converged,
  and nothing was measured beyond it. A file with a chord beyond it, or
  with a polyline that turns back on itself, is flagged and its row is not
  `AGREE_REFINED`. No row is: the largest ratio among the 249 rows of the
  run that took the refined reading is 0.0262.

The refined file is a function of the exported file alone (entities are
walked in id order), so a row reads the same on every run.

What the refinement cannot hide: the points, the surfaces and the topology
are the export's. A sample that does not lie on both of its surfaces
(beyond 1e-9·(1 + |p|) of the file's millimetres) is an export finding and
its curve is left as written — the run has none (249 rows read this way;
the largest distance of a sample from one of its surfaces is 1.2e-8 mm). A
face on the wrong side of a curve, a missing face or body, a wrong surface
all survive refinement:
the run's `pm_06_cylinder_cone_*_s1` rows (next) differ by 3.6e-6 to
2.5e-5 in area *after* it, under 2.6e-5 to 7.6e-5 of chord error as
exported — and agree after it once the kernel is fixed.

### What it decides

The run's 255 rows that carry a sampled curve and did not agree as first
judged:

| as first judged | rows | now |
|---|---|---|
| `DISAGREE` | 237 | 218 WITHIN DERIVED BAND; 10 OCCT WRONG; 4 KERNEL WRONG in the run, fixed (now `AGREE`); 2 KERNEL WRONG in the run, fixed (now `AGREE_REFINED`); 2 COMPARISON; 1 KERNEL WRONG in the run, now a typed error (not compared) |
| `OCCT_FAILED` | 10 | 9 WITHIN DERIVED BAND; 1 OCCT INVALID RESULT |
| `EXPORT_MISMATCH` | 8 | 6 COMPARISON, now `AGREE`; 2 WITHIN DERIVED BAND |

249 rows take the refined reading (504 s of OCCT in all); 229 of them are
inside their derived band. On those 229 the largest volume or area
difference as exported runs from 5.9e-08 to 2.7e-03 (median
2.6e-05); refined, its median is 3.6e-10 and its largest
6.4e-07. In 458 of 458 of their volume and area comparisons the
difference as exported is no more than the measured sampling error of the
two results plus 1e-6 (`diffs.result_*_as_read` against `refined.sampling`
in the report).

The rows outside their derived band are adjudicated by themselves: the 10
OCCT WRONG rows of §1, §2 and `X00000006-00017#3` (below), the 2 COMPARISON
rows `P0034#0` and `X00000006-00121#1` (§3), `P0046#3` (§4), and the 7
rows that were KERNEL WRONG in the run.

These are the run's numbers. With the four replayed cases the report holds
231 `AGREE_REFINED` rows: the cut and the union of
`pm_06_cylinder_cone_*_s1` are inside their derived band on the fixed
kernel.

Density. The same run judged at 2, 4 and 8 cubic pieces per chord:

| pieces per chord | `AGREE_REFINED` | rows whose verdict differs from the one at 4 |
|---|---|---|
| 2 | 228 | `X00000006-00177#3` DISAGREE (result cone area, both measured by OCCT: kernel's result as read 5.886414291335e-4 vs OCCT's result 5.886406832613e-4 (relative difference 1.267e-6, band 1e-6)) |
| 4 | 229 | none |
| 8 | 229 | none |

The seven rows that were KERNEL WRONG in the run:

- `pm_06_cylinder_cone_cut_s1#0`, `…union_s1#0`, `…intersect_s1#0`. One
  region — the sliver of the cylinder outside the cone, bounded by a plane
  piece of 543.24 mm², a cylinder piece of 538.70 mm² and a cone piece of
  764.94 mm² — is mis-assigned in all three. The cut returns one body for
  two (the sliver is the second); the union lacks it (closed by the cone
  piece where the other two belong); the intersection contains it (closed
  by the plane and cylinder pieces where the cone piece belongs). The area
  per type of the kernel's result as read, less OCCT's, on the refined
  files of the run, in mm²:

  | row | plane | cylinder | cone | bodies | volume, of the result |
  |---|---|---|---|---|---|
  | cut s1 | −543.24 | −538.70 | −764.94 | 1 vs 2 | −2.8e-8 |
  | union s1 | −543.24 | −538.70 | +764.94 | 1 vs 1 | −2.9e-8 |
  | intersect s1 | +543.24 | +538.70 | −764.94 | 1 vs 1 | +3.5e-8 |

  The union and the intersection have the right body count and a volume
  inside the band: the area per surface type is the only comparison that
  sees them.

  Fixed in `298fb8f9` (`stage4_correct::loop_seed`: §4.3.3's curve that
  the removals reduce to one point). Replayed on a kernel with it, the cut
  has its two bodies and the cut and the union are `AGREE_REFINED`
  (refined, the largest volume or area difference is 7.1e-10 and
  1.4e-08). The intersection stops there as a typed
  `TessellationFailed`: a loud error in place of a silent wrong,
  open under roadmap F6's §4.4.2 restoration (one edge per curve) —
  applying §4.3.4 to the open curves was measured not to clear it. Its
  case is then not CORRECT and its boolean is not compared.
- `X00000006-00121#9`, `#10`, `#15`, `#16`: §4.

`X00000006-00017#3` (OCCT WRONG). A cut by a cylinder whose end cap lies at
x = −0.5178 mm. OCCT's result has a lens of that cap as a face (area
5.56e-4 mm², two edges) and a strip of the cylinder beside it; the kernel's
has neither. Just behind the lens, inside the tool, OCCT's result has
material and operand A has none:

```
ADJ_PTS="-0.5176 -0.0858 1.5062;-0.51777 -0.0858 1.5062;-0.5180 -0.0858 1.5062;-0.3 -0.0858 1.5065" \
  adj ray_parity.tcl cut $(step X00000006-00017 3)
#   (-0.5176 -0.0858 1.5062): A ooo B III kernel ooo OCCT III -> A cut B is outside; agreeing: kernel
adj faces.tcl cut $(step X00000006-00017 3)
```

### The kernel-side change that would make the refined reading unnecessary

The refined reading stands in for an export the kernel does not have. Two
changes to `kernel_v2::step_export` would each decide the same rows at the
first reading, and neither is made here:

- **Write a `Curve::SurfacePair` edge as the cubic the refinement builds**
  (a degree-3 B-spline through the same points with tangent `n₁ × n₂`, at 4
  pieces per chord, or as a `SURFACE_CURVE` / `INTERSECTION_CURVE` naming
  its two surfaces). Measured with the harness doing that rewrite on the
  exported files, in the B-spline form only: it decides 229 rows of
  the run — the 218 DISAGREE rows, the 9 OCCT_FAILED rows and the 2
  EXPORT_MISMATCH rows above. A downstream CAD system reading the file gets
  the same benefit.
- **An exact volume and area for faces bounded by surface-pair curves**
  (the kernel reports `exact volume unavailable` on 451 of the 2,000 rows
  and `exact surface area unavailable` on 1,113). It would take OCCT's
  reading of the kernel's result out of the comparison of totals; the area
  per surface type would still go through the reading.

## Appendix — every row of the run that did not agree as first judged

"As exported" and "refined" are the largest of the row's volume and area
differences in that reading (relative; `—` where the reading has none).
A row marked COMPARISON, now `AGREE` is a reader's split (§4).

| row | op | as first judged | verdict | as exported | refined |
|---|---|---|---|---|---|
| `pm_04_plane_torus_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.6e-05 | 4.8e-11 |
| `pm_04_plane_torus_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.8e-05 | 4.0e-10 |
| `pm_04_plane_torus_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.3e-05 | 1.4e-11 |
| `pm_04_plane_torus_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.9e-05 | 1.8e-10 |
| `pm_04_plane_torus_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.1e-05 | 2.3e-10 |
| `pm_04_plane_torus_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.5e-05 | 1.3e-11 |
| `pm_04_plane_torus_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.4e-04 | 4.1e-10 |
| `pm_04_plane_torus_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.4e-04 | 4.6e-09 |
| `pm_04_plane_torus_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.2e-04 | 1.3e-10 |
| `pm_05_cylinder_cylinder_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.6e-05 | 6.7e-09 |
| `pm_05_cylinder_cylinder_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.9e-05 | 2.4e-08 |
| `pm_05_cylinder_cylinder_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.2e-05 | 4.6e-11 |
| `pm_05_cylinder_cylinder_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-05 | 9.1e-09 |
| `pm_05_cylinder_cylinder_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 6.2e-05 | 4.3e-08 |
| `pm_05_cylinder_cylinder_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.7e-05 | 1.4e-11 |
| `pm_05_cylinder_cylinder_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 3.1e-04 | 1.4e-10 |
| `pm_05_cylinder_cylinder_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.1e-04 | 1.7e-10 |
| `pm_05_cylinder_cylinder_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 4.8e-04 | 5.2e-10 |
| `pm_06_cylinder_cone_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.2e-05 | 9.6e-09 |
| `pm_06_cylinder_cone_union_s1#0` | union | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE_REFINED`) | 2.6e-05 | 3.6e-06 |
| `pm_06_cylinder_cone_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 7.2e-05 | 4.8e-08 |
| `pm_06_cylinder_cone_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-05 | 2.1e-10 |
| `pm_06_cylinder_cone_cut_s1#0` | cut | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE_REFINED`) | 5.7e-05 | 2.5e-05 |
| `pm_06_cylinder_cone_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.3e-04 | 8.8e-08 |
| `pm_06_cylinder_cone_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 6.8e-05 | 1.4e-10 |
| `pm_06_cylinder_cone_intersect_s1#0` | intersect | DISAGREE | KERNEL WRONG in the run, now a typed error (not compared) | 7.6e-05 | 7.4e-06 |
| `pm_06_cylinder_cone_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.0e-04 | 3.7e-09 |
| `pm_07_cylinder_sphere_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.8e-05 | 1.5e-08 |
| `pm_07_cylinder_sphere_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.1e-05 | 1.9e-08 |
| `pm_07_cylinder_sphere_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.5e-05 | 4.4e-08 |
| `pm_07_cylinder_sphere_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 6.8e-05 | 4.3e-08 |
| `pm_07_cylinder_sphere_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.0e-05 | 4.4e-08 |
| `pm_07_cylinder_sphere_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 6.6e-05 | 7.6e-08 |
| `pm_07_cylinder_sphere_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.1e-04 | 6.2e-08 |
| `pm_07_cylinder_sphere_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 6.4e-04 | 9.8e-09 |
| `pm_07_cylinder_sphere_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.1e-04 | 7.1e-09 |
| `pm_08_cylinder_torus_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.8e-05 | 3.4e-11 |
| `pm_08_cylinder_torus_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.2e-05 | 4.5e-11 |
| `pm_08_cylinder_torus_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.9e-05 | 1.3e-09 |
| `pm_08_cylinder_torus_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.3e-05 | 1.5e-11 |
| `pm_08_cylinder_torus_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.3e-05 | 2.8e-11 |
| `pm_08_cylinder_torus_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.6e-05 | 1.5e-10 |
| `pm_08_cylinder_torus_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.8e-04 | 3.0e-10 |
| `pm_08_cylinder_torus_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 4.0e-04 | 4.7e-10 |
| `pm_08_cylinder_torus_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 9.3e-05 | 3.3e-10 |
| `pm_09_cone_cone_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.4e-05 | 2.2e-10 |
| `pm_09_cone_cone_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 5.5e-05 | 5.3e-11 |
| `pm_09_cone_cone_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.8e-05 | 1.7e-07 |
| `pm_09_cone_cone_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.8e-05 | 3.1e-10 |
| `pm_09_cone_cone_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.9e-05 | 7.2e-11 |
| `pm_09_cone_cone_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.6e-05 | 1.8e-08 |
| `pm_09_cone_cone_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.5e-04 | 7.4e-10 |
| `pm_09_cone_cone_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 4.4e-04 | 6.3e-10 |
| `pm_09_cone_cone_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.6e-04 | 1.1e-07 |
| `pm_10_cone_sphere_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.6e-05 | 3.1e-10 |
| `pm_10_cone_sphere_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.1e-05 | 7.1e-10 |
| `pm_10_cone_sphere_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.2e-05 | 1.0e-08 |
| `pm_10_cone_sphere_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.4e-05 | 6.6e-10 |
| `pm_10_cone_sphere_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.2e-05 | 4.6e-10 |
| `pm_10_cone_sphere_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.0e-04 | 2.9e-08 |
| `pm_10_cone_sphere_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 3.6e-04 | 6.4e-09 |
| `pm_10_cone_sphere_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 4.8e-04 | 5.8e-09 |
| `pm_10_cone_sphere_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 7.8e-05 | 3.1e-08 |
| `pm_11_cone_torus_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.8e-05 | 3.2e-11 |
| `pm_11_cone_torus_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.4e-05 | 1.4e-11 |
| `pm_11_cone_torus_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.9e-05 | 8.6e-09 |
| `pm_11_cone_torus_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 9.9e-05 | 2.1e-10 |
| `pm_11_cone_torus_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.4e-05 | 1.7e-11 |
| `pm_11_cone_torus_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 7.4e-06 | 8.2e-09 |
| `pm_11_cone_torus_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.0e-04 | 2.0e-10 |
| `pm_11_cone_torus_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 4.5e-04 | 3.6e-10 |
| `pm_11_cone_torus_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 8.6e-04 | 4.3e-10 |
| `pm_12_sphere_sphere_intersect_s1#0` | intersect | DISAGREE | COMPARISON | 1.4e-06 | — |
| `pm_13_sphere_torus_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.3e-05 | 2.1e-09 |
| `pm_13_sphere_torus_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.2e-05 | 5.3e-10 |
| `pm_13_sphere_torus_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.6e-05 | 1.4e-11 |
| `pm_13_sphere_torus_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 6.4e-06 | 2.4e-09 |
| `pm_13_sphere_torus_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.3e-05 | 2.5e-11 |
| `pm_13_sphere_torus_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-05 | 2.6e-11 |
| `pm_13_sphere_torus_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 9.2e-04 | 4.8e-10 |
| `pm_13_sphere_torus_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.3e-04 | 1.9e-10 |
| `pm_13_sphere_torus_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 3.1e-04 | 1.9e-10 |
| `pm_14_torus_torus_union_s0#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.3e-05 | 7.9e-11 |
| `pm_14_torus_torus_union_s1#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.2e-05 | 5.0e-10 |
| `pm_14_torus_torus_union_s2#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.4e-05 | 4.9e-09 |
| `pm_14_torus_torus_cut_s0#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.8e-05 | 2.4e-11 |
| `pm_14_torus_torus_cut_s1#0` | cut | DISAGREE | WITHIN DERIVED BAND | 5.9e-06 | 1.5e-09 |
| `pm_14_torus_torus_cut_s2#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.3e-06 | 6.6e-09 |
| `pm_14_torus_torus_intersect_s0#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.9e-04 | 1.3e-10 |
| `pm_14_torus_torus_intersect_s1#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 8.6e-04 | 1.8e-10 |
| `pm_14_torus_torus_intersect_s2#0` | intersect | DISAGREE | WITHIN DERIVED BAND | 7.7e-04 | 5.4e-10 |
| `R0009#0` | cut | DISAGREE | COMPARISON | 2.6e-05 | — |
| `R0015#1` | union | DISAGREE | WITHIN DERIVED BAND | 1.4e-05 | 6.4e-07 |
| `R0017#0` | union | DISAGREE | OCCT WRONG | 1.2e-06 | — |
| `R0019#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.6e-05 | 3.9e-10 |
| `R0020#1` | cut | DISAGREE | WITHIN DERIVED BAND | 4.4e-06 | 2.1e-12 |
| `R0025#1` | cut | DISAGREE | WITHIN DERIVED BAND | 4.5e-07 | 6.1e-13 |
| `R0026#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.9e-05 | 2.8e-11 |
| `R0026#1` | union | DISAGREE | WITHIN DERIVED BAND | 1.9e-06 | 1.3e-11 |
| `R0028#0` | union | DISAGREE | WITHIN DERIVED BAND | 9.2e-06 | 1.4e-10 |
| `R0028#1` | union | DISAGREE | WITHIN DERIVED BAND | 1.6e-05 | 7.8e-09 |
| `R0032#0` | cut | DISAGREE | OCCT WRONG | 1.3e-01 | 1.3e-01 |
| `R0035#3` | union | DISAGREE | WITHIN DERIVED BAND | 1.6e-06 | 1.5e-12 |
| `R0038#2` | cut | DISAGREE | WITHIN DERIVED BAND | 8.0e-05 | 3.7e-11 |
| `R0044#0` | union | DISAGREE | OCCT WRONG | 4.4e-02 | 4.4e-02 |
| `R0050#0` | cut | DISAGREE | WITHIN DERIVED BAND | 9.1e-06 | 4.9e-12 |
| `R0050#1` | union | DISAGREE | WITHIN DERIVED BAND | 3.9e-06 | 1.2e-11 |
| `R0051#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-05 | 1.7e-10 |
| `R0053#1` | union | DISAGREE | WITHIN DERIVED BAND | 7.5e-07 | 3.3e-13 |
| `R0059#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.7e-05 | 3.1e-10 |
| `R0059#1` | union | DISAGREE | WITHIN DERIVED BAND | 5.0e-06 | 6.7e-11 |
| `R0070#1` | cut | DISAGREE | WITHIN DERIVED BAND | 2.4e-05 | 6.8e-11 |
| `R0074#0` | union | DISAGREE | WITHIN DERIVED BAND | 7.7e-06 | 1.1e-10 |
| `R0077#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.1e-05 | 1.3e-11 |
| `R0085#0` | union | DISAGREE | WITHIN DERIVED BAND | 5.0e-06 | 1.6e-09 |
| `R0085#1` | union | DISAGREE | WITHIN DERIVED BAND | 4.1e-05 | 2.1e-11 |
| `R0090#3` | union | DISAGREE | WITHIN DERIVED BAND | 8.6e-06 | 9.9e-08 |
| `R0091#1` | cut | DISAGREE | COMPARISON | 1.9e-07 | — |
| `R0096#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.9e-05 | 2.7e-10 |
| `R0100#1` | union | DISAGREE | OCCT WRONG | 7.2e-02 | 7.2e-02 |
| `C0052#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.6e-05 | 4.1e-11 |
| `C0053#0` | cut | DISAGREE | WITHIN DERIVED BAND | 6.2e-05 | 4.3e-09 |
| `C0054#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.4e-05 | 1.2e-09 |
| `C0065#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-05 | 3.4e-08 |
| `C0066#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-05 | 9.8e-11 |
| `C0104#0` | cut | DISAGREE | COMPARISON | 2.8e-06 | — |
| `C0106#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.5e-05 | 7.0e-11 |
| `C0118#0` | union | OCCT_FAILED | OPEN | 7.7e-01 | — |
| `P0003#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.3e-04 | 5.3e-10 |
| `P0005#1` | union | DISAGREE | OCCT WRONG | 5.6e-02 | 5.6e-02 |
| `P0007#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.8e-05 | 4.9e-09 |
| `P0017#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.0e-04 | 3.6e-08 |
| `P0018#0` | union | DISAGREE | WITHIN DERIVED BAND | 4.8e-05 | 4.9e-11 |
| `P0018#1` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 4.1e-05 | 2.1e-10 |
| `P0022#1` | cut | DISAGREE | WITHIN DERIVED BAND | 3.9e-06 | 9.9e-09 |
| `P0022#3` | cut | DISAGREE | WITHIN DERIVED BAND | 4.8e-07 | 7.3e-09 |
| `P0025#1` | union | DISAGREE | WITHIN DERIVED BAND | 9.6e-06 | 1.0e-11 |
| `P0025#2` | intersect | DISAGREE | WITHIN DERIVED BAND | 6.5e-07 | 1.8e-09 |
| `P0027#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-04 | 8.8e-10 |
| `P0027#1` | cut | DISAGREE | WITHIN DERIVED BAND | 8.6e-05 | 6.7e-11 |
| `P0027#2` | cut | DISAGREE | WITHIN DERIVED BAND | 3.5e-04 | 2.3e-10 |
| `P0027#3` | cut | DISAGREE | WITHIN DERIVED BAND | 3.4e-05 | 8.5e-11 |
| `P0027#5` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-04 | 5.5e-11 |
| `P0032#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.6e-06 | 1.1e-10 |
| `P0033#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.6e-05 | 5.6e-08 |
| `P0033#1` | cut | DISAGREE | WITHIN DERIVED BAND | 1.0e-06 | 4.1e-08 |
| `P0034#0` | union | DISAGREE | COMPARISON | 9.5e-07 | 6.0e-10 |
| `P0034#1` | cut | DISAGREE | WITHIN DERIVED BAND | 8.5e-05 | 1.4e-07 |
| `P0036#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.0e-04 | 2.6e-09 |
| `P0037#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.7e-05 | 1.8e-11 |
| `P0040#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.5e-06 | 1.4e-11 |
| `P0042#0` | union | DISAGREE | OCCT WRONG | 8.3e-02 | 8.3e-02 |
| `P0043#2` | union | DISAGREE | OCCT WRONG | 9.1e-02 | 9.1e-02 |
| `P0045#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.4e-05 | 3.3e-11 |
| `P0045#1` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 6.0e-05 | 4.0e-11 |
| `P0045#2` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 5.4e-05 | 2.7e-10 |
| `P0045#3` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 2.2e-05 | 7.2e-11 |
| `P0046#3` | union | OCCT_FAILED | OCCT INVALID RESULT | 2.4e-05 | 1.8e-09 |
| `P0048#1` | union | DISAGREE | COMPARISON | 8.1e-07 | — |
| `P0049#1` | cut | DISAGREE | WITHIN DERIVED BAND | 1.1e-06 | 1.4e-10 |
| `P0050#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.8e-05 | 4.1e-11 |
| `P0050#1` | union | DISAGREE | OCCT WRONG | 1.7e-03 | 1.7e-03 |
| `P0052#1` | cut | DISAGREE | OCCT WRONG | 2.0e-01 | 2.0e-01 |
| `P0055#3` | union | DISAGREE | WITHIN DERIVED BAND | 1.1e-05 | 3.5e-11 |
| `P0058#1` | cut | DISAGREE | WITHIN DERIVED BAND | 3.0e-05 | 1.9e-08 |
| `P0059#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.1e-05 | 9.6e-11 |
| `X00000006-00007#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.6e-04 | 1.5e-08 |
| `X00000006-00017#3` | cut | DISAGREE | OCCT WRONG | 9.4e-05 | 9.2e-05 |
| `X00000006-00017#6` | union | DISAGREE | WITHIN DERIVED BAND | 1.3e-06 | 4.5e-09 |
| `X00000006-00023#1` | cut | DISAGREE | WITHIN DERIVED BAND | 3.5e-05 | 1.1e-09 |
| `X00000006-00027#2` | cut | DISAGREE | WITHIN DERIVED BAND | 7.7e-05 | 4.6e-08 |
| `X00000006-00027#5` | cut | DISAGREE | WITHIN DERIVED BAND | 4.8e-05 | 6.9e-09 |
| `X00000006-00028#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.1e-05 | 1.2e-10 |
| `X00000006-00028#1` | cut | DISAGREE | WITHIN DERIVED BAND | 5.4e-06 | 7.5e-08 |
| `X00000006-00032#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.2e-05 | 2.5e-11 |
| `X00000006-00032#1` | cut | DISAGREE | WITHIN DERIVED BAND | 4.5e-06 | 2.5e-11 |
| `X00000006-00044#1` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.2e-09 | — |
| `X00000006-00044#2` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 5.1e-11 | — |
| `X00000006-00044#3` | intersect | EXPORT_MISMATCH | OCCT INVALID RESULT | 1.6e-09 | — |
| `X00000006-00044#5` | cut | DISAGREE | WITHIN DERIVED BAND | 2.5e-06 | 8.1e-12 |
| `X00000006-00055#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.2e-04 | 1.5e-09 |
| `X00000006-00055#6` | union | DISAGREE | WITHIN DERIVED BAND | 5.1e-06 | 1.6e-10 |
| `X00000006-00055#7` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 0.0e+00 | — |
| `X00000006-00055#8` | cut | EXPORT_MISMATCH | WITHIN DERIVED BAND | 4.6e-06 | 3.7e-10 |
| `X00000006-00070#3` | union | DISAGREE | WITHIN DERIVED BAND | 2.9e-06 | 3.7e-11 |
| `X00000006-00070#4` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 2.7e-10 | — |
| `X00000006-00073#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.7e-05 | 3.2e-11 |
| `X00000006-00073#1` | cut | DISAGREE | WITHIN DERIVED BAND | 1.4e-04 | 3.0e-09 |
| `X00000006-00073#2` | cut | DISAGREE | WITHIN DERIVED BAND | 2.3e-06 | 9.9e-10 |
| `X00000006-00073#3` | union | DISAGREE | WITHIN DERIVED BAND | 1.3e-06 | 3.5e-11 |
| `X00000006-00074#3` | cut | DISAGREE | WITHIN DERIVED BAND | 1.8e-04 | 9.4e-09 |
| `X00000006-00074#6` | union | DISAGREE | WITHIN DERIVED BAND | 1.6e-05 | 2.3e-10 |
| `X00000006-00075#3` | union | DISAGREE | WITHIN DERIVED BAND | 1.9e-06 | 1.3e-08 |
| `X00000006-00082#1` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.9e-05 | 1.4e-11 |
| `X00000006-00085#3` | intersect | DISAGREE | WITHIN DERIVED BAND | 1.3e-04 | 9.5e-11 |
| `X00000006-00092#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.5e-05 | 1.4e-11 |
| `X00000006-00093#0` | cut | DISAGREE | WITHIN DERIVED BAND | 1.6e-05 | 3.5e-12 |
| `X00000006-00093#3` | cut | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 2.8e-11 | — |
| `X00000006-00093#4` | cut | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 5.8e-11 | — |
| `X00000006-00094#1` | union | DISAGREE | COMPARISON | 3.9e-07 | — |
| `X00000006-00099#4` | cut | DISAGREE | WITHIN DERIVED BAND | 1.9e-04 | 8.3e-09 |
| `X00000006-00102#1` | cut | DISAGREE | WITHIN DERIVED BAND | 7.0e-05 | 3.4e-09 |
| `X00000006-00109#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.9e-05 | 2.8e-11 |
| `X00000006-00109#1` | cut | DISAGREE | WITHIN DERIVED BAND | 1.8e-06 | 4.2e-10 |
| `X00000006-00109#2` | union | OCCT_FAILED | WITHIN DERIVED BAND | 1.1e-05 | 1.5e-09 |
| `X00000006-00117#2` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.4e-08 | — |
| `X00000006-00117#3` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 4.7e-09 | — |
| `X00000006-00117#4` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.9e-10 | — |
| `X00000006-00117#5` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 2.7e-10 | — |
| `X00000006-00117#6` | cut | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.7e-10 | — |
| `X00000006-00117#8` | cut | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 3.5e-15 | — |
| `X00000006-00118#0` | cut | DISAGREE | WITHIN DERIVED BAND | 3.0e-05 | 3.8e-09 |
| `X00000006-00119#5` | cut | DISAGREE | WITHIN DERIVED BAND | 4.5e-04 | 3.9e-09 |
| `X00000006-00120#1` | union | OCCT_FAILED | OCCT INVALID RESULT | 3.4e-11 | — |
| `X00000006-00121#0` | union | DISAGREE | WITHIN DERIVED BAND | 1.4e-05 | 2.0e-10 |
| `X00000006-00121#1` | cut | DISAGREE | COMPARISON | 8.4e-06 | 5.2e-07 |
| `X00000006-00121#2` | cut | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 4.3e-08 | — |
| `X00000006-00121#5` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 0.0e+00 | — |
| `X00000006-00121#6` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 0.0e+00 | — |
| `X00000006-00121#8` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 5.2e-08 | — |
| `X00000006-00121#9` | union | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE`) | 6.6e-06 | 6.6e-06 |
| `X00000006-00121#10` | union | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE`) | 6.6e-06 | 6.6e-06 |
| `X00000006-00121#14` | union | DISAGREE | WITHIN DERIVED BAND | 1.5e-05 | 6.7e-12 |
| `X00000006-00121#15` | union | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE`) | 5.1e-06 | 5.1e-06 |
| `X00000006-00121#16` | union | DISAGREE | KERNEL WRONG in the run, fixed (now `AGREE`) | 5.0e-06 | 5.0e-06 |
| `X00000006-00122#0` | union | DISAGREE | WITHIN DERIVED BAND | 2.8e-05 | 3.7e-11 |
| `X00000006-00122#1` | union | DISAGREE | WITHIN DERIVED BAND | 1.2e-05 | 3.5e-11 |
| `X00000006-00125#4` | cut | DISAGREE | WITHIN DERIVED BAND | 4.4e-04 | 4.6e-10 |
| `X00000006-00126#0` | union | DISAGREE | WITHIN DERIVED BAND | 8.1e-06 | 3.9e-11 |
| `X00000006-00126#7` | cut | DISAGREE | WITHIN DERIVED BAND | 4.1e-07 | 5.8e-10 |
| `X00000006-00127#2` | union | DISAGREE | OCCT WRONG | 6.9e-02 | 6.9e-02 |
| `X00000006-00130#1` | union | DISAGREE | WITHIN DERIVED BAND | 2.5e-05 | 1.6e-11 |
| `X00000006-00133#0` | cut | DISAGREE | WITHIN DERIVED BAND | 5.3e-05 | 5.0e-11 |
| `X00000006-00138#1` | union | DISAGREE | WITHIN DERIVED BAND | 1.4e-05 | 9.3e-09 |
| `X00000006-00138#2` | union | DISAGREE | WITHIN DERIVED BAND | 9.7e-06 | 1.8e-08 |
| `X00000006-00139#3` | cut | DISAGREE | WITHIN DERIVED BAND | 7.0e-06 | 2.7e-09 |
| `X00000006-00149#2` | intersect | DISAGREE | WITHIN DERIVED BAND | 8.7e-04 | 1.0e-09 |
| `X00000006-00149#3` | union | OCCT_FAILED | WITHIN DERIVED BAND | 2.0e-05 | 1.6e-11 |
| `X00000006-00149#4` | union | OCCT_FAILED | WITHIN DERIVED BAND | 3.0e-05 | 3.4e-11 |
| `X00000006-00154#4` | cut | DISAGREE | WITHIN DERIVED BAND | 1.6e-05 | 2.8e-10 |
| `X00000006-00154#6` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-04 | 6.7e-08 |
| `X00000006-00155#10` | cut | DISAGREE | WITHIN DERIVED BAND | 1.5e-05 | 2.0e-10 |
| `X00000006-00156#7` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-06 | 3.8e-08 |
| `X00000006-00156#11` | union | DISAGREE | WITHIN DERIVED BAND | 1.9e-05 | 2.8e-07 |
| `X00000006-00156#13` | union | DISAGREE | WITHIN DERIVED BAND | 5.9e-08 | 2.2e-09 |
| `X00000006-00157#1` | cut | DISAGREE | WITHIN DERIVED BAND | 7.5e-06 | 5.4e-11 |
| `X00000006-00158#1` | union | DISAGREE | WITHIN DERIVED BAND | 5.6e-06 | 5.4e-11 |
| `X00000006-00161#0` | cut | DISAGREE | WITHIN DERIVED BAND | 4.0e-04 | 1.9e-09 |
| `X00000006-00162#2` | intersect | DISAGREE | WITHIN DERIVED BAND | 3.5e-04 | 2.3e-09 |
| `X00000006-00162#3` | cut | DISAGREE | WITHIN DERIVED BAND | 3.6e-04 | 5.4e-09 |
| `X00000006-00162#4` | cut | DISAGREE | WITHIN DERIVED BAND | 5.8e-04 | 1.3e-07 |
| `X00000006-00164#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.9e-06 | 2.0e-08 |
| `X00000006-00164#1` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 7.3e-06 | 2.9e-09 |
| `X00000006-00165#0` | cut | DISAGREE | COMPARISON | 7.4e-08 | — |
| `X00000006-00168#1` | union | DISAGREE | WITHIN DERIVED BAND | 6.7e-06 | 8.3e-11 |
| `X00000006-00168#2` | cut | DISAGREE | WITHIN DERIVED BAND | 2.1e-04 | 4.7e-10 |
| `X00000006-00168#3` | cut | DISAGREE | WITHIN DERIVED BAND | 2.7e-03 | 5.3e-09 |
| `X00000006-00168#4` | cut | DISAGREE | WITHIN DERIVED BAND | 7.6e-05 | 1.1e-10 |
| `X00000006-00169#1` | cut | DISAGREE | WITHIN DERIVED BAND | 3.9e-05 | 1.2e-10 |
| `X00000006-00171#6` | union | DISAGREE | WITHIN DERIVED BAND | 6.2e-06 | 8.8e-11 |
| `X00000006-00175#0` | union | DISAGREE | WITHIN DERIVED BAND | 3.7e-06 | 6.2e-13 |
| `X00000006-00176#1` | cut | DISAGREE | WITHIN DERIVED BAND | 4.5e-04 | 7.7e-09 |
| `X00000006-00176#2` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 5.2e-09 | — |
| `X00000006-00176#3` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.3e-08 | — |
| `X00000006-00176#4` | union | EXPORT_MISMATCH | COMPARISON, now `AGREE` | 1.3e-08 | — |
| `X00000006-00176#6` | union | EXPORT_MISMATCH | WITHIN DERIVED BAND | 6.7e-07 | 2.0e-09 |
| `X00000006-00177#2` | cut | DISAGREE | WITHIN DERIVED BAND | 2.3e-05 | 1.9e-11 |
| `X00000006-00177#3` | cut | OCCT_FAILED | WITHIN DERIVED BAND | 1.2e-04 | 2.5e-10 |
| `X00000006-00177#4` | intersect | DISAGREE | WITHIN DERIVED BAND | 2.5e-04 | 4.9e-10 |
| `X00000006-00180#4` | union | DISAGREE | WITHIN DERIVED BAND | 3.0e-06 | 1.4e-10 |
| `X00000006-00180#7` | union | DISAGREE | WITHIN DERIVED BAND | 1.3e-05 | 1.9e-09 |
| `X00000006-00186#3` | union | DISAGREE | WITHIN DERIVED BAND | 2.7e-06 | 2.9e-09 |
| `X00000006-00186#4` | cut | DISAGREE | WITHIN DERIVED BAND | 2.4e-05 | 9.0e-09 |
| `X00000006-00186#6` | union | DISAGREE | WITHIN DERIVED BAND | 4.8e-06 | 4.9e-09 |
| `X00000006-00189#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.0e-05 | 5.5e-10 |
| `X00000006-00191#1` | cut | DISAGREE | WITHIN DERIVED BAND | 1.3e-04 | 2.3e-09 |
| `X00000006-00195#1` | union | DISAGREE | WITHIN DERIVED BAND | 5.5e-06 | 3.3e-11 |
| `X00000006-00196#0` | cut | DISAGREE | WITHIN DERIVED BAND | 2.0e-05 | 1.9e-10 |
| `X00000006-00196#1` | union | DISAGREE | WITHIN DERIVED BAND | 6.2e-06 | 4.5e-10 |

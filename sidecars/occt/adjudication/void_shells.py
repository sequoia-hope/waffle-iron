#!/usr/bin/env python3
"""Is every void of an exported solid inside the body it is filed under?

    void_shells.py <file.step> …

For each `BREP_WITH_VOIDS` of each file: the box of the vertices of its
outer shell, the box of each void shell, and whether the second lies inside
the first. A void whose box lies outside its outer shell's is a cavity
filed under a body that does not contain it. (A void bounded only by curved
faces has few vertices; this reads vertices, not faces.)
"""
import sys

import numpy as np

from stepk import Step, lst, ref

for path in sys.argv[1:]:
    s = Step(path)
    box = {}
    for sh in s.of("CLOSED_SHELL"):
        pts = []
        faces = [ref(f) for f in lst(s.ent[sh][1][1])]
        for f in faces:
            for ec, _ in s.face_edges[f]:
                ea = s.ent[ec][1]
                pts += [s.point(ref(s.ent[ref(v)][1][1])) for v in (ea[1], ea[2])]
        pts = np.array(pts)
        box[sh] = (pts.min(0), pts.max(0), len(faces))
    voids = s.of("BREP_WITH_VOIDS")
    print(f"{path}: {len(s.of('MANIFOLD_SOLID_BREP'))} solid(s) without a void, {len(voids)} with")
    for body in voids:
        args = s.ent[body][1]
        outer = ref(args[1])
        lo, hi, n = box[outer]
        print(f"  {args[0]}: outer shell #{outer} ({n} faces) {np.round(lo, 1)} .. {np.round(hi, 1)}")
        for o in lst(args[2]):
            v = ref(s.ent[ref(o)][1][2])
            vlo, vhi, vn = box[v]
            inside = bool(np.all(vlo >= lo - 1e-6) and np.all(vhi <= hi + 1e-6))
            print(f"    void shell #{v} ({vn} faces) {np.round(vlo, 1)} .. {np.round(vhi, 1)}: "
                  f"{'inside' if inside else 'OUTSIDE'} its outer shell's box")
            for other, (l2, h2, n2) in box.items():
                if not inside and other not in (outer, v) and np.all(vlo >= l2 - 1e-6) and np.all(vhi <= h2 + 1e-6):
                    print(f"      it lies inside the box of shell #{other} ({n2} faces)")

#!/usr/bin/env python3
"""The volume of a capped cylinder less a box, by quadrature.

    cylinder_minus_box.py <a.step> <b.step>

One operand is a cylinder with two planar caps, the other six planes (either
order). V(cylinder − box) = V(cylinder) − V(cylinder ∩ box), the second by
quadrature over the cylinder's cross-section of the length of each
axis-parallel line that lies inside the box and between the caps. Read from
the kernel's STEP export of the operands; no OCCT, no kernel boolean.
"""
import math
import sys

import numpy as np

from stepk import Step, ref

a, b = Step(sys.argv[1]), Step(sys.argv[2])


def outward_planes(s):
    """(n, d) with the solid inside n·x ≤ d, for each planar face."""
    pts = np.array([s.point(ref(s.ent[v][1][1])) for v in s.of("VERTEX_POINT")])
    c = pts.mean(0)
    out = []
    for f in s.of("ADVANCED_FACE"):
        sf = s.surface(s.face_surface[f])
        if sf[0] != "plane":
            continue
        n, o = sf[2], sf[1]
        if (c - o) @ n > 0:
            n = -n
        out.append((n, o @ n))
    return out


def has_cylinder(s):
    return any(s.surface(f)[0] == "cylinder" for f in s.face_surface.values())


cyl_solid, box = (a, b) if has_cylinder(a) else (b, a)
cyl = [cyl_solid.surface(s) for s in set(cyl_solid.face_surface.values()) if cyl_solid.surface(s)[0] == "cylinder"][0]
_, o, z, x, R = cyl
y = np.cross(z, x)
caps = outward_planes(cyl_solid)
assert all(abs(abs(n @ z) - 1) < 1e-12 for n, _ in caps), "caps not normal to the axis"
zc = sorted((d - n @ o) / (n @ z) for n, d in caps)
VA = math.pi * R * R * (zc[1] - zc[0])
planes = outward_planes(box)
assert len(planes) == 6, "expected a six-plane box"


def overlap(nr, nt):
    gr, wr = np.polynomial.legendre.leggauss(nr)
    r = (gr + 1) / 2 * R
    wr = wr / 2 * R
    th = (np.arange(nt) + 0.5) * 2 * math.pi / nt
    rr, tt = np.meshgrid(r, th, indexing="ij")
    px, py = rr * np.cos(tt), rr * np.sin(tt)
    lo = np.full(px.shape, zc[0])
    hi = np.full(px.shape, zc[1])
    for n, d in planes:  # n·(o + px x + py y + t z) ≤ d
        c0 = d - (n @ o) - px * (n @ x) - py * (n @ y)
        az = n @ z
        if abs(az) < 1e-15:
            hi = np.where(c0 < 0, lo, hi)
        elif az > 0:
            hi = np.minimum(hi, c0 / az)
        else:
            lo = np.maximum(lo, c0 / az)
    return float(np.sum(np.maximum(hi - lo, 0) * rr * wr[:, None]) * 2 * math.pi / nt)


print(f"cylinder R = {R:.15g} mm, height {zc[1] - zc[0]:.15g} mm, V = {VA:.15e} mm³")
prev = None
for nr, nt in ((500, 1000), (1000, 2000), (2000, 4000), (4000, 8000)):
    v = overlap(nr, nt)
    change = "" if prev is None else f"  (changed by {abs(v - prev) / (VA - v):.1e} of the result)"
    print(f"  {nr} × {nt}: V(cylinder ∩ box) = {v:.12e}  V(cylinder − box) = {VA - v:.12e} mm³{change}")
    prev = v

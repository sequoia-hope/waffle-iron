#!/usr/bin/env python3
"""Do a revolved polygon and a cylinder overlap, and by how much?

    revolve_cylinder_overlap.py <a.step> <b.step> <kernel's V(A) in mm³> [points]

A is a planar polygon revolved part of a turn about an axis (two planar caps
and cones on one axis); B is a cylinder with two planar caps. Both are read
from the kernel's STEP export of the operands; membership in each is
arithmetic on the file's own numbers, and V(A ∩ B) is a Monte-Carlo
estimate over B. No OCCT and no kernel boolean: a third opinion on a row
where the two differ in body count.
"""
import math
import sys

import numpy as np
from matplotlib.path import Path

from stepk import Step, ref

a, b = Step(sys.argv[1]), Step(sys.argv[2])
VA_kernel = float(sys.argv[3])
N = int(sys.argv[4]) if len(sys.argv) > 4 else 4_000_000

# A: its axis from its cones, its profile from a cap.
cones = [a.surface(s) for s in set(a.face_surface.values()) if a.surface(s)[0] == "cone"]
o, z, x = cones[0][1], cones[0][2], cones[0][3]
for c in cones:
    off_axis = np.linalg.norm(np.cross(c[1] - o, z))
    assert np.linalg.norm(np.cross(c[2], z)) < 1e-9 and off_axis < 1e-6 * (1 + np.linalg.norm(c[1] - o)), "cones not coaxial"
y = np.cross(z, x)
caps = [f for f in a.of("ADVANCED_FACE") if a.surface(a.face_surface[f])[0] == "plane"]
assert len(caps) == 2, "expected two planar caps"


def cap_polygon(f):
    pts = []
    for ec, sense in a.face_edges[f]:
        ea = a.ent[ec][1]
        assert a.ent[ref(ea[3])][0] == "LINE"
        pts.append(a.point(ref(a.ent[ref(ea[1] if sense else ea[2])][1][1])))
    d = np.array(pts) - o
    h = d @ z
    rad = d - np.outer(h, z)
    phi = np.arctan2(rad @ y, rad @ x)
    assert np.ptp(np.unwrap(phi)) < 1e-9, "cap is not a meridian plane"
    return np.column_stack([np.linalg.norm(rad, axis=1), h]), float(np.mean(phi))


P1, phi1 = cap_polygon(caps[0])
_, phi2 = cap_polygon(caps[1])
r, h = P1[:, 0], P1[:, 1]
r2, h2 = np.roll(r, -1), np.roll(h, -1)
moment = abs(np.sum((r + r2) * (r * h2 - r2 * h)) / 6.0)  # ∫∫ r dr dh over the profile
dphi = (phi2 - phi1) % (2 * math.pi)
# Which way round the profile was swept: the one whose volume is A's.
sweeps = [(dphi, phi1), (2 * math.pi - dphi, phi2)]
sweep, start = min(sweeps, key=lambda s: abs(moment * s[0] - VA_kernel))
VA = moment * sweep
print(f"A: polygon of {len(P1)} vertices revolved {sweep:.6f} rad; V(A) = {VA:.12e} mm³ "
      f"(the kernel's exact V(A) {VA_kernel:.12e}, relative difference {abs(VA - VA_kernel) / VA_kernel:.1e})")
profile = Path(P1)


def in_a(p):
    d = p - o
    hh = d @ z
    rad = d - np.outer(hh, z)
    phi = (np.arctan2(rad @ y, rad @ x) - start) % (2 * math.pi)
    return profile.contains_points(np.column_stack([np.linalg.norm(rad, axis=1), hh])) & (phi < sweep)


# B: a cylinder between two planes normal to its axis.
cyl = [b.surface(s) for s in set(b.face_surface.values()) if b.surface(s)[0] == "cylinder"][0]
bo, bz, R = cyl[1], cyl[2], cyl[4]
hs = sorted((b.surface(s)[1] - bo) @ bz for s in set(b.face_surface.values()) if b.surface(s)[0] == "plane")
VB = math.pi * R * R * (hs[1] - hs[0])
u = np.cross(bz, [1.0, 0.0, 0.0])
if np.linalg.norm(u) < 0.1:
    u = np.cross(bz, [0.0, 1.0, 0.0])
u /= np.linalg.norm(u)
w = np.cross(bz, u)
rng = np.random.default_rng(20261230)
hit = tot = 0
for _ in range(max(1, N // 1_000_000)):
    rr = R * np.sqrt(rng.random(1_000_000))
    th = 2 * math.pi * rng.random(1_000_000)
    hh = hs[0] + (hs[1] - hs[0]) * rng.random(1_000_000)
    p = bo + np.outer(rr * np.cos(th), u) + np.outer(rr * np.sin(th), w) + np.outer(hh, bz)
    hit += int(np.count_nonzero(in_a(p)))
    tot += 1_000_000
f = hit / tot
V, se = VB * f, VB * math.sqrt(f * (1 - f) / tot)
print(f"B: cylinder of radius {R:.6g}; V(B) = {VB:.12e} mm³")
print(f"V(A ∩ B), Monte Carlo over B ({tot} points, {hit} inside A): {V:.5e} ± {se:.1e} mm³")
print(f"V(A ∪ B) = {VA + VB - V:.6e} ± {se:.1e} mm³; V(A) + V(B) = {VA + VB:.6e}")

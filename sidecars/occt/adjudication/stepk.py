"""Minimal reader of kernel-v2's STEP export (AP214, analytic): entities,
the five surfaces, which faces an edge bounds. For the arithmetic checks of
docs/occt_parity_adjudication.md; no OCCT, no kernel."""
import math
import re
import numpy as np

ENT = re.compile(r"^#(\d+)\s*=\s*([A-Z_0-9]+)\s*\((.*)\)\s*;\s*$", re.S)


def split_args(s):
    out, depth, cur, instr = [], 0, [], False
    for ch in s:
        if instr:
            cur.append(ch)
            if ch == "'":
                instr = False
            continue
        if ch == "'":
            instr = True
            cur.append(ch)
        elif ch == "(":
            depth += 1
            cur.append(ch)
        elif ch == ")":
            depth -= 1
            cur.append(ch)
        elif ch == "," and depth == 0:
            out.append("".join(cur).strip())
            cur = []
        else:
            cur.append(ch)
    if cur:
        out.append("".join(cur).strip())
    return out


def lst(s):
    s = s.strip()
    assert s[0] == "(" and s[-1] == ")", s
    return split_args(s[1:-1])


def ref(s):
    return int(s.strip()[1:])


class Step:
    def __init__(self, path):
        self.path = path
        self.text = open(path).read()
        self.ent = {}
        self.order = []
        body = self.text.split("DATA;", 1)[1].split("ENDSEC;", 1)[0]
        for stmt in body.split(";\n"):
            stmt = stmt.strip()
            if not stmt:
                continue
            m = ENT.match(stmt + ";")
            if not m:
                # complex entity "( A() B() )"
                m2 = re.match(r"^#(\d+)\s*=\s*\((.*)\)\s*$", stmt, re.S)
                if m2:
                    self.ent[int(m2.group(1))] = ("COMPLEX", [m2.group(2)])
                    self.order.append(int(m2.group(1)))
                    continue
                raise ValueError(stmt[:200])
            i = int(m.group(1))
            self.ent[i] = (m.group(2), split_args(m.group(3)))
            self.order.append(i)
        self._topology()

    def of(self, name):
        return [i for i in self.order if self.ent[i][0] == name]

    def point(self, i):
        n, a = self.ent[i]
        assert n == "CARTESIAN_POINT", n
        return np.array([float(x) for x in lst(a[1])])

    def direction(self, i):
        n, a = self.ent[i]
        assert n == "DIRECTION"
        v = np.array([float(x) for x in lst(a[1])])
        return v / np.linalg.norm(v)

    def axis2(self, i):
        n, a = self.ent[i]
        assert n == "AXIS2_PLACEMENT_3D"
        o = self.point(ref(a[1]))
        z = self.direction(ref(a[2]))
        x = self.direction(ref(a[3]))
        x = x - z * (x @ z)
        x /= np.linalg.norm(x)
        return o, z, x

    def surface(self, i):
        n, a = self.ent[i]
        o, z, x = self.axis2(ref(a[1]))
        if n == "PLANE":
            return ("plane", o, z, x)
        if n == "CYLINDRICAL_SURFACE":
            return ("cylinder", o, z, x, float(a[2]))
        if n == "CONICAL_SURFACE":
            return ("cone", o, z, x, float(a[2]), float(a[3]))
        if n == "SPHERICAL_SURFACE":
            return ("sphere", o, z, x, float(a[2]))
        if n == "TOROIDAL_SURFACE":
            return ("torus", o, z, x, float(a[2]), float(a[3]))
        raise ValueError(n)

    def _topology(self):
        # edge_curve -> [(face id, surface id)]
        self.edge_faces = {}
        self.face_surface = {}
        self.face_sense = {}
        self.face_edges = {}
        for f in self.of("ADVANCED_FACE"):
            a = self.ent[f][1]
            self.face_surface[f] = ref(a[2])
            self.face_sense[f] = a[3].strip() == ".T."
            self.face_edges[f] = []
            for b in lst(a[1]):
                loop = ref(self.ent[ref(b)][1][1])
                for oe in lst(self.ent[loop][1][1]):
                    ec = ref(self.ent[ref(oe)][1][3])
                    self.edge_faces.setdefault(ec, []).append(f)
                    self.face_edges[f].append((ec, self.ent[ref(oe)][1][4].strip() == ".T."))

    def bspline_points(self, i):
        n, a = self.ent[i]
        assert n == "B_SPLINE_CURVE_WITH_KNOTS"
        assert int(a[1]) == 1
        return [ref(r) for r in lst(a[2])]

"""Mesh: indexed triangles with chainable transforms.

Coordinates follow glTF: metres, +Y up, the model faces +Z, X is to its left.
Triangles wind counter-clockwise when seen from outside.
"""
import math

import numpy as np


class Mesh:
    def __init__(self, verts=None, faces=None):
        self.v = np.zeros((0, 3)) if verts is None else np.asarray(verts, float).reshape(-1, 3)
        self.f = np.zeros((0, 3), int) if faces is None else np.asarray(faces, int).reshape(-1, 3)

    # ------------------------------------------------------------------ info
    @property
    def tris(self):
        return len(self.f)

    def bounds(self):
        return self.v.min(0), self.v.max(0)

    def size(self):
        lo, hi = self.bounds()
        return hi - lo

    def volume(self):
        """Signed volume. Negative means the mesh is inside-out (only meaningful for closed meshes)."""
        a, b, c = (self.v[self.f[:, k]] for k in range(3))
        return float(np.einsum("ij,ij->i", a, np.cross(b, c)).sum() / 6)

    # ------------------------------------------------------------------ combine
    def copy(self):
        return Mesh(self.v.copy(), self.f.copy())

    def __add__(self, other):
        return Mesh(np.vstack([self.v, other.v]), np.vstack([self.f, other.f + len(self.v)]))

    # ------------------------------------------------------------------ transforms (return a new Mesh)
    def move(self, x=0.0, y=0.0, z=0.0):
        return Mesh(self.v + (x, y, z), self.f)

    def scale(self, x=1.0, y=None, z=None):
        s = np.array([x, x if y is None else y, x if z is None else z], float)
        m = Mesh(self.v * s, self.f)
        return m.flip() if np.prod(s) < 0 else m

    def rotate(self, x=0.0, y=0.0, z=0.0):
        """Rotate by degrees around X, then Y, then Z (through the origin)."""
        v = self.v
        for axis, deg in ((0, x), (1, y), (2, z)):
            if deg:
                a = math.radians(deg)
                c, s = math.cos(a), math.sin(a)
                i, j = [(1, 2), (2, 0), (0, 1)][axis]
                v = v.copy()
                vi, vj = v[:, i].copy(), v[:, j].copy()
                v[:, i], v[:, j] = c * vi - s * vj, s * vi + c * vj
        return Mesh(v, self.f)

    def mirror(self, axis="x"):
        """Mirror across the plane through the origin (axis 'x' flips X)."""
        s = {"x": (-1, 1, 1), "y": (1, -1, 1), "z": (1, 1, -1)}[axis]
        return self.scale(*s)

    def symmetric(self, axis="x"):
        """This mesh plus its mirror image: build one side, get both."""
        return self + self.mirror(axis)

    def flip(self):
        """Reverse winding (turn inside-out)."""
        return Mesh(self.v, self.f[:, ::-1])

    def ground(self):
        """Move so the lowest point sits on y = 0."""
        return self.move(y=-self.v[:, 1].min())

    def center(self, x=True, y=False, z=True):
        lo, hi = self.bounds()
        c = (lo + hi) / 2
        return self.move(-c[0] if x else 0, -c[1] if y else 0, -c[2] if z else 0)

    def at(self, x=0.0, y=0.0, z=0.0):
        """Place so the bottom-centre of the bounding box is at (x, y, z)."""
        lo, hi = self.bounds()
        return self.move(x - (lo[0] + hi[0]) / 2, y - lo[1], z - (lo[2] + hi[2]) / 2)

    def taper(self, top=0.5, axis="y"):
        """Shrink the cross-section linearly along an axis: 1 at the bottom, `top` at the top."""
        i = "xyz".index(axis)
        lo, hi = self.bounds()
        t = (self.v[:, i] - lo[i]) / max(hi[i] - lo[i], 1e-9)
        k = 1 + (top - 1) * t
        c = (lo + hi) / 2
        v = self.v.copy()
        for j in range(3):
            if j != i:
                v[:, j] = c[j] + (v[:, j] - c[j]) * k
        return Mesh(v, self.f)

    def bend(self, degrees, axis="y", toward="z"):
        """Bend along `axis`, curving toward `toward` (e.g. a horn, a drooping banner)."""
        i, j = "xyz".index(axis), "xyz".index(toward)
        lo, hi = self.bounds()
        length = max(hi[i] - lo[i], 1e-9)
        ang = math.radians(degrees)
        if abs(ang) < 1e-9:
            return self.copy()
        r = length / ang
        v = self.v.copy()
        t = (v[:, i] - lo[i]) / length * ang
        d = v[:, j]
        v[:, i] = lo[i] + (r - d) * np.sin(t)
        v[:, j] = r - (r - d) * np.cos(t)
        return Mesh(v, self.f)

    def jitter(self, amount=0.02, seed=0):
        """Randomly nudge vertices: hand-made look for rocks, roots, rubble. Keeps the mesh closed."""
        rng = np.random.default_rng(seed)
        m = self.weld()
        return Mesh(m.v + rng.uniform(-amount, amount, m.v.shape), m.f)

    def weld(self, eps=1e-6):
        """Merge duplicate vertices."""
        key = np.round(self.v / eps).astype(np.int64)
        _, first, inv = np.unique(key, axis=0, return_index=True, return_inverse=True)
        f = inv.reshape(-1)[self.f]
        keep = (f[:, 0] != f[:, 1]) & (f[:, 1] != f[:, 2]) & (f[:, 0] != f[:, 2])
        return Mesh(self.v[first], f[keep])


def merge(*meshes):
    out = Mesh()
    for m in meshes:
        out = out + m
    return out

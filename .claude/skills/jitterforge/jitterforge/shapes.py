"""Low-poly building blocks. Every shape returns a closed, outward-facing Mesh centred on the origin
(unless noted), so they can be moved, rotated and merged freely.

Keep side counts low: PSX models use 4-8 sides for round things.
"""
import math

import numpy as np

from .mesh import Mesh


# ---------------------------------------------------------------------------------------------- helpers
def _outward(m):
    m = m.weld()
    return m.flip() if m.volume() < 0 else m


def _ring(n, offset=None):
    """Unit circle in the XZ plane, n points, a flat side facing +Z for n divisible by 4."""
    off = math.pi / n if offset is None else offset
    return [(math.cos(off + 2 * math.pi * k / n), -math.sin(off + 2 * math.pi * k / n)) for k in range(n)]


def arc(radius, start_deg, end_deg, n, cx=0.0, cy=0.0):
    """n+1 points on an arc in a 2D plane: handy for extrude outlines (arches, tombstones, blades)."""
    a0, a1 = math.radians(start_deg), math.radians(end_deg)
    return [(cx + radius * math.cos(a0 + (a1 - a0) * k / n), cy + radius * math.sin(a0 + (a1 - a0) * k / n))
            for k in range(n + 1)]


def loft(rings, cap_start=True, cap_end=True, closed=False):
    """Skin a list of rings (each a list of 3D points, same count) into a surface.

    Rings run along the shape; caps are fans, so keep them convex. closed=True joins the last ring
    back to the first (a torus) and skips caps.
    """
    rings = [np.asarray(r, float) for r in rings]
    n = len(rings[0])
    verts = np.vstack(rings)
    faces = []
    pairs = list(range(len(rings) - 1)) + ([len(rings) - 1] if closed else [])
    for a in pairs:
        b = (a + 1) % len(rings)
        for i in range(n):
            j = (i + 1) % n
            p, q, r, s = a * n + i, a * n + j, b * n + j, b * n + i
            faces += [(p, q, r), (p, r, s)]
    if not closed:
        last = (len(rings) - 1) * n
        for i in range(1, n - 1):
            if cap_start:
                faces.append((0, i + 1, i))
            if cap_end:
                faces.append((last, last + i, last + i + 1))
    m = Mesh(verts, faces).weld()
    if (cap_start and cap_end) or closed:
        m = m.flip() if m.volume() < 0 else m
    return m


def _triangulate(poly):
    """Ear clipping for a simple counter-clockwise polygon. Returns index triples."""
    idx = list(range(len(poly)))
    P = np.asarray(poly, float)
    out = []

    def cross(o, a, b):
        return (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])

    guard = 0
    while len(idx) > 3 and guard < 10000:
        guard += 1
        for k in range(len(idx)):
            i0, i1, i2 = idx[k - 1], idx[k], idx[(k + 1) % len(idx)]
            a, b, c = P[i0], P[i1], P[i2]
            if cross(a, b, c) <= 1e-12:
                continue
            inside = False
            for j in idx:
                if j in (i0, i1, i2):
                    continue
                p = P[j]
                if cross(a, b, p) >= 0 and cross(b, c, p) >= 0 and cross(c, a, p) >= 0:
                    inside = True
                    break
            if not inside:
                out.append((i0, i1, i2))
                idx.pop(k)
                break
        else:
            break  # degenerate input: give up on the rest
    if len(idx) == 3:
        out.append(tuple(idx))
    return out


# ---------------------------------------------------------------------------------------------- shapes
def box(w, h, d):
    """Box w (X) by h (Y) by d (Z). 12 triangles."""
    x, y, z = w / 2, h / 2, d / 2
    return extrude([(-x, -y), (x, -y), (x, y), (-x, y)], d)


def lathe(profile, sides=8):
    """Spin a profile [(radius, y), ...] (bottom to top) around Y: vases, bottles, lamps, pillars.
    A radius of 0 makes a point."""
    ring = _ring(sides)
    rings = [[(r * cx, y, r * cz) for cx, cz in ring] for r, y in profile]
    return _outward(loft(rings))


def cylinder(radius, height, sides=6, top=None):
    """Upright cylinder; `top` sets a different top radius (a tapered post, a bucket)."""
    t = radius if top is None else top
    return lathe([(radius, -height / 2), (t, height / 2)], sides)


def cone(radius, height, sides=6):
    return lathe([(radius, -height / 2), (0, height / 2)], sides)


def sphere(radius, sides=8, rings=4):
    """Low-poly UV sphere. Scale it for an ellipsoid (heads, bellies, blobs)."""
    prof = [(radius * math.cos(math.pi * (k / rings - 0.5)), radius * math.sin(math.pi * (k / rings - 0.5)))
            for k in range(rings + 1)]
    prof[0] = (0, -radius)
    prof[-1] = (0, radius)
    return lathe(prof, sides)


def blob(rx, ry, rz, sides=6, rings=4):
    """Ellipsoid with radii rx, ry, rz."""
    return sphere(1, sides, rings).scale(rx, ry, rz)


def rock(size=0.5, seed=0, sides=6, rings=3, rough=0.25):
    """Faceted boulder: a squashed sphere with random vertex noise."""
    s = size / 2
    return sphere(s, sides, rings).scale(1, 0.7, 0.9).jitter(s * rough, seed)


def extrude(outline, depth):
    """Extrude a 2D outline [(x, y), ...] along Z (centred). Concave outlines are fine
    (tombstones, blades, gears, letters). The outline must not cross itself."""
    pts = [tuple(map(float, p)) for p in outline]
    area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(pts, pts[1:] + pts[:1]))
    if area < 0:
        pts = pts[::-1]
    n = len(pts)
    z = depth / 2
    verts = [(x, y, -z) for x, y in pts] + [(x, y, z) for x, y in pts]
    faces = []
    for i in range(n):
        j = (i + 1) % n
        faces += [(i, j, n + j), (i, n + j, n + i)]
    for a, b, c in _triangulate(pts):
        faces.append((n + a, n + b, n + c))  # front, faces +Z
        faces.append((c, b, a))              # back, faces -Z
    return _outward(Mesh(verts, faces))


def prism(w, h, d, peak=0.5):
    """Triangular prism along X: a roof (peak=0.5) or a ramp/wedge (peak=0 or 1)."""
    zp = -d / 2 + d * peak
    return extrude([(-d / 2, -h / 2), (d / 2, -h / 2), (zp, h / 2)], w).rotate(y=90)


def tube(points, radius, sides=5, radii=None, caps=True, closed=False):
    """A tube along a path of 3D points: limbs, branches, pipes, horns, tails.
    `radii` gives one radius per point (taper a horn to 0)."""
    P = np.asarray(points, float)
    R = [radius] * len(P) if radii is None else list(radii)
    k = len(P)
    tangents = []
    for i in range(k):
        if closed:
            t = P[(i + 1) % k] - P[i - 1]
        else:
            t = P[min(i + 1, k - 1)] - P[max(i - 1, 0)]
        tangents.append(t / (np.linalg.norm(t) or 1))
    t0 = tangents[0]
    u = np.cross(t0, (0, 1, 0) if abs(t0[1]) < 0.9 else (1, 0, 0))
    u /= np.linalg.norm(u)
    rings = []
    for i in range(k):
        t = tangents[i]
        u = u - np.dot(u, t) * t
        u /= np.linalg.norm(u) or 1
        w = np.cross(t, u)
        rings.append([P[i] + R[i] * (u * math.cos(a) + w * math.sin(a))
                      for a in (math.pi / sides + 2 * math.pi * j / sides for j in range(sides))])
    m = loft(rings, cap_start=caps, cap_end=caps, closed=closed)
    return m


def torus(radius, thickness, sides=8, ring_sides=4):
    """Ring around Y: halos, rims, chain links (rotate it), barrel hoops."""
    pts = [(radius * cx, 0, radius * cz) for cx, cz in _ring(sides)]
    return tube(pts, thickness / 2, ring_sides, closed=True)


def plane(w, d):
    """Flat quad facing +Y (2 triangles). Open: good for decals, puddles, banners (rotate it)."""
    x, z = w / 2, d / 2
    return Mesh([(-x, 0, -z), (x, 0, -z), (x, 0, z), (-x, 0, z)], [(0, 2, 1), (0, 3, 2)])


def ring(rx, rz, y=0.0, sides=6, cx=0.0, cz=0.0):
    """Horizontal ellipse of 3D points at height y: stack a few with loft() for torsos, bellies, sacks,
    tree trunks with an oval section. Same `sides` for every ring of one loft."""
    return [(cx + rx * px, y, cz + rz * pz) for px, pz in _ring(sides)]

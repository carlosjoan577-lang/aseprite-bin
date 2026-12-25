"""Do two parts really touch? Used to find floating parts.

A part touches another when one of its surface samples lies inside the other (closed meshes) or within
`tol` of one of the other's faces. Parts connected to the ground through touching parts are supported;
everything else is floating.
"""
import numpy as np


def samples(m, per_edge=3):
    """Vertices, points along edges and face centres."""
    tri = m.v[m.f]
    pts = [m.v, tri.mean(1)]
    for i in range(3):
        a, b = tri[:, i], tri[:, (i + 1) % 3]
        for t in np.linspace(0, 1, per_edge + 2)[1:-1]:
            pts.append(a + (b - a) * t)
    return np.vstack(pts)


def inside(p, m):
    """Winding number test (closed meshes): True where a point is inside the mesh."""
    a = m.v[m.f[:, 0]][None] - p[:, None]
    b = m.v[m.f[:, 1]][None] - p[:, None]
    c = m.v[m.f[:, 2]][None] - p[:, None]
    la, lb, lc = (np.linalg.norm(x, axis=2) for x in (a, b, c))
    num = np.einsum("ptk,ptk->pt", a, np.cross(b, c))
    den = (la * lb * lc + np.einsum("ptk,ptk->pt", a, b) * lc
           + np.einsum("ptk,ptk->pt", b, c) * la + np.einsum("ptk,ptk->pt", c, a) * lb)
    w = np.arctan2(num, den).sum(1) / (2 * np.pi)
    return w > 0.5


def near_faces(p, m, tol):
    """True where a point is within tol of a face (measured along the face normal, inside its outline)."""
    A, B, C = (m.v[m.f[:, k]] for k in range(3))
    e0, e1 = B - A, C - A
    n = np.cross(e0, e1)
    ln = np.linalg.norm(n, axis=1)
    ok = ln > 1e-12
    if not ok.any():
        return np.zeros(len(p), bool)
    A, e0, e1, n = A[ok], e0[ok], e1[ok], n[ok] / ln[ok, None]
    d = p[:, None] - A[None]
    dist = np.abs(np.einsum("ptk,tk->pt", d, n))
    d00, d01, d11 = (e0 * e0).sum(1), (e0 * e1).sum(1), (e1 * e1).sum(1)
    d20, d21 = np.einsum("ptk,tk->pt", d, e0), np.einsum("ptk,tk->pt", d, e1)
    den = d00 * d11 - d01 * d01
    v = (d11 * d20 - d01 * d21) / den
    w = (d00 * d21 - d01 * d20) / den
    rel = 0.02
    hit = (dist < tol) & (v >= -rel) & (w >= -rel) & (v + w <= 1 + rel)
    return hit.any(1)


def touching(m1, m2, tol, closed1=True, closed2=True):
    for a, b, closed in ((m1, m2, closed2), (m2, m1, closed1)):
        lo, hi = b.bounds()
        p = samples(a)
        p = p[np.all((p >= lo - tol) & (p <= hi + tol), axis=1)]
        if not len(p):
            continue
        if near_faces(p, b, tol).any() or (closed and inside(p, b).any()):
            return True
    return False


def unsupported(meshes, tol):
    """Indices of parts not connected to the ground (lowest y) through touching parts."""
    boxes = [m.bounds() for m in meshes]
    closed = [abs(m.volume()) > 1e-12 for m in meshes]
    floor = min(lo[1] for lo, _ in boxes)
    n = len(meshes)
    supported = {k for k in range(n) if boxes[k][0][1] <= floor + tol}
    frontier = list(supported)
    while frontier:
        k = frontier.pop()
        for j in range(n):
            if j in supported:
                continue
            (lo1, hi1), (lo2, hi2) = boxes[k], boxes[j]
            if not (np.all(lo1 <= hi2 + tol) and np.all(lo2 <= hi1 + tol)):
                continue
            if touching(meshes[k], meshes[j], tol, closed[k], closed[j]):
                supported.add(j)
                frontier.append(j)
    return [k for k in range(n) if k not in supported]


def hovering(meshes, tol, floor, height):
    """Indices of parts whose bottom sits just above the ground (a small gap) with most of the
    bottom resting on nothing: a plinth lifted by a mound, a crate on a half-buried rock."""
    out = []
    closed = [abs(m.volume()) > 1e-12 for m in meshes]
    for k, m in enumerate(meshes):
        lo = m.bounds()[0][1]
        gap = lo - floor
        if not (tol < gap <= min(0.1, 0.15 * height)):
            continue
        tri = m.v[m.f]
        n = np.cross(tri[:, 1] - tri[:, 0], tri[:, 2] - tri[:, 0])
        n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
        down = (n[:, 1] < -0.7) & (tri[:, :, 1].max(1) <= lo + tol)
        if not down.any():
            continue
        bottom = samples(type(m)(m.v, m.f[down])) - (0, tol, 0)
        held = np.zeros(len(bottom), bool)
        for j, o in enumerate(meshes):
            if j == k:
                continue
            held |= near_faces(bottom, o, tol * 2)
            if closed[j]:
                held |= inside(bottom, o)
        if held.mean() < 0.5:
            out.append(k)
    return out

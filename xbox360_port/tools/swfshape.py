#!/usr/bin/env python3
"""swfshape.py - SWF DefineShape/2/3/4 parser and offline tessellator (route B: vector rendering on the console).

parse_shape()  -> styles + edge paths exactly as stored (twips, y down).
tessellate()   -> {"fills":[{style, tris:[x0,y0,...]}], "lines":[{style, tris}]} in twips; triangles are indexed
                  triangle soup (flat float list, 6 floats per triangle) ready for the GPU baker.
Fill rule: even-odd over closed loops assembled per fill style (loop nesting depth parity); strokes are buffered with
shapely (caps/joins from LINESTYLE2) and unioned per line style. Curves are flattened with a fixed twip tolerance.

CLI (verification): python3 -I swfshape.py <swf> <shapeId> -> prints stats.
"""
import struct, sys, zlib, math

class Bits:
    def __init__(s, b, pos): s.b, s.p = b, pos * 8
    def u(s, n):
        v = 0
        for _ in range(n):
            v = (v << 1) | ((s.b[s.p >> 3] >> (7 - (s.p & 7))) & 1); s.p += 1
        return v
    def s(s, n):
        if n == 0: return 0
        v = s.u(n); return v - (1 << n) if v >> (n - 1) else v
    def align(s): s.p = (s.p + 7) & ~7
    @property
    def pos(s): return (s.p + 7) >> 3

def rect(b, pos):
    r = Bits(b, pos); n = r.u(5); v = [r.s(n) for _ in range(4)]; r.align(); return [v[0], v[2], v[1], v[3]], r.pos  # -> xmin ymin xmax ymax

def matrix(r):
    sx = sy = 1.0; r0 = r1 = 0.0
    if r.u(1): n = r.u(5); sx = r.s(n) / 65536.0; sy = r.s(n) / 65536.0
    if r.u(1): n = r.u(5); r0 = r.s(n) / 65536.0; r1 = r.s(n) / 65536.0
    n = r.u(5); tx = r.s(n); ty = r.s(n); r.align()
    return [sx, r0, r1, sy, tx, ty]

def rgb(b, p, alpha):
    return (b[p], b[p + 1], b[p + 2], b[p + 3] if alpha else 255), p + (4 if alpha else 3)

def fillstyle(b, p, code):
    alpha = code >= 32; t = b[p]; p += 1
    if t == 0:
        c, p = rgb(b, p, alpha); return {"type": "solid", "color": c}, p
    if t in (0x10, 0x12, 0x13):
        r = Bits(b, p); m = matrix(r); p = r.pos
        if code == 83 or True:
            pass
        flags = b[p]; p += 1; n = flags & 15; spread = flags >> 6; interp = (flags >> 4) & 3
        stops = []
        for _ in range(n):
            ratio = b[p]; c, p = rgb(b, p + 1, alpha); stops.append((ratio, c))
        focal = 0.0
        if t == 0x13: focal = struct.unpack_from("<h", b, p)[0] / 256.0; p += 2
        return {"type": {0x10: "linear", 0x12: "radial", 0x13: "focal"}[t], "matrix": m, "stops": stops, "spread": spread, "interp": interp, "focal": focal}, p
    if t in (0x40, 0x41, 0x42, 0x43):
        bid = struct.unpack_from("<H", b, p)[0]; r = Bits(b, p + 2); m = matrix(r)
        return {"type": "bitmap", "id": bid, "matrix": m, "repeat": t in (0x40, 0x42), "smooth": t in (0x40, 0x41)}, r.pos
    raise ValueError("fill type %x" % t)

def fillstyles(b, p, code):
    n = b[p]; p += 1
    if n == 0xFF and code >= 22: n = struct.unpack_from("<H", b, p)[0]; p += 2
    out = []
    for _ in range(n):
        f, p = fillstyle(b, p, code); out.append(f)
    return out, p

def linestyles(b, p, code):
    n = b[p]; p += 1
    if n == 0xFF: n = struct.unpack_from("<H", b, p)[0]; p += 2
    out = []
    for _ in range(n):
        w = struct.unpack_from("<H", b, p)[0]; p += 2
        if code == 83:
            fl = struct.unpack_from("<H", b, p)[0]; p += 2
            # bit fields, first byte first: startcap 2, join 2, hasfill 1, ... | reserved 5, noclose 1, endcap 2
            ls = {"width": w, "startcap": (fl >> 6) & 3, "join": (fl >> 4) & 3, "hasfill": (fl >> 3) & 1, "noclose": (fl >> 10) & 1, "endcap": (fl >> 8) & 3, "miter": 3.0}
            if ls["join"] == 2: ls["miter"] = struct.unpack_from("<H", b, p)[0] / 256.0; p += 2
            if ls["hasfill"]: ls["fill"], p = fillstyle(b, p, code)
            else: c, p = rgb(b, p, True); ls["fill"] = {"type": "solid", "color": c}
        else:
            c, p = rgb(b, p, code >= 32)
            ls = {"width": w, "startcap": 0, "join": 0, "endcap": 0, "miter": 3.0, "fill": {"type": "solid", "color": c}}  # always round before DefineShape4
        out.append(ls)
    return out, p

def parse_shape(b, pos, code):
    """pos = start of tag payload. Returns dict(id, bounds, groups=[{fills, lines, paths}])."""
    sid = struct.unpack_from("<H", b, pos)[0]; bounds, p = rect(b, pos + 2)
    if code == 83: _, p = rect(b, p); p += 1
    fills, p = fillstyles(b, p, code); lines, p = linestyles(b, p, code)
    r = Bits(b, p)
    groups = read_records(b, r, code, fills, lines)
    return {"id": sid, "bounds": bounds, "groups": groups}

def read_records(b, r, code, fills, lines, allow_styles=True):
    """Reads NumFillBits/NumLineBits + shape records from Bits r. Returns style groups with their paths."""
    nf, nl = r.u(4), r.u(4)
    groups = [{"fills": fills, "lines": lines, "paths": []}]
    g = groups[0]; x = y = 0; f0 = f1 = ln = 0; cur = None
    def newpath():
        nonlocal cur
        cur = {"f0": f0, "f1": f1, "ln": ln, "start": (x, y), "segs": []}; g["paths"].append(cur)
    newpath()
    while True:
        if r.u(1):  # edge
            if r.u(1):  # straight
                n = r.u(4) + 2
                if r.u(1): dx, dy = r.s(n), r.s(n)
                elif r.u(1): dx, dy = 0, r.s(n)
                else: dx, dy = r.s(n), 0
                cur["segs"].append(("L", x + dx, y + dy)); x += dx; y += dy
            else:
                n = r.u(4) + 2; cx, cy, ax, ay = r.s(n), r.s(n), r.s(n), r.s(n)
                cur["segs"].append(("Q", x + cx, y + cy, x + cx + ax, y + cy + ay)); x += cx + ax; y += cy + ay
        else:
            fl = r.u(5)
            if fl == 0: break
            ns, sl, s1, s0, mv = (fl >> 4) & 1, (fl >> 3) & 1, (fl >> 2) & 1, (fl >> 1) & 1, fl & 1
            if mv: n = r.u(5); x, y = r.s(n), r.s(n)
            if s0: f0 = r.u(nf)
            if s1: f1 = r.u(nf)
            if sl: ln = r.u(nl)
            if ns and allow_styles:
                r.align(); p = r.pos
                fs, p = fillstyles(b, p, code); ls, p = linestyles(b, p, code)
                r = Bits(b, p); nf, nl = r.u(4), r.u(4)
                g = {"fills": fs, "lines": ls, "paths": []}; groups.append(g); f0 = f1 = ln = 0
            newpath()
    r.align()
    return groups

def flat_quad(p0, c, p1, tol=2.0):
    d = math.hypot(p0[0] - 2 * c[0] + p1[0], p0[1] - 2 * c[1] + p1[1])
    n = max(1, min(32, int(math.ceil(math.sqrt(d / (4 * tol) * 1.0 + 0.0)))))
    pts = []
    for i in range(1, n + 1):
        t = i / n; u = 1 - t
        pts.append((u * u * p0[0] + 2 * u * t * c[0] + t * t * p1[0], u * u * p0[1] + 2 * u * t * c[1] + t * t * p1[1]))
    return pts

def path_points(path):
    pts = [path["start"]]; cur = path["start"]
    for s in path["segs"]:
        if s[0] == "L": cur = (s[1], s[2]); pts.append(cur)
        else:
            pts.extend(flat_quad(cur, (s[1], s[2]), (s[3], s[4]))); cur = (s[3], s[4])
    return pts

def _loops(segments):
    """segments: list of point lists (directed). Chain into closed loops by endpoint match."""
    starts = {}
    for i, s in enumerate(segments): starts.setdefault(_k(s[0]), []).append(i)
    used = [False] * len(segments); loops = []
    for i in range(len(segments)):
        if used[i]: continue
        used[i] = True; loop = list(segments[i]); head = _k(loop[0])
        while _k(loop[-1]) != head:
            nxt = None
            for j in starts.get(_k(loop[-1]), ()):
                if not used[j]: nxt = j; break
            if nxt is None: break
            used[nxt] = True; loop.extend(segments[nxt][1:])
        if len(loop) >= 3: loops.append(loop)
    return loops

def _k(p): return (round(p[0], 3), round(p[1], 3))

def _chains(segs):
    """Joins consecutive open point lists that continue each other; drops repeated points."""
    out = []
    for s in segs:
        if out and _k(out[-1][-1]) == _k(s[0]) and _k(out[-1][0]) != _k(out[-1][-1]): out[-1].extend(s[1:])
        else: out.append(list(s))
    res = []
    for s in out:
        c = [s[0]] + [b for a, b in zip(s, s[1:]) if _k(a) != _k(b)]
        if len(c) == 1: c.append((c[0][0] + 0.5, c[0][1]))  # a dot: just its caps
        res.append(c)
    return res

def _area(l): return 0.5 * sum(l[i][0] * l[(i + 1) % len(l)][1] - l[(i + 1) % len(l)][0] * l[i][1] for i in range(len(l)))

class Mesh:
    """Indexed triangle mesh in twips: v = [x0,y0,x1,y1,...], i = vertex indices (3 per triangle).
    len(mesh) is the triangle count; mesh.soup() expands to 6 floats per triangle."""
    def __init__(s): s.v = []; s.i = []
    def __len__(s): return len(s.i) // 3
    def soup(s):
        out = []
        for q in s.i: out += [s.v[2 * q], s.v[2 * q + 1]]
        return out

def _emit(mesh, verts, idx):
    base = len(mesh.v) // 2
    for x, y in verts: mesh.v += [float(x), float(y)]
    mesh.i += [base + int(q) for q in idx]

def tessellate(shape):
    from shapely.geometry import Polygon, LineString, LinearRing
    from shapely.ops import unary_union
    import mapbox_earcut as earcut, numpy as np
    out = {"fills": [], "lines": []}
    for gi, g in enumerate(shape["groups"]):
        per = {}
        linesegs = {}
        for pa in g["paths"]:
            if not pa["segs"]: continue
            pts = path_points(pa)
            if pa["f1"]: per.setdefault(pa["f1"], []).append(pts)
            if pa["f0"]: per.setdefault(pa["f0"], []).append(pts[::-1])
            if pa["ln"]: linesegs.setdefault(pa["ln"], []).append(pts)
        for si, segs in per.items():
            loops = _loops(segs)
            polys = [Polygon(l).buffer(0) if not Polygon(l).is_valid else Polygon(l) for l in loops if len(l) >= 3]
            polys = [p for p in polys if not p.is_empty]
            order = sorted(range(len(polys)), key=lambda i: -polys[i].area)
            depth = {}
            for a, i in enumerate(order):
                d = sum(1 for j in order[:a] if polys[j].contains(polys[i].representative_point()))
                depth[i] = d
            tris = Mesh()
            for i in order:
                if depth[i] % 2: continue
                shell = polys[i]; holes = [polys[j] for j in order if depth[j] == depth[i] + 1 and shell.contains(polys[j].representative_point())]
                for part in (shell.geoms if hasattr(shell, "geoms") else [shell]):
                    rings = [np.array(part.exterior.coords[:-1], dtype=np.float64)]
                    for h in holes:
                        for hp in (h.geoms if hasattr(h, "geoms") else [h]): rings.append(np.array(hp.exterior.coords[:-1], dtype=np.float64))
                    verts = np.concatenate(rings); ends = np.cumsum([len(r) for r in rings]).astype(np.uint32)
                    idx = earcut.triangulate_float64(verts, ends)
                    _emit(tris, verts, idx)
            out["fills"].append({"group": gi, "style": si - 1, "def": g["fills"][si - 1] if 0 < si <= len(g["fills"]) else None, "tris": tris})
        for li, segs in linesegs.items():
            ls = g["lines"][li - 1]; w = max(ls["width"], 20.0 if ls["width"] == 0 else ls["width"])
            cap = {0: "round", 1: "flat", 2: "square"}.get(ls["startcap"], "round") if "startcap" in ls else "round"
            capm = {"round": 1, "flat": 2, "square": 3}[cap]; join = {0: 1, 1: 3, 2: 2}.get(ls["join"], 1)
            geoms = []
            for ch in _chains(segs):  # one stroke even where a fill change split its record, so caps only land on real ends
                ring = len(ch) > 3 and _k(ch[0]) == _k(ch[-1]) and not ls.get("noclose")
                geoms.append((LinearRing(ch) if ring else LineString(ch)).buffer(w / 2.0, quad_segs=4, cap_style=capm, join_style=join, mitre_limit=max(ls["miter"], 1.0)))
            geoms = [x for x in geoms if not x.is_empty]
            if not geoms: continue
            u = unary_union(geoms); tris = Mesh()
            for part in (u.geoms if hasattr(u, "geoms") else [u]):
                rings = [np.array(part.exterior.coords[:-1], dtype=np.float64)] + [np.array(h.coords[:-1], dtype=np.float64) for h in part.interiors]
                verts = np.concatenate(rings); ends = np.cumsum([len(r) for r in rings]).astype(np.uint32)
                idx = earcut.triangulate_float64(verts, ends)
                _emit(tris, verts, idx)
            out["lines"].append({"group": gi, "style": li - 1, "def": ls["fill"], "tris": tris})
    return out

def iter_shapes(swf_path):
    raw = open(swf_path, "rb").read(); body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3; p = (5 + nb * 4 + 7) // 8 + 4
    while p + 2 <= len(body):
        h = struct.unpack_from("<H", body, p)[0]; code, ln, hd = h >> 6, h & 63, 2
        if ln == 63: ln = struct.unpack_from("<I", body, p + 2)[0]; hd = 6
        if code in (2, 22, 32, 83): yield code, body, p + hd, p, hd + ln
        if code == 0: break
        p += hd + ln

if __name__ == "__main__":
    want = int(sys.argv[2])
    for code, body, pos, _, _ in iter_shapes(sys.argv[1]):
        if struct.unpack_from("<H", body, pos)[0] == want:
            sh = parse_shape(body, pos, code); t = tessellate(sh)
            print("shape", want, "code", code, "bounds", sh["bounds"], "fills", [(f["style"], len(f["tris"])) for f in t["fills"]], "lines", [(f["style"], len(f["tris"])) for f in t["lines"]])

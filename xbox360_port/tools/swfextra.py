#!/usr/bin/env python3
"""swfextra.py - morph shapes and static text for the shape baker.

morph_shapes(swf)  -> {charId: MorphDef}; MorphDef.at(t) returns a swfshape-compatible shape dict at t in 0..1.
static_texts(swf)  -> {charId: shape dict}: every DefineText/DefineText2 turned into a shape (glyph outlines, one solid fill per colour),
                      so text that is part of the art is drawn by the same mesh path as everything else.
"""
import struct, sys, zlib
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from swfshape import Bits, rect, matrix, rgb, fillstyle, read_records, fillstyles, linestyles

def tags(swf):
    raw = open(swf, "rb").read(); body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3; p = (5 + nb * 4 + 7) // 8 + 4
    while p + 2 <= len(body):
        h = struct.unpack_from("<H", body, p)[0]; code, ln, hd = h >> 6, h & 63, 2
        if ln == 63: ln = struct.unpack_from("<I", body, p + 2)[0]; hd = 6
        yield code, body, p + hd, ln
        if code == 0: break
        p += hd + ln

# ------------------------------------------------------------------ fonts / text
def glyph_paths(b, pos):
    r = Bits(b, pos)
    return read_records(b, r, 2, [{"type": "solid", "color": (0, 0, 0, 255)}], [], allow_styles=False)[0]["paths"]

class Font:
    def __init__(s): s.glyphs = []; s.em = 1024.0
def fonts(swf):
    out = {}
    for code, b, p, ln in tags(swf):
        if code not in (10, 48, 75): continue
        fid = struct.unpack_from("<H", b, p)[0]; f = Font(); q = p + 2
        try:
            if code == 10:
                first = struct.unpack_from("<H", b, q)[0]; n = first // 2
                offs = list(struct.unpack_from("<%dH" % n, b, q)); base = q
                f.glyphs = [glyph_paths(b, base + o) for o in offs]
            else:
                fl = b[q]; q += 1; q += 1  # flags, language
                nl_ = b[q]; q += 1 + nl_
                n = struct.unpack_from("<H", b, q)[0]; q += 2
                wide = fl & 8; wo = fl & 8
                fmt = "<%dI" if (fl & 8) else "<%dH"; sz = 4 if (fl & 8) else 2
                offs = list(struct.unpack_from(fmt % n, b, q)); q += sz * n
                f.glyphs = [glyph_paths(b, q - sz * n + o) for o in offs]  # relative to the start of the offset table
                if code == 75: f.em = 20480.0
        except Exception as e:
            f.glyphs = []
        out[fid] = f
    return out

def static_texts(swf):
    fnt = fonts(swf); out = {}
    for code, b, p, ln in tags(swf):
        if code not in (11, 33): continue
        alpha = code == 33
        tid = struct.unpack_from("<H", b, p)[0]; bounds, q = rect(b, p + 2); r = Bits(b, q); tm = matrix(r); q = r.pos
        gb, ab = b[q], b[q + 1]; q += 2
        fills = []; fidx = {}; paths = []; font = None; height = 0; x = y = 0; color = (0, 0, 0, 255)
        while q < p + ln and b[q] != 0:
            fl = b[q]; q += 1
            if fl & 8: fid = struct.unpack_from("<H", b, q)[0]; q += 2; font = fnt.get(fid)
            if fl & 4: color, q = rgb(b, q, alpha)
            if fl & 1: x = struct.unpack_from("<h", b, q)[0]; q += 2
            if fl & 2: y = struct.unpack_from("<h", b, q)[0]; q += 2
            if fl & 8: height = struct.unpack_from("<H", b, q)[0]; q += 2
            n = b[q]; q += 1; rr = Bits(b, q)
            for _ in range(n):
                gi = rr.u(gb); adv = rr.s(ab)
                if font and gi < len(font.glyphs):
                    key = tuple(color)
                    if key not in fidx: fidx[key] = len(fills) + 1; fills.append({"type": "solid", "color": key})
                    sc = height / font.em
                    for gp in font.glyphs[gi]:
                        if not gp["segs"]: continue
                        def T(px, py): return (x + px * sc, y + py * sc)
                        segs = [(sg[0],) + tuple(v for k in range(1, len(sg), 2) for v in T(sg[k], sg[k + 1])) for sg in gp["segs"]]
                        paths.append({"f0": 0, "f1": fidx[key], "ln": 0, "start": T(*gp["start"]), "segs": segs})
                x += adv
            rr.align(); q = rr.pos
        # apply the text matrix into the geometry (twips)
        a_, b_, c_, d_, tx, ty = tm
        def M(pt): return (a_ * pt[0] + c_ * pt[1] + tx, b_ * pt[0] + d_ * pt[1] + ty)
        for pa in paths:
            pa["start"] = M(pa["start"]); pa["segs"] = [(sg[0],) + tuple(v for k in range(1, len(sg), 2) for v in M((sg[k], sg[k + 1]))) for sg in pa["segs"]]
        out[tid] = {"id": tid, "bounds": bounds, "groups": [{"fills": fills, "lines": [], "paths": paths}]}
    return out

# ------------------------------------------------------------------ morph shapes
def lerp(a, b, t): return a + (b - a) * t

def mcolor(b, p):
    return (b[p], b[p + 1], b[p + 2], b[p + 3]), (b[p + 4], b[p + 5], b[p + 6], b[p + 7]), p + 8

def mix_color(c0, c1, t): return tuple(int(round(lerp(x, y, t))) for x, y in zip(c0, c1))

def mix_matrix(m0, m1, t): return [lerp(x, y, t) for x, y in zip(m0, m1)]

def morph_fillstyle(b, p):
    t = b[p]; p += 1
    if t == 0:
        c0, c1, p = mcolor(b, p); return {"type": "solid", "s": c0, "e": c1}, p
    if t in (0x10, 0x12, 0x13):
        r = Bits(b, p); m0 = matrix(r); m1 = matrix(r); p = r.pos
        n = b[p] & 15; p += 1; stops = []
        for _ in range(n):
            r0, c0 = b[p], tuple(b[p + 1:p + 5]); r1, c1 = b[p + 5], tuple(b[p + 6:p + 10]); p += 10; stops.append((r0, c0, r1, c1))
        if t == 0x13: p += 4  # start and end focal points (none used away from 0 here)
        return {"type": {0x10: "linear", 0x12: "radial", 0x13: "focal"}[t], "m0": m0, "m1": m1, "stops": stops}, p
    if t in (0x40, 0x41, 0x42, 0x43):
        bid = struct.unpack_from("<H", b, p)[0]; r = Bits(b, p + 2); m0 = matrix(r); m1 = matrix(r)
        return {"type": "bitmap", "id": bid, "m0": m0, "m1": m1, "repeat": t in (0x40, 0x42), "smooth": t in (0x40, 0x41)}, r.pos
    raise ValueError("morph fill %x" % t)

def inst_fill(d, t):
    if d["type"] == "solid": return {"type": "solid", "color": mix_color(d["s"], d["e"], t)}
    if d["type"] == "bitmap": return {"type": "bitmap", "id": d["id"], "matrix": mix_matrix(d["m0"], d["m1"], t), "repeat": d["repeat"], "smooth": d["smooth"]}
    return {"type": d["type"], "matrix": mix_matrix(d["m0"], d["m1"], t), "spread": 0, "interp": 0, "focal": 0.0,
            "stops": [(int(round(lerp(r0, r1, t))), mix_color(c0, c1, t)) for r0, c0, r1, c1 in d["stops"]]}

class MorphDef:
    def at(s, t):
        grp = {"fills": [inst_fill(f, t) for f in s.fills],
               "lines": [dict(st, width=lerp(w0, w1, t), fill=inst_fill(f, t)) for w0, w1, f, st in s.lines],
               "paths": []}
        for p0, p1 in zip(s.start, s.end):
            segs = []; cur0 = p0["start"]; cur1 = p1["start"]
            for a_, b_ in zip(p0["segs"], p1["segs"]):
                qa = a_ if a_[0] == "Q" else ("Q", (cur0[0] + a_[1]) / 2, (cur0[1] + a_[2]) / 2, a_[1], a_[2])
                qb = b_ if b_[0] == "Q" else ("Q", (cur1[0] + b_[1]) / 2, (cur1[1] + b_[2]) / 2, b_[1], b_[2])
                segs.append(("Q",) + tuple(lerp(x, y, t) for x, y in zip(qa[1:], qb[1:])))
                cur0 = (a_[-2], a_[-1]); cur1 = (b_[-2], b_[-1])
            grp["paths"].append({"f0": p0["f0"], "f1": p0["f1"], "ln": p0["ln"], "start": (lerp(p0["start"][0], p1["start"][0], t), lerp(p0["start"][1], p1["start"][1], t)), "segs": segs})
        bb = [lerp(x, y, t) for x, y in zip(s.b0, s.b1)]
        return {"id": s.id, "bounds": bb, "groups": [grp]}

def morph_shapes(swf):
    out = {}
    for code, b, p, ln in tags(swf):
        if code not in (46, 84): continue
        m = MorphDef(); m.id = struct.unpack_from("<H", b, p)[0]; q = p + 2
        m.b0, q = rect(b, q); m.b1, q = rect(b, q)
        if code == 84: _, q = rect(b, q); _, q = rect(b, q); q += 1
        q += 4  # offset to end edges
        n = b[q]; q += 1
        if n == 0xFF: n = struct.unpack_from("<H", b, q)[0]; q += 2
        m.fills = []
        for _ in range(n): f, q = morph_fillstyle(b, q); m.fills.append(f)
        n = b[q]; q += 1
        if n == 0xFF: n = struct.unpack_from("<H", b, q)[0]; q += 2
        m.lines = []
        for _ in range(n):
            w0, w1 = struct.unpack_from("<HH", b, q); q += 4
            st = {"startcap": 0, "join": 0, "endcap": 0, "miter": 3.0}; f = None
            if code == 84:  # MORPHLINESTYLE2: LINESTYLE2's flags, one miter limit, colours or a fill
                fl = struct.unpack_from("<H", b, q)[0]; q += 2; st = {"startcap": (fl >> 6) & 3, "join": (fl >> 4) & 3, "noclose": (fl >> 10) & 1, "endcap": (fl >> 8) & 3, "miter": 3.0}
                if st["join"] == 2: st["miter"] = struct.unpack_from("<H", b, q)[0] / 256.0; q += 2
                if (fl >> 3) & 1: f, q = morph_fillstyle(b, q)
            if f is None: c0, c1, q = mcolor(b, q); f = {"type": "solid", "s": c0, "e": c1}
            m.lines.append((w0, w1, f, st))
        try:
            r = Bits(b, q); m.start = read_records(b, r, 22, [], [], False)[0]["paths"]; q = r.pos
            r = Bits(b, q); m.end = read_records(b, r, 22, [], [], False)[0]["paths"]
            # The end shape carries no style changes, so its path splits differ from the start's: re-cut its segment stream by the start's counts.
            recs = []
            for pa in m.end:
                cur = pa["start"]
                for sg in pa["segs"]: recs.append((cur, sg)); cur = (sg[-2], sg[-1])
            if len(recs) != sum(len(pa["segs"]) for pa in m.start): raise ValueError("segment count mismatch %d/%d" % (len(recs), sum(len(pa["segs"]) for pa in m.start)))
            k = 0; ends = []
            for pa in m.start:
                n_ = len(pa["segs"]); chunk = recs[k:k + n_]; k += n_
                ends.append({"start": chunk[0][0] if chunk else pa["start"], "segs": [c[1] for c in chunk]})
            m.end = ends
            out[m.id] = m
        except Exception as e:
            sys.stderr.write("morph %d: %s\n" % (m.id, e))
    return out

if __name__ == "__main__":
    mo = morph_shapes(sys.argv[1]); tx = static_texts(sys.argv[1])
    print("morphs", len(mo), "texts", len(tx), "fonts", len(fonts(sys.argv[1])))
    import swfshape
    for k, m in list(mo.items())[:3]:
        t = swfshape.tessellate(m.at(0.5)); print("morph", k, [len(f["tris"]) for f in t["fills"]], [len(f["tris"]) for f in t["lines"]])
    for k, sh in list(tx.items())[:3]:
        t = swfshape.tessellate(sh); print("text", k, [len(f["tris"]) for f in t["fills"]])

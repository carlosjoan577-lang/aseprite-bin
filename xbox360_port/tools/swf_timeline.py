#!/usr/bin/env python3
"""swf_timeline.py - export every DefineSprite / the root timeline of a SWF as frame-indexed display-list commands.

Output JSON: { "fps", "stage":[w,h px], "chars": {id: {"t":"shape|sprite|morph|text|edittext|button|font|bitmap|sound", ...}},
               "sprites": {id: {"frames": N, "labels": {name: frame}, "cmds": [[frame, cmd...], ...]}}, "root": {...} }
cmd forms (frame is 1-based, applied before that frame is shown, in tag order):
  ["P", depth, charId|null, move(0/1), matrix|null, cxform|null, ratio|null, name|null, clipDepth|null, blend|null, filters|null, visible|null]
  ["R", depth]
  ["S", soundId, info]         StartSound
  ["B", streamFrameBytes]      SoundStreamBlock marker (stream sync) with payload size
matrix = [sx, r0, r1, sy, tx, ty] (twips for t*), cxform = [rm,gm,bm,am, ra,ga,ba,aa] (mult as float, add as int).
Usage: python3 -I swf_timeline.py <swf> <out.json> [-v]
"""
import json, struct, sys, zlib, argparse, logging
sys.path.insert(0, __import__("os").path.dirname(__import__("os").path.abspath(__file__)))
from swfshape import Bits, rect, matrix

log = logging.getLogger("swf_timeline")

def rgba(b, p): return [b[p], b[p + 1], b[p + 2], b[p + 3]], p + 4

def cxform(b, p, alpha=True):
    r = Bits(b, p); has_add, has_mul = r.u(1), r.u(1); n = r.u(4)
    mul = [256, 256, 256, 256]; add = [0, 0, 0, 0]
    if has_mul: mul = [r.s(n) for _ in range(4)]
    if has_add: add = [r.s(n) for _ in range(4)]
    r.align()
    return [m / 256.0 for m in mul] + add, r.pos

def filters(b, p):
    n = b[p]; p += 1; out = []
    for _ in range(n):
        t = b[p]; p += 1
        if t == 0:   # drop shadow
            c, p = rgba(b, p); bx, by, ang, dist = struct.unpack_from("<iiii", b, p); p += 16
            st = struct.unpack_from("<h", b, p)[0]; fl = b[p + 2]; p += 3
            out.append(["shadow", c, bx / 65536, by / 65536, ang / 65536, dist / 65536, st / 256, fl & 0x80, fl & 0x40, fl & 0x20, fl & 0x1f])
        elif t == 1:  # blur
            bx, by = struct.unpack_from("<ii", b, p); fl = b[p + 8]; p += 9
            out.append(["blur", bx / 65536, by / 65536, fl >> 3])
        elif t == 2:  # glow
            c, p = rgba(b, p); bx, by = struct.unpack_from("<ii", b, p); st = struct.unpack_from("<h", b, p + 8)[0]; fl = b[p + 10]; p += 11
            out.append(["glow", c, bx / 65536, by / 65536, st / 256, fl & 0x80, fl & 0x40, fl & 0x20, fl & 0x1f])
        elif t == 3:  # bevel
            c1, p = rgba(b, p); c2, p = rgba(b, p); bx, by, ang, dist = struct.unpack_from("<iiii", b, p); p += 16
            st = struct.unpack_from("<h", b, p)[0]; fl = b[p + 2]; p += 3
            out.append(["bevel", c1, c2, bx / 65536, by / 65536, ang / 65536, dist / 65536, st / 256, fl])
        elif t in (4, 7):  # gradient glow / bevel
            nc = b[p]; p += 1; cols = [rgba(b, p + 4 * i)[0] for i in range(nc)]; p += 4 * nc; rat = list(b[p:p + nc]); p += nc
            bx, by, ang, dist = struct.unpack_from("<iiii", b, p); p += 16; st = struct.unpack_from("<h", b, p)[0]; fl = b[p + 2]; p += 3
            out.append(["gradglow" if t == 4 else "gradbevel", cols, rat, bx / 65536, by / 65536, ang / 65536, dist / 65536, st / 256, fl])
        elif t == 5:  # convolution
            cx, cy = b[p], b[p + 1]; div, bias = struct.unpack_from("<ff", b, p + 2); p += 10
            mat = list(struct.unpack_from("<%df" % (cx * cy), b, p)); p += 4 * cx * cy; c, p = rgba(b, p); p += 1
            out.append(["conv", cx, cy, div, bias, mat, c])
        elif t == 6:  # color matrix
            m = list(struct.unpack_from("<20f", b, p)); p += 80; out.append(["cmatrix", m])
        else: raise ValueError("filter %d" % t)
    return out, p

def place(b, p, code):
    f1 = b[p]; p += 1; f2 = 0
    if code == 70: f2 = b[p]; p += 1
    depth = struct.unpack_from("<H", b, p)[0]; p += 2
    cls = None
    if code == 70 and (f2 & 8 or (f2 & 0x10 and f1 & 2)): z = b.index(b"\0", p); cls = b[p:z].decode(); p = z + 1
    ch = None; mat = None; cx = None; ratio = None; name = None; clip = None; flt = None; blend = None; vis = None
    if f1 & 2: ch = struct.unpack_from("<H", b, p)[0]; p += 2
    if f1 & 4: r = Bits(b, p); mat = matrix(r); p = r.pos
    if f1 & 8: cx, p = cxform(b, p)
    if f1 & 0x10: ratio = struct.unpack_from("<H", b, p)[0]; p += 2
    if f1 & 0x20: z = b.index(b"\0", p); name = b[p:z].decode("utf-8", "replace"); p = z + 1
    if f1 & 0x40: clip = struct.unpack_from("<H", b, p)[0]; p += 2
    if code == 70:
        if f2 & 1: flt, p = filters(b, p)
        if f2 & 2: blend = b[p]; p += 1
        if f2 & 4: p += 1
        if f2 & 0x20: vis = b[p]; p += 1; p += 4
    return ["P", depth, ch, f1 & 1, mat, cx, ratio, name, clip, blend, flt, vis]

def timeline(body, p, end):
    cmds = []; labels = {}; frame = 1; nstream = 0
    while p + 2 <= end:
        h = struct.unpack_from("<H", body, p)[0]; code, ln, hd = h >> 6, h & 63, 2
        if ln == 63: ln = struct.unpack_from("<I", body, p + 2)[0]; hd = 6
        q = p + hd
        if code == 1: frame += 1
        elif code in (26, 70): c = place(body, q, code); cmds.append([frame] + c)
        elif code == 28: cmds.append([frame, "R", struct.unpack_from("<H", body, q)[0]])
        elif code == 43: z = body.index(b"\0", q); labels[body[q:z].decode()] = frame
        elif code == 15:
            sid = struct.unpack_from("<H", body, q)[0]; cmds.append([frame, "S", sid, body[q + 2]])
        elif code == 19: cmds.append([frame, "B", ln])
        elif code == 0: break
        p = q + ln
    return {"frames": frame - 1 if frame > 1 else 1, "labels": labels, "cmds": cmds}

def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("swf"); ap.add_argument("out"); ap.add_argument("-v", action="store_true"); a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.v else logging.INFO, format="%(levelname)s %(message)s")
    raw = open(a.swf, "rb").read(); body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3; stage, p = rect(body, 0); fps = body[p + 1] + body[p] / 256.0; p += 4
    chars = {}; sprites = {}; top_start = p
    while p + 2 <= len(body):
        h = struct.unpack_from("<H", body, p)[0]; code, ln, hd = h >> 6, h & 63, 2
        if ln == 63: ln = struct.unpack_from("<I", body, p + 2)[0]; hd = 6
        q = p + hd
        t = {2: "shape", 22: "shape", 32: "shape", 83: "shape", 46: "morph", 84: "morph", 11: "text", 33: "text", 37: "edittext", 34: "button", 7: "button",
             6: "bitmap", 20: "bitmap", 21: "bitmap", 35: "bitmap", 36: "bitmap", 90: "bitmap", 14: "sound", 10: "font", 48: "font", 75: "font"}.get(code)
        if t: chars[struct.unpack_from("<H", body, q)[0]] = {"t": t, "code": code}
        if code == 39:
            sid, nf = struct.unpack_from("<HH", body, q); sprites[sid] = timeline(body, q + 4, q + ln); sprites[sid]["frames"] = nf; chars[sid] = {"t": "sprite", "code": 39}
        if code == 0: break
        p = q + ln
    root = timeline(body, top_start, len(body))
    json.dump({"fps": fps, "stage": [stage[2] / 20, stage[3] / 20], "chars": {str(k): v for k, v in chars.items()}, "sprites": {str(k): v for k, v in sprites.items()}, "root": root}, open(a.out, "w"), separators=(",", ":"))
    ncmd = sum(len(s["cmds"]) for s in sprites.values())
    log.info("%d chars, %d sprites, %d cmds, fps %.1f -> %s", len(chars), len(sprites), ncmd, fps, a.out)

if __name__ == "__main__":
    main()

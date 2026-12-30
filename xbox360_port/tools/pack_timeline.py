#!/usr/bin/env python3
"""pack_timeline.py - bake swf_timeline.py's JSON into a big-endian HTL1 pack for the vector player.

HTL1: 'HTL1' u32 version=1 | f32 fps | f32 stageW f32 stageH | u32 strCount u32 strBlobSize u32 charCount u32 spriteCount
  strOffsets[strCount] u32 | blob (UTF-8 NUL-terminated) | chars[charCount]: u16 id u8 type u8 pad (type: 1 shape 2 sprite 3 morph 4 text
  5 edittext 6 button 7 bitmap 8 sound 9 font) | sprites[spriteCount+1]: u16 id (0xFFFF = root) u16 frames u16 labelCount u16 pad u32 cmdCount |
  labels: (u32 nameStr, u16 frame, u16 pad) * labelCount | cmds
cmd: u16 frame u8 op u8 pad then
  op 1 PLACE : u16 depth u16 flags | [u16 char][6 f32 matrix][8 f32 cxform][u16 ratio][u32 nameStr][u16 clipDepth][u8 blend][u8 visible][filters]
       flags: 1 char 2 move 4 matrix 8 cxform 16 ratio 32 name 64 clip 128 blend 256 filters 512 visible
       filters: u8 count, each: u8 type u8 nvals pad16 | f32 vals[nvals] (colours flattened as r,g,b,a 0..255)
  op 2 REMOVE: u16 depth u16 pad     op 3 SOUND: u16 soundId u16 info     op 4 STREAM: u32 bytes
Usage: python3 -I pack_timeline.py <timeline.json> <out.htl>
"""
import json, struct, sys

FT = {"shadow": 0, "blur": 1, "glow": 2, "bevel": 3, "gradglow": 4, "conv": 5, "cmatrix": 6, "gradbevel": 7}
TY = {"shape": 1, "sprite": 2, "morph": 3, "text": 4, "edittext": 5, "button": 6, "bitmap": 7, "sound": 8, "font": 9}

def flat(v):
    out = []
    for x in v:
        if isinstance(x, (list, tuple)): out += flat(x)
        else: out.append(float(x))
    return out

def main():
    d = json.load(open(sys.argv[1])); strs, sidx = [], {}
    def S(s):
        if s not in sidx: sidx[s] = len(strs); strs.append(s)
        return sidx[s]
    def tl(sid, t):
        b = b""; labels = sorted(t["labels"].items(), key=lambda kv: kv[1])
        body = b"".join(struct.pack(">IHH", S(n), f, 0) for n, f in labels)
        cm = b""; nc = 0
        for c in t["cmds"]:
            fr, op = c[0], c[1]
            if op == "P":
                _, _, depth, ch, mv, mat, cx, ratio, name, clip, blend, flt, vis = c
                fl = (1 if ch is not None else 0) | (2 if mv else 0) | (4 if mat else 0) | (8 if cx else 0) | (16 if ratio is not None else 0) | (32 if name is not None else 0) \
                    | (64 if clip is not None else 0) | (128 if blend is not None else 0) | (256 if flt else 0) | (512 if vis is not None else 0)
                r = struct.pack(">HBBHH", fr, 1, 0, depth, fl)
                if ch is not None: r += struct.pack(">H", ch)
                if mat: r += struct.pack(">6f", *mat)
                if cx: r += struct.pack(">8f", *cx)
                if ratio is not None: r += struct.pack(">H", ratio)
                if name is not None: r += struct.pack(">I", S(name))
                if clip is not None: r += struct.pack(">H", clip)
                if blend is not None: r += struct.pack(">B", blend)
                if vis is not None: r += struct.pack(">B", vis)
                if flt:
                    r += struct.pack(">B", len(flt))
                    for f in flt:
                        vals = flat(f[1:]); r += struct.pack(">BBH", FT[f[0]], len(vals), 0) + struct.pack(">%df" % len(vals), *vals)
                cm += r
            elif op == "R": cm += struct.pack(">HBBHH", fr, 2, 0, c[2], 0)
            elif op == "S": cm += struct.pack(">HBBHH", fr, 3, 0, c[2], c[3])
            elif op == "B": cm += struct.pack(">HBBI", fr, 4, 0, c[2])
            else: continue
            nc += 1
        return struct.pack(">HHHHI", sid, t["frames"], len(labels), 0, nc) + body + cm
    sprites = [tl(int(k), v) for k, v in d["sprites"].items()] + [tl(0xFFFF, d["root"])]
    chars = b"".join(struct.pack(">HBB", int(k), TY.get(v["t"], 0), 0) for k, v in d["chars"].items())
    blob = b"".join(s.encode() + b"\0" for s in strs); offs = []; o = 0
    for s in strs: offs.append(o); o += len(s.encode()) + 1
    out = b"HTL1" + struct.pack(">I2f", 1, d["fps"], d["stage"][0]) + struct.pack(">f", d["stage"][1])
    out += struct.pack(">4I", len(strs), len(blob), len(d["chars"]), len(sprites) - 1) + struct.pack(">%dI" % len(offs), *offs) + blob + chars + b"".join(sprites)
    open(sys.argv[2], "wb").write(out); print(len(out), "bytes", len(strs), "strings")

if __name__ == "__main__":
    main()

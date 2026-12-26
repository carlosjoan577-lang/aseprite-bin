#!/usr/bin/env python3
"""verify_texts.py - every static text of a SWF, our outlines against ffdec's render (one text per frame of a throwaway SWF).
Usage: python3 -I verify_texts.py <swf> <ffdec.jar> <work_dir>"""
import glob, os, struct, subprocess, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import swfextra, swfshape
from verify_shapes import rect_bytes, render, tagbytes
swf, jar, work = sys.argv[1:4]; os.makedirs(work, exist_ok=True)
texts = swfextra.static_texts(swf); defs = b"".join(tagbytes(c, b[p:p + n]) for c, b, p, n in swfextra.tags(swf) if c in (10, 48, 75, 11, 33)); W, H = 1280, 720; frames = b""; ids = sorted(texts); scale = {}
def bits(v, n): return format(v & ((1 << n) - 1), f"0{n}b")
for i in ids:
    x0, y0, x1, y1 = texts[i]["bounds"]; k = min(1.0, 1200 * 20 / max(x1 - x0, 1), 680 * 20 / max(y1 - y0, 1)); scale[i] = k; f = int(k * 65536); tx, ty = int(200 - x0 * k), int(200 - y0 * k)
    m = "1" + bits(22, 5) + bits(f, 22) * 2 + "0" + bits(24, 5) + bits(tx, 24) + bits(ty, 24); m += "0" * (-len(m) % 8)
    frames += tagbytes(26, bytes([0x06]) + struct.pack("<HH", 1, i) + int(m, 2).to_bytes(len(m) // 8, "big")) + tagbytes(1, b"") + tagbytes(28, struct.pack("<H", 1))
out = rect_bytes(W * 20, H * 20) + struct.pack("<HH", 24 * 256, len(ids)) + tagbytes(9, bytes((90, 90, 200))) + defs + frames + tagbytes(0, b"")
path = os.path.join(work, "texts.swf"); open(path, "wb").write(b"FWS" + bytes([32]) + struct.pack("<I", 8 + len(out)) + out)
subprocess.run(["java", "-jar", jar, "-format", "frame:png", "-export", "frame", os.path.join(work, "png"), path], capture_output=True)
res = []
for n, i in enumerate(ids, 1):
    f = glob.glob(os.path.join(work, "png", "**", f"{n}.png"), recursive=True)
    if not f: res.append((0, i, "no reference")); continue
    ref = np.array(Image.open(f[0]).convert("RGB"), float); sh = texts[i]; x0, y0, x1, y1 = sh["bounds"]; k = scale[i]; box = dict(sh, bounds=[x0 - 200 / k, y0 - 200 / k, x0 - 200 / k + W * 20 / k, y0 - 200 / k + H * 20 / k])
    im = render(box, swfshape.tessellate(sh), k / 20, 2); bg = Image.new("RGBA", im.size, (90, 90, 200, 255)); bg.alpha_composite(im); mine = np.array(bg.convert("RGB").resize((W, H)), float); bgc = np.array((90, 90, 200.0))
    a, b = np.abs(ref - bgc).sum(2), np.abs(mine - bgc).sum(2); den = np.maximum(a, b).sum(); res.append((round(1.0 if den < 1 else float(np.minimum(a, b).sum() / den), 3), i, ""))
res.sort(); print(os.path.basename(swf), len(res), "texts, median IoU", res[len(res) // 2][0] if res else "-", "worst", res[:6])

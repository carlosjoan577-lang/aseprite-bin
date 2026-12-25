#!/usr/bin/env python3
"""verify_shapes.py - compare swfshape's tessellation with ffdec's own shape renders (pixel coverage + colour).
Usage: python3 -I verify_shapes.py <swf> <ffdec.jar> <work_dir> [--count 150] [--seed 1]
"""
import argparse, glob, os, random, struct, subprocess, sys, zlib
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import swfshape

def tagbytes(code, payload):
    return struct.pack("<H", code << 6 | 63) + struct.pack("<I", len(payload)) + payload

def render(sh, tess, scale=1 / 20.0, ss=4):
    x0, y0, x1, y1 = sh["bounds"]
    W, H = max(1, int(np.ceil((x1 - x0) * scale))), max(1, int(np.ceil((y1 - y0) * scale)))
    im = Image.new("RGBA", (W * ss, H * ss), (0, 0, 0, 0))
    def paint(items):
        for it in items:
            d = it["def"]
            col = d["color"] if d and d["type"] == "solid" else ((max(d["stops"], key=lambda st: st[1][3])[1] if d and d.get("stops") else (128, 128, 128, 255)) if d else (0, 0, 0, 0))
            layer = Image.new("RGBA", im.size, (0, 0, 0, 0)); dr = ImageDraw.Draw(layer); t = it["tris"].soup()
            for k in range(0, len(t), 6):
                pts = [((t[k + i] - x0) * scale * ss, (t[k + i + 1] - y0) * scale * ss) for i in (0, 2, 4)]
                dr.polygon(pts, fill=tuple(col))
            im.alpha_composite(layer)
    paint(tess["fills"]); paint(tess["lines"])
    return im.resize((W, H), Image.BOX)

def main():
    ap = argparse.ArgumentParser(); ap.add_argument("swf"); ap.add_argument("ffdec"); ap.add_argument("work")
    ap.add_argument("--count", type=int, default=150); ap.add_argument("--seed", type=int, default=1); ap.add_argument("--ids"); a = ap.parse_args()
    random.seed(a.seed); os.makedirs(a.work, exist_ok=True)
    allsh = list(swfshape.iter_shapes(a.swf)); pick = [t for t in allsh if str(struct.unpack_from('<H', t[1], t[2])[0]) in a.ids.split(',')] if a.ids else random.sample(allsh, min(a.count, len(allsh)))
    raw = b"".join(body[ts:ts + tl] for code, body, pos, ts, tl in pick)
    from render_sprite import rect_bytes
    rect = rect_bytes(16000, 8000)
    out = rect + struct.pack("<HH", 24 * 256, 1) + raw + struct.pack("<H", 1 << 6) + struct.pack("<H", 0)
    swf = os.path.join(a.work, "pick.swf"); open(swf, "wb").write(b"FWS" + bytes([32]) + struct.pack("<I", 8 + len(out)) + out)
    subprocess.run(["java", "-jar", a.ffdec, "-format", "shape:png", "-export", "shape", os.path.join(a.work, "png"), swf], capture_output=True)
    res = []
    for code, body, pos, _, _ in pick:
        sid = struct.unpack_from("<H", body, pos)[0]
        f = glob.glob(os.path.join(a.work, "png", "**", f"{sid}.png"), recursive=True)
        if not f: continue
        ref = Image.open(f[0]).convert("RGBA")
        try:
            sh = swfshape.parse_shape(body, pos, code); mine = render(sh, swfshape.tessellate(sh))
        except Exception as e:
            res.append((sid, -1, -1, repr(e)[:60])); continue
        W, H = min(ref.width, mine.width), min(ref.height, mine.height)
        if abs(ref.width - mine.width) > 2 or abs(ref.height - mine.height) > 2: res.append((sid, 0, 0, f"size {ref.size} vs {mine.size}")); continue
        ra, ma = np.array(ref.crop((0, 0, W, H)), dtype=float), np.array(mine.crop((0, 0, W, H)), dtype=float)
        aa, ab = ra[..., 3] / 255.0, ma[..., 3] / 255.0
        den = np.maximum(aa, ab).sum()
        iou = 1.0 if den < 0.5 else np.minimum(aa, ab).sum() / den   # soft IoU on coverage*alpha
        both = (aa > 0.5) & (ab > 0.5)
        cd = np.abs(ra[..., :3][both] - ma[..., :3][both]).mean() if both.any() else 0
        res.append((sid, round(float(iou), 4), round(float(cd), 1), ""))
    ok = [r for r in res if r[1] >= 0.97]
    print(f"{len(res)} compared, IoU>=0.97: {len(ok)}")
    for r in sorted(res, key=lambda r: r[1])[:12]: print(r)
    print("median IoU", np.median([r[1] for r in res]), "mean colour err", np.mean([r[2] for r in res if r[1] > 0]))

if __name__ == "__main__":
    main()

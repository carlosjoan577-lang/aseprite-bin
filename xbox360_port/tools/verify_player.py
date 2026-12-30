#!/usr/bin/env python3
"""verify_player.py - compare hsplayer's renderer with ffdec reference frames (<ref>/<sym>/<n>.png, 1280x720).
Usage: verify_player.py <hsplayer> <baked> <lib> <ref_dir> <scale> [--count 60] [--sheet out.png] [--only ids]"""
import argparse, glob, os, random, subprocess, tempfile
import concurrent.futures as cf
import numpy as np
from PIL import Image
ap = argparse.ArgumentParser(); [ap.add_argument(x) for x in ("exe", "baked", "lib", "ref")]; ap.add_argument("scale", type=float); ap.add_argument("--count", type=int, default=60); ap.add_argument("--sheet"); ap.add_argument("--only"); ap.add_argument("--seed", type=int, default=1); ap.add_argument("-j", type=int, default=4)
a = ap.parse_args(); files = sorted(glob.glob(os.path.join(a.ref, "*", "*.png")))
if a.only: files = [f for f in files if f.split(os.sep)[-2] in a.only.split(",")]
random.seed(a.seed); pick = random.sample(files, min(a.count, len(files))); w = tempfile.mkdtemp()
def job(k):
    steps = ["sprite:%s,%s,%s,%s,%s" % (a.lib, f.split(os.sep)[-2], os.path.basename(f)[:-4], a.scale, os.path.join(w, "_".join(f.split(os.sep)[-2:]))) for f in pick[k::a.j]]
    if steps: subprocess.run([a.exe, "--data", a.baked, "--save", os.path.join(w, "s%d" % k), "--ss", "2"] + steps, check=True, stdout=subprocess.DEVNULL)
with cf.ThreadPoolExecutor(a.j) as ex: list(ex.map(job, range(a.j)))
res = []
for f in pick:
    r = Image.open(f).convert("RGBA"); bg = Image.new("RGBA", r.size, (255, 255, 255, 255)); bg.alpha_composite(r); A = np.array(bg.convert("RGB")).astype(int); B = np.array(Image.open(os.path.join(w, "_".join(f.split(os.sep)[-2:]))).convert("RGB").resize(r.size)).astype(int)
    res.append((np.abs(A - B).mean(), "/".join(f.split(os.sep)[-2:]), A, B))
res.sort(key=lambda t: -t[0]); print("%d frames: mean abs diff %.3f/255, median %.3f, over 2.0: %d" % (len(res), np.mean([r[0] for r in res]), np.median([r[0] for r in res]), sum(r[0] > 2 for r in res)))
for r in res[:8]: print("  %-16s %.2f" % (r[1], r[0]))
if a.sheet: Image.fromarray(np.vstack([np.hstack([np.array(Image.fromarray(x.astype(np.uint8)).resize((560, 315))) for x in (A, B, np.clip(np.abs(A - B) * 3, 0, 255))]) for _, _, A, B in res[:5]])).save(a.sheet)

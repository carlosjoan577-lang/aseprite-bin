#!/usr/bin/env python3
"""verify_scenes.py - compare vecdemo output with baked ffdec frames (baked/<game>/frames/<sym>/<n>.png).
Usage: python3 -I verify_scenes.py <game_dir> <vecdemo> [--count 60] [--seed 1] [--zoom 1.5] [--sheet out.png] [--work dir]
Reports mean abs diff per frame; --sheet writes ref|ours|diff contact sheet for the N worst."""
import argparse, glob, os, random, subprocess, sys
import numpy as np
from PIL import Image

ap = argparse.ArgumentParser(); ap.add_argument("game"); ap.add_argument("vecdemo"); ap.add_argument("--count", type=int, default=60)
ap.add_argument("--seed", type=int, default=1); ap.add_argument("--zoom", type=float, default=1.5); ap.add_argument("--sheet"); ap.add_argument("--work", default="/tmp/vsc")
ap.add_argument("--only", help="comma list of symbol ids"); ap.add_argument("--worst", type=int, default=6); ap.add_argument("--w", type=int, default=1280); ap.add_argument("--h", type=int, default=720); a = ap.parse_args()
os.makedirs(a.work, exist_ok=True)
files = glob.glob(os.path.join(a.game, "frames", "*", "*.png"))
if a.only: keep = set(a.only.split(",")); files = [f for f in files if os.path.basename(os.path.dirname(f)) in keep]
random.seed(a.seed); pick = random.sample(files, min(a.count, len(files)))
jobs = []
for f in pick:
    sym = os.path.basename(os.path.dirname(f)); n = int(os.path.basename(f)[:-4]); jobs.append((f, sym, n, os.path.join(a.work, f"{sym}_{n}.ppm")))
inp = "".join(f"{s} {n} {o}\n" for _, s, n, o in jobs)
subprocess.run([a.vecdemo, os.path.join(a.game, "shapes.hvg"), os.path.join(a.game, "timeline.htl"), "-", "0", "x", "--zoom", str(a.zoom), "--w", str(a.w), "--h", str(a.h)], input=inp.encode(), check=True)
res = []
for f, s, n, o in jobs:
    if not os.path.exists(o): continue
    r = Image.open(f).convert("RGBA"); bg = Image.new("RGBA", r.size, (255, 255, 255, 255)); bg.alpha_composite(r)
    A = np.array(bg.convert("RGB")).astype(int); B = np.array(Image.open(o).convert("RGB")).astype(int)
    if A.shape != B.shape: continue
    res.append((np.abs(A - B).mean(), s, n, A, B))
res.sort(key=lambda t: -t[0])
print(f"{len(res)} frames, mean of mean-abs-diff {np.mean([r[0] for r in res]):.3f}, median {np.median([r[0] for r in res]):.3f}, >2.0: {sum(r[0] > 2 for r in res)}")
for d, s, n, _, _ in res[:a.worst + 6]: print(f"  sym {s} frame {n}: {d:.2f}")
if a.sheet:
    rows = []
    for d, s, n, A, B in res[:a.worst]:
        diff = np.clip(np.abs(A - B) * 3, 0, 255).astype(np.uint8)
        rows.append(np.hstack([np.array(Image.fromarray(x.astype(np.uint8)).resize((427, 240))) for x in (A, B, diff)]))
    Image.fromarray(np.vstack(rows)).save(a.sheet)

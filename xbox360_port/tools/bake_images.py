#!/usr/bin/env python3
"""bake_images.py - export every bitmap character of a SWF as <out>/<id>.png (straight alpha) via ffdec.
Usage: python3 -I bake_images.py <swf> <ffdec.jar> <out_dir> [--work dir]"""
import argparse, glob, os, re, subprocess, tempfile
from PIL import Image
ap = argparse.ArgumentParser(); ap.add_argument("swf"); ap.add_argument("ffdec"); ap.add_argument("out"); ap.add_argument("--work"); a = ap.parse_args()
work = a.work or tempfile.mkdtemp(prefix="imgs_"); os.makedirs(a.out, exist_ok=True)
subprocess.run(["java", "-Xmx2g", "-jar", a.ffdec, "-export", "image", work, a.swf], capture_output=True, check=False)
n = 0
for f in glob.glob(os.path.join(work, "**", "*.*"), recursive=True):
    m = re.match(r"(\d+)\.(png|jpg|jpeg|bmp|gif)$", os.path.basename(f), re.I)
    if not m: continue
    Image.open(f).convert("RGBA").save(os.path.join(a.out, m.group(1) + ".png")); n += 1
print(n, "images ->", a.out)

#!/usr/bin/env python3
"""bake_pointer.py - the pad pointer (arrow, hand), the pause shade and bars, the language menu's cards and icons -> <out>/pointer.hvg. Own drawing, units = stage pixels.
Usage: bake_pointer.py <out_dir>"""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bake_shapes
def poly(p): return {"f0": 0, "f1": 1, "ln": 0, "start": p[0], "segs": [("L", *q) for q in p[1:] + p[:1]]}
def grow(p, d):  # outline: every corner pushed out along its bisector
    out = []; n = len(p); area = sum(p[i][0] * p[(i + 1) % n][1] - p[(i + 1) % n][0] * p[i][1] for i in range(n)); s = 1 if area > 0 else -1
    for i in range(n):
        a, b, c = p[i - 1], p[i], p[(i + 1) % n]; nx = ny = 0
        for u, v in ((a, b), (b, c)): l = math.hypot(v[0] - u[0], v[1] - u[1]) or 1; nx += s * (v[1] - u[1]) / l; ny -= s * (v[0] - u[0]) / l
        l = math.hypot(nx, ny) or 1; k = min(d * 2 / l, d * 1.8); out.append((b[0] + nx / l * k, b[1] + ny / l * k))
    return out
def arc(x, y, r, a, b, n=6): return [(x + r * math.cos(math.radians(a + (b - a) * i / n)), y + r * math.sin(math.radians(a + (b - a) * i / n))) for i in range(n + 1)]
def group(p, col): return {"fills": [{"type": "solid", "color": col}], "lines": [], "paths": [poly(q) for q in p]}
W, K = (255, 255, 255, 255), (20, 20, 20, 255); shift = lambda p, x, y, s=1: [((a + x) * s, (b + y) * s) for a, b in p]
arrow = shift([(0, 0), (0, 19), (4.6, 14.8), (7.8, 22), (11, 20.6), (7.9, 13.6), (14, 13.2)], 0, 0, 1.5)
hand = arc(0, 2.4, 2.4, 180, 360) + [(2.4, 11)] + arc(4.9, 11.2, 2.3, 180, 360) + arc(9.4, 12.1, 2.2, 180, 360) + arc(13.6, 13.6, 2, 180, 360) + [(15.6, 21), (13, 28), (13, 31), (0, 31), (0, 28.6), (-7.2, 19.4)] + arc(-6, 17.4, 2, 130, 300, 5) + [(-2.4, 19)]
hand = shift(hand, 0, 0, 1.35); out = []
def card(w, h, r, g=0): return arc(w - r, r, r + g, 270, 360, 8) + arc(w - r, h - r, r + g, 0, 90, 8) + arc(r, h - r, r + g, 90, 180, 8) + arc(r, r, r + g, 180, 270, 8)
cross = [(-5, -15), (5, -15), (5, -5), (15, -5), (15, 5), (5, 5), (5, 15), (-5, 15), (-5, 5), (-15, 5), (-15, -5), (-5, -5)]
# white, tinted when drawn; even ids are the same card 5 px larger all round: the outline. 5 language, 7 "no subtitles", 9 picture; 11 tick, 12 button, 13 D-pad, 14 stick pressed in
MENU = [(5, [card(350, 62, 14)]), (6, [card(350, 62, 14, 5)]), (7, [card(714, 62, 14)]), (8, [card(714, 62, 14, 5)]), (9, [card(386, 432, 20)]), (10, [card(386, 432, 20, 5)]),
        (11, [[(-13, 1), (-8, -4), (-3, 1), (9, -11), (14, -6), (-3, 11)]]), (12, [arc(0, 0, 17, 0, 360, 24)[:-1]]), (13, [cross]), (14, [arc(0, 3, 14, 0, 360, 24)[:-1]]), (15, [[(-7, -20), (7, -20), (0, -11)]])]
for i, g in ((1, [group([grow(arrow, 2)], K), group([arrow], W)]), (2, [group([grow(hand, 2)], K), group([hand], W)]), (3, [group([[(0, 0), (1000, 0), (1000, 1000), (0, 1000)]], (0, 0, 0, 255))]), (4, [group([[(-42, -60), (-14, -60), (-14, 60), (-42, 60)], [(14, -60), (42, -60), (42, 60), (14, 60)]], W)])) + tuple((i, [group(p, W)]) for i, p in MENU):
    parts = bake_shapes.parts_of({"id": i, "bounds": [0] * 4, "groups": g}); xs = [x for p in parts for x in p[2][0::2]]; ys = [y for p in parts for y in p[2][1::2]]; out.append((i, [min(xs), min(ys), max(xs), max(ys)], parts, None))
os.makedirs(sys.argv[1], exist_ok=True); bake_shapes.write_pack(os.path.join(sys.argv[1], "pointer.hvg"), out, [])

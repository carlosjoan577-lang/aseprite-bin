#!/usr/bin/env python3
"""bake_fallback_font.py - the device font ("Arial") the games ask for by name for subtitles. Bakes a metric-compatible TTF
(Liberation Sans, OFL) as code.hac + glyphs.hvg so TextFields without an embedded font can be drawn. Usage: bake_fallback_font.py <regular.ttf> <bold.ttf> <out_dir>   (needs fonttools)"""
import os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bake_shapes
from bake_code import S
from fontTools.ttLib import TTFont
from fontTools.pens.basePen import BasePen
class Pen(BasePen):
    def __init__(s, gs): super().__init__(gs); s.paths = []
    def _moveTo(s, p): s.p0 = p; s.paths.append({"f0": 0, "f1": 1, "ln": 0, "start": (p[0], -p[1]), "segs": []})
    def _lineTo(s, p): s.paths[-1]["segs"].append(("L", p[0], -p[1]))
    def _qCurveToOne(s, c, p): s.paths[-1]["segs"].append(("Q", c[0], -c[1], p[0], -p[1]))
    def _closePath(s): s._lineTo(s.p0)
def bake(path, bold, glyphs):
    f = TTFont(path); gs = f.getGlyphSet(); cm = f.getBestCmap(); em = float(f["head"].unitsPerEm); body, n = b"", 0
    for cp in [c for c in sorted(cm) if 32 <= c < 0x180 or 0x2010 <= c < 0x2040 or 0x400 <= c < 0x460]:
        pen = Pen(gs); gs[cm[cp]].draw(pen); gid = len(glyphs) + 1
        parts = bake_shapes.parts_of({"id": gid, "bounds": [0] * 4, "groups": [{"fills": [{"type": "solid", "color": (255, 255, 255, 255)}], "lines": [], "paths": pen.paths}]})
        xs = [x for p in parts for x in p[2][0::2]]; ys = [y for p in parts for y in p[2][1::2]]
        glyphs.append((gid, [min(xs), min(ys), max(xs), max(ys)] if xs else [0] * 4, parts, None)); body += struct.pack(">HHf", cp, gid, float(gs[cm[cp]].width)); n += 1
    h = f["hhea"]; return struct.pack(">HBB", 1 + bold, bold, 0) + S("Arial") + struct.pack(">4fH", em, h.ascent, -h.descent, h.lineGap, n) + body
if __name__ == "__main__":
    glyphs = []; regular, bold, out = sys.argv[1:4]; fonts = bake(regular, 0, glyphs) + bake(bold, 1, glyphs); os.makedirs(out, exist_ok=True)
    open(os.path.join(out, "code.hac"), "wb").write(b"HAC1" + struct.pack(">4I", 0, 0, 0, 2) + fonts + struct.pack(">3I", 0, 0, 0))
    bake_shapes.write_pack(os.path.join(out, "glyphs.hvg"), glyphs, []); print(len(glyphs), "glyphs")

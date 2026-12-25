#!/usr/bin/env python3
"""bake_font.py - rasterise a TTF into a PNG atlas + big-endian glyph table ('HFN1') for BitmapFont.

Runtime never touches a TTF rasteriser (nothing to port to Xenon, no FreeType dependency).
Table: 'HFN1' | u32 reserved | u16 lineHeight | u16 glyphCount | glyph[18 bytes]:
       u32 codepoint | u16 x y w h | i16 xoff yoff | u16 advance        (all big-endian)

Usage: python3 -I bake_font.py <font.ttf> <out_dir> [--size 48] [--range 32-255]
"""
import argparse
import os
import struct
import sys

from PIL import Image, ImageDraw, ImageFont


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("ttf")
    ap.add_argument("out_dir")
    ap.add_argument("--size", type=int, default=48)
    ap.add_argument("--range", default="32-255")
    a = ap.parse_args()
    if not os.path.exists(a.ttf):
        print("missing font", a.ttf, file=sys.stderr)
        return 2
    lo, hi = map(int, a.range.split("-"))
    font = ImageFont.truetype(a.ttf, a.size, layout_engine=ImageFont.Layout.BASIC)
    asc, desc = font.getmetrics()
    cells, aw, ah = [], 1024, 1024
    x = y = 0
    rowh = 0
    atlas = Image.new("RGBA", (aw, ah), (255, 255, 255, 0))
    d = ImageDraw.Draw(atlas)
    pad = 2
    for cp in range(lo, hi + 1):
        if 0x7F <= cp <= 0x9F:  # C1 controls have no glyphs
            continue
        ch = chr(cp)
        l, t, r, b = font.getbbox(ch)
        w, h = r - l, b - t
        adv = int(round(font.getlength(ch)))
        if x + w + pad > aw:
            x, y, rowh = 0, y + rowh + pad, 0
        if y + h + pad > ah:
            print("atlas full at", cp, file=sys.stderr)
            return 1
        if w and h:
            d.text((x - l, y - t), ch, font=font, fill=(255, 255, 255, 255))
        cells.append((cp, x, y, w, h, l, t, adv))
        x += w + pad
        rowh = max(rowh, h)
    os.makedirs(a.out_dir, exist_ok=True)
    atlas.crop((0, 0, aw, min(ah, y + rowh + pad))).save(os.path.join(a.out_dir, "font.png"))
    with open(os.path.join(a.out_dir, "font.bmf"), "wb") as f:
        f.write(struct.pack(">4sIHH", b"HFN1", 0, asc + desc, len(cells)))
        for cp, gx, gy, w, h, l, t, adv in cells:
            f.write(struct.pack(">IHHHHhhH", cp, gx, gy, w, h, l, t, adv))
    print("font: %d glyphs, line height %d -> %s" % (len(cells), asc + desc, a.out_dir))
    return 0


if __name__ == "__main__":
    sys.exit(main())

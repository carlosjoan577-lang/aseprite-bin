#!/usr/bin/env python3
"""fonte.py fonte.ttf saida.h : desenha ASCII e Latin-1 em dois tamanhos (tons de cinza)."""
import sys
from PIL import Image, ImageDraw, ImageFont
ttf, saida = sys.argv[1:]
o = ["/* Gerado por tools/fonte.py a partir da DejaVu Sans Mono. Não edite. */", "#include <stdint.h>", "typedef struct { int l, a; const uint8_t *d; } Fonte;"]
cs = [chr(c) for c in list(range(32, 127)) + list(range(160, 256))]
fs = []
for n, t in enumerate((18, 34)):
    f = ImageFont.truetype(ttf, t); l = round(f.getlength("M")); sobe, desce = f.getmetrics(); a = sobe + desce; d = bytearray()
    for c in cs:
        im = Image.new("L", (l, a)); ImageDraw.Draw(im).text((0, 0), c, 255, font=f); d += im.tobytes()
    o.append("static const uint8_t F%d[] = {%s};" % (n, ",".join(map(str, d)))); fs.append("{%d, %d, F%d}" % (l, a, n))
o.append("static const Fonte FONTES[] = {%s};" % ", ".join(fs))
open(saida, "w").write("\n".join(o) + "\n")

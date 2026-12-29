#!/usr/bin/env python3
"""Folha da interface (512x256) e mapa das nuvens (256x256, um bit por nuvem).

nossa(T): desenhada pelo projeto. java(pasta): peças do jogo do próprio jogador, só para o pacote pessoal.
Lugares da folha, iguais aos do Java onde dá: barra (0,0) 182x22, vaga escolhida (0,22) 24x22, botões (0,46) 200x20 x3,
letras (0,112) 16 por linha em células de 8x12, seta (128,112), chama (152,112), seta cheia (168,112), chama vazia (196,112), seta da mochila (216,112), ícones (256,0).
"""
import os, zlib
import numpy as np
from PIL import Image, ImageDraw, ImageFont
LETRAS = [chr(c) for c in list(range(32, 127)) + list(range(160, 256))]
TIL = ["", ".xx..x", "x..xx.", ""]
ACENTO = {"\u0300": ["", ".x...", "..x..", ""], "\u0301": ["", "...x.", "..x..", ""], "\u0302": ["", "..x..", ".x.x.", ""], "\u0303": ["", ".xx.x", "x.xx.", ""], "\u0308": ["", ".x.x.", "", ""], "\u030a": [".xx..", "x..x.", ".xx..", ""]}
def cola(o, i, xy): o.paste(i, xy)
def grade(letra):
    """Letra a letra: `letra(c)` devolve uma imagem 8x8 em tons de alfa ou None; acento que faltar é montado."""
    import unicodedata
    o = np.zeros((144, 128), np.uint8)
    for n, c in enumerate(LETRAS):
        g = np.zeros((12, 8), np.uint8); d = unicodedata.normalize("NFD", c); i = letra(c) if len(d) == 1 or not c.isupper() else None
        if i is not None: g[3:11] = i
        elif len(d) == 2 and letra(d[0]) is not None:
            b = letra(d[0]).copy()
            if d[0] == "i": b[:2] = 0
            g[3:11] = b
            if d[1] == "\u0327": g[10, 2] = g[11, 1] = 255
            for y, l in enumerate(ACENTO.get(d[1], [])):
                for x, v in enumerate(l):
                    if v == "x": g[y + (0 if d[0].isupper() else 1), x] = 255
        o[n // 16 * 12:n // 16 * 12 + 12, n % 16 * 8:n % 16 * 8 + 8] = g
    im = np.full((144, 128, 4), 255, np.uint8); im[..., 3] = np.where(o > 127, 255, 0); return Image.fromarray(im)
def java(p):
    """`p` é a pasta com gui/java/*.png e font/default.png."""
    a = lambda n: Image.open(os.path.join(p, n)).convert("RGBA"); o = Image.new("RGBA", (512, 256)); w = a("gui/java/widgets.png")
    cola(o, w.crop((0, 0, 256, 112)), (0, 0)); cola(o, a("gui/java/icons.png"), (256, 0)); f = a("gui/java/furnace.png")
    cola(o, a("gui/java/crafting_table.png").crop((90, 35, 112, 50)), (128, 112)); cola(o, f.crop((176, 0, 190, 14)), (152, 112)); cola(o, f.crop((176, 14, 200, 31)), (168, 112)); cola(o, f.crop((56, 36, 70, 50)), (196, 112))
    cola(o, a("gui/java/inventory.png").crop((134, 28, 151, 42)), (216, 112))
    l = np.asarray(a("font/default.png"))[..., 3]; mapa = {c: c.encode("cp437")[0] for c in LETRAS if c.encode("cp437", "ignore")}
    mapa.pop("\u00a0", None)
    def letra(c):
        if c in " \u00a0": return np.zeros((8, 8), np.uint8)
        k = mapa.get(c); return None if k is None else l[k // 16 * 8:k // 16 * 8 + 8, k % 16 * 8:k % 16 * 8 + 8]
    cola(o, grade(letra), (0, 112)); return o
def nossa(T, ttf="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"):
    o = Image.new("RGBA", (512, 256)); d = ImageDraw.Draw(o)
    d.rectangle((0, 0, 181, 21), fill=(20, 20, 20, 200))
    for i in range(9): x = 1 + i * 20; d.rectangle((x, 1, x + 19, 20), outline=(130, 130, 130, 220)); d.rectangle((x + 1, 2, x + 18, 19), fill=(60, 60, 60, 150))
    for k, c in enumerate((255, 200)): d.rectangle((k, 22 + k, 23 - k, 45 - k), outline=(c, c, c, 255))
    for k, (f, b) in enumerate((((45, 45, 45), (0, 0, 0)), ((110, 110, 110), (0, 0, 0)), ((120, 130, 190), (255, 255, 255)))):
        y = 46 + 20 * k; d.rectangle((0, y, 199, y + 19), fill=f + (255,), outline=b + (255,)); c = tuple(min(v + 50, 255) for v in f) + (255,); e = tuple(v * 6 // 10 for v in f) + (255,)
        if k: d.line((1, y + 1, 198, y + 1), fill=c); d.line((1, y + 1, 1, y + 17), fill=c); d.rectangle((1, y + 17, 198, y + 18), fill=e)
    def icone(n, x, y):
        i = Image.fromarray(np.clip(T[n], 0, 255).astype(np.uint8), "RGBA"); b = i.getbbox(); i = i.crop(b).resize((9, 9), Image.NEAREST); o.paste(i, (256 + x, y))
    for n, x, y in (("coracao_vazio", 16, 0), ("coracao", 52, 0), ("coracao_meio", 61, 0), ("armadura_vazia", 16, 9), ("armadura", 25, 9), ("armadura", 34, 9), ("bolha", 16, 18), ("fome_vazia", 16, 27), ("fome", 52, 27), ("fome_meia", 61, 27)): icone(n, x, y)
    m = Image.new("RGBA", (4, 9)); o.paste(m, (256 + 30, 9))
    for x in range(3, 12): o.putpixel((256 + x, 7), (255,) * 4); o.putpixel((256 + 7, x), (255,) * 4)
    for k, c in enumerate(((40, 60, 30), (128, 220, 60))): d.rectangle((256, 64 + 5 * k, 256 + 181, 68 + 5 * k), fill=c + (255,), outline=(0, 0, 0, 255))
    def seta(x, y, c): d.rectangle((x, y + 6, x + 14, y + 8), fill=c); d.polygon([(x + 14, y), (x + 21, y + 7), (x + 14, y + 14)], fill=c)
    seta(128, 112, (139, 139, 139, 255)); seta(168, 112, (255, 255, 255, 255)); d.rectangle((217, 118, 226, 120), fill=(139, 139, 139, 255)); d.polygon([(226, 114), (231, 119), (226, 124)], fill=(139, 139, 139, 255))
    for x, c in ((152, (255, 140, 20, 255)), (196, (139, 139, 139, 255))): d.polygon([(x + 1, 125), (x, 119), (x + 4, 121), (x + 7, 112), (x + 10, 121), (x + 13, 118), (x + 12, 125)], fill=c)
    f = ImageFont.truetype(ttf, 8)
    def letra(c):
        i = Image.new("L", (8, 8)); ImageDraw.Draw(i).text((0, 6), c, 255, font=f, anchor="ls"); a = np.asarray(i); return a if c in " \u00a0" or a.any() else None
    cola(o, grade(letra), (0, 112)); return o
def nuvens_nossas():
    r = np.random.RandomState(360).rand(256, 256)
    for _ in range(3): r = sum(np.roll(np.roll(r, i, 0), j, 1) for i in (-1, 0, 1) for j in (-1, 0, 1)) / 9
    return r > np.quantile(r, 0.7)
def nuvens_java(png): return np.asarray(Image.open(png).convert("RGBA"))[..., 3] > 127
def junta(atlas, gui, nuvens):
    """Atlas ARGB, folha ARGB e um bit por nuvem, nesta ordem."""
    assert gui.size == (512, 256) and nuvens.shape == (256, 256); g = np.asarray(gui).astype(">u4")
    return atlas + ((g[..., 3] << 24) | (g[..., 0] << 16) | (g[..., 1] << 8) | g[..., 2]).astype(">u4").tobytes() + np.packbits(nuvens).tobytes()

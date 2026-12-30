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
    for n, x, y in (("coracao_vazio", 16, 0), ("coracao", 52, 0), ("coracao_meio", 61, 0), ("armadura_vazia", 16, 9), ("armadura", 25, 9), ("armadura", 34, 9), ("bolha", 16, 18), ("fome_vazia", 16, 27), ("fome", 52, 27), ("fome_meia", 61, 27), ("coracao", 88, 0), ("coracao_meio", 97, 0), ("coracao", 160, 0), ("coracao_meio", 169, 0)): icone(n, x, y)
    d.rectangle((24, 23, 45, 44), fill=(20, 20, 20, 200)); d.rectangle((25, 24, 44, 43), outline=(130, 130, 130, 220))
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
def argb(i): assert i.size == (512, 256); g = np.asarray(i).astype(">u4"); return ((g[..., 3] << 24) | (g[..., 0] << 16) | (g[..., 1] << 8) | g[..., 2]).astype(">u4").tobytes()
def junta(atlas, gui, peles, nuvens):
    """Atlas, interface, peles e um bit por nuvem, nesta ordem."""
    assert nuvens.shape == (256, 256); return atlas + argb(gui) + argb(peles) + np.packbits(nuvens).tobytes()
# --- terceira folha (512x256): botes, baú do bote e escudo em casas de 128x64
CASCOS = dict(oak="A8834E", spruce="73552F", birch="C2B077", jungle="A3744F", acacia="AA5A31", dark_oak="422912", mangrove="763631", cherry="E3B1AB", pale_oak="E3D9D2", bamboo="C2AE4F")
BOTE = [((0, 0), (28, 16, 3)), ((0, 19), (18, 6, 2)), ((0, 27), (16, 6, 2)), ((0, 35), (28, 6, 2)), ((0, 43), (28, 6, 2)), ((62, 0), (2, 2, 18)), ((70, 8), (1, 6, 7)), ((62, 20), (2, 2, 18)), ((70, 28), (1, 6, 7))]
BALSA = [((0, 0), (28, 20, 4)), ((0, 24), (2, 2, 18)), ((8, 32), (1, 6, 7)), ((40, 24), (2, 2, 18)), ((48, 32), (1, 6, 7))]
def coisas(site=None):
    """Folha com os nossos desenhos, ou com os de SITE/textures/entity quando ela existe."""
    f = np.zeros((256, 512, 4), int); casa = lambda n: f[n // 4 * 64:n // 4 * 64 + 64, n % 4 * 128:n % 4 * 128 + 128]; ce = lambda h: tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))
    def le(n): p = os.path.join(site or "", "textures/entity", n + ".png"); return np.asarray(Image.open(p).convert("RGBA")).astype(int) if site and os.path.isfile(p) else None
    for n, (m, c) in enumerate(CASCOS.items()):
        t = le("boat/" + m)
        if t is not None: casa(n)[:] = t[:64, :128]; continue
        for i, (uv, tam) in enumerate(BALSA if m == "bamboo" else BOTE): dobra(casa(n), uv, tam, ce(c), "%s%d" % (m, i), 10)
    t = le("chest_boat/oak"); b = casa(10)
    if t is not None: b[:] = t[59:123, :128]
    else: dobra(b, (0, 0), (12, 4, 12), ce("A07830"), "tampa", 8); dobra(b, (0, 17), (12, 8, 12), ce("946C28"), "caixa", 8); dobra(b, (0, 0), (2, 4, 1), (190, 190, 190), "trinco", 4)
    t = le("shield/shield_base_nopattern"); b = casa(11)
    if t is not None: b[:64, :64] = t[:64, :64]
    else: dobra(b, (0, 0), (12, 22, 1), ce("6B5130"), "escudo", 8); b[1:23, 1:13, :3][[0, -1]] = b[1:23, 1:13, :3][:, [0, -1]] = 170; dobra(b, (26, 0), (2, 6, 6), ce("5A4326"), "alca", 6)
    return Image.fromarray(f.astype(np.uint8))
# --- segunda folha (512x256): título em cima (512x96) e peles de 64x32, 8 por linha, a partir de y = 96
PELES = ["char", "sheep_fur", "sheep", "cow", "pig", "chicken", "zombie", "skeleton", "creeper", "spider", "spider_eyes"] + ["%s_%d" % (m, k) for m in ("cloth", "chain", "iron", "gold", "diamond") for k in (1, 2)] + ["pele1", "pele2", "pele3", "netherite_1", "netherite_2", "copper_1", "copper_2", "arrows"]
GENTE = [((0, 0), (8, 8, 8)), ((16, 16), (8, 12, 4)), ((40, 16), (4, 12, 4)), ((0, 16), (4, 12, 4))]
def dobra(a, uv, tam, cor, nome, forca=18):
    """Pinta as seis faces de uma caixa com a cor e um ruído leve."""
    import zlib
    (u, v), (x, y, z) = uv, tam; r = np.random.RandomState(zlib.crc32(nome.encode()) & 0x7FFFFFFF)
    for (a0, b0, l, h) in ((u + z, v, 2 * x, z), (u, v + z, 2 * (x + z), y)):
        n = r.randint(-forca, forca + 1, (h, l, 1)); a[b0:b0 + h, a0:a0 + l] = np.concatenate([np.clip(np.array(cor) + n, 0, 255), np.full((h, l, 1), 255)], 2)
def rosto(a, x, y, d, pal):
    for j, l in enumerate(d):
        for i, c in enumerate(l):
            if c in pal: a[y + j, x + i] = [*pal[c], 255]
def pele_nossa(n):
    a = np.zeros((32, 64, 4), int); W, K = (255, 255, 255), (20, 20, 24)
    if n in ("char", "zombie", "pele1", "pele2", "pele3"):
        pl, cb, cm, ca, bt, ol = dict(char=((198, 150, 116), (70, 44, 24), (40, 150, 150), (60, 60, 140), (80, 80, 84), (70, 60, 150)), zombie=((92, 138, 74), (72, 112, 58), (46, 120, 120), (58, 54, 120), (70, 70, 74), K), pele1=((222, 178, 148), (170, 92, 40), (96, 140, 70), (92, 74, 54), (56, 48, 44), (50, 110, 60)), pele2=((120, 84, 62), (28, 22, 20), (196, 60, 52), (52, 58, 74), (230, 230, 230), (40, 26, 20)), pele3=((206, 160, 130), (36, 38, 46), (44, 46, 58), (28, 30, 38), (120, 30, 34), (60, 120, 190)))[n]
        for ((u, v), t), c in zip(GENTE, (pl, cm, pl, ca)): dobra(a, (u, v), t, c, n + str(u), 9)
        a[0:8, 8:16, :3] = np.clip(np.array(cb) + np.random.RandomState(3).randint(-8, 9, (8, 8, 1)), 0, 255); a[8:10, 0:32, :3] = cb; a[10:13, 16:32, :3] = cb; a[20:24, 40:56, :3] = np.clip(np.array(cm) - 8, 0, 255); a[16:20, 44:48, :3] = cm; a[29:32, 0:16, :3] = bt
        rosto(a, 8, 8, ["", "", "", "", ".wo..ow.", "...nn...", "..mmmm.."], dict(w=W if n != "zombie" else K, o=ol, n=tuple(v * 8 // 10 for v in pl), m=tuple(v * 6 // 10 for v in pl)))
    elif n == "skeleton":
        for (uv, t) in (GENTE[0], GENTE[1], ((40, 16), (2, 12, 2)), ((0, 16), (2, 12, 2))): dobra(a, uv, t, (190, 190, 186), n + str(uv), 14)
        a[22:30:2, 16:40, :3] = (96, 96, 96); rosto(a, 8, 8, ["", "", "", "", ".kk..kk.", "...kk...", ".kkkkkk."], dict(k=(50, 50, 50)))
    elif n == "creeper":
        for uv, t in (GENTE[0], GENTE[1], ((0, 16), (4, 6, 4))): dobra(a, uv, t, (92, 178, 84), n + str(uv), 36)
        rosto(a, 8, 8, ["", "", ".kk..kk.", ".kk..kk.", "...kk...", "..kkkk..", "..kkkk..", "..k..k.."], dict(k=(16, 26, 16)))
    elif n in ("sheep", "sheep_fur"):
        fur = n == "sheep_fur"; c = (232, 232, 232) if fur else (206, 176, 156)
        dobra(a, (0, 0), (6, 6, 6) if fur else (6, 6, 8), (236, 236, 236) if fur else (214, 186, 168), n, 8); dobra(a, (28, 8), (8, 16, 6), c, n + "c", 10); dobra(a, (0, 16), (4, 6 if fur else 12, 4), c, n + "p", 8)
        if not fur: rosto(a, 8, 8, ["", "wk..kw", "", "..pp..", "..pp.."], dict(w=W, k=K, p=(236, 170, 170)))
        else: a[6:12, 6:12] = 0
    elif n == "cow":
        for uv, t in (((0, 0), (8, 8, 6)), ((18, 4), (12, 18, 10)), ((0, 16), (4, 12, 4))): dobra(a, uv, t, (84, 58, 42), n + str(uv), 10)
        r = np.random.RandomState(8)
        for _ in range(26): x, y = r.randint(19, 60), r.randint(6, 30); q = a[y:y + 3, x:x + 4]; q[q[..., 3] > 0] = (222, 222, 218, 255)
        dobra(a, (52, 0), (4, 6, 1), (232, 164, 164), "ubere", 6); dobra(a, (22, 0), (1, 3, 1), (200, 200, 190), "chifre", 6); rosto(a, 6, 6, ["...ww...", "...ww...", "wk.ww.kw", "...ww...", "..pppp..", "..kppk..", "..pppp.."], dict(w=(230, 230, 226), k=K, p=(220, 170, 160)))
    elif n == "pig":
        for uv, t in (((0, 0), (8, 8, 8)), ((28, 8), (10, 16, 8)), ((0, 16), (4, 6, 4)), ((16, 16), (4, 3, 1))): dobra(a, uv, t, (236, 156, 152), n + str(uv), 9)
        rosto(a, 8, 8, ["", "", "", "wk....kw"], dict(w=W, k=K)); rosto(a, 17, 17, ["", "k..k"], dict(k=(150, 70, 74)))
    elif n == "chicken":
        for uv, t, c in (((0, 0), (4, 6, 3), (238, 238, 238)), ((0, 9), (6, 8, 6), (232, 232, 232)), ((24, 13), (1, 4, 6), (222, 222, 222)), ((26, 0), (3, 5, 3), (222, 170, 60)), ((14, 0), (4, 2, 2), (232, 160, 40)), ((14, 4), (2, 2, 2), (208, 40, 40))): dobra(a, uv, t, c, n + str(uv), 7)
        a[3:8, 26:29, 3] = 0; a[3:8, 32:35, 3] = 0; rosto(a, 3, 3, ["", "k..k"], dict(k=K))
    elif n == "spider":
        for uv, t in (((32, 4), (8, 8, 8)), ((0, 0), (6, 6, 6)), ((0, 12), (10, 8, 12)), ((18, 0), (16, 2, 2))): dobra(a, uv, t, (62, 52, 46), n + str(uv), 14)
        rosto(a, 40, 12, ["", "", ".r....r.", "..r..r..", ".rr..rr."], dict(r=(200, 24, 24)))
    elif n == "arrows":
        a[2, 0:14] = (138, 106, 60, 255); a[1:4, 13:16] = (170, 170, 170, 255); a[0:5, 0:4] = (236, 236, 236, 255); a[5:10, 0:5] = (236, 236, 236, 255); a[7, 0:5] = a[5:10, 2] = (138, 106, 60, 255)
    elif n == "spider_eyes": rosto(a, 40, 12, ["", "", ".r....r.", "..r..r..", ".rr..rr."], dict(r=(255, 40, 40)))
    else:
        m, k = n.rsplit("_", 1); c = dict(cloth=(200, 200, 200), chain=(130, 130, 134), iron=(210, 210, 210), gold=(236, 204, 70), diamond=(84, 216, 208), netherite=(74, 66, 70), copper=(206, 116, 82))[m]
        for uv, t in GENTE: dobra(a, uv, t, c, n + str(uv), 14)
        if k == "1": a[11:16, 8:16] = 0; a[16:26, 0:16] = 0; a[28:32, 40:56] = 0
        else: a[0:16] = 0; a[20:28, 16:40] = 0; a[16:32, 40:56] = 0
        if m == "chain": a[::2, ::2, 3] = 0; a[1::2, 1::2, 3] = 0
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), "RGBA")
def letreiro(o, texto, xy, tam, cor, ttf="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", grossa=1):
    """Letras em blocos: desenha pequeno, amplia sem suavizar e dá profundidade."""
    f = ImageFont.truetype(ttf, 12); l, a = f.getbbox(texto)[2:]; m = Image.new("L", (l + 1, a + 1)); ImageDraw.Draw(m).text((0, 0), texto, 255, font=f); m = m.point(lambda v: 255 * (v > 110)); m = m.crop(m.getbbox()).resize((tam[0], tam[1]), Image.NEAREST); x, y = xy
    for d, c in [(k, (24, 24, 26)) for k in range(grossa * 3, 0, -1)] + [(0, cor)]: o.paste(Image.new("RGBA", tam, (*c, 255)), (x, y + d), m)
def segunda(pele, titulo):
    o = Image.new("RGBA", (512, 256)); titulo(o)
    for i, n in enumerate(PELES): o.paste(pele(n), (i % 8 * 64, 96 + i // 8 * 32))
    return o
def titulo_nosso(o): letreiro(o, "ULTRA 360", (30, 6), (452, 62), (206, 206, 210), grossa=3); letreiro(o, "MINERAR E CONSTRUIR", (126, 78), (260, 12), (170, 170, 176))
def segunda_nossa(): return segunda(pele_nossa, titulo_nosso)
def segunda_java(p):
    """`p` é a pasta com mob/*.png e armor/*.png. O título vem de java_xui/logo.png quando existe."""
    def pele(n):
        for f in ("mob/%s.png" % n, "../armor/%s.png" % n, "item/%s.png" % n):
            f = os.path.join(p, f)
            if os.path.isfile(f):
                i = Image.open(f).convert("RGBA")
                if n == "arrows" and i.size == (32, 32) or i.size[0] == 64 and i.size[1] >= 32: return i.crop((0, 0, 64, 32))
        return pele_nossa(n)
    f = os.path.join(p, "../TitleUpdate/res/gui/java_xui/logo.png")
    def titulo(o):
        i = Image.open(f).convert("RGBA"); l, a = i.size; i = i.resize((512, round(a * 512 / l)), Image.LANCZOS); o.paste(i, (0, 0)); y = i.size[1]
        o.paste((0, 0, 0, 255), (120, 73, 392, y)); letreiro(o, "XBOX 360 EDITION", (130, 77), (252, 14), (214, 214, 214))
    return segunda(pele, titulo if os.path.isfile(f) else titulo_nosso)

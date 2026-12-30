#!/usr/bin/env python3
"""pacote_menus.py PASTA_DOS_MENUS SAIDA.bin [previa.png]: junta a arte dos menus num arquivo que fica ao lado do XEX.

PASTA_DOS_MENUS tem o conteúdo do ZIP enviado:
  menus/menu principal/{button,button_highlighted}.png e o logotipo minecraft*.png
  menus/skins/Painel*.png, select_highlighted.png
  intro*/NOME.png: telas de abertura de fundo branco, na ordem de INTRO. Para trocar ou pôr outra, mude a lista e rode de novo.
Arquivo: "U3N1", crc, largura e altura da folha do menu, largura e altura da folha da abertura, número de telas,
8 retângulos (x, y, l, a) e os pontos ARGB das duas folhas; tudo em 32 bits big-endian. Nada disto entra no repositório nem no XEX."""
import glob, os, struct, sys, zlib
from PIL import Image, ImageChops
INTRO = ["Microsoft", "eula", "mojang", "xbox"]
FOLHA = (1120, 816)            # menu.rs: FOLHA_MENU
CAIXA = (54, 32, 1617, 897)    # o painel dentro da imagem dele
JANELA = (1087, 153, 1575, 836)  # onde fica o boneco: transparente

def um(padrao):
    v = sorted(glob.glob(padrao))
    if not v: sys.exit("falta " + padrao)
    return v[0]
def reduz(a, medida):
    """Reduz sem deixar a cor dos pontos transparentes sujar a borda."""
    p = Image.new("RGBA", a.size); p.paste(a, (0, 0)); r, g, b, t = p.split()
    m = Image.merge("RGB", (r, g, b)); f = lambda c: ImageChops.multiply(c, t).resize(medida, Image.LANCZOS)
    t2 = t.resize(medida, Image.LANCZOS); s = Image.merge("RGBA", [f(c) for c in m.split()] + [t2]); px = s.load()
    for y in range(medida[1]):
        for x in range(medida[0]):
            c = px[x, y]
            px[x, y] = tuple(min(255, c[i] * 255 // c[3]) for i in range(3)) + (c[3],) if c[3] else (0, 0, 0, 0)
    return s
def painel(a):
    a = a.copy(); t = a.getchannel("A").point(lambda v: 255 if v > 250 else v); a.putalpha(t); a.paste((0, 0, 0, 0), JANELA)
    b = a.copy(); esq, dir_ = a.crop((57, 32, 519, 146)), a.crop((520, 32, 954, 118)); lisa = a.crop((1000, 117, 1001, 146)).resize((900, 29))
    b.paste((0, 0, 0, 0), (54, 32, 1000, 117)); b.paste(lisa, (57, 117)); b.paste(dir_, (57, 32)); b.paste(esq, (491, 32))
    b.paste((10, 10, 10, 255), (57, 112, 65, 146)); b.paste((250, 250, 250, 255), (65, 124, 74, 146))
    return a.crop(CAIXA), b.crop((CAIXA[0], CAIXA[1], CAIXA[2], CAIXA[1] + 114))
def main():
    d, saida = sys.argv[1], sys.argv[2]; abre = lambda p: Image.open(um(os.path.join(d, p))).convert("RGBA")
    f = Image.new("RGBA", FOLHA); a, b = painel(abre("menus/skins/Painel*.png"))
    f.paste(reduz(a, (1120, 620)), (0, 0)); f.paste(reduz(b, (1120, 82)), (0, 620))
    logo = abre("menus/menu principal/minecraft*.png"); f.paste(reduz(logo, (600, 113)), (0, 702))
    for n, y in (("button", 702), ("button_highlighted", 723)): f.paste(abre("menus/menu principal/%s.png" % n), (604, y))
    f.paste(abre("menus/skins/select_highlighted.png"), (604, 744))
    telas = []
    for n in INTRO:
        t = Image.open(um(os.path.join(d, "intro*", n + ".png"))).convert("RGB"); k = 1280 / t.width
        c = ImageChops.difference(t, Image.new("RGB", t.size, (255, 255, 255))).convert("L").point(lambda v: 255 if v > 12 else 0).getbbox()
        t = t.crop(c); telas.append(t.resize((min(1024, round(t.width * k)), round(t.height * k)), Image.LANCZOS))
    l = max([32] + [t.width for t in telas]); alt = sum(t.height + 2 for t in telas) or 32; g = Image.new("RGBA", (l, alt), (255, 255, 255, 255)); y = 0; r = []
    for t in telas: g.paste(t, (0, y)); r += [0, y, t.width, t.height]; y += t.height + 2
    if len(telas) > 8 or alt > 2048: sys.exit("telas de abertura demais")
    argb = lambda i: b"".join(bytes(p) for p in zip(*[i.getchannel(c).tobytes() for c in "ARGB"]))
    v = struct.pack(">5I32I", *f.size, *g.size, len(telas), *(r + [0] * (32 - len(r)))) + argb(f) + argb(g)
    open(saida, "wb").write(b"U3N1" + struct.pack(">I", zlib.crc32(v)) + v)
    if len(sys.argv) > 3:
        m = Image.new("RGB", (max(f.width, l), f.height + alt), (150, 60, 150)); m.paste(f, (0, 0), f); m.paste(g, (0, f.height)); m.save(sys.argv[3])
    print(saida, len(v) + 8, "bytes,", len(telas), "telas de abertura")
main()

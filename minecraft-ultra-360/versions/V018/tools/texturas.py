#!/usr/bin/env python3
"""Desenha todas as texturas de blocos e itens do jogo por código, do zero. Nenhuma imagem de terceiros entra aqui.

  texturas.py saida.bin saida.rs [previa.png]

saida.bin: 512x512 ARGB big-endian. saida.rs: número de cada textura. Sempre dá o mesmo resultado.
"""
import os, sys, zlib
import numpy as np
from PIL import Image
T = {}
def rng(n): return np.random.RandomState(zlib.crc32(n.encode()) & 0x7FFFFFFF)
def cor(h): return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], float)
def vazio(): return np.zeros((16, 16, 4))
def liso(h, a=255): t = np.zeros((16, 16, 4)); t[..., :3] = cor(h); t[..., 3] = a; return t
def suave(r, k=1):
    """Ruído de 0 a 1 que emenda nas bordas; k maior, manchas maiores."""
    n = r.rand(16, 16)
    for _ in range(k): n = (n + np.roll(n, 1, 0) + np.roll(n, 1, 1) + np.roll(np.roll(n, 1, 0), 1, 1)) / 4
    n -= n.min(); return n / max(n.max(), 1e-9)
def tons(nome, paleta, k=0, passos=None):
    """Ruído em poucos tons, como arte de 16x16."""
    r = rng(nome); n = (suave(r, k) + 0.35 * r.rand(16, 16)) if k else r.rand(16, 16); o = np.argsort(np.argsort(n.ravel())).reshape(16, 16) / 256
    t = liso("000000"); p = [cor(c) for c in paleta]; q = passos or [1 / len(p)] * len(p); s = 0
    for c, f in zip(p, q): t[(o >= s) & (o < s + f + 1e-9), :3] = c; s += f
    return t
def poe(n, t): assert n not in T, n; T[n] = np.clip(np.round(t), 0, 255); return T[n]
def claro(t, k): u = t.copy(); u[..., :3] = np.clip(u[..., :3] * k, 0, 255); return u
def pinta(t, pts, h, a=255):
    for x, y in pts: t[y % 16, x % 16] = [*cor(h), a]
def mapa(linhas, pal):
    t = vazio()
    for y, l in enumerate(linhas):
        for x, c in enumerate(l):
            if c in pal: t[y, x] = [*cor(pal[c]), 255]
    return t
def sobre(a, b): t = a.copy(); m = b[..., 3:] / 255; t[..., :3] = a[..., :3] * (1 - m) + b[..., :3] * m; t[..., 3] = np.maximum(a[..., 3], b[..., 3]); return t

# --- terra e pedra
PEDRA = ["6F6F6F", "787878", "7F7F7F", "888888"]
pedra = poe("pedra", tons("pedra", PEDRA, 2, [.18, .3, .34, .18])); 
poe("granito", tons("granito", ["7D5445", "93624F", "A8715D", "B98974"], 1)); poe("diorito", tons("diorito", ["8E8E91", "B4B4B6", "CFCFD2", "E6E6E8"], 1)); poe("andesito", tons("andesito", ["6B6D6B", "7C7E7C", "8A8C8A", "9A9C99"], 1))
TERRA = ["5B4029", "70503A", "86603F", "966C4A"]
terra = poe("terra", tons("terra", TERRA, 1, [.15, .3, .37, .18]))
poe("grama_cima", tons("grama", ["8C8C8C", "A2A2A2", "B5B5B5", "C8C8C8"], 1)) # em cinza: a cor vem do bioma
g = T["grama_cima"]; lado = terra.copy(); faixa = vazio(); r = rng("franja"); alt = [2 + int(v) for v in r.choice([0, 1, 1, 2, 3], 16)]
for x in range(16): faixa[:alt[x], x] = g[:alt[x], x]
poe("grama_lado", lado); poe("grama_franja", faixa)
neve = poe("neve", tons("neve", ["E4EDF2", "EFF5F8", "F8FBFC", "FFFFFF"], 1)); f = terra.copy()
for x in range(16): f[:alt[x] + 1, x] = neve[:alt[x] + 1, x]
poe("grama_neve", f)
def pedras(nome, pal, junta, seed=3):
    """Pedras arredondadas: células de Voronoi que emendam nas bordas."""
    r = rng(nome + str(seed)); n = 11; c = r.rand(n, 2) * 16; k = r.randint(1, len(pal), n); t = liso(junta)
    for y in range(16):
        for x in range(16):
            d = np.abs(c - [x + .5, y + .5]); d = np.minimum(d, 16 - d); e = np.sqrt((d ** 2).sum(1)); o = np.argsort(e)
            if e[o[1]] - e[o[0]] > 1.0: dy = (y + .5 - c[o[0]][1] + 8) % 16 - 8; t[y, x, :3] = np.clip(cor(pal[k[o[0]]]) - dy * 5 + r.randint(-6, 7), 0, 255)
    return t
pdr = poe("pedregulho", pedras("pedregulho", ["6A6A6A", "7C7C7C", "8C8C8C", "9C9C9C"], "4E4E4E"))
m = pdr.copy(); n = suave(rng("musgo"), 3)
for y in range(16):
    for x in range(16):
        if n[y, x] > .52: m[y, x, :3] = cor(["4F6B34", "5D7D3D", "6B8F48"][int(n[y, x] * 77) % 3])
poe("pedregulho_musgo", m)
poe("rocha_matriz", tons("rocha_matriz", ["2B2B2B", "4A4A4A", "707070", "9A9A9A"], 1))
poe("areia", tons("areia", ["D0C08F", "DACB9B", "E2D5A6", "EADFB4"], 0, [.12, .33, .4, .15])); poe("areia_vermelha", tons("areia_vermelha", ["A5531D", "B45F24", "BF692B", "C97638"], 0, [.12, .33, .4, .15]))
poe("cascalho", tons("cascalho", ["5E5855", "7A7471", "8F8986", "A79F9A"], 1)); poe("argila", tons("argila", ["959BA8", "9EA4B1", "A6ACB8"], 2)); poe("obsidiana", tons("obsidiana", ["0D0916", "161024", "241A38", "3B2A5A"], 2, [.4, .3, .2, .1]))
def minerio(nome, h, base="pedra"):
    t = T[base].copy(); r = rng("min" + nome); d, c, l = (cor(h) * .62, cor(h), np.clip(cor(h) * 1.35 + 25, 0, 255))
    for bx, by in [(2, 3), (9, 2), (12, 8), (5, 9), (10, 13), (2, 13)]:
        bx += r.randint(-1, 2); by += r.randint(-1, 2)
        for i, j, k in [(0, 0, l), (1, 0, c), (0, 1, c), (1, 1, d), (2, 0, d), (-1, 1, d)]:
            if r.rand() < .85 or k is l: t[(by + j) % 16, (bx + i) % 16, :3] = k
    poe("minerio_" + nome, t)
for n, h in dict(carvao="343434", ferro="D8AF93", ouro="FCEE4B", diamante="5DECF5", redstone="E8120C", lapis="2450B8", esmeralda="17DD62").items(): minerio(n, h)
def metal(nome, h):
    b = cor(h); t = liso(h); r = rng(nome)
    for y in range(16): t[y, :, :3] = b * (1.06 - .012 * y) + (6 if y % 4 == 0 else 0)
    t[..., :3] += r.randint(-3, 4, (16, 16, 1)); t[0, :, :3] = t[:, 0, :3] = np.clip(b * 1.22 + 14, 0, 255); t[15, :, :3] = t[:, 15, :3] = b * .68; poe("bloco_" + nome, t)
for n, h in dict(ferro="D8D8D8", ouro="F7D93A", diamante="63E0DA", esmeralda="2FC45F", lapis="2A4FA8", carvao="1D1D1D", redstone="B01508").items(): metal(n, h)
# --- madeira
MAD = dict(carvalho=("A4824E", "6B5130", "8E7348"), abeto=("73553A", "3A2817", "5E442C"), betula=("C5B37B", "D8D5CC", "BCA96F"), selva=("A1734F", "574419", "8C6442"), acacia=("A85A32", "686158", "8F4B29"), escuro=("432B14", "3C2D17", "362211"))
for n, (tab, casca, _) in MAD.items():
    r = rng("tab" + n); b = cor(tab); t = liso(tab); emenda = [3, 11, 6, 14]
    for y in range(16):
        f = y // 4; v = [1.04, .97, 1.0, 1.06][f]
        for x in range(16): t[y, x, :3] = b * v * (1 + .07 * np.sin(x * .9 + f * 2.1 + r.rand() * 1.2) * (1 if y % 4 in (1, 2) else .5))
        if y % 4 == 3: t[y, :, :3] = b * .68
        else: t[y, emenda[f], :3] = b * .72
    poe("tabuas_" + n, t)
    r = rng("casca" + n); b = cor(casca); t = liso(casca); fa = r.uniform(.75, 1.2, 16)
    for x in range(16):
        for y in range(16): t[y, x, :3] = b * fa[x] * (1 + .12 * np.sin(y * .8 + x * 1.7)) * r.uniform(.94, 1.06)
    if n == "betula":
        for _ in range(9): x, y, l = r.randint(0, 16), r.randint(0, 16), r.randint(2, 6); pinta(t, [(x + i, y) for i in range(l)], "2E2B28")
    poe("tronco_" + n, t)
    t = liso(tab); b = cor(tab)
    for y in range(16):
        for x in range(16): d = max(abs(x - 7.5), abs(y - 7.5)); t[y, x, :3] = cor(casca) if d > 7 else b * (.8 if int(d) % 2 else 1.05)
    poe("tronco_topo_" + n, t)
    r = rng("folha" + n); t = tons("folha" + n, ["6E6E6E", "8A8A8A", "A5A5A5", "BFBFBF"], 1); t[suave(r, 0) > .82, 3] = 0; poe("folhas_" + n, t)
# --- construção
def tijolos(nome, pal, junta, h=4, w=8):
    r = rng(nome); t = liso(junta)
    for y in range(16):
        for x in range(16):
            l = y // h; xx = (x + (w // 2 if l % 2 else 0)) % 16
            if y % h != h - 1 and xx % w != w - 1: t[y, x, :3] = np.clip(cor(pal[(l * 5 + xx // w * 3) % len(pal)]) * (1.08 if y % h == 0 else .95 if y % h == h - 2 else 1) + r.randint(-5, 6), 0, 255)
    return poe(nome, t)
tijolos("tijolos", ["96503E", "A3594A", "8C4838"], "A9A29A"); tp = tijolos("tijolos_pedra", ["7C7C7C", "868686", "757575"], "5A5A5A", 8, 16)
m = tp.copy(); n = suave(rng("musgo2"), 3); m[n > .6, :3] = cor("5D7D3D"); poe("tijolos_pedra_musgo", m)
m = tp.copy(); pinta(m, [(3, 0), (4, 1), (4, 2), (5, 3), (6, 4), (6, 5), (5, 6), (11, 9), (12, 10), (11, 11), (10, 12), (10, 13), (12, 4), (13, 3)], "464646"); poe("tijolos_pedra_rachados", m)
t = tons("laje", ["8F8F8F", "9A9A9A", "A5A5A5"], 1); poe("laje_topo", t); l = t.copy(); l[7, :, :3] = l[15, :, :3] = cor("6B6B6B"); l[0, :, :3] = l[8, :, :3] = cor("B9B9B9"); poe("laje_lado", l)
a = T["areia"]; t = a.copy(); t[[0, 3, 4, 10, 15], :, :3] *= .86; t[[1, 11], :, :3] *= 1.05; poe("arenito", t); poe("arenito_topo", claro(tons("arenito_topo", ["D8CA9C", "DFD2A6", "E5DAB1"], 1), 1)); poe("arenito_base", claro(tons("arenito_base", ["C4B585", "D0C08F", "DACB9B"], 1), 1))
t = vazio(); t[0, :] = t[15, :] = t[:, 0] = t[:, 15] = [214, 234, 238, 255]; pinta(t, [(3, 4), (4, 3), (5, 2), (4, 5), (5, 4), (6, 3), (10, 12), (11, 11), (12, 10)], "E8F6F8"); poe("vidro", t)
t = tons("gelo", ["7CA8F0", "8AB4F5", "9BC0FA"], 2); t[..., 3] = 190; poe("gelo", t); poe("gelo_compacto", tons("gelo2", ["8FB2EE", "9CBCF2", "ABC8F6"], 2))
t = T["tabuas_carvalho"].copy(); r = rng("livros")
for y0 in (1, 9):
    t[y0:y0 + 6, 1:15, :3] = cor("2E2113"); x = 1
    while x < 15:
        l = min(r.randint(1, 3), 15 - x); c = cor(["8E2F2A", "2F5A8E", "3C7A3A", "B08A2E", "6A3C86", "A8A08C"][r.randint(6)]); h = r.randint(0, 2); t[y0 + h:y0 + 6, x:x + l, :3] = c; t[y0 + h + 1, x:x + l, :3] = c * 1.3; x += l
poe("estante", t)
tb = T["tabuas_carvalho"]; t = claro(tb, .95); t[0, :, :3] = t[:, 0, :3] = t[15, :, :3] = t[:, 15, :3] = cor("4A3520"); t[5, 1:15, :3] = t[10, 1:15, :3] = t[1:15, 5, :3] = t[1:15, 10, :3] = cor("6E5232"); poe("bancada_topo", t)
t = tb.copy(); t[0:2, :, :3] = cor("4A3520"); pinta(t, [(3, 5), (3, 6), (3, 7), (3, 8), (3, 9), (4, 9), (5, 9), (5, 5), (5, 6)], "3A2A18"); pinta(t, [(4, 5), (4, 6), (4, 7), (10, 5), (11, 5), (12, 5)], "B4B4B4"); pinta(t, [(11, 6), (11, 7), (11, 8), (11, 9)], "5A4022"); poe("bancada_lado", t)
t = pdr.copy(); t[:, [0, 15], :3] *= .8; t[[0, 15], :, :3] *= .8; poe("fornalha_lado", t); poe("fornalha_topo", claro(tp, 1.02))
for n, fogo in (("fornalha_frente", 0), ("fornalha_acesa", 1)):
    f = t.copy(); f[8:14, 4:12, :3] = cor("1C1C1C"); f[7, 5:11, :3] = cor("2B2B2B"); f[3:5, 4:12, :3] = cor("3A3A3A")
    if fogo: pinta(f, [(x, y) for x, y in [(5, 13), (6, 13), (7, 13), (8, 13), (9, 13), (10, 13), (5, 12), (7, 12), (8, 12), (10, 12), (7, 11), (9, 11)]], "F28A1C"); pinta(f, [(6, 13), (8, 13), (9, 12), (7, 13), (8, 11)], "FFE36B")
    poe(n, f)
def bau(frente):
    t = tb.copy(); t[..., :3] *= .92; t[0, :, :3] = t[15, :, :3] = t[:, 0, :3] = t[:, 15, :3] = cor("4A3520")
    if frente is not None: t[6, 1:15, :3] = cor("3A2915")
    if frente: t[5:9, 7:9, :3] = cor("C9C9C9"); t[8, 7:9, :3] = cor("8A8A8A")
    return t
poe("bau_topo", bau(None)); poe("bau_lado", bau(0)); poe("bau_frente", bau(0)); poe("bau_base", bau(None)); t = liso("9A9A9A"); t[5, :, :3] = cor("D8D8D8"); t[8, :, :3] = cor("6A6A6A"); poe("bau_trava", t)
def bau_java(c):
    """As cinco figuras do baú tiradas da pele 64x64 do modelo: tampa de 5 pontos por cima de um caixote de 10."""
    def folha(x, y, l, a, em=(1, 1), t=None): t = vazio() if t is None else t; t[em[1]:em[1] + a, em[0]:em[0] + l] = c[y:y + a, x:x + l]; return t
    def lado(x): t = folha(x, 34, 14, 9, (1, 7)); return folha(x, 14, 14, 5, (1, 2), t)
    tr = vazio(); tr[...] = c[2, 1]; tr[5:9, 7:9] = c[1:5, 1:3]; tr[5:9, 0] = c[1:5, 0]; tr[5:9, 15] = c[1:5, 3]; tr[[0, 15], 7:9] = c[0, 1:3]
    return dict(bau_topo=folha(14, 0, 14, 14), bau_base=folha(28, 19, 14, 14), bau_lado=lado(0), bau_frente=lado(14), bau_trava=tr)
t = tons("tnt", ["B8301F", "C93A27", "D94A35"], 0); t[:, ::4, :3] *= .82; t[5:11, :, :3] = cor("E9E5DC"); pinta(t, [(2, 6), (3, 6), (4, 6), (3, 7), (3, 8), (3, 9), (6, 6), (6, 7), (6, 8), (6, 9), (7, 7), (8, 8), (9, 6), (9, 7), (9, 8), (9, 9), (11, 6), (12, 6), (13, 6), (12, 7), (12, 8), (12, 9)], "2A2A2A"); poe("tnt_lado", t)
t = tons("tnt_topo", ["B8301F", "C93A27", "D94A35"], 0); t[6:10, 6:10, :3] = cor("5A5A5A"); t[7:9, 7:9, :3] = cor("D8D8D8"); poe("tnt_topo", t); poe("tnt_base", tons("tnt_base", ["B8301F", "C93A27", "D94A35"], 0))
CORES = dict(branco="E9ECEC", laranja="F07613", magenta="BD44B3", azul_claro="3AAFD9", amarelo="F8C627", lima="70B919", rosa="ED8DAC", cinza="3E4447", cinza_claro="8E8E86", ciano="158991", roxo="792AAC", azul="35399D", marrom="724728", verde="546D1B", vermelho="A12722", preto="141519")
for n, h in CORES.items():
    r = rng("la" + n); t = liso(h); k = suave(r, 1)
    for y in range(16):
        for x in range(16): t[y, x, :3] = np.clip(cor(h) * (.9 + .16 * k[y, x] + (.05 if (x + y) % 4 == 0 else 0)) + 3, 0, 255)
    poe("la_" + n, t); t = liso(h); t[..., :3] = np.clip(t[..., :3] * .92 + r.randint(-2, 3, (16, 16, 1)), 0, 255); poe("concreto_" + n, t)
    b = cor(h) * .55 + cor("9A5C42") * .45; t = liso("000000"); t[..., :3] = b * (1 + .03 * (suave(r, 2)[..., None] - .5)); poe("terracota_" + n, t)
poe("terracota", tons("terracota", ["925A41", "985F45", "9E644A"], 2)); poe("quartzo", tons("quartzo", ["E8E3DB", "EDE9E2", "F2EFE9"], 2))
poe("netherrack", tons("netherrack", ["4A1717", "632222", "7A2E2E", "8F3D3B"], 1)); poe("areia_almas", tons("areia_almas", ["3B2B22", "4B382C", "5B4638", "6A5445"], 1)); poe("pedra_luminosa", tons("pedra_luminosa", ["8C6A35", "C79A4A", "F2CE73", "FFF2B0"], 1)); poe("pedra_fim", tons("pedra_fim", ["CDCB91", "DADB9F", "E3E5AC", "EDEFC0"], 1))
t = tons("lanterna", ["9FC6C0", "B9DCD4", "D8F0EA", "F2FFFB"], 1); t[0, :, :3] = t[15, :, :3] = t[:, 0, :3] = t[:, 15, :3] = cor("6E9A96"); poe("lanterna_mar", t)
# --- plantas (em cinza quando a cor vem do bioma)
r = rng("capim"); t = vazio()
for x in range(1, 15):
    h = r.randint(4, 14); k = 0
    for y in range(h): t[15 - y, (x + k) % 16] = [*(np.array([1, 1, 1]) * (110 + 90 * y / h)), 255]; k += (r.rand() < .18) * (1 if x > 7 else -1)
poe("capim", t); t = vazio()
for y in range(2, 16): t[y, 7:9] = [90, 90, 90, 255]
for y in range(3, 15, 2):
    l = min(7, y // 2 + 1)
    for i in range(l): t[y + (i > 3), 7 - i] = t[y + (i > 3), 8 + i] = [130 + i * 12] * 3 + [255]
poe("samambaia", t); t = vazio(); pinta(t, [(7, y) for y in range(8, 16)] + [(6, 9), (5, 8), (4, 7), (3, 6), (8, 10), (9, 9), (10, 8), (11, 7), (12, 6), (6, 12), (5, 11), (4, 10), (9, 12), (10, 11), (8, 7), (8, 6), (9, 5), (6, 7), (6, 6)], "7A5A2E"); poe("arbusto_seco", t)
def flor(nome, desenho, pal, caule="4C8A2C"):
    t = vazio(); pinta(t, [(7, y) for y in range(9, 16)], caule); pinta(t, [(6, 12), (5, 11), (8, 13), (9, 12)], "3F7624"); y0 = 9 - len(desenho) + 1
    for y, l in enumerate(desenho):
        for x, c in enumerate(l):
            if c in pal: t[y0 + y, 7 - len(l) // 2 + x] = [*cor(pal[c]), 255]
    poe(nome, t)
flor("dente_de_leao", [".aba.", "abcba", ".aba."], dict(a="F6D91F", b="FFEC5A", c="F2B90C")); flor("papoula", [".aba.", "abdba", "abdba", ".aaa."], dict(a="B3190F", b="E0281B", d="3A0906")); flor("orquidea", ["a.b.a", ".bcb.", "a.b.a"], dict(a="2AA9E8", b="59C9FF", c="F4F0C0")); flor("allium", [".aba.", "ababa", "babab", ".aba."], dict(a="B269E0", b="D49AF5"))
flor("margarida", [".aaa.", "aabaa", "aabaa", ".aaa."], dict(a="F1F1F1", b="F4D32B")); flor("tulipa", [".a.a.", ".aba.", ".aba.", "..a.."], dict(a="E2711D", b="F79A3E"))
t = vazio(); pinta(t, [(7, y) for y in range(10, 16)] + [(8, y) for y in range(10, 16)], "D9CFC0"); pinta(t, [(x, 9) for x in range(4, 12)] + [(x, 8) for x in range(4, 12)] + [(x, 7) for x in range(5, 11)], "A0714F"); pinta(t, [(6, 7), (9, 8)], "BB8C67"); poe("cogumelo_marrom", t)
t = vazio(); pinta(t, [(7, y) for y in range(10, 16)] + [(8, y) for y in range(10, 16)], "E5DED2"); pinta(t, [(x, 9) for x in range(4, 12)] + [(x, 8) for x in range(4, 12)] + [(x, 7) for x in range(5, 11)] + [(x, 6) for x in range(6, 10)], "C5211A"); pinta(t, [(5, 8), (8, 7), (10, 9), (7, 9)], "F2F2F2"); poe("cogumelo_vermelho", t)
for n, h in (("carvalho", "4F8A2B"), ("abeto", "33552F"), ("betula", "79A854"), ("selva", "3F9A1C")):
    r = rng("muda" + n); t = vazio(); pinta(t, [(7, y) for y in range(9, 16)] + [(8, y) for y in range(11, 16)], "6B5130")
    for y in range(2, 12):
        for x in range(3, 13):
            if (x - 7.5) ** 2 + (y - 6.5) ** 2 < 22 and r.rand() < .78: t[y, x] = [*(cor(h) * r.uniform(.75, 1.25)).clip(0, 255), 255]
    poe("muda_" + n, t)
t = vazio(); r = rng("cana")
for x in (3, 4, 8, 9, 13):
    for y in range(16): t[y, x] = [*(cor("9BC471") * (.72 if y % 5 == 4 else r.uniform(.9, 1.1))).clip(0, 255), 255]
poe("cana", t)
t = vazio(); [pinta(t, [(x + (15 - y) // 4, y)], ("6FA84A", "86C05A", "5B9140")[(x + y) % 3]) for x in (4, 5, 8, 9) for y in range(2 + x % 3, 15)]; poe("cana_item", t)
t = tons("cacto", ["4C7A2C", "578A33", "639A3B"], 0); t[:, ::4, :3] *= .75; pinta(t, [(1, 3), (5, 9), (9, 2), (13, 12), (6, 14), (10, 7)], "E6E6C8"); poe("cacto_lado", t); t = claro(T["cacto_lado"], 1.1); t[0, :, :3] = t[15, :, :3] = t[:, 0, :3] = t[:, 15, :3] = cor("3F6A24"); poe("cacto_topo", t)
def cabaca(nome, h, k=3):
    b = cor(h); t = liso(h); r = rng(nome)
    for x in range(16): t[:, x, :3] = b * (.8 if x % 4 == 0 else 1.06 if x % 4 == 2 else 1)
    t[..., :3] = np.clip(t[..., :3] + r.randint(-5, 6, (16, 16, 1)), 0, 255); return t
t = poe("abobora_lado", cabaca("abobora", "D8841F")); u = claro(t, 1.04); u[6:10, 6:10, :3] = cor("6E7A2A"); poe("abobora_topo", u)
for n, h in (("abobora_cara", "3B2008"), ("abobora_acesa", "FFD75A")): f = t.copy(); pinta(f, [(3, 5), (4, 5), (4, 6), (5, 6), (3, 6), (11, 5), (12, 5), (11, 6), (10, 6), (12, 6), (7, 8), (8, 8), (3, 10), (4, 11), (5, 11), (6, 12), (7, 11), (8, 11), (9, 12), (10, 11), (11, 11), (12, 10), (4, 10), (11, 10), (6, 11), (9, 11)], h); poe(n, f)
t = poe("melancia_lado", cabaca("melancia", "6F9420")); poe("melancia_topo", claro(t, 1.08))
t = cabaca("feno", "C2A01B"); t[4:6, :, :3] = t[11:13, :, :3] = cor("9A3F1E"); poe("feno_lado", t); poe("feno_topo", tons("feno_topo", ["A98A16", "C2A01B", "DBBB34"], 0))
for e in range(8):
    t = vazio(); r = rng("trigo"); h = 2 + e * 12 // 7; c = cor("3F8A20") * (1 - e / 7) + cor("D9B84A") * (e / 7)
    for x in range(1, 16, 2):
        hh = min(15, h + r.randint(0, 3))
        for y in range(hh): t[15 - y, x] = [*(c * (.8 + .35 * y / hh)).clip(0, 255), 255]
        if e == 7: pinta(t, [(x - 1, 15 - hh + 2), (x + 1, 15 - hh + 1), (x - 1, 15 - hh + 4)], "E8CC66")
    poe("trigo_%d" % e, t)
t = terra.copy(); t[1::4, :, :3] *= .7; t[2::4, :, :3] *= .8; poe("terra_arada", t); poe("terra_arada_molhada", claro(t, .62))
r = rng("teia"); t = vazio()
for i in range(16): pinta(t, [(i, i), (15 - i, i)], "E4E4E4"); 
for d in (3, 6): pinta(t, [(8 - d, y) for y in range(8 - d, 8 + d)] + [(7 + d, y) for y in range(8 - d, 8 + d)] + [(x, 8 - d) for x in range(8 - d, 8 + d)] + [(x, 7 + d) for x in range(8 - d, 8 + d)], "D2D2D2")
pinta(t, [(8, y) for y in range(16)] + [(x, 8) for x in range(16)], "DADADA"); poe("teia", t)
# --- peças
t = vazio(); pinta(t, [(x, y) for x in (7, 8) for y in range(8, 16)], "7A5A34"); pinta(t, [(7, y) for y in range(8, 16)], "93703F"); pinta(t, [(7, 7), (8, 7)], "FFB52E"); pinta(t, [(7, 6), (8, 6)], "FFF0A0"); poe("tocha", t)
t = vazio(); c = cor("8E6C3E")
for x in (2, 3, 12, 13): t[:, x] = [*(c * (1.1 if x in (2, 12) else .8)), 255]
for y in (1, 5, 9, 13): t[y, 2:14] = [*(c * 1.15), 255]; t[y + 1, 2:14] = [*(c * .72), 255]
poe("escada_mao", t)
for n, m in (("porta_cima", 0), ("porta_baixo", 1)):
    t = tb.copy(); t[:, [0, 15], :3] = cor("5B4326"); t[(15 if m else 0), :, :3] = cor("5B4326"); t[:, 7:9, :3] *= .75
    if not m:
        for a0, a1 in ((2, 6), (9, 13)):
            for x0 in (2, 9): t[a0:a1, x0:x0 + 5] = [0, 0, 0, 0]
    else: t[2:3, 12:14, :3] = cor("3A3A3A"); t[8, 1:15, :3] = cor("6E5232")
    poe(n, t)
poe("agua", (lambda t: (t.__setitem__((..., 3), 178), t)[1])(tons("agua", ["9A9A9A", "A8A8A8", "B6B6B6", "C6C6C6"], 2))) # a cor vem do bioma
poe("lava", tons("lava", ["B8390A", "D65A10", "EE8A1C", "FBC23E"], 2, [.2, .35, .3, .15]))
t = vazio(); r = rng("fogo")
for x in range(16):
    h = int(6 + 5 * np.sin(x * 1.3) + r.randint(0, 5))
    for y in range(h): t[15 - y, x] = [*cor("FFF3A8" if y < h * .3 else "FFB52E" if y < h * .65 else "E2581A"), 255]
poe("fogo", t)
for e in range(10): # rachaduras de quebrar bloco
    r = rng("racha"); t = vazio()
    for i in range(1 + e):
        x, y = 8, 8; dx, dy = r.randint(-1, 2), r.randint(-1, 2)
        for _ in range(4 + e): t[y % 16, x % 16] = [20, 20, 20, 150]; x += r.choice([dx, -1, 0, 1]); y += r.choice([dy, -1, 0, 1])
    poe("racha_%d" % e, t)
poe("cama_topo", (lambda t: (t.__setitem__((slice(0, 5), slice(2, 14), slice(0, 3)), cor("E8E8E8")), t)[1])(claro(T["la_vermelho"], 1))); poe("cama_pes", T["la_vermelho"].copy()); t = tb.copy(); t[7:13, :, :3] = T["la_vermelho"][7:13, :, :3]; t[13:] = 0; t[:7] = 0; pinta(t, [(x, y) for x in (0, 1, 2, 13, 14, 15) for y in range(13, 16)], "7A5A34"); poe("cama_lado", t)

# --- itens: mapas de 16x16; '.' é vazio
CABO = dict(m="6B4A22", n="8E6632", o="4A3216")
MAT = dict(madeira=("9A7440", "6B4A22", "C09A5C"), pedra=("8C8C8C", "5E5E5E", "B4B4B4"), ferro=("D4D4D4", "8E8E8E", "FFFFFF"), ouro=("F2C62E", "B07C14", "FFF08A"), diamante=("3FD8CC", "1E8C86", "A8FFF6"))
FERR = dict(
 espada=["..............bb","............bcab","...........bcab.","..........bcab..",".........bcab...","........bcab....",".......bcab.....","..b...bcab......","..bb.bcab.......","...bbcab........","...babb.........","..nmbbb.........",".nm...bb........","nm..............","m...............","................"],
 pa=["...........bbb..","..........bcaab.","..........bacab.","..........baaab.","..........nabb..",".........nmb....","........nm......",".......nm.......","......nm........",".....nm.........","....nm..........","...nm...........","..nm............",".nm.............",".m..............","................"],
 picareta=[".....bbbbb......","....bccaaabb....",".....bbbaaacb...",".........nmacb..",".........nmbacb.","........nm..bab.",".......nm...bacb","......nm.....bab",".....nm......bab","....nm.......bb.","...nm...........","..nm............",".nm.............",".m..............","................","................"],
 machado=["........bbb.....",".......bcaab....","......bcaaanm...","......baaanmb...","......bbanmab...",".......bnmaab...",".......nm.bb....","......nm........",".....nm.........","....nm..........","...nm...........","..nm............",".nm.............",".m..............","................","................"],
 enxada=["......bbbb......",".....bcaaab.....","......bbbaab....",".........nmb....","........nm......","........nm......",".......nm.......","......nm........",".....nm.........","....nm..........","...nm...........","..nm............",".nm.............",".m..............","................","................"])
for f, d in FERR.items():
    for n, (a, b, c) in MAT.items(): poe("%s_%s" % (f, n), mapa(d, dict(CABO, a=a, b=b, c=c)))
ARM = dict(
 capacete=["................","................","................","...bbbbbbbbbb...","..bcccccccaaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaabbbbaaab..","..bcab....baab..","..bcab....baab..","..bbbb....bbbb.."],
 peitoral=["................",".bbbb......bbbb.","bccaab....bcaaab","bcaaaabbbbaaaaab","bcaaacccccaaaaab","bbaaaaaaaaaaaabb","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bbbbbbbbbbbb.."],
 calca=["................","...bbbbbbbbbb...","..bccccccccaab..","..bcaaaaaaaaab..","..bcaaaaaaaaab..","..bcaaabbaaaab..","..bcaab..bcaab..","..bcaab..bcaab..","..bcaab..bcaab..","..bcaab..bcaab..","..bcaab..bcaab..","..bcaab..bcaab..","..bbbbb..bbbbb.."],
 botas=["................","................","................","................","..bbbb....bbbb..","..bcab....bcab..","..bcab....bcab..","..bcab....bcab..",".bcaab....bcaab.","bccaab....bcaaab","bcaaab....bcaaab","bbbbbb....bbbbbb"])
for f, d in ARM.items():
    for n, (a, b, c) in dict(couro=("A0683C", "5E3A1E", "C48A58"), ferro=MAT["ferro"], ouro=MAT["ouro"], diamante=MAT["diamante"]).items(): poe("%s_%s" % (f, n), mapa(d, dict(a=a, b=b, c=c)))
poe("graveto", mapa(["", "", "............nm..", "...........nm...", "..........nm....", ".........nm.....", "........nm......", ".......nm.......", "......nm........", ".....nm.........", "....nm..........", "...nm...........", "..nm............"], CABO))
def barra(n, a, b, c): poe(n, mapa(["", "", "", "", ".........bbbb...", "......bbbccab...", "...bbbcccaaab...", "..bcccaaaaabb...", ".bcaaaaaabbdb...", ".bbaaabbbdddb...", ".bdbbbdddbbb....", ".bdddbbbb.......", "..bbb..........."], dict(a=a, b=b, c=c, d=b)))
barra("lingote_ferro", "D4D4D4", "7A7A7A", "FFFFFF"); barra("lingote_ouro", "F2C62E", "9A6A10", "FFF39A"); barra("tijolo_item", "A3594A", "5E2F25", "C97A68")
def pedaco(n, a, b, c): poe(n, mapa(["", "", "", "......bbbb......", "....bbccaabb....", "...bccaaaaaab...", "...bcaaacaaab...", "..bcaaaaaaaaab..", "..bcaacaaaaaab..", "..baaaaaaacaab..", "...baaaaaaaab...", "...bbaacaaabb...", ".....bbbbbb....."], dict(a=a, b=b, c=c)))
pedaco("carvao", "2C2C2C", "101010", "555555"); pedaco("carvao_vegetal", "3E3226", "1C140C", "665544"); pedaco("bola_argila", "9EA4B1", "6A707E", "C2C8D4"); pedaco("bola_neve", "EAF2F6", "A8BCC8", "FFFFFF"); pedaco("polvora", "5E5E5E", "363636", "8A8A8A"); pedaco("redstone", "C81408", "6E0A04", "FF5A48"); pedaco("po_luminoso", "E8C25A", "9A7420", "FFF2B0"); pedaco("silex", "3E3E3E", "1E1E1E", "6E6E6E"); pedaco("acucar", "F0F0F0", "B8B8C0", "FFFFFF"); pedaco("po_osso", "E8E8E0", "A8A89A", "FFFFFF"); pedaco("lapis", "2450B8", "12286A", "6A92F0"); pedaco("olho_aranha", "8A1E2A", "4A0C14", "E86A6A")
def gema(n, a, b, c): poe(n, mapa(["", "", "....bbbbbbbb....", "...bccaaccaab...", "..bccaaccaaaab..", ".bccaaccaaaaaab.", ".bbbbbbbbbbbbbb.", ".bcaacaaaadaadb.", "..bcaacaaadadb..", "...bcaacaddb....", "....bcaaadb.....", ".....bcadb......", "......bbb......."], dict(a=a, b=b, c=c, d=b)))
gema("diamante", "4FE0D6", "1E7C78", "C4FFFA"); gema("esmeralda", "2FD468", "0E6A2E", "A4FFC4")
poe("maca", mapa(["", "........m.......", ".......mg.......", ".......mgg......", "....bbbmbbbb....", "...bacabaaaab...", "..baccaaaaaaab..", "..bacaaaaaaaab..", "..baaaaaaaaaab..", "..baaaaaaaaaab..", "...baaaaaaaab...", "...bbaaaaaabb...", ".....bb.bbb....."], dict(a="DC2418", b="7E0E0A", c="FF8A7A", m="5A3A18", g="4C9A2A")))
poe("pao", mapa(["", "", "", "", "..........bbbb..", "........bbcaab..", "......bbccadab..", "....bbccadaaab..", "...bccadaaaabb..", "..bcadaaaabb....", "..baaaaabb......", "..bbaabb........", "....bb.........."], dict(a="B9812E", b="6B4412", c="E0AF5A", d="8E5E1E")))
def carne(n, a, b, c): poe(n, mapa(["", "", "......bbbbb.....", "....bbaaaaabb...", "...bacccaaaaab..", "..bacaacaaaaab..", "..baaccaaaaaab..", "..baaaaaaaaaab..", "..bdaaaaaaaab...", "...bdaaaaabb....", "....bdddbb......", ".....bbb........"], dict(a=a, b=b, c=c, d=c)))
carne("porco_cru", "F09A94", "A8524E", "FFD0CC"); carne("porco_assado", "C58A4E", "7A4A1E", "E8BC84"); carne("boi_cru", "C8362E", "6E1410", "F0A09A"); carne("boi_assado", "7A4A2A", "3E2210", "A87850"); carne("carneiro_cru", "D85048", "7E1E1A", "FFB8B0"); carne("carneiro_assado", "9A5E34", "523014", "C89468"); carne("carne_podre", "9A5A3A", "4E2A18", "7A8A3A")
def frango(n, a, b, c): poe(n, mapa(["", "", "", ".....bbbbbb.....", "...bbaaccaabb...", "..baaacaaaaaab..", "..baacaaaaaaab..", ".bbaaaaaaaaaabb.", ".bdbaaaaaaaabdb.", "..bbbaaaaaabbb..", "....bddbbddb....", "....bbb..bbb...."], dict(a=a, b=b, c=c, d="F0E8D8")))
frango("frango_cru", "F0C8B4", "B07A64", "FFE8DC"); frango("frango_assado", "C88A46", "7A4A1C", "EEBE84")
def balde(n, l): poe(n, mapa(["", "", "", "...bbbbbbbbbb...", "..bccllllllaab..", "..bbccccccaabb..", "..bcbbbbbbbbab..", "..bcaaaaaaaaab..", "...bcaaaaaaab...", "...bcaaaaaaab...", "...bcaaaaaaab...", "....bcaaaaab....", "....bbbbbbbb...."], dict(a="B4B4B4", b="5A5A5A", c="EAEAEA", l=l)))
balde("balde", "3E3E3E"); balde("balde_agua", "3F76E4"); balde("balde_lava", "EE8A1C"); balde("balde_leite", "FFFFFF")
poe("arco", mapa(["......mmmm......", "....mmnnnnm.....", "...mnnmmmms.....", "..mnnm...ss.....", ".mnnm....s......", ".mnm....s.......", "mnm....s........", "mnm...s.........", "mnm..s..........", "mnm.s...........", ".mms............", ".ms.............", "................"], dict(CABO, s="D8D8D8"))); poe("flecha", mapa(["", ".............bb.", "...........bbcb.", "...........bcb..", "..........nmb...", ".........nm.....", "........nm......", ".......nm.......", "......nm........", ".....nm.........", "..fgnm..........", ".fgfg...........", ".gf.f...........", "..g............."], dict(CABO, b="6E6E6E", c="C8C8C8", f="F2F2F2", g="B8B8B8")))
poe("linha", mapa(["", "............a...", "..........aa....", ".........a......", "........a..aa...", ".......a..a.....", "......a.aa......", ".....aaa........", "....aa.a........", "...a..a.........", "..a..a..........", "...aa..........."], dict(a="ECECEC"))); poe("pena", mapa(["", "...........bbb..", ".........bbaab..", "........baacab..", ".......baacab...", "......baacaab...", ".....baacaab....", "....baacaab.....", "....bacaab......", "...bcabb........", "...cb...........", "..c.............", ".c.............."], dict(a="F6F6F6", b="B4B4B4", c="8A8A8A"))); poe("osso", mapa(["", "...........aa...", "...........aab..", "..........aaaab.", ".........aab.bb.", "........aab.....", ".......aab......", "......aab.......", ".....aab........", "..aaaab.........", "..baab..........", "...aab..........", "...bb..........."], dict(a="F0EEDC", b="A8A48E"))); poe("couro", mapa(["", "", "..bbb.....bbb...", "..baabbbbbaab...", "...bacaaacab....", "...baaaaaaab....", "..bacaaaaaaab...", "..baaaaacaaab...", "...baaaaaaab....", "...bacaaaaab....", "..baabbbbbaab...", "..bbb.....bbb..."], dict(a="B0683A", b="6A3A1C", c="CC8A58")))
poe("trigo_item", mapa(["", ".........a.a....", "........abab.a..", "......a.babab...", ".....abab.b.....", "......babc......", "....a.bcc.......", "...abab.c.......", "....babc........", ".....cc.........", "....cc..........", "...cc...........", "..cc............"], dict(a="F2D66A", b="C29A2E", c="9A7A22"))); poe("sementes", mapa(["", "", "", ".....a....a.....", "....ab...ab..a..", ".........a..ab..", "...a..a.........", "..ab.ab....a....", "..........ab.a..", "....a..a....ab..", "...ab.ab........"], dict(a="7ABA3A", b="3E6E18"))); poe("tigela", mapa(["", "", "", "", "", "..bbbbbbbbbbbb..", ".baccccccccccab.", ".baaaaaaaaaaaab.", "..baaaaaaaaaab..", "...baaaaaaaab...", "....bbbbbbbb...."], dict(a="9A6E3A", b="4E3416", c="3A2610"))); poe("ensopado", mapa(["", "", "", "", "", "..bbbbbbbbbbbb..", ".baccdccdcccdab.", ".baaaaaaaaaaaab.", "..baaaaaaaaaab..", "...baaaaaaaab...", "....bbbbbbbb...."], dict(a="9A6E3A", b="4E3416", c="C88A5A", d="D8342A")))
poe("papel", mapa(["", "", "....bbbbbbbb....", "....baaaaaab....", "....bacccaab....", "....baaaaaab....", "....baccccab....", "....baaaaaab....", "....bacccaab....", "....baaaaaab....", "....baaaaaab....", "....bbbbbbbb...."], dict(a="F6F6F0", b="B0B0A4", c="C8C8BE"))); poe("livro", mapa(["", "", "...bbbbbbbbb....", "..baaaaaaaacb...", "..bacaaaaaacb...", "..bacaaaaaacb...", "..bacaaaaaacb...", "..bacaaaaaacb...", "..bacaaaaaacb...", "..bbbbbbbbbbb...", "..beeeeeeeeeb...", "...bbbbbbbbbb..."], dict(a="7A4A22", b="3E2410", c="A06A3A", e="EDE8D8"))); poe("isqueiro", mapa(["", "", "..bbbb..........", ".bccaab.........", ".bca.bb.........", ".bca....ddd.....", ".bca...dedd.....", ".bcaab.ddddd....", "..bbb..dddddd...", "........dddddd..", ".........dddd..."], dict(a="B4B4B4", b="5A5A5A", c="EAEAEA", d="3E3E3E", e="6E6E6E"))); poe("tesoura", mapa(["", "...bb......bb...", "..bccb....bccb..", "...bccb..bccb...", "....bccbbccb....", ".....bccccb.....", "......bccb......", ".....rrbbrr.....", "....r..rr..r....", "....r..rr..r....", ".....rr..rr....."], dict(b="7A7A7A", c="DADADA", r="B03028"))); poe("ovo", mapa(["", "", "......bbbb......", ".....bccaab.....", "....bccaaaab....", "....bcaaaaab....", "...bcaaaaaaab...", "...bcaaaaaaab...", "...baaaaaaaab...", "...bbaaaaaabb...", ".....bbbbbb....."], dict(a="E6D8B0", b="A89468", c="FBF3D8"))); poe("porta_item", mapa(["....bbbbbbbb....", "....baabbaab....", "....b..bb..b....", "....b..bb..b....", "....baabbaab....", "....baabbaab....", "....baabbaab....", "....baabbacb....", "....baabbaab....", "....baabbaab....", "....baabbaab....", "....baabbaab....", "....baabbaab....", "....bbbbbbbb...."], dict(a="A4824E", b="5B4326", c="2E2E2E"))); poe("cama_item", mapa(["", "", "", "", "", ".............m..", "..www........m..", ".wwwwrrrrrrrrm..", ".wwwrrrrrrrrrm..", ".mmmmmmmmmmmmm..", ".m...........m..", ".m...........m.."], dict(w="E8E8E8", r="A12722", m="6B4A22"))); poe("cenoura", mapa(["", "...........g.g..", "..........g.gg..", "........bbgg....", ".......bacbg....", "......baaab.....", ".....bacab......", "....baaab.......", "...bacab........", "...baab.........", "..bab...........", "..bb............"], dict(a="F28A1C", b="A8540C", c="FFBE6A", g="4C9A2A")))
for n, a, b, c in (("batata", "D8B24A", "8A6A1E", "F2D88A"), ("batata_assada", "D89A3A", "7A4A12", "F8E0A0")): poe(n, mapa(["", "", "", "......bbbbb.....", "....bbaaaacb....", "...baacaaaaab...", "..baaaaaacaab...", "..bacaaaaaaab...", "..baaaaaaaab....", "...bacaaaabb....", "....bbbbbb......"], dict(a=a, b=b, c=c)))
poe("melancia_fatia", mapa(["", "", "", "............bg..", "..........baag..", "........baadag..", "......baadaag...", "....baaaaaag....", "...baadaagg.....", "..baaagg........", "...ggg.........."], dict(a="D8342A", b="F27A6A", d="2A1210", g="4C8A2C"))); poe("biscoito", mapa(["", "", "", ".....bbbbb......", "....baadaab.....", "...baaaaaadb....", "...bdaaaaaab....", "...baaadaaab....", "...baaaaaaab....", "....bdaadab.....", ".....bbbbb......"], dict(a="C88A46", b="7A4A1C", d="3E2210")))
# --- interface
S = 9
def icone(nome, d, pal): poe(nome, mapa(d, pal))
C = [".aa.aa...", "acbabba..", "abbbbba..", "abbbbba..", ".abbba...", "..aba....", "...a....."]
icone("coracao", C, dict(a="2A0000", b="E01B1B", c="FFB0B0")); icone("coracao_vazio", C, dict(a="1A1A1A", b="3A3A3A", c="3A3A3A")); icone("coracao_meio", ["".join(c if x < 4 or c == "a" else ("e" if c != "." else c) for x, c in enumerate(l)) for l in C], dict(a="2A0000", b="E01B1B", c="FFB0B0", e="3A3A3A"))
F = ["....aaaa.", "...acbbba", "...abbbba", "...abbbba", "...abbba.", "..adaaa..", "aada.....", "ada......", ".a......."]
icone("fome", F, dict(a="2A1606", b="B8682A", c="E8A868", d="F0E8D8")); icone("fome_vazia", F, dict(a="1A1A1A", b="3A3A3A", c="3A3A3A", d="3A3A3A")); icone("fome_meia", ["".join(c if x > 5 or c in "a." else "e" for x, c in enumerate(l)) for l in F], dict(a="2A1606", b="B8682A", c="E8A868", d="F0E8D8", e="3A3A3A"))
icone("bolha", ["..aaaa...", ".abbbba..", "abccbbba.", "abcbbbba.", "abbbbbba.", "abbbbcba.", ".abbbba..", "..aaaa..."], dict(a="1E4E9A", b="7AB4F2", c="FFFFFF")); icone("armadura", ["aa....aa.", "aba..aba.", "abbaabba.", "abbbbbba.", ".abbbba..", ".abbbba..", ".abbbba..", "..aaaa..."], dict(a="3A3A3A", b="C8C8C8")); icone("armadura_vazia", ["aa....aa.", "aba..aba.", "abbaabba.", "abbbbbba.", ".abbbba..", ".abbbba..", ".abbbba..", "..aaaa..."], dict(a="1A1A1A", b="3A3A3A"))
poe("branco", liso("FFFFFF")); poe("seta", mapa(["", "", "", ".........a......", ".........aa.....", ".........aaa....", ".aaaaaaaaaaaa...", ".aaaaaaaaaaaaa..", ".aaaaaaaaaaaa...", ".........aaa....", ".........aa.....", ".........a......"], dict(a="FFFFFF"))); poe("chama", mapa(["", "......a.........", ".....aa...a.....", ".....aba..aa....", "...a.aba.aba....", "...aaabbabba.a..", "..aabbbbbbbaaa..", "..abbcbbcbbbba..", "..abccbccccbba..", "..abcccccccbba..", "...abccccccba...", "....abbbbbba....", ".....aaaaaa....."], dict(a="E2581A", b="FFB52E", c="FFF3A8")))
poe("nuvem", liso("FFFFFF")); t = liso("FFFFFF"); poe("sol", mapa(["", "", "", "", "....aaaaaaaa....", "....abbbbbba....", "....abccccba....", "....abccccba....", "....abccccba....", "....abccccba....", "....abbbbbba....", "....aaaaaaaa...."], dict(a="FFE27A", b="FFF2B8", c="FFFFFF"))); poe("lua", mapa(["", "", "", "", "....aaaaaaaa....", "....abababba....", "....aabbabba....", "....abbaabba....", "....abbbabaa....", "....aabababa....", "....abbabbba....", "....aaaaaaaa...."], dict(a="C8D2E0", b="E8EEF6")))
# --- cerejeira (blocos recentes)
r = rng("cerejeira"); t = tons("folha_cerejeira", ["C2568E", "DD7FB0", "EFA5CB", "F9C9E1"], 1); pinta(t, [(3, 5), (11, 2), (7, 12), (13, 9)], "7A3B52"); t[suave(r, 0) > .84, 3] = 0; poe("folhas_cerejeira", t)
t = tons("tronco_cerejeira", ["2A1620", "36202B", "432A36"], 1); t[:, ::5, :3] *= .8; pinta(t, [(2, 4), (3, 4), (9, 10), (10, 10), (13, 6)], "6A4050"); poe("tronco_cerejeira", t); t = tons("topo_cerejeira", ["D8A4A0", "E4B6B0", "CC9692"], 1); t[[0, 15]] = t[:, [0, 15]] = [*cor("36202B"), 255]; poe("tronco_topo_cerejeira", t)
t = tons("tabuas_cerejeira", ["DFA9A2", "E6B7AF", "D89C95"], 1); t[3::4, :, :3] *= .8; poe("tabuas_cerejeira", t); t = vazio()
for x, y in ((2, 3), (9, 1), (5, 9), (12, 7), (1, 12), (10, 12)): pinta(t, [(x, y), (x + 1, y), (x, y + 1), (x + 2, y + 1), (x + 1, y + 2)], "F7B7D6"); pinta(t, [(x + 1, y + 1)], "F4E08A"); pinta(t, [(x + 2, y + 2)], "E48AB8")
for i in range(16): poe("petalas_%d" % i, np.rot90(t, i % 4) * np.array([1, 1, 1, 1]) if i > 11 else np.where((np.add.outer(np.arange(16) // 8 * 2, np.arange(16) // 8) <= i // 4)[..., None], t, 0))
# --- plantas e blocos que faltavam: nome=nome no Minecraft:célula do atlas:cor de base
NOVOS = """terra_grossa=coarse_dirt:501:6F4F35 podzol_topo=podzol_top:503:5A3F1B podzol_lado=podzol_side:502:70503A capim_alto=tall_grass_bottom:630:8C8C8C capim_alto_cima=tall_grass_top:631:9C9C9C samambaia_alta=large_fern_bottom:593:848484 samambaia_alta_cima=large_fern_top:594:949494
lilas=lilac_bottom:601:9E6BA6 lilas_cima=lilac_top:602:B77FC0 peonia=peony_bottom:610:8FA66E peonia_cima=peony_top:611:DDBBE0 roseira=rose_bush_bottom:615:5E7A2C roseira_cima=rose_bush_top:616:B5302A girassol=sunflower_bottom:627:3E8A24 girassol_cima=sunflower_front:628:F0B92A nenufar=lily_pad:76:8E8E8E muda_cerejeira=cherry_sapling:541:E29CC0
houstonia=azure_bluet:402:E6E8D8 tulipa_vermelha=red_tulip:403:C8301E tulipa_branca=white_tulip:405:E8E8E8 tulipa_rosa=pink_tulip:406:E6B8E6 centaurea=cornflower:408:4668D8 lirio_vale=lily_of_the_valley:409:F0F0F0
granito_polido=polished_granite:378:9A6A58 diorito_polido=polished_diorite:380:C4C4C6 andesito_polido=polished_andesite:382:848684 tijolos_pedra_talhados=chiseled_stone_bricks:213:777777 arenito_talhado=chiseled_sandstone:229:D8CB9B arenito_liso=cut_sandstone:230:DACE9F arenito_vermelho=red_sandstone:262:B86220 arenito_vermelho_topo=red_sandstone_top:263:B9631F arenito_vermelho_base=red_sandstone_bottom:264:B45F1E
tijolos_nether=nether_bricks:224:2C161A tijolos_nether_vermelhos=red_nether_bricks:733:460709 verruga=nether_wart_block:375:730202 magma=magma:505:8E3F1F quartzo_talhado=chiseled_quartz_block:217:E7E2DA quartzo_pilar=quartz_pillar:234:ECE7E0 quartzo_tijolos=quartz_bricks:362:EAE5DD purpura=purpur_block:418:A97DA9 tijolos_fim=end_stone_bricks:421:DAE0A2 osso_lado=bone_block_side:458:E5E1CF osso_topo=bone_block_top:459:D1CEB3
prismarinho=prismarine:544:63A093 prismarinho_tijolos=prismarine_bricks:545:63AB9E prismarinho_escuro=dark_prismarine:546:335B4B esponja=sponge:48:C3C04A ardosia=deepslate:384:505052 ardosia_pedregulho=cobbled_deepslate:800:4D4D50 ardosia_polida=polished_deepslate:801:484849 ardosia_tijolos=deepslate_bricks:802:464647 ardosia_ladrilhos=deepslate_tiles:804:363637
tufo=tuff:385:6C6D66 calcita=calcite:261:DFE0DC espeleotema=dripstone_block:386:866B5C pedra_negra=blackstone:355:2A2328 pedra_negra_polida=polished_blackstone:357:353038 pedra_negra_tijolos=polished_blackstone_bricks:358:302A32 basalto_lado=basalt_side:350:49484D basalto_topo=basalt_top:351:515156 basalto_liso=smooth_basalt:354:48484E
cobre=copper_block:510:C06B4F cobre_cortado=cut_copper:511:BF6A50 cobre_oxidado=oxidized_copper:898:52A284 cobre_oxidado_cortado=oxidized_cut_copper:901:4F997E ametista=amethyst_block:1005:8561BF musgo=moss_block:976:596D2D tabuas_carmesim=crimson_planks:335:653046 tabuas_distorcidas=warped_planks:336:2B6863 gelo_azul=blue_ice:531:74A7FD
cogumelo_luz=shroomlight:348:F09246 obsidiana_chorona=crying_obsidian:363:200A3C netherita=netherite_block:326:423D3F grama_tijolo_musgo=moss_block:977:667B30"""
NOVOS = {k: (a, int(b), c) for k, (a, b, c) in ((l.split("=")[0], l.split("=")[1].split(":")) for l in NOVOS.replace(" grama_tijolo_musgo=moss_block:977:667B30", "").split())}
def base(h, d): return "%02X%02X%02X" % tuple(int(v) for v in np.clip(cor(h) * d, 0, 255))
def alta(nome, h):
    """Planta de dois andares: hastes que sobem pela célula toda, com pontas mais claras."""
    t = vazio(); r = rng(nome); cima = nome.endswith("_cima")
    for x in range(1, 15):
        if r.rand() < .3: continue
        k = r.randint(1, 9) if cima else 0
        for y in range(k, 16): t[y, x] = [*np.clip(cor(h) * r.uniform(.7, 1.2), 0, 255), 255]
    return t
FLORES = dict(houstonia=["a.a", "aba", "a.a"], tulipa_vermelha=[".a.a.", ".aaa.", ".aaa.", "..a.."], tulipa_branca=[".a.a.", ".aaa.", ".aaa.", "..a.."], tulipa_rosa=[".a.a.", ".aaa.", ".aaa.", "..a.."], centaurea=["a.a.a", ".aaa.", "a.a.a"], lirio_vale=["a.a..", ".a.a.", "a.a.."])
for n, (_, _, h) in NOVOS.items():
    if n in FLORES: flor(n, FLORES[n], dict(a=h, b="F4D32B"))
    elif n.split("_")[0] in ("lilas", "peonia", "roseira", "girassol") or n.startswith(("capim", "samambaia")): poe(n, alta(n, h))
    elif n == "nenufar": t = vazio(); [pinta(t, [(x, y)], base(h, 1 + .1 * ((x + y) % 3)) ) for y in range(16) for x in range(16) if (x - 7.5) ** 2 + (y - 7.5) ** 2 < 50 and not (y < 7 and abs(x - 7.5) < 1.2)]; poe(n, t)
    elif n == "muda_cerejeira": t = T["muda_carvalho"].copy(); v = (t[..., 3] > 0) & (t[..., 1] > t[..., 0]); t[v, :3] = cor(h) * rng(n).uniform(.85, 1.1, (int(v.sum()), 1)); poe(n, t)
    elif "tijolos" in n: tijolos(n, [base(h, 1), base(h, 1.08), base(h, .92)], base(h, .65), 8, 16)
    else: poe(n, tons(n, [base(h, k) for k in (.86, .95, 1.03, 1.12)], 1))
    if n == "podzol_lado": T[n][3:] = terra[3:]
for n, h in CORES.items(): t = liso(h, 110); t[[0, 15], :, 3] = t[:, [0, 15], 3] = 190; poe("vidro_" + n, t)
# --- tabela de `novas.txt`: tipo nome nome_no_Minecraft célula cor forma. O desenho daqui é só reserva para quem não tem o pacote.
def reserva(n, h, f):
    r = rng(n); c = [base(h, k) for k in (.82, .93, 1.04, 1.16)]; t = tons(n, c, 1)
    if f in "dg":
        for x, y in ((3, 3), (9, 3), (3, 9), (9, 9)): t[y:y + 4, x:x + 4, 3] = 0 if f == "g" or n.endswith("_cima") and y < 8 else 255
        t[[0, 15], :, :3] *= .7; t[:, [0, 15], :3] *= .7
    elif f == "r": t = vazio(); t[1:15:4, 1:15] = [*cor(h), 255]; t[:, 3:5] = t[:, 11:13] = [*(cor(h) * .8), 255]
    elif f == "z": g = np.add.outer(np.arange(16), np.arange(16)) // 4 % 2 > 0; t[g, :3] = np.clip(t[g, :3] * 1.35 + 20, 0, 255)
    elif f == "p":
        t = vazio()
        for x in range(2, 14):
            if r.rand() < .55: a = r.randint(3, 12); t[a:, x] = [*np.clip(cor(h) * r.uniform(.7, 1.2), 0, 255), 255]
    elif f == "item": y, x = np.mgrid[0:16, 0:16]; m = (x - 7.5) ** 2 + (y - 8) ** 2; t[m > 34] = 0; t[(m > 24) & (m <= 34), :3] *= .55
    return t
NOVAS = [l.split() for l in open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "novas.txt")) if l[:1] not in "#\n"]
for tipo, n, _, k, h, f in NOVAS:
    if k not in "+=": poe(n, reserva(n, h, f))
LEITO = ("pes_topo", "pes_fim", "pes_lado", "cabeca_topo", "cabeca_fim", "cabeca_lado")
for n, h in CORES.items():
    for k in LEITO:
        t = liso(h) if "topo" in k else np.concatenate([vazio()[:7], liso(h)[:6], liso("8A6A3C")[:3]])
        if k.startswith("cabeca"): t[8:, :, :3] = 240 if "topo" in k else t[8:, :, :3]
        poe("leito_%s_%s" % (n, k), t)
def disco(n, h, k):
    y, x = np.mgrid[0:32, 0:32]; t = np.zeros((32, 32, 4)); t[..., 3] = 255; m = (abs(x - 15.5) < 8) & (abs(y - 15.5) < 8); t[m, :3] = cor(h); q = abs(abs(x - 15.5) - 0) + 0
    if k: f = (x - 8) / 16 < k / 8; t[m & f, :3] *= .12
    quartos(n, t)
def quartos(n, t, em=None):
    for i in range(4): (em.__setitem__ if em is not None else poe)("%s_%d" % (n, i), t[i // 2 * 16:i // 2 * 16 + 16, i % 2 * 16:i % 2 * 16 + 16])
disco("sol", "FFF2B8", 0)
for k in range(8): disco("lua%d" % k, "D8E0EC", k)
poe("agulha", liso("F0F0F0")); poe("agua_lado", T["agua"].copy())
# --- partículas: quatro desenhos de 8x8 por célula, nesta ordem; os menores ficam no meio do seu quadrado
SPRITES = ["generic_%d" % i for i in range(8)] + "flame lava critical_hit heart note angry bubble damage drip_hang drip_fall drip_land glint splash_0 splash_1 splash_2 splash_3 soul_fire_flame copper_fire_flame firefly enchanted_hit".split() + ["cherry_%d" % i for i in range(12)] + ["leaf_%d" % i for i in range(12)]
LADOS = dict(cherry=3, leaf=5)
def sprite_nosso(n):
    t = np.zeros((8, 8, 4)); y, x = np.mgrid[0:8, 0:8] - 3.5; d = np.hypot(x, y); k = n.rsplit("_", 1); r = 1.2 + int(k[1]) * .4 if k[0] == "generic" else dict(cherry=1.6, leaf=2.3, splash=1.6).get(k[0], 3)
    c = dict(generic="FFFFFF", flame="FFC83C", lava="FF7814", critical_hit="E6E6E6", heart="F01E1E", note="FFFFFF", angry="6E6E6E", bubble="A0C8FF", damage="B41E1E", drip="FFFFFF", glint="C8FFC8", splash="C8DCFF", soul="50DCE6", copper="78F078", firefly="E6FF78", enchanted="A0F0F0", cherry="F5BEDC", leaf="FFFFFF").get(n.split("_")[0], "FFFFFF") if n != "critical_hit" else "E6E6E6"
    m = (d < r) & ((x + y).astype(int) % 2 == 0) if k[0] in ("cherry", "leaf") else d < r; t[m, :3] = cor(c); t[m, 3] = 255; return t
def celulas(v):
    """Junta desenhos de 8x8 em células de quatro."""
    v = v + [np.zeros((8, 8, 4))] * (-len(v) % 4); return [np.concatenate([np.concatenate(v[i:i + 2], 1), np.concatenate(v[i + 2:i + 4], 1)]) for i in range(0, len(v), 4)]
for i, t in enumerate(celulas([sprite_nosso(n) for n in SPRITES])): poe("parte_%d" % i, t)
# --- desenhos de 32x32: cada um ocupa 2x2 células vizinhas, a partir da linha 32 da folha
ALTO = 1024
def explosao_nossa(i): y, x = np.mgrid[0:32, 0:32] - 15.5; d = np.hypot(x, y); t = np.zeros((32, 32, 4)); m = (d < 5 + i) & (d > i * .9 - 2) & (rng("boom%d" % i).rand(32, 32) < 1 - i / 18); t[m] = (230 - i * 7,) * 3 + (255,); return t
GRANDES = dict(agua_corre=np.tile(T["agua"], (2, 2, 1)), lava_corre=np.tile(T["lava"], (2, 2, 1)), **{"explosao_%02d" % i: explosao_nossa(i) for i in range(16)})
while len(T) < 1024: poe("vaga_%d" % len(T), vazio())
def poe_grandes():
    g = list(GRANDES)
    for j in range(0, len(g), 16):
        for l in range(2):
            for k in range(16):
                for c in range(2):
                    n = "%s_%d" % (g[j + k], l * 2 + c) if j + k < len(g) else "vaga_%d" % len(T); q = GRANDES[g[j + k]][l * 16:l * 16 + 16, c * 16:c * 16 + 16].copy() if j + k < len(g) else vazio(); poe(n, q)
poe_grandes()
def nas_vagas(v):
    """Troca as primeiras vagas pelos desenhos de `v`, sem mudar o lugar de mais nada."""
    q = [n for n in T if n.startswith("vaga_")][:len(v)]; d = dict(zip(q, v)); a = list(T.items()); T.clear(); T.update((d[n], reserva(*w[d[n]])) if n in d else (n, t) for n, t in a)
w = {n: (n, h, f) for _, n, _, k, h, f in NOVAS if k == "+"}; nas_vagas(list(w))
# o brilho dos itens encantados: 128x128 em 64 células, lido só pelo processador
def brilho(im, em=None):
    for i in range(64): (em.__setitem__ if em is not None else poe)("brilho_%d" % i, im[i // 8 * 16:i // 8 * 16 + 16, i % 8 * 16:i % 8 * 16 + 16].copy())
def brilho_nosso(): y, x = np.mgrid[0:128, 0:128]; k = (np.sin((x + y * 2) * np.pi / 32) * .5 + .5) ** 3; return np.stack([k * 130, k * 60, k * 210, np.full(k.shape, 255.)], 2)
brilho(brilho_nosso())
# orbe de experiência, chuva, neve e os símbolos dos efeitos: os dois últimos grupos viram texturas próprias quando o jogo abre
EFEITOS = "speed slowness haste mining_fatigue strength instant_health instant_damage jump_boost nausea regeneration resistance fire_resistance water_breathing invisibility blindness night_vision hunger weakness poison wither health_boost absorption saturation glowing levitation luck unluck slow_falling conduit_power dolphins_grace bad_omen hero_of_the_village darkness".split()
def orbes(im, em=None):
    for i in range(11): (em.__setitem__ if em is not None else poe)("orbe_%d" % i, im[i // 4 * 16:i // 4 * 16 + 16, i % 4 * 16:i % 4 * 16 + 16].copy())
def extras(chuva, neve, simbolos, fundo, em=None):
    """Chuva e neve de 64x256, 33 símbolos de 18x18 e o fundo de 24x24, ponto a ponto em seguida."""
    v = np.concatenate([a.reshape(-1, 4) for a in (chuva, neve, *simbolos, fundo)]); v = np.concatenate([v, np.zeros((-len(v) % 256, 4))]).reshape(-1, 16, 16, 4)
    for i, t in enumerate(v): (em.__setitem__ if em is not None else poe)("extra_%d" % i, t.copy())
def extras_nossos():
    y, x = np.mgrid[0:64, 0:64]; o = np.zeros((64, 64, 4))
    for i in range(11): d = np.hypot(x - i % 4 * 16 - 7.5, y - i // 4 * 16 - 7.5); o[d < 2 + i * .5] = [255, 255, 255, 255]
    orbes(o); r = rng("chuva"); c, n = np.zeros((256, 64, 4)), np.zeros((256, 64, 4))
    for _ in range(60): i, j = r.randint(0, 64), r.randint(0, 244); c[j:j + r.randint(6, 13), i] = [70, 100, 190, 150]
    for _ in range(130): n[r.randint(0, 256), r.randint(0, 64)] = 255
    s = []
    for i in range(33): a = np.zeros((18, 18, 4)); yy, xx = np.mgrid[0:18, 0:18]; a[np.hypot(xx - 8.5, yy - 8.5) < 7] = [*np.array([(i * 67) % 200 + 55, (i * 113) % 200 + 55, (i * 29) % 200 + 55]), 255]; s.append(a)
    extras(c, n, s, np.broadcast_to(np.array([40., 40, 40, 200]), (24, 24, 4)))
extras_nossos()
for _, n, _, k, h, f in NOVAS:
    if k == "=": poe(n, reserva(n, h, f))
def grande(n): """Os 32x32 pontos de volta, das quatro células."""; return np.concatenate([np.concatenate([T["%s_%d" % (n, l * 2 + c)] for c in range(2)], 1) for l in range(2)])
# --- animações: quadros de 16x16, na ordem de FITAS; o jogo troca a célula do atlas de tempos em tempos
FITAS = (("agua", 32),) + tuple(("agua_corre_%d" % i, 32) for i in range(4)) + (("lava", 20),) + tuple(("lava_corre_%d" % i, 16) for i in range(4)) + (("fogo", 32), ("fogo_1", 32), ("fogo_portal", 32), ("alga_topo", 20), ("alga_pe", 20), ("grama_mar", 18), ("grama_mar_baixo", 19), ("grama_mar_cima", 19))
def fita_nossa(T, n, k):
    if n.startswith("fogo_1") or n == "fogo": return [np.where((np.arange(16) < 13)[:, None, None], np.roll(T[n], -(i % 4), 0) * (.9 + .1 * (i % 3)), T[n]) for i in range(k)]
    if "_corre_" in n: g = grande(n[:-2]); c = int(n[-1]); return [np.roll(g, i * 32 // k, 0)[c // 2 * 16:c // 2 * 16 + 16, c % 2 * 16:c % 2 * 16 + 16] for i in range(k)]
    return [np.roll(T[n], i * 16 // k, 0) for i in range(k)]
def fitas(T, dadas={}):
    v = []
    for n, k in FITAS: q = dadas.get(n) or fita_nossa(T, n, k); assert len(q) == k, n; v += q
    a = np.clip(np.stack(v), 0, 255).astype(np.uint8).astype(">u4"); return ((a[..., 3] << 24) | (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2]).astype(">u4").tobytes()
def assinatura(): return zlib.crc32("\n".join(T).encode())
def atlas(T):
    im = np.zeros((ALTO, 512, 4), np.uint8); assert len(T) <= ALTO // 16 * 32
    for i, t in enumerate(T.values()):
        t = t.astype(np.uint8); v = t[..., 3] > 0
        if v.any() and not v.all(): t[~v, :3] = t[v][:, :3].mean(0) # cor de fundo parecida, para a borda não escurecer de longe
        y, x = i // 32 * 16, i % 32 * 16; im[y:y + 16, x:x + 16] = t
    a = im.astype(">u4"); return ((a[..., 3] << 24) | (a[..., 0] << 16) | (a[..., 1] << 8) | a[..., 2]).astype(">u4").tobytes(), im
def previa(im, n, nome): h = (n + 31) // 32; Image.fromarray(im[:h * 16]).resize((1536, h * 48), 0).save(nome)
def main():
    if len(sys.argv) < 3: raise SystemExit(__doc__)
    import interface; px, im = atlas(T); open(sys.argv[1], "wb").write(interface.junta(px, interface.nossa(T), interface.segunda_nossa(), interface.nuvens_nossas()) + fitas(T) + interface.argb(interface.coisas()))
    with open(sys.argv[2], "w") as f:
        f.write("// GERADO por tools/texturas.py.\n#![allow(dead_code)]\npub const TOTAL: u16 = %d;\npub const ASSINATURA: u32 = 0x%08X;\n" % (len(T), assinatura())); f.write("".join("pub const %s: u16 = %d;\n" % (n.upper(), i) for i, n in enumerate(T) if not n.startswith("vaga_"))); f.write("pub const ALTO: usize = %d;\n/// Primeira célula das partículas e dos desenhos de 32x32.\npub const PARTES: u16 = PARTE_0;\npub const EXPLOSAO: u16 = EXPLOSAO_00_0;\n%s\npub const NOMES: [&str; TOTAL as usize] = [%s];\n/// Célula animada e quantos quadros tem.\npub const FITAS: [(u16, u16); %d] = [%s];\n" % (ALTO, "\n".join("pub const S_%s: u16 = %d;" % (n.upper(), i) for i, n in enumerate(SPRITES)), ", ".join('"%s"' % n for n in T), len(FITAS), ", ".join("(%s, %d)" % (n.upper(), k) for n, k in FITAS)))
    if len(sys.argv) > 3: previa(im, len(T), sys.argv[3])
if __name__ == "__main__": main()

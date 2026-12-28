#!/usr/bin/env python3
"""bake_lang.py - subtitle languages for the port.
Usage: bake_lang.py <english_dir> <baked_dir> <code>=<Name>=<dir>[+<dir2>] ...      (needs fonttools; fonts: Liberation Sans, Noto Sans CJK)
Each dir holds btb_*.txt etp_*.txt std_*.txt ita_*.txt ftc_*.txt ctm_*.txt as the PC game and its translation mods have them.
Writes <baked_dir>/lang/languages.txt (code=Name, menu order) and per language the six files, rewritten the way the games parse them
(UTF-8 without BOM, CRLF, every English key; a line the translation lacks comes from dir2, else stays in English), and, only if
the language uses characters baked/common lacks, font.hac + glyphs.hvg with just those. Refuses a translation with under 98 % of all lines, or under 95 % of any game."""
import glob, os, re, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bake_shapes
from bake_code import S
from bake_fallback_font import Pen as TtPen
from fontTools.pens.cu2quPen import Cu2QuPen
from fontTools.ttLib import TTFont
GAMES = ["btb", "etp", "std", "ita", "ftc", "ctm"]
LATIN = "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf"
CJK = "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc"
FACE = {"ja": 0, "ko": 1, "zh-hans": 2, "zh-hant": 3}  # order of the faces in the collection

def read(d, g):
    f = glob.glob(os.path.join(glob.escape(d), g + "_*.txt"))
    if not f: return {}
    b = open(f[0], "rb").read()
    try: t = b.decode("utf-8-sig")
    except UnicodeDecodeError: t = b.decode("cp1252")
    r = {}
    for l in t.replace("\r\n", "\n").split("\n"):
        if "=" in l: k, v = l.split("=", 1); r[k.strip()] = v.strip()
    return r

def common_chars(baked):  # code points of the font every language already has
    f = TTFont(LATIN).getBestCmap(); return {c for c in f if 32 <= c < 0x180 or 0x2010 <= c < 0x2040 or 0x400 <= c < 0x460}

def bake_font(chars, code, out):
    lat = TTFont(LATIN); cjk = TTFont(CJK, fontNumber=FACE.get(code, 2)); glyphs, fonts, lost = [], b"", []; nf = 0
    sets = {}
    for c in sorted(chars):
        f = lat if c in lat.getBestCmap() else cjk if c in cjk.getBestCmap() else None
        if f is None: lost.append(chr(c)); continue
        sets.setdefault(id(f), (f, []))[1].append(c)
    for f, cps in sets.values():
        gs = f.getGlyphSet(); cm = f.getBestCmap(); h = f["hhea"]; em = float(f["head"].unitsPerEm); body = b""
        for cp in cps:
            pen = TtPen(gs); gs[cm[cp]].draw(Cu2QuPen(pen, em / 500, reverse_direction=False) if "CFF " in f else pen); gid = len(glyphs) + 1
            parts = bake_shapes.parts_of({"id": gid, "bounds": [0] * 4, "groups": [{"fills": [{"type": "solid", "color": (255, 255, 255, 255)}], "lines": [], "paths": pen.paths}]})
            xs = [x for p in parts for x in p[2][0::2]]; ys = [y for p in parts for y in p[2][1::2]]
            glyphs.append((gid, [min(xs), min(ys), max(xs), max(ys)] if xs else [0] * 4, parts, None)); body += struct.pack(">HHf", cp, gid, float(gs[cm[cp]].width))
        nf += 1; fonts += struct.pack(">HBB", nf, 0, 0) + S("Lang") + struct.pack(">4fH", em, h.ascent, -h.descent, h.lineGap, len(cps)) + body
    open(os.path.join(out, "font.hac"), "wb").write(b"HAC1" + struct.pack(">4I", 0, 0, 0, nf) + fonts + struct.pack(">3I", 0, 0, 0))
    bake_shapes.write_pack(os.path.join(out, "glyphs.hvg"), glyphs, []); return len(glyphs), lost

def main():
    en_dir, baked = sys.argv[1:3]; en = {g: read(en_dir, g) for g in GAMES}; have = common_chars(baked); menu = []
    for spec in sys.argv[3:]:
        code, name, dirs = spec.split("=", 2); src = [{g: read(d, g) for g in GAMES} for d in dirs.split("+")]; out = os.path.join(baked, "lang", code); os.makedirs(out, exist_ok=True); used, stat = set(name), []
        texts = {}; tot = [0, 0]
        for g in GAMES:
            need = [k for k in en[g] if en[g][k]]; own = sum(1 for k in need if any(s[g].get(k) for s in src))
            tot[0] += own; tot[1] += len(need)
            if own < .95 * len(need): sys.exit(f"{code}: {g} has only {own} of {len(need)} lines - incomplete")
            stat.append(f"{g} {own}/{len(need)}"); lines = []
            for k in en[g]:
                v = next((s[g][k] for s in src if s[g].get(k)), en[g][k]); v = v.replace("\t", " ").replace("\u00a0", " "); used |= set(v); lines.append(k + "=" + v + "\r\n")
            texts[g] = "".join(lines)
        if tot[0] < .98 * tot[1]: sys.exit(f"{code}: only {tot[0]} of {tot[1]} lines - incomplete")
        for g in GAMES: open(os.path.join(out, g + ".txt"), "wb").write(texts[g].encode())
        miss = {ord(c) for c in used} - have - {0xFEFF, 0x200B}; info = "common font"
        if miss: n, lost = bake_font(miss, code, out); info = f"{n} own glyphs" + (f", NO GLYPH: {lost}" if lost else "")
        menu.append(f"{code}={name}\r\n"); print(f"{code:8s} {name}: {', '.join(stat)}; {info}")
    open(os.path.join(baked, "lang", "languages.txt"), "wb").write("".join(menu).encode())
if __name__ == "__main__": main()

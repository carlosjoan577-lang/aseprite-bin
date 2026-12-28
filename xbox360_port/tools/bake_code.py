#!/usr/bin/env python3
"""bake_code.py - everything the AVM2 player needs from a SWF besides shapes and timelines.

Outputs in <out_dir>:
  code.hac     'HAC1' (big-endian header fields; ABC payloads verbatim)
     u32 abcCount   | { u16 defCount { str ns, str name } u32 len bytes }*          definitions are listed so ABCs parse lazily
     u32 symCount   | { u16 charId, str className }*                               SymbolClass (id 0 = document class)
     u32 editCount  | { u16 id, f32 x0 y0 x1 y1 (twips), u16 font, f32 height, u8 rgba[4], u8 align, u8 flags, f32 leftM rightM indent leading, str text }*
                      flags: 1 wordWrap 2 multiline 4 html 8 selectable
     u32 fontCount  | { u16 id, u8 bold, u8 italic, str name, f32 em ascent descent leading, u16 n { u16 code, u16 glyphShape, f32 advance }* }*
     u32 buttonCount| { u16 id, u16 recCount { u8 states(1 up 2 over 4 down 8 hit), u16 char, u16 depth, f32 m[6], f32 cx[8] }* }*
     u32 soundCount | { u16 id, f32 seconds }*
     u32 streamCount| { u16 spriteId, u16 firstFrame, f32 seconds, u16 frames }*
  glyphs.hvg   glyph outlines (HVG v2, ids = glyphShape above)
  audio/snd/<id>.wav, audio/stream/<sprite>.wav   IMA ADPCM (needs ffmpeg; skipped with --no-audio)
str = u16 length + UTF-8.   Usage: python3 -I bake_code.py <swf> <out_dir> [--no-audio] [--rate 32000] [-j 3]
"""
import argparse, concurrent.futures as cf, logging, os, struct, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bake_shapes, swfextra, swf_timeline
from swfshape import Bits, matrix, rect
log = logging.getLogger("bake_code")

def S(s): b = s.encode("utf-8"); return struct.pack(">H", len(b)) + b

class Rd:
    def __init__(s, b, p=0): s.b, s.p = b, p
    def u8(s): s.p += 1; return s.b[s.p - 1]
    def u30(s):
        r = 0
        for i in range(5):
            c = s.u8(); r |= (c & 127) << (7 * i)
            if not c & 128: break
        return r

def abc_defs(d):
    """(ns, name) of every script-level trait."""
    r = Rd(d, 4)
    for k in range(3):
        n = r.u30()
        for _ in range(max(0, n - 1)):
            if k < 2: r.u30()
            else: r.p += 8
    st = [""]; n = r.u30()
    for _ in range(max(0, n - 1)): l = r.u30(); st.append(d[r.p:r.p + l].decode("utf-8", "replace")); r.p += l
    ns = [""]; n = r.u30()
    for _ in range(max(0, n - 1)): r.u8(); ns.append(st[r.u30()])
    n = r.u30()
    for _ in range(max(0, n - 1)): [r.u30() for _ in range(r.u30())]
    mn = [("", "*")]; n = r.u30()
    for _ in range(max(0, n - 1)):
        k = r.u8()
        if k in (7, 13): a = r.u30(); mn.append((ns[a], st[r.u30()]))
        elif k in (9, 14): b = r.u30(); r.u30(); mn.append(("", st[b]))
        elif k in (15, 16): mn.append(("", st[r.u30()]))
        elif k in (17, 18): mn.append(("", ""))
        elif k in (27, 28): r.u30(); mn.append(("", ""))
        elif k == 29: r.u30(); [r.u30() for _ in range(r.u30())]; mn.append(("", ""))
        else: raise ValueError("multiname kind %d" % k)
    for _ in range(r.u30()):
        pc = r.u30(); r.u30(); [r.u30() for _ in range(pc)]; r.u30(); fl = r.u8()
        if fl & 8: [(r.u30(), r.u8()) for _ in range(r.u30())]
        if fl & 128: [r.u30() for _ in range(pc)]
    for _ in range(r.u30()): r.u30(); [(r.u30(), r.u30()) for _ in range(r.u30())]
    def traits():
        o = []
        for _ in range(r.u30()):
            nm = r.u30(); k = r.u8(); r.u30(); r.u30()
            if k & 15 in (0, 6):
                if r.u30(): r.u8()
            if k & 64: [r.u30() for _ in range(r.u30())]
            o.append(mn[nm])
        return o
    nc = r.u30()
    for _ in range(nc):
        r.u30(); r.u30(); fl = r.u8()
        if fl & 8: r.u30()
        [r.u30() for _ in range(r.u30())]; r.u30(); traits()
    for _ in range(nc): r.u30(); traits()
    out = []
    for _ in range(r.u30()): r.u30(); out += traits()
    return out

def zstr(b, p): z = b.index(b"\0", p); return b[p:z].decode("utf-8", "replace"), z + 1

def parse_edit(b, p):
    cid = struct.unpack_from("<H", b, p)[0]; bd, q = rect(b, p + 2); f1, f2 = b[q], b[q + 1]; q += 2
    font, h, col, al, lm, rm, ind, lead, text = 0, 240, (0, 0, 0, 255), 0, 0, 0, 0, 0, ""
    if f1 & 1: font = struct.unpack_from("<H", b, q)[0]; q += 2
    if f2 & 0x80: _, q = zstr(b, q)
    if f1 & 1: h = struct.unpack_from("<H", b, q)[0]; q += 2
    if f2 & 0x80 and not f1 & 1: h = struct.unpack_from("<H", b, q)[0]; q += 2
    if f1 & 4: col = tuple(b[q:q + 4]); q += 4
    if f1 & 2: q += 2
    if f2 & 0x20: al, lm, rm, ind, lead = struct.unpack_from("<BHHHh", b, q); q += 9
    _, q = zstr(b, q)
    if f1 & 0x80: text, q = zstr(b, q)
    fl = (1 if f1 & 0x40 else 0) | (2 if f1 & 0x20 else 0) | (4 if f2 & 2 else 0) | (0 if f2 & 0x10 else 8)
    return cid, struct.pack(">H4fHf4BBB4f", cid, *bd, font, h, *col, al, fl, lm, rm, ind, lead) + S(text)

def system_metrics(name, em, codes):
    """A few fonts were exported without layout data: Flash measures those with the installed font. Arial: Liberation Sans has the same widths.
    Ebrima Bold (the result sheets' numbers): line height 1.33 em as its fields were auto-sized to (13.25 for 10), digits 234 / 2 / 200 em."""
    n = len(codes)
    if name == "Ebrima Bold": return (1.079 * em, 0.251 * em, 0), [em * 0.585] * n
    if name in ("Arial", "Arial Bold"):
        try:
            from fontTools.ttLib import TTFont
            f = TTFont("/usr/share/fonts/truetype/liberation/LiberationSans-%s.ttf" % ("Bold" if "Bold" in name else "Regular")); cm, hm, u = f.getBestCmap(), f["hmtx"], f["head"].unitsPerEm
            return (0.905 * em, 0.212 * em, 0), [hm[cm[c]][0] / u * em if c in cm else em * 0.6 for c in codes]
        except (ImportError, OSError) as e: log.warning("no Liberation Sans, widths of %s are guessed: %s", name, e)
    return (0.8 * em, 0.2 * em, 0), [em * 0.6] * n

def parse_font(b, p, ln, code):
    fid = struct.unpack_from("<H", b, p)[0]; q = p + 2; fl = b[q]; q += 2; nl = b[q]; name = b[q + 1:q + 1 + nl].rstrip(b"\0").decode("utf-8", "replace"); q += 1 + nl
    n = struct.unpack_from("<H", b, q)[0]; q += 2; em = 20480.0 if code == 75 else 1024.0
    if n == 0: return fid, name, fl, em, (0, 0, 0), [], []
    fmt, sz = ("I", 4) if fl & 8 else ("H", 2); offs = struct.unpack_from("<%d%s" % (n, fmt), b, q); base = q; q += sz * n
    cto = struct.unpack_from("<" + fmt, b, q)[0]; q = base + cto; paths = [swfextra.glyph_paths(b, base + o) for o in offs]
    codes = struct.unpack_from("<%dH" % n, b, q) if (fl & 4 or code == 75) else tuple(b[q:q + n]); q += n * (2 if (fl & 4 or code == 75) else 1)
    met, adv = system_metrics(name, em, codes)
    if fl & 0x80: met = struct.unpack_from("<HHh", b, q); q += 6; adv = struct.unpack_from("<%dh" % n, b, q)
    return fid, name, fl, em, met, list(zip(codes, adv)), paths

def parse_button2(b, p, ln):
    cid = struct.unpack_from("<H", b, p)[0]; q = p + 5; recs = []
    while b[q]:
        f = b[q]; ch, dep = struct.unpack_from("<HH", b, q + 1); q += 5; r = Bits(b, q); m = matrix(r); q = r.pos; cx, q = swf_timeline.cxform(b, q)
        if f & 0x10: _, q = swf_timeline.filters(b, q)
        if f & 0x20: q += 1
        recs.append(struct.pack(">BHH6f8f", f & 15, ch, dep, *m, *cx))
    return struct.pack(">HH", cid, len(recs)) + b"".join(recs)

def convert(job):
    data, dst, rate = job
    with tempfile.NamedTemporaryFile(suffix=".mp3") as t:
        t.write(data); t.flush()
        r = subprocess.run(["ffmpeg", "-nostdin", "-v", "error", "-y", "-f", "mp3", "-i", t.name, "-ar", str(rate), "-c:a", "adpcm_ima_wav", "-block_size", "1024", dst], capture_output=True, text=True)
    return dst, r.returncode == 0 and os.path.exists(dst), r.stderr.strip()[:200]

SND_RATE = (5512, 11025, 22050, 44100)

def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("swf"); ap.add_argument("out"); ap.add_argument("--no-audio", action="store_true"); ap.add_argument("--rate", type=int, default=32000); ap.add_argument("-j", type=int, default=3)
    a = ap.parse_args(); logging.basicConfig(level=logging.INFO, format="%(levelname)s %(message)s"); os.makedirs(a.out, exist_ok=True)
    abcs, syms, edits, fonts, buttons, sounds, streams, jobs, glyphs = [], [], [], [], [], [], [], [], []
    for d in ("snd", "stream"): os.makedirs(os.path.join(a.out, "audio", d), exist_ok=True)
    for code, b, p, ln in swfextra.tags(a.swf):
        if code == 82:
            z = b.index(b"\0", p + 4) + 1; d = b[z:p + ln]; defs = abc_defs(d)
            abcs.append(struct.pack(">H", len(defs)) + b"".join(S(n) + S(m) for n, m in defs) + struct.pack(">I", len(d)) + d)
        elif code == 76:
            q = p + 2
            for _ in range(struct.unpack_from("<H", b, p)[0]): i = struct.unpack_from("<H", b, q)[0]; s, q = zstr(b, q + 2); syms.append(struct.pack(">H", i) + S(s))
        elif code == 37: edits.append(parse_edit(b, p)[1])
        elif code in (48, 75):
            fid, name, fl, em, met, tab, paths = parse_font(b, p, ln, code); body = b""
            for (cp, adv), ps in zip(tab, paths):
                gid = len(glyphs) + 1; sh = {"id": gid, "bounds": [0, 0, 0, 0], "groups": [{"fills": [{"type": "solid", "color": (255, 255, 255, 255)}], "lines": [], "paths": ps}]}
                parts = bake_shapes.parts_of(sh); xs = [x for pt in parts for x in pt[2][0::2]]; ys = [y for pt in parts for y in pt[2][1::2]]
                glyphs.append((gid, [min(xs), min(ys), max(xs), max(ys)] if xs else [0, 0, 0, 0], parts, None)); body += struct.pack(">HHf", cp, gid, adv)
            fonts.append(struct.pack(">HBB", fid, 1 if fl & 1 else 0, 1 if fl & 2 else 0) + S(name) + struct.pack(">4fH", em, *met, len(tab)) + body)
        elif code == 34: buttons.append(parse_button2(b, p, ln))
        elif code == 14:
            sid, fl, n = struct.unpack_from("<HBI", b, p); sounds.append(struct.pack(">Hf", sid, n / SND_RATE[(fl >> 2) & 3]))
            if fl >> 4 != 2: log.warning("sound %d: codec %d not MP3", sid, fl >> 4); continue
            jobs.append((bytes(b[p + 9:p + ln]), os.path.join(a.out, "audio/snd/%d.wav" % sid), a.rate))
        elif code == 39:
            sid = struct.unpack_from("<H", b, p)[0]; q = p + 4; fr = 1; first = last = 0; data = []; ns = 0; rate = 44100
            while q < p + ln:
                h = struct.unpack_from("<H", b, q)[0]; c, l, hd = h >> 6, h & 63, 2
                if l == 63: l = struct.unpack_from("<I", b, q + 2)[0]; hd = 6
                t = q + hd
                if c == 1: fr += 1
                elif c in (18, 45): rate = SND_RATE[(b[t + 1] >> 2) & 3]
                elif c == 19:
                    first = first or fr; last = fr
                    if l >= 4: ns += struct.unpack_from("<H", b, t)[0]; data.append(bytes(b[t + 4:t + l]))
                q = t + l
                if c == 0: break
            if data and ns:
                streams.append(struct.pack(">HHfH", sid, first, ns / rate, last - first + 1)); jobs.append((b"".join(data), os.path.join(a.out, "audio/stream/%d.wav" % sid), a.rate))
    with open(os.path.join(a.out, "code.hac"), "wb") as f:
        f.write(b"HAC1")
        for lst in (abcs, syms, edits, fonts, buttons, sounds, streams): f.write(struct.pack(">I", len(lst))); f.write(b"".join(lst))
    bake_shapes.write_pack(os.path.join(a.out, "glyphs.hvg"), glyphs, [])
    log.info("%d abc, %d symbols, %d edits, %d fonts (%d glyphs), %d buttons, %d sounds, %d streams", *map(len, (abcs, syms, edits, fonts, glyphs, buttons, sounds, streams)))
    if a.no_audio: return 0
    bad = 0
    with cf.ThreadPoolExecutor(a.j) as ex:
        for dst, ok, msg in ex.map(convert, jobs):
            if not ok or msg: bad += not ok; log.warning("%s: %s", dst, msg)
    log.info("audio: %d files, %d failed", len(jobs), bad)
    return 1 if bad else 0

if __name__ == "__main__":
    sys.exit(main())

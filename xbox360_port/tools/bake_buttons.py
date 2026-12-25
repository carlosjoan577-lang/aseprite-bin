#!/usr/bin/env python3
"""bake_buttons.py - per-scene-frame button layout + "over" art, straight from the SWF display list.

For scene sprite S at frame F it replays PlaceObject2/3 + RemoveObject2 to find the named child
instances alive at F, then for every handler target (from as3_mapper JSON) renders that child alone
at its "up" and "over" frames (same synthetic-SWF trick as render_sprite.py) and writes:
  <out>/buttons/<S>_<F>.tsv        target <TAB> x y w h (px, 1280x720)  <TAB> overfile <TAB> ox oy
  <out>/buttons/<S>_<F>_<target>.png   cropped "over" art (straight alpha)
The rect is the alpha bounding box of the union of up/over art.

Usage: python3 -I bake_buttons.py <src.swf> <ffdec.jar> <scenes.json> <catalog.json> <out_root> <symbol> <frame> [--work dir]
"""
import argparse, glob, json, logging, os, shutil, struct, subprocess, sys, zlib
from PIL import Image

log = logging.getLogger("bake_buttons")
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from render_sprite import SKIP, rect_bytes, tag  # noqa: E402


class Bits:
    def __init__(self, b, pos):
        self.b, self.p = b, pos * 8
    def u(self, n):
        v = 0
        for _ in range(n):
            v = (v << 1) | ((self.b[self.p >> 3] >> (7 - (self.p & 7))) & 1)
            self.p += 1
        return v
    def align(self):
        self.p = (self.p + 7) & ~7
    @property
    def byte(self):
        return self.p >> 3


def skip_matrix(b, pos):
    r = Bits(b, pos)
    if r.u(1):
        n = r.u(5); r.u(n); r.u(n)
    if r.u(1):
        n = r.u(5); r.u(n); r.u(n)
    n = r.u(5); r.u(n); r.u(n)
    r.align()
    return r.byte


def skip_cxform(b, pos):
    r = Bits(b, pos)
    add, mul = r.u(1), r.u(1)
    n = r.u(4)
    for _ in range(4 * (add + mul)):
        r.u(n)
    r.align()
    return r.byte


def display_list(body, start, end, upto):
    """-> {depth: {char, name, matrix(bytes)|None}} after `upto` ShowFrames of a sprite body."""
    dl, frames, p = {}, 0, start
    while p + 2 <= end and frames < upto:
        (h,) = struct.unpack_from("<H", body, p)
        code, ln = h >> 6, h & 0x3F
        p += 2
        if ln == 0x3F:
            (ln,) = struct.unpack_from("<I", body, p); p += 4
        q, e = p, p + ln
        if code == 1:
            frames += 1
        elif code in (26, 70):
            f1 = body[q]; q += 1
            f2 = 0
            if code == 70:
                f2 = body[q]; q += 1
            (depth,) = struct.unpack_from("<H", body, q); q += 2
            if code == 70 and (f2 & 0x08 or (f2 & 0x10 and f1 & 0x02)):
                q = body.index(b"\0", q) + 1
            ent = dl.get(depth, {"char": None, "name": None, "matrix": None}) if f1 & 1 else {"char": None, "name": None, "matrix": None}
            if f1 & 2:
                (ent["char"],) = struct.unpack_from("<H", body, q); q += 2
            if f1 & 4:
                m1 = skip_matrix(body, q); ent["matrix"] = bytes(body[q:m1]); q = m1
            if f1 & 8:
                q = skip_cxform(body, q)
            if f1 & 0x10:
                q += 2
            if f1 & 0x20:
                z = body.index(b"\0", q); ent["name"] = body[q:z].decode("utf-8", "replace")
            dl[depth] = ent
        elif code == 28:
            (depth,) = struct.unpack_from("<H", body, p)
            dl.pop(depth, None)
        p = e
    return dl


def find_sprite(body, pos, symbol):
    p, n = pos, len(body)
    while p + 2 <= n:
        (h,) = struct.unpack_from("<H", body, p)
        code, ln = h >> 6, h & 0x3F
        hdr = 2
        if ln == 0x3F:
            (ln,) = struct.unpack_from("<I", body, p + 2); hdr = 6
        if code == 39 and struct.unpack_from("<H", body, p + hdr)[0] == symbol:
            return p + hdr + 4, p + hdr + ln
        if code == 0:
            break
        p += hdr + ln
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for a in ("src", "ffdec", "scenes", "catalog", "out_root"):
        ap.add_argument(a)
    ap.add_argument("symbol", type=int); ap.add_argument("frame", type=int)
    ap.add_argument("--work", default="/tmp"); ap.add_argument("--zoom", type=float, default=1.5)
    ap.add_argument("--stage", default="853.4x480"); ap.add_argument("-v", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.v else logging.INFO, format="%(levelname)s %(message)s")
    scenes = json.load(open(a.scenes))["classes"]
    cat = json.load(open(a.catalog))
    cls = next((c for c in scenes.values() if c["symbol"] == a.symbol), None)
    fs = cls and cls["frame_scripts"].get(str(a.frame))
    targets = [h["target"] for h in (fs or {}).get("handlers", []) if h["event"] == "CLICK"]
    if not targets:
        log.error("no CLICK handlers at symbol %d frame %d", a.symbol, a.frame); return 2
    raw = open(a.src, "rb").read()
    body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3
    top = (5 + nb * 4 + 7) // 8 + 4
    sp = find_sprite(body, top, a.symbol)
    if not sp:
        log.error("sprite %d not found", a.symbol); return 2
    dl = display_list(body, sp[0], sp[1], a.frame)
    byname = {e["name"]: e for e in dl.values() if e["name"]}
    # definitions
    kept, p = [], top
    while p + 2 <= len(body):
        (h,) = struct.unpack_from("<H", body, p)
        code, ln, hdr = h >> 6, h & 0x3F, 2
        if ln == 0x3F:
            (ln,) = struct.unpack_from("<I", body, p + 2); hdr = 6
        if code == 0: break
        if code not in SKIP: kept.append(body[p:p + hdr + ln])
        p += hdr + ln
    segs, plan, f = [], [], 1
    for t in targets:
        e = byname.get(t)
        if not e or e["char"] is None:
            log.warning("target %s has no live instance at frame %d", t, a.frame); continue
        labels = {l[0]: l[1] for l in cat["sprites"].get(str(e["char"]), {}).get("labels", [])}
        over = labels.get("over") or (2 if cat["sprites"].get(str(e["char"]), {}).get("frames", 1) >= 2 else 1)
        up = labels.get("up", 1)
        n = max(over, up)
        flags = 0x02 | (0x04 if e["matrix"] else 0)
        place = struct.pack("<BH", flags, 1) + struct.pack("<H", e["char"]) + (e["matrix"] or b"")
        segs.append(tag(26, place) + tag(1, b"") * n + tag(28, struct.pack("<H", 1)))
        plan.append((t, f + up - 1, f + over - 1)); f += n
    sw, sh = map(float, a.stage.split("x"))
    out = bytearray(rect_bytes(int(sw * 20), int(sh * 20)) + struct.pack("<HH", 24 * 256, f - 1))
    out += tag(69, struct.pack("<I", 8)) + b"".join(kept) + b"".join(segs) + tag(0, b"")
    os.makedirs(a.work, exist_ok=True)
    swf = os.path.join(a.work, f"btn_{a.symbol}_{a.frame}.swf")
    open(swf, "wb").write(b"FWS" + bytes([32]) + struct.pack("<I", 8 + len(out)) + bytes(out))
    tmp = os.path.join(a.work, f"btn_{a.symbol}_{a.frame}_out"); shutil.rmtree(tmp, ignore_errors=True)
    want = sorted({x for _, u, o in plan for x in (u, o)})
    r = subprocess.run(["java", "-Xmx4g", "-jar", a.ffdec, "-zoom", str(a.zoom), "-ignorebackground", "-select", ",".join(map(str, want)),
                        "-export", "frame", tmp, swf], capture_output=True, text=True, env=dict(os.environ, JAVA_TOOL_OPTIONS=""))
    if r.returncode: log.error(r.stderr[-300:]); return 1
    png = {int(os.path.splitext(os.path.basename(x))[0]): x for x in glob.glob(os.path.join(tmp, "**", "*.png"), recursive=True)}
    od = os.path.join(a.out_root, "buttons"); os.makedirs(od, exist_ok=True)
    rows = []
    for t, u, o in plan:
        iu, io = Image.open(png[u]).convert("RGBA"), Image.open(png[o]).convert("RGBA")
        bb = [im.getchannel("A").point(lambda v: 255 if v > 16 else 0).getbbox() for im in (iu, io)]
        bb = [b for b in bb if b]
        if not bb:
            log.warning("target %s renders empty", t); continue
        x0, y0 = min(b[0] for b in bb), min(b[1] for b in bb); x1, y1 = max(b[2] for b in bb), max(b[3] for b in bb)
        fn = f"{a.symbol}_{a.frame}_{t}.png"
        io.crop((x0, y0, x1, y1)).save(os.path.join(od, fn))
        rows.append(f"{t}\t{x0}\t{y0}\t{x1 - x0}\t{y1 - y0}\t{fn}\t{x0}\t{y0}")
    open(os.path.join(od, f"{a.symbol}_{a.frame}.tsv"), "w").write("\n".join(rows) + "\n")
    os.remove(swf); shutil.rmtree(tmp, ignore_errors=True)
    log.info("symbol %d frame %d: %d/%d buttons -> %s", a.symbol, a.frame, len(rows), len(targets), od)
    return 0


if __name__ == "__main__":
    sys.exit(main())

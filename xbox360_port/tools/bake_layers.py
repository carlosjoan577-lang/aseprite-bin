#!/usr/bin/env python3
"""bake_layers.py - compose a UI sprite in a chosen state by rendering named child clips at chosen frames.

Flash scripts drive menu children with gotoAndStop(label) (MainScene.UpdateButtons/SetupBg/UpdateBorder...). ffdec cannot
set a nested clip's frame, so each child is rendered alone through a throw-away SWF (same trick as render_sprite.py),
positioned by its accumulated display-list matrix, and the layers are alpha-composited bottom to top.

Plan JSON: { "sprite": <symbol>, "frame": <parent frame>, "layers": [
    {"path": "bgs/prevbg", "frame": "ftc"},            # label or number; omit => frame 1
    {"path": "gameButtons/startftc", "frame": "selected"},
    {"path": "options", "hide": true} ] ,
  "default": "show"|"hide"   # children not listed: "show" at frame 1, or hidden }
Children are taken in depth order from the parent's display list at `frame`; a path "a/b" descends into child a's own
display list at its frame 1 (or the frame given by a "parents" entry {"a": N}).

Usage: python3 -I bake_layers.py <src.swf> <ffdec.jar> <catalog.json> <plan.json> <out.png> [--zoom 1] [--stage 1280x720] [--work dir]
"""
import argparse, glob, json, logging, os, shutil, struct, subprocess, sys, zlib
from PIL import Image

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from render_sprite import SKIP, rect_bytes, tag  # noqa: E402
from bake_buttons import Bits, find_sprite  # noqa: E402

log = logging.getLogger("bake_layers")


def read_matrix(b, pos):
    r = Bits(b, pos)
    sx = sy = 1.0; r0 = r1 = 0.0
    def fb(n):
        v = r.u(n)
        return (v - (1 << n) if v >> (n - 1) else v) / 65536.0
    def sb(n):
        v = r.u(n)
        return v - (1 << n) if v >> (n - 1) else v
    if r.u(1):
        n = r.u(5); sx = fb(n); sy = fb(n)
    if r.u(1):
        n = r.u(5); r0 = fb(n); r1 = fb(n)
    n = r.u(5); tx = sb(n) if n else 0; ty = sb(n) if n else 0
    r.align()
    return (sx, r0, r1, sy, tx, ty), r.byte


def mul(m, n):  # m applied after n (child n inside parent m)
    a, b, c, d, tx, ty = m; e, f, g, h, ux, uy = n
    return (a * e + c * f, b * e + d * f, a * g + c * h, b * g + d * h, a * ux + c * uy + tx, b * ux + d * uy + ty)


def write_matrix(m):
    a, b, c, d, tx, ty = m
    bits = []
    def put(v, n):
        bits.extend(((v & ((1 << n) - 1)) >> (n - 1 - i)) & 1 for i in range(n))
    def need(vals):
        n = 1
        while any(not (-(1 << (n - 1)) <= v < (1 << (n - 1))) for v in vals): n += 1
        return n
    fa, fd, fb_, fc = (int(round(x * 65536)) for x in (a, d, b, c))
    put(1, 1); n = need([fa, fd]); put(n, 5); put(fa, n); put(fd, n)
    put(1, 1); n = need([fb_, fc]); put(n, 5); put(fb_, n); put(fc, n)
    ti, tj = int(round(tx)), int(round(ty)); n = need([ti, tj]); put(n, 5); put(ti, n); put(tj, n)
    while len(bits) % 8: bits.append(0)
    return bytes(int("".join(map(str, bits[i:i + 8])), 2) for i in range(0, len(bits), 8))


def skip_cx(b, pos):
    r = Bits(b, pos); add, mulf = r.u(1), r.u(1); n = r.u(4)
    for _ in range(4 * (add + mulf)): r.u(n)
    r.align(); return r.byte


def dlist(body, start, end, upto):
    dl, frames, p = {}, 0, start
    while p + 2 <= end and frames < upto:
        (h,) = struct.unpack_from("<H", body, p); code, ln = h >> 6, h & 63; p += 2
        if ln == 63: (ln,) = struct.unpack_from("<I", body, p); p += 4
        q, e = p, p + ln
        if code == 1: frames += 1
        elif code in (26, 70):
            f1 = body[q]; q += 1; f2 = 0
            if code == 70: f2 = body[q]; q += 1
            (depth,) = struct.unpack_from("<H", body, q); q += 2
            if code == 70 and (f2 & 8 or (f2 & 0x10 and f1 & 2)): q = body.index(b"\0", q) + 1
            ent = dict(dl.get(depth, {})) if f1 & 1 else {}
            ent.setdefault("char", None); ent.setdefault("name", None); ent.setdefault("matrix", (1, 0, 0, 1, 0, 0))
            if f1 & 2: (ent["char"],) = struct.unpack_from("<H", body, q); q += 2
            if f1 & 4: ent["matrix"], q = read_matrix(body, q)
            if f1 & 8: q = skip_cx(body, q)
            if f1 & 0x10: q += 2
            if f1 & 0x20: ent["name"] = body[q:body.index(b"\0", q)].decode("utf-8", "replace")
            dl[depth] = ent
        elif code == 28:
            dl.pop(struct.unpack_from("<H", body, p)[0], None)
        p = e
    return dl


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    for a in ("src", "ffdec", "catalog", "plan", "out"): ap.add_argument(a)
    ap.add_argument("--zoom", type=float, default=1.0); ap.add_argument("--stage", default="1280x720")
    ap.add_argument("--work", default="/tmp"); ap.add_argument("-v", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.v else logging.INFO, format="%(levelname)s %(message)s")
    plan = json.load(open(a.plan)); cat = json.load(open(a.catalog))["sprites"]
    raw = open(a.src, "rb").read(); body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3; top = (5 + nb * 4 + 7) // 8 + 4
    def children(sym, frame):
        sp = find_sprite(body, top, sym)
        return sorted(dlist(body, sp[0], sp[1], frame).items())
    parents = plan.get("parents", {})
    layers = []  # (path, char, matrix, frame)
    for depth, e in children(plan["sprite"], plan["frame"]):
        name = e["name"] or f"_d{depth}"
        spec = next((l for l in plan["layers"] if l["path"] == name), None)
        nested = [l for l in plan["layers"] if l["path"].startswith(name + "/")]
        if nested:
            for d2, e2 in children(e["char"], int(parents.get(name, 1))):
                n2 = e2["name"] or f"_d{d2}"
                s2 = next((l for l in nested if l["path"] == f"{name}/{n2}"), None)
                if s2 is None and plan.get("default", "show") == "hide": continue
                if s2 and s2.get("hide"): continue
                layers.append((f"{name}/{n2}", e2["char"], mul(e["matrix"], e2["matrix"]), s2.get("frame", 1) if s2 else 1))
            if spec is None: continue
        if spec is None and plan.get("default", "show") == "hide": continue
        if spec and spec.get("hide"): continue
        if nested: continue
        layers.append((name, e["char"], e["matrix"], spec.get("frame", 1) if spec else 1))
    kept, p = [], top
    while p + 2 <= len(body):
        (h,) = struct.unpack_from("<H", body, p); code, ln, hdr = h >> 6, h & 63, 2
        if ln == 63: (ln,) = struct.unpack_from("<I", body, p + 2); hdr = 6
        if code == 0: break
        if code not in SKIP: kept.append(body[p:p + hdr + ln])
        p += hdr + ln
    segs, picks, f = [], [], 1
    for path, ch, m, fr in layers:
        labels = {l[0]: l[1] for l in cat.get(str(ch), {}).get("labels", [])}
        n = int(labels[fr]) if isinstance(fr, str) and fr in labels else (int(fr) if not isinstance(fr, str) else 1)
        n = max(1, min(n, cat.get(str(ch), {}).get("frames", 1) or 1))
        segs.append(tag(26, struct.pack("<BH", 0x06, 1) + struct.pack("<H", ch) + write_matrix(m)) + tag(1, b"") * n + tag(28, struct.pack("<H", 1)))
        picks.append((path, f + n - 1)); f += n
    sw, sh = map(float, a.stage.split("x"))
    out = bytearray(rect_bytes(int(sw * 20), int(sh * 20)) + struct.pack("<HH", 24 * 256, f - 1))
    out += tag(69, struct.pack("<I", 8)) + b"".join(kept) + b"".join(segs) + tag(0, b"")
    os.makedirs(a.work, exist_ok=True)
    swf = os.path.join(a.work, "layers.swf"); open(swf, "wb").write(b"FWS" + bytes([32]) + struct.pack("<I", 8 + len(out)) + bytes(out))
    tmp = os.path.join(a.work, "layers_out"); shutil.rmtree(tmp, ignore_errors=True)
    r = subprocess.run(["java", "-Xmx4g", "-jar", a.ffdec, "-zoom", str(a.zoom), "-ignorebackground", "-select", ",".join(str(x[1]) for x in picks),
                        "-export", "frame", tmp, swf], capture_output=True, text=True, env=dict(os.environ, JAVA_TOOL_OPTIONS=""))
    if r.returncode: log.error(r.stderr[-300:]); return 1
    png = {int(os.path.splitext(os.path.basename(x))[0]): x for x in glob.glob(os.path.join(tmp, "**", "*.png"), recursive=True)}
    canvas = None
    for path, fr in picks:
        im = Image.open(png[fr]).convert("RGBA")
        canvas = im if canvas is None else Image.alpha_composite(canvas, im)
        log.debug("layer %s", path)
    canvas.save(a.out)
    log.info("%d layers -> %s", len(picks), a.out)
    shutil.rmtree(tmp, ignore_errors=True); os.remove(swf)
    return 0


if __name__ == "__main__":
    sys.exit(main())

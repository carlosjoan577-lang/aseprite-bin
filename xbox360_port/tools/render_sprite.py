#!/usr/bin/env python3
"""render_sprite.py - render frames of one SWF character exactly as the stage would show it.

ffdec's "-export sprite" renders the *union of all content bounds* (e.g. 5523x4155 for a scene),
not the 853x480 viewport.  This tool builds a throw-away SWF that keeps every definition tag of
the source, sets the stage to the game's logical size, places the character at the origin and
holds N ShowFrame tags, then asks ffdec to export the main-timeline frames at zoom 1.5 (-> 1280x720).

Usage:
  python3 -I render_sprite.py <src.swf> <ffdec-cli.jar> <out_dir> <symbol> [--frames 1-5,767] [--stage 853.4x480]
                              [--zoom 1.5] [--work <dir>] [--catalog catalog.json] [-v]
Outputs <out_dir>/<symbol>/<n>.png (n = sprite frame number, 1-based).
"""
import argparse
import glob
import json
import logging
import os
import shutil
import struct
import subprocess
import sys
import zlib

log = logging.getLogger("render_sprite")
SKIP = {0, 1, 4, 5, 9, 12, 15, 18, 19, 26, 28, 41, 43, 45, 56, 59, 63, 64, 65, 69, 70, 72, 76, 77, 82, 86}


def parse_ranges(s, maxn):
    out = set()
    for part in s.split(","):
        part = part.strip()
        if not part:
            continue
        a, _, b = part.partition("-")
        lo = int(a) if a else 1
        hi = int(b) if b else maxn
        if "-" not in part:
            hi = lo
        out.update(range(max(lo, 1), min(hi, maxn) + 1))
    return sorted(out)


def rect_bytes(xmax, ymax):
    nbits = max(xmax, ymax).bit_length() + 1
    bits = f"{nbits:05b}" + "".join(format(v & ((1 << nbits) - 1), f"0{nbits}b") for v in (0, xmax, 0, ymax))
    bits += "0" * (-len(bits) % 8)
    return int(bits, 2).to_bytes(len(bits) // 8, "big")


def tag(code, body):
    if len(body) < 0x3F:
        return struct.pack("<H", code << 6 | len(body)) + body
    return struct.pack("<HI", code << 6 | 0x3F, len(body)) + body


def build_swf(src, symbol, nframes, stage, work):
    raw = open(src, "rb").read()
    body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3
    pos = (5 + nb * 4 + 7) // 8 + 4  # RECT + fps + framecount
    kept = []
    p, n = pos, len(body)
    while p + 2 <= n:
        (h,) = struct.unpack_from("<H", body, p)
        code, ln = h >> 6, h & 0x3F
        hdr = 2
        if ln == 0x3F:
            (ln,) = struct.unpack_from("<I", body, p + 2)
            hdr = 6
        if code == 0:
            break
        if code not in SKIP:
            kept.append(body[p:p + hdr + ln])
        p += hdr + ln
    out = bytearray()
    out += rect_bytes(int(stage[0] * 20), int(stage[1] * 20))
    out += struct.pack("<HH", 24 * 256, nframes)
    out += tag(69, struct.pack("<I", 0x08))  # FileAttributes: AS3
    out += b"".join(kept)
    out += tag(26, struct.pack("<BHH", 0x02, 1, symbol))
    out += tag(1, b"") * nframes
    out += tag(0, b"")
    swf = b"FWS" + bytes([32]) + struct.pack("<I", 8 + len(out)) + bytes(out)
    path = os.path.join(work, f"render_{symbol}.swf")
    open(path, "wb").write(swf)
    return path


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("src"); ap.add_argument("ffdec"); ap.add_argument("out_dir"); ap.add_argument("symbol", type=int)
    ap.add_argument("--frames", default="1-")
    ap.add_argument("--stage", default="853.4x480")
    ap.add_argument("--zoom", type=float, default=1.5)
    ap.add_argument("--work", default="/tmp")
    ap.add_argument("--catalog", help="catalog.json from swf_scan.py (gives the sprite frame count)")
    ap.add_argument("--nframes", type=int, help="override sprite frame count")
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(levelname)s %(message)s")
    nframes = a.nframes
    if nframes is None and a.catalog:
        nframes = json.load(open(a.catalog))["sprites"].get(str(a.symbol), {}).get("frames")
    if not nframes:
        log.error("unknown frame count for symbol %d (pass --catalog or --nframes)", a.symbol)
        return 2
    sw, _, sh = a.stage.partition("x")
    frames = parse_ranges(a.frames, nframes)
    os.makedirs(a.work, exist_ok=True)
    swf = build_swf(a.src, a.symbol, nframes, (float(sw), float(sh)), a.work)
    tmp = os.path.join(a.work, f"render_{a.symbol}_out")
    shutil.rmtree(tmp, ignore_errors=True)
    sel = ",".join(map(str, frames))
    cmd = ["java", "-Xmx4g", "-jar", a.ffdec, "-zoom", str(a.zoom), "-ignorebackground", "-select", sel,
           "-export", "frame", tmp, swf]
    log.info("ffdec: %d of %d frames", len(frames), nframes)
    r = subprocess.run(cmd, capture_output=True, text=True, env=dict(os.environ, JAVA_TOOL_OPTIONS=""))
    if r.returncode != 0:
        log.error("ffdec failed: %s", r.stderr[-400:])
        return 1
    pngs = sorted(glob.glob(os.path.join(tmp, "**", "*.png"), recursive=True), key=lambda f: int(os.path.splitext(os.path.basename(f))[0]))
    dst = os.path.join(a.out_dir, str(a.symbol))
    os.makedirs(dst, exist_ok=True)
    for f in pngs:
        shutil.move(f, os.path.join(dst, os.path.basename(f)))
    os.remove(swf)
    shutil.rmtree(tmp, ignore_errors=True)
    log.info("symbol %d: %d PNG -> %s", a.symbol, len(pngs), dst)
    return 0 if len(pngs) == len(frames) else 1


if __name__ == "__main__":
    sys.exit(main())

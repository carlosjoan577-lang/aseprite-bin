#!/usr/bin/env python3
"""bake_audio.py - MP3 (stream + DefineSound) -> 16-bit PCM WAV for the Xenon audio streamer.

Output is little-endian RIFF/WAVE on purpose: the runtime's WavReader byte-swaps the
sample payload on big-endian hosts (Xenon) while streaming, so one baked file serves
both the Linux dev build and the console build.

Rate policy (512 MB budget; audio is streamed from storage, never resident):
  default 32000 Hz, channel count preserved.  Override with --rate.
XMA is NOT produced here: it needs the XSDK encoder (xma2encode), see PORT_ARCHITECTURE.md.

Usage: python3 -I bake_audio.py <extracted_assets/HenryX> <out_dir> [--rate 32000] [-j 3] [-v]
Exit code: 0 ok, 1 some files failed, 2 bad input.
"""
import argparse
import concurrent.futures as cf
import logging
import os
import shutil
import subprocess
import sys

log = logging.getLogger("bake_audio")


def convert(job):
    src, dst, rate = job
    if os.path.exists(dst) and os.path.getmtime(dst) >= os.path.getmtime(src):
        return src, True, "cached"
    cmd = ["ffmpeg", "-nostdin", "-v", "error", "-y", "-i", src, "-ar", str(rate), "-c:a", "pcm_s16le", dst]
    r = subprocess.run(cmd, capture_output=True, text=True)
    return src, r.returncode == 0, r.stderr.strip()


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("game_dir")
    ap.add_argument("out_dir")
    ap.add_argument("--rate", type=int, default=32000)
    ap.add_argument("-j", "--jobs", type=int, default=3)
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(levelname)s %(message)s")
    if not shutil.which("ffmpeg"):
        log.error("ffmpeg not found")
        return 2
    jobs = []
    for sub, tag in (("catalog/streams", "stream"), ("media/sounds", "snd")):
        d = os.path.join(a.game_dir, sub)
        if not os.path.isdir(d):
            continue
        for r, _, fs in os.walk(d):
            for f in sorted(fs):
                if f.lower().endswith(".mp3"):
                    out = os.path.join(a.out_dir, tag)
                    os.makedirs(out, exist_ok=True)
                    jobs.append((os.path.join(r, f), os.path.join(out, os.path.splitext(f)[0] + ".wav"), a.rate))
    if not jobs:
        log.error("no mp3 under %s", a.game_dir)
        return 2
    bad = 0
    with cf.ThreadPoolExecutor(a.jobs) as ex:
        for src, ok, msg in ex.map(convert, jobs):
            if not ok:
                bad += 1
                log.warning("FAIL %s: %s", src, msg)
            else:
                log.debug("ok %s %s", src, msg)
    log.info("%s: %d files, %d failed -> %s", os.path.basename(a.game_dir.rstrip("/")), len(jobs), bad, a.out_dir)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())

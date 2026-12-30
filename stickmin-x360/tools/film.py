#!/usr/bin/env python3
"""Turns videos into the films the console plays when a button of the menu offers a reward.

  film.py VIDEO... -o ads/ [--height 360] [--fps 24] [--seconds 60]

Needs ffmpeg, numpy and etcpak. Copy the .sdv files to the folder ads next to default.xex; the title picks one at
random. A film of 640x360 at 24 pictures a second takes 2.9 MB a second. Exit codes: 0 all done, 1 some failed, 2 wrong
arguments."""
import argparse, json, logging, os, struct, subprocess, sys

import etcpak
import numpy as np

log = logging.getLogger("film")


def convert(path, out, height, fps, seconds):
    info = json.loads(subprocess.run(["ffprobe", "-v", "error", "-show_entries", "stream=codec_type,width,height", "-of", "json", path],
                                     check=True, capture_output=True).stdout)["streams"]
    video = next((s for s in info if s["codec_type"] == "video"), None)
    if not video:
        raise ValueError("no picture in it")
    # the console shows 16:9; other shapes keep theirs, with black around
    h = height // 4 * 4
    w = min(1280, max(16, round(h * video["width"] / video["height"] / 4) * 4))
    if w > h * 2.4:
        w, h = 1280 if h > 533 else round(h * 16 / 9 / 4) * 4, h
    samples = 48000 // fps
    size = w * h // 2
    record = (size + samples * 4 + 31) & ~31
    limit = ["-t", str(seconds)] if seconds else []
    pcm = b""
    if any(s["codec_type"] == "audio" for s in info):
        pcm = subprocess.run(["ffmpeg", "-v", "error", "-i", path, *limit, "-vn", "-f", "s16be", "-ac", "2", "-ar", "48000", "-"], check=True, capture_output=True).stdout
    scale = f"fps={fps},scale={w}:{h}:force_original_aspect_ratio=decrease,pad={w}:{h}:(ow-iw)/2:(oh-ih)/2,setsar=1"
    source = subprocess.Popen(["ffmpeg", "-v", "error", "-i", path, *limit, "-an", "-vf", scale, "-f", "rawvideo", "-pix_fmt", "rgba", "-"], stdout=subprocess.PIPE)
    count = 0
    with open(out + ".part", "wb") as f:
        f.write(b"\0" * 32)
        while len(frame := source.stdout.read(w * h * 4)) == w * h * 4:
            sound = pcm[count * samples * 4:(count + 1) * samples * 4].ljust(samples * 4, b"\0")
            f.write((etcpak.compress_bc1(np.frombuffer(frame, np.uint8).tobytes(), w, h) + sound).ljust(record, b"\0"))
            count += 1
        f.seek(0)
        f.write(struct.pack(">4s4I", b"SDV1", w, h, samples, count))
    if source.wait() or not count:
        os.remove(out + ".part")
        raise ValueError("ffmpeg could not read the pictures")
    os.replace(out + ".part", out)
    log.info("%s: %dx%d, %d pictures, %.1f s, %.1f MB", out, w, h, count, count / fps, os.path.getsize(out) / 1e6)


def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("videos", nargs="+")
    a.add_argument("-o", "--output", default="ads", help="folder for the films (default: ads)")
    a.add_argument("--height", type=int, default=360, help="lines of the picture, 144 to 720 (default: 360)")
    a.add_argument("--fps", type=int, default=24, choices=(24, 25, 30))
    a.add_argument("--seconds", type=float, default=60, help="cut films longer than this; 0 keeps all (default: 60)")
    a.add_argument("-v", "--verbose", action="store_true")
    a = a.parse_args()
    if not 144 <= a.height <= 720:
        print("--height must be 144 to 720", file=sys.stderr)
        return 2
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(message)s")
    os.makedirs(a.output, exist_ok=True)
    bad = 0
    for v in a.videos:
        try:
            convert(v, os.path.join(a.output, os.path.splitext(os.path.basename(v))[0] + ".sdv"), a.height, a.fps, a.seconds)
        except (ValueError, OSError, subprocess.CalledProcessError) as e:
            log.error("%s: %s", v, e)
            bad = 1
    return bad


if __name__ == "__main__":
    sys.exit(main())

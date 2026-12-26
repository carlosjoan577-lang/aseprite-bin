#!/usr/bin/env python3
"""swf_scan.py - catalogue a SWF and extract its timeline stream audio.

ffdec exports DefineSound only; this tool additionally rebuilds the MP3 stream
carried by SoundStreamHead/SoundStreamBlock inside each DefineSprite (or the
root timeline) and writes a JSON catalogue (fps, stage, sprites, frame labels,
symbol->class names, stream/ABC stats) that the port's asset baker consumes.

Usage:
    python3 -I swf_scan.py <in.swf> <out_dir> [-v]
Exit code: 0 ok, 2 unsupported/corrupt input.
"""
import argparse
import json
import logging
import os
import struct
import sys
import zlib

log = logging.getLogger("swf_scan")

TAG_END, TAG_SHOWFRAME = 0, 1
TAG_DEFINESPRITE = 39
TAG_FRAMELABEL = 43
TAG_SOUNDSTREAMHEAD, TAG_SOUNDSTREAMBLOCK, TAG_SOUNDSTREAMHEAD2 = 18, 19, 45
TAG_DEFINESOUND, TAG_STARTSOUND = 14, 15
TAG_SYMBOLCLASS = 76
TAG_DOABC, TAG_DOABC2 = 72, 82
TAG_PLACEOBJECT2, TAG_PLACEOBJECT3 = 26, 70
TAG_DEFINESCENEANDFRAMELABELDATA = 86

SND_FORMATS = {0: "PCM-native", 1: "ADPCM", 2: "MP3", 3: "PCM-LE", 4: "Nelly16", 5: "Nelly8", 6: "Nelly", 11: "Speex"}


def load_swf(path):
    raw = open(path, "rb").read()
    sig, ver = raw[:3], raw[3]
    if sig == b"FWS":
        body = raw[8:]
    elif sig == b"CWS":
        body = zlib.decompress(raw[8:])
    else:
        raise ValueError("unsupported signature %r (ZWS/LZMA not handled)" % sig)
    return ver, body


def parse_rect(buf):
    nbits = buf[0] >> 3
    total = 5 + nbits * 4
    nbytes = (total + 7) // 8
    bits = int.from_bytes(buf[:nbytes], "big")
    bits >>= nbytes * 8 - total
    vals = []
    for i in range(4):
        shift = nbits * (3 - i)
        v = (bits >> shift) & ((1 << nbits) - 1)
        if v & (1 << (nbits - 1)):
            v -= 1 << nbits
        vals.append(v)
    return vals, nbytes  # twips: xmin,xmax,ymin,ymax


def iter_tags(buf, pos, end):
    while pos + 2 <= end:
        (hdr,) = struct.unpack_from("<H", buf, pos)
        code, ln = hdr >> 6, hdr & 0x3F
        pos += 2
        if ln == 0x3F:
            (ln,) = struct.unpack_from("<I", buf, pos)
            pos += 4
        yield code, pos, ln
        pos += ln
        if code == TAG_END:
            return


def cstr(buf, pos, end):
    z = buf.index(b"\0", pos, end)
    return buf[pos:z].decode("utf-8", "replace"), z + 1


class Timeline:
    def __init__(self, cid):
        self.cid = cid
        self.frames = 0
        self.labels = []
        self.stream_head = None
        self.stream_chunks = []
        self.stream_samples = 0
        self.places = set()
        self.start_sounds = []
        self.abc_frames = 0


def scan(buf, pos, end, tl, state):
    for code, p, ln in iter_tags(buf, pos, end):
        if code == TAG_SHOWFRAME:
            tl.frames += 1
        elif code == TAG_FRAMELABEL:
            name, _ = cstr(buf, p, p + ln)
            tl.labels.append((name, tl.frames + 1))
        elif code == TAG_DEFINESPRITE:
            cid, nframes = struct.unpack_from("<HH", buf, p)
            sub = Timeline(cid)
            scan(buf, p + 4, p + ln, sub, state)
            sub.frames = max(sub.frames, 0)
            state["sprites"][cid] = sub
        elif code in (TAG_SOUNDSTREAMHEAD, TAG_SOUNDSTREAMHEAD2):
            fl = buf[p + 1]
            comp = fl >> 4
            srate = (5512, 11025, 22050, 44100)[(fl >> 2) & 3]
            tl.stream_head = {
                "format": SND_FORMATS.get(comp, str(comp)),
                "rate": srate,
                "bits": 16 if fl & 2 else 8,
                "channels": 2 if fl & 1 else 1,
                "samples_per_block": struct.unpack_from("<H", buf, p + 2)[0],
                "latency_seek": struct.unpack_from("<h", buf, p + 4)[0] if comp == 2 and ln >= 6 else 0,
            }
        elif code == TAG_SOUNDSTREAMBLOCK and tl.stream_head is not None:
            if tl.stream_head["format"] == "MP3" and ln >= 4:
                samples, seek = struct.unpack_from("<Hh", buf, p)
                tl.stream_samples += samples
                tl.stream_chunks.append(bytes(buf[p + 4:p + ln]))
            else:
                tl.stream_chunks.append(bytes(buf[p:p + ln]))
        elif code in (TAG_PLACEOBJECT2, TAG_PLACEOBJECT3):
            fl = buf[p]
            q = p + 1
            if code == TAG_PLACEOBJECT3:
                q += 1
            q += 2  # depth
            if fl & 0x02:
                (cid,) = struct.unpack_from("<H", buf, q)
                tl.places.add(cid)
        elif code == TAG_STARTSOUND:
            (sid,) = struct.unpack_from("<H", buf, p)
            tl.start_sounds.append((sid, tl.frames + 1))
        elif code == TAG_DEFINESOUND:
            sid = struct.unpack_from("<H", buf, p)[0]
            fl = buf[p + 2]
            (ns,) = struct.unpack_from("<I", buf, p + 3)
            state["sounds"][sid] = {
                "format": SND_FORMATS.get(fl >> 4, str(fl >> 4)),
                "rate": (5512, 11025, 22050, 44100)[(fl >> 2) & 3],
                "bits": 16 if fl & 2 else 8,
                "channels": 2 if fl & 1 else 1,
                "samples": ns,
            }
        elif code == TAG_SYMBOLCLASS:
            (n,) = struct.unpack_from("<H", buf, p)
            q = p + 2
            for _ in range(n):
                (cid,) = struct.unpack_from("<H", buf, q)
                name, q = cstr(buf, q + 2, p + ln)
                state["symbols"][cid] = name
        elif code in (TAG_DOABC, TAG_DOABC2):
            tl.abc_frames += 1
            state["abc_blocks"] += 1


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("swf")
    ap.add_argument("out_dir")
    ap.add_argument("-v", "--verbose", action="store_true")
    ap.add_argument("--min-stream-bytes", type=int, default=64, help="skip streams smaller than this")
    a = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if a.verbose else logging.INFO, format="%(levelname)s %(message)s")

    try:
        ver, buf = load_swf(a.swf)
        rect, n = parse_rect(buf)
    except Exception as e:
        log.error("cannot read %s: %s", a.swf, e)
        return 2
    fps = struct.unpack_from("<H", buf, n)[0] / 256.0
    (nframes,) = struct.unpack_from("<H", buf, n + 2)
    state = {"sprites": {}, "sounds": {}, "symbols": {}, "abc_blocks": 0}
    root = Timeline(0)
    scan(buf, n + 4, len(buf), root, state)

    os.makedirs(os.path.join(a.out_dir, "streams"), exist_ok=True)
    written = 0
    cat = {
        "file": os.path.basename(a.swf), "swf_version": ver, "fps": fps,
        "stage_px": [(rect[1] - rect[0]) // 20, (rect[3] - rect[2]) // 20],
        "root_frames": root.frames, "abc_blocks": state["abc_blocks"],
        "sounds": {str(k): v for k, v in state["sounds"].items()},
        "symbols": {str(k): v for k, v in state["symbols"].items()},
        "root_labels": root.labels, "sprites": {},
    }
    for cid in sorted(state["sprites"]):
        s = state["sprites"][cid]
        e = {"frames": s.frames, "labels": s.labels, "children": sorted(s.places)}
        if s.start_sounds:
            e["start_sounds"] = s.start_sounds
        if s.stream_head:
            data = b"".join(s.stream_chunks)
            e["stream"] = dict(s.stream_head, bytes=len(data), samples=s.stream_samples,
                               seconds=round(s.stream_samples / s.stream_head["rate"], 3) if s.stream_samples else 0)
            if s.stream_head["format"] == "MP3" and len(data) >= a.min_stream_bytes:
                fn = "sprite_%05d.mp3" % cid
                with open(os.path.join(a.out_dir, "streams", fn), "wb") as f:
                    f.write(data)
                e["stream"]["file"] = fn
                written += 1
        cat["sprites"][str(cid)] = e
    with open(os.path.join(a.out_dir, "catalog.json"), "w") as f:
        json.dump(cat, f, indent=1)
    log.info("%s: v%d %.1ffps %sx%s root_frames=%d sprites=%d streams_written=%d symbols=%d abc=%d",
             cat["file"], ver, fps, *cat["stage_px"], root.frames, len(cat["sprites"]), written,
             len(cat["symbols"]), state["abc_blocks"])
    return 0


if __name__ == "__main__":
    sys.exit(main())

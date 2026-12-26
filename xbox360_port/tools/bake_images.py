#!/usr/bin/env python3
"""bake_images.py - export every bitmap character of a SWF as <out>/<id>.png (straight alpha), parsed natively (no ffdec).
Handles DefineBits+JPEGTables (6/8), JPEG2 (21), JPEG3 (35), JPEG4 (90), Lossless (20) and Lossless2 (36).
Usage: python3 -I bake_images.py <swf> <out_dir>"""
import io, os, struct, sys, zlib
from PIL import Image

def tags(swf):
    raw = open(swf, "rb").read(); body = zlib.decompress(raw[8:]) if raw[:3] == b"CWS" else raw[8:]
    nb = body[0] >> 3; p = (5 + nb * 4 + 7) // 8 + 4
    while p + 2 <= len(body):
        h = struct.unpack_from("<H", body, p)[0]; code, ln, hd = h >> 6, h & 63, 2
        if ln == 63: ln = struct.unpack_from("<I", body, p + 2)[0]; hd = 6
        yield code, body[p + hd:p + hd + ln]
        if code == 0: break
        p += hd + ln

def strip(j):  # old SWFs prefix JPEG data with FFD9 FFD8
    return j[4:] if j[:4] == b"\xff\xd9\xff\xd8" else j

def lossless(d, alpha):
    cid, fmt, w, h = struct.unpack_from("<HBHH", d, 0); p = 7
    n = 0
    if fmt == 3: n = d[p] + 1; p += 1
    z = zlib.decompress(d[p:]); img = Image.new("RGBA", (w, h))
    px = img.load()
    if fmt == 3:
        pal = [tuple(z[i * (4 if alpha else 3):i * (4 if alpha else 3) + (4 if alpha else 3)]) for i in range(n)]
        pal = [(c[0], c[1], c[2], c[3] if alpha else 255) for c in pal]; o = n * (4 if alpha else 3); stride = (w + 3) & ~3
        for y in range(h):
            for x in range(w): px[x, y] = pal[z[o + y * stride + x]] if z[o + y * stride + x] < n else (0, 0, 0, 0)
    elif fmt == 5:
        for y in range(h):
            for x in range(w):
                i = (y * w + x) * 4
                if alpha:
                    a, r, g, b = z[i:i + 4]
                    if a: r, g, b = min(255, r * 255 // a), min(255, g * 255 // a), min(255, b * 255 // a)  # premultiplied -> straight
                    px[x, y] = (r, g, b, a)
                else: px[x, y] = (z[i + 1], z[i + 2], z[i + 3], 255)
    else:
        raise ValueError("lossless format %d" % fmt)
    return cid, img

def main():
    swf, out = sys.argv[1], sys.argv[2]; os.makedirs(out, exist_ok=True); jt = b""; n = 0
    for code, d in tags(swf):
        try:
            if code == 8: jt = d; continue
            if code == 6: cid = struct.unpack_from("<H", d, 0)[0]; img = Image.open(io.BytesIO(jt[:-2] + strip(d[2:])[2:] if jt else strip(d[2:]))).convert("RGBA")
            elif code == 21: cid = struct.unpack_from("<H", d, 0)[0]; img = Image.open(io.BytesIO(strip(d[2:]))).convert("RGBA")
            elif code in (35, 90):
                cid, off = struct.unpack_from("<HI", d, 0); q = 6 + (4 if code == 90 else 0)
                img = Image.open(io.BytesIO(strip(d[q:q + off]))).convert("RGBA")
                a = zlib.decompress(d[q + off:])
                if len(a) >= img.width * img.height: img.putalpha(Image.frombytes("L", img.size, a[:img.width * img.height]))
            elif code in (20, 36): cid, img = lossless(d, code == 36)
            else: continue
            img.save(os.path.join(out, "%d.png" % cid)); n += 1
        except Exception as e:
            sys.stderr.write("tag %d: %r\n" % (code, e))
    print(n, "images ->", out)

if __name__ == "__main__":
    main()

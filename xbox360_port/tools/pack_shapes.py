#!/usr/bin/env python3
"""pack_shapes.py - shrink the baked data without changing a single coordinate: shapes.hvg version 2 -> 3, timeline.htl -> deflated.

Version 3 (all BE): 'HVG1' u32 version=3, shapeCount, paintCount, morphTableOffset, blockCount, frontBytes (all but the blocks)
  paintOffsets[] and paints as in version 2 | shapeIndex[]: u16 id, u16 place in its block, f32 bounds[4], u32 block
  blocks[]: u32 offset, u32 packed bytes, u32 unpacked bytes | morph table as in version 2 | the blocks, raw deflate of:
    u32 nv, u32 ni, u8 indexBytes, u8 0, u16 shapes
    vertices of the block in planes: x low bytes, x high, y low, y high (difference to the vertex before, zigzag)
    indices in planes, low byte first: a - last a, b - last c, c - b (zigzag, 24 bits)
    per shape u16 parts, per part the 32 header bytes of version 2, u16 vertices from, u16 indices from (0: the next new list, else how many
    lists back the same one is)
Shapes that are neighbours in the file, mostly frames of one animation, share a block. Every block is unpacked again and compared.
Timeline: 'HTZ1' u32 unpacked bytes, raw deflate of the HTL1 file.
Usage: pack_shapes.py <in.hvg|in.htl> <out> [--block KB] [-j N]
"""
import argparse, multiprocessing as mp, os, struct, sys, zlib
import numpy as np

def deflate(b):
    c = zlib.compressobj(9, zlib.DEFLATED, -15, 9); return c.compress(b) + c.flush()
def zig(d): return ((d << 1) ^ (d >> 31)).astype(np.uint32)
def zag(z): return (z >> 1).astype(np.int64) ^ -(z & 1).astype(np.int64)
def planes(z, n): return b"".join(((z >> (8 * k)) & 255).astype(np.uint8).tobytes() for k in range(n))

def pack_block(blobs):
    head, vs, ix, sv, si = bytearray(), [], [], {}, {}
    for b in blobs:
        n, = struct.unpack_from(">I", b, 0); o = 4; head += struct.pack(">H", n)
        for _ in range(n):
            vc, ic, fl = struct.unpack_from(">III", b, o + 8); head += b[o:o + 32]; o += 32
            v = b[o:o + vc * 4]; o += vc * 4; w = 4 if fl & 1 else 2; i = b[o:o + ic * w]; o += ic * w
            if ic % 3: raise ValueError("not triangles")
            for data, seen, new in ((v, sv, vs), ((w, i), si, ix)):
                at = len(seen) - seen[data] if data in seen else 0; head += struct.pack(">H", at)
                if not at: seen[data] = len(seen); new.append(data)
        if o != len(b): raise ValueError("shape length")
    d = []
    for v in vs:
        q = np.frombuffer(v, ">i2").reshape(-1, 2).astype(np.int32); q = np.diff(q, axis=0, prepend=np.zeros((1, 2), np.int32)); d.append(zig(((q + 32768) & 0xFFFF) - 32768))
    d = np.concatenate(d) if d else np.zeros((0, 2), np.uint32); e = []
    for w, i in ix:
        t = np.frombuffer(i, ">u4" if w == 4 else ">u2").reshape(-1, 3).astype(np.int32); p = np.vstack([np.zeros((1, 3), np.int32), t[:-1]])
        e.append(zig(np.stack([t[:, 0] - p[:, 0], t[:, 1] - p[:, 2], t[:, 2] - t[:, 1]], 1)).reshape(-1))
    e = np.concatenate(e) if e else np.zeros(0, np.uint32); nb = 3 if len(e) and e.max() > 0xFFFF else 2
    if len(e) and e.max() > 0xFFFFFF: raise ValueError("too many vertices")
    raw = struct.pack(">IIBBH", len(d), len(e), nb, 0, len(blobs)) + planes(d[:, 0], 2) + planes(d[:, 1], 2) + planes(e, nb) + bytes(head)
    out = deflate(raw)
    if unpack_block(zlib.decompress(out, -15)) != blobs: raise ValueError("block does not come back the same")
    return out, len(raw)

def unpack_block(r):
    nv, ni, nb, _, ns = struct.unpack_from(">IIBBH", r, 0); o = 12
    def plane(n, k):
        nonlocal o; z = np.zeros(n, np.uint32)
        for s in range(k): z |= np.frombuffer(r, np.uint8, n, o).astype(np.uint32) << (8 * s); o += n
        return zag(z)
    x, y, e = plane(nv, 2), plane(nv, 2), plane(ni, nb); out, V, I, av, ai = [], [], [], 0, 0
    for _ in range(ns):
        n, = struct.unpack_from(">H", r, o); o += 2; b = bytearray(struct.pack(">I", n))
        for _ in range(n):
            h = r[o:o + 32]; fv, fi = struct.unpack_from(">HH", r, o + 32); o += 36; vc, ic, fl = struct.unpack_from(">III", h, 8)
            if not fv:
                V.append(np.stack([np.cumsum(x[av:av + vc]), np.cumsum(y[av:av + vc])], 1).astype(np.uint16).astype(">u2").tobytes()); av += vc
            if not fi:
                t = e[ai:ai + ic].reshape(-1, 3); ai += ic; a = np.cumsum(t[:, 0]); c = np.cumsum(t[:, 1] + t[:, 2])
                I.append(np.stack([a, c - t[:, 2], c], 1).astype(">u4" if fl & 1 else ">u2").tobytes())
            b += h + V[-1 if not fv else len(V) - fv] + I[-1 if not fi else len(I) - fi]
        out.append(bytes(b))
    return out

_f = None
def _open(path): global _f; _f = open(path, "rb")
def _work(offs):
    _f.seek(offs[0]); b = _f.read(offs[-1] - offs[0]); return pack_block([b[p - offs[0]:q - offs[0]] for p, q in zip(offs, offs[1:])])

def pack_hvg(src, dst, block, jobs):
    with open(src, "rb") as f:
        magic, ver, ns, np_, mo = struct.unpack(">4sIIII", f.read(20))
        if magic != b"HVG1" or ver != 2: raise SystemExit(f"{src}: not a version 2 pack")
        po = struct.unpack(f">{np_}I", f.read(4 * np_)); idx = [struct.unpack(">HH4fI", f.read(24)) for _ in range(ns)]
        first = min(e[6] for e in idx); at = f.tell(); paints = f.read(first - at); f.seek(mo); morph = f.read()
    order = sorted(range(ns), key=lambda k: idx[k][6]); offs = [idx[k][6] for k in order] + [mo]; groups, g = [], [0]
    for k in range(1, ns):
        if offs[k + 1] - offs[g[0]] > block: groups.append(g); g = []
        g.append(k)
    groups.append(g); where = {}
    for n, g in enumerate(groups):
        for p, k in enumerate(g): where[order[k]] = (p, n)
    front = 28 + 4 * np_ + 24 * ns + 12 * len(groups); shift = front - at; mo2 = front + len(paints); at = mo2 + len(morph); total = at
    with mp.Pool(jobs, _open, (src,)) as pool, open(dst + ".part", "wb") as f:
        f.seek(at); table = []
        for out, raw in pool.imap(_work, [[offs[k] for k in g] + [offs[g[-1] + 1]] for g in groups], 16):
            f.write(out); table.append((at, len(out), raw)); at += len(out)
        f.seek(0); f.write(struct.pack(">4sIIIIII", b"HVG1", 3, ns, np_, mo2, len(groups), total) + struct.pack(f">{np_}I", *(p + shift for p in po)))
        for k, e in enumerate(idx): f.write(struct.pack(">HH4fI", e[0], where[k][0], *e[2:6], where[k][1]))
        for t in table: f.write(struct.pack(">III", *t))
        f.write(paints + morph)
    os.replace(dst + ".part", dst)

def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("src"); a.add_argument("dst"); a.add_argument("--block", type=int, default=64, help="unpacked KB per block (default 64)"); a.add_argument("-j", type=int, default=os.cpu_count())
    a = a.parse_args()
    if a.src.endswith(".htl"):
        b = open(a.src, "rb").read()
        if b[:4] != b"HTL1": raise SystemExit(f"{a.src}: not a timeline")
        z = deflate(b); assert zlib.decompress(z, -15) == b
        with open(a.dst, "wb") as f: f.write(b"HTZ1" + struct.pack(">I", len(b)) + z)
    else: pack_hvg(a.src, a.dst, a.block << 10, a.j)
    print(f"{a.src}: {os.path.getsize(a.src) / 1e6:.1f} -> {os.path.getsize(a.dst) / 1e6:.1f} MB")

if __name__ == "__main__": main()

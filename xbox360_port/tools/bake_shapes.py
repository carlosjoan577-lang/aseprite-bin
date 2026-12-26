#!/usr/bin/env python3
"""bake_shapes.py - tessellate every DefineShape of a SWF into a big-endian mesh pack (HVG1) for the GPU renderer.

Layout (all BE): 'HVG1' u32 version=2, u32 shapeCount, u32 paintCount, u32 morphTableOffset
  morph table (at offset): u32 n, n x (u16 char, u16 ratio, u16 shapeId, u16 pad) - shapeId >= 40000 are baked morph steps (48 per morph)
  paintOffsets[paintCount] u32 (from file start)           paints = gradient / bitmap fill descriptors
  paint : u8 type(1 linear,2 radial,3 focal,4 bitmap) u8 spread u8 interp u8 nstops | f32 matrix[6] (twips) | f32 focal |
          u16 bitmapId u8 repeat u8 smooth | stops: nstops x (u8 ratio, u8 r,g,b,a)
  shapeIndex[shapeCount]: u16 id, u16 pad, f32 xmin,ymin,xmax,ymax (twips), u32 offset
  shape : u32 partCount | parts: u8 kind(0 fill,1 line) u8 fillType(0 solid,1 paint) u16 paintIndex | u8 r,g,b,a |
          u32 vcount u32 icount u32 flags(bit0: u32 indices) | f32 ox,oy,scale | s16 q[2*vcount] (v = o + (q+32768)*scale) | u16|u32 i[icount]
Coordinates are twips in the shape's local space (y down). Usage: bake_shapes.py <swf> <out.hvg> [-j N] [-v]
"""
import array, argparse, logging, multiprocessing as mp, os, struct, sys, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import swfshape, swfextra

log = logging.getLogger("bake_shapes")

MORPH_STEPS = 48
SYNTH_BASE = 40000

def parts_of(sh):
    return ordered_parts(swfshape.tessellate(sh))

def ordered_parts(t):
    # Flash paints each style-change group (fills, then strokes) in sequence; later groups cover earlier strokes.
    items = [(it.get("group", 0), kind, it) for kind, lst in ((0, t["fills"]), (1, t["lines"])) for it in lst if len(it["tris"])]
    items.sort(key=lambda x: (x[0], x[1]))
    return [(k, it["def"], array.array("d", it["tris"].v), array.array("I", it["tris"].i)) for _, k, it in items]  # lists would take 10 GB for a whole game

def work(args):
    swf, lo, hi = args
    items = list(swfshape.iter_shapes(swf))[lo:hi]
    res = []
    for code, body, pos, ts, tl in items:
        sid = struct.unpack_from("<H", body, pos)[0]
        try:
            sh = swfshape.parse_shape(body, pos, code); parts = ordered_parts(swfshape.tessellate(sh))
            res.append((sid, sh["bounds"], parts, None))
        except Exception as e:
            res.append((sid, [0, 0, 0, 0], [], repr(e)))
    return res

def write_pack(out, shapes, morph_table):
    """shapes: [(id, bounds, parts, err)] -> HVG v2 file."""
    paints, pidx = [], {}
    def paint_index(d):
        if d is None or d["type"] == "solid": return 0xFFFF
        key = repr(d)
        if key not in pidx:
            pidx[key] = len(paints)
            t = {"linear": 1, "radial": 2, "focal": 3, "bitmap": 4}[d["type"]]
            m = d["matrix"]; stops = d.get("stops", [])
            b = struct.pack(">BBBB", t, d.get("spread", 0), d.get("interp", 0), len(stops)) + struct.pack(">6f", *m) + struct.pack(">f", d.get("focal", 0.0))
            b += struct.pack(">HBB", d.get("id", 0xFFFF), int(d.get("repeat", 0)), int(d.get("smooth", 0)))
            for ratio, c in stops: b += struct.pack(">5B", ratio, *c)
            paints.append(b)
        return pidx[key]
    blobs = []; errs = 0
    for sid, bounds, parts, err in shapes:
        if err: errs += 1; log.warning("shape %d: %s", sid, err)
        b = struct.pack(">I", len(parts))
        for kind, d, v, idx in parts:
            solid = d is None or d["type"] == "solid"
            col = d["color"] if solid and d else (0, 0, 0, 0)
            big = len(v) // 2 > 65535
            b += struct.pack(">BBH4B", kind, 0 if solid else 1, paint_index(d), *col) + struct.pack(">III", len(v) // 2, len(idx), 1 if big else 0)
            xs, ys = v[0::2], v[1::2]
            ox, oy = min(xs), min(ys); ext = max(max(xs) - ox, max(ys) - oy, 1.0); sc = max(ext / 65534.0, 0.125)
            q = []
            for x, y in zip(xs, ys): q += [min(65535, int(round((x - ox) / sc))) - 32768, min(65535, int(round((y - oy) / sc))) - 32768]
            b += struct.pack(">3f", ox, oy, sc) + struct.pack(">%dh" % len(q), *q)
            b += struct.pack((">%dI" if big else ">%dH") % len(idx), *idx)
        blobs.append(b)
    head = 20 + 4 * len(paints) + 24 * len(shapes)
    pofs, off = [], head
    for p in paints: pofs.append(off); off += len(p)
    sofs = []
    for b in blobs: sofs.append(off); off += len(b)
    mtab = b"".join(struct.pack(">HHHH", c, r, sid, 0) for c, r, sid in morph_table); mofs = off; off += 4 + len(mtab)
    with open(out, "wb") as f:
        f.write(b"HVG1" + struct.pack(">IIII", 2, len(shapes), len(paints), mofs))
        f.write(struct.pack(">%dI" % len(paints), *pofs))
        for (sid, bounds, _, _), o in zip(shapes, sofs): f.write(struct.pack(">HH4fI", sid, 0, *bounds, o))
        for p in paints: f.write(p)
        for b in blobs: f.write(b)
        f.write(struct.pack(">I", len(morph_table)) + mtab)
    log.info("%d shapes, %d paints, %d errors, %.1f MB-> %s", len(shapes), len(paints), errs, off / 1e6, out)

def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("swf"); ap.add_argument("out"); ap.add_argument("-j", type=int, default=2); ap.add_argument("-v", action="store_true")
    a = ap.parse_args(); logging.basicConfig(level=logging.DEBUG if a.v else logging.INFO, format="%(levelname)s %(message)s")
    n = sum(1 for _ in swfshape.iter_shapes(a.swf)); chunk = 400
    jobs = [(a.swf, i, min(n, i + chunk)) for i in range(0, n, chunk)]
    t0 = time.time(); shapes = []
    with mp.Pool(a.j) as pool:
        for k, r in enumerate(pool.imap(work, jobs)):
            shapes += r
            if k % 5 == 0: log.info("%d/%d shapes (%.0fs)", len(shapes), n, time.time() - t0)
    morph_table = []
    try:
        for tid, sh in swfextra.static_texts(a.swf).items():
            try: shapes.append((tid, sh["bounds"], parts_of(sh), None))
            except Exception as e: shapes.append((tid, [0, 0, 0, 0], [], repr(e)))
        nxt = max([SYNTH_BASE] + [sid + 1 for sid, _, _, _ in shapes])  # never collide with a real shape/text id (Henry.swf has real ids >= 40000)
        if nxt + len(swfextra.morph_shapes(a.swf)) * (MORPH_STEPS + 1) > 65535: raise ValueError('synthetic morph ids overflow u16')
        for mid, m in swfextra.morph_shapes(a.swf).items():
            for k in range(MORPH_STEPS + 1):
                sh = m.at(k / MORPH_STEPS)
                try: shapes.append((nxt, sh["bounds"], parts_of(sh), None))
                except Exception as e: shapes.append((nxt, [0, 0, 0, 0], [], repr(e)))
                morph_table.append((mid, round(k * 65535 / MORPH_STEPS), nxt)); nxt += 1
    except Exception as e:
        log.warning("extras failed: %r", e)
    log.info("extras: %d morph entries", len(morph_table))
    write_pack(a.out, shapes, morph_table)
    log.info("%.0fs", time.time() - t0)

if __name__ == "__main__":
    main()

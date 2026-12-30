#!/usr/bin/env python3
"""bake_art.py - words a translation mod redrew inside the games (fail screens, bios, posters) as shapes for one language.
Usage: bake_art.py <mod.rpatch> <original.swf> <baked/lang/<code>/<SWF name>> [--skip shapeId,...]   (needs contourpy, scipy, shapely, mapbox_earcut, Pillow)
An .rpatch is 'HENRYP02', SHA-256 of the unpacked SWF ('FWS...'), u32 its size, then two lists of u32 count x (u16 id, u16 tag, u32 length, tag
body), all little-endian: shapes to replace, each now a rectangle filled with a bitmap, and the new bitmaps. Nothing in it is run.
Flat lettering is traced back into polygons, one per colour, at the half-coverage contour: sharp at any size and without a texture. Bitmaps
with real drawing stay bitmaps, as <out>/<id>.png. Writes <out>.hvg, whose shapes the engine uses in place of those of the same id."""
import argparse, collections, hashlib, multiprocessing as mp, os, struct, sys, zlib
import numpy as np
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bake_shapes, pack_shapes, swfshape
from PIL import Image, ImageDraw

def read_patch(path, swf):
    p = open(path, "rb").read(); s = open(swf, "rb").read(); s = b"F" + s[1:8] + (zlib.decompress(s[8:]) if s[:1] == b"C" else s[8:])
    if p[:8] != b"HENRYP02": raise SystemExit("not a HENRYP02 patch")
    if p[8:40] != hashlib.sha256(s).digest(): raise SystemExit(f"{path} is for another version of {swf}")
    o, lists = 44, []
    for _ in range(2):
        n, = struct.unpack_from("<I", p, o); o += 4; l = []
        for _ in range(n): i, t, k = struct.unpack_from("<HHI", p, o); o += 8; l.append((i, t, p[o:o + k])); o += k
        lists.append(l)
    if o != len(p): raise SystemExit("bytes left over")
    return lists

def bitmap(x):  # DefineBitsLossless2, 32 bits
    _, f, w, h = struct.unpack_from("<HBHH", x)
    if f != 5: raise ValueError("bitmap format %d" % f)
    a = np.frombuffer(zlib.decompress(x[7:]), np.uint8).reshape(h, w, 4); al = a[..., :1].astype(np.uint32)
    rgb = np.minimum(255, (a[..., 1:].astype(np.uint32) * 255 + al // 2) // np.maximum(al, 1)).astype(np.uint8)
    return np.concatenate([np.where(al > 0, rgb, 0).astype(np.uint8), a[..., :1]], 2)

def palette(px):
    c = collections.Counter(map(tuple, (px // 8).tolist())); n = sum(c.values()); p = []
    for k, v in c.most_common():
        for q in p:
            if max(abs(a - b) for a, b in zip(q[0], k)) <= 3: q[1] += v; break
        else: p.append([k, v])
    p = [q for q in p if q[1] > n * .01]; near = np.array([[a * 8 + 4 for a in q[0]] for q in p]); return near, sum(q[1] for q in p) / n

def trace(im):
    """(polygons in pixels per colour, error), or None for a picture."""
    from contourpy import contour_generator, FillType
    from scipy.ndimage import distance_transform_edt
    from shapely.geometry import Polygon
    a = im[..., 3]; solid = a > 200
    if not solid.any(): return ([], 0.0) if a.max() < 40 else None
    near, share = palette(im[solid][:, :3])
    if len(near) > 2 or share < .97: return None
    lab = np.zeros(a.shape, int)
    if len(near) > 1:
        at = distance_transform_edt(~solid, return_distances=False, return_indices=True)
        lab = np.abs(im[..., :3][at[0], at[1]].astype(int)[:, :, None, :] - near[None, None]).max(3).argmin(2)
    out = []; draw = Image.new("L", (a.shape[1] * 4, a.shape[0] * 4)); pen = ImageDraw.Draw(draw)
    for k in range(len(near)):
        col = tuple(int(v) for v in np.median(im[solid & (lab == k)][:, :3], 0)); z = np.pad(np.where(lab == k, a, 0) / 255.0, 1); polys = []
        pts, offs = contour_generator(z=z, fill_type=FillType.OuterOffset).filled(.5, 2.0)
        for p, o in zip(pts, offs):
            r = [p[o[i]:o[i + 1] - 1] - .5 for i in range(len(o) - 1)]; g = Polygon(r[0], r[1:]).simplify(.08)  # sample k is the middle of pixel k - 1
            for q in getattr(g, "geoms", [g]):
                if q.is_empty or q.area < .25: continue
                polys.append(q); pen.polygon([(x * 4, y * 4) for x, y in q.exterior.coords], fill=255)
                for h in q.interiors: pen.polygon([(x * 4, y * 4) for x, y in h.coords], fill=0)
        out.append((col + (255,), polys))
    got = np.asarray(draw, float).reshape(a.shape[0], 4, a.shape[1], 4).mean((1, 3)); return out, float(np.abs(got - a).sum() / max(1, a.astype(float).sum()))

def work(job):
    import mapbox_earcut as earcut
    sid, tag, body, x = job; g = swfshape.parse_shape(body, 0, tag); d = g["groups"][0]["fills"][0]; m = d["matrix"]; im = bitmap(x); t = trace(im)
    if t is None:
        q = swfshape.tessellate(g)["fills"][0]["tris"]; return sid, g["bounds"], [(0, dict(d, repeat=False), q.v, q.i)], (d["id"], im), 0.0
    parts = []
    for col, polys in t[0]:
        mesh = swfshape.Mesh()
        for p in polys:
            rings = [np.array(r.coords[:-1]) for r in (p.exterior, *p.interiors)]; v = np.concatenate(rings)
            swfshape._emit(mesh, np.stack([m[0] * v[:, 0] + m[2] * v[:, 1] + m[4], m[1] * v[:, 0] + m[3] * v[:, 1] + m[5]], 1), earcut.triangulate_float64(v, np.cumsum([len(r) for r in rings]).astype(np.uint32)))
        if len(mesh): parts.append((0, {"type": "solid", "color": col}, mesh.v, mesh.i))
    return sid, g["bounds"], parts, None, t[1]

def main():
    a = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("patch"); a.add_argument("swf"); a.add_argument("out"); a.add_argument("--skip", default=""); a.add_argument("-j", type=int, default=os.cpu_count()); a = a.parse_args()
    shapes, maps = read_patch(a.patch, a.swf); maps = {i: x for i, _, x in maps}; skip = {int(s) for s in a.skip.split(",") if s}; jobs = []
    for i, t, b in shapes:
        g = swfshape.parse_shape(b, 0, t)["groups"]; f = [f for q in g for f in q["fills"]]
        if len(f) != 1 or f[0]["type"] != "bitmap" or f[0]["id"] not in maps or any(q["lines"] for q in g): raise SystemExit(f"shape {i} is not one bitmap")
        if i not in skip: jobs.append((i, t, b, maps[f[0]["id"]]))
    with mp.Pool(a.j) as pool: done = pool.map(work, jobs, 4)
    os.makedirs(os.path.dirname(a.out) or ".", exist_ok=True); bake_shapes.write_pack(a.out + ".2", [(i, b, p, None) for i, b, p, _, _ in done], [])
    pack_shapes.pack_hvg(a.out + ".2", a.out + ".hvg", 64 << 10, a.j); os.remove(a.out + ".2"); pics = [p for *_, p, _ in done if p]
    if pics: os.makedirs(a.out, exist_ok=True)
    for i, im in pics: Image.fromarray(im, "RGBA").save(os.path.join(a.out, f"{i}.png"), optimize=True)
    bad = sorted(((e, i) for i, _, _, _, e in done), reverse=True)[:3]
    print(f"{a.out}.hvg: {len(done)} shapes, {sum(not p for _, _, p, _, _ in done)} empty, {len(pics)} pictures, {os.path.getsize(a.out + '.hvg') / 1e6:.2f} MB; traced lettering differs most in " + ", ".join(f"{i} ({e:.1%})" for e, i in bad))

if __name__ == "__main__": main()

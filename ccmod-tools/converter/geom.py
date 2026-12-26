"""Geometria: agrupa pecas em clusters rigidos, elimina quads invisiveis e reempacota texturas."""
import ctypes, io, json, zipfile, os
import numpy as np
from PIL import Image
Image.MAX_IMAGE_PIXELS = None

def plain(b):
    """so os blocos de pixel do PNG: metadados quebrados de editores fazem o leitor recusar a imagem"""
    if b[:8] != b'\x89PNG\r\n\x1a\n': return b
    o, i = b[:8], 8
    while i + 12 <= len(b):
        n = int.from_bytes(b[i:i + 4], 'big'); c = b[i:i + 12 + n]
        if c[4:8] in (b'IHDR', b'PLTE', b'tRNS', b'IDAT', b'IEND'): o += c
        i += 12 + n
    return o

class Bake:
    def __init__(s, d, jars, vis_so):
        s.j = json.load(open(os.path.join(d, 'bake.json'))); s.F = np.fromfile(os.path.join(d, 'bake.bin'), '>f4').astype('f4')
        # jar em memoria: os processos filhos nao dividem o cursor do arquivo
        s.zips = [zipfile.ZipFile(io.BytesIO(open(x, 'rb').read())) for x in jars]; s.tex = {}; s.lib = ctypes.CDLL(vis_so)
    def read(s, path):
        for z in s.zips:
            try: return z.read(path)
            except KeyError: pass
        return None
    def asset(s, rl): ns, p = rl.split(':', 1); return s.read('assets/%s/%s' % (ns, p))
    def image(s, rl):
        if rl not in s.tex:
            b = s.asset(rl); s.tex[rl] = np.array(Image.open(io.BytesIO(plain(b))).convert('RGBA')) if b else None
        return s.tex[rl]
    def mesh(s, i): o, n = s.j['meshes'][i]; o //= 4; return s.F[o:o + n * 20].reshape(n, 4, 5)
    def track(s, d, n): k = 9 if d['canon'] else 12; o = d['track'] // 4; return s.F[o:o + n * k].reshape(n, k).astype('f8')
    def seen(s, q, img, dirs=160, res=384):
        out = np.zeros(len(q), 'u4'); 
        if not len(q): return out
        q = np.ascontiguousarray(q, 'f4'); al = np.ascontiguousarray(img[:, :, 3])
        s.lib.vis(len(q), q.ctypes.data_as(ctypes.c_void_p), al.ctypes.data_as(ctypes.c_void_p), img.shape[1], img.shape[0], dirs, res, out.ctypes.data_as(ctypes.c_void_p)); return out

def aff(m): r = np.eye(4); r[:3] = np.asarray(m, 'f8').reshape(3, 4); return r
def xform(q, m): q = q.copy(); p = q[:, :, :3].reshape(-1, 3).astype('f8'); q[:, :, :3] = (p @ m[:3, :3].T + m[:3, 3]).reshape(-1, 4, 3); return q
def canon_mat(c):
    t, rz, ry, rx, s = c[:3], c[3], c[4], c[5], c[6:9]
    cz, sz, cy, sy, cx, sx = np.cos(rz), np.sin(rz), np.cos(ry), np.sin(ry), np.cos(rx), np.sin(rx)
    R = np.array([[cz, -sz, 0], [sz, cz, 0], [0, 0, 1]]) @ np.array([[cy, 0, sy], [0, 1, 0], [-sy, 0, cy]]) @ np.array([[1, 0, 0], [0, cx, -sx], [0, sx, cx]])
    m = np.eye(4); m[:3, :3] = R * s; m[:3, 3] = t; return m

def clean(q, img):
    """remove degenerados, duplicados exatos e quads sem nenhum texel visivel"""
    e1, e2 = q[:, 1, :3] - q[:, 0, :3], q[:, 3, :3] - q[:, 0, :3]; area = np.linalg.norm(np.cross(e1, e2), axis=1); keep = area > 1e-7
    q = q[keep]; 
    if not len(q): return q
    key = np.round(np.sort(q[:, :, :3].reshape(len(q), 4, 3).view(), axis=1), 4).reshape(len(q), -1); key = np.concatenate([key, np.round(q[:, :, 3:].min(1), 5), np.round(q[:, :, 3:].max(1), 5)], 1)
    _, i = np.unique(key, axis=0, return_index=True); q = q[np.sort(i)]
    return q

def rect(q, w, h):
    """retangulo de texels de cada quad e o canto (0/1) de cada vertice"""
    u, v = q[:, 3] * w, q[:, 4] * h; u0, u1, v0, v1 = u.min(), u.max(), v.min(), v.max()
    return (u0, v0, u1, v1), (u > (u0 + u1) / 2).astype(int), (v > (v0 + v1) / 2).astype(int)

class Atlas:
    """Reempacota so as faces usadas, limita a densidade a cap texels por bloco e acha a menor textura que sirva."""
    def __init__(s, sizes, cap): s.sizes, s.cap, s.items = sizes, cap, []
    def add(s, q, img):  # q (4,5) ; devolve indice
        s.items.append((q, img)); return len(s.items) - 1
    def build(s):
        srcs = {}; ent = []
        for q, img in s.items:
            H, W = img.shape[:2]; r, cu, cv = rect(q, W, H)
            i = [int(np.argmin(np.abs(cu - a) + np.abs(cv - b))) for a, b in ((0, 0), (1, 0), (0, 1))]
            pw = np.linalg.norm(q[i[1], :3] - q[i[0], :3]); ph = np.linalg.norm(q[i[2], :3] - q[i[0], :3])
            w, h = max(1, round(r[2] - r[0])), max(1, round(r[3] - r[1])); w, h = min(w, W), min(h, H)
            k = (id(img), tuple(np.round(r, 2)))
            o = srcs.setdefault(k, [img, r, w, h, 0., 0.]); o[4] = max(o[4], pw); o[5] = max(o[5], ph); ent.append((k, cu, cv))
        import math
        for size in s.sizes:
            for f in ([1.0] if size != s.sizes[-1] else [1.0 * .92 ** i for i in range(60)]):
                dims = {}; order = []; pix = {}
                for k, (img, r, w, h, pw, ph) in srcs.items():
                    c = s.cap * f; nw = max(1, min(w, math.ceil(pw * c - 1e-3))); nh = max(1, min(h, math.ceil(ph * c - 1e-3)))
                    dims[k] = (nw, nh)
                # rejeicao rapida por area
                if sum((a + 2) * (b + 2) for a, b in dims.values()) > size[0] * size[1] * 1.0 and len(dims) > 1 and size != s.sizes[-1]: continue
                for k, (nw, nh) in dims.items():
                    t = sample(srcs[k][0], srcs[k][1], nw, nh)
                    if (t == t[0, 0]).all(): t = t[:1, :1]
                    b = (t.shape, t.tobytes())
                    pix.setdefault(b, []).append(k); dims[k] = b
                pl = pack({b: (b[0][1] + 2, b[0][0] + 2) for b in pix}, size)
                if pl is None: continue
                out = np.zeros((size[1], size[0], 4), 'u1')
                for b, (x, y) in pl.items():
                    t = np.frombuffer(b[1], 'u1').reshape(b[0]); out[y:y + b[0][0] + 2, x:x + b[0][1] + 2] = np.pad(t, ((1, 1), (1, 1), (0, 0)), 'edge')
                uv = []
                for k, cu, cv in ent:
                    b = dims[k]; x, y = pl[b]; h, w = b[0][:2]; e = .02 if max(w, h) > 1 else .5
                    U = [x + 1 + e, x + 1 + w - e]; V = [y + 1 + e, y + 1 + h - e]; uv.append([(U[a] / size[0], V[c] / size[1]) for a, c in zip(cu, cv)])
                s.scale = f; return out, np.array(uv, 'f4')
        raise SystemExit('atlas nao coube')

def sample(img, r, nw, nh):
    H, W = img.shape[:2]; u0, v0, u1, v1 = r
    # media ponderada por alfa quando reduz; vizinho mais proximo quando 1:1
    ex = np.linspace(u0, max(u1, u0 + 1e-3), nw + 1); ey = np.linspace(v0, max(v1, v0 + 1e-3), nh + 1)
    if (u1 - u0) / nw <= 1.01 and (v1 - v0) / nh <= 1.01:
        xi = np.clip(((ex[:-1] + ex[1:]) / 2).astype(int), 0, W - 1); yi = np.clip(((ey[:-1] + ey[1:]) / 2).astype(int), 0, H - 1); return img[yi][:, xi].copy()
    def idx(e, L, n): a = np.clip(np.round(e[:-1]).astype(int), 0, L - 1); b = np.clip(np.maximum(np.round(e[1:]).astype(int), a + 1), 1, L); return a, b
    xa, xb = idx(ex, W, nw); ya, yb = idx(ey, H, nh)
    X0, Y0, X1, Y1 = xa.min(), ya.min(), xb.max(), yb.max(); c = img[Y0:Y1, X0:X1].astype('f8'); al = c[:, :, 3:]; c = np.concatenate([c[:, :, :3] * al, al], 2)
    I = np.zeros((c.shape[0] + 1, c.shape[1] + 1, 4)); I[1:, 1:] = c.cumsum(0).cumsum(1)
    g = lambda y, x: I[y - Y0][:, x - X0]
    S = g(yb, xb) - g(ya, xb) - g(yb, xa) + g(ya, xa); n = ((yb - ya)[:, None] * (xb - xa)[None])[:, :, None]
    o = np.zeros((nh, nw, 4)); o[:, :, :3] = S[:, :, :3] / np.maximum(S[:, :, 3:], 1e-9); o[:, :, 3:] = np.where(S[:, :, 3:] / n >= 127, 255, np.where(S[:, :, 3:] / n < 26, 0, S[:, :, 3:] / n)); return np.clip(np.round(o), 0, 255).astype('u1')

def pack(boxes, size):
    """skyline bottom-left"""
    W, H = size; sky = [(0, 0, W)]; out = {}
    if sum(w * h for w, h in boxes.values()) > W * H: return None
    for k, (w, h) in sorted(boxes.items(), key=lambda t: (-t[1][1], -t[1][0])):
        best = None
        for i in range(len(sky)):
            x = sky[i][0]; 
            if x + w > W: break
            y = 0; rem = w; j = i
            while rem > 0: y = max(y, sky[j][1]); rem -= sky[j][2] - (0 if j > i else 0); j += 1
            if y + h <= H and (best is None or y < best[0]): best = (y, x)
        if best is None: return None
        y, x = best; out[k] = (x, y); ns = []
        for a, b, c in sky:
            if a + c <= x or a >= x + w: ns.append((a, b, c)); continue
            if a < x: ns.append((a, b, x - a))
            if a + c > x + w: ns.append((x + w, b, a + c - x - w))
        ns.append((x, y + h, w)); ns.sort(); sky = []
        for t in ns:
            if sky and sky[-1][1] == t[1] and sky[-1][0] + sky[-1][2] == t[0]: sky[-1] = (sky[-1][0], t[1], sky[-1][2] + t[2])
            else: sky.append(t)
    return out

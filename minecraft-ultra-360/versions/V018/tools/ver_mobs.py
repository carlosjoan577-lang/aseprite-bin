#!/usr/bin/env python3
"""ver_mobs.py malhas folha.png saida.png [colunas] [nomes.txt]: folha de contato das malhas escritas pelo teste `malhas_do_pacote`."""
import os, struct, sys
import numpy as np
from PIL import Image, ImageDraw
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pacote_mobs import MOBS
d = open(sys.argv[1], "rb").read(); T = np.asarray(Image.open(sys.argv[2]).convert("RGBA")).astype(np.float32); H, W = T.shape[:2]; L = 180; C = int(sys.argv[4]) if len(sys.argv) > 4 else 12; i = 0; q = []
while i < len(d):
    n = struct.unpack(">I", d[i:i + 4])[0]; q.append(np.frombuffer(d, ">f4", n * 6, i + 4).reshape(-1, 6).astype(np.float32) if n else np.zeros((0, 6), np.float32)); i += 4 + n * 24
NOMES = open(sys.argv[5]).read().split() if len(sys.argv) > 5 else [m.split("=")[0] for m in MOBS]; NOMES += [""] * (len(q) - len(NOMES))
o = Image.new("RGB", (C * L, -(-len(q) // C) * L), (120, 160, 200)); dr = ImageDraw.Draw(o); a, b = np.radians(-35), np.radians(22)
R = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]]) @ np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]])
for k, v in enumerate(q):
    im = np.full((L, L, 3), (120, 160, 200), np.float32); z = np.full((L, L), -1e9, np.float32)
    if len(v):
        p = v[:, :3] @ R.T; lo, hi = p.min(0), p.max(0); s = (L - 24) / max((hi - lo)[:2].max(), 0.1); x = (p[:, 0] - (lo + hi)[0] / 2) * s + L / 2; y = L / 2 + 6 - (p[:, 1] - (lo + hi)[1] / 2) * s; w = p[:, 2]; c = v[:, 5].copy().view(np.uint32); c = np.stack([c & 255, c >> 8 & 255, c >> 16 & 255], 1) / 255.0
        for f in range(0, len(v), 4):
            for t in ((f, f + 1, f + 2), (f, f + 2, f + 3)):
                X, Y = x[list(t)], y[list(t)]; ar = (X[1] - X[0]) * (Y[2] - Y[0]) - (X[2] - X[0]) * (Y[1] - Y[0])
                if ar >= -1e-6: continue
                x0, x1, y0, y1 = max(int(X.min()), 0), min(int(X.max()) + 2, L), max(int(Y.min()), 0), min(int(Y.max()) + 2, L); yy, xx = np.mgrid[y0:y1, x0:x1] + 0.5
                u = ((X[1] - xx) * (Y[2] - yy) - (X[2] - xx) * (Y[1] - yy)) / ar; e = ((X[2] - xx) * (Y[0] - yy) - (X[0] - xx) * (Y[2] - yy)) / ar; g = 1 - u - e; den = (u >= -1e-4) & (e >= -1e-4) & (g >= -1e-4)
                if not den.any(): continue
                I = lambda A: A[t[0]] * u + A[t[1]] * e + A[t[2]] * g
                zz = I(w); tx = np.clip((I(v[:, 3]) * W).astype(int), 0, W - 1); ty = np.clip((I(v[:, 4]) * H).astype(int), 0, H - 1); cc = T[ty, tx]; den &= (cc[..., 3] > 20) & (zz >= z[y0:y1, x0:x1] - 1e-5); al = cc[..., 3:] / 255; z[y0:y1, x0:x1][den] = zz[den]; B = im[y0:y1, x0:x1]; B[den] = (cc[..., :3] * c[t[0]] * al + B * (1 - al))[den]
    o.paste(Image.fromarray(im.clip(0, 255).astype(np.uint8)), (k % C * L, k // C * L)); dr.text((k % C * L + 4, k // C * L + 2), NOMES[k], fill=(255, 255, 255))
o.save(sys.argv[3])

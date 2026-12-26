"""Animacao: cada osso vira T . Sa . Rz Ry Rx . Sb com canais
   v = base + amount * soma(A sin(w limb) + B cos(w limb)) + yaw*ky + pitch*kp, ou quadros de clipe."""
import numpy as np
from geom import canon_mat
NW = 512; HEAD = 1 + 512 + 512; ANG = np.array([-60, -30, -10, 10, 30, 60.])

def euler(R):  # R = Rz Ry Rx
    ry = np.arcsin(np.clip(-R[:, 2, 0], -1, 1)); rx = np.arctan2(R[:, 2, 1], R[:, 2, 2]); rz = np.arctan2(R[:, 1, 0], R[:, 0, 0]); return np.stack([rz, ry, rx], 1)
def unwrap_near(e):
    e = np.unwrap(e, axis=0); return e
def decompose(M):
    """M (n,3,4) -> canais t3, rz ry rx, sa3, sb3"""
    A = M[:, :, :3]; t = M[:, :, 3]; col = np.linalg.norm(A, axis=1); row = np.linalg.norm(A, axis=2)
    if np.ptp(col, 0).max() < 1e-4: R = A / col[:, None, :]; sa, sb = np.ones_like(col), col
    elif np.ptp(row, 0).max() < 1e-4: R = A / row[:, :, None]; sa, sb = row, np.ones_like(row)
    else: return None
    if np.abs(np.einsum('nij,nik->njk', R, R) - np.eye(3)).max() > 2e-3 or np.linalg.det(R[0]) < 0: return None
    # ramo continuo: cada bloco de amostras comeca perto da pose neutra
    e = euler(R); base = e[0]; e = base + (e - base + np.pi) % (2 * np.pi) - np.pi
    return np.concatenate([t, e, sa, sb], 1)

def fit_limb(y):
    """y(limb) -> [(w,A,B)] e residuo; y ja sem a base"""
    x = np.arange(NW) * .25; res = y.copy(); terms = []
    if np.abs(y).max() < 1e-4: return [], 0.
    def solve(ws):
        G = np.concatenate([[np.sin(w * x), np.cos(w * x)] for w in ws] + [[np.ones(NW)]]).T; c, *_ = np.linalg.lstsq(G, y, rcond=None); return G @ c - y, c
    ws = []
    for _ in range(4):
        f = np.abs(np.fft.rfft((res - res.mean()) * np.hanning(NW), 8192)); w0 = np.argmax(f) * 2 * np.pi / (8192 * .25)
        ws.append(w0); step = .003
        for _ in range(26):  # refina coordenada a coordenada
            for i in range(len(ws)):
                c = [(np.square(solve(ws[:i] + [ws[i] + d] + ws[i + 1:])[0]).sum(), ws[i] + d) for d in (-step, 0, step)]; ws[i] = min(c)[1]
            step *= .7
        r, c = solve(ws); res = -r
        if np.abs(r).max() < 2e-3: break
    return [(w, c[2 * i], c[2 * i + 1]) for i, w in enumerate(ws)] + ([(0., 0., c[-1])] if abs(c[-1]) > 1e-4 else []), np.abs(r).max()

def spin(M):
    """rotacao de um eixo so com amplitude acima de pi (gira varias voltas): ajusta no espaco da matriz"""
    A = M[:, :, :3]; s = np.linalg.norm(A[0], axis=0).mean(); R = A / s
    if np.abs(R[:, 1, 1] - 1).max() > 1e-3 or np.ptp(M[:, :, 3], 0).max() > 1e-4: return None
    a = np.arctan2(R[:, 0, 2], R[:, 0, 0]); x = np.arange(NW) * .25; z = np.exp(1j * (a[1:1 + NW] - a[0])); best = (9e9,)
    W, AA, P = np.meshgrid(np.array([.3331, .6662, 1., 1.3324, 2.]), np.arange(.2, 16, .1), np.arange(0, 2 * np.pi, np.pi / 8), indexing='ij')
    W, AA, P = W.ravel(), AA.ravel(), P.ravel(); xs = x[:96]
    for i in range(0, len(W), 4000):
        e = np.abs(np.exp(1j * AA[i:i + 4000, None] * np.cos(W[i:i + 4000, None] * xs + P[i:i + 4000, None])) - z[:96]).sum(1); k = e.argmin(); best = min(best, (e[k], W[i + k], AA[i + k], P[i + k]))
    p = np.array(best[1:]); f = lambda p: np.angle(np.exp(1j * p[1] * np.cos(p[0] * x + p[2])) / z)
    for _ in range(40):
        r = f(p); J = np.stack([(f(p + d) - r) / 1e-6 for d in np.eye(3) * 1e-6], 1); p = p - np.linalg.lstsq(J, r, rcond=None)[0]
    err = np.abs(f(p)).max(); w, A0, ph = p
    base = np.concatenate([M[0, :, 3], [0, a[0], 0], [1, 1, 1], [s, s, s]]); hx = np.arange(8) * 1.7
    e2 = np.abs(np.angle(np.exp(1j * (a[HEAD:HEAD + 8] - a[0] - .5 * A0 * np.cos(w * hx + ph))))).max(); rest = np.abs(np.angle(np.exp(1j * (a[HEAD + 8:] - a[0])))).max()
    return dict(base=base, limb={4: [(w, -A0 * np.sin(ph), A0 * np.cos(ph))]}, yaw=np.zeros(6), pitch=np.zeros(6), err=max(err, rest), err_amt=e2, err_age=np.ptp(a[1 + NW:HEAD]))

def bone(ch):
    """ch (n,12) amostras -> dict(base, limb{canal:[...]}, yaw, pitch, erro)"""
    base = ch[0].copy(); limb = {}; err = 0
    for k in range(6):
        t, e = fit_limb(ch[1:1 + NW, k] - base[k]); err = max(err, e)
        if t: limb[k] = t
    hy, hp = ch[HEAD + 8 - 0: HEAD + 14], ch[HEAD + 14: HEAD + 20]
    ky = np.zeros(6); kp = np.zeros(6)
    for h, K in ((hy, ky), (hp, kp)):
        d = h[:, :6] - base[:6]; K[:] = (ANG[:, None] * d).sum(0) / np.square(ANG).sum(); err = max(err, np.abs(d - ANG[:, None] * K).max())
    # confere amount=.5
    x = np.arange(8) * 1.7; half = ch[HEAD:HEAD + 8, :6] - base[:6]; pr = np.zeros_like(half)
    for k, t in limb.items(): pr[:, k] = .5 * sum(a * np.sin(w * x) + b * np.cos(w * x) for w, a, b in t)
    return dict(base=base, limb=limb, yaw=ky, pitch=kp, err=err, err_amt=np.abs(half - pr).max(), err_age=np.ptp(ch[1 + NW:HEAD], 0).max())

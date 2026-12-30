"""Peças de um modelo Java em ossos e caixas para o motor: junta as que não se mexem, tira o que não se vê e reduz as texturas."""
import io, math, os, sys
import numpy as np
from PIL import Image
sys.path.insert(0, os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "umr"))
from jaot.avalia import Sim, conta, txt
from jaot.forge112 import UM, escala, gira, move, vezes
ROT, LUG, DES = ("field_78795_f", "field_78796_g", "field_78808_h"), ("field_78800_c", "field_78797_d", "field_78798_e"), ("field_82906_o", "field_82908_p", "field_82907_q")
GRAU = 57.29577951308232
def eixos(m): return [math.sqrt(sum(m[i][j] ** 2 for i in range(3))) for j in range(3)]
def quanto(m):
    """Escala uniforme da matriz: a de tudo o que se mexe."""
    s = eixos(m)
    if max(s) - min(s) > 1e-4: raise ValueError("escala desigual %s" % s)
    return s[0]
def angulos(m, s):
    """Rotação da matriz como graus em x, y e z, na ordem do Java (z, depois y, depois x)."""
    s = s if isinstance(s, list) else [s] * 3; r = [[m[i][j] / s[j] for j in range(3)] for i in range(3)]; y = math.asin(max(-1, min(1, -r[2][0])))
    if abs(r[2][0]) < 0.999999: x, z = math.atan2(r[2][1], r[2][2]), math.atan2(r[1][0], r[0][0])
    else: x, z = math.atan2(-r[1][2], r[1][1]), 0.0
    return [0.0 if abs(v) < 1e-9 else math.degrees(v) for v in (x, y, z)]
def giro(r): return vezes(vezes(gira(r[2], 0, 0, 1), gira(r[1], 0, 1, 0)), gira(r[0], 1, 0, 0))
class Caixa:
    __slots__ = ("o", "t", "infla", "p", "r", "faces", "pele", "m")
class Osso:
    def __init__(s, pai, p, r): s.pai, s.p, s.r, s.cubos, s.nome = pai, p, r, [], None
class Corpo:
    def __init__(s): s.ossos = [Osso(-1, [0.0] * 3, [0.0] * 3)]; s.canais = []  # canais: (osso, tipo, [x, y, z]) em Molang ou número
    def monta(s, raizes, quadros=None, pele=None):
        """`raizes`: (peça, matriz); `quadros[id da peça]`: [(giro em graus, lugar)] de cada pose, para quem tem animação por quadros."""
        s.q = quadros or {}; s.pele = pele; s.quadros = {}
        for p, m in raizes: s.peca(p, m, 0, False)
    def peca(s, p, m, osso, filho):
        f = p.f
        if f["field_78807_k"] or not f["field_78806_j"]: return
        if filho and f.get("renderPartScale", 1.0) != 1.0: m = vezes(m, escala(*[f["renderPartScale"]] * 3))
        rot, lug = [f[k] for k in ROT], [conta("+", f[a], conta("*", f[b], 16.0, float), float) for a, b in zip(LUG, DES)]; q = s.q.get(id(p)); base = lug
        if q: rot = [math.radians(v) for v in q[0][0]]; base = q[0][1]
        vivo = q is not None or any(isinstance(v, Sim) for v in rot + lug)
        if vivo:
            fixo = [0.0 if isinstance(v, Sim) else v for v in base]; m = vezes(m, move(*fixo)); k = quanto(m); a = angulos(m, k); P = [m[i][3] for i in range(3)]
            if any(abs(v) > 1e-3 for v in a): s.ossos.append(Osso(osso, P, a)); osso = len(s.ossos) - 1
            r = [0.0 if isinstance(v, Sim) else v * GRAU for v in rot]; s.ossos.append(Osso(osso, P, r)); osso = len(s.ossos) - 1; s.ossos[osso].nome = f.get("field_78802_n")
            if q: s.quadros[osso] = [([a_ - b_ for a_, b_ in zip(g, r)], [(a_ - b_) * k for a_, b_ in zip(l, base)]) for g, l in q]
            else:
                if any(isinstance(v, Sim) for v in rot): s.canais.append((osso, 0, [conta("*", v, 57.29577951, float) if isinstance(v, Sim) else 0.0 for v in rot]))
                if any(isinstance(v, Sim) for v in lug): s.canais.append((osso, 1, [conta("*", v, k * (-1.0 if i == 1 else 1.0), float) if isinstance(v, Sim) else 0.0 for i, v in enumerate(lug)]))
            m = vezes(move(*P), escala(k, k, k))
        else: m = vezes(vezes(m, move(*lug)), giro([v * GRAU for v in rot]))
        for c in f["field_78804_l"]: s.caixa(c, m, osso, f["folha"])
        for c in f["field_78805_m"] or []: s.peca(c, m, osso, True)
    def caixa(s, c, m, osso, folha):
        u, v, x, y, z, l, a, p, *infla = c.f["caixa"]; infla = infla[0] if infla else 0.0; k = eixos(m); q = Caixa(); T = [m[i][3] for i in range(3)]; q.p = T; q.o = [T[i] + k[i] * w for i, w in enumerate((x, y, z))]; q.t = [k_ * w for k_, w in zip(k, (l, a, p))]; q.infla = min(k) * infla; q.r = angulos(m, k)
        if all(abs(w) < 1e-4 for w in q.r): q.r = [0.0] * 3
        q.m = vezes(vezes(move(*T), giro(q.r)), move(*[-w for w in T])); q.pele = s.pele
        # as mesmas seis regiões da ModelBox: cima, baixo, frente, trás, -x, +x
        F = [(u + p, v, l, p), (u + p + l, v, l, p), (u + p, v + p, l, a), (u + p + l + p, v + p, l, a), (u, v + p, p, a), (u + p + l, v + p, p, a)]
        if c.f.get("espelho"): F[4], F[5] = F[5], F[4]
        q.faces = [None if w <= 0 or h <= 0 else [a_ / folha[0], b_ / folha[1], w / folha[0], h / folha[1], bool(c.f.get("espelho")), (w, h)] for a_, b_, w, h in F]; s.ossos[osso].cubos.append(q)
    def limpa(s, P):
        """Tira faces transparentes, as escondidas dentro de outra caixa do mesmo osso e as caixas que ficaram sem nada."""
        NORM = [(0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1), (-1, 0, 0), (1, 0, 0)]; tirou = 0
        for o in s.ossos:
            C = []
            for c in o.cubos:
                for i, f in enumerate(c.faces):
                    if f and P.vazia(c.pele, f): c.faces[i] = None
                i_ = c.infla; lo = np.array([w - i_ for w in c.o]); hi = np.array([w + t + i_ for w, t in zip(c.o, c.t)]); M = np.array(c.m); C.append((lo, hi, M, np.linalg.inv(M), (hi - lo).min() > 0.02 and all(f and P.opaca(c.pele, f) for f in c.faces)))
            if not C: continue
            INV = np.array([q[3][:3] for q in C]); LO, HI = [np.array([q[j] for q in C])[..., None] for j in (0, 1)]; BOA = np.array([q[4] for q in C])
            for n, c in enumerate(o.cubos):
                lo, hi, M, _, _ = C[n]
                for i, f in enumerate(c.faces):
                    if not f: continue
                    e = [j for j in range(3) if NORM[i][j]][0]; g = [j for j in range(3) if j != e]; w = hi[e] if NORM[i][e] > 0 else lo[e]; pts = []
                    for a in (0, 1):
                        for b in (0, 1): p = [0.0] * 3; p[e] = w + NORM[i][e] * 0.003; p[g[0]] = (lo, hi)[a][g[0]]; p[g[1]] = (lo, hi)[b][g[1]]; pts.append(M @ np.array([*p, 1.0]))
                    pts = np.array(pts).T; v = np.einsum("kij,jp->kip", INV, pts); d = ((v >= LO - 1e-4) & (v <= HI + 1e-4)).all((1, 2)) & BOA; d[n] = False
                    if d.any(): c.faces[i] = None; tirou += 1
            o.cubos = sorted([c for c in o.cubos if any(c.faces)], key=lambda c: -sorted(t + 2 * c.infla for t in c.t)[-1])
        return tirou
class Peles:
    """As texturas do mod, face por face: cada uma entra na folha na menor resolução em que ainda parece a mesma, e as iguais entram uma vez só."""
    def __init__(s, erro=7.0, denso=2.0): s.im, s.feitas, s.erro, s.denso, s.cel = {}, {}, erro, denso, {}
    def poe(s, k, dados): 
        if k not in s.im: s.im[k] = np.asarray(Image.open(io.BytesIO(dados)).convert("RGBA")).astype(np.float32)
        return k
    def recorta(s, k, f):
        im = s.im[k]; H, W = im.shape[:2]; x0, y0, x1, y1 = f[0] * W, f[1] * H, (f[0] + f[2]) * W, (f[1] + f[3]) * H; x0, y0 = int(round(x0)), int(round(y0)); x1, y1 = max(x0 + 1, int(round(x1))), max(y0 + 1, int(round(y1))); r = im[max(y0, 0):y1, max(x0, 0):x1]
        return r if r.size and r.shape[0] == y1 - y0 and r.shape[1] == x1 - x0 else np.zeros((1, 1, 4), np.float32)
    def vazia(s, k, f): return not (s.recorta(k, f)[..., 3] > 25).any()
    def opaca(s, k, f): return bool((s.recorta(k, f)[..., 3] > 25).all())
    def face(s, k, f):
        """Número da região na folha."""
        r = s.recorta(k, f); w, h = f[5]; H, W = r.shape[:2]; topo = max(1, min(W, int(math.ceil(w * s.denso)))), max(1, min(H, int(math.ceil(h * s.denso)))); al = r[..., 3:] / 255; pre = r[..., :3] * al; a = 1; melhor = None
        def reduz(x, l, a): g = Image.fromarray; return np.stack([np.asarray(g(x[..., i]).resize((l, a), Image.BOX)) for i in range(x.shape[-1])], -1)
        tams = [(min(topo[0], l), min(topo[1], a)) for l, a in ((1, 1), (2, 2), (4, 4), (8, 8), (16, 16), (32, 32), (64, 64), (128, 128))]
        if topo[0] != topo[1]: tams += [(l, 1) for l in (2, 4, 8, 16, 32) if l < topo[0]] + [(1, l) for l in (2, 4, 8, 16, 32) if l < topo[1]]
        tams = sorted({t for t in tams + [topo]}, key=lambda t: (t[0] * t[1], t)); ref = np.concatenate([pre, r[..., 3:]], -1); cheio = reduz(ref, *topo)
        for t in tams:
            x = reduz(ref, *t); y = np.stack([np.asarray(Image.fromarray(x[..., i]).resize(topo, Image.NEAREST)) for i in range(4)], -1)
            if t == topo or np.sqrt(((y - cheio) ** 2).mean((0, 1))).max() < s.erro and np.abs(y - cheio).max() < s.erro * 5: melhor = x; break
        a_ = np.maximum(melhor[..., 3:], 1) / 255; c = np.concatenate([(melhor[..., :3] / a_).clip(0, 255), melhor[..., 3:]], -1); cor = c[..., 3] > 0; lim = c[..., 3] >= 100
        c[..., 3] = np.where(lim, 255 if not s.vidro(k) else c[..., 3], 0); c[~lim] = 0
        if not lim.all() and lim.any(): c[~lim, :3] = c[lim, :3].mean(0)
        c = (c.round() // 4 * 4 + 2).clip(0, 255).astype(np.uint8); c[..., 3] = np.where(lim, 255, 0); ch = (c.shape, c.tobytes()); return s.cel.setdefault(ch, len(s.cel))
    def vidro(s, k): return False
    def fecha(s, lado):
        """Junta as regiões em prateleiras. Devolve a folha e o canto de cada uma."""
        it = sorted(((n, c) for c, n in s.cel.items()), key=lambda q: (-q[1][0][0], -q[1][0][1], q[0])); x = y = h = 0; onde = {}
        for n, ((a, l, _), _) in it:
            if x + l > lado: x = 0; y += h; h = 0
            onde[n] = (x, y, l, a); x += l; h = max(h, a)
        alt = 64
        while alt < y + h: alt *= 2
        o = np.zeros((alt, lado, 4), np.uint8)
        for n, ((a, l, _), b) in it: x, y_, _, _ = onde[n]; o[y_:y_ + a, x:x + l] = np.frombuffer(b, np.uint8).reshape(a, l, 4)
        return o, onde, (y + h) / alt

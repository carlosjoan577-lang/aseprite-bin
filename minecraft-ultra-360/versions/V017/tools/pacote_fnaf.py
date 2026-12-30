#!/usr/bin/env python3
"""pacote_fnaf.py fnaf.jar bookworm.jar saida.bin [previa.png]: converte o FNaF Universe (Forge 1.12.2) em ultra360_fnaf.bin.

Nada do mod é executado: umr/jaot/avalia.py imita as instruções das classes e anota o que elas montariam (modelos, poses, números,
registros). `OVO=pasta` dá as figuras dos ovos de geração. O pacote é pessoal, como o de texturas: nada do mod entra no repositório nem no XEX.
Tudo big-endian: "U3F1", CRC-32 do resto, largura e altura da folha, palavras de código, palavras de dados, código, dados, folha ARGB.
"""
import io, json, math, multiprocessing as mp, os, struct, subprocess, sys, tempfile, zlib
from concurrent.futures import ThreadPoolExecutor
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from ossos import *
from molang import Molang
from pacote_mobs import METAS, Escreve, bits
from pacote_sons import cifra
from jaot.forge112 import MR, Forge, Obj
sys.setrecursionlimit(20000)
P = "net/soggymustache/fnaf/"; WLD, ENT, RL, SE = "Lnet/minecraft/world/World;", "Lnet/minecraft/entity/Entity;", "Lnet/minecraft/util/ResourceLocation;", "Lnet/minecraft/util/SoundEvent;"
ESTADO, ACESSO, POS, CX = "Lnet/minecraft/block/state/IBlockState;", "Lnet/minecraft/world/IBlockAccess;", "Lnet/minecraft/util/math/BlockPos;", "Lnet/minecraft/util/math/AxisAlignedBB;"
VARS = [Sim(t) for t in ("query.modified_distance_moved", "query.modified_move_speed", "(query.life_time * 20.0)", "query.target_y_rotation", "query.target_x_rotation")] + [0.0625]
GRUPOS = {"iron_ingot": 265, "redstone": 331, "glass": 20, "diamond": 264}
SUSTO = "mob.tormented.scream"
MATERIAL = {"field_185851_d": 0, "field_185848_a": 1, "field_185849_b": 2, "field_185850_c": 3, "field_185852_e": 4, "field_185853_f": 5, "field_185854_g": 6, "field_185855_h": 7, "field_185856_i": 8, "field_185858_k": 9}  # SoundType: pedra, madeira, cascalho, grama, metal, vidro, lã, areia, neve, bigorna


def abre(jars):
    F = Forge(jars); m = F.m; m.estatico(P + "entity/FNAFEntity", "registerEntities()V"); m.estatico(P + "init/FNAFBlockInit", "registerItems(Lnet/minecraftforge/event/RegistryEvent$Register;)V", Obj("ev")); px = m.novo(P + "proxy/ClientProxy"); m.chama(px, "registerRenders()V"); m.pronta(P + "init/FNAFItemInit"); return F
def arquivo(F, nome): d, p = nome.split(":"); return F.arq["assets/%s/%s" % (d, p)]
def som(x): return x.f["args"][0].f["nome"].split(":")[1] if x is not None else ""
def guarda(c, PL):
    """O corpo em listas simples, com cada face já apontando para sua região."""
    r = []
    for o in c.ossos:
        cs = []
        for b in o.cubos: cs.append((b.o, b.t, b.infla, b.p, b.r, [(PL.face(b.pele, f), f[4]) if f else None for f in b.faces]))
        r.append((o.pai, o.p, o.r, cs))
    return r
def quadros(m, F, mo, listas):
    """Poses do Bookworm por peça: a de repouso e a de cada quadro de cada animação."""
    q = {}; pega = lambda p: ([p.f[k] * GRAU for k in ROT], [p.f[a] + p.f[b] * 16 for a, b in zip(LUG, DES)]); nada = ([0.0] * 3, [0.0] * 3)
    tabs = [[{p.f["field_78802_n"]: pega(p) for p in reversed(x.f["field_78092_r"])} for x in a.f["models"].f["v"]] for a in listas]
    for p in mo.f["field_78092_r"]:
        b = pega(p); v = [t.get(p.f["field_78802_n"], nada) for l in tabs for t in l]
        if any(abs(x - y) > 1e-3 for w in v for x, y in zip(w[0] + w[1], b[0] + b[1])): q[id(p)] = [b] + v
    return q
def criatura(F, PL, i):
    nome, cl, _, cores = F.criaturas[i]; m, W, cena = F.m, F.mundo(), F.cena; novo = lambda: m.novo(cl, "(%s)V" % WLD, W); chama = lambda e, s, *a: m.chama(e, s, *a)
    cena.update(remoto=0, dia=0, tubo=0, monta=None, anda=0); e = novo(); linha = m.linha(cl); bravo = P + "entity/animatronic/EntityAnimatronic" in linha; r = dict(nome=nome.split(":")[1], rot=nome.split(":")[1], cores=cores, tam=e.f["tam"], atrib=e.f["atrib"], bravo=bravo)
    r["parado"] = not any(t[1].c.endswith("EntityAIWander") for t in e.f["field_70714_bg"].f["v"]) if not bravo and "field_70714_bg" in e.f else not bravo; r["olha"] = "field_70714_bg" in e.f and any(t[1].c.endswith("WatchClosest") for t in e.f["field_70714_bg"].f["v"]); r["revida"] = "field_70715_bh" in e.f and any(t[1].c.endswith("HurtByTarget") for t in e.f["field_70715_bh"].f["v"])
    r["dano"] = chama(e, "setAnimatronicAttackDamage()F") if bravo else 0.0
    r["marcas"] = [int(bool(chama(e, s + "()Z"))) if bravo else 0 for s in ("onlyAttackAtNight", "roamDuringDay", "jumpScares", "shouldDespawnOnPeaceful")]
    fala = ("", 0)
    for s in range(30):
        F.sorte = s; F.sorteios = []; x = chama(e, "func_184639_G()" + SE)
        if x is not None: fala = (som(x), F.sorteios[-1] if F.sorteios else 1); break
    F.sorte = 0; F.falas = []; chama(e, "func_180429_a(%sLnet/minecraft/block/Block;)V" % POS, Obj("p"), Obj("b")); passo = [o for _, o in F.falas]; r["sons"] = [fala[0], som(chama(e, "func_184601_bQ(Lnet/minecraft/util/DamageSource;)" + SE, None)), som(chama(e, "func_184615_bR()" + SE)), som(passo[0][0]) if passo else ""]; r["chance"] = fala[1]
    # desenho
    cena["remoto"] = 1; e = novo(); ds = m.chama(F.desenho[cl], "createRenderFor(Lnet/minecraft/client/renderer/entity/RenderManager;)Lnet/minecraft/client/renderer/entity/Render;", Obj("rm")); mo = ds.f["modelo"]; r["sombra"] = ds.f["sombra"]
    def antes():
        F.pilha = [move(0, 24, 0)]; chama(ds, "func_77041_b(Lnet/minecraft/entity/EntityLivingBase;F)V", e, 0.0); return vezes(F.pilha[-1], move(0, -24.016, 0))
    A = antes(); tx = chama(ds, "func_110775_a(%s)%s" % (ENT, RL), e).f["nome"]; PL.poe(tx, arquivo(F, tx)); F.pilha = [A]; F.poses.clear(); chama(mo, "func_78087_a(FFFFFF%s)V" % ENT, *VARS, e); F.feito.clear(); F.pilha = [A]; chama(mo, "func_78088_a(%sFFFFFF)V" % ENT, e, *VARS); raizes = list(F.feito); c = Corpo(); anims = []
    if F.poses:
        # que animação toca em cada situação
        qual = {}
        for s, k in (("parado", {}), ("anda", dict(anda=1)), ("susto", dict(monta=Obj("net/minecraft/entity/player/EntityPlayer"))), ("duto", dict(tubo=1))):
            cena.update(tubo=0, monta=None, anda=0); cena.update(k); x = novo(); h = x.f["animator"]; x.f["animator"] = h; chama(x, "func_70636_d()V"); a = h.f.get("playing")
            if a is not None: qual[s] = a
        cena.update(tubo=0, monta=None, anda=0); r["qual"] = {s: [k for k, a_ in enumerate({id(z): z for z in qual.values()}.values()) if a_ is a][0] for s, a in qual.items()}; listas = list({id(z): z for z in qual.values()}.values()); q = quadros(m, F, mo, listas)
        c.monta(raizes, q, tx); i0 = 1
        for a in listas:
            n = len(a.f["models"].f["v"]); laco = bool(a.f["hasLoop"]); t = [0.0]
            for k in range(n): t.append(t[-1] + math.ceil(1.0 / chama(a, "getSpeedForFrame(I)F", k) - 1e-6) / 20.0)
            anims.append(dict(laco=laco, fim=t[n - 1], canais=[(o, k, [(t[j], v[i0 + j][k]) for j in range(n)]) for o, v in c.quadros.items() for k in (0, 1) if any(abs(z) > 1e-3 for j in range(n) for z in v[i0 + j][k])])); i0 += n
        if "susto" in qual: e.f["isScaring"] = 1; T = vezes(antes(), np.linalg.inv(np.array(A)).tolist()); s = quanto(T); r["pulo"] = ([T[0][3], -T[1][3], T[2][3]], angulos(T, s), s)
    else: c.monta(raizes, None, tx)
    c.limpa(PL); r["anims"] = anims; r["canais"] = [(o, k, [txt(v) if isinstance(v, Sim) else v for v in l]) for o, k, l in c.canais]; r["ossos"] = guarda(c, PL); return r
OCO = {"pirates_cove"}; DUAS = {"security_puppet_prop": 20.75}  # o palco é oco por cima; o Puppet sai de dentro da caixa, que acaba nesta altura
def medidas(nome, ossos, gira_):
    """Caixas de mirar e de bater de cada direção, em 1/16, tiradas da malha. As do mod são fixas: não giram com o bloco nem o acompanham quando ele passa da célula."""
    ps = []
    for o in ossos:
        for c in o[3]: ps.append((np.array(vezes(vezes(move(*c[3]), giro(c[4])), move(*[-w for w in c[3]]))), np.array(c[0]) - c[2], np.array(c[0]) + c[1] + c[2]))
    r = []
    for g in gira_:
        cx = []; g = np.array(g)
        for M, lo, hi in ps: q = (g @ M @ np.array([[(lo, hi)[k >> j & 1][j] for j in range(3)] + [1.0] for k in range(8)]).T)[:3]; cx.append((q.min(1), q.max(1)))
        def junta(v): a, b = np.min([q[0] for q in v], 0), np.max([q[1] for q in v], 0); a[1] = 0 if a[1] < 1.5 else a[1]; a, b = a.round(), b.round(); return [*a, *np.maximum(b, a + 1)]
        tudo = junta(cx); bate = [tudo]
        if nome in DUAS: h = DUAS[nome]; bate = [junta([q for q in cx if q[1][1] <= h + .5]), junta([q for q in cx if q[1][1] > h + .5])]; bate[1][1] = bate[0][4]
        if nome in OCO:
            k = 4; a = np.floor(np.array(tudo[:3]) / k).astype(int); n = np.ceil(np.array(tudo[3:]) / k).astype(int) - a; pts = (np.indices(n).reshape(3, -1).T + a + .5) * k; pts = np.concatenate([pts, np.ones((len(pts), 1))], 1); cheio = np.zeros(len(pts), bool)
            for M, lo, hi in ps: q = (np.linalg.inv(g @ M) @ pts.T).T[:, :3]; cheio |= ((q >= lo - 1.5) & (q <= hi + 1.5)).all(1)
            v = cheio.reshape(n); bate = []
            while v.any():  # sempre o maior bloco que ainda cabe a partir do primeiro cubinho cheio
                i = np.argwhere(v)[0]; f = i + 1
                for e in (0, 2, 1):
                    while f[e] < n[e]:
                        s = [slice(i[j], f[j]) for j in range(3)]; s[e] = slice(f[e], f[e] + 1)
                        if not v[tuple(s)].all(): break
                        f[e] += 1
                v[i[0]:f[0], i[1]:f[1], i[2]:f[2]] = False; bate.append([*((i + a) * k), *((f + a) * k)])
        r.append((tudo, bate))
    return r
def bloco(F, PL, i):
    m, cena = F.m, F.cena; b = m.est[P + "init/FNAFBlockInit", "BLOCKS"].f["v"][i]; g = b.f; nome = g["setRegistryName"]; col = g.get("setHarvestLevel") or ["", 0]; aba = g.get("func_149647_a"); W = F.mundo(); cena["remoto"] = 1
    r = dict(nome=nome, dureza=g.get("func_149711_c", 0.0), resiste=g.get("func_149752_b", 0.0), ferr=col[0], nivel=col[1], som=MATERIAL.get(g["func_149672_a"].f["nome"] if "func_149672_a" in g else "", 0), luz=g.get("func_149715_a", 0.0), aba=aba.c.split("/")[-1] if aba else "", material=g["material"], caixas=[], ossos=None)
    dono = b.c; faz = m.acha(dono, "func_149915_a(%sI)Lnet/minecraft/tileentity/TileEntity;" % WLD); te = m.roda(faz, [b, W, 0]) if faz else None; senta = m.acha(dono, "func_180639_a(%s%s%sLnet/minecraft/entity/player/EntityPlayer;Lnet/minecraft/util/EnumHand;Lnet/minecraft/util/EnumFacing;FFF)Z" % (WLD, POS, ESTADO)); r["senta"] = bool(senta and any(k[0] == "cls" and senta.cf.utf(k[1]).endswith("EntityBench") for k in senta.cf.cp if k))
    face = next((v for (c, n), v in m.est.items() if c == dono and n == "FACING"), None); ms = []; raizes = None; estado = lambda d: Obj("estado", tubo=0, prop=(face, F.lado(d)))
    for d in (3, 4, 2, 5):  # meta: sul, oeste, norte, leste
        s = estado(d); cx = [m.acha(dono, n) for n in ("func_185496_a(%s%s%s)%s" % (ESTADO, ACESSO, POS, CX), "func_180646_a(%s%s%s)%s" % (ESTADO, ACESSO, POS, CX))]; v = [m.roda(z, [b, s, W, Obj("p")]) if z else None for z in cx]; r["caixas"].append([[float(q) for q in z.f["v"]] if isinstance(z, Obj) and "v" in z.f else None for z in v])
        if te is None: continue
        cena["prop"] = (face, F.lado(d)); F.pilha = [UM]; F.feito.clear(); F.textura = None; ds = F.desenho_maq[te.c]; w = next(x for k in m.linha(ds.c) for x in m.classe(k).methods if x.name == "func_192841_a"); m.roda(w, [ds, te, 0.0, 0.0, 0.0, 0.0, -1, 1.0]); cena["prop"] = None; ms.append((list(F.feito), F.textura))
    if ms:
        # a primeira direção vira malha; as outras são ela girada
        c = Corpo(); tx = ms[0][1]; PL.poe(tx, arquivo(F, tx)); c.monta(ms[0][0], None, tx); c.limpa(PL); r["ossos"] = guarda(c, PL); inv = np.linalg.inv(np.array(ms[0][0][0][1])); r["gira"] = [(np.array(x[0][0][1]) @ inv).tolist() for x in ms]; bate = r["caixas"][0][1] is not None; r["caixas"] = [(a, b if bate else []) for a, b in medidas(nome, r["ossos"], r["gira"])]
    else: r["caixas"] = [([q * 16 for q in a or [0, 0, 0, 1, 1, 1]], [[q * 16 for q in b]] if b else []) for a, b in r["caixas"]]
    return r
def trabalha(a):
    jars, k, tipo, i = a; global _F, _PL
    if "_F" not in globals(): _F, _PL = abre(jars), Peles()
    _PL.im.clear(); r = (criatura if tipo else bloco)(_F, _PL, i); inv = {n: c for c, n in _PL.cel.items()}; troca = lambda f: f and (inv[f[0]], f[1])
    if r["ossos"]: r["ossos"] = [(p, a_, b, [(*c[:5], [troca(f) for f in c[5]]) for c in cs]) for p, a_, b, cs in r["ossos"]]
    return k, r


def icone(im):
    """Reduz para 16x16 guardando o que cobre a maior parte de cada ponto."""
    a = np.asarray(im.convert("RGBA")).astype(np.float32); al = a[..., 3:] / 255; r = [np.asarray(Image.fromarray((a[..., i] * al[..., 0]) if i < 3 else a[..., 3]).resize((16, 16), Image.BOX)) for i in range(4)]; q = np.maximum(r[3], 1) / 255; o = np.stack([(r[i] / q).clip(0, 255) for i in range(3)] + [np.where(r[3] > 90, 255, 0)], -1); return o.round().astype(np.uint8)
def retrato(ossos, folha, onde, L=64):
    """Desenha o modelo de um bloco em três quartos, para os itens que o mod deixou sem figura."""
    T = folha.astype(np.float32); a, b = np.radians(-150), np.radians(25); R = np.array([[1, 0, 0], [0, np.cos(b), -np.sin(b)], [0, np.sin(b), np.cos(b)]]) @ np.array([[np.cos(a), 0, np.sin(a)], [0, 1, 0], [-np.sin(a), 0, np.cos(a)]]); q = []
    CAN = [((0, 1), 2), ((0, 1), 2), ((0, 2), 1), ((0, 2), 1), ((2, 1), 0), ((2, 1), 0)]
    for _, _, _, cs in ossos:
        for o, t, inf, p, r, fs in cs:
            M = vezes(vezes(move(*p), giro(r)), move(*[-v for v in p])); lo, hi = [v - inf for v in o], [v + w + inf for v, w in zip(o, t)]
            for i, f in enumerate(fs):
                if not f: continue
                pts = []
                for s_, t_ in ((0, 0), (1, 0), (1, 1), (0, 1)):
                    x = [0, 0, 0]
                    if i < 2: x = [s_, i, 1 - t_]
                    elif i < 4: x = [s_ if i == 2 else 1 - s_, t_, i - 2]
                    else: x = [i - 4, t_, 1 - s_ if i == 4 else s_]
                    v = [hi[j] if x[j] else lo[j] for j in range(3)]; pts.append([sum(M[j][n] * v[n] for n in range(3)) + M[j][3] for j in range(3)])
                q.append((np.array(pts) @ R.T, onde[f[0]], f[1], [1.0, .55, .8, .8, .65, .65][i]))
    V = np.concatenate([p for p, *_ in q]); lo, hi = V.min(0), V.max(0); s = (L - 4) / max((hi - lo)[:2].max(), .01); im = np.zeros((L, L, 4), np.float32); z = np.full((L, L), -1e9)
    for p, (u, v, l, h), esp, luz in q:
        X, Y, Z = (p[:, 0] - (lo + hi)[0] / 2) * s + L / 2, L / 2 - (p[:, 1] - (lo + hi)[1] / 2) * s, p[:, 2]; e1, e2 = (X[1] - X[0], Y[1] - Y[0]), (X[3] - X[0], Y[3] - Y[0]); d = e1[0] * e2[1] - e1[1] * e2[0]
        if abs(d) < 1e-6: continue
        x0, x1, y0, y1 = max(int(X.min()), 0), min(int(X.max()) + 2, L), max(int(Y.min()), 0), min(int(Y.max()) + 2, L); yy, xx = np.mgrid[y0:y1, x0:x1] + .5; a_ = ((xx - X[0]) * e2[1] - (yy - Y[0]) * e2[0]) / d; b_ = ((yy - Y[0]) * e1[0] - (xx - X[0]) * e1[1]) / d; den = (a_ >= 0) & (a_ <= 1) & (b_ >= 0) & (b_ <= 1); w = Z[0] + a_ * (Z[1] - Z[0]) + b_ * (Z[3] - Z[0]); a_ = 1 - a_ if esp else a_; c = T[(v + np.clip(b_ * h, 0, h - 1).astype(int)), (u + np.clip(a_ * l, 0, l - 1).astype(int))]; den &= (c[..., 3] > 20) & (w > z[y0:y1, x0:x1]); z[y0:y1, x0:x1][den] = w[den]; im[y0:y1, x0:x1][den] = c[den] * [luz, luz, luz, 1]
    return Image.fromarray(im.clip(0, 255).astype(np.uint8))
def fio(F):
    """O fio de parede é um modelo de blocos comum; a textura dele veio estragada no JAR, então fica na cor de cabo preto."""
    j = json.loads(F.arq["assets/fnaf/models/block/wall_wire.json"]); c = Corpo(); preto = ((1, 1, 4), bytes((34, 34, 38, 255)))
    cs = []
    for e in j["elements"]:
        a, b = e["from"], e["to"]; r = e.get("rotation"); g = [0.0] * 3; p = [0.0] * 3
        if r: g["xyz".index(r["axis"])] = float(r["angle"]); p = [float(v) for v in r["origin"]]
        cs.append(([float(min(x, y)) for x, y in zip(a, b)], [abs(y - x) for x, y in zip(a, b)], 0.0, p, g, [(preto, False)] * 6))
    return [(-1, [0.0] * 3, [0.0] * 3, cs)]


def corpo(D, r, onde, lado, alt, M):
    """Mesmo formato de corpo das espécies do ultra360_mobs.bin."""
    M.novo_dono(); num = lambda v: M.expr(v); D.i(1); D.f(lado, alt); D.i(len(r["ossos"])); poe_ossos(D, r["ossos"], onde); D.i(1, 0, 0, lado, alt); D.i(1, num(1.0), num(0.0), num(0.0), 0, 0); An = []; q = r.get("qual", {})
    if r["canais"]: An.append((1, 0.0, num(1.0), [(o, k, [(0.0, [num(v) for v in l])]) for o, k, l in r["canais"]]))
    for i, a in enumerate(r["anims"]):
        s = [k for k, v in q.items() if v == i]; p = "math.clamp(query.modified_move_speed * 4.0, 0.0, 1.0)"
        if "susto" in q: p = "variable.state > 0.0 ? 0.0 : " + p
        t = {"anda": p, "susto": "variable.state == 1.0", "duto": "variable.state == 2.0", "parado": "1.0"}; An.append((1 if a["laco"] or "susto" in s else 2, a["fim"], num(t[s[0]]), [(o, k, [(tt, [num(round(x * ([1, -1, 1][j] if k else 1), 5)) for j, x in enumerate(v)]) for tt, v in l]) for o, k, l in a["canais"]]))
    if "pulo" in r: l, g, e = r["pulo"]; An.append((1, 0.0, num("variable.state == 1.0"), [(0, 0, [(0.0, [num(v) for v in g])]), (0, 1, [(0.0, [num(v) for v in l])]), (0, 2, [(0.0, [num(e)] * 3)])]))
    D.i(len(An))
    for v, fim, peso, cs in An:
        D.i(v); D.f(fim); D.i(-1, peso, 0, len(cs))
        for o, k, ks in cs:
            D.i(o, k, len(ks))
            for t, e in ks: D.f(t); D.i(0, *e, *e)
    D.i(0, len(An)); [D.i(0, i, num(1.0)) for i in range(len(An))]; return len(M.vars), len(r["ossos"]), num(0.0), num(1.0)
def poe_ossos(D, ossos, onde):
    for n, (pai, p, g, cs) in enumerate(ossos):
        D.i(n, pai); D.f(*p, *g); D.i(len(cs))
        for o, t, inf, p_, r_, fs in cs:
            D.f(*o, *t, inf, *p_, *r_)
            for f in fs:
                if not f: D.f(0, 0, 0, 0); continue
                u, v, l, a = onde[f[0]]; D.f(*((u + l, v, u, v + a) if f[1] else (u, v, u + l, v + a)))
def ovo(cores):
    """Ovo de geração como na 1.12: a forma na primeira cor e as pintas na segunda. OVO aponta para a pasta com spawn_egg.png e spawn_egg_overlay.png; sem ela sai uma forma simples."""
    d = os.environ.get("OVO"); q = []
    if d: q = [np.asarray(Image.open(os.path.join(d, n + ".png")).convert("RGBA")).astype(float) for n in ("spawn_egg", "spawn_egg_overlay")]
    else:
        y, x = np.mgrid[0:16, 0:16] - 7.5; b = np.zeros((16, 16, 4)); b[(x / 5.5) ** 2 + ((y - 0.5) / 7) ** 2 < 1] = 255; s = b.copy(); s[(np.arange(256).reshape(16, 16) * 7 + np.arange(16)) % 5 > 0] = 0; q = [b, s]
    o = np.zeros((16, 16, 4))
    for im, c in zip(q, cores): k = im[..., :3] * [(c >> 16 & 255) / 255, (c >> 8 & 255) / 255, (c & 255) / 255]; m = im[..., 3] > 0; o[m, :3] = k[m]; o[m, 3] = 255
    return o.round().astype(np.uint8)
def grava_sons(F, sons, sai):
    """Todas as gravações de cada evento, no formato do ultra360_sons.bin: `fnaf_00.1`, `fnaf_00.2`... As compridas saem com menos taxa."""
    j = json.loads(F.arq["assets/fnaf/sounds.json"]); arq = {k.lower(): v for k, v in F.arq.items()}; ds, cab, onde, lista, dados = [], b"", {}, [], bytearray()
    with tempfile.TemporaryDirectory() as tmp, ThreadPoolExecutor(4) as ex:
        subprocess.run(["gcc", "-O2", "-o", os.path.join(tmp, "adpcm"), os.path.join(os.path.dirname(os.path.abspath(__file__)), "adpcm.c")], check=True)
        def faz(q):
            f = os.path.join(tmp, "s%d.ogg" % q[0]); open(f, "wb").write(q[1]); n, a = cifra(tmp, "", f, 22050)
            return (22050, n, a) if n < 22050 * 12 else (16000, *cifra(tmp, "", f, 16000))
        for i, e in enumerate(sons):
            v = [(s if isinstance(s, str) else s["name"]).split(":")[-1].lower() for s in j.get(e, {}).get("sounds", [])]; v = [k for k in ("assets/fnaf/sounds/%s.ogg" % s for s in v) if k in arq]
            if not v: print("evento sem gravação:", e)
            for n, k in enumerate(v): lista.append(("fnaf_%02d" % i + (".%d" % (n + 1) if len(v) > 1 else ""), k))
        ks = sorted({k for _, k in lista}); feito = dict(zip(ks, ex.map(faz, [(n, arq[k]) for n, k in enumerate(ks)])))
    ini = 8 + 36 * len(lista)
    for nome, k in lista:
        taxa, n, a = feito[k]
        if k not in onde: onde[k] = ini + len(dados); dados += a
        cab += nome.encode().ljust(24, b"\0") + struct.pack(">III", taxa, n, onde[k])
    open(sai, "wb").write(b"U3S1" + struct.pack(">I", len(lista)) + cab + dados); print("%d gravações de %d eventos, %d s, %d KiB" % (len(lista), len(sons), sum(f[1] / f[0] for f in feito.values()), len(dados) // 1024))
def main():
    if len(sys.argv) < 4: raise SystemExit(__doc__)
    jars = sys.argv[1:3]; F = abre(jars); nc = len(F.criaturas); bl = F.m.est[P + "init/FNAFBlockInit", "BLOCKS"].f["v"]; ts = [(jars, i, 1, i) for i in range(nc) if F.criaturas[i][1] in F.desenho] + [(jars, i, 0, i) for i in range(len(bl))]
    with mp.get_context("fork").Pool(4) as pool: rs = pool.map(trabalha, ts, 1)
    cr = [r for (_, _, t, _), (_, r) in zip(ts, rs) if t]; bs = [r for (_, _, t, _), (_, r) in zip(ts, rs) if not t]; next(b for b in bs if b["nome"] == "wall_wire")["ossos"] = fio(F)
    nomes = dict(l.split("=", 1) for l in F.arq["assets/fnaf/lang/en_us.lang"].decode("utf-8", "replace").splitlines() if "=" in l); PL = Peles(); [PL.cel.setdefault(f[0], len(PL.cel)) for r in cr + bs for o in r["ossos"] or [] for c in o[3] for f in c[5] if f]; folha, on, uso = PL.fecha(1024); alt, lado = folha.shape[:2]; onde = {c: on[n] for c, n in PL.cel.items()}
    M, E = Molang(), Escreve(); T = lambda s: E.i(len(b := s.strip().encode()), *struct.unpack(">%dI" % (-(-len(b) // 4)), b.ljust(-(-len(b) // 4) * 4, b"\0"))); fam = lambda *a: E.i(*bits(set(a))); sons = sorted({s for r in cr for s in r["sons"] if s} | {SUSTO})
    E.i(len(cr))
    for r in cr:
        D = Escreve(); at = r["atrib"]; D.i(1, 1); D.f(*r["tam"], at["field_111267_a"], at["field_111263_d"], r["dano"], at["field_111265_b"], 1.0, min(at["field_111266_c"], 1.0), 0.0, 0.0); D.i(0, 0, 0, *bits({"monster", "mob"} if r["bravo"] else {"mob"}), 0, 0); D.f(0.0)
        mt = ([(0, "float", 1.0, 0.0, 0.0, 0.0), (2, "melee_box_attack", 1.7, 0.8, 1.0, 0.0)] if r["bravo"] else []) + ([(7, "random_stroll", 1.0, 10.0, 120.0, 7.0)] if not r["parado"] and at["field_111263_d"] > 0 else []) + ([(8, "look_at_player", 1.0, 8.0, 0.02, 0.0), (8, "random_look_around", 1.0, 0.0, 0.0, 0.0)] if r["olha"] else []) + ([(1, "hurt_by_target", 1.0, 16.0, 0.0, 0.0)] if r["revida"] else []) + ([(2, "nearest_attackable_target", 1.0, 70.0, 1.0, 0.0)] if r["bravo"] else []); mt.sort(key=lambda x: x[0]); D.i(len(mt))
        for p, n, *v in mt: D.i(p, METAS[n]); D.f(*v); D.i(*bits({"player"} if n == "nearest_attackable_target" else set()), 0, 0, 0)
        D.i(0, 0, 0, 0); G = Escreve(); a = corpo(G, r, onde, lado, alt, M); D.i(a[0], a[1], -1, a[2], a[2], a[3], a[3], a[3]); D.v += G.v; E.t(r["nome"].lower()); E.i(len(D.v)); E.v += D.v
    for r in cr: T(nomes.get("entity.%s.name" % r["rot"], r["rot"])); n, d, s, p = r["marcas"]; E.i(*r["cores"], n | d << 1 | s << 2 | p << 3 | r["bravo"] << 4, r["chance"], *[sons.index(x) if x else -1 for x in r["sons"]])
    E.i(len(sons)); [T(s) for s in sons]
    # blocos, itens e figuras
    ic = []; figura = lambda im: ic.append(icone(im)) or len(ic) - 1; tem = lambda n: F.arq.get("assets/fnaf/textures/%s.png" % n); ab = lambda d: Image.open(io.BytesIO(d)); E.i(len(bs)); sem = []
    def le(d):
        """A figura do mod, ou nada quando falta ou veio estragada no JAR."""
        try: return d and ab(d).convert("RGBA")
        except OSError: return None
    for b in bs:
        n = b["nome"]; T(nomes.get("tile.%s.name" % n, n)); E.f(b["dureza"], b["resiste"]); E.i(["", "pickaxe", "axe", "shovel"].index(b["ferr"]), b["nivel"], b["som"], round(b["luz"] * 15) if b["luz"] <= 1 else 15, {"FNaF1Tab": 1, "FNaF2Tab": 2, "FNaF3Tab": 3}.get(b["aba"], 0), b["senta"])
        if b["ossos"]: d = le(tem("items/" + n)); E.i(figura(d if d else sem.append(n) or retrato(b["ossos"], folha, onde)), 1)
        else: j = json.loads(F.arq["assets/fnaf/models/block/%s.json" % n]); E.i(figura(ab(arquivo(F, (lambda t: t.split(":")[0] + ":textures/" + t.split(":")[1] + ".png")(list(j["textures"].values())[0])))), 0)
        for cx in b["caixas"]:
            E.f(*cx[0]); E.i(len(cx[1])); [E.f(*c) for c in cx[1]]
        if b["ossos"]: E.i(len(b["ossos"])); poe_ossos(E, b["ossos"], onde); [E.f(*[g[i][j] for i in range(3) for j in range(4)]) for g in b.get("gira") or [UM] * 4]
    its = [(lambda n: n.f["nome"].split(":")[-1] if isinstance(n, Obj) else n)(i.f.get("setRegistryName") or i.f.get("func_77655_b")) for i in F.m.est[P + "init/FNAFItemInit", "ITEMS"].f["v"] if not F.m.eh(i.c, "net/minecraft/item/ItemBlock")]; E.i(len(its)); [(T(nomes.get("item.%s.name" % n, n)), E.i(figura(le(tem("items/" + n)) or Image.new("RGBA", (16, 16), (120, 220, 230, 255))))) for n in its]
    rc = [json.loads(v) for k, v in F.arq.items() if k.startswith("assets/fnaf/recipes/") and k.endswith(".json")]; E.i(len(rc))
    for q in rc:
        l = q["pattern"]; w = max(map(len, l)); E.i(its.index(q["result"]["item"].split(":")[1]), q["result"].get("count", 1), w, len(l), *[GRUPOS[q["key"][x]["item"].split(":")[1]] if x != " " else 0 for y in l for x in y.ljust(w)])
    [T(nomes.get(k, k)) for k in ("itemGroup.FNaFUniverse", "itemGroup.FNaF1", "itemGroup.FNaF2", "itemGroup.FNaF3")]; [ic.append(ovo(r["cores"])) for r in cr]; E.i(len(ic)); E.v += [int(v) for i in ic for v in np.frombuffer(i[..., [3, 0, 1, 2]].tobytes(), ">u4")]
    r = struct.pack(">4I", lado, alt, len(M.cod), len(E.v)) + struct.pack(">%dI" % len(M.cod), *M.cod) + struct.pack(">%dI" % len(E.v), *E.v) + folha[..., [3, 0, 1, 2]].tobytes() + estatica(F); open(sys.argv[3], "wb").write(b"U3F1" + struct.pack(">I", zlib.crc32(r)) + r)
    if len(sys.argv) > 4: Image.fromarray(folha).save(sys.argv[4]); Image.fromarray(np.concatenate([np.concatenate((ic + [ic[0] * 0] * (-len(ic) % 16))[i:i + 16], 1) for i in range(0, len(ic), 16)])).resize((1024, 64 * -(-len(ic) // 16)), 0).save(sys.argv[4][:-4] + "_icones.png")
    grava_sons(F, sons, os.path.splitext(sys.argv[3])[0] + "_sons.bin")
    print("%d criaturas, %d blocos, %d itens, folha %dx%d (%d%%), código %d, dados %d palavras, %d KiB" % (len(cr), len(bs), len(its), lado, alt, uso * 100, len(M.cod), len(E.v), (len(r) + 8) // 1024)); print("figura feita do modelo:", " ".join(sem)); print("chamadas de fora sem resposta:", F.avisos)
def estatica(F):
    """Os três quadros de estática que o mod traz e não usa: brancos, com a claridade no alfa, 512x288 cada."""
    s = np.full((1024, 512, 4), 255, np.uint8); s[..., 0] = 0
    for i in range(3): s[i * 288:i * 288 + 288, :, 0] = np.asarray(Image.open(io.BytesIO(F.arq["assets/fnaf/textures/menu/static%d.png" % (6 + i)])).convert("L").resize((512, 288), Image.LANCZOS))
    return s.tobytes()
if __name__ == "__main__": main()

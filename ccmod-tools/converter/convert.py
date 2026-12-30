#!/usr/bin/env python3
"""Converte a saida do assador em <mod>.ccm (big-endian, lido direto pelo console) + WAVs.
uso: convert.py --bake DIR --mod JAR [--dep JAR] --vis vis.so --out DIR [--name fnaf] [--blockbase 2650] [--itembase 12050]"""
import argparse, hashlib, inspect, io, json, os, pickle, re, struct, subprocess, sys
from multiprocessing import Pool
import numpy as np
from PIL import Image
import anim
from geom import Bake, Atlas, aff, canon_mat, xform, clean

SIZES = [(64, 64), (128, 64), (128, 128), (256, 128), (256, 256), (512, 256), (512, 512), (1024, 512)]
B = None

def pal(a):
    """8 bits com paleta ARGB; indice 0 = transparente. Devolve (paleta, indices, erro medio)"""
    h, w = a.shape[:2]; op = a[:, :, 3] >= 26; rgb = np.zeros((h, w, 3), 'u1'); rgb[op] = a[op][:, :3]; idx = np.zeros((h, w), 'u1'); P = np.zeros((256, 4), 'u1')
    if op.any():
        px = a[op][:, :3]; u = np.unique(px, axis=0)
        if len(u) <= 255: P[1:1 + len(u), 1:] = u; lut = {tuple(c): i + 1 for i, c in enumerate(u.tolist())}; idx[op] = [lut[tuple(c)] for c in px.tolist()]
        else:
            q = Image.fromarray(px[None]).quantize(255, Image.Quantize.MEDIANCUT, kmeans=2, dither=Image.Dither.NONE); p = np.array(q.getpalette()[:765], 'u1').reshape(-1, 3); P[1:1 + len(p), 1:] = p; idx[op] = np.array(q)[0] + 1
        P[1:, 0] = 255
    return P, idx, float(np.abs(P[idx][:, :, 1:].astype(int) - rgb)[op].mean()) if op.any() else 0.

def finish(clusters, cap=64):
    """clusters: [(osso, quads(n,4,5), img)] -> modelo com atlas proprio"""
    at = Atlas(SIZES, cap); out = []; n0 = 0
    for bone, q, img in clusters:
        n0 += len(q); q = clean(q, img)
        if len(q): q = q[B.seen(q, img, *((160, 384) if len(q) > 60 else (120, 160))) > 0]
        if not len(q): continue
        for x in q: at.add(x, img)
        out.append((bone, q))
    tex, uv = at.build(); p, idx, e = pal(tex); k = 0; cl = []
    for bone, q in out:
        q = q.copy(); q[:, :, 3:] = uv[k:k + len(q)]; k += len(q); n = np.cross(q[:, 1, :3] - q[:, 0, :3], q[:, 2, :3] - q[:, 1, :3]); n /= np.maximum(np.linalg.norm(n, axis=1), 1e-12)[:, None]; cl.append((bone, n, q))
    return dict(clusters=cl, tex=(idx.shape[1], idx.shape[0], p, idx), scale=at.scale, q0=n0, q=k, perr=e)

def entity(e):
    n, ds = e['samples'], e['draws']; played = e.get('clipWalk') is not None and max(e['clipWalk'], e['clipIdle'], e['clipAttack']) >= 0; lim = n if played else min(n, anim.HEAD + 20)
    root, loc, bones, bi = [], [], [], {}
    for i, d in enumerate(ds):
        p = d['parent']; t = B.track(d, n) if 'track' in d else None
        if t is not None and np.ptp(t[:lim], 0).max() > 1e-5:
            ch = np.concatenate([t[:, :6], np.ones((n, 3)), t[:, 6:]], 1) if d['canon'] else anim.decompose(t.reshape(n, 3, 4)); r = anim.bone(ch) if ch is not None else None
            if r is None or max(r['err'], r['err_amt']) > 5e-3: r = anim.spin(t.reshape(n, 3, 4))
            if r is None or max(r['err'], r['err_amt'], r['err_age']) > 5e-3: raise SystemExit('%s peca %d: animacao sem forma fechada' % (e['key'], i))
            r['parent'] = root[p] if p >= 0 else -1; r['pre'] = loc[p] if p >= 0 else np.eye(4)
            r['clips'] = [np.concatenate([ch[c['first']:c['first'] + c['frames'], :6], ch[c['first']:c['first'] + c['frames'], 9:]], 1) for c in e['clips']] if played else []
            root.append(len(bones)); bones.append(r); loc.append(np.eye(4)); continue
        m = canon_mat(np.array(d['c0'], 'f8')) if 'c0' in d else aff(d['local']) if t is None else canon_mat(t[0]) if d['canon'] else aff(t[0]); root.append(root[p] if p >= 0 else -1); loc.append((loc[p] if p >= 0 else np.eye(4)) @ m)
    cl = {}
    for i, d in enumerate(ds): cl.setdefault(root[i], []).append(xform(B.mesh(d['mesh']), loc[i]))
    m = finish([(k, np.concatenate(v), B.image(e['texture'])) for k, v in sorted(cl.items())]); m['bones'] = bones; m['clips'] = [(c['frames'], c['loop'], c['speed']) for c in e['clips']] if played else []; return m

def jsonmodel(rl):
    """modelo JSON de bloco -> quads em blocos"""
    ns, p = rl.split(':'); j = json.loads(B.read('assets/%s/models/%s.json' % (ns, p))); out = {}
    for el in j['elements']:
        a, b = np.array(el['from'], 'f8') / 16, np.array(el['to'], 'f8') / 16; r = el.get('rotation')
        F = {'down': ((a[0], a[1], b[2]), (a[0], a[1], a[2]), (b[0], a[1], a[2]), (b[0], a[1], b[2])), 'up': ((a[0], b[1], a[2]), (a[0], b[1], b[2]), (b[0], b[1], b[2]), (b[0], b[1], a[2])),
             'north': ((b[0], b[1], a[2]), (b[0], a[1], a[2]), (a[0], a[1], a[2]), (a[0], b[1], a[2])), 'south': ((a[0], b[1], b[2]), (a[0], a[1], b[2]), (b[0], a[1], b[2]), (b[0], b[1], b[2])),
             'west': ((a[0], b[1], a[2]), (a[0], a[1], a[2]), (a[0], a[1], b[2]), (a[0], b[1], b[2])), 'east': ((b[0], b[1], b[2]), (b[0], a[1], b[2]), (b[0], a[1], a[2]), (b[0], b[1], a[2]))}
        for f, d in el['faces'].items():
            P = np.array(F[f]); u0, v0, u1, v1 = np.array(d['uv'], 'f8') / 16; uv = [(u0, v0), (u0, v1), (u1, v1), (u1, v0)]; k = d.get('rotation', 0) // 90; uv = uv[k:] + uv[:k]
            if r:
                t = np.radians(r['angle']); o = np.array(r['origin'], 'f8') / 16; x = 'xyz'.index(r['axis']); y, z = (x + 1) % 3, (x + 2) % 3; Q = P - o; s = 1 / np.cos(t) if r.get('rescale') else 1; P = Q.copy(); P[:, y] = (np.cos(t) * Q[:, y] - np.sin(t) * Q[:, z]) * s; P[:, z] = (np.sin(t) * Q[:, y] + np.cos(t) * Q[:, z]) * s; P += o
            t = d['texture']
            while t.startswith('#'): t = j['textures'][t[1:]]
            ns2, p2 = t.split(':') if ':' in t else ('minecraft', t); out.setdefault('%s:textures/%s.png' % (ns2, p2), []).append(np.concatenate([P, np.array(uv)], 1).astype('f4'))
    return [(-1, np.array(q), B.image(t)) for t, q in out.items()]

def block(b):
    mod, name = b['key'].split(':'); s = b['states']
    if s and s[0].get('draws'):
        by = {}
        for d in s[0]['draws']: by.setdefault(d['tex'], []).append(xform(B.mesh(d['mesh']), aff(d['m'])))
        m = finish([(-1, np.concatenate(q), B.image(t)) for t, q in by.items()]); X = []
        for st in s:
            x = aff(st['draws'][0]['m']) @ np.linalg.inv(aff(s[0]['draws'][0]['m'])); X.append(x)
            for p, q in zip(s[0]['draws'], st['draws']):
                if p['mesh'] != q['mesh'] or np.abs(x @ aff(p['m']) - aff(q['m'])).max() > 1e-3: raise SystemExit(b['key'] + ': estados nao sao a mesma peca girada')
        m['roots'] = X; m['bones'] = []; m['clips'] = []; return m
    st = json.loads(B.read('assets/%s/blockstates/%s.json' % (mod, name)))['variants']; rl = st['normal']['model']; ns, p = rl.split(':'); path = ns + ':block/' + p; j = json.loads(B.read('assets/%s/models/block/%s.json' % (ns, p)))
    if 'elements' not in j: return None
    m = finish(jsonmodel(path)); m['roots'] = [np.eye(4)]; m['bones'] = []; m['clips'] = []; return m

CACHE = None
def job(a):
    """cada modelo vai para um cache que depende dos dados de entrada e do proprio conversor"""
    f = None
    if CACHE:
        src = b''.join(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), x), 'rb').read() for x in ('geom.py', 'anim.py', 'vis.c')) + inspect.getsource(finish).encode() + (inspect.getsource(entity) if a[0] == 'e' else inspect.getsource(block) + inspect.getsource(jsonmodel)).encode() + inspect.getsource(pal).encode()
        f = os.path.join(CACHE, hashlib.sha1(src + STAMP + json.dumps(a, sort_keys=True).encode()).hexdigest() + '.pkl')
        if os.path.exists(f): return pickle.load(open(f, 'rb'))
    try: r = entity(a[1]) if a[0] == 'e' else block(a[1])
    except SystemExit as x: return str(x)
    if f: pickle.dump(r, open(f + '.%d' % os.getpid(), 'wb')); os.replace(f + '.%d' % os.getpid(), f)
    return r

def icon(rl):
    im = B.image(rl)
    if im is None: return None
    im = Image.fromarray(im[:im.shape[1]]); im = im if im.size == (16, 16) else im.resize((16, 16), Image.BOX if im.width > 16 else Image.NEAREST); b = io.BytesIO(); im.save(b, 'PNG'); return b.getvalue()

class W:
    """arquivo: cabecalho, area residente (registros e textos) e area sob demanda (atlas e quads)"""
    def __init__(s): s.b = bytearray(64); s.str = {}; s.lazy = bytearray()
    def raw(s, d, al=4): s.b += b'\0' * (-len(s.b) % al); o = len(s.b); s.b += d; return o
    def text(s, t):
        if t is None: return 0
        if t not in s.str: s.str[t] = s.raw(t.encode('utf-8') + b'\0', 1)
        return s.str[t]
    def cold(s, d): s.lazy += b'\0' * (-len(s.lazy) % 32); o = len(s.lazy); s.lazy += d; return o
f4 = lambda *a: np.asarray(np.concatenate([np.ravel(x) for x in a]) if a else [], '>f4').tobytes()

def model(w, m):
    bones = b''
    for r in m['bones']:
        T = [(c, x) for c, v in r['limb'].items() for x in v]; to = w.raw(b''.join(struct.pack('>i3f', c, *x) for c, x in T)) if T else 0; co = w.raw(f4(*r['clips'])) if r['clips'] else 0
        bones += struct.pack('>iiii', r['parent'], len(T), to, co) + f4(r['base'], r['yaw'], r['pitch'], r['pre'][:3])
    bo = w.raw(bones) if bones else 0; cs = b''
    for bone, n, q in m['clusters']:
        mx = max(float(np.abs(q[:, :, :3]).max()), 1e-6); rec = np.zeros(len(q), [('n', 'i1', 4), ('v', [('p', '>i2', 3), ('t', '>u2', 2)], 4)]); rec['n'][:, :3] = np.round(n * 127); rec['v']['p'] = np.round(q[:, :, :3] / mx * 32767); rec['v']['t'] = np.round(q[:, :, 3:] * 65535); assert rec.itemsize == 44
        cs += struct.pack('>iIIf', bone, len(q), w.cold(rec.tobytes()), mx / 32767)
    co = w.raw(cs); tw, th, p, idx = m['tex']; po = w.cold(p.tobytes()); io_ = w.cold(idx.tobytes()); cl = b''.join(struct.pack('>iiI', fr, int(lo), w.raw(f4(sp))) for fr, lo, sp in m['clips']); clo = w.raw(cl) if cl else 0; ro = w.raw(f4(*[x[:3] for x in m['roots']])) if 'roots' in m else 0
    return struct.pack('>HHIIIIIIIIII', tw, th, po, io_, len(m['clusters']), co, len(m['bones']), bo, len(m['clips']), clo, len(m.get('roots', [])), ro)

def main():
    global B, CACHE, STAMP
    a = argparse.ArgumentParser(description=__doc__); [a.add_argument(x, required=x in ('--bake', '--mod', '--vis', '--out'), default=d) for x, d in (('--bake', None), ('--mod', None), ('--dep', ''), ('--vis', None), ('--out', None), ('--name', 'fnaf'), ('--cache', ''))]; a.add_argument('--blockbase', type=int, default=2650); a.add_argument('--itembase', type=int, default=12050); a.add_argument('--jobs', type=int, default=4); a = a.parse_args()
    B = Bake(a.bake, [a.mod] + ([a.dep] if a.dep else []), a.vis); CACHE = a.cache; STAMP = hashlib.sha1(open(a.mod, 'rb').read() + open(os.path.join(a.bake, 'bake.bin'), 'rb').read()).digest(); J = B.j; ents = [e for e in J['entities'] if e.get('samples')]; blks = J['blocks']; os.makedirs(os.path.join(a.out, a.name), exist_ok=True)
    jobs = [('e', e) for e in ents] + [('b', b) for b in blks]
    if CACHE: os.makedirs(CACHE, exist_ok=True)
    with Pool(a.jobs) as p: R = p.map(job, jobs, 1)
    bad = [r for r in R if isinstance(r, str)]
    if bad: print('\n'.join(bad), file=sys.stderr); return 1
    em, bm = R[:len(ents)], R[len(ents):]; w = W(); lang = {}
    for l in ('en_us', 'pt_br'):
        t = B.read('assets/%s/lang/%s.lang' % (a.name, l))
        if t: lang.update(x.strip().split('=', 1) for x in t.decode('utf-8', 'replace').splitlines() if '=' in x and not x.startswith('#'))
    label = lambda k, key: lang.get(k + '.name') or key.split(':')[1].replace('_', ' ').title()
    # sons
    sj = json.loads(B.read('assets/%s/sounds.json' % a.name)); sidx = {}; recs = b''; todo = {}
    for i, s in enumerate(J['sounds']):
        ns, ev = s.split(':'); sidx[s] = i; d = sj.get(ev, {}); fs = []
        for x in d.get('sounds', []):
            x = {'name': x} if isinstance(x, str) else x; n = x['name'].split(':')[-1]; fl = re.sub(r'[^a-z0-9]+', '_', n.lower()); todo[n] = fl; fs.append(struct.pack('>Iffi', w.text(r'game:\mods\%s\%s' % (a.name, fl)), x.get('volume', 1), x.get('pitch', 1), x.get('weight', 1)))
        recs += struct.pack('>IIII', w.text(s), w.text(d.get('category', 'hostile')), len(fs), w.raw(b''.join(fs)))
    def wav(it):
        o = B.read('assets/%s/sounds/%s.ogg' % (a.name, it[0].lower()))  # o 1.12 baixa a caixa do nome
        if not o: return it[0]
        subprocess.run(['ffmpeg', '-v', 'error', '-y', '-i', 'pipe:0', '-ac', '1', '-ar', '32000', '-c:a', 'pcm_s16le', '-map_metadata', '-1', '-fflags', '+bitexact', os.path.join(a.out, a.name, it[1] + '.wav')], input=o, check=True)
    from concurrent.futures import ThreadPoolExecutor
    with ThreadPoolExecutor(a.jobs) as p: miss = [x for x in p.map(wav, todo.items()) if x]
    so = w.raw(recs); models = b''; mi = {}
    for k, m in [(('e', e['key']), m) for e, m in zip(ents, em)] + [(('b', b['key']), m) for b, m in zip(blks, bm) if m]: mi[k] = len(mi); models += model(w, m)
    mo = w.raw(models); br = b''; noicon = []
    for i, b in enumerate(blks):
        n = b['key'].split(':')[1]; prop = ('b', b['key']) in mi; ic = icon('%s:textures/%s/%s.png' % (a.name, 'items' if prop else 'blocks', n))
        if ic is None:  # sem icone no mod: usa a propria textura do atlas
            noicon.append(n); tw, th, p, idx = bm[i]['tex']; im = Image.fromarray(np.roll(p[idx], -1, 2)).crop((0, 0, min(tw, th), min(tw, th))).resize((16, 16), Image.BOX); o = io.BytesIO(); im.save(o, 'PNG'); ic = o.getvalue()
        sh = [s['shape'] for s in b['states']]; sh = (sh * 4)[:4]
        br += struct.pack('>IIiiII', w.text(b['key']), w.text(label(b['lang'], b['key'])), a.blockbase + i, mi.get(('b', b['key']), -1), w.raw(ic), len(ic)) + struct.pack('>3f', b['hardness'], b['resistance'], b['light'] / 15) + struct.pack('>4I', w.text(b['material']), w.text(b['sound']), int(b['opaque']) | int(b.get('seat', False)) << 1, len(b['states'])) + struct.pack('>Iii', w.text(b['drop']), b['dropMin'], b['dropMax']) + f4(sh) + bytes(b['place'])
    bo = w.raw(br); ir = b''
    for i, t in enumerate(J['items']):
        n = t['key'].split(':')[1]; ic = icon('%s:textures/items/%s.png' % (a.name, n)); ir += struct.pack('>IIiIII', w.text(t['key']), w.text(label(t['lang'], t['key'])), a.itembase + i, t['stack'], w.raw(ic), len(ic))
    io_ = w.raw(ir); er = b''; snd = lambda s: (sidx.get(s.split('|')[0], -1), *map(float, s.split('|')[1:])) if s else (-1, 1., 1.)
    for e in ents:
        at = e['attributes']; amb = sorted(e['ambient'].items()); ao = w.raw(b''.join(struct.pack('>ifff', *snd(k), v) for k, v in amb)) if amb else 0; nm = lang.get('entity.%s.name' % e['name']) or re.sub(r'(?<=[a-z0-9])(?=[A-Z])', ' ', e['name']); melee = lambda t: any('Attack' in x for x in e['ai'][t])
        er += struct.pack('>IIIiII', w.text(e['key']), w.text(nm), w.text(e['class']), mi[('e', e['key'])], e['egg1'] & 0xffffff, e['egg2'] & 0xffffff) + struct.pack('>9f', e['width'], e['height'], e['eye'], e['shadow'], at.get('maxHealth', 20), at.get('movementSpeed', .25), e['damage'], at.get('followRange', 16), at.get('armor', 0)) + struct.pack('>IiIIi', int(e['fireImmune']) | int(e['monster']) << 1 | int(melee('day')) << 2 | int(melee('night')) << 3 | int(e.get('immobileDay', False)) << 4, e['xp'], len(amb), ao, e.get('clipWalk', -1) if e.get('clipWalk') is not None else -1) + b''.join(struct.pack('>iff', *snd(s)) for s in e['sounds'][1:]) + f4(e['pre'][:12])
    eo = w.raw(er); md = J['mods'][-1]; nm, vr = w.text(md['name']), w.text(md['version']); w.raw(b'', 32); w.b += b'\0' * (-len(w.b) % 32)
    w.b[:64] = struct.pack('>4s15I', b'CCM1', 1, len(w.b), nm, vr, len(blks), bo, len(J['items']), io_, len(ents), eo, len(J['sounds']), so, len(mi), mo, len(w.lazy)); out = bytes(w.b + w.lazy); open(os.path.join(a.out, a.name + '.ccm'), 'wb').write(out)
    ms = em + [m for m in bm if m]; print('arquivo %.2f MB (residente %.0f KB); modelos %d; quads %d -> %d; densidade minima %.2f; erro de paleta max %.2f/255' % (len(out) / 1e6, len(w.b) / 1e3, len(ms), sum(m['q0'] for m in ms), sum(m['q'] for m in ms), min(m['scale'] for m in ms), max(m['perr'] for m in ms)))
    from collections import Counter; print('atlas', dict(Counter(m['tex'][:2] for m in ms))); print('sem icone:', noicon, '| sons sem arquivo:', miss, '| wavs', len(todo) - len(miss)); return 0
if __name__ == '__main__': sys.exit(main())

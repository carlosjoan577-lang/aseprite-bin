"""Scans .class files: constant pools -> external class/method/field references."""
import struct, sys, os, json, collections
def parse(data):
    p = 8; n = struct.unpack('>H', data[p:p+2])[0]; p += 2
    cp = [None]*n; i = 1
    while i < n:
        t = data[p]; p += 1
        if t == 1:
            l = struct.unpack('>H', data[p:p+2])[0]; cp[i] = ('u', data[p+2:p+2+l].decode('utf8', 'replace')); p += 2+l
        elif t in (3, 4): cp[i] = ('n', data[p:p+4]); p += 4
        elif t in (5, 6): cp[i] = ('n', data[p:p+8]); p += 8; i += 1
        elif t in (7, 8, 16, 19, 20): cp[i] = ('r', t, struct.unpack('>H', data[p:p+2])[0]); p += 2
        elif t in (9, 10, 11, 12, 17, 18): cp[i] = ('rr', t) + struct.unpack('>HH', data[p:p+4]); p += 4
        elif t == 15: cp[i] = ('mh', data[p], struct.unpack('>H', data[p+1:p+3])[0]); p += 3
        else: raise ValueError('bad tag %d' % t)
        i += 1
    u = lambda k: cp[k][1]
    cls = lambda k: u(cp[k][2])
    acc, this, sup = struct.unpack('>HHH', data[p:p+6]); p += 6
    ni = struct.unpack('>H', data[p:p+2])[0]; p += 2
    ifs = [cls(struct.unpack('>H', data[p+2*j:p+2*j+2])[0]) for j in range(ni)]
    refs = set(); classes = set()
    for e in cp:
        if not e: continue
        if e[0] == 'r' and e[1] == 7: classes.add(u(e[2]))
        if e[0] == 'rr' and e[1] in (9, 10, 11):
            c = cls(e[2]); nt = cp[e[3]]
            refs.add((c, u(nt[2]), u(nt[3]), {9: 'F', 10: 'M', 11: 'I'}[e[1]]))
    return dict(name=cls(this), super=cls(sup) if sup else None, ifaces=ifaces if False else ifs, classes=classes, refs=refs, acc=acc)
if __name__ == '__main__':
    root = sys.argv[1]; res = []
    for d, _, fs in os.walk(root):
        for f in fs:
            if f.endswith('.class'):
                try: res.append(parse(open(os.path.join(d, f), 'rb').read()))
                except Exception as ex: print('ERR', d, f, ex, file=sys.stderr)
    own = {r['name'] for r in res}
    ext = collections.Counter(); extm = collections.defaultdict(set); supers = collections.Counter()
    for r in res:
        for s in [r['super']] + r['ifaces']:
            if s and s not in own: supers[s] += 1
        for c, n, d, k in r['refs']:
            if c not in own and not c.startswith('['): ext[c] += 1; extm[c].add((n, d, k))
    json.dump(dict(own=sorted(own), ext={c: sorted(extm[c]) for c in extm}, supers=supers), open(sys.argv[2], 'w'), indent=0, default=list)
    print('classes', len(res), 'external classes', len(ext), 'external members', sum(len(v) for v in extm.values()))
    grp = collections.Counter()
    for c in ext:
        g = c.split('/')
        grp['/'.join(g[:3]) if g[0] in ('net','com','org','io') else g[0]] += 1
    for k, v in grp.most_common(25): print(v, k)

"""Avaliador simbólico de bytecode Java, para tirar de um mod os dados que ele monta em código (modelos, registros, números).

Não há JVM, arquivo nem rede: cada instrução é imitada sobre valores do Python, e o que vem de fora do mod só existe se
`Fora` souber responder. Número que depende do jogo em andamento vira `Sim`, uma expressão Molang."""
import math, struct
from .classfile import ClassFile, parse_desc


class Sim:
    """Expressão que só o jogo sabe calcular."""
    def __init__(s, t): s.t = t
    def __repr__(s): return s.t
class Obj:
    def __init__(s, c, **k): s.c = c; s.f = k
    def __repr__(s): return "<%s>" % s.c.split("/")[-1]
class Classe:
    def __init__(s, n): s.n = n
class Falta(Exception): pass
class Lanca(Exception): pass


def f32(x):
    try: return struct.unpack("f", struct.pack("f", x))[0]
    except OverflowError: return math.copysign(math.inf, x)
def i32(x): return (int(x) + 0x80000000 & 0xFFFFFFFF) - 0x80000000
def i64(x): return (int(x) + (1 << 63) & (1 << 64) - 1) - (1 << 63)
def txt(x):
    if isinstance(x, Sim): return x.t
    return "(%s)" % repr(float(x)) if x < 0 else repr(float(x)) if "e" not in repr(float(x)) else "%.12f" % x
def conta(op, a, b, arred):
    if isinstance(a, Sim) or isinstance(b, Sim):
        if op == "*" and (a == 0 or b == 0): return 0.0
        if op == "*" and a == 1: return b
        if op in "*/" and b == 1: return a
        if op == "+" and a == 0: return b
        if op in "+-" and b == 0: return a
        if op == "%": raise Falta("resto simbólico")
        return Sim("(%s %s %s)" % (txt(a), op, txt(b)))
    if op == "+": r = a + b
    elif op == "-": r = a - b
    elif op == "*": r = a * b
    elif op == "/":
        if arred in (i32, i64):
            if b == 0: raise Lanca("java/lang/ArithmeticException")
            r = abs(a) // abs(b); r = r if (a < 0) == (b < 0) else -r
        else: r = a / b if b else (math.nan if a == 0 or a != a else math.copysign(math.inf, a))
    else: r = math.fmod(a, b) if arred not in (i32, i64) else int(math.fmod(a, b))
    return arred(r)


class Mod:
    def __init__(s, le, nomes):
        """`le(nome)` devolve os bytes de uma classe; `nomes` é o conjunto das que existem."""
        s.le, s.nomes, s.cls, s.est, s.ini = le, nomes, {}, {}, set(); s.passos = 0; s.fora = None
    def classe(s, n):
        if n not in s.nomes: return None
        if n not in s.cls: s.cls[n] = ClassFile(s.le(n))
        return s.cls[n]
    def linha(s, n):
        """A classe e as de cima, até a primeira que não é do mod."""
        r = []
        while n:
            r.append(n); c = s.classe(n); n = c.super if c else None
        return r
    def eh(s, n, de):
        for k in s.linha(n):
            c = s.classe(k)
            if k == de or c and any(i == de or s.eh(i, de) for i in c.interfaces): return True
            if not c: return s.fora.eh(k, de)
        return False
    def acha(s, n, sig):
        for k in s.linha(n):
            c = s.classe(k)
            if not c: return None
            for m in c.methods:
                if m.name + m.desc == sig and not m.abstract: return m
        return None
    def pronta(s, n):
        c = s.classe(n)
        if not c or n in s.ini: return
        s.ini.add(n)
        if c.super: s.pronta(c.super)
        for f in c.fields:
            if f.static: s.est.setdefault((n, f.name), 0 if f.desc[0] in "ZBCSIJ" else 0.0 if f.desc[0] in "FD" else None)
            if f.static and "ConstantValue" in f.attrs: s.est[n, f.name] = s.const(c, struct.unpack(">H", c.d[f.attrs["ConstantValue"][0]:][:2])[0])
        m = next((m for m in c.methods if m.name == "<clinit>"), None)
        if m: s.roda(m, [])
    def const(s, c, i):
        t = c.cp[i]
        return {"I": lambda: t[1], "J": lambda: t[1], "F": lambda: struct.unpack(">f", struct.pack(">I", t[1]))[0], "D": lambda: struct.unpack(">d", struct.pack(">Q", t[1]))[0], "str": lambda: c.utf(t[1]), "cls": lambda: Classe(c.utf(t[1]))}[t[0]]()
    def novo(s, n, sig="()V", *a):
        o = Obj(n); s.cria(o, n, sig, a); return o
    def cria(s, o, n, sig, a):
        s.pronta(n); m = next((m for m in s.classe(n).methods if m.name + m.desc == "<init>" + sig), None) if s.classe(n) else None
        if m: s.roda(m, [o, *a])
        else: s.fora.cria(o, n, sig, list(a))
    def chama(s, o, sig, *a):
        """Chama um método pelo nome e descritor, do mod ou de fora."""
        n = o.c if isinstance(o, Obj) else None
        if n == "lambda": return s.solta(o, *a)
        m = s.acha(n, sig) if n else None
        return s.roda(m, [o, *a]) if m else s.fora.chama(o, n or "?", sig, list(a))
    def estatico(s, n, sig, *a):
        s.pronta(n); m = s.acha(n, sig); return s.roda(m, list(a)) if m else s.fora.chama(None, n, sig, list(a))
    def campo(s, n, nome):
        for k in s.linha(n):
            s.pronta(k)
            if (k, nome) in s.est: return (k, nome)
            c = s.classe(k)
            for i in c.interfaces if c else ():
                q = s.campo(i, nome)
                if q: return q
        return None
    def lamb(s, c, i, st):
        """Lambda ou referência a método: guarda o alvo e o que foi capturado."""
        b, nt = c.cp[i][1:]; nome, desc = c.nat(nt); mh, ar = c.bootstrap[b]; dono = c.ref(c.cp[mh][2])[0]
        if dono != "java/lang/invoke/LambdaMetafactory": raise Falta("invokedynamic " + dono)
        _, k, r = c.cp[ar[1]]; ref = c.ref(r); n = len(parse_desc(desc)[0]); cap = st[len(st) - n:] if n else []
        if n: del st[-n:]
        return Obj("lambda", tipo=k, ref=ref, cap=cap, nome=nome)
    def solta(s, l, *a):
        """Executa um lambda."""
        k, (n, m, d), a = l.f["tipo"], l.f["ref"], [*l.f["cap"], *a]
        if k == 8: return s.novo(n, d, *a)
        if k == 6: return s.estatico(n, m + d, *a)
        return s.chama(a[0], m + d, *a[1:]) if k != 7 else s.roda(s.acha(n, m + d), a)

    def roda(s, m, args):
        c, cod, p = m.cf, m.code, 0; v = [None] * (m.max_locals + 2); i = 0
        if cod is None: raise Falta("sem código: %s.%s" % (c.name, m.name))
        for a, t in zip(args, ([] if m.static else ["L"]) + parse_desc(m.desc)[0]): v[i] = a; i += 2 if t in "JD" else 1
        st = []
        u1 = lambda q: cod[q]; u2 = lambda q: cod[q] << 8 | cod[q + 1]; s2 = lambda q: struct.unpack_from(">h", cod, q)[0]; s4 = lambda q: struct.unpack_from(">i", cod, q)[0]
        while True:
            s.passos += 1
            if s.passos > 40_000_000: raise Falta("laço sem fim em %s.%s" % (c.name, m.name))
            o = cod[p]
            try:
                if o == 0: p += 1
                elif o == 1: st.append(None); p += 1
                elif o <= 8: st.append(o - 3); p += 1
                elif o <= 10: st.append(o - 9); p += 1
                elif o <= 13: st.append(float(o - 11)); p += 1
                elif o <= 15: st.append(L2(float(o - 14))); p += 1
                elif o == 16: st.append(struct.unpack("b", cod[p + 1:p + 2])[0]); p += 2
                elif o == 17: st.append(s2(p + 1)); p += 3
                elif o == 18: st.append(s.const(c, u1(p + 1))); p += 2
                elif o == 19: st.append(s.const(c, u2(p + 1))); p += 3
                elif o == 20: st.append(L2(s.const(c, u2(p + 1)))); p += 3
                elif o in (21, 23, 25): st.append(v[u1(p + 1)]); p += 2
                elif o in (22, 24): st.append(L2(v[u1(p + 1)])); p += 2
                elif 26 <= o <= 45: k, n = divmod(o - 26, 4); st.append(L2(v[n]) if k in (1, 3) else v[n]); p += 1
                elif 46 <= o <= 53:
                    i, a = st.pop(), st.pop()
                    if i < 0 or i >= len(a): raise Lanca("java/lang/ArrayIndexOutOfBoundsException")
                    st.append(L2(a[i]) if o in (47, 49) else a[i]); p += 1
                elif 54 <= o <= 58: v[u1(p + 1)] = st.pop(); p += 2
                elif 59 <= o <= 78: v[(o - 59) % 4] = st.pop(); p += 1
                elif 79 <= o <= 86:
                    x, i, a = st.pop(), st.pop(), st.pop()
                    if a is None: raise Lanca("java/lang/NullPointerException")
                    if i < 0 or i >= len(a): raise Lanca("java/lang/ArrayIndexOutOfBoundsException")
                    a[i] = nu(x); p += 1
                elif o == 87: st.pop(); p += 1
                elif o == 88:
                    if not isinstance(st.pop(), L2): st.pop()
                    p += 1
                elif o == 89: st.append(st[-1]); p += 1
                elif o == 90: st.insert(-2, st[-1]); p += 1
                elif o == 91: st.insert(-2 if isinstance(st[-2], L2) else -3, st[-1]); p += 1
                elif o == 92: st += st[-1:] if isinstance(st[-1], L2) else st[-2:]; p += 1
                elif o in (93, 94):
                    k = st[-1:] if isinstance(st[-1], L2) else st[-2:]; n = len(k); ab = 1 if o == 93 or isinstance(st[-n - 1], L2) else 2; st[len(st) - n - ab:len(st) - n - ab] = k; p += 1
                elif o == 95: st[-1], st[-2] = st[-2], st[-1]; p += 1
                elif 96 <= o <= 115:
                    b, a = nu(st.pop()), nu(st.pop()); k, t = divmod(o - 96, 4); r = conta("+-*/%"[k], a, b, (i32, i64, f32, float)[t]); st.append(L2(r) if t in (1, 3) else r); p += 1
                elif 116 <= o <= 119: a = st.pop(); st.append(L2(neg(nu(a))) if isinstance(a, L2) else neg(a)); p += 1
                elif 120 <= o <= 131:
                    b, a = nu(st.pop()), nu(st.pop()); k, l = divmod(o - 120, 2); n = 64 if l else 32; w = i64 if l else i32
                    r = w([lambda: a << (b & n - 1), lambda: a >> (b & n - 1), lambda: (a & (1 << n) - 1) >> (b & n - 1), lambda: a & b, lambda: a | b, lambda: a ^ b][k]()); st.append(L2(r) if l else r); p += 1
                elif o == 132: v[u1(p + 1)] = i32(v[u1(p + 1)] + struct.unpack("b", cod[p + 2:p + 3])[0]); p += 3
                elif 133 <= o <= 147:
                    a = nu(st.pop()); w = {133: i64, 134: f32, 135: float, 136: i32, 137: f32, 138: float, 139: i32, 140: i64, 141: float, 142: i32, 143: i64, 144: f32, 145: lambda x: (int(x) + 128 & 255) - 128, 146: lambda x: int(x) & 65535, 147: lambda x: (int(x) + 32768 & 65535) - 32768}[o]
                    if isinstance(a, Sim):
                        if o not in (134, 135, 138, 141, 144): raise Falta("conversão simbólica para inteiro")
                    else: a = w(a)
                    st.append(L2(a) if o in (133, 135, 138, 140, 141, 143) else a); p += 1
                elif 148 <= o <= 152:
                    b, a = nu(st.pop()), nu(st.pop())
                    if isinstance(a, Sim) or isinstance(b, Sim): raise Falta("comparação simbólica em %s.%s" % (c.name, m.name))
                    st.append((-1 if o in (149, 151) else 1) if a != a or b != b else (a > b) - (a < b)); p += 1
                elif 153 <= o <= 158: a = st.pop(); p = p + s2(p + 1) if s.testa(o - 153, a, 0, m) else p + 3
                elif 159 <= o <= 164: b = st.pop(); a = st.pop(); p = p + s2(p + 1) if s.testa(o - 159, a, b, m) else p + 3
                elif o in (165, 166): b, a = st.pop(), st.pop(); p = p + s2(p + 1) if (a is b) == (o == 165) else p + 3
                elif o == 167: p += s2(p + 1)
                elif o in (170, 171):
                    x = st.pop(); q = p + 4 & ~3; d = p + s4(q)
                    if o == 170: lo, hi = s4(q + 4), s4(q + 8); p = p + s4(q + 12 + 4 * (x - lo)) if lo <= x <= hi else d
                    else: p = next((p + s4(q + 12 + 8 * k) for k in range(s4(q + 4)) if s4(q + 8 + 8 * k) == x), d)
                elif 172 <= o <= 176: return nu(st.pop())
                elif o == 177: return None
                elif 178 <= o <= 181:
                    n, f, d = c.ref(u2(p + 1)); lg = d[0] in "JD"
                    if o < 180:
                        k = s.campo(n, f)
                        if o == 178: x = s.est[k] if k else s.fora.campo(n, f); st.append(L2(x) if lg else x)
                        else: s.est[k or (n, f)] = nu(st.pop())
                    elif o == 180:
                        a = st.pop()
                        if a is None: raise Lanca("java/lang/NullPointerException")
                        x = a.f[f] if f in a.f else s.fora.padrao(a, n, f, d); st.append(L2(x) if lg else x)
                    else: x = nu(st.pop()); a = st.pop(); a.f[f] = x; s.fora.pos(a, f, x)
                    p += 3
                elif 182 <= o <= 185:
                    n, f, d = c.ref(u2(p + 1)); ar, r = parse_desc(d); k = len(ar); a = [nu(x) for x in st[len(st) - k:]] if k else []
                    if k: del st[-k:]
                    if o == 184: r_ = s.estatico(n, f + d, *a)
                    else:
                        q = st.pop()
                        if o == 183: 
                            if f == "<init>": r_ = s.cria(q, n, d, a)
                            else: w = s.acha(n, f + d); r_ = s.roda(w, [q, *a]) if w else s.fora.chama(q, n, f + d, a)
                        elif q is None: raise Lanca("java/lang/NullPointerException")
                        elif isinstance(q, Obj) and q.c == "lambda" and f not in ("getClass", "hashCode", "equals"): r_ = s.solta(q, *a)
                        else: w = s.acha(q.c, f + d) if isinstance(q, Obj) else None; r_ = s.roda(w, [q, *a]) if w else s.fora.chama(q, n, f + d, a)
                    if r != "V": st.append(L2(r_) if r in "JD" else r_)
                    p += 5 if o == 185 else 3
                elif o == 186: st.append(s.lamb(c, u2(p + 1), st)); p += 5
                elif o == 187: st.append(Obj(c.cls(u2(p + 1)))); p += 3
                elif o == 188: n = st.pop(); st.append([0.0 if u1(p + 1) in (6, 7) else 0] * n); p += 2
                elif o == 189: n = st.pop(); st.append([None] * n); p += 3
                elif o == 190: st.append(len(st.pop())); p += 1
                elif o == 191: raise Lanca(st.pop())
                elif o == 192: p += 3
                elif o == 193: a = st.pop(); n = c.cls(u2(p + 1)); st.append(int(isinstance(a, Obj) and s.eh(a.c, n))); p += 3
                elif o in (194, 195): st.pop(); p += 1
                elif o in (198, 199): p = p + s2(p + 1) if (st.pop() is None) == (o == 198) else p + 3
                elif o == 200: p += s4(p + 1)
                else: raise Falta("instrução %d em %s.%s" % (o, c.name, m.name))
            except Lanca as e:
                h = next((h for h in m.handlers if h[0] <= p < h[1]), None)
                if not h: raise
                st = [Obj(e.args[0] if isinstance(e.args[0], str) else e.args[0].c)]; p = h[2]
            except Falta as e:
                if not getattr(e, "onde", None): e.onde = "%s.%s+%d" % (c.name, m.name, p); e.args = (e.args[0] + " (" + e.onde + ")",)
                raise
    def testa(s, k, a, b, m):
        a, b = nu(a), nu(b)
        if isinstance(a, Sim) or isinstance(b, Sim): raise Falta("desvio simbólico (%s, %s) em %s.%s" % (a, b, m.cf.name, m.name))
        return [a == b, a != b, a < b, a >= b, a > b, a <= b][k]


class L2:
    """long ou double na pilha: `dup2` e `pop2` precisam saber."""
    __slots__ = ("x",)
    def __new__(cls, x): o = object.__new__(cls); o.x = x.x if isinstance(x, L2) else x; return o
def nu(x): return x.x if isinstance(x, L2) else x
def neg(a): return Sim("(-%s)" % txt(a)) if isinstance(a, Sim) else -a

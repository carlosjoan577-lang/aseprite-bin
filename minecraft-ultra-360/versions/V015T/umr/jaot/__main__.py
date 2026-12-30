"""jaot: converte bytecode Java em C antes da execução (AOT), sem JVM no destino.

Uso: python3 -m jaot saida.c entrada.jar|pasta|arquivo.class ... [--report r.json]
Métodos de fora da entrada (JDK, Minecraft, Forge) viram funções externas que o runtime implementa.
O que não é suportado é listado no relatório e vira um método que lança exceção; nunca é omitido em silêncio.
"""
import argparse, collections, json, os, re, struct, sys, zipfile, zlib
from .classfile import ClassFile, kind, parse_desc

CT = dict(I="int32_t", J="int64_t", F="float", D="double", A="Obj*", V="void")
HOST = r"@([\w/$]+)\.([\w<>$]+\([^)]*\)[^@\s]+)@"
ELEM = {"Z": "int8_t", "B": "int8_t", "C": "uint16_t", "S": "int16_t", "I": "int32_t", "J": "int64_t", "F": "float", "D": "double"}


class Unsupported(Exception):
    pass


def mang(*p):
    s = "__".join(re.sub(r"\W", "_", x) for x in p[:2])[-70:]
    return "%s_%08x" % (s, zlib.crc32("\0".join(p).encode("utf-8", "surrogatepass")))


def cstr(s):
    return '"' + "".join("\\%03o" % b for b in s.encode("utf-8", "surrogatepass")) + '"'


class World:
    def __init__(self, classes):
        self.c = classes
        self.sub = collections.defaultdict(list)
        for c in classes.values():
            for s in [c.super] + c.interfaces:
                if s: self.sub[s].append(c.name)
        self.decl = {n: {(m.name, m.desc): m for m in c.methods} for n, c in classes.items()}
        self.ext, self.extfld, self.extcls, self.sels, self.selinv, self.strs = {}, {}, set(), {}, {}, {}
        self.lambdas, self.bad, self.stats = [], [], collections.Counter()
        self.vt = {}

    # --- resolução -----------------------------------------------------------------------
    def find(self, owner, sig):
        """Classe da entrada que declara o método, subindo a herança; None se for externo."""
        n = owner
        while n in self.c:
            if sig in self.decl[n]: return n
            n = self.c[n].super
        seen, todo = set(), [owner]
        while todo:
            n = todo.pop(0)
            if n in seen or n not in self.c: continue
            seen.add(n)
            m = self.decl[n].get(sig)
            if m and self.c[n].access & 0x200 and not m.abstract: return n
            todo += self.c[n].interfaces + ([self.c[n].super] if self.c[n].super else [])
        n = owner
        todo, seen = [owner], set()
        while todo:
            n = todo.pop(0)
            if n in seen or n not in self.c: continue
            seen.add(n)
            if sig in self.decl[n]: return n
            todo += self.c[n].interfaces + ([self.c[n].super] if self.c[n].super else [])
        return None

    def field_owner(self, owner, name, desc):
        todo = [owner]
        while todo:
            n = todo.pop(0)
            if n not in self.c: continue
            if any(f.name == name and f.desc == desc for f in self.c[n].fields): return n
            todo += self.c[n].interfaces + ([self.c[n].super] if self.c[n].super else [])
        return None

    def ext_super(self, owner):
        while owner in self.c: owner = self.c[owner].super
        return owner

    def below(self, n):
        r, todo = [], [n]
        while todo:
            x = todo.pop()
            if x in r: continue
            r.append(x)
            todo += self.sub[x]
        return r

    def vtable(self, n):
        """Lista de (assinatura, classe que implementa). Slots do pai vêm primeiro."""
        if n not in self.c: return []
        if n in self.vt: return self.vt[n]
        c = self.c[n]
        t = [] if c.access & 0x200 else list(self.vtable(c.super))
        at = {s: i for i, (s, _) in enumerate(t)}
        for m in c.methods:
            if m.static or m.private or m.name[0] == "<": continue
            s = (m.name, m.desc)
            if s in at: t[at[s]] = (s, n)
            else: at[s] = len(t); t.append((s, n))
        self.vt[n] = t
        return t

    def all_ifaces(self, n):
        r, todo = [], [n]
        while todo:
            x = todo.pop(0)
            if x not in self.c:
                continue
            for i in self.c[x].interfaces:
                if i not in r: r.append(i); todo.append(i)
            if self.c[x].super: todo.append(self.c[x].super)
        return r

    # --- nomes ---------------------------------------------------------------------------
    def K(self, n):
        if n[0] == "[":
            return "mrt_K_arr" + ("A" if n[1] in "L[" else n[1])
        if n not in self.c: self.extcls.add(n)
        return mang("K", n)

    def sel(self, sig):
        """Número estável entre módulos: o CRC-32 de nome+descritor. Colisão interrompe a conversão."""
        n = zlib.crc32((sig[0] + sig[1]).encode("utf-8", "surrogatepass"))
        if self.selinv.setdefault(n, sig) != sig: raise SystemExit("jaot: colisão de seletor: %s e %s" % (sig, self.selinv[n]))
        self.sels[sig] = n
        return n

    def sig_c(self, desc, static):
        a, r = parse_desc(desc)
        k = ([] if static else ["A"]) + [kind(x) for x in a]
        return k, kind(r)

    def proto(self, name, desc, static):
        k, r = self.sig_c(desc, static)
        return "%s %s(%s)" % (CT[r], name, ", ".join("%s p%d" % (CT[x], i) for i, x in enumerate(k)) or "void")

    def fptr(self, desc, static):
        k, r = self.sig_c(desc, static)
        return "%s(*)(%s)" % (CT[r], ", ".join(CT[x] for x in k) or "void")

    def extern(self, owner, name, desc, static):
        n = mang(owner, name, desc)
        self.ext[n] = (owner, name, desc, static)
        return n


class Gen:
    """Um método -> uma função C."""

    def __init__(self, w, cf, m):
        self.w, self.cf, self.m = w, cf, m
        self.vars, self.out, self.xl = {}, {}, {}
        self.i = self.pc = 0

    def v(self, k, n):
        x = "%s%s%d" % ("s" if n >= 0 else "l", k, n if n >= 0 else -n - 1)
        self.vars[x] = CT[k]
        return x

    def loc(self, k, n): return self.v(k, -n - 1)

    def push(self, k):
        self.st.append(k)
        return self.v(k, len(self.st) - 1)

    def pop(self, k=None):
        t = self.st.pop()
        if k and t != k: raise Unsupported("tipo na pilha %s/%s" % (t, k))
        return self.v(t, len(self.st))

    def e(self, s): self.code.append(s)

    def exc(self):
        h = tuple((t, hp) for a, b, hp, t in self.m.handlers if a <= self.pc < b)
        # duas regiões com os mesmos tratadores dividem o mesmo rótulo
        lab = self.xl.setdefault(h, "X%d" % len(self.xl))
        for _, hp in h: self.flow(hp, ["A"])
        return "goto %s;" % lab

    def flow(self, pc, st):
        if pc in self.state:
            if self.state[pc] != st: raise Unsupported("pilha divergente")
        else:
            self.state[pc] = list(st)
            self.todo.append(pc)

    def null(self, o): self.e("if(!%s){mrt_npe();%s}" % (o, self.exc()))
    def after(self): self.e("if(mrt_exc)%s" % self.exc())

    def init(self, n):
        """Inicialização preguiçosa da classe, só quando ela tem <clinit> e não é a própria."""
        w = self.w
        if n == self.cf.name or n not in w.c: return
        x = n
        while x in w.c:
            if ("<clinit>", "()V") in w.decl[x]:
                self.e("if(!%s.st){mrt_init(&%s);if(mrt_exc)%s}" % (w.K(n), w.K(n), self.exc()))
                return
            x = w.c[x].super

    def u1(self): self.i += 1; return self.m.code[self.i - 1]
    def s1(self): return struct.unpack("b", bytes([self.u1()]))[0]
    def u2(self): self.i += 2; return struct.unpack_from(">H", self.m.code, self.i - 2)[0]
    def s2(self): self.i += 2; return struct.unpack_from(">h", self.m.code, self.i - 2)[0]
    def s4(self): self.i += 4; return struct.unpack_from(">i", self.m.code, self.i - 4)[0]

    def run(self):
        m, w = self.m, self.w
        k, r = w.sig_c(m.desc, m.static)
        self.state, self.todo = {0: []}, [0]
        entry, n = [], 0
        for i, x in enumerate(k):
            entry.append("%s=p%d;" % (self.loc(x, n), i))
            n += 2 if x in "JD" else 1
        self.ret = r
        while self.todo:
            pc = self.todo.pop()
            while pc is not None and pc not in self.out:
                self.st = list(self.state[pc])
                self.pc = self.i = pc
                self.code = []
                self.end = False
                self.op(self.u1())
                nxt = None
                if not self.end:
                    nxt = self.i
                    if nxt in self.state:
                        if self.state[nxt] != self.st: raise Unsupported("pilha divergente")
                    else: self.state[nxt] = list(self.st)
                self.out[pc] = (self.code, nxt)
                pc = nxt
        body, order = [], sorted(self.out)
        text = "\n".join("\n".join(c) for c, _ in self.out.values())
        xl = []
        z = "return;" if r == "V" else "return 0;"
        for h, lab in self.xl.items():
            xl.append("%s:" % lab)
            for t, hp in h:
                if t == 0: xl.append("sA0=mrt_exc;mrt_exc=0;goto L%d;" % hp); break
                xl.append("if(mrt_is(mrt_exc,&%s)){sA0=mrt_exc;mrt_exc=0;goto L%d;}" % (w.K(self.cf.cls(t)), hp))
            else: xl.append(z)
            if h: self.vars["sA0"] = CT["A"]
        used = set(re.findall(r"goto L(\d+)", text + "\n".join(xl)))
        for a, pc in enumerate(order):
            c, nxt = self.out[pc]
            if str(pc) in used: body.append("L%d:;" % pc)
            body += c
            if nxt is not None and (a + 1 == len(order) or order[a + 1] != nxt):
                body.append("goto L%d;" % nxt)
                if "L%d:;" % nxt not in body and str(nxt) not in used: used.add(str(nxt))
        # rótulos de desvios criados por código fora de ordem
        need = set(re.findall(r"goto L(\d+)", "\n".join(body + xl))) - set(re.findall(r"^L(\d+):;", "\n".join(body), re.M))
        if need: raise Unsupported("fluxo fora de ordem")
        d = "".join("%s %s=0;" % (t, n) for n, t in sorted(self.vars.items()))
        nm = mang(self.cf.name, m.name, m.desc)
        return "%s{\n%s\n%s\n%s\n%s\n}\n" % (w.proto(nm, m.desc, m.static), d, "".join(entry), "\n".join(body), "\n".join(xl))

    def bin(self, k, f):
        b, a = self.pop(), self.pop()
        self.e("%s=%s;" % (self.push(k), f % dict(a=a, b=b)))

    def branch(self, cond, pc):
        self.flow(pc, self.st)
        if pc <= self.pc: self.e("MRT_PONTO();")
        self.e("%sgoto L%d;" % ("if(%s)" % cond if cond else "", pc))

    def call(self, fn, desc, static, idx=None, recv=None):
        """fn: nome da função ou expressão de ponteiro que usa a variável do receptor."""
        k, r = self.w.sig_c(desc, static)
        a = [self.pop(x) for x in reversed(k)][::-1]
        if not static: self.null(a[0])
        s = "%s(%s)" % (fn(a) if callable(fn) else fn, ",".join(a))
        self.e("%s%s;" % ("" if r == "V" else self.push(r) + "=", s))
        self.after()

    def invoke(self, op, ref):
        w, (own, name, desc) = self.w, ref
        static = op == 0xB8
        sig = (name, desc)
        if own[0] == "[":
            return self.call(w.extern("java/lang/Object", name, desc, static), desc, static)
        d = w.find(own, sig)
        if static: self.init(d or own)
        if d is None:
            if name != "<init>": w.stats["chamadas externas"] += 1
            impl = [x for x in w.below(own)[1:] if not w.c[x].access & 0x200 and any(s == sig for s, _ in w.vtable(x))]
            if op == 0xB9 and (impl or (own, sig) in w.lambda_sigs):
                # o objeto pode ser do mod: a tabela da classe decide (classes do host também a preenchem)
                fp, n = w.fptr(desc, False), w.sel(sig)
                w.stats["virtuais por tabela"] += 1
                return self.call(lambda a: "((%s)mrt_itf(%s->cls,%du))" % (fp, a[0], n), desc, False)
            return self.call(w.extern(w.ext_super(own) if own in w.c else own, name, desc, static), desc, static)
        m = w.decl[d][sig] if d else None
        if static or op == 0xB7 or (m and (m.private or m.access & 0x10)):
            if m.abstract: raise Unsupported("chamada direta a abstrato")
            w.stats["chamadas diretas"] += 1
            return self.call(mang(d, *sig), desc, static)
        # análise da hierarquia inteira: com um só alvo possível, a chamada virtual vira direta
        t = set()
        for x in w.below(own):
            if x in w.c and not w.c[x].access & 0x600:
                y = w.find(x, sig)
                t.add(y)
        lam = any(sig == s for _, s in w.lambda_sigs)
        if len(t) == 1 and None not in t and not lam and not w.decl[next(iter(t))][sig].abstract:
            w.stats["virtuais resolvidas"] += 1
            return self.call(mang(next(iter(t)), *sig), desc, static)
        w.stats["virtuais por tabela"] += 1
        fp = w.fptr(desc, False)
        if not w.c[own].access & 0x200 and d in w.c and not w.c[d].access & 0x200:
            i = [s for s, _ in w.vtable(d)].index(sig)
            return self.call(lambda a: "((%s)%s->cls->vt[%d])" % (fp, a[0], i), desc, False)
        n = w.sel(sig)
        return self.call(lambda a: "((%s)mrt_itf(%s->cls,%du))" % (fp, a[0], n), desc, False)

    def field(self, op, ref):
        w, (own, name, desc) = self.w, ref
        k, o = kind(desc), w.field_owner(own, name, desc)
        static, put = op in (0xB2, 0xB3), op in (0xB3, 0xB5)
        val = self.pop() if put else None
        if static and not put and o and desc == "Ljava/lang/String;":
            c = w.c[o]
            f = next(f for f in c.fields if (f.name, f.desc) == (name, desc))
            if "ConstantValue" in f.attrs:
                s = c.utf(c.cp[struct.unpack_from(">H", c.d, f.attrs["ConstantValue"][0])[0]][1])
                return self.e("%s=mrt_str(&M,%d);" % (self.push("A"), w.strs.setdefault(s, len(w.strs))))
        if static:
            if o: self.init(o); lv = mang("S", o, name, desc)
            else:
                n = mang("XS", own, name, desc); w.extfld[n] = (own, name, desc, True)
                lv = "(*%s())" % n
        else:
            ob = self.pop("A")
            self.null(ob)
            if o: lv = "((struct %s*)%s)->%s" % (mang("T", o), ob, mang("f", name, desc))
            else:
                n = mang("XF", own, name, desc); w.extfld[n] = (own, name, desc, False)
                lv = "(*%s(%s))" % (n, ob)
        if put and k == "A": return self.e("MRT_SETREF(%s,%s);" % (lv, val))
        self.e("%s=%s;" % ((lv, val) if put else (self.push(k), lv)))

    def indy(self, i):
        w, cf = self.w, self.cf
        _, b, nt = cf.cp[i]
        name, desc = cf.nat(nt)
        mh, args = cf.bootstrap[b]
        own, bn, _ = cf.ref(cf.cp[mh][2])
        if own == "java/lang/invoke/StringConcatFactory":
            a, _ = parse_desc(desc)
            v = [self.pop(kind(x)) for x in reversed(a)][::-1]
            rec = cf.utf(cf.cp[args[0]][1]) if bn == "makeConcatWithConstants" else "\1" * len(a)
            if "\2" in rec: raise Unsupported("indy: concat com constante")
            t = "".join(x[0] if x[0] not in "L[" else "L" for x in a)
            u = ",".join("(MVal){.%s=%s}" % (kind(x), y) for x, y in zip(a, v)) or "{0}"
            self.e("%s=mrt_concat(%s,%d,\"%s\",(MVal[]){%s});" % (self.push("A"), cstr(rec), len(rec.encode()), t, u))
            return self.after()
        if own != "java/lang/invoke/LambdaMetafactory": raise Unsupported("indy: " + own + "." + bn)
        cap, itf = parse_desc(desc)
        sam = cf.utf(cf.cp[args[0]][1])
        inst = cf.utf(cf.cp[args[2]][1])
        hk, hr = cf.cp[args[1]][1:]
        ref = cf.ref(hr)
        a = [self.pop(kind(x)) for x in reversed(cap)][::-1]
        nm = w.add_lambda(itf[1:-1], name, sam, inst, hk, ref, cap)
        self.e("%s=%s(%s);" % (self.push("A"), nm, ",".join(a)))
        self.after()

    def op(self, o):
        e, push, pop, loc = self.e, self.push, self.pop, self.loc
        cf, w = self.cf, self.w
        if o == 0: return
        if o == 1: return e("%s=0;" % push("A"))
        if o <= 8: return e("%s=%d;" % (push("I"), o - 3))
        if o <= 10: return e("%s=%d;" % (push("J"), o - 9))
        if o <= 13: return e("%s=%d;" % (push("F"), o - 11))
        if o <= 15: return e("%s=%d;" % (push("D"), o - 14))
        if o == 16: v = self.s1(); return e("%s=%d;" % (push("I"), v))
        if o == 17: v = self.s2(); return e("%s=%d;" % (push("I"), v))
        if o <= 20:
            i = self.u1() if o == 18 else self.u2()
            c = cf.cp[i]
            if c[0] == "I": return e("%s=(int32_t)0x%xu;" % (push("I"), c[1] & 0xFFFFFFFF))
            if c[0] == "J": return e("%s=(int64_t)0x%xull;" % (push("J"), c[1] & (1 << 64) - 1))
            if c[0] == "F": return e("%s=mrt_f(0x%xu);" % (push("F"), c[1]))
            if c[0] == "D": return e("%s=mrt_d(0x%xull);" % (push("D"), c[1]))
            if c[0] == "str":
                s = cf.utf(c[1]); n = w.strs.setdefault(s, len(w.strs))
                return e("%s=mrt_str(&M,%d);" % (push("A"), n))
            if c[0] == "cls": return e("%s=mrt_class(&%s);" % (push("A"), w.K(cf.utf(c[1]))))
            raise Unsupported("ldc " + c[0])
        if o <= 25: n = self.u1(); k = "IJFDA"[o - 21]; return e("%s=%s;" % (push(k), loc(k, n)))
        if o <= 45: k = "IJFDA"[(o - 26) // 4]; return e("%s=%s;" % (push(k), loc(k, (o - 26) % 4)))
        if o <= 53 or 79 <= o <= 86:
            put = o >= 79
            t = ("IJFDABCS"[o - 79] if put else "IJFDABCS"[o - 46])
            val = pop() if put else None
            i, a = pop("I"), pop("A")
            self.null(a)
            e("if((uint32_t)%s>=(uint32_t)MLEN(%s)){mrt_aioobe(%s);%s}" % (i, a, i, self.exc()))
            lv = "MARR(%s,%s)[%s]" % (a, ELEM.get(t, "Obj*"), i)
            if put and t == "A": return e("MRT_SETREF(%s,%s);" % (lv, val))
            return e("%s=%s;" % ((lv, val) if put else (push(t if t in "IJFDA" else "I"), lv)))
        if o <= 58: n = self.u1(); k = "IJFDA"[o - 54]; return e("%s=%s;" % (loc(k, n), pop(k)))
        if o <= 78: k = "IJFDA"[(o - 59) // 4]; return e("%s=%s;" % (loc(k, (o - 59) % 4), pop(k)))
        if o == 87: pop(); return
        if o == 88:
            if self.st[-1] not in "JD": pop()
            pop(); return
        if 89 <= o <= 94: return self.dup(o)
        if o == 95: return self.perm(2, [1, 0])
        if 96 <= o <= 115:
            f, k = (o - 96) // 4, "IJFD"[(o - 96) % 4]
            if k in "IJ":
                U, S = ("uint32_t", "int32_t") if k == "I" else ("uint64_t", "int64_t")
                if f >= 3:
                    b, a = pop(), pop()
                    e("if(!%s){mrt_div0();%s}" % (b, self.exc()))
                    return e("%s=mrt_%s%s(%s,%s);" % (push(k), "div" if f == 3 else "rem", k, a, b))
                return self.bin(k, "(%s)((%s)%%(a)s%s(%s)%%(b)s)" % (S, U, "+-*"[f], U))
            if f == 4: return self.bin(k, "fmod%s(%%(a)s,%%(b)s)" % ("f" if k == "F" else ""))
            return self.bin(k, "%%(a)s%s%%(b)s" % "+-*/"[f])
        if o <= 119:
            k = "IJFD"[o - 116]; a = pop()
            return e("%s=%s;" % (push(k), "(int32_t)(0u-(uint32_t)%s)" % a if k == "I" else "(int64_t)(0ull-(uint64_t)%s)" % a if k == "J" else "-" + a))
        if o <= 125:
            k = "IJ"[(o - 120) % 2]; f = (o - 120) // 2; U = "uint32_t" if k == "I" else "uint64_t"
            n = 31 if k == "I" else 63
            x = ["(%s)((%s)%%(a)s<<(%%(b)s&%d))" % (CT[k], U, n), "%%(a)s>>(%%(b)s&%d)" % n, "(%s)((%s)%%(a)s>>(%%(b)s&%d))" % (CT[k], U, n)][f]
            return self.bin(k, x)
        if o <= 131: return self.bin("IJ"[(o - 126) % 2], "%%(a)s%s%%(b)s" % "&|^"[(o - 126) // 2])
        if o == 132: n, c = self.u1(), self.s1(); x = loc("I", n); return e("%s=(int32_t)((uint32_t)%s+(uint32_t)%d);" % (x, x, c))
        if o <= 144:
            f, t = ["IJ", "IF", "ID", "JI", "JF", "JD", "FI", "FJ", "FD", "DI", "DJ", "DF"][o - 133]
            a = pop(f)
            return e("%s=%s;" % (push(t), "mrt_%s2%s(%s)" % (f, t, a) if f in "FD" and t in "IJ" else "(%s)%s" % (CT[t], a)))
        if o <= 147: a = pop(); return e("%s=(%s)%s;" % (push("I"), ["int8_t", "uint16_t", "int16_t"][o - 145], a))
        if o == 148: return self.bin("I", "(%(a)s>%(b)s)-(%(a)s<%(b)s)")
        if o <= 152: g = (o - 149) % 2; return self.bin("I", "%(a)s>%(b)s?1:%(a)s==%(b)s?0:%(a)s<%(b)s?-1:" + ("1" if g else "-1"))
        if o <= 158: d = self.s2(); return self.branch("%s%s0" % (pop("I"), ["==", "!=", "<", ">=", ">", "<="][o - 153]), self.pc + d)
        if o <= 166:
            d = self.s2(); b, a = pop(), pop()
            return self.branch("%s%s%s" % (a, ["==", "!=", "<", ">=", ">", "<=", "==", "!="][o - 159], b), self.pc + d)
        if o == 167: d = self.s2(); self.end = True; return self.branch("", self.pc + d)
        if o in (170, 171):
            self.i += -self.i % 4
            df = self.pc + self.s4()
            if o == 170: lo, hi = self.s4(), self.s4(); cs = [(x, self.pc + self.s4()) for x in range(lo, hi + 1)]
            else: cs = [(self.s4(), self.pc + self.s4()) for _ in range(self.s4())]
            x = pop("I")
            for _, t in cs + [(0, df)]: self.flow(t, self.st)
            e("switch(%s){%sdefault:goto L%d;}" % (x, "".join("case (int32_t)0x%xu:goto L%d;" % (v & 0xFFFFFFFF, t) for v, t in cs if t != df), df))
            self.end = True
            return
        if 172 <= o <= 177:
            self.end = True
            if o == 177: return e("return;")
            return e("return %s;" % pop(self.ret) if self.ret in "JFDA" else "return (%s)%s;" % (ELEM[parse_desc(self.m.desc)[1]], pop("I")))
        if o <= 181 and o >= 178: return self.field(o, cf.ref(self.u2()))
        if 182 <= o <= 185:
            i = self.u2()
            if o == 185: self.u2()
            return self.invoke(o, cf.ref(i))
        if o == 186: i = self.u2(); self.u2(); return self.indy(i)
        if o == 187:
            n = cf.cls(self.u2()); self.init(n)
            e("%s=mrt_new(&%s);" % (push("A"), w.K(n)))
            return self.after()
        if o in (188, 189):
            t = "ZCFDBSIJ"[self.u1() - 4] if o == 188 else "A"
            if t == "A": w.K(cf.cls(self.u2()))
            n = pop("I")
            e("%s=mrt_newarr(&mrt_K_arr%s,%s,%d);" % (push("A"), t, n, dict(Z=1, B=1, C=2, S=2, I=4, F=4, J=8, D=8).get(t, 0)))
            return self.after()
        if o == 190: a = pop("A"); self.null(a); return e("%s=MLEN(%s);" % (push("I"), a))
        if o == 191:
            a = pop("A"); self.null(a); self.end = True
            return e("mrt_exc=%s;%s" % (a, self.exc()))
        if o in (192, 193):
            k = w.K(cf.cls(self.u2())); a = pop("A")
            if o == 193: return e("%s=mrt_is(%s,&%s);" % (push("I"), a, k))
            e("if(%s&&!mrt_is(%s,&%s)){mrt_cce();%s}" % (a, a, k, self.exc()))
            push("A"); return
        if o in (194, 195): a = pop("A"); self.null(a); return e("mrt_mon(%s,%d);" % (a, o == 194))
        if o == 196:
            o = self.u1(); n = self.u2()
            if o == 132: c = self.s2(); x = loc("I", n); return e("%s=(int32_t)((uint32_t)%s+(uint32_t)%d);" % (x, x, c))
            if 21 <= o <= 25: k = "IJFDA"[o - 21]; return e("%s=%s;" % (push(k), loc(k, n)))
            if 54 <= o <= 58: k = "IJFDA"[o - 54]; return e("%s=%s;" % (loc(k, n), pop(k)))
            raise Unsupported("wide ret")
        if o == 197:
            t = cf.cls(self.u2()); n = self.u1()
            d = [pop("I") for _ in range(n)][::-1]
            t = t.lstrip("[") if len(t) - len(t.lstrip("[")) == n else "A"
            e("%s=mrt_multi(%d,(int32_t[]){%s},'%s');" % (push("A"), n, ",".join(d), t[0] if t[0] != "L" else "A"))
            return self.after()
        if o in (198, 199): d = self.s2(); return self.branch("%s%s0" % (pop("A"), "==" if o == 198 else "!="), self.pc + d)
        if o == 200: d = self.s4(); self.end = True; return self.branch("", self.pc + d)
        raise Unsupported("opcode %d" % o)

    def perm(self, n, out):
        """Reordena os n itens do topo; out são índices a partir do fundo do grupo."""
        ks = self.st[-n:]
        base = len(self.st) - n
        src = [self.v(k, base + i) for i, k in enumerate(ks)]
        for i, k in enumerate(ks): self.vars["t%d" % i + k] = CT[k]
        self.e("".join("t%d%s=%s;" % (i, k, s) for i, (k, s) in enumerate(zip(ks, src))))
        del self.st[-n:]
        self.e("".join("%s=t%d%s;" % (self.push(ks[i]), i, ks[i]) for i in out))

    def dup(self, o):
        wide = lambda i: self.st[-i] in "JD"
        if o == 89: return self.perm(1, [0, 0])
        if o == 90: return self.perm(2, [1, 0, 1])
        if o == 91: return self.perm(2, [1, 0, 1]) if wide(2) else self.perm(3, [2, 0, 1, 2])
        if o == 92: return self.perm(1, [0, 0]) if wide(1) else self.perm(2, [0, 1, 0, 1])
        if o == 93: return self.perm(2, [1, 0, 1]) if wide(1) else self.perm(3, [1, 2, 0, 1, 2])
        if wide(1): return self.perm(2, [1, 0, 1]) if wide(2) else self.perm(3, [2, 0, 1, 2])
        return self.perm(3, [1, 2, 0, 1, 2]) if wide(3) else self.perm(4, [2, 3, 0, 1, 2, 3])


def add_lambda(w, itf, name, sam, inst, hk, ref, cap):
    """Lambda -> classe sintética com as capturas e um adaptador para o método-alvo."""
    n = len(w.lambdas)
    own, mn, md = ref
    ck = [kind(x) for x in cap]
    sk, sr = w.sig_c(sam, True)
    ia, ir = parse_desc(inst)
    static, ctor = hk == 6, hk == 8
    ma, mr = parse_desc(md)
    want = ([] if static or ctor else ["L" + own + ";"]) + ma
    have = list(cap) + ia
    if len(want) != len(have): raise Unsupported("lambda: aridade")
    vals = ["c->c%d" % i for i in range(len(cap))]
    for i, k in enumerate(sk): vals.append("p%d" % (i + 1))
    args = []
    for x, h, v, sk1 in zip(want, have, vals, ck + sk):
        if kind(x) == sk1: args.append(v)
        elif kind(x) != "A" and sk1 == "A": args.append("mrt_unbox%s(%s)" % (x, v))
        elif sk1 != "A" and kind(x) == "A": args.append("mrt_box%s(%s)" % (h, v))
        else: args.append("(%s)%s" % (CT[kind(x)], v))
    sig = (mn, md)
    d = w.find(own, sig)
    fp = w.fptr(md, static)
    if d is None: fn = w.extern(w.ext_super(own) if own in w.c else own, mn, md, static)
    elif static or ctor or hk == 7 or w.decl[d][sig].private or not w.decl[d][sig].abstract and len({w.find(x, sig) for x in w.below(own)}) == 1:
        if w.decl[d][sig].abstract: raise Unsupported("lambda: alvo abstrato")
        fn = mang(d, mn, md)
    else: fn = "((%s)mrt_find((%s)->cls,%du))" % (fp, args[0], w.sel(sig))
    rk = kind(mr)
    b = ["Obj*p0=self;struct Lam%d*c=(void*)self;(void)c;(void)p0;" % n]
    if ctor: b.append("Obj*r=mrt_new(&%s);if(mrt_exc)return 0;%s(%s);return r;" % (w.K(own), fn, ",".join(["r"] + args)))
    else:
        call = "%s(%s)" % (fn, ",".join(args))
        if sr == "V": b.append(call + ";")
        elif sr == rk: b.append("return %s;" % call)
        elif sr == "A": b.append("return mrt_box%s(%s);" % (mr, call))
        elif rk == "A": b.append("return mrt_unbox%s(%s);" % (parse_desc(sam)[1], call))
        else: b.append("return (%s)%s;" % (CT[sr], call))
    pr = ", ".join(["Obj*self"] + ["%s p%d" % (CT[k], i + 1) for i, k in enumerate(sk)])
    w.lambdas.append((n, itf, (name, sam), w.sel((name, sam)), ck, "static %s lam%d(%s){%s}\n" % (CT[sr], n, pr, "".join(b)), "%s(%s)" % (CT[sr], pr)))
    return "newlam%d" % n


World.add_lambda = add_lambda


def lambda_sigs(classes):
    """(interface, assinatura) de toda lambda: impede tratar a interface como tendo um só alvo."""
    r = set()
    for c in classes.values():
        for x in c.cp:
            if x and x[0] == "indy" and x[1] < len(c.bootstrap):
                mh, a = c.bootstrap[x[1]]
                if c.ref(c.cp[mh][2])[0] == "java/lang/invoke/LambdaMetafactory":
                    n, d = c.nat(x[2])
                    r.add((parse_desc(d)[1][1:-1], (n, c.utf(c.cp[a[0]][1]))))
    return r


def translate(classes, modulo="mod"):
    w = World(classes)
    w.lambda_sigs = lambda_sigs(classes)
    fns, protos = [], []
    order = []

    def add(n):
        if n in classes and n not in order:
            add(classes[n].super); order.append(n)
    for n in sorted(classes): add(n)
    for n in order:
        c = classes[n]
        for m in c.methods:
            if m.abstract: continue
            nm = mang(n, m.name, m.desc)
            protos.append(w.proto(nm, m.desc, m.static) + ";")
            if m.native: w.ext[nm] = (n, m.name, m.desc, m.static); continue
            w.stats["métodos"] += 1
            try: fns.append(Gen(w, c, m).run())
            except Unsupported as x:
                w.bad.append((n, m.name, m.desc, str(x)))
                r = kind(parse_desc(m.desc)[1])
                fns.append("%s{mrt_unsup(%s);%s}\n" % (w.proto(nm, m.desc, m.static), cstr(n + "." + m.name), "" if r == "V" else "return 0;"))
    o = ['#include "mrt.h"\nstatic const UmrModulo M;\n']
    roots = []
    for n in order:
        c = classes[n]
        fl = "".join("%s %s;" % (ELEM.get(f.desc, "Obj*"), mang("f", f.name, f.desc)) for f in c.fields if not f.static)
        if c.super in classes: o.append("struct %s{struct %s base;%s};" % (mang("T", n), mang("T", c.super), fl))
        else: o.append("struct %s{MRT_BASE base;%s};" % (mang("T", n), fl))
        for f in c.fields:
            if f.static and kind(f.desc) == "A": roots.append("&" + mang("S", n, f.name, f.desc))
            if f.static: o.append("static %s %s%s;" % (ELEM.get(f.desc, "Obj*"), mang("S", n, f.name, f.desc), const(c, f)))
    for n in order: o.append("extern Cls %s;" % w.K(n))
    o += protos
    for n, (a, b, d, s) in sorted(w.ext.items()): o.append(w.proto(n, d, s) + "; /* %s.%s */" % (a, b))
    for n, (a, b, d, s) in sorted(w.extfld.items()): o.append("%s*%s(%s);" % (ELEM.get(d, "Obj*"), n, "void" if s else "Obj*"))
    # classes sintéticas das lambdas
    lam = []
    for n, itf, sig, sel, ck, body, pr in w.lambdas:
        K = w.K(itf)
        o.append("struct Lam%d{Obj h;%s};" % (n, "".join("%s c%d;" % (CT[k], i) for i, k in enumerate(ck))))
        o.append("static Obj*newlam%d(%s);" % (n, ",".join("%s a%d" % (CT[k], i) for i, k in enumerate(ck)) or "void"))
        rf = ",".join("offsetof(struct Lam%d,c%d)" % (n, i) for i, k in enumerate(ck) if k == "A")
        if rf: body += "static const uint32_t Lr%d[]={%s};" % (n, rf)
        lam.append(body + "static const ItEnt Li%d[]={{%du,(void*)lam%d}};static Cls*const Ls%d[]={&%s};static Cls Lk%d={.name=\"lambda\",.super=&mrt_K_obj,.ifaces=Ls%d,.nif=1,.it=Li%d,.nit=1,.size=sizeof(struct Lam%d),.st=1%s};\n" % (n, sel, n, n, K, n, n, n, n, ",.nrefs=%d,.refs=Lr%d" % (ck.count("A"), n) if rf else "")
                   + "static Obj*newlam%d(%s){struct Lam%d*o=(void*)mrt_new(&Lk%d);if(!o)return 0;%sreturn(Obj*)o;}\n" % (n, ",".join("%s a%d" % (CT[k], i) for i, k in enumerate(ck)) or "void", n, n, "".join("o->c%d=a%d;" % (i, i) for i in range(len(ck)))))
    tab = []
    for n in order:
        c = classes[n]
        ab = lambda s, d: "0" if classes[d].methods and w.decl[d][s].abstract else "(void*)" + mang(d, *s)
        vt = w.vtable(n)
        names = "V_%s" % mang("K", n)
        i = [(w.sels[s], w.find(n, s), s) for s in w.sels if w.find(n, s)]
        i = [x for x in i if not w.decl[x[1]][x[2]].access & 0x408]
        if vt: tab.append("static void*const %s[]={%s};" % (names, ",".join(ab(s, d) for s, d in vt)))
        if i: tab.append("static const ItEnt I_%s[]={%s};" % (mang("K", n), ",".join("{%du,%s}" % (a, ab(s, d)) for a, d, s in sorted(i))))
        fs = c.interfaces
        if fs: tab.append("static Cls*const F_%s[]={%s};" % (mang("K", n), ",".join("&" + w.K(x) for x in fs)))
        ci = ("<clinit>", "()V") in w.decl[n]
        rf = ["offsetof(struct %s,%s)" % (mang("T", n), mang("f", f.name, f.desc)) for f in c.fields if not f.static and kind(f.desc) == "A"]
        if rf: tab.append("static const uint32_t R_%s[]={%s};" % (mang("K", n), ",".join(rf)))
        tab.append("Cls %s={.name=%s,.super=%s,.ifaces=%s,.nif=%d,.vt=%s,.it=%s,.nit=%d,.size=sizeof(struct %s),.clinit=%s,.st=0%s};" % (
            w.K(n), cstr(n), "&" + w.K(c.super) if c.super else "0", "F_" + mang("K", n) if fs else "0", len(fs), names if vt else "0",
            "I_" + mang("K", n) if i else "0", len(i), mang("T", n), mang(n, "<clinit>", "()V") if ci else "0",
            ",.nrefs=%d,.refs=R_%s" % (len(rf), mang("K", n)) if rf else ""))
    for n in sorted(w.extcls): o.append("extern Cls %s; /* %s */" % (mang("K", n), n))
    st = "static const MStr M_t[]={%s};\n" % (",".join("{%s,%d}" % (cstr(s), len(s.encode("utf-8", "surrogatepass"))) for s in w.strs) or "{0,0}")
    return w, "\n".join(o) + "\n" + "\n".join(fns) + "".join(lam) + "\n".join(tab) + "\n" + st + (
        "static Obj*M_to[%d];static Obj**const M_r[]={%s};\nstatic const UmrModulo M={UMR_ABI,%s,M_t,M_to,%d,M_r,%d};\nextern const UmrModulo*const umr_modulo_%s;const UmrModulo*const umr_modulo_%s=&M;\n"
        % (max(1, len(w.strs)), ",".join(roots) or "0", cstr(modulo), len(w.strs), len(roots), modulo, modulo))


def const(c, f):
    if "ConstantValue" not in f.attrs: return ""
    i = struct.unpack_from(">H", c.d, f.attrs["ConstantValue"][0])[0]
    t, v = c.cp[i][:2]
    if t == "I": return "=(int32_t)0x%xu" % (v & 0xFFFFFFFF)
    if t == "J": return "=(int64_t)0x%xull" % (v & (1 << 64) - 1)
    if t in "FD":
        x = struct.unpack(">f" if t == "F" else ">d", struct.pack(">I" if t == "F" else ">Q", v))[0]
        return "=%s" % (x.hex() if x == x and abs(x) != float("inf") else "0./0." if x != x else "%s1./0." % ("-" if x < 0 else ""))
    return ""  # String: a leitura vira mrt_str em Gen.field


def load(paths):
    r = {}
    for p in paths:
        if os.path.isdir(p): it = [open(os.path.join(a, f), "rb").read() for a, _, fs in os.walk(p) for f in fs if f.endswith(".class")]
        elif p.endswith(".class"): it = [open(p, "rb").read()]
        else:
            z = zipfile.ZipFile(p)
            it = [z.read(n) for n in z.namelist() if n.endswith(".class") and not n.startswith("META-INF/versions/") and not n.endswith("module-info.class")]
        for b in it: c = ClassFile(b); r[c.name] = c
    return r


def main():
    a = argparse.ArgumentParser(prog="jaot", description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    a.add_argument("saida"); a.add_argument("entrada", nargs="+")
    a.add_argument("--modulo", default="mod", help="nome do módulo; o C gerado exporta umr_modulo_<nome>")
    a.add_argument("--report", help="grava o relatório de compatibilidade em JSON")
    a.add_argument("--host", help="C com @dono.nome(desc)ret@ no lugar dos protótipos das funções externas")
    a.add_argument("--host-saida", help="onde gravar o C do host já com os nomes gerados")
    a = a.parse_args()
    cl = load(a.entrada)
    w, src = translate(cl, a.modulo)
    open(a.saida, "w").write(src)
    if a.host:
        by = {(o, n + d): (k, d, s) for k, (o, n, d, s) in w.ext.items()}
        by.update({(c.name, m.name + m.desc): (mang(c.name, m.name, m.desc), m.desc, m.static) for c in cl.values() for m in c.methods})

        def rep(m):
            x = by.get((m[1], m[2]))
            if not x: raise SystemExit("host: método inexistente " + m[0])
            return w.proto(*x)
        # função que o mod não chama: o corpo sai junto com o cabeçalho
        src = open(a.host).read()
        src = "\n".join(l for l in src.split("\n") if not (m := re.match(HOST, l)) or (m[1], m[2]) in by)
        dados = set(re.findall(r"@K ([\w/$]+)@", src))
        src = re.sub(r"@K ([\w/$]+)@", lambda m: "Cls " + mang("K", m[1]), re.sub(HOST, rep, src))
        src = re.sub(r"@ref ([\w/$]+)@", lambda m: w.K(m[1]), src)
        src = re.sub(r"@call ([\w/$]+)\.([\w<>$]+)(\(\S+?)@", lambda m: mang(m[1], m[2], m[3]), src)
        for n in sorted(w.extcls - dados):
            src += "\nCls %s={.name=%s,.super=%s,.size=sizeof(Obj),.st=1};" % (mang("K", n), cstr(n), "0" if n == "java/lang/Object" else "&mrt_K_obj")
        open(a.host_saida, "w").write(src + "\n")
    top = collections.Counter(x[0].split("/")[0] + "/" + "/".join(x[0].split("/")[1:3]) for x in w.ext.values())
    rep = dict(classes=len(cl), versoes_java=sorted({c.major - 44 for c in cl.values()}), stats=dict(w.stats), lambdas=len(w.lambdas),
               metodos_externos=len(w.ext), campos_externos=len(w.extfld), classes_externas=len(w.extcls), pacotes_externos=top.most_common(25),
               nao_suportado=collections.Counter(b[3] for b in w.bad).most_common(), metodos_nao_suportados=["%s.%s%s" % b[:3] for b in w.bad])
    if a.report: json.dump(rep, open(a.report, "w"), indent=1, ensure_ascii=False)
    print("%d classes, %d métodos, %d sem suporte, %d funções externas" % (len(cl), w.stats["métodos"], len(w.bad), len(w.ext)))
    return 2 if w.bad else 0


if __name__ == "__main__": sys.exit(main())

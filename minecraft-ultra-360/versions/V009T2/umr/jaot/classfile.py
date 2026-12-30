"""Leitor de .class (Java 1.1 a 25). Só lê bytes; nunca executa o bytecode."""
import struct


class ClassFile:
    def __init__(self, data):
        self.d, self.p = data, 0
        if self.u4() != 0xCAFEBABE:
            raise ValueError("não é um .class")
        self.minor, self.major = self.u2(), self.u2()
        self._pool()
        self.access = self.u2()
        self.name = self.cls(self.u2())
        s = self.u2()
        self.super = self.cls(s) if s else None
        self.interfaces = [self.cls(self.u2()) for _ in range(self.u2())]
        self.fields = [self._member() for _ in range(self.u2())]
        self.methods = [self._member() for _ in range(self.u2())]
        self.attrs = self._attrs()
        self.bootstrap = self._bootstrap()

    def _get(self, f, n):
        v = struct.unpack_from(f, self.d, self.p)[0]
        self.p += n
        return v

    def u1(self): return self._get(">B", 1)
    def u2(self): return self._get(">H", 2)
    def u4(self): return self._get(">I", 4)

    def _pool(self):
        n = self.u2()
        self.cp = cp = [None] * n
        i = 1
        while i < n:
            t = self.u1()
            if t == 1:
                k = self.u2()
                cp[i] = ("utf", _mutf8(self.d[self.p:self.p + k]))
                self.p += k
            elif t == 3: cp[i] = ("I", self._get(">i", 4))
            elif t == 4: cp[i] = ("F", self._get(">I", 4))  # bits, para não perder NaN
            elif t == 5: cp[i] = ("J", self._get(">q", 8)); i += 1
            elif t == 6: cp[i] = ("D", self._get(">Q", 8)); i += 1
            elif t in (7, 8, 16, 19, 20):
                cp[i] = ({7: "cls", 8: "str", 16: "mtype", 19: "mod", 20: "pkg"}[t], self.u2())
            elif t in (9, 10, 11, 12, 17, 18):
                cp[i] = ({9: "field", 10: "method", 11: "imethod", 12: "nat", 17: "condy", 18: "indy"}[t], self.u2(), self.u2())
            elif t == 15: cp[i] = ("mh", self.u1(), self.u2())
            else: raise ValueError("constante %d" % t)
            i += 1

    def utf(self, i): return self.cp[i][1]
    def cls(self, i): return self.utf(self.cp[i][1])
    def nat(self, i): return self.utf(self.cp[i][1]), self.utf(self.cp[i][2])

    def ref(self, i):
        """(dono, nome, descritor) de um campo ou método."""
        _, c, n = self.cp[i]
        return (self.cls(c),) + self.nat(n)

    def _attrs(self):
        r = {}
        for _ in range(self.u2()):
            n, k = self.utf(self.u2()), self.u4()
            r[n] = (self.p, k)
            self.p += k
        return r

    def _member(self):
        a, n, d = self.u2(), self.utf(self.u2()), self.utf(self.u2())
        return Member(self, a, n, d, self._attrs())

    def _bootstrap(self):
        if "BootstrapMethods" not in self.attrs: return []
        keep, self.p = self.p, self.attrs["BootstrapMethods"][0]
        r = [(self.u2(), [self.u2() for _ in range(self.u2())]) for _ in range(self.u2())]
        self.p = keep
        return r


class Member:
    def __init__(self, cf, access, name, desc, attrs):
        self.cf, self.access, self.name, self.desc, self.attrs = cf, access, name, desc, attrs
        self.code = None
        if "Code" in attrs:
            keep, cf.p = cf.p, attrs["Code"][0]
            self.max_stack, self.max_locals = cf.u2(), cf.u2()
            n = cf.u4()
            self.code = cf.d[cf.p:cf.p + n]
            cf.p += n
            self.handlers = [(cf.u2(), cf.u2(), cf.u2(), cf.u2()) for _ in range(cf.u2())]
            cf.p = keep

    @property
    def static(self): return bool(self.access & 8)

    @property
    def abstract(self): return bool(self.access & 0x400)

    @property
    def native(self): return bool(self.access & 0x100)

    @property
    def private(self): return bool(self.access & 2)


def _mutf8(b):
    out, i = [], 0
    while i < len(b):
        c = b[i]
        if c < 0x80: out.append(c); i += 1
        elif c < 0xE0: out.append((c & 31) << 6 | b[i + 1] & 63); i += 2
        else: out.append((c & 15) << 12 | (b[i + 1] & 63) << 6 | b[i + 2] & 63); i += 3
    return "".join(map(chr, out))


def kind(t):
    """Tipo do descritor -> I J F D A V."""
    return "I" if t[0] in "ZBCSI" else "A" if t[0] in "L[" else t[0]


def parse_desc(d):
    args, i = [], 1
    while d[i] != ")":
        j = i
        while d[j] == "[": j += 1
        j = d.index(";", j) + 1 if d[j] == "L" else j + 1
        args.append(d[i:j])
        i = j
    return args, d[i + 1:]

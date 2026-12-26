"""Emulador da imagem do jogo: interpretador ppc.c + heap e funcoes do sistema trocadas por Python."""
import bisect, ctypes, struct
BASE = 0x82000000; STACK = 0x70000000; HEAP = 0x20000000; HEAPN = 0x10000000; STOP = 0x71000000
class Fault(Exception): pass
class Cpu(ctypes.Structure):
    _fields_ = [('r', ctypes.c_uint64 * 32), ('f', ctypes.c_double * 32), ('pc', ctypes.c_uint32), ('lr', ctypes.c_uint32), ('ctr', ctypes.c_uint32), ('cr', ctypes.c_uint32), ('ca', ctypes.c_uint32), ('so', ctypes.c_uint32), ('ov', ctypes.c_uint32), ('steps', ctypes.c_uint64), ('fault', ctypes.c_uint32), ('resv', ctypes.c_uint32), ('hist', ctypes.c_uint32 * 64), ('hp', ctypes.c_uint32)]
class Emu:
    def __init__(s, so, pe, procs):
        s.L = ctypes.CDLL(so); s.L.ppc_run.argtypes = [ctypes.c_void_p, ctypes.c_uint64, ctypes.c_int]; s.L.ppc_write.argtypes = [ctypes.c_uint32, ctypes.c_void_p, ctypes.c_uint32]; s.L.ppc_read.argtypes = s.L.ppc_write.argtypes; s.L.ppc_map.argtypes = [ctypes.c_uint32] * 2; s.L.ppc_mark.argtypes = [ctypes.c_uint32, ctypes.c_int]; s.L.ppc_badaddr.restype = ctypes.c_uint32
        s.L.ppc_reset(); s.c = Cpu(); s.names = []; img = open(pe, 'rb').read() if isinstance(pe, str) else bytes(pe)
        for l in open(procs):
            p = l.rstrip().split(None, 2)
            try: s.names.append((int(p[0], 16), int(p[1]), p[2].split(' [')[0]))
            except (ValueError, IndexError): pass
        s.names.sort(); s.addr = [n[0] for n in s.names]; s.stubs = {}; s.heap = HEAP; s.calls = {}; s.sizes = {}
        s.L.ppc_map(BASE, len(img)); s.wr(BASE, img); s.L.ppc_map(STACK, 0x200000); s.L.ppc_map(HEAP, HEAPN); s.L.ppc_map(STOP, 64); s.L.ppc_mark(STOP, 1); s.wr(STACK, b'\0' * 0x4000); s.w32(STACK + 0x1100, STACK + 0x2000); s.w32(STACK + 0x1000, STACK + 0x3000); s.depth = 0; s.limit = 2000000000
    def name(s, a):
        i = bisect.bisect_right(s.addr, a) - 1; return '%08x %s+%x' % (a, s.names[i][2][:70], a - s.names[i][0]) if i >= 0 and a < s.names[i][0] + max(s.names[i][1], 4) else '%08x' % a
    def r(s, i): return s.c.r[i] & 0xffffffff
    def f(s, i): return s.c.f[i]
    def rd(s, a, n):
        b = ctypes.create_string_buffer(n)
        if s.L.ppc_read(a, b, n): raise Fault('leitura invalida %x' % a)
        return b.raw
    def wr(s, a, b):
        b = bytes(b)
        if s.L.ppc_write(a, b, len(b)): raise Fault('escrita invalida %x' % a)
    def u32(s, a): return struct.unpack('>I', s.rd(a, 4))[0]
    def i32(s, a): return struct.unpack('>i', s.rd(a, 4))[0]
    def f32(s, a): return struct.unpack('>f', s.rd(a, 4))[0]
    def w32(s, a, v): s.wr(a, struct.pack('>I', v & 0xffffffff))
    def cstr(s, a):
        o = b''
        while (c := s.rd(a, 1)) != b'\0': o += c; a += 1
        return o.decode('latin1')
    def string(s, a, wide=False): n, cap = s.u32(a + 16), s.u32(a + 20); return s.rd(a if cap < (8 if wide else 16) else s.u32(a), n * (1 + wide)).decode('utf-16-be' if wide else 'latin1') if n else ''
    def alloc(s, n):
        a = s.heap; s.heap = (a + n + 31) & ~15; s.sizes[a] = n; s.wr(a, b'\xcd' * n)
        if s.heap > HEAP + HEAPN: raise Fault('heap esgotado')
        return a
    def stub(s, a, fn): s.stubs[a] = (fn, True); s.L.ppc_mark(a, 1)
    def watch(s, a, fn): s.stubs[a] = (fn, False); s.L.ppc_mark(a, 1)
    def back(s): return ' <- '.join(s.name(s.c.hist[(s.c.hp - 1 - i) & 63]) for i in range(min(10, s.c.hp)))
    def call(s, a, *args, fargs=(), pad=0xAAAAAAAA00000000):
        c = s.c; saved = bytes(c) if s.depth else None; sp = (s.r(1) - 0x800) & ~15 if s.depth else STACK + 0x1f0000; s.depth += 1
        try:
            for i in range(32):
                if i not in (1, 2, 13): c.r[i] = 0xDEAD000000000000 + i
                c.f[i] = 1000. + i
            c.r[1] = sp; c.r[13] = STACK + 0x1000; c.lr = STOP; c.pc = a; c.cr = 0; stops = 0
            for i, v in enumerate(args): c.r[3 + i] = v & 0xffffffff
            for i, v in enumerate(fargs): c.f[1 + i] = v
            skip = 0
            while True:
                k = s.L.ppc_run(ctypes.byref(c), s.limit, skip); skip = 0
                if k == 1:
                    if c.pc == STOP: break
                    fn, rep = s.stubs[c.pc]; at = c.pc; s.calls[at] = s.calls.get(at, 0) + 1; v = fn(s)
                    if rep:
                        c.pc = c.lr
                        if v is not None: c.r[3] = v & 0xffffffff
                    else: skip = 1
                    continue
                raise Fault({0: 'limite de passos', 2: 'acesso invalido %08x' % s.L.ppc_badaddr(), 3: 'instrucao desconhecida', 4: 'trap'}[k] + ' em %s: %08x\n   %s' % (s.name(c.pc), s.u32(c.pc) if c.pc >= BASE else 0, s.back()))
            if s.r(1) != sp: raise Fault('pilha desbalanceada')
            for i in range(14, 32):
                if c.r[i] != 0xDEAD000000000000 + i: raise Fault('r%d nao preservado (%x)' % (i, c.r[i]))
                if c.f[i] != 1000. + i: raise Fault('f%d nao preservado' % i)
            rv = s.r(3), c.f[1]; s.fret = rv[1]; return rv[0]
        finally:
            s.depth -= 1
            if saved: ctypes.memmove(ctypes.byref(c), saved, len(saved))

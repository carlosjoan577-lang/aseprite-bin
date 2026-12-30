"""corrige_be.py arquivo-impl.h : corrige memory.fill e memory.copy do wasm2c 1.0.34 em big-endian.

Em big-endian o wasm2c guarda a memória espelhada (byte a em data[size-1-a]), mas essas duas funções
usam data+a como em little-endian. O trecho [a, a+n) fica, espelhado, em data+size-a-n.
"""
import sys
p = sys.argv[1]
t = open(p).read()
A = "#if WABT_BIG_ENDIAN\n#define MB(m, a, n) ((m)->data + (m)->size - (a) - (n))\n#else\n#define MB(m, a, n) ((m)->data + (a))\n#endif\n"
for de, para in (("memset(mem->data + d, val, n);", "memset(MB(mem, d, n), val, n);"),
                 ("memmove(dest->data + dest_addr, src->data + src_addr, n);", "memmove(MB(dest, dest_addr, n), MB(src, src_addr, n), n);")):
    if t.count(de) != 1: sys.exit("versão inesperada do wasm2c: revise a correção")
    t = t.replace(de, para)
i = t.index("static inline void memory_fill")
open(p, "w").write(t[:i] + A + t[i:])

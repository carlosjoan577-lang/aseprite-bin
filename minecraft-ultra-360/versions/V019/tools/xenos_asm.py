#!/usr/bin/env python3
"""Montador de shaders da GPU do Xbox 360 (Xenos), escrito para este projeto.

  xenos_asm.py entrada.xsh saida.h

Uma instrução por linha; '#' comenta. O formato binário segue a descrição pública em ucode.h do Xenia e o uso feito pela libxenon.
  vs NOME | ps NOME                    começa um programa
  vfetch rD.xyzw FORMATO off=N stride=N [int] [signed]    lê o vértice r0.x pela constante 95; no destino valem 0, 1 e _
  tfetch rD.xyzw rS.xy tN              textura 2D
  alloc pos | alloc interp N | alloc cor
  OP destino[.mascara][ sat], fontes   destino: rN, oPos, oN (interpolador) ou oC0; fontes: rN ou cN, com '-' e .swizzle
Saída: 0 certo, 1 erro.
"""
import re, sys
VEC = dict(add=(0, 2), mul=(1, 2), max=(2, 2), min=(3, 2), sge=(6, 2), frc=(8, 1), floor=(10, 1), mad=(11, 3), cndeq=(12, 3), cndge=(13, 3), dp4=(15, 2), dp3=(16, 2), kill_gt=(25, 2))
ESC = dict(exp=14, log=16, rcp=19, rsq=22, sqrt=40, sin=48, cos=49)
FMT = {"8_8_8_8": 6, "16_16": 25, "16_16_16_16": 26, "32_float": 36, "32_32_float": 37, "32_32_32_32_float": 38, "32_32_32_float": 57}
class Erro(Exception): pass

def fonte(t, esc=False):
    m = re.fullmatch(r"(-?)([rc])(\d+)(?:\.([xyzw]{1,4}))?", t)
    if not m: raise Erro("fonte: " + t)
    n, sw = int(m[3]), m[4] or "xyzw"
    if n > (63 if m[2] == "r" else 255): raise Erro("registrador: " + t)
    s = ["xyzw".index(c) for c in sw]; s += [s[-1]] * (4 - len(s))
    bits = sum(((s[c] - c) & 3) << 2 * c for c in range(4))
    if esc: bits = ((s[0] - 3) & 3) << 6 | s[0] # os dois operandos da unidade escalar leem o mesmo componente
    return m[1] == "-", m[2] == "r", n, bits

class Prog:
    def __init__(s, tipo, nome): s.tipo, s.nome, s.blocos, s.regs, s.interp = tipo, nome, [["exec", []]], 1, 0
    def usa(s, r): s.regs = max(s.regs, r + 1)
    def linha(s, l):
        op, _, r = l.partition(" "); r = r.strip()
        if op == "alloc":
            p = r.split(); t = {"pos": 1, "interp": 2, "cor": 2}[p[0]]; n = int(p[1]) if len(p) > 1 else 1
            if p[0] == "interp": s.interp = n
            s.blocos += [["alloc", t, n], ["exec", []]]; return
        s.blocos[-1][1].append((op.endswith("fetch"), s.busca(op, r.split()) if op.endswith("fetch") else s.alu(op, r)))
    def busca(s, op, p):
        m = re.fullmatch(r"r(\d+)\.([xyzw01_]{4})", p[0])
        if not m: raise Erro("destino: " + p[0])
        d, sw = int(m[1]), sum({"x": 0, "y": 1, "z": 2, "w": 3, "0": 4, "1": 5, "_": 7}[c] << 3 * i for i, c in enumerate(m[2])); s.usa(d)
        if op == "vfetch":
            o = dict(x.split("=") for x in p[2:] if "=" in x)
            return [0 << 0 | 0 << 5 | d << 12 | 1 << 19 | 31 << 20 | 2 << 25, sw | ("signed" in p) << 12 | ("int" in p or "float" in p[1]) << 13 | FMT[p[1]] << 16, int(o["stride"]) | int(o["off"]) << 8]
        m = re.fullmatch(r"r(\d+)\.([xyzw]{2})", p[1]); t = int(p[2][1:]); s.usa(int(m[1]))
        a, b = ("xyzw".index(c) for c in m[2])
        return [1 | int(m[1]) << 5 | d << 12 | 1 << 19 | t << 20 | (a | b << 2) << 26, sw | 3 << 12 | 3 << 14 | 3 << 16 | 7 << 18 | 3 << 24 | 3 << 26 | 1 << 28, 1 << 14]
    def alu(s, op, r):
        p = [x.strip() for x in r.split(",")]; sat = p[0].endswith(" sat"); d, _, m = p[0].replace(" sat", "").partition(".")
        masc = sum(1 << "xyzw".index(c) for c in m) if m else 15
        if op == "mov": op, p = "max", [p[0], p[1], p[1]]
        if op.startswith("kill"): p, masc, d = ["-"] + p, 0, "r0"
        e = re.fullmatch(r"r(\d+)|oPos|o(\d+)|oC0", d)
        if not e: raise Erro("destino: " + p[0])
        exp = d[0] == "o"; n = int(e[1]) if e[1] else 62 if d == "oPos" else int(e[2] or 0)
        if not exp: s.usa(n)
        if op in ESC:
            f = [(0, 1, 0, 0), (0, 1, 0, 0), fonte(p[1], True)]
            if exp or len(p) != 2: raise Erro("operação escalar só escreve em rN")
            w0 = n << 8 | masc << 20 | sat << 25 | ESC[op] << 26; vop = 2
        else:
            if op not in VEC or len(p) != VEC[op][1] + 1: raise Erro("operação ou número de fontes: " + op)
            f = [fonte(x) for x in p[1:]]; f += [(0, 1, 0, 0)] * (3 - len(f)); vop = VEC[op][0]
            w0 = n | exp << 15 | masc << 16 | sat << 24 | 50 << 26
        for x in f:
            if x[1]: s.usa(x[2])
        return [w0, f[2][3] | f[1][3] << 8 | f[0][3] << 16 | f[2][0] << 24 | f[1][0] << 25 | f[0][0] << 26, f[2][2] | f[1][2] << 8 | f[0][2] << 16 | vop << 24 | f[2][1] << 29 | f[1][1] << 30 | f[0][1] << 31]
    def monta(s):
        cf, ins = [], []
        for b in s.blocos:
            if b[0] == "alloc": cf.append((b[2] - 1, b[1] << 9 | 12 << 12)); continue
            for i in range(0, len(b[1]), 6): cf.append([len(ins) + i, b[1][i:i + 6]])
            ins += b[1]
        if len(cf) % 2: cf.append((0, 0))
        base, sai, antes, ult = len(cf) // 2, [], None, max(i for i, c in enumerate(cf) if isinstance(c, list))
        for i, c in enumerate(cf):
            if isinstance(c, tuple): continue
            seq = 0
            for k, (busca, _) in enumerate(c[1]): # espera a troca de busca para conta e vice-versa: simples e sempre seguro
                seq |= (busca | (antes is not None and antes != busca) << 1) << 2 * k; antes = busca
            cf[i] = (base + c[0] | len(c[1]) << 12 | seq << 16, 1 << 9 | (2 if i == ult else 1) << 12)
        for (a, b), (c, d) in zip(cf[::2], cf[1::2]): sai += [a, b | (c & 0xFFFF) << 16, c >> 16 | d << 16]
        for _, w in ins: sai += w
        return sai

def main():
    if len(sys.argv) != 3: raise SystemExit(__doc__)
    ps, p = [], None
    for n, l in enumerate(open(sys.argv[1], encoding="utf-8"), 1):
        l = l.split("#")[0].strip()
        if not l: continue
        try:
            if l[:3] in ("vs ", "ps "): p = Prog(l[:2], l[3:]); ps.append(p)
            else: p.linha(l)
        except (Erro, KeyError, ValueError, TypeError) as e: raise SystemExit("%s:%d: %s: %s" % (sys.argv[1], n, type(e).__name__, e))
    with open(sys.argv[2], "w", encoding="utf-8") as f:
        f.write("/* GERADO por tools/xenos_asm.py. */\ntypedef struct { const uint32_t *d; uint16_t n; uint8_t regs, interp; } Shader;\n")
        for p in ps:
            w = p.monta()
            f.write("static const uint32_t %s_%s_D[] = {%s};\nstatic const Shader %s_%s = {%s_%s_D, %d, %d, %d};\n" % (p.tipo, p.nome, ", ".join("0x%08X" % x for x in w), p.tipo, p.nome, p.tipo, p.nome, len(w), p.regs, p.interp))
if __name__ == "__main__": main()

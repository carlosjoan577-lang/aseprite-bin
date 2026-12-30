#!/usr/bin/env python3
"""Compila o codigo injetado, aplica os ganchos e grava a imagem PE corrigida.
uso: build.py entrada.pe saida.pe [--dir objetos]   (precisa de clang-18, ld.lld-18 e llvm-objcopy-18)"""
import argparse, glob, os, re, struct, subprocess, json
BASE = 0x82000000; CODE, CODE_END = 0x83b44000, 0x83b50000; DATA, DATA_END = 0x83cea400, 0x83cf0000; SLOTS, SLOTS_END = 0x85ba4218, 0x85ba7858
# folgas zeradas: fim de .text, fim de .data e cauda da ultima pagina. NAO usar .reloc (83d00200): nesse endereco o XEX guarda o recurso 'media'
H = os.path.dirname(os.path.abspath(__file__))
def run(*a): subprocess.run(a, check=True)
def tool(n):
    for x in (n + '-18', n):
        if subprocess.run(['which', x], capture_output=True).returncode == 0: return x
    raise SystemExit('falta ' + n)
def bl(site, to, link=1):
    d = to - site
    if not -0x2000000 <= d < 0x2000000: raise SystemExit('salto longo demais %x -> %x' % (site, to))
    return 0x48000000 | d & 0x3fffffc | link
OUT = 'mflr 0\nstwu 1,-128(1)\nstw 0,132(1)\n%s\nlwz 0,132(1)\naddi 1,1,128\nmtlr 0\nblr\n'
IN = 'mflr 0\nstw 0,-8(1)\nstwu 1,-288(1)\n' + ''.join('std %d,%d(1)\n' % (r, 112 + 8 * (r - 14)) for r in range(14, 32)) + 'addi 10,1,112\nbl %s\n' + ''.join('ld %d,%d(1)\n' % (r, 112 + 8 * (r - 14)) for r in range(14, 32)) + 'addi 1,1,288\nlwz 0,-8(1)\nmtlr 0\nblr\n'
def main():
    p = argparse.ArgumentParser(); p.add_argument('pe'); p.add_argument('out'); p.add_argument('--dir', default='obj'); a = p.parse_args(); os.makedirs(a.dir, exist_ok=True); o = lambda n: os.path.join(a.dir, n)
    src = sorted(glob.glob(H + '/*.c')); src = [f for f in src if os.path.basename(f) != 'ppc.c']; game = {}; hooks = []; fns = set(); slots = 0
    for f in src + [H + '/cc.h']:
        for l in open(f):
            m = re.match(r'GAME\((0x[0-9a-f]+), .*?[ ,](\w+), \(', l)
            if m:
                if game.setdefault(m[2], int(m[1], 16)) != int(m[1], 16): raise SystemExit('endereco conflitante: ' + m[2])
            elif l.startswith('GAME'): raise SystemExit('GAME ilegivel: ' + l)
            m = re.match(r'//@ (\w+)(.*)', l)
            if m:
                w = m[2].split()
                if m[1] in ('bl', 'b', 'ptr', 'call'): hooks.append((m[1], int(w[0], 16), w[1])); fns.add(w[1])
                elif m[1] == 'w': hooks.append(('w', int(w[0], 16), int(w[1], 16)))
                elif m[1] in ('hi', 'lo'): hooks.append((m[1], int(w[0], 16), w[1]))
                elif m[1] == 'slots': slots = int(w[0], 16)
                elif m[1] == 'fn': fns.update(w)
                else: raise SystemExit('diretiva desconhecida: ' + l)
    img = bytearray(open(a.pe, 'rb').read()); s = '.machine ppc64\n.text\n'
    for i, (n, va) in enumerate(sorted(game.items())): s += '.globl %s\n%s:\n' % (n, n) + OUT % ('.long 0x%x' % bl(CODE + 32 * i + 12, va))  # 8 instrucoes por thunk, primeiros do link
    s += '.globl vcallx\nvcallx:\nlwz 11,0(3)\nlwzx 11,11,4\nmr 4,5\nmr 5,6\nmr 6,7\nmr 7,8\nmr 8,9\nmr 9,10\nmtctr 11\n' + OUT % 'bctrl'
    for n in sorted(fns): s += '.globl %s_g\n%s_g:\n' % (n, n) + IN % n
    open(o('thunks.s'), 'w').write(s); open(o('thunks.h'), 'w').write(''.join('extern const char %s_g[];\n' % n for n in sorted(fns)))
    cc = tool('clang'); T = ['--target=powerpc-unknown-elf', '-mcpu=970', '-mno-altivec', '-msecure-plt']; objs = []
    run(cc, *T, '-c', o('thunks.s'), '-o', o('thunks.o')); procs = []
    for f in src:
        ob = o(os.path.basename(f)[:-1] + 'o'); objs.append(ob); procs.append(subprocess.Popen([cc, *T, '-O2', '-ffreestanding', '-fno-builtin', '-fno-pic', '-fno-strict-aliasing', '-fshort-wchar', '-fno-asynchronous-unwind-tables', '-ffast-math', '-Wall', '-Wno-unused-function', '-I', a.dir, '-c', f, '-o', ob]))
    if any([q.wait() for q in procs]): raise SystemExit('falha ao compilar')
    open(o('ld.txt'), 'w').write('PHDRS { t PT_LOAD; d PT_LOAD; } SECTIONS { . = 0x%x; .text : { *(.text*) *(.rodata*) *(.sdata2*) } :t _tend = .; . = 0x%x; .data : { *(.data*) *(.sdata*) } :d .bss : { _bss = .; *(.sbss*) *(.bss*) *(COMMON) } _end = .; /DISCARD/ : { *(.comment) *(.note*) *(.eh_frame*) *(.gnu*) } }' % (CODE, DATA))
    run(tool('ld.lld'), '-T', o('ld.txt'), '-nostdlib', '--no-dynamic-linker', '-e', '0', '-o', o('cc.elf'), o('thunks.o'), *objs); e = open(o('cc.elf'), 'rb').read(); sy = symbols(e)
    if sy['_tend'] > CODE_END or sy['_end'] > DATA_END: raise SystemExit('nao cabe: codigo ate %x, dados ate %x' % (sy['_tend'], sy['_end']))
    for x, y in ((CODE, CODE_END), (DATA, DATA_END), (SLOTS, SLOTS_END)):
        if any(img[x - BASE:y - BASE]): raise SystemExit('a folga %x-%x nao esta livre' % (x, y))
    phoff, = struct.unpack_from('>I', e, 28); n, = struct.unpack_from('>H', e, 44)
    for i in range(n):
        t, off, va, _, fz, mz = struct.unpack_from('>6I', e, phoff + 32 * i)
        if t != 1 or not fz: continue
        if not (CODE <= va and va + fz <= CODE_END or DATA <= va and va + fz <= DATA_END): raise SystemExit('segmento %x+%x fora das folgas' % (va, fz))
        img[va - BASE:va - BASE + fz] = e[off:off + fz]
    log = []; assert slots == SLOTS
    for site in json.load(open(H + '/slots.json')):  # lis que apontam so para s_slots (achados por slotscan.py)
        old, = struct.unpack_from('>I', img, site - BASE)
        if old & 0xfc1fffff != 0x3c0083c3: raise SystemExit('%x nao e o lis esperado' % site)
        hooks.append(('w', site, old & 0xffff0000 | slots >> 16))
    for k, site, to in hooks:
        old, = struct.unpack_from('>I', img, site - BASE); v = to if k == 'w' else (old & 0xffff0000) | (sy[to] + 0x8000 >> 16 if k == 'hi' else sy[to] & 0xffff) if k in ('hi', 'lo') else sy[to + '_g'] if k == 'ptr' else bl(site, sy[to + '_g'], k in ('bl', 'call'))
        if k == 'bl' and (old >> 26 != 18 or not old & 1): raise SystemExit('%x nao e um bl (%08x)' % (site, old))
        struct.pack_into('>I', img, site - BASE, v); log.append((site, old, v))
    orig = open(a.pe, 'rb').read(); ok = {x[1] - BASE for x in hooks}
    extra = [i for i in range(0, len(orig), 4) if orig[i:i + 4] != img[i:i + 4] and i not in ok and not any(x <= i + BASE < y for x, y in ((CODE, CODE_END), (DATA, DATA_END)))]
    if extra: raise SystemExit('%d palavras alteradas fora do previsto, a partir de %x' % (len(extra), extra[0] + BASE))
    open(a.out, 'wb').write(img); json.dump(dict(code=[CODE, sy['_tend']], data=[DATA, sy['_end']], hooks=log, syms={k: v for k, v in sy.items()}), open(o('map.json'), 'w'))
    print('codigo %d B, dados+bss %d B, %d ganchos, %d chamadas ao jogo' % (sy['_tend'] - CODE, sy['_end'] - DATA, len(hooks), len(game)))
def symbols(e):
    shoff, = struct.unpack_from('>I', e, 32); n, = struct.unpack_from('>H', e, 48); S = [struct.unpack_from('>10I', e, shoff + 40 * i) for i in range(n)]; r = {}
    for s in S:
        if s[1] == 2:
            st = S[s[6]][4]
            for k in range(s[5] // 16):
                nm, va, _, _, _, sh = struct.unpack_from('>IIIBBH', e, s[4] + 16 * k)
                if sh: r[e[st + nm:e.index(b'\0', st + nm)].decode()] = va
    return r
if __name__ == '__main__': main()

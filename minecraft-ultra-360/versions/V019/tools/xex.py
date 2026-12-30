#!/usr/bin/env python3
"""Monta um XEX2 a partir de um ELF PowerPC de 32 bits.

  xex.py monta   entrada.elf saida.xex [--titulo HEX]
  xex.py confere arquivo.xex

Sem cifra, compressão 'basic', páginas de 64 KiB, todos os resumos SHA-1 calculados aqui.
A assinatura RSA fica zerada (a chave é da Microsoft): serve para console destravado ou emulador.
Saída: 0 certo, 1 erro.
"""
import argparse, hashlib, struct, sys
PG, BASE = 0x10000, 0x82000000
# A posição na lista é o número usado em inicio.S. O valor é o identificador fixo de cada módulo do sistema: o kernel
# recusa o XEX se ele não bater (C0000225), e o Xenia não confere. Lidos de um XEX do SDK oficial e iguais aos do xenon-forge.
LIBS = [("xam.xex", 0xFCA15C76), ("xboxkrnl.exe", 0x45DC17E0)]
sha = lambda b: hashlib.sha1(b).digest()
class Erro(Exception): pass

def elf(path):
    d = open(path, "rb").read()
    if d[:7] != b"\x7fELF\x01\x02\x01" or struct.unpack_from(">H", d, 18)[0] != 20: raise Erro("não é ELF PowerPC 32 bits big-endian")
    entry, ph, sh = struct.unpack_from(">III", d, 24); phn, shz, shn = struct.unpack_from(">H", d, 44)[0], *struct.unpack_from(">HH", d, 46)
    seg = [struct.unpack_from(">8I", d, ph + 32 * i) for i in range(phn)]; seg = [s for s in seg if s[0] == 1 and s[5]]
    sy = {}
    for i in range(shn):
        s = struct.unpack_from(">10I", d, sh + shz * i)
        if s[1] != 2: continue
        st = struct.unpack_from(">10I", d, sh + shz * s[6])[4]
        for o in range(s[4], s[4] + s[5], 16):
            n, v = struct.unpack_from(">II", d, o); a = d[st + n:d.index(b"\0", st + n)].decode()
            if a: sy[a] = v
    return d, entry, seg, sy

def pe(img, entry, secs, size):
    """Cabeçalho PE mínimo (little-endian): o carregador confere MZ, máquina 0x1F2 e subsistema 14."""
    h = bytearray(0x400); struct.pack_into("<2s9H", h, 0, b"MZ", 0x90, 3, 0, 4, 0, 0xFFFF, 0, 0xB8, 0); struct.pack_into("<I", h, 0x3C, 0x80)
    struct.pack_into("<4sHHIIIHH", h, 0x80, b"PE\0\0", 0x1F2, len(secs), 0, 0, 0, 0xE0, 0x102)
    code = sum(s[2] for s in secs if s[3] & 0x20)
    struct.pack_into("<HBBIIIIIIIIIHHHHHHIIIIHHIIIIII", h, 0x98, 0x10B, 11, 0, code, size - code, 0, entry - BASE, secs[1][1], 0, BASE, PG, 0x200, 4, 0, 0, 0, 4, 0, 0, size, 0x400, 0, 14, 0, 0x40000, 0, 0x100000, 0x1000, 0, 16)
    for i, (n, rva, vs, fl) in enumerate(secs): struct.pack_into("<8sIIIIIIHHI", h, 0x178 + 40 * i, n.encode(), vs, rva, vs, rva, 0, 0, 0, 0, fl)
    if any(img[:0x400]): raise Erro("o início da imagem precisa estar livre para o cabeçalho PE")
    img[:0x400] = h

def paginas(img, tipos):
    """Cada descritor guarda o SHA-1 da página seguinte com o descritor dela; o da primeira vai no cabeçalho."""
    n = len(tipos); d = bytearray(24 * n)
    for i in range(n): struct.pack_into(">I", d, 24 * i, 1 << 4 | tipos[i])
    for i in range(n - 1, -1, -1):
        h = sha(img[i * PG:i * PG + PG] + d[24 * i:24 * i + 24])
        if i: d[24 * i - 20:24 * i] = h
    return bytes(d), h

def monta(a):
    d, entry, seg, sy = elf(a.elf)
    size = -(-(max(s[2] + s[5] for s in seg) - BASE) // PG) * PG
    img = bytearray(size); tipos = [3] * (size // PG); secs = []; dono = {}
    for _, off, va, _, fz, mz, fl, _ in seg:
        img[va - BASE:va - BASE + fz] = d[off:off + fz]
        t = 1 if fl & 1 else 2 if fl & 2 else 3
        for p in range((va - BASE) // PG, (va - BASE + mz - 1) // PG + 1):
            if dono.setdefault(p, t) != t: raise Erro("a página %x mistura permissões" % (BASE + p * PG))
            tipos[p] = t
        secs.append(({1: ".text", 2: ".data", 3: ".rdata"}[t], va - BASE, mz, {1: 0x60000020, 2: 0xC0000040, 3: 0x40000040}[t]))
    if len(secs) != 3: raise Erro("esperava 3 segmentos, achei %d" % len(secs))
    pe(img, entry, secs, size)
    # importações: cada função tem a palavra __imp_ e a ponte __thk_
    libs = [[] for _ in LIBS]
    for n, v in sorted(sy.items()):
        if n.startswith("__imp_"):
            w = struct.unpack_from(">I", img, v - BASE)[0]; libs[w >> 16 & 255].append((w & 0xFFFF, v, sy.get("__thk_" + n[6:])))
    rec, prox = [], bytes(20)
    for i in range(len(LIBS) - 1, -1, -1):
        t = [x for _, v, k in sorted(libs[i]) for x in (v, k) if x]
        r = struct.pack(">I20sIIIHH", 40 + 4 * len(t), prox, LIBS[i][1], 0x20074500, 0x20074500, i, len(t)) + struct.pack(">%dI" % len(t), *t)
        rec.insert(0, r); prox = sha(r[4:])
    nomes = b"".join(x.encode() + bytes(4 - len(x) % 4) for x, _ in LIBS)
    imp = struct.pack(">III", 12 + len(nomes) + sum(map(len, rec)), len(nomes), len(LIBS)) + nomes + b"".join(rec)
    # blocos da compressão 'basic': dados seguidos de zeros
    blocos, corpo, i = [], b"", 0
    while i < size:
        j = i
        while j < size and any(img[j:j + PG]): j += PG
        k = j
        while k < size and not any(img[k:k + PG]): k += PG
        blocos.append((j - i, k - j)); corpo += img[i:j]; i = k
    nome = b"ultra360.exe\0\0\0\0"
    dados = [(0x3FF, struct.pack(">IHH", 8 + 8 * len(blocos), 0, 1) + b"".join(struct.pack(">II", *b) for b in blocos)), (0x10100, entry), (0x10201, BASE), (0x103FF, imp),
             (0x18002, struct.pack(">II", 0, 0)), (0x183FF, struct.pack(">I", 4 + len(nome)) + nome), (0x20104, struct.pack(">IIII", 64, 0, 0, 0)), (0x20200, 0x40000), (0x30000, 0x400),
             (0x40006, struct.pack(">IIIIBBBBI", 0, 0x00000100, 0x00000100, a.titulo, 0, 0, 1, 1, 0))]
    desc, hpg = paginas(bytes(img), tipos)
    sec = 0x18 + 8 * len(dados); sec += -sec % 0x100
    slen = 0x184 + len(desc); o = sec + slen; tab, ext = b"", b""
    for k, v in dados:
        if isinstance(v, bytes): ext += bytes(-(o + len(ext)) % 8); tab += struct.pack(">II", k, o + len(ext)); ext += v
        else: tab += struct.pack(">II", k, v)
    hs = -(-(o + len(ext)) // 0x1000) * 0x1000
    s = bytearray(slen); struct.pack_into(">II", s, 0, slen, size)
    struct.pack_into(">III20sI20s16s16sI20sIII", s, 0x108, 0x174, 0, BASE, hpg, len(LIBS), prox, bytes(16), bytes(16), 0, bytes(20), 0xFFFFFFFF, 0xFFFFFFFF, len(tipos)); s[0x184:] = desc
    h = bytearray(struct.pack(">4sIIIII", b"XEX2", 1, hs, 0, sec, len(dados)) + tab); h += bytes(sec - len(h)) + s + ext; h += bytes(hs - len(h))
    h[sec + 0x164:sec + 0x178] = resumo(h, sec, hs)
    open(a.saida, "wb").write(h + corpo)
    confere(a.saida)
    print("%s: %d bytes, imagem de %d KiB, %d importações, entrada %08x, SHA-256 %s" % (a.saida, len(h) + len(corpo), size >> 10, sum(map(len, libs)), entry, hashlib.sha256(h + corpo).hexdigest()))

def resumo(d, sec, hs): return sha(bytes(d[sec + 0x17C:hs]) + bytes(d[:sec + 8]))

def confere(path):
    """Relê o arquivo do zero e refaz todos os resumos."""
    d = open(path, "rb").read(); u = lambda o: struct.unpack_from(">I", d, o)[0]
    if d[:4] != b"XEX2": raise Erro("não é XEX2")
    hs, sec = u(8), u(16); opt = {u(24 + 8 * i): u(28 + 8 * i) for i in range(u(20))}; n = u(sec + 0x180)
    f = opt[0x3FF]; img, o = b"", hs
    if struct.unpack_from(">HH", d, f + 4) != (0, 1): raise Erro("só confiro XEX sem cifra e com compressão basic")
    for i in range((u(f) - 8) // 8): a, z = u(f + 8 + 8 * i), u(f + 12 + 8 * i); img += d[o:o + a] + bytes(z); o += a
    if o != len(d) or len(img) != u(sec + 4) or n * PG != len(img): raise Erro("tamanhos não conferem")
    desc, h = paginas(img, [u(sec + 0x184 + 24 * i) & 15 for i in range(n)])
    if desc != d[sec + 0x184:sec + 0x184 + 24 * n] or h != d[sec + 0x114:sec + 0x128]: raise Erro("resumo das páginas não confere")
    if resumo(d, sec, hs) != d[sec + 0x164:sec + 0x178]: raise Erro("resumo do cabeçalho não confere")
    p = opt[0x103FF]; p += 12 + u(p + 4); e = d[sec + 0x12C:sec + 0x140]
    for _ in range(u(sec + 0x128)):
        z = u(p)
        if sha(d[p + 4:p + z]) != e: raise Erro("resumo das importações não confere")
        if u(p + 24) != LIBS[struct.unpack_from(">H", d, p + 36)[0]][1]: raise Erro("identificador de biblioteca errado")
        e = d[p + 4:p + 24]; p += z

def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); q = p.add_subparsers(dest="c", required=True)
    m = q.add_parser("monta"); m.add_argument("elf"); m.add_argument("saida"); m.add_argument("--titulo", type=lambda x: int(x, 16), default=0xFFED0360)
    q.add_parser("confere").add_argument("xex"); a = p.parse_args()
    if a.c == "monta": monta(a)
    else: confere(a.xex); print("certo")
if __name__ == "__main__":
    try: main()
    except (Erro, OSError, KeyError, struct.error) as e: print("erro:", e, file=sys.stderr); sys.exit(1)

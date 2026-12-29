#!/usr/bin/env python3
"""Leitura e recomposicao de XEX2 (cifra de devkit, compressao 'basic').

  xex.py extrai  jogo.xex saida.pe
  xex.py monta   jogo.xex novo.pe saida.xex
  xex.py confere jogo.xex

A assinatura RSA do cabecalho nao e refeita (a chave privada nao e publica): serve para console destravado e devkit.
Codigo de saida: 0 certo, 1 arquivo invalido.
"""
import argparse, hashlib, struct, sys
from Crypto.Cipher import AES
PAGE = 0x10000
class Xex:
    def __init__(s, path):
        s.d = bytearray(open(path, 'rb').read()); d = s.d; u = s.u
        if d[:4] != b'XEX2': raise ValueError('nao e XEX2')
        s.hs = u(8); s.sec = u(16); s.info = s.sec + 0x108; s.size = u(s.sec + 4); s.n = u(s.info + 120); s.desc = s.info + 124
        ff = next(u(28 + 8 * i) for i in range(u(20)) if u(24 + 8 * i) == 0x3ff); sz, enc, comp = struct.unpack_from('>IHH', d, ff)
        if (enc, comp) != (1, 1) or s.n * PAGE != s.size: raise ValueError('formato nao suportado: cifra %d, compressao %d' % (enc, comp))
        s.ff = ff; s.blocks = [struct.unpack_from('>II', d, ff + 8 + 8 * i) for i in range((sz - 8) // 8)]
        s.key = AES.new(bytes(16), AES.MODE_CBC, bytes(16)).decrypt(bytes(d[s.info + 72:s.info + 88]))
        rs = next((u(28 + 8 * i) for i in range(u(20)) if u(24 + 8 * i) == 0x2ff), 0)
        s.res = [struct.unpack_from('>8sII', d, rs + 4 + 16 * i) for i in range((u(rs) - 4) // 16)] if rs else []
    def u(s, o): return struct.unpack_from('>I', s.d, o)[0]
    def image(s):
        raw = AES.new(s.key, AES.MODE_CBC, bytes(16)).decrypt(bytes(s.d[s.hs:])); r = bytearray(); o = 0
        for a, z in s.blocks: r += raw[o:o + a] + bytes(z); o += a
        if o != len(raw): raise ValueError('tamanho dos blocos nao confere')
        return r + bytes(s.size - len(r))
    def hashes(s, img):
        """cada descritor guarda o SHA1 da pagina seguinte + descritor seguinte; a primeira fica no cabecalho"""
        nx = bytearray(s.d[s.desc:s.desc + 24 * s.n])
        for i in range(s.n - 1, -1, -1):
            h = hashlib.sha1(img[i * PAGE:i * PAGE + PAGE] + nx[24 * i:24 * i + 24]).digest()
            if i: nx[24 * i - 20:24 * i] = h
        return bytes(nx), h
    def header_hash(s): return hashlib.sha1(bytes(s.d[s.sec + 0x17c:s.hs] + s.d[:s.sec + 8])).digest()
    def check(s):
        img = s.image(); t, h = s.hashes(img); return t == s.d[s.desc:s.desc + 24 * s.n] and h == s.d[s.info + 12:s.info + 32] and s.header_hash() == s.d[s.info + 92:s.info + 112]
    def replace(s, img, prot):
        img = bytes(img) + bytes(s.size - len(img)); raw = b''; o = 0; old = s.image(); base = s.u(s.info + 8)
        for n, a, z in s.res:  # telas, textos e icones do jogo: mexer aqui impede o jogo de abrir
            if img[a - base:a - base + z] != old[a - base:a - base + z]: raise ValueError('a imagem nova altera o recurso %s' % n.rstrip(b'\0').decode())
        for i, (a, z) in enumerate(s.blocks):
            if any(img[o + a:o + a + z]):  # o trecho zerado ganhou dados: passa a ser gravado no arquivo
                if z > PAGE: raise ValueError('dados novos dentro de um trecho zerado grande do XEX')
                a += z; z = 0; s.blocks[i] = (a, z); struct.pack_into('>II', s.d, s.ff + 8 + 8 * i, a, z)
            raw += img[o:o + a]; o += a + z
        if any(img[o:]): raise ValueError('dados depois do fim da imagem')
        for page, kind in prot.items(): struct.pack_into('>I', s.d, s.desc + 24 * page, 1 << 4 | kind)
        t, h = s.hashes(img); s.d[s.desc:s.desc + 24 * s.n] = t; s.d[s.info + 12:s.info + 32] = h
        s.d[s.hs:] = AES.new(s.key, AES.MODE_CBC, bytes(16)).encrypt(raw); s.d[s.info + 92:s.info + 112] = s.header_hash()
def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter); q = p.add_subparsers(dest='c', required=True)
    for n, a in (('extrai', ['xex', 'pe']), ('monta', ['xex', 'pe', 'saida']), ('confere', ['xex'])):
        k = q.add_parser(n); [k.add_argument(x) for x in a]
    a = p.parse_args(); x = Xex(a.xex)
    if not x.check(): raise ValueError('os hashes do XEX de entrada nao conferem')
    if a.c == 'extrai': open(a.pe, 'wb').write(x.image())
    elif a.c == 'monta':
        # codigo e dados ficam em paginas que ja sao executaveis e gravaveis; so a ultima (tabela de criaturas) passa a gravavel
        x.replace(open(a.pe, 'rb').read(), {0x3ba: 2}); open(a.saida, 'wb').write(x.d)
        if not Xex(a.saida).check(): raise ValueError('o XEX gerado nao confere')
    print('certo')
if __name__ == '__main__':
    try: main()
    except (ValueError, OSError, StopIteration) as e: print('erro:', e, file=sys.stderr); sys.exit(1)

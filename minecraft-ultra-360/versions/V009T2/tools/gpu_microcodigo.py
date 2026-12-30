#!/usr/bin/env python3
"""gpu_microcodigo.py IMAGEM MAPA SAIDA: tira do jogo do dono do console o microcódigo da GPU (tabelas g_PFP e g_PM4 da D3D)
e grava ultra360_gpu.bin, que fica ao lado do XEX. IMAGEM é o PE já decifrado e descomprimido (base 0x82000000);
MAPA é o .map da mesma montagem. O arquivo gerado é pessoal: não entra no repositório nem no XEX.
Formato: 'U3GP', (palavras de PFP << 16 | palavras de ME), PFP, ME. Saída: 0 certo, 1 erro."""
import re, struct, sys
BASE, PFP, ME = 0x82000000, 0x120, 0x900
def main():
    if len(sys.argv) != 4: print(__doc__); return 1
    im, mapa = open(sys.argv[1], "rb").read(), open(sys.argv[2], encoding="latin-1").read()
    e = {}
    for n in ("g_PFP", "g_PM4"):
        m = re.findall(r"^\s*\S+:\S+\s+\S*" + n + r"\S*\s+([0-9a-fA-F]{8})\s", mapa, re.M)
        if len(m) != 1: print("nao achei", n); return 1
        e[n] = int(m[0], 16) - BASE
    if e["g_PFP"] - e["g_PM4"] != ME * 4: print("tamanho inesperado das tabelas"); return 1
    d = b"U3GP" + struct.pack(">I", PFP << 16 | ME) + im[e["g_PFP"]:e["g_PFP"] + PFP * 4] + im[e["g_PM4"]:e["g_PM4"] + ME * 4]
    if len(d) != 8 + (PFP + ME) * 4 or not any(d[8:]): print("imagem curta ou vazia"); return 1
    open(sys.argv[3], "wb").write(d); print(sys.argv[3], len(d), "bytes"); return 0
if __name__ == "__main__": sys.exit(main())

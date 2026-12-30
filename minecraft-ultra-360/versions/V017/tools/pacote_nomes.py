#!/usr/bin/env python3
"""pacote_nomes.py pt_br.json saida: monta ultra360_nomes.txt com os nomes do arquivo de idioma do próprio jogador.

As chaves estão em nomes.txt, ao lado. Nada do arquivo de idioma entra no repositório nem no XEX; sem o pacote o jogo usa nomes próprios.
"""
import json, pathlib, sys
if len(sys.argv) != 3: sys.exit(__doc__)
pt = json.load(open(sys.argv[1], encoding="utf-8")); s = []
for l in (pathlib.Path(__file__).parent / "nomes.txt").read_text(encoding="utf-8").splitlines():
    if l[0] == "#": continue
    a, b, k = l.split()
    if k not in pt: sys.exit("falta no idioma: " + k)
    s.append((int(a), int(b), " ".join(pt[k].split())))
open(sys.argv[2], "w", encoding="utf-8", newline="\n").write("".join("%d %d %s\n" % x for x in sorted(s))); print(len(s), "nomes")

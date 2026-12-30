#!/bin/bash
# Compila Prova.java, converte com o jaot e compara Java x x86-64 x PowerPC 32 bits big-endian (qemu).
# uso: rodar.sh [pasta_temporaria] [sementes]
set -u
cd "$(dirname "$0")/.."; T=${1:-$(mktemp -d)}; N=${2:-300}; unset JAVA_TOOL_OPTIONS; falhas=0
CF="-O2 -Iruntime -Wall -Wno-unused -Wno-unused-label -fwrapv -ffp-contract=off -fno-strict-aliasing -ffunction-sections -Wl,--gc-sections"
um() {
  d=$T/j$1; mkdir -p "$d"/cls
  javac --release "$1" -nowarn -d "$d/cls" tests/java/Prova.java 2>/dev/null || { echo "javac $1 indisponivel"; return 2; }
  java -cp "$d/cls" Prova "$N" > "$d/java.txt"
  python3 -m jaot "$d/p.c" "$d/cls" --report "$d/r.json" --host tests/host.c --host-saida "$d/h.c" || return 1
  gcc $CF -o "$d/x86" "$d/p.c" "$d/h.c" runtime/mrt.c -lm && "$d/x86" "$N" > "$d/x86.txt"
  powerpc-linux-gnu-gcc -static -m32 -mcpu=7400 -mno-altivec $CF -o "$d/ppc" "$d/p.c" "$d/h.c" runtime/mrt.c -lm && qemu-ppc -cpu ${CPU:-7447a} "$d/ppc" "$N" > "$d/ppc.txt"
  r=0; for x in x86 ppc; do if [ "$(wc -l < "$d/java.txt")" = "$N" ] && cmp -s "$d/java.txt" "$d/$x.txt"; then echo "PASSOU Java $1 -> $x: $N resultados iguais"; else echo "FALHOU Java $1 -> $x"; r=1; fi; done
  return $r
}
for v in ${VERSOES:-8 17 21}; do um $v || falhas=1; done
exit $falhas

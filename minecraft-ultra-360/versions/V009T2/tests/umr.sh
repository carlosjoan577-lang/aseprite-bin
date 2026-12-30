#!/bin/bash
# umr.sh [pasta]: Java real x UMR em x86-64 e PowerPC 32 bits big-endian (qemu), mais os testes de memória.
set -u
cd "$(dirname "$0")/.."; T=${1:-$(mktemp -d)}; N=300; unset JAVA_TOOL_OPTIONS; mkdir -p "$T"
CF="-O2 -Iumr/include -Wall -Wextra -Wno-unused -fwrapv -ffp-contract=off -fno-strict-aliasing -ffunction-sections -Wl,--gc-sections"
um() {
  d=$T/j$1; rm -rf "$d"; mkdir -p "$d/cls"; f=0
  javac --release "$1" -nowarn -d "$d/cls" programs/*.java 2>/dev/null || { echo "FALHOU javac $1"; return 1; }
  java -cp "$d/cls" Prova $N > "$d/java.txt"
  cat umr/src/jdk.c.in tests/host.c.in > "$d/h.in"
  (cd umr && python3 -m jaot "$d/p.c" "$d/cls" --modulo v009t2 --report "$d/r.json" --host "$d/h.in" --host-saida "$d/h.c") >/dev/null || { echo "FALHOU jaot $1"; return 1; }
  for g in 0 1; do for x in x86 ppc; do (
    if [ $x = x86 ]; then CC=gcc R=; else CC="powerpc-linux-gnu-gcc -static -m32 -mcpu=7400 -mno-altivec" R="qemu-ppc -cpu 7447a"; fi
    b=$d/$x$g
    $CC $CF -DUMR_GC_INCREMENTAL=$g -o "$b" "$d/p.c" "$d/h.c" umr/src/*.c -lm 2> "$b.log" || { echo "FALHOU compilar $x"; grep -m3 -E "error|undefined" "$b.log"; exit 1; }
    $R "$b" $N > "$b.txt"
    if [ "$(wc -l < "$d/java.txt")" = $N ] && cmp -s "$d/java.txt" "$b.txt"; then echo "PASSOU Java $1 -> $x ganchos=$g: $N resultados iguais ao Java real"; else echo "FALHOU Java $1 -> $x ganchos=$g"; fi
    $R "$b" 0 | sed "s/^/  [$1 $x $g] /"; [ ${PIPESTATUS[0]} = 0 ] || echo "FALHOU memoria $1 $x $g"
  ) & done; done; wait
}
for v in 8 17 21; do um $v & done > "$T/tudo.txt" 2>&1; wait
sort "$T/tudo.txt"; ! grep -q FALHOU "$T/tudo.txt"

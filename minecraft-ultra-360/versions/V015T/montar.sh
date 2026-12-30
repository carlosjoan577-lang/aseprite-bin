#!/bin/bash
# montar.sh [pasta_de_trabalho]: gera out/ultra360_v015t.xex a partir do código desta pasta.
set -eu
cd "$(dirname "$0")"; R=$PWD; T=${1:-$(mktemp -d)}; mkdir -p "$T/cls" "$R/out"; unset JAVA_TOOL_OPTIONS _JAVA_OPTIONS
javac --release 17 -nowarn -d "$T/cls" programs/*.java
java -cp "$T/cls" Prova 300 > "$T/java.txt"; [ "$(wc -l < "$T/java.txt")" = 300 ]
{ echo "enum { NESPERADO = 300 };"; echo "static const int32_t ESPERADO[NESPERADO] = {"; sed 's/.*/(int32_t)&LL,/' "$T/java.txt"; echo "};"; } > "$T/esperado.h"
python3 tools/xenos_asm.py platform/xbox360/shaders.xsh "$T/shaders.h"
python3 tools/texturas.py "$T/atlas.bin" jogo/src/tex.rs
python3 tools/fonte.py "${FONTE:-/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf}" "$T/fonte.h"
cat umr/src/jdk.c.in app/principal.c.in > "$T/app.in"
(cd umr; python3 -m jaot "$T/mod.c" "$T/cls" --modulo v015t --report "$T/jaot.json" --host "$T/app.in" --host-saida "$T/app.c")
CC="powerpc-linux-gnu-gcc -m32 -mcpu=7400 -mno-altivec -mno-multiple -mno-string -msdata=none -ffixed-r2 -ffixed-r13 -O2 -std=gnu17 -ffreestanding -U_FORTIFY_SOURCE -D_FORTIFY_SOURCE=0 -fno-pic -fno-pie -fno-stack-protector -fno-asynchronous-unwind-tables -fno-tree-loop-distribute-patterns -fwrapv -ffp-contract=off -fno-strict-aliasing -ffunction-sections -fdata-sections -Wall -Wextra -Wno-unused -Iumr/include -Iplatform/xbox360 -I$T"
(cd jogo; ATLAS="$T/atlas.bin" RUSTFLAGS="-C relocation-model=static -C target-cpu=750" CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-$T/alvo} cargo rustc --quiet --release --locked --target powerpc-unknown-linux-gnu --lib --crate-type staticlib -- --emit link="$T/libjogo.a") &
for f in "$T"/mod.c "$T"/app.c umr/src/heap.c umr/src/nucleo.c platform/xbox360/*.c platform/xbox360/inicio.S; do $CC -c "$f" -o "$T/$(basename "${f%.*}").o" & done
for p in $(jobs -p); do wait "$p"; done
$CC -nostdlib -static -no-pie -Wl,--gc-sections,--build-id=none,-Map,"$T/ultra360.map",-T,platform/xbox360/xex.ld -o "$T/ultra360.elf" "$T"/{inicio,mod,app,heap,nucleo,libc,video,gpu,audio,sistema}.o "$T/libjogo.a" -lgcc
python3 tools/xex.py monta "$T/ultra360.elf" out/ultra360_v015t.xex
(cd out; sha256sum ultra360_v015t.xex > SHA256SUMS)

#!/bin/bash
# rodar.sh mod.wasm [pasta] : V8 x PowerPC 32 bits big-endian (qemu) no mesmo mod.wasm do Horizon.
set -eu
A=$(cd "$(dirname "$0")" && pwd); W=$(realpath "$1"); T=${2:-$(mktemp -d)}; mkdir -p "$T"; cd "$T"
wasm2c --num-outputs=16 -n hello "$W" -o hello.c
python3 "$A/corrige_be.py" hello-impl.h
python3 "$A/stubs.py" hello.h > stubs.c; cp "$A/host.c" /usr/share/wabt/wasm2c/wasm-rt-impl.* /usr/include/wasm-rt*.h .
C="powerpc-linux-gnu-gcc -m32 -mcpu=7400 -mno-altivec -DWABT_BIG_ENDIAN=1 -DWASM_RT_USE_MMAP=0 -DWASM_RT_MEMCHECK_SIGNAL_HANDLER=0 -DNDEBUG -ffunction-sections -w -I. ${OPT:--Os}"
ls *.c | xargs -P "$(nproc)" -I{} $C -c {}
$C -static -Wl,--gc-sections -o ppc *.o -lm
powerpc-linux-gnu-size ppc
node "$A/ref.js" "$W" > v8.txt; qemu-ppc -cpu 7447a ppc > ppc.txt; cat ppc.txt
if cmp v8.txt ppc.txt; then echo "PASSOU wasm V8 = PowerPC"; else echo "FALHOU"; exit 1; fi

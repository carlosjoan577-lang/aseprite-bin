#!/bin/bash
# Testes do jogo em Rust (os nossos e os do Horizon para os trechos copiados) em x86-64 e PowerPC big-endian emulado.
set -u
cd "$(dirname "$0")/../jogo"; f=0
export CARGO_TARGET_POWERPC_UNKNOWN_LINUX_GNU_LINKER=powerpc-linux-gnu-gcc CARGO_TARGET_POWERPC_UNKNOWN_LINUX_GNU_RUNNER="qemu-ppc -cpu 7447a -L /usr/powerpc-linux-gnu"
for a in x86_64 powerpc; do
  r=$(cargo test --quiet --locked --release --target $a-unknown-linux-gnu --lib 2>&1); [ $? = 0 ] && e=PASSOU || { e=FALHOU; f=1; echo "$r" | tail -30; }
  echo "$e jogo em $a: $(echo "$r" | grep "^test result" | cut -d. -f2-)"
done
if [ -n "${HORIZON:-}" ]; then T=$(mktemp -d); python3 -I ../tools/importa_horizon.py "$HORIZON" "$T" && diff -r "$T" src/horizon && echo "PASSOU trechos do Horizon iguais ao original" || { echo "FALHOU trechos do Horizon"; f=1; }; fi
exit $f

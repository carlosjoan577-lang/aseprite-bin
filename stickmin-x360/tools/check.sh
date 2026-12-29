#!/bin/sh
# usage: check.sh BUILD_DIR PACK ARENA
# Runs one arena natively and as big-endian PowerPC under qemu; the state hashes must match.
set -eu
opts="--arena $3 --w0 $(($3 * 4)) --w1 $(($3 * 4 + 2)) --ticks 1000"
native=$("$1/stick-host" "$2" $opts)
ppc=$(qemu-ppc-static "$1/stick-ppc" "$2" $opts)
if [ "$native" = "$ppc" ]; then
    echo "ok   $native"
else
    echo "DIFF $native | $ppc"
    exit 1
fi

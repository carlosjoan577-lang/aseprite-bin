#!/bin/sh
# usage: check_xex.sh BUILD_DIR PACK
# Loads the XEX images on the test bench: simulation hashes against the host build, then both display paths.
set -eu
run="qemu-ppc-static -cpu 7457_v1.2 $1/xexrun"
python3 tools/mkxex.py --verify "$1/default.xex"
$run "$1/selftest.xex" "$2" --frames 0 > "$1/xex.log" &
seq 0 14 | xargs -P4 -I{} sh -c \
    '"$1/stick-host" "$2" --arena $3 --w0 $(($3 * 4)) --w1 $(($3 * 4 + 2)) --ticks 1000' - "$1" "$2" {} | sort > "$1/host.txt"
wait $!
grep '^arena=' "$1/xex.log" | sort > "$1/xex.txt"
diff "$1/host.txt" "$1/xex.txt"
[ "$(wc -l < "$1/xex.txt")" -eq 15 ]
echo "ok   15 arenas hash the same in the XEX and the host build"
$run "$1/default.xex" "$2" --frames 100
$run "$1/default.xex" "$2" --frames 100 --scanout

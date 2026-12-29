#!/bin/sh
# usage: check_xex.sh BUILD_DIR PACK MENU CODE
# Loads the XEX images on the test bench: frames of the menu and simulation hashes against the host build, then both
# display paths, then a walk from the menu into a fight and back.
set -eu
disc="$1/disc"
mkdir -p "$disc"
ln -sf "$(realpath "$2")" "$disc/stick.xpk"
ln -sf "$(realpath "$3")" "$disc/menu.xpk"
ln -sf "$(realpath "$4")" "$disc/code.xpk"
run="qemu-ppc-static -cpu 7457_v1.2 $1/xexrun"
python3 tools/mkxex.py --verify "$1/default.xex"
$run "$1/selftest.xex" "$disc" --frames 0 > "$1/xex.log" &
xex=$!
"$1/menu-host" "$3" "$4" +1 hash:start Canvas/CloseBtn +1 hash:Canvas/CloseBtn 1Player +1 hash:1Player \
    weapon_G/weapon_G +1 hash:weapon_G/weapon_G 2>/dev/null | grep -a '^menu=' > "$1/host_menu.txt"
seq 0 14 | xargs -P3 -I{} sh -c \
    '"$1/stick-host" "$2" --arena $3 --w0 $(($3 * 4)) --w1 $(($3 * 4 + 2)) --ticks 1000' - "$1" "$2" {} | sort > "$1/host.txt"
wait $xex
grep -a '^menu=' "$1/xex.log" | diff "$1/host_menu.txt" -
[ "$(wc -l < "$1/host_menu.txt")" -eq 4 ]
echo "ok   4 menu frames are the same pixels in the XEX and the host build"
grep -a '^arena=' "$1/xex.log" | sort > "$1/xex.txt"
diff "$1/host.txt" "$1/xex.txt"
[ "$(wc -l < "$1/xex.txt")" -eq 15 ]
echo "ok   15 arenas hash the same in the XEX and the host build"
"$1/menu-host" "$3" "$4" +0.5 Canvas/CloseBtn verify:1 1Player verify:1 map+ +0.5 "Centre Go/Go" +4 fight +1 verify:0.5 2>/dev/null |
    grep -a '^verify\|^fight'
$run "$1/default.xex" "$disc" --frames 100 &
scan=$!
$run "$1/default.xex" "$disc" --frames 100 --scanout
wait $scan
# close the daily rewards, 1 player, GO, leave the fight with Start
$run "$1/default.xex" "$disc" --frames 440 --pad 30:4,40:1,50:1000,70:8,85:2,100:1000,140:2,150:2,160:1000,330:10

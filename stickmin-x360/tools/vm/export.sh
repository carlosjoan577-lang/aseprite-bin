#!/bin/sh
# usage: export.sh GAME.apk SPLIT_ARM64.apk WORK_DIR
# Writes WORK_DIR/pk/menu.xpk, code.xpk and the translated game code in WORK_DIR/pk/gen. All of it is the game's: keep it private.
set -eu
[ $# -eq 3 ] || { sed -n 2,3p "$0"; exit 2; }
here=$(dirname "$(realpath "$0")")
mkdir -p "$3/apk"
cp "$1" "$3/game.apk"
unzip -qo "$1" 'assets/*' -d "$3/apk"
unzip -qop "$2" lib/arm64-v8a/libil2cpp.so > "$3/libil2cpp.so"
export STICK_WORK="$(realpath "$3")"
python=${PYTHON:-python3}
"$python" "$here/dumpall.py"
exec "$python" "$here/xvm.py"

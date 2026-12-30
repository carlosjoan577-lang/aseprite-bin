#!/bin/sh
# pack_data.sh - the data folder the console reads, as 7z volumes. Usage: pack_data.sh <out.7z> [volume size, default 90m]   (run in xbox360_port)
set -e
out=$1; vol=${2:-90m}
for g in Henry HenryFtC HenryCtM HenryCtM2; do  # the bakers write version 2; pack_shapes.py shrinks it to a fifth, unchanged
  [ "$(od -An -tu1 -j7 -N1 baked/$g/shapes.hvg | tr -d ' ')" = 3 ] || python3 "$(dirname "$0")/pack_shapes.py" baked/$g/shapes.hvg baked/$g/shapes.hvg
  [ "$(head -c4 baked/$g/timeline.htl)" = HTZ1 ] || python3 "$(dirname "$0")/pack_shapes.py" baked/$g/timeline.htl baked/$g/timeline.htl
done
find baked/common baked/Henry baked/HenryFtC baked/HenryCtM baked/HenryCtM2 -type f \
  \( -name 'code.hac' -o -name 'glyphs.hvg' -o -name 'pointer.hvg' -o -name 'shapes.hvg' -o -name 'timeline.htl' -o -path '*/images/*' -o -path '*/audio/*' \) | LC_ALL=C sort > "$out.lst"
xargs -d '\n' sha256sum < "$out.lst" > baked/SHA256SUMS; echo baked/SHA256SUMS >> "$out.lst"
7z a -m0=lzma2 -mx=5 -mmt=2 -v"$vol" "$out" "@$out.lst" > /dev/null; ls -l "$out".*

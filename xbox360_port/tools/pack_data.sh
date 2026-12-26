#!/bin/sh
# pack_data.sh - the data folder the console reads, as 7z volumes. Usage: pack_data.sh <out.7z> [volume size, default 90m]   (run in xbox360_port)
set -e
out=$1; vol=${2:-90m}
find baked/common baked/Henry baked/HenryFtC baked/HenryCtM baked/HenryCtM2 -type f \
  \( -name 'code.hac' -o -name 'glyphs.hvg' -o -name 'pointer.hvg' -o -name 'shapes.hvg' -o -name 'timeline.htl' -o -path '*/images/*' -o -path '*/audio/*' \) | LC_ALL=C sort > "$out.lst"
xargs -d '\n' sha256sum < "$out.lst" > baked/SHA256SUMS; echo baked/SHA256SUMS >> "$out.lst"
7z a -m0=lzma2 -mx=5 -mmt=2 -v"$vol" "$out" "@$out.lst" > /dev/null; ls -l "$out".*

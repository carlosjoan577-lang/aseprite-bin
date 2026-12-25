#!/usr/bin/env bash
# Lists saved versions or checks one out into a sibling worktree. See docs/VERSIONS.md.
set -euo pipefail
cd "$(dirname "$0")/.."
table="docs/VERSIONS.md"
case "${1:-list}" in
  list) grep -E '^\| V[0-9]' "$table" ;;
  checkout)
    v="${2:?uso: version.sh checkout V005}"
    hash=$(grep -E "^\| ${v} \|" "$table" | awk -F'|' '{gsub(/ /,"",$3); print $3}')
    [ -n "$hash" ] || { echo "versão $v não encontrada em $table" >&2; exit 1; }
    top=$(git rev-parse --show-toplevel)
    dest="$top/../fazenda-${v}"
    git worktree add --detach "$dest" "$hash"
    echo "Pronto: abra $dest/games/fazenda-apocaliptica/project.godot no Godot 4.4."
    ;;
  *) echo "uso: version.sh [list|checkout VXXX]" >&2; exit 2 ;;
esac

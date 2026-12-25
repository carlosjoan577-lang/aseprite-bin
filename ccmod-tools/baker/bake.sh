#!/bin/bash
# uso: bake.sh <saida> <mod.jar> [dependencia.jar...]     LIBS=pasta com asm, gson, guava, commons-io, commons-compress, commons-lang3
set -e
D=$(cd "$(dirname "$0")" && pwd); : "${LIBS:?defina LIBS}"; W=${WORK:-$D/build}
CP=$(ls "$LIBS"/*.jar | tr '\n' ':'); mkdir -p "$W/boot" "$W/api"
O="-nowarn -Xlint:none -proc:none -encoding UTF-8"
javac $O -cp "$CP" -d "$W/boot" "$D"/boot/*.java 2>&1 | grep -v JAVA_\|proprietary\|Unsafe\|\^$ || true
javac $O -cp "$CP" -d "$W/api" $(find "$D/api" -name '*.java') 2>&1 | grep -v 'JAVA_\|proprietary\|Unsafe\|\^$\|^Note' || true
cp "$D/hierarchy.txt" "$W/"
exec java -XX:+UnlockDiagnosticVMOptions -XX:-BytecodeVerificationRemote -Xmx3g -Djava.awt.headless=true -cp "$W/boot:$CP" Boot "$W/api" "$@"

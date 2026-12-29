#!/bin/bash
# xenia.sh XENIA pasta_de_saida [segundos]: abre o XEX no Xenia (Linux, Xvfb), aperta botões e fotografa.
# O teclado do Xenia vale como controle 1: J = A, H = direcional para a direita, D e S = analógico, Z = BACK, X = START.
set -u
X=$(realpath "$1"); O=$2; S=${3:-60}; cd "$(dirname "$0")/.."; mkdir -p "$O/jogo" "$O/dados"; O=$(realpath "$O"); cp out/ultra360_v001.xex "$O/jogo/"
D=$((RANDOM % 500 + 100)); Xvfb :$D -screen 0 1280x800x24 >/dev/null 2>&1 & xv=$!; export DISPLAY=:$D GDK_BACKEND=x11 SDL_AUDIODRIVER=dummy XDG_RUNTIME_DIR=$O; sleep 1
timeout "$S" "$X" --gpu=vulkan --apu=nop --hid=keyboard --keyboard_mode=1 --keybind_a=J --keybind_back=Z --keybind_start=X --keybind_dpad_right=H --keybind_left_thumb_right=D --keybind_left_thumb_down=S --allow_game_relative_writes=true --storage_root="$O/dados" --log_file="$O/xenia.log" --log_level=3 --discord=false "$O/jogo/ultra360_v001.xex" > "$O/saida.txt" 2>&1 & x=$!
foto() { import -window root "$O/$1.png"; echo "foto $1 aos ${SECONDS}s"; }
espera() { for _ in $(seq $(($2 * 5))); do grep -q "$1" "$O/xenia.log" 2>/dev/null && return 0; kill -0 $x 2>/dev/null || return 1; sleep .2; done; return 1; }
tecla() { xdotool keydown "$1"; sleep "${2:-.4}"; }; solta() { xdotool keyup "$1"; sleep .4; }
espera "ULTRA360 FIM rodada 1" 40 || { echo "FALHOU a primeira rodada nao terminou"; foto 0_falha; kill $x $xv; exit 1; }
sleep 2; w=$(xdotool search --onlyvisible --name enia | tail -1); xdotool windowfocus "$w" 2>/dev/null; foto 1_inicio
tecla d .3; tecla s .15; foto 2_analogico; solta s; solta d; tecla h .15; foto 5_direcional; solta h
tecla j; foto 3_botao_a; solta j
espera "ULTRA360 FIM rodada 2" 20 || echo "A nao repetiu os testes"; sleep 1; foto 4_rodada_2
if [ "${RESISTENCIA:-0}" = 1 ]; then # aperta A até a runtime avisar que o heap está perto do teto
  until grep -q "heap perto do teto" "$O/xenia.log" || ! kill -0 $x 2>/dev/null; do tecla j .1; solta j; done; sleep 12; foto 6_resistencia
fi
tecla z; tecla x .8; solta x; solta z
espera "ULTRA360 saida pedida" 5 || echo "BACK + START nao saiu"
sleep 1; kill $x 2>/dev/null; wait $x 2>/dev/null; kill $xv
grep -a "ULTRA360 [^%]" "$O/xenia.log" | grep -ao "ULTRA360 .*" > "$O/v001.log"; grep -v " R " "$O/v001.log"
cp "$O/jogo/ultra360_v001.log" "$O/arquivo_do_jogo.log" 2>/dev/null
cd "$O"; f=0; c() { if eval "$2"; then echo "PASSOU $1"; else echo "FALHOU $1"; f=1; fi; }
c "abriu e desenhou pela fila da GPU" 'grep -q "fila da GPU, codigo 0" v001.log'
c "nenhum teste interno falhou" '! grep -q "ULTRA360 F[AT]" v001.log'
if [ -n "${JAVA_TXT:-}" ]; then c "300 resultados do registro iguais ao Java real, comparados fora do XEX" 'grep " R [0-9]" v001.log | cut -d" " -f4 | cmp -s - "$JAVA_TXT"'; fi
c "analogico, direcional e botao A chegaram" 'grep -q "controle botoes 1000" v001.log && grep -q "controle botoes 0008" v001.log && ! cmp -s 1_inicio.png 2_analogico.png'
c "botao A repetiu os testes" 'grep -q "FIM rodada 2, falhas 0" v001.log'
c "BACK + START saiu" 'grep -q "saida pedida" v001.log'
c "registro gravado em arquivo" 'grep -q "FIM rodada 1" arquivo_do_jogo.log'
if [ "${RESISTENCIA:-0}" = 1 ]; then c "resistencia: $(grep -c "FIM rodada" v001.log) rodadas, para antes de encher o heap e segue rodando" 'grep -A50 "heap perto do teto" v001.log | grep -q "quadros "'; fi
exit $f

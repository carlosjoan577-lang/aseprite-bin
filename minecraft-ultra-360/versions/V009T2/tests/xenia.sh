#!/bin/bash
# xenia.sh XENIA pasta_de_saida [segundos]: abre o XEX no Xenia (Linux, Xvfb), aperta botões e fotografa.
# O teclado do Xenia vale como o controle 1; as teclas estão em --keybind_*.
set -u
X=$(realpath "$1"); O=$2; S=${3:-60}; cd "$(dirname "$0")/.."; mkdir -p "$O/jogo" "$O/dados"; O=$(realpath "$O"); cp out/ultra360_v009t2.xex "$O/jogo/"
D=$((RANDOM % 500 + 100)); Xvfb :$D -screen 0 1280x800x24 >/dev/null 2>&1 & xv=$!; export DISPLAY=:$D GDK_BACKEND=x11 SDL_AUDIODRIVER=dummy XDG_RUNTIME_DIR=$O; sleep 1
timeout "$S" "$X" --gpu=vulkan --apu=nop --hid=keyboard --keyboard_mode=1 --keybind_a=J --keybind_b=K --keybind_x=L --keybind_y=I --keybind_back=Z --keybind_start=X --keybind_dpad_right=H --keybind_dpad_down=G --keybind_dpad_up=T --keybind_left_shoulder=1 --keybind_right_shoulder=3 --keybind_left_trigger=Q --keybind_right_trigger=E --keybind_left_thumb=F --keybind_right_thumb=V --keybind_left_thumb_up=W --keybind_left_thumb_down=S --keybind_left_thumb_left=A --keybind_left_thumb_right=D --keybind_right_thumb_up=0x26 --keybind_right_thumb_down=0x28 --keybind_right_thumb_left=0x25 --keybind_right_thumb_right=0x27 --allow_game_relative_writes=true --storage_root="$O/dados" --log_file="$O/xenia.log" --log_level=3 --discord=false "$O/jogo/ultra360_v009t2.xex" > "$O/saida.txt" 2>&1 & x=$!
foto() { import -window root "$O/$1.png"; echo "foto $1 aos ${SECONDS}s"; }
espera() { for _ in $(seq $(($2 * 5))); do grep -q "$1" "$O/xenia.log" 2>/dev/null && return 0; kill -0 $x 2>/dev/null || return 1; sleep .2; done; return 1; }
tecla() { xdotool keydown "$1"; sleep "${2:-.4}"; }; solta() { xdotool keyup "$1"; sleep .4; }
toca() { tecla "$1" "${2:-.25}"; solta "$1"; }
espera "ULTRA360 FIM rodada 1" 40 && espera "ULTRA360 jogador no controle 1" 5 || { echo "FALHOU a primeira rodada nao terminou"; foto 0_falha; kill $x $xv; exit 1; }
sleep 2; w=$(xdotool search --onlyvisible --name enia | tail -1); xdotool windowfocus "$w" 2>/dev/null
espera "ULTRA360 titulo pronto" 30 || echo "o titulo nao terminou"; sleep 1; foto 0_titulo
for _ in 1 2 3 4; do toca g; done; toca j; toca g; toca j; tecla w .2; tecla Right .2; tecla e .2; tecla j .3; foto 1_controle; solta j; solta e; solta Right; solta w; toca k 1.2
toca t; toca j; toca h; toca h; toca g; toca g; toca h; foto 3_ajustes; toca k
espera "ULTRA360 medida" 20; toca g; toca g; toca j; foto 4_testes; toca j .5; espera "ULTRA360 FIM rodada 2" 20 || echo "A nao repetiu os testes"; toca k; toca k
for _ in 1 2 3 4; do toca t; done; toca j; toca j; toca j; espera "ULTRA360 mundo pronto" 40 || echo "o mundo nao terminou"; tecla w .2; toca f; tecla Right .5; solta Right; sleep .6; foto 2_movimento; solta w; toca 3; tecla Up 1.2; solta Up; tecla e 3; solta e; foto 2_quebra
toca i; sleep .4; foto 3_mochila; toca k; toca z; sleep .3; foto 2_terceira; toca z; toca z
toca x; foto 5_pausa; toca t; toca j; for _ in $(seq 75); do [ "$(grep -c "ULTRA360 titulo pronto" "$O/xenia.log")" -ge 2 ] && break; sleep .2; done; sleep 1; sleep ${DURA:-0}
tecla z .2; tecla x .3; solta x; solta z
espera "ULTRA360 saida:" 5 || echo "BACK + START nao saiu"
sleep 1; kill $x 2>/dev/null; wait $x 2>/dev/null; kill $xv
grep -a "ULTRA360 [^%]" "$O/xenia.log" | grep -ao "ULTRA360 .*" > "$O/v009t2.log"; grep -v " R " "$O/v009t2.log"
cp "$O"/jogo/ultra360* "$O" 2>/dev/null; rm -f "$O/ultra360_v009t2.xex"
cd "$O"; f=0; c() { if eval "$2"; then echo "PASSOU $1"; else echo "FALHOU $1"; f=1; fi; }
c "abriu e desenhou pela fila da GPU" 'grep -q "fila da GPU, codigo 0" v009t2.log'
c "nenhum teste interno falhou" '! grep -q "ULTRA360 F[AT]" v009t2.log'
if [ -n "${JAVA_TXT:-}" ]; then c "300 resultados iguais ao Java real, comparados fora do XEX" 'grep " R [0-9]" v009t2.log | cut -d" " -f4 | cmp -s - "$JAVA_TXT"'; fi
c "botoes A, LS, RB, direcional e gatilho" 'for b in south ls rb right down rt start; do grep -q "botao $b$" v009t2.log || exit 1; done'
c "passou pelas telas do menu, do mundo e da pausa" 'for b in "Ajuda e Opções" "Teste do controle" "Controles e câmera" "Testes do sistema" "Escolha um mundo" "Criar mundo" "Mundo" "Jogo pausado" "Título"; do grep -q "tela $b" v009t2.log || exit 1; done'
c "mundo gerado, iluminado e montado" 'grep -q "mundo pronto em" v009t2.log'
c "titulo montado; mundo criado, salvo e fechado" 'grep -q "titulo pronto em" v009t2.log && grep -q "mundo 1 criado, semente 360" v009t2.log && [ "$(grep -c "titulo pronto em" v009t2.log)" -ge 2 ]'
c "mundo salvo na pasta" 'head -c 4 ultra360_mundo_a.sav | grep -q U360'
c "quebrou bloco; vibracao ligou e desligou" 'grep -q "vibra 1 45874 42597" v009t2.log && grep "vibra 1" v009t2.log | tail -1 | grep -q "vibra 1 0 0"'
c "janela da mochila abriu e fechou" 'grep -q "botao north" v009t2.log && grep -q "botao east" v009t2.log'
c "botao A repetiu os testes" 'grep -q "FIM rodada 2, falhas 0" v009t2.log'
c "20 ticks por segundo" 'awk "/medida:/{t=\$5*50-\$7; d=t<0?-t:t; exit !(d<=60)}" v009t2.log' # primeira medida, antes de repetir os testes
c "ajustes gravados na pasta" 'grep -aq "lookSensitivity:0.6" ultra360_[ab].sav && grep -aq "ultra.hotbar:1" ultra360_[ab].sav'
c "BACK + START saiu" 'grep -q "saida:" v009t2.log'
exit $f

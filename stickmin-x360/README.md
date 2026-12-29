# stickmin-x360

Reconstrução do Supreme Duelist Stickman 4.0.7 (`com.Neurononfire.SupremeDuelist`, versionCode 590) para
Xbox 360, como título `.xex` nativo do kernel do console. O repositório não contém nenhum asset do jogo: o conversor lê o seu APK.

## Build

```sh
# 1. Dados (precisa de ffmpeg)
python3 -m venv venv && venv/bin/pip install UnityPy TypeTreeGeneratorAPI numpy pillow scipy fsspec fsb5 unicorn capstone
venv/bin/python tools/xpack.py jogo.apk -o stick.xpk        # arenas e armas; --help lista as opções
PYTHON=venv/bin/python sh tools/vm/export.sh jogo.apk config.arm64_v8a.apk work   # menu: work/pk

# 2. Compilador (Debian/Ubuntu); o Makefile baixa o Box2D v2.4.1
sudo apt install g++-powerpc-linux-gnu qemu-user-static

# 3. Título do console
make xex GEN=work/pk/gen            # build/default.xex
```

Copie `default.xex`, `stick.xpk`, `menu.xpk` e `code.xpk` para a mesma pasta (USB ou HD) e abra pelo Aurora, Freestyle ou XeXMenu.
O XEX não é assinado: precisa de console com RGH ou JTAG.

O XEX sai no formato retail (imagem criptografada, sem assinatura): o console precisa de RGH/JTAG ou equivalente. O título grava
`stickmin.log` na própria pasta e mostra na tela o motivo quando não consegue iniciar. Se nem o log aparece, foi o sistema
que recusou o XEX antes de executá-lo.

`work/` contém código e assets do jogo: não publique.

## Como o menu funciona

O menu não foi reescrito. `tools/vm/recomp.py` traduz as funções ARM64 do próprio jogo para C++, e elas rodam sobre uma
imagem da memória do jogo tirada logo depois da abertura da cena (`tools/vm/xvm.py`). A Unity que esse código chama é
`src/vm/unity.cpp`; `src/ui.cpp` desenha. `tools/vm/unity.py` roda o ARM64 original no Unicorn e serve de referência:
`tools/vm/cmp.py` faz o mesmo percurso nos dois e compara todos os objetos da cena (copie `build/menu-host` para `work/`,
defina `STICK_WORK=work` e passe, por exemplo, `"+0.5|Canvas/CloseBtn|+0.5|1Player|+1|*"`).

## Verificação

`make check GEN=work/pk/gen PACK=stick.xpk MENU=work/pk/menu.xpk CODE=work/pk/code.xpk` compara o hash de estado das 15 arenas entre a build nativa, a build PowerPC e o próprio XEX.
Compara também 4 telas do menu, pixel a pixel, e o redesenho parcial com o completo. Confere os digests do XEX, vai do
menu à luta e volta, e exibe 100 quadros por cada caminho de vídeo em `tools/xexrun.cpp`, que carrega a
imagem sob qemu com os imports do kernel simulados.

**Ainda não testado em console nem no Xenia.** O maior risco é o vídeo no hardware: sem o microcódigo da GPU, o quadro
pronto é entregue direto ao controlador de display (`Video::flip_scanout` em `src/main_xex.cpp`). Em emulador, o título
usa `VdSwap`. O desempenho do rasterizador na CPU do console também não foi medido.

## Controles

No menu:

| Botão | Ação |
|---|---|
| Analógico esquerdo | mover a seta |
| Direcional | saltar para o próximo botão |
| A | tocar (segure e mova para arrastar) |
| Analógico direito | rolar a lista sob a seta |

Na luta:

| Botão | Ação |
|---|---|
| Analógico esquerdo | mover |
| Analógico direito | apontar o braço da arma |
| A | pular |
| Y | próxima arma |
| LB / RB | arena anterior / próxima |
| Start (controle 2) | jogador 2 entra; antes disso a IA joga |
| Start ou Back (controle 1) | voltar ao menu |
| Start + Back (controle 1) | sair para a dashboard |

## Origem de cada valor

| Dado | Fonte no APK |
|---|---|
| Arenas: sprites, colisores, zonas de morte, atrito | `mapgroup_*.bundle`, `SO_Arena` + prefab |
| Armas: dano, `chocpower*`, `TimeReCollision`, massa, empunhadura | `Assets/WeaponList/Weapon/*/*.prefab`, `CollisionWeapon` |
| Ragdoll: massas, juntas, limites | `level2` (`fight1.unity`), `Player1` |
| Passo 0.02 s, 7/3 iterações, gravidade -9.81 | `TimeManager`, `Physics2DSettings` |
| Posição vertical da câmera | `Main Camera` de `fight1.unity` |

O que **não** veio do jogo está nas constantes marcadas no topo de `src/sim.cpp` (corrida, pulo, conversão de
`chocpower` em impulso, velocidade mínima de acerto), nos ganhos de `drive()` e na IA. Essas regras ficam no
`libil2cpp.so`, que não está no split base.

## Fora desta versão

- A luta ainda é a versão própria deste port. O GO leva a ela o mapa, as duas armas e quem é humano; cores, chapéus e os
  modos (sobrevivência, chefe, minigames, 3 e 4 jogadores) não chegam lá. Dos 41 mapas do menu, 15 estão no pack; os
  outros caem num sorteado.
- Habilidades e projéteis das armas, editor de mapas e online.
- No menu: lista suspensa aberta (o toque passa para a próxima opção), teclado para o nome, partículas, anúncios, loja
  paga e ranking.
- O progresso não é gravado em disco: volta ao zero ao fechar o título.
- Plataformas móveis, parallax e partículas: a arena é uma imagem estática com colisores fixos.
- Armas em par (luvas, botas) usam só a peça da mão principal.
- Vídeo é rasterizado na CPU e copiado para o framebuffer; a GPU Xenos não é usada.

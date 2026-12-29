# stickmin-x360

Reconstrução do Supreme Duelist Stickman 4.0.7 (`com.Neurononfire.SupremeDuelist`, versionCode 590) para
Xbox 360, como título `.xex` nativo sobre o [xSDK](https://github.com/xenosworks/xsdk) (toolchain, runtime, arquivos, threads,
áudio e empacotador) e o [Vulkan4Xenon](https://github.com/xenosworks/vulkan4xenon) (vídeo). O repositório não contém nenhum asset do jogo: o conversor lê o seu APK.

## Build

```sh
# 1. Dados (precisa de ffmpeg)
python3 -m venv venv && venv/bin/pip install UnityPy TypeTreeGeneratorAPI numpy pillow scipy fsspec fsb5 unicorn capstone
venv/bin/python tools/xpack.py jogo.apk -o stick.xpk        # arenas e armas; --help lista as opções
PYTHON=venv/bin/python sh tools/vm/export.sh jogo.apk config.arm64_v8a.apk work   # menu: work/pk

# 2. xSDK, Vulkan4Xenon e o compilador do xSDK (GCC 15.3 para powerpc-xsdk-elf, em ~/xsdk-gcc)
git clone https://github.com/xenosworks/xsdk third_party/xsdk
git clone https://github.com/xenosworks/vulkan4xenon third_party/vulkan4xenon
sudo apt install glslang-tools
(cd third_party/xsdk && bash tools/toolchain/build.sh)

# 3. Título do console; o Makefile compila as duas bibliotecas e baixa o Box2D v2.4.1
make xex GEN=work/pk/gen            # build/default.xex
```

Copie `default.xex`, `stick.xpk`, `menu.xpk` e `code.xpk` para a mesma pasta (USB ou HD) e abra pelo Aurora, Freestyle ou XeXMenu.
O XEX não é assinado: precisa de console com RGH ou JTAG. Quem distribuir o binário leva junto os avisos de
`third_party/xsdk/THIRD_PARTY_NOTICES.md`.

O título grava `default.log` na própria pasta e mostra na tela o motivo quando não consegue iniciar.

`work/` contém código e assets do jogo: não publique.

## Como o menu funciona

O menu não foi reescrito. `tools/vm/recomp.py` traduz as funções ARM64 do próprio jogo para C++, e elas rodam sobre uma
imagem da memória do jogo tirada logo depois da abertura da cena (`tools/vm/xvm.py`). A Unity que esse código chama é
`src/vm/unity.cpp`; `src/ui.cpp` desenha. `tools/vm/unity.py` roda o ARM64 original no Unicorn e serve de referência:
`tools/vm/cmp.py` faz o mesmo percurso nos dois e compara todos os objetos da cena (copie `build/menu-host` para `work/`,
defina `STICK_WORK=work` e passe, por exemplo, `"+0.5|Canvas/CloseBtn|+0.5|1Player|+1|*"`).

## Verificação

`make check GEN=work/pk/gen PACK=stick.xpk MENU=work/pk/menu.xpk CODE=work/pk/code.xpk` compara o hash de estado das 15 arenas entre a build nativa, a build PowerPC e o próprio XEX.
Compara também 4 telas do menu, pixel a pixel, e o redesenho parcial com o completo. Depois vai do menu à luta e volta em `tools/xexbench.py`, que lê o próprio `.xex`,
faz o papel do kernel e segue os pacotes que chegam à GPU. A checagem pede também `apt install g++-powerpc-linux-gnu qemu-user-static`
e, em `PYTHON`, um Python com `unicorn`, `numpy` e `pillow`.

A bancada não é o console: aceita o XEX, mas o carregador real, o tempo da GPU e o controlador de display só se provam no hardware.

O quadro continua pintado na CPU. `src/xbox/video.cpp` o envia a uma textura e desenha um retângulo sobre a tela pelo Vulkan4Xenon.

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
- A cena é rasterizada na CPU; a GPU só leva o quadro pronto à tela.

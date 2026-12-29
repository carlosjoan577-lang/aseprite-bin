# stickmin-x360

Reconstrução do Supreme Duelist Stickman 4.0.7 (`com.Neurononfire.SupremeDuelist`, versionCode 590) para
Xbox 360, como título `.xex` nativo do kernel do console. O repositório não contém nenhum asset do jogo: o conversor lê o seu APK.

## Build

```sh
# 1. Pack de dados (precisa de ffmpeg)
python3 -m venv venv && venv/bin/pip install UnityPy numpy pillow fsspec fsb5
venv/bin/python tools/xpack.py jogo.apk -o stick.xpk        # --help lista as opções

# 2. Compilador (Debian/Ubuntu); o Makefile baixa o Box2D v2.4.1
sudo apt install g++-powerpc-linux-gnu qemu-user-static

# 3. Título do console
make xex            # build/default.xex
```

Copie `default.xex` e `stick.xpk` para a mesma pasta (USB ou HD) e abra pelo Aurora, Freestyle ou XeXMenu.
O XEX não é assinado: precisa de console com RGH ou JTAG.

## Verificação

`make check PACK=stick.xpk` compara o hash de estado das 15 arenas entre a build nativa, a build PowerPC e o próprio XEX.
Também confere os digests do XEX e exibe 100 quadros por cada caminho de vídeo em `tools/xexrun.cpp`, que carrega a
imagem sob qemu com os imports do kernel simulados.

**Ainda não testado em console nem no Xenia.** O maior risco é o vídeo no hardware: sem o microcódigo da GPU, o quadro
pronto é entregue direto ao controlador de display (`Video::flip_scanout` em `src/main_xex.cpp`). Em emulador, o título
usa `VdSwap`. O desempenho do rasterizador na CPU do console também não foi medido.

## Controles

| Botão | Ação |
|---|---|
| Analógico esquerdo | mover |
| Analógico direito | apontar o braço da arma |
| A | pular |
| Y | próxima arma |
| LB / RB | arena anterior / próxima |
| Start (controle 2) | jogador 2 entra; antes disso a IA joga |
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

- Habilidades e projéteis das armas, skins, menus, sobrevivência, minigames, editor de mapas e online.
- Plataformas móveis, parallax e partículas: a arena é uma imagem estática com colisores fixos.
- Armas em par (luvas, botas) usam só a peça da mão principal.
- Vídeo é rasterizado na CPU e copiado para o framebuffer; a GPU Xenos não é usada.

# stickmin-x360

Reconstrução do Supreme Duelist Stickman 4.0.7 (`com.Neurononfire.SupremeDuelist`, versionCode 590) para
Xbox 360 com homebrew (libxenon/XeLL). O repositório não contém nenhum asset do jogo: o conversor lê o seu APK.

## Build

```sh
# 1. Pack de dados (precisa de ffmpeg)
python3 -m venv venv && venv/bin/pip install UnityPy numpy pillow fsspec fsb5
venv/bin/python tools/xpack.py jogo.apk -o stick.xpk        # --help lista as opções

# 2. Toolchain (Free60) em /usr/local/xenon
git clone https://github.com/Free60Project/libxenon
cd libxenon/toolchain && ./build-xenon-toolchain toolchain && ./build-xenon-toolchain libxenon && ./build-xenon-toolchain filesystems

# 3. Executável do console; o Makefile baixa o Box2D v2.4.1
make xenon          # build/stick.elf32
```

Copie `stick.xpk` e `stick.elf32` (renomeado para `xenon.elf`) para a raiz de um USB FAT32 e inicie pelo XeLL.

Sem console: `make host` gera um executável headless; `make check PACK=stick.xpk` roda as 15 arenas nativamente e em
código PowerPC big-endian sob qemu, e exige o mesmo hash de estado nos dois.

## Controles

| Botão | Ação |
|---|---|
| Analógico esquerdo | mover |
| Analógico direito | apontar o braço da arma |
| A | pular |
| Y | próxima arma |
| LB / RB | arena anterior / próxima |
| Start (controle 2) | jogador 2 entra; antes disso a IA joga |
| Guide (controle 1) | desligar o console |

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

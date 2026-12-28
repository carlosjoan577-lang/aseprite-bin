# Compilar e rodar no Xbox 360

Entrada: esta pasta (`xbox360_port/`) + os volumes `henry_data.7z.001…` (a pasta `baked/`).
Saída: `henry.xex`. Precisa de console RGH/JTAG: o xsdk não assina para console de varejo.

## 1. Ferramentas (uma vez)

```bash
git clone https://github.com/xenosworks/xsdk.git ~/xsdk
git clone https://github.com/xenosworks/vulkan4xenon.git ~/vulkan4xenon
cd ~/xsdk && PREFIX=$HOME/xsdk-gcc WORK=$HOME/xsdk-gcc-work JOBS=$(nproc) bash tools/toolchain/build.sh
make -C ~/xsdk -j$(nproc) build/libxsdk.a
make -C ~/vulkan4xenon -j$(nproc) XSDK=$HOME/xsdk build/libvulkan4xenon.a
```

Pacotes do sistema: `docs/GETTING_STARTED.md` do xsdk, passo 1. Revisões usadas aqui: xsdk `a41a12a`, vulkan4xenon `077b5e2`.

## 2. O .xex

```bash
make -C engine -f Makefile.xenon -j$(nproc) XSDK=$HOME/xsdk V4X=$HOME/vulkan4xenon
# -> engine/build-xenon/henry.xex
```

Os shaders já estão compilados em `engine/src/hs_shaders.c`. Só refaça se mudar `engine/shaders/`:
`tools/build_xenon_shaders.sh ~/xsdk ~/vulkan4xenon`.

## 3. No console

```
Hdd1/HenryStickmin/henry.xex
Hdd1/HenryStickmin/baked/common/…  Henry/…  HenryFtC/…  HenryCtM/…  HenryCtM2/…
```

Extraia com `7z x henry_data.7z.001` e confira com `sha256sum -c baked/SHA256SUMS`. São uns 2,5 GB em disco. HD interno é
melhor que USB: as formas são lidas durante a cena. Os saves vão para `hdd:/HenryStickmin/`; sem HD, para `save/` ao lado do `.xex`.

## 4. Controles

| Botão | Ação |
|---|---|
| Analógico esquerdo | move o cursor |
| Direcional | pula para o próximo objeto clicável naquela direção |
| A | clica (segurar = segurar o botão do mouse) |
| B | botão Skip da cena; sem Skip, voltar/fechar |
| X | botão direito do mouse |
| Y | tecla F ("pay respects" em telas de Fail do CtM) |
| LB / RB | idioma da legenda anterior / próximo (com a legenda desligada, o primeiro toque só liga) |
| R3 (apertar o analógico direito) ou L3 | menu de idioma das legendas; o mesmo aparece antes do jogo começar. Direcional ou analógico escolhe, A confirma, B volta |
| Start | pausa |

O objeto sob o cursor acende com a arte "over" do próprio jogo. Não há lista de escolhas.

## 5. Checklist do primeiro boot

O log é `henry.log`, ao lado do `.xex`. Siga a ordem; a primeira linha que faltar diz onde parou.

1. `Henry Stickmin: start`: o `.xex` carregou.
2. Nenhuma linha `video: … failed (n)`: `n` é o `VkResult` da chamada citada.
3. `saves in hdd:/HenryStickmin` (ou `game:/save`).
4. `booted in N ms`: se aparecer `boot failed: missing …`, a pasta `baked/` está no lugar errado ou incompleta.
5. A cada 10 s: `F frames, busy B%, worst W ms (game G, reading R, drawing D), N draws, S samples, meshes … KB, layers … KB`.
   O jogo é 24 fps. `worst` é o pior quadro do período, dividido em lógica do jogo, leitura de formas do disco e GPU: o maior dos
   três diz a causa da travada.
6. Tela: título, A, menu, PLAY, primeira escolha. Som sem estalo. Start congela som e imagem juntos.
7. Feche e abra: o progresso continua.

Se travar, mande `henry.log` e uma foto da tela.

# PORT_ARCHITECTURE — Henry Stickmin (FtC / CtM / CtM2) → Xbox 360 (Xenon)

Estado em 2026-12-25. Tudo abaixo vem dos três SWFs enviados (`HenryFtC.swf`, `HenryCtM.swf`, `HenryCtM2.swf`)
ou está marcado como **assunção** / **FILL**. Nada aqui foi compilado contra o XSDK nem rodou em console.

## 0. Resumo do que existe e do que foi verificado

| Item | Estado | Como foi verificado |
|---|---|---|
| Extração dos 3 SWFs (scripts, mídia, shapes, streams de áudio) | feito | ffdec 22.0.2 + `tools/swf_scan.py`, contagens em §2 |
| Mapa de lógica (cenas, falhas, paths, conquistas, save) | feito para FtC; CtM/CtM2 mapeados por ferramenta, lidos por amostragem | §4–§7 |
| Motor C++20 (pack, VM de timeline, estado, save, input, cache de textura) | feito | 81 checagens, `hstests`, x86-64 **e** PowerPC 32-bit big-endian sob qemu-user |
| Protótipo: menu → intro → escolha → cena → **Fail** → retry (FtC) | feito (renderer por software) | `prototype_snapshots/*.png`; frame de Fail **bit-idêntico** entre x86-64 e PowerPC BE |
| Backend Xenon (Vulkan4Xenon, áudio, listagem de diretório) | **FILL** | `engine/src/platform_xenon.cpp` diz exatamente o que falta |
| Compilação com XSDK | **não feita** | sem SDK no ambiente |
| Gameplay vetorial em escala (13.5k frames de FtC, ~19k shapes) | **decisão pendente** (§8) | cálculo de RAM em §8 |

## 1. Inventário dos SWFs

| Arquivo | Header FPS | Palco | Versão | Sprites | Classes AS3 | Streams MP3 de timeline | Minutos de stream |
|---|---|---|---|---|---|---|---|
| HenryFtC.swf  | 30 | 1280×720 | 32 | 1627 | 727 (111 cenas `FtC_*`) | 188 | 20,7 |
| HenryCtM.swf  | 24 | 1280×720 | 32 | 4714 | 1224 (153 cenas `CtM_*`) | 291 | 41,4 |
| HenryCtM2.swf | 24 | 1280×720 | 32 | 4154 | 1151 (139 cenas `CtM_*`) | 255 | 48,9 |

Fatos que mudam o port:

* **FtC roda a 24 fps**, não 30: `MainFtC.StartFtC` faz `myStage.frameRate = 24`. `GameConfig::fpsOverride = 24`.
* Conteúdo autorado em 853×480; `FtCMain.Scale = 1.5` → 1280×720 (CtM/CtM2: `Scale = 1`).
* O gráfico é **vetorial, animado quadro a quadro** (19 010 tags DefineShape* em FtC; no máximo 4 bitmaps por SWF: 0 em FtC, 4 em CtM, 3 em CtM2). Ver §8.
* O **menu principal não está nos SWFs**: `FtCMain` recebe `mainmenu:Sprite` de fora e chama `mainMenu["Refresh"]()`,
  `mainMenu["StartCtM"]()`. O menu do protótipo é autoral.
* As **legendas não estão nos SWFs**: `LoadSubs` lê `ftc_<lang>.txt` de `File.applicationDirectory`. Só 4 linhas são
  hard-coded. O motor lê o mesmo formato `chave=valor` (`GameConfig::subsFile`); sem o arquivo, as chaves de `DriveSub`
  (386 em FtC) resultam em legenda vazia, exatamente como no original.

## 2. Extração (Fase 1) — layout e números

Ferramentas: `7z` (apt), ffdec 22.0.2 (release baixado do GitHub; o proxy bloqueia a API mas não o download), Python 3.13 + Pillow,
ffmpeg. `tools/` é a pipeline reproduzível.

```
extracted_assets/Henry<X>/
  scripts/scripts/**.as        ActionScript 3 (ffdec). FtC 890 arquivos, CtM 1380, CtM2 1312
  media/{sounds,fonts,texts,images,movies,symbolClass}   DefineSound→MP3 (30/59/57), fontes TTF subsetadas (7/29/20), textos, CSV símbolo→classe
  shapes/                      SVG de todas as shapes e morphshapes (FtC 377 MB, CtM 995 MB, CtM2 962 MB)
  catalog/catalog.json         sprites, frames, labels, filhos, streams (tools/swf_scan.py)
  catalog/streams/*.mp3        streams de timeline reconstruídos (188 / 291 / 255) — o ffdec NÃO exporta estes
```

`swf_scan.py` existe porque `SoundStreamBlock` dentro de `DefineSprite` (trilha de cada cena) não sai pelo `-export sound`.
Validado: `ffprobe` lê o maior stream de FtC como MP3 44,1 kHz estéreo de 60,0 s e `ffmpeg` decodifica sem erro.

### Conversão para Xbox 360 (`baked/`)

| Asset | Conversão feita | Observação |
|---|---|---|
| Áudio | MP3 → WAV PCM16 **32 kHz**, canais preservados (`tools/bake_audio.py`); 880 arquivos, 0 falhas | Disco: 161 / 323 / 358 MB. **Streamed**, nunca residente. O WAV é little-endian de propósito; `WavStream` troca bytes ao ler em host BE. **XMA não foi gerado**: exige `xma2encode` do XSDK (**FILL**). |
| Cenas/lógica | JSON → `.hsp` big-endian (`tools/pack_scenes.py`); 74 KB / 138 KB / 124 KB | Formato documentado no cabeçalho do script; `hsp_opcodes.inc` é gerado e compartilhado com o C++. |
| Frames | PNG 1280×720 por frame (`tools/render_sprite.py`) só para os sprites do protótipo: 9812, 1112, 5980, 5979, 18956 (2172 frames, 214 MB) | Ver armadilha abaixo. Alinhamento a potência de 2 é feito **no upload** (`NextPow2`, textura 2048×1024) e o orçamento do cache conta bytes POT. |
| Fonte da UI | TTF → atlas PNG + tabela `HFN1` big-endian (`tools/bake_font.py`, DejaVu Sans Bold, 191 glifos) | Sem rasterizador de fonte em runtime. |
| Palavras de Fail | `fail_words.tsv` (label → frames) a partir do clipe 5979 | 62 labels. |

**Armadilha encontrada:** `ffdec -export sprite` renderiza a **união dos bounds** de todo o conteúdo (5523×4155 px para a intro),
não a viewport. `render_sprite.py` monta um SWF descartável com todas as definições, palco 853,4×480, o sprite na raiz e N
`ShowFrame`, e exporta os frames da timeline principal com zoom 1,5 → 1280×720 exatos.

## 3. Como o jogo realmente funciona (engenharia reversa)

Vocabulário de chamadas nos 890 scripts de FtC (todo o resto é `stop`, `addFrameScript`, `frameN`):

| Chamada | Ocorrências | Efeito |
|---|---|---|
| `FtCMain.instance.DriveSub(key)` | 386 | legenda (`ftc_a1_command_iendedupb`…) |
| `Helpers.CreateButton(mc, over, down)` | 262 | `gotoAndStop("up"/"over"/"selected")` em ROLL_OVER/OUT — só estilo |
| `BiosMain.instance.SetupUnlocker(mc, id)` | 177 | colecionável (bio) clicável |
| `FtCMain.instance.SetUpMapButton(btn, bg, scene)` | 184 | botões do mapa |
| `FtCMain.instance.StartScene(key)` | 111 | troca de cena |
| `FtCMain.instance.ShowFail(label, lastLabel[, failName])` | 61 | tela de Fail |
| `FtCMain.instance.SetPath(path, n)` | 35 | progressão |
| `GotoMainMenu` / `ToggleMap` / `AchMain.Toggle` / `BiosMain.Toggle` | 31 / 30 / 30 / 30 | chrome |
| `AchMain.Unlock`, `NailedIt`, `ShoopClick`, `SetupGMan` | 15 / 3 / 3 / 5 | conquistas |
| `StartMusic` / `StopMusic` | 4 / 11 | loops (`hallwaychase`…) |

**Não existe AVM2 de verdade a emular.** Em FtC há 0 `KeyboardEvent`, 0 `Timer`, 0 `ENTER_FRAME`, 0 `getTimer`, 0 `Math.random`;
289 `MouseEvent.CLICK`. CtM: 3 `KeyboardEvent`, 2 `Math.random` (`PlayRandom*`); CtM2: 2 `getTimer`, 2 `Math.random`.
Portanto o motor é uma **VM de timeline orientada a dados**: cada `internal function frameN()` vira uma lista de ops
(`tools/as3_mapper.py` → JSON → `.hsp`).

### Modelo de execução (implementado em `SceneVM`)

* Frames 1-based; o script do frame N roda quando o playhead entra nele; `gotoAndPlay/Stop(label|n)` re-entra imediatamente
  e **descarta os listeners** do frame anterior (assunção: o alvo some quando a timeline salta — vide §10, lacuna 2).
* `StartScene(key)`: `sceneKeys[key]` → chave do registry (`FtCMain.as`, 22 alias) → classe (`MainFtC.as`, 111 pares). Se houve alias,
  faz `gotoAndPlay(key)` **antes do primeiro render** (o script do frame 1 não roda — reproduzido).
* Fim da timeline sem `stop()` volta ao frame 1 (loop de MovieClip).
* Tabelas lidas direto do código: `sceneKeys` (ex.: `storagesolo → FtCStorageSolo → FtC_A1_Storage`, label no frame 313).

### QTEs, timers e minigames — o que eles são aqui

Não há timer em código. Um "QTE" é uma **janela de frames** em que um botão está registrado e a timeline continua rodando;
se ninguém clica, um frame posterior executa `gotoAndPlay("no")`. Classificação feita sobre os dados (handler de clique que
não é chrome; "escolha" = o mesmo script faz `stop()`, "janela" = não faz):

| Jogo | Telas de escolha | Janelas cronometradas |
|---|---|---|
| FtC | 24 | 9 (`FtC_A2_Powerjump`, `A5_Docks`, `A5_Leaf`, `B1_Timed1`, `B2_Timed2`, …) |
| CtM | 34 | 18 |
| CtM2 | 39 | 11 |

Exemplo verificado em teste (`FtC_A2_Powerjump`): frame 97 registra `landing` (clique → `NailedIt("powerjump")` + `gotoAndPlay("yes")`,
label 162); frame 161 faz `gotoAndPlay("no")` (label 206). Janela = frames 97–160 = 64 frames = **2,67 s a 24 fps**.
Sem clique a VM termina em 206 com `nailed` vazio; com clique, em 162 com `powerjump` salvo.

## 4. Mapa de progressão de FtC (extraído de `FtCMain.as`)

Paths `a`–`e` (+`ad`). `SetPath(p,n)`: `paths[p] = max(paths[p] || 1, n)`; `mostRecentPath = p + (n-1)`; no path `c`, chegar a 9 com
o valor atual 10 vira 11. Final de cada rota (`EndingCount`): **a>7, b>7, c>4, d>7, e>5**.
(5 cenas finais chamam `MainScene.UnlockFtC(id)` e `GotoNextGame` → `mainMenu.StartCtM()`, menu externo; `EndingCount` é lido nos créditos).

Grupos de falha (ids únicos que contam por grupo) e teto do botão do mapa (`maxFails`):

| Grupo | Fails únicos | max | Grupo | Fails únicos | max |
|---|---|---|---|---|---|
| intro | dead | — | c1 | bubbleshield, cafeteriagovt, earthbend, flash | 2 |
| a1 | command, pickpocket, sprint, storage, whoopee | 3 | c2 | charles, fireescape, minicopter, snipe | 2 |
| a2 | longshot, outsec, powerjump, spring | 2 | c3 | cdown, helipad, cleft, cright, cup | 3 |
| a3 | balloon, bungee, button, security | 2 | d1 | bouncebros, distract, storage, takedown, tallguy | 3 |
| a4 | balance, bowels, helium, plungerboots | 2 | d2 | gravitor, judothrow | 2 |
| a5 | box, docks, leaf, shadozer | 2 | d3 | grenadecrossbow, grenadetaser, snipercrossbow | 3 |
| a6 | boat, dinghy, outerdocks, rocket | 2 | d4 | blendin, hats, passby, toss | 2 |
| b1 | acrobatics, hide, speedshoes, timed1 | 3 | d5 | adrenaline, captured, face, knee | 2 |
| b2 | item, timed2, toolgun, webthrow | 3 | d6 | hole, motorcycle, pilein, wayout | 2 |
| b3 | aw, fe, fnaf, grid, punchout | 3 | e1 | cell, cookie, illness, laserplane, sonic, teleporter | 4 |
| b4 | behindtruck, costume, sandwich, truck | 2 | e3 | cafeteriatoppat, drillpod, neurotoxin, undercover | 2 |
| b5 | carchase, bail, shoot | 3 | e4 | extraction, magnet, ride, slingshot | 2 |
| b6 | airbag, cliffside, surrender, warpstar | 3 | | (todos com prefixo `ftc_`) | |

(`maxFails` vem do vetor passado a `MapButton` em `ToggleMap`; ele não é igual ao número de ids do grupo — o AS usa
o maior valor alcançável na rota, não o total do grupo. Reproduzido como está.)

Total de fails únicos: `TotalUniqueFailCount = 60`. `ShowFail` com label `ftc_mlg` **não conta** (nem salva). 61 ids aparecem em
`ShowFail`; 60 contam. Ao chegar em 60 → conquista `ftc_fails`.

### Tela de Fail (`FtC_0_FailScreen`, símbolo 5980, 32 frames)

* `ShowFail(label, lastLabel)`: registra fail único + total, salva, instancia a tela com `failwordLabel=label`, `lastLabel`.
* Frame 6: escreve `failcount`/`unique`, `failLabel.gotoAndStop(label)` (o clipe 5979, 62 labels, 650 frames).
* **Frame 14: `stop()` e só aí os botões são ligados** — Retry = `SoundMixer.stopAll(); StartScene(lastLabel)`; Menu = `GotoMainMenu`;
  Map = `ToggleMap`; Ach/Bio = toggles. O motor só aceita entrada a partir do 14º tick de Fail (testado).
* Se `failwordLabel == "ftc_mlg"` o frame 1 pula para o label `mlg` (frame 21).

### Conquistas, bios, save (original)

* Achievements FtC (15 ids no código): `ftc_fails`, `ftc_nailed` (3 `NailedIt`), `ftc_bragh` (3 `ShoopClick`), `ftc_gman` (5 gmen),
  `ftc_gi`, `ftc_pd`, `ftc_ca`, `ftc_tb`, `ftc_iro`, `ftc_aeiou`, `ftc_easy`, `ftc_fnaf`, `ftc_mlg`, `ftc_waldo`, `btb_bios`.
  `AchMain.Unlock` no SWF só faz `trace("would have unlocked …")` — o desbloqueio real é do host/menu externo.
* Bios: `bios.sav`, 177 `SetupUnlocker` (chamadas em frame scripts) em FtC.
* Saves originais (AIR): `File.applicationStorageDirectory` → `ftc.sav`, `ctm.sav`, `ach.sav`, `bios.sav`. Formato: `ByteArray` de registros
  `writeUTF` (u16 BE + UTF-8) **comprimida com zlib** (`deflate()`), escrita em `*.temp` e movida (atômico).
  Registros FtC: `s_`(shoops) `n_`(nailed) `g_`(gmen) `f_`(fail único) `tfc<N>`(total) `p_<path>=<n>`. CtM: `f_`, `tfc`, `p_`, `cm_`(crewmates).
  **CtM e CtM2 gravam no MESMO `ctm.sav`** (paths `a–g` e `h–q`).

## 5. CtM e CtM2

| | CtM | CtM2 |
|---|---|---|
| Scale / fps | 1 / 24 | 1 / 24 |
| Fails únicos (`TotalUniqueFailCount`) | 164 (soma dos dois jogos) | 164 |
| ShowFail distintos no código | 88 | 77 |
| Paths | a–g (máx a8 b6 c7 d6 e8 f6 g7) | h,j,k,l,m,n,p,q (máx h6 j8 k5 l5 m7 n5 p6 q7) |
| Conquistas por final | `ctm_{a..g}ending`, `ctm_fails`, `ctm_crewmates`, `ctm_lockpick`, `ctm_pressf`, `ctm_butterfingers` | `ctm_{h,j,k,l,m,n,p,q}ending` (+`mending1/2`), `ctm_multiverse`, `ctm_potg`, `ctm_swap`, `ctm_walkthrough`, `ctm_bragh` |
| Extras de motor | `SetupCrewmate`, `PlayRandom`, `PlayIntro`, `SetSubHigh`, `PathStarted` | + `SetupWalkthrough`, `NextWalkthroughStage`, `FullFailCount`, `getTimer`/`Math.random` (voz aleatória `vis_*`, `voice_*`) |
| Ops sem mapeamento direto no pack | 108 `UNKNOWN` | 87 `UNKNOWN` |

Os `UNKNOWN` são chamadas do motor de CtM (crewmates, walkthrough, random) e caem em `VmHost::OnUnhandled`. O pack de CtM/CtM2 foi gerado
e carrega; o runtime de CtM **não** foi exercitado (só FtC tem frames baked e testes).

### Ops de FtC ainda sem implementação (lista completa, 19)

`ItAMain.instance.HasPath` ×8 (condição da cena `FtC_C2_CE`: depende do save de *Infiltrating the Airship*, fora destes SWFs),
`MainScene.instance.UnlockFtC` ×5, `FtCMain.instance.EndingCount` ×5 (créditos), `this.parent.removeChild` ×1.
Condicionais não triviais: 128 sítios em FtC (a maioria é `!this.hasEventListener(CLICK)`, guarda de duplo registro, irrelevante na VM).

## 6. Save no Xbox 360

* Formato novo `HSV1` (BE): `'HSV1' | u32 n | n × (u16 len + UTF-8) | u32 CRC-32` — **mesmos prefixos de registro** do original, mais `a_` (achievements) e `b_` (bios)
  num só arquivo. CRC verificado no load (teste: bit-flip → "crc mismatch"; arquivo lixo → estado novo, sem crash).
* Escrita atômica (`.temp` → rename), como o original.
* Destinos pedidos: `hdd1:\` e `usb0:\`. `GameConfig::saveDir` recebe o prefixo; os literais estão em
  `platform_xenon.cpp` (`kSaveRootHdd`, `kSaveRootUsb`) marcados **FILL** (barra `/` vs `\`, nome exato do mount).
* **Não implementado:** importar `ftc.sav` original (zlib/`inflate`). Exigiria um inflate; é viável (~150 linhas) e fica para depois.

## 7. Controles (XInput)

Constantes XInput (idênticas no Windows e no Xbox 360): D-Pad `0x0001–0x0008`, Start `0x0010`, A `0x1000`, B `0x2000`, X `0x4000`, Y `0x8000`,
deadzone do analógico esquerdo `7849`.

| Entrada | Menu | Jogando | Fail | Pausa/Painel |
|---|---|---|---|---|
| D-Pad / analógico E | mover | foco entre as escolhas (ordem de registro dos handlers) | — | mover |
| A | confirmar | ativar escolha em foco | **Retry** | confirmar / fechar |
| B | — | pular (`skipbutton`) ou abrir pausa | **Menu principal** | voltar |
| Start | — | pausa | — | retomar |
| X / Y | — | Conquistas (`ach`) / Mapa (`choicemap`) | Conquistas / Mapa | — |

`InputMapper`: borda de subida para botões; direção com repetição (350 ms depois 120 ms), D-Pad e analógico unificados, deadzone testada
(7000 → ignora, 9000 → dispara).
O foco é **espacial e visual**: `tools/bake_buttons.py` lê o display list do SWF, acha cada botão (retângulo) e renderiza o estado `over` do próprio clipe; o motor
move o foco para o botão mais próximo na direção pressionada e desenha a arte `over` + um colchete pulsante. Só as telas baked têm isso
(intro `9812@767`, `FtC_A1_Storage` `1112@313`); as demais caem numa lista de fallback até rodar o baker nelas.

## 8. Orçamento de memória e a decisão que falta (vetor)

Limite: 512 MB compartilhados. Medidas:

* Um frame cheio 1280×720 RGBA = 3,5 MB; em textura POT (2048×1024) = **8 MB**. O cache (`TextureCache`) é um LRU com orçamento em **bytes POT**
  (padrão 160 MB ≈ 20 frames), testado com evicção.
* FtC tem ~13,5 mil tags `ShowFrame` espalhadas pelos sprites e ~19 mil shapes; CtM tem 4,7 mil sprites. Bitmapear tudo é inviável em disco e em banda.
* Rotas possíveis (não decidida, depende de você):
  1. **Frames pré-rasterizados em vídeo/atlas comprimido** (DXT/vídeo) e streamed — mais simples, ocupa muito disco, precisa de compressor de textura do XSDK (**FILL**).
  2. **Tesselar shapes offline** (SVG já extraído) em malhas triangulares + display list por frame, desenhadas por Vulkan4Xenon — fiel e leve em RAM, exige baker de
     tesselação e extração das matrizes de `PlaceObject` (o `swf_scan.py` já lê PlaceObject; falta transformar e serializar).
* O protótipo usa a rota 0 (PNG por frame) **só** para 2172 frames, para provar o pipeline de ponta a ponta.

Orçamento de áudio: streams a 32 kHz PCM16, lidos em blocos de 32 KB (**FILL** no backend), nada residente.

## 9. Arquitetura do código (`engine/`)

```
include/ byteorder.h     Swap/ReadBE/ReadLE, PcmLe16ToHost (no-op em LE; troca bytes em BE)
         hsp_pack.h      leitor do .hsp, todo bounds-checked, sem exceções
         game_state.h    paths, fails, nailed…, SaveCodec (HSV1)
         scene_vm.h      VM de timeline + interface VmHost
         platform.h      IRenderer / IAudio / IFileSystem / PadState / InputMapper
         assets.h        FrameIndex, TextureCache (LRU em bytes POT), BitmapFont, WavStream
         game.h          menu, jogo, Fail nativo, pausa, painéis
src/     (portátil)      hsp_pack, game_state, scene_vm, input, assets, game
         platform_host   SoftRenderer, NullAudio, HostFs (dev/CI/golden frames)
         platform_xenon  FILL — ver abaixo
         main_host       driver headless com script (`hsdemo`)
tests/test_core.cpp      81 checagens
third_party/stb          stb_image / stb_image_write (domínio público; só PNG)
```

Regras seguidas: sem `#include <endian.h>` próprio (colidia com o da glibc — o header é `byteorder.h`), leituras byte a byte (sem load desalinhado),
handles via RAII, nenhuma dependência de exceção/RTTI no núcleo, `-Wall -Wextra -Wpedantic` limpo.

### Build e testes (host)

```bash
cmake -S engine -B build -DCMAKE_BUILD_TYPE=Release && cmake --build build -j
HS_ROOT=$PWD/baked/HenryFtC ./build/hstests
./build/hsdemo --root baked/HenryFtC --save /tmp/sv --out prototype_snapshots --start storagesolo \
  --script "press:A,fast:395,expect:Fail,tick:20,snap:fail,press:A,expect:Playing"
```

Big-endian (o que importa para Xenon): `powerpc-linux-gnu-g++ -std=c++20 -static` + `qemu-ppc` — 81/81 checagens e frame idêntico (SHA-256) ao de x86-64.
PowerPC 32-bit BE é um **substituto** de ordem de bytes e alinhamento, não do Xenon (PPC64, VMX128).

### Build Xenon (**FILL**, nada feito sem o SDK)

Projeto de biblioteca estática com `src/{hsp_pack,game_state,scene_vm,input,assets,game}.cpp` + `platform_xenon.cpp`, `include/` e `third_party/`.
`platform_xenon.cpp` já tem: `XenonFs` (stdio), `XenonPollPad` (`XInputGetState`). Falta, em ordem:

1. `XenonFs::List` — ou trocar por um `frames/index.bin` gerado na bake e dispensar listagem em runtime.
2. `XenonVkRenderer : IRenderer` — instância/swapchain 1280×720, um pipeline de quad texturizado (rect destino + uv + tint, blend alpha reto),
   `CreateTexture` com alocação POT e upload alinhado no canto superior esquerdo. **Nenhum símbolo de Vulkan4Xenon foi usado porque não tenho a documentação nem os headers.**
3. `IAudio` — voz de streaming; fonte = `WavStream::Read` (já entrega PCM em ordem de bytes do host).
4. Nomes dos devices (`hdd1:` / `usb0:`) e separador.
5. Loop principal a 60 Hz chamando `InputMapper::Update` + `Game::Update` + `Game::Render`.

## 10. Lacunas conhecidas (ordem de impacto)

1. **Renderização em escala** (§8) — sem decisão, só o protótipo existe.
2. **Tempo de vida dos botões**: a VM mantém um handler até o próximo `goto`/troca de cena; no Flash, o listener morre quando o `MovieClip` filho sai do display list.
   Falta extrair, por frame, quais filhos existem (`PlaceObject`/`RemoveObject`) para o `.hsp`.
3. **Retângulos dos botões**: resolvido para 2 telas por `bake_buttons.py`; falta rodar em todas as telas de escolha e nas janelas cronometradas.
4. **Clipes aninhados** (`CHILD_GOTO_*`, `SETUP_MAP_BUTTON`, mapa, bios, conquistas): ops lidas e empacotadas, VM ignora; o mapa (`FtC_0_Map`) não está implementado.
5. **Áudio**: a VM toca o stream do símbolo da cena; streams de sub-clipes e as classes `Sound` embutidas (`StartMusic`, `hallwaychase`…) precisam do mapa símbolo→classe
   (`media/symbolClass/symbolClass.csv` já extraído) — o motor registra e ignora (`OnMusic`).
6. CtM/CtM2: runtime não exercitado; `PlayRandom`, crewmates e walkthrough precisam de ops próprias.
7. Importador de `ftc.sav` zlib; conquistas/bios persistem, mas a UI de lista (Ach/Bio) é só contador.
8. Texto de `failcount` / `unique`: o clipe original tem `TextField`s que o port ainda não posiciona; o HUD do protótipo mostra os números no canto.

## 11. Reproduzir

```bash
# 1) extrair o 7z em volumes (10 partes)
7z x JogoLegal.7z.001
# 2) ffdec 22.0.2 (java -jar ffdec-cli.jar …)
ffdec -export script  extracted_assets/HenryFtC/scripts   HenryFtC.swf
ffdec -format sound:mp3_wav,text:plain,font:ttf -export sound,font,text,binaryData,image,symbolClass,movie extracted_assets/HenryFtC/media HenryFtC.swf
ffdec -export shape,morphshape extracted_assets/HenryFtC/shapes HenryFtC.swf
# 3) ferramentas do port
python3 -I tools/swf_scan.py   HenryFtC.swf extracted_assets/HenryFtC/catalog
python3 -I tools/as3_mapper.py extracted_assets/HenryFtC port_data/HenryFtC_scenes.json
python3 -I tools/pack_scenes.py extracted_assets/HenryFtC port_data/HenryFtC_scenes.json baked/HenryFtC/scenes.hsp --inc engine/include/hsp_opcodes.inc
python3 -I tools/bake_audio.py extracted_assets/HenryFtC baked/HenryFtC/audio
python3 -I tools/bake_fail_words.py extracted_assets/HenryFtC/catalog/catalog.json baked/HenryFtC/fail_words.tsv
python3 -I tools/bake_font.py /usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf baked/HenryFtC/ui --size 40
python3 -I tools/render_sprite.py HenryFtC.swf ffdec-cli.jar baked/HenryFtC/frames <symbol> --catalog extracted_assets/HenryFtC/catalog/catalog.json
```

`extracted_assets/` (2,5 GB) e `baked/*/{audio,frames}` estão no `.gitignore`; `port_data/*.json`, `baked/*/scenes.hsp`, `baked/*/ui`, `fail_words.tsv`,
`tools/`, `engine/` e `prototype_snapshots/` são o que entra no repositório.


## 12. Vulkan4Xenon / xsdk (alvo real)

Repositórios públicos: `xenosworks/vulkan4xenon` (077b5e2) e `xenosworks/xsdk` (o nome certo; `Xbox-360-SDK` é só o nome da pasta no Makefile deles). Ambos clonados e lidos.
- `engine/src/platform_xenon_vk.cpp`: `IRenderer` em Vulkan 1.0 conforme `docs/SUPPORT.md` (VK_KHR_display, swapchain B8G8R8A8 1280x720 FIFO, memória tipo 0, texturas R8G8B8A8 POT).
- `engine/src/platform_xenon.cpp`: arquivos (stdio/POSIX, `opendir`, `mkdir -p`, rename atômico), controle (`XamInputGetState`, `kernel.h`) e áudio (`xsdk_audio_*`: frames de 256 amostras x 6 canais, 48 kHz, float; mixer de 6 vozes, reamostragem linear 32 -> 48 kHz).
- `engine/src/main_xenon.cpp`: `main(void)`. Caminhos: dados em `game:/HenryFtC`, saves em `hdd:/HenryStickmin` (`usb0:` alternativo), nomes do `docs/GUIDE.md` do xsdk. Sem `xsdk_splash_show`: o `vkCreateDevice` já mostra o logo do vulkan4xenon.
- `engine/shaders/sprite.{vert,frag}` + `engine/Makefile.xenon` (`make shaders` roda o `build_shaders.py`; precisa de xost + glslang).
- Verificado: sintaxe contra os headers reais do xsdk e do vulkan4xenon. **Não** compilado com a toolchain `powerpc-xsdk-elf`, não linkado, não executado em console.
- Limite de áudio: cada stream é carregado inteiro na memória ao tocar (maior FtC: 7,7 MB).


## 13. `Henry.swf` (launcher + 4 jogos que faltavam)

`Henry.7z.001-.004` -> `Henry.swf` (122 MB, v32, 24 fps, 1280x720, 5610 sprites, 2064 símbolos, 342 streams MP3, 111 sons, 2076 classes AS3). Classe raiz `com.innersloth.henry.Main`.
É o **executável da coletânea inteira**: carrega `HenryFtC.swf`, `HenryCtM.swf` e `HenryCtM2.swf` (os que já tínhamos) e contém tudo o mais.

| Parte | Conteúdo no `Henry.swf` | Estado no port |
|---|---|---|
| Título + menu principal | `Titlescreen` (clique -> `exittrans`), `menu_MainMenu` (carrossel de 6 jogos: `btb etp std ita ftc ctm`, setas, `gameButtons`, `borders`, `bgs` com `transL/transR/loop`, `options`, `deleteConfirm`, `fullConfirm`, atalhos Fails/Ach/Bios), `MainScene` (desbloqueio, `PlayGame`, `skipIntro`, `settings.txt` com `subs=` e `fullscreen=`, `main.sav`) | **não portado** (o menu atual é provisório) |
| BtB (Breaking the Bank) | 23 cenas | não portado |
| EtP (Escaping the Prison) | 54 cenas (30 fps) | não portado |
| StD (Stealing the Diamond) | 69 cenas (30 fps) | não portado |
| ItA (Infiltrating the Airship) | 100 cenas (24 fps) | não portado |
| Bios / Conquistas | `BioScreen`, `BioUnlock`, `AchievementScreen` (227 `BIO_*`, 20 `AchBu`, 20 `Biosbut`) | não portado |

Gerado e versionado: `port_data/Henry_scenes.json` (1918 classes, 0 erros de parse) e `baked/Henry/scenes.hsp` (1892 cenas, 198 KB).
Ainda não: tabela `obj.X = Classe` de cada `StartXxx` do `Main.as` (vira aliases/registry no pack), áudio e frames baked.
Callees sem opcode (308 usos): `EtPMain.SetupMapButton` 57, `StDMain.SetupPainting` 50, `BiosMain.GotoSubPage/GotoGamePage/SetupHeader/CardState` 30, `MainScene.*` (`SetMenuUnlockedFrame`, `SetupBg`, `ScrollBackground`, `PlayGame`, `UpdateBorder`, ...) ~50, `ItAMain.SetBiggoronStage` 9, `EtPMain.SetupDonut` 6, `EndingCount` 10, `Mouse.show` 4.

### 13.1 Título e menu originais (feito)

`tools/bake_layers.py` compõe um sprite de UI num estado escolhido: renderiza cada filho nomeado no frame/label pedido (o que `MainScene` faz com `gotoAndStop(label)`), posicionado pela matriz acumulada do display list, e compõe por profundidade. Saída: `baked/Henry/frames/900001/1..6.png` (menu com cada jogo selecionado: btb etp std ita ftc ctm) e `baked/Henry/frames/32325/1..137.png` (`Titlescreen`, 137 frames: logo InnerSloth, título, "Press Start", `exittrans` a partir do 106).
Motor: `Mode::Title` (para no frame 76 até confirmar, toca 106..137) e `Mode::MainMenu` (carrossel esquerda/direita, cima/baixo alterna PLAY / Skip Intro, A confirma, X = Skip Intro). Só FtC é jogável; os outros mostram aviso. Uso: `hsdemo --root baked/HenryFtC --ui baked/Henry ...`.
Pendentes do menu: animação de transição entre jogos (`bgs`: transR/transL), estado `over` dos botões, opções (legendas/tela cheia/apagar dados), Fails/Conquistas/Bios do launcher, bloqueio por progresso.

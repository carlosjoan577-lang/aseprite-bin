# PORT_ARCHITECTURE: The Henry Stickmin Collection no Xbox 360 (Xenon)

Compilar e rodar: `README_XENON.md`. Aqui: como funciona, o que foi verificado e o que não foi.

## 0. Ideia central

O bytecode ABC original dos 4 SWFs (`Henry`, `HenryFtC`, `HenryCtM`, `HenryCtM2`) é **executado**, não reescrito. Launcher, escolhas, mapas,
bios, conquistas, minigames e saves são o código do jogo, rodando num interpretador AVM2 sobre um runtime Flash mínimo.

```
code.hac ──> avm.cpp / avm_core.cpp ──> flash_api.cpp + flashplayer.cpp (display list, eventos, texto, som)
timeline.htl, shapes.hvg, glyphs.hvg, images ──┘          │ BuildDrawList -> [DrawCmd]
                                                           ├─> vkdraw.cpp   GPU (vulkan4xenon; lavapipe no PC)
                                                           └─> raster.cpp   referência por software (PC)
controle ──> frontend.cpp (cursor virtual, salto entre objetos, skip, pausa)
audio/*.wav (IMA ADPCM) ──> mixer.cpp ──> platform_xenon.cpp (xsdk_audio, 48 kHz)
```

| Arquivo | Papel |
|---|---|
| `src/vkdraw.cpp` | vértice de 8 bytes, índices de 16 bits, ~1 draw por forma; máscaras em bits de stencil; filtros (blur, glow, sombra, matriz de cor) em camadas com cache; malhas com LRU de 72 MB, camadas 24 MB; MSAA 4x com queda para 1 amostra acima de 1500 draws |
| `src/mixer.cpp` | 24 vozes em streaming, uns 2 s à frente cada; leitura numa thread, mistura em outra |
| `src/streaming.cpp` | tira o disco da thread do jogo: `ShapeLoader` lê as formas 1 s antes de aparecerem, `SaveBehindFs` grava os saves depois |
| `src/frontend.cpp` | tudo que é do controle, igual no PC e no console |
| `src/platform_xenon*.cpp`, `src/main_xenon.cpp` | arquivos, controle, som, swapchain, laço principal |
| `src/main_pad.cpp` (`hspad`) | ensaio do console no PC: controle roteirizado a 60 Hz, GPU e som gravados em mp4 |
| `src/main_player.cpp` (`hsplayer`) | teste por passos, capturas, comparação GPU x software (`vkcmp:`) |

Dados big-endian, lidos byte a byte. Sem exceções nem RTTI no que vai para o console.

## Verificação

Feito no PC (x86-64), salvo indicação:

| O quê | Resultado |
|---|---|
| 589 cenas registradas, cada uma forçada por até 900 ticks | sem erro de script, exceto `EtPMap` forçada fora de contexto; pelo botão real o mapa abre sem erro |
| Exploração automática por cliques, 6 jogos, várias sementes | 0 erros, 0 becos sem saída nas sementes finais; nem toda ramificação foi alcançada por cliques |
| Imagem contra o ffdec (diferença média, de 255) | BtB 0,32; EtP 1,62; StD 0,41; ItA 1,03; FtC 0,41; CtM 0,75; CtM2 0,58, em 12 a 24 quadros por jogo |
| 235 textos estáticos contra o ffdec | todos comparados; restam diferenças de suavização, piores casos conferidos a olho |
| GPU (Vulkan por software, camada de validação ligada) contra a referência | pior média 1,08 de 255 nas cenas sorteadas |
| Mixer contra o ffmpeg | amostras iguais; os últimos 30 samples de um arquivo diferem |
| PowerPC 32-bit big-endian sob qemu | mesmos alvos e mesma imagem (1 pixel, 2 níveis) na cena testada; 142 MB de heap |

**Não verificado:** compilação e link com o toolchain do xsdk (só a sintaxe de `platform_xenon*.cpp` e `main_xenon.cpp` contra os headers reais);
execução num console; velocidade, uso de GPU e leitura de disco no hardware. Vídeos do jogo original não foram comparados quadro a quadro.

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

## 5. Reproduzir os dados

```bash
for g in Henry HenryFtC HenryCtM HenryCtM2; do
  python3 -I tools/bake_code.py   $g.swf baked/$g             # code.hac, glyphs.hvg, audio/
  python3 -I tools/bake_shapes.py $g.swf baked/$g/shapes.hvg -j 2
  python3 -I tools/swf_timeline.py $g.swf /tmp/$g.json && python3 -I tools/pack_timeline.py /tmp/$g.json baked/$g/timeline.htl
  python3 -I tools/bake_images.py $g.swf baked/$g/images
done
python3 tools/bake_fallback_font.py LiberationSans-Regular.ttf LiberationSans-Bold.ttf baked/common
python3 tools/bake_pointer.py baked/common
python3 tools/bake_lang.py <inglês> baked "es=Español=<pasta>" ...   # legendas; ver o topo do script
python3 tools/bake_art.py Henry.rpatch Henry.swf baked/lang/ru/art/Henry --skip 32315   # fracassos e bios; 32315 é o céu do título
tools/pack_data.sh henry_data.7z     # antes, tools/pack_shapes.py encolhe shapes.hvg e timeline.htl
```

**Tamanho.** `bake_shapes.py` escreve a versão 2 do pacote (2,18 GB nos quatro SWFs); `pack_shapes.py` a converte na versão 3 (0,46 GB) sem mudar
nenhuma coordenada: formas vizinhas no arquivo dividem um bloco de 64 KB, listas repetidas ficam uma vez só, vértices e índices viram diferenças
em planos de bytes, e o bloco é comprimido (deflate). Cada bloco é aberto de novo e comparado ao gravar; as 143 136 formas foram comparadas também pelo motor. O motor lê
as duas versões. `ShapePack` guarda os últimos 24 blocos abertos por pacote. Com o disco simulado de "Correções após os testes em console", o pior corte de cena foi de 584 para 502 ms.

## 6. Testes no PC

```bash
cmake -S engine -B build -DV4X=$HOME/vulkan4xenon && cmake --build build -j && ctest --test-dir build --output-on-failure
```

## Correções após os testes em console

| Relato | Causa | Correção |
|---|---|---|
| Barra dos tripulantes não sai da tela | `CtMMain.StartScene` dá `stop()` em todos os filhos, a barra inclusive; se a cena troca durante a animação, ela congela (o código do original faz o mesmo) | só os quadros da própria barra podem pará-la |
| Travadas nos capítulos finais | formas lidas do disco na thread do jogo, uma por vez, no quadro em que aparecem; o cache inteiro era descartado ao passar de 8 MB | leitura antecipada em outra thread, lotes por posição no arquivo, cache LRU de 16 MB, avisos sempre na memória |
| Som e imagem fora de sincronia | depois de uma parada a imagem perdia tempo e o som não | o som espera se o jogo para por mais de 0,15 s; a trilha da cena é o relógio da imagem |
| Número de dois dígitos quebrado na folha de resultados ("1" numa linha, "0" na outra) | cinco campos usam fontes que o SWF traz sem métricas; a conversão chutava 0,6 em por dígito e 0,8 de altura, e "10" ficava 2 % mais largo que o campo | métricas reais em `bake_code.py`; e uma palavra ou número sem ponto de quebra nunca é partido |
| Ligar as legendas travaria o jogo | `String.indexOf` ignorava a posição inicial: o leitor de legendas dos jogos não saía do lugar | corrigido; índices de texto UTF-8 em tempo linear |
| No menu principal só BtB e EtP aceitavam clique | os outros botões mudavam de quadro antes de o script do quadro 1 ligar o clique | `DoGoto` roda também os scripts pendentes do resto da árvore (achado e corrigido na versão que compila o `.xex`) |
| Parada na câmera de segurança do EtP | cada quadro da estática criava uma textura de 3,6 MB que nunca saía | `VkDrawer::Reclaim`: imagens até 12 MB, tamanhos de camada sem uso por 120 quadros saem, falha de alocação é desfeita (idem) |
| Travada ao coletar bios | dois saves gravados na thread do jogo, mais a leitura da arte do aviso | saves em segundo plano, uma gravação só |

Medido no PC com um disco simulado de 12 ms por leitura e 20 MB/s e 100 ms por gravação, 18 cenas de cada um dos três últimos
capítulos (quadros acima de 62 ms, antes → depois): no meio da cena 171 → 6 de 12798; ao coletar bio 25 → 0 de 54; na troca de cena
47 → 37 de 108 (as formas do primeiro quadro ainda são lidas na hora). Não medido no console.

## Idiomas das legendas

`baked/lang/languages.txt` lista os idiomas (`código=Nome`, na ordem do menu); `baked/lang/<código>/` tem `btb etp std ita ftc ctm.txt` e,
se o idioma usa letras que `common/` não tem, `font.hac` + `glyphs.hvg` só com essas letras. Os jogos continuam pedindo `ctm_english.txt`;
`Player::MapFile` entrega o arquivo do idioma atual. LB/RB chamam `SetLanguage`, que refaz `LoadSubs` do jogo aberto e grava
`language.txt` junto dos saves. Sem `baked/lang` tudo funciona como antes. Chinês quebra linha entre caracteres; a quarta linha empurra
o bloco para cima.

O menu de idioma (`Frontend::OpenMenu`) aparece antes do primeiro quadro do jogo (`main_xenon.cpp`; no PC, `hspad --menu`) e com R3 ou L3
durante ele, com imagem e som parados. As palavras vêm de `lang/menu.txt` (`código|título|sem legendas|escolher|confirmar|voltar|dica|exemplo`)
e `lang/menu/` tem as letras de todos os idiomas ao mesmo tempo. "Sem legendas" é a opção original do jogo (`MainScene.subs = "none"`).
Ao trocar, a fala que está na tela muda junto. `tools/lang_extra/<código>.txt` tem as falas escritas para este port, usadas só onde a
tradução não tem a linha ou a deixou em inglês; com elas, os dez idiomas têm as 1492 falas.

**Textos desenhados.** Frases de fracasso, bios e panfletos não são legenda: são formas dentro dos SWFs. `baked/lang/<código>/art/<SWF>.hvg` traz as
formas refeitas de um idioma, com os mesmos ids; `Lib::For(id)` entrega a refeita quando existe e as legendas estão ligadas. O clique continua a usar a
forma original. `tools/bake_art.py` as tira de um mod `.rpatch` (que troca cada texto por um bitmap) e contorna as letras de volta em polígonos: 1210
bitmaps de 750 Mpixels viram 7,6 MB de formas; só 8 desenhos coloridos ficam em PNG (`art/<SWF>/`). Hoje só o russo tem; `HenryCtM2` não tem.

As traduções são de fãs e não ficam neste repositório: `tools/bake_lang.py` e `tools/bake_art.py` as convertem; o primeiro recusa as incompletas.

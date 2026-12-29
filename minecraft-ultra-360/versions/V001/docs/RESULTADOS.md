# Resultados dos testes da V001

XEX testado: `ultra360_v001.xex`, SHA-256 `22486a44e979b38c92f3b39069989ab6513fcfae50cded1b95e7b863a8136c2f`. Duas montagens seguidas geraram o mesmo arquivo, byte a byte.

## Critérios de aceitação

| Critério | Estado |
| --- | --- |
| XEX gerado só com ferramentas próprias, hash registrado | PASSOU |
| Abre no Xenia, mostra a interface e responde ao controle | PASSOU (XENIA_TESTED) |
| Programa Java convertido dá o mesmo resultado do Java real dentro do XEX | PASSOU, 300 de 300 |
| Abre no Xbox 360 | PASSOU (REAL_XBOX_TESTED): em 29/12/2026 Ele confirmou que funcionou no console. Sem registro nem fotos; cada teste interno não foi relatado à parte |

## Xenia (`results/xenia/`)

Xenia Canary, commit `9f27f985`, em Linux com placa de vídeo emulada por software. O emulador tem um ajuste local só para teste: soltar teclas do teclado e respostas de rede e de telas do sistema. O controle foi simulado pelo teclado do Xenia.

| Teste | Resultado |
| --- | --- |
| Abre e desenha pela fila da GPU | PASSOU |
| Testes internos do XEX, rodadas 1 e 2 | PASSOU, 0 falhas |
| 300 valores do registro comparados com o Java real fora do XEX | PASSOU |
| Analógico, direcional e botão A | PASSOU |
| Botão A repete os testes | PASSOU |
| BACK + START sai | PASSOU |
| Registro gravado em arquivo | PASSOU |
| Sem controle e com pasta só de leitura | PASSOU: "AVISO" no registro, 0 falhas |
| Resistência: repetir até perto do limite de memória | PASSOU: 37 rodadas, 0 falhas; recusa a seguinte e continua rodando |

Só o analógico para a direita e para baixo, o direcional para a direita, A, BACK e START foram apertados. Os outros botões usam o mesmo código, sem teste próprio.

Imagens: `1_inicio`, `2_analogico`, `3_botao_a`, `4_rodada_2`, `5_direcional`.

## PC (`results/host/`)

| Teste | Resultado |
| --- | --- |
| `tests/umr.sh`: Java 8, 17 e 21 em x86 e PowerPC emulado, com e sem os ganchos do coletor | PASSOU: 120 verificações, 0 falhas |
| `tests/plataforma.sh`: `floor`, `fmod`, `memmove`, `memset` e ordem dos pontos da tela | PASSOU |
| `tools/xex.py confere`: todos os resumos SHA-1 refeitos | PASSOU |

## Regressão (`results/regressao/`)

| Teste | Resultado |
| --- | --- |
| Conversor da Fase 0 (`mod_runtime/tests/rodar.sh`) | PASSOU: Java 8, 17 e 21, x86 e PowerPC, 300 iguais em cada |
| WebAssembly, V8 x PowerPC emulado | PASSOU: 139.739 bytes de chamadas idênticos |
| Horizon Core em PowerPC emulado | 422 passaram, 0 falharam, 12 ignorados (cópia local com `AtomicU64` trocado, como na Fase 0) |
| FNaF Universe pelo conversor da V001 | Converte e compila: 497 classes, 2267 métodos, 0 sem suporte, 311 funções externas. Ainda não liga nem roda. |
| Bookworm pelo conversor da V001 | Converte e compila: 30 classes, 142 métodos, 0 sem suporte, 177 funções externas. Ainda não liga nem roda. |

A Fase 0 registrou 312 funções externas no FNaF. Medidos de novo hoje, o conversor da Fase 0 e o da V001 dão os dois 311, com relatórios iguais. A origem do 312 anterior não foi identificada.

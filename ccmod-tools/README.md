# ccmod-tools: mods Forge 1.12.x no ConsoleCraft (Xbox 360)

O console não roda Java. O mod é executado uma vez no computador, vira dados nativos (`.ccm` + WAV), e um código PowerPC
injetado no executável registra e desenha tudo com as funções do próprio jogo.

| Pasta | Função |
|---|---|
| `baker/` | Executa o mod Forge 1.12.x no computador e grava blocos, itens, entidades, animações e sons |
| `converter/` | Transforma essa gravação em `.ccm` (malha só com faces visíveis, um atlas por modelo, ossos em forma fechada) |
| `inject/` | Código C para PowerPC, montador (`build.py`), recompositor de XEX (`xex.py`) e interpretador PowerPC de teste (`ppc.c`, `emu.py`) |
| `menu/` | Gera as imagens da tela inicial e do painel Mods a partir de uma captura 16:9 |
| `test/` | Testes que rodam o executável remendado no interpretador |
| `tools/` | Utilitários de XEX, PDB e classes |

## Montagem

```sh
python3 inject/xex.py extrai Minecraft.Client.xex jogo.pe
python3 inject/build.py jogo.pe novo.pe --dir obj        # clang-18 e lld-18
python3 inject/xex.py monta Minecraft.Client.xex novo.pe saida.xex
```

`xex.py` exige `pycryptodome`. Ele refaz os SHA-1 de página e de cabeçalho; a assinatura RSA fica a antiga, então o arquivo
só abre em console destravado, devkit ou emulador.

## No console

- `mods/<nome>.ccm`: um arquivo por mod. Sons ficam no caminho gravado dentro dele (`mods/fnaf/*.wav`).
- `mods/ativados.txt`: nomes ligados, um por linha. Sem o arquivo, todo mod fica desligado. O painel **Mods** grava esse arquivo.
- Limites: 8 mods ligados, 56 tipos de criatura ao todo, 256 eventos de som, 14 MB de modelos na memória de vídeo (pico 28 MB).

## Injeção

Código em `0x83b44000` (fim de `.text`) e dados em `0x83cea400` (fim de `.data`), em folgas zeradas. Não use `.reloc`: ali o XEX guarda o recurso `media`, e alterá-lo impede o jogo de abrir. Os ganchos são
declarados no topo de cada `.c` com `//@`. A tabela de criaturas do jogo (48 vagas) foi movida para `0x85ba4218` com 56.
Todos os endereços valem só para o build recebido; `build.py` confere os pontos de `bl` e da tabela de criaturas antes de trocar.

## O que os testes cobrem

`test/` roda com o diretório de trabalho apontando para uma pasta com `new.pe`, `pdb/`, `obj/`, `ccm/`, `gui/` e `disco/`.
Verificam registro, colisão, colocação, desenho comparado ao conversor, criação das criaturas, regra de dia/noite, sons, aba
criativa e menu. Não simulam GPU, áudio nem uma partida inteira. No Xenia, o XEX com este layout abriu o menu e entrou em um mundo com o FNaF ligado; blocos e criaturas do mod não foram vistos na tela. g8, g9 e g10 não foram refeitos com este layout. **Nada deste layout foi executado em console real.** Trabalho parado.

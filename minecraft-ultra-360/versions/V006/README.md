# V006 — mundo e blocos

Reúne as etapas V004, V005 e V006 do plano. **Estado: XENIA_TESTED e REGRESSION_PASSED. Não testada no console.**

XEX: `out/ultra360_v006.xex`, SHA-256 `5964e5576684687f9ddf00b1b1a638e2d3484e6264beae4a09fdb9ef269328d6`.

![Floresta com as texturas do projeto](results/xenia/movimento.png)

## O que faz

- Terreno por semente: 12 biomas, cavernas, minérios, árvores e plantas. O ruído e o sorteio são do Horizon; as regras do terreno são nossas, então a mesma semente não dá o mundo do Minecraft.
- Blocos com os números da 1.12.2 (`número << 4 | variante`), para os mods Forge.
- Luz do sol e dos blocos, sombra nos cantos, névoa, sol, lua e noite.
- Andar, correr, pular, nadar, subir escada, agachar na beirada; quebrar no tempo da 1.12.2 e colocar blocos; areia, água e lava.
- O mundo salva sozinho em duas vagas (`ultra360_mundo_a.sav` e `_b`), só com o que o jogador mudou.

## Controles do mundo

Analógicos andam e olham. A pula, RT quebra, LT coloca, LB/RB trocam o bloco, LS corre, RS agacha. START troca de tela, BACK + START sai.

## Texturas

O XEX leva texturas desenhadas pelo projeto (`tools/texturas.py`). Se houver `ultra360_texturas.bin` ao lado dele, usa o pacote. `tools/pacote_texturas.py` cria o pacote a partir do client.jar do jogador ou da pasta `JavaVanilla`. Esse arquivo contém arte da Mojang: é pessoal e não entra no repositório.

## Medidas no Xenia (desenho feito pelo processador do PC, não vale como velocidade do console)

515 malhas e 13,2 MiB na memória da GPU, 22 MiB no jogo, raio de 6 chunks.

## Limites

- Sem inventário, itens, criaturas, som ou menu final. A barra mostra só o lugar escolhido, sem o desenho do bloco.
- Sem mods: a runtime está no XEX, mas ainda não conversa com o mundo.
- Quebrar com a mão não respeita ferramenta; nada cai no chão.

## Repetir

`./montar.sh`; `tests/jogo.sh`, `tests/umr.sh`, `tests/plataforma.sh`, `tests/pacote.py`, `tests/xenia.sh XENIA PASTA 110`.

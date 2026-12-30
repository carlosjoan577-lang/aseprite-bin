# V008 — itens, inventário e barra do Java

Junta itens, inventário, fabricação e sobrevivência ao mundo da V007. **Estado: XENIA_TESTED e REGRESSION_PASSED. Não testada no console.**

XEX: `out/ultra360_v008.xex`, SHA-256 `587ad40e15a765f368169955cb26034c87fd496af1b55c788ab7af91b609e411`.

![Mochila com as texturas do projeto](results/xenia/mochila.png)

## O que mudou da V007

- **Tela:** barra, vaga escolhida, corações, fome, armadura, fôlego, experiência, mira, nome do item, quantidade e gasto nas posições do Java 1.12.2, ampliadas 3 vezes. Blocos aparecem em 3D nas vagas.
- **Janelas:** mochila, bancada, fornalha e baú. Fabricação de 2x2 e 3x3 e armadura.
- **Mão:** bloco ou item com espessura, balanço ao bater e ao andar, braço quando está vazia.
- **Itens no chão:** caem, giram, juntam-se, são recolhidos e somem depois de 5 minutos.
- **Sobrevivência:** vida, fome, cansaço, cura, queda, afogamento, fogo, lava, cacto, morte e renascimento. As ferramentas mudam o tempo de quebra, decidem o que cai e se gastam.
- **Usar:** comer, enxada, sementes, farinha de osso, isqueiro, balde e cama.
- **Natureza:** trigo, mudas, cana e cacto crescem; a grama se espalha; folha sem tronco cai.
- **Nuvens** a 128 blocos.
- O mundo salvo guarda mochila, armadura, baús, fornalhas, vida e lugar de nascer. Itens soltos no chão não são salvos.
- O tempo de carga não conta mais como tempo de jogo; antes, uma carga longa fazia perder ticks.

## Controles

| Botão | No mundo | Com uma janela aberta |
|---|---|---|
| A | pula, renasce | pega ou coloca tudo |
| X | | pega metade ou coloca um |
| Y | abre a mochila | manda para o outro lado |
| B | | fecha |
| RT / LT | quebra / usa e coloca | |
| LB / RB | troca o item da mão | |
| Direcional | baixo larga um item | escolhe a vaga |
| Analógicos | anda e olha | o esquerdo escolhe a vaga |
| LS / RS | corre / agacha | |
| BACK | mostra as medidas de desempenho | |

START troca de tela, BACK + START sai.

## Texturas

O XEX leva atlas, interface, letras e nuvens desenhados pelo projeto (`tools/texturas.py`, `tools/interface.py`). Se houver `ultra360_texturas.bin` ao lado dele, usa o pacote. `tools/pacote_texturas.py` cria o pacote a partir do client.jar do jogador ou da pasta `JavaVanilla`; a interface vem da pasta vizinha `1_2_2`. O pacote contém arte da Mojang: é pessoal e não entra no repositório. O formato mudou para `UTX2`; pacotes da V007 são recusados e o jogo usa as texturas próprias.

## Limites

- Sem criaturas, som, explosões ou menu final. A TNT é só um bloco.
- O boneco da mochila e o braço são provisórios; a pele entra com as criaturas.
- A mochila não tem segunda mão, livro de receitas, encantamento nem baú duplo.
- Deitar na cama à noite pula direto para o dia.
- A folha de bétula usa a textura do carvalho: a pasta `JavaVanilla` não tem a de bétula.
- Sem mods: a runtime está no XEX, mas ainda não conversa com o mundo.
- A velocidade no console não foi medida; a do Xenia não vale, porque ali o processador do PC faz o desenho.

## Repetir

`./montar.sh`; `tests/jogo.sh`, `tests/umr.sh`, `tests/plataforma.sh`, `tests/pacote.py`, `tests/xenia.sh XENIA PASTA 90`.

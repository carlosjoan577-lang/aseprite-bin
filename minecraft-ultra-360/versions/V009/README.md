# V009 — criaturas e menu

Põe criaturas no mundo da V008 e troca as quatro telas técnicas pelo menu pedido. **Estado: XENIA_TESTED e REGRESSION_PASSED. Não testada no console.**

XEX: `out/ultra360_v009.xex`, SHA-256 `ec27d4d2bc42e43b62187e34b01db1dcd3c08d6d68202fd5dbe1213979ec9f9b`.

![Menu com as texturas do projeto](results/xenia/menu.png)

## O que mudou da V008

- **Menu:** Jogar, Servidores, Mods, Conquistas, Ajuda e Opções, Amigos, Sair do Jogo e Skins. O fundo é um campo de cerejeiras desenhado pelo próprio jogo.
- **Mundos:** três vagas, com modo, dificuldade e semente; apagar pede confirmação. O mundo da V008 aparece na vaga 1.
- **Mods:** lista com os mods conhecidos, sempre desligados no começo. FNaF Universe e Bookworm aparecem como "ainda não incluído" e não ligam.
- **Pausa** no START e 12 conquistas com aviso na tela.
- **Criaturas:** ovelha, vaca, porco, galinha, zumbi, esqueleto, creeper e aranha. Andam por caminho, perseguem, atiram, explodem, procriam, dão lã e leite, queimam de dia e são salvas com o mundo.
- **TNT, flechas e partículas.** Isqueiro acende a TNT; a explosão abre cratera e faz o controle vibrar.
- **Jogador:** pele no braço, na mochila e em terceira pessoa (BACK), com armadura e item na mão. Quatro peles.
- **Blocos novos:** tronco, folhas e tábuas de cerejeira e pétalas. Números de 500 em diante são dos blocos que a 1.12.2 não tem.

Correções pedidas depois das fotos:

- Baú com o modelo do Java: tampa, caixote e fecho.
- No inventário, escadas e cercas giram 135° e fornalha, baú e abóbora mostram a frente, como no Java.
- Cerejeira, pétalas e baú usam as texturas do pacote do jogador.

## Controles

Os da V008, com três diferenças: START pausa, BACK muda a visão e as medidas de desempenho ligam em Ajuda e Opções. BACK + START sai. No menu, A escolhe, B volta e Y apaga um mundo. No teste do controle, segure B para voltar.

## Texturas

O formato do pacote mudou para `UTX3`: pacotes da V008 são recusados e o jogo usa as texturas próprias. Refaça com `tools/pacote_texturas.py`. As peles e o baú saem da pasta `1_2_2`, ao lado de `JavaVanilla`; com o client.jar, ficam os do projeto. O pacote é pessoal e não entra no repositório.

## Limites

- Sem som, rede ou mods funcionando.
- As pétalas ficam a 1/16 do chão, sem os cabinhos verdes do Java.
- Cerejeira só existe no campo do menu; o gerador de mundo ainda não tem esse bioma.
- As folhas de cerejeira não caem quando o tronco some. Baú duplo não existe.
- O corpo do jogador gira junto com a cabeça; no Java ele atrasa.
- Durante a carga de um mundo houve um quadro de cerca de 1 s no Xenia. A velocidade no console não foi medida.

## Repetir

`./montar.sh`; `tests/jogo.sh`, `tests/umr.sh`, `tests/plataforma.sh`, `tests/pacote.py`, `tests/xenia.sh XENIA PASTA 100`.

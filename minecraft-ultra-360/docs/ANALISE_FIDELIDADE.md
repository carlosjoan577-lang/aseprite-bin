# V016 comparada ao Minecraft Java 26.4.1 — 30/12/2026
Fontes: listas oficiais da 26.4.1 (itens, receitas, idioma pt_br, biomas, estruturas, encantamentos, progressos) em mcasset.cloud; do nosso lado, o catálogo criativo, as receitas e o código da V016. Os itens foram casados por nome em português e conferidos por tradução; pode haver erro de poucas unidades.

## Números
| Área | Temos | Java 26.4.1 |
|---|---|---|
| Itens e blocos, sem ovos | 884 | 1597 (23 são técnicos, de operador) |
| Criaturas com ovo de geração | 85 | 89 |
| Biomas da superfície | 39 | 52 |
| Biomas de caverna | 5 | 5 |
| Dimensões | 1 | 3 |
| Tipos de receita | 626 de bancada, 83 de fornalha | 1815 arquivos (382 de cortador de pedra, 70 de cozimento) |
| Estruturas | 0 (só salas de monstros e geodos) | 51 variantes |
| Encantamentos | 0 | 43 |
| Efeitos | 5 (regeneração, veneno, fome, resistência ao fogo, corações dourados) | 41 |
| Conquistas | 12 | 127 |

## Fiel ou próximo
Física do jogador, vida, fome e experiência; arco, golpe carregado e crítico; redstone completa; plantio, criação de animais e doma; água e lava; luz; forma do terreno, subsolo, minérios por altura e cavernas; 85 criaturas com modelo, animação e metas do jogo; Sodium (menu) e terreno distante.

## Existe, mas incompleto
- Mesa de encantamentos, bigorna e sinalizador são só blocos: não abrem nada.
- Aldeão não troca. Cavalo anda sem sela. Efeitos das criaturas não atingem o jogador.
- Oceanos sem alga, grama marinha nem recife de coral: os blocos de coral só estão no criativo.
- Dormir pula a noite sem conferir monstros por perto.
- A moldura do portal do Fim aceita olhos, mas nenhum portal abre.
- Cerca de 250 nomes diferem da tradução oficial (por exemplo, "Ardósia profunda").
- Cobre não oxida sozinho e não tem versão encerada.
- A mesma semente não dá o mapa do Java.
- Servidores e Amigos são telas vazias.

## Falta inteiro
- **Clima:** chuva, neve caindo, trovoada e raio.
- **Combate:** escudo, besta, tridente, lança, maça, golpe em área, flechas com efeito.
- **Poções e encantamentos:** suporte, poções, livros, 43 encantamentos, amuleto da imortalidade.
- **Transporte e exploração:** barcos, carrinhos, élitro, pesca, mapas, bússola, relógio, luneta, sela, guia.
- **Estruturas:** aldeias, minas, templos, naufrágios, monumento, mansão, fortaleza, cidade antiga, câmaras de desafio, ruínas, postos, acampamentos.
- **Nether e Fim:** dimensões, 10 biomas, dragão e Wither. Também faltam o guardião ancião e a lhama do vendedor.
- **Biomas (13):** manguezal, jardim pálido, ilha de cogumelos, picos de gelo, floresta salpicada (choupo), girassóis, bambuzal, ermo erodido, colinas de cascalho, a segunda taiga antiga e os oceanos profundos frio, gelado e tépido.
- **Blocos e itens (715):** 190 coloridos (velas, estandartes, caixas de shulker, almofadas, concreto em pó, lajes e escadas de lã e concreto), 119 de madeira (placas, barcos, botões, placas de pressão, estantes, cascas), 101 de cobre, 42 cacos e moldes, 24 discos, 18 mapas, 23 técnicos e 198 variados.

## Condições técnicas
- O atlas de blocos (1335 células) está cheio: qualquer família nova de blocos exige aumentá-lo antes.
- Nether e Fim pedem mundos separados no arquivo salvo e na geração.
- Encantamentos e poções pedem dados extras por item; hoje um item é só número, dano e quantidade.
- Terreno distante: o que está atrás dos morros ainda é desenhado. Cortar isso é a otimização de quem está no chão; fica para depois da medida no console.

## Ordem proposta
1. **V017, base e sobrevivência:** atlas maior, dados extras por item, clima, oceanos vivos, escudo, barcos, placas, nomes oficiais e o acerto das pendências pequenas.
2. **V018, magia:** encantamentos, bigorna, poções e efeitos.
3. **V019, estruturas:** aldeias com trocas, minas, templos, naufrágios, fortaleza e câmaras; baús com os saques oficiais.
4. **V020, Nether; V021, Fim.**
5. Famílias decorativas e biomas que faltam entram aos poucos em cada versão.
A otimização entra antes da etapa 1 se a medida no console ficar abaixo de 60 quadros.

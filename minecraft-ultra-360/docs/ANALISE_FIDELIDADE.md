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

---

# Mecânicas: código da V016 contra o Java

Método: leitura do código da V016 e comparação com as páginas da minecraft.wiki em 30/12/2026 (Damage, Armor, Melee attack, Food, Bed, Explosion, Experience, Smelting, Hoe, Phantom, Mob spawning e a página de cada criatura). Nada foi alterado no jogo e nada foi medido jogando. Itens com (†) vêm do conhecimento da versão Java e não de um trecho conferido na wiki.

## Confere

- Vida máxima das criaturas: sem divergência nas 85 (nos cavalos, burros, mulas e lhamas a média do Java, sem o sorteio individual de 15 a 30).
- Recarga do golpe, crítico de 1,5 e limite de 0,9 de carga; dano e velocidade de espada, machado, picareta e pá (†).
- Dano por dificuldade no jogador; explosão do creeper com máximo de 43 no Normal.
- Queda comum, afogamento (2 por segundo), fome a cada 80 ticks, gasto de fome por ação e as duas regenerações.
- Pontos de armadura e duração das peças (†); tempo de mineração, inclusive no ar e na água (†).
- Arco: força, crítico e gasto (†). Reprodução: 5 min de espera e 20 min para crescer.
- Água a 5 ticks e lava a 30 (†); fornalha comum em 200 ticks; experiência por nível (†).

## Existe, mas com valor ou regra diferente

| Mecânica | V016 | Java |
|---|---|---|
| Redução da armadura | sem dureza (toughness) | `4 × dano / (dureza + 8)`; diamante e netherita protegem mais contra golpe forte |
| Enxada como arma | velocidade 4 em todas | madeira e ouro 1, pedra e cobre 2, ferro 3, diamante e netherita 4 |
| Enxada como ferramenta | não acelera nenhum bloco | acelera folhas, feno, musgo, sculk (†) |
| Mão vazia no Criativo | dano 4 | dano 1 (†) |
| Golpe mais forte durante a folga | ignorado | passa a diferença (†) |
| Vindicador (Normal) | 8 | 13 |
| Piglin bruto | 7 | 13 |
| Vex | 3 | 9 |
| Esqueleto wither | 4 | 8, e aplica Wither |
| Piglin com espada | 5 | 8 |
| Fantasma | 6 | 2 |
| Fome no Fácil / Difícil | para sempre em 1 de vida | Fácil para em 10; Difícil mata |
| Ar ao sair da água | volta inteiro | uma bolha a cada 4 ticks |
| Agachar | corpo continua com 1,8 | corpo de 1,5: passa em vãos menores |
| Altura dos olhos agachado | 1,54 | 1,27 |
| TNT | solta 1 em cada 4 blocos | solta todos |
| Dormir | troca para o dia na hora, sem olhar monstros | recusa com monstro a 8 blocos (5 na vertical) e leva 100 ticks |
| Fantasmas | pelo número de dias do mundo | por 72000 ticks sem dormir |
| Limite de monstros | 24 | 70, proporcional aos chunks |
| XP de criatura | 5 para todo monstro | 10 para blaze, breeze, guardião e invocador; 20 para devastador e piglin bruto |
| XP | vai direto para a barra | cai em orbes |
| XP ao morrer | some | cai 7 × nível, até 100 |
| XP de reprodução | 1 | 1 a 7 (†) |
| Defumador e alto-forno | 200 ticks, aceitam tudo | 100 ticks, só comida / só minério |
| Bloco de magma | queima agachado e deixa em chamas | agachado não queima |
| Salmão assado | 5 de fome | 6, com 9,6 de saturação |
| Peixe tropical e baiacu | 2 de fome | 1 |
| Crescimento de plantação | chance fixa: 1/6 molhada, 1/12 seca | depende dos vizinhos; fileiras alternadas crescem mais rápido |
| Clima no combate e no fogo | não há chuva | apaga fogo, muda o nascimento de monstros |

## Falta

- **Combate:** golpe em área da espada, escudo, tridente, maça, lança, besta na mão do jogador, flechas com efeito e espectral, resistência a empurrão da netherita, criaturas com armadura e líderes, encantamentos.
- **Efeitos por golpe:** veneno da aranha-das-cavernas e da abelha, fome do husk, Wither do esqueleto, lentidão do errante, congelamento do frostbite. As poções da bruxa são só dano.
- **Movimento:** nado deitado, rastejar em vão de 1 bloco, empurrão da corrente da água, quicar no slime, frear na areia das almas e no mel, planar.
- **Queda:** feno e mel reduzirem para 20%; arbusto de bagas zerar; estalagmite ferir mais (†).
- **Itens:** beber leite, espera de 1 segundo da pérola, resistência da maçã encantada, prazo de 2 min da absorção (†).
- **Mundo:** pisar e desfazer a terra arada; cama explodindo no Nether e no Fim (dimensões ausentes).

## Não conferido

Tempos de cada componente de redstone um a um, comportamento da IA em combate criatura por criatura, chances de item solto por criatura, distâncias de luz e som. Tudo isso existe, mas não foi posto lado a lado com o Java nesta análise.

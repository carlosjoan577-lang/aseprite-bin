# V018 — escudo, encantamentos, oceanos, botes, chat e comandos
XEX: `out/ultra360_v018.xex`, SHA-256 em `out/SHA256SUMS`. **Pacotes novos:** texturas (assinatura mudou; o da V017 não serve), sons e `ultra360_nomes.txt`. Os outros são os da V017.

## O que mudou
- **Escudo:** bloqueia pela frente segurando LT, empurra quem bate, gasta e quebra; machado o desarma por cinco segundos.
- **Dados extras por item:** encantamentos com nível e nome próprio, guardados com o item. As regras dos encantamentos valem em armas, armaduras, ferramentas, arco e bota; o nome fica azul, o brilho roxo aparece e a dica lista cada um. Ainda não há mesa para encantar: use `/enchant` ou `/give`.
- **Oceanos:** cinco temperaturas, recifes, algas, grama do mar, pepinos, corais que morrem fora d'água, colunas de bolha e gelo fino. Peixes, lulas, golfinhos, náutilos, afogados e tartarugas nascem na altura e na raridade do Java.
- **Botes:** dez madeiras, com e sem baú, remos, passageiro, física de água, gelo e bolhas. Y abre o baú de quem está sentado nele.
- **Chat e mensagens de morte**, com cores, histórico e o tempo de sumir do Java.
- **Comandos do Java:** 31 nomes, com seletores, posições relativas, `/execute`, mensagens oficiais e o erro apontado no texto. Dá para montar um comando só com o controle.
- **Vinte regras do jogo** por `/gamerule`, e "Permitir trapaças" ao criar o mundo e na pausa.
- **Correção:** morto por criatura, o jogador não largava os itens. Agora larga.

## Controles do chat
Direcional para cima abre o chat; para a direita abre já com `/`. Com ele aberto: A envia, Y aceita a sugestão, cima e baixo escolhem, esquerda apaga a palavra, X abre o teclado do Xbox, LB/RB rolam, B fecha.

## Mundos antigos
O salvo ganhou linhas novas (trapaças, regras, botes, encantamentos); as que faltam assumem o padrão, então mundos antigos abrem com trapaças desligadas. O gerador mudou os oceanos: chunks novos podem não emendar com os antigos. Guarde cópia: voltar à V017 depois de salvar aqui não foi testado.

## Limitações
- Comandos sem estados de bloco, sem modos aventura e espectador, sem `/playsound`, `/particle`, placar, dados e funções. Os que existem no Java e faltam aqui respondem isso.
- O teclado do Xbox não foi testado em console.
- Tridente, besta, maça e lança ainda não existem; os encantamentos deles só estão na tabela.
- Flechas não batem em botes, laço não puxa bote e criatura sentada no bote não é salva com ele.
- Os sons novos não foram ouvidos: aqui não há saída de som.
- Faltam mesa de encantamentos, poções, bigorna, estruturas, aldeias, Nether e Fim.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (14 de 14), REGRESSION_PASSED. Console e X360 Mobile: NÃO TESTADO. Números em `results/`.

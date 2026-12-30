# V019 — primeiro shader, trabalho em outras linhas e corte por morros
XEX: `out/ultra360_v019.xex`, SHA-256 em `out/SHA256SUMS`. **Pacotes:** os mesmos da V018.

## O que mudou
- **Shaders, o primeiro é o E-LITE 5.1.5** (LGPL-3.0, de Entokito): Mods → E-LITE Shaders, desligado por padrão, liga e desliga na hora. Traz sol e lua com sombra dos blocos, as cores de cada hora dele, luz quente de tochas, névoa clara do lado do sol, clarão, vento em folhas e plantas, e água com ondas, reflexo da paisagem, sol na superfície e fundo torto e mais escuro com a profundidade. Sem ele, o desenho é o de antes.
- **Gerar, iluminar e montar o mundo saiu da linha que desenha.** Duas linhas de trabalho, em outros núcleos, cuidam de chunks, malhas e terreno distante. Antes tudo isso disputava tempo com o quadro, e os pedaços perto do jogador ficavam para trás.
- **O terreno distante só sai do lugar quando o chunk de verdade está inteiro.** Era a causa de andar no meio de blocos simplificados.
- **O que fica atrás dos morros não é mais desenhado** quando a câmera está acima da altura 32.
- **Comer e beber em primeira pessoa:** o item sobe para a frente da boca e inclina, como no Java.
- **Medidas por etapa** no registro e no painel de desempenho: jogo, mundo, telas, cena, fim do quadro e linhas de trabalho.
- **Menos contas por tick** com muitas criaturas por perto (ganho não medido).

## O console com a V018
Rodou no Xbox 360 real (três fotos e um vídeo d'Ele): 39–40 quadros por segundo parado em planície e 19 no pior momento visto, com 21,7 a 22,3 ms de processador por quadro e nenhuma espera pela placa de vídeo. O limite era o processador; cerca de 8 ms eram do trabalho de mundo que agora saiu dali.

## Limitações
- **Desempenho não medido no console**, nem com o shader nem sem. O shader usa mais a placa de vídeo, que na V018 sobrava.
- Do E-LITE ficaram de fora nuvens volumétricas, brilho em volta das luzes e raios de sol. Criaturas e o jogador não projetam a sombra do sol; continuam com a redonda. As sombras alcançam 62 blocos.
- O reflexo só mostra o que já está na tela. Embaixo d'água, a superfície usa o desenho antigo.
- As que já vinham da V018: sem mesa de encantamentos, poções, bigorna, estruturas, Nether e Fim.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (14 de 14), REGRESSION_PASSED. Console: NÃO TESTADO. Números em `results/`.

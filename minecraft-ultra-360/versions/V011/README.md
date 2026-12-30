# V011 — redstone, som, itens que faltavam e correções do teste no console
XEX: `out/ultra360_v011.xex`, SHA-256 `4185d2137962e52f1e61ea167a80c392c388ea109088a636c4d3f519e4b06b70`. Ao lado dele vão `ultra360_texturas.bin` desta versão (formato UTX4; os anteriores não servem), `ultra360_sons.bin` e `ultra360_musica_00.bin` a `_11.bin`. Sem os arquivos de som o jogo roda mudo.

## Relatado no Xbox 360 com a V010 e o que mudou
| Problema na V010 | V011 |
|---|---|
| Animais imortais no fogo e na lava | O corpo inteiro conta: lava tira 4, fogo 1, e quem sai continua queimando até morrer |
| Fogo estranho nos animais | Faixas em camadas viradas para a câmera, com a animação de 32 quadros do Java |
| Água sem fim e rápida demais | Um passo a cada 5 ticks, até 7 blocos, procurando a descida mais próxima; seca sem a fonte |
| Degrau na fonte de água e de lava | Fonte e corrente contam como o mesmo líquido |
| Lava vermelha | Textura laranja, animada; 3 blocos, um passo a cada 30 ticks |
| Sol estranho, nuvens baixas | Sol e fases da lua do Minecraft somados ao céu, estrelas, pôr do sol; nuvens em 192 |
| X só vibrava | Troca o item com a segunda mão, que aparece no corpo, na mochila e ao lado da barra |
| Cama diferente | Modelo com pés, coberta e travesseiro, em 16 cores |
| Armadura de couro com buracos | As duas camadas do ícone juntas |
| Comidas e blocos faltando | 406 texturas novas; comidas, minérios, cobre, netherita, escadas, lajes, cercas, portas e muito mais, com receitas |
| Calcita com outra textura | Era o topo do carvalho pálido; célula corrigida |
| Campo de visão pulando ao correr | Muda aos poucos e só quando se corre de fato |
| Arco e flecha | Três quadros ao puxar, aproximação de até 15%, mão e corpo na pose, flecha em 3D, crítico com força total |

## Redstone
Fio, tocha (com queima), repetidor (atraso e trava), comparador, bloco, alavanca, botões, placas, gancho e linha, observador, alvo, sensor de luz, lâmpada, pistão e pistão grudento (12 blocos, slime e mel), ejetor, liberador, funil, bloco musical, trilhos, portas, alçapões, portões e TNT.

## Som
Mistura por software de até 24 vozes a 48 kHz, com distância e lado, pelo driver de áudio do kernel. Músicas no intervalo do Java: no menu quase seguidas, na sobrevivência a cada 10 a 20 minutos. Volumes em "Controles e câmera". O pacote sai de `tools/pacote_sons.py`, a partir dos arquivos do próprio jogador, e não entra no repositório.

## Limitações
- Concreto usa a textura do projeto (não há a original nos arquivos) e não tem receita. Caldeirão não enche frascos.
- Trilhos existem, carrinhos não. Bloco de comando também não.
- A mesma semente não dá o mapa do Minecraft. Sem aldeias, Nether ou mods.
- Se um quadro do jogo demorar mais que 75 a 160 ms, o som falha por um instante; o registro conta isso em "mudos".

- Pausa de mais de 500 ms não conta como tempo de jogo: o relógio do mundo não tenta recuperar. No Xenia houve pausas de até 2,9 s na carga e na criação do mundo; o registro anota cada uma ("pausa de"). A medida de 20 ticks por segundo falhava por causa da primeira delas, antes dessa regra.
- O som foi conferido gravando a saída do Xenia, a cerca de 9 quadros por segundo. Fluidez e som no console ainda dependem do teste.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XENIA_TESTED (ver `results/`). **Console: NÃO TESTADO.**

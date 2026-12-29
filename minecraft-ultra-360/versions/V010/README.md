# V010 — mundo novo, inventário criativo e correções do teste no console
XEX: `out/ultra360_v010.xex`, SHA-256 `0a449ea4be224bfa8b34efdd5884c1c894e2529ed9a67ab3b41ed828c9a774c1`. Coloque `ultra360_texturas.bin` desta versão ao lado do XEX (o pacote das versões anteriores não serve).

## Relatado no Xbox 360 e o que mudou
| Problema na V009T3 | V010 |
|---|---|
| Cana clara demais | Ela é cinza no pacote e recebe a cor do bioma; faltava essa cor. O item tem desenho próprio |
| Imagem clara demais | Ajuste "Claridade da imagem", de 50% a 100%; começa em 90% |
| Folhas caindo sozinhas | Só confere queda quem perdeu tronco ou folha por perto; alcance de 6, como no Java |
| Corpo duro em terceira pessoa | Cabeça e tronco separados: o tronco segue o passo e atrasa até 75 graus |
| Relevo e árvores estranhos | Gerador reescrito: continentes, erosão e relevo por ruído, 39 biomas, rios e 14 tipos de árvore |
| Criativo com a mochila da sobrevivência | Tela própria: 11 abas, rolagem, busca com teclado e lixeira |
| Volta ao título travava cerca de 9 s | As árvores do título entram antes do cálculo de luz |
| Vibração enchia o registro | Só as 8 primeiras mudanças são gravadas |
| Conquista sem fazer nada no criativo | Conquistas só na sobrevivência |

Também entram cerca de 90 texturas, os blocos que as usam, plantas de dois andares, nenúfar, e mudas de cerejeira e de árvores gigantes. Faces no fundo da copa não são mais montadas.

## Limitações
- O relevo segue o modelo do Minecraft atual, mas a mesma semente não dá o mesmo mapa.
- Mundos da V009T3 abrem: as construções ficam no lugar antigo sobre o relevo novo, e o jogador volta ao começo.
- Sem aldeias e outras estruturas, som, Nether ou mods.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XENIA_TESTED (14 de 14). **Console: NÃO TESTADO.** Resultados em `results/`.

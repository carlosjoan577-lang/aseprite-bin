# Console, 29/12/2026: V009T
**Abriu.** O Xbox 360 aceitou o XEX sem assinatura e sem cifra. Passaram memória, Java (300 de 300, 2689 ms), heap, relógio, gravação, leitura do pacote de texturas e controle. A tela ficou preta o tempo todo, a GPU parou e o console travou. Registro em `../../V009T/results/console/ultra360_v009t.log`.

O XEX da V009T não anotava a etapa em que a GPU parou, então a causa exata não está provada. A lista abaixo é o que diferia da D3D oficial, lida por desmontagem.

| Diferença na V009T | V009T2 |
| --- | --- |
| ME_INIT com uma palavra a menos: os endereços de estado iam deslocados | 19 palavras, iguais às oficiais |
| `0x0F01` (RB_BC_CONTROL, memória interna da GPU) recebia 0x200E | não é escrito |
| A tela não era apontada ao controlador depois de `VdSwap` | a GPU escreve `0x1841`, `0x1930` e `0x1844` com o endereço devolvido |
| A imagem parada do carregamento nunca era solta | bit 0 de `0x1E4E` limpo e `VdPersistDisplay` na primeira troca |
| Endereço do identificador: físico + 64 num ponto, virtual + 8 no outro | o mesmo endereço virtual nos dois |
| `VdGetSystemCommandBuffer` só uma vez | a cada troca |
| Cópia dos registradores de rascunho desligada | `0x1DD` e `0x1DC` ligados |
| Divisão dos registradores de shader sem os desenhos que a fazem valer | 24 desenhos vazios, como na oficial |
| Memória interna sem reajuste | `VdRetrainEDRAM` na partida e a cada troca |
| Modo de vídeo e redimensionador herdados do painel | `VdSetDisplayMode` e comandos próprios de escala |
| Leitura de textura com um campo diferente do compilador oficial (1FFFF688) | 1F1FF688 |
| Retornos verticais contados em dobro (24 em 200 ms) | só os da saída principal |
| Sem microcódigo | lido de `ultra360_gpu.bin`, se existir |

O redimensionador (`platform/xbox360/escala.c`) foi comparado com a conta oficial, executada num emulador de PowerPC: 354 palavras iguais em cada um de 11 sinais de TV. A parte de seno e Catmull-Rom foi fornecida pelo teste, não executada do original.

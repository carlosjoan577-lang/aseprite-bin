# V009T2 no console e correções da V009T3
**V009T2 no Xbox 360 (29/12/2026):** mesmo erro da V009T, segundo o dono do console: tela preta e console parado. Não veio registro novo.

As causas abaixo vêm da comparação com o xsdk, que registra medições feitas em Xbox 360 com RGH (`docs/HARDWARE.md` dele). Ainda não foram confirmadas neste jogo: falta abrir a V009T3 no aparelho.

| O que a V009T2 fazia | O que o xsdk mediu no console | V009T3 |
|---|---|---|
| Constantes de shader em grupos de 1, 2 ou 3 | A GPU trava no primeiro quadro | Grupos inteiros de 4 |
| Comandos 0x60 a 0x63 no começo do quadro | A GPU para | Retirados |
| Constante de busca de vértices sozinha | Nada é desenhado e a cópia seguinte falha | Grupo inteiro de 6 palavras |
| Não preenchia a tabela de cores da saída | A tabela está zerada: imagem toda preta | Rampa preenchida na partida |
| Contava com o VdSwap para trocar a tela | Ele só avisa o sistema | A interrupção do retorno vertical troca, depois da marca do quadro |
| Redimensionador pelo kernel | Devolve zeros | Escrito direto, e devolvido ao sair |
| Estado inicial por lista indireta | Não termina | Direto no anel |
| Microcódigo lido de arquivo | O do console serve | Arquivo não é mais necessário |

## Por que o Xenia não avisou
Ele aceita constantes em qualquer quantidade e mostra a tela sem a tabela de cores. O teste `tests/lista_gpu.c` agora confere as regras de lista: reprova a V009T2 (930 erros) e aprova a V009T3 (0). A troca de tela e a tabela de cores só o console confere.

## Se parar de novo
O registro `ultra360_v009t3.log` diz a etapa em que a GPU parou, os registradores da fila, o modo da TV e se a tabela de cores respondeu.

# Comparação das bases

As "duas bases" são o original e a minha versão derivada dele.

| | Original (ConsoleCraft) | Versão 1.12 com defeito | Horizon |
| --- | --- | --- | --- |
| O que é | XEX compilado, sem fonte | O mesmo XEX com 139 desvios e código novo | Código-fonte completo em Rust |
| Identificação | "Minecraft 1.21.4 (Xbox 360)", ferramentas do XDK 21256 | Igual | Minecraft 26.4.1 |
| Abre? | Sim, no Xenia | Não: mostra o aviso | Não se aplica (PC) |
| Diferença decisiva | — | Recurso `media` corrompido | — |
| Demais dados e código | — | Iguais ao original fora dos desvios e da área nova | — |
| Mods | Camada Forge 1.16.5 "fase A", interpretada, limites de 200 blocos e 256 itens | FNaF pré-convertido | Conteúdo, WebAssembly e nativo |
| Shaders | Fixos no executável; não há carregador de pacotes | Igual | Pacotes de shader próprios |
| Pode ser redistribuído? | **Não**: contém código e assets da Mojang | Não | Sim, sob LGPL |
| Serve de base para o Ultra 360? | Só como referência de comportamento no console | Não | **Sim**, como referência e fonte de código portável |

Conclusão: remendar o ConsoleCraft não leva ao objetivo. Não há fonte, os limites são fixos no executável e ele não pode ser redistribuído. O projeto novo parte do Horizon.

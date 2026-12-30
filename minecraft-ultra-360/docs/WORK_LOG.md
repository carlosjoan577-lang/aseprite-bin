# Diário de trabalho

## 28–29/12/2026 — Fase 0

**Feito**

- Inventário e hashes das entradas; causa raiz do aviso da versão 1.12.
- Auditoria do Horizon e teste do que compila para PowerPC.
- Conversor `jaot` (bytecode Java → C), runtime mínimo e testes contra o Java real.
- Caminho WebAssembly → PowerPC com um mod de exemplo do Horizon.

**Decisões**

- O ConsoleCraft deixa de ser a base (pedido d'Ele em 29/12). O jogo novo parte do Horizon.
- Mods são convertidos fora do console. Não haverá JVM nem JIT nele.
- Mods Forge e mods do Horizon chegam à mesma API interna.

**Comandos e resultados**

| Comando | Resultado |
| --- | --- |
| `mod_runtime/tests/rodar.sh` | PASSOU: Java 8, 17 e 21, em x86-64 e PowerPC, 300 resultados iguais em cada |
| `python3 -m jaot fnaf.c fnaf.jar` | 497 classes, 2267 métodos, 0 sem suporte, 312 funções externas |
| `powerpc-linux-gnu-gcc -mcpu=970 -Os -m32 -c fnaf.c` | Compilou: 3.647.454 bytes de código |
| `tests/wasm/rodar.sh hello_wasm.wasm` (sem a correção) | FALHOU: 127.297 bytes diferentes na tabela |
| O mesmo, com `corrige_be.py` | PASSOU: idêntico ao V8 (6 min 9 s, quase tudo compilação) |
| `cargo test --target powerpc-unknown-linux-gnu -p horizon-core --lib` | 422 passaram, 0 falharam, 12 ignorados (cópia local com `AtomicU64` trocado) |

O `hello_wasm.wasm` foi compilado do exemplo `docs/modding/examples/wasm-hello` do Horizon como `cdylib` comum, com o estado de grupo declarado no próprio mod. Não é o pacote que a ferramenta oficial deles gera, que compartilha a biblioteca padrão entre mods.

**Limites conhecidos**

- Nada foi executado em Xenon, em XEX deste projeto ou em console.
- O FNaF convertido compila, mas ainda não liga: faltam as 312 funções do jogo.
- O runtime de prova não tem coletor de lixo, threads nem texto de número com vírgula.

**Próxima tarefa**

V001, com os critérios de `ARCHITECTURE_PROPOSAL.md`.

## 29/12/2026 — V001

**Feito:** Ultra Mod Runtime separada do jogo, plataforma Xbox 360 mínima (entrada, vídeo, controle, arquivo), montador de XEX próprio e interface de teste. Detalhes em `versions/V001/README.md`.

**Estado:** XENIA_TESTED e REGRESSION_PASSED. REAL_XBOX_TESTED: não.

**Resultados:** `versions/V001/docs/RESULTADOS.md`. XEX `22486a44e979b38c92f3b39069989ab6513fcfae50cded1b95e7b863a8136c2f`.

**Problemas encontrados e corrigidos**

- Ordem dos pontos da tela diferente da usada pela GPU; há teste para isso agora.
- `fmod` errado com divisores minúsculos, achado comparando com a glibc.
- O Xenia recusava o XEX até a assinatura "MZ" ficar completa.
- Um valor velho na pilha mantinha viva uma lista já solta; o teste agora limpa a pilha antes de contar.

**Console:** NÃO TESTADO. Correção de 29/12/2026: a confirmação anotada aqui estava errada; Ele esclareceu que não tinha testado a V001.

**Próxima tarefa na época:** abrir `ultra360_v001.xex` no console. Com a tela aparecendo, V002 (plataforma e controle completos); se não aparecer, corrigir a V001 pela etapa em que parou.

## 29/12/2026 — V002

**Feito:** quatro controles com troca e perda de controle, vibração, ticks fixos, ajustes salvos em duas vagas, memória do jogo e quatro telas. O jogo passa a ser escrito em Rust e usa os primeiros trechos do Horizon.

**Estado:** XENIA_TESTED. Não testada no console.

**Decisão d'Ele (29/12):** seguir até uma versão de teste completa, com o FNaF, e só então entregar um XEX. As versões intermediárias continuam registradas aqui, com imagens.

**Risco assumido com isso:** o 3D pela GPU (V003) só será visto no console no fim. Como redução, cada etapa grava registro e mostra na tela até onde chegou.

## 29/12/2026 — V003

**Feito:** montador de shaders do Xenos (`tools/xenos_asm.py`), renderizador pela GPU, interface por retângulos com textura e cena de teste.

**Estado:** XENIA_TESTED. Não testada no console.

**Problemas encontrados e corrigidos**

- A GPU gravava o número do quadro com os bytes trocados; o jogo achava que ela tinha parado. O aviso de GPU parada funcionou.
- O teste de ticks media por quantidade de quadros; com o emulador mais lento, pegava a repetição dos testes. Agora mede por tempo.
- O teste do relógio reprova (1,5%) quando o computador está ocupado com outros testes; sozinho, passa.

## 29/12/2026 — V006 (junta V004 e V005)

**Feito:** terreno, biomas, cavernas, luz, malhas, física com colisão, quebrar e colocar, líquidos e mundo salvo.

**Estado:** XENIA_TESTED. Não testada no console.

**Texturas:** Ele pediu as do Minecraft. O launcher do Horizon só baixa para conta que comprou o jogo, então a fonte passou a ser a pasta `JavaVanilla` dos arquivos que Ele mandou (montada do jar 1.21.11, segundo o próprio relatório da pasta). O pacote convertido fica fora do repositório.

**Problema encontrado e corrigido:** o fundo das plantas aparecia pintado porque a opção de recorte não estava ligada.

**Próxima tarefa:** V009 — itens, inventário, fabricação, fornalha, baú, vida e fome, criaturas e o menu da imagem com a aba de mods.

## 29/12/2026 — V007

**Feito:** folhas e sombra como no Java, a partir de duas comparações que Ele mandou.

**Causa:** a malha pulava faces entre folhas e só bloco maciço fazia sombra.

**Estado:** XENIA_TESTED, REGRESSION_PASSED. Não testada no console.

**Próxima tarefa:** V009 — itens, inventário, fabricação, vida e fome, criaturas e menu.

## 29/12/2026 — V008

**Feito:** barra e janelas como no Java (pedido d'Ele), itens, fabricação, fornalha, baú, itens no chão, sobrevivência, crescimento de plantas, mão e nuvens.

**Testes:** 74 do jogo em x86-64 e em PowerPC emulado; runtime, plataforma e pacote sem falha; 13 verificações no Xenia.

**Problema encontrado e corrigido:** o relógio do jogo começava antes de carregar as texturas; com a carga maior, os primeiros ticks se perdiam.

**Estado:** XENIA_TESTED, REGRESSION_PASSED. Não testada no console.

**Próxima tarefa:** V009 — criaturas, pele do jogador, explosões e o menu da imagem com a aba de mods.

## 29/12/2026 — V009

**Feito:** criaturas, TNT, flechas, partículas, pele do jogador, terceira pessoa, menu da imagem com aba de mods, três mundos, pausa e conquistas. Depois das marcações d'Ele nas fotos: baú, escada, fornalha e cerejeira.

**Testes:** 87 do jogo em x86-64 e em PowerPC emulado; 120 da runtime, 3 da plataforma e 8 do pacote; 14 verificações no Xenia. Nenhuma falha.

**Problemas encontrados e corrigidos:** o baú usava um desenho do projeto sem fecho; todo bloco girava 225° na vaga, e escadas apareciam de costas; a frente da fornalha apontava para o lado oculto; folhas de cerejeira não desenhavam a face entre folhas. Dois erros eram do roteiro do Xenia (saída apertada durante a carga; câmera invertida), não do jogo.

**Correção de registro:** as texturas de cerejeira existem no atlas `JavaVanilla` (células 532 a 541 e 880 a 895); antes foi anotado que não existiam.

**SHA-256:** `ec27d4d2bc42e43b62187e34b01db1dcd3c08d6d68202fd5dbe1213979ec9f9b`

**Estado:** XENIA_TESTED, REGRESSION_PASSED. Não testada no console.

**Próxima tarefa:** V010 — som, bioma de cerejeira e catálogo do criativo.

## V009T — 29/12/2026
**Feito:** a V009 foi recusada pelo Xbox 360. Comparado com um XEX do SDK oficial, o montador gravava identificadores errados para xam.xex e xboxkrnl.exe; corrigido, com conferência automática. Registro por etapa do vídeo, gravado linha a linha no primeiro minuto. Corrigido o registro que dava a V001 como testada no console.
**Testes:** 87/87 no jogo (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas, Xenia 14/14. Console: NÃO TESTADO.
**XEX:** `versions/V009T/out/ultra360_v009t.xex`, SHA-256 `92598f157f1d99e2a552b01ceb9aa24fd383b9b9032e4fd373468698a7637b28`.
**Próxima tarefa:** abrir a V009T no console. Se for recusada, a próxima suspeita é assinatura e cifra; se abrir e parar, o registro mostra a etapa.

## V009T no console e V009T2 — 29/12/2026
**Console:** a V009T abriu (XEX_BOOT_TESTED no aparelho). Tudo passou menos o vídeo: tela preta, GPU parada, console travado.
**Feito na V009T2:** partida da GPU, troca de tela, redimensionador e treino da memória interna refeitos na ordem da D3D oficial; microcódigo lido de arquivo pessoal; registro da etapa em que a GPU parar. Tabela em `versions/V009T2/docs/RESULTADO_CONSOLE.md`.
**Testes:** jogo, UMR, plataforma (com o redimensionador) e pacote sem falhas; Xenia 14/14. Console: NÃO TESTADO.
**XEX:** `versions/V009T2/out/ultra360_v009t2.xex`, SHA-256 `18831f5738236a659eca8f867efce598e6aefc4bf9e8d3133715686a70f996b4`.
**Próxima tarefa:** abrir a V009T2 no console e ler o registro.

## V009T2 no console e V009T3 — 29/12/2026
**Console:** a V009T2 deu o mesmo erro da V009T (relato, sem registro novo).
**Feito na V009T3:** vídeo refeito na sequência do xsdk, testada por eles em console: constantes em grupos inteiros, sem os comandos 0x60 a 0x63, tabela de cores, troca de tela pelo controlador de vídeo, sem microcódigo em arquivo. Tabela em `versions/V009T3/docs/RESULTADO_CONSOLE.md`.
**Testes:** jogo 87/87 (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas; Xenia 14/14. Novo `tests/lista_gpu.c`: V009T2 930 erros, V009T3 0. Console: NÃO TESTADO.
**XEX:** `versions/V009T3/out/ultra360_v009t3.xex`, SHA-256 `6b663211ea41573ffb9842f67e0c7d9c217c3e6e1e39684691b3d04032d6e561`.
**Próxima tarefa:** abrir a V009T3 no console e ler o registro.

## V009T3 no console e V010 — 29/12/2026
**Console:** a V009T3 rodou no Xbox 360 a 60 quadros por segundo (REAL_XBOX_TESTED). Registro em `versions/V009T3/results/console/`.
**Feito na V010:** gerador, biomas e árvores refeitos; inventário criativo com abas e busca; regra de queda das folhas; tronco separado da cabeça; cor da cana; ajuste de claridade; blocos e texturas novos; volta ao título mais rápida.
**Encontrado no caminho:** um bosque de cerejeiras enchia os 48 MiB de malhas. Agora o fundo das copas não é montado, e a reserva tenta 96, 72 e 48 MiB.
**Testes:** jogo 96/96 (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas; Xenia 14/14. Console: NÃO TESTADO.
**XEX:** `versions/V010/out/ultra360_v010.xex`, SHA-256 `0a449ea4be224bfa8b34efdd5884c1c894e2529ed9a67ab3b41ed828c9a774c1`.
**Próxima tarefa:** V011 — som, e o que o teste da V010 no console mostrar.

## V010 no console e V011 — 29/12/2026
**Console:** a V010 abriu e foi jogada no Xbox 360 (relato e fotos, sem registro). A lista do que apareceu está em `docs/V011_LISTA.md`.
**Feito na V011:** redstone, som, líquidos, fogo e dano, céu, arco, campo de visão, segunda mão, cama, blocos, itens e receitas. Tabela em `versions/V011/README.md`.
**Achado na conferência final:** a cama usava os pés nas duas metades; flecha recolhida no criativo virava item; pausas longas contavam como tempo de jogo.
**Testes:** jogo 118/118 (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas; Xenia 14/14. Console: NÃO TESTADO.
**XEX:** `versions/V011/out/ultra360_v011.xex`, SHA-256 `4185d2137962e52f1e61ea167a80c392c388ea109088a636c4d3f519e4b06b70`.
**Próxima tarefa:** o que o teste da V011 no console mostrar; depois V012.

## Texturas que faltavam — 29/12/2026
**Fonte:** mcasset.cloud, versão 26.4.1, indicada pelo dono do projeto. Uso pessoal: nada dela entra no repositório.
**Comparação com o pacote da V011:** 760 texturas conferidas. Faltavam os 16 concretos; seis células estavam erradas (batata madura, topo e lado da magnetita, pepita de ferro, tufo talhado e quartzo talhado); cinco mudaram na 26.x (toca-discos, topo do toca-discos, folhas de bétula, topo do abeto descascado e lado do feno).
**Resultado:** pacote UTX4 novo, com o mesmo tamanho e a mesma lista de nomes, visto no Xenia com o XEX da V011. Console: NÃO TESTADO.
**V012:** levar as seis células certas e a opção de completar pela fonte acima para `pacote_texturas.py`; usar as texturas e os modelos da 26.4.1 nos blocos que ainda não existem.

## V011 no console e V012 — 29/12/2026
**Console:** a V011 rodou no Xbox 360 (relato e fotos, sem registro). Lista em `docs/V012_LISTA.md`.
**Feito na V012:** líquidos, neblina, partículas, abertura e menus, sistema de skins, blocos da 26.4.1, rachaduras. Tabela em `versions/V012/README.md`.
**Testes:** jogo 126/126 (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas; Xenia 14/14. Console: NÃO TESTADO.
**XEX:** `versions/V012/out/ultra360_v012.xex`, SHA-256 `6626ef12b4cce9df8aa147e310a04119b19d33d1046f453796bbde45d91c0d4c`.
**Próxima tarefa:** o que o teste da V012 no console mostrar; depois V013, começo da runtime de mods.

## V013 — 30/12/2026
**Feito:** 85 mobs, FNaF Universe por conversão antecipada, voo no criativo, skins que não apareciam. Detalhes em `versions/V013/README.md`.
**Achado na conferência final:** o mundo andava durante a tela de carregamento, e um animatrônico matava o jogador antes da primeira imagem. Corrigido.
**Testes:** jogo 150/150 (x86-64 e PowerPC emulado), UMR, plataforma e pacote sem falhas; Xenia 14/14. O teste do Xenia passou a esperar 2 s depois de o mundo abrir: na primeira vez o emulador pausa cerca de 1 s ali (na segunda entrada não pausa). Console: NÃO TESTADO.
**XEX:** `versions/V013/out/ultra360_v013.xex`, SHA-256 `ba36f1b2a98a0c72297f2fd645e43f3ed1a089439d5dbca9d16568503b44bb4e`.
**Próxima tarefa:** o que o teste da V013 no console mostrar; depois otimização e coletor de lixo da UMR.

## V014 — 30/12/2026
**V013 no console:** funcionou. As fotos do teste mostram 60 quadros por segundo, 3,5 a 6,6 ms de processador, 226 a 328 desenhos e até 538 mil vértices. Estado da V013: REAL_XBOX_TESTED.
**Feito:** abas dos mods sempre visíveis, configurações de vídeo, névoa e distância, brilho dos itens, lula, pernas dos humanoides, ícones, posição e caixas dos móveis do FNaF, inspeção de todos os colocáveis. Detalhes em `versions/V014/README.md`.
**Comandos:** `./montar.sh`, `tests/jogo.sh`, `tests/umr.sh`, `tests/plataforma.sh`, `tests/pacote.py`, `tests/xenia.sh`.
**Resultados:** 155 testes do jogo em x86-64 e em PowerPC emulado, UMR, plataforma, pacote e as 14 verificações do Xenia passaram. Console: não testada.
**Problemas que ficam:** só as cadeiras do FNaF têm função, porque é o que o mod tem; escada de mão sem colisão; desempenho acima de 8 chunks sem medida no console.
**XEX:** `versions/V014/out/ultra360_v014.xex`, SHA-256 `5d27a46c880a45b63635e752402ba777dd7261aad22d82430acd31fd5527ff9e`.
**Próxima tarefa:** o que o teste da V014 no console mostrar; depois coletor de lixo da UMR e otimização.

## V015 — 30/12/2026
**Feito:** mods Sodium (só o menu) e Distant Horizons (motor próprio), saves por região com aviso de falha, semente digitada no teclado do Xbox, câmeras do FNaF. Detalhes em `versions/V015/README.md`.
**Defeito corrigido no caminho:** faixa clara na água, na divisa entre o chunk de verdade e o terreno distante: faltava parede por baixo da superfície.
**Testes:** 163 do jogo em x86-64 e PowerPC, UMR, plataforma, pacotes, Xenia 14 de 14. No Xenia também: mundo antigo convertido e reaberto, falha de gravação provocada, teclado devolvendo o texto.
**XEX:** `versions/V015/out/ultra360_v015.xex`, SHA-256 `58ed4a1f0faadba5c62a3bbb3eb774465f13491749217dadf2f81a8e5a1b10f9`. Console: não testado.
**Próxima tarefa:** o que os testes da V014 e da V015 no console mostrarem; depois coletor de lixo da UMR e otimização.

## V015T — 30/12/2026
**V015 no X360 Mobile (Android):** roda sem erros no registro, com tela preta. Não se repete no Xenia do PC, nem escondendo dele os recursos que faltam em GPUs de celular.
**Feito:** tela de teste que mostra em qual etapa a imagem se perde; espera pela GPU de 10 s. Detalhes em `versions/V015T/README.md`.
**XEX:** SHA-256 `3da1edadfba6fdeabd8ed29ff3f2f5cc7d8857852cfd15f76441f6b0ee42454c`.
**Próxima tarefa:** ler a foto do teste no celular e corrigir a etapa que falhar.

## V015U — 30/12/2026
**Foto da V015T no X360 Mobile:** só somem os triângulos com o corte de recorte ligado. Repetido no PC com um disfarce do Vulkan.
**Feito:** escolha do modo de imagem ao abrir, guardada em arquivo; o modo 2 desenha sem corte. Detalhes em `versions/V015U/README.md`.
**XEX:** SHA-256 `eddf9deb11af7dde8f61e594f834df460ba279d518ad8eee614c1157862ffe18`.
**Próxima tarefa:** resultado do modo 2 no celular; se servir, levar a escolha para as opções da próxima versão.

## V016 — 30/12/2026
**V015U no X360 Mobile:** o modo 2 ficou verde e o jogo rodou, a 39–43 quadros por segundo nas fotos.
**Feito:** subsolo atual (-64 a 319), terreno distante corrigido, predefinições de gráficos, modo do console como padrão. Detalhes em `versions/V016/README.md`.
**Testes:** 171 do jogo em x86-64 e PowerPC, UMR, plataforma, pacotes, Xenia 14 de 14; mundo da V015 aberto.
**XEX:** SHA-256 `42452d013cce482172b55cb395a85024e2e231d2c6e762108a025c1230fcd6b4`. Console: não testado.
**Próxima tarefa:** resultado da V016 no console, sobretudo tropeços ao andar por terreno novo; se houver, gerar chunks em outra linha de execução. Depois, coletor de lixo da UMR.

## Documentação das mecânicas — 30/12/2026
**Feito:** `docs/MECANICAS.md`, referência do Minecraft Java 26.4.1 em 17 capítulos e um apêndice com todos os blocos e itens: tempo, luz, clima, jogador, combate, efeitos, blocos, redstone, transporte, itens, criaturas, geração, segredos, tela, chat e comandos. 151 mecânicas marcadas como escondidas, com índice em 14.10. Nenhuma mudança no jogo.
**Fontes:** dados oficiais da 26.4.1, código do Horizon e Minecraft Wiki. Onde divergem, valem nesta ordem.
**Conferência:** tabelas, remissões internas, nomes oficiais e ortografia verificados por script. Nada foi medido rodando o jogo oficial.
**Próxima tarefa:** V017 só com mecânicas fiéis, seguindo este documento, quando for autorizada.

## V017 — 30/12/2026
**V016 no X360 Mobile:** rodou com o modo 2, a 43–56 quadros por segundo nas fotos.
**Feito:** primeira parte da fidelidade, seguindo `docs/MECANICAS.md`: efeitos, combate, corpo, clima, orbes, sono, nascimento e fornalhas. Nomes oficiais lidos de um arquivo externo. Detalhes em `versions/V017/README.md`.
**Testes:** 184 do jogo em x86-64 e PowerPC, UMR, plataforma, pacotes, Xenia 14 de 14.
**XEX:** SHA-256 `03873c72d785394772f0d04d4a71e672d0976b61d5fd1da0b281f69aec5347f7`. Console: não testado.
**Próxima tarefa:** V018: dados extras por item e escudo (base para encantamentos e poções), vida nos oceanos, barcos, chat e comandos. Depois estruturas, Nether e Fim; então, os mods.

## V018 — 30/12/2026
**Feito:** escudo, encantamentos guardados no item, oceanos com vida, botes, chat, mensagens de morte, 31 comandos e 20 regras do jogo. Correção: o jogador morto por criatura não largava os itens. Detalhes em `versions/V018/README.md`.
**Testes:** 213 do jogo em x86-64 e PowerPC, UMR, plataforma, pacotes, Xenia 14 de 14, fotos dos blocos novos.
**XEX:** SHA-256 `16ccd7706374264e95e7a4cc3b38698e58f0f34a89afd46b8516abd126c3e4d7`. Console: não testado.
**Próxima tarefa:** mesa de encantamentos, poções e bigorna. Depois estruturas e aldeias, Nether e Fim; então, os mods.

## V019 — 30/12/2026
**V018 no console:** rodou no Xbox 360 real a 39–40 quadros por segundo parado em planície, com 19 no pior momento; 21,7 a 22,3 ms de processador por quadro e nenhuma espera pela placa de vídeo. Ao andar, chunks perto do jogador ficavam com o visual do terreno distante; a animação de comer estava errada.
**Feito:** E-LITE como primeiro shader, ligado em Mods; chunks, malhas e terreno distante em duas linhas de trabalho; corte do que fica atrás dos morros; animação de comer refeita. Detalhes em `versions/V019/README.md`.
**Defeito corrigido no caminho:** as linhas de trabalho nasciam com a lista de blocos de antes do FNaF e não desenhavam os blocos dele; há teste para isso.
**Testes:** 224 do jogo em x86-64 e PowerPC, UMR, plataforma, pacotes, Xenia 14 de 14.
**XEX:** SHA-256 `ca69d37d443af11419f0fa7b831d00da016b9fe8c43b44f7c1a712c2ad8351fa`. Console: não testado.
**Próxima tarefa:** medidas da V019 no console, com e sem shader. Depois mesa de encantamentos, poções e bigorna; estruturas, Nether e Fim; então, os mods.

# Fase 0: auditoria

Data: 28–29/12/2026. Tudo abaixo foi feito no ambiente de nuvem. Nada foi testado em Xbox 360 real nesta fase.

## Resumo

1. A versão "1.12" que só mostrava um aviso tinha uma causa única e comprovada: **o código que eu injetei apagou parte dos recursos da interface dentro do XEX**.
2. O Horizon não pode ser recompilado para o Xbox 360, mas serve de base para o nosso: o núcleo dele compila para PowerPC trocando só um tipo atômico.
3. Mods Java e mods do Horizon podem ser convertidos em código PowerPC **antes** de chegar ao console. Isso foi provado com código executando (ver `ARCHITECTURE_PROPOSAL.md`).

## O que foi localizado

| Item pedido | Situação | Arquivo | SHA-256 |
| --- | --- | --- | --- |
| `X360_Release.zip` | Não há `.zip`. Há `X360_Release.7z` em 36 partes, extraído: 9250 arquivos, 1,6 GB. Os hashes de todos foram conferidos depois do trabalho e não mudaram | `Minecraft.Client.xex` | `3ddf4d6738ea454ca21d53bc9f71a909def6cbf66d4c2928244d0882d684352a` |
| Base com suporte parcial a mods/shaders 1.16 | É a **mesma** base acima (ver evidências) | — | — |
| Versão 1.12 que só mostra aviso | Meu XEX de 26/12, feito sobre essa base | `out_v1_defeito.xex` | `14dc61faf3da51ec0984485789c2425e42a26c30833e45568b83e569a25f7c32` |
| Vídeo do aviso | Recebido | `1000746182.mp4` | `b1ee06ce2801127a9e0640dec05196965e7886e28dad7a2f3406fb1d9fd7c75c` |
| FNaF Universe 1.12.2 DevBuild22 | Recebido, 497 classes | `fnaf.jar` | `adc8bf20a6ec71766c5f151f2cf08c2ea891d702ecc06464ddc9a10a2329c1ca` |
| Dependência Bookworm 2.5.0 | Recebida, 30 classes | `bookworm-1.12.2-2.5.0.jar` | `5d6ff19e05bf966c22dba61f704492605c17436beb91cb84b5fb5cae460de41a` |
| Fontes e scripts da base | **Não existem** no pacote (só XEX, PDB, MAP, XDB, assets e logs) | — | — |
| `~/Xbox360DEV/sources/xsdk`, `~/xsdk-gcc` | Ficam no computador d'Ele. Não foram vistos nem presumidos | — | — |

Evidências de que a base é a "1.16": o log dela diz `CCJvm ready (Forge 1.16.5 layer, phase A)`, o carregador se chama "fase 1" e o PDB lista as classes `ccjvm`, `ccforge`, `CCSL` e `ConsoleCraftShaderFX`. Se existir outra pasta, separada desta, ela não chegou aqui.

## Causa raiz do aviso

Mensagem no console (vídeo): *"Erro de carregamento — "Minecraft: Xbox 360 Edition" falhou ao carregar e não é possível continuar."*

| Passo | Evidência |
| --- | --- |
| Onde o aviso nasce | `CConsoleMinecraftApp::FatalLoadError`, chamado quando `LoadXuiResources` falha |
| O que a tabela PE dizia | `.reloc` em 0x83d00200, espaço que usei para código e dados |
| O que o XEX diz | Ali fica o recurso **`media`** (telas e textos), de 0x83cf0000 a 0x85b644d4 |
| Dano medido | 88.629 palavras do recurso sobrescritas |
| Reprodução | No Xenia, o original abre; o defeituoso mostra o mesmo aviso |
| Prova da correção | O XEX corrigido (`84be2147f2a3edb112ad75ef78ad31a0d555c46a2ce43f09266140aafa184adc`) abre até o menu e entra em um mundo no mesmo Xenia |
| Regressão | O montador corrigido recusa qualquer alteração em recurso do XEX; aplicado ao executável defeituoso, ele o recusa. Essa correção do `ccmod-tools` não está neste commit |

O vídeo também mostra que o console aceitou e executou o arquivo, então assinatura e conversão não eram o problema.

Essa linha (alterar o ConsoleCraft) foi **encerrada a pedido** em 29/12. Fica como referência.

## Horizon

Commit auditado: `ec103f73863e7c82b0de8d8499a990bf75b0d7a1`.

| Ponto | Achado |
| --- | --- |
| Versão do jogo | Minecraft Java 26.4.1, protocolo 779 |
| Linguagem | Rust, cerca de 4,18 milhões de linhas, 868 pacotes no `Cargo.lock` |
| Licença | LGPL-3.0-or-later |
| Assets | Não inclui nenhum arquivo do Minecraft; monta tudo da cópia do jogador |
| Gráficos | `wgpu` (Vulkan, D3D12, Metal, OpenGL 4.3). Nada disso existe no Xbox 360 |
| Memória | Servidor ocioso: 353 MB. Um mundo novo de um jogador: 1268 MiB residentes, segundo `docs/memory.md` |
| Mods próprios | Três tipos: conteúdo (JSON), **WebAssembly** e nativo |
| Mods Java | Não executa. A ponte é opcional e futura; o conversor traz só o conteúdo, e só de mods para 1.21 ou mais novos |

### O que compila para PowerPC de 32 bits

Alvo `powerpc-unknown-linux-gnu`, big-endian. É Linux, não Xbox: mostra portabilidade do código, não que ele roda no console.

| Parte | Como está | Motivo |
| --- | --- | --- |
| `horizon-simd` | Compila | Usa o caminho escalar |
| `horizon-core` | 8 erros, todos `AtomicU64` | **Compila** trocando `AtomicU64` pelo da biblioteca `portable-atomic` |
| `horizon-chunk-codec` | Mesma causa | — |
| `horizon-world`, `horizon-protocol` | `AtomicU64` e mais alguns de `horizon-threads` | Diagnóstico de falhas (`framehop`) não existe para PowerPC |

Testes do próprio `horizon-core`, numa cópia com essa troca, executados em PowerPC big-endian emulado: **422 passaram, 0 falharam, 12 já vêm marcados como ignorados**. Entre os que passaram está o do ruído que gera o terreno, conferido bit a bit.

## Ferramentas

| Ferramenta | Na nuvem |
| --- | --- |
| XDK da Microsoft / XSDK | Não há |
| Compilador PowerPC | `powerpc-linux-gnu-gcc` 13, `clang-18`/`lld-18`, `rustc` com alvo PowerPC |
| Execução PowerPC | `qemu-ppc` |
| Execução de XEX | Xenia Canary compilado aqui, com Vulkan por software. Precisou de ajustes locais de teste, que não são distribuídos |

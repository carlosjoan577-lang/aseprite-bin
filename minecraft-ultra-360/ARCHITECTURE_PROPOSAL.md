# Proposta de arquitetura

Um jogo novo para Xbox 360, com as regras e o conteúdo do Minecraft atual tomando o Horizon como base, e um **sistema de mods próprio** que aceita mods do Forge e mods do Horizon.

## A decisão central: mods convertidos antes, não no console

Uma JVM ou um motor WebAssembly com JIT não cabe bem em 512 MiB e exige gerar código no console. Então a conversão acontece fora dele:

```
mod.jar  (Forge 1.12.2, Java 8)  ─ jaot ───┐
mod.jar  (mais novos, Java 17/21) ─ jaot ──┼─> C ─> PowerPC nativo ─> pacote .umod ─> XEX/módulo no console
mod.hmod (Horizon, WebAssembly) ─ wasm2c ──┘
texturas, modelos, sons, receitas ─ assador ─> dados prontos para a GPU, dentro do mesmo .umod
```

O console só carrega código e dados prontos. As telas de mods ligam e desligam cada pacote; todos começam desligados.

Os três tipos de mod chegam à **mesma API interna** (`UltraMod`). Por cima dela ficam três adaptadores finos: Forge 1.12.2, Forge/Fabric/NeoForge recentes e Horizon.

## O que já está provado

| Prova | Resultado | Estado |
| --- | --- | --- |
| Bytecode Java 8, 17 e 21 → PowerPC big-endian | 300 sementes por versão, resultado idêntico ao do Java real (`tests/rodar.sh`) | HOST_TESTED em `qemu-ppc` |
| FNaF Universe inteiro → C → PowerPC | 497 classes, 2267 métodos, **0 sem suporte**; 3,65 MB de código | POWERPC_BUILD_TESTED (compila; não foi ligado nem executado) |
| Bookworm inteiro | 142 métodos, 0 sem suporte; 69 KB | POWERPC_BUILD_TESTED |
| Mod de exemplo do Horizon (`wasm-hello`) → PowerPC | A identidade da API e a tabela de chamadas (139.739 bytes) saem idênticas às do V8 (`tests/wasm/rodar.sh`). Nenhuma função do jogo foi chamada | HOST_TESTED em `qemu-ppc` |
| Núcleo do Horizon em PowerPC | Compila com uma troca de tipo; 422 testes do Horizon passam, 0 falham | HOST_TESTED em `qemu-ppc` |

"PowerPC" aqui é o conjunto de instruções de 32 bits comum. **Nada disso rodou em um Xenon nem em um XEX.** Desempenho no console ainda não foi medido.

## O que falta para um mod Forge funcionar

Converter o código é a parte resolvida. O mod chama o Minecraft e o Forge, e essas funções precisam existir no nosso jogo. O conversor mede isso por mod:

| | FNaF Universe | Bookworm |
| --- | --- | --- |
| Funções externas a implementar | **312** | 177 |
| Campos externos | 400 | 94 |
| Maiores grupos | entidades 78, cliente 43, utilitários 36, blocos 23 | cliente 52, Gson 13, utilitários 12 |

Quanto mais mods entram, menos funções novas cada um pede, porque eles repetem as mesmas.

### Compatibilidade realista

| Tipo de mod | Expectativa |
| --- | --- |
| 1.12.2 com blocos, itens, criaturas, GUIs | Alvo principal |
| 1.12.2 que altera o próprio Minecraft (coremod, Mixin, ASM) | Caso a caso: a classe alterada não existe no nosso jogo |
| 1.13 a 26.x com conteúdo | Mesmo conversor. Cada geração exige um adaptador próprio, porque nomes e sistemas mudaram |
| Recentes pesados (Create, grandes dimensões, shaders) | Dependem da memória; os maiores não vão caber |
| Horizon de conteúdo | Direto: são JSON e assets |
| Horizon em WebAssembly | Convertidos, com ressalva de tamanho abaixo |
| Horizon nativos (Rust contra a versão exata do jogo) | Não. O autor teria de publicar a versão WebAssembly |

"Todos os mods" não é uma promessa possível. O compromisso é que o conversor **diga o que falta em cada mod**, sem falhar em silêncio.

## Problemas encontrados que a arquitetura precisa resolver

1. **Mods do Horizon são grandes.** O exemplo mais simples deu 5,6 MB de WebAssembly e 12,9 MB de código PowerPC, porque foi ligado com a API inteira. No Horizon a biblioteca padrão é compartilhada entre mods. Precisamos eliminar as chamadas não usadas e compartilhar a base, ou cabem poucos.
2. **`wasm2c` 1.0.34 erra em big-endian.** `memory.copy` e `memory.fill` ignoram a memória espelhada e corrompem dados. O teste contra o V8 pegou isso; a correção está em `tests/wasm/corrige_be.py`.
3. **Memória WebAssembly é little-endian.** O jogo não pode ler ponteiros do mod direto; toda troca passa por funções de acesso.
4. **Coletor de lixo.** O runtime Java de prova só aloca. O definitivo precisa de coleta incremental com teto de tempo por quadro. É o maior risco técnico do sistema de mods.
5. **Modelos viram código.** Boa parte dos 3,65 MB do FNaF são construtores de modelos. Eles serão executados na conversão e guardados como dados.
6. **`AtomicU64`.** O Rust não oferece esse tipo no alvo de 32 bits. O Xenon tem as instruções; a solução definitiva é um alvo Rust próprio.

## Jogo

| Camada | Proposta |
| --- | --- |
| Linguagem | Regras e mundo em Rust, aproveitando partes do Horizon sob LGPL; plataforma e gráficos em C/C++ |
| Gráficos | Renderizador novo para a GPU Xenos. O do Horizon não serve |
| Mundo | Seções 16×16×16 com paleta, como o Horizon; geração em thread separada |
| Threads | 3 núcleos, 6 threads: simulação, malha e geração, renderização, áudio, streaming e mods |
| Assets | Montados no PC/nuvem a partir da cópia do jogador; nunca publicados |

### Orçamento de memória (estimativa, não medida)

| Uso | MiB |
| --- | --- |
| Sistema e tela | 60 |
| Código do jogo | 30 |
| Texturas | 80 |
| Malhas do terreno | 90 |
| Mundo carregado (distância 8, 289 colunas) | 40 |
| Entidades, IA e geração | 40 |
| Áudio | 20 |
| **Mods, código e dados** | **100** |
| Folga | 52 |
| Total | 512 |

FPS só vira meta depois de medido na V003. A tela alvo é 1280×720.

## Riscos

| Risco | Gravidade | Como reduzir |
| --- | --- | --- |
| Sem SDK na nuvem para gerar o XEX | Alta | V001 gera o XEX com ferramentas próprias e abre no Xenia daqui |
| Pausas do coletor de lixo | Alta | Protótipo com teto de tempo antes da V013 |
| Driver da GPU sem as bibliotecas da Microsoft | Alta | V003 dedicada só a isso |
| Tamanho do conteúdo moderno | Alta | Entrar por partes, medindo memória a cada versão |
| Tamanho do projeto (Horizon tem 4,18 milhões de linhas) | Muito alta | Escopo por versão, sem prometer paridade |

## Próxima etapa: V001

Um XEX nosso, sem código da Microsoft nem da Mojang, que liga, pinta a tela, mostra um texto e responde ao controle.

Critérios para passar:

1. O XEX é gerado só com ferramentas da nuvem, com SHA-256 registrado.
2. Abre no Xenia sem erro (XENIA_TESTED).
3. Um dos testes Java deste repositório roda **dentro do XEX** e dá o mesmo resultado do Java real.
4. Ele abre no console d'Ele (REAL_XBOX_TESTED só com a confirmação d'Ele).

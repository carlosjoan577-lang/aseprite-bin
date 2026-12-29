# Avisos de terceiros

| Projeto | Licença | Uso aqui |
| --- | --- | --- |
| [Horizon](https://github.com/horizon-rust/horizon), commit `ec103f73863e7c82b0de8d8499a990bf75b0d7a1` | LGPL-3.0-or-later (código anterior à migração também MIT) | Base do jogo. A partir da V002 há trechos copiados em `versions/*/jogo/src/horizon/`, cada um com o arquivo de origem. `tools/importa_horizon.py` faz a cópia e lista as trocas. O crate `ultra-jogo` inteiro usa a mesma licença (`jogo/LICENSE`). |
| [WABT / wasm2c](https://github.com/WebAssembly/wabt) 1.0.34 | Apache-2.0 | Ferramenta externa dos testes (instalada pelo sistema). Não incluída. |
| [DejaVu Sans Mono](https://dejavu-fonts.github.io/) 2.37 | Bitstream Vera + domínio público | Letras da interface, desenhadas dentro do XEX. Licença em `versions/V001/docs/LICENCA_DEJAVU.txt`. |
| [libm](https://github.com/rust-lang/compiler-builtins) 0.2.16 (Rust) | MIT | Seno, cosseno e raiz no XEX. |
| Bibliotecas `core` e `alloc` do Rust 1.100.1 | MIT ou Apache-2.0 | Ligadas no XEX. |
| libgcc (GCC 13) | GPL-3.0 com a GCC Runtime Library Exception | Rotinas de apoio do compilador, ligadas no XEX. |
| [Xenia Canary](https://github.com/xenia-canary/xenia-canary), commit `9f27f985` | BSD-3-Clause | Emulador dos testes. Não incluído. |
| [libxenon](https://github.com/Free60Project/libxenon) (free60.org) | BSD, conforme o projeto | Consultada para os valores de partida dos registradores da GPU e a ordem da cópia da tela (`versions/V003/platform/xbox360/gpu.c`). Nenhum arquivo incluído. |
| Minecraft (Mojang/Microsoft) | Proprietário | **Nenhum código ou asset incluído.** O jogo monta os dados a partir da cópia do próprio jogador, como o Horizon faz. |
| Forge 1.12.2 | LGPL-2.1 (código do Forge) | Só a interface pública foi consultada. Nada copiado. |
| FNaF Universe, Bookworm | Dos respectivos autores | Usados só como entrada de teste local. Não incluídos nem redistribuídos. |

Ao distribuir um XEX que contenha código do Horizon, a LGPL exige entregar o código-fonte da parte LGPL e permitir religar o programa com uma versão modificada dela. O repositório inclui os scripts de link para cumprir isso.

## xsdk e libxenon
A plataforma do console, a partir da V009T3, usa a sequência de vídeo do xsdk (MIT, Copyright (c) 2026 Mena) e da libxenon (BSD, Copyright (c) 2009 free60.org). Textos em `versions/V009T3/LICENCAS_TERCEIROS.md`.

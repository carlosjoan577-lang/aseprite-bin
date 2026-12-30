# V014 — correções do teste da V013 no console
XEX: `out/ultra360_v014.xex`, SHA-256 `5d27a46c880a45b63635e752402ba777dd7261aad22d82430acd31fd5527ff9e`. Pacotes ao lado dele, todos do jogador e fora do repositório: `ultra360_texturas.bin`, `ultra360_menus.bin`, `ultra360_mobs.bin`, `ultra360_fnaf.bin`, `ultra360_fnaf_sons.bin`, `ultra360_sons.bin` e `ultra360_musica_00.bin` a `_11.bin`. **Texturas, mobs e FNaF mudaram: os da V013 não servem.**

## Novo
- Configurações de vídeo: distância (3 a 12 chunks), névoa, nuvens, partículas, brilho, campo de visão, balanço, folhas, céu, luz suave e desempenho (`jogo/src/video.rs`).
- Distância padrão de 8 chunks; o que fica atrás do terreno não é desenhado. Névoa só no fim da distância, na cor do horizonte.
- Brilho animado na estrela do Nether, maçã dourada encantada e frasco de experiência.
- Lula e lula brilhante nadam como no Java. Pernas de humanoides e golens, que ficavam paradas, voltaram a andar.
- Ícones de portas, lampião das almas e corrente corrigidos.
- FNaF: `docs/V014_FNAF.md`. Todos os colocáveis conferidos um a um: `docs/V014_INSPECAO.md`.

## Limitações
As da V013. Desempenho e memória com 8 a 12 chunks só foram vistos no Xenia, que não mede o console.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (ver `results/`). **Console: NÃO TESTADO.**

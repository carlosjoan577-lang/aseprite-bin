# V015 — mods Sodium e Distant Horizons, câmeras do FNaF e saves por região
XEX: `out/ultra360_v015.xex`, SHA-256 `58ed4a1f0faadba5c62a3bbb3eb774465f13491749217dadf2f81a8e5a1b10f9`. Pacotes ao lado dele, todos do jogador e fora do repositório, com os mesmos nomes da V014. **Só `ultra360_fnaf.bin` mudou** (ganhou a estática das câmeras); o da V014 ainda abre, sem a estática.

## Novo
- Aba Mods com quatro mods, todos desligados por padrão. X abre as opções do mod escolhido.
- **Sodium** (`jogo/src/sodio.rs`): troca as Configurações de vídeo por um menu em páginas, com explicação e impacto de cada opção; X aplica, Y desfaz. É só o menu, escrito do zero: nada do código ou da arte do Sodium.
- **Distant Horizons** (`jogo/src/longe.rs`): terreno simplificado além dos chunks de verdade, de 16 a 64 chunks (padrão 32), com três níveis de detalhe. Sai da semente e do que o jogador construiu. Também é motor próprio, sem código do mod.
- **Saves por região** (`jogo/src/salvo.rs`): cada 8x8 chunks alterados têm seu arquivo, em duas vagas com conferência; só as regiões mexidas são regravadas. Acaba o limite de 1 MB por mundo. Mundos antigos são convertidos na primeira gravação e, depois disso, a V014 não vê as construções deles.
- Aviso vermelho na tela quando o mundo não é gravado ou uma parte não pode ser lida. Se falhar em "Salvar e sair", a primeira saída é recusada.
- X na tela Criar mundo abre o teclado do Xbox para a semente: número vale por si, palavra vale o `hashCode` do Java, vazio sorteia.
- Câmeras do FNaF pelo Security Tablet: `docs/V015_FNAF.md`.

## Limitações
- As da V014. O terreno distante e o teclado só foram vistos no Xenia, que não mede o console.
- O alcance 64 com detalhe alto passa da memória reservada: as peças mais distantes não aparecem.
- Se as duas vagas de uma região estragarem, as construções dela se perdem; o resto do mundo abre.

## Estado
HOST_TESTED, POWERPC_BUILD_TESTED, XEX_BOOT_TESTED, XENIA_TESTED (ver `results/`). **Console: NÃO TESTADO.**

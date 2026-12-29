# V009T2 — correção da GPU no console
Mesmo jogo da V009. Só mudam a partida do vídeo, a troca de tela e o registro.

XEX: `out/ultra360_v009t2.xex`, SHA-256 `18831f5738236a659eca8f867efce598e6aefc4bf9e8d3133715686a70f996b4`.

A V009T abriu no Xbox 360 e parou com a tela preta. O que foi corrigido está em `docs/RESULTADO_CONSOLE.md`.

## Arquivos ao lado do XEX
- `ultra360_texturas.bin`: texturas (opcional).
- `ultra360_gpu.bin`: microcódigo da GPU (opcional), tirado do jogo do dono do console por `tools/gpu_microcodigo.py`. É pessoal e não entra no repositório.

## Se parar de novo
O registro `ultra360_v009t2.log` traz a última etapa que a GPU terminou, os registradores da fila e o modo da TV. Os três primeiros quadros 3D são conferidos um a um.

## Estado
XENIA_TESTED (14 de 14) e testes do PC aprovados. **Console: NÃO TESTADO.** O Xenia faz a troca de tela sozinho e não confere quase nada desta lista: passar nele não prova a correção.

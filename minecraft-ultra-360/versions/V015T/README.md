# V015T — teste de imagem para emuladores
XEX: `out/ultra360_v015t.xex`, SHA-256 `3da1edadfba6fdeabd8ed29ff3f2f5cc7d8857852cfd15f76441f6b0ee42454c`. Fica na mesma pasta da V015 e usa os mesmos pacotes e mundos.

A V015 roda no X360 Mobile (Android), mas a tela fica preta: o registro mostra título montado, quadros respondidos pela GPU e nenhum erro. Esta versão abre antes do jogo uma tela com sete faixas (`gpu_teste`, em `platform/xbox360/gpu.c`). A legenda é escrita pelo processador, e a faixa vem da GPU:
- vermelho: a cópia da EDRAM não chegou à memória;
- preto: chegou, mas vazia;
- azul: a cópia funciona e aquele desenho se perdeu;
- verde: certo. A faixa 1 não tem desenho, então o certo é azul.

A abre o jogo. Fora isso é a V015, com a espera pela GPU de 10 s em vez de 1 a 2 s: no modo `fsi` do Xenia o jogo desistia de uma GPU só lenta.

**Estado:** XENIA_TESTED (as sete faixas certas; sem os recursos que faltam em GPUs de celular, a 4 fica azul). As suítes completas não foram repetidas. Console e X360 Mobile: NÃO TESTADO.

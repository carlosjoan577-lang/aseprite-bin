# V015U — modo de imagem para o X360 Mobile
XEX: `out/ultra360_v015u.xex`, SHA-256 `eddf9deb11af7dde8f61e594f834df460ba279d518ad8eee614c1157862ffe18`. Fica na mesma pasta da V015 e usa os mesmos pacotes e mundos.

## O que o teste da V015T mostrou
No X360 Mobile, as faixas 4 (retângulo) e 5 (corte desligado) saíram verdes; 2, 3, 6 e 7 ficaram azuis: a cópia para a tela funciona, mas os triângulos com o corte do espaço de recorte ligado somem. No Xenia, retângulos e desenhos sem corte usam `depthClampEnable`; os outros não (`IsZClipped` em `draw_util.h`).

Um disfarce do Vulkan que descarta os desenhos do jogo sem `depthClampEnable` repetiu no PC as duas telas do celular. Isso confirma quais desenhos se perdem; o motivo dentro do emulador ou do driver do celular não é conhecido.

## O que mudou
- Ao abrir, uma tela mostra cinco modos (`MODO`, em `platform/xbox360/gpu.c`): escolhe-se um que apareça verde. O 2 vem marcado e desliga o corte (`PA_CL_CLIP_CNTL` 0x00090000).
- A escolha fica em `ultra360_imagem.cfg`; segurar BACK ao abrir volta à tela.
- O modo 1 é o do console, com os mesmos valores da V015. Os outros são só para emuladores.

## Estado
HOST_TESTED (jogo, UMR e plataforma), XENIA_TESTED: 14 de 14 no modo 1; modo 2 no Xenia com o disfarce: título, menus e mundo. X360 Mobile e console: NÃO TESTADO.

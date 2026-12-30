# Constantes do VS: c0-c3 linhas da matriz; c4 posição da seção em relação à câmera; c5 escala (posição, uv u, uv v, face);
#   c6 névoa (escala, soma, névoa de perto, 1); c7 luz (força do céu, luz mínima, 1, brilho de 0 a 1); c8 = (4, -3, 0, 1).
# Constantes do PS: c0.x corte do alfa; c1 cor da névoa.

# mundo: 16 bytes por vértice: x y z i16, luz do bloco e do céu u8, u v u16, cor
vs mundo
  vfetch r1.xyz1 16_16_16_16 off=0 stride=4 int signed
  vfetch r2.xy01 16_16 off=2 stride=4 int
  vfetch r3.xyzw 8_8_8_8 off=3 stride=4
  vfetch r4.zw__ 8_8_8_8 off=1 stride=4
  mad r1.xyz, r1, c5.x, c4
  # luz: maior entre bloco e céu; brilho = l / (4 - 3 l)
  mul r4.y, r4.y, c7.x
  max r4.x, r4.x, r4.y
  mad r4.y, r4.x, c8.y, c8.x
  rcp r4.z, r4.y
  mul r4.x, r4.x, r4.z
  # brilho: l + (1 - (1 - l)^4 - l) * ajuste
  add r4.y, c7.z, -r4.x
  mul r4.y, r4.y, r4.y
  mul r4.y, r4.y, r4.y
  add r4.y, c7.z, -r4.y
  add r4.y, r4.y, -r4.x
  mad r4.x, r4.y, c7.w, r4.x
  max r4.x, r4.x, c7.y
  mul r3.xyz, r3, r4.x
  dp3 r4.y, r1, r1
  sqrt r4.z, r4.y
  mad r2.z sat, r4.z, c6.x, c6.y
  # os bits altos de u dizem a face (ver cena.rs); c5.w = 1/8192 separa
  mul r5.x, r2.x, c5.w
  floor r5.x, r5.x
  mul r2.xy, r2.xyxy, c5.yzyz
  add r2.x, r2.x, -r5.x
  add r2.x, r2.x, -r5.x
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 2
  mov o0, r2
  mov o1, r3

# geral: 24 bytes por vértice: x y z f32, u v f32, cor
vs geral
  vfetch r1.xyz1 32_32_32_float off=0 stride=6
  vfetch r2.xy01 32_32_float off=3 stride=6
  vfetch r3.xyzw 8_8_8_8 off=5 stride=6
  dp3 r4.y, r1, r1
  sqrt r4.z, r4.y
  mad r2.z sat, r4.z, c6.x, c6.y
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 2
  mov o0, r2
  mov o1, r3

ps recorte
  tfetch r2.xyzw r0.xy t1
  mul r2, r2, r1
  kill_gt c0.x, r2.w
  add r3.xyz, r2, -c1
  mad r2.xyz, r3, r0.z, c1
  alloc cor
  mov oC0, r2

ps cheio
  tfetch r2.xyzw r0.xy t1
  mul r2, r2, r1
  add r3.xyz, r2, -c1
  mad r2.xyz, r3, r0.z, c1
  alloc cor
  mov oC0, r2

# cor pura, para limpar a tela no começo do quadro
ps cor
  alloc cor
  mov oC0, r1

# ======== Shaders: o visual do E-LITE 5.1.5 (LGPL-3.0; ver LICENCAS_TERCEIROS.md) refeito para esta GPU ========
# VS: c4.w face de quem não marca a face; c9 = (0, 1, 2, 3); c10 e c11 sol em cada face; c12 e c13 clareza de cada face;
#   c14 luz do céu, c15 luz mínima, c16 tocha; c17 a c19 do mundo para o mapa de sombra; c20 névoa longe do sol, c21 o que o sol soma;
#   c22 direção do sol e escala da distância guardada no alfa; c23 fase do vento; c24 = (1/2pi, 2pi, -pi, 0,5); c25 beira do mapa, sobra, força do vento; c29 e c30 folga da sombra em cada face.
# PS: c2 cor do sol; c3 = (1/lado, lado, 255, 0,5); c4 curva da imagem; c5 os quatro pontos da sombra; c6 junta a profundidade.
# O alfa do que é cheio guarda log2(1 + distância) / 10, para a água saber a própria fundura.

vs luz
  vfetch r1.xyz1 16_16_16_16 off=0 stride=4 int signed
  vfetch r2.xy01 16_16 off=2 stride=4 int
  vfetch r3.xyzw 8_8_8_8 off=3 stride=4
  vfetch r4.zw__ 8_8_8_8 off=1 stride=4
  mad r1.xyz, r1, c5.x, c4
  # os bits altos de u dizem a face (ver cena.rs); c5.w = 1/8192 separa
  mul r5.x, r2.x, c5.w
  floor r5.x, r5.x
  mul r2.xy, r2.xyxy, c5.yzyz
  add r2.x, r2.x, -r5.x
  add r2.x, r2.x, -r5.x
  add r5.x, r5.x, c4.w
  # tabelas por face: r6 = 0 na coluna das faces 0 a 3, r7 na das faces 4 a 7
  add r6, r5.xxxx, -c9
  add r7, r6, -c8.xxxx
  cndeq r8, r6, c10, c8.zzzz
  cndeq r9, r7, c11, c8.zzzz
  add r8, r8, r9
  dp4 r5.y, r8, c8.wwww
  cndeq r8, r6, c12, c8.zzzz
  cndeq r9, r7, c13, c8.zzzz
  add r8, r8, r9
  dp4 r5.z, r8, c8.wwww
  mul r3.xyz, r3, r5.z
  cndeq r8, r6, c29, c8.zzzz
  cndeq r9, r7, c30, c8.zzzz
  add r8, r8, r9
  dp4 r5.w, r8, c8.wwww
  # vento: só a face 7 balança, e só onde bate o céu
  add r8, r1.xzxz, -r1.yxyx
  mad r8, r8, c24.x, c23
  frc r8, r8
  mad r8, r8, c24.y, c24.z
  sin r9.x, r8.x
  sin r9.y, r8.y
  cos r9.z, r8.z
  cos r9.w, r8.w
  add r9.xy, r9.xzxz, r9.ywyw
  mul r9.xy, r9, r4.y
  mul r9.xy, r9, r4.y
  cndeq r9.xy, r7.wwww, r9, c8.zzzz
  mad r1.xz, r9.xxyy, c25.w, r1
  dp3 r6.x, r1, r1
  sqrt r6.y, r6.x
  rcp r6.z, r6.y
  # névoa: quanto ainda se vê através da do fim da vista ou da de perto, a que for mais fechada; a cor pende para a do sol
  mul r6.x, r6.y, c6.z
  exp r6.x, r6.x
  mad r2.z sat, r6.y, c6.x, c6.y
  min r2.z, r2.z, r6.x
  mul r7.xyz, r1, r6.z
  dp3 r6.w, r7, c22
  mad r6.w sat, r6.w, c24.w, c24.w
  mul r6.w, r6.w, r6.w
  mul r6.w, r6.w, r6.w
  mov r10.xyz, c20
  mad r10.xyz, c21, r6.w, r10
  # luz do céu, das tochas e do sol, com as curvas do E-LITE
  mul r4.z, r4.y, r4.y
  mov r11.xyz, c14
  add r11.xyz, r11, -c15
  mad r11.xyz, r11, r4.z, c15
  sqrt r6.x, r4.x
  mul r6.x, r6.x, r4.x
  mul r8.x, r4.x, r4.x
  mul r8.x, r8.x, r8.x
  mul r8.x, r8.x, r8.x
  mul r8.x, r8.x, r8.x
  add r6.x, r6.x, r8.x
  mad r11.xyz, c16, r6.x, r11
  add r8.x, r6.y, c8.w
  log r8.x, r8.x
  mul r11.w, r8.x, c22.w
  mul r2.w, r5.y, r4.y
  dp4 r12.x, r1, c17
  dp4 r12.y, r1, c18
  dp4 r12.z, r1, c19
  # quanto mais de lado o sol bate, mais folga, senão a face faz sombra nela mesma
  add r12.z, r12.z, -r5.w
  mad r12.w sat, r6.y, c25.x, c25.y
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 5
  mov o0, r2
  mov o1, r3
  mov o2, r11
  mov o3, r12
  mov o4, r10

ps luz_recorte
  tfetch r5.xyzw r0.xy t1
  mul r5, r5, r1
  kill_gt c0.x, r5.w
  # sombra do sol: quatro pontos do mapa, misturados pela posição entre eles
  mad r6.xy, r3.xyxy, c3.y, -c3.w
  frc r7.xy, r6
  add r6.xy, r6, -r7
  mad r6, r6.xyxy, c3.x, c5
  tfetch r8.xyzw r6.xy t2
  tfetch r9.xyzw r6.zy t2
  tfetch r10.xyzw r6.xw t2
  tfetch r11.xyzw r6.zw t2
  dp3 r8.x, r8, c6
  dp3 r8.y, r9, c6
  dp3 r8.z, r10, c6
  dp3 r8.w, r11, c6
  sge r8, r8, r3.zzzz
  add r9.xy, r8.ywyw, -r8.xzxz
  mad r9.xy, r9, r7.x, r8.xzxz
  add r9.z, r9.y, -r9.x
  mad r9.x, r9.z, r7.y, r9.x
  add r9.x sat, r9.x, r3.w
  mul r9.x, r9.x, r0.w
  mov r9.yzw, c2.xxyz
  mad r9.xyz, r9.yzww, r9.x, r2
  mul r5.xyz, r5, r9
  add r9.xyz, r5, -r4
  mad r5.xyz, r9, r0.z, r4
  # curva de Uchimura nas medidas do E-LITE: reta até c4.x, depois encosta no branco devagar
  add r6.xyz, r5, -c4.x
  mul r7.xyz, r6, c4.y
  exp r8.x, r7.x
  exp r8.y, r7.y
  exp r8.z, r7.z
  mad r7.xyz, -r8, c4.z, c4.w
  cndge r5.xyz, r6, r7, r5
  mov r5.w, r2.w
  alloc cor
  mov oC0, r5

ps luz_cheio
  tfetch r5.xyzw r0.xy t1
  mul r5, r5, r1
  # sombra do sol: quatro pontos do mapa, misturados pela posição entre eles
  mad r6.xy, r3.xyxy, c3.y, -c3.w
  frc r7.xy, r6
  add r6.xy, r6, -r7
  mad r6, r6.xyxy, c3.x, c5
  tfetch r8.xyzw r6.xy t2
  tfetch r9.xyzw r6.zy t2
  tfetch r10.xyzw r6.xw t2
  tfetch r11.xyzw r6.zw t2
  dp3 r8.x, r8, c6
  dp3 r8.y, r9, c6
  dp3 r8.z, r10, c6
  dp3 r8.w, r11, c6
  sge r8, r8, r3.zzzz
  add r9.xy, r8.ywyw, -r8.xzxz
  mad r9.xy, r9, r7.x, r8.xzxz
  add r9.z, r9.y, -r9.x
  mad r9.x, r9.z, r7.y, r9.x
  add r9.x sat, r9.x, r3.w
  mul r9.x, r9.x, r0.w
  mov r9.yzw, c2.xxyz
  mad r9.xyz, r9.yzww, r9.x, r2
  mul r5.xyz, r5, r9
  add r9.xyz, r5, -r4
  mad r5.xyz, r9, r0.z, r4
  # curva de Uchimura nas medidas do E-LITE: reta até c4.x, depois encosta no branco devagar
  add r6.xyz, r5, -c4.x
  mul r7.xyz, r6, c4.y
  exp r8.x, r7.x
  exp r8.y, r7.y
  exp r8.z, r7.z
  mad r7.xyz, -r8, c4.z, c4.w
  cndge r5.xyz, r6, r7, r5
  mov r5.w, r2.w
  alloc cor
  mov oC0, r5

ps luz_vidro
  tfetch r5.xyzw r0.xy t1
  mul r5, r5, r1
  # sombra do sol: quatro pontos do mapa, misturados pela posição entre eles
  mad r6.xy, r3.xyxy, c3.y, -c3.w
  frc r7.xy, r6
  add r6.xy, r6, -r7
  mad r6, r6.xyxy, c3.x, c5
  tfetch r8.xyzw r6.xy t2
  tfetch r9.xyzw r6.zy t2
  tfetch r10.xyzw r6.xw t2
  tfetch r11.xyzw r6.zw t2
  dp3 r8.x, r8, c6
  dp3 r8.y, r9, c6
  dp3 r8.z, r10, c6
  dp3 r8.w, r11, c6
  sge r8, r8, r3.zzzz
  add r9.xy, r8.ywyw, -r8.xzxz
  mad r9.xy, r9, r7.x, r8.xzxz
  add r9.z, r9.y, -r9.x
  mad r9.x, r9.z, r7.y, r9.x
  add r9.x sat, r9.x, r3.w
  mul r9.x, r9.x, r0.w
  mov r9.yzw, c2.xxyz
  mad r9.xyz, r9.yzww, r9.x, r2
  mul r5.xyz, r5, r9
  add r9.xyz, r5, -r4
  mad r5.xyz, r9, r0.z, r4
  # curva de Uchimura nas medidas do E-LITE: reta até c4.x, depois encosta no branco devagar
  add r6.xyz, r5, -c4.x
  mul r7.xyz, r6, c4.y
  exp r8.x, r7.x
  exp r8.y, r7.y
  exp r8.z, r7.z
  mad r7.xyz, -r8, c4.z, c4.w
  cndge r5.xyz, r6, r7, r5
  alloc cor
  mov oC0, r5

# água: c26 = câmera em blocos, dentro da medida em que o desenho das ondas se repete, e 0,2; c27 = cor do sol; c28 = cor da água
vs agua
  vfetch r1.xyz1 16_16_16_16 off=0 stride=4 int signed
  vfetch r2.xy01 16_16 off=2 stride=4 int
  vfetch r3.xyzw 8_8_8_8 off=3 stride=4
  vfetch r4.zw__ 8_8_8_8 off=1 stride=4
  mad r1.xyz, r1, c5.x, c4
  # os bits altos de u dizem a face (ver cena.rs); c5.w = 1/8192 separa
  mul r5.x, r2.x, c5.w
  floor r5.x, r5.x
  mul r2.xy, r2.xyxy, c5.yzyz
  add r2.x, r2.x, -r5.x
  add r2.x, r2.x, -r5.x
  add r5.x, r5.x, c4.w
  # tabelas por face: r6 = 0 na coluna das faces 0 a 3, r7 na das faces 4 a 7
  add r6, r5.xxxx, -c9
  add r7, r6, -c8.xxxx
  cndeq r8, r6, c10, c8.zzzz
  cndeq r9, r7, c11, c8.zzzz
  add r8, r8, r9
  dp4 r5.y, r8, c8.wwww
  dp3 r6.x, r1, r1
  sqrt r6.y, r6.x
  rcp r6.z, r6.y
  # névoa: quanto ainda se vê através da do fim da vista ou da de perto, a que for mais fechada; a cor pende para a do sol
  mul r6.x, r6.y, c6.z
  exp r6.x, r6.x
  mad r2.z sat, r6.y, c6.x, c6.y
  min r2.z, r2.z, r6.x
  mul r7.xyz, r1, r6.z
  dp3 r6.w, r7, c22
  mad r6.w sat, r6.w, c24.w, c24.w
  mul r6.w, r6.w, r6.w
  mul r6.w, r6.w, r6.w
  mov r10.xyz, c20
  mad r10.xyz, c21, r6.w, r10
  # luz do céu, das tochas e do sol, com as curvas do E-LITE
  mul r4.z, r4.y, r4.y
  mov r11.xyz, c14
  add r11.xyz, r11, -c15
  mad r11.xyz, r11, r4.z, c15
  sqrt r6.x, r4.x
  mul r6.x, r6.x, r4.x
  mul r8.x, r4.x, r4.x
  mul r8.x, r8.x, r8.x
  mul r8.x, r8.x, r8.x
  mul r8.x, r8.x, r8.x
  add r6.x, r6.x, r8.x
  mad r11.xyz, c16, r6.x, r11
  # a cor da água é a luz que entra nela
  mul r5.y, r5.y, r4.y
  mov r9.xyz, c27
  mad r11.xyz, r9, r5.y, r11
  mul r11.xyz, r11, c28
  mov r11.w, r4.y
  # onde ler as ondas: x e z do mundo, andando com a altura para as quedas também se mexerem
  add r12.xy, r1.xzxz, c26
  add r5.x, r1.y, c26.z
  mad r12.xy, r5.x, -c26.w, r12
  mov r12.zw, r2.zzzz
  mov r12.w, r6.y
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 4
  mov o0, r12
  mov o1, r1
  mov o2, r11
  mov o3, r10

# c7 escalas das três ondas e alcance do reflexo; c8 tempo; c9 e c10 céu embaixo e em cima; c11 a c13 do mundo para a tela copiada (t4); c14 sol; c15 cor do sol
ps agua
  mad r5.xy, r0, c7.x, c8.xxxx
  mad r6.xy, r0, c7.y, c8.yyyy
  mad r7.xy, r0, c7.z, c8.xyxy
  tfetch r5.xyzw r5.xy t3
  tfetch r6.xyzw r6.xy t3
  tfetch r7.xyzw r7.xy t3
  mul r5.xy, r5, c16.x
  add r5.xy, r5, r6
  mad r5.xy, r7, c16.z, r5
  add r5.xy, r5, c16.w
  dp3 r9.x, r1, r1
  rsq r9.x, r9.x
  mul r10.xyz, r1, r9.x
  max r9.y, r10.y, -r10.y
  add r9.y, r9.y, c17.y
  mul r5.xy, r5, r9.y
  # normal da onda, sempre do lado de quem olha
  mov r11.x, r5.x
  mov r11.y, c17.x
  mov r11.z, r5.y
  dp3 r9.z, r11, r11
  rsq r9.z, r9.z
  mul r11.xyz, r11, r9.z
  cndge r11.y, r10.y, -r11.y, r11.y
  dp3 r12.x, r11, r10
  add r12.y sat, r12.x, c17.w
  mul r12.y, r12.y, r12.y
  mul r12.z, r12.x, c17.z
  mad r13.xyz, r11, r12.z, r10
  # céu refletido
  max r9.w, r13.y, c21.w
  sqrt r9.w, r9.w
  mov r14.xyz, c10
  add r14.xyz, r14, -c9
  mad r14.xyz, r14, r9.w, c9
  mul r14.xyz, r14, r2.w
  # a paisagem refletida: a própria tela, no ponto para onde o reflexo aponta
  mad r15.xyz, r13, c7.w, r1
  mov r15.w, c17.w
  dp4 r16.x, r15, c11
  dp4 r16.y, r15, c12
  dp4 r16.z, r15, c13
  rcp r16.w, r16.z
  mul r16.xy, r16, r16.w
  add r17.x, r16.y, -c20.w
  max r17.x, r17.x, -r17.x
  add r17.x, r17.x, r17.x
  add r17.x, c17.w, -r17.x
  mul r17.x sat, r17.x, c19.w
  cndge r17.x, r16.z, r17.x, c8.w
  # o fundo visto através da água, torto pelas ondas
  mov r1.w, c17.w
  dp4 r18.x, r1, c11
  dp4 r18.y, r1, c12
  dp4 r18.z, r1, c13
  rcp r18.w, r18.z
  mul r18.xy, r18, r18.w
  mad r18.w, r0.w, c18.x, c17.w
  rcp r18.w, r18.w
  mul r18.w, r18.w, c18.y
  mad r18.xy, r5, r18.w, r18
  tfetch r16.xyzw r16.xy t4
  tfetch r18.xyzw r18.xy t4
  add r16.xyz, r16, -r14
  mad r14.xyz, r16, r17.x, r14
  mul r17.y, r18.w, c18.z
  exp r17.y, r17.y
  add r17.y, r17.y, c18.w
  add r17.y, r17.y, -r0.w
  max r17.y, r17.y, c8.w
  mul r17.y, r17.y, r17.y
  mad r17.y, r17.y, c19.x, c19.y
  rcp r17.y, r17.y
  add r17.y, c17.w, -r17.y
  mov r19.xyz, c20
  mad r19.xyz, c21, r17.y, r19
  mul r18.xyz, r18, r19
  add r19.xyz, r2, -r18
  mad r18.xyz, r19, r17.y, r18
  mul r12.y, r12.y, c19.z
  add r14.xyz, r14, -r18
  mad r5.xyz, r14, r12.y, r18
  # o sol na água: um quadrado de luz quebrado pelas ondas
  dp3 r17.z, r13, c14
  mad r17.z sat, r17.z, c22.x, c22.y
  mul r17.z, r17.z, r2.w
  mov r19.xyz, c15
  mad r5.xyz, r19, r17.z, r5
  add r19.xyz, r5, -r3
  mad r5.xyz, r19, r0.z, r3
  # curva de Uchimura nas medidas do E-LITE: reta até c4.x, depois encosta no branco devagar
  add r6.xyz, r5, -c4.x
  mul r7.xyz, r6, c4.y
  exp r8.x, r7.x
  exp r8.y, r7.y
  exp r8.z, r7.z
  mad r7.xyz, -r8, c4.z, c4.w
  cndge r5.xyz, r6, r7, r5
  mov r5.w, c17.w
  alloc cor
  mov oC0, r5

# mapa de sombra: a profundidade vista do sol, em dois canais de 8 bits
vs sombra
  vfetch r1.xyz1 16_16_16_16 off=0 stride=4 int signed
  vfetch r2.xy01 16_16 off=2 stride=4 int
  mad r1.xyz, r1, c5.x, c4
  # os bits altos de u dizem a face (ver cena.rs); c5.w = 1/8192 separa
  mul r5.x, r2.x, c5.w
  floor r5.x, r5.x
  mul r2.xy, r2.xyxy, c5.yzyz
  add r2.x, r2.x, -r5.x
  add r2.x, r2.x, -r5.x
  dp4 r2.z, r1, c2
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 1
  mov o0, r2

ps sombra
  tfetch r1.xyzw r0.xy t1
  kill_gt c0.x, r1.w
  mul r2.x, r0.z, c3.z
  frc r2.y, r2.x
  add r2.x, r2.x, -r2.y
  mul r2.x, r2.x, c6.y
  mov r2.zw, c6.zzxx
  alloc cor
  mov oC0, r2

# criaturas, itens e mão: a cor da hora em c23 e a distância no alfa
vs geral_luz
  vfetch r1.xyz1 32_32_32_float off=0 stride=6
  vfetch r2.xy01 32_32_float off=3 stride=6
  vfetch r3.xyzw 8_8_8_8 off=5 stride=6
  dp3 r4.y, r1, r1
  sqrt r4.z, r4.y
  mad r2.z sat, r4.z, c6.x, c6.y
  add r4.x, r4.z, c8.w
  log r4.x, r4.x
  mul r2.w, r4.x, c22.w
  alloc pos
  dp4 oPos.x, r1, c0
  dp4 oPos.y, r1, c1
  dp4 oPos.z, r1, c2
  dp4 oPos.w, r1, c3
  alloc interp 2
  mov o0, r2
  mov o1, r3

ps geral_luz
  tfetch r2.xyzw r0.xy t1
  mul r2, r2, r1
  kill_gt c0.x, r2.w
  mul r2.xyz, r2, c23
  add r3.xyz, r2, -c1
  mad r2.xyz, r3, r0.z, c1
  mov r2.w, r0.w
  alloc cor
  mov oC0, r2

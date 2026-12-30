# Constantes do VS: c0-c3 linhas da matriz; c4 posição da seção em relação à câmera; c5 escala (posição, uv u, uv v);
#   c6 névoa (escala, soma, 0, 1); c7 luz (força do céu, luz mínima, 1, brilho de 0 a 1); c8 = (4, -3, 0, 1).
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
  mul r2.xy, r2.xyxy, c5.yzyz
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

# canto da área copiada da EDRAM para a memória, já em pontos da tela
vs copia
  vfetch r1.xy01 32_32_float off=0 stride=2
  alloc pos
  mov oPos, r1

# desenho vazio que faz valer a divisão dos registradores
vs treino
  alloc pos
  mov oPos, r0
  alloc interp 1
  mov o0, r0
ps treino
  alloc cor
  mov oC0, r0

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

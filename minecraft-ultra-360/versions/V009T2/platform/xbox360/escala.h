#ifndef ESCALA_H
#define ESCALA_H
#include <stdint.h>
typedef struct { int32_t x0, y0, x1, y1, larg, alt, tipo_v; float par_v[3]; int32_t tipo_h; float par_h[3]; } EscalaPedido; /* 0x38 bytes: a ordem é a do sistema */
typedef struct { uint32_t orig_xy, orig_wh, sai_xy, sai_wh, tela_wh; int32_t tipo_v, tipo_h; uint32_t hw[0x160]; } Escala;
/* tv: largura e altura do sinal; tv_real: largura que aparece; linhas entrelaçadas; relógios em MHz */
void escala_calcula(Escala *, const EscalaPedido *, uint32_t l, uint32_t a, uint32_t tv_l, uint32_t tv_a, uint32_t tv_real, int esticada, int entrelacada, uint32_t mhz_gpu, uint32_t mhz_ponto);
#endif

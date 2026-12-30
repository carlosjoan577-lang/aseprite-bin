#ifndef AUDIO_H
#define AUDIO_H
#include <stdint.h>
int audio_abre(void);                 /* 0 certo */
float *audio_vago(void);              /* 256 amostras da esquerda e, logo depois, 256 da direita */
void audio_manda(void);
void audio_ritmo(void);
uint32_t audio_conta(uint32_t qual);  /* 0 tocados, 1 mudos por atraso do jogo */
void audio_fecha(void);
#endif

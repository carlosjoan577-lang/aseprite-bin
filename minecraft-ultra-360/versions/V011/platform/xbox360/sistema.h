#ifndef SISTEMA_H
#define SISTEMA_H
#include <stdint.h>
/* memória em páginas de 64 KiB, zerada; NULL se não houver */
void *plat_paginas(uint32_t bytes);
void plat_devolve(void *);
uint32_t plat_ms(void);
uint32_t plat_us(void);                 /* dá a volta a cada 71 minutos: só para diferenças */
uint32_t plat_us_por_s(void);           /* confere o contador do processador contra o relógio do sistema */
int pad_le(uint32_t i, void *estado);   /* 0 ligado */
void pad_vibra(uint32_t i, uint32_t forte, uint32_t leve);
int arq_le(const char *nome, void *, uint32_t max);          /* bytes lidos ou -1 */
int arq_parte(const char *nome, uint32_t de, void *, uint32_t max); /* a partir de `de`; 0 no fim, -1 se não der */
int arq_grava(const char *nome, const void *, uint32_t n);   /* 0 certo */
void plat_registra(const char *);
#endif

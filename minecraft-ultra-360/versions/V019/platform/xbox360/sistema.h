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
/* Uma pasta aberta por vez. */
int pasta_abre(const char *);                                /* 0 certo */
int pasta_prox(char nome[256], uint32_t *tam);               /* 1 arquivo, 2 pasta, 0 acabou */
void pasta_fecha(void);
uint32_t pasta_erro(void);                                 /* resposta do sistema à última operação de pasta */
int teclado_abre(uint32_t usuario, const uint16_t *padrao, int chat); /* teclado do Xbox na tela; 0 se abriu */
int teclado_olha(uint16_t *texto, uint32_t n);           /* -1 esperando, 0 cancelado, 1 pronto */
void perfil_nome(uint32_t i, char nome[16]);                 /* vazio sem perfil */
void plat_registra(const char *);
int linha_cria(void (*rotina)(uint32_t), uint32_t dado, uint32_t nucleo); /* uma linha de execução na linha 0-5 do processador; 0 se deu certo */
uint32_t linha_quem(void);                                  /* valor próprio da linha que chama */
void linha_dorme(uint32_t ms);
#endif

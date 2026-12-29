/* Ultra Mod Runtime (UMR): interface para quem hospeda a runtime (jogo, teste ou ferramenta).
   A UMR não conhece o jogo, o Minecraft nem o Xbox: tudo que ela usa de fora entra por UmrPlataforma. */
#ifndef UMR_H
#define UMR_H
#include <stddef.h>
#include <stdint.h>
#define UMR_VERSAO "0.1"
#define UMR_ABI 1 /* muda quando o código gerado pelo jaot deixa de combinar com a runtime */

typedef struct {
    void *ctx;
    void *(*reserva)(void *ctx, uint32_t bytes); /* memória zerada, alinhada em 64 KiB; NULL se não houver */
    void (*registra)(void *ctx, const char *msg);
    void (*fatal)(void *ctx, const char *msg);   /* não pode voltar */
} UmrPlataforma;

typedef struct { uint32_t heap_bytes; } UmrConfig; /* teto fixo: a runtime nunca passa disso */
typedef struct UmrModulo UmrModulo;               /* um mod convertido; o jaot gera umr_modulo_<nome> */

typedef struct {
    uint32_t teto, reservado, usado;   /* bytes: limite, em blocos já abertos, em objetos */
    uint32_t objetos, falhas;          /* alocações feitas; alocações recusadas por falta de memória */
} UmrMemoria;
typedef struct { uint32_t vivos, vivos_bytes, soltos; } UmrRastreio;

int umr_inicia(const UmrPlataforma *, const UmrConfig *);  /* 0 certo */
int umr_registra_modulo(const UmrModulo *);                /* 0 certo, 1 ABI diferente, 2 sem vaga */
void umr_anexa_pilha(void *base);                          /* início da pilha da thread que roda código Java */
void umr_memoria(UmrMemoria *);
const char *umr_excecao(void);                             /* nome da exceção pendente ou NULL */
void umr_limpa_excecao(void);

/* Fase de marcação do futuro coletor: percorre raízes, pilha e objetos e conta o que está vivo.
   Não libera nada nesta versão. */
void umr_rastreia(UmrRastreio *);
#endif

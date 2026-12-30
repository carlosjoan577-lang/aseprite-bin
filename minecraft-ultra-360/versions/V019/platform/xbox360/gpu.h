#ifndef GPU_H
#define GPU_H
#include <stdint.h>
/* 3D pela GPU. Depois de gpu_inicia, cada quadro é: gpu_abre, estados e desenhos, gpu_fecha. */
enum { GPU_PRISMAS = 13, GPU_TRIANGULOS = 4 };              /* quatro vértices por face; três por triângulo */
enum { GPU_MUNDO, GPU_GERAL, GPU_LUZ, GPU_AGUA, GPU_SOMBRA, GPU_GERAL_LUZ };                              /* formatos de vértice: ver shaders.xsh */
enum { GPU_Z = 1, GPU_Z_GRAVA = 2, GPU_MISTURA = 4, GPU_FUNDO_SOME = 8, GPU_RECORTE = 16, GPU_SOMA = 32, GPU_SEM_COR = 64, GPU_DOBRA = 128 };
int gpu_inicia(void);                                       /* 0 certo */
void *gpu_memoria(uint32_t bytes);                          /* memória física vista pela CPU e pela GPU; só para gravar */
int gpu_textura(int slot, uint32_t l, uint32_t a, uint32_t niveis, const uint32_t *argb);  /* níveis seguidos, do maior ao menor */
void gpu_textura_parte(int slot, uint32_t nivel, uint32_t x, uint32_t y, uint32_t l, uint32_t a, const uint32_t *argb);
int gpu_abre(uint32_t cor);                                 /* 0 certo; cor do fundo deste quadro */
void gpu_estado(int formato, uint32_t estado, int slot);
void gpu_vs(uint32_t c, const float *v, uint32_t n);        /* n constantes de 4 números */
void gpu_ps(uint32_t c, const float *v, uint32_t n);
void gpu_janela(int x, int y, int l, int a);                /* recorte em pontos da tela */
void *gpu_solto(uint32_t bytes);                            /* vértices que valem só neste quadro; NULL se acabou */
void gpu_desenha(int tipo, const void *v, uint32_t vertices);
/* Shaders: texturas em que a GPU desenha, e texturas a mais para um desenho. */
enum { GPU_LISA = 1, GPU_REPETE = 2, GPU_ESPELHA = 4 };
int gpu_alvo(int slot, uint32_t l, uint32_t a);             /* 0 certo; textura vazia para as três de baixo */
void gpu_textura_em(int constante, int slot, int modo);     /* constantes 2 a 4 */
void gpu_sombra_abre(uint32_t lado);                        /* logo depois de gpu_abre: desenha num quadrado branco em vez da tela */
void gpu_sombra_fecha(int slot);                            /* guarda na textura e volta para a tela, limpa */
void gpu_copia_cena(int slot);                              /* a tela como está, para o que vem depois ler */
int gpu_fecha(void);                                        /* mostra; 0 certo, 1 a GPU não respondeu */
enum { GPU_MODOS = 5 }; const char *gpu_modo_nome(int);
void gpu_modo(int);                                         /* antes do primeiro quadro do jogo */
int gpu_teste(void);                                        /* um quadro da escolha do modo de imagem; 0 certo */
typedef struct { uint32_t comandos, desenhos, vertices, espera_us; } GpuMedida;
extern GpuMedida g_gpu_medida;
#endif

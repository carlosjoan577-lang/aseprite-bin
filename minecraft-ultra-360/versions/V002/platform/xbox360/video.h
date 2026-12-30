#ifndef VIDEO_H
#define VIDEO_H
#include <stdint.h>
enum { LARG = 1280, ALT = 720 };
typedef enum { VIDEO_NADA, VIDEO_DIRETO, VIDEO_ANEL } VideoModo;
extern VideoModo g_video;
extern volatile uint32_t g_vblank;
int video_memoria(void);      /* 0 certo: reserva as telas e tenta mostrar uma sem usar a GPU */
int video_liga(void);         /* 0 certo: liga a fila de comandos da GPU */
void video_recorte(int x, int y, int l, int a); /* nada é desenhado fora dele */
void video_ret(int x, int y, int l, int a, uint32_t rgb);
int video_texto(int x, int y, int grande, uint32_t rgb, const char *utf8); /* devolve o x final */
uint32_t video_bloco(uint32_t x, uint32_t y);
void video_mostra(void);      /* envia só o que mudou e troca a tela */
#endif

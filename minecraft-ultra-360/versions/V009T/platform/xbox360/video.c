/* Vídeo: a CPU desenha, a GPU só exibe. O renderizador de verdade é assunto da V009. */
#include "video.h"
#include <string.h>
#include "fonte.h"
#include "kernel.h"
#include "sistema.h"
enum { ANEL = 0x8000, PALAVRAS = ANEL / 4, BL = 32, NX = LARG / BL, NY = (ALT + BL - 1) / BL, ALT_MEM = NY * BL };
#define GPU(r) (*(volatile uint32_t *)(0x7FC80000u + (r) * 4u))
enum { CP_RB_WPTR = 0x1C5, D1GRPH_PRIMARY = 0x1844, D1GRPH_PITCH = 0x1848 };
VideoModo g_video;
volatile uint32_t g_vblank;
void video_interrupcao(void);
static uint32_t *g_fundo, *g_tela[2], *g_anel, *g_volta; /* g_fundo: linear, em cache */
static uint8_t g_sujo[2][NY][NX];
static uint32_t g_pos, g_vez, g_sis[37], g_sis2;

static void *fisica(uint32_t n, uint32_t alinha) { return MmAllocatePhysicalMemoryEx(0, n, 0x20000404 /* páginas grandes, leitura e escrita, write-combine */, 0, 0xFFFFFFFF, alinha); }
static void ordem(void) { __asm__ volatile("sync" ::: "memory"); }

int video_memoria(void) {
    void *p = 0; uint32_t n = LARG * ALT_MEM * 4;
    plat_registra("video: memoria do fundo");
    if (NtAllocateVirtualMemory(&p, &n, 0x20003000, 4, 0) < 0 || !p) return 1;
    g_fundo = p; memset(p, 0, LARG * ALT_MEM * 4);
    plat_registra("video: memoria das telas");
    for (int i = 0; i < 2; i++) {
        if (!(g_tela[i] = fisica(LARG * ALT_MEM * 4, 0x10000))) return 1;
        memset(g_tela[i], 0, LARG * ALT_MEM * 4);
    }
    plat_registra("video: tela direta");
    /* mostra a tela pelo controlador de vídeo já ligado pelo sistema: serve para ver em que etapa parou */
    GPU(D1GRPH_PRIMARY) = MmGetPhysicalAddress(g_tela[0]); GPU(D1GRPH_PITCH) = LARG; ordem();
    g_video = VIDEO_DIRETO;
    return 0;
}
static uint32_t log2i(uint32_t v) { return 31 - (uint32_t)__builtin_clz(v); }
/* abre n palavras seguidas no anel; se não couberem até o fim, completa com comandos vazios */
static uint32_t *abre(uint32_t n) {
    uint32_t ini = agora_ms();
    if (g_pos + n > PALAVRAS) { while (g_pos < PALAVRAS) g_anel[g_pos++] = 0x80000000; g_pos = 0; }
    for (;;) { /* espera a GPU sair do trecho */
        uint32_t livre = (*(volatile uint32_t *)g_volta - g_pos - 1) & (PALAVRAS - 1);
        if (livre >= n || agora_ms() - ini > 500) break;
        espera_ms(1);
    }
    return g_anel + g_pos;
}
static void envia(uint32_t n) { g_pos = (g_pos + n) & (PALAVRAS - 1); ordem(); GPU(CP_RB_WPTR) = g_pos; ordem(); }

int video_liga(void) {
    if (!(g_anel = fisica(ANEL, ANEL)) || !(g_volta = fisica(4096, 4096))) return 1;
    memset(g_volta, 0, 4096);
    plat_registra("video: VdInitializeEngines");
    if (!VdInitializeEngines(0x4F810000, 0, 0, 0, 0)) return 2; /* sem microcódigo próprio: ver docs/LIMITACOES.md */
    plat_registra("video: interrupcao");
    VdSetGraphicsInterruptCallback(video_interrupcao, 0);
    VdSetSystemCommandBufferGpuIdentifierAddress(0);
    plat_registra("video: anel");
    VdInitializeRingBuffer(MmGetPhysicalAddress(g_anel), log2i(ANEL) - 3);
    VdEnableRingBufferRPtrWriteBack(MmGetPhysicalAddress(g_volta), log2i(ANEL) - 9);
    VdSetSystemCommandBufferGpuIdentifierAddress(MmGetPhysicalAddress(g_volta) + 64);
    plat_registra("video: ME_INIT");
    /* ME_INIT: 18 palavras de estado inicial do processador de comandos */
    static const uint32_t ini[19] = {0xC0114800, 0x3FF, 0, 0, 0x80, 0x100, 0x180, 0x200, 0x280, 0x300, 0x380, 0x00010800, 7};
    uint32_t *c = abre(19);
    for (int i = 0; i < 19; i++) c[i] = ini[i];
    envia(19);
    for (uint32_t t = agora_ms(); *(volatile uint32_t *)g_volta != g_pos; espera_ms(1)) if (agora_ms() - t > 1000) return 3;
    plat_registra("video: anel respondeu");
    VdGetSystemCommandBuffer(g_sis, &g_sis2);
    g_video = VIDEO_ANEL;
    return 0;
}

static int g_x0, g_y0, g_x1 = LARG, g_y1 = ALT;
void video_recorte(int x, int y, int l, int a) { g_x0 = x < 0 ? 0 : x; g_y0 = y < 0 ? 0 : y; g_x1 = x + l > LARG ? LARG : x + l; g_y1 = y + a > ALT ? ALT : y + a; }
static void suja(int x, int y, int l, int a) {
    for (int j = y / BL; j <= (y + a - 1) / BL; j++) for (int i = x / BL; i <= (x + l - 1) / BL; i++) g_sujo[0][j][i] = g_sujo[1][j][i] = 1;
}
void video_ret(int x, int y, int l, int a, uint32_t c) {
    if (x < g_x0) l -= g_x0 - x, x = g_x0;
    if (y < g_y0) a -= g_y0 - y, y = g_y0;
    if (x + l > g_x1) l = g_x1 - x;
    if (y + a > g_y1) a = g_y1 - y;
    if (l <= 0 || a <= 0) return;
    for (int j = y; j < y + a; j++) for (int i = x; i < x + l; i++) g_fundo[j * LARG + i] = c;
    suja(x, y, l, a);
}
static uint32_t mistura(uint32_t f, uint32_t c, uint32_t k) { /* k: 0 a 255 */
    k += k >> 7;
    uint32_t rb = ((f & 0xFF00FF) * (256 - k) + (c & 0xFF00FF) * k) >> 8 & 0xFF00FF, g = ((f & 0xFF00) * (256 - k) + (c & 0xFF00) * k) >> 8 & 0xFF00;
    return rb | g;
}
int video_texto(int x, int y, int g, uint32_t cor, const char *s) {
    const Fonte *f = &FONTES[g];
    for (; *s; x += f->l) {
        uint32_t c = (uint8_t)*s++;
        if (c >= 0xC0 && c < 0xE0 && *s) c = (c & 31) << 6 | (*s++ & 63); /* acentos do português: 2 bytes */
        if (c >= 0xA0 && c < 0x100) c -= 33; else if (c < 32 || c > 126) c = '?';
        const uint8_t *b = f->d + (c - 32) * (uint32_t)(f->l * f->a);
        int i0 = g_x0 > x ? g_x0 - x : 0, i1 = g_x1 < x + f->l ? g_x1 - x : f->l, j0 = g_y0 > y ? g_y0 - y : 0, j1 = g_y1 < y + f->a ? g_y1 - y : f->a;
        if (i0 >= i1 || j0 >= j1) continue;
        for (int j = j0; j < j1; j++) for (int i = i0; i < i1; i++) { uint32_t k = b[j * f->l + i]; if (k) { uint32_t *p = &g_fundo[(y + j) * LARG + x + i]; *p = mistura(*p, cor, k); } }
        suja(x + i0, y + j0, i1 - i0, j1 - j0);
    }
    return x;
}
/* posição de um ponto na superfície em blocos (2D, 4 bytes por ponto, 1280 de largura) */
uint32_t video_bloco(uint32_t x, uint32_t y) {
    uint32_t b = (((y >> 5) * (LARG >> 5) + (x >> 5)) << 6 | (y >> 1 & 7) << 3 | (x & 7)) << 2, banco = y >> 4 & 1, cano = (x >> 3 & 3) ^ (y >> 3 & 1) << 1;
    return ((y & 1) << 4 | cano << 6 | banco << 11 | (b & 15) | (b >> 4 & 1) << 5 | (b >> 5 & 7) << 8 | b >> 8 << 12) >> 2;
}
static uint16_t g_dentro[BL][BL]; /* deslocamento dentro de um bloco de 32x32: não depende do bloco */
static void copia(uint32_t *t, uint8_t sujo[NY][NX]) {
    if (!g_dentro[0][1]) for (uint32_t y = 0; y < BL; y++) for (uint32_t x = 0; x < BL; x++) g_dentro[y][x] = (uint16_t)video_bloco(x, y);
    for (uint32_t j = 0; j < NY; j++) for (uint32_t i = 0; i < NX; i++) {
        if (!sujo[j][i]) continue;
        sujo[j][i] = 0;
        uint32_t *d = t + (j * NX + i) * BL * BL; const uint32_t *f = g_fundo + j * BL * LARG + i * BL;
        for (uint32_t y = 0; y < BL; y++, f += LARG) for (uint32_t x = 0; x < BL; x++) d[g_dentro[y][x]] = __builtin_bswap32(f[x] | 0xFF000000);
    }
    ordem();
}
static void troca(uint32_t v) {
    uint32_t t = (uint32_t)g_tela[v], fmt = 6 /* k_8_8_8_8 */, cor = 0, l = LARG, a = ALT;
    /* textura 2D em blocos, sem troca de bytes, canais na ordem de X8R8G8B8 */
    uint32_t f[6] = {0x80000002 | (LARG >> 5) << 22, (t & 0xFFFFF000) | fmt, (ALT - 1) << 13 | (LARG - 1), 0xA0A << 1, 0, 1 << 9};
    VdSwap(abre(64), f, g_volta + 2, g_sis, g_sis2, &t, &fmt, &cor, &l, &a);
    envia(64);
    uint32_t q = g_vblank, ini = agora_ms();
    while (g_vblank == q && agora_ms() - ini < 34) espera_ms(1);
}
void video_mostra(void) {
    if (g_video == VIDEO_NADA) return;
    if (g_video == VIDEO_DIRETO) { copia(g_tela[0], g_sujo[0]); return; }
    g_vez ^= 1; copia(g_tela[g_vez], g_sujo[g_vez]); troca(g_vez);
}
uint32_t *video_tela(void) { g_vez ^= 1; memset(g_sujo[g_vez], 1, sizeof g_sujo[0]); return g_tela[g_vez]; }
void video_troca(void) { troca(g_vez); }
void video_executa(uint32_t fis, uint32_t n) { uint32_t *c = abre(3); c[0] = 0xC0013F00; c[1] = fis; c[2] = n; envia(3); }
/* a GPU parou: volta a mostrar pelo controlador de vídeo, sem a fila */
void video_sem_gpu(void) {
    g_video = VIDEO_DIRETO; memset(g_sujo, 1, sizeof g_sujo);
    GPU(D1GRPH_PRIMARY) = MmGetPhysicalAddress(g_tela[0]); GPU(D1GRPH_PITCH) = LARG; ordem();
}
const uint8_t *video_fonte(uint32_t i) { return FONTES[i & 1].d; }

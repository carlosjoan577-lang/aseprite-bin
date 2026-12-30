/* Vídeo: liga a GPU, mantém a fila de comandos e troca a tela.
   A ordem dos passos e os valores vêm do xsdk (MIT, Copyright (c) 2026 Mena), que os conferiu num Xbox 360, e da
   libxenon (BSD, Copyright (c) 2009 free60.org): ver LICENCAS_TERCEIROS.md.
   O desenho 2D da CPU (texto e retângulos) serve às etapas da partida; o 3D está em gpu.c. */
#include "video.h"
#include <string.h>
#include "fonte.h"
#include "kernel.h"
#include "sistema.h"
enum { ANEL = 0x8000, PALAVRAS = ANEL / 4, BL = 32, NX = LARG / BL, NY = (ALT + BL - 1) / BL, ALT_MEM = NY * BL };
#define GPU(r) (*(volatile uint32_t *)(0x7FC80000u + (r) * 4u))
enum { CP_RB_RPTR = 0x1C4, CP_RB_WPTR = 0x1C5, CP_IB1_BASE = 0x1CC, CP_IB1_BUFSZ, CP_IB2_BASE, CP_IB2_BUFSZ, RBBM_STATUS = 0x5D0 };
enum { V_MARCA = 0, V_SISTEMA = 8, V_LIDO = 16 }; /* palavras que a GPU grava em g_volta */
VideoModo g_video;
volatile uint32_t g_vblank;
void video_interrupcao(void); void video_nada(void);
volatile uint32_t *g_volta, g_mostra, g_mostra_q; /* g_mostra: tela que a interrupção põe no ar quando a marca g_mostra_q chegar */
static uint32_t *g_fundo, *g_tela[2], *g_anel; /* g_fundo: linear, em cache */
static uint8_t g_sujo[2][NY][NX];
static uint32_t g_pos, g_vez, g_marca;
static int g_parada; /* a GPU não respondeu: nada mais espera por ela */

static void *fisica(uint32_t n, uint32_t prot) { return MmAllocatePhysicalMemoryEx(0, (n + 0xFFFF) & ~0xFFFFu, 0x20000004 | prot, 0, 0xFFFFFFFF, 0x10000); }
enum { JUNTA = 0x400 /* write-combine: a CPU só grava */, SEM_CACHE = 0x200 /* a CPU lê o que a GPU gravou */ };
static void ordem(void) { __asm__ volatile("sync" ::: "memory"); }
static uint32_t fis(const void *p) { return MmGetPhysicalAddress(p); }

/* --- registro --- */
void video_diz(const char *s, const uint32_t *v, int n) {
    char t[200]; int k = 0;
    while (*s && k < 90) t[k++] = *s++;
    for (int i = 0; i < n && k < 185; i++) { t[k++] = ' '; for (int j = 28; j >= 0; j -= 4) t[k++] = "0123456789ABCDEF"[v[i] >> j & 15]; }
    t[k] = 0; plat_registra(t);
}
void video_estado(const char *s) {
    uint32_t v[] = {GPU(RBBM_STATUS), GPU(CP_RB_RPTR), GPU(CP_RB_WPTR), GPU(CP_IB1_BASE), GPU(CP_IB1_BUFSZ), GPU(CP_IB2_BASE), GPU(CP_IB2_BUFSZ), g_volta ? g_volta[V_MARCA] : 0, g_marca};
    video_diz(s, v, 9);
}

int video_memoria(void) {
    void *p = 0; uint32_t n = LARG * ALT_MEM * 4;
    plat_registra("video: memoria do fundo");
    if (NtAllocateVirtualMemory(&p, &n, 0x20003000, 4, 0) < 0 || !p) return 1;
    g_fundo = p; memset(p, 0, LARG * ALT_MEM * 4);
    plat_registra("video: memoria das telas");
    for (int i = 0; i < 2; i++) {
        if (!(g_tela[i] = fisica(LARG * ALT_MEM * 4, JUNTA))) return 1;
        for (uint32_t k = 0; k < LARG * ALT_MEM; k++) g_tela[i][k] = 0x000000FF; /* preto */
    }
    g_video = VIDEO_DIRETO;
    return 0;
}

/* --- fila de comandos --- */
static uint32_t log2i(uint32_t v) { return 31 - (uint32_t)__builtin_clz(v); }
/* abre n palavras seguidas no anel; se não couberem até o fim, um comando vazio leva ao começo */
static uint32_t *abre(uint32_t n) {
    uint32_t ini = agora_ms(), pula = g_pos + n > PALAVRAS - 2 ? PALAVRAS - g_pos : 0;
    while (!g_parada) { /* espera a GPU sair do trecho */
        if (((g_volta[V_LIDO] - g_pos - 1) & (PALAVRAS - 1)) >= n + pula) break;
        if (agora_ms() - ini > 1000) { g_parada = 1; video_estado("video: anel cheio e parado"); }
        espera_ms(1);
    }
    if (pula) { g_anel[g_pos] = 0xC0001000 | (pula - 2) << 16; g_pos = 0; }
    return g_anel + g_pos;
}
static void envia(uint32_t n) { g_pos += n; ordem(); GPU(CP_RB_WPTR) = g_pos; __asm__ volatile("eieio" ::: "memory"); }
void video_executa(uint32_t f, uint32_t n) { /* a GPU relê a memória que a CPU escreveu e executa a lista */
    const uint32_t v[14] = {0x0A31, 0x03000000, 0x00010A2F, 0x20000000, 0, 0xC0043C00, 3, 0x0A31, 0, 0x80000000, 8, 0xC0013F00, f, n};
    uint32_t *c = abre(14); for (int i = 0; i < 14; i++) c[i] = v[i];
    envia(14);
}
static uint32_t marca(void) { /* a GPU grava o número quando terminar tudo o que veio antes */
    uint32_t *c = abre(4); c[0] = 0xC0025800; c[1] = 3; c[2] = fis((const void *)(g_volta + V_MARCA)) | 2; c[3] = ++g_marca;
    envia(4); return g_marca;
}
static int espera_marca(uint32_t q) {
    for (uint32_t t = agora_ms(); (int32_t)(g_volta[V_MARCA] - q) < 0; espera_ms(1)) if (g_parada || agora_ms() - t > 1000) { g_parada = 1; return 1; }
    return 0;
}
int video_passo(const char *s) { int r = espera_marca(marca()); if (r) { plat_registra(s); video_estado("video: PAROU aqui; estado"); } else video_diz(s, 0, 0); return r; }

/* --- estado inicial da GPU: a sequência da libxenon, com a divisão de registradores parando em 64 e 64 --- */
static const uint16_t GUARDADOS[] = {0x81, 0x82, 0xC85, 0xD00, 0xD01, 0xD02, 0xD04, 0xE42, 0xF01, 0x2000, 0x2001, 0x2002, 0x200D, 0x200E, 0x200F, 0x2080, 0x2081, 0x2082, 0x2100, 0x2101, 0x2102, 0x2104,
    0x210F, 0x2110, 0x2111, 0x2112, 0x2113, 0x2114, 0x2180, 0x2181, 0x2200, 0x2203, 0x2204, 0x2205, 0x2206, 0x2208, 0x2280, 0x2281, 0x2302, 0x2307, 0x2308, 0x2301, 0x2312, 0x2318, 0x2319, 0x231A, 0x231B, 0x231C, 0x231D, 0x231E, 0x231F};
enum { NGUARDA = sizeof GUARDADOS / 2 };
static uint32_t g_guarda[NGUARDA], g_l[1600], g_ln;
static void w(uint32_t v) { g_l[g_ln++] = v; }
#define LOTE(...) do { const uint32_t v_[] = {__VA_ARGS__}; for (uint32_t i_ = 0; i_ < sizeof v_ / 4; i_++) w(v_[i_]); } while (0)
static void despacha(void) { uint32_t *c = abre(g_ln); for (uint32_t i = 0; i < g_ln; i++) c[i] = g_l[i]; envia(g_ln); g_ln = 0; } /* direto no anel: o console não termina esta parte se vier de uma lista */
static void estado(int partida) {
    static const uint32_t vs[] = {0x00001003, 0x00001200, 0xC4000000, 0x00001004, 0x00001200, 0xC2000000, 0x00001005, 0x10061200, 0x22000000, 0xC8000000, 0, 0x02000000, 0xC800C000, 0, 0xC2000000, 0xC888C03E, 0, 0xC2010100, 0xC8000000, 0, 0x02000000, 0, 0, 0};
    static const uint32_t ps[] = {0, 0x1001C400, 0x22000000, 0xC80F8000, 0, 0xC2000000, 0, 0, 0};
    if (partida) LOTE(0xC0114800, 0x3FF, 0, 0, 0, 0x80, 0x100, 0x180, 0x200, 0x280, 0x300, 0x380, 0x00010800, 7, 0, 0, 0, 0, 0);
    LOTE(0x0D02, 0x00010800, 0x05C8, 0x20000, 0x0D04, 0, 0x0D01, 0x04000000, 0xC0022100, 0x81, 0xFFFFFFFF, 0x80010000, 0xC0022100, 0x82, 0xFFFFFFFF, 0, 0x0E42, 0x1F60, 0x0C85, 3);
    LOTE(0x00022080, 0, 0, 1024 | 720 << 16, 0xC0003B00, 0x300, 0x05C8, 0x20000, 0x0F01, 0x200E, 0xC0003B00, 0x300);
    w(0xC0002B00 | (sizeof vs / 4 + 1) << 16); w(0); w(sizeof vs / 4); for (uint32_t i = 0; i < sizeof vs / 4; i++) w(vs[i]);
    w(0xC0002B00 | (sizeof ps / 4 + 1) << 16); w(1); w(sizeof ps / 4); for (uint32_t i = 0; i < sizeof ps / 4; i++) w(ps[i]);
    LOTE(0x00012180, 0x1000000E, 0, 0x00022100, 0xFFFF, 0, 0, 0x00022204, 0x10000, 0x10000, 0x300, 0x2312, 0xFFFF, 0x200D, 0, 0x2200, 0, 0x2203, 0, 0x2208, 4, 0x2104, 0, 0x00012280, 0x00080008, 0xFFFF0000, 0x2302, 4, 0x00022080, 0, 0, 16 | 16 << 16);
    for (uint32_t i = 0x10; i <= 0x40; i++) { uint32_t d = i << 12 | (0x80 - i) << 4; LOTE(0x05C8, 0x20000, 0x00078D00); for (int k = 0; k < 8; k++) w(d | 1); w(0x0D00); w(d); }
    for (int i = 0; i < 24; i++) { w(0xC0003600); w(0x00010081); }
    LOTE(0x00022080, 0, 0, 1024 | 720 << 16, 0x0A31, 1 << 24, 0x00010A2F, 0x20000000, 0, 0xC0043C00, 3, 0x0A31, 0, 0x80000000, 8);
    LOTE(0x0001200E, 0, 8192 | 8192 << 16, 0x00012307, 0x000FF000, 0x000FF100);
    despacha();
}

/* --- controlador de vídeo --- */
enum { NESC = 10 }; /* ligado, taps, área, largura / 4 - 1, filtro, escala e fase horizontais, e os três verticais */
static const uint16_t ESCALA[NESC] = {0x1964, 0x1965, 0x1961, 0x197A, 0x196C, 0x196D, 0x196E, 0x1970, 0x1971, 0x1972};
typedef struct { uint32_t end, passo, l, a; } Tela;
static uint32_t g_esc0[NESC], g_tela0[4], g_tv_l, g_tv_a; static Tela g_no_ar;
static void escala(const uint32_t *v) { GPU(0x1973) = 0x10000; for (int i = 0; i < NESC; i++) GPU(ESCALA[i]) = v[i]; GPU(0x1973) = 0; }
static void aponta(const uint32_t *v) { /* endereço, passo, fim em x, fim em y; os dois blocos do controlador precisam concordar */
    GPU(0x0A10) = v[0]; GPU(0x0A11) = v[1]; GPU(0x1844) = v[0]; GPU(0x1848) = v[1]; GPU(0x184D) = v[2]; GPU(0x184E) = v[3]; GPU(0x183B) = 1; ordem();
    for (uint32_t t = agora_ms(); GPU(0x183B) && agora_ms() - t < 20; ) { }
    GPU(0x183B) = 0; ordem();
}
static uint32_t razao(uint32_t de, uint32_t para) { return (uint32_t)(((uint64_t)de << 24) / para); }
static void mostra(Tela t) { /* pela CPU; a imagem ocupa a TV inteira pelo filtro embutido de dois pontos */
    if (t.l != g_no_ar.l || t.a != g_no_ar.a || t.passo != g_no_ar.passo) {
        uint32_t h = razao(t.l, g_tv_l), v = razao(t.a, g_tv_a);
        const uint32_t e[NESC] = {h != 1u << 24 || v != 1u << 24, 0x101, t.l << 16 | t.a, t.l / 4 - 1, g_esc0[4] | 0x100, h, (3u << 15) + (h >> 9), g_esc0[7] | 0x100, v, (3u << 15) + (v >> 9)};
        escala(e);
    }
    const uint32_t s[4] = {t.end, t.passo, t.passo, t.a}; aponta(s); g_no_ar = t;
}
static void tela_liga(void) {
    uint32_t m[12] = {0}; VdQueryVideoMode(m); g_tv_l = m[0] ? m[0] : LARG; g_tv_a = m[1] ? m[1] : ALT;
    const uint32_t d[] = {m[0], m[1], m[2], m[3], m[4], GPU(0x1961), GPU(0x1844)}; video_diz("video: TV largura, altura, entrelacado, 16:9, HD; area, tela", d, 7);
    /* a tabela de cores da saída começa zerada para o jogo: sem esta rampa a imagem inteira sai preta */
    GPU(0x1930) = 0; GPU(0x1922) = 0; GPU(0x1921) = 0; GPU(0x1927) = 7; GPU(0x1928) = 1; ordem();
    uint32_t t = agora_ms(); while (!(GPU(0x1928) & 2) && agora_ms() - t < 100) espera_ms(1);
    plat_registra(GPU(0x1928) & 2 ? "video: tabela de cores pronta" : "video: tabela de cores nao respondeu");
    for (int i = 0; i < NESC; i++) g_esc0[i] = GPU(ESCALA[i]);
    g_tela0[0] = GPU(0x1844); g_tela0[1] = GPU(0x1848); g_tela0[2] = GPU(0x184D); g_tela0[3] = GPU(0x184E);
    const struct { uint16_t l, a, tl, ta; uint32_t x0, y0, x1, y1, sl, sa, f[8]; } aviso = {LARG, ALT, (uint16_t)g_tv_l, (uint16_t)g_tv_a, 0, 0, LARG, ALT, g_tv_l, g_tv_a, {0}};
    VdCallGraphicsNotificationRoutines(1, &aviso); /* o menu do botão central precisa saber o tamanho da tela */
    mostra((Tela){fis(g_tela[0]), LARG, LARG, ALT});
    t = agora_ms(); while (GPU(0x194C) < ALT && agora_ms() - t < 50) { } /* até a nova escala valer */
    const uint32_t v[] = {GPU(0x1844), GPU(0x1848), GPU(0x1961), GPU(0x1964), GPU(0x196D), GPU(0x1971), GPU(0x194C)}; video_diz("video: tela no ar", v, 7);
}

int video_liga(void) {
    if (!(g_anel = fisica(ANEL, JUNTA)) || !(g_volta = fisica(4096, SEM_CACHE))) return 1;
    for (int i = 0; i < 1024; i++) g_volta[i] = 0;
    for (uint32_t i = 0; i < PALAVRAS; i++) g_anel[i] = 0;
    ordem();
    plat_registra("video: VdInitializeEngines");
    if (!VdInitializeEngines(0x4F810000, (void *)video_nada, 0, 0, 0)) return 2; /* sem microcódigo: o console usa o dele */
    plat_registra("video: anel");
    VdInitializeRingBuffer(fis(g_anel), log2i(ANEL) - 3);
    VdEnableRingBufferRPtrWriteBack(fis((const void *)(g_volta + V_LIDO)), 6);
    VdSetSystemCommandBufferGpuIdentifierAddress((void *)(g_volta + V_SISTEMA));
    for (int i = 0; i < NGUARDA; i++) g_guarda[i] = GPU(GUARDADOS[i]);
    estado(1);
    if (video_passo("video: estado inicial da GPU")) return 3;
    tela_liga();
    VdSetGraphicsInterruptCallback(video_interrupcao, 0); /* só depois de VdInitializeEngines: antes, trava o sistema */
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
/* até a tela anterior entrar no ar: só então a outra está livre */
static void espera_troca(void) {
    static int avisou; uint32_t t = agora_ms(), q = g_vblank;
    while (g_mostra && !g_parada) {
        if (agora_ms() - t > 200 && g_vblank == q && (int32_t)(g_volta[V_MARCA] - g_mostra_q) >= 0) {
            if (!avisou) { avisou = 1; plat_registra("video: sem retorno vertical; troca pela CPU"); }
            Tela n = g_no_ar; n.end = g_mostra; g_mostra = 0; mostra(n); return;
        }
        if (agora_ms() - t > 10000 /* emulador compilando shaders demora */) { g_parada = 1; g_mostra = 0; video_estado("video: a GPU nao terminou o quadro"); }
        espera_ms(1);
    }
}
static void troca(uint32_t v) {
    static int primeira = 1; uint32_t t = (uint32_t)g_tela[v], minha = t, fmt = 6 /* k_8_8_8_8 */, cor = 0, l = LARG, a = ALT, sis[37], num = 0;
    if (g_parada) return;
    /* textura 2D em blocos, sem troca de bytes, canais na ordem de X8R8G8B8 */
    uint32_t f[6] = {0x80000002 | (LARG >> 5) << 22, (t & 0xFFFFF000) | fmt, (ALT - 1) << 13 | (LARG - 1), 0xA0A << 1, 0, 1 << 9};
    VdGetSystemCommandBuffer(sis, &num);
    uint32_t *c = abre(64);
    VdSwap(c, f, (uint32_t *)(g_volta + V_SISTEMA), sis, num, &t, &fmt, &cor, &l, &a); /* não troca a tela: avisa o sistema, que pode desenhar o menu do botão central */
    envia(64);
    Tela n = {fis(g_tela[v]), LARG, LARG, ALT};
    if (sis[0] && sis[1]) { estado(0); if (t != minha && fmt == 6 && !cor && l && a) n = (Tela){fis((void *)t), (l + 31) & ~31u, l, a}; } /* o sistema mexeu na GPU e devolveu a tela com o menu */
    uint32_t q = marca();
    if (n.l == g_no_ar.l && n.a == g_no_ar.a && n.passo == g_no_ar.passo) { g_mostra_q = q; __asm__ volatile("lwsync" ::: "memory"); g_no_ar.end = n.end; g_mostra = n.end; }
    else if (!espera_marca(q)) { uint32_t b = g_vblank, d = agora_ms(); while (g_vblank == b && agora_ms() - d < 34) espera_ms(1); mostra(n); }
    if (primeira) { primeira = 0; espera_troca(); const uint32_t d[] = {GPU(0x1844), n.end, g_vblank}; video_diz("video: primeira troca; tela, esperada, retornos", d, 3); }
}
void video_mostra(void) {
    if (g_video == VIDEO_NADA) return;
    if (g_video == VIDEO_DIRETO) { copia(g_tela[0], g_sujo[0]); return; }
    espera_troca(); g_vez ^= 1; copia(g_tela[g_vez], g_sujo[g_vez]); troca(g_vez);
    if (g_parada) video_sem_gpu();
}
uint32_t *video_tela(void) { espera_troca(); g_vez ^= 1; memset(g_sujo[g_vez], 1, sizeof g_sujo[0]); return g_tela[g_vez]; }
/* para o teste da GPU: a outra tela com o que a CPU desenhou, copiando só o que mudou */
uint32_t *video_tela_cpu(void) { espera_troca(); g_vez ^= 1; copia(g_tela[g_vez], g_sujo[g_vez]); return g_tela[g_vez]; }
void video_troca(void) { troca(g_vez); }
/* a GPU parou: a CPU ainda desenha e mostra, porque o controlador de vídeo não depende dela */
void video_sem_gpu(void) {
    g_video = VIDEO_DIRETO; g_parada = 1; g_mostra = 0; memset(g_sujo, 1, sizeof g_sujo);
    if (g_tv_l) mostra((Tela){fis(g_tela[0]), LARG, LARG, ALT});
}
void video_desliga(void) { /* devolve a GPU e a tela ao sistema, como estavam */
    if (g_video != VIDEO_ANEL) return;
    espera_troca(); plat_registra("video: devolvendo a GPU");
    LOTE(0x05C8, 0x20000); for (int i = 0; i < NGUARDA; i++) { w(GUARDADOS[i]); w(g_guarda[i]); }
    despacha(); int r = espera_marca(marca());
    VdSetGraphicsInterruptCallback(0, 0); escala(g_esc0); aponta(g_tela0);
    if (!r) { VdSetSystemCommandBufferGpuIdentifierAddress(0); VdShutdownEngines(); } /* com a GPU parada esta chamada não volta */
    g_video = VIDEO_NADA;
}
const uint8_t *video_fonte(uint32_t i) { return FONTES[i & 1].d; }

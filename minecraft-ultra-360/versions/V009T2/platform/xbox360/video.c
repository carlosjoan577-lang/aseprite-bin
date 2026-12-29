/* Vídeo: liga a GPU, mantém a fila de comandos e troca a tela, na mesma ordem da D3D oficial.
   O desenho 2D da CPU (texto e retângulos) serve às etapas da partida; o 3D está em gpu.c. */
#include "video.h"
#include <string.h>
#include "escala.h"
#include "fonte.h"
#include "kernel.h"
#include "sistema.h"
enum { ANEL = 0x8000, PALAVRAS = ANEL / 4, LISTAS = 16, LISTA = 1024, TREINO = 0x1000, BL = 32, NX = LARG / BL, NY = (ALT + BL - 1) / BL, ALT_MEM = NY * BL };
#define GPU(r) (*(volatile uint32_t *)(0x7FC80000u + (r) * 4u))
enum { CP_RB_RPTR = 0x1C4, CP_RB_WPTR = 0x1C5, CP_IB1_BASE = 0x1CC, CP_IB1_BUFSZ, CP_IB2_BASE, CP_IB2_BUFSZ, RBBM_STATUS = 0x5D0, D1GRPH_PRIMARY = 0x1844, D1GRPH_PITCH = 0x1848, D1_APAGADA = 0x1E4E };
enum { V_MARCA = 0, V_SISTEMA = 2, V_LIDO = 15, V_RASCUNHO = 64 }; /* palavras que a GPU grava em g_volta */
VideoModo g_video;
volatile uint32_t g_vblank;
void video_interrupcao(void); void video_encerra(void);
static uint32_t *g_fundo, *g_tela[2], *g_anel, *g_volta, *g_listas, *g_treino; /* g_fundo: linear, em cache */
static uint8_t g_sujo[2][NY][NX];
static uint32_t g_pos, g_vez, g_nlista, g_marca, g_sis[37], g_sis2;
static int g_parada; /* a GPU não respondeu: nada mais espera por ela */

static void *fisica(uint32_t n, uint32_t alinha) { return MmAllocatePhysicalMemoryEx(0, n, 0x20000404 /* páginas grandes, leitura e escrita, write-combine */, 0, 0xFFFFFFFF, alinha); }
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
        if (!(g_tela[i] = fisica(LARG * ALT_MEM * 4, 0x10000))) return 1;
        memset(g_tela[i], 0, LARG * ALT_MEM * 4);
    }
    g_video = VIDEO_DIRETO;
    return 0;
}
static uint32_t log2i(uint32_t v) { return 31 - (uint32_t)__builtin_clz(v); }
/* abre n palavras seguidas no anel; se não couberem até o fim, completa com comandos vazios */
static uint32_t *abre(uint32_t n) {
    uint32_t ini = agora_ms();
    if (g_pos + n > PALAVRAS) { while (g_pos < PALAVRAS) g_anel[g_pos++] = 0x80000000; g_pos = 0; }
    while (!g_parada) { /* espera a GPU sair do trecho */
        uint32_t livre = (((volatile uint32_t *)g_volta)[V_LIDO] - g_pos - 1) & (PALAVRAS - 1);
        if (livre >= n) break;
        if (agora_ms() - ini > 1000) { g_parada = 1; video_estado("video: anel cheio e parado"); }
        espera_ms(1);
    }
    return g_anel + g_pos;
}
static void envia(uint32_t n) { g_pos = (g_pos + n) & (PALAVRAS - 1); ordem(); GPU(CP_RB_WPTR) = g_pos; __asm__ volatile("eieio" ::: "memory"); ordem(); }
void video_executa(uint32_t f, uint32_t n) { /* a GPU relê a memória que a CPU escreveu e executa a lista */
    const uint32_t v[14] = {0x0A31, 0x03000000, 0x00010A2F, 0x20000000, 0, 0xC0043C00, 3, 0x0A31, 0, 0x80000000, 8, 0xC0013F00, f, n};
    uint32_t *c = abre(14); for (int i = 0; i < 14; i++) c[i] = v[i];
    envia(14);
}
static uint32_t *lista(void) { return g_listas + (g_nlista++ % LISTAS) * LISTA; }
static void manda(uint32_t *c, uint32_t *fim) { if (fim > c) { ordem(); video_executa(fis(c), (uint32_t)(fim - c)); } }
/* a GPU termina tudo o que recebeu; 0 certo */
static int termina(void) {
    uint32_t *c = lista(), *p = c, t = agora_ms(), q = ++g_marca;
    *p++ = 0x05C8; *p++ = 0x00020000; *p++ = 0xC0025800; *p++ = 3; *p++ = fis(g_volta + V_MARCA) | 2; *p++ = q;
    manda(c, p);
    while (((volatile uint32_t *)g_volta)[V_MARCA] != q) { if (g_parada || agora_ms() - t > 1000) { g_parada = 1; return 1; } espera_ms(1); }
    return 0;
}
int video_passo(const char *s) { int r = termina(); if (r) { plat_registra(s); video_estado("video: PAROU aqui; estado"); } else video_diz(s, 0, 0); return r; }

/* a memória interna da GPU perde o ajuste com a temperatura; o sistema diz quando e como refazer */
static uint32_t treina(uint32_t tipo, int partida) {
    static uint8_t area[0x800] __attribute__((aligned(16))); uint32_t *p = 0, n = 0, voltas = 0;
    KeEnterCriticalRegion(); RtlEnterCriticalSection(__imp_VdHSIOCalibrationLock);
    if (partida) VdRetrainEDRAMWorker(0);
    if (VdRetrainEDRAM(tipo, &p, TREINO, &n, area, sizeof area)) for (uint32_t r = 1; r && voltas < 64 && !g_parada; voltas++) {
        if (!partida || voltas) termina();
        p = g_treino; r = VdRetrainEDRAM(tipo, &p, TREINO, &n, area, sizeof area);
        if (p > g_treino && p <= g_treino + TREINO) manda(g_treino, p);
        termina();
    }
    RtlLeaveCriticalSection(__imp_VdHSIOCalibrationLock); KeLeaveCriticalRegion();
    return voltas;
}
/* microcódigo do processador de comandos: vem do arquivo do dono do console; sem ele fica o que o sistema carregou */
enum { PFP = 0x120, ME = 0x900 };
static const uint32_t *microcodigo(void) {
    static uint32_t m[2 + PFP + ME + 1];
    int n = arq_le("GAME:\\ultra360_gpu.bin", m, sizeof m);
    if (n != (2 + PFP + ME) * 4 || m[0] != 0x55334750 /* U3GP */ || m[1] != (PFP << 16 | ME)) return 0;
    return m + 2;
}
int video_liga(void) {
    if (!(g_anel = fisica(ANEL, ANEL)) || !(g_volta = fisica(4096, 4096)) || !(g_listas = fisica(LISTAS * LISTA * 4, 4096)) || !(g_treino = fisica(TREINO * 4, 4096))) return 1;
    memset(g_volta, 0, 4096);
    { uint32_t m[12] = {0}; VdQueryVideoMode(m); m[8] = VdQueryVideoFlags(); m[9] = *__imp_VdGpuClockInMHz; video_diz("video: modo da TV", m, 10); }
    const uint32_t *mc = microcodigo();
    plat_registra(mc ? "video: VdInitializeEngines, com microcodigo" : "video: VdInitializeEngines, sem microcodigo");
    if (!VdInitializeEngines(0x53080000, (void *)video_encerra, 0, mc, mc ? mc + PFP : 0)) return 2;
    plat_registra("video: interrupcao");
    VdSetGraphicsInterruptCallback(video_interrupcao, 0);
    VdSetSystemCommandBufferGpuIdentifierAddress(0);
    plat_registra("video: anel");
    VdInitializeRingBuffer(fis(g_anel), log2i(ANEL) - 3);
    VdEnableRingBufferRPtrWriteBack(fis(g_volta + V_LIDO), log2i(ANEL) - 9);
    VdSetSystemCommandBufferGpuIdentifierAddress(g_volta + V_SISTEMA); /* o mesmo endereço vai em VdSwap */
    plat_registra("video: ME_INIT");
    /* ME_INIT: 18 palavras de estado inicial do processador de comandos */
    static const uint32_t ini[19] = {0xC0114800, 0x3FF, 0, 0, 0, 0x80, 0x100, 0x180, 0x200, 0x280, 0x300, 0x380, 0x00010800, 7};
    uint32_t *c = abre(19);
    for (int i = 0; i < 19; i++) c[i] = ini[i];
    envia(19);
    for (uint32_t t = agora_ms(); ((volatile uint32_t *)g_volta)[V_LIDO] != g_pos; espera_ms(1)) if (agora_ms() - t > 1000) { video_estado("video: ME_INIT parou"); return 3; }
    plat_registra("video: anel respondeu");
    /* estado que vale do começo ao fim; 0x1DC e 0x1DD: a GPU copia os registradores de rascunho para a memória */
    const uint32_t base[] = {0x0D02, 0x00010800, 0x00030A02, 0xC0100000, 0x07F00000, 0xC0000000, 0x00100000, 0x01DD, fis(g_volta + V_RASCUNHO), 0x01DC, 0x00020037,
        0x0D01, 0x04000000, 0xC0022100, 0x81, 0xFFFFFFFF, 0x80010000, 0xC0022100, 0x82, 0xFFFFFFFF, 0, 0x0E42, 0x1F60, 0x0C85, 3, 0x00070578, 0, 0, 0, 0, 0x0BADF00D, 0, 0, 0};
    c = lista(); for (uint32_t i = 0; i < sizeof base / 4; i++) c[i] = base[i];
    manda(c, c + sizeof base / 4);
    if (video_passo("video: estado inicial da GPU")) return 4;
    uint32_t v = treina(1, 1); video_diz("video: memoria interna ajustada, voltas", &v, 1);
    if (video_passo("video: GPU pronta")) return 5;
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
static uint32_t *redimensiona(uint32_t *c, const EscalaPedido *p, uint32_t l, uint32_t a, const uint16_t *tv) {
    static Escala e; static uint32_t cmd[200]; uint32_t m[12] = {0};
    VdQueryVideoMode(m);
    escala_calcula(&e, p, l, a, tv[0x24], tv[0x25], tv[0x2B], VdQueryVideoFlags() & 1, m[2] != 0, *__imp_VdGpuClockInMHz, m[7]);
    for (int i = 0; i < 200; i++) cmd[i] = 0x80000000;
    static const uint32_t ini[] = {0x1973, 0x00010000, 0x1964, 1, 0x1973, 0, 0xC0043C00, 3, 0x1973, 0, 1, 0x100, 0x1852, 0, 0x1838, 1};
    for (uint32_t i = 0; i < sizeof ini / 4; i++) *c++ = ini[i];
    uint32_t n = VdInitializeScalerCommandBuffer(e.orig_xy, e.orig_wh, e.sai_xy, e.sai_wh, e.tela_wh, (uint32_t)e.tipo_v, p->par_v, (uint32_t)e.tipo_h, p->par_h, e.hw, cmd, 200);
    const uint32_t d[] = {e.orig_wh, e.sai_xy, e.sai_wh, (uint32_t)e.tipo_h << 16 | (uint32_t)e.tipo_v, n, m[7]}; video_diz("video: tamanho na TV", d, 6);
    for (uint32_t i = 0; i < n && i < 200; i++) *c++ = cmd[i];
    return c;
}
static void troca(uint32_t v) {
    static int primeira = 1, do_sistema; static EscalaPedido pedido; static uint16_t tv[64];
    uint32_t t = (uint32_t)g_tela[v], fmt = 6 /* k_8_8_8_8 */, cor = 0, l = LARG, a = ALT, *ini = lista(), *c = ini;
    if (g_parada) return;
    /* textura 2D em blocos, sem troca de bytes, canais na ordem de X8R8G8B8 */
    uint32_t f[6] = {0x80000002 | (LARG >> 5) << 22, (t & 0xFFFFF000) | fmt, (ALT - 1) << 13 | (LARG - 1), 0xA0A << 1, 0, 1 << 9};
    VdGetSystemCommandBuffer(g_sis, &g_sis2);
    VdSwap(c, f, g_volta + V_SISTEMA, g_sis, g_sis2, &t, &fmt, &cor, &l, &a); /* t volta com a tela a mostrar: a do jogo ou a do menu do sistema */
    c += 64;
    int refaz = primeira;
    if (primeira) {
        manda(ini, c);
        VdSetDisplayMode(0x40000000); VdGetCurrentDisplayInformation(tv);
        video_diz("video: sinal", (const uint32_t *)tv, 22);
        video_passo("video: troca do sistema");
        c = ini = lista();
    } else if (g_sis[2] && g_sis[7]) { /* o menu do sistema pede outro tamanho */
        if (memcmp(&pedido, g_sis + 8, sizeof pedido)) { memcpy(&pedido, g_sis + 8, sizeof pedido); do_sistema = refaz = 1; }
    } else if (!g_sis[2] && do_sistema) { memset(&pedido, 0, sizeof pedido); do_sistema = 0; refaz = 1; }
    if (refaz) c = redimensiona(c, &pedido, l, a, tv);
    /* a parte que faz a tela aparecer: formato e endereço no controlador de vídeo, escritos pela própria GPU */
    *c++ = 0xC0022100; *c++ = 0x1841; *c++ = 0xFFFFF8FF; *c++ = fmt == 7 ? 0x100 : 0; *c++ = 0x1930; *c++ = fmt == 7 ? 0 : 3;
    *c++ = D1GRPH_PRIMARY; *c++ = (t & 0x1FFFFFFF) + (((t >> 20) + 0x200) & 0x1000);
    if (refaz) { static const uint32_t fim[] = {0x1838, 0, 0xC0043C00, 3, 0x1973, 0, 1, 0x100, 0x1852, 1}; for (uint32_t i = 0; i < sizeof fim / 4; i++) *c++ = fim[i]; }
    if (primeira) { /* solta a imagem parada do carregamento */
        *c++ = 0xC0022100; *c++ = D1_APAGADA; *c++ = 0xFFFFFFFE; *c++ = 0;
    }
    manda(ini, c);
    if (primeira) {
        primeira = 0; video_passo("video: primeira troca de tela");
        uint32_t z[3] = {0}; void *velha = 0; if (VdPersistDisplay(z, &velha) && velha) MmFreePhysicalMemory(1, velha);
        video_estado("video: estado depois da troca");
    }
    treina(0, 0);
    uint32_t q = g_vblank, desde = agora_ms();
    while (g_vblank == q && agora_ms() - desde < 34) espera_ms(1);
}
void video_mostra(void) {
    if (g_video == VIDEO_NADA) return;
    if (g_video == VIDEO_DIRETO) { copia(g_tela[0], g_sujo[0]); return; }
    g_vez ^= 1; copia(g_tela[g_vez], g_sujo[g_vez]); troca(g_vez);
    if (g_parada) video_sem_gpu();
}
uint32_t *video_tela(void) { g_vez ^= 1; memset(g_sujo[g_vez], 1, sizeof g_sujo[0]); return g_tela[g_vez]; }
void video_troca(void) { troca(g_vez); }
/* a GPU parou: volta a mostrar pelo controlador de vídeo, sem a fila */
void video_sem_gpu(void) {
    g_video = VIDEO_DIRETO; g_parada = 1; memset(g_sujo, 1, sizeof g_sujo);
    GPU(D1GRPH_PRIMARY) = fis(g_tela[0]); GPU(D1GRPH_PITCH) = LARG; GPU(D1_APAGADA) &= ~1u; ordem();
}
const uint8_t *video_fonte(uint32_t i) { return FONTES[i & 1].d; }

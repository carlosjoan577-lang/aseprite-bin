/* Renderizador da GPU Xenos: monta os comandos na memória e manda executar pela fila de video.c.
   A imagem é feita na EDRAM (cor e profundidade de 1280x720 cabem inteiras) e copiada para a tela no fim do quadro.
   Valores dos registradores e ordem da cópia: libxenon (free60) e xsdk, que rodam no console; ver LICENCAS_TERCEIROS.md.
   Duas regras do console que o Xenia não cobra: constantes de shader entram em grupos inteiros de 4, senão a GPU trava;
   constantes de busca entram em grupos inteiros de 6 palavras, senão nada é desenhado. */
#include "gpu.h"
#include <string.h>
#include "kernel.h"
#include "sistema.h"
#include "video.h"
#include "shaders.h"
enum { CMD = 512 * 1024, SOLTO = 6 * 1024 * 1024, NTEX = 20, LADO_SOMBRA = 1024, DESC = LARG / 80 * (ALT / 16) /* blocos da EDRAM usados pela profundidade */ };
typedef struct { uint32_t *p; uint32_t fis, l, a, niveis, mips[12]; } Tex;
static Tex g_tex[NTEX];
static uint32_t *g_cmd[2], *g_c, *g_fim_cmd; static uint8_t *g_sol[2]; static uint32_t g_solto_n;
static volatile uint32_t *g_marca; static uint32_t g_quadro, g_marca_fis, g_copia_fis;
static int g_formato, g_slot; static uint32_t g_est; static const Shader *g_vs, *g_ps;
GpuMedida g_gpu_medida;
static void w(uint32_t v) { if (g_c < g_fim_cmd) *g_c++ = v; }
static void f(float v) { union { float f; uint32_t u; } x = {v}; w(x.u); }
static void reg(uint32_t r, uint32_t v) { w(r); w(v); }
static void regs(uint32_t r, uint32_t n) { w((n - 1) << 16 | r); }
#define REGS(r, ...) do { const uint32_t v_[] = {__VA_ARGS__}; regs(r, sizeof v_ / 4); for (uint32_t i_ = 0; i_ < sizeof v_ / 4; i_++) w(v_[i_]); } while (0)
static void shader(int pixel, const Shader *s) { w(0xC0002B00 | (uint32_t)(s->n + 4) << 16); w((uint32_t)pixel); w(s->n + 3u); for (int i = 0; i < s->n; i++) w(s->d[i]); w(0); w(0); w(0); } /* três zeros no fim, como na libxenon */
static void caches(uint32_t acao, uint32_t base, uint32_t n) { reg(0x0A31, acao); REGS(0x0A2F, n, base); w(0xC0043C00); w(3); w(0x0A31); w(0); w(0x80000000); w(8); }
static void ocioso(void) { reg(0x05C8, 0x00020000); }
static void alinha(void) { while (((uint32_t)g_c >> 2 & 3) != 3) w(0x80000000); } /* constantes entram de 4 em 4 */
static void recorte(int x0, int y0, int x1, int y1) { REGS(0x2080, 0, (uint32_t)(y0 << 16 | x0), (uint32_t)(y1 << 16 | x1)); }
void *gpu_memoria(uint32_t n) { return MmAllocatePhysicalMemoryEx(0, n, 0x20000404, 0, 0xFFFFFFFF, 0x10000); }

static void marca(uint32_t v) { ocioso(); w(0xC0025800); w(3); w(g_marca_fis | 2 /* troca os bytes: a CPU é big-endian */); w(v); } /* grava quando tudo antes terminou */
/* nos primeiros quadros a GPU anota cada etapa: se parar, o registro diz em qual */
static const char *const ETAPA[] = {"nenhuma", "comeco", "estado do quadro", "fundo", "cena", "copia da tela"};
static void etapa(uint32_t n) { if (g_quadro > 3) return; ocioso(); w(0xC0025800); w(3); w((g_marca_fis + 4) | 2); w(g_quadro << 8 | n); }
enum { NK = 32 };
static float g_k[2][NK][4]; /* cópia das constantes de vértice e de ponto */
static void constantes(int pixel, uint32_t c, const float *v, uint32_t n) {
    if (c + n > NK) return;
    if (v) memcpy(g_k[pixel][c], v, n * 16);
    uint32_t a = c & ~3u, z = (c + n + 3) & ~3u;
    alinha(); regs((pixel ? 0x4400 : 0x4000) + a * 4, (z - a) * 4); for (; a < z; a++) for (int i = 0; i < 4; i++) f(g_k[pixel][a][i]);
}
/* Modos de imagem. O 0 é o do console. No X360 Mobile os triângulos somem com o corte do espaço de recorte ligado; nos retângulos e
   com o corte desligado o Xenia usa outro caminho do Vulkan, e eles aparecem. Os outros modos são só para emuladores. */
static const struct { const char *nome; uint32_t corte, face, z; } MODO[GPU_MODOS] = {
    {"1 normal, o do Xbox 360", 0x00080000, 0, 0x3F800000}, {"2 sem corte de profundidade", 0x00090000, 0, 0x3F800000}, {"3 corte no formato OpenGL", 0, 0, 0x3F800000},
    {"4 faces declaradas", 0x00080000, 0x240, 0x3F800000}, {"5 profundidade um pouco menor", 0x00080000, 0, 0x3F7F0000}};
static int g_modo;
const char *gpu_modo_nome(int m) { return MODO[m].nome; }
void gpu_modo(int m) { if (m >= 0 && m < GPU_MODOS) g_modo = m; }
/* onde se desenha na EDRAM: a tela, ou o quadrado do mapa de sombra */
typedef struct { uint32_t l, a, passo, desc; } Alvo;
static const Alvo TELA = {LARG, ALT, LARG, DESC}; static Alvo g_alvo = {LARG, ALT, LARG, DESC};
static void base(void) { /* todo quadro: a cópia da tela e o menu do sistema mexem nestes */
    w(0xC0003B00); w(0x300);
    caches(0x03000100, 0, 0x20000000);
    REGS(0x2380, 0, 0, 0, 0, 0, 0, 0, 0);
    REGS(0x2200, 0, 0x00010001, 0x87000007, 0, MODO[g_modo].corte, 0x00010000 | MODO[g_modo].face, 0x0000043F, 0, 4);
    recorte(0, 0, (int)g_alvo.l, (int)g_alvo.a); REGS(0x200E, 0, 8192 | 8192 << 16);
    REGS(0x2000, g_alvo.passo | g_alvo.passo << 18, g_alvo.desc, 0); reg(0x2301, 0); reg(0x2312, 0xFFFF);
    reg(0x2007, 0); reg(0x200D, 0); REGS(0x2100, 0x00FFFFFF, 0, 0); reg(0x2104, 15); reg(0x2293, 0); reg(0x2302, 4);
    regs(0x210C, 9); w(0x00FFFF00); w(0x00FFFF00); w(0); f((float)g_alvo.l / 2.f); f((float)g_alvo.l / 2.f); f(-(float)g_alvo.a / 2.f); f((float)g_alvo.a / 2.f); w(MODO[g_modo].z); f(0);
    REGS(0x2307, 0x000FF000, 0x000FF100);
    constantes(0, 0, 0, NK); constantes(1, 0, 0, NK);
}
int gpu_inicia(void) {
    if (g_video != VIDEO_ANEL) return 1;
    if (g_marca) return 0;
    for (int i = 0; i < 2; i++) if (!(g_cmd[i] = gpu_memoria(CMD)) || !(g_sol[i] = gpu_memoria(SOLTO))) return 2;
    uint32_t *m = MmAllocatePhysicalMemoryEx(0, 0x10000, 0x20000204 /* sem cache: a CPU lê as marcas */, 0, 0xFFFFFFFF, 0x10000); if (!m) return 2;
    memset(m, 0, 4096); g_marca = m; g_marca_fis = MmGetPhysicalAddress(m); g_copia_fis = g_marca_fis + 256;
    const float t[6] = {-.5f, -.5f, LARG - .5f, 0, LARG - .5f, ALT - .5f}; memcpy(m + 64, t, sizeof t); const float b[6] = {-.5f, -.5f, LARG - .5f, 0, LARG - .5f, 63.5f}; memcpy(m + 72, b, sizeof b); const float c[6] = {-.5f, -.5f, LADO_SOMBRA - .5f, 0, LADO_SOMBRA - .5f, LADO_SOMBRA - .5f}; memcpy(m + 80, c, sizeof c); /* os três cantos da tela, como na libxenon */
    return 0;
}

/* --- texturas: 4 bytes por ponto, em blocos de 32x32 --- */
static uint32_t bloco(uint32_t x, uint32_t y, uint32_t passo) { return ((y >> 5) * (passo >> 5) + (x >> 5)) * 1024 + video_bloco(x & 31, y & 31); }
static uint32_t m32(uint32_t v) { return (v + 31) & ~31u; }
void gpu_textura_parte(int s, uint32_t nivel, uint32_t x, uint32_t y, uint32_t l, uint32_t a, const uint32_t *c) {
    Tex *t = &g_tex[s]; if (!t->p || nivel >= t->niveis) return;
    uint32_t *d = t->p + t->mips[nivel] / 4;
    for (uint32_t j = 0; j < a; j++) for (uint32_t i = 0; i < l; i++) d[bloco(x + i, y + j, m32(t->l >> nivel))] = __builtin_bswap32(*c++);
}
int gpu_textura(int s, uint32_t l, uint32_t a, uint32_t niveis, const uint32_t *c) {
    Tex *t = &g_tex[s]; uint32_t n = 0;
    if (s <= 0 || s >= NTEX || t->p || niveis > 12) return 1;
    for (uint32_t k = 0; k < niveis; k++) { t->mips[k] = n; n += m32(l >> k) * m32(a >> k) * 4; }
    if (!(t->p = gpu_memoria(n))) return 2;
    memset(t->p, 0, n);
    t->fis = MmGetPhysicalAddress(t->p); t->l = l; t->a = a; t->niveis = niveis;
    for (uint32_t k = 0; k < niveis; k++) { uint32_t *d = t->p + t->mips[k] / 4; for (uint32_t j = 0; j < a >> k; j++) for (uint32_t i = 0; i < l >> k; i++) d[bloco(i, j, m32(l >> k))] = __builtin_bswap32(*c++); }
    return 0;
}
static void textura(int s) {
    const Tex *t = &g_tex[s]; if (!t->p) return;
    uint32_t mip = t->niveis > 1;
    alinha(); regs(0x4800 + 6, 6); /* textura 1; a constante 0 fica para a cópia da tela */
    w(0x80000002 | m32(t->l) >> 5 << 22 | (mip ? 2 << 10 | 2 << 13 : 0)); w(t->fis | 6); w((t->a - 1) << 13 | (t->l - 1));
    w(0x60Au << 1 | (mip ? 1 : 2) << 23 /* níveis misturados, ou só o maior */); w((t->niveis - 1) << 6); w(1 << 9 | (mip ? t->fis + t->mips[1] : 0));
    REGS(0x5000, 0, 0, 0);
}

/* copia a EDRAM para a memória da tela; o desenho é um retângulo de três cantos */
static uint32_t g_copia_a = ALT, g_limpa; /* linhas copiadas; e 1 para limpar a EDRAM depois, com a cor em 0x231E */
static void copia(uint32_t destino) {
    static const uint32_t vs[15] = {0x10011002, 0x00001200, 0xC4000000, 0, 0x1003C200, 0x22000000, 0x00080000, 0x00253B48, 0x00000002, 0xC80F803E, 0, 0xC2000000}; /* o canto já vem em pontos da tela */
    const Alvo *e = &g_alvo; recorte(0, 0, (int)e->l, (int)e->a);
    caches(1 << 24, g_copia_fis & ~4095u, 4096);
    REGS(0x2000, e->passo | e->passo << 18, e->desc, 0); reg(0x2301, 0); reg(0x2312, 0xFFFF);
    reg(0x2104, 15); REGS(0x210F, 0x44000000, 0x44000000, 0xC3B40000, 0x43B40000, 0x3F800000, 0);
    REGS(0x2318, 0x00100000 | g_limpa << 8, destino, e->l | e->a << 16, 0x01000000 | 6 << 7);
    reg(0x2208, 6); reg(0x2208, 6); reg(0x2200, 0x8777); reg(0x2202, 0x87000007); ocioso();
    w(0xC0003B00); w(0x100);
    w(0xC0102B00); w(0); w(15); for (int i = 0; i < 15; i++) w(vs[i]);
    REGS(0x2180, 0x00010002, 0); reg(0x2203, 0); REGS(0x2100, 0xFFFF, 0, 0); REGS(0x2204, 0x00010000, 0x00010000, 0x300); reg(0x200D, 0);
    REGS(0x4800, (e->l != LARG ? g_copia_fis + 64 : g_copia_a == ALT ? g_copia_fis : g_copia_fis + 32) | 3, 0x1000001A, 0, 0, 0, 0); REGS(0x5000, 0, 0, 0);
    w(0xC0003600); w(0x00030088);
    w(0xC0004600); w(6); reg(0x2007, 0);
    caches(0x03000100, destino, e->l * ((e->a + 31) & ~31u) * 4);
    reg(0x2318, 0); reg(0x231B, 0); ocioso();
}
static uint32_t troca(uint32_t c) { return (c & 0xFF00FF00) | (c >> 16 & 255) | (c & 255) << 16; } /* ARGB para a ordem do vértice */
static void programa(const Shader *v, const Shader *p) {
    if (v == g_vs && p == g_ps) return;
    if (p != g_ps) shader(1, p);
    if (v != g_vs) shader(0, v);
    g_vs = v; g_ps = p;
    REGS(0x2180, (uint32_t)(v->regs - 1) | (uint32_t)(p->regs - 1) << 8 | 0x30000 | (uint32_t)(v->interp - 1) << 20 | 0x10000000, 4 /* cor lida no centro do ponto */, 0xFFFFFFFF);
}
/* --- quadro --- */
static int espera(uint32_t q) { /* até a GPU terminar o quadro q */
    uint32_t t = agora_ms(), u = plat_us();
    while ((int32_t)(*g_marca - q) < 0) { if (agora_ms() - t > 10000) {
        uint32_t e = g_marca[1]; plat_registra("GPU parada; ultima etapa que terminou:"); plat_registra(ETAPA[(e & 255) < 6 ? e & 255 : 0]);
        const uint32_t v[] = {e, g_marca[0], q, g_gpu_medida.desenhos, (uint32_t)g_cmd[0], (uint32_t)g_cmd[1]}; video_diz("etapa, marca, quadro, desenhos, listas", v, 6); video_estado("estado da GPU");
        return 1;
    } espera_ms(1); }
    g_gpu_medida.espera_us = plat_us() - u;
    return 0;
}
static void limpa(uint32_t cor);
static uint32_t g_cor;
int gpu_abre(uint32_t cor) {
    int v = ++g_quadro & 1;
    if (g_quadro > 2 && espera(g_quadro - 2)) return 1;
    g_c = g_cmd[v]; g_fim_cmd = g_c + CMD / 4 - 4096; g_solto_n = 0; g_formato = g_slot = -1; g_est = ~0u; g_vs = g_ps = 0;
    g_gpu_medida.desenhos = g_gpu_medida.vertices = 0;
    g_alvo = TELA; g_cor = cor; etapa(1); base(); etapa(2); limpa(cor); etapa(3);
    g_gpu_medida.desenhos = g_gpu_medida.vertices = 0;
    return 0;
}
static void esquece(void) { g_formato = g_slot = -1; g_est = ~0u; g_vs = g_ps = 0; }
/* limpa cor e profundidade com um retângulo no fundo da cena; troca a matriz */
static void limpa(uint32_t cor) {
    static const float um[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1};
    gpu_vs(0, um, 4); gpu_ps(1, um, 1);
    g_formato = GPU_GERAL; g_est = ~0u; programa(&vs_geral, &ps_cor);
    REGS(0x2200, 0x00700702 | 4 | 7 << 4, 0x00010001, 0x87000007); reg(0x2205, 0x00010000 | MODO[g_modo].face);
    struct { float p[5]; uint32_t c; } *q = gpu_solto(4 * 24);
    for (int i = 0; i < 4; i++) { q[i].p[0] = i == 1 || i == 2 ? 1.f : -1.f; q[i].p[1] = i > 1 ? 1.f : -1.f; q[i].p[2] = 1; q[i].p[3] = q[i].p[4] = 0; q[i].c = troca(cor); }
    gpu_desenha(GPU_PRISMAS, q, 4); g_formato = -1;
}
static const uint32_t g_tamanho[] = {16, 24, 16, 16, 16, 24};
static const struct { const Shader *v, *cheio, *recorte, *mistura; } PROG[] = {{&vs_mundo, &ps_cheio, &ps_recorte, &ps_cheio}, {&vs_geral, &ps_cheio, &ps_recorte, &ps_cheio}, {&vs_luz, &ps_luz_cheio, &ps_luz_recorte, &ps_luz_vidro}, {&vs_agua, &ps_agua, &ps_agua, &ps_agua}, {&vs_sombra, &ps_sombra, &ps_sombra, &ps_sombra}, {&vs_geral_luz, &ps_geral_luz, &ps_geral_luz, &ps_geral_luz}};
void gpu_estado(int formato, uint32_t e, int slot) {
    if (formato != g_formato || (e ^ g_est) & (GPU_RECORTE | GPU_MISTURA)) { programa(PROG[formato].v, e & GPU_RECORTE ? PROG[formato].recorte : e & GPU_MISTURA ? PROG[formato].mistura : PROG[formato].cheio); g_formato = formato; }
    if (e != g_est) {
        REGS(0x2200, 0x00700700 | (e & GPU_Z ? 2 | 3 << 4 : 0) | (e & GPU_Z_GRAVA ? 4 : 0), e & GPU_DOBRA ? 0x00010408 /* 2 x textura x fundo */ : e & GPU_SOMA ? 0x01010106 : e & GPU_MISTURA ? 0x07010706 : 0x00010001, 0x87000007);
        reg(0x2205, 0x00010000 | MODO[g_modo].face | (e & GPU_FUNDO_SOME ? 2 : 0));
        if (g_est == ~0u || (e ^ g_est) & GPU_SEM_COR) reg(0x2104, e & GPU_SEM_COR ? 0 : 15);
        g_est = e;
    }
    if (slot != g_slot) { textura(slot); g_slot = slot; }
}
void gpu_vs(uint32_t c, const float *v, uint32_t n) { constantes(0, c, v, n); }
void gpu_ps(uint32_t c, const float *v, uint32_t n) { constantes(1, c, v, n); }
void gpu_janela(int x, int y, int l, int a) {
    int x1 = x + l > LARG ? LARG : x + l, y1 = y + a > ALT ? ALT : y + a; x = x < 0 ? 0 : x; y = y < 0 ? 0 : y;
    recorte(x, y, x1 < x ? x : x1, y1 < y ? y : y1);
}
void *gpu_solto(uint32_t n) { n = (n + 31) & ~31u; if (g_solto_n + n > SOLTO) return 0; void *p = g_sol[g_quadro & 1] + g_solto_n; g_solto_n += n; return p; }
void gpu_desenha(int tipo, const void *v, uint32_t n) {
    if (!v || !n || n > 65535 || g_c >= g_fim_cmd) return;
    uint32_t tam = g_tamanho[g_formato], fis = MmGetPhysicalAddress(v);
    REGS(0x4800 + 93 * 2, 0, 0, 0, 0, fis | 3, 0x10000002 | n * tam); REGS(0x5000, 0, 0, 0); /* a constante 95 vai com as duas vizinhas */
    w(0xC0003600); w(n << 16 | 0x80 | (uint32_t)tipo);
    g_gpu_medida.desenhos++; g_gpu_medida.vertices += n;
}
/* --- shaders --- */
int gpu_alvo(int s, uint32_t l, uint32_t a) {
    Tex *t = &g_tex[s]; if (t->p) return 0; uint32_t n = m32(l) * m32(a) * 4;
    if (s <= 0 || s >= NTEX || !(t->p = gpu_memoria(n))) return 2;
    memset(t->p, 0xFF, n); t->fis = MmGetPhysicalAddress(t->p); t->l = l; t->a = a; t->niveis = 1; return 0;
}
void gpu_textura_em(int c, int s, int modo) {
    const Tex *t = &g_tex[s]; if (!t->p || c < 2 || c > 14) return;
    uint32_t b = modo & GPU_REPETE ? 0 : modo & GPU_ESPELHA ? 1 : 2, fio = modo & GPU_LISA ? 1 : 0, mip = t->niveis > 1;
    alinha(); regs(0x4800 + (uint32_t)c * 6, 6);
    w(0x80000002 | m32(t->l) >> 5 << 22 | b << 10 | (b == 1 ? 2 : b) << 13); w(t->fis | 6); w((t->a - 1) << 13 | (t->l - 1));
    w(0x60Au << 1 | fio << 19 | fio << 21 | (mip ? 1u : 2u) << 23); w((t->niveis - 1) << 6); w(1 << 9 | (mip ? t->fis + t->mips[1] : 0));
    REGS(0x5000, 0, 0, 0);
}
void gpu_sombra_abre(uint32_t lado) {
    uint32_t passo = (lado + 79) / 80 * 80; g_alvo = (Alvo){lado, lado, passo, passo / 80 * ((lado + 15) / 16)}; /* cor logo depois da profundidade */
    base(); esquece(); limpa(0xFFFFFFFF);
}
void gpu_sombra_fecha(int s) { copia(g_tex[s].fis); g_alvo = TELA; base(); esquece(); limpa(g_cor); }
void gpu_copia_cena(int s) { copia(g_tex[s].fis); base(); esquece(); }
int gpu_fecha(void) {
    uint32_t *c = g_cmd[g_quadro & 1], *t = video_tela();
    etapa(4); copia(MmGetPhysicalAddress(t)); etapa(5); marca(g_quadro);
    g_gpu_medida.comandos = (uint32_t)(g_c - c);
    if (g_c >= g_fim_cmd) plat_registra("AVISO lista de comandos cheia");
    while ((g_c - c) & 31) *g_c++ = 0x80000000;
    __asm__ volatile("sync" ::: "memory");
    video_executa(MmGetPhysicalAddress(c), (uint32_t)(g_c - c));
    if (g_quadro <= 3) { /* os primeiros quadros são conferidos um a um */
        uint32_t t0 = agora_ms(); if (espera(g_quadro)) return 1;
        const uint32_t v[] = {g_quadro, g_gpu_medida.comandos, g_gpu_medida.desenhos, agora_ms() - t0}; video_diz("GPU: quadro, comandos, desenhos, ms", v, 4);
    }
    video_troca();
    return 0;
}


/* --- escolha do modo de imagem: a mesma faixa desenhada em cada modo ---
   A CPU pinta de vermelho; a cópia da EDRAM troca por azul; o desenho troca por verde, se chegar. */
int gpu_teste(void) {
    static int pronta; if (!pronta) { static uint32_t v[32 * 32]; for (int i = 0; i < 1024; i++) v[i] = 0xFF20C040; if (gpu_textura(15, 32, 32, 1, v)) return 2; pronta = 1; }
    int q = ++g_quadro & 1, guarda = g_modo, r = 0; if (g_quadro > 2 && espera(g_quadro - 2)) return 1;
    uint32_t *t = video_tela_cpu(), fis = MmGetPhysicalAddress(t); g_c = g_cmd[q]; g_fim_cmd = g_c + CMD / 4 - 4096; g_solto_n = 0;
    static const float um[16] = {1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1}, nevoa[4] = {0, 1, 0, 1}, zero[8], xy[4][2] = {{-1, 1}, {1, 1}, {1, -1}, {-1, -1}};
    for (g_modo = 0; g_modo < GPU_MODOS; g_modo++) {
        uint32_t destino = fis + (64 + (uint32_t)g_modo * 96) * LARG * 4;
        g_formato = g_slot = -1; g_est = ~0u; g_vs = g_ps = 0; g_copia_a = 64;
        base(); reg(0x231E, 0xFFC04020); g_limpa = 1; copia(destino); g_limpa = 0; /* deixa a EDRAM azul */
        base(); gpu_vs(0, um, 4); gpu_vs(6, nevoa, 1); gpu_ps(0, zero, 2);
        gpu_estado(GPU_GERAL, GPU_MISTURA, 15);
        struct { float p[5]; uint32_t c; } *v = gpu_solto(4 * 24); if (!v) { r = 2; break; }
        for (int i = 0; i < 4; i++) { v[i].p[0] = xy[i][0]; v[i].p[1] = xy[i][1]; v[i].p[2] = v[i].p[3] = v[i].p[4] = .5f; v[i].c = 0xFFFFFFFF; }
        gpu_desenha(GPU_PRISMAS, v, 4); copia(destino);
    }
    g_modo = guarda; g_copia_a = ALT; if (r) return r;
    marca(g_quadro); uint32_t *c = g_cmd[q]; while ((g_c - c) & 31) *g_c++ = 0x80000000;
    __asm__ volatile("sync" ::: "memory"); video_executa(MmGetPhysicalAddress(c), (uint32_t)(g_c - c)); video_troca();
    return 0;
}

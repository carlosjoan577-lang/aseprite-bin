/* Memória, tempo, controle e arquivos: o que o jogo pede ao Xbox. */
#include "sistema.h"
#include <string.h>
#include "kernel.h"
void *plat_paginas(uint32_t n) { void *p = 0; return NtAllocateVirtualMemory(&p, &n, 0x20003000 /* reserva + entrega, páginas de 64 KiB */, 4, 0) < 0 ? 0 : p; }
void plat_devolve(void *p) { uint32_t n = 0; NtFreeVirtualMemory(&p, &n, 0x8000 /* devolve tudo */, 0); }
uint32_t plat_ms(void) { return agora_ms(); }
static uint64_t contador(void) {
    uint32_t a, b, c;
    do __asm__ volatile("mftbu %0\nmftb %1\nmftbu %2" : "=r"(a), "=r"(b), "=r"(c)); while (a != c);
    return (uint64_t)a << 32 | b;
}
uint32_t plat_us(void) {
    static uint32_t f; if (!f) f = KeQueryPerformanceFrequency();
    uint64_t t = contador();
    return (uint32_t)(t / f * 1000000u + t % f * 1000000u / f);
}
uint32_t plat_us_por_s(void) {
    uint32_t m = agora_ms(); while (agora_ms() == m) { }
    m = agora_ms(); uint32_t u = plat_us(); espera_ms(200);
    uint32_t n = agora_ms(); while (agora_ms() == n) { }
    n = agora_ms(); u = plat_us() - u;
    return (uint32_t)((uint64_t)u * 1000 / (n - m));
}
int pad_le(uint32_t i, void *s) { return (int)XamInputGetState(i, 1, s); }
void pad_vibra(uint32_t i, uint32_t forte, uint32_t leve) { uint16_t m[2] = {(uint16_t)forte, (uint16_t)leve}; XamInputSetState(i, 0, m, 0, 0, 0); }
static int abre(uint32_t *h, const char *s, uint32_t acesso, uint32_t modo) {
    uint16_t n = (uint16_t)strlen(s); NomeA nome = {n, (uint16_t)(n + 1), s}; Objeto o = {*s == '\\' ? 0 : 0xFFFFFFFD /* nomes como GAME: */, &nome, 0x40}; EstadoIO e;
    return NtCreateFile(h, acesso, &o, &e, 0, 0x80, 1, modo, 0x60) < 0;
}
int arq_le(const char *nome, void *d, uint32_t max) {
    uint32_t h; int64_t pos = 0; EstadoIO e = {0, 0};
    if (abre(&h, nome, 0x80100000, 1 /* só se existir */)) return -1;
    int32_t r = NtReadFile(h, 0, 0, 0, &e, d, max, &pos); NtClose(h);
    return r < 0 ? -1 : (int)e.info;
}
int arq_parte(const char *nome, uint32_t de, void *d, uint32_t max) {
    uint32_t h; int64_t pos = de; EstadoIO e = {0, 0};
    if (abre(&h, nome, 0x80100000, 1)) return -1;
    int32_t r = NtReadFile(h, 0, 0, 0, &e, d, max, &pos); NtClose(h);
    return r < 0 ? (uint32_t)r == 0xC0000011 /* fim do arquivo */ ? 0 : -1 : (int)e.info;
}
int arq_grava(const char *nome, const void *d, uint32_t n) {
    uint32_t h; int64_t pos = 0; EstadoIO e = {0, 0}, f;
    if (abre(&h, nome, 0x40100000, 5 /* cria ou substitui */)) return 1;
    int32_t r = NtWriteFile(h, 0, 0, 0, &e, d, n, &pos);
    if (r >= 0) r = NtFlushBuffersFile(h, &f);
    NtClose(h);
    return r < 0 || e.info != n;
}
static uint32_t g_pasta, g_pos; static int g_primeira;
static uint64_t g_entrada[(sizeof(Entrada) + 256) / 8];
static uint32_t g_pasta_erro;
uint32_t pasta_erro(void) { return g_pasta_erro; }
static int32_t pasta_tenta(const char *s, uint16_t n) {
    NomeA nome = {n, (uint16_t)(n + 1), s}; Objeto o = {*s == '\\' ? 0 : 0xFFFFFFFD, &nome, 0x40}; EstadoIO e;
    return NtCreateFile(&g_pasta, 0x80100000, &o, &e, 0, 0x80, 3, 1, 0x21 /* pasta, espera cada pedido */);
}
/* A raiz de uma unidade só abre com a barra no fim; outras pastas podem recusar a barra: tenta como veio e depois do outro jeito. */
int pasta_abre(const char *s) {
    static char t[512]; uint32_t n = (uint32_t)strlen(s); if (!n || n > 510) { g_pasta_erro = 0xC0000033; return 1; }
    pasta_fecha(); g_primeira = 1; g_pos = ~0u; memcpy(t, s, n + 1);
    int32_t r = pasta_tenta(t, (uint16_t)n); g_pasta_erro = (uint32_t)r; if (r >= 0) return 0;
    if (t[n - 1] == '\\') t[--n] = 0; else { t[n++] = '\\'; t[n] = 0; }
    if (pasta_tenta(t, (uint16_t)n) >= 0) { g_pasta_erro = 0; return 0; }
    g_pasta = 0; return 1;
}
int pasta_prox(char nome[256], uint32_t *tam) {
    static const NomeA TUDO = {1, 2, "*"};
    if (!g_pasta) return 0;
    if (g_pos == ~0u) {
        EstadoIO e; memset(g_entrada, 0, sizeof g_entrada); /* o pendrive FAT32 não escreve `proxima`: tem de estar zerada */
        int32_t r = NtQueryDirectoryFile(g_pasta, 0, 0, 0, &e, g_entrada, sizeof g_entrada, g_primeira ? &TUDO : 0, (uint32_t)g_primeira);
        g_pasta_erro = (uint32_t)r; if (r < 0) return 0;
        g_primeira = 0; g_pos = 0;
    }
    const Entrada *x = (const Entrada *)((const uint8_t *)g_entrada + g_pos); uint32_t resto = (uint32_t)sizeof g_entrada - g_pos - (uint32_t)sizeof(Entrada), n = x->letras;
    if (n > 255) n = 255;
    if (n > resto) n = resto;
    memcpy(nome, x->nome, n); nome[n] = 0; *tam = x->fim >> 32 ? ~0u : (uint32_t)x->fim;
    g_pos = x->proxima && x->proxima < sizeof g_entrada - g_pos - sizeof(Entrada) ? g_pos + x->proxima : ~0u;
    return x->atributos & 0x10 ? 2 : 1;
}
void pasta_fecha(void) { if (g_pasta) NtClose(g_pasta); g_pasta = 0; }
void perfil_nome(uint32_t i, char nome[16]) { memset(nome, 0, 16); if (XamUserGetName(i, nome, 16)) nome[0] = 0; nome[15] = 0; }

/* Teclado do sistema. A chamada é a do XSDK, que a comprovou no console: evento de aviso, 997 na volta e o desenho do jogo seguindo enquanto ele está aberto. */
#define TECLAS 260
static Pedido g_teclado; static uint16_t g_texto[TECLAS], g_padrao[TECLAS];
int teclado_abre(uint32_t usuario, const uint16_t *padrao, int chat) {
    memset(&g_teclado, 0, sizeof g_teclado); memset(g_texto, 0, sizeof g_texto); for (uint32_t i = 0; i < TECLAS - 1 && (g_padrao[i] = padrao[i]); i++) g_padrao[i + 1] = 0;
    if (NtCreateEvent(&g_teclado.evento, 0, 0, 0) < 0) g_teclado.evento = 0;
    uint32_t r = XamShowKeyboardUI(usuario, 0, g_padrao, chat ? u"Chat" : u"Semente do mundo", chat ? u"Mensagem, ou comando com / na frente." : u"N\u00FAmero ou palavra. Vazio sorteia uma.", g_texto, chat ? 257 : 64, &g_teclado);
    if (r == 997) return 0;
    if (g_teclado.evento) NtClose(g_teclado.evento);
    g_teclado.evento = 0; return r ? (int)r : 1;
}
int teclado_olha(uint16_t *texto, uint32_t n) {
    if (g_teclado.resultado == 997) return -1;
    __asm__ volatile("sync"); if (g_teclado.evento) NtClose(g_teclado.evento);
    g_teclado.evento = 0; if (g_teclado.resultado || g_teclado.erro) return 0;
    for (uint32_t i = 0; i < n; i++) texto[i] = i + 1 < n && i < TECLAS ? g_texto[i] : 0;
    return 1;
}

/* --- linhas de execução ---
   O xsdk provou no console: sem lugar marcado a linha nasce no mesmo núcleo de quem a criou; com o bit no byte de cima ela nasce onde se pede.
   Duas em núcleos diferentes rendem o dobro; duas no mesmo núcleo, nada. */
static void linha_parte(void (*rotina)(uint32_t), uint32_t dado) { rotina(dado); ExTerminateThread(0); }
int linha_cria(void (*rotina)(uint32_t), uint32_t dado, uint32_t nucleo) {
    uint32_t h = 0, id = 0; int32_t r = ExCreateThread(&h, 256 * 1024, &id, (void *)linha_parte, (void *)rotina, (void *)dado, 1u << nucleo << 24);
    if (r < 0) return 1;
    NtClose(h); return 0;
}
uint32_t linha_quem(void) { uint32_t r; __asm__ volatile("mr %0, 13" : "=r"(r)); return r; } /* r13: bloco do sistema, um por linha do processador */
void linha_dorme(uint32_t ms) { espera_ms(ms); }

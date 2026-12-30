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
    uint16_t n = (uint16_t)strlen(s); NomeA nome = {n, (uint16_t)(n + 1), s}; Objeto o = {0xFFFFFFFD, &nome, 0x40}; EstadoIO e;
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

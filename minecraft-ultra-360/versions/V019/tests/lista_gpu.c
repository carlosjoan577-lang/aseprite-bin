/* Confere a lista de comandos da GPU contra as regras do console que o Xenia não cobra.
   Compila junto o gpu.c de verdade (PowerPC, qemu-ppc), com o kernel trocado por memória comum. */
#include <stdio.h>
#include <stdlib.h>
#include <sys/mman.h>
#include "gpu.c"
VideoModo g_video = VIDEO_ANEL; static uint32_t *g_t, g_erros, g_pacotes, g_desenhos; static int g_regra[8];
static const char *const REGRA[8] = {"", "constantes de shader em grupos inteiros de 4", "constantes alinhadas em 16 bytes", "constantes de busca em grupos inteiros de 6", "sem os comandos 0x60 a 0x63", "lista em linha de 128 bytes", "pacotes inteiros e conhecidos", "nenhum desenho com a EDRAM em modo de copia, fora a propria copia"};
static void erro(int r, uint32_t v) { g_erros++; if (!g_regra[r]++) printf("  regra quebrada: %s (%08X)\n", REGRA[r], v); }
static void le(const uint32_t *l, uint32_t n) {
    static uint32_t modo = 4;
    if ((uint32_t)l & 127) erro(5, (uint32_t)l);
    for (uint32_t i = 0; i < n; g_pacotes++) {
        uint32_t c = l[i], t = c >> 30, q = (c >> 16 & 0x3FFF) + 1;
        if (t == 2) { i++; continue; }
        if (t == 1 || i + 1 + q > n) { erro(6, c); return; }
        if (t == 0) {
            uint32_t r = c & 0x7FFF;
            if (r >= 0x4000 && r < 0x4800) { if ((r | q) & 15) erro(1, c); if ((uint32_t)(l + i + 1) & 15) erro(2, c); }
            if (r >= 0x4800 && r < 0x48C0 && ((r - 0x4800) % 6 || q % 6)) erro(3, c);
            if (r <= 0x2208 && r + q > 0x2208) modo = l[i + 1 + 0x2208 - r];
        } else {
            uint32_t op = c >> 8 & 127;
            if (op >= 0x60 && op <= 0x63) erro(4, c);
            if (op == 0x36 || op == 0x22) { g_desenhos++; if (modo == 6 && l[i + q] != 0x00030088) erro(7, c); }
        }
        i += 1 + q;
    }
}
void *MmAllocatePhysicalMemoryEx(uint32_t a, uint32_t n, uint32_t p, uint32_t b, uint32_t c, uint32_t d) { return aligned_alloc(0x10000, (n + 0xFFFF) & ~0xFFFFu); }
uint32_t MmGetPhysicalAddress(const void *p) { return (uint32_t)p; }
uint32_t KeDelayExecutionThread(uint32_t a, uint32_t b, const int64_t *c) { return 0; }
static uint8_t g_hora[32]; uint8_t *const __imp_KeTimeStampBundle = g_hora;
void plat_registra(const char *s) { puts(s); } uint32_t plat_us(void) { return 0; }
void video_diz(const char *s, const uint32_t *v, int n) { } void video_estado(const char *s) { }
uint32_t *video_tela(void) { return g_t; } uint32_t *video_tela_cpu(void) { return g_t; } void video_troca(void) { } uint32_t video_bloco(uint32_t x, uint32_t y) { return y * 32 + x; }
void video_executa(uint32_t f, uint32_t n) { le((const uint32_t *)f, n); *g_marca = g_quadro; }
int main(void) {
    g_t = aligned_alloc(4096, 1280 * 736 * 4); static uint32_t cor[64 * 64 + 32 * 32]; float k[32 * 4] = {0};
    if (gpu_inicia() || gpu_textura(1, 64, 64, 2, cor) || gpu_alvo(16, LADO_SOMBRA, LADO_SOMBRA) || gpu_alvo(18, 1280, 720) || gpu_textura(17, 32, 32, 1, cor)) return 2;
    for (int q = 0; q < 5; q++) {
        gpu_abre(0xFF102030);
        /* o caminho dos shaders: mapa de sombra, cena, cópia da tela e água */
        if (q & 1) { gpu_sombra_abre(LADO_SOMBRA); for (uint32_t e = 0; e < 8; e++) { gpu_vs(4, k, 2); gpu_estado(GPU_SOMBRA, e, 1); gpu_desenha(GPU_PRISMAS, gpu_solto(16 * 12), 12); } gpu_sombra_fecha(16); }
        for (uint32_t c = 9; c < 32; c++) for (uint32_t n = 1; c + n <= 32; n++) { gpu_vs(c, k, n); gpu_ps(c, k, n); }
        for (int c = 2; c < 5; c++) { gpu_textura_em(c, 14 + c, c); for (int m = GPU_LUZ; m <= GPU_GERAL_LUZ; m++) for (uint32_t e = 0; e < 32; e++) { gpu_estado(m, e, 1); gpu_desenha(GPU_PRISMAS, gpu_solto(24 * 12), 12); } if (c == 3) gpu_copia_cena(18); }
        for (uint32_t c = 0; c < 9; c++) for (uint32_t n = 1; c + n <= 9; n++) { gpu_vs(c, k, n); if (c + n <= 4) gpu_ps(c, k, n); } /* o jogo grava de 1 a 4 por vez, em qualquer posição */
        for (int m = 0; m < 2; m++) for (uint32_t e = 0; e < 64; e++) { gpu_estado(m, e, 1); gpu_desenha(e & 1 ? GPU_PRISMAS : GPU_TRIANGULOS, gpu_solto(24 * 12), 12); }
        gpu_janela(10, 10, 50, 50); gpu_fecha();
    }
    for (int q = 0; q < 5; q++) if (gpu_teste()) return 3;
    if (g_desenhos < 5 * 129) { printf("  poucos desenhos: %u\n", g_desenhos); g_erros++; }
    printf("%s lista da GPU nas regras do console: %u pacotes, %u desenhos, %u erros\n", g_erros ? "FALHOU" : "PASSOU", g_pacotes, g_desenhos, g_erros);
    return g_erros != 0;
}

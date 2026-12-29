#!/bin/bash
# Confere no PC o que a plataforma calcula sozinha: floor e fmod contra a glibc, e a ordem dos pontos da tela.
set -eu
cd "$(dirname "$0")/.."; T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
sed -n '/^uint32_t video_bloco/,/^}/p' platform/xbox360/video.c > "$T/bloco.h"
gcc -O2 -c -Dfloor=x_floor -Dfmod=x_fmod -Dfmodf=x_fmodf -Dmemcpy=x_memcpy -Dmemmove=x_memmove -Dmemset=x_memset -Dstrlen=x_strlen -Dstrcmp=x_strcmp -ffreestanding -fno-builtin -o "$T/l.o" platform/xbox360/libc.c
cat > "$T/t.c" <<'C'
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
enum { LARG = 1280, ALT_MEM = 736 };
#include "bloco.h"
double x_floor(double), x_fmod(double, double); void *x_memmove(void *, const void *, size_t), *x_memset(void *, int, size_t);
static uint64_t s = 88172645463325252ull;
static uint64_t r(void) { s ^= s << 13; s ^= s >> 7; return s ^= s << 17; }
static double d(void) { uint64_t u = r(); double v; if (u & 1) return (double)(int64_t)r() / (double)(1ull << (r() & 63)); memcpy(&v, &u, 8); return v; }
static int dif(double a, double b) { return a != a ? b == b : memcmp(&a, &b, 8) != 0; }
int main(void) {
    long f = 0; static uint8_t v[LARG * ALT_MEM]; static const double e[] = {0., -0., 1., -1., .5, -.5, 5e-324, -5e-324, 4503599627370496., -4503599627370497., INFINITY, -INFINITY, NAN};
    for (int i = 0; i < 13; i++) { f += dif(floor(e[i]), x_floor(e[i])); for (int j = 0; j < 13; j++) f += dif(fmod(e[i], e[j]), x_fmod(e[i], e[j])); }
    for (int i = 0; i < 2000000; i++) { double a = d(), b = d(); f += dif(floor(a), x_floor(a)); if (i < 300000) f += dif(fmod(a, b), x_fmod(a, b)); }
    printf("%s floor e fmod iguais a glibc (%ld diferencas)\n", f ? "FALHOU" : "PASSOU", f);
    long g = 0;
    for (uint32_t y = 0; y < ALT_MEM; y++) for (uint32_t x = 0; x < LARG; x++) { uint32_t o = video_bloco(x, y); if (o >= sizeof v || v[o]++) g++; }
    for (uint32_t y = 0; y < ALT_MEM; y++) for (uint32_t x = 0; x < LARG; x++) g += video_bloco(x, y) != ((y / 32) * 40 + x / 32) * 1024 + video_bloco(x % 32, y % 32);
    printf("%s cada ponto da tela tem um lugar so (%ld erros)\n", g ? "FALHOU" : "PASSOU", g);
    char m[64], n[64]; long h = 0;
    for (int i = 0; i < 100000; i++) { for (int k = 0; k < 64; k++) m[k] = n[k] = (char)r(); int a = r() & 31, b = r() & 31, c = r() & 31; if (i & 1) memmove(m + a, m + b, c), x_memmove(n + a, n + b, c); else memset(m + a, b, c), x_memset(n + a, b, c); h += memcmp(m, n, 64) != 0; }
    printf("%s memmove e memset (%ld erros)\n", h ? "FALHOU" : "PASSOU", h);
    return f || g || h;
}
C
gcc -O2 -fno-builtin -I"$T" -o "$T/t" "$T/t.c" "$T/l.o" -lm; "$T/t"
# coeficientes do redimensionador: REF saiu de uma comparação palavra por palavra com a conta da D3D oficial (docs/RESULTADO_CONSOLE.md)
cat > "$T/e.c" <<'C'
#include <stdio.h>
#include "escala.h"
int main(void) { /* sinal da TV: largura, altura, largura que aparece, entrelaçado, MHz por ponto */
    static const uint32_t m[][5] = {{1280, 720, 1280, 0, 74}, {1920, 1080, 1920, 0, 148}, {1920, 1080, 1920, 1, 74}, {640, 480, 640, 0, 27}, {720, 480, 704, 0, 27}, {720, 576, 704, 1, 13}, {1360, 768, 1360, 0, 85}, {1024, 768, 1024, 0, 65}, {1280, 720, 1280, 0, 138}, {1440, 900, 1440, 0, 106}, {1280, 1024, 1280, 0, 108}};
    uint32_t h = 2166136261u; static Escala e; EscalaPedido p = {0};
    for (int i = 0; i < 11; i++) { escala_calcula(&e, &p, 1280, 720, m[i][0], m[i][1], m[i][2], 1, (int)m[i][3], 500, m[i][4]); for (unsigned k = 0; k < sizeof e / 4; k++) h = (h ^ ((uint32_t *)&e)[k]) * 16777619u; }
    printf("%s redimensionador da TV igual ao de referencia em 11 sinais (%08X)\n", h == REF ? "PASSOU" : "FALHOU", h); return h != REF;
}
C
gcc -O2 -ffp-contract=off -DREF=0x71E21921u -Iplatform/xbox360 -o "$T/e" "$T/e.c" platform/xbox360/escala.c; "$T/e"

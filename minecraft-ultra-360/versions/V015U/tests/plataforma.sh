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
# lista de comandos da GPU: regras medidas em console (xsdk, docs/HARDWARE.md) que o Xenia deixa passar
python3 tools/xenos_asm.py platform/xbox360/shaders.xsh "$T/shaders.h"
powerpc-linux-gnu-gcc -m32 -mcpu=7400 -O2 -static -std=gnu17 -I"$T" -Iplatform/xbox360 -o "$T/lista" tests/lista_gpu.c && qemu-ppc -cpu 7400 "$T/lista"

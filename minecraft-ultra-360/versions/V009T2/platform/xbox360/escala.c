/* Redimensionador da saída de vídeo: da tela do jogo (1280x720) para o sinal que a TV recebe.
   O sistema só monta os comandos; os coeficientes dos filtros quem calcula é o jogo. Contas em funções puras,
   conferidas em tests/plataforma.sh. Filtros: 1 Catmull-Rom (aumenta), 5 Lanczos (diminui), 7 ponto a ponto. */
#include "escala.h"
enum { FASES = 16, MAX_TOMADAS = 10 };
static float absf(float v) { return v < 0 ? -v : v; }
static float seno(float v) { /* v até algumas dezenas */
    double x = v / 6.283185307179586; x -= (double)(int32_t)(x + (x < 0 ? -.5 : .5)); x *= 6.283185307179586;
    double q = x * x, t = x, s = x;
    for (int i = 1; i < 12; i++) { t *= -q / (2 * i * (2 * i + 1)); s += t; }
    return (float)s;
}
static float sinc(float x) { if (x == 0) return 1; x *= 3.14159274f; return seno(x) / x; }
static float catmull(float v) {
    float x = absf(v), q = x * x;
    return x < 1 ? 1.5f * q * x - 2.5f * q + 1 : x < 2 ? 2.5f * q - .5f * q * x - 4 * x + 2 : 0;
}
static void coeficientes(int tipo, uint32_t tomadas, float corte, float *c) {
    uint32_t n = tomadas * FASES; float meio = n * .5f;
    for (uint32_t i = 0; i < n; i++) {
        float x = ((float)i - meio) * corte;
        c[i] = tipo == 7 ? (i >= (n - FASES) / 2 && i < (n + FASES) / 2) : tipo == 5 ? sinc(.25f * x) * sinc(x) : catmull(x);
    }
    c[0] = 0;
    for (uint32_t f = 0; f < FASES; f++) { /* cada fase soma 1 */
        float s = 0; for (uint32_t t = 0; t < tomadas; t++) s += c[t * FASES + f];
        s = 1 / s; for (uint32_t t = 0; t < tomadas; t++) c[t * FASES + f] *= s;
    }
}
/* números inteiros que somam sempre 512 por fase; as tomadas de fora têm mais casas */
static void inteiros(const float *c, uint32_t *d, int n) {
    int casas[MAX_TOMADAS + 2];
    for (int t = 0; t < n; t++) casas[t] = 2;
    if (n > 2) casas[(n + 2) / 2] = casas[(n - 3) / 2] = 1;
    casas[n / 2] = casas[(n - 1) / 2] = 0;
    for (int f = 0; f < FASES; f++) {
        float v[MAX_TOMADAS]; int q[MAX_TOMADAS], falta = 512;
        for (int t = 0; t < n; t++) {
            v[t] = c[t * FASES + f]; float e = (float)(1 << (casas[t] + 7)) * v[t];
            q[t] = (int)(v[t] > 0 ? (double)e + .5 : (double)e - .5); falta -= q[t] << (2 - casas[t]);
        }
        for (int volta = 0; falta && volta < 512; volta++) {
            int melhor = 0, sobe = falta > 0; float menor = 1000;
            for (int t = 0; t < n; t++) {
                int p = 4 >> casas[t]; float e = 1000, r = (float)(1 << (casas[t] + 7)) * v[t];
                if (absf(v[t]) > 0) e = absf(((float)(sobe ? q[t] : q[t] - 1) - r) / r);
                if (sobe ? q[t] < 255 && falta >= p : falta <= -p && (casas[t] ? q[t] > -256 : q[t] > 0)) if (e < menor) menor = e, melhor = t;
            }
            q[melhor] += sobe ? 1 : -1; falta += (sobe ? -4 : 4) >> casas[melhor];
        }
        for (int t = 0; t < n; t++) d[t * FASES + f] = (uint32_t)(q[t] << (2 - casas[t]));
    }
}
static void filtro(uint32_t *d, int entrelacada, int tipo, float razao, uint32_t tomadas) {
    static float c[MAX_TOMADAS * FASES]; union { float f; uint32_t u; } x; float k = entrelacada ? 2 / razao : 1 / razao;
    if (k > 1) k = 1;
    if (entrelacada) k *= .75f; else if (razao > .9999996f && razao < 1.0000010f) tipo = 7;
    x.f = k * .0625f; d[0] = tomadas; d[1] = x.u;
    uint32_t passo = (uint32_t)(int32_t)(razao * 524288.f + .5f); d[0x288 / 4] = passo > 0x1FFFFF ? 0x1FFFFF : passo;
    coeficientes(tipo, tomadas, x.f, c); inteiros(c, d + 2, (int)tomadas);
}
static float ajusta(float v, float alvo) { return v >= alvo && v <= alvo * 1.0000025f ? alvo : v; }
static uint32_t inicio(uint32_t passo, float k, uint32_t tomadas) { return (uint32_t)(int32_t)(((float)passo * k + (float)tomadas + 1) * 64 + .5f) << 9; }
void escala_calcula(Escala *e, const EscalaPedido *p, uint32_t l, uint32_t a, uint32_t tv_l, uint32_t tv_a, uint32_t tv_real, int esticada, int entrelacada, uint32_t mhz_gpu, uint32_t mhz_ponto) {
    uint32_t x0 = (uint32_t)p->x0, y0 = (uint32_t)p->y0, x1 = (uint32_t)p->x1, y1 = (uint32_t)p->y1;
    if (!x0 && !y0 && !x1 && !y1) x1 = l, y1 = a;
    uint32_t ol = x1 - x0, oa = y1 - y0, ox = x0, sl = p->larg ? (uint32_t)p->larg : tv_l, sa = (uint32_t)p->alt;
    if (!sa) { sa = sl * oa / ol; if (esticada || sa > oa || sa > tv_a) sa = tv_a; }
    if (tv_real != tv_l) { /* sinal com bordas: usa só o que aparece */
        if (sl >= tv_real && sl <= tv_l) sl = tv_real;
        if (ol >= tv_real && ol <= tv_l) ox = (tv_l - sl) / 2, ol = tv_real;
    }
    uint32_t sx = (tv_real - sl) / 2, sy = (tv_a - sa) / 2, campos = entrelacada ? 2 : 1;
    e->orig_xy = ox << 16 | y0; e->orig_wh = ol << 16 | oa; e->sai_xy = sx << 16 | sy; e->sai_wh = sl << 16 | sa; e->tela_wh = l << 16 | a;
    e->tipo_v = p->tipo_v; e->tipo_h = p->tipo_h;
    if (!e->tipo_h) e->tipo_h = ol == sl ? 7 : ol < sl ? 1 : 5;
    if (!e->tipo_v) e->tipo_v = oa == sa / campos ? (entrelacada ? 5 : 7) : oa < sa / campos ? 1 : 5;
    float rh = ajusta((float)ol / (float)sl, 4), rv = ajusta(ajusta(ajusta((float)campos * (float)oa / (float)sa, 4), 3), 2);
    if (!mhz_ponto) mhz_ponto = 74; /* sinal de 720p, se o sistema não disser */
    uint32_t th = mhz_gpu / mhz_ponto * 2, tv = 0x1E00 / ol - 1, cabe = (uint32_t)((float)mhz_gpu / ((float)mhz_ponto * rh));
    if (th > MAX_TOMADAS) th = MAX_TOMADAS;
    if (tv > 6) tv = 6;
    if (tv >= cabe) tv = cabe;
    if (!tv) tv = 1;
    if (!th) th = 1;
    uint32_t *h = e->hw; for (int i = 0; i < 0x160; i++) h[i] = 0;
    filtro(h, entrelacada, e->tipo_v, rv, tv); filtro(h + 0x28C / 4, 0, e->tipo_h, rh, th);
    uint32_t pv = h[0x288 / 4], ph = h[0x514 / 4], lm = (l + 31) & ~31u;
#define H(o) h[(o) / 4]
    H(0x518) = sy & 0xFFF; H(0x51C) = (tv_a - sa - sy) & 0xFFF; H(0x520) = sx & 0xFFF; H(0x524) = (tv_real - sl - sx) & 0xFFF;
    H(0x528) = H(0x53C) = lm; H(0x540) = (a + 1) & ~1u; H(0x548) = (ox & 0xFFF) << 16 | (y0 & 0xFFF); H(0x54C) = (ol & 0xFFF) << 16 | (oa & 0xFFF);
    H(0x550) = 1; H(0x554) = ((th - 1) << 8 & 0xF00) | ((tv - 1) & 7); H(0x560) = ph << 5 & 0x03FFFFE0;
    H(0x564) = inicio(ph, 1.9073486328125e-06f, th) & 0xFFE00; H(0x56C) = 0x01000000; H(0x570) = pv << (entrelacada ? 4 : 5) & 0x03FFFFFF;
    H(0x574) = inicio(pv, entrelacada ? 9.5367431640625e-07f : 1.9073486328125e-06f, tv) & 0x7FE00;
    if (entrelacada) H(0x578) = inicio(pv, 2.86102294921875e-06f, tv) & 0x7FE00;
    H(0x57C) = ((ol + 3) / 4 - 1) & 0x3FF;
}

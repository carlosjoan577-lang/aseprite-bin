/* Heap da UMR: uma região de tamanho fixo em blocos de 64 KiB. Cada bloco guarda células de um só tamanho;
   objetos maiores que 2 KiB ocupam blocos inteiros. Nada se move. Os bits de marca ficam fora dos objetos,
   então um objeto Java custa só um ponteiro de cabeçalho e a marcação não suja o cache dele. */
#include "interno.h"
#define BLOCO 65536u
#define PILHA_MARCA 1024
enum { LIVRE, CELULAS, GRANDE, RESTO };
static const uint16_t TAM[] = {16, 24, 32, 48, 64, 96, 128, 192, 256, 384, 512, 768, 1024, 2048};
#define NTAM (sizeof TAM / sizeof *TAM)
typedef struct { uint32_t tam, topo, marca[BLOCO / 16 / 32]; uint8_t tipo; } Bloco; /* topo: células já usadas; em RESTO, distância até o início */
static Bloco *g_b;
static uint8_t *g_base;
static uint32_t g_n, g_prox, g_atual[NTAM]; /* bloco aberto de cada tamanho, +1 */
static UmrMemoria g_m;
static void *g_pilha;

int umr_heap_inicia(uint32_t bytes) {
    g_n = bytes / BLOCO;
    uint32_t meta = (g_n * (uint32_t)sizeof(Bloco) + BLOCO - 1) & ~(BLOCO - 1);
    if (g_n < NTAM) return 1;
    uint8_t *r = umr_p.reserva(umr_p.ctx, meta + g_n * BLOCO);
    if (!r || (uintptr_t)r & (BLOCO - 1)) return 1;
    g_b = (Bloco *)r; g_base = r + meta; g_prox = 0;
    memset(g_atual, 0, sizeof g_atual); memset(&g_m, 0, sizeof g_m);
    g_m.teto = g_n * BLOCO;
    return 0;
}
static Obj *cheio(void) { g_m.falhas++; mrt_exc = &umr_oom; return 0; }
Obj *umr_aloca(const Cls *k, uint32_t n) {
    Obj *o;
    MRT_PONTO();
    if (n <= TAM[NTAM - 1]) {
        unsigned t = 0;
        while (TAM[t] < n) t++;
        Bloco *b = g_atual[t] ? &g_b[g_atual[t] - 1] : 0;
        if (!b || (b->topo + 1) * b->tam > BLOCO) {
            if (g_prox == g_n) return cheio();
            b = &g_b[g_prox++]; g_atual[t] = g_prox; b->tipo = CELULAS; b->tam = TAM[t]; b->topo = 0; g_m.reservado += BLOCO;
        }
        n = b->tam;
        o = (Obj *)(g_base + (uint32_t)(b - g_b) * BLOCO + b->topo++ * n);
    } else {
        uint32_t q = (n - 1) / BLOCO + 1; /* n vem de mrt_newarr, que já barrou o estouro */
        if (q > g_n - g_prox) return cheio();
        Bloco *b = &g_b[g_prox];
        b->tipo = GRANDE; b->tam = n; b->topo = 1;
        for (uint32_t i = 1; i < q; i++) b[i].tipo = RESTO, b[i].topo = i;
        o = (Obj *)(g_base + g_prox * BLOCO);
        g_prox += q; g_m.reservado += q * BLOCO;
    }
    o->cls = k; /* a região nasce zerada; quando houver varredura, ela zera o que liberar */
    g_m.usado += n; g_m.objetos++;
    return o;
}
void umr_memoria(UmrMemoria *m) { *m = g_m; }
void umr_anexa_pilha(void *b) { g_pilha = b; }

/* --- marcação --- */
static Obj *g_fila[PILHA_MARCA];
static uint32_t g_nf;
static int g_estouro;
static UmrRastreio g_r;
/* p pode ser qualquer palavra: só vale se cair dentro de um objeto alocado */
static void marca(uintptr_t p) {
    uintptr_t d = p - (uintptr_t)g_base;
    if (p < (uintptr_t)g_base || d >= (uintptr_t)g_prox * BLOCO) return;
    uint32_t i = (uint32_t)(d / BLOCO), c = 0;
    Bloco *b = &g_b[i];
    if (b->tipo == RESTO) { i -= b->topo; b = &g_b[i]; }
    else if (b->tipo == CELULAS) { c = (uint32_t)(d % BLOCO) / b->tam; if (c >= b->topo) return; }
    Obj *o = (Obj *)(g_base + i * BLOCO + (b->tipo == CELULAS ? c * b->tam : 0));
    if (!o->cls || b->marca[c >> 5] >> (c & 31) & 1) return;
    b->marca[c >> 5] |= 1u << (c & 31);
    g_r.vivos++; g_r.vivos_bytes += b->tam;
    if (g_nf < PILHA_MARCA) g_fila[g_nf++] = o; else g_estouro = 1;
}
static void filhos(const Obj *o) {
    if (o->cls == &mrt_K_arrA) { for (int32_t i = 0; i < MLEN(o); i++) marca((uintptr_t)MARR(o, Obj *)[i]); return; }
    for (const Cls *k = o->cls; k; k = k->super)
        for (uint32_t i = 0; i < k->nrefs; i++) marca((uintptr_t) * (Obj *const *)((const uint8_t *)o + k->refs[i]));
}
static void esvazia(void) { while (g_nf) filhos(g_fila[--g_nf]); }
static __attribute__((noinline)) void pilha(void) {
    __builtin_unwind_init(); /* põe os registradores preservados na pilha */
    uintptr_t *p = __builtin_frame_address(0);
    for (; g_pilha && (void *)p < g_pilha; p++) { marca(*p); esvazia(); }
}
void umr_rastreia(UmrRastreio *r) {
    memset(&g_r, 0, sizeof g_r); g_nf = 0; g_estouro = 0;
    for (uint32_t i = 0; i < g_prox; i++) memset(g_b[i].marca, 0, sizeof g_b[i].marca);
    marca((uintptr_t)mrt_exc);
    for (Cls *k = umr_espelhos; k; k = k->prox) marca((uintptr_t)k->espelho);
    for (uint32_t m = 0; m < umr_nmod; m++) {
        const UmrModulo *u = umr_mod[m];
        for (uint32_t i = 0; i < u->ntextos; i++) marca((uintptr_t)u->textos_obj[i]);
        for (uint32_t i = 0; i < u->nraizes; i++) { marca((uintptr_t)*u->raizes[i]); esvazia(); }
        esvazia();
    }
    pilha(); esvazia();
    while (g_estouro) { /* a fila encheu: revisita os marcados até não faltar ninguém */
        g_estouro = 0;
        for (uint32_t i = 0; i < g_prox; i++)
            if (g_b[i].tipo != RESTO)
                for (uint32_t c = 0; c < g_b[i].topo; c++)
                    if (g_b[i].marca[c >> 5] >> (c & 31) & 1) { filhos((Obj *)(g_base + i * BLOCO + c * (g_b[i].tipo == CELULAS ? g_b[i].tam : 0))); esvazia(); }
    }
    g_r.soltos = g_m.objetos - g_r.vivos;
    *r = g_r;
}
#if UMR_GC_INCREMENTAL
volatile uint32_t mrt_gc_marcando, mrt_gc_pedido;
uint32_t mrt_gc_anotados, mrt_gc_pontos; /* os testes conferem que o código gerado passa pelos ganchos */
void mrt_gc_anota(Obj *o) { (void)o; mrt_gc_anotados++; }
void mrt_gc_ponto(void) { mrt_gc_pontos++; }
#endif

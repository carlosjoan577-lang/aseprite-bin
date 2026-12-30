/* mrt: o que o código gerado pelo jaot usa. Quem hospeda a runtime usa umr.h.

   Contrato de memória com o futuro coletor (ver docs/MEMORIA_E_GC.md):
   - o coletor não move objetos; ponteiro C para objeto continua válido;
   - todo objeto diz onde estão suas referências (Cls.refs) e todo módulo lista seus campos estáticos de referência;
   - toda escrita de referência no heap passa por MRT_SETREF;
   - todo laço passa por MRT_PONTO; toda alocação também é um ponto de parada;
   - a pilha é varrida de forma conservadora: o gerador não precisa registrar variáveis locais. */
#ifndef MRT_H
#define MRT_H
#include <math.h>
#include <string.h>
#include "umr.h"
typedef struct Obj Obj;
typedef struct Cls Cls;
typedef struct { uint32_t sel; void *fn; } ItEnt; /* sel: CRC-32 de nome+descritor, igual em todos os módulos */
struct Obj { const Cls *cls; };
struct Cls {
    const char *name; Cls *super; Cls *const *ifaces; void *const *vt; const ItEnt *it; void (*clinit)(void);
    uint32_t size; uint16_t nif, nit; uint8_t st;
    uint16_t nrefs; const uint32_t *refs; /* deslocamento das referências declaradas nesta classe (as do pai ficam no pai) */
    Obj *espelho; Cls *prox;              /* objeto java.lang.Class e lista das classes que já têm um */
};
typedef struct { Obj h; int32_t len; union { int64_t j; double d; } data[1]; } Arr;
typedef union { int32_t I; int64_t J; float F; double D; Obj *A; } MVal;
typedef struct { const char *s; int32_t n; } MStr;
struct UmrModulo {
    uint32_t abi; const char *nome;
    const MStr *textos; Obj **textos_obj; uint32_t ntextos; /* literais: criados uma vez, como em Java */
    Obj **const *raizes; uint32_t nraizes;                  /* campos estáticos de referência */
};
#define MRT_BASE Obj
#define MLEN(a) (((Arr *)(a))->len)
#define MARR(a, T) ((T *)((Arr *)(a))->data)

extern Obj *mrt_exc; /* exceção pendente; o código gerado só usa o nome, que poderá virar campo da thread */

/* UMR_GC_INCREMENTAL liga os ganchos que um coletor incremental ou várias threads vão exigir */
#if UMR_GC_INCREMENTAL
extern volatile uint32_t mrt_gc_marcando, mrt_gc_pedido;
void mrt_gc_anota(Obj *antigo); void mrt_gc_ponto(void);
#define MRT_SETREF(l, v) do { Obj **l_ = &(l); if (mrt_gc_marcando) mrt_gc_anota(*l_); *l_ = (v); } while (0)
#define MRT_PONTO() do { if (mrt_gc_pedido) mrt_gc_ponto(); } while (0)
#else
#define MRT_SETREF(l, v) ((l) = (v))
#define MRT_PONTO() ((void)0)
#endif

extern Cls mrt_K_obj, mrt_K_arrA, mrt_K_arrZ, mrt_K_arrB, mrt_K_arrC, mrt_K_arrS, mrt_K_arrI, mrt_K_arrJ, mrt_K_arrF, mrt_K_arrD;
/* devolvem NULL com mrt_exc = OutOfMemoryError quando o teto é atingido */
Obj *mrt_new(Cls *);
Obj *mrt_newarr(Cls *, int32_t n, int elem /* 0 = referência */);
Obj *mrt_multi(int dims, const int32_t *n, char elem);
void mrt_init(Cls *);
int mrt_is(const Obj *, const Cls *);
void *mrt_itf(const Cls *, uint32_t sel);
#define mrt_find mrt_itf
Obj *mrt_str(const UmrModulo *, uint32_t id);
Obj *mrt_mkstr(const char *, int32_t n);
const char *mrt_cstr(Obj *);
Obj *mrt_class(Cls *);
Obj *mrt_concat(const char *recipe, int n, const char *types, const MVal *);
void mrt_mon(Obj *, int enter);
void mrt_npe(void); void mrt_cce(void); void mrt_div0(void); void mrt_aioobe(int32_t); void mrt_unsup(const char *);
Obj *mrt_boxI(int32_t), *mrt_boxJ(int64_t), *mrt_boxF(float), *mrt_boxD(double), *mrt_boxZ(int32_t), *mrt_boxB(int32_t), *mrt_boxC(int32_t), *mrt_boxS(int32_t);
int32_t mrt_unboxI(Obj *), mrt_unboxZ(Obj *), mrt_unboxB(Obj *), mrt_unboxC(Obj *), mrt_unboxS(Obj *);
int64_t mrt_unboxJ(Obj *); float mrt_unboxF(Obj *); double mrt_unboxD(Obj *);

static inline float mrt_f(uint32_t b) { float f; memcpy(&f, &b, 4); return f; }
static inline double mrt_d(uint64_t b) { double d; memcpy(&d, &b, 8); return d; }
/* a conversão de C é indefinida fora da faixa; a de Java satura e NaN vira 0 */
static inline int32_t mrt_D2I(double d) { return d != d ? 0 : d >= 2147483647. ? INT32_MAX : d <= -2147483648. ? INT32_MIN : (int32_t)d; }
static inline int64_t mrt_D2J(double d) { return d != d ? 0 : d >= 9223372036854775808. ? INT64_MAX : d <= -9223372036854775808. ? INT64_MIN : (int64_t)d; }
static inline int32_t mrt_F2I(float f) { return mrt_D2I(f); }
static inline int64_t mrt_F2J(float f) { return mrt_D2J(f); }
static inline int32_t mrt_divI(int32_t a, int32_t b) { return b == -1 ? (int32_t)(0u - (uint32_t)a) : a / b; }
static inline int32_t mrt_remI(int32_t a, int32_t b) { return b == -1 ? 0 : a % b; }
static inline int64_t mrt_divJ(int64_t a, int64_t b) { return b == -1 ? (int64_t)(0ull - (uint64_t)a) : a / b; }
static inline int64_t mrt_remJ(int64_t a, int64_t b) { return b == -1 ? 0 : a % b; }
#endif

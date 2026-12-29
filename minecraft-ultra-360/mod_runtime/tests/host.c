/* Funções do JDK que o teste usa. @...@ vira o protótipo gerado pelo jaot. */
#include "mrt.h"
#include <stdio.h>
#include <stdlib.h>
const char *mrt_cstr(Obj *); Obj *mrt_mkstr(const char *, int32_t); uint32_t mrt_used(void); void mrt_reset(uint32_t);
@java/lang/Object.<init>()V@ { (void)p0; }
@java/lang/Math.sqrt(D)D@ { return sqrt(p0); }
@java/lang/Math.floor(D)D@ { return floor(p0); }
@java/lang/Math.max(II)I@ { return p0 > p1 ? p0 : p1; }
@java/lang/Double.doubleToRawLongBits(D)J@ { int64_t r; memcpy(&r, &p0, 8); return r; }
@java/lang/Float.floatToRawIntBits(F)I@ { int32_t r; memcpy(&r, &p0, 4); return r; }
@java/lang/String.hashCode()I@ { uint32_t h = 0; for (const char *s = mrt_cstr(p0); *s; s++) h = h * 31 + (uint8_t)*s; return (int32_t)h; }
/* versão Java 8: concatenação por StringBuilder */
typedef struct { Obj h; Obj *s; } SB;
@K java/lang/StringBuilder@ = {.name = "java/lang/StringBuilder", .super = &mrt_K_obj, .size = sizeof(SB), .st = 1};
static Obj *cat(Obj *b, char t, MVal v) { SB *x = (SB *)b; char ty[3] = {'L', t, 0}; x->s = mrt_concat("\1\1", 2, ty, (MVal[]){{.A = x->s}, v}); return b; }
@java/lang/StringBuilder.<init>()V@ { ((SB *)p0)->s = mrt_mkstr("", 0); }
@java/lang/StringBuilder.append(Ljava/lang/String;)Ljava/lang/StringBuilder;@ { return cat(p0, 'L', (MVal){.A = p1}); }
@java/lang/StringBuilder.append(I)Ljava/lang/StringBuilder;@ { return cat(p0, 'I', (MVal){.I = p1}); }
@java/lang/StringBuilder.append(J)Ljava/lang/StringBuilder;@ { return cat(p0, 'J', (MVal){.J = p1}); }
@java/lang/StringBuilder.append(C)Ljava/lang/StringBuilder;@ { return cat(p0, 'C', (MVal){.I = p1}); }
@java/lang/StringBuilder.toString()Ljava/lang/String;@ { return ((SB *)p0)->s; }

@Prova.rodar(I)I@; extern Cls @ref Prova@;
int main(int c, char **v) {
    int n = c > 1 ? atoi(v[1]) : 1;
    mrt_init(&@ref Prova@);
    uint32_t base = mrt_used(), pico = 0;
    for (int i = 0; i < n; i++) {
        printf("%d\n", (int)@call Prova.rodar(I)I@(i * 7919 - 3000));
        if (mrt_exc) { printf("excecao %s\n", mrt_exc->cls->name); return 1; }
        if (mrt_used() > pico) pico = mrt_used();
        mrt_reset(base);
    }
    fprintf(stderr, "pico de memoria %u bytes\n", pico);
    return 0;
}

#ifndef UMR_INTERNO_H
#define UMR_INTERNO_H
#include "mrt.h"
#define MAXMOD 64
extern UmrPlataforma umr_p;
extern const UmrModulo *umr_mod[MAXMOD];
extern uint32_t umr_nmod;
extern Cls *umr_espelhos;
extern Obj umr_oom;
int umr_heap_inicia(uint32_t bytes);
Obj *umr_aloca(const Cls *, uint32_t bytes);
#endif

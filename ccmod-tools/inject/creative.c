/* Aba criativa: blocos do mod vao para Decoracao; itens e ovos para Diversos, junto dos ovos nativos. */
#include "cc.h"
//@ bl 82c2166c h_creative
GAME(0x82eba010, void, Creative_staticCtor, (void));
GAME(0x8337b060, void *, ItemInstance_ctor, (void *t, i32 id, i32 n, i32 aux));
GAME(0x82bc95c8, void, sp_reset, (void *sp, void *p));
GAME(0x82c63d70, void, sp_push, (void *vec, void *sp));
GAME(0x82ba2a48, void, Decref, (void *rc));
GAME(0x82ed0600, void, Tab_recount, (void *t));
#define GROUP(n) ((void *)(0x83cdc0f8 + 16 * (n)))
static void add(i32 g, i32 id, i32 aux) { u32 sp[2] = {0, 0}; void *p = op_new(44); if (!p) return; sp_reset(sp, ItemInstance_ctor(p, id, 1, aux)); sp_push(GROUP(g), sp); if (sp[1]) Decref((void *)sp[1]); }
void h_creative(void) {
    i32 i; u32 *spec; u8 *items = (u8 *)V(0x83beadc8); Creative_staticCtor(); if (!g_nMods) return;
    Vec *b = P(Vec, 0x83c1e090), *t = P(Vec, 0x83c1e0a0); u8 *p;
    for (p = b->first; p < b->last; p += 312) if (AT(void *, p, 300)) add(1, AT(i32, p, 296), 0);
    for (p = t->first; p < t->last; p += 172) { i32 id = AT(i32, p, 164); if (id > 0 && ((u32 *)items)[id]) add(12, id, 0); }
    for (i = 0; i < NSLOT; i++) if (P(u8, SLOTS + SLOTSZ * i)[1]) add(12, 383, 2500 + i);
    for (spec = (u32 *)V(0x83cd6594), i = 0; spec && i < 8; i++) if (spec[i]) Tab_recount((void *)spec[i]);
}

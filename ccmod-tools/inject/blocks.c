/* Blocos: CreateTiles nativo registra tudo; os que tem modelo ganham vtable propria (forma por estado, colocacao e desenho em lote). */
#include "cc.h"
GAME(0x8350ca78, void, CreateTiles, (void));
GAME(0x83325510, void, Tile_setShape, (void *t, float a, float b, float c, float d, float e, float f));
GAME(0x83325d58, void *, Tile_getAABB, (void *t, void *lv, i32 x, i32 y, i32 z));
GAME(0x83325c98, void *, Tile_getTileAABB, (void *t, void *lv, i32 x, i32 y, i32 z));
GAME(0x82ba2a48, void, Decref, (void *rc));
GAME(0x83313138, i32, Mth_floor, (double d));
GAME(0x833192a0, i32, Level_setData, (void *lv, i32 x, i32 y, i32 z, i32 d, i32 f, i32 g));
//@ bl 83337f24 h_CreateTiles
//@ fn t_updateShape
//@ fn t_defaultShape
//@ fn t_getAABB
//@ fn t_tileAABB
//@ fn t_javaModel
//@ fn t_placed
//@ fn t_placedBy
#define VT 119
static u32 g_vtfull[VT + 1], g_seatfull[VT + 1]; /* a palavra antes da vtable e a RTTI, usada por dynamic_cast */
#define g_vt (g_vtfull + 1)
static CBlock *g_byTile[256]; static i32 g_modelOf[256]; /* id 2600..2855 */
#define ID(t) AT(i32, t, 32)
CBlock *block_of(i32 id, i32 *model) { u32 k = id - 2600; if (k > 255 || !g_byTile[k]) return NULL; if (model) *model = g_modelOf[k]; return g_byTile[k]; }
static i32 data_at(void *lv, i32 x, i32 y, i32 z) { return lv ? vcall4(lv, 24, x, y, z) & 3 : 0; }
static void shape(void *t, i32 d) { CBlock *b = block_of(ID(t), NULL); if (b) { float *s = b->shape[d & 3]; Tile_setShape(t, s[0], s[1], s[2], s[3], s[4], s[5]); } }
void t_defaultShape(void *t) { shape(t, 0); }
void t_updateShape(void *t, void *lv, i32 x, i32 y, i32 z, i32 force, u32 *sp) { shape(t, force >= 0 ? force : data_at(lv, x, y, z)); if (sp && sp[1]) Decref((void *)sp[1]); }
void *t_getAABB(void *t, void *lv, i32 x, i32 y, i32 z) { shape(t, data_at(lv, x, y, z)); return Tile_getAABB(t, lv, x, y, z); }
void *t_tileAABB(void *t, void *lv, i32 x, i32 y, i32 z) { shape(t, data_at(lv, x, y, z)); return Tile_getTileAABB(t, lv, x, y, z); }
/* o jogo informa a face primeiro e o jogador depois: a face viaja no bit 3 do dado ate setPlacedBy */
i32 t_placed(void *t, void *lv, i32 x, i32 y, i32 z, i32 face) { return 8 | (face >= 0 && face < 6 ? face : 1); }
void t_placedBy(void *t, void *lv, i32 x, i32 y, i32 z, u32 *by, u32 *item) {
    CBlock *b = block_of(ID(t), NULL); i32 d = vcall4(lv, 24, x, y, z), yaw = 0;
    if (b && d & 8) { if (by[0]) yaw = Mth_floor(AT(float, by[0], 136) * 4.0f / 360.0f + 0.5f) & 3; Level_setData(lv, x, y, z, b->place[(d & 7) * 4 + yaw] & 3, 2, 0); }
    if (by[1]) Decref((void *)by[1]); if (item[1]) Decref((void *)item[1]);
}

/* ---- pecas colocadas no mundo: cada chunk reconstruido se anuncia por getJavaModel ---- */
Prop g_prop[MAXPROP]; static volatile u32 g_lock;
static void lock(void) { u32 v; do __asm__ volatile("1: lwarx %0,0,%1\n cmpwi %0,0\n bne- 1b\n stwcx. %2,0,%1\n bne- 1b\n isync" : "=&r"(v) : "r"(&g_lock), "r"(1) : "cr0", "memory"); while (0); }
static void unlock(void) { sync_w(); g_lock = 0; }
i32 g_nProp;
void *t_javaModel(void *t, void *lv, i32 x, i32 y, i32 z, i32 data) {
    if (!lv) return NULL;
    u32 h = ((u32)x * 73856093u ^ (u32)y * 19349663u ^ (u32)z * 83492791u) & (MAXPROP - 1), i; Prop *freep = NULL;
    lock();
    for (i = 0; i < 24; i++) { Prop *p = g_prop + ((h + i) & (MAXPROP - 1)); if (!p->id) { if (!freep) freep = p; continue; } if (p->x == x && p->y == y && p->z == z) { p->id = ID(t); p->data = data & 3; p->miss = 0; goto out; } }
    if (freep) { freep->x = x; freep->y = y; freep->z = z; freep->data = data & 3; freep->miss = 0; freep->id = ID(t); u32 k = freep - g_prop + 1; if (k > g_nProp) g_nProp = k; }
out: unlock(); return NULL; /* nulo: o tesselador do chunk nao gera nada */
}

void h_CreateTiles(void) {
    i32 m, i, any = 0; Vec *v = P(Vec, 0x83c1e090); u8 *d = v->first; CreateTiles();
    for (m = 0; m < g_nMods; m++) for (i = 0; i < g_mod[m].c->nBlocks && d < v->last; i++, d += 312) {
        CBlock *b = g_mod[m].c->blocks + i; u8 *t = AT(u8 *, d, 300); i32 id = AT(i32, d, 296); if (!t || (u32)(id - 2600) > 255) continue;
        AT(float, t, 40) = b->resist; if (b->model < 0) continue;
        g_byTile[id - 2600] = b; g_modelOf[id - 2600] = g_mod[m].baseModel + b->model;
        if (!any++) { memcpy(g_vtfull, *(u32 **)t - 1, sizeof g_vtfull);
            g_vt[28 / 4] = 0x83465f88; g_vt[36 / 4] = 0x83465f78; g_vt[120 / 4] = 0x83465f80; /* isCubeShaped, getRenderShape = 41, isSolidRender (do rebolo nativo) */
            g_vt[44 / 4] = (u32)t_javaModel_g; g_vt[108 / 4] = (u32)t_tileAABB_g; g_vt[116 / 4] = (u32)t_getAABB_g; g_vt[256 / 4] = (u32)t_placed_g; g_vt[272 / 4] = (u32)t_updateShape_g; g_vt[332 / 4] = (u32)t_defaultShape_g; g_vt[356 / 4] = (u32)t_placedBy_g; }
        if (b->opaque & 2) { /* cadeira: sentar e a acao da almofada nativa, que so usa a posicao */
            if (!g_seatfull[1]) { memcpy(g_seatfull, g_vtfull, sizeof g_vtfull); g_seatfull[1 + 240 / 4] = 0x83374028; g_seatfull[1 + 244 / 4] = 0x83378020; }
            *(u32 **)t = g_seatfull + 1; shape(t, 0); continue;
        }
        *(u32 **)t = g_vt; shape(t, 0);
    }
}

/* Entidades: preenche ModInfo para o RegisterAll nativo, amplia as vagas de 48 para 56 e liga modelo, som, IA e ovos. */
#include "cc.h"
//@ slots 85ba4218
/* limites 48 -> 56 e tipos 501 -> 509 */
//@ w 8379a960 2f0a0038
//@ w 8379a9a4 2b0b01fd
//@ w 8379b64c 2f090038
//@ w 8379b950 2b0b01fd
//@ w 837a0dc0 2f040038
//@ w 837a443c 2f030038
//@ w 837a80dc 39600038
//@ w 837a80fc 39600038
//@ w 837a8224 2f0b0038
//@ w 837a84fc 38a00038
//@ w 837a8a14 2f190038
/* RegisterAll: vetor de 48 bytes na pilha passa a 56, quadro +16 */
//@ w 837a7f38 9421fcb0
//@ w 837a8ae8 38210350
/* construtor e destrutor dinamicos da tabela */
//@ w 83b319b8 3940000e
//@ w 83b40438 3b800037
//@ w 83b40444 3beb36ec
/* tabela de fabricas passa para g_create */
//@ hi 837a84b0 g_create
//@ lo 837a84c0 g_create
//@ b 837a9b38 ModCount
//@ b 837a9b68 ModAt
//@ bl 833de184 h_RegisterAll
//@ b 8392c168 EggColours
//@ b 837fed58 EntitySound
//@ w 837a2858 38600000
//@ w 837a285c 4e800020
GAME(0x837a7f28, void, RegisterAll, (void));
GAME(0x8379cd88, void *, CtorMonster, (void *m, void *lv, i32 slot));
GAME(0x8379dc30, void *, CtorPathfinder, (void *m, void *lv, i32 slot));
GAME(0x82ba2a48, void, Decref, (void *rc));
GAME(0x833167c8, u32, Level_isDay, (void *lv));
typedef struct { Str key, cls, cat; void *ref; float w, h; u8 fire, attrs, rend, place, pad[4]; double hp, speed, dmg, range, armor; } EntityInfo;
typedef struct { Str file, id, name, ver, cls; u8 failed, pad[3]; Str reason, stage, detail; Vec entries, blocks, items, entities, notes; u32 subs; } ModInfo;
_Static_assert(sizeof(EntityInfo) == 144, "EntityInfo"); _Static_assert(sizeof(ModInfo) == 312, "ModInfo"); _Static_assert(__builtin_offsetof(ModInfo, entities) == 276, "ModInfo.entities");
static ModInfo *g_info; static u32 g_rng = 0x2545f491;
static float rnd(void) { g_rng ^= g_rng << 13; g_rng ^= g_rng >> 17; g_rng ^= g_rng << 5; return (g_rng >> 8) * 5.9604645e-8f; }

#define MK(n) void *mk##n##_x(void *lv) { u8 *s = P(u8, SLOTS + SLOTSZ * n); void *m; if (!s[0] || !(m = op_new(1016))) return NULL; return s[244] ? CtorMonster(m, lv, n) : CtorPathfinder(m, lv, n); }
MK(48) MK(49) MK(50) MK(51) MK(52) MK(53) MK(54) MK(55)
//@ fn mk48_x mk49_x mk50_x mk51_x mk52_x mk53_x mk54_x mk55_x
u32 g_create[NSLOT];

CEnt *ent_of(i32 h, i32 *gid) { i32 m = h >> 12, i = h & 4095; if (h < 0 || m >= g_nMods || i >= g_mod[m].c->nEnts) return NULL; CEnt *e = g_mod[m].c->ents + i; if (gid) *gid = g_mod[m].baseModel + e->model; return e; }
/* tipo da entidade: funcao virtual 0; 453.. sao as vagas de mods */
static CEnt *ent_by(void *mob, i32 *mod) { u32 s = (vcall4(mob, 0, 0, 0, 0) & 511) - 453; if (s >= NSLOT || !P(u8, SLOTS + SLOTSZ * s)[0]) return NULL; i32 h = AT(i32, SLOTS + SLOTSZ * s, 4); if (mod) *mod = h >> 12; return ent_of(h, NULL); }

void ents_init(void) {
    i32 m, i; u32 z = g_nMods * sizeof(ModInfo); g_info = op_new(z); memset(g_info, 0, z);
    memcpy(g_create, (void *)0x821c2ae0, 48 * 4); static const char *const x[8] = {mk48_x_g, mk49_x_g, mk50_x_g, mk51_x_g, mk52_x_g, mk53_x_g, mk54_x_g, mk55_x_g}; for (i = 0; i < 8; i++) g_create[48 + i] = (u32)x[i];
    for (m = 0; m < g_nMods; m++) {
        ModInfo *q = g_info + m; Ccm *c = g_mod[m].c; Str *s = (Str *)q; for (i = 0; i < 5; i++) str_set(s + i, i == 0 || i == 1 ? g_mod[m].file : i == 2 ? c->name : i == 3 ? c->ver : ""); str_set(&q->reason, ""); str_set(&q->stage, ""); str_set(&q->detail, ""); vec_alloc(&q->entities, c->nEnts, sizeof(EntityInfo));
        for (i = 0; i < c->nEnts; i++) { CEnt *e = c->ents + i; EntityInfo *n = (EntityInfo *)q->entities.first + i; str_set(&n->key, e->key); str_set(&n->cls, e->cls); str_set(&n->cat, e->flags & 2 ? "MONSTER" : "CREATURE"); n->w = e->w; n->h = e->h; n->fire = e->flags & 1; n->attrs = 1; n->hp = e->hp; n->speed = e->speed; n->dmg = e->dmg; n->range = e->range; n->armor = e->armor; }
    }
}
i32 ModCount(void) { return g_nMods; }
void *ModAt(i32 i) { return i >= 0 && i < g_nMods ? g_info + i : NULL; }
void h_RegisterAll(void) { i32 i; RegisterAll(); for (i = 0; i < NSLOT; i++) { u8 *s = P(u8, SLOTS + SLOTSZ * i); CEnt *e = s[0] ? ent_of(AT(i32, s, 4), NULL) : NULL; if (e) wstr_set((WStr *)(s + 64), e->name); } }
i32 EggColours(i32 aux, u32 *a, u32 *b) { u32 s = aux - 2500; if (s >= NSLOT || !P(u8, SLOTS + SLOTSZ * s)[0]) return 0; CEnt *e = ent_of(AT(i32, SLOTS + SLOTSZ * s, 4), NULL); if (!e) return 0; *a = e->egg1; *b = e->egg2; return 1; }

/* ---- de dia os animatronicos ficam parados: LivingEntity::isImmobile, slot 688 das duas vtables de CCJavaMobT ---- */
//@ ptr 821c3114 h_immobile
//@ ptr 821c355c h_immobile
GAME(0x83521908, u32, isImmobile, (void *m));
u32 h_immobile(void *m) { CEnt *e; if (isImmobile(m) & 255) return 1; return g_nMods && (e = ent_by(m, NULL)) && e->flags & 16 && Level_isDay(AT(void *, m, 56)) & 255; }

/* ---- IA: o mod so deixa atacar em certas horas ---- */
//@ bl 837003f0 h_targets
GAME(0x83845880, void, GoalSelector_tick, (void *g));
GAME(0x836ff2d0, void, Mob_persist, (void *m));
GAME(0x83700ce0, void, Mob_setTarget, (void *m, void *sp));
void h_targets(void *sel, i32 a, i32 b, i32 c, i32 d, i32 e, i32 f, unsigned long long *regs) {
    void *mob = (void *)(u32)regs[31 - 14]; CEnt *k = g_nMods ? ent_by(mob, NULL) : NULL;
    if (k) { Mob_persist(mob); if (!(k->flags & (Level_isDay(AT(void *, mob, 56)) & 255 ? 4 : 8))) { u32 none[2] = {0, 0}; if (AT(u32, mob, 836)) Mob_setTarget(mob, none); return; } }
    GoalSelector_tick(sel);
}

/* ---- sons ---- */
typedef struct { Str key, cat; Vec files; } Event;
_Static_assert(sizeof(Event) == 72, "Event");
typedef struct { Str name; float vol, pitch; i32 weight, stream; Str cache; i32 rate, ch; float sec; Str why; } EvFile; _Static_assert(sizeof(EvFile) == 112, "File");
static i32 g_sndBase[MAXMODS];
void sounds_init(void) {
    i32 m, i, j, n = 0; Vec *v = P(Vec, 0x83c5cac4); for (m = 0; m < g_nMods; m++) { g_sndBase[m] = n; n += g_mod[m].c->nSounds; } if (n > 256) n = 256; vec_alloc(v, n, sizeof(Event)); Event *e = (Event *)v->first, *end = e + n;
    for (m = 0; m < g_nMods; m++) for (i = 0; i < g_mod[m].c->nSounds && e < end; i++, e++) {
        CSound *s = g_mod[m].c->sounds + i; str_set(&e->key, s->id); str_set(&e->cat, s->cat ? s->cat : ""); vec_alloc(&e->files, s->nFiles, sizeof(EvFile));
        for (j = 0; j < s->nFiles; j++) { EvFile *f = (EvFile *)e->files.first + j; SFile *q = s->files + j; str_set(&f->name, q->path); str_set(&f->cache, q->path); str_set(&f->why, ""); f->vol = q->vol; f->pitch = q->pitch; f->weight = q->weight > 0 ? q->weight : 1; f->rate = 32000; f->ch = 1; }
    }
}
i32 EntitySound(u8 *jm, i32 kind) { /* 0 ambiente, 1 ferido, 2 morte */
    i32 m, i, s = -1; CEnt *e = jm && g_nMods ? ent_by(jm - 944, &m) : NULL; if (!e) return -1;
    if (kind == 1 || kind == 2) s = e->s[kind - 1].snd; else if (kind == 0) { float r = rnd(); for (i = 0; i < e->nAmb; i++) { r -= e->amb[i].prob; if (r < 0) { s = e->amb[i].snd; break; } } }
    return s < 0 || g_sndBase[m] + s > 255 ? -1 : 1463 + g_sndBase[m] + s;
}

/* ---- CCJavaMobRenderer ---- */
//@ bl 82df8c6c h_bindTex
//@ w 82df8cf8 7c9f2378
//@ call 82df8cfc h_scale
//@ w 82df8d00 48000030
//@ bl 82df9360 h_pose
//@ w 82df936c 60000000
GAME(0x83308da8, void, R_Mult, (void *r, float *m));
void h_bindTex(u8 *r) { i32 gid; CEnt *e = ent_of(AT(i32, r, 28), &gid); if (!e) { AT(i32, r, 456) = -1; return; } AT(float, r, 16) = e->shadow; AT(i32, r, 456) = model_ready(gid) ? (i32)model_tex(gid) : -1; }
void h_scale(u8 *r) { CEnt *e = ent_of(AT(i32, r, 28), NULL); float g[16]; i32 i; if (!e) return; for (i = 0; i < 4; i++) { g[i * 4] = e->pre[i]; g[i * 4 + 1] = e->pre[4 + i]; g[i * 4 + 2] = e->pre[8 + i]; g[i * 4 + 3] = i == 3; } R_Mult((void *)0x83bcc758, g); }
void h_pose(u8 *r, u32 *sp, float *in) {
    i32 gid; CEnt *e = ent_of(AT(i32, r, 28), &gid);
    if (e && model_ready(gid)) { float p[5] = {in[0], in[1], in[2], in[3], in[4]}; model_draw(gid, NULL, p, e->walk); }
    if (sp[1]) Decref((void *)sp[1]);
}

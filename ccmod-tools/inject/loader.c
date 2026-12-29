/* Carregador: acha game:\mods\*.ccm, le ativados.txt e preenche as tabelas do CCModLoader que ficaram vazias neste build. */
#include "cc.h"
//@ b 83505368 LoadAll
Mod g_mod[MAXMODS]; i32 g_nMods; Found g_found[MAXFOUND]; i32 g_nFound;
i32 open_read(const char *path); void ents_init(void); void sounds_init(void);

typedef struct { Str key, ns, name; WStr label; Str side, top, bottom; i32 cSide, cTop, cBottom; u32 material; float hard, light; u8 transparent, leaves, pad[2]; Str shape, drop; i32 dmin, dmax; u8 nodrop, pad2[3]; i32 mod, tileId; void *tile, *item; i32 java; } BlockDef;
typedef struct { Str key, ns, name; WStr label; Str tex; i32 cell, stack, food; float sat; u8 handheld, pad[3]; i32 mod, id, java; } ItemDef;
typedef struct { u8 terrain, pad[3]; i32 row, col; Vec png; WStr icon; } Cell;
_Static_assert(sizeof(BlockDef) == 312, "BlockDef"); _Static_assert(sizeof(ItemDef) == 172, "ItemDef"); _Static_assert(sizeof(Cell) == 56, "Cell"); _Static_assert(sizeof(CBlock) == 184, "CBlock"); _Static_assert(sizeof(CEnt) == 164, "CEnt"); _Static_assert(sizeof(Bone) == 160, "Bone"); _Static_assert(sizeof(CModel) == 44, "CModel"); _Static_assert(sizeof(Quad) == 44, "Quad");
#define S_LOADED P(u8, 0x83c1e071)
#define S_FRAMEFN P(u32, 0x83c1e074)
#define S_MODS P(Vec, 0x83c1e080)
#define S_BLOCKS P(Vec, 0x83c1e090)
#define S_ITEMS P(Vec, 0x83c1e0a0)
#define S_CELLS P(Vec, 0x83c1e0b0)
#define S_IDBLOCKS P(void, 0x83c1e0e0)
#define S_IDITEMS P(void, 0x83c1e0f0)
#define ROW_TERRAIN 223
#define ROW_ITEMS 237

static void rel(void *field, u32 base) { u32 *p = field; if (*p) *p += base; }
static int fixup(Ccm *c, u32 size) {
    u32 b = (u32)c; i32 i, j;
    if (size < 64 || c->magic != 0x43434d31 || c->version != 1 || c->resident != size) return 0;
    rel(&c->name, b); rel(&c->ver, b); rel(&c->blocks, b); rel(&c->items, b); rel(&c->ents, b); rel(&c->sounds, b); rel(&c->models, b);
    for (i = 0; i < c->nBlocks; i++) { CBlock *k = c->blocks + i; rel(&k->key, b); rel(&k->label, b); rel(&k->png, b); rel(&k->mat, b); rel(&k->snd, b); rel(&k->drop, b); }
    for (i = 0; i < c->nItems; i++) { CItem *k = c->items + i; rel(&k->key, b); rel(&k->label, b); rel(&k->png, b); }
    for (i = 0; i < c->nEnts; i++) { CEnt *k = c->ents + i; rel(&k->key, b); rel(&k->name, b); rel(&k->cls, b); rel(&k->amb, b); }
    for (i = 0; i < c->nSounds; i++) { CSound *k = c->sounds + i; rel(&k->id, b); rel(&k->cat, b); rel(&k->files, b); for (j = 0; j < k->nFiles; j++) rel(&k->files[j].path, b); }
    for (i = 0; i < c->nModels; i++) {
        CModel *m = c->models + i; rel(&m->clusters, b); rel(&m->bones, b); rel(&m->clips, b); rel(&m->roots, b);
        for (j = 0; j < m->nBones; j++) { rel(&m->bones[j].terms, b); rel(&m->bones[j].clips, b); } for (j = 0; j < m->nClips; j++) rel(&m->clips[j].speed, b);
    }
    return 1;
}
static int listed(const char *txt, const char *name) { /* uma entrada por linha; '#' comenta */
    u32 n = cc_strlen(name);
    while (txt && *txt) {
        u32 i = 0; while (i < n && txt[i] == name[i]) i++;
        if (i == n && (txt[i] == 0 || txt[i] == '\r' || txt[i] == '\n' || txt[i] == ' ')) return 1;
        while (*txt && *txt != '\n') txt++; if (*txt) txt++;
    }
    return 0;
}
static void scan(void) { /* mods novos aparecem desligados: so liga quem estiver em ativados.txt */
    u32 fd[96]; char *name = (char *)fd + 44, *txt = read_all("game:\\mods\\ativados.txt", NULL); i32 h = FindFirstFileA("game:\\mods\\*.ccm", fd); i32 i, j;
    if (h != -1) do {
        u32 n = cc_strlen(name); if (n < 5 || n > 43 || g_nFound >= MAXFOUND) continue;
        Found *f = g_found + g_nFound++; memcpy(f->file, name, n - 4); f->file[n - 4] = 0; f->on = f->was = listed(txt, f->file);
    } while (FindNextFileA(h, fd));
    if (h != -1) CloseHandle(h); if (txt) op_delete(txt);
    for (i = 1; i < g_nFound; i++) for (j = i; j > 0 && cc_strcmp(g_found[j - 1].file, g_found[j].file) > 0; j--) { Found t = g_found[j]; g_found[j] = g_found[j - 1]; g_found[j - 1] = t; }
}
static Ccm *open_mod(const char *file, i32 *out) {
    char p[80] = "game:\\mods\\"; u32 hd[16]; Ccm *c; cc_strcat(p, file, 80); cc_strcat(p, ".ccm", 80);
    i32 h = open_read(p); if (h == -1) return NULL;
    if (read_at(h, 0, hd, 64) && hd[0] == 0x43434d31 && hd[2] < 0x400000 && (c = op_new(hd[2]))) { if (read_at(h, 0, c, hd[2]) && fixup(c, hd[2])) { *out = h; return c; } op_delete(c); }
    CloseHandle(h); return NULL;
}
static i32 cell(i32 *n, i32 *used, int terrain, u8 *png, u32 len, const char *icon) {
    Cell *c = (Cell *)S_CELLS->first + *n; i32 k = used[terrain]++; c->terrain = terrain; c->row = (terrain ? ROW_TERRAIN : ROW_ITEMS) + k / 16; c->col = k % 16;
    vec_alloc(&c->png, len, 1); if (len) memcpy(c->png.first, png, len); char t[80] = "ccmod_"; cc_strcat(t, icon, 80); wstr_set(&c->icon, t); return (*n)++;
}
static const char *tail(const char *key) { const char *r = key; while (*key) if (*key++ == ':') r = key; return r; }
static void ns(Str *d, const char *key) { char t[48]; u32 i = 0; while (key[i] && key[i] != ':' && i < 47) t[i] = key[i], i++; t[i] = 0; str_set(d, t); }
int MaterialKind(const char *m) { static const char T[8][8] = {"stone", "wood", "dirt", "sand", "metal", "glass", "leaves", "cloth"}; i32 i; for (i = 1; i < 8; i++) if (!cc_strcmp(T[i], m)) return i; return m[0] == 'c' ? 7 : 0; } /* bolo etc.: tecido */

void LoadAll(void) {
    i32 i, m, nb = 0, ni = 0, nc = 0, used[2] = {0, 0};
    *S_FRAMEFN = 0; scan();
    for (i = 0; i < g_nFound; i++) {
        i32 h; if (g_nMods == MAXMODS) g_found[i].on = 0; Ccm *c = g_found[i].on && tables_init() ? open_mod(g_found[i].file, &h) : NULL;
        if (!c) { g_found[i].on = g_found[i].was = 0; continue; }
        Mod *d = g_mod + g_nMods++; cc_strcpy(d->file, g_found[i].file, 40); d->c = c; d->h = h; d->baseModel = g_nMods > 1 ? d[-1].baseModel + d[-1].c->nModels : 0; nb += c->nBlocks; ni += c->nItems;
    }
    if (!g_nMods) return;
    if (nb > 150) nb = 150; if (ni > 300) ni = 300;
    vec_alloc(S_MODS, g_nMods, 4); vec_alloc(S_BLOCKS, nb, sizeof(BlockDef)); vec_alloc(S_ITEMS, ni, sizeof(ItemDef)); vec_alloc(S_CELLS, nb + ni, sizeof(Cell));
    BlockDef *b = (BlockDef *)S_BLOCKS->first, *be = b + nb; ItemDef *t = (ItemDef *)S_ITEMS->first, *te = t + ni;
    for (m = 0; m < g_nMods; m++) {
        Ccm *c = g_mod[m].c; u8 *def = op_new(284); memset(def, 0, 284); ((u8 **)S_MODS->first)[m] = def;
        str_set((Str *)def, g_mod[m].file); str_set((Str *)(def + 28), g_mod[m].file); wstr_set((WStr *)(def + 56), c->name); str_set((Str *)(def + 84), c->ver); str_set((Str *)(def + 112), "ccm"); def[140] = 1; AT(u32, def, 164) = 15; AT(i32, def, 280) = c->nBlocks + c->nItems + c->nEnts;
        for (i = 0; i < c->nBlocks && b < be; i++, b++) {
            CBlock *s = c->blocks + i; const char *n = tail(s->key); memset(b, 0, sizeof *b); str_set(&b->key, s->key); ns(&b->ns, s->key); str_set(&b->name, n); wstr_set(&b->label, s->label); str_set(&b->side, n); str_set(&b->top, n); str_set(&b->bottom, n);
            b->cSide = b->cTop = b->cBottom = cell(&nc, used, 1, s->png, s->npng, n); b->hard = s->hard; b->light = s->light; b->transparent = !(s->opaque & 1); str_set(&b->shape, ""); str_set(&b->drop, s->drop ? s->drop : ""); b->dmin = s->dmin; b->dmax = s->dmax; b->nodrop = !s->drop; b->mod = m; b->tileId = -1; b->java = -1; b->material = MaterialKind(s->mat);
            *map_si(S_IDBLOCKS, &b->key) = s->id;
        }
        for (i = 0; i < c->nItems && t < te; i++, t++) {
            CItem *s = c->items + i; const char *n = tail(s->key); memset(t, 0, sizeof *t); str_set(&t->key, s->key); ns(&t->ns, s->key); str_set(&t->name, n); wstr_set(&t->label, s->label); str_set(&t->tex, n); t->cell = cell(&nc, used, 0, s->png, s->npng, n); t->stack = s->stack; t->mod = m; t->id = -1; t->java = -1;
            *map_si(S_IDITEMS, &t->key) = s->id;
        }
    }
    *S_LOADED = 1; ents_init(); sounds_init();
}

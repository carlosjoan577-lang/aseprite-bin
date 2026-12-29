/* Desenho: modelos carregados sob demanda por uma thread de disco, um envio a GPU por quadro, despejo pelo uso mais antigo. */
#include "cc.h"
#define R ((void *)0x83bcc758) /* C4JRender RenderManager */
GAME(0x83308d38, void, R_Translate, (void *r, float x, float y, float z));
GAME(0x83308d88, void, R_Pop, (void *r));
GAME(0x83308d98, void, R_Push, (void *r));
GAME(0x83308da8, void, R_Mult, (void *r, float *m));
GAME(0x83308e98, void, R_CBuffStart, (void *r, i32 id, i32 full));
GAME(0x83308ea8, void, R_CBuffClear, (void *r, i32 id));
GAME(0x83308ec8, void, R_CBuffEnd, (void *r));
GAME(0x83308ed8, void, R_CBuffCall, (void *r, i32 id, i32 full));
GAME(0x83308f08, i32, R_TexCreate, (void *r));
GAME(0x83308f18, void, R_TexLevels, (void *r, i32 n));
GAME(0x83308f38, void, R_TexFree, (void *r, i32 id));
GAME(0x83308f48, void, R_TexBind, (void *r, i32 id));
GAME(0x83308f68, void, R_TexData, (void *r, i32 w, i32 h, void *d, i32 lv, i32 fmt));
GAME(0x83308f88, void, R_TexParam, (void *r, i32 p, i32 v));
GAME(0x83308fb8, void, R_Colour, (void *r, float a, float b, float c, float d));
GAME(0x83309028, void, R_FaceCull, (void *r, i32 on));
GAME(0x83309108, void, R_LightUV, (void *r, float u, float v));
GAME(0x82c16140, i32, genLists, (i32 n));
GAME(0x82d169c8, void, T_begin, (void *t));
GAME(0x82d16890, void, T_end, (void *t));
GAME(0x82d17770, void, T_normal, (void *t, float x, float y, float z));
GAME(0x82d16bd8, void, T_vertexUV, (void *t, float x, float y, float z, float u, float v));
GAME(0x82f9f238, i32, CreateThread, (void *sa, u32 stack, const void *fn, void *arg, u32 flags, u32 *id));
//@ fn disk_thread

typedef struct { volatile u32 state; u8 *raw; u32 off, len; i32 tex; i32 *lists; u32 used, bytes; } Slot; /* 0 nada, 1 pedido, 2 em RAM, 3 na GPU, 4 falhou */
#define MAXMODEL 512
#define SOFT (14 << 20)
#define HARD (28 << 20)
static Slot *g_s; static volatile u32 g_queued[MAXMODEL]; static volatile u32 g_qw, g_qr, g_busy; static u32 g_frame = 1, g_bytes, g_upload;

static CModel *model_of(i32 gid, Mod **mo) { i32 m; for (m = g_nMods - 1; m >= 0; m--) if (gid >= g_mod[m].baseModel) { i32 k = gid - g_mod[m].baseModel; if (k >= g_mod[m].c->nModels) return NULL; if (mo) *mo = g_mod + m; return g_mod[m].c->models + k; } return NULL; }
i32 disk_thread(void *a) {
    while (g_qr != g_qw) { u32 g = g_queued[g_qr % MAXMODEL]; Mod *mo; Slot *s = g_s + g; model_of(g, &mo); u32 ok = read_at(mo->h, mo->c->resident + s->off, s->raw, s->len); sync_w(); s->state = ok ? 2 : 4; g_qr++; }
    sync_w(); g_busy = 0; return 0;
}
static void evict(u32 need, u32 limit, u32 min) {
    while (g_bytes + need > limit) {
        i32 i, best = -1; u32 age = min; for (i = 0; i < MAXMODEL; i++) if (g_s[i].state == 3 && g_frame - g_s[i].used > age) { age = g_frame - g_s[i].used; best = i; }
        if (best < 0) return;
        Slot *s = g_s + best; CModel *m = model_of(best, NULL); for (i = 0; i < m->nClusters; i++) R_CBuffClear(R, s->lists[i]); R_TexFree(R, s->tex); s->tex = -1; g_bytes -= s->bytes; s->bytes = 0; s->state = 0;
    }
}
static void upload(Slot *s, CModel *m) {
    u32 i, k, n = m->tw * m->th; u32 *px = op_new(n * 4); u32 *pal = (u32 *)(s->raw + m->pal - s->off); u8 *ix = s->raw + m->idx - s->off; if (!px) { s->state = 0; op_delete(s->raw); s->raw = NULL; return; }
    for (i = 0; i < n; i++) px[i] = pal[ix[i]];
    s->tex = R_TexCreate(R); R_TexBind(R, s->tex); R_TexLevels(R, 1); R_TexParam(R, 1, 0); R_TexParam(R, 2, 0); R_TexParam(R, 3, 0); R_TexParam(R, 4, 0); R_TexData(R, m->tw, m->th, px, 0, V(0x83cd63bc)); op_delete(px);
    if (!s->lists) { s->lists = op_new(4 * m->nClusters); for (i = 0; i < m->nClusters; i++) s->lists[i] = genLists(1); }
    void *t = TlsGet(V(0x83cd71dc)); s->bytes = n * 4;
    for (i = 0; i < m->nClusters; i++) {
        Cluster *c = m->clusters + i; Quad *q = (Quad *)(s->raw + c->quads - s->off); u32 left = c->nQuads; float z = c->scale; s->bytes += left * 128;
        R_CBuffStart(R, s->lists[i], 0);
        while (left) {
            u32 b = left > 256 ? 256 : left; left -= b; T_begin(t);
            for (; b; b--, q++) { T_normal(t, q->n[0] * 0.007874016f, q->n[1] * 0.007874016f, q->n[2] * 0.007874016f); for (k = 0; k < 4; k++) T_vertexUV(t, q->v[k].p[0] * z, q->v[k].p[1] * z, q->v[k].p[2] * z, q->v[k].t[0] * 1.5259022e-5f, q->v[k].t[1] * 1.5259022e-5f); }
            T_end(t);
        }
        R_CBuffEnd(R);
    }
    op_delete(s->raw); s->raw = NULL; g_bytes += s->bytes; s->state = 3;
}
int model_ready(i32 gid) {
    CModel *m = (u32)gid < MAXMODEL ? model_of(gid, NULL) : NULL; if (!m || !m->nClusters) return 0; Slot *s = g_s + gid; s->used = g_frame;
    if (s->state == 3) return 1;
    if (s->state == 0) {
        u32 est = m->tw * m->th * 4u; i32 i; for (i = 0; i < m->nClusters; i++) est += m->clusters[i].nQuads * 128; evict(est, SOFT, 90); evict(est, HARD, 4); if (g_bytes + est > HARD) return 0;
        s->off = m->clusters[0].quads; s->len = m->idx + m->tw * m->th - s->off; s->raw = op_new(s->len); if (!s->raw) return 0;
        s->state = 1; g_queued[g_qw % MAXMODEL] = gid; sync_w(); g_qw++;
    }
    if (s->state == 1) { if (!g_busy) { g_busy = 1; sync_w(); i32 h = CreateThread(NULL, 0x8000, disk_thread_g, NULL, 0, NULL); if (h) CloseHandle(h); else { g_busy = 0; disk_thread(NULL); } } return 0; }
    if (s->state == 2 && g_upload != g_frame) { sync_w(); g_upload = g_frame; upload(s, m); return s->state == 3; }
    return 0;
}
int tables_init(void) { /* no heap e so com mod ligado: nao ha 80 KB livres na imagem */
    if (g_prop) return 1; Prop *p = op_new(MAXPROP * sizeof(Prop)); Slot *s = op_new(MAXMODEL * sizeof(Slot)); if (!p || !s) { if (p) op_delete(p); if (s) op_delete(s); return 0; }
    memset(p, 0, MAXPROP * sizeof(Prop)); memset(s, 0, MAXMODEL * sizeof(Slot)); g_s = s; g_prop = p; return 1;
}
u32 model_tex(i32 gid) { return g_s[gid].tex; }
void model_bind(i32 gid) { R_TexBind(R, g_s[gid].tex); }

typedef float M[12]; /* 3x4, linhas */
static void mul(float *o, const float *a, const float *b) { i32 i, j; for (i = 0; i < 3; i++) for (j = 0; j < 4; j++) o[i * 4 + j] = a[i * 4] * b[j] + a[i * 4 + 1] * b[4 + j] + a[i * 4 + 2] * b[8 + j] + (j == 3 ? a[i * 4 + 3] : 0); }
static void emit(const float *m) { float g[16]; i32 i; for (i = 0; i < 4; i++) { g[i * 4] = m[i]; g[i * 4 + 1] = m[4 + i]; g[i * 4 + 2] = m[8 + i]; g[i * 4 + 3] = i == 3; } R_Mult(R, g); }
static M g_w[96];
/* pose = {limbSwing, amount, idade, yaw, pitch}; mesma conta que converter/anim.py ajustou contra o mod */
void bones_eval(const CModel *m, const float *p, i32 walk) {
    i32 i, k, f0 = -1, f1 = 0; float u = 0;
    if (walk >= 0 && walk < m->nClips && p[1] > 0.01f && m->clips[walk].frames > 1) { /* clipe de andar: cada quadro dura 1/velocidade tiques */
        Clip *c = m->clips + walk; float tot = 0, t; for (k = 0; k < c->frames - 1; k++) tot += 1.0f / (c->speed[k] > 0.001f ? c->speed[k] : 0.001f);
        t = p[2]; t -= tot * (i32)(t / tot); for (k = 0; k < c->frames - 2; k++) { float d = 1.0f / (c->speed[k] > 0.001f ? c->speed[k] : 0.001f); if (t < d) break; t -= d; } u = t * c->speed[k]; if (u > 1) u = 1; f0 = k; f1 = k + 1;
        for (k = 0; k < walk; k++) { f0 += m->clips[k].frames; f1 += m->clips[k].frames; }
    }
    for (i = 0; i < m->nBones && i < 96; i++) {
        Bone *b = m->bones + i; float c[6], s2[3], l[12], x[12]; for (k = 0; k < 6; k++) c[k] = b->base[k]; for (k = 0; k < 3; k++) s2[k] = b->base[9 + k];
        if (f0 >= 0 && b->clips) { const float *a = (float *)b->clips + 9 * f0, *d = (float *)b->clips + 9 * f1; for (k = 0; k < 6; k++) c[k] = a[k] + u * (d[k] - a[k]); for (k = 0; k < 3; k++) s2[k] = a[6 + k] + u * (d[6 + k] - a[6 + k]); }
        else for (k = 0; k < b->nTerms; k++) { Term *t = b->terms + k; float a = t->w * p[0]; c[t->ch] += p[1] * (t->a * cc_sin(a) + t->b * cc_cos(a)); }
        for (k = 0; k < 6; k++) c[k] += p[3] * b->yaw[k] + p[4] * b->pitch[k];
        float cz = cc_cos(c[3]), sz = cc_sin(c[3]), cy = cc_cos(c[4]), sy = cc_sin(c[4]), cx = cc_cos(c[5]), sx = cc_sin(c[5]);
        l[0] = cz * cy; l[1] = cz * sy * sx - sz * cx; l[2] = cz * sy * cx + sz * sx; l[4] = sz * cy; l[5] = sz * sy * sx + cz * cx; l[6] = sz * sy * cx - cz * sx; l[8] = -sy; l[9] = cy * sx; l[10] = cy * cx;
        for (k = 0; k < 3; k++) { float a = b->base[6 + k]; l[k * 4] *= a * s2[0]; l[k * 4 + 1] *= a * s2[1]; l[k * 4 + 2] *= a * s2[2]; l[k * 4 + 3] = c[k]; }
        if (b->parent >= 0) { mul(x, g_w[b->parent], b->pre); mul(g_w[i], x, l); } else mul(g_w[i], b->pre, l);
    }
}
float *bone_matrix(i32 i) { return g_w[i]; }
void model_draw(i32 gid, const float *root, const float *pose, i32 walk) {
    CModel *m = model_of(gid, NULL); Slot *s = g_s + gid; i32 i; if (m->nBones) bones_eval(m, pose, walk);
    for (i = 0; i < m->nClusters; i++) { i32 b = m->clusters[i].bone; const float *x = b >= 0 && b < 96 ? g_w[b] : root; if (x) { R_Push(R); emit(x); } R_CBuffCall(R, s->lists[i], 1); if (x) R_Pop(R); }
}

/* ---- blocos com modelo, depois das entidades de bloco nativas ---- */
//@ bl 82f75e34 h_props
GAME(0x82bf22e8, void, turnOffLightLayer, (void *gr, double a));
GAME(0x82f7f230, i32, globalIndex, (i32 x, i32 y, i32 z, void *lv));
GAME(0x82f75e58, u32, ccHidden, (void *lr, i32 pl, i32 gi));
GAME(0x83318e80, u32, hasChunkAt, (void *lv, i32 x, i32 y, i32 z));
#define CAMX (*(double *)0x83cd62c8)
#define CAMY (*(double *)0x83cd62d0)
#define CAMZ (*(double *)0x83cd62d8)
#define REG(n) ((u32)regs[(n) - 14])
void h_props(void *gr, i32 r4, i32 r5, i32 r6, i32 r7, i32 r8, i32 r9, unsigned long long *regs, double alpha) {
    u8 *lr = (u8 *)REG(31); void *lv = *(void **)(REG(27) + REG(31)); i32 i, on = 0; g_frame++;
    if (g_nMods && lv) for (i = 0; i < g_nProp; i++) {
        Prop *p = g_prop + i; i32 gid, id = p->id; if (!id) continue; CBlock *b = block_of(id, &gid); if (!b) { p->id = 0; continue; }
        float dx = (float)(p->x - CAMX), dy = (float)(p->y - CAMY), dz = (float)(p->z - CAMZ); if (dx * dx + dy * dy + dz * dz > 4096.0f) continue;
        if (!(hasChunkAt(lv, p->x, p->y, p->z) & 255)) continue;
        if (vcall4(lv, 0, p->x, p->y, p->z) != id) { if (++p->miss > 60) p->id = 0; continue; } /* quebrado ou de outra dimensao */
        p->miss = 0; if (ccHidden(lr, REG(25), globalIndex(p->x, p->y, p->z, lv)) & 255) continue; if (!model_ready(gid)) continue;
        if (!on++) R_FaceCull(R, 0);
        CModel *m = model_of(gid, NULL); u32 lt = vcall6(lv, 8, p->x, p->y, p->z, 0, -1); float u = (float)(lt & 0xffff), v = (float)(lt >> 16); i32 d = p->data;
        R_LightUV(R, (u > 240 ? 240 : u) * 0.00390625f, (v > 240 ? 240 : v) * 0.00390625f); R_Colour(R, 1, 1, 1, 1); model_bind(gid);
        R_Push(R); R_Translate(R, dx, dy, dz); model_draw(gid, m->nRoots ? m->roots + 12 * (d < m->nRoots ? d : 0) : NULL, NULL, -1); R_Pop(R);
    }
    if (on) R_FaceCull(R, 1);
    turnOffLightLayer(gr, alpha);
}

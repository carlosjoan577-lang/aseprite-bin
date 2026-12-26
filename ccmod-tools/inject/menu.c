/* Tela inicial nova (fundo unico + 8 destaques) e painel Mods. Substitui javaBuild/javaLayout/javaKey e os trechos de mostrar/esconder. */
#include "cc.h"
//@ b 82f0f518 m_build
//@ b 82f0f8d0 m_layout
//@ b 82f10118 m_key
/* javaShow: ligado e desligado; o resto da funcao (foco e controles nativos) continua o original */
//@ w 82f0fc80 38800001
//@ w 82f0fc84 7fa3eb78
//@ call 82f0fc88 m_show
//@ w 82f0fc8c 48000170
//@ w 82f0fd70 38800000
//@ w 82f0fd74 7fa3eb78
//@ call 82f0fd78 m_show
//@ w 82f0fd7c 48000080
/* javaTimer: outra tela ficou por cima */
//@ w 82f0ffc0 7fe3fb78
//@ w 82f0ffc4 38800000
//@ call 82f0ffc8 m_show
//@ w 82f0ffcc 48000080
GAME(0x82f0f448, u32, titleImage, (u32 parent, const u16 *name, float w, float h));
GAME(0x82f0f7f0, void, place, (void *scene, u32 el, float x, float y));
GAME(0x82f105c0, i32, XuiShow, (u32 el, i32 on));
GAME(0x8325dac8, i32, XuiCreate, (const u16 *cls, u32 *out));
GAME(0x8324cbd8, i32, XuiBounds, (u32 el, float w, float h));
GAME(0x83249cb0, i32, XuiAdd, (u32 parent, u32 el));
GAME(0x8324aaa8, i32, XuiSetText, (u32 el, const u16 *t));
GAME(0x83251c50, i32, XuiPropId, (u32 el, const u16 *name, u32 *id));
GAME(0x83256100, i32, XuiSetProp, (u32 el, u32 id, u32 idx, void *val));
GAME(0x8327e038, void, XuiVal, (void *v));
GAME(0x8327e210, void, XuiValColor, (void *v, u32 argb));
GAME(0x8327e608, void, XuiValEnd, (void *v));
GAME(0x83308e38, u32, IsHiDef, (void *r));
GAME(0x82f0d1e0, i32, PressEx, (void *scene, u32 ctl, void *press));
GAME(0x82f6b1a0, i32, Navigate, (void *app, i32 pad, i32 scene, void *init, i32 a, i32 b, i32 c));
GAME(0x82f9e050, u32, XShowFriendsUI, (i32 pad));
GAME(0x83304d10, void, SetPrimaryPad, (void *pm, i32 pad));
GAME(0x83304c60, void, SetLockedProfile, (void *pm, i32 pad));
GAME(0x83304c80, u32, IsSignedIn, (void *pm, i32 pad));
GAME(0x82f9f718, void, XLaunchNewImage, (const char *path, u32 flags));
GAME(0x82f9e400, i32, WriteFile, (i32 h, const void *p, u32 n, u32 *w, void *ov));
#define PM ((void *)0x83bcb198)
#define APP ((void *)0x83cdc2f0)
#define ROWS 6
enum { JOGAR, SERVIDORES, MODS, CONQUISTAS, OPCOES, AMIGOS, SAIR, SKINS, NBTN };
static const float s_xy[NBTN][4] = {{408, 254, 463, 45}, {408, 303, 463, 45}, {408, 352, 463, 45}, {408, 401, 463, 45}, {408, 449, 463, 45}, {408, 498, 463, 45}, {408, 547, 463, 45}, {893, 498, 131, 44}};
static struct { u32 sel[NBTN], painel, linha, reinicio, vazio, nome[ROWS], on[ROWS], off[ROWS]; i32 modo, cur, topo, visivel, suja; } M;

static u32 img(void *s, const char *n, float w, float h) { u16 b[24]; i32 i; for (i = 0; n[i]; i++) b[i] = (u8)n[i]; b[i] = 0; return titleImage(AT(u32, s, 4), b, w, h); }
static u32 text(void *s, float w, float h) {
    static const u16 cls[] = {'X', 'u', 'i', 'T', 'e', 'x', 't', 0}, cor[] = {'T', 'e', 'x', 't', 'C', 'o', 'l', 'o', 'r', 0}; u32 e = 0, id = 0; u32 v[8];
    if (XuiCreate(cls, &e) < 0 || !e) return 0; XuiBounds(e, w, h); if (XuiPropId(e, cor, &id) >= 0) { XuiVal(v); XuiValColor(v, 0xffffffff); XuiSetProp(e, id, 0, v); XuiValEnd(v); } XuiShow(e, 0); XuiAdd(AT(u32, s, 4), e); return e;
}
static void show(u32 e, i32 on) { if (e) XuiShow(e, on); }
static void put(void *s, u32 e, float x, float y) { if (e) place(s, e, x, y); }
static i32 mudou(void) { i32 i; for (i = 0; i < g_nFound; i++) if (g_found[i].on != g_found[i].was) return 1; return 0; }

void m_build(u8 *s) {
    i32 i; char n[10] = "cc_sel_0"; memset(s + 88, 0, 108); AT(i32, s, 232) = -1; s[224] = 0; AT(i32, s, 228) = 0; AT(i32, s, 240) = 0; AT(i32, s, 244) = 0;
    AT(u32, s, 212) = 0; *(u16 *)(AT(u32, s, 216) < 8 ? s + 196 : AT(u8 *, s, 196)) = 0; memset(&M, 0, sizeof M);
    if (!(IsHiDef((void *)0x83bcc758) & 255)) return; /* 480p continua com o menu nativo, como no original */
    AT(u32, s, 120) = img(s, "cc_fundo", 1280, 720); for (i = 0; i < NBTN; i++) { n[7] = '0' + i; M.sel[i] = img(s, n, s_xy[i][2], s_xy[i][3]); }
    M.painel = img(s, "cc_mods", 494, 372); M.linha = img(s, "cc_linha", 462, 39); M.vazio = img(s, "cc_vazio", 454, 70); M.reinicio = img(s, "cc_reinicio", 494, 30);
    for (i = 0; i < ROWS; i++) { M.on[i] = img(s, "cc_on", 112, 27); M.off[i] = img(s, "cc_off", 112, 27); M.nome[i] = text(s, 330, 30); }
    s[224] = AT(u32, s, 120) != 0;
}
void m_layout(u8 *s) {
    i32 i; if (!s[224]) return; put(s, AT(u32, s, 120), 0, 0);
    if (!M.modo) { i = AT(i32, s, 228); if (i >= 0 && i < NBTN) put(s, M.sel[i], s_xy[i][0], s_xy[i][1]); return; }
    put(s, M.painel, 392, 236); put(s, M.linha, 408, 286 + 42 * (M.cur - M.topo)); put(s, M.vazio, 412, 292); put(s, M.reinicio, 392, 608);
    for (i = 0; i < ROWS; i++) { put(s, M.nome[i], 420, 291 + 42 * i); put(s, M.on[i], 756, 292 + 42 * i); put(s, M.off[i], 756, 292 + 42 * i); }
}
void m_show(u8 *s, i32 on) {
    i32 i, p = on && M.modo; if (!s[224]) return; show(AT(u32, s, 120), on); for (i = 0; i < NBTN; i++) show(M.sel[i], on && !M.modo && i == AT(i32, s, 228));
    show(M.painel, p); show(M.linha, p && g_nFound); show(M.vazio, p && !g_nFound); show(M.reinicio, p && mudou());
    for (i = 0; i < ROWS; i++) {
        i32 k = M.topo + i, v = p && k < g_nFound; if (v) { u16 b[40]; i32 j; for (j = 0; g_found[k].file[j]; j++) b[j] = (u8)g_found[k].file[j]; b[j] = 0; if (M.nome[i]) XuiSetText(M.nome[i], b); }
        show(M.nome[i], v); show(M.on[i], v && g_found[k].on); show(M.off[i], v && !g_found[k].on);
    }
}
static void refresh(u8 *s) { m_show(s, 1); m_layout(s); }
static void som(void) { u8 *mc = (u8 *)V(0x83cd62e4); u32 *e = mc ? AT(u32 *, mc, 316) : NULL; if (e) vcallf(e, 16, 65, .12f, 1.4f); }
static void salva(void) {
    char b[MAXFOUND * 42]; u32 n = 0, w; i32 i, j, h; for (i = 0; i < g_nFound; i++) if (g_found[i].on) { for (j = 0; g_found[i].file[j]; j++) b[n++] = g_found[i].file[j]; b[n++] = '\r'; b[n++] = '\n'; }
    h = CreateFileA("game:\\mods\\ativados.txt", 0x40000000, 0, NULL, 2, 0x80, NULL); if (h == -1) return; WriteFile(h, b, n, &w, NULL); CloseHandle(h); M.suja = 0;
}
static void reinicia(void) { /* volta pelo mesmo executavel que esta na pasta */
    static const char *const x[2] = {"game:\\default.xex", "game:\\Minecraft.Client.xex"}; i32 i, h; for (i = 0; i < 2; i++) if ((h = CreateFileA(x[i], 0x80000000, 1, NULL, 3, 0x80, NULL)) != -1) { CloseHandle(h); XLaunchNewImage(x[i], 0); }
}
static void press(u8 *s, i32 id, i32 multi, u32 pad) { u8 b[4] = {pad, 0, 0, 0}; *(u8 *)0x83cd64fa = multi; *(u8 *)0x83cd656a = 1; PressEx(s, AT(u32, s, 56 + 4 * id), b); *(u8 *)0x83cd656a = 0; }
static void aciona(u8 *s, i32 b, i32 pad) {
    switch (b) {
    case JOGAR: press(s, 0, 0, pad); break;
    case SERVIDORES: press(s, 0, 1, pad); break;
    case CONQUISTAS: press(s, 2, 0, pad); break;
    case OPCOES: press(s, 3, 0, pad); break;
    case SAIR: press(s, 5, 0, pad); break;
    case AMIGOS: som(); XShowFriendsUI(pad); break;
    case SKINS: if (!(IsSignedIn(PM, pad) & 255)) { press(s, 3, 0, pad); break; } som(); SetPrimaryPad(PM, pad); SetLockedProfile(PM, pad); Navigate(APP, pad, 41, NULL, 0, 0, 0); break;
    case MODS: som(); M.modo = 1; M.cur = M.topo = 0; refresh(s); break;
    }
}
i32 m_key(u8 *s, u32 *msg) {
    i32 k = msg[0] - 0x5800, pad = ((u8 *)msg)[12], b; if (!s[224] || AT(i32, s, 232) != 1) return 0; if (s[36]) return 1;
    i32 up = k == 16 || k == 32, dn = k == 17 || k == 33, lf = k == 18 || k == 35, rt = k == 19 || k == 34, ok = k == 0 || k == 20;
    if (M.modo) {
        if (k == 1 || k == 21) { if (M.suja) salva(); M.modo = 0; som(); refresh(s); return 1; }
        if (k == 2 && mudou()) { salva(); reinicia(); return 1; }
        if (!g_nFound || !(up || dn || ok)) return 1;
        if (ok) { g_found[M.cur].on ^= 1; M.suja = 1; } else M.cur = (M.cur + (dn ? 1 : g_nFound - 1)) % g_nFound;
        if (M.cur < M.topo) M.topo = M.cur; if (M.cur >= M.topo + ROWS) M.topo = M.cur - ROWS + 1; som(); refresh(s); return 1;
    }
    b = AT(i32, s, 228); if (ok) { aciona(s, b, pad); return 1; }
    if (up) b = b == SKINS ? OPCOES : b ? b - 1 : SAIR; else if (dn) b = b == SKINS ? SAIR : b == SAIR ? 0 : b + 1; else if (rt) b = SKINS; else if (lf && b == SKINS) b = AMIGOS;
    if (b != AT(i32, s, 228)) { AT(i32, s, 228) = b; som(); refresh(s); } return 1;
}

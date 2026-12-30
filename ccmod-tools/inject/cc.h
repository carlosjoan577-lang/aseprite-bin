/* Base do codigo injetado: tipos, chamadas ao jogo por endereco absoluto e formato .ccm residente.
   GAME(va, ret, nome, (args)) vira um thunk C->jogo; comentarios "//@" sao diretivas lidas por build.py. */
#ifndef CC_H
#define CC_H
typedef unsigned char u8; typedef unsigned short u16; typedef unsigned int u32; typedef signed char i8; typedef short i16; typedef int i32;
typedef unsigned short wch; /* wchar_t do jogo: UTF-16 BE */
#define NULL ((void *)0)
#define GAME(va, ret, name, args) extern ret name args
#define V(a) (*(volatile u32 *)(a))
#define P(T, a) ((T *)(a))
#define AT(T, p, o) (*(T *)((u8 *)(p) + (o)))
#define ARRAY(a) (sizeof(a) / sizeof *(a))

GAME(0x83244530, void *, op_new, (u32 n));
GAME(0x83a9a8c8, void, op_delete, (void *p));
GAME(0x83a9d0a0, void *, memcpy, (void *d, const void *s, u32 n));
GAME(0x83a9c640, void *, memset, (void *d, int c, u32 n));
GAME(0x82f9d8b0, i32, CreateFileA, (const char *n, u32 access, u32 share, void *sa, u32 disp, u32 flags, void *t));
GAME(0x82f9daa8, i32, ReadFile, (i32 h, void *b, u32 n, u32 *got, void *ov));
GAME(0x82f9dc70, u32, GetFileSize, (i32 h, u32 *hi));
GAME(0x82f9dc28, i32, CloseHandle, (i32 h));
GAME(0x82f9e290, u32, SetFilePointer, (i32 h, i32 lo, i32 *hi, u32 how));
GAME(0x82f9ef38, i32, FindFirstFileA, (const char *n, void *d));
GAME(0x82f9f030, i32, FindNextFileA, (i32 h, void *d));
GAME(0x83b42f94, void, EnterCS, (void *cs));
GAME(0x83b42fa4, void, LeaveCS, (void *cs));
GAME(0x83b42f84, void *, TlsGet, (u32 i));

typedef struct { u8 *first, *last, *end; u32 alloc; } Vec;
typedef struct { char buf[16]; u32 size, cap, alloc; } Str;
typedef struct { wch buf[8]; u32 size, cap, alloc; } WStr;
GAME(0x8350b100, i32 *, map_si, (void *map, const Str *key));

/* ---- .ccm (area residente ja com ponteiros resolvidos) ---- */
typedef struct { u32 magic, version, resident; char *name, *ver; i32 nBlocks; struct CBlock *blocks; i32 nItems; struct CItem *items; i32 nEnts; struct CEnt *ents; i32 nSounds; struct CSound *sounds; i32 nModels; struct CModel *models; u32 lazy; } Ccm;
typedef struct CBlock { char *key, *label; i32 id, model; u8 *png; u32 npng; float hard, resist, light; char *mat, *snd; u32 opaque, states; char *drop; i32 dmin, dmax; float shape[4][6]; u8 place[24]; } CBlock;
typedef struct CItem { char *key, *label; i32 id, stack; u8 *png; u32 npng; } CItem;
typedef struct { i32 snd; float vol, pitch; } SndRef; typedef struct { i32 snd; float vol, pitch, prob; } Amb;
typedef struct CEnt { char *key, *name, *cls; i32 model; u32 egg1, egg2; float w, h, eye, shadow, hp, speed, dmg, range, armor; u32 flags; i32 xp, nAmb; Amb *amb; i32 walk; SndRef s[3]; float pre[12]; } CEnt;
typedef struct { char *path; float vol, pitch; i32 weight; } SFile; typedef struct CSound { char *id, *cat; i32 nFiles; SFile *files; } CSound;
typedef struct { i8 n[4]; struct { i16 p[3]; u16 t[2]; } v[4]; } Quad;
typedef struct { i32 bone; u32 nQuads, quads; float scale; } Cluster;
typedef struct { i32 ch; float w, a, b; } Term;
typedef struct { i32 parent, nTerms; Term *terms; u32 clips; float base[12], yaw[6], pitch[6], pre[12]; } Bone;
typedef struct { i32 frames, loop; float *speed; } Clip;
typedef struct CModel { u16 tw, th; u32 pal, idx; i32 nClusters; Cluster *clusters; i32 nBones; Bone *bones; i32 nClips; Clip *clips; i32 nRoots; float *roots; } CModel;

#define MAXMODS 8
#define MAXFOUND 32
typedef struct { char file[40]; Ccm *c; i32 h; i32 baseModel; } Mod;
typedef struct { char file[40]; u8 on, was; } Found;
extern Mod g_mod[MAXMODS]; extern i32 g_nMods; extern Found g_found[MAXFOUND]; extern i32 g_nFound;

u32 cc_strlen(const char *s); int cc_strcmp(const char *a, const char *b); void cc_strcpy(char *d, const char *s, u32 cap); void cc_strcat(char *d, const char *s, u32 cap);
void str_set(Str *d, const char *s); void wstr_set(WStr *d, const char *utf8); int utf16(wch *d, const char *s, int cap);
void vec_alloc(Vec *v, u32 n, u32 size); void *read_all(const char *path, u32 *n); int read_at(i32 h, u32 off, void *d, u32 n);
float cc_sqrt(float x); float cc_sin(float x); float cc_cos(float x);
static inline void sync_w(void) { __asm__ volatile("lwsync" ::: "memory"); }
#define DEG 0.017453292f
/* chamadas virtuais do jogo passam por um thunk generico (endereco no r11) */
void vcallf(void *t, i32 slot, i32 a, float b, float c) __asm__("vcallx"); i32 vcall4(void *t, i32 slot, i32 a, i32 b, i32 c) __asm__("vcallx"); i32 vcall6(void *t, i32 slot, i32 a, i32 b, i32 c, i32 d, i32 e) __asm__("vcallx");
typedef struct { i32 x, z; i16 y; u8 data, miss; i32 id; } Prop;
#define MAXPROP 4096
extern Prop *g_prop; int tables_init(void); extern i32 g_nProp; CBlock *block_of(i32 id, i32 *model);
int model_ready(i32 gid); void model_draw(i32 gid, const float *root, const float *pose, i32 walk); void model_bind(i32 gid); u32 model_tex(i32 gid); void draw_frame(void);
CEnt *ent_of(i32 handle, i32 *gid);
#define SLOTS 0x85ba4218 /* mesma metade baixa do original (83c34218): basta trocar o lis; ver slots.json */
#define NSLOT 56
#define SLOTSZ 248
#include "thunks.h"
#endif

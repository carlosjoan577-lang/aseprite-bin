/* Visibilidade offline: marca os quads que aparecem em alguma de N direcoes ortograficas.
   Texel transparente nao oculta. Quads coplanares (dentro de eps) contam os dois. */
#include <stdlib.h>
#include <string.h>
#include <math.h>
typedef struct { float z; int id; } Px;
/* q: n x 20 floats (4 x x,y,z,u,v ; uv 0..1), a: alfa da textura tw x th */
void vis(int n, const float *q, const unsigned char *a, int tw, int th, int dirs, int res, unsigned *seen)
{
    float lo[3] = {1e9f,1e9f,1e9f}, hi[3] = {-1e9f,-1e9f,-1e9f}, c[3], r = 0;
    for (int i = 0; i < n * 4; i++) for (int k = 0; k < 3; k++) { float v = q[i*5+k]; if (v < lo[k]) lo[k] = v; if (v > hi[k]) hi[k] = v; }
    for (int k = 0; k < 3; k++) { c[k] = (lo[k]+hi[k])/2; r += (hi[k]-lo[k])*(hi[k]-lo[k])/4; }
    r = sqrtf(r) * 1.001f; if (r <= 0) return;
    float eps = r * 2e-4f; float *zb = malloc(res*res*sizeof(float)); 
    float *P = malloc(n*4*3*sizeof(float));
    for (int d = 0; d < dirs; d++) {
        float y = 1 - 2*(d+.5f)/dirs, s = sqrtf(1-y*y), t = d*2.39996323f; float f[3] = {s*cosf(t), y, s*sinf(t)};
        float up[3] = {.3f,.9f,.1f}, x[3] = {up[1]*f[2]-up[2]*f[1], up[2]*f[0]-up[0]*f[2], up[0]*f[1]-up[1]*f[0]}; float l = sqrtf(x[0]*x[0]+x[1]*x[1]+x[2]*x[2]);
        if (l < 1e-3f) { x[0]=1;x[1]=x[2]=0;l=1; } for (int k=0;k<3;k++) x[k]/=l;
        float v[3] = {f[1]*x[2]-f[2]*x[1], f[2]*x[0]-f[0]*x[2], f[0]*x[1]-f[1]*x[0]};
        for (int i = 0; i < n*4; i++) { float p[3]; for (int k=0;k<3;k++) p[k]=q[i*5+k]-c[k];
            P[i*3]=(p[0]*x[0]+p[1]*x[1]+p[2]*x[2])/r*res/2+res/2.f; P[i*3+1]=(p[0]*v[0]+p[1]*v[1]+p[2]*v[2])/r*res/2+res/2.f; P[i*3+2]=p[0]*f[0]+p[1]*f[1]+p[2]*f[2]; }
        for (int i=0;i<res*res;i++) zb[i]=1e9f;
        for (int pass=0;pass<2;pass++) for (int i=0;i<n;i++) for (int h=0;h<2;h++) {
            int ix[3]={0,1+h,2+h}; float *A=P+(i*4+ix[0])*3,*B=P+(i*4+ix[1])*3,*C=P+(i*4+ix[2])*3; const float *ua=q+(i*4+ix[0])*5+3,*ub=q+(i*4+ix[1])*5+3,*uc=q+(i*4+ix[2])*5+3;
            float D=(B[0]-A[0])*(C[1]-A[1])-(B[1]-A[1])*(C[0]-A[0]); if (fabsf(D)<1e-6f) continue;
            float mnx=fminf(A[0],fminf(B[0],C[0])),mxx=fmaxf(A[0],fmaxf(B[0],C[0])),mny=fminf(A[1],fminf(B[1],C[1])),mxy=fmaxf(A[1],fmaxf(B[1],C[1]));
            int x0=(int)ceilf(mnx-.5f),x1=(int)floorf(mxx-.5f),y0=(int)ceilf(mny-.5f),y1=(int)floorf(mxy-.5f); if(x0<0)x0=0;if(y0<0)y0=0;if(x1>=res)x1=res-1;if(y1>=res)y1=res-1;
            for (int yy=y0;yy<=y1;yy++) for (int xx=x0;xx<=x1;xx++) { float px=xx+.5f,py=yy+.5f;
                float b=((px-A[0])*(C[1]-A[1])-(py-A[1])*(C[0]-A[0]))/D,g=((B[0]-A[0])*(py-A[1])-(B[1]-A[1])*(px-A[0]))/D; if(b<0||g<0||b+g>1) continue;
                float z=A[2]+b*(B[2]-A[2])+g*(C[2]-A[2]); float *zp=zb+yy*res+xx;
                if (pass==0 ? z>=*zp : z>*zp+eps) continue;
                int tu=(int)((ua[0]+b*(ub[0]-ua[0])+g*(uc[0]-ua[0]))*tw),tv=(int)((ua[1]+b*(ub[1]-ua[1])+g*(uc[1]-ua[1]))*th); if(tu<0)tu=0;if(tv<0)tv=0;if(tu>=tw)tu=tw-1;if(tv>=th)tv=th-1;
                if (a[tv*tw+tu]<26) continue;
                if (pass==0) *zp=z; else seen[i]++; } }
    }
    free(zb); free(P);
}

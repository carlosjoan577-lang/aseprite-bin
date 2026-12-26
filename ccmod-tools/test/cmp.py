import struct
import sys,json; sys.path[:0]=['/home/user/aseprite-bin/ccmod-tools/converter','.']
from geom import *; from ccmcheck import C; from PIL import Image
S='./'; b=Bake(S+'bake_fnaf',[S+'fnaf.jar'],S+'vis.so'); c=C(S+'ccm/fnaf.ccm')
RES=300
def draw(parts,ang=.6,lo=None):  # parts [(quads n45, img)]
    out=np.zeros((RES,RES,3),'u1')+90; z=np.full((RES,RES),1e9); ca,sa=np.cos(ang),np.sin(ang); R=np.array([[ca,0,sa],[0,1,0],[-sa,0,ca]])
    if lo is None: P=np.concatenate([q[:,:,:3].reshape(-1,3) for q,_ in parts])@R.T; lo=((P.min(0)+P.max(0))/2,np.ptp(P[:,:2],0).max()*1.05)
    for q,img in parts:
        H,W=img.shape[:2]
        for f in q:
            p=(f[:,:3]@R.T-lo[0])/lo[1]*RES; p[:,:2]+=RES/2
            for t in ((0,1,2),(0,2,3)):
                A,B_,D=p[list(t)]; d=(B_[0]-A[0])*(D[1]-A[1])-(B_[1]-A[1])*(D[0]-A[0])
                if abs(d)<1e-6: continue
                x0,x1=int(max(0,min(A[0],B_[0],D[0]))),int(min(RES-1,max(A[0],B_[0],D[0]))); y0,y1=int(max(0,min(A[1],B_[1],D[1]))),int(min(RES-1,max(A[1],B_[1],D[1])))
                if x1<x0 or y1<y0: continue
                X,Y=np.meshgrid(np.arange(x0,x1+1)+.5,np.arange(y0,y1+1)+.5); u=((X-A[0])*(D[1]-A[1])-(Y-A[1])*(D[0]-A[0]))/d; v=((B_[0]-A[0])*(Y-A[1])-(B_[1]-A[1])*(X-A[0]))/d
                Z=A[2]+u*(B_[2]-A[2])+v*(D[2]-A[2]); m=(u>=0)&(v>=0)&(u+v<=1); T=f[list(t),3:]; tx=T[0]+u[...,None]*(T[1]-T[0])+v[...,None]*(T[2]-T[0]); col=img[np.clip((tx[...,1]*H).astype(int),0,H-1),np.clip((tx[...,0]*W).astype(int),0,W-1)]
                zz=z[y0:y1+1,x0:x1+1]; m&=(Z<zz)&(col[...,3]>=26); zz[m]=Z[m]; out[y0:y1+1,x0:x1+1][m]=col[m][:,:3]
    return out,lo
def mine(i,limb=0,amt=0,yaw=0,pitch=0,rootm=None):
    a,cl,bn,rt=c.model(i); img=np.roll(a,-1,2); G=[]
    for pa,t,base,ky,kp,pre in bn:
        ch=base.astype('f8').copy()
        for k,w,A,B_ in t: ch[k]+=amt*(A*np.sin(w*limb)+B_*np.cos(w*limb))
        ch[:6]+=yaw*ky+pitch*kp; m=canon_mat(np.concatenate([[0,0,0],ch[3:6],ch[9:]])); s=np.eye(4); s[:3,:3]=np.diag(ch[6:9]); s[:3,3]=ch[:3]; G.append((G[pa] if pa>=0 else np.eye(4))@np.vstack([pre,[0,0,0,1]])@s@m)
    return [(xform(np.concatenate([v,t],2),G[k] if k>=0 else (np.vstack([rt[0 if rootm is None else rootm],[0,0,0,1]]) if rt is not None else np.eye(4))),img) for k,v,t in cl]
def orig(e,s):
    n=e['samples']; W=[];P=[]
    for d in e['draws']:
        if 'track' in d: t=b.track(d,n)[s]; m=canon_mat(t) if d['canon'] else aff(t)
        else: m=canon_mat(np.array(d['c0'],'f8')) if 'c0' in d else aff(d['local'])
        W.append((W[d['parent']] if d['parent']>=0 else np.eye(4))@m); P.append(xform(b.mesh(d['mesh']),W[-1]))
    return [(np.concatenate(P),b.image(e['texture']))]
ents=[e for e in b.j['entities'] if e.get('samples')]; rows=[]
for k in sys.argv[1].split(','):
    if k[0]=='#':
        i=int(k[1:]); B_=b.j['blocks'][i]; mi=struct.unpack_from('>i',c.d,c.bo+i*(24+12+16+12+96+24)+12)[0]; o=[(np.concatenate([xform(b.mesh(d['mesh']),aff(d['m'])) for d in B_['states'][2]['draws']]),b.image(B_['states'][2]['draws'][0]['tex']))]; m=mine(mi,rootm=2)
    else: i=[e['key'] for e in ents].index('fnaf:'+k); o=orig(ents[i],8); m=mine(i,limb=1.75,amt=1)
    A,lo=draw(o); M,_=draw(m,lo=lo); D=np.abs(A.astype(int)-M).sum(2); print(k,'pixels com diferenca >90: %.2f%%'%(100*(D>90).sum()/max(1,((A!=90).any(2)).sum()))); im=np.concatenate([A,M],1); rows.append(im[::-1] if k[0]=='#' else im)
Image.fromarray(np.concatenate(rows)).save(sys.argv[2])

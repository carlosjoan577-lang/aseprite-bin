from g2 import *; from fake import *; from gpu import Gpu
import numpy as np
exec(open('cmp.py').read().split("ents=[e for e in b.j")[0].replace("import sys,json; sys.path[:0]","import sys,json; sys.path[:0]"))
e=start(); g=Gpu(e); sy=e.sy; F=lambda n:sy[n]
R=e.alloc(512); pi=e.alloc(32); sp=e.alloc(8); e.wr(sp,b'\0'*8); worst=0; tot=0; st0=e.c.steps; st=[]
for k in range(c.ne):
    mi=struct.unpack_from('>i',c.d,c.eo+164*k+12)[0]
    for limb,amt,yaw,pitch in ((0,0,0,0),(1.75,1,30,-20)):
        e.wr(R,b'\0'*512); e.w32(R+28,k); e.wr(pi,struct.pack('>5f',limb,amt,0,yaw,pitch)); g.out=[]; walk=struct.unpack_from('>i',c.d,c.eo+164*k+112)[0]
        e.call(F('h_bindTex_g'),R); e.call(F('h_bindTex_g'),R); t=e.i32(R+456); s0=e.c.steps
        e.call(F('h_bindTex_g'),R)
        e.call(F('h_props_g'),0,fargs=(0,)) if 0 else None
        a=e.c.steps; e.call(F('h_pose_g'),R,sp,pi); st.append(e.c.steps-a)
        e.w32(F('g_frame'),e.u32(F('g_frame'))+(100 if limb else 1))
        if not g.out: print('sem desenho',k); continue
        got=np.concatenate([q for q,_ in g.tris()])
        if walk>=0 and amt: continue
        ref=np.concatenate([q for q,_ in mine(mi,limb,amt,yaw,pitch)]); 
        if got.shape!=ref.shape: print('forma',k,got.shape,ref.shape); continue
        worst=max(worst,np.abs(got-ref).max()); tot+=len(got)
print('entidades: pior erro',worst,'quads',tot,'instrucoes por desenho: media',int(np.mean(st)),'max',max(st)); print('memoria GPU MB',e.u32(F('g_bytes'))/2**20)
# textura
w=0
for i,(tw,th,px) in list(g.img.items())[:20]: pass
a=c.model(struct.unpack_from('>i',c.d,c.eo+12)[0])[0]; first=[v for v in g.img.values()][0]; print('atlas confere',np.array_equal(np.frombuffer(first[2],'u1').reshape(a.shape),a),a.shape)

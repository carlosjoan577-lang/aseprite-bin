from g2 import *; from fake import *; from gpu import Gpu
import numpy as np
exec(open('cmp.py').read().split("ents=[e for e in b.j")[0])
e=start(); g=Gpu(e); F=lambda n:e.sy[n]; T=e.u32(0x83be6bc0); lv,vt,d,z=level(e); W={}
vt4=lambda t,s:e.u32(e.u32(t)+s)
virt(e,vt,0,lambda s:W.get((s.i32(1) if 0 else s.r(4),s.r(5),s.r(6)),(0,0))[0]); virt(e,vt,24,lambda s:W.get((s.r(4),s.r(5),s.r(6)),(0,0))[1]); virt(e,vt,8,lambda s:(240<<16)|80)
def setd(s): k=(s.r(4),s.r(5),s.r(6)); W[k]=(W[k][0],s.r(7)); return 1
e.stub(0x833192a0,setd); e.stub(0x83318e80,lambda s:1); e.stub(0x82f75e58,lambda s:0); e.stub(0x82f7f230,lambda s:0); e.stub(0x82bf22e8,lambda s:0)
ent=e.alloc(1024); e.wr(ent,b'\0'*1024); sp=e.alloc(8); e.wr(sp,struct.pack('>II',ent,0)); s2=e.alloc(8); e.wr(s2,b'\0'*8); n=0; bad=0; j=b.j['blocks']
for i in range(c.nb):
    t=e.u32(T+4*(2650+i)); o=c.bo+184*i; mo=struct.unpack_from('>i',c.d,o+12)[0]
    if mo<0: continue
    pl=c.d[o+160:o+184]; sh=np.frombuffer(c.d,'>f4',24,o+64).reshape(4,6)
    if e.call(vt4(t,36),t)!=41: print('forma de render')
    for face in range(6):
        for yaw in range(4):
            k=(10,64,20); m=e.call(vt4(t,256),t,lv,*k,face,fargs=(0,0,0)); W[k]=(2650+i,m); e.wr(ent+136,struct.pack('>f',yaw*90.)); e.call(vt4(t,356),t,lv,*k,sp,s2)
            if W[k][1]!=pl[face*4+yaw]&3: bad+=1
            n+=1
    for md in range(4):
        W[k]=(2650+i,md); a=e.call(vt4(t,116),t,lv,*k); 
        bb=[struct.unpack('>d',e.rd(a+q,8))[0] for q in range(0,48,8)]; q=sh[md]; 
        if not any(np.allclose([struct.unpack('>d',e.rd(a+of+8*r,8))[0] for r in range(6)],[10+q[0],64+q[1],20+q[2],10+q[3],64+q[4],20+q[5]]) for of in (0,8,16)): bad+=1; print('caixa',i,md,bb,q)
print('colocacoes',n,'erros',bad)
# desenho em lote: um de cada, estados variados
W.clear(); ids=[i for i in range(c.nb) if struct.unpack_from('>i',c.d,c.bo+184*i+12)[0]>=0]
for q,i in enumerate(ids):
    k=(q%8*3,64,q//8*3); W[k]=(2650+i,q%4); t=e.u32(T+4*(2650+i)); r=e.call(vt4(t,44),t,lv,*k,q%4); assert r==0
lr=e.alloc(4096); e.w32(lr+40,lv); caps=[]
def frame():
    g.out=[]; 
    # chama o gancho com r25,r27,r31 como no jogo: pequeno trampolim
    tr=e.alloc(64); lo=lambda v:v&0xffff
    code=[0x7c0802a6,0x9421ff00,0x90010090]+[0x3c000000|(r<<21)|(v>>16) for r,v in ((25,0),(27,40),(31,lr))]
    code=[0x7c0802a6,0x9421ff00,0x90010090,0xfb210050,0xfb610058,0xfbe10060]
    for r,v in ((25,0),(27,40),(31,lr),(12,F('h_props_g'))): code+=[0x3c000000|(r<<21)|(v>>16),0x60000000|(r<<21)|(r<<16)|lo(v)]
    code+=[0x7d8903a6,0x4e800421,0xeb210050,0xeb610058,0xebe10060,0x80010090,0x38210100,0x7c0803a6,0x4e800020]; e.wr(tr,struct.pack('>%dI'%len(code),*code)) if len(code)*4<=64 else None
    tr=e.alloc(256); e.wr(tr,struct.pack('>%dI'%len(code),*code)); a=e.c.steps; e.call(tr,0,fargs=(0.5,)); return e.c.steps-a
cam=(3.5,65.6,-2.25); e.wr(0x83cd62c8,struct.pack('>3d',*cam))
for _ in range(60): s=frame()
got=g.tris(); print('blocos',len(ids),'chamadas de lista',len(g.out),'instrucoes do quadro',s)
G=np.concatenate([q for q,_ in got]); ref=[]
for q,i in enumerate(ids):
    mi=struct.unpack_from('>i',c.d,c.bo+184*i+12)[0]; nr=len(c.model(mi)[3])
    for x,_ in mine(mi,rootm=q%4 if q%4<nr else 0): x=x.copy(); x[...,:3]+=np.array((q%8*3,64,q//8*3))-cam; ref.append(x)
pior=max(min((np.abs(x-y).max() for y,_ in got if y.shape==x.shape),default=99) for x in ref); print('pior erro por bloco',pior)
W.clear()
for _ in range(70): s=frame()
print('apos quebrar tudo:',len(g.out),'listas; quadro vazio',s,'instrucoes')

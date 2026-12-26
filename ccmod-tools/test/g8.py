from g2 import *; from fake import *
from collections import Counter
e=start(); F=lambda n:e.sy[n]; S=0x83d64218
ovo=e.alloc(8); cc=e.alloc(32)
# nome do ovo
for i in (0,52):
    e.call(0x8392c2a0,2500+i,cc); print(repr(e.string(cc,True)))
# sons
lv,vt,d,z=level(e); mob=[e.call(e.u32(F('g_create')+4*i),lv) for i in range(53)]; buf=e.alloc(256); v=e.alloc(4); p=e.alloc(4); falta=0; n=0; am=Counter()
for i,m in enumerate(mob):
    for k in (1,2):
        s=e.call(F('EntitySound_g'),m+944,k); s=s-(1<<32) if s>>31 else s
        if s<0: continue
        e.wr(v,struct.pack('>f',1)); e.wr(p,struct.pack('>f',1)); r=e.call(0x837fe390,s,buf,256,v,p)&255; f=e.cstr(buf).replace('game:\\mods\\fnaf\\','ccm/fnaf/').replace('\\','/'); n+=1
        if not r or not os.path.exists(f+'.wav'): falta+=1; print(i,k,s,f)
    for _ in range(200): am[(i,e.call(F('EntitySound_g'),m+944,0)!=0xffffffff)]+=1
print('sons',n,'faltando',falta,'mobs com som ambiente',len({i for i,x in am if x}))
# IA dia e noite
gs=[]; e.stub(0x83845880,lambda s:gs.append(1)); st=[]; e.stub(0x83700ce0,lambda s:st.append(s.r(3)))
import re
def run(m,day):
    e.w32(lv+204,0 if day else 10); gs.clear(); st.clear(); r=e.c.r; tr=e.alloc(64); c=[0x7c0802a6,0x9421ff00,0x90010090,0xfbe10060,0x3fe00000|m>>16,0x63ff0000|m&0xffff,0x3d800000|F('h_targets_g')>>16,0x618c0000|F('h_targets_g')&0xffff,0x7d8903a6,0x4e800421,0xebe10060,0x80010090,0x38210100,0x7c0803a6,0x4e800020]; e.wr(tr,struct.pack('>15I',*c)); e.call(tr,m+796); return len(gs)
print('dia',Counter(run(m,1) for m in mob),'noite',Counter(run(m,0) for m in mob))
print('jogador comum', e.call(0x833167c8,lv))

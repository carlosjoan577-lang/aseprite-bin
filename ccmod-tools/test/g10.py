from g2 import *; from fake import *
from collections import Counter
e=start('new.pe'); lv,vt,d,z=level(e); F=lambda n:e.sy[n]; r={}
for i in range(53):
    m=e.call(e.u32(F('g_create')+4*i),lv); v=e.u32(m); e.wr(m+0,e.rd(m,4)); q=[]
    e.stub(e.u32(v+556),lambda s:setattr(s,'_f',1)) if 0 else None
    for day in (1,0): e.w32(lv+204,0 if day else 10); q.append(e.call(e.u32(v+688),m)&255)
    r[i]=tuple(q)
print('imovel (dia, noite):',Counter(r.values()),[i for i in r if r[i]==(0,0)])
T=e.u32(0x83be6bc0); print('cadeiras',[2650+i for i in range(43) if e.u32(e.u32(e.u32(T+4*(2650+i)))+244)==0x83378020])

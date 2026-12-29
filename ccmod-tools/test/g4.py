from g2 import *
e=start(); print('RunStaticCtors',round(e.t,2)); S=0x85ba4218
u=[i for i in range(56) if e.rd(S+248*i,1)!=b'\0']; print('vagas',len(u))
for i in (0,5,47,48,52):
    s=S+248*i; print(i,'handle',e.i32(s+4),e.string(s+8),'|',e.string(s+36,True),'|',e.string(s+64,True),'| tipo %x'%e.u32(s+240),'hostil',e.rd(s+244,1)[0],'w,h',e.f32(s+96+88),e.f32(s+96+92),'hp',struct.unpack('>d',e.rd(s+96+104,8))[0])
# ids registrados
from capstone import *
p=e.alloc(8); ok=0
for a in range(2500,2556):
    r=e.call(0x8392c168,a,p,p+4)&255; ok+=r
print('ovos com cor',ok,'%06x %06x'%(e.u32(p),e.u32(p+4)))
# fabrica: cria cada mob num nivel falso
lv=e.alloc(4096); e.wr(lv,b'\0'*4096); vt=e.alloc(1024)
for k in range(256): e.w32(vt+4*k,0x83505348)  # funcao inocua
e.w32(lv,vt); mobs={}; err={}
for i in u:
    f=e.u32(e.sy['g_create']+4*i)
    try: mobs[i]=e.call(f,lv)
    except Fault as x: err.setdefault(str(x)[:260],[]).append(i)
print('mobs criados',len(mobs)); 
for k,v in err.items(): print(v,k)

exec(open('g4.py').read().split('# fabrica')[0]); from fake import *
lv,vt,d,z=level(e); mobs={}; err={}
for i in u:
    f=e.u32(e.sy['g_create']+4*i)
    try: mobs[i]=e.call(f,lv)
    except Fault as x: err.setdefault(str(x)[:400],[]).append(i)
print('mobs criados',len(mobs))
for k,v in err.items(): print(v,k)

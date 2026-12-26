from g2 import *
def go(pe):
    e=start(pe) ; G=0x83cdc0f8; e.call(e.sy['h_creative_g'] if 'new' in pe else 0x82eba010); R=[]
    for k in range(17):
        a,b=e.u32(G+16*k),e.u32(G+16*k+4)
        for p in range(a,b,8):
            o=e.u32(p); it=e.i32(o+20); R.append((k,it,e.call(0x83378f80,o)))
    return R
A=go('pdb/Minecraft.Client.pe'); B=go('new.pe')
from collections import Counter
d=Counter(B)-Counter(A); print(len(A),len(B),len(d)); print(sorted(d)[:60]); print(sorted(d)[60:][-40:])

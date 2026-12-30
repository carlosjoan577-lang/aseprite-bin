import struct,bisect,collections
d=open('pdb/Minecraft.Client.pe','rb').read(); B=0x82000000
P=[]
for l in open('pdb/procs.txt'):
    p=l.rstrip().split(None,2)
    try:P.append((int(p[0],16),int(p[1]),p[2].split(' [')[0]))
    except:pass
P=sorted(set(P)); LO,HI=0x83c34218,0x83c37098
users=collections.defaultdict(list)
for va,n,nm in P:
    if not 0x82ba0000<=va<0x83b44000: continue
    code=struct.unpack_from('>%dI'%(n//4),d,va-B)
    if not any(w>>16&0x1f==0 and w>>26==15 and w&0xffff in(0x83c3,) for w in code): continue
    lis={}
    for i,w in enumerate(code):
        op=w>>26; D=w>>21&31; A=w>>16&31; im=w&0xffff; s=im-65536 if im&0x8000 else im
        if op==15 and A==0: lis[D]=(va+4*i,(im<<16)); continue
        if op in(14,)+tuple(range(32,56)) and A in lis:
            users[lis[A][0]].append((va+4*i,(lis[A][1]+s)&0xffffffff,op,nm))
        if op==14 or 32<=op<=35 or 40<=op<=43:
            lis.pop(D,None) if D in lis else None
        elif op==31 and (w>>1&1023) in (23,87,266,40,444,235,824,536,24): 
            x=w>>1&1023; t=A if x in(444,824,536,24) else D; lis.pop(t,None)
        elif op in(20,21,24,28): lis.pop(A,None)
ok=[];mix=[]
for l,u in users.items():
    s=[LO<=x[1]<HI for x in u]
    if any(s): (ok if all(s) else mix).append((l,u))
print(len(ok),len(mix)); 
for l,u in mix: print('MIX %x'%l,[('%x'%a,'%x'%t,o) for a,t,o,n in u],u[0][3][:50])
sl=sorted(x[0] for _,u in ok+mix for x in u if LO<=x[1]<HI); print(len(sl),[hex(x) for x in sorted(set(x[1]-LO for _,u in ok+mix for x in u if LO<=x[1]<HI))][:60])
import json; json.dump([l for l,_ in ok],open('slots_ok.json','w'))

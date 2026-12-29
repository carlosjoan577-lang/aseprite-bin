import struct,bisect,pickle,os
from work import W as D
class So:
    def __init__(s,p=D+'libil2cpp.so'):
        s.d=bytearray(open(p,'rb').read()); d=s.d
        phoff,=struct.unpack_from('<Q',d,32); n,=struct.unpack_from('<H',d,56); s.seg=[]; dyn=None
        for i in range(n):
            t,f,off,va,pa,fs,ms,al=struct.unpack_from('<IIQQQQQQ',d,phoff+56*i)
            if t==1: s.seg.append((va,off,fs,ms,f))
            if t==2: dyn=(off,fs)
        s.rel=0; T={}
        for o in range(dyn[0],dyn[0]+dyn[1],16):
            a,b=struct.unpack_from('<QQ',d,o)
            if a==0: break
            T[a]=b
        s.T=T
        if 7 in T:
            o=s.off(T[7])
            for i in range(T[8]//24):
                r,info,add=struct.unpack_from('<QQq',d,o+24*i)
                if info&0xffffffff==1027: struct.pack_into('<Q',d,s.off(r),add); s.rel+=1
    def off(s,va):
        for v,o,f,m,_ in s.seg:
            if v<=va<v+f: return va-v+o
        raise KeyError(hex(va))
    def va(s,off):
        for v,o,f,m,_ in s.seg:
            if o<=off<o+f: return off-o+v
    def u64(s,va): return struct.unpack_from('<Q',s.d,s.off(va))[0]
    def u32(s,va): return struct.unpack_from('<I',s.d,s.off(va))[0]
    def cstr(s,va): o=s.off(va); return s.d[o:s.d.index(0,o)].decode('latin1')
if __name__=='__main__':
    so=So(); print([(hex(a),hex(b),hex(c),hex(m),f) for a,b,c,m,f in so.seg],so.rel,{hex(k):hex(v) for k,v in so.T.items()})
    i=so.d.find(b'Assembly-CSharp.dll\0'); va=so.va(i); print(hex(va))
    p=struct.pack('<Q',va); j=so.d.find(p)
    while j>=0:
        v=so.va(j); print(hex(v),[hex(so.u64(v+8*k)) for k in range(6)]); j=so.d.find(p,j+1)

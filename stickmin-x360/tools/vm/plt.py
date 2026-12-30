# names of the native imports behind the PLT stubs of libil2cpp.so
import struct
from gen import so
def names():
    d=so.d; shoff=struct.unpack_from('<Q',d,0x28)[0]
    # dynamic section
    ph=struct.unpack_from('<Q',d,0x20)[0]; n=struct.unpack_from('<H',d,0x38)[0]; dyn=None
    for i in range(n):
        t,f,off,va,_,fs,ms,_=struct.unpack_from('<IIQQQQQQ',d,ph+56*i)
        if t==2: dyn=(off,fs)
    T={}
    for i in range(dyn[1]//16):
        t,v=struct.unpack_from('<qQ',d,dyn[0]+16*i)
        if t==0: break
        T[t]=v
    st,sy=so.off(T[5]),so.off(T[6]); rel=so.off(T[23]); nr=T[2]//24; got={}
    for i in range(nr):
        o,inf,_=struct.unpack_from('<QQq',d,rel+24*i); nm=struct.unpack_from('<I',d,sy+24*(inf>>32))[0]
        got[o]=bytes(d[st+nm:bytes(d[st+nm:st+nm+200]).index(b'\0')+st+nm]).decode()
    out={}; a=0x3df62d0
    for k in range((0x3df8670-a)//16):
        p=a+16*k; w=struct.unpack_from('<4I',d,so.off(p))
        if w[0]&0x9f00001f==0x90000010 and w[1]&0xffc003ff==0xf9400211:
            im=((w[0]>>5&0x7ffff)<<2)|(w[0]>>29&3); im-=(1<<21) if im>>20 else 0
            g=(p&~0xfff)+(im<<12)+((w[1]>>10&0xfff)*8)
            if g in got: out[p]=got[g]
    return out
if __name__=='__main__': r=names(); print(len(r),sorted(r.values())[:400])

# generic method pointers -> names; fixes the generic-inst table used by il2.usage
import il2
from il2 import *
il2.GINST_OK=0x3e6bba8
def inst(i):
    if i<0: return ''
    p=so.u64(0x3e6bba8+8*i); n=so.u64(p); a=so.u64(p+8); return '<'+','.join(tyva(so.u64(a+8*j))[0] for j in range(n))+'>'
def instargs(i):
    if i<0: return []
    p=so.u64(0x3e6bba8+8*i); n=so.u64(p); a=so.u64(p+8); return [tyva(so.u64(a+8*j)) for j in range(n)]
def spec(i): return struct.unpack_from('<iii',so.d,so.off(SPEC+12*i))
def specname(i): m,c,k=spec(i); return types[midx[m]['t']]['n'].split('`')[0]+inst(c)+'.'+midx[m]['n']+inst(k)
if __name__=='__main__':
    for v in range(0x3dfc6c0,0x3dfc760,8): print(hex(v),hex(so.u64(v)))
    print([struct.unpack_from('<4i',so.d,so.off(0xb13d80+16*i)) for i in range(3)])

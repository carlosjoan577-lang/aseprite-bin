import struct,bisect,re,sys
from elf import So,D
import capstone
from capstone.arm64 import *
from capstone import arm64_const as K
so=So()
b=open(D+'apk/assets/bin/Data/Managed/Metadata/global-metadata.dat','rb').read()
h=struct.unpack_from('<64I',b,0)
N=['strLit','strLitData','string','events','properties','methods','paramDef','fieldDef','fpData','fieldMarsh','params','fields','genPar','genParCon','genCon','nested','interfaces','vtable','ifaceOff','types','images','assemblies']
s={n:(h[2+2*i],h[3+2*i]) for i,n in enumerate(N)}
def S(i): e=b.index(b'\0',s['string'][0]+i); return b[s['string'][0]+i:e].decode('utf8','replace')
def lit(i): n,o=struct.unpack_from('<II',b,s['strLit'][0]+8*i); return b[s['strLitData'][0]+o:s['strLitData'][0]+o+n].decode('utf8','replace')
MR=0x3f00db0-12*8
TYPES=so.u64(MR+7*8+8*2) if 0 else 0x3f2b7d0; NT=0x7ee8; SPEC=0xa1ee30; FO=0x3ff16d0; GINST=0x3e6bba8
types=[]
for i in range(s['types'][1]//88):
    o=s['types'][0]+i*88; v=struct.unpack_from('<16i',b,o); c=struct.unpack_from('<8H',b,o+64)
    types.append(dict(i=i,n=S(v[0]),ns=S(v[1]),byval=v[2],decl=v[3],parent=v[4],fs=v[8],ms=v[9],nm=c[0],nf=c[2],token=struct.unpack_from('<I',b,o+84)[0],bits=struct.unpack_from('<I',b,o+80)[0]))
def full(i):
    t=types[i]; return (t['ns']+'.' if t['ns'] else '')+t['n']
PRIM={1:'void',2:'bool',3:'char',4:'sbyte',5:'byte',6:'short',7:'ushort',8:'int',9:'uint',10:'long',11:'ulong',12:'float',13:'double',14:'string',0x18:'IntPtr',0x1c:'object',0x16:'typedref'}
def tyva(va):
    data,at,ty,fl=struct.unpack_from('<QHBB',so.d,so.off(va))
    if ty in PRIM: return PRIM[ty],None
    if ty in(0x11,0x12): return types[data]['n'],data
    if ty==0x1d: e,ix=tyva(data); return e+'[]',('arr',ix,e)
    if ty==0x15:
        t0=so.u64(data); n,ix=tyva(t0); inst=so.u64(data+8); k=so.u64(inst); arr=so.u64(inst+8)
        args=[tyva(so.u64(arr+8*j)) for j in range(k)]
        return n.split('`')[0]+'<'+','.join(a[0] for a in args)+'>',('gen',ix,[a for a in args])
    if ty in(0x13,0x1e): return 'T%d'%data,None
    return 'ty%x'%ty,None
def ty(i): return tyva(so.u64(TYPES+8*i)) if 0<=i<NT else ('?',None)
mods={}
for k in range(96):
    m=so.u64(0x401dff0+8*k); mods[so.cstr(so.u64(m))]=(so.u64(m+8),so.u64(m+16))
BAD=[];meth=[]; addr={}; byname={}
io,isz=s['images']
for i in range(isz//40):
    r=struct.unpack_from('<10i',b,io+40*i); im=S(r[0]); cnt,ptr=mods.get(im,(0,0))
    for t in range(r[2],r[2]+r[3]):
        T=types[t]; T['img']=im
        for m in range(T['ms'],T['ms']+T['nm']):
            nm,dt,rt,rp,ps,gc,tok,fl,ifl,sl,pc=struct.unpack_from('<iiiiiiIHHHH',b,s['methods'][0]+36*m)
            rid=(tok&0xffffff)-1
            if rid>=cnt: BAD.append((im,rid,cnt)); a=0
            else:
                try: a=so.u64(ptr+8*rid) if ptr else 0
                except KeyError: a=0  # .bss: module without native bodies
            M=dict(i=m,t=t,n=S(nm),ret=rt,ps=ps,pc=pc,static=bool(fl&0x10),a=a,slot=sl,virt=bool(fl&0x40)); byname.setdefault((full(t),M['n']),[]).append(M)
            meth.append(M)
            if a: addr.setdefault(a,[]).append(M)
midx={m['i']:m for m in meth}
A=sorted(addr)
def mname(m): return types[m['t']]['n']+'.'+m['n']
def params(m):
    out=[]
    for k in range(m['pc']):
        n,tok,ti=struct.unpack_from('<iIi',b,s['params'][0]+12*(m['ps']+k)); out.append((S(n),)+ty(ti))
    return out
_f={}
def fields(t):
    if t in _f: return _f[t]
    T=types[t]; o=so.u64(FO+8*t); R=[]
    for k in range(T['nf']):
        n,ti,tok=struct.unpack_from('<iiI',b,s['fields'][0]+12*(T['fs']+k)); off=struct.unpack_from('<i',so.d,so.off(o)+4*k)[0] if o else -1
        at=struct.unpack_from('<QH',so.d,so.off(so.u64(TYPES+8*ti)))[1]
        R.append((off,S(n),bool(at&0x10),bool(at&0x40))+ty(ti))
    if T['n'].startswith('DailyRewardsCore'):   # generic base: the runtime lays it out after MonoBehaviour
        at=0x20; Z=[]
        for f in R:
            if f[2]: Z.append(f); continue
            z={'bool':1,'int':4}.get(f[4],8); at=(at+z-1)&-z; Z.append((at,)+f[1:]); at+=z
        R=Z
    _f[t]=R; return R
def cls(ix):
    while isinstance(ix,tuple): 
        if ix[0]=='gen': ix=ix[1]
        else: return None
    return ix
def field(ix,off,static=False):
    ix=cls(ix)
    while ix is not None:
        for f in fields(ix):
            if f[2]==static and not f[3] and f[0]==off: return f
        if static: return None
        ix=cls(ty(types[ix]['parent'])[1]) if types[ix]['parent']>=0 else None
    return None
def usage(va):
    try: v=so.u64(va)
    except KeyError: return None
    if not v&1 or v>>32: return None
    k=v>>29; i=(v&0x1fffffff)>>1
    try:
        if k==1: x=ty(i); return ('type',x[0],x[1])
        if k==2: x=ty(i); return ('typeof',x[0],x[1])
        if k==3: return ('method',mname(midx[i]),i)
        if k==5: return ('str',lit(i),i)
        if k==6:
            md,ci,mi=struct.unpack_from('<iii',so.d,so.off(SPEC+12*i)); r=mname(midx[md])
            if mi>=0:
                inst=so.u64(0x3e6bba8+8*mi); n=so.u64(inst); arr=so.u64(inst+8); r+='<'+','.join(tyva(so.u64(arr+8*j))[0] for j in range(n))+'>'
            return ('method',r,md)
        if k==4: 
            ti,fi=struct.unpack_from('<ii',b,h[2+2*22]+8*i); return ('field',ty(ti)[0]+'#%d'%fi,None)
    except Exception as e: return ('?%d'%k,str(i),None)
if __name__=='__main__':
    0 and print(len(meth),len(A),mods['Assembly-CSharp.dll'])
    for t in types:
        if t['n'] in sys.argv[1:]:
            print('==',full(t['i']),':',ty(t['parent'])[0])
            for f in fields(t['i']): print('  %4d %s%s %s'%(f[0],'static ' if f[2] else '',f[4],f[1]))
            for m in range(t['ms'],t['ms']+t['nm']):
                m=midx[m]; e=A[bisect.bisect(A,m['a'])] if m['a'] else 0
                print('  %x +%d %s %s(%s)'%(m['a'],e-m['a'],ty(m['ret'])[0],m['n'],', '.join(p[1]+' '+p[0] for p in params(m))))

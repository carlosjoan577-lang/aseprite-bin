import sys,struct,time; sys.path.insert(0,'/home/user/aseprite-bin/ccmod-tools/inject')
from emu import *
import bisect
KERN={}
def boot(pe='pdb/Minecraft.Client.pe'):
    e=Emu('./ppc.so',pe,'pdb/procs.txt'); by={}
    for a,n,s in e.names: by.setdefault(s,a)
    e.by=by
    S=lambda n,f: e.stub(by[n],f)
    def realloc(s):
        o,n=s.r(3),s.r(4); q=s.alloc(n)
        if o: s.wr(q,s.rd(o,min(n,s.sizes.get(o,0))))
        return q
    def calloc(s): n=s.r(3)*s.r(4); q=s.alloc(n); s.wr(q,b'\0'*n); return q
    S('malloc',lambda s:s.alloc(max(1,s.r(3)))); S('free',lambda s:None); 
    for n,f in (('realloc',realloc),('calloc',calloc),('_calloc_crt',calloc),('_malloc_crt',lambda s:s.alloc(max(1,s.r(3)))),('_realloc_crt',realloc),('_msize',lambda s:s.sizes.get(s.r(3),0))):
        if n in by: S(n,f)
    e.stub(0x83244530,lambda s:s.alloc(max(1,s.r(3)))); e.stub(0x83244888,lambda s:s.alloc(max(1,s.r(3))))
    for a in (0x83a9a8c8,0x83a9ae48): e.stub(a,lambda s:None)
    tls={}; tn=[0]
    def talloc(s): tn[0]+=1; return tn[0]
    for n in ('TlsAlloc','KeTlsAlloc'):
        if n in by: S(n,talloc)
    e.tls=tls
    def tl2(s): tn[0]+=1; return tn[0]
    e.tl2=tl2
    e.stub(0x83b42f84,lambda s:tls.get(s.r(3),0))
    def tset(s): tls[s.r(3)]=s.r(4); return 1
    for n in ('TlsSetValue','KeTlsSetValue'):
        if n in by: S(n,tset)
    ptd=e.alloc(0x400); e.wr(ptd,b'\0'*0x400)
    for n in ('_getptd','_getptd_noexit'):
        if n in by: S(n,lambda s:ptd)
    for n in ('_lock','_unlock','atexit','_onexit','_mtinit','_mtinitlocks','OutputDebugStringA','OutputDebugStringW','EnterCriticalSection','LeaveCriticalSection','InitializeCriticalSection'):
        if n in by: S(n,lambda s:0)
    e.stub(0x82e48248,lambda s:0); e.stub(0x83b42f94,lambda s:0); e.stub(0x83b42fa4,lambda s:0)
    def xset(s): s.wr(s.r(3),bytes([s.r(4)&255])*s.r(5)); return s.r(3)
    e.w32(0x100bd-0xbd,0) if 0 else None; S('GetTickCount',lambda s:1234); S('XMemSet',xset); S('XMemAlloc',lambda s:s.alloc(max(1,s.r(3)))); S('XMemFree',lambda s:0)
    S('LFAlloc',lambda s:s.alloc(max(1,s.r(4) if s.r(3)>0x1000000 else s.r(3))))
    if 'XPhysicalAllocEx' in by: S('XPhysicalAllocEx',lambda s:s.alloc(max(1,s.r(3))))
    return e
def table(e,a,b,log=0):
    n=0;bad=[]
    for p in range(a,b,4):
        f=e.u32(p)
        if f in (0,0xffffffff): continue
        try: e.call(f); n+=1
        except Fault as x: bad.append((e.name(f),str(x)))
    return n,bad
STATIC=['Packet','MaterialColor','Material','Tile']
def imports(e):
    e.stub(0x83b42f64,e.tl2)
    e.stub(0x83b42f74,lambda s:(e.tls.__setitem__(s.r(3),s.r(4)),1)[1])
    n=0
    for a in range(0x83b42c00,0x83b44000,4):
        w=e.u32(a)
        if w>>16 in (0x0100,0x0101) and e.u32(a+4)>>16 in (0x0200,0x0201):
            if a not in e.stubs: e.stub(a,lambda s:0); n+=1
    return n
def live(pe='pdb/Minecraft.Client.pe',quiet=True):
    e=boot(pe); imports(e)
    r1=table(e,0x83b511e0,0x83b511f0); r2=table(e,0x83b50010,0x83b511dc)
    e.initbad=r1[1]+r2[1]
    for a,n,x in e.names:
        if x.endswith('::CreateNewThreadStorage') :
            try: e.call(a,*( [0x100000] if 'Tesselator' in x else []))
            except Fault as f: e.initbad.append((x,str(f)))
    e.stub(0x82f9e1d0,lambda s:0) if 0x82f9e1d0 in e.by.values() else None
    return e

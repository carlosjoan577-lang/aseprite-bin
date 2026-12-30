# Runs the game's own AArch64 code against a Python model of the Unity objects of a scene.
import sys,struct,math,collections
from gen import *
from strs import STR
from scene import Scene,A as DB,ext
from unicorn import *
from unicorn.arm64_const import *
XR=[UC_ARM64_REG_X0+i for i in range(29)]+[UC_ARM64_REG_X29,UC_ARM64_REG_X30]
SR=[UC_ARM64_REG_S0+i for i in range(32)]; DR=[UC_ARM64_REG_D0+i for i in range(32)]; QR=[UC_ARM64_REG_Q0+i for i in range(32)]
HFA={'Vector2':2,'Vector3':3,'Vector4':4,'Color':4,'Quaternion':4,'Rect':4}
SZ={'bool':1,'char':2,'sbyte':1,'byte':1,'short':2,'ushort':2,'int':4,'uint':4,'long':8,'ulong':8,'float':4,'double':8}
FM={'bool':'<B','char':'<H','sbyte':'<b','byte':'<B','short':'<h','ushort':'<H','int':'<i','uint':'<I','long':'<q','ulong':'<Q','float':'<f','double':'<d'}
vt_base=s['vtable'][0]
tdef=[struct.unpack_from('<16i8H',b,s['types'][0]+i*88) for i in range(len(types))]
tname={}
for t in sorted(types,key=lambda t:t['decl']>=0): tname.setdefault(full(t['i']),t['i'])   # nested types may share a name with a top level one
gmp={}  # generic pointer -> list of spec
for i in range(0x1130e):
    si,mi,_,_=struct.unpack_from('<4i',so.d,so.off(0xb13d80+16*i))
    if 0<=mi<0x11270: gmp.setdefault(so.u64(0x3e779e0+8*mi),[]).append(si)
shared={}  # generic method -> code of the instance shared by reference types
for a_,l_ in gmp.items():
    for si_ in l_:
        i_,c_,m_=spec(si_)
        if all(x_[0]=='object' for x_ in (instargs(c_) or [])+(instargs(m_) or [])): shared.setdefault(i_,a_)
def isvalue(ti): return tyval.get(ti) if ti in tyval else tyval.setdefault(ti,types[ti]['bits']&1==1)
tyval={}
def isenum(ti): return types[ti]['bits']>>1&1==1
class Halt(Exception): pass
class Obj: pass
class Emu:
    def __init__(e):
        u=e.u=Uc(UC_ARCH_ARM64,UC_MODE_ARM); u.mem_map(0,0x4400000)
        for va,off,fs,ms,f in so.seg: u.mem_write(va,bytes(so.d[off:off+fs]))
        e.HEAP=0x10000000; u.mem_map(e.HEAP,0x20000000); e.hp=e.HEAP+0x1000
        e.STK=0x70000000; u.mem_map(e.STK,0x400000); e.TRAP=0x60000000; u.mem_map(e.TRAP,0x1000); u.mem_write(e.TRAP,b'\x01\x00\x00\xd4'*64)
        e.TLS=0x61000000; u.mem_map(e.TLS,0x10000); u.reg_write(UC_ARM64_REG_TPIDR_EL0,e.TLS+0x1000)
        e.klass={}; e.kinfo={}; e.strs={}; e.meth={}; e.objs={}; e.H={}; e.stack=[]; e.ctored=set(); e.unk=collections.Counter(); e.trace=[]; e.gch=[]
        e.svc={}; e.last_bb=collections.deque(maxlen=9)
        u.hook_add(UC_HOOK_BLOCK,lambda u,a,sz,_:e.last_bb.append(a))
        u.hook_add(UC_HOOK_INTR,e.intr); u.hook_add(UC_HOOK_MEM_INVALID,e.bad)
    # memory
    def alloc(e,n):
        
        if n<0 or n>0x800000: raise Halt('alloc %d at %s'%(n,e.bt()))
        p=e.hp; e.hp=(p+n+15)&~15; return p
    def rd(e,a,f): return struct.unpack(f,e.u.mem_read(a,struct.calcsize(f)))[0]
    def wr(e,a,f,v): e.u.mem_write(a,struct.pack(f,v))
    def q(e,a): return e.rd(a,'<Q')
    def wq(e,a,v): e.wr(a,'<Q',v)
    def bad(e,u,acc,addr,size,val,_):
        pc=u.reg_read(UC_ARM64_REG_PC); e.err='mem %x @%s'%(addr,e.where(pc)); return False
    def where(e,pc):
        if pc<0x1840000: return 'rt %x'%pc
        i=bisect.bisect(e.code,pc)-1; a=e.code[i]
        n=mname(addr[a][0]) if a in addr else 'gen:'+specname(gmp[a][0]) if a in gmp else '?'
        return '%x %s+%x'%(pc,n,pc-a)
    code=sorted(set(A)|set(gmp))
    # classes
    def kl(e,key):
        """key: ('t',typeidx) | ('arr',elemname,typeinfo) | ('gen',name)"""
        if key in e.klass: return e.klass[key]
        ti=key[1] if key[0]=='t' else key[2] if key[0]=='gen' else tname['System.Array']
        nv=tdef[ti][16+5] if ti is not None else 0
        k=e.alloc(0x138+16*max(nv,4)+64); e.klass[key]=k; e.kinfo[k]=key
        e.wr(k+0xe0,'<I',0 if key[0]=='t' and (full(ti),'.cctor') in byname else 1)
        e.wq(k+0xb8,e.alloc(e.statsize(ti)))
        for sl in range(nv):
            v=struct.unpack_from('<I',b,vt_base+4*(tdef[ti][14]+sl))[0]
            if not v: continue
            kind=v>>29; i=(v&0x1fffffff)>>1; sp_=None
            if kind==6: sp_=i; i=spec(i)[0]
            m=midx[i]
            if sp_ is not None and not m['a'] and i in shared:
                e.wq(k+0x138+16*sl,shared[i]); e.wq(k+0x140+16*sl,e.mi(('s',sp_))); continue
            if m['a']: e.wq(k+0x138+16*sl,m['a']); e.wq(k+0x140+16*sl,e.mi(('m',i)))
            else: e.wq(k+0x138+16*sl,e.trap(('abs',mname(m))))
        nio=tdef[ti][16+7] if ti is not None else 0
        if nio:
            io=e.alloc(16*nio); e.wq(k+0xb0,io); e.wr(k+0x12e,'<H',nio)
            for j in range(nio):
                it,of=struct.unpack_from('<ii',b,s['ifaceOff'][0]+8*(tdef[ti][15]+j)); e.wq(io+16*j,e.klty(so.u64(TYPES+8*it))); e.wr(io+16*j+8,'<i',of)
        # hierarchy
        chain=[]; t=ti
        while t is not None: chain.append(t); p=tdef[t][4]; t=cls(ty(p)[1]) if p>=0 else None
        chain=chain[::-1]; h=e.alloc(8*len(chain)+8)
        e.wq(k+0xc8,h); e.wr(k+0x130,'<B',len(chain))
        for j,c in enumerate(chain): e.wq(h+8*j,k if c==ti else e.kl(('t',c)))
        return k
    def statsize(e,ti):
        if ti is None: return 16
        try: return max([f[0] for f in fields(ti) if f[2] and f[0]>0]+[0])+64
        except Exception: return 256
    def isize(e,ti):
        n=16; t=ti
        while t is not None:
            for f in fields(t):
                if not f[2]: n=max(n,f[0]+e.fsize(f[4],f[5]))
            p=tdef[t][4]; t=cls(ty(p)[1]) if p>=0 else None
        return n
    def fsize(e,n,ix):
        if n in SZ: return SZ[n]
        ti=cls(ix)
        if isinstance(ix,int) and isvalue(ix):
            fs=[f for f in fields(ix) if not f[2]]; return max([f[0]-16+e.fsize(f[4],f[5]) for f in fs]+[1])
        return 8
    def klty(e,va):
        n,ix=tyva(va)
        if isinstance(ix,tuple) and ix[0]=='arr': return e.kl(('arr',ix[2],ix[1]))
        if isinstance(ix,tuple): return e.kl(('gen',n,ix[1]))
        if ix is None:
            m={'string':'System.String','object':'System.Object','int':'System.Int32','float':'System.Single','bool':'System.Boolean','char':'System.Char','byte':'System.Byte','long':'System.Int64','double':'System.Double','uint':'System.UInt32','IntPtr':'System.IntPtr','void':'System.Void'}
            return e.kl(('t',tname[m[n]])) if n in m else e.kl(('gen',n,None))
        return e.kl(('t',ix))
    def mi(e,key):
        if key not in e.meth:
            p=e.alloc(0x60); e.meth[key]=p; e.objs[p]=('MI',key)
            if key[0]=='m': i=key[1]; m=midx[i]; e.wq(p,m['a'] or 0); e.wq(p+8,m['a'] or 0)
            else:
                f=[a for a,l in gmp.items() if key[1] in l]; m=midx[spec(key[1])[0]]; e.wq(p,f[0] if f else m['a']); e.wq(p+8,f[0] if f else m['a'])
            e.wq(p+0x20,0)
        return e.meth[key]
    def new(e,ti,size=None,key=None):
        k=e.kl(key or ('t',ti)); p=e.alloc(size or e.isize(ti)); e.wq(p,k); return p
    def S(e,st):
        if st is None: return 0
        d=st.encode('utf-16-le'); p=e.new(tname['System.String'],0x18+len(d)); e.wr(p+16,'<i',len(d)//2); e.u.mem_write(p+20,d+b'\0\0'); return p
    def str(e,p):
        if not p: return None
        n=e.rd(p+16,'<i'); return e.u.mem_read(p+20,2*n).decode('utf-16-le','replace')
    def arr(e,name,ix,n):
        sz=e.fsize(name,ix); p=e.alloc(32+sz*n+8); e.wq(p,e.kl(('arr',name,ix))); e.wq(p+24,n); return p
    def tyof(e,p):
        """type index of an object"""
        k=e.kinfo.get(e.q(p)); return k[1] if k and k[0]=='t' else None
    def tn(e,p): k=e.kinfo.get(e.q(p)); return full(k[1]) if k[0]=='t' else k[1]
    # traps
    def trap(e,key):
        if key not in e.svc:
            n=len(e.svc)+4; a=e.TRAP+4*n
            if n>=1000: raise Halt('traps')
            e.u.mem_write(a,b'\x01\x00\x00\xd4'); e.svc[key]=a; e.H[a]=key
        return e.svc[key]
    def patch(e,a,fn):
        e.u.mem_write(a,b'\x01\x00\x00\xd4'); e.H[a]=fn
    def ret(e,v=None):
        if v is not None: e.u.reg_write(UC_ARM64_REG_X0,v&(2**64-1))
        e.u.reg_write(UC_ARM64_REG_PC,e.u.reg_read(UC_ARM64_REG_X30))
    def x(e,i): return e.u.reg_read(XR[i])
    def sf(e,i): return struct.unpack('<f',struct.pack('<I',e.u.reg_read(SR[i])))[0]
    def wsf(e,i,v): e.u.reg_write(SR[i],struct.unpack('<I',struct.pack('<f',v))[0])
    def save(e): return [e.u.reg_read(r) for r in XR]+[e.u.reg_read(UC_ARM64_REG_SP)]+[e.u.reg_read(r) for r in QR]
    def restore(e,c):
        for r,v in zip(XR+[UC_ARM64_REG_SP]+QR,c): e.u.reg_write(r,v)
    def later(e,fn,xs,cont,fs=()):
        """from inside a trap: run fn(xs), then cont(); the trapped caller continues after cont()"""
        c=e.save(); e.stack.append((c,cont)); 
        for i in range(8): e.u.reg_write(XR[i],xs[i] if i<len(xs) else 0)
        for i,f in enumerate(fs): e.wsf(i,f)
        e.u.reg_write(UC_ARM64_REG_X30,e.TRAP); e.u.reg_write(UC_ARM64_REG_SP,c[31]-256); e.u.reg_write(UC_ARM64_REG_PC,fn)
    def intr(e,u,no,_):
        pc=u.reg_read(UC_ARM64_REG_PC)-4
        if pc not in e.H and pc+4 in e.H and no!=2: pc+=4
        try:
            if pc==e.TRAP:
                r=e.x(0); f=[e.sf(i) for i in range(4)]; c,k=e.stack.pop(); e.restore(c); k(r,f) if k else None; return
            if pc==e.TRAP+4: u.emu_stop(); return
            h=e.H.get(pc)
            if h is None: raise Halt('svc? %d %s'%(no,e.where(pc)))
            if isinstance(h,tuple): raise Halt('unimplemented %s from %s'%(h,e.where(e.x(30))))
            h()
        except Exception as ex:
            import traceback
            e.err=str(ex) if isinstance(ex,Halt) else traceback.format_exc(); u.emu_stop()
    def call(e,fn,xs=(),fs=(),limit=60_000_000):
        e.err=None; sp=e.STK+0x3f0000; depth=len(e.stack)
        for i in range(8): e.u.reg_write(XR[i],xs[i] if i<len(xs) else 0)
        for i,f in enumerate(fs): e.wsf(i,f)
        e.u.reg_write(UC_ARM64_REG_X30,e.TRAP+4); e.u.reg_write(UC_ARM64_REG_SP,sp)
        try: e.u.emu_start(fn,0,count=limit)
        except UcError as x: e.err=(e.err or '')+' uc:%s at %s lr %s'%(x,e.where(e.u.reg_read(UC_ARM64_REG_PC)),e.where(e.x(30)))
        if e.u.reg_read(UC_ARM64_REG_PC) not in(e.TRAP+4,e.TRAP+8) and not e.err: e.err='count limit at '+e.where(e.u.reg_read(UC_ARM64_REG_PC))
        if e.err: del e.stack[depth:]; raise Halt(e.err+'\n  bt '+e.bt()+'\n  bb '+' '.join('%x'%a for a in e.last_bb))
        return e.x(0)
    def bt(e):
        out=[e.where(e.x(30)-4)]; fp=e.x(29); sp=e.u.reg_read(UC_ARM64_REG_SP); out.append(e.where(e.x(30)))
        for a in range(sp,min(sp+0x600,e.STK+0x3f0000),8):
            v=e.q(a)
            if 0x1760000<v<0x3e00000 and e.u.mem_read(v-4,4)[3]&0xfc in(0x94,0x97&0xfc): out.append(e.where(v-4))
        return ' <- '.join(out[:9])
    # runtime helpers
    def runtime(e):
        P=e.patch
        def init():
            sl=e.x(0); v=e.q(sl)
            if v&1 and not v>>32: e.wq(sl,e.resolve(sl,v))
            e.ret()
        P(0x3df62e0,lambda:(_ for _ in ()).throw(Halt('native library call at '+e.bt())))
        P(0x1771f70,init); P(0x1771f1c,e.ret)
        def cinit(): e.classinit(e.x(0),e.ret)
        P(0x17720a4,cinit)
        def onew():
            k=e.x(0); key=e.kinfo[k]; ti=key[1] if key[0]=='t' else key[2]
            e.classinit(k,lambda: e.ret(e.new(ti,key=key,size=max(0x60,e.isize(ti)))))
        P(0x17721b8,onew)
        def boom(n):
            def f(): raise Halt('%s at %s'%(n,e.bt()))
            return f
        P(0x17721c0,boom('NullReference')); P(0x17721c8,boom('IndexOutOfRange'))
        def anew():
            key=e.kinfo[e.x(0)]; e.ret(e.arr(key[1],key[2],e.x(1)&0xffffffff))
        P(0x1772014,anew)
    def classinit(e,k,cont):
        key=e.kinfo[k]
        if key[0]!='t' or k in e.ctored: e.wr(k+0xe0,'<I',1); return cont()
        e.ctored.add(k); e.wr(k+0xe0,'<I',1)
        cc=byname.get((full(key[1]),'.cctor'))
        if cc and cc[0]['a'] and cc[0]['a'] not in e.H and (types[key[1]].get('img') in('Assembly-CSharp.dll','mscorlib.dll') or types[key[1]]['n'] in('Vector2','Vector3','Vector4','Quaternion','Color')) and not (full(key[1]).startswith('<Priv')): e.later(cc[0]['a'],[0],lambda r,f:cont())
        else: cont()
    def resolve(e,sl,v):
        kind=v>>29; i=(v&0x1fffffff)>>1
        if kind==1: return e.klty(so.u64(TYPES+8*i))
        if kind==2: p=e.alloc(16); e.objs[p]=('TYPE',tyva(so.u64(TYPES+8*i))); e.wq(p,so.u64(TYPES+8*i)); return p
        if kind==3: return e.mi(('m',i))
        if kind==5:
            if i not in e.strs: e.strs[i]=e.S(lit(i))
            return e.strs[i]
        if kind==6: return e.mi(('s',i))
        return e.alloc(64)
    # generic binding of Python handlers to managed methods
    def bind(e,name,fn,sig=None):
        c,n=name.rsplit('.',1); hits=[m for (fc,mn),l in byname.items() if mn==n and fc.rsplit('.',1)[-1]==c for m in l if m['a'] and (sig is None or [p[1] for p in params(m)]==sig)]
        if not hits: raise KeyError(name)
        for m in hits: e.bindm(m,fn)
    def args(e,m):
        xi=si=0; out=[]
        if not m['static']: out.append(e.x(0)); xi=1
        for n,tn,ix in params(m):
            if tn=='float': out.append(e.sf(si)); si+=1
            elif tn=='double': out.append(struct.unpack('<d',struct.pack('<Q',e.u.reg_read(DR[si])))[0]); si+=1
            elif tn in HFA and isinstance(ix,int): out.append([e.sf(si+k) for k in range(HFA[tn])]); si+=HFA[tn]
            elif tn=='string': out.append(e.str(e.x(xi))); xi+=1
            elif tn=='int' or isinstance(ix,int) and isenum(ix): v=e.x(xi)&0xffffffff; out.append(v-(1<<32) if v>>31 else v); xi+=1
            elif tn=='bool': out.append(bool(e.x(xi)&1)); xi+=1
            else: out.append(e.x(xi)); xi+=1
        e.last=xi
        return out
    def give(e,rt,r):
        if rt=='void' or r is None: return e.ret()
        if rt=='float': e.wsf(0,r); return e.ret()
        if rt=='string': return e.ret(e.S(r))
        if rt in HFA:
            for i,v in enumerate(r): e.wsf(i,v)
            return e.ret()
        e.ret(int(r))
    def bindm(e,m,fn):
        rt=ty(m['ret'])[0]
        def h():
            a=e.args(m); r=fn(*a)
            if r is NotImplemented: return
            e.give(rt,r)
        e.patch(m['a'],h)

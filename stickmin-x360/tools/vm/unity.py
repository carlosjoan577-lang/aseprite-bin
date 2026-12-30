import sys,os
from emu import *
NATIVE={'Assembly-CSharp.dll','mscorlib.dll','System.dll','System.Core.dll','Assembly-CSharp-firstpass.dll'}
NCLS={'Vector2','Vector3','Vector4','Color','Color32','Quaternion','Mathf','Rect','WaitForSeconds','WaitForSecondsRealtime','Matrix4x4','WaitUntil','WaitWhile'}
SKIP={'PlayfabManager','S_FirebaseAnalytics','ConsentManager','ATTRequest','MyNetworkManager','CustomNetworkDiscovery','KcpTransport','NetworkMenuController','RemoveAds','CodelessIAPButton','quitMenuTweening_'}
def sn(n): return n.rsplit('.',1)[-1].split('`')[0]
class U(Emu):
    def __init__(e,scene='level1',prefs=None,verbose=False):
        super().__init__(); e.runtime(); e.s=Scene(scene); e.F=scene; e.t=0.0; e.frame=0; e.prefs=dict(prefs or {}); e.v=verbose
        e.obj={}; e.pid={}; e.data={}; e.go=e.s.go; e.sched=[]; e.co=[]; e.tw=[]; e.dead=set(); e.started=set(); e.awoken=set(); e.log=[]; e.miss=collections.Counter(); e.listen={}; e.warn=collections.Counter()
        e.next=-1; e.actv=[]
        for g,d in e.go.items(): d['act']=bool(d['m_IsActive'])
        # everything outside game code is modelled, not executed
        for a,ms in addr.items():
            if any(types[m['t']]['img'] in NATIVE or types[m['t']]['n'] in NCLS for m in ms): continue
            m=ms[0]; e.u.mem_write(a,b'\x01\x00\x00\xd4'); e.H[a]=e.dflt(m)
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]
            if types[m['t']]['img'] in NATIVE or types[m['t']]['n'] in NCLS: continue
            e.u.mem_write(a,b'\x01\x00\x00\xd4'); e.H[a]=e.dflt(m)
        for a,v in STR.items():
            if a in e.H: continue
            e.u.mem_write(a,b'\x01\x00\x00\xd4'); e.H[a]=e.const(v)
        e.libc(); e.setup(); e.corelib(); e.singletons()
    def dflt(e,m):
        def h():
            n=mname(m)
            if n not in e.miss: e.miss[n]=0
            e.miss[n]+=1; rt=ty(m['ret'])[0]
            if rt=='float': e.wsf(0,0.0)
            if rt in HFA:
                for i in range(HFA[rt]): e.wsf(i,0.0)
            e.ret(0)
        return h
    def const(e,v):
        c=[0]
        def h():
            if not c[0]: c[0]=e.S(v)
            e.ret(c[0])
        return h
    def corelib(e):
        # delegates
        def dctor(m):
            def h():
                d,t,mt=e.x(0),e.x(1),e.x(2); e.wq(d+0x20,t); e.wq(d+0x28,mt); e.wq(d+0x10,e.q(mt)); e.wq(d+0x18,e.TRAP+0xF00); e.wq(d+0x40,d); e.ret()   # compiled code calls [d+18]([d+40],args)
            return h
        def dinv(m):
            def h():
                d=e.x(0); xs=[e.x(i) for i in range(1,8)]; mt=e.q(d+0x28); k=e.objs.get(mt); st=False
                if k: st=midx[k[1][1] if k[1][0]=='m' else spec(k[1][1])[0]]['static']
                e.later(e.q(mt),(xs if st else [e.q(d+0x20)]+xs),lambda r,f:e.ret(r),[e.sf(i) for i in range(4)])
            return h
        e.patch(e.TRAP+0xF00,dinv(None))
        def isinst():
            o,k=e.x(0),e.x(1)
            if not o or not k or e.q(o)==k: return e.ret(o)
            a,b=e.kinfo.get(e.q(o)),e.kinfo.get(k)
            if a and b and a[0]==b[0]=='t':
                ti=a[1]
                while ti is not None:
                    if ti==b[1]: return e.ret(o)
                    p=tdef[ti][4]; ti=cls(ty(p)[1]) if p>=0 else None
                return e.ret(0)
            raise Halt('isinst %s %s'%(a,b))
        e.patch(0x17720a8,isinst)
        dele={t['i'] for t in types if t['parent']>=0 and ty(t['parent'])[0]=='MulticastDelegate'}
        for a,ms in addr.items():
            m=ms[0]
            if m['t'] in dele:
                if m['n']=='.ctor': e.patch(a,dctor(m))
                elif m['n']=='Invoke': e.patch(a,dinv(m))
        L={'List':{},'Dictionary':{},'HashSet':{}}
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]; cn=types[m['t']]['n'].split('`')[0]
            if m['t'] in dele:
                if m['n']=='.ctor': e.patch(a,dctor(m))
                elif m['n']=='Invoke': e.patch(a,dinv(m))
            elif full(m['t'])=='System.Collections.Generic.List`1': e.patch(a,e.lst(m))
            elif full(m['t']) in('System.Collections.Generic.Dictionary`2','System.Collections.Generic.HashSet`1'): e.patch(a,e.dic(m))
        def enum(m):
            def h():
                p=e.x(0); l=e.q(p); i=e.rd(p+8,'<i'); c=e.rd(l+24,'<i'); nm=e.kinfo[e.q(l)][1]
                nm=nm[nm.index('<')+1:-1]; ti=next((t['i'] for t in types if t['n']==nm),None); sz=SZ.get(nm) or (e.fsize(nm,ti) if ti is not None else 8)
                if i<c: e.u.mem_write(p+16,bytes(e.u.mem_read(e.q(l+16)+32+i*sz,sz))); e.wr(p+8,'<i',i+1); return e.ret(1)
                e.u.mem_write(p+16,b'\0'*sz); e.ret(0)
            return h
        LT_=next(t['i'] for t in types if full(t['i'])=='System.Collections.Generic.List`1')
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]
            if m['n']=='MoveNext' and types[m['t']]['n'].startswith('Enumerator') and 'Enumerator' in specname(sp[0]) and types[m['t']].get('decl',-1)>=0 and cls(ty(types[m['t']]['decl'])[1])==LT_: e.patch(a,enum(m))
        LTk=lambda n:e.kl(('gen','List<%s>'%n,LT_))
        def mklist(n,v):
            q=e.arr(n,None,max(4,len(v))); [e.wq(q+32+8*i,x) for i,x in enumerate(v)]; l=e.alloc(0x28); e.wq(l,LTk(n)); e.wq(l+16,q); e.wr(l+24,'<i',len(v)); return l
        def cast():
            p=e.x(0); k=e.pid.get(p)
            if k and 'm_Children' in (DB[k][1] or {}): return e.ret(mklist('Transform',[e.mo(c['m_PathID']) for c in DB[k][1]['m_Children']]))
            raise Halt('Cast of '+e.tn(p))
        def tolist():
            p=e.x(0); n=e.tn(p)
            if n.startswith('List<'): c=e.rd(p+24,'<i'); it=e.q(p+16); return e.ret(mklist(n[5:-1],[e.q(it+32+8*i) for i in range(c)]))
            raise Halt('ToList of '+n)
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]
            if full(m['t'])=='System.Linq.Enumerable' and m['n'] in('Cast','ToList') and 'object' in specname(sp[0]): e.patch(a,cast if m['n']=='Cast' else tolist)
        def box():
            k,p=e.x(0),e.x(1); i=e.kinfo[k]; nm=types[i[1]]['n'] if i[0]=='t' else i[1]; sz={'Int32':4,'Single':4,'Boolean':1,'Int64':8,'Double':8,'Char':2,'Byte':1}.get(nm) or e.fsize(nm,i[1])
            o=e.alloc(16+max(8,sz)); e.wq(o,k); e.u.mem_write(o+16,bytes(e.u.mem_read(p,sz))); e.ret(o)
        e.patch(0x17720ac,box)
        for c in('System.Char','System.Math'):
            for m in byname.get((c,'.cctor'),[]): e.bindm(m,lambda:None)
        def bm(c,n,f,pc=None):
            for m in byname.get((c,n),[]):
                if m['a'] and (pc is None or m['pc']==pc): e.bindm(m,f)
        bm('System.String','Concat',lambda *a:''.join(x or '' for x in a) if all(x is None or isinstance(x,str) for x in a) else NotImplemented)
        for m in byname[('System.String','Concat')]:
            pt=[p[1] for p in params(m)]
            if pt==['string[]']:
                e.bindm(m,lambda p:''.join(e.str(e.q(p+32+8*i)) or '' for i in range(e.rd(p+24,'<i'))))
            elif set(pt)!={'string'}: e.bindm(m,lambda *a:'<concat>')
        bm('System.String','op_Equality',lambda a,b:a==b); bm('System.String','op_Inequality',lambda a,b:a!=b); bm('System.String','IsNullOrEmpty',lambda a:not a); bm('System.String','get_Length',lambda p:e.rd(p+16,'<i')); bm('System.String','get_Chars',lambda p,i:e.rd(p+20+2*i,'<H'))
        bm('System.String','Equals',lambda p,a:e.str(p)==(a if isinstance(a,str) else e.str(a)),1); bm('System.String','ToUpper',lambda p:e.str(p).upper(),0); bm('System.String','ToLower',lambda p:e.str(p).lower(),0)
        bm('System.String','Contains',lambda p,a:a in e.str(p),1); bm('System.String','Substring',lambda p,a,n=None:e.str(p)[a:] if n is None else e.str(p)[a:a+n])
        bm('System.String','Replace',lambda p,a,c:e.str(p).replace(a,c) if isinstance(a,str) else e.str(p).replace(chr(a),chr(c)))
        def fmt(f,*a):
            out=[]
            for x in a:
                n=e.tn(x) if x else ''
                out.append(e.str(x) if n=='System.String' else e.rd(x+16,'<i') if n=='System.Int32' else e.rd(x+16,'<f') if n=='System.Single' else '?')
            try: return f.format(*out)
            except Exception: return f
        for m in byname[('System.String','Format')]:
            pt=[p[1] for p in params(m)]
            if pt[0]=='string' and set(pt[1:])=={'object'}: e.bindm(m,fmt)
        bm('System.String','Remove',lambda p,a,n=None:e.str(p)[:a]+('' if n is None else e.str(p)[a+n:])); bm('System.String','Insert',lambda p,a,v:e.str(p)[:a]+v+e.str(p)[a:]); bm('System.Char','ToString',lambda p:chr(e.rd(p,'<H')),0)
        bm('System.String','StartsWith',lambda p,a,*z:e.str(p).startswith(a)); bm('System.String','EndsWith',lambda p,a,*z:e.str(p).endswith(a)); bm('System.String','Trim',lambda p:e.str(p).strip(),0)
        bm('System.Int32','ToString',lambda p:str(e.rd(p,'<i')),0)
        for m in byname[('System.Single','ToString')]: e.bindm(m,lambda p,*a:'%g'%round(e.rd(p,'<f'),2))
        for m in byname[('System.Int32','ToString')]:
            if m['pc']: e.bindm(m,lambda p,*a:str(e.rd(p,'<i')))
        for ty_,f_ in(('UInt64','<Q'),('Int64','<q'),('UInt32','<I'),('Byte','<B')):
            for m in byname[('System.'+ty_,'ToString')]: e.bindm(m,lambda p,*a,f_=f_:str(e.rd(p,f_)))
        for ty_ in('UInt64','Int64','Double','Single','Boolean'):
            for m in byname.get(('System.'+ty_,'Parse'),[]): e.bindm(m,(lambda sx,*a:float(sx)) if ty_ in('Double','Single') else (lambda sx,*a:int(sx)))
        for m in byname[('System.DateTime','.cctor')]: e.bindm(m,lambda:None)
        def tp(sx,out):
            try: e.wr(out,'<i',int(sx)); return True
            except Exception: e.wr(out,'<i',0); return False
        for m in byname[('System.Int32','TryParse')]:
            if [p[1] for p in params(m)]==['string','int']: e.patch(m['a'],lambda: e.ret(int(tp(e.str(e.x(0)),e.x(1)))))
        bm('System.Int32','Parse',lambda sx,*a:int(sx))
        bm('System.DateTime','get_Now',lambda:0x08DE46000000000); bm('System.DateTime','get_UtcNow',lambda:0x08DE46000000000)
    def lst(e,m):
        n=m['n']; T=lambda p:e.kinfo[e.q(p)][1]
        def el(p):
            v=e.lel.get(p)
            if v: return v
            nm=T(p); nm=nm[nm.index('<')+1:-1]; 
            sz=SZ.get(nm); ti=None
            if sz is None:
                ti=next((t['i'] for t in types if t['n']==nm),None); sz=e.fsize(nm,ti) if ti is not None else 8
            e.lel[p]=(nm,ti,sz); return e.lel[p]
        def h():
            p=e.x(0); nm,ti,sz=el(p); it=e.q(p+16); c=e.rd(p+24,'<i')
            F=FM.get(nm); hf=HFA.get(nm)
            def rv(a): return e.rd(a,F) if F else bytes(e.u.mem_read(a,sz))
            def aval(i): return struct.pack('<f',e.sf(0)) if nm=='float' else b''.join(struct.pack('<f',e.sf(k)) for k in range(hf)) if hf else struct.pack('<Q',e.x(i))[:sz]
            cap=e.rd(it+24,'<i') if it else 0
            def get(i): return bytes(e.u.mem_read(it+32+i*sz,sz))
            def grow(k):
                nonlocal it,cap
                if k>cap:
                    q=e.arr(nm,ti,max(4,2*k)); 
                    if it: e.u.mem_write(q+32,bytes(e.u.mem_read(it+32,sz*c)))
                    e.wq(p+16,q); it=q; cap=max(4,2*k)
            def setn(k): e.wr(p+24,'<i',k); e.wr(p+28,'<i',e.rd(p+28,'<i')+1)
            def same(a,b_):
                if a==b_: return True
                return nm=='string' and e.str(struct.unpack('<Q',a)[0])==e.str(struct.unpack('<Q',b_)[0])
            if n=='.ctor':
                e.wq(p+16,e.arr(nm,ti,0)); setn(0)
                if m['pc'] and params(m)[0][1]!='int':
                    src=e.x(1); si=e.q(src+16) if e.tn(src).startswith('List') else src; k=e.rd(src+24,'<i'); it=0;c=0;cap=0; grow(k); e.u.mem_write(it+32,bytes(e.u.mem_read(si+32,sz*k))) if k else 0; setn(k)
                return e.ret()
            if n in('Add','AddWithResize'): v=aval(1); grow(c+1); e.u.mem_write(it+32+c*sz,v); setn(c+1); return e.ret()
            if n=='get_Count': return e.ret(c)
            if n=='get_Item':
                i=e.x(1)&0xffffffff
                if i>=c: raise Halt('List index %d/%d at %s'%(i,c,e.bt()))
                v=get(i)
                if nm=='float' or hf:
                    for k in range(hf or 1): e.wsf(k,struct.unpack_from('<f',v,4*k)[0])
                    return e.ret()
                return e.ret(int.from_bytes(v[:8],'little'))
            if n=='set_Item': i=e.x(1)&0xffffffff; e.u.mem_write(it+32+i*sz,aval(2)); return e.ret()
            if n=='Clear': setn(0); return e.ret()
            if n in('Contains','IndexOf'):
                v=aval(1); i=next((i for i in range(c) if same(get(i),v)),-1); return e.ret(int(i>=0) if n=='Contains' else i&0xffffffff)
            if n in('Remove','RemoveAt'):
                i=e.x(1)&0xffffffff if n=='RemoveAt' else next((i for i in range(c) if same(get(i),aval(1))),-1)
                if i>=0 and i<c: e.u.mem_write(it+32+i*sz,bytes(e.u.mem_read(it+32+(i+1)*sz,sz*(c-1-i)))) if i<c-1 else 0; setn(c-1)
                return e.ret(int(i>=0))
            if n=='ToArray': q=e.arr(nm,ti,c); e.u.mem_write(q+32,bytes(e.u.mem_read(it+32,sz*c))) if c else 0; return e.ret(q)
            if n=='Insert': i=e.x(1)&0xffffffff; v=aval(2); grow(c+1); t_=bytes(e.u.mem_read(it+32+i*sz,sz*(c-i))) if c>i else b''; e.u.mem_write(it+32+i*sz,v+t_); setn(c+1); return e.ret()
            if n=='AddRange':
                src=e.x(1); si=e.q(src+16) if e.tn(src).startswith('List') else src; k=e.rd(src+24,'<i'); grow(c+k); e.u.mem_write(it+32+c*sz,bytes(e.u.mem_read(si+32,sz*k))) if k else 0; setn(c+k); return e.ret()
            if n=='GetEnumerator':
                o=e.x(8); e.u.mem_write(o,b'\0'*(24+max(8,sz))); e.wq(o,p); e.wr(o+12,'<i',e.rd(p+28,'<i')); return e.ret()
            if n=='Sort' and len(params(m))==1 and params(m)[0][1].startswith('Comparison'): return e.lsort()
            raise Halt('List.%s at %s'%(n,e.bt()))
        return h
    lel={}
    def dic(e,m):
        n=m['n']; D=e.dicts
        def h():
            p=e.x(0); d=D.setdefault(p,{}); nm=e.kinfo[e.q(p)][1]; ks=nm[nm.index('<')+1:].startswith('string')
            K=lambda v:e.str(v) if ks else v&0xffffffff if nm[nm.index('<')+1:].startswith('int') else v
            if n=='.ctor': d.clear(); return e.ret()
            if n in('Add','set_Item','TryAdd','TryInsert'):
                if 'HashSet' in nm: r=K(e.x(1)) not in d; d[K(e.x(1))]=1; return e.ret(int(r))
                d[K(e.x(1))]=e.x(2) if not nm.endswith(',float>') else e.sf(0); return e.ret(1)
            if n in('ContainsKey','Contains'): return e.ret(int(K(e.x(1)) in d))
            if n=='get_Count': return e.ret(len(d))
            if n=='get_Item':
                if K(e.x(1)) not in d: raise Halt('KeyNotFound %r %s'%(K(e.x(1)),e.bt()))
                v=d[K(e.x(1))]; 
                if isinstance(v,float): e.wsf(0,v); return e.ret()
                return e.ret(v)
            if n=='TryGetValue':
                r=K(e.x(1)) in d; e.wq(e.x(2),d.get(K(e.x(1)),0)) if 'int>' not in nm else e.wr(e.x(2),'<I',d.get(K(e.x(1)),0)&0xffffffff); return e.ret(int(r))
            if n=='Clear': d.clear(); return e.ret()
            if n=='Remove': return e.ret(int(d.pop(K(e.x(1)),None) is not None))
            raise Halt('%s.%s at %s'%(nm,n,e.bt()))
        return h
    dicts={}
    def singletons(e):
        """objects that survive from the loader scene, or that a plugin creates"""
        for cn in('NeronsBrother.Firebase.FirebaseManager','MyNetworkManager','PlayfabManager','S_FirebaseAnalytics','AdManager'):
            ti=tname.get(cn)
            if ti is None: continue
            src=sorted([k for k,v in DB.items() if v and v[0]==cn and v[1]],key=lambda k:k[0]!=e.F)
            p=e.mo(src[0][1],src[0][0]) if src else e.new(ti)
            print('singleton',cn,src[:1] or 'blank')
            for f in fields(ti):
                if f[2] and f[4]==sn(cn): e.wq(e.q(e.kl(('t',ti))+0xb8)+f[0],p)
    def rec(e,*a): e.log.append((round(e.t,3),)+a)
    def name(e,g): return e.s.path(g) if g in e.s.t_of else e.go[g]['m_Name']
    # managed mirrors
    def mo(e,pid,F=None):
        F=F or e.F; k=(F,pid)
        if not pid: return 0
        if k in e.obj: return e.obj[k]
        v=DB.get(k); 
        if v is None: return 0
        tn=v[0]; full_=tn if tn in tname else 'UnityEngine.'+tn
        if full_ not in tname: full_='UnityEngine.Object'
        ti=tname[full_]; p=e.new(ti,size=max(0x20,e.isize(ti))); e.obj[k]=p; e.pid[p]=k; e.wq(p+16,1); e.data[p]=v[1]
        # constructors may fill non-serialized fields
        if v[1] and 'm_Script' in v[1]: e.fill(p,ti,v[1],F,0)
        return p
    def fill(e,p,ti,d,F,bias):
        t=ti
        while t is not None:
            for off,n,st,lit_,tn,ix in fields(t):
                if st or lit_ or n not in d: continue
                try: e.put(p+off-bias,tn,ix,d[n],F)
                except (KeyError,TypeError,struct.error,AttributeError) as x: e.warn['fill %s.%s %s'%(types[t]['n'],n,x)]+=1
            pt=tdef[t][4]; t=cls(ty(pt)[1]) if pt>=0 else None
    def put(e,a,tn,ix,v,F):
        if tn=='string': return e.wq(a,e.S(v))
        if tn in SZ: return e.wr(a,FM[tn],bool(v) if tn=='bool' else v)
        if isinstance(v,dict) and 'm_PathID' in v and set(v)=={'m_FileID','m_PathID'}:
            if v['m_PathID']: e.wq(a,e.mo(v['m_PathID'],F if v['m_FileID']==0 else ext[F][v['m_FileID']-1]))
            return
        if isinstance(ix,tuple) and ix[0]=='arr':
            z=e.fsize(ix[2],ix[1]); q=e.arr(ix[2],ix[1],len(v)); e.wq(a,q)
            for i,x in enumerate(v): e.put(q+32+i*z,ix[2],ix[1],x,F)
            return
        if isinstance(ix,tuple) and ix[0]=='gen' and tn.startswith('List<'):
            et,ei=ix[2][0]; z=e.fsize(et,ei); q=e.arr(et,ei,max(4,len(v)))
            for i,x in enumerate(v): e.put(q+32+i*z,et,ei,x,F)
            l=e.alloc(0x28); e.wq(l,e.kl(('gen',tn,ix[1]))); e.wq(l+16,q); e.wr(l+24,'<i',len(v)); return e.wq(a,l)
        if isinstance(ix,int):
            if isenum(ix): return e.wr(a,'<i',v)
            if isvalue(ix):
                if tn=='Color32' and 'rgba' in v: return e.wr(a,'<I',v['rgba'])
                return e.fill(a,ix,v,F,16)
            if isinstance(v,dict):
                p=e.new(ix,size=max(0x40,e.isize(ix))); e.fill(p,ix,v,F,0); e.wq(a,p); e.data[p]=v
    def gopid(e,p):
        """scene id of the GameObject behind a GameObject/Component pointer"""
        k=e.pid.get(p)
        if k is None: return None
        v=DB.get(k); 
        if v[0]=='GameObject': return k[1]
        return v[1]['m_GameObject']['m_PathID']
    def comp_of(e,g,T,kids=False,inact=True):
        out=[]
        def match(tn):
            ti=tname.get(tn) or tname.get('UnityEngine.'+tn)
            while ti is not None:
                if types[ti]['n'].split('`')[0]==T: return True
                p=tdef[ti][4]; ti=cls(ty(p)[1]) if p>=0 else None
            return T in('Component',)
        def go(g):
            for c in e.go[g]['m_Component']:
                p=c['component']['m_PathID']; v=DB.get((e.F,p))
                if v and match(v[0]): out.append(e.mo(p))
            if kids:
                for c in e.s.tr[e.s.t_of[g]]['m_Children']:
                    h=e.s.tr[c['m_PathID']]['m_GameObject']['m_PathID']
                    if inact or e.go[h]['act']: go(h)
        go(g); return out
    def clone(e,p,parent=0):
        F,pid=e.pid[p]; v=DB[(F,pid)]; gid=pid if v[0]=='GameObject' else v[1]['m_GameObject']['m_PathID'] if v[1] and 'm_GameObject' in v[1] else None
        if gid is None: raise Halt('clone of asset '+v[0])
        mp={}; new=[]
        def walk(g):
            d=DB[(F,g)][1]; mp[g]=e.next; e.next-=1; new.append(g); t=None
            for c in d['m_Component']:
                q=c['component']['m_PathID']; mp[q]=e.next; e.next-=1; new.append(q)
                if DB.get((F,q)) and DB[(F,q)][0] in('Transform','RectTransform'): t=q
            for c in DB[(F,t)][1]['m_Children']: walk(DB[(F,c['m_PathID'])][1]['m_GameObject']['m_PathID'])
            return t
        def cp(o):
            if isinstance(o,dict):
                if set(o)=={'m_FileID','m_PathID'}:
                    if o['m_FileID']==0 and o['m_PathID'] in mp: return {'m_FileID':0,'m_PathID':mp[o['m_PathID']]}
                    if o['m_PathID']==0: return {'m_FileID':0,'m_PathID':0}
                    if o['m_FileID']>len(ext[F]) or o['m_FileID']<0: e.warn['bad file id %s %d %d'%(F,o['m_FileID'],o['m_PathID'])]+=1; return {'m_FileID':0,'m_PathID':0}
                    f=F if o['m_FileID']==0 else ext[F][o['m_FileID']-1]
                    if f==e.F: return {'m_FileID':0,'m_PathID':o['m_PathID']}
                    if f not in ext[e.F]: ext[e.F].append(f)
                    return {'m_FileID':ext[e.F].index(f)+1,'m_PathID':o['m_PathID']}
                return {k:cp(x) for k,x in o.items()}
            if isinstance(o,(list,tuple)): return [cp(x) for x in o]
            return o
        rt=walk(gid)
        for q in new:
            w=DB.get((F,q)); 
            if w is None: continue
            n=mp[q]; d=cp(w[1]) if w[1] else w[1]; DB[(e.F,n)]=(w[0],d)+tuple(w[2:])
            if w[0]=='GameObject': d['act']=bool(d['m_IsActive']); d['m_Name']+='(Clone)' if q==gid else ''; e.go[n]=d
            if w[0] in('Transform','RectTransform'): e.s.tr[n]=d; e.s.t_of[d['m_GameObject']['m_PathID']]=n
        e.s.tr[mp[rt]]['m_Father']={'m_FileID':0,'m_PathID':0}
        if parent: e.reparent(mp[rt],e.s.t_of[e.gopid(parent)])
        g=mp[gid]; e.rec('instantiate',(F,gid,DB[(F,gid)][1]['m_Name']),g,e.name(g) if parent else '')
        return g,e.mo(mp[pid])
    def reparent(e,t,np):
        op=e.s.tr[t]['m_Father']['m_PathID']
        if op: e.s.tr[op]['m_Children']=[c for c in e.s.tr[op]['m_Children'] if c['m_PathID']!=t]
        e.s.tr[t]['m_Father']={'m_FileID':0,'m_PathID':np or 0}
        if np: e.s.tr[np]['m_Children'].append({'m_FileID':0,'m_PathID':t})
    def addcomp(e,g,T,ix):
        ti=ix if isinstance(ix,int) else tname.get(T) or tname['UnityEngine.'+T]; n=e.next; e.next-=1; fn=full(ti); q=fn if ti==tname.get(fn) and types[ti]['img']=='Assembly-CSharp.dll' else fn.replace('UnityEngine.','')
        DB[(e.F,n)]=(q,{'m_GameObject':{'m_FileID':0,'m_PathID':g},'m_Enabled':1,'m_Script':0} if types[ti]['img']=='Assembly-CSharp.dll' else {'m_GameObject':{'m_FileID':0,'m_PathID':g},'m_Enabled':1})
        e.go[g]['m_Component'].append({'component':{'m_FileID':0,'m_PathID':n}}); e.rec('addcomponent',e.name(g),T); e.actv.append(g); return e.mo(n)
    def vis(e,g):
        t=e.s.t_of.get(g)
        while t:
            if not e.go[e.s.tr[t]['m_GameObject']['m_PathID']]['act']: return False
            t=e.s.tr[t]['m_Father']['m_PathID']
        return True
    def subtree(e,g):
        yield g
        for c in e.s.tr[e.s.t_of[g]]['m_Children']: yield from e.subtree(e.s.tr[c['m_PathID']]['m_GameObject']['m_PathID'])
    def scripts(e,g):
        for c in e.go[g]['m_Component']:
            p=c['component']['m_PathID']; v=DB.get((e.F,p))
            if v and v[1] and 'm_Script' in v[1] and v[0] in tname and types[tname[v[0]]]['img']=='Assembly-CSharp.dll' and sn(v[0]) not in SKIP: yield p,v
    def method(e,ti,n):
        while ti is not None:
            for m in byname.get((full(ti),n),[]):
                if m['a']: return m
            p=tdef[ti][4]; ti=cls(ty(p)[1]) if p>=0 else None
    def send(e,p,ti,n,now=False):
        m=e.method(ti,n)
        if not m: return
        if e.v: print('%.2f %s.%s'%(e.t,types[ti]['n'],n))
        h0=e.hp
        try: e.call(m['a'],[p],limit=4_000_000)
        except Halt as x: e.warn['%s.%s: %s'%(types[ti]['n'],n,str(x)[-900:])]+=1
        if e.hp-h0>4<<20: print('BIG',types[ti]['n'],n,(e.hp-h0)>>20)
    def wakenow(e,g,done):
        L=[]
        for h in list(e.subtree(g)):
            if not e.vis(h): continue
            for p,v in list(e.scripts(h)):
                ti=tname[v[0]]
                if p not in e.awoken: e.awoken.add(p); L.append((p,ti,'Awake'))
                if v[1].get('m_Enabled',1): L.append((p,ti,'OnEnable'))
                if p not in e.started: e.started.add(p); e.starting.append((p,e.mo(p),ti))
                if v not in e.L: e.L.append((p,v))
        return e.chain([(e.mo(p),m) for p,ti,n in L for m in [e.method(ti,n)] if m],done)
    def chain(e,L,done):
        if not L: return done()
        (q,m),R=L[0],L[1:]
        e.later(m['a'],[q],lambda r,f:e.chain(R,done)); return NotImplemented
    def wake(e,g):
        """Awake/OnEnable for scripts that just became visible"""
        for h in list(e.subtree(g)):
            if not e.vis(h): continue
            for p,v in e.scripts(h):
                q=e.mo(p); ti=tname[v[0]]
                if p not in e.awoken: e.awoken.add(p); e.send(q,ti,'Awake')
                if v[1].get('m_Enabled',1): e.send(q,ti,'OnEnable')
                if p not in e.started: e.started.add(p); e.starting.append((p,q,ti))
    starting=[]
    def boot(e):
        e.starting=[]; e.seen=set()
        for n in('Vector2','Vector3','Vector4','Quaternion','Vector2Int','Vector3Int'):   # their constants are read without a class check
            ti=tname['UnityEngine.'+n]; k=e.kl(('t',ti)); cc=byname.get(('UnityEngine.'+n,'.cctor'))
            if cc and k not in e.ctored: e.ctored.add(k); e.wr(k+0xe0,'<I',1); e.call(cc[0]['a'])
        # Awake of all, then OnEnable, then Start: order inside a scene is by script execution order, here scene order
        L=[(p,v) for r in e.s.roots for h in e.subtree(e.s.tr[r]['m_GameObject']['m_PathID']) if e.vis(h) for p,v in e.scripts(h)]
        for p,v in L:
            e.mo(p)
        for p,v in L: 
            if p not in e.awoken: e.awoken.add(p); e.send(e.mo(p),tname[v[0]],'Awake')
            if v[1].get('m_Enabled',1): e.send(e.mo(p),tname[v[0]],'OnEnable')
        for p,v in L:
            if p not in e.started: e.started.add(p); e.starting.append((p,e.mo(p),tname[v[0]]))
        e.L=L
    def step(e,dt=1/30):
        while e.starting:
            p,q,ti=e.starting.pop(0)
            if DB[(e.F,p)][1].get('m_Enabled',1): e.send(q,ti,'Start')
        e.t+=dt; e.frame+=1; e.dt=dt
        while e.actv: g=e.actv.pop(0); e.wake(g)
        e.acc+=dt
        while e.acc>=e.fixed-1e-7: e.acc-=e.fixed; e.dt=e.fixed; e.updates('FixedUpdate')
        e.dt=dt; e.updates('Update')
        due=[x for x in e.sched if x[0]<=e.t]; e.sched=[x for x in e.sched if x[0]>e.t]
        for _,p,n,rep in sorted(due,key=lambda x:x[0]):
            if p in e.pid: e.rec('invoke',sn(e.tn(p))+'.'+n)
            e.send(p,e.tyof(p),n)
            if rep: e.sched.append((e.t+rep,p,n,rep))
        for c in list(e.co):
            if c['at']<=e.t: e.adv(c)
        for w in list(e.tw):
            if e.t>=w['t0']+w['delay']+w['time']:
                if w['loop']: continue
                e.tw.remove(w); e.apply(w)
                for a in w['done']: e.invoke_delegate(a)
        # renderers that entered or left the picture; loading is immediate here, so 'active' is all that matters
        for g in list(e.go):
            sr=[c['component']['m_PathID'] for c in e.go[g]['m_Component'] if (DB.get((e.F,c['component']['m_PathID'])) or ('',))[0]=='SpriteRenderer'] if g in e.s.t_of else 0
            if not sr: continue
            on=e.vis(g) and bool(DB[(e.F,sr[0])][1].get('m_Enabled',1))
            if on==(g in e.seen): continue
            (e.seen.add if on else e.seen.discard)(g)
            for p,v in list(e.scripts(g)):
                if p in e.awoken: e.send(e.mo(p),tname[v[0]],'OnBecameVisible' if on else 'OnBecameInvisible')
    acc=0.0; fixed=0.02
    def updates(e,n):
        for p,v in list(e.L):
            if p in e.started and v[1].get('m_Enabled',1) and v[1]['m_GameObject']['m_PathID'] in e.go and e.vis(v[1]['m_GameObject']['m_PathID']):
                k=(v[0],n)
                if k not in e.mcache: e.mcache[k]=e.method(tname[v[0]],n)
                if e.mcache[k]: e.send(e.mo(p),tname[v[0]],n)
    mcache={}
    def run(e,secs):
        for _ in range(int(secs*30+0.5)): e.step()
    def adv(e,c):
        p=c['p']; ti=e.tyof(p); m=e.method(ti,'MoveNext')
        try: r=e.call(m['a'],[p])&1
        except Halt as x: e.warn['coroutine %s: %s'%(full(ti),str(x)[:500])]+=1; r=0
        if not r: 
            if c in e.co: e.co.remove(c)
            return
        cur=0
        for f in fields(ti):
            if 'current' in f[1] or f[4]=='object': cur=e.q(p+f[0]); break
        w=0
        if cur:
            k=e.kinfo.get(e.q(cur)); n=types[k[1]]['n'] if k and k[0]=='t' else '?'
            if n in('WaitForSeconds','WaitForSecondsRealtime'): w=e.rd(cur+16,'<f')
        c['at']=e.t+max(w,1e-6)
    def invoke_delegate(e,d):
        if not d: return
        f=e.q(e.q(d+0x28)); tgt=e.q(d+0x20); 
        try: e.call(f,[tgt])
        except Halt as x: e.warn['delegate %s'%str(x)[:300]]+=1
    def apply(e,w):
        g,k,v=w['go'],w['kind'],w['to']
        if g is None: return
        t=e.s.tr[e.s.t_of[g]]
        if k=='scale': t['m_LocalScale'].update(zip('xyz',v))
        elif k in('lx','ly'): e.setlocal(g,**{k[1]:v})
        elif k=='local': e.setlocal(g,x=v[0],y=v[1])
    def lpos(e,g): t=e.s.tr[e.s.t_of[g]]; return t.setdefault('loc',dict(t['m_LocalPosition']))
    def setlocal(e,g,**k): e.lpos(g).update(k)
    def tap(e,g):
        """finger down and up over the collider of g; every script that polls touches sees it"""
        c=next(e.mo(p['component']['m_PathID']) for p in e.go[g]['m_Component'] if DB[(e.F,p['component']['m_PathID'])][0].endswith('Collider2D'))
        e.rec('TAP',e.name(g))
        for ph in(0,3):
            e.touch=(c,ph)
            e.step()
        e.touch=None
    # press a button the way the EventSystem does
    def click(e,btn):
        d=DB[(e.F,btn)][1]; g=d['m_GameObject']['m_PathID']; e.rec('CLICK',e.name(g))
        ev=d['m_OnClick']; 
        for c in ev['m_PersistentCalls']['m_Calls']: e.persist(c)
        for a in e.listen.get(('click',btn),[]): e.invoke_delegate(a)
        for c in e.go[g]['m_Component']:
            v=DB.get((e.F,c['component']['m_PathID']))
            if v and v[0]=='UnityEngine.EventSystems.EventTrigger':
                for k in(2,3):
                    for t in v[1]['m_Delegates']:
                        if t['eventID']==k: [e.persist(x) for x in t['callback']['m_PersistentCalls']['m_Calls']]
                    if k==2: e.step()
    def persist(e,c):
        if not c['m_CallState'] or not c['m_Target']['m_PathID']: return
        k=(e.F,c['m_Target']['m_PathID']) if not c['m_Target']['m_FileID'] else (ext[e.F][c['m_Target']['m_FileID']-1],c['m_Target']['m_PathID'])
        p=e.mo(k[1],k[0]); n=c['m_MethodName']; ar=c['m_Arguments']; md=c['m_Mode']; ti=e.tyof(p)
        xs=[p]; fs=[]
        if md==3: xs.append(ar['m_IntArgument']&0xffffffff)
        elif md==4: fs.append(ar['m_FloatArgument'])
        elif md==5: xs.append(e.S(ar['m_StringArgument']))
        elif md==6: xs.append(int(ar['m_BoolArgument']))
        elif md==2: a=ar['m_ObjectArgument']; xs.append(e.mo(a['m_PathID']) if a['m_PathID'] else 0)
        m=e.method(ti,n)
        if not m: e.warn['no method %s.%s'%(full(ti),n)]+=1; return
        want=[m2 for m2 in byname.get((full(m['t']),n),[]) if m2['pc']==(0 if md==1 else 1)]
        m=want[0] if want else m
        e.rec('call',types[ti]['n']+'.'+n,ar['m_IntArgument'] if md==3 else ar['m_BoolArgument'] if md==6 else '')
        try: e.call(m['a'],xs,fs)
        except Halt as x: e.warn['click %s.%s: %s'%(types[ti]['n'],n,str(x)[-900:])]+=1
    def libc(e):
        import plt,math
        def D(i): return struct.unpack('<d',struct.pack('<Q',e.u.reg_read(DR[i])))[0]
        def rd_(v): e.u.reg_write(DR[0],struct.unpack('<Q',struct.pack('<d',v))[0]); e.ret()
        def rf(v): e.wsf(0,v); e.ret()
        def cp(): 
            if e.x(2): e.u.mem_write(e.x(0),bytes(e.u.mem_read(e.x(1),e.x(2))))
            e.ret(e.x(0))
        def ms(): 
            if e.x(2): e.u.mem_write(e.x(0),bytes([e.x(1)&255])*e.x(2))
            e.ret(e.x(0))
        N={'memcpy':cp,'memmove':cp,'memset':ms,'__memcpy_chk':cp,'__memset_chk':ms,'__memmove_chk':cp,'memcmp':lambda:(lambda a,b_:e.ret((a>b_)-(a<b_)))(bytes(e.u.mem_read(e.x(0),e.x(2))),bytes(e.u.mem_read(e.x(1),e.x(2)))) if e.x(2) else e.ret(0)}
        for n in('sin','cos','tan','asin','acos','atan','exp','log','log10','sqrt','floor','ceil'):
            f=getattr(math,n); N[n]=lambda f=f:rd_(float(f(D(0)))); N[n+'f']=lambda f=f:rf(float(f(e.sf(0))))
        for n in('pow','atan2','fmod'):
            f=getattr(math,n); N[n]=lambda f=f:rd_(f(D(0),D(1))); N[n+'f']=lambda f=f:rf(f(e.sf(0),e.sf(1)))
        for n in('init','lock','unlock','destroy','trylock'): N['pthread_mutex_'+n]=lambda:e.ret(0)   # one thread
        for a,n in plt.names().items(): e.patch(a,N.get(n) or (lambda n=n:(_ for _ in ()).throw(Halt('libc %s at %s'%(n,e.bt())))))
    def fo(e,p,n):
        ti=e.tyof(p)
        while ti is not None:
            for f in fields(ti):
                if f[1]==n and not f[2]: return f[0]
            q=tdef[ti][4]; ti=cls(ty(q)[1]) if q>=0 else None
    def mem(e,p,n,f,v):
        o=e.fo(p,n)
        if o: e.wr(p+o,f,v)
    def setup(e):
        B=e.bind
        def T(n,f,sig=None):
            try: B(n,f,sig)
            except KeyError as x: print('nobind',x)
        gp=e.gopid
        def G(p):
            g=gp(p)
            if g is None: raise Halt('not a scene object at '+e.bt())
            return g
        T('GameObject.get_gameObject',lambda p:p); T('Component.get_gameObject',lambda p:e.mo(G(p)))
        T('GameObject.get_transform',lambda p:e.mo(e.s.t_of[G(p)])); T('Component.get_transform',lambda p:e.mo(e.s.t_of[G(p)]))
        def act(p,v):
            g=G(p); 
            if e.go[g]['act']==v: e.rec('active=',e.name(g),v,g)
            else:
                was=e.vis(g); e.go[g]['act']=v; e.rec('active',e.name(g),v,g)
                if v and e.vis(g): return e.wakenow(g,lambda:e.ret())
                if was and not v:
                    L=[]
                    def off(h,top):
                        if not top and not e.go[h]['act']: return
                        for p_,v_ in e.scripts(h):
                            if p_ in e.awoken and v_[1].get('m_Enabled',1):
                                m=e.method(tname[v_[0]],'OnDisable')
                                if m: L.append((e.mo(p_),m))
                        for c in e.s.tr[e.s.t_of[h]]['m_Children']: off(e.s.tr[c['m_PathID']]['m_GameObject']['m_PathID'],False)
                    off(g,True)
                    if L: return e.chain(L,lambda:e.ret())
        T('GameObject.SetActive',act); T('GameObject.get_activeSelf',lambda p:e.go[G(p)]['act']); T('GameObject.get_activeInHierarchy',lambda p:e.vis(G(p)))
        T('Object.op_Equality',lambda a,c:a==c if not(a in e.dead or c in e.dead) else (a in e.dead or a==0) and (c in e.dead or c==0)); T('Object.op_Inequality',lambda a,c:a!=c); T('Object.op_Implicit',lambda a:a!=0 and a not in e.dead)
        T('Object.get_name',lambda p:(e.go[e.pid[p][1]]['m_Name'] if DB[e.pid[p]][0]=='GameObject' else e.go[G(p)]['m_Name'] if 'm_GameObject' in (DB[e.pid[p]][1] or {}) else 'asset%d'%e.pid[p][1]) if p in e.pid else '')
        T('Object.DontDestroyOnLoad',lambda p:None)
        def destroy(p,*_):
            e.dead.add(p); g=gp(p)
            if g and DB[e.pid[p]][0]=='GameObject': e.go[g]['act']=False; e.rec('destroy',e.name(g))
        T('Object.Destroy',destroy)
        def inv(p,n,t): e.sched.append((e.t+t,p,n,0))
        def inst(p,par):
            g,r=e.clone(p,par); return e.wakenow(g,lambda:e.ret(r)) if e.vis(g) else r
        def asset(kind,o,off,i):
            a=e.q(o+off); n=e.rd(a+24,'<i'); 
            if not 0<=i<n: return 0
            k=('addr:'+kind,i+1); DB.setdefault(k,('Sprite',{'m_Name':'%s%d'%(kind,i)})); return e.mo(i+1,k[0])   # 0 would be the null reference
        def ls(kind):
            def f(o,i,sr,im=0):
                v=asset(kind,o,40,i); 
                for t in(sr,im):
                    if t: spr(t,v)
                l=e.q(o+32)
                if v and l and i<e.rd(l+24,'<i'): e.wq(l+32+8*i,v)
            return f
        T('weaponManagAdress.LoadSprite',ls('weapon')); T('skinManagAdress.LoadSprite',ls('skin'))
        for c in('weaponManagAdress','skinManagAdress'): T(c+'.unLoadSprite',lambda *a:None)
        # List.Sort(Comparison): the original's own introsort, on a context whose every entry is an initialised class
        ctx=e.alloc(0x200); tab_=e.alloc(0x400); e.wq(ctx+0xc0,tab_); e.wq(ctx+0x20,ctx); e.wr(ctx+0x135,'<B',1); e.wr(ctx+0xe0,'<I',1); smi=e.alloc(0x60); e.wq(smi+0x20,ctx)
        for i in range(0x80): e.wq(tab_+8*i,ctx)
        gat={(specname(v[0]),tuple(p_[1] for p_ in params(midx[spec(v[0])[0]]))):a for a,v in gmp.items()}
        intro=next(a for (n,_),a in gat.items() if n=='ArraySortHelper<object>.IntrospectiveSort')
        def lsort():
            l=e.x(0)
            if e.rd(l+24,'<i')<2: return e.ret()
            e.later(intro,[e.q(l+16),0,e.rd(l+24,'<i'),e.x(1),smi],lambda *a:e.ret())
        e.lsort=lsort
        # single images of the shop, the background and the popups
        loaders=[p for (F,p),v in list(DB.items()) if F==e.F and v and v[0]=='imageLoader']
        def limg(o):
            i=next((i for i,p in enumerate(loaders,1) if e.obj.get((e.F,p))==o),0)
            if not i: return
            k=('addr:loader',i); DB.setdefault(k,('Sprite',{'m_Name':'loader%d'%i})); im=e.q(o+40); spr(im,e.mo(i,k[0]))
            c=e.data[im]
            if not c.get('m_Enabled',1): c['m_Enabled']=1; e.rec('enabled',e.name(G(im)),1)
            e.wr(o+32,'<H',1)
        for n in('LoadSprite','OnEnable'): T('imageLoader.'+n,limg)
        for n in('unLoadSprite','OnDisable'): T('imageLoader.'+n,lambda o:None)
        # analytics and ads are inert
        for (fc,mn),l in byname.items():
            if sn(fc) in('S_FirebaseAnalytics','AdManager','FirebaseManager'):
                for m in l:
                    if m['a'] and (sn(fc)!='FirebaseManager' or mn.startswith('Log')) and mn not in('.ctor','.cctor') and not(sn(fc)=='AdManager' and mn in('Awake','set_Instance','UnlockWeapon','cmu')) and not mn.startswith('get_') and ty(m['ret'])[0]=='void': e.patch(m['a'],e.ret)
        def lmus(o,i):
            if e.rd(o+48,'<i')!=i and 0<=i<e.rd(e.q(o+32)+24,'<i'): e.wr(o+48,'<i',i); e.rec('music',i)
        T('musicManagAdress.LoadMusic',lmus)
        T('Graphic.get_canvasRenderer',lambda p:(e.comp_of(G(p),'CanvasRenderer') or [e.addcomp(G(p),'CanvasRenderer',tname['UnityEngine.CanvasRenderer'])])[0])
        T('CanvasRenderer.SetAlpha',lambda p,a:e.rec('alpha',e.name(G(p)),a)); T('Graphic.CrossFadeAlpha',lambda p,a,t,ig:e.rec('fade',e.name(G(p)),round(a,3),round(t,3)))
        T('Transform.DetachChildren',lambda p:None)
        def lmap(o,i,t):
            im=e.q(o+64); v=asset(['map','survival','minigame','battlemode'][min(t,3)],o,[32,40,48,56][min(t,3)],i)
            gm=e.q(e.q(e.kl(('t',tname['GameManager']))+0xb8)+next(f[0] for f in fields(tname['GameManager']) if f[1]=='instance')); mmf=next(f[0] for f in fields(tname['MenuManager']) if f[2] and 'BackingField' in f[1])
            mm=e.q(e.q(e.kl(('t',tname['MenuManager']))+0xb8)+mmf); sv=e.rd(gm+next(f[0] for f in fields(tname['GameManager']) if f[1]=='Survival'),'<B')
            def done(r,f):
                if (e.rd(o+72,'<i'),e.rd(o+76,'<i'))!=(i,t):
                    e.wr(o+72,'<i',i); e.wr(o+76,'<i',t)
                    if v: spr(im,v); col_(im,[1.0]*4); e.wr(o+80,'<B',1)
                e.ret()
            e.later(byname[('MenuManager','SetArrowMap')][0]['a'],[mm,int(not sv)],done); return NotImplemented
        for m in byname[('UnityEngine.Object','Instantiate')][:0]: pass
        def col_(im,v): e.data[im]['m_Color']=dict(zip('rgba',v)); e.rec('color',e.name(G(im)),v)
        T('MapManagerAddress.LoadMap',lmap)
        for m in byname.get(('UnityEngine.Object','Instantiate'),[]):
            ps=[q[1] for q in params(m)]
            if m['a']: e.bindm(m,lambda p,*a,ps=ps:inst(p,a[ps.index('Transform')-1] if 'Transform' in ps else 0))
        def setpar(p,q,*a): e.rec('parent',e.name(G(p)),e.name(G(q)) if q else None); e.reparent(e.s.t_of[G(p)],e.s.t_of[G(q)] if q else 0)
        T('Transform.SetParent',setpar); T('Transform.set_parent',setpar)
        T('MonoBehaviour.Invoke',inv); T('MonoBehaviour.InvokeRepeating',lambda p,n,t,r:e.sched.append((e.t+t,p,n,r)))
        def canc(p,*n): e.sched=[x for x in e.sched if not(x[1]==p and (not n or x[2]==n[0]))]
        T('MonoBehaviour.CancelInvoke',canc)
        def sco(p,it):
            if isinstance(it,str) or not it: return 0
            c={'p':it,'at':0,'own':p}; e.co.append(c); c['at']=e.t+1e-6; h=e.alloc(32); return h
        T('MonoBehaviour.StartCoroutine',sco); T('MonoBehaviour.StopAllCoroutines',lambda p:e.co.__setitem__(slice(None),[c for c in e.co if c['own']!=p])); T('MonoBehaviour.StopCoroutine',lambda p,*a:None)
        T('Behaviour.set_enabled',lambda p,v:(e.data[p].__setitem__('m_Enabled',int(v)),e.rec('enabled',e.name(G(p)),v))[1]); T('Behaviour.get_enabled',lambda p:bool(e.data[p].get('m_Enabled',1)))
        T('Renderer.set_enabled',lambda p,v:(e.data[p].__setitem__('m_Enabled',int(v)),e.rec('enabled',e.name(G(p)),v))[1])
        # transforms
        tr=lambda p:e.s.tr[e.s.t_of[G(p)]]
        T('Transform.get_localScale',lambda p:list(tr(p)['m_LocalScale'].values())); 
        def sls(p,v): tr(p)['m_LocalScale'].update(zip('xyz',v)); e.rec('scale',e.name(G(p)),[round(x,3) for x in v])
        T('Transform.set_localScale',sls)
        T('Transform.get_localPosition',lambda p:list(e.lpos(G(p)).values()))
        def slp(p,v): e.lpos(G(p)).update(zip('xyz',v)); e.rec('localpos',e.name(G(p)),[round(x,3) for x in v])
        T('Transform.set_localPosition',slp)
        T('Transform.get_position',lambda p:list(e.lpos(G(p)).values())); T('Transform.set_position',lambda p,v:e.rec('position',e.name(G(p)),v))
        T('Transform.get_childCount',lambda p:len(tr(p)['m_Children'])); T('Transform.GetChild',lambda p,i:e.mo(tr(p)['m_Children'][i]['m_PathID']))
        T('Transform.get_parent',lambda p:e.mo(tr(p)['m_Father']['m_PathID']))
        T('Transform.get_localRotation',lambda p:list(tr(p)['m_LocalRotation'].values()))
        T('RectTransform.get_anchoredPosition',lambda p:list(tr(p)['m_AnchoredPosition'].values()))
        T('RectTransform.set_anchoredPosition',lambda p,v:(tr(p)['m_AnchoredPosition'].update(zip('xy',v)),e.rec('anchored',e.name(G(p)),[round(x,2) for x in v]))[1])
        T('RectTransform.get_sizeDelta',lambda p:list(tr(p)['m_SizeDelta'].values()))
        T('RectTransform.set_sizeDelta',lambda p,v:(tr(p)['m_SizeDelta'].update(zip('xy',v)),e.rec('size',e.name(G(p)),v))[1])
        # visuals
        def st(k):
            def f(p,v): e.data[p][k]=v; e.rec('text',e.name(G(p)),v)
            return f
        T('TMP_Text.set_text',st('m_text')); T('Text.set_text',st('m_Text')); T('TextMesh.set_text',st('m_Text'))
        for c,k in(('TMP_Text','m_text'),('Text','m_Text'),('TextMesh','m_Text')): T(c+'.get_text',lambda p,k=k:e.data[p][k])
        def col(k):
            def f(p,v): e.data[p][k]=dict(zip('rgba',v)); e.rec('color',e.name(G(p)),[round(x,3) for x in v])
            return f
        gc=lambda k:lambda p:[e.data[p][k][c] for c in 'rgba'] if 'r' in e.data[p][k] else [(e.data[p][k]['rgba']>>s&255)/255 for s in(0,8,16,24)]
        T('Graphic.set_color',col('m_Color')); T('Graphic.get_color',gc('m_Color')); T('TMP_Text.set_color',col('m_fontColor')); T('TMP_Text.get_color',gc('m_fontColor')); T('SpriteRenderer.set_color',col('m_Color')); T('SpriteRenderer.get_color',gc('m_Color')); T('TextMesh.set_color',col('m_Color')); T('TextMesh.get_color',gc('m_Color'))
        def spr(p,v): e.data[p]['m_Sprite']=('mo',v); e.mem(p,'m_Sprite','<Q',v); e.rec('sprite',e.name(G(p)),e.pid.get(v))
        def gspr(p): v=e.data[p]['m_Sprite']; return v[1] if isinstance(v,tuple) else e.mo(v['m_PathID'],e.F if not v['m_FileID'] else ext[e.F][v['m_FileID']-1]) if v['m_PathID'] else 0
        for c in('Image','SpriteRenderer'): T(c+'.set_sprite',spr); T(c+'.get_sprite',gspr)
        T('Image.set_fillAmount',lambda p,v:(e.data[p].__setitem__('m_FillAmount',v),e.mem(p,'m_FillAmount','<f',v),e.rec('fill',e.name(G(p)),v))[2]); T('Image.get_fillAmount',lambda p:e.data[p]['m_FillAmount'])
        def inter(p,v):
            if e.data[p].get('m_Interactable')!=int(v): e.rec('interactable',e.name(G(p)),v)
            e.data[p]['m_Interactable']=int(v); e.mem(p,'m_Interactable','<B',int(v))
        T('Selectable.set_interactable',inter); T('Selectable.get_interactable',lambda p:bool(e.data[p]['m_Interactable']))
        T('Button.get_onClick',lambda p:e.sub(p,'click'))
        # sound
        T('AudioSource.PlayOneShot',lambda p,c,*v:e.rec('sound',e.pid.get(c),*v)); T('AudioSource.Play',lambda p,*a:e.rec('play',e.name(G(p)))); T('AudioSource.set_clip',lambda p,c:e.rec('clip',e.name(G(p)),e.pid.get(c))); T('AudioSource.set_volume',lambda p,v:e.rec('volume',e.name(G(p)),round(v,3)))
        # prefs, time, app
        P=e.prefs
        T('PlayerPrefs.GetInt',lambda k,d=0:int(P.get(k,d)),['string','int']); T('PlayerPrefs.GetInt',lambda k:int(P.get(k,0)),['string'])
        T('PlayerPrefs.GetFloat',lambda k,d=0.0:float(P.get(k,d)),['string','float']); T('PlayerPrefs.GetFloat',lambda k:float(P.get(k,0)),['string'])
        T('PlayerPrefs.GetString',lambda k,d='':P.get(k,d),['string','string']); T('PlayerPrefs.GetString',lambda k:P.get(k,''),['string'])
        for n in('SetInt','SetFloat','SetString'): T('PlayerPrefs.'+n,lambda k,v:(P.__setitem__(k,v),e.rec('pref',k,v))[1])
        T('PlayerPrefs.HasKey',lambda k:k in P); T('PlayerPrefs.Save',lambda:None); T('PlayerPrefs.DeleteKey',lambda k:P.pop(k,None) and None)
        T('Time.get_time',lambda:e.t); T('Time.get_deltaTime',lambda:getattr(e,'dt',1/30)); T('Time.get_unscaledDeltaTime',lambda:getattr(e,'dt',1/30)); T('Time.get_unscaledTime',lambda:e.t); T('Time.get_realtimeSinceStartup',lambda:e.t); T('Time.get_timeScale',lambda:1.0); T('Time.get_frameCount',lambda:e.frame)
        T('Application.get_systemLanguage',lambda:e.lang); T('Application.get_isPlaying',lambda:True); T('Application.get_platform',lambda:11); T('Application.get_version',lambda:'4.0.7'); T('Application.get_internetReachability',lambda:0)
        T('Application.get_productName',lambda:'Supreme Duelist Stickman'); T('Application.get_identifier',lambda:'com.Neurononfire.SupremeDuelist'); T('Application.get_companyName',lambda:"Neron's Brother")
        T('Application.get_persistentDataPath',lambda:'/data')
        for m in byname[('System.IO.Directory','Exists')]+byname[('System.IO.File','Exists')]: e.bindm(m,lambda p:False)
        for m in byname[('System.IO.Directory','CreateDirectory')]: e.bindm(m,lambda *a:None)
        for m in byname[('System.IO.Directory','GetFiles')]: e.bindm(m,lambda *a:e.arr('string',None,0))
        T('Application.OpenURL',lambda u:e.rec('url',u)); T('Application.Quit',lambda *a:e.rec('quit'))
        T('Screen.get_width',lambda:1280); T('Screen.get_height',lambda:720); T('Screen.get_safeArea',lambda:[0,0,1280,720]); T('Screen.get_dpi',lambda:96.0)
        T('Random.Range',lambda a,c:a,['int','int']); T('Random.Range',lambda a,c:a,['float','float']); T('Random.get_value',lambda:0.5)
        T('SceneManager.LoadScene',lambda *a:e.rec('LOADSCENE',a)); T('SceneManager.LoadSceneAsync',lambda *a:e.rec('LOADSCENE',a))
        for n in('Log','LogWarning','LogError'):
            T('Debug.'+n,lambda o,*a:e.rec('log',e.str(o) if o and e.tn(o)=='System.String' else ''))
        # math that goes to the engine
        def eul(v):
            import math
            cx,cy,cz=[math.cos(a/2) for a in v]; sx,sy,sz=[math.sin(a/2) for a in v]
            return [cy*sx*cz+sy*cx*sz, sy*cx*cz-cy*sx*sz, cy*cx*sz-sy*sx*cz, cy*cx*cz+sy*sx*sz]
        T('Quaternion.Internal_FromEulerRad',eul)
        T('Transform.set_localRotation',lambda p,q:(tr(p)['m_LocalRotation'].update(zip('xyzw',q)),e.rec('rot',e.name(G(p)),[round(x,3) for x in q]))[1])
        T('Transform.set_rotation',lambda p,q:e.rec('wrot',e.name(G(p)),[round(x,3) for x in q])); T('Transform.get_rotation',lambda p:list(tr(p)['m_LocalRotation'].values()))
        T('Transform.set_localEulerAngles',lambda p,v:e.rec('euler',e.name(G(p)),[round(x,3) for x in v])); T('Transform.set_eulerAngles',lambda p,v:e.rec('weuler',e.name(G(p)),[round(x,3) for x in v]))
        # touches: one finger over a chosen collider
        e.touch=None
        T('Input.get_touchCount',lambda:1 if e.touch else 0); T('Input.GetKeyDown',lambda *a:False); T('Input.GetKey',lambda *a:False)
        e.patch(byname[('UnityEngine.Input','GetTouch')][0]['a'],lambda:e.ret())
        T('Touch.get_phase',lambda p:e.touch[1] if e.touch else 4); T('Touch.get_position',lambda p:[640.0,360.0]); T('Touch.get_fingerId',lambda p:0)
        T('Camera.ScreenToWorldPoint',lambda p,v:[0.0,0.0,0.0],['Vector3']); T('Camera.get_main',lambda:e.mo(next(k[1] for k,v in DB.items() if k[0]==e.F and v and v[0]=='Camera')))
        for m in byname[('UnityEngine.Physics2D','OverlapPoint')]: e.bindm(m,lambda *a:e.touch[0] if e.touch else 0)
        TAG=['Untagged','Respawn','Finish','EditorOnly','','MainCamera','Player','GameController']; ut=__import__('json').load(open(__import__('work').W+'tags.json'))['tags']
        tag=lambda g:(lambda t:ut[t-20000] if t>=20000 else TAG[t] if t<8 else '?')(e.go[g]['m_Tag'])
        e.tag=tag
        T('Component.CompareTag',lambda p,t:tag(G(p))==t); T('GameObject.CompareTag',lambda p,t:tag(G(p))==t); T('Component.get_tag',lambda p:tag(G(p))); T('GameObject.get_tag',lambda p:tag(G(p)))
        def fwt(t):
            L=[e.mo(g) for r in e.s.roots for g in e.subtree(e.s.tr[r]['m_GameObject']['m_PathID']) if tag(g)==t and e.vis(g)]; q=e.arr('GameObject',tname['UnityEngine.GameObject'],len(L)); [e.wq(q+32+8*i,x) for i,x in enumerate(L)]; return q
        T('GameObject.FindGameObjectsWithTag',fwt)
        T('LayoutGroup.set_padding',lambda p,r:e.rec('padding',e.name(G(p)),e.pad.get(r))); e.pad={}
        for m in byname[('UnityEngine.RectOffset','.ctor')]:
            if m['pc']==4: e.bindm(m,lambda p,l,r,t,b:e.pad.__setitem__(p,(l,r,t,b)))
        for c in('Graphic','TMP_Text'): T(c+'.get_rectTransform',lambda p:e.mo(e.s.t_of[G(p)]))
        T('ScrollRect.set_verticalNormalizedPosition',lambda p,v:e.rec('scroll',e.name(G(p)),round(v,4))); T('ScrollRect.get_verticalNormalizedPosition',lambda p:1.0)
        # events
        def addl(ev,d): e.listen.setdefault(ev,[]).append(d)
        T('UnityEvent.AddListener',addl); T('UnityEvent.RemoveAllListeners',lambda ev:None) if ('UnityEngine.Events.UnityEvent','RemoveAllListeners') in byname else 0
        T('Transform.SetSiblingIndex',lambda p,i:e.sib(G(p),i)); T('Transform.GetSiblingIndex',lambda p:[c['m_PathID'] for c in e.s.tr[tr(p)['m_Father']['m_PathID']]['m_Children']].index(e.s.t_of[G(p)]))
        T('Transform.SetAsLastSibling',lambda p:e.sib(G(p),9999)); T('Transform.SetAsFirstSibling',lambda p:e.sib(G(p),0))
        T('Dropdown.set_value',lambda p,v:e.dd(p,v)); T('Dropdown.get_value',lambda p:e.data[p]['m_Value']); T('Dropdown.ClearOptions',lambda p:(e.data[p].__setitem__('opts',[]),e.data[p].__setitem__('m_Value',0),e.mem(p,'m_Value','<i',0))[2])
        def addo(p,l): e.data[p]['opts']=[e.str(e.q(e.q(l+16)+32+8*i)) for i in range(e.rd(l+24,'<i'))]; e.rec('options',e.name(G(p)),e.data[p]['opts'])
        T('Dropdown.AddOptions',addo,['List<string>'])
        def sbv(p,v): e.data[p]['m_Value']=v; e.mem(p,'m_Value','<f',v); e.rec('scrollbar',e.name(G(p)),round(v,3)); return e.fire(e.q(p+0x118) if False else p,v)
        T('Scrollbar.set_value',sbv); T('Scrollbar.get_value',lambda p:e.data[p]['m_Value'])
        T('Toggle.set_isOn',lambda p,v:(e.data[p].__setitem__('m_IsOn',int(v)),e.mem(p,'m_IsOn','<B',int(v)),e.rec('toggle',e.name(G(p)),v))[2]); T('Toggle.get_isOn',lambda p:bool(e.data[p]['m_IsOn']))
        T('Time.set_timeScale',lambda v:None)
        # Easy Save 3
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]
            if full(m['t'])!='cb.ES3' or m['n'] not in('Load','Save'): continue
            e.patch(a,e.es3(m))
        for m in byname.get(('cb.ES3','KeyExists'),[]): e.bindm(m,lambda k,*a:('es3:'+k) in P)
        def find(n):
            for g in e.go:
                if e.go[g]['m_Name']==n.split('/')[-1] and g in e.s.t_of and e.vis(g) and e.s.path(g).endswith(n.strip('/')): return e.mo(g)
            return 0
        T('GameObject.Find',find); T('GameObject.FindGameObjectWithTag',lambda n:0)
        lg=e.new(tname['UnityEngine.Logger'],size=0x60); e.wq(e.q(e.kl(('t',tname['UnityEngine.Debug']))+0xb8)+8,lg); e.wq(e.q(e.kl(('t',tname['UnityEngine.Debug']))+0xb8),lg)
        # LeanTween
        LT={}
        def tween(p,kind,to,time):
            g=gp(p); d=e.new(tname['se.EFFGEDFDJJCHGIE'],size=0x100); w=dict(go=g,kind=kind,to=to,time=time,delay=0.0,ease='linear',loop=0,t0=e.t,done=[],h=d); LT[d]=w; e.tw.append(w); e.rec('tween',e.name(g) if g else None,kind,to if not isinstance(to,list) else [round(x,3) for x in to],round(time,3),w); return d
        for c in('LeanTween','JDHCCHCCDFIJGHH'):
            for n,k in(('moveLocalX','lx'),('moveLocalY','ly'),('LeanMoveLocalX','lx'),('LeanMoveLocalY','ly'),('scale','scale'),('LeanScale','scale'),('moveLocal','local'),('LeanMoveLocal','local'),('moveX','ax'),('moveY','ay'),('move','amove'),('LeanMove','amove'),('LeanMoveX','ax'),('LeanMoveY','ay'),('alpha','alpha'),('LeanAlpha','alpha'),('rotateZ','rz'),('LeanRotateZ','rz'),('scaleX','sx'),('scaleY','sy'),('rotateAround','rot'),('color','color'),('LeanAlphaText','alpha'),('LeanColor','color')):
                for (fc,mn),l in byname.items():
                    if mn==n and fc.rsplit('.',1)[-1]==c:
                        for m in l:
                            pt=[q[1] for q in params(m)]
                            if len(pt)==3 and m['a']: e.bindm(m,lambda p,to,t,k=k:tween(p,k,to,t))
                            elif m['a']: e.bindm(m,lambda p,*a,k=k,n=n:tween(p,k+str(len(a)),a[:-1],a[-1] if isinstance(a[-1],float) else 0.0))
        for (fc,mn),l in byname.items():
            if fc=='se.EFFGEDFDJJCHGIE' and mn.startswith('set'):
                for m in l:
                    if not m['a']: continue
                    def f(p,*a,mn=mn):
                        w=LT.get(p)
                        if w is None: return p
                        if mn.startswith('setEase') and not a: w['ease']=mn[7:]
                        elif mn=='setEase': w['ease']=a[0]
                        elif mn=='setDelay': w['delay']=round(a[0],4)
                        elif mn=='setOnComplete': w['done'].append(a[0])
                        elif mn.startswith('setLoop'): w['loop']=mn[7:]+str(a)
                        elif mn=='setRepeat': w['loop']=a[0]
                        else: w[mn]=a
                        return p
                    e.bindm(m,f)
        def ccl(p,*a): 
            g=gp(p); e.tw=[w for w in e.tw if w['go']!=g]
        T('LeanTween.cancel',ccl)
        # generics
        for a,sp in gmp.items():
            m=midx[spec(sp[0])[0]]; n=mname(m); f={'GameObject.GetComponent':'one','Component.GetComponent':'one','GameObject.GetComponentInChildren':'kid1','Component.GetComponentInChildren':'kid1','GameObject.GetComponentsInChildren':'kids','Component.GetComponentsInChildren':'kids','Component.GetComponents':'all','GameObject.GetComponents':'all','Object.FindObjectOfType':'find','UnityEvent`1.AddListener':'addl','GameObject.AddComponent':'add','Object.Instantiate':'inst'}.get(n)
            if f: e.patch(a,e.generic(m,f))
        for n in('GameObject.GetComponent','Component.GetComponent'):
            pass
    def es3(e,m):
        ps=params(m)
        def h():
            k='es3:'+e.str(e.x(0)); mi=e.objs.get(e.x(len([p for p in ps if p[1] not in('float',)]))); 
            T=None
            for i in range(1,8):
                o=e.objs.get(e.x(i))
                if o and o[0]=='MI' and o[1][0]=='s': T=instargs(spec(o[1][1])[2]); break
            tn=T[0][0] if T else '?'
            if m['n']=='Save':
                v=e.sf(0) if tn=='float' else e.x(1)&0xffffffff if tn in('int','bool') else e.str(e.x(1)) if tn=='string' else e.x(1)
                e.prefs[k]=v; e.rec('es3save',k,tn,v); return e.ret()
            has=k in e.prefs; dv=[p for p in ps if p[0]=='defaultValue']
            if has: v=e.prefs[k]
            elif dv:
                if tn=='float': return e.ret()
                j=1+[p[0] for p in ps[1:]].index('defaultValue'); return e.ret(e.x(j))
            else: v=None
            e.rec('es3load',k,tn,v)
            if tn=='float': e.wsf(0,v or 0.0); return e.ret()
            if tn=='string': return e.ret(e.S(v) if v is not None else 0)
            e.ret(int(v or 0))
        return h
    def generic(e,m,f):
        def h():
            ar=e.args(m); k=e.objs.get(e.x(e.last)); T=None; ix=None
            if k and k[1][0]=='s':
                _,c,j=spec(k[1][1]); A_=instargs(j) or instargs(c)
                if A_: T,ix=A_[0]
            if f=='addl': e.listen.setdefault(ar[0],[]).append(ar[1]); return e.ret()
            if f=='inst':
                ps=[p[1] for p in params(m)]; par=ar[ps.index('Transform')] if 'Transform' in ps else 0
                g,r=e.clone(ar[0],par); return e.wakenow(g,lambda:e.ret(r)) if e.vis(g) else e.ret(r)
            if T is None: raise Halt('generic without type at '+e.bt())
            if f=='find':
                for (F,pid),v in DB.items():
                    if F==e.F and sn(v[0])==T: return e.ret(e.mo(pid))
                return e.ret(0)
            g=e.gopid(ar[0])
            if g is None: raise Halt('GetComponent on foreign object '+e.bt())
            if f=='add': return e.ret(e.addcomp(g,T,ix))
            L=e.comp_of(g,T,kids=f in('kid1','kids'))
            if f in('one','kid1'): return e.ret(L[0] if L else 0)
            q=e.arr(T,ix,len(L)); [e.wq(q+32+8*i,p) for i,p in enumerate(L)]; e.ret(q)
        return h
    def sub(e,p,k):
        q=e.alloc(32); e.listen[q]=e.listen.setdefault((k,e.pid[p][1]),[]); return q
    def sib(e,g,i):
        t=e.s.t_of[g]; f=e.s.tr[t]['m_Father']['m_PathID']
        if not f: return
        L=e.s.tr[f]['m_Children']; me=next(c for c in L if c['m_PathID']==t); L.remove(me); L.insert(min(max(i,0),len(L)),me); e.rec('sibling',e.name(g),i)
    def fire(e,p,v): return None
    def dd(e,p,v):
        old=e.data[p]['m_Value']; e.data[p]['m_Value']=v; e.mem(p,'m_Value','<i',v); e.rec('dropdown',e.name(e.gopid(p)),v)
        if old==v: return None
        ls=e.listen.get(e.q(p+0x138),[])
        c=e.x(30)
        if ls:
            d=ls[0]; e.later(e.q(e.q(d+0x28)),[e.q(d+0x20),v],lambda r,f:e.ret()); return NotImplemented
    lang=10
def dump(L,f=sys.stdout):
    for l in L:
        if l[1] in('log','es3load') or l[1]=='active=' and '-a' not in sys.argv: continue
        print(l if l[1]!='tween' else l[:6]+({k:v for k,v in l[6].items() if k in('ease','delay','loop') and v},),file=f)
def warns(e,f=sys.stdout):
    for k,v in e.warn.items(): print('   !',v,'\n     '.join(x[:260] for x in k.split('\n')[:3] if 1),file=f)
    e.warn.clear()
if __name__=='__main__':
    # unity.py [-p pref=value]... path-suffix ...   each argument is a button to press, +N waits N seconds
    pr={}; A_=[]
    for a in sys.argv[1:]:
        if '=' in a: k,v=a.split('=',1); pr[k]=int(v) if v.lstrip('-').isdigit() else v
        else: A_.append(a)
    e=U(prefs=pr); e.boot(); e.run(2.0); q='-q' in A_
    if not q: dump(e.log); warns(e)
    e.warn.clear()
    for a in A_:
        if a in('-q','-a'): continue
        n=len(e.log)
        if a[0]=='+': e.run(float(a[1:]))
        else:
            c=[k[1] for k,v in DB.items() if k[0]==e.F and v and v[0]=='UnityEngine.UI.Button' and ('/'+e.name(v[1]['m_GameObject']['m_PathID'])).endswith('/'+a)]
            if len(c)>1: c=[x for x in c if e.vis(DB[(e.F,x)][1]['m_GameObject']['m_PathID'])] or c
            print('=====',a,c)
            if c: e.click(c[0]); e.run(1.6)
        dump(e.log[n:]); warns(e)

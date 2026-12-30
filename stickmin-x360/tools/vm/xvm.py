# writes menu.xpk (scene after boot), code.xpk (memory image + object tables) and gen/*.cpp (translated game code)
import sys,os
sys.path.insert(1,os.path.join(os.path.dirname(os.path.abspath(__file__)),'..'))
import argparse,struct,contextlib,io,zlib,logging
from pathlib import Path
from closure import *
from explore import *
import recomp,catalog,xmenu,xpack,struct,world,art
import numpy as np
from work import W as W_
from il2 import s as s_md
logging.basicConfig(level=logging.INFO,format='%(message)s'); log=logging.getLogger('xvm')
KIND={'Transform':0,'RectTransform':0,'Image':1,'TextMeshProUGUI':2,'TextMeshPro':2,'Text':3,'SpriteRenderer':4,'TextMesh':5,'MeshRenderer':6,'Button':7,'BoxCollider2D':8,'CircleCollider2D':8,'AudioSource':9,'Scrollbar':10,'ScrollRect':11,'TMP_InputField':12,'Toggle':13,'Dropdown':14,'Canvas':15,'CanvasRenderer':16,'GridLayoutGroup':17,'HorizontalLayoutGroup':17,'ContentSizeFitter':18,'EventTrigger':19,'LayoutElement':20,'Outline':21,'Mask':22,'RectMask2D':22,**world.WORLD}
SCRIPT=40; OTHER=41
RUNTIME=['UnityEngine.EventSystems.PointerEventData','UnityEngine.Collision2D','UnityEngine.Gradient','UnityEngine.AsyncOperation','UnityEngine.Camera','UnityEngine.Rigidbody2D','UnityEngine.Transform','System.Int32']   # classes of objects the engine makes
class Live(xmenu.Scene):
    """the emulated scene in the shape the exporter wants"""
    def __init__(s,e):
        s.a,s.f=None,e.F; s.e=e; s.go=e.go; s.tr=e.s.tr; s.comps={}; s.tr_of={}
        for g,d in s.go.items():
            d['m_IsActive']=int(d['act']); s.comps[g]=[]
            for c in d['m_Component']:
                p=c['component']['m_PathID']; v=DB.get((e.F,p))
                if v: s.comps[g].append((p,sn(v[0]),v[1]))
        for t,d in s.tr.items(): s.tr_of[d['m_GameObject']['m_PathID']]=t
class LiveAssets(xmenu.Assets):
    def ref(s,file,p):
        if isinstance(p,tuple): return s.e.pid.get(p[1])
        return super().ref(file,p)
    def get(s,file,pid): return DB.get((file,pid))
def enum_of(ti):
    """(value, name) of the constants of an enum"""
    d0,n=s_md['fieldDef']; data=s_md['fpData'][0]; T=types[ti]; out=[]
    if not hasattr(enum_of,'map'): enum_of.map={f:o for f,_t,o in(struct.unpack_from('<iii',b,d0+12*i) for i in range(n//12))}
    for k,f in enumerate(fields(ti)):
        if not f[3]: continue
        o=enum_of.map.get(T['fs']+k,-1)
        if o<0: out.append((0,f[1])); continue
        at=data+o; x=b[at]
        if x<0x80: v=x
        elif x<0xc0: v=(x&0x3f)<<8|b[at+1]
        elif x<0xe0: v=(x&0x1f)<<24|b[at+1]<<16|b[at+2]<<8|b[at+3]
        elif x==0xf0: v=struct.unpack_from('<I',b,at+1)[0]
        else: v=0xffffffff
        out.append((-(v>>1)-1 if v&1 else v>>1,f[1]))
    return sorted(out)
def main():
    ap=argparse.ArgumentParser(); ap.add_argument('-o',default=W_+'pk'); ap.add_argument('--no-images',action='store_true'); args=ap.parse_args(); os.makedirs(args.o,exist_ok=True)
    with contextlib.redirect_stdout(io.StringIO()): e=U()
    import UnityPy
    A=LiveAssets.__new__(LiveAssets); A.e=e; A.ext=ext; A.files={}
    A.env=UnityPy.load(open(W_+'apk/assets/bin/Data/data.unity3d','rb').read())
    for f in A.env.files.values(): A.files.update(getattr(f,'files',{}))
    from UnityPy.streams import EndianBinaryReader
    for n in('sharedassets1.resource','sharedassets2.resource','sharedassets3.resource'): A.env.register_cab(n,EndianBinaryReader(open(W_+'apk/assets/bin/Data/'+n,'rb').read()))
    # addressable sprites: list position -> sprite of the bundle
    bun={}; addr_tab=[]
    def bundle(n):
        if n not in bun: bun[n]=UnityPy.load(W_+'apk/assets/aa/Android/'+n)
        return bun[n]
    byname_={}
    def resolve(guid,sub,typ):
        for path,t,bs in catalog.cat[guid]:
            if not t.endswith(typ): continue
            en=bundle(bs[0]); k=bs[0]
            if k not in byname_:
                byname_[k]={}
                for p,o in en.container.items():
                    byname_[k].setdefault(p.lower(),[]).append(o)
            L=[o for o in byname_[k].get(path.lower(),[]) if o.type.name==typ]
            if sub: L=[o for o in L if o.read().m_Name==sub] or L
            if L: return L[0]
        raise SystemExit('unresolved asset %s %s'%(guid,sub))
    for kind,cn,f in(('weapon','weaponManagAdress','imageAdresse'),('skin','skinManagAdress','imageAdresse'),('map','MapManagerAddress','map'),('survival','MapManagerAddress','survival'),('minigame','MapManagerAddress','minigame'),('battlemode','MapManagerAddress','battlemode')):
        d=next(v[1] for k,v in DB.items() if k[0]==e.F and v and v[0]==cn); K='addr:'+kind; ob={}
        for i,r in enumerate(d[f],1): ob[i]=resolve(r['m_AssetGUID'],r['m_SubObjectName'],'Sprite'); DB[(K,i)]=('Sprite',{'m_Name':ob[i].read().m_Name})
        A.files[K]=type('F',(),dict(objects=ob))(); addr_tab.append((K,len(ob)))
    K='addr:loader'; ob={}; loaders=[]
    for (F,p),v in list(DB.items()):
        if F==e.F and v and v[0]=='imageLoader':
            r_=v[1]['imageAdresse']
            try: o_=resolve(r_['m_AssetGUID'],r_['m_SubObjectName'],'Sprite')
            except (KeyError,SystemExit) as x: log.warning('imageLoader %s',x); continue
            i=len(ob)+1; ob[i]=o_; DB[(K,i)]=('Sprite',{'m_Name':o_.read().m_Name}); loaders.append(p)
    A.files[K]=type('F',(),dict(objects=ob))(); addr_tab.append((K,len(ob)))
    mus=next(v[1] for k,v in DB.items() if k[0]==e.F and v and v[0]=='musicManagAdress')['music']; music=[resolve(r['m_AssetGUID'],'','AudioClip') for r in mus]
    import copy; clean={k:copy.deepcopy(v) for k,v in DB.items() if k[0]==e.F}; first=[e.s.tr[r]['m_GameObject']['m_PathID'] for r in e.s.roots]; seen_=list(ext[e.F])
    with contextlib.redirect_stdout(io.StringIO()): e.boot(); e.step(1/30)
    # prefabs that game code can instantiate become inactive roots
    tmpl={}
    for k in list(e.obj):
        v=DB[k]
        if k[0]!=e.F and v and v[0]=='GameObject' and not any(s_ in v[1]['m_Name'] for s_ in('Wifi','Network','Map','Player','Match','WIfi')) or k[0]!=e.F and v and v[0]=='GameObject' and v[1]['m_Name']=='PlayerData':
            n=len(e.log); g,_=e.clone(e.obj[k]); e.go[g]['m_Name']=v[1]['m_Name']; e.go[g]['prefab']=1; tmpl[e.obj[k]]=g
    log.info('prefabs %d: %s',len(tmpl),[e.go[g]['m_Name'] for g in tmpl.values()])
    wd=world.World(e)
    # the menu as it is before anything ran, for every time its scene is loaded
    DB.update({('menu',k[1]):v for k,v in clean.items()}); ext['menu']=seen_; wd.roots_menu=wd.clone('menu',first,3); wd.bring()
    for n in RUNTIME: e.kl(('t',tname[n]))
    for n in('GradientColorKey','GradientAlphaKey'): e.kl(('arr',n,tname['UnityEngine.'+n]))
    A.packs=UnityPy.load(*[W_+'apk/assets/aa/Android/'+n for n in os.listdir(W_+'apk/assets/aa/Android') if any(x in n for x in('mapgroup','weapongroup','skingroup','skinassets','mappreview','builtinsh','music'))])
    for f in A.packs.files.values(): A.files.update({k:v for k,v in getattr(f,'files',{}).items() if hasattr(v,'objects')})
    for g in list(e.go):
        if g not in e.s.t_of: continue
        e.mo(g)
        for c in e.go[g]['m_Component']: e.mo(c['component']['m_PathID'])
    for K,n in addr_tab:
        for i in range(n): e.mo(i+1,K)
    built=collections.Counter(); failed=collections.Counter()
    for g in [h for r in list(e.go) if e.go[r].get('prefab') for h in e.subtree(r)]:   # fields without a serialized value get it from the constructor
        for c in e.go[g]['m_Component']:
            p=e.mo(c['component']['m_PathID']); v=DB.get((e.F,c['component']['m_PathID']))
            if not p or not v or not v[1] or 'm_Script' not in v[1] or v[0] not in tname or types[tname[v[0]]]['img']!=GAME: continue
            cc=byname.get((v[0],'.ctor')); keep=[]; ti=tname[v[0]]
            if not cc or not cc[0]['a']: continue
            while ti is not None:
                for f in fields(ti):
                    if not f[2] and not f[3] and f[0]>=0x18 and f[1] in v[1]: keep.append((p+f[0],bytes(e.u.mem_read(p+f[0],e.fsize(f[4],f[5])))))
                pp=tdef[ti][4]; ti=cls(ty(pp)[1]) if pp>=0 else None
            try:
                with contextlib.redirect_stdout(io.StringIO()): e.call(cc[0]['a'],[p])
                built[v[0]]+=1
            except Exception as x: failed[v[0]+' '+str(x)[:90].replace('\n',' ')]+=1
            for a_,b_ in keep: e.u.mem_write(a_,b_)
    log.info('constructors: %d objects of %d classes, failed %s',sum(built.values()),len(built),dict(failed))
    live=Live(e)
    # everything that carries a modified local position keeps it
    class Solver(xmenu.Solver):
        def solve(s,t,parent=None):
            super().solve(t,parent); d=s.s.tr[t]; l=d.get('loc')
            if l and any(abs(l[c]-d['m_LocalPosition'][c])>1e-4 for c in 'xy') and t in s.pos: s.pos[t]=(l['x'],l['y'])
    xmenu.Solver,xmenu.Scene=Solver,lambda a,f:live
    ns=argparse.Namespace(default_font=('sharedassets0.assets',20),legacy_font=('sharedassets1.assets',575))
    # sprites that only code refers to
    keep=[k for k in e.obj if DB.get(k) and DB[k][0]=='Sprite']; far=art.Art(args.o+'/art.xpk'); near=xmenu.Out.pixels
    def pixels(s,ref,im): return far.put(im) if ref[0].startswith('CAB') or ref[0]=='sharedassets2.assets' else near(s,ref,im)
    xmenu.Out.pixels=pixels
    old=xmenu.Out.__init__
    def ini(s,a):
        old(s,a)
        for k in keep: s.image(k)
    xmenu.Out.__init__=ini
    for g,d in e.go.items():
        for p,t,c in live.comps.get(g,()):
            if t=='SpriteRenderer' and 'm_FlipX' not in c: c.update(m_FlipX=0,m_FlipY=0)
    s,out,nodes,draws,mats,buttons,index=xmenu.export(A,ns)
    props=world.Props(wd,A,out)   # its pictures have to be known before the table of images is written
    for g in e.go:
        for c in e.go[g]['m_Component']:
            v=DB.get((e.F,c['component']['m_PathID']))
            if v and v[1] and v[0] in('LineRenderer','ParticleSystemRenderer'): props.material(v[1]['m_Materials']); props.material(v[1]['m_Materials'][1:])
    for p,d in list(e.data.items()):   # curves and gradients that scripts evaluate: the native pointer becomes a place in the table of parameters
        if isinstance(d,dict) and e.q(p+16)==0 and e.q(p) in e.kinfo:
            n_=e.tn(p)
            if n_=='UnityEngine.AnimationCurve' and 'm_Curve' in d: e.wq(p+16,props.add(props.curve(d)))
            if n_=='UnityEngine.Gradient' and 'm_NumColorKeys' in d: e.wq(p+16,props.add(props.grad(d)))
    tables=[out.images,out.fonts,mats,nodes,draws]; recs=[b''.join(struct.pack('>%dI'%len(r),*[x&0xffffffff if isinstance(x,int) else x for x in r]) for r in t) for t in tables]
    head=12+8*len(tables)+4; at=head; dirs=b''
    for t,r in zip(tables,recs): dirs+=struct.pack('>2I',len(t),at); at+=len(r)
    at=(at+31)&~31
    with open(args.o+'/menu.xpk','wb') as f: f.write(struct.pack('>4s2I',b'XPM1',1,at+len(out.blob))+dirs+struct.pack('>I',at)+b''.join(recs).ljust(at-head,b'\0')+out.blob)
    log.info('menu.xpk %.1f MB, %d nodes',(at+len(out.blob))/1e6,len(nodes))
    log.info('art.xpk %.1f MB',far.at/1e6)
    # --- code
    drawof={}
    for g,n in index.items(): drawof[n]=nodes[n][3]
    extra=set()
    def calls(o):
        if isinstance(o,dict):
            if 'm_MethodName' in o and o['m_Target']['m_PathID']:
                t_=o['m_Target']; p=e.mo(t_['m_PathID'],e.F if not t_['m_FileID'] else ext[e.F][t_['m_FileID']-1]); ti=e.tyof(p) if p else None; m=e.method(ti,o['m_MethodName']) if ti is not None else None
                if m: extra.update(x['a'] for x in byname[(full(m['t']),m['n'])] if x['a'])
            for x in o.values(): calls(x)
        elif isinstance(o,list):
            for x in o: calls(x)
    for (F,p),v in list(DB.items()):
        if F==e.F and v and v[1]: calls(v[1])
    extra.add(byname[('MenuManager','SetArrowMap')][0]['a'])
    extra.add(byname[('AdManager','cmu')][0]['a'])   # MAX: the reward of a watched video
    funcs,sl=closure(e,extra)
    # static constructors run ahead of time; the network classes only register remote calls there
    def net(ti):
        while ti is not None:
            if types[ti]['n'] in('NetworkBehaviour','NetworkManager'): return True
            p=tdef[ti][4]; ti=cls(ty(p)[1]) if p>=0 else None
    for _ in range(3):
        for k,key in list(e.kinfo.items()):
            if key[0]=='t' and e.rd(k+0xe0,'<I')==0:
                e.wr(k+0xe0,'<I',1); e.ctored.add(k); cc=byname.get((full(key[1]),'.cctor'))
                if cc and cc[0]['a'] and cc[0]['a'] not in e.H and (types[key[1]]['img']==GAME or types[key[1]]['n'] in NCLS) and not net(key[1]):
                    try: e.call(cc[0]['a'],[0])
                    except Halt as x: log.warning('cctor %s: %s',full(key[1]),str(x)[:200])
    imps={}; tr=recomp.Tr(set(funcs),lambda a:imps.setdefault(a,len(imps)))
    L={a:tr.fn(a,size(a)) for a in funcs}
    if tr.bad: raise SystemExit('untranslated %s'%tr.bad)
    # virtual and delegate targets that are modelled rather than translated
    ind=set()
    for k in e.kinfo:
        key=e.kinfo[k]; ti=key[1] if key[0]=='t' else None
        if ti is None: continue
        for i in range(tdef[ti][16+5]):
            v=e.q(k+0x138+16*i)
            if v in e.H and v not in(e.TRAP,): ind.add(v)
    for p,o in e.objs.items():
        if o[0]=='MI':
            v=e.q(p)
            if v in e.H: ind.add(v)
    ind.add(byname[('UnityEngine.EventSystems.PointerEventData','get_position')][0]['a'])
    for c_,n_ in(('System.String','ToString'),('System.Object','ToString'),('System.Object','Equals'),('System.Object','GetHashCode'),('UnityEngine.Object','ToString'),('UnityEngine.Object','Equals'),('UnityEngine.Object','GetHashCode'),('System.Int32','ToString'),('System.Single','ToString'),('System.Boolean','ToString')):   # only reached through the table of an object
        ind|={m['a'] for m in byname.get((c_,n_),[]) if m['pc']==(1 if n_=='Equals' else 0) and m['a'] and not m['static']}
    ind|={m['a'] for n in LIFE for m in byname.get(('imageLoader',n),[]) if m['a'] in e.H}   # called by the engine
    for a in ind: imps.setdefault(a,len(imps))
    def nm(a):
        if a in addr:
            m=addr[a][0]; return mname(m)+'('+','.join(p[1] for p in params(m))+')'
        if a in gmp: return 'G:'+specname(gmp[a][0])+'('+','.join(p[1] for p in params(midx[spec(gmp[a][0])[0]]))+')'
        h=e.H.get(a); 
        if isinstance(h,tuple): return 'abs:'+h[1]
        import plt; n=plt.names().get(a)
        return 'libc:'+n if n else 'rt:%x'%a
    cstr={a:e.S(STR[a]) for a in imps if a in STR}
    bid=zlib.crc32(b''.join(struct.pack('<I',a) for a in funcs)+b''.join(struct.pack('<I',a) for a in imps))
    G=args.o+'/gen'; os.makedirs(G,exist_ok=True)
    def wr(p,s_):
        if not os.path.exists(p) or open(p).read()!=s_: open(p,'w').write(s_)
    wr(G+'/decl.h','#include "vm/cpu.h"\nnamespace vm {\n'+''.join('void f_%x(Cpu& c);\n'%a for a in funcs)+'}\n')
    K=8; parts=[[] for _ in range(K)]; w=[0]*K
    for a in sorted(funcs,key=lambda a:(-len(L[a]),a)): i=w.index(min(w)); parts[i].append(a); w[i]+=len(L[a])
    for i,p in enumerate(parts): wr(G+'/code%d.cpp'%i,'#include "decl.h"\nnamespace vm {\n'+''.join('void f_%x(Cpu& c) {\n  Flags f{}; (void)f;\n%s\n}\n'%(a,L[a]) for a in p)+'}\n')
    q_=lambda s_:'"'+s_.replace('\\','\\\\').replace('"','\\"')+'"'
    wr(G+'/tables.cpp','#include "decl.h"\n#include "vm/vm.h"\nnamespace vm {\nextern const uint32_t kBuild = 0x%xu;\nextern const Target kTargets[] = {\n'%bid+''.join('{0x%xu, f_%x, -1},\n'%(a,a) if a in L else '{0x%xu, nullptr, %d},\n'%(a,imps[a]) for a in sorted(set(funcs)|{a for a in imps if a not in STR}))+'};\nextern const uint32_t kTargetCount = sizeof kTargets / sizeof *kTargets;\nextern const ImportName kImports[] = {\n'+''.join('{%s, 0x%xu},\n'%(q_(nm(a)) if a not in cstr else 'nullptr',cstr.get(a,0)) for a in imps)+'};\nextern const uint32_t kImportCount = sizeof kImports / sizeof *kImports;\n}\n')
    log.info('classes %s',collections.Counter(types[gmeth(a)['t']]['n'] for a in funcs).most_common(60))
    log.info('%d functions, %d imports, %d strings',len(funcs),len(imps),len(cstr))
    # method descriptors get the facts the runtime needs
    def elem(n,ix):
        return SZ.get(n) or (e.fsize(n,ix) if isinstance(ix,int) else 8), 1 if n=='string' else 2 if n=='float' else 3 if n in HFA else 0
    ti_List=next(t['i'] for t in types if full(t['i'])=='System.Collections.Generic.List`1')
    def tclass(n,ix):
        for va_ in(): pass
        if isinstance(ix,int): return e.kl(('t',ix))
        m={'string':'System.String','object':'System.Object','int':'System.Int32','float':'System.Single','bool':'System.Boolean'}
        return e.kl(('t',tname[m[n]])) if n in m else 0
    none=e.alloc(0x200); e.wq(none+0xc0,e.alloc(0x200))   # declaring class of generic methods: only its empty context table is read
    for p,o in list(e.objs.items()):
        if o[0]!='MI': continue
        if not e.q(p+0x20): e.wq(p+0x20,none)
        k,i=o[1]; m=midx[i if k=='m' else spec(i)[0]]; e.wr(p+0x48,'<I',int(m['static']))
        if k=='s':
            _,c,j=spec(i); a=instargs(j) or instargs(c)
            if a:
                n,ix=a[0]; ix=ix if isinstance(ix,int) else None; e.wq(p+0x30,tclass(n,ix)); e.wq(p+0x38,e.kl(('arr',n,ix))); sz,kd=elem(n,ix); e.wr(p+0x4c,'<II',sz) if 0 else e.wr(p+0x4c,'<I',sz); e.wr(p+0x50,'<I',kd)
                if ('gen','List<%s>'%n,ti_List) in e.klass or full(m['t'])=='System.Linq.Enumerable': e.wq(p+0x40,e.kl(('gen','List<%s>'%n,ti_List)))
    # typeof(X): class, then the values for an enum
    for p,o in list(e.objs.items()):
        if o[0]=='TYPE':
            n_,ix_=o[1]; e.wq(p,e.klty(e.q(p)) if e.q(p)>>32==0 and e.q(p) not in e.kinfo else e.q(p)); q_v=enum_of(ix_) if isinstance(ix_,int) and isenum(ix_) else []
            if q_v:
                a_=e.arr('int',None,len(q_v)); e.wq(p+8,a_)
                for i_,(v_,_n) in enumerate(q_v): e.wr(a_+32+4*i_,'<i',v_)
    names={'Transform':'UnityEngine.Transform','GameObject':'UnityEngine.GameObject'}
    lk=e.kl(('gen','List<Transform>',ti_List)); next((1 for y in e.klass if y[0]=='arr' and y[1]=='string'),0) or e.kl(('arr','string',None))  # 'string[]' is always there
    for k,key in list(e.kinfo.items()):
        if key[0]=='gen' and key[1].startswith('List<'):
            n=key[1][5:-1]; ix=next((t['i'] for t in types if t['n']==n),None); sz,kd=elem(n,ix); e.wr(k+0x10,'<I',sz); e.wr(k+0x14,'<I',kd); e.wq(k+0x18,next((x for y,x in e.klass.items() if y[0]=='arr' and y[1]==n),None) or e.kl(('arr',n,ix)))
            e.wr(k+0x1c,'<I',2 if sz==8 and not(ix is not None and isvalue(ix)) and n not in SZ else 0)
        if key[0]=='arr':
            if not e.q(k+0x40): e.wq(k+0x40,tclass(key[1],key[2]) or 0)   # element class, for covariant stores
            e.wr(k+0x10,'<I',elem(key[1],key[2])[0]); e.wr(k+0x1c,'<I',int(key[1] not in SZ and key[1] not in HFA and not(isinstance(key[2],int) and isvalue(key[2]))))
        if key[0]=='t' and not isvalue(key[1]):
            t_=key[1]; n=0x20
            while t_ is not None:
                n=max([n]+[f[0]+e.fsize(f[4],f[5]) for f in fields(t_) if not f[2]]); pp=tdef[t_][4]; t_=cls(ty(pp)[1]) if pp>=0 else None
            e.wr(k+0x10,'<I',(n+7)&~7)
        if key[0]=='t' and isvalue(key[1]): e.wr(k+0x10,'<I',max(1,{'Int32':4,'Single':4,'Boolean':1,'Int64':8,'Double':8,'Char':2,'Byte':1}.get(types[key[1]]['n']) or e.fsize(types[key[1]]['n'],key[1])))
    # --- tables
    blob=bytearray(b'\0'); sid={'':0}
    def st(x):
        if x not in sid: sid[x]=len(blob); blob.extend(x.encode()+b'\0')
        return sid[x]
    T={}
    def tab(n,rows): T[n]=rows
    fl=lambda v:struct.unpack('>I',struct.pack('>f',v))[0]
    node_of=lambda p:index[e.gopid(p)] if p and e.gopid(p) in index else 0xffffffff
    comps=[]; nrow=[None]*len(nodes); persist=[]; ui=[]; meth={}; lay=[]; evs=[]
    def pcalls(owner,ev,lst):
        for c in lst:
            if not c['m_CallState'] or not c['m_Target']['m_PathID']: continue
            k=(e.F,c['m_Target']['m_PathID']) if not c['m_Target']['m_FileID'] else (ext[e.F][c['m_Target']['m_FileID']-1],c['m_Target']['m_PathID'])
            p=e.mo(k[1],k[0]); ti=e.tyof(p); md=c['m_Mode']; ar=c['m_Arguments']; m=e.method(ti,c['m_MethodName']) if ti is not None else None
            if not m: log.warning('no method %s',c['m_MethodName']); continue
            t2=m['t']; want=[x for x in byname[(full(t2),m['n'])] if x['pc']==(0 if md==1 else 1)]; m=want[0] if want else m
            if m['a'] not in L and m['a'] not in imps: log.warning('event target %s not translated',mname(m)); continue
            oa=ar['m_ObjectArgument']; arg={3:ar['m_IntArgument'],4:fl(ar['m_FloatArgument']),5:e.S(ar['m_StringArgument']),6:int(ar['m_BoolArgument']),2:e.mo(oa['m_PathID']) if oa['m_PathID'] else 0}.get(md,0)
            persist.append((owner,ev,p,m['a'],md,arg&0xffffffff))
    P=lambda c,n:e.mo(c[n]['m_PathID']) if n in c and c[n]['m_PathID'] else 0
    for g,n in index.items():
        t=e.s.t_of[g]; d=e.s.tr[t]; c0=len(comps); L_=-1
        for c in e.go[g]['m_Component']:
            pid=c['component']['m_PathID']; v=DB.get((e.F,pid)); 
            if not v: continue
            p=e.mo(pid); cn=sn(v[0]); game=v[0] in tname and types[tname[v[0]]]['img']==GAME and v[1] and 'm_Script' in v[1]
            kd=KIND.get(cn,OTHER) if not game else (SCRIPT if cn not in SKIP else OTHER)
            dr=drawof[n] if kd in(1,2,3,4,5) else 0xffffffff; aux=[0,0,0,0]
            if v[0].startswith('UnityEngine.UI') or v[0].startswith('TMPro') or kd in(8,9,10,11,12,13,14,17,18,19,20):
                x=v[1]
                if kd==7: ev=e.sub(p,'click'); evs.append((ev,p)); aux[0]=ev; pcalls(p,0,x['m_OnClick']['m_PersistentCalls']['m_Calls'])
                if kd==8: aux=[fl(x['m_Offset']['x']),fl(x['m_Offset']['y'])]+([fl(x['m_Size']['x']),fl(x['m_Size']['y'])] if 'm_Size' in x else [fl(2*x.get('m_Radius',0))]*2)
                if kd==19:
                    for r in x['m_Delegates']: pcalls(p,r['eventID'],r['callback']['m_PersistentCalls']['m_Calls'])
                if kd==10: aux=[P(x,'m_HandleRect'),fl(x['m_Size']),x['m_Direction'],0]; pcalls(p,10,x['m_OnValueChanged']['m_PersistentCalls']['m_Calls'])
                if kd==11: aux=[P(x,'m_Content'),P(x,'m_Viewport'),P(x,'m_VerticalScrollbar'),x['m_Horizontal']|x['m_Vertical']<<1]; pcalls(p,11,x['m_OnValueChanged']['m_PersistentCalls']['m_Calls'])
                if kd==12: aux=[P(x,'m_TextComponent'),x['m_CharacterLimit'],P(x,'m_Placeholder'),0]; [pcalls(p,12+i_,x[f_]['m_PersistentCalls']['m_Calls']) for i_,f_ in enumerate(('m_OnValueChanged','m_OnEndEdit')) if f_ in x]
                if kd==13: aux=[P(x,'graphic'),0,0,0]; pcalls(p,14,x['onValueChanged']['m_PersistentCalls']['m_Calls'])
                if kd==14: aux=[P(x,'m_Template'),P(x,'m_CaptionText'),P(x,'m_ItemText'),0]; pcalls(p,15,x['m_OnValueChanged']['m_PersistentCalls']['m_Calls'])
                if kd==9: r_=A.ref(e.F,x['m_audioClip']) if 'm_audioClip' in x and x['m_audioClip']['m_PathID'] else None; aux=[e.mo(r_[1],r_[0]) if r_ else 0,fl(x.get('m_Volume',1.0)),int(x.get('Loop',0)),int(x.get('m_PlayOnAwake',0))]
                if kd==18: aux=[x['m_HorizontalFit'],x['m_VerticalFit'],0,0]
                if kd==20: aux=[x['m_IgnoreLayout'],0,0,0]
                if kd==17:
                    L_=len(lay); pd=x['m_Padding']; gr=cn[0]=='G'; sp=x['m_Spacing']
                    lay.append((int(gr),pd['m_Left'],pd['m_Right'],pd['m_Top'],pd['m_Bottom'],x['m_ChildAlignment'],fl(sp['x'] if gr else sp),fl(sp['y'] if gr else 0),fl(x['m_CellSize']['x'] if gr else 0),fl(x['m_CellSize']['y'] if gr else 0),x['m_Constraint'] if gr else x['m_ChildForceExpandWidth'],x['m_ConstraintCount'] if gr else 0,x['m_StartAxis'] if gr else 0,x['m_StartCorner'] if gr else 0))
            gid_=lambda v:v[1]['m_GameObject']['m_PathID'] if v[1] and 'm_GameObject' in v[1] else None
            k=e.q(p)
            if k not in e.kinfo: k=e.kl(('t',tname.get(v[0],tname.get('UnityEngine.'+v[0])))); log.warning('class of a %s restored',v[0]); e.wq(p,k)   # a field of a generic base has no offset here
            fls=int(bool(v[1].get('m_Enabled',1)) if v[1] else 1)|(2 if pid in e.awoken else 0)|(4 if pid in e.started else 0)|(8 if v[1] and v[1].get('m_RaycastTarget') else 0)|(16 if gid_(v) in e.seen else 0)
            comps.append([p,k,n,kd,fls,dr]+[a&0xffffffff for a in aux]+[props.of(g,cn,v[1]) if v[1] and cn in world.WORLD else 0])
            if game and k not in meth and kd==SCRIPT:
                r=meth[k]=[]; ti=tname[v[0]]; have=set()
                while ti is not None and types[ti]['img']==GAME:
                    for m in midx.values():
                        if m['t']==ti and (m['a'] in L or m['a'] in imps and full(m['t'])=='imageLoader') and (m['n'],m['pc']) not in have and not m['static']: have.add((m['n'],m['pc'])); r.append((k,st(m['n']),m['a'],m['pc']))
                    pp=tdef[ti][4]; ti=cls(ty(pp)[1]) if pp>=0 else None
        a0,a1,pv=(d.get(x_) or {'x':0.5,'y':0.5} for x_ in('m_AnchorMin','m_AnchorMax','m_Pivot'))
        nrow[n]=[e.mo(g),e.mo(t),st(e.tag(g)),fl(a0['x']),fl(a0['y']),fl(a1['x']),fl(a1['y']),fl(pv['x']),fl(pv['y']),c0,len(comps)-c0,L_&0xffffffff,int(e.go[g].get('prefab') or 0),int('m_AnchorMin' in d),e.go[g]['m_Layer']]+[fl(d['m_LocalRotation'][c_]) for c_ in 'xyzw']
    for cn in ADDED:
        k=e.kl(('t',tname[cn]))
        if k not in meth: meth[k]=[(k,st(m['n']),m['a'],m['pc']) for m in midx.values() if m['t']==tname[cn] and (m['a'] in L or m['a'] in imps and full(m['t'])=='imageLoader') and not m['static']]
    tab('node',nrow); tab('comp',comps); tab('layout',lay); tab('persist',persist); tab('method',[r for l in meth.values() for r in l]); tab('event',evs)
    # order in which scripts were woken: Update runs in it
    tab('order',[(e.mo(p),) for p,v in e.L])
    co_=[]
    for k,key in e.kinfo.items():
        if key[0]=='t' and types[key[1]]['img']==GAME:
            for m in byname.get((full(key[1]),'MoveNext'),[]):
                if m['a'] in L: co_.append((k,m['a'],next((f[0] for f in fields(key[1]) if 'current' in f[1] or f[4]=='object'),0)))
    tab('coro',co_)
    opt=[]
    for (F,p),v in list(DB.items()):
        if F==e.F and v and v[0]=='UnityEngine.UI.Dropdown':
            q=e.mo(p)
            for o in e.data[q].get('opts') or [o['m_Text'] for o in v[1]['m_Options']['m_Options']]: opt.append((q,st(o)))
    tab('option',opt)
    clip={}; aud=[]; pcm=bytearray()
    def sound(obj,key):
        d=xpack.decode_clip(obj.read(),600)
        if not d: return
        clip[key]=len(aud); aud.append((len(pcm),len(d)//4)); pcm.extend(d)
    ks=[k for k in e.obj if DB.get(k) and DB[k][0]=='AudioClip']; sfx=art.Far(args.o+'/sound.xpk',b'XSND')
    for k,d in zip(ks,art.sounds([A.files[k[0]].objects[k[1]] for k in ks])):
        if not d: log.warning('clip %s is empty',DB[k][1] and DB[k][1].get('m_Name')); continue
        clip[k]=len(aud)
        if k[0].startswith('CAB') or k[0]=='sharedassets2.assets': aud.append((art.FAR|sfx.write(d)//art.UNIT,len(d)//4))   # the fight's stay in a file of their own
        else: aud.append((len(pcm),len(d)//4)); pcm.extend(d)
    log.info('sound.xpk %.1f MB, menu sounds %.1f MB',sfx.at/1e6,len(pcm)/1e6)
    mbase=len(aud)
    for i,o in enumerate(music): sound(o,('music',i))
    tab('audio',aud)
    ass=[]
    for k,p in e.obj.items():
        t_=DB[k][0] if DB.get(k) else ''
        if t_=='Sprite': ass.append((p,1,out.image_ids.get(k,-1)&0xffffffff))
        elif t_=='AudioClip' and k in clip: ass.append((p,2,clip[k]))
    for p,g in tmpl.items(): ass.append((p,3,index[g]))
    tab('asset',ass)
    import pickle; pickle.dump((dict(index),dict(out.image_ids)),open(args.o+'/ids.pkl','wb'))
    tab('addr',[(['addr:weapon','addr:skin','addr:map','addr:survival','addr:minigame','addr:battlemode','','addr:loader'].index(K),e.mo(loaders[i]) if K=='addr:loader' else i,e.mo(i+1,K)) for K,n in addr_tab for i in range(n)]+[(7,e.mo(wd.map[('menu',loaders[i])]),e.mo(i+1,'addr:loader')) for i in range(len(loaders)) if ('menu',loaders[i]) in wd.map]+[(6,i,mbase+i) for i in range(len(music))])
    tab('guid',[(st(k),T,e.mo(q[1],q[0])) for k,l in wd.guid.items() for T,q in l if e.mo(q[1],q[0])])
    late={}
    for F_,f_ in A.files.items():
        for o in getattr(f_,'objects',{}).values():
            if o.type.name=='MonoScript':
                z=o.read()
                if z.m_ExecutionOrder: late[(z.m_Namespace+'.' if z.m_Namespace else '')+z.m_ClassName]=z.m_ExecutionOrder
    log.info('execution order %s',late); tab('rank',[(k,late[full(y[1])]) for k,y in e.kinfo.items() if y[0]=='t' and full(y[1]) in late]); tab('prop',[(x,) for x in props.t])
    tab('invoke',[(fl(x[0]-e.t),x[1],st(x[2]),fl(x[3])) for x in e.sched])
    if e.co: log.warning('%d coroutines alive at the snapshot',len(e.co))
    KD={'lx':0,'ly':1,'scale':2,'local':3,'alpha':4}
    EZ=['linear','InBack','InCubic','InOutBack','InOutSine','OutBack','OutCubic','OutElastic']
    tw=[]
    for x in e.tw:
        to=x['to'] if isinstance(x['to'],(list,tuple)) else [x['to']]; to=[float(t_) for t_ in to]+[0.0]*3
        tw.append((x['h'],index.get(x['go'],-1)&0xffffffff,KD[x['kind']],fl(to[0]),fl(to[1]),fl(to[2]),fl(x['time']),fl(x['delay']),EZ.index(x['ease']),{0:0}.get(x['loop'],1),fl(x['t0']-e.t),x['done'][0] if x['done'] else 0))
    tab('tween',tw)
    tab('listen',[(e.sub(e.mo(k[1]),'click') and next(a for a,b_ in evs if b_==e.mo(k[1])) if isinstance(k,tuple) else k,d) for k,l in e.listen.items() for d in l if d and not(isinstance(k,int) and any(e.listen.get(k) is e.listen.get(z) for z in e.listen if isinstance(z,tuple)))])
    tab('pref',[(st(k),0 if isinstance(v,int) else 1 if isinstance(v,float) else 2,v&0xffffffff if isinstance(v,int) else fl(v) if isinstance(v,float) else st(v)) for k,v in e.prefs.items() if isinstance(v,(int,float,str))])
    tab('klass',[(k,st(full(y[1]) if y[0]=='t' else (y[1]+'[]' if y[0]=='arr' else y[1]))) for k,y in e.kinfo.items()])
    def off(c,n): return next(f[0] for f in fields(tname[c]) if f[1]==n)
    con={}
    for n,c in(('Dropdown.m_Value','UnityEngine.UI.Dropdown'),('Dropdown.m_OnValueChanged','UnityEngine.UI.Dropdown'),('Scrollbar.m_Value','UnityEngine.UI.Scrollbar'),('Scrollbar.m_OnValueChanged','UnityEngine.UI.Scrollbar'),('Toggle.m_IsOn','UnityEngine.UI.Toggle'),('Button.m_OnClick','UnityEngine.UI.Button'),('Selectable.m_Interactable','UnityEngine.UI.Selectable'),('Image.m_Sprite','UnityEngine.UI.Image'),('Image.m_FillAmount','UnityEngine.UI.Image'),('TMP_InputField.m_Text','TMPro.TMP_InputField'),('ScrollRect.m_OnValueChanged','UnityEngine.UI.ScrollRect'),('TMP_InputField.m_OnEndEdit','TMPro.TMP_InputField'),('TMP_InputField.m_OnValueChanged','TMPro.TMP_InputField')): con[n]=off(c,n.split('.')[1])
    kG,kM=e.kl(('t',tname['GameManager'])),e.kl(('t',tname['MenuManager']))
    con['GameManager.instance']=e.q(kG+0xb8)+off('GameManager','instance'); con['GameManager.Survival']=off('GameManager','Survival')
    con['MenuManager.instance']=e.q(kM+0xb8)+next(f[0] for f in fields(tname['MenuManager']) if f[2] and 'BackingField' in f[1]); con['MenuManager.SetArrowMap']=byname[('MenuManager','SetArrowMap')][0]['a']
    for k,key in e.kinfo.items():
        if key[0]=='t' and isenum(key[1]) and types[key[1]]['img']==GAME:
            for v_,n_ in enum_of(key[1]): con['enum.%d.%d'%(k,v_)]=st(n_)
    con['AdManager.reward']=byname[('AdManager','cmu')][0]['a']
    for f_ in('CanInteract','coins','weaponIndex'): con['AdManager.'+f_]=off('AdManager',f_)
    con['time']=fl(e.t); con['fixed']=fl(e.fixed); con['fixed.rest']=fl(e.acc); con['UnityEngine.Input']=0
    # what the fight scene loads for each choice of the menu, by the names tools/xpack.py gives them
    fight=lambda cn,f:next(v[1] for k,v in DB.items() if k[0]=='level2' and v and v[0]==cn)[f]
    paths=lambda l:[(catalog.cat.get(r['m_AssetGUID']) or [('',)])[0][0] for r in l]
    for i,q in enumerate(paths(fight('weaponChoose','weapons')),1):
        if q.startswith('Assets/WeaponList/Weapon/'): con['fight.weapon.'+q.split('/')[3]]=i
    arenas={}
    for o in [o for n in os.listdir(W_+'apk/assets/aa/Android') if 'mapgroup' in n for o in bundle(n).objects]:
        if o.type.name=='MonoBehaviour':
            try: a=o.read()
            except Exception: continue
            if hasattr(a,'Prefab') and hasattr(a,'StartColor') and a.Prefab: arenas[a.Prefab.path_id]=a.Name
    boxes={}
    for i,r in enumerate(fight('GameBegin','map'),1):
        o=resolve(r['m_AssetGUID'],'','GameObject')
        if o.path_id in arenas: con['fight.arena.'+arenas[o.path_id]]=i
    log.info('fight: %d arenas, %d weapons',sum(k.startswith('fight.a') for k in con),sum(k.startswith('fight.w') for k in con))
    tab('const',[(st(k),v&0xffffffff) for k,v in con.items()])
    # memory image
    pages={}
    for s_ in tr.pages|{x&~0xfff for x in sl}:
        for pg in(s_>>16,(s_+0x1fff)>>16): pages[pg]=1
    for pg in range(e.HEAP>>16,(e.hp+0xffff)>>16): pages[pg]=1
    img=bytearray(); prow=[]
    for pg in sorted(pages): prow.append((pg,len(img))); img+=e.u.mem_read(pg<<16,65536)
    tab('page',prow)
    N=['page','coro','option','node','comp','layout','persist','method','event','order','audio','asset','addr','invoke','tween','listen','pref','klass','const','guid','rank','prop']; assert set(N)==set(T),set(N)^set(T)
    con_at=20+8*len(N)+4*4; pos=con_at; d_=b''; body=b''
    for n in N:
        r=b''.join(struct.pack('>%dI'%len(x),*[int(y)&0xffffffff for y in x]) for x in T[n]); d_+=struct.pack('>2I',len(T[n]),pos); body+=r; pos+=len(r)
    a1=pos; pos+=len(blob); a2=(pos+31)&~31; pos=a2+len(img); a3=(pos+31)&~31; pos=a3+len(pcm)
    with open(args.o+'/code.xpk','wb') as f:
        f.write(struct.pack('>4s4I',b'XVM1',1,pos,bid,e.hp)+d_+struct.pack('>4I',a1,a2,a3,len(blob))+body+blob); f.write(b'\0'*(a2-f.tell())); f.write(img); f.write(b'\0'*(a3-f.tell())); f.write(pcm)
    log.info('code.xpk %.1f MB: %s',pos/1e6,{n:len(T[n]) for n in N})
if __name__=='__main__': main()

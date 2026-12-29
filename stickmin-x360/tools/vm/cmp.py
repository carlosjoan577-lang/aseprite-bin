# runs the same button script in the emulator and in the recompiled menu and compares the resulting scenes
from explore import *
import subprocess,struct
from work import W as W
IDX,IMG=pickle.load(open(W+'pk/ids.pkl','rb'))
def state(e):
    r={}
    for g,n in IDX.items():
        if g not in e.go or e.go[g].get('prefab') or g not in e.s.t_of: continue
        d=e.go[g]; t=e.s.tr[e.s.t_of[g]]; sc=t['m_LocalScale']; q={'_':e.name(g),'on':int(d['act']),'sx':round(sc['x'],2),'sy':round(sc['y'],2)}
        for c in d['m_Component']:
            v=DB.get((e.F,c['component']['m_PathID']))
            if not v or not v[1]: continue
            k=sn(v[0]); x=v[1]
            if k in('TextMeshProUGUI','TextMeshPro'): q['text']=x['m_text']; q['col']=x['m_fontColor']
            elif k in('Text','TextMesh'): q['text']=x['m_Text']; q['col']=x['m_Color']
            elif k in('Image','SpriteRenderer'): 
                q['col']=x['m_Color']; s=x['m_Sprite']; p=s['m_PathID'] if isinstance(s,dict) else ('',s)
                q['spr']=-1 if not p else (IMG.get(p[1]) or IMG.get(e.pid.get(p[1])) if isinstance(p,tuple) else IMG.get((e.F if not s['m_FileID'] else ext[e.F][s['m_FileID']-1],p)))
        if 'col' in q and 'rgba' in q['col']: q['col']=[q['col']['rgba']>>s_&255 for s_ in(0,8,16,24)]
        elif 'col' in q: c=q['col']; q['col']=[int(min(1,max(0,c[k_] if isinstance(c,dict) else c))*255+.5) for k_ in 'rgba']
        r[n]=q
    return r
def pyrun(e,script):
    e.warn.clear()
    for a in script:
        if a[0]=='+': e.run(float(a[1:]))
        else: go(e,find(e,a))
    return state(e),{k:v for k,v in e.prefs.items()},dict(e.warn)
def cpp(script):
    o=subprocess.run([W+'menu-host',W+'pk/menu.xpk',W+'pk/code.xpk',*script,'dump'],capture_output=True,text=True,errors='replace').stdout.split('\n'); r={}; names={}; pr={}; lg=[]
    for l in o:
        if l.startswith('= '):
            f=l[2:].split('|'); n=int(f[0]); q={'on':int(f[2]),'sx':round(float(f[5]),2),'sy':round(float(f[6]),2)}; names[n]=f[1]
            if len(f)>7:
                q['col']=[int(f[9])>>s&255 for s in(24,16,8,0)]
                if f[7] in('1','4'): q['spr']=int(f[10])
                else: q['text']='|'.join(f[11:])
            r[n]=q
        elif l.startswith('pref= '): k,v=l[6:].split('|',1); pr[k]=v
        else: lg.append(l)
    return r,names,pr,lg
def diff(p,c):
    ps,pp,_=p; cs,names,cp,lg=c; D=[]
    vis={}
    for n,q in ps.items():
        z=cs.get(n)
        if z is None: D.append((n,names.get(n),'gone')); continue
        if '_' in q and q.pop('_')!=names.get(n): continue
        for k,v in q.items():
            w=z.get(k)
            if k=='text': v=v.replace('\n','~')
            if k in('sx','sy') and w is not None and abs(v-w)<0.03: continue
            if k=='col' and w and max(abs(a-b) for a,b in zip(v,w))<3: continue
            if v!=w: D.append((n,names.get(n,'').replace('Canvas/SafeAreaFitter','~'),k,v,w))
    for k in set(pp)|set(cp):
        a,b=pp.get(k),cp.get(k)
        if str(a)!=str(b) and not(isinstance(a,float) and b and abs(a-float(b))<1e-3): D.append(('pref',k,a,b))
    return D
IGN=('Canvas','upgradePanel','CanvasNotEnoughCoins 2','Main Camera/Canvas','RewardWeapon/Canvas','NetworkSceneManager/UI Canvas','MyNetworkManager/Canvas (1)','Daily Rewards Landscape (1)/Canvas')
def keep(d):
    if d[0]=='pref' and (isinstance(d[2],int) and d[3] and '[]' in d[3] or 'List<' in str(d[3])): return 0
    if d[0]=='pref' and d[1] in('LastTimeClickedHuhuhuhu',): return 0
    n=d[1] or ''
    if d[1] is None or d[2]=='spr' and d[3] is None or d[2]=='text' and d[3:]==('\u200b','') or n.endswith(('bottom/Sablier','Dropdown/Label','PL3/Label','PL4/Label','PL2/Label')) or n.startswith('RankData/'): return 0
    if d[2] in('sx','sy') and (n in IGN or 'NEW' in n.upper() or 'Sliding Area' in n or 'star' in n or 'Noads' in n): return 0
    return not n.endswith(('bottom/TimeLeftHuhu','FreeAdsPan100/title/clickLeft'))
def one(e,s):
    p=pyrun(e,s); c=cpp(s); D=[d for d in diff(p,c) if keep(d)]
    return D,[l for l in c[3] if l.startswith(('unmod','NOT','call to','no method','huge','guest','coroutine w'))],c[3],p[2],sum(l.startswith(('exception','bad acc')) for l in c[3])
def pre(e,s):
    for a in s:
        if a[0]=='+': e.run(float(a[1:]))
        else: go(e,find(e,a))
    r=[]
    for p,n in buttons(e)+colliders(e):
        if n not in r: r.append(n)
    return r
if __name__=='__main__':
    with contextlib.redirect_stdout(io.StringIO()): e=U(); e.boot(); e.step()
    full_='-v' in sys.argv; S=[l.split('|') for l in sys.argv[1:] if l!='-v']
    W1=[s for s in S if s[-1]=='*']; L=each({'|'.join(s):(lambda s=s:pre(e,s[:-1])) for s in W1},4)
    J=[s for s in S if s[-1]!='*']
    for k,l in L.items():
        if l and l[0]=='ERR': print('ERR',k,l[1][-300:]); continue
        J+=[k.split('|')[:-1]+[n,'+1.2'] for n in l]
    R=each({'|'.join(s):(lambda s=s:one(e,s)) for s in J},4); un=collections.Counter(); ok=0
    for s in J:
        k='|'.join(s); p=R[k]
        if p[0]=='ERR': print('ERR',k,p[1][-250:]); continue
        for x in p[1]: un[x]+=1
        if not p[0]: ok+=1; continue
        print('##',k.replace('Canvas/SafeAreaFitter','~'),len(p[0]),'differences; faults',p[4],'py',sum(p[3].values()))
        for d in p[0][:40 if full_ else 6]: print('  ',str(d)[:230])
        if full_: [print('   py',z,w[:260].replace('\n',' ')) for w,z in p[3].items()]
    print(ok,'of',len(J),'identical'); 
    for x,n in un.most_common(): print('  ',n,x)

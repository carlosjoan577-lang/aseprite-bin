# presses every visible button of a screen, each in a forked copy of the emulator
from unity import *
import sys,os,pickle,io,contextlib,struct
def buttons(e):
    r=[]
    for (F,p),v in DB.items():
        if F==e.F and v and v[0]=='UnityEngine.UI.Button' and v[1]:
            g=v[1]['m_GameObject']['m_PathID']
            if g in e.go and e.vis(g) and v[1].get('m_Interactable',1) and v[1].get('m_Enabled',1): r.append((p,e.name(g)))
    return r
def colliders(e):
    r=[]
    for (F,p),v in DB.items():
        if F==e.F and v and v[1] and v[0].endswith('Collider2D') and v[1].get('m_Enabled',1):
            g=v[1]['m_GameObject']['m_PathID']
            if g in e.go and e.vis(g): r.append((('tap',g),e.name(g)))
    return r
def go(e,p): e.tap(p[1]) if isinstance(p,tuple) else e.click(p)
def fork(fn):
    r,w=os.pipe(); pid=os.fork()
    if not pid:
        os.close(r)
        try:
            with contextlib.redirect_stdout(io.StringIO()): d=fn()
        except BaseException as x: import traceback; d=('ERR',traceback.format_exc())
        with os.fdopen(w,'wb') as f: pickle.dump(d,f)
        os._exit(0)
    os.close(w); return pid,r
def each(jobs,n=4):
    """run jobs {key:fn} in at most n forked copies"""
    out={}; todo=list(jobs.items()); live=[]
    import select
    while todo or live:
        while todo and len(live)<n: k,f=todo.pop(0); pid,r=fork(f); live.append((k,pid,r,[]))
        rd,_,_=select.select([l[2] for l in live],[],[])
        for l in list(live):
            if l[2] in rd:
                b_=os.read(l[2],1<<20)
                if b_: l[3].append(b_)
                else: os.close(l[2]); os.waitpid(l[1],0); live.remove(l); out[l[0]]=pickle.loads(b''.join(l[3]))
    return out
def find(e,a,all=False):
    c=[(p,n) for p,n in buttons(e)+colliders(e) if ('/'+n).endswith('/'+a)]
    return c if all else c[0][0]
def press(e,p,secs=1.6):
    n=len(e.log); e.warn.clear(); go(e,p); e.run(secs)
    return e.log[n:],dict(e.warn),buttons(e)+colliders(e)
def boot(prefs=None):
    e=U(prefs=prefs or {}); e.boot(); e.run(2.0); e.warn.clear(); return e
if __name__=='__main__':
    with contextlib.redirect_stdout(io.StringIO()): e=boot()
    for a in sys.argv[1:]:
        if a[0]=='+': e.run(float(a[1:]))
        else: go(e,find(e,a)); e.run(1.6); e.warn.clear()
    B=buttons(e)+colliders(e); base={n for _,n in B}; sh=lambda s:s.replace('Canvas/SafeAreaFitter','~')
    R=each({n+'#%s'%(p[1] if isinstance(p,tuple) else p):(lambda p=p:press(e,p)) for p,n in B},os.cpu_count())
    seen=set()
    for k,v in R.items():
        if v[0]=='ERR': print('ERR',k,v[1][-300:]); continue
        lg,w,b2=v; now={n for _,n in b2}; L=[l for l in lg if l[1] not in('active=','log','es3load')]
        print('*',sh(k),len(L),'ops',[l[2] for l in L if l[1]=='call'],'+',[sh(x)[-28:] for x in sorted(now-base)][:5],len(now-base),'-',len(base-now))
        for x in w: 
            if x.split(' ')[0]+x[-40:] in seen: continue
            seen.add(x.split(' ')[0]+x[-40:])
            if not any(s in x for s in('bad file','DailyReward','unused.','LevelUpgrade','coroutine wg')): print('     !',(x.split('\n')[0]+' '.join(q.strip() for q in x.split('\n')[-3:]) if 'Traceback' in x else x.split('\n')[0])[:330],x.split('bb ')[-1][-70:])

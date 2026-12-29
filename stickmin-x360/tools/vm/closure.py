# reachable game code: scene scripts, everything their metadata refers to, coroutines; cut at modelled functions
import struct,collections,bisect
from unity import *
GAME='Assembly-CSharp.dll'; LIFE={'Awake','OnEnable','Start','Update','OnDisable','LateUpdate','FixedUpdate','OnDestroy','OnBecameVisible','OnBecameInvisible'}
EVENTS={'OnCollisionEnter2D','OnCollisionStay2D','OnCollisionExit2D','OnTriggerEnter2D','OnTriggerStay2D','OnTriggerExit2D','OnPointerDown','OnPointerUp','OnPointerEnter','OnPointerExit','OnBeginDrag','OnDrag','OnEndDrag'}   # one argument
ADDED=('skinSpriteAsk','weaponSpriteAsk','waterCollChange','absoluteMove','S_GameMode_SinglePlayer')   # AddComponent<T>
al=Emu.code
def size(a): i=bisect.bisect_right(al,a); return (al[i] if i<len(al) else a+4)-a
def words(a): n=size(a); return struct.unpack_from('<%dI'%(n//4),so.d,so.off(a))
def slots(a):
    """addresses formed by adrp + add/ldr inside a function"""
    reg={}; out=set()
    for i,x in enumerate(words(a)):
        if x&0x9f000000==0x90000000:
            im=((x>>5&0x7ffff)<<2|(x>>29&3)); im=im-(1<<21) if im>>20 else im; reg[x&31]=((a+4*i)&~4095)+(im<<12)
        elif x&0xffc00000==0xf9400000 and (x>>5&31) in reg: out.add(reg[x>>5&31]+((x>>10&0xfff)<<3))
        elif x&0xffc00000==0x91000000 and (x>>5&31) in reg: out.add(reg[x>>5&31]+(x>>10&0xfff))
    return out
def gmeth(a):
    if a in addr: return addr[a][0]
    if a in gmp:
        m=midx[spec(gmp[a][0])[0]]
        return m if types[m['t']]['n'].startswith('DailyRewardsCore') and m['n']!='get_instance' else None
def closure(e,extra=()):
    hle=set(e.H); roots=set(extra); SV=set(STR.values())
    scr={v[0] for (F,p),v in DB.items() if F==e.F and v and v[1] and 'm_Script' in v[1] and v[0] in tname and types[tname[v[0]]]['img']==GAME and sn(v[0]) not in SKIP}|set(ADDED)
    for m in midx.values():
        if m['a'] and full(m['t']) in scr and (m['n'] in LIFE or m['n'] in EVENTS and m['pc']==1 or m['n'] in SV and m['pc']==0): roots.add(m['a'])
    for n in ADDED:
        for m in byname[(n,'.ctor')]: roots.add(m['a'])
    for n in scr:
        k=e.kl(('t',tname[n]))
        for i in range(tdef[tname[n]][21]):
            v=e.q(k+0x138+16*i)
            if gmeth(v) and types[gmeth(v)['t']]['img']==GAME: roots.add(v)
    def w(o):
        if isinstance(o,dict):
            if 'm_MethodName' in o and o.get('m_TargetAssemblyTypeName'):
                ti=tname.get(o['m_TargetAssemblyTypeName'].split(',')[0])
                while ti is not None:
                    for m in byname.get((full(ti),o['m_MethodName']),[]):
                        if m['a']: roots.add(m['a'])
                    p=tdef[ti][4]; ti=cls(ty(p)[1]) if p>=0 else None
            for x in o.values(): w(x)
        elif isinstance(o,list):
            for x in o: w(x)
    for (F,p),v in list(DB.items()):
        if F==e.F and v and v[1]: w(v[1])
    seen=set(); todo=list(roots); sl=set()
    while todo:
        a=todo.pop()
        if a in seen or a in hle or not gmeth(a): continue
        m=gmeth(a)
        if types[m['t']]['img']!=GAME: continue
        seen.add(a); n=size(a)
        for i,x in enumerate(words(a)):
            if x>>26 in(0x25,5):
                t=x&0x3ffffff; t=(t-(1<<26) if t>>25 else t)*4+a+4*i
                if not a<=t<a+n:
                    todo.append(t)
                    if t in addr and addr[t][0]['n']=='.ctor':
                        for q in byname.get((full(addr[t][0]['t']),'MoveNext'),[]): todo.append(q['a'])
        sls=slots(a)
        for s_ in sls|{e.q(x) for x in sls if 0x3df0000<=x<0x4400000 and 0x3df0000<=e.q(x)<0x4400000}:
            if not 0x3df0000<=s_<0x4400000: continue
            sl.add(s_); v=e.q(s_)
            if v&1 and not v>>32 and v>>29 in(1,2,3,5,6):
                r=e.resolve(s_,v); e.wq(s_,r); o=e.objs.get(r)
                if o and o[0]=='MI' and o[1][0]=='m' and midx[o[1][1]]['a']: todo.append(midx[o[1][1]]['a'])
            k_=e.kinfo.get(e.q(s_))
            if k_ and k_[0]=='t' and types[k_[1]]['img']==GAME:
                for q in byname.get((full(k_[1]),'MoveNext'),[]): todo.append(q['a'])
            if v in e.objs and e.objs[v][0]=='MI' and e.objs[v][1][0]=='m' and midx[e.objs[v][1][1]]['a']: todo.append(midx[e.objs[v][1][1]]['a'])
    return sorted(seen),sl

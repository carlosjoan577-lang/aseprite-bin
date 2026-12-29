import pickle,math,collections
from work import W as W
A,ext=pickle.load(open(W+'all.pkl','rb'))
class Scene:
    def __init__(s,F):
        s.F=F; s.go={i:v[1] for (f,i),v in A.items() if f==F and v[0]=='GameObject'}
        s.tr={i:v[1] for (f,i),v in A.items() if f==F and v[0] in('Transform','RectTransform')}
        s.t_of={t['m_GameObject']['m_PathID']:i for i,t in s.tr.items()}
        s.roots=[i for i,t in s.tr.items() if t['m_Father']['m_PathID']==0]
        s.roots.sort(key=lambda i:s.tr[i].get('m_RootOrder',0))
    def comps(s,g):
        for c in s.go[g]['m_Component']:
            p=c['component']['m_PathID'] if 'component' in c else c[1]['m_PathID']
            v=A.get((s.F,p)); 
            yield p,(v or ('?',None))
    def path(s,g):
        r=[];t=s.t_of.get(g)
        while t: r.append(s.go[s.tr[t]['m_GameObject']['m_PathID']]['m_Name']); t=s.tr[t]['m_Father']['m_PathID']
        return '/'.join(r[::-1])
    def active(s,g):
        t=s.t_of[g]
        while t:
            if not s.go[s.tr[t]['m_GameObject']['m_PathID']]['m_IsActive']: return False
            t=s.tr[t]['m_Father']['m_PathID']
        return True
    def ref(s,p):
        if not p['m_PathID']: return None
        return ((s.F if p['m_FileID']==0 else ext[s.F][p['m_FileID']-1]),p['m_PathID'])

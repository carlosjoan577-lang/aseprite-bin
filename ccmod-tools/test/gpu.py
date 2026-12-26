import numpy as np, struct
class Gpu:
    def __init__(g,e):
        g.e=e; g.m=[np.eye(4)]; g.lists={}; g.cur=None; g.out=[]; g.n=0; g.tex=None; g.img={}; g.maxl=0
        f=e.f; S=e.stub
        def push(s): g.m.append(g.m[-1].copy())
        def pop(s): g.m.pop()
        def post(x): g.m[-1]=g.m[-1]@x
        def tr(s): x=np.eye(4); x[:3,3]=[f(1),f(2),f(3)]; post(x)
        def sc(s): post(np.diag([f(1),f(2),f(3),1]))
        def rot(s):
            a=f(1); v=np.array([f(2),f(3),f(4)]); v=v/np.linalg.norm(v); K=np.array([[0,-v[2],v[1]],[v[2],0,-v[0]],[-v[1],v[0],0]]); x=np.eye(4); x[:3,:3]=np.eye(3)+np.sin(a)*K+(1-np.cos(a))*K@K; post(x)
        def mul(s): post(np.frombuffer(s.rd(s.r(4),64),'>f4').reshape(4,4).T.astype('f8'))
        def st(s): g.cur=s.r(4); g.lists[g.cur]=[]
        def en(s): g.cur=None
        def call(s): g.out.append((g.m[-1].copy(),s.r(4),g.tex))
        def gen(s): g.n+=1; return g.n
        def vuv(s): g.lists[g.cur].append((f(1),f(2),f(3),f(4),f(5))) if g.cur else None
        def data(s): g.img[g.tex]=(s.r(4),s.r(5),s.rd(s.r(6),s.r(4)*s.r(5)*4))
        def bind(s): g.tex=s.r(4)
        for a,h in ((0x83308d98,push),(0x83308d88,pop),(0x83308d38,tr),(0x83308d58,sc),(0x83308d48,rot),(0x83308da8,mul),(0x83308e98,st),(0x83308ec8,en),(0x83308ed8,call),(0x82c16140,gen),(0x82d16bd8,vuv),(0x82d169c8,lambda s:0),(0x82d16890,lambda s:0),(0x82d17770,lambda s:0),(0x83308f08,gen),(0x83308f48,bind),(0x83308f68,data),(0x82f9f238,lambda s:0)): S(a,h)
        for a,n,x in e.names:
            if x.startswith('C4JRender::') and a not in e.stubs: S(a,lambda s:0)
    def tris(g):
        r=[]
        for m,l,t in g.out:
            v=np.array(g.lists[l]).reshape(-1,4,5); p=v[...,:3]@m[:3,:3].T+m[:3,3]; r.append((np.concatenate([p,v[...,3:]],2),t))
        return r

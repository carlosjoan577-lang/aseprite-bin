from game import *; import os,json
def files(e,root='mods',log=False):
    """disco falso: game:\\mods\\ -> pasta root"""
    H={}; n=[0x100]
    def path(s): 
        p=s.cstr(s.r(3)).replace('\\','/'); 
        if log: print('abre',p)
        return p.replace('game:/',root+'/')
    def cf(s):
        p=path(s); w=s.r(4)&0x40000000
        try: f=open(p,'wb+' if w else 'rb')
        except OSError: return 0xffffffff
        n[0]+=4; H[n[0]]=f; return n[0]
    def rf(s):
        d=H[s.r(3)].read(s.r(5)); s.wr(s.r(4),d); s.w32(s.r(6),len(d)); return 1
    def wf(s): H[s.r(3)].write(s.rd(s.r(4),s.r(5))); s.w32(s.r(6),s.r(5)); return 1
    def sp(s): H[s.r(3)].seek(s.r(4)); return s.r(4)
    def ch(s): h=H.pop(s.r(3),None); (h.close() if hasattr(h,'close') else 0); return 1
    def ff(s):
        import fnmatch; p=path(s); d,g=p.rsplit('/',1); L=sorted(fnmatch.filter(os.listdir(d),g)) if os.path.isdir(d) else []
        if not L: return 0xffffffff
        n[0]+=4; H[n[0]]=iter(L[1:]); s.wr(s.r(4)+44,L[0].encode()+b'\0'); return n[0]
    def fn(s):
        x=next(H[s.r(3)],None)
        if x is None: return 0
        s.wr(s.r(4)+44,x.encode()+b'\0'); return 1
    def sz(s): f=H[s.r(3)]; o=f.tell(); f.seek(0,2); z=f.tell(); f.seek(o); return z
    for a,f in ((0x82f9d8b0,cf),(0x82f9daa8,rf),(0x82f9e290,sp),(0x82f9dc28,ch),(0x82f9ef38,ff),(0x82f9f030,fn),(0x82f9dc70,sz),(0x82f9e400,wf)): e.stub(a,f)
    if 'WriteFile' in e.by: e.stub(e.by['WriteFile'],wf)
def mapa(): return json.load(open('obj/map.json'))
def start(pe='new.pe',root='disco'):
    e=live(pe); files(e,root); t=time.time()
    e.call(e.by['MinecraftWorld_RunStaticCtors']); e.t=time.time()-t; e.sy=mapa()['syms']; return e
if __name__=='__main__':
    os.makedirs('disco/mods',exist_ok=True)
    pass
    if len(sys.argv)>1: open('disco/mods/ativados.txt','w').write(sys.argv[1]+'\n')
    e=start(); print('RunStaticCtors',round(e.t,2),'s; mods',e.i32(e.sy['g_nMods']),'achados',e.i32(e.sy['g_nFound']))
    T=e.u32(0x83be6bc0); I=e.u32(0x83beadc8); b0=e.u32(0x83c1e090); nt=0
    for i in range(2600,2800):
        t=e.u32(T+4*i)
        if t: 
            nt+=1
            if i in (2650,2651,2652,2690,2692): print(i,e.name(e.u32(t)),'dureza',e.f32(t+36),e.f32(t+40),'item',e.name(e.u32(e.u32(I+4*i))) if e.u32(I+4*i) else None)
    print('tiles',nt); print('itens',[ (i,e.name(e.u32(e.u32(I+4*i)))) for i in range(12000,12100) if e.u32(I+4*i)])
    c=e.u32(0x83c1e0b0)
    if c: print('celulas',(e.u32(0x83c1e0b4)-c)//56,[ (e.string(c+56*k+28,True),e.i32(c+56*k+4),e.i32(c+56*k+8),(e.u32(c+56*k+16)-e.u32(c+56*k+12))) for k in (0,1,44)])

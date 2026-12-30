from g2 import *
from PIL import Image
def touch(p): open(p,'w').close()
e=start(root='disco'); touch('disco/default.xex'); F=lambda n:e.sy[n]; f=e.f; S=e.stub
el={}; nid=[0x1000]
def mk(s,kind,name=None,w=0,h=0): nid[0]+=1; el[nid[0]]=dict(k=kind,n=name,w=w,h=h,on=0,x=0,y=0,t=''); return nid[0]
def ws(a): return e.string(a,True) if 0 else e.wcstr(a)
if not hasattr(e,'wcstr'):
    def wc(a):
        r=''
        while True:
            c=struct.unpack('>H',e.rd(a,2))[0]
            if not c: return r
            r+=chr(c); a+=2
    e.wcstr=wc
S(0x82f0f448,lambda s:mk(s,'img',e.wcstr(s.r(4)),f(1),f(2)))
def cre(s): s.w32(s.r(4),mk(s,e.wcstr(s.r(3)))); return 0
S(0x8325dac8,cre)
def upd(**k): pass
S(0x82f105c0,lambda s:el[s.r(3)].update(on=s.r(4)) if s.r(3) in el else print('mostrar elemento invalido',hex(s.r(3))))
S(0x8324cbd8,lambda s:el[s.r(3)].update(w=f(1),h=f(2))); S(0x83249cb0,lambda s:0)
S(0x82f0f7f0,lambda s:el[s.r(4)].update(x=f(1),y=f(2))); S(0x8324aaa8,lambda s:el[s.r(3)].update(t=e.wcstr(s.r(4))))
S(0x83251c50,lambda s:s.w32(s.r(5),7) or 0); 
for a in (0x83256100,0x8327e038,0x8327e210,0x8327e608,0x83304d10,0x83304c60,0x82edb388,0x8324df40,0x82f0fa40): S(a,lambda s:0)
S(0x83308e38,lambda s:1); S(0x83304c80,lambda s:1); S(0x83304e18,lambda s:0); log=[]
S(0x82f0d1e0,lambda s:log.append(('press',hex(s.r(4)),e.rd(0x83cd64fa,1)[0],e.rd(s.r(5),1)[0],e.rd(0x83cd656a,1)[0])) or 0)
S(0x82f6b1a0,lambda s:log.append(('cena',s.r(4),s.r(5))) or 0); S(0x82f9e050,lambda s:log.append(('amigos',s.r(3))) or 0); S(0x82f9f718,lambda s:log.append(('launch',e.cstr(s.r(3)))) or 0)
sc=e.alloc(512); e.wr(sc,b'\0'*512); e.w32(sc+4,0x77); e.w32(sc+216,7); e.w32(sc+84,0xabc)
for i in range(6): e.w32(sc+56+4*i,0x500+i)
e.call(0x82f0f518,sc); print('elementos',len(el),'construido',e.rd(sc+224,1)[0],'campo84',hex(e.u32(sc+84)))
e.call(0x82f0fc50,sc,1); print('estado',e.i32(sc+232))
msg=e.alloc(16); e.wr(msg,b'\0'*16); e.wr(msg+12,b'\2')
from PIL import ImageDraw
def shot(n):
    im=Image.new('RGBA',(1280,720))
    for k in sorted(el):
        v=el[k]
        if v['on'] and v['k']=='img': im.alpha_composite(Image.open('gui/%s.png'%v['n']).convert('RGBA'),(int(v['x']),int(v['y'])))
        elif v['on']: ImageDraw.Draw(im).text((v['x'],v['y']),v['t'],font_size=20)
    im.convert('RGB').save(n)
def key(k): e.w32(msg,0x5800+k); return e.call(0x82f10118,sc,msg)
def vis(): return [v['n'] or v['t'] for v in el.values() if v['on']]
print(vis()); r=[]
for _ in range(7): key(17); r.append(e.i32(sc+228))
key(16); r.append(e.i32(sc+228)); key(16); r.append(e.i32(sc+228)); key(19); r.append(e.i32(sc+228)); key(18); r.append(e.i32(sc+228)); print('navegacao',r)
for b in range(8):
    if b==2: continue
    e.w32(sc+228,b); key(0)
print(log); log.clear()
e.w32(sc+228,2); key(0); shot('m3.png'); print(vis()); key(0); print(vis()); key(17); key(1); print(vis(), open('disco/mods/ativados.txt','rb').read())
key(0); key(2); print(log); key(1); e.call(0x82f0fc50,sc,0); print('desligado:',vis(),e.i32(sc+232))

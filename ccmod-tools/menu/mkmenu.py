import sys
from PIL import Image, ImageFilter
import numpy as np
R=Image.open(sys.argv[1]).convert('RGB'); s=R.size[0]/1280
im=R.resize((1280,720),Image.LANCZOS); a=np.asarray(im).astype('f4').copy(); # a legenda dos botoes quem escreve e o jogo: cobre a da imagem com a textura abaixo e acima, sem emenda visivel
w=np.zeros((720,1280,1),'f4'); w[644:690,46:218]=1; w=np.asarray(Image.fromarray((w[...,0]*255).astype('u1')).filter(ImageFilter.GaussianBlur(3))).astype('f4')[...,None]/255; w=np.clip(w*2,0,1)
q=a.copy(); q[636:698,36:228]=a[574:636,36:228]; lo=lambda v:np.asarray(Image.fromarray(np.clip(v,0,255).astype('u1')).filter(ImageFilter.GaussianBlur(14))).astype('f4')
e=np.concatenate([a[634:636,36:228],a[698:700,36:228]]).mean((0,1)); q[636:698,36:228]*=e/np.maximum(q[636:698,36:228].mean((0,1)),1); a=a*(1-w)+np.clip(q,0,255)*w
B=[(408,254+round(48.85*i),871,299+round(48.85*i)) for i in range(7)]+[(893,498,1024,542)]
def rec(c,to):  # troca lilas<->cinza e amarelo<->branco mantendo luz e textura
    r,g,b=c[...,0],c[...,1],c[...,2]; h,w=r.shape
    if to=='n':
        y=np.clip((np.minimum(r,g)-b-25)/70,0,1)[...,None]; L=(.3*r+.59*g+.11*b)[...,None]
        base=np.repeat(L*.985,3,2); wh=np.repeat(np.clip(L*1.12,0,255),3,2); return base*(1-y)+wh*y
    L=c.mean(2,keepdims=True); d=c.max(2)-c.min(2); t=np.clip((L-195)/30,0,1); m=np.zeros((h,w,1)); m[8:-8,12:-12]=1; t=t*m
    lil=np.clip(L*np.array([.86,.92,1.38]),0,255); yel=np.clip(L*np.array([1,1,.12]),0,255); e=np.ones((h,w,1)); return (lil*(1-t)+yel*t)
bg=a.copy(); x0,y0,x1,y1=B[0]; out=[]
for i,(x0,y0,x1,y1) in enumerate(B):
    c=a[y0:y1,x0:x1]
    if i==0: bg[y0:y1,x0:x1]=rec(c,'n'); h=c
    else: h=rec(c,'h')
    Image.fromarray(np.clip(h,0,255).astype('u1')).save('gui/cc_sel_%d.png'%i); out.append((x0,y0,x1-x0,y1-y0))
Image.fromarray(np.clip(bg,0,255).astype('u1')).save('gui/cc_fundo.png'); print(out)
t=Image.open('gui/cc_fundo.png').copy()
for i in (0,2,7): t.paste(Image.open('gui/cc_sel_%d.png'%i),out[i][:2])
t.save('m2.png')
from PIL import ImageDraw
F=np.asarray(Image.open('extract/X360_Release/res/TitleUpdate/res/font/Default.png').convert('RGBA'))[...,3]>100
def glyph(ch):
    if ch==' ': return np.zeros((8,3),bool)
    k=ord(ch); g=F[k//23*8:k//23*8+8,k%23*8:k%23*8+8]; c=np.where(g.any(0))[0]; return g[:,c[0]:c[-1]+1]
def text(d,x,y,s,col,z=2):
    for t,o in ((tuple(v//4 for v in col),z),(col,0)):
        px=x
        for ch in s:
            g=glyph(ch)
            for v,u in zip(*np.where(g)): d.rectangle([px+u*z+o,y+v*z+o,px+u*z+o+z-1,y+v*z+o+z-1],fill=t+(255,))
            px+=(g.shape[1]+1)*z
    return px
def wid(s,z=2): return sum((glyph(c).shape[1]+1)*z for c in s)-z
PW,PH=494,372; p=Image.new('RGBA',(PW,PH),(198,198,198,255)); d=ImageDraw.Draw(p)
d.rectangle([0,0,PW-1,PH-1],outline=(0,0,0,255),width=2); d.rectangle([2,2,PW-3,5],fill=(255,)*4); d.rectangle([2,2,5,PH-3],fill=(255,)*4); d.rectangle([2,PH-6,PW-3,PH-3],fill=(85,85,85,255)); d.rectangle([PW-6,2,PW-3,PH-3],fill=(85,85,85,255))
text(d,(PW-wid('MODS',3))//2,14,'MODS',(255,255,255),3)
for i in range(6): d.rectangle([16,50+42*i,PW-17,88+42*i],fill=(139,139,139,255),outline=(55,55,55,255),width=2)
def but(x,y,l,c):
    d.ellipse([x,y,x+23,y+23],fill=c+(255,),outline=(20,20,20,255),width=2); g=wid(l); text(d,x+12-g//2,y+5,l,(255,255,255))
y=PH-52; but(18,y,'A',(28,140,28)); text(d,48,y+5,'Ligar ou desligar',(255,255,255)); but(290,y,'B',(170,30,30)); text(d,320,y+5,'Voltar',(255,255,255)); p.save('gui/cc_mods.png')
s=Image.new('RGBA',(PW-32,39),(0,0,0,0)); ImageDraw.Draw(s).rectangle([0,0,PW-33,38],fill=(126,136,205,255),outline=(255,255,255,255),width=2); s.save('gui/cc_linha.png')
for n,t,c in (('cc_on','Ligado',(38,120,38)),('cc_off','Desligado',(110,60,60))):
    s=Image.new('RGBA',(112,27),c+(255,)); d=ImageDraw.Draw(s); d.rectangle([0,0,111,26],outline=(0,0,0,255),width=2); text(d,(112-wid(t))//2,6,t,(255,255,255)); s.save('gui/%s.png'%n)
s=Image.new('RGBA',(PW,30),(0,0,0,230)); d=ImageDraw.Draw(s); d.ellipse([18,3,41,26],fill=(30,70,190,255),outline=(20,20,20,255),width=2); text(d,25,8,'X',(255,255,255)); text(d,48,8,'Reiniciar o jogo para aplicar',(255,255,85)); s.save('gui/cc_reinicio.png')
s=Image.new('RGBA',(PW-40,70),(0,0,0,0)); d=ImageDraw.Draw(s); text(d,4,8,'Nenhum mod encontrado.',(255,255,255)); text(d,4,36,'Coloque arquivos .ccm na pasta mods.',(255,255,255)); s.save('gui/cc_vazio.png')
# fundo das outras telas: a mesma paisagem sem interface, desfocada e espelhada para rolar sem emenda
m=np.zeros((720,1280),bool)
for x0,y0,x1,y1 in [(338,48,936,172),(730,92,1092,236),(402,250,876,596),(888,234,1030,548),(46,642,216,690)]: m[y0:y1,x0:x1]=1
f=np.asarray(im).astype('f4').copy(); f[640:692,40:224]=f[586:638,40:224]; A=f[:,:335]; C=f[:,1032:1280]; o=90; k=np.linspace(0,1,o)[None,:,None]
J=np.concatenate([A[:,:-o],A[:,-o:]*(1-k)+C[:,:o]*k,C[:,o:]],1); J=np.concatenate([J,J[:,::-1]],1); J=np.concatenate([J,J,J],1); n=J.shape[1]//3
L=Image.fromarray(np.clip(J,0,255).astype('u1')).filter(ImageFilter.GaussianBlur(5)); q=720/ (2468/(2*n)*720); L=L.resize((3702,round(720*3702/(3*n)))); e=(L.size[1]-720)//2; L=L.crop((1234-617,e,1234-617+2468,e+720))
for i in range(4): L.crop((617*i,0,617*i+617,720)).save('gui/pano_%d.png'%i)
t=Image.open('gui/cc_fundo.png').convert('RGBA'); 
def put(n,x,y): q=Image.open('gui/%s.png'%n).convert('RGBA'); t.alpha_composite(q,(x,y))
put('cc_mods',392,236); put('cc_linha',408,286); put('cc_on',756,292); put('cc_off',756,334); put('cc_reinicio',392,608); t2=Image.new('RGB',(1280,1090)); t2.paste(t.convert('RGB'),(0,0)); t2.paste(L.resize((1280,370)),(0,720)); t2.save('m2.png')

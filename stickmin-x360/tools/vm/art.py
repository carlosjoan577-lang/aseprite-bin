# pictures of the fight: BC1/BC3 with mipmaps in a file of their own, read by the console when something shows them
import hashlib,logging,os,struct
import numpy as np, etcpak
from work import W as W_
from UnityPy.export import SpriteHelper
log=logging.getLogger('art')
_tri=SpriteHelper.copy_triangle
def triangle(*a,**k):
    """some sprite meshes hold triangles without area: nothing to draw"""
    try: return _tri(*a,**k)
    except np.linalg.LinAlgError: log.debug('triangle without area')
SpriteHelper.copy_triangle=triangle
FAR=0x80000000; OPAQUE=0x40000000; UNIT=32
def levels(w,h):
    n=1
    while n<6 and (w>>n)>=8 and (h>>n)>=8: n+=1
    return n
def encode(im):
    """premultiplied RGBA -> (opaque, bytes of all levels); a level is ceil(w/4) x ceil(h/4) blocks"""
    solid=bool((im[...,3]==255).all()); out=b''; f=im.astype(np.float32); h,w=im.shape[:2]
    for l in range(levels(w,h)):
        lw,lh=max(1,w>>l),max(1,h>>l)
        if l: f=f[:lh*2,:lw*2]; f=(f[0::2,0::2]+f[1::2,0::2]+f[0::2,1::2]+f[1::2,1::2])/4
        p=np.pad(np.clip(np.rint(f),0,255).astype(np.uint8),((0,-lh%4),(0,-lw%4),(0,0)),mode='edge'); d=p.tobytes()
        out+=(etcpak.compress_bc1 if solid else etcpak.compress_bc3)(d,p.shape[1],p.shape[0])
    return solid,out
class Far:
    def __init__(a,path,magic): a.f=open(path,'wb'); a.at=0; a.seen={}; a.write(magic+struct.pack('>I',1))
    def write(a,b):
        p=a.at; b=b.ljust(-(-len(b)//UNIT)*UNIT,b'\0'); a.f.write(b); a.at+=len(b); return p
class Art(Far):
    def __init__(a,path): super().__init__(path,b'XART')
    def put(a,im):
        k=hashlib.sha1(im.tobytes()+struct.pack('<2I',*im.shape[:2])).digest()
        if k not in a.seen:
            c=W_+'artcache/'+k.hex()
            if os.path.exists(c): b=open(c,'rb').read()
            else:
                s,d=encode(im); b=bytes([s])+d; os.makedirs(W_+'artcache',exist_ok=True); open(c,'wb').write(b)
            a.seen[k]=FAR|(OPAQUE if b[0] else 0)|a.write(b[1:])//UNIT
        return a.seen[k]
def sounds(readers):
    """decoded clips, several at a time, kept between runs"""
    import xpack
    from concurrent.futures import ThreadPoolExecutor
    os.makedirs(W_+'pcmcache',exist_ok=True)
    def one(r):
        k=hashlib.sha1(('%s|%d|'%(r.assets_file.name,r.path_id)).encode()+r.get_raw_data()).hexdigest(); c=W_+'pcmcache/'+k
        if not os.path.exists(c):
            d=xpack.decode_clip(r.read(),600) or b''; open(c+'.t%d'%id(r),'wb').write(d); os.rename(c+'.t%d'%id(r),c)
        return open(c,'rb').read()
    with ThreadPoolExecutor(4) as p: return list(p.map(one,readers))

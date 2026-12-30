import struct
def level(e):
    """nivel falso: todo campo aponta para um objeto cujas virtuais devolvem 0"""
    z=e.alloc(64); e.wr(z,struct.pack('>II',0x38600000,0x4e800020)); vt=e.alloc(2048)
    for k in range(512): e.w32(vt+4*k,z)
    d=e.alloc(4096); e.wr(d,struct.pack('>1024I',*([vt]+[0]*1023))); lv=e.alloc(8192); e.wr(lv,struct.pack('>2048I',*([d]*2048)))
    v2=e.alloc(2048); e.wr(v2,e.rd(vt,2048)); e.w32(lv,v2); e.w32(lv+204,0); return lv,v2,d,z
def virt(e,vt,slot,fn):
    a=e.alloc(16); e.wr(a,struct.pack('>II',0x4e800020,0)); e.stub(a,fn); e.w32(vt+slot,a)

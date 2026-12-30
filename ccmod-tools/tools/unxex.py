import struct, sys
from Crypto.Cipher import AES
src, dst = sys.argv[1], sys.argv[2]
d = open(src, 'rb').read()
peoff, = struct.unpack('>I', d[8:12])
sec, = struct.unpack('>I', d[16:20])
o = 0x5c30
sz, enc, comp = struct.unpack('>IHH', d[o:o+8])
blocks = [struct.unpack('>II', d[o+8+8*i:o+16+8*i]) for i in range((sz-8)//8)]
fk = d[0x100+0x150:0x100+0x160]
keys = {'retail': bytes.fromhex('20B185A59D28FDC340583FBB0896164E'), 'devkit': bytes(16)}
body = d[peoff:]
for name, mk in keys.items():
    k = AES.new(mk, AES.MODE_CBC, bytes(16)).decrypt(fk)
    n = len(body)//16*16
    pt = AES.new(k, AES.MODE_CBC, bytes(16)).decrypt(body[:n])
    # first block descriptor: data_size bytes then PE starts with MZ
    print(name, pt[:2], file=sys.stderr)
    if pt[:2] == b'MZ':
        out = bytearray(); p = 0
        for ds, zs in blocks:
            out += pt[p:p+ds]; p += ds; out += bytes(zs)
        open(dst, 'wb').write(out); print('ok', name, len(out), file=sys.stderr); break
else:
    print('no key matched', file=sys.stderr)

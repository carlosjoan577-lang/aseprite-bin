import struct, sys
src, dst = sys.argv[1], sys.argv[2]
f = open(src, 'rb')
hdr = f.read(56)
bs, fpm, nb, dsz, _, dmap = struct.unpack('<6I', hdr[32:56])
def blk(i): f.seek(i*bs); return f.read(bs)
ndir = -(-dsz//bs); nmap = -(-(ndir*4)//bs)
mapraw = b''.join(blk(dmap+i) for i in range(nmap))
dblocks = struct.unpack('<%dI' % ndir, mapraw[:ndir*4])
d = b''.join(blk(b) for b in dblocks)[:dsz]
ns = struct.unpack('<I', d[:4])[0]
sizes = struct.unpack('<%dI' % ns, d[4:4+4*ns]); off = 4+4*ns
streams = []
for s in sizes:
    if s == 0xFFFFFFFF: streams.append(None); continue
    n = -(-s//bs); bl = struct.unpack('<%dI' % n, d[off:off+4*n]); off += 4*n
    streams.append(b''.join(blk(b) for b in bl)[:s])
print('streams', ns, file=sys.stderr)
NB = 4096
out = open(dst, 'wb')
alloc = [0]  # next block index
used = set([0])
def nextblock():
    b = alloc[0]
    while b == 0 or b % NB in (1, 2): b += 1
    alloc[0] = b+1; used.add(b); return b
alloc[0] = 3
pending = {}  # block -> bytes
def write_stream(data):
    n = -(-len(data)//NB); bl = []
    for i in range(n):
        b = nextblock(); pending[b] = data[i*NB:(i+1)*NB].ljust(NB, b'\0'); bl.append(b)
    return bl
lists = []
for s in streams:
    lists.append([] if s is None else write_stream(s))
nd = struct.pack('<I', ns) + b''.join(struct.pack('<I', 0xFFFFFFFF if s is None else len(s)) for s in streams)
for l in lists: nd += struct.pack('<%dI' % len(l), *l)
dbl = write_stream(nd)
mapblk = nextblock()
pending[mapblk] = struct.pack('<%dI' % len(dbl), *dbl).ljust(NB, b'\0')
total = max(used)+1
total = -(-total//NB)*NB if False else total
# FPM
fpmbytes = bytearray(b'\xff'*NB)
for b in used:
    pass
nfpm_blocks = -(-total//(NB*8))
# build free map spanning all blocks; bit set = free
bits = bytearray(b'\xff' * (-(-total//8)))
for b in used:
    bits[b//8] &= ~(1 << (b % 8))
for b in range(total):
    if b % NB in (0,1,2) and b == 0:
        bits[b//8] &= ~1
fpmimg = {}
# FPM blocks are at 1 or 2 of each NB-interval; the map is laid out in intervals
for k in range(-(-total//NB)):
    chunk = bytes(bits[k*NB//8:(k+1)*NB//8]).ljust(NB//8, b'\xff') if False else None
# simpler: per-interval 4096-byte FPM covering 32768 blocks; interval = NB blocks only in layout, FPM covers 4096*8 blocks
# MSF: each FPM block covers NB*8 blocks, and fpm blocks repeat every NB blocks (pdb writes them every NB blocks)
# fill all FPM blocks (1 and 2 of each interval) with the first/second chunk set identical for active FPM=1
fp = bytes(bits).ljust(((-(-total//(NB*8)))*NB), b'\xff')
for k in range(-(-total//NB)):
    for fb in (k*NB+1, k*NB+2):
        if fb < total:
            idx = k  # chunk selection: spec uses chunk for blocks covered; use chunk index k
            pending[fb] = (fp[idx*NB:(idx+1)*NB]).ljust(NB, b'\xff')
sb = b'Microsoft C/C++ MSF 7.00\r\n\x1aDS\x00\x00\x00' + struct.pack('<6I', NB, 1, total, len(nd), 0, mapblk)
out.write(sb.ljust(NB, b'\0'))
for b in range(1, total):
    out.write(pending.get(b, b'\0'*NB))
out.close()

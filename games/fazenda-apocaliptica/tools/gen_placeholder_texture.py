"""Writes assets/textures/placeholder_grid.png (64x64, 1 tile = 1 m with triplanar world UVs).
Original work, no external source. Stdlib only. Usage: python3 gen_placeholder_texture.py <out.png>"""
import struct, sys, zlib

W = H = 64
rows = []
for y in range(H):
    row = bytearray([0])
    for x in range(W):
        v = 150
        if x < 2 or y < 2:
            v = 96          # tile border (1 m)
        elif (x // 16 + y // 16) % 2 == 0:
            v = 164         # quarter-meter checker, so scale reads at a glance
        row += bytes((v, v, v))
    rows.append(bytes(row))
raw = b"".join(rows)

def chunk(tag: bytes, data: bytes) -> bytes:
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)

png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", W, H, 8, 2, 0, 0, 0)) \
    + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b"")
open(sys.argv[1], "wb").write(png)

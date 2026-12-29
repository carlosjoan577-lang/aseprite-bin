#!/usr/bin/env python3
"""Turn the linked PowerPC ELF into an Xbox 360 title (XEX2, retail format: encrypted, uncompressed, unsigned).

  mkxex.py stick.elf -o default.xex
  mkxex.py --verify default.xex

The image is a PE for the console's big-endian PowerPC, one PE section and one page descriptor run per ELF section.
Needs the openssl command.
exit: 0 ok, 1 invalid input, 2 usage
"""
import argparse
import hashlib
import logging
import struct
import subprocess
import sys

PAGE = 0x10000
LIBS = ("xam.xex", "xboxkrnl.exe")  # index = library number used in kernel.S
LIB_VERSION = 2 << 28 | 0 << 24 | 7371 << 8  # 2.0.7371.0, also the oldest kernel accepted
CODE, DATA, RODATA = 1, 2, 3
OPT_FORMAT, OPT_ENTRY, OPT_BASE, OPT_IMPORTS, OPT_STACK, OPT_EXEC = 0x3FF, 0x10100, 0x10201, 0x103FF, 0x20200, 0x40006
OPT_TLS = 0x20104
RETAIL_KEY = bytes.fromhex("20B185A59D28FDC340583FBB0896BF91")  # wraps the per-file key; same in every retail XEX2
ENCRYPTED, BLOCKS = 1, 1  # format words: AES-CBC image, stored as (data size, zero size) blocks
SECURITY_FIXED = 0x184
IMAGE_INFO = 0x174  # signed block inside the security info, starts at +8
log = logging.getLogger("mkxex")


class Bad(Exception):
    pass


def sha1(*parts):
    return hashlib.sha1(b"".join(parts)).digest()


def aes(data, key, chained, decrypt=False):
    """AES-128 without padding; CBC with a zero IV when chained."""
    cmd = ["openssl", "enc", "-aes-128-cbc" if chained else "-aes-128-ecb", "-nopad", "-K", key.hex()]
    cmd += (["-iv", "0" * 32] if chained else []) + (["-d"] if decrypt else [])
    r = subprocess.run(cmd, input=data, capture_output=True)
    if r.returncode or len(r.stdout) != len(data):
        raise Bad("openssl: " + r.stderr.decode(errors="replace").strip())
    return r.stdout


def align(v, a):
    return (v + a - 1) & -a


def read_elf(d):
    if d[:7] != b"\x7fELF\x01\x02\x01" or struct.unpack_from(">H", d, 18)[0] != 20:
        raise Bad("not a 32-bit big-endian PowerPC ELF")
    entry, _, shoff = struct.unpack_from(">3I", d, 24)
    shentsize, shnum, shstrndx = struct.unpack_from(">3H", d, 46)
    heads = [struct.unpack_from(">10I", d, shoff + i * shentsize) for i in range(shnum)]
    names = d[heads[shstrndx][4]:]
    out = {}
    for name, kind, flags, addr, off, size, *_ in heads:
        s = names[name:names.index(b"\0", name)].decode()
        out[s] = dict(name=s, alloc=bool(flags & 2) and size > 0, write=bool(flags & 1), exec=bool(flags & 4), addr=addr,
                      size=size, data=bytes(size) if kind == 8 else d[off:off + size])
    return entry, out


def build_image(sections, entry):
    base = min(s["addr"] for s in sections) - PAGE
    if base % PAGE:
        raise Bad("first section is not on a page boundary")
    end = align(max(s["addr"] + s["size"] for s in sections), PAGE)
    img = bytearray(end - base)
    kinds = [RODATA] + [None] * ((end - base) // PAGE - 1)
    table = b""
    for s in sections:
        rva = s["addr"] - base
        img[rva:rva + s["size"]] = s["data"]
        kind = CODE if s["exec"] else DATA if s["write"] else RODATA
        for page in range(rva // PAGE, align(rva + s["size"], PAGE) // PAGE):
            if kinds[page] not in (None, kind):
                raise Bad(f"{s['name']} shares a page with a section of another protection")
            kinds[page] = kind
        flags = {CODE: 0x60000020, DATA: 0xC0000040, RODATA: 0x40000040}[kind]
        raw = align(s["size"], 0x200)
        table += struct.pack("<8s6I2HI", s["name"].encode()[:8], s["size"], rva, raw, rva, 0, 0, 0, 0, flags)
    if None in kinds:
        raise Bad("hole in the image")
    # PE headers stay little-endian even though the machine is not.
    dos = b"MZ".ljust(0x3C, b"\0") + struct.pack("<I", 0x80)
    coff = struct.pack("<4s2H3I2H", b"PE\0\0", 0x1F2, len(sections), 0, 0, 0, 0xE0, 0x0102)
    size_of = lambda k: sum(PAGE for x in kinds if x == k)
    opt = struct.pack("<HBB9I", 0x10B, 9, 0, size_of(CODE), size_of(DATA) + size_of(RODATA), 0, entry - base, PAGE,
                      0, base, PAGE, 0x200)
    opt += struct.pack("<6H4I2H", 0, 0, 0, 0, 1, 0, 0, len(img), 0x1000, 0, 14, 0)  # subsystem 14 = Xbox
    opt += struct.pack("<6I", 0x40000, 0x40000, 0x100000, 0x1000, 0, 16) + bytes(16 * 8)
    if len(opt) != 0xE0:
        raise AssertionError(len(opt))
    head = dos.ljust(0x80, b"\0") + coff + opt + table
    img[:len(head)] = head
    return base, bytes(img), kinds


def import_block(records):
    """Returns (block, digest of the first library table)."""
    used = [i for i in range(len(LIBS)) if any(r[0] == i for r in records)]
    if used != list(range(len(LIBS))):
        raise Bad("every library in LIBS needs at least one import")
    strings = b"".join((n.encode() + b"\0").ljust(align(len(n) + 1, 4), b"\0") for n in LIBS)
    tables, digest = [], bytes(20)
    for i in reversed(used):  # each table holds the digest of the next one
        addrs = [a for r in records if r[0] == i for a in r[2:4]]
        body = digest + struct.pack(">3I2H", 0, LIB_VERSION, LIB_VERSION, i, len(addrs)) + struct.pack(f">{len(addrs)}I", *addrs)
        digest = sha1(body)
        tables.insert(0, struct.pack(">I", len(body) + 4) + body)
    body = strings + b"".join(tables)
    return struct.pack(">3I", len(body) + 12, len(strings), len(LIBS)) + body, digest


def page_runs(kinds):
    runs = []
    for k in kinds:
        if runs and runs[-1][1] == k:
            runs[-1][0] += 1
        else:
            runs.append([1, k])
    return runs


def build(elf, title_id, stack):
    entry, secs = read_elf(elf)
    alloc = sorted((s for s in secs.values() if s["alloc"]), key=lambda s: s["addr"])
    raw = secs[".xeimp"]["data"]
    records = [struct.unpack_from(">4I", raw, o) for o in range(0, len(raw), 16)]
    base, img, kinds = build_image(alloc, entry)
    for lib, ordinal, desc, thunk in records:
        want = (struct.pack(">I", lib << 16 | ordinal), struct.pack(">2I", 1 << 24 | lib << 16 | ordinal, 2 << 24 | lib << 16 | ordinal))
        if (img[desc - base:desc - base + 4], img[thunk - base:thunk - base + 8]) != want:
            raise Bad(f"import {LIBS[lib]}:{ordinal:#x} does not match its record")

    runs = page_runs(kinds)
    descriptors, digest, end = [], bytes(20), len(img)
    for count, kind in reversed(runs):  # each descriptor holds the digest of the next run
        d = struct.pack(">I", count << 4 | kind) + digest
        digest = sha1(img[end - count * PAGE:end], d)
        end -= count * PAGE
        descriptors.insert(0, d)
    imports, import_digest = import_block(records)

    opts = {
        OPT_FORMAT: struct.pack(">I2H2I", 16, ENCRYPTED, BLOCKS, len(img), 0),
        OPT_TLS: struct.pack(">4I", 64, 0, 0, 0),
        OPT_ENTRY: entry,
        OPT_BASE: base,
        OPT_IMPORTS: imports,
        OPT_STACK: stack,
        OPT_EXEC: struct.pack(">4I4BI", 0, 1 << 28, 1 << 28, title_id, 0, 0, 1, 1, 0),
    }
    security = 24 + 8 * len(opts)
    security_size = SECURITY_FIXED + 24 * len(descriptors)
    at, table, blobs = align(security + security_size, 8), b"", b""
    for key, v in sorted(opts.items()):
        if isinstance(v, bytes):
            table += struct.pack(">2I", key, at + len(blobs))
            blobs += v.ljust(align(len(v), 8), b"\0")
        else:
            table += struct.pack(">2I", key, v)
    header_size = align(at + len(blobs), 0x1000)
    head = struct.pack(">4s5I", b"XEX2", 1, header_size, 0, security, len(opts)) + table

    sec = bytearray(security_size)
    struct.pack_into(">2I", sec, 0, security_size, len(img))
    struct.pack_into(">3I", sec, 0x108, IMAGE_INFO, 0, base)
    sec[0x114:0x128] = digest
    struct.pack_into(">I", sec, 0x128, len(LIBS))
    sec[0x12C:0x140] = import_digest
    struct.pack_into(">3I", sec, 0x178, 0xFFFFFFFF, 0xFFFFFFFF, len(descriptors))  # all regions, all media
    key = sha1(img)[:16]  # any value will do; this one keeps builds reproducible
    sec[0x150:0x160] = aes(key, RETAIL_KEY, False)
    sec[SECURITY_FIXED:] = b"".join(descriptors)
    out = bytearray((head + sec).ljust(at, b"\0") + blobs).ljust(header_size, b"\0")
    info_end = security + 8 + IMAGE_INFO
    out[security + 0x164:security + 0x178] = sha1(out[info_end:], out[:security + 8])
    log.info("base %#x entry %#x image %d KB, pages %s, %d imports", base, entry, len(img) >> 10, runs, len(records))
    return bytes(out) + aes(img, key, True)


def verify(x):
    """Re-reads a XEX from its own headers and checks every digest and import record. Returns a summary."""
    u32 = lambda o: struct.unpack_from(">I", x, o)[0]
    if x[:4] != b"XEX2":
        raise Bad("not a XEX2 file")
    header_size, security, count = u32(8), u32(16), u32(20)
    opts = {u32(24 + 8 * i): u32(28 + 8 * i) for i in range(count)}
    info_end = security + 8 + u32(security + 0x108)
    if sha1(x[info_end:header_size], x[:security + 8]) != x[security + 0x164:security + 0x178]:
        raise Bad("header digest")
    fmt = opts[OPT_FORMAT]
    if struct.unpack_from(">2H", x, fmt + 4) != (ENCRYPTED, BLOCKS) or u32(fmt) != 16 or u32(fmt + 12):
        raise Bad("not an encrypted image in one block")
    key = aes(x[security + 0x150:security + 0x160], RETAIL_KEY, False, True)
    img, base = aes(x[header_size:], key, True, True), opts[OPT_BASE]
    if len(img) != u32(security + 4) or len(img) != u32(fmt + 8) or base != u32(security + 0x110):
        raise Bad("image size or base")
    want, at, code = x[security + 0x114:security + 0x128], 0, []
    for i in range(u32(security + 0x180)):
        d = x[security + SECURITY_FIXED + 24 * i:][:24]
        info = struct.unpack(">I", d[:4])[0]
        size = (info >> 4) * PAGE
        if sha1(img[at:at + size], d) != want:
            raise Bad(f"page run {i} digest")
        if info & 15 == CODE:
            code.append((base + at, base + at + size))
        want, at = d[4:], at + size
    if at != len(img):
        raise Bad("page table does not cover the image")
    inside = lambda a: any(lo <= a < hi for lo, hi in code)
    if not inside(opts[OPT_ENTRY]):
        raise Bad("entry point is not in a code page")
    pe = struct.unpack_from("<I", img, 0x3C)[0]
    if img[:2] != b"MZ" or img[pe:pe + 6] != b"PE\0\0\xf2\x01":
        raise Bad("PE header")
    imp = opts[OPT_IMPORTS]
    names = [n.decode() for n in x[imp + 12:imp + 12 + u32(imp + 4)].split(b"\0") if n]
    at, want, total = imp + 12 + u32(imp + 4), x[security + 0x12C:security + 0x140], []
    while at < imp + u32(imp):
        size = u32(at)
        if sha1(x[at + 4:at + size]) != want:
            raise Bad("import table digest")
        want = x[at + 4:at + 24]
        name, n = struct.unpack_from(">2H", x, at + 36)
        addrs = struct.unpack_from(f">{n}I", x, at + 40)
        for desc, thunk in zip(addrs[::2], addrs[1::2]):
            a, b = (struct.unpack_from(">I", img, v - base)[0] for v in (desc, thunk))
            if a >> 24 != 0 or b >> 24 != 1 or (a ^ b) & 0xFFFF or not inside(thunk):
                raise Bad("import record")
            total.append((names[name], a & 0xFFFF))
        at += size
    return f"ok: base {base:#x}, entry {opts[OPT_ENTRY]:#x}, {len(img) >> 10} KB image, {len(total)} imports"


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("input")
    ap.add_argument("-o", "--output", default="default.xex")
    ap.add_argument("--verify", action="store_true", help="check an existing XEX instead of building one")
    ap.add_argument("--title-id", type=lambda v: int(v, 0), default=0xFEED0407)
    ap.add_argument("--stack", type=lambda v: int(v, 0), default=0x40000)
    ap.add_argument("-v", "--verbose", action="store_true")
    a = ap.parse_args()
    logging.basicConfig(level=logging.INFO if a.verbose else logging.WARNING, format="%(message)s")
    try:
        with open(a.input, "rb") as f:
            data = f.read()
        if a.verify:
            print(verify(data))
            return 0
        xex = build(data, a.title_id, a.stack)
        print(f"{a.output}: {verify(xex)}")
        with open(a.output, "wb") as f:
            f.write(xex)
    except (Bad, OSError, KeyError, struct.error) as e:
        print(f"mkxex: {a.input}: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())

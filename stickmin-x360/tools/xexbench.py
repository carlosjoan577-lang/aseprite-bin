#!/usr/bin/env python3
"""Runs a XEX built with xSDK on the PC: loads the image, answers its kernel and XAM imports, and follows its GPU packets.

  xexbench.py default.xex DIR [--seconds N] [--frames N] [--dump PREFIX [--every N]] [--pad FRAME:BUTTONS,...] [--wav FILE]

DIR is game:\\. The CPU is Unicorn's 64-bit PowerPC in 32-bit mode. Of the GPU, draws of a whole textured rectangle and resolves
are done, their shaders run at the corners and centre through xSDK's simulator (--xsdk), which is what this title draws
with; anything else is reported. Needs: pip install unicorn; --dump also needs pillow.
Exit codes: 0 the title ran, 1 it failed on the bench, 2 wrong arguments."""
import argparse
import heapq
import os
import struct
import sys
import time
import wave
from types import SimpleNamespace

import unicorn as u
import unicorn.ppc_const as pc

TRAP = 0x8F000000        # one word per import; running into it is the call
RETURN = TRAP + 0xFFF0   # where threads and callbacks return to
GPU = 0x7FC80000
GPU_BYTES = 0x10000
PHYS = 0xA0000000
RAM = 512 << 20
TB_HZ = 49875000
FRAME_NS = 16683333
AUDIO_NS = 256 * 10**9 // 48000
SLICE_NS = 1000000
SLOWER = 10              # how many times slower than the console the bench is taken to run


class Fault(Exception):
    pass


def be(data, at=0):
    return struct.unpack_from(">I", data, at)[0]


# --- the container ---------------------------------------------------------------------------------------------------

class Xex:
    def __init__(self, path):
        d = open(path, "rb").read()
        if d[:4] != b"XEX2":
            raise Fault("not a XEX2")
        _, self.flags, data_at, _, security, count = struct.unpack_from(">IIIIII", d)
        self.opt = {be(d, 0x18 + 8 * i): be(d, 0x1C + 8 * i) for i in range(count)}
        self.base, self.entry = self.opt[0x10201], self.opt[0x10100]
        size = be(d, security + 4)
        fmt = self.opt[0x3FF]
        info, encryption, compression = struct.unpack_from(">IHH", d, fmt)
        if encryption or compression != 1:
            raise Fault(f"encryption {encryption}, compression {compression}")
        image = bytearray()
        at = data_at
        for i in range((info - 8) // 8):
            n, zeros = struct.unpack_from(">II", d, fmt + 8 + 8 * i)
            image += d[at:at + n] + bytes(zeros)
            at += n
        if at != len(d) or len(image) > size:
            raise Fault("the compression blocks don't match the file")
        self.image = image + bytes(size - len(image))
        if self.image[:4] != b"MZ\x90\0":
            raise Fault("the loader wants MZ 90 00 first")
        self.imports = []  # library, ordinal, address, whether it's a thunk, the library's index
        at = self.opt[0x103FF]
        total, names_bytes, _ = struct.unpack_from(">III", d, at)
        names = [n.decode() for n in d[at + 12:at + 12 + names_bytes].split(b"\0") if n]
        r, end = at + 12 + names_bytes, at + total
        while r < end:
            index, n = struct.unpack_from(">HH", d, r + 36)
            for k in range(n):
                a = be(d, r + 40 + 4 * k)
                word = be(self.image, a - self.base)
                self.imports.append((names[index], word & 0xFFFF, a, word >> 24 == 1, index))
            r += be(d, r)


# --- the GPU ---------------------------------------------------------------------------------------------------------

def tiled(x, y, pitch):
    outer = ((y >> 5) * (pitch >> 5) + (x >> 5)) << 6
    o = (outer | (y >> 1 & 7) << 3 | x & 7) << 2
    return (y & 1) << 4 | ((x >> 3 & 3) ^ (y >> 3 & 1) << 1) << 6 | (y >> 4 & 1) << 11 | o & 15 | (o >> 4 & 1) << 5 | \
        (o >> 5 & 7) << 8 | o >> 8 << 12


class Gpu:
    def __init__(self, bench, xsdk):
        self.b, self.regs = bench, {}
        self.ring = self.size = self.read = self.rptr = 0
        self.shaders = {}
        self.target = None      # the bytes a full-screen draw left in eDRAM, row by row
        self.warned = set()
        self.order = {}
        self.shown = 0
        self.sim = None
        self.painted, self.checked, self.right, self.opaque, self.count = {}, 0, 0, False, 0
        if xsdk:
            sys.path.insert(0, os.path.join(xsdk, "xenos-toolchain"))
            import xdis.simulate as sim
            sim.container = SimpleNamespace(Container=lambda code: code)   # raw microcode, not xsc's container
            self.sim = sim

    def warn(self, what):
        if what not in self.warned:
            self.warned.add(what)
            print(f"bench: gpu: {what}", file=sys.stderr)

    def mem(self, address, size):
        return self.b.uc.mem_read(PHYS + (address & 0x1FFFFFFF), size)

    def run_ring(self, write):
        while self.read != write:
            head = be(self.mem(self.ring + 4 * self.read, 4))
            n = 1 if head >> 30 == 2 else 2 + (head >> 16 & 0x3FFF)
            words = [be(self.mem(self.ring + 4 * ((self.read + i) % self.size), 4)) for i in range(n)]
            self.read = (self.read + n) % self.size
            self.packets(words)
        self.b.uc.mem_write(PHYS + (self.rptr & 0x1FFFFFFF), struct.pack(">I", self.read))

    def packets(self, w):
        i = 0
        while i < len(w):
            head = w[i]
            kind, n = head >> 30, 1 + (head >> 16 & 0x3FFF)
            if kind == 2:
                i += 1
                continue
            if i + 1 + n > len(w):
                raise Fault(f"gpu: packet {head:08x} runs past its buffer")
            body = w[i + 1:i + 1 + n]
            i += 1 + n
            if kind == 0:
                for k, v in enumerate(body):
                    self.regs[(head & 0x7FFF) + (0 if head & 0x8000 else k)] = v
            elif kind == 3:
                self.command(head >> 8 & 0x7F, body)
            else:
                raise Fault(f"gpu: packet {head:08x}")

    def store(self, address, value):
        order = ">I" if address & 3 == 0 else "<I"
        # 8-in-32 swaps the GPU's little-endian word into the CPU's
        self.b.uc.mem_write(PHYS + (address & 0x1FFFFFFC), struct.pack("<I" if order == ">I" else ">I", value))

    def command(self, op, b):
        if op == 0x3F:                                        # INDIRECT_BUFFER
            d = self.mem(b[0], b[1] * 4)
            self.packets(list(struct.unpack(f">{b[1]}I", d)))
        elif op == 0x58:                                      # EVENT_WRITE_SHD
            self.store(b[1], b[2])
        elif op == 0x3E:                                      # REG_TO_MEM
            clock = int(self.b.now * 0.5)
            self.store(b[1], {0x399: clock & 0xFFFFFFFF, 0x39A: clock >> 32}.get(b[0], self.regs.get(b[0], 0)))
        elif op == 0x3C:                                      # WAIT_REG_MEM
            if b[0] & 0x10:
                value = be(self.mem(b[1] & ~3, 4))
                if value & b[3] != b[2]:
                    raise Fault(f"gpu: waits for {b[1]:08x} to be {b[2]:x}, and it is {value:x}")
        elif op == 0x2B:                                      # IM_LOAD_IMMEDIATE
            self.shaders[b[0]] = b[2:2 + b[1]]
        elif op == 0x27:                                      # IM_LOAD
            self.shaders[b[0] & 3] = list(struct.unpack(f">{b[1] & 0xFFFF}I", self.mem(b[0] & ~3, 4 * (b[1] & 0xFFFF))))
        elif op == 0x2F:                                      # LOAD_ALU_CONSTANT
            for k, v in enumerate(struct.unpack(f">{b[2]}I", self.mem(b[0], 4 * b[2]))):
                self.regs[0x4000 + (b[1] & 0x7FF) + k] = v
        elif op in (0x22, 0x36):                              # DRAW_INDX, DRAW_INDX_2
            self.draw(b[1] if op == 0x22 else b[0])
        elif op not in (0x10, 0x21, 0x3B, 0x46, 0x48, 0x23, 0x50, 0x51):
            raise Fault(f"gpu: command {op:02x}")

    def fetch(self, slot):
        return [self.regs.get(0x4800 + slot * 6 + k, 0) for k in range(6)]

    def vertex(self, index):
        """The draw's vertex shader run on one vertex: its place in pixels and its first interpolator."""
        def fetched(_, fetch, i):
            where, how = (self.regs.get(0x4800 + 2 * fetch.fetch_constant_index() + k, 0) for k in (0, 1))
            n = {36: 1, 37: 2, 57: 3, 38: 4}.get(fetch.data_format())
            if not n:
                raise Fault(f"gpu: vertex format {fetch.data_format()}")
            d = bytes(self.mem((where & ~3) + 4 * (int(i) * fetch.stride() + fetch.offset()), 4 * n))
            if how & 3 != 2:
                raise Fault(f"gpu: vertices swapped as {how & 3}")
            return list(struct.unpack(f">{n}f", d)) + [0.0, 0.0, 1.0][n - 1:] if n < 4 else struct.unpack(">4f", d)

        out = self.sim.run(self.code("vertex"), {0: [float(index), 0.0, 0.0, 0.0]}, self.constants(0), fetched).exports
        x, y, _, w = out[62]
        vte = self.regs.get(0x2206, 0)
        view = [struct.unpack(">f", struct.pack(">I", self.regs.get(0x210F + k, 0)))[0] for k in range(4)]
        if vte & 0x30F == 0x300:                    # the shader gives pixels
            return x, y, out.get(0, [0.0] * 4)
        if vte & 0x30F != 0xF or w != 1.0:
            raise Fault(f"gpu: viewport control {vte:x}, w {w}")
        return x * view[0] + view[1], y * view[2] + view[3], out[0]

    def constants(self, first):
        raw = [self.regs.get(0x4000 + 4 * first + k, 0) for k in range(1024)]
        f = struct.unpack(">1024f", struct.pack(">1024I", *raw))
        return {k: f[4 * k:4 * k + 4] for k in range(256)}

    def code(self, kind):
        return SimpleNamespace(shader_type=kind, ucode_dwords=self.shaders[0 if kind == "vertex" else 1])

    def check_shaders(self, texel):
        """Runs both shaders at some pixels and compares with the 1:1 copy the rest of the bench takes the draw for."""
        if not self.sim:
            return
        count = self.count
        v = [self.vertex(i) for i in range(count)]
        xs, ys = {round(p[0], 3) for p in v}, {round(p[1], 3) for p in v}
        if len(xs) != 2 or len(ys) != 2:
            raise Fault(f"gpu: a draw that isn't a rectangle: {self.b.draws[-1]} {v}")
        x0, x1, y0, y1 = min(xs), max(xs), min(ys), max(ys)
        if x0 > 0 or y0 > 0 or x1 <= 1279 or y1 <= 719:
            raise Fault(f"gpu: the rectangle leaves pixels out: {x0}, {y0} to {x1}, {y1}")
        a = next(p for p in v if abs(p[0] - x0) < .01 and abs(p[1] - y0) < .01)
        b = next(p for p in v if abs(p[0] - x1) < .01 and abs(p[1] - y1) < .01)

        def sampled(slot, at):
            if slot:
                raise Fault(f"gpu: the pixel shader samples slot {slot}")
            px, py = int(at[0] * 1280 // 1), int(at[1] * 720 // 1)      # normalised coordinates, nearest texel
            return [c / 255 for c in texel(min(max(px, 0), 1279), min(max(py, 0), 719))]
        for px, py in ((0, 0), (1279, 0), (0, 719), (1279, 719), (640, 360), (641, 361), (333, 97), (1001, 555)):
            fx, fy = (px - x0) / (x1 - x0), (py - y0) / (y1 - y0)      # pixel centres are at whole coordinates
            i = [a[2][0] + (b[2][0] - a[2][0]) * fx, a[2][1] + (b[2][1] - a[2][1]) * fy, 0.0, 1.0]
            got = self.sim.run(self.code("pixel"), {0: i}, self.constants(256), texture_fetch=sampled).exports[0]
            want = texel(px, py)
            self.opaque = got[3] == 1.0
            if any(abs(got[k] * 255 - want[k]) > .01 for k in range(3)) or not self.opaque and abs(got[3] * 255 - want[3]) > .01:
                raise Fault(f"gpu: pixel {px},{py} is {[g * 255 for g in got]}, the texel {want}")
        self.checked += 1

    def texture(self, slot=0):
        """A 1280x720 8888 texture's words in row order, as the bytes B, G, R, A."""
        f = self.fetch(slot)
        base, fmt, endian = f[1] & 0x1FFFF000, f[1] & 0x3F, f[1] >> 6 & 3
        w, h, pitch = (f[2] & 0x1FFF) + 1, (f[2] >> 13 & 0x1FFF) + 1, (f[0] >> 22 & 0x1FF) << 5
        if fmt != 6 or (w, h) != (1280, 720):
            self.warn(f"a draw samples a {w}x{h} texture of format {fmt}, not followed")
            return None
        return base, bool(f[0] >> 31), pitch, endian, f[3]

    def draw(self, initiator):
        mode = self.regs.get(0x2208, 0) & 7
        prim, count = initiator & 0x3F, initiator >> 16
        if mode == 6:
            return self.resolve()
        if mode != 4 or not self.regs.get(0x2104, 0) & 15 or prim == 1:
            return
        t = self.texture()
        if not t:
            self.target = None
            return
        base, is_tiled, pitch, endian, swizzle = t
        self.count = count
        self.b.draws.append((prim, count, base, is_tiled, pitch, endian, swizzle >> 1 & 0xFFF))
        px = self.words(base, is_tiled, pitch)
        painted = px.astype(">u4") if not is_tiled else self.painted.get(base & 0x1FFFFFFF)
        if endian == 2:
            px = px.byteswap()
        # px now holds the GPU's little-endian texel read as big-endian: component k is byte k.
        texel = [px >> 24 & 255, px >> 16 & 255, px >> 8 & 255, px & 255]
        swizzle = swizzle >> 1 & 0xFFF
        comp = [texel[s] if s < 4 else px * 0 + (0 if s == 4 else 255) for s in (swizzle >> 3 * i & 7 for i in range(4))]
        if len(self.b.draws) <= 6 or len(self.b.draws) % 100 < 2:
            self.check_shaders(lambda x, y: [int(c[y, x]) for c in comp])
        self.target = comp, painted

    def words(self, base, is_tiled, pitch):
        import numpy as np
        if not is_tiled:
            return np.frombuffer(bytes(self.mem(base, pitch * 720 * 4)), ">u4").reshape(720, pitch)[:, :1280]
        if pitch not in self.order:
            self.order[pitch] = np.array([tiled(x, y, pitch) >> 2 for y in range(720) for x in range(1280)]).reshape(720, 1280)
        d = np.frombuffer(bytes(self.mem(base, pitch * 736 * 4)), ">u4")
        return d[self.order[pitch]]

    def resolve(self):
        import numpy as np
        dest, info = self.regs[0x2319], self.regs[0x231B]
        pitch, height = self.regs[0x231A] & 0x3FFF, self.regs[0x231A] >> 16 & 0x3FFF
        if self.target is None or (pitch, height) != (1280, 720):
            return self.warn(f"a resolve to {pitch}x{height} that isn't followed")
        comp, painted = [c for c in self.target[0]], self.target[1]
        if info >> 24 & 1:
            comp[0], comp[2] = comp[2], comp[0]
        out = comp[0] << 24 | comp[1] << 16 | comp[2] << 8 | comp[3]
        if info & 7 == 2:
            out = out.byteswap()
        if pitch not in self.order:
            self.order[pitch] = np.array([tiled(x, y, pitch) >> 2 for y in range(720) for x in range(1280)]).reshape(720, 1280)
        d = np.zeros(pitch * 736, ">u4")
        d[self.order[pitch]] = out
        self.b.uc.mem_write(PHYS + (dest & 0x1FFFFFFF), d.tobytes())
        self.b.resolves += 1
        self.painted[dest & 0x1FFFFFFF] = painted.copy() if painted is not None else None

    def flip(self, address):
        self.shown += 1
        painted = self.painted.get(address & 0x1FFFFFFF)
        if painted is not None:
            wrong = int(((self.words(address, True, 1280) ^ painted) >> 8 != 0).sum())
            if wrong:
                raise Fault(f"frame {self.shown} shows {wrong} pixels that aren't the ones painted")
            self.right += 1
        self.b.on_flip(address)


# --- the kernel ------------------------------------------------------------------------------------------------------

class Thread:
    def __init__(self, bench, entry, args, stack, hw):
        self.b, self.hw, self.wait, self.wake, self.done = bench, hw, None, None, False
        size = max((stack + 0xFFFF) & ~0xFFFF, 0x40000)
        self.stack = bench.alloc_stack(size)
        self.pcr = bench.alloc_stack(0x10000)
        self.tls = {}
        self.context = None
        self.handle = bench.new(self)
        self.priority = 0
        self.start = (entry, args)

    signaled = property(lambda self: self.done)


class Event:
    def __init__(self, auto, signaled):
        self.auto, self.signaled = auto, signaled


class Semaphore:
    def __init__(self, count, limit):
        self.count, self.limit = count, limit

    signaled = property(lambda self: self.count > 0)


class File:
    def __init__(self, f, path):
        self.f, self.path = f, path


class Block(Exception):
    """The calling thread waits: until ready() gives a value for r3, or until wake."""
    def __init__(self, ready, wake=None, late=0):
        self.ready, self.wake, self.late = ready, wake, late


class Bench:
    def __init__(self, xex, names, root, a):
        self.root, self.a, self.now, self.draws, self.resolves = root, a, 0, [], 0
        self.uc = uc = u.Uc(u.UC_ARCH_PPC, u.UC_MODE_PPC64 | u.UC_MODE_BIG_ENDIAN)
        uc.ctl_set_tlb_mode(u.UC_TLB_VIRTUAL)
        uc.mem_map(xex.base, (len(xex.image) + 0xFFFF) & ~0xFFFF)
        uc.mem_write(xex.base, bytes(xex.image))
        uc.mem_map(PHYS, RAM)
        uc.mem_map(TRAP, 0x10000)
        uc.mem_write(TRAP, struct.pack(">I", 0x48000000) * 0x4000)   # a branch to itself, never past it
        uc.mmio_map(GPU, GPU_BYTES, self.gpu_read, None, self.gpu_write, None)
        self.heap, self.stacks, self.phys = 0x40000000, 0x70000000, 0x1000000
        self.image_end = xex.base + len(xex.image)
        self.used = len(xex.image)
        self.maps, self.freed = {}, []
        self.handles, self.next_handle = {}, 0xF8000004
        self.threads, self.locks, self.tls_used = [], {}, 0
        self.gpu_regs = {0x1961 * 4: 640 << 16 | 480, 0x1928 * 4: 2, 0x1951 * 4: 0}
        self.interrupt = None
        self.audio = None
        self.next_vblank, self.next_audio = FRAME_NS, None
        self.frames, self.stop, self.pcm = 0, None, bytearray()
        self.gpu = Gpu(self, a.xsdk)
        self.calls, self.log, self.exited = {}, b"", False
        self.pads = sorted((int(f), int(b, 16)) for f, b in (p.split(":") for p in a.pad.split(",") if p))
        self.image_name = self.alloc_stack(0x10000)
        uc.mem_write(self.image_name, rb"\Device\Harddisk0\Partition1\stick\default.xex" + b"\0")
        uc.mem_write(self.image_name + 256, b'"default.xex" ' + a.args.encode() + b"\0")
        uc.mem_write(self.image_name + 512, struct.pack(">HHHH", 2, 0, 17559, 0))
        variables = {"ExLoadedImageName": self.image_name, "ExLoadedCommandLine": self.image_name + 256,
                     "XboxKrnlVersion": self.image_name + 512}
        for i, (library, ordinal, address, thunk, index) in enumerate(xex.imports):
            name = names[library, ordinal]
            if thunk:
                trap = TRAP + 4 * i
                words = struct.unpack(">4I", uc.mem_read(address, 16))
                if words != (1 << 24 | index << 16 | ordinal, 2 << 24 | index << 16 | ordinal, 0x7D6903A6, 0x4E800420):
                    raise Fault(f"{name}'s thunk isn't as the loader wants it")
                uc.mem_write(address, struct.pack(">II", 0x3D600000 | (trap + 0x8000) >> 16 & 0xFFFF, 0x396B0000 | trap & 0xFFFF))
                self.calls[trap] = name
            elif name in variables:
                uc.mem_write(address, struct.pack(">I", variables[name]))
        # The time base, and nothing else, is read where the image says so.
        self.mftb = {}
        for at in range(0, len(xex.image) - 3, 4):
            w = be(xex.image, at)
            if w & 0xFC0007FE == 0x7C0002E6 or w & 0xFC1FFFFE in (0x7C0C42A6, 0x7C0D42A6):
                self.mftb[xex.base + at] = w
        uc.hook_add(u.UC_HOOK_CODE, self.trapped, begin=TRAP, end=TRAP + 0xFFFF)
        for at in self.mftb:
            uc.hook_add(u.UC_HOOK_CODE, self.time_base, begin=at, end=at)
            uc.mem_write(at, struct.pack(">I", 0x60000000))
        self.pending = None
        self.current = None
        main = self.thread(xex.entry, [0], self.opt_stack(xex), 0)
        self.main = main

    @staticmethod
    def opt_stack(xex):
        return xex.opt.get(0x20200, 0x100000)

    # memory
    def alloc_stack(self, size):
        at = self.stacks
        self.stacks += size + 0x10000
        self.uc.mem_map(at, size)
        self.used += size
        return at

    def r32(self, at):
        return be(self.uc.mem_read(at, 4))

    def w32(self, at, value):
        if at:
            self.uc.mem_write(at, struct.pack(">I", value & 0xFFFFFFFF))

    def w64(self, at, value):
        self.uc.mem_write(at, struct.pack(">Q", value & (1 << 64) - 1))

    def i64(self, at):
        return struct.unpack(">q", self.uc.mem_read(at, 8))[0]

    def text(self, at):
        out = b""
        while b"\0" not in out:
            out += bytes(self.uc.mem_read(at + len(out), 16))
        return out.split(b"\0")[0].decode("latin1")

    # objects
    def new(self, thing):
        h = self.next_handle
        self.next_handle += 4
        self.handles[h] = thing
        return h

    def find(self, h):
        if h == 0xFFFFFFFE:
            return self.current
        if h not in self.handles:
            raise Fault(f"handle {h:08x} isn't open")
        return self.handles[h]

    # processor
    def thread(self, entry, args, stack, hw):
        t = Thread(self, entry, args, stack, hw)
        size = max((stack + 0xFFFF) & ~0xFFFF, 0x40000)
        self.w32(t.pcr + 0x70, t.stack + size)
        self.w32(t.pcr + 0x100, t.handle)
        self.uc.mem_write(t.pcr + 0x10C, bytes([hw]))
        t.context = self.fresh(entry, args, t.stack + size - 0x100, t.pcr)
        self.threads.append(t)
        return t

    def fresh(self, entry, args, sp, pcr):
        uc = self.uc
        blank = uc.context_save() if not self.threads else self.blank
        self.blank = blank
        uc.context_restore(blank)
        uc.reg_write(pc.UC_PPC_REG_MSR, 1 << 25 | 1 << 13)   # VEC, FP; SF clear: 32-bit addresses
        uc.reg_write(pc.UC_PPC_REG_1, sp)
        uc.reg_write(pc.UC_PPC_REG_13, pcr)
        for i, v in enumerate(args):
            uc.reg_write(pc.UC_PPC_REG_3 + i, v)
        uc.reg_write(pc.UC_PPC_REG_LR, RETURN)
        uc.reg_write(pc.UC_PPC_REG_PC, entry)
        return uc.context_save()

    def trapped(self, uc, address, size, _):
        self.pending = address
        uc.emu_stop()

    def spent(self):
        return int((time.perf_counter() - self.slice_start) * 1e9 / SLOWER) if self.slice_start else 0

    def ticks(self):
        return (self.now + self.spent()) * TB_HZ // 10**9 + 1

    def time_base(self, uc, address, size, _):
        w = self.mftb[address]
        value = self.ticks()
        if w & 0xFC1FFFFE == 0x7C0D42A6:
            value >>= 32
        uc.reg_write(pc.UC_PPC_REG_0 + (w >> 21 & 31), value & (1 << 64) - 1)
        if self.spent() > SLICE_NS:
            uc.reg_write(pc.UC_PPC_REG_PC, address + 4)
            uc.emu_stop()

    def run(self, t):
        """Runs a thread until it waits, ends or has had its slice, which ends at an import or a look at the time: the
        title spins on nothing else, and Unicorn loses state when it's stopped from outside."""
        uc = self.uc
        self.current = t
        uc.context_restore(t.context)
        limit = self.now + SLICE_NS
        while True:
            at = uc.reg_read(pc.UC_PPC_REG_PC) & 0xFFFFFFFF
            self.pending = None
            self.slice_start = time.perf_counter()
            try:
                uc.emu_start(at, 0xFFFFFFFC)
            except u.UcError as e:
                self.state(t)
                raise Fault(f"{e}")
            self.now += int((time.perf_counter() - self.slice_start) * 1e9 / SLOWER)
            self.slice_start = None
            if self.pending == RETURN:
                t.done = True
                return
            if self.pending is not None:
                name = self.calls[self.pending]
                args = [uc.reg_read(pc.UC_PPC_REG_3 + i) & 0xFFFFFFFF for i in range(8)]
                uc.reg_write(pc.UC_PPC_REG_PC, uc.reg_read(pc.UC_PPC_REG_LR) & 0xFFFFFFFC)
                call = getattr(self, name, None)
                if not call:
                    raise Fault(f"{name} isn't on the bench")
                try:
                    r = call(*args)
                except Block as b:
                    t.wait = b
                    t.context = uc.context_save()
                    return
                if r is not None:
                    uc.reg_write(pc.UC_PPC_REG_3, r & 0xFFFFFFFF)
                if t.done or self.stop:
                    return
            if self.now >= limit:
                t.context = uc.context_save()
                return

    def state(self, t):
        r = [self.uc.reg_read(pc.UC_PPC_REG_0 + i) & 0xFFFFFFFF for i in range(32)]
        print(f"bench: pc {self.uc.reg_read(pc.UC_PPC_REG_PC):08x} lr {self.uc.reg_read(pc.UC_PPC_REG_LR):08x}", file=sys.stderr)
        for i in range(0, 32, 8):
            print("bench:", " ".join(f"{v:08x}" for v in r[i:i + 8]), file=sys.stderr)

    def callback(self, entry, args):
        """Calls into the title from the kernel, on a stack of its own."""
        if not hasattr(self, "dpc"):
            stack, pcr = self.alloc_stack(0x10000), self.alloc_stack(0x10000)
            self.dpc = (stack + 0xFF00, pcr)
        t = Thread.__new__(Thread)
        t.wait, t.done, t.tls, t.handle, t.priority = None, False, {}, 0, 0
        t.context = self.fresh(entry, args, *self.dpc)
        while not t.done and not self.stop:
            self.run(t)
            if t.wait:
                raise Fault("a kernel callback waits")

    def schedule(self):
        while not self.stop:
            if self.now >= self.next_vblank:
                self.next_vblank += FRAME_NS
                self.frames += 1
                if self.interrupt:
                    self.gpu_regs[0x1951 * 4] = 1
                    self.callback(self.interrupt[0], [0, self.interrupt[1]])
                    self.gpu_regs[0x1951 * 4] = 0
            if self.audio and self.now >= self.next_audio:
                self.next_audio = max(self.next_audio + AUDIO_NS, self.now - 10 * AUDIO_NS)
                self.callback(self.audio[0], [self.audio[1]])
            ran = False
            for t in list(self.threads):
                if t.wait:
                    value = t.wait.ready()
                    if value is None and t.wait.wake is not None and self.now >= t.wait.wake:
                        value = t.wait.late
                    if value is None:
                        continue
                    t.wait = None
                    self.uc.context_restore(t.context)
                    self.uc.reg_write(pc.UC_PPC_REG_3, value & 0xFFFFFFFF)
                    t.context = self.uc.context_save()
                self.run(t)
                ran = True
                if t.done:
                    self.threads.remove(t)
                if self.stop:
                    break
            if not self.threads:
                self.stop = "every thread ended"
            if not ran:
                wakes = [t.wait.wake for t in self.threads if t.wait and t.wait.wake is not None]
                wakes += [self.next_vblank] if self.interrupt else []
                wakes += [self.next_audio] if self.audio else []
                if not wakes:
                    raise Fault("every thread waits for ever")
                self.now = max(self.now, min(wakes))
            if self.a.seconds and self.now > self.a.seconds * 10**9:
                self.stop = "time is up"

    # GPU registers
    def gpu_read(self, uc, offset, size, _):
        r = offset // 4
        if r == 0x194C:
            return (725 if (self.now // 1000) % 16683 > 15000 else 740)
        if r == 0x1928:                             # the colour table fills at once
            return 2
        if r == 0x183B:
            return 0
        if r == 0x399:
            return int(self.now * 0.5) & 0xFFFFFFFF
        return self.gpu_regs.get(offset, 0)

    def gpu_write(self, uc, offset, size, value, _):
        if size != 4:
            raise Fault(f"a {size}-byte store to a GPU register")
        self.gpu_regs[offset] = value
        if offset == 0x1C5 * 4:
            self.gpu.run_ring(value)
        elif offset == 0x183B * 4 and value:
            self.gpu.flip(self.gpu_regs[0x1844 * 4])

    def on_flip(self, address):
        n = self.gpu.shown
        if self.a.dump and n % self.a.every == 0:
            from PIL import Image
            px = self.gpu.words(address, True, 1280)            # bytes B, G, R, A
            Image.frombytes("RGB", (1280, 720), px.astype(">u4").tobytes(), "raw", "BGRX").save(f"{self.a.dump}{n:05d}.png")
        if self.a.frames and n >= self.a.frames:
            self.stop = f"{n} frames shown"

    # --- imports: kernel
    def DbgPrint(self, *a):
        print("DbgPrint:", self.text(a[0]).rstrip())
        return 0

    def ExCreateThread(self, out, stack, out_id, startup, entry, context, flags, *_):
        hw = (flags >> 24).bit_length() - 1 if flags >> 24 else 0
        t = self.thread_keep(startup or entry, [entry, context] if startup else [context], stack or 0x100000, hw)
        self.w32(out, t.handle)
        self.w32(out_id, t.handle & 0xFFFF)
        return 0

    def thread_keep(self, *a):
        kept = self.uc.context_save()
        t = self.thread(*a)
        self.uc.context_restore(kept)
        return t

    def ExTerminateThread(self, code, *_):
        self.current.done = True

    def ExRegisterTitleTerminateNotification(self, *_):
        return None

    def ExGetXConfigSetting(self, category, setting, out, size, needed, *_):
        return 0xC0000034

    def KeDelayExecutionThread(self, mode, alertable, interval, *_):
        n = self.i64(interval)
        raise Block(lambda: None, self.now + max(-n * 100, 0))

    def KeQueryPerformanceFrequency(self, *_):
        return 50000000

    def KeQuerySystemTime(self, out, *_):
        self.w64(out, 133_000_000_000_000_000 + self.now // 100)

    def KeSetAffinityThread(self, thread, mask, previous, *_):
        self.w32(previous, 1)
        return 0

    def KeSetBasePriorityThread(self, thread, increment, *_):
        return 0

    def KeQueryBasePriorityThread(self, *_):
        return 0

    def KeSetEvent(self, event, *_):
        e = self.find(event)
        old, e.signaled = e.signaled, True
        return int(old)

    def KeTlsAlloc(self, *_):
        self.tls_used += 1
        return self.tls_used - 1

    def KeTlsFree(self, *_):
        return 1

    def KeTlsGetValue(self, slot, *_):
        return self.current.tls.get(slot, 0)

    def KeTlsSetValue(self, slot, value, *_):
        self.current.tls[slot] = value
        return 1

    def MmAllocatePhysicalMemoryEx(self, flags, size, protect, low, high, alignment, *_):
        alignment = max(alignment, 0x10000 if protect & 0x20000000 else 0x1000)
        size = (size + 0xFFF) & ~0xFFF
        for i, (at, n) in enumerate(self.freed):
            if n == size and at % alignment == 0:
                del self.freed[i]
                break
        else:
            at = (self.phys + alignment - 1) & -alignment
            self.phys = at + size
        self.maps[PHYS + at] = size
        self.used += size
        self.memory()
        # what was there before stays there
        return PHYS + at

    def memory(self):
        if self.used > (512 - 32) << 20:
            raise Fault("more memory than the console has")

    def MmFreePhysicalMemory(self, kind, base, *_):
        size = self.maps.pop(base)
        self.freed.append((base - PHYS, size))
        self.used -= size

    def MmGetPhysicalAddress(self, address, *_):
        if not PHYS <= address < PHYS + RAM:
            raise Fault(f"MmGetPhysicalAddress({address:08x})")
        return address - PHYS

    def MmIsAddressValid(self, address, *_):
        return 1

    def MmQueryStatistics(self, out, *_):
        free = ((512 - 32 << 20) - self.used) // 4096
        d = bytearray(self.uc.mem_read(out, 104))
        struct.pack_into(">III", d, 4, 0x20000, 0, free)
        self.uc.mem_write(out, bytes(d))
        return 0

    def NtAllocateVirtualMemory(self, base_at, size_at, kind, protect, *_):
        base, size = self.r32(base_at), self.r32(size_at)
        page = 0x10000 if kind & 0x20000000 or base < 0x50000000 else 0x1000
        size = (size + page - 1) & -page
        if not base:
            base = self.heap
            self.heap += size + page
            if self.heap > 0x70000000:
                return 0xC0000017
            self.maps[base] = [size, 0]
        if kind & 0x1000:
            owner = next(b for b, v in self.maps.items() if isinstance(v, list) and b <= base < b + v[0])
            self.uc.mem_map(base, size)
            self.maps[owner][1] += size
            self.used += size
            self.memory()
        self.w32(base_at, base)
        self.w32(size_at, size)
        return 0

    def NtFreeVirtualMemory(self, base_at, size_at, kind, *_):
        base, size = self.r32(base_at), self.r32(size_at)
        if kind & 0x8000:
            size, committed = self.maps.pop(base)
            self.uc.mem_unmap(base, committed)
            self.used -= committed
        else:
            self.uc.mem_unmap(base, size)
            self.used -= size
        return 0

    def NtClose(self, handle, *_):
        thing = self.handles.pop(handle, None)
        if isinstance(thing, File):
            thing.f.close()
        return 0

    def NtCreateEvent(self, out, attributes, kind, initial, *_):
        self.w32(out, self.new(Event(kind == 1, bool(initial))))
        return 0

    def NtSetEvent(self, handle, previous, *_):
        e = self.find(handle)
        self.w32(previous, int(e.signaled))
        e.signaled = True
        return 0

    def NtCreateSemaphore(self, out, attributes, count, limit, *_):
        self.w32(out, self.new(Semaphore(count, limit)))
        return 0

    def NtReleaseSemaphore(self, handle, count, previous, *_):
        s = self.find(handle)
        self.w32(previous, s.count)
        if s.count + count > s.limit:
            return 0xC0000047
        s.count += count
        return 0

    def NtDuplicateObject(self, source, out, *_):
        self.w32(out, self.new(self.find(source)))
        return 0

    def ObReferenceObjectByHandle(self, handle, kind, out, *_):
        self.find(handle)
        self.w32(out, handle if handle != 0xFFFFFFFE else self.current.handle)
        return 0

    def ObDereferenceObject(self, *_):
        return 0

    def NtWaitForSingleObjectEx(self, handle, mode, alertable, timeout, *_):
        thing = self.find(handle)

        def ready():
            if not thing.signaled:
                return None
            if isinstance(thing, Semaphore):
                thing.count -= 1
            elif isinstance(thing, Event) and thing.auto:
                thing.signaled = False
            return 0
        now = ready()
        if now is not None:
            return now
        raise Block(ready, self.now + max(-self.i64(timeout) * 100, 0) if timeout else None, 0x102)

    def NtYieldExecution(self, *_):
        raise Block(lambda: 0)

    # critical sections, by address
    def RtlInitializeCriticalSection(self, at, *_):
        self.locks[at] = [None, 0]

    def RtlTryEnterCriticalSection(self, at, *_):
        lock = self.locks.setdefault(at, [None, 0])
        if lock[0] not in (None, self.current):
            return 0
        lock[0] = self.current
        lock[1] += 1
        return 1

    def RtlEnterCriticalSection(self, at, *_):
        if self.RtlTryEnterCriticalSection(at):
            return None
        me, lock = self.current, self.locks[at]

        def ready():
            if lock[0] is not None:
                return None
            lock[:] = [me, 1]
            return 0
        raise Block(ready)

    def RtlLeaveCriticalSection(self, at, *_):
        lock = self.locks[at]
        if lock[0] is not self.current:
            raise Fault("a critical section left by a thread that isn't in it")
        lock[1] -= 1
        if not lock[1]:
            lock[0] = None

    # files
    def path(self, attributes):
        name = self.r32(attributes + 4)
        length = struct.unpack(">H", self.uc.mem_read(name, 2))[0]
        text = bytes(self.uc.mem_read(self.r32(name + 4), length)).decode("latin1")
        if not text.lower().startswith("game:\\") or "/" in text:
            return text, None
        want = text[6:].lower()
        for n in os.listdir(self.root):
            if n.lower() == want:
                return text, os.path.join(self.root, n)
        return text, os.path.join(self.root, text[6:])

    def NtCreateFile(self, out, access, attributes, status, reserve, file_attributes, share, disposition, *_):
        options = self.r32((self.uc.reg_read(pc.UC_PPC_REG_1) & 0xFFFFFFFF) + 0x54)
        text, path = self.path(attributes)
        if not options & 0x20:
            raise Fault(f"NtCreateFile({text}) without synchronous IO: options {options:x}")
        if not path:
            return 0xC000003A
        if text.lower().endswith(".log"):
            self.log_handle = self.new(None)
            self.w32(out, self.log_handle)
            return 0
        if access & 0x40000000 or not os.path.exists(path):
            return 0xC0000034
        self.w32(out, self.new(File(open(path, "rb"), path)))
        self.w32(status + 4, 1)
        return 0

    def NtReadFile(self, handle, event, apc, context, status, buffer, length, offset):
        f = self.find(handle).f
        if offset:
            f.seek(self.i64(offset))
        d = f.read(length)
        if not d:
            return 0xC0000011
        self.uc.mem_write(buffer, d)
        self.w32(status, 0)
        self.w32(status + 4, len(d))
        return 0

    def NtWriteFile(self, handle, event, apc, context, status, buffer, length, offset):
        if handle != self.log_handle:
            raise Fault("a write to something that isn't the log")
        text = bytes(self.uc.mem_read(buffer, length))
        self.log += text
        sys.stdout.write(text.decode("latin1").replace("\r", ""))
        sys.stdout.flush()
        self.w32(status + 4, length)
        return 0

    def NtFlushBuffersFile(self, *_):
        return 0

    def NtSetInformationFile(self, *_):
        return 0

    def NtQueryInformationFile(self, handle, status, out, length, kind, *_):
        if kind != 34:
            raise Fault(f"NtQueryInformationFile class {kind}")
        size = os.path.getsize(self.find(handle).path)
        self.uc.mem_write(out, struct.pack(">QQQQQQII", 1, 1, 1, 1, size, size, 0x80, 0))
        return 0

    def NtQueryFullAttributesFile(self, *_):
        return 0xC0000034

    def XeCryptRandom(self, out, length, *_):
        self.uc.mem_write(out, bytes(i * 37 & 255 for i in range(length)))

    # video
    def VdQueryVideoMode(self, out, *_):
        self.uc.mem_write(out, struct.pack(">IIIIIfI5I", 1280, 720, 0, 1, 1, 60.0, 1, *[0] * 5))

    def VdInitializeEngines(self, *_):
        return 1

    def VdShutdownEngines(self, *_):
        return None

    def VdInitializeRingBuffer(self, address, size, *_):
        self.gpu.ring, self.gpu.size, self.gpu.read = address, (8 << size) // 4, 0

    def VdEnableRingBufferRPtrWriteBack(self, address, *_):
        self.gpu.rptr = address

    def VdSetSystemCommandBufferGpuIdentifierAddress(self, *_):
        return None

    def VdSetGraphicsInterruptCallback(self, callback, context, *_):
        self.interrupt = (callback, context) if callback else None

    def VdCallGraphicsNotificationRoutines(self, *_):
        return None

    def VdGetSystemCommandBuffer(self, out, value, *_):
        self.uc.mem_write(out, bytes(0x94))
        self.w32(value, 0xBEEF0000)

    def VdSwap(self, space, *_):
        self.uc.mem_write(space, struct.pack(">I", 0x80000000) * 64)

    # sound
    def XAudioRegisterRenderDriverClient(self, client, out, *_):
        context = self.alloc_stack(0x10000)
        self.w32(context, self.r32(client + 4))
        self.audio, self.next_audio = (self.r32(client), context), self.now + AUDIO_NS
        self.w32(out, 0x41550000)
        return 0

    def XAudioUnregisterRenderDriverClient(self, *_):
        self.audio = None
        return 0

    def XAudioSubmitRenderDriverFrame(self, driver, samples, *_):
        if self.a.wav:
            f = struct.unpack(">512f", self.uc.mem_read(samples, 2048))
            for i in range(256):
                self.pcm += struct.pack("<hh", int(f[i] * 32767), int(f[256 + i] * 32767))
        return 0

    # XAM
    def XamInputGetState(self, user, flags, out, *_):
        if user:
            return 0x48F
        buttons = 0
        for frame, b in self.pads:
            if self.gpu.shown >= frame:
                buttons = b if self.gpu.shown < frame + 4 else 0
        self.uc.mem_write(out, struct.pack(">IHBBhhhh", self.gpu.shown, buttons, 0, 0, 0, 0, 0, 0))
        return 0

    def GetTimeZoneInformation(self, out, *_):
        self.uc.mem_write(out, bytes(172))
        return 0

    def XamLoaderTerminateTitle(self, *_):
        self.stop, self.exited = "the title ended", True

    def XGetLanguage(self, *_):
        return 1


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("xex")
    p.add_argument("dir")
    p.add_argument("--xsdk", default="third_party/xsdk", help="xSDK's checkout, for the imports' names")
    p.add_argument("--seconds", type=float, default=0, help="stop after this much of the title's time")
    p.add_argument("--frames", type=int, default=0, help="stop after this many shown frames")
    p.add_argument("--dump", help="write shown frames as PREFIXnnnnn.png")
    p.add_argument("--every", type=int, default=1)
    p.add_argument("--pad", default="", help="frame:buttons in hex, held 4 frames")
    p.add_argument("--wav")
    p.add_argument("--args", default="", help="more words for the title's command line")
    a = p.parse_args()
    names = {}
    for line in open(os.path.join(a.xsdk, "imports/imports.txt")):
        f = line.split("#")[0].split()
        if f:
            names[f[0], int(f[1], 16)] = f[2]
    b = None
    try:
        b = Bench(Xex(a.xex), names, a.dir, a)
        b.schedule()
    except Fault as e:
        print(f"bench: FAILED: {e}", file=sys.stderr)
        return 1
    print(f"bench: {b.stop}; {b.now / 1e9:.1f} s, {b.gpu.shown} flips, {b.resolves} resolves, {len(b.draws)} textured draws, "
          f"{b.used >> 20} MB in use\n"
          f"bench: {b.gpu.right} shown frames are the pixels painted, the shaders of {b.gpu.checked} draws run")
    if a.wav:
        with wave.open(a.wav, "wb") as w:
            w.setnchannels(2)
            w.setsampwidth(2)
            w.setframerate(48000)
            w.writeframes(bytes(b.pcm))
    return 0


if __name__ == "__main__":
    sys.exit(main())

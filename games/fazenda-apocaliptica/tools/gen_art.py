"""Procedural PS1-style textures (64x64, nearest filtering, original work). Usage (from tools/): python3 gen_art.py ..
Each texture is tileable and baked in colour; materials reference them with a white tint."""
import sys
import numpy as np
from PIL import Image

root = sys.argv[1]
rng = np.random.default_rng(1977)
N = 64


def noise(scale, seed=0):
    r = np.random.default_rng(seed + 11)
    small = r.random((scale, scale))
    img = Image.fromarray((small * 255).astype(np.uint8)).resize((N, N), Image.BILINEAR)
    return np.asarray(img, dtype=np.float32) / 255.0


def fbm(seed=0):
    return 0.5 * noise(4, seed) + 0.3 * noise(8, seed + 1) + 0.2 * noise(16, seed + 2)


def blend(base, var, amount):
    return np.clip(np.array(base, dtype=np.float32)[None, None, :] * (1 + (var[..., None] - 0.5) * amount), 0, 255)


def speckle(img, color, density, seed):
    r = np.random.default_rng(seed)
    mask = r.random((N, N)) < density
    img[mask] = color
    return img


def save(name, arr):
    Image.fromarray(np.clip(arr, 0, 255).astype(np.uint8)).save(f"{root}/assets/textures/{name}.png")


# grass: green with darker clumps and a few dry/brown pixels
g = blend((78, 96, 52), fbm(1), 0.55)
g = speckle(g, (62, 80, 42), 0.05, 2)
g = speckle(g, (100, 108, 58), 0.025, 3)
g = speckle(g, (90, 76, 50), 0.01, 4)
save("tex_ground", g)

# road / dirt with gravel
d = blend((98, 80, 62), fbm(5), 0.5)
d = speckle(d, (140, 128, 112), 0.07, 6)
d = speckle(d, (62, 50, 40), 0.09, 7)
save("tex_road", d)

# plaster wall with vertical stains and a hairline crack
p = blend((176, 156, 124), fbm(8), 0.35)
col = np.tile(noise(8, 9)[0:1, :], (N, 1))
p = p * (1 - 0.18 * (col[..., None]))
for y in range(10, 40):
    p[y, 20 + (y * 3) % 5] *= 0.6
save("tex_wall", p)


# vertical barn boards
def boards(base, seam, vertical=True, width=8, seed=0):
    a = blend(base, fbm(seed), 0.45)
    for i in range(0, N, width):
        if vertical:
            a[:, i] = seam
        else:
            a[i, :] = seam
    grain = np.tile(noise(32, seed + 3)[:1, :] if vertical else noise(32, seed + 3)[:, :1], (N, 1) if vertical else (1, N))
    a = a * (0.85 + 0.3 * grain[..., None])
    return a


save("tex_barn", boards((140, 52, 40), (50, 18, 14), True, 8, 12))
save("tex_wood", boards((142, 100, 62), (62, 40, 24), False, 8, 14))
save("tex_trunk", boards((78, 54, 32), (38, 24, 14), True, 4, 16))

# roof shingles: offset rows
r = blend((92, 62, 52), fbm(18), 0.4)
for row in range(0, N, 8):
    r[row, :] = (40, 26, 22)
    off = 8 if (row // 8) % 2 else 0
    for x in range(off, N, 16):
        r[row:row + 8, x] = (40, 26, 22)
save("tex_roof", r)

# hay
h = blend((206, 172, 78), fbm(20), 0.5)
for i in range(60):
    x, y = rng.integers(0, N), rng.integers(0, N)
    h[y, max(0, x - 6):x] = (232, 200, 108)
save("tex_hay", h)

# leaves
l = blend((36, 78, 38), fbm(22), 0.8)
l = speckle(l, (22, 52, 26), 0.2, 23)
l = speckle(l, (64, 108, 52), 0.08, 24)
save("tex_leaves", l)

# stone
s = blend((150, 146, 140), fbm(25), 0.5)
for i in range(0, N, 16):
    s[i, :] *= 0.6
    s[:, i + (8 if (i // 16) % 2 else 0) % N] *= 0.7
save("tex_stone", s)

# rusty metal with rivets
m = blend((120, 96, 84), fbm(27), 0.6)
rust = noise(8, 28) > 0.62
m[rust] = m[rust] * np.array([1.2, 0.8, 0.5])
for i in (4, 28, 52):
    for j in (4, 28, 52):
        m[j:j + 2, i:i + 2] = (60, 50, 46)
save("tex_metal", m)

# creature skin: dark mottled, faint veins
k = blend((44, 40, 46), fbm(30), 0.9)
k = speckle(k, (20, 18, 22), 0.15, 31)
k = speckle(k, (84, 70, 76), 0.03, 32)
save("tex_skin", k)

# soil for plots (dark, damp)
o = blend((70, 50, 36), fbm(33), 0.6)
o = speckle(o, (40, 28, 20), 0.12, 34)
save("tex_soil", o)
print("textures written")

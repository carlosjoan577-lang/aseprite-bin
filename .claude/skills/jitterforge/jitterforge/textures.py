"""Procedural PS1-style textures: small, tileable, 16 colours, 15-bit colour with ordered dithering.

The same colour name always yields the same texture (seeded by the name), so every asset in a pack
shares one look.
"""
import zlib

import numpy as np
from PIL import Image

KINDS = ("wood", "stone", "metal", "ground", "foliage", "cloth", "skin", "bone", "smooth", "flat")

_BY_NAME = {
    "wood": "wood", "stone": "stone", "metal": "metal", "iron": "metal", "rust": "metal", "gold": "metal",
    "brass": "metal", "copper": "metal", "dirt": "ground", "sand": "ground", "mud": "ground",
    "grass": "foliage", "moss": "foliage", "leaf": "foliage", "bone": "bone", "paper": "bone",
    "skin": "skin", "flesh": "skin", "blood": "skin", "fur": "cloth", "hair": "cloth", "cloth": "cloth",
    "water": "smooth", "ice": "smooth", "glass": "smooth",
}

BAYER4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - 0.47


def kind_for(name):
    """Pick a texture kind from a palette name ('wood_dark' -> wood, 'cloth_red' -> cloth)."""
    if not isinstance(name, str) or name.startswith("#"):
        return "cloth"
    for key in (name, name.split("_")[0]):
        if key in _BY_NAME:
            return _BY_NAME[key]
    return "cloth"


# ---------------------------------------------------------------------------------------------- noise
def _noise(size, cells_x, cells_y, rng):
    """Tileable value noise in 0..1."""
    g = rng.random((cells_y, cells_x))
    y = np.arange(size) * cells_y / size
    x = np.arange(size) * cells_x / size
    y0, x0 = y.astype(int), x.astype(int)
    fy, fx = y - y0, x - x0
    fy, fx = fy * fy * (3 - 2 * fy), fx * fx * (3 - 2 * fx)
    y1, x1 = (y0 + 1) % cells_y, (x0 + 1) % cells_x
    a = g[y0][:, x0]
    b = g[y0][:, x1]
    c = g[y1][:, x0]
    d = g[y1][:, x1]
    top = a + (b - a) * fx[None]
    bot = c + (d - c) * fx[None]
    return top + (bot - top) * fy[:, None]


def _fbm(size, rng, cells=4, octaves=3, stretch=(1, 1)):
    out, amp, tot = np.zeros((size, size)), 1.0, 0.0
    for o in range(octaves):
        c = cells * 2 ** o
        out += amp * _noise(size, max(1, int(c * stretch[0])), max(1, int(c * stretch[1])), rng)
        tot += amp
        amp *= 0.5
    return out / tot


def _walk(size, rng, n, length, mask, step_y=(-1, 2), step_x=(-1, 2)):
    """Random wrapping walks drawn into mask (cracks, scratches, blades)."""
    for _ in range(n):
        y, x = rng.integers(0, size, 2)
        for _ in range(length):
            mask[y % size, x % size] = 1
            y += rng.integers(*step_y)
            x += rng.integers(*step_x)


# ---------------------------------------------------------------------------------------------- kinds
def _pattern(kind, size, rng):
    """Brightness multiplier (size, size), around 1."""
    if kind == "wood":
        warp = _fbm(size, rng, 2, 2, (1, 2))
        x = np.arange(size)[None] / size
        rings = np.sin((x * 5 + warp * 1.4) * 2 * np.pi)
        m = 0.9 + 0.16 * _fbm(size, rng, 4, 3, (2, 1)) + np.where(rings > 0.75, -0.18, 0)
        seam = np.zeros((size, size))
        seam[:, :1] = -0.25
        return m + seam
    if kind == "stone":
        m = 0.66 + 0.5 * _fbm(size, rng, 4, 4)
        cracks = np.zeros((size, size))
        _walk(size, rng, 5, size, cracks)
        r = rng.random((size, size))
        return m - 0.3 * cracks + np.where(r < 0.05, 0.14, 0) - np.where(r > 0.95, 0.12, 0)
    if kind == "metal":
        m = 0.76 + 0.36 * _fbm(size, rng, 4, 3, (4, 0.25))
        scratch = np.zeros((size, size))
        _walk(size, rng, 4, size // 6, scratch, (0, 1), (1, 2))
        stain = _fbm(size, rng, 3, 3) > 0.7
        return m + 0.1 * scratch - np.where(stain, 0.08, 0)
    if kind == "ground":
        m = 0.8 + 0.3 * _fbm(size, rng, 4, 4)
        r = rng.random((size, size))
        return m + np.where(r < 0.05, 0.22, 0) - np.where(r > 0.93, 0.2, 0)
    if kind == "foliage":
        m = 0.78 + 0.3 * _fbm(size, rng, 4, 3)
        blades = np.zeros((size, size))
        _walk(size, rng, size // 2, 5, blades, (-1, 0), (-1, 2))
        dark = np.zeros((size, size))
        _walk(size, rng, size // 3, 4, dark, (-1, 0), (-1, 2))
        return m + 0.2 * blades - 0.2 * dark
    if kind == "cloth":
        y, x = np.mgrid[0:size, 0:size]
        weave = np.where((x // 2 + y // 2) % 2 == 0, 0.05, -0.05)
        fold = 0.85 + 0.25 * _fbm(size, rng, 2, 2, (2, 1))
        return fold + weave
    if kind == "skin":
        m = 0.9 + 0.16 * _fbm(size, rng, 2, 3)
        blot = _fbm(size, rng, 6, 2) > 0.72
        return m - np.where(blot, 0.05, 0)
    if kind == "bone":
        m = 0.86 + 0.2 * _fbm(size, rng, 3, 3, (2, 1))
        lines = np.zeros((size, size))
        _walk(size, rng, 4, size // 3, lines, (0, 2), (-1, 2))
        return m - 0.18 * lines
    if kind == "smooth":
        return 0.9 + 0.18 * _fbm(size, rng, 2, 2)
    return np.ones((size, size))


def psx(img):
    """float RGB 0..1 -> uint8 with 15-bit colour, Bayer dithering and a 16-colour palette."""
    s = img.shape[0]
    th = np.tile(BAYER4, (s // 4 + 1, s // 4 + 1))[:s, :s, None]
    q = np.clip(np.round(img * 31 + th), 0, 31) / 31
    pil = Image.fromarray((q * 255).astype(np.uint8))
    pil = pil.quantize(16, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE).convert("RGB")
    return np.asarray(pil)


def make(color_name, rgb, kind=None, size=64):
    """Texture (size, size, 3) uint8 for a colour. Deterministic per colour name and kind."""
    kind = kind or kind_for(color_name)
    rng = np.random.default_rng(zlib.crc32(f"{color_name}:{kind}:{size}".encode()))
    base = np.asarray(rgb, float)
    m = _pattern(kind, size, rng)
    hue = 0.04 * (_fbm(size, rng, 2, 2)[..., None] - 0.5) * np.array([1, 0.2, -1])  # warm/cool drift
    img = np.clip(base[None, None] * m[..., None] + hue, 0, 1)
    return psx(img)

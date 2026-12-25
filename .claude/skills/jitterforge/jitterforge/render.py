"""Tiny software rasterizer (numpy + Pillow).

Two looks:
- preview: orthographic, flat light, dark edges, metre grid. This is how Claude *sees* the model.
- ps1: what a PlayStation would draw: perspective camera at 320x240, vertices snapped to whole
  pixels (the wobble), affine texture mapping (the warp), depth fog, 15-bit dithered colour.
"""
import math

import numpy as np
from PIL import Image, ImageDraw, ImageFont

BG = np.array([38, 36, 44], float)
GRID = np.array([62, 60, 72], float)
GRID_MAJOR = np.array([88, 85, 100], float)
BAYER4 = np.array([[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]]) / 16 - 0.47


class RenderData:
    """Everything the rasterizer needs, per triangle."""

    def __init__(self, tris, colors, glow, uv=None, tex=None, textures=(), shade=None):
        m = len(tris)
        self.tris = np.asarray(tris, float)
        self.colors = np.asarray(colors, float)
        self.glow = np.asarray(glow, bool)
        self.uv = np.zeros((m, 3, 2)) if uv is None else np.asarray(uv, float)
        self.tex = np.full(m, -1) if tex is None else np.asarray(tex, int)
        self.textures = [np.asarray(t, float) / 255 for t in textures]
        self.shade = np.ones((m, 3)) if shade is None else np.asarray(shade, float)


def _rot(yaw, pitch):
    y, p = math.radians(yaw), math.radians(pitch)
    cy, sy, cp, sp = math.cos(y), math.sin(y), math.cos(p), math.sin(p)
    ry = np.array([[cy, 0, -sy], [0, 1, 0], [sy, 0, cy]])
    rx = np.array([[1, 0, 0], [0, cp, -sp], [0, sp, cp]])
    return rx @ ry


def render(d, yaw=30, pitch=20, size=384, center=(0, 0, 0), radius=1.0, mode="preview", edges=True,
           grid=True, fill=0.8, height=None, fog=(46, 40, 52), zoom=1.0):
    """Render RenderData -> uint8 image (height, size, 3)."""
    W, H = size, height or size
    R = _rot(yaw, pitch)
    c = np.asarray(center, float)
    P = (d.tris - c) @ R.T
    ps1 = mode == "ps1"
    if ps1:
        dist = radius * 2.6
        zc = dist - P[..., 2]                       # distance in front of the camera
        f = H * 0.95 * dist / (2 * radius * 1.05) * zoom
        ok = (zc > 0.05).all(1)
        zc = np.maximum(zc, 0.05)
        sx = np.round(W / 2 + P[..., 0] * f / zc)   # snap to whole pixels: PS1 vertex wobble
        sy = np.round(H / 2 - P[..., 1] * f / zc)
        depth = -zc
    else:
        scale = min(W, H) * fill / (2 * radius)
        sx = W / 2 + P[..., 0] * scale
        sy = H / 2 - P[..., 1] * scale
        depth = P[..., 2]
        ok = np.ones(len(P), bool)

    img = np.empty((H, W, 3), float)
    if ps1:
        t = np.linspace(0, 1, H)[:, None, None]
        img[:] = np.asarray(fog, float) * (0.55 + 0.45 * t)
    else:
        img[:] = BG
        if grid:
            _ground(img, R, c, scale, W, H)
    zbuf = np.full((H, W), -np.inf)
    ids = np.full((H, W), -1, int)

    n = np.cross(d.tris[:, 1] - d.tris[:, 0], d.tris[:, 2] - d.tris[:, 0]) @ R.T
    n /= np.maximum(np.linalg.norm(n, axis=1, keepdims=True), 1e-12)
    light = np.array([-0.45, 0.65, 0.6])
    light /= np.linalg.norm(light)
    lam = (0.6 if ps1 else 0.42) + (0.55 if ps1 else 0.58) * np.clip(n @ light, 0, 1)
    area = (sx[:, 1] - sx[:, 0]) * (sy[:, 2] - sy[:, 0]) - (sx[:, 2] - sx[:, 0]) * (sy[:, 1] - sy[:, 0])
    visible = np.nonzero(ok & (area < -1e-9))[0]   # back-face culling: inside-out parts show as holes

    for t in visible:
        x0, x1 = int(max(sx[t].min(), 0)), int(min(math.ceil(sx[t].max()), W - 1))
        y0, y1 = int(max(sy[t].min(), 0)), int(min(math.ceil(sy[t].max()), H - 1))
        if x0 > x1 or y0 > y1:
            continue
        gx, gy = np.meshgrid(np.arange(x0, x1 + 1) + 0.5, np.arange(y0, y1 + 1) + 0.5)
        (ax, bx, cx), (ay, by, cy) = sx[t], sy[t]
        den = (by - cy) * (ax - cx) + (cx - bx) * (ay - cy)
        w0 = ((by - cy) * (gx - cx) + (cx - bx) * (gy - cy)) / den
        w1 = ((cy - ay) * (gx - cx) + (ax - cx) * (gy - cy)) / den
        w2 = 1 - w0 - w1
        inside = (w0 >= -1e-6) & (w1 >= -1e-6) & (w2 >= -1e-6)
        if not inside.any():
            continue
        zz = w0 * depth[t, 0] + w1 * depth[t, 1] + w2 * depth[t, 2]
        sub = zbuf[y0:y1 + 1, x0:x1 + 1]
        win = inside & (zz > sub)
        if not win.any():
            continue
        sub[win] = zz[win]
        ids[y0:y1 + 1, x0:x1 + 1][win] = t
        w0, w1, w2 = w0[win], w1[win], w2[win]
        if d.glow[t]:
            col = np.tile(d.colors[t], (len(w0), 1))
        else:
            if d.tex[t] >= 0:
                tx = d.textures[d.tex[t]]
                s = tx.shape[0]
                u = w0 * d.uv[t, 0, 0] + w1 * d.uv[t, 1, 0] + w2 * d.uv[t, 2, 0]   # affine, like the PS1
                v = w0 * d.uv[t, 0, 1] + w1 * d.uv[t, 1, 1] + w2 * d.uv[t, 2, 1]
                col = tx[(np.floor(v * s) % s).astype(int), (np.floor(u * s) % s).astype(int)]
            else:
                col = np.tile(d.colors[t], (len(w0), 1))
            sh = w0 * d.shade[t, 0] + w1 * d.shade[t, 1] + w2 * d.shade[t, 2]
            col = col * (lam[t] * sh)[:, None]
        img[y0:y1 + 1, x0:x1 + 1][win] = col * 255

    if ps1:
        hit = ids >= 0
        zc_pix = -zbuf[hit]
        fogk = np.clip((zc_pix - radius * 2.4) / (radius * 3.0), 0, 0.6)[:, None]
        img[hit] = img[hit] * (1 - fogk) + np.asarray(fog, float) * fogk
        th = np.tile(BAYER4, (H // 4 + 1, W // 4 + 1))[:H, :W, None]
        img = np.clip(np.round(img / 255 * 31 + th), 0, 31) / 31 * 255
    elif edges:
        edge = np.zeros_like(ids, bool)
        edge[:, :-1] |= ids[:, :-1] != ids[:, 1:]
        edge[:-1, :] |= ids[:-1, :] != ids[1:, :]
        edge &= ids >= 0
        img[edge] *= 0.62
    return img.clip(0, 255).astype(np.uint8)


def _ground(img, R, c, scale, W, H):
    """Draw a 0.25 m grid (1 m lines brighter) on y = 0 behind the model."""
    gy, gx = np.mgrid[0:H, 0:W] + 0.5
    vx, vy = (gx - W / 2) / scale, (H / 2 - gy) / scale
    Rt = R.T
    dvec = Rt[:, 2]
    o = np.stack([vx, vy, np.zeros_like(vx)], -1) @ Rt.T + c
    if abs(dvec[1]) < 0.05:
        img[np.abs(o[..., 1]) < 0.5 / scale] = GRID_MAJOR
        return
    t = -o[..., 1] / dvec[1]
    w = o + t[..., None] * dvec
    for step, col, thick in ((0.25, GRID, 0.6), (1.0, GRID_MAJOR, 0.9)):
        fx = np.abs((w[..., 0] / step + 0.5) % 1 - 0.5) * step
        fz = np.abs((w[..., 2] / step + 0.5) % 1 - 0.5) * step
        line = (np.minimum(fx, fz) < thick / scale) & (np.abs(w[..., 0]) < 3) & (np.abs(w[..., 2]) < 3)
        img[line] = col


def _font(px):
    try:
        return ImageFont.load_default(size=px)
    except TypeError:
        return ImageFont.load_default()


VIEWS = [("FRONT", 0, 0), ("RIGHT SIDE", -90, 0), ("3/4 FRONT", 35, 25), ("3/4 BACK", 215, 25)]


def sheet(d, center, radius, title, path, cell=384, ps1_inset=False):
    """2x2 preview sheet with labels and a footer line; a small PS1-look view in the corner."""
    out = Image.new("RGB", (cell * 2, cell * 2 + 30), tuple(int(x) for x in BG))
    dr = ImageDraw.Draw(out)
    f, fs = _font(15), _font(14)
    for k, (label, yaw, pitch) in enumerate(VIEWS):
        im = Image.fromarray(render(d, yaw, pitch, cell, center, radius))
        x, y = (k % 2) * cell, (k // 2) * cell
        out.paste(im, (x, y))
        dr.text((x + 8, y + 6), label, fill=(200, 196, 210), font=f)
    if ps1_inset:
        im = Image.fromarray(render(d, 35, 18, 160, center, radius, mode="ps1", height=120))
        im = im.resize((240, 180), Image.NEAREST)
        out.paste(im, (cell * 2 - 246, cell * 2 - 186))
        dr.rectangle([cell * 2 - 247, cell * 2 - 187, cell * 2 - 6, cell * 2 - 6], outline=(20, 19, 24), width=1)
        dr.text((cell * 2 - 240, cell * 2 - 184), "PS1", fill=(230, 226, 236), font=f)
    dr.line([(cell, 0), (cell, cell * 2)], fill=(20, 19, 24), width=2)
    dr.line([(0, cell), (cell * 2, cell)], fill=(20, 19, 24), width=2)
    dr.text((8, cell * 2 + 7), title, fill=(220, 216, 228), font=fs)
    out.save(path)


def turntable(d, center, radius, path, frames=48, pitch=16, scale=2, zoom=1.0, start=30):
    """Looping GIF in the PS1 look: 320x240, snapped vertices, affine textures, fog, dithering."""
    imgs = []
    for k in range(frames):
        im = render(d, start + 360 * k / frames, pitch, 320, center, radius, mode="ps1", height=240, zoom=zoom)
        imgs.append(Image.fromarray(im).resize((320 * scale, 240 * scale), Image.NEAREST))
    imgs[0].save(path, save_all=True, append_images=imgs[1:], duration=70, loop=0, optimize=True)

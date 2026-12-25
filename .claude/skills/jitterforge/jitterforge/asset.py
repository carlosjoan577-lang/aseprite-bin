"""Asset: collect coloured parts, check them, export .glb + preview sheet (+ optional PS1 turntable GIF).
Pack: several assets sharing one look, with a contact sheet to check they belong together."""
import os

import numpy as np

from . import contact, render, textures
from .gltf import write_glb
from .mesh import Mesh
from .palette import GLOWING, rgb

BUDGETS = {"tiny": 150, "prop": 300, "weapon": 400, "furniture": 400, "character": 800,
           "creature": 1000, "vehicle": 1200, "building": 1500, "scene": 5000}


def box_uv(tris, long_axis, scale):
    """Per-triangle box projection. The texture's v runs along the part's long axis (wood grain
    follows a plank, metal streaks follow a bar). UVs are in tiles: world metres * scale."""
    n = np.abs(np.cross(tris[:, 1] - tris[:, 0], tris[:, 2] - tris[:, 0]))
    dom = n.argmax(1)
    uv = np.zeros(tris.shape[:2] + (2,))
    for a in range(3):
        sel = dom == a
        if not sel.any():
            continue
        p, q = [k for k in range(3) if k != a]
        if q != long_axis and p == long_axis:
            p, q = q, p
        uv[sel, :, 0] = tris[sel][:, :, p] * scale
        uv[sel, :, 1] = -tris[sel][:, :, q] * scale
    return uv


class Asset:
    """Build a model from parts.

        a = Asset("lantern", budget="prop")
        a.add(cylinder(0.08, 0.3), "iron")
        a.add(cylinder(0.06, 0.2), "glow")          # glow/fire/magic/toxic colours are emissive
        a.save()                                    # psx_out/lantern.glb + lantern_preview.png

    Textures: every colour gets a procedural 64 px PS1 texture picked from its name (wood, stone,
    metal...). Override per part with tex="stone" or tex=False. Asset(textured=False) for flat colour.
    part="lid", pivot=(x, y, z) puts geometry in its own node rotating around the pivot.
    """

    def __init__(self, name, budget="prop", out="psx_out", textured=True, tex_size=64, density=128, ao=True):
        self.name = name
        self.budget = BUDGETS[budget] if isinstance(budget, str) else int(budget)
        self.budget_name = budget if isinstance(budget, str) else "custom"
        self.out = out
        self.textured, self.tex_size, self.density, self.ao = textured, tex_size, density, ao
        self.items = []    # dicts: mesh, key, rgb, glow, part, kind
        self.pivots = {}

    def add(self, mesh, color="stone", part=None, pivot=None, glow=None, tex=None):
        key = color if isinstance(color, str) else "#%02x%02x%02x" % tuple(int(c * 255) for c in color)
        g = (color in GLOWING) if glow is None else glow
        part = part or "body"
        if pivot is not None:
            self.pivots[part] = tuple(float(x) for x in pivot)
        kind = None if (tex is False or g) else (tex or textures.kind_for(key))
        self.items.append(dict(mesh=mesh, key=key, rgb=rgb(color), glow=g, part=part, kind=kind))
        return mesh

    def place(self, other, x=0.0, y=0.0, z=0.0, rotate=0.0, scale=1.0):
        """Copy another Asset's parts into this one (build a diorama from finished props).
        The other asset is grounded and centred first, so (x, y, z) is where its bottom-centre lands.
        Its parts merge into this asset's "body" node: pivots of doors and lids are not kept."""
        off, _, _ = other._offset(True, True)
        for it in other.items:
            m = it["mesh"].move(*off).scale(scale).rotate(y=rotate).move(x, y, z)
            self.items.append(dict(it, mesh=m, part="body"))
        return self

    @property
    def tris(self):
        return sum(it["mesh"].tris for it in self.items)

    # ------------------------------------------------------------------ checks
    def check(self):
        """Return a list of warnings: budget, inside-out, floating and hovering parts."""
        warns = []
        if self.tris > self.budget:
            warns.append(f"over budget: {self.tris} tris > {self.budget} ({self.budget_name}); "
                         "cut sides on round parts or merge small details")
        for k, it in enumerate(self.items):
            if it["mesh"].tris and it["mesh"].volume() < -1e-9:
                warns.append(f"part #{k} ({it['key']}) is inside-out: call .flip() on it")
        idx = [k for k, it in enumerate(self.items) if it["mesh"].tris]
        if len(idx) > 1:
            meshes = [self.items[k]["mesh"] for k in idx]
            allv = np.vstack([m.v for m in meshes])
            tol = max(float((allv.max(0) - allv.min(0)).max()) * 0.005, 0.002)
            for j in contact.unsupported(meshes, tol):
                k = idx[j]
                warns.append(f"part #{k} ({self.items[k]['key']}) is floating: it touches nothing that "
                             "reaches the ground. Sink it into its support or move it down")
            floor = allv[:, 1].min()
            for j in contact.hovering(meshes, tol, floor, float(allv[:, 1].max() - floor)):
                k = idx[j]
                gap = 100 * (meshes[j].bounds()[0][1] - floor)
                warns.append(f"part #{k} ({self.items[k]['key']}) hovers {gap:.1f} cm above the ground with most "
                             "of its bottom resting on nothing (the lowest part sets the ground). Lower it")
        return warns

    # ------------------------------------------------------------------ build
    def _offset(self, ground, center):
        allv = np.vstack([it["mesh"].v for it in self.items if it["mesh"].tris])
        lo, hi = allv.min(0), allv.max(0)
        off = np.zeros(3)
        if center:
            off[0], off[2] = -(lo[0] + hi[0]) / 2, -(lo[2] + hi[2]) / 2
        if ground:
            off[1] = -lo[1]
        return off, lo + off, hi + off

    def _build(self, off, lo, hi):
        """Per-item world triangles, UVs and shade; texture images; RenderData."""
        height = max(hi[1] - lo[1], 1e-6)
        texs, tex_ids = {}, {}
        built = []
        for it in self.items:
            m = it["mesh"]
            if not m.tris:
                continue
            t = m.v[m.f] + off
            uv = shade = None
            tkey = (it["key"], it["kind"])
            if self.textured and it["kind"]:
                if tkey not in texs:
                    texs[tkey] = textures.make(it["key"], it["rgb"], it["kind"], self.tex_size)
                    tex_ids[tkey] = len(tex_ids)
                uv = box_uv(t, int(np.argmax(m.size())), self.density / self.tex_size)
            if self.ao and not it["glow"]:
                shade = 0.58 + 0.42 * np.clip((t[..., 1] - lo[1]) / max(0.12, 0.25 * height), 0, 1)
            built.append((it, t, uv, shade, tex_ids.get(tkey, -1) if uv is not None else -1))
        m = sum(len(b[1]) for b in built)
        d = render.RenderData(
            np.concatenate([b[1] for b in built]),
            np.concatenate([np.tile(b[0]["rgb"], (len(b[1]), 1)) for b in built]),
            np.concatenate([np.full(len(b[1]), b[0]["glow"]) for b in built]),
            uv=np.concatenate([b[2] if b[2] is not None else np.zeros((len(b[1]), 3, 2)) for b in built]),
            tex=np.concatenate([np.full(len(b[1]), b[4]) for b in built]),
            textures=[texs[k] for k in sorted(tex_ids, key=tex_ids.get)],
            shade=np.concatenate([b[3] if b[3] is not None else np.ones((len(b[1]), 3)) for b in built]))
        assert len(d.tris) == m
        return built, texs, d

    def render_data(self, ground=True, center=True):
        off, lo, hi = self._offset(ground, center)
        _, _, d = self._build(off, lo, hi)
        ctr = (lo + hi) / 2
        radius = max(np.linalg.norm(d.tris.reshape(-1, 3) - ctr, axis=1).max(), 1e-3)
        return d, ctr, radius

    # ------------------------------------------------------------------ output
    def save(self, preview=True, gif=False, ground=True, center=True, quiet=False, gif_zoom=1.0, gif_pitch=16,
             gif_yaw=30):
        """Write <out>/<name>.glb and <name>_preview.png (and <name>.gif, PS1 look). Returns the .glb path.

        ground: lowest point on y = 0.  center: bounding box centred on X and Z.
        """
        if not self.items:
            raise ValueError("nothing added")
        os.makedirs(self.out, exist_ok=True)
        off, lo, hi = self._offset(ground, center)
        built, texs, d = self._build(off, lo, hi)

        parts = {}
        for it, t, uv, shade, _ in built:
            name = it["part"]
            p = parts.setdefault(name, {"name": name, "groups": {},
                                        "pivot": np.asarray(self.pivots[name]) + off if name in self.pivots
                                        else np.zeros(3)})
            g = p["groups"].setdefault((it["key"], it["rgb"], it["glow"], it["kind"]), {"pos": [], "uv": [], "shade": []})
            g["pos"].append(t)
            g["uv"].append(uv if uv is not None else np.zeros((len(t), 3, 2)))
            g["shade"].append(shade if shade is not None else np.ones((len(t), 3)))
        for p in parts.values():
            for k, g in p["groups"].items():
                p["groups"][k] = {"pos": np.concatenate(g["pos"]), "uv": np.concatenate(g["uv"]),
                                  "shade": np.concatenate(g["shade"]) if self.ao else None}
        if self.name in parts:
            raise ValueError(f"part name {self.name!r} equals the asset name: pick another part name")
        glb = os.path.join(self.out, f"{self.name}.glb")
        write_glb(glb, self.name, list(parts.values()), texs if self.textured else None)

        size = hi - lo
        warns = self.check()
        status = "OK" if self.tris <= self.budget else "OVER"
        line = (f"{self.name}: {self.tris}/{self.budget} tris ({self.budget_name}) {status} | "
                f"{size[0]:.2f} x {size[1]:.2f} x {size[2]:.2f} m (W x H x D) | "
                f"{len({(it['key'], it['glow']) for it in self.items})} colours | {len(parts)} part(s)")
        ctr = (lo + hi) / 2
        radius = max(np.linalg.norm(d.tris.reshape(-1, 3) - ctr, axis=1).max(), 1e-3)
        written = [glb]
        if preview:
            png = os.path.join(self.out, f"{self.name}_preview.png")
            render.sheet(d, ctr, radius, line, png)
            written.append(png)
        if gif:
            g = os.path.join(self.out, f"{self.name}.gif")
            render.turntable(d, ctr, radius, g, pitch=gif_pitch, zoom=gif_zoom, start=gif_yaw)
            written.append(g)
        if not quiet:
            print(line)
            for w in warns:
                print("  WARNING:", w)
            for w in written:
                print("  wrote", w)
        return glb


class Pack:
    """Several assets with one shared look (same texture size, texel density, palette textures).

        pack = Pack("graveyard")
        stone = pack.asset("tombstone", budget="prop"); ...; stone.save()
        pack.sheet()                                 # psx_out/graveyard_sheet.png: all assets side by side
    """

    def __init__(self, name, out="psx_out", **settings):
        self.name, self.out, self.settings, self.assets = name, out, settings, []

    def asset(self, name, budget="prop"):
        a = Asset(name, budget, out=self.out, **self.settings)
        self.assets.append(a)
        return a

    def sheet(self, cell=256, cols=4, quiet=False):
        """Contact sheet: every asset in the same 3/4 view and light, to check the set looks like one family.
        Each asset is framed on its own; its height is printed under the name."""
        from PIL import Image, ImageDraw
        done = [a for a in self.assets if a.items]
        if not done:
            raise ValueError("no assets with parts")
        rows = (len(done) + cols - 1) // cols
        out = Image.new("RGB", (cell * min(cols, len(done)), cell * rows), tuple(int(x) for x in render.BG))
        dr = ImageDraw.Draw(out)
        f = render._font(13)
        for k, a in enumerate(done):
            d, ctr, radius = a.render_data()
            im = Image.fromarray(render.render(d, 35, 20, cell, ctr, radius, fill=0.86, edges=False))
            x, y = (k % cols) * cell, (k // cols) * cell
            out.paste(im, (x, y))
            h = d.tris[..., 1].max() - d.tris[..., 1].min()
            dr.text((x + 6, y + 5), f"{a.name}", fill=(220, 216, 228), font=f)
            dr.text((x + 6, y + 21), f"{a.tris} tris, {h:.2f} m tall", fill=(150, 146, 160), font=f)
        path = os.path.join(self.out, f"{self.name}_sheet.png")
        os.makedirs(self.out, exist_ok=True)
        out.save(path)
        if not quiet:
            print("  wrote", path)
        return path

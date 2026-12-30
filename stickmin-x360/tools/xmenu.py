#!/usr/bin/env python3
"""Converts the menu scene (level1) of a Supreme Duelist Stickman APK into menu.xpk (XPM1, big-endian).

Script fields are only described by the IL2CPP metadata plus libil2cpp.so, so the arm64 split is needed besides the
base APK. RectTransforms are solved here for a 1280x720 screen; the console draws plain transforms.
"""
import argparse, logging, math, pickle, struct, sys, zipfile
from pathlib import Path

import numpy as np
import UnityPy
from UnityPy.helpers.TypeTreeGenerator import TypeTreeGenerator
from UnityPy.helpers.TypeTreeNode import TypeTreeNode

log = logging.getLogger("xmenu")
SCENE = "level1"
W, H = 1280, 720
OPAQUE = ("Texture2D", "AudioClip", "Shader", "Mesh", "Font")


# ---------- scene access

class Assets:
    """Every serialized object of data.unity3d as plain dictionaries, scripts included."""

    def __init__(self, apk, so, cache=None):
        with zipfile.ZipFile(apk) as z:
            data = z.read("assets/bin/Data/data.unity3d")
            meta = z.read("assets/bin/Data/Managed/Metadata/global-metadata.dat")
        self.env = UnityPy.load(data)
        self.files = {}
        for f in self.env.files.values():
            self.files.update(getattr(f, "files", {}))
        self.gen = TypeTreeGenerator("2022.3.62f3")
        self.gen.load_il2cpp(so, meta)
        self.ext = {n: [e.name.split("/")[-1] for e in f.externals] for n, f in self.files.items() if hasattr(f, "externals")}
        self.scripts, self.trees, self.db = {}, {}, {}
        for n, f in self.files.items():
            if not hasattr(f, "objects"):
                continue
            for o in f.objects.values():
                if o.type.name == "MonoScript":
                    s = o.read()
                    self.scripts[n, o.path_id] = (s.m_AssemblyName.replace(".dll", ""),
                                                  (s.m_Namespace + "." if s.m_Namespace else "") + s.m_ClassName)

    def tree(self, key):
        if key not in self.trees:
            nodes = list(self.gen.get_nodes(*key))
            for i in range(len(nodes) - 3):
                a, b = nodes[i], nodes[i + 3]
                # the generator labels string arrays "string", which would be read as one string
                if a.m_Type == "string" and nodes[i + 1].m_Type == "Array" and b.m_Type == "string" and b.m_Level == a.m_Level + 2:
                    a.m_Type = "vector"
            self.trees[key] = TypeTreeNode.from_list([dict(m_Type=x.m_Type, m_Name=x.m_Name, m_Level=x.m_Level,
                                                           m_MetaFlag=x.m_MetaFlag, m_ByteSize=0, m_Version=0) for x in nodes])
        return self.trees[key]

    def get(self, file, pid):
        """(type name, dict) or None."""
        k = (file, pid)
        if k not in self.db:
            self.db[k] = self.decode(file, pid)
        return self.db[k]

    def decode(self, file, pid):
        o = self.files[file].objects.get(pid) if file in self.files and hasattr(self.files[file], "objects") else None
        if o is None:
            return None
        t = o.type.name
        if t in OPAQUE:
            return t, None
        if t != "MonoBehaviour":
            return t, o.parse_as_dict()
        r = o.reader
        r.Position = o.byte_start + 16
        fid, sid = r.read_int(), r.read_long()
        key = self.scripts.get((file if fid == 0 else self.ext[file][fid - 1], sid))
        if key is None:
            return None
        try:
            return key[1], o.parse_as_dict(node=self.tree(key))
        except Exception as e:
            log.debug("%s %d %s: %s", file, pid, key, e)
            return None

    def ref(self, file, p):
        if not p or not p["m_PathID"]:
            return None
        return (file if p["m_FileID"] == 0 else self.ext[file][p["m_FileID"] - 1]), p["m_PathID"]


def short(t):
    return t.rsplit(".", 1)[-1]


class Scene:
    def __init__(self, assets, file):
        self.a, self.f = assets, file
        self.go, self.tr = {}, {}
        for pid, o in assets.files[file].objects.items():
            if o.type.name == "GameObject":
                self.go[pid] = assets.get(file, pid)[1]
            elif o.type.name in ("Transform", "RectTransform"):
                self.tr[pid] = assets.get(file, pid)[1]
        self.comps, self.tr_of = {}, {}
        for g, d in self.go.items():
            self.comps[g] = []
            for c in d["m_Component"]:
                p = c["component"]["m_PathID"]
                v = assets.get(file, p)
                if v:
                    self.comps[g].append((p, short(v[0]), v[1]))
        for t, d in self.tr.items():
            self.tr_of[d["m_GameObject"]["m_PathID"]] = t

    def comp(self, g, name):
        for _, t, d in self.comps[g]:
            if t == name:
                return d
        return None

    def kids(self, t):
        return [c["m_PathID"] for c in self.tr[t]["m_Children"]]


# ---------- layout: every rect becomes (pivot position in the parent's pivot space, rect around its own pivot)

def matrix(q):
    x, y, z, w = q["x"], q["y"], q["z"], q["w"]
    return 1 - 2*(y*y + z*z), 2*(x*y - z*w), 2*(x*y + z*w), 1 - 2*(x*x + z*z)


class Solver:
    def __init__(self, scene):
        self.s = scene
        self.rect, self.pos, self.scale = {}, {}, {}

    def canvas_scale(self, sc):
        if not sc or sc["m_UiScaleMode"] == 0:
            return sc["m_ScaleFactor"] if sc else 1.0
        rx, ry = sc["m_ReferenceResolution"]["x"], sc["m_ReferenceResolution"]["y"]
        lw, lh = math.log2(W/rx), math.log2(H/ry)
        return {0: 2**(lw + (lh - lw)*sc["m_MatchWidthOrHeight"]), 1: min(W/rx, H/ry), 2: max(W/rx, H/ry)}[sc["m_ScreenMatchMode"]]

    def solve(self, t, parent=None):
        s, d = self.s, self.s.tr[t]
        g = d["m_GameObject"]["m_PathID"]
        canvas = s.comp(g, "Canvas")
        self.scale[t] = (d["m_LocalScale"]["x"], d["m_LocalScale"]["y"])
        if canvas and (parent is None or screen_space(canvas) and not canvas["m_OverrideSorting"]):
            k = self.canvas_scale(s.comp(g, "CanvasScaler"))
            self.rect[t] = (-W/k/2, -H/k/2, W/k, H/k)
            self.pos[t], self.scale[t] = (0.0, 0.0), (k, k)
        elif "m_AnchorMin" in d:
            px, py, pw, ph = self.rect.get(parent, (0, 0, 0, 0))
            a0, a1, piv = d["m_AnchorMin"], d["m_AnchorMax"], d["m_Pivot"]
            ap, sd = [d["m_AnchoredPosition"][c] for c in "xy"], [d["m_SizeDelta"][c] for c in "xy"]
            a0, a1, piv = [a0[c] for c in "xy"], [a1[c] for c in "xy"], [piv[c] for c in "xy"]
            fit = s.comp(g, "AspectRatioFitter")
            if fit and fit["m_Enabled"] and fit["m_AspectMode"] in (3, 4):  # fit in / envelope parent
                a0, a1, ap = [0, 0], [1, 1], [0, 0]
                r = fit["m_AspectRatio"]
                wide = (ph*r < pw) != (fit["m_AspectMode"] == 3)
                w, h = (pw, pw/r) if wide else (ph*r, ph)
                sd = [w - pw, h - ph]
            w, h = pw*(a1[0] - a0[0]) + sd[0], ph*(a1[1] - a0[1]) + sd[1]
            self.pos[t] = (px + pw*(a0[0] + (a1[0] - a0[0])*piv[0]) + ap[0], py + ph*(a0[1] + (a1[1] - a0[1])*piv[1]) + ap[1])
            self.rect[t] = (-w*piv[0], -h*piv[1], w, h)
        else:
            self.pos[t] = (d["m_LocalPosition"]["x"], d["m_LocalPosition"]["y"])
        for c in s.kids(t):
            self.solve(c, t)
        self.group(t, g)

    def moved(self, t):
        for c in self.s.kids(t):
            self.solve_child(c, t)

    def solve_child(self, c, parent):
        keep = self.pos.get(c), self.rect.get(c)
        self.solve(c, parent)
        return keep

    def group(self, t, g):
        s = self.s
        grid, line = s.comp(g, "GridLayoutGroup"), s.comp(g, "HorizontalLayoutGroup")
        lay = grid or line
        if not lay or not lay["m_Enabled"] or t not in self.rect:
            return
        kids = []
        for c in s.kids(t):
            cg = s.tr[c]["m_GameObject"]["m_PathID"]
            le = s.comp(cg, "LayoutElement")
            if s.go[cg]["m_IsActive"] and c in self.rect and not (le and le["m_IgnoreLayout"]):
                kids.append(c)
        if not kids:
            return
        fit = s.comp(g, "ContentSizeFitter")
        pad = lay["m_Padding"]
        sp = lay["m_Spacing"]
        x0, y0, w, h = self.rect[t]
        fx, fy = [{0: 0.0, 1: 0.5, 2: 1.0}[k] for k in (lay["m_ChildAlignment"] % 3, lay["m_ChildAlignment"]//3)]
        if grid:
            cw, ch = grid["m_CellSize"]["x"], grid["m_CellSize"]["y"]
            inner = w - pad["m_Left"] - pad["m_Right"]
            fitn = max(1, int((inner + sp["x"] + 0.001)//(cw + sp["x"]))) if cw + sp["x"] > 0 else 1
            n = len(kids)
            if grid["m_Constraint"] == 1:
                cols, rows = grid["m_ConstraintCount"], -(-n//grid["m_ConstraintCount"])
            elif grid["m_Constraint"] == 2:
                rows = grid["m_ConstraintCount"]
                cols = -(-n//rows)
            else:
                cols = fitn
                rows = max(1, int((h - pad["m_Top"] - pad["m_Bottom"] + sp["y"] + 0.001)//(ch + sp["y"])))
            need_rows = -(-n//cols)
            if fit and fit["m_VerticalFit"]:
                nh = pad["m_Top"] + pad["m_Bottom"] + need_rows*(ch + sp["y"]) - sp["y"]
                self.resize(t, w, nh)
                x0, y0, w, h = self.rect[t]
            if grid["m_StartAxis"] == 0:
                per = cols
                acx, acy = min(max(cols, 1), n), min(max(rows, 1), -(-n//per))
            else:
                per = rows
                acy, acx = min(max(rows, 1), n), min(max(cols, 1), -(-n//per))
            rw, rh = acx*(cw + sp["x"]) - sp["x"], acy*(ch + sp["y"]) - sp["y"]
            ox = pad["m_Left"] + (w - pad["m_Left"] - pad["m_Right"] - rw)*fx
            oy = pad["m_Top"] + (h - pad["m_Top"] - pad["m_Bottom"] - rh)*fy
            for i, c in enumerate(kids):
                gx, gy = (i % per, i//per) if grid["m_StartAxis"] == 0 else (i//per, i % per)
                if grid["m_StartCorner"] % 2:
                    gx = acx - 1 - gx
                if grid["m_StartCorner"]//2:
                    gy = acy - 1 - gy
                self.put(c, t, x0 + ox + gx*(cw + sp["x"]), y0 + h - oy - gy*(ch + sp["y"]), cw, ch)
        else:
            tot = sum(self.rect[c][2] for c in kids) + sp*(len(kids) - 1)
            if fit and fit["m_HorizontalFit"]:
                self.resize(t, tot + pad["m_Left"] + pad["m_Right"], h)
            if fit and fit["m_VerticalFit"]:
                self.resize(t, self.rect[t][2], max(self.rect[c][3] for c in kids) + pad["m_Top"] + pad["m_Bottom"])
            x0, y0, w, h = self.rect[t]
            free = w - pad["m_Left"] - pad["m_Right"] - tot
            extra = free/len(kids) if line["m_ChildForceExpandWidth"] and free > 0 else 0
            x = x0 + pad["m_Left"] + (0 if extra else free*fx)
            for c in kids:
                cw, ch = self.rect[c][2:]
                y = y0 + h - pad["m_Top"] - (h - pad["m_Top"] - pad["m_Bottom"] - ch)*fy
                self.put(c, t, x + extra*fx, y, cw, ch)
                x += cw + extra + sp

    def resize(self, t, w, h):
        piv = self.s.tr[t]["m_Pivot"]
        self.rect[t] = (-w*piv["x"], -h*piv["y"], w, h)

    def put(self, c, t, left, top, w, h):
        piv = self.s.tr[c]["m_Pivot"]
        old = self.rect[c]
        self.rect[c] = (-w*piv["x"], -h*piv["y"], w, h)
        self.pos[c] = (left + w*piv["x"], top - h*(1 - piv["y"]))
        if abs(old[2] - w) > 1e-3 or abs(old[3] - h) > 1e-3:
            for k in self.s.kids(c):
                self.solve(k, c)


# ---------- output

def rgba(c):
    if "rgba" in c:  # Color32, little-endian r first
        v = c["rgba"]
        return struct.unpack(">I", struct.pack("<I", v & 0xFFFFFFFF))[0]
    v = [min(255, max(0, round(c[k]*255))) for k in "rgba"]
    return v[0] << 24 | v[1] << 16 | v[2] << 8 | v[3]


def f2w(*v):
    return struct.unpack(">%dI" % len(v), struct.pack(">%df" % len(v), *v))


class Out:
    def __init__(self, assets):
        self.a = assets
        self.blob = bytearray(b"\0"*4)
        self.names, self.images, self.fonts, self.sounds = {"": 0}, [], [], []
        self.image_ids, self.font_ids = {}, {}

    def put(self, b, align=4):
        while len(self.blob) % align:
            self.blob.append(0)
        at = len(self.blob)
        self.blob += b
        return at

    def text(self, s):
        if s not in self.names:
            self.names[s] = self.put(s.encode("utf-8") + b"\0", 1)
        return self.names[s]

    def image(self, ref):
        if ref is None:
            return -1
        if ref not in self.image_ids:
            self.image_ids[ref] = self.add_image(ref)
        return self.image_ids[ref]

    def add_image(self, ref):
        f = self.a.files.get(ref[0])
        if f is None or ref[1] not in f.objects:
            log.warning("sprite %s missing", ref)
            return -1
        sp = f.objects[ref[1]].read()
        if f.objects[ref[1]].type.name == "Texture2D":
            im = np.asarray(sp.image.convert("RGBA")).astype(np.float32)
            im[..., :3] *= im[..., 3:]/255
            self.images.append((im.shape[1], im.shape[0], self.pixels(ref, np.rint(im).astype(np.uint8))) + f2w(0, 0, 0, 0, 100, 0.5, 0.5))
            return len(self.images) - 1
        r, rd = sp.m_Rect, sp.m_RD
        w, h = max(1, round(r.width)), max(1, round(r.height))
        crop = np.asarray(sp.image.convert("RGBA"))
        im = np.zeros((h, w, 4), np.float32)
        ox, oy = max(0, math.floor(rd.textureRectOffset.x + 0.01)), max(0, math.floor(rd.textureRectOffset.y + 0.01))
        top = max(0, h - oy - crop.shape[0])  # offsets count from the bottom left
        cut = crop[:h - top, :w - ox]
        im[top:top + cut.shape[0], ox:ox + cut.shape[1]] = cut
        im[..., :3] *= im[..., 3:]/255
        b = sp.m_Border  # x left, y bottom, z right, w top
        self.images.append((w, h, self.pixels(ref, np.rint(im).astype(np.uint8))) + f2w(b.x, b.y, b.z, b.w, sp.m_PixelsToUnits, sp.m_Pivot.x, sp.m_Pivot.y))
        return len(self.images) - 1

    def pixels(self, ref, im):
        """Premultiplied RGBA to where the renderer finds it; the word that names the place."""
        v = im.astype(np.uint32)
        words = (v[..., 2] << 24 | v[..., 1] << 16 | v[..., 0] << 8 | v[..., 3]).astype(">u4").tobytes()
        return self.put(words, 32)

    def add_font(self, atlas, point, line, ascent, descent, grad, glyphs):
        rec = b"".join(struct.pack(">I7f", *g) for g in sorted(glyphs))
        self.fonts.append((atlas.shape[1], atlas.shape[0], self.put(atlas.tobytes(), 32)) +
                          f2w(point, line, ascent, descent, grad) + (len(glyphs), self.put(rec)))
        return len(self.fonts) - 1

    def tmp_font(self, ref):
        if ref not in self.font_ids:
            d = self.a.get(*ref)[1]
            fi = d["m_FaceInfo"]
            tex = self.a.ref(ref[0], d["m_AtlasTextures"][0])
            im = np.asarray(self.a.files[tex[0]].objects[tex[1]].read().image.convert("RGBA"))[..., 3]
            by = {g["m_Index"]: g for g in d["m_GlyphTable"]}
            glyphs = []
            for c in d["m_CharacterTable"]:
                g = by[c["m_GlyphIndex"]]
                m, r = g["m_Metrics"], g["m_GlyphRect"]
                glyphs.append((c["m_Unicode"], r["m_X"], im.shape[0] - r["m_Y"] - r["m_Height"], r["m_Width"], r["m_Height"],
                               m["m_HorizontalBearingX"], m["m_HorizontalBearingY"], m["m_HorizontalAdvance"]))
            self.font_ids[ref] = self.add_font(im, fi["m_PointSize"], fi["m_LineHeight"], fi["m_AscentLine"], fi["m_DescentLine"],
                                               d["m_AtlasPadding"] + 1, glyphs)
        return self.font_ids[ref]

    def ttf_font(self, ref, chars):
        """Dynamic fonts are rasterized on demand by Unity; here they become a distance field with the same metrics."""
        if ref not in self.font_ids:
            import io
            from PIL import Image, ImageDraw, ImageFont
            from scipy.ndimage import distance_transform_edt as edt
            o = self.a.files[ref[0]].objects[ref[1]].read()
            raw = bytes(o.m_FontData)
            size, up, pad = 64, 8, 5
            f = ImageFont.truetype(io.BytesIO(raw), size*up)
            cells = []
            for ch in chars:
                x0, y0, x1, y1 = f.getbbox(ch, anchor="ls")
                adv = f.getlength(ch)/up
                if x1 <= x0 or y1 <= y0:
                    cells.append((ch, None, 0, 0, adv))
                    continue
                gx, gy = math.floor(x0/up) - pad, math.floor(y0/up) - pad
                gw, gh = math.ceil(x1/up) + pad - gx, math.ceil(y1/up) + pad - gy
                im = Image.new("L", (gw*up, gh*up))
                ImageDraw.Draw(im).text((-gx*up, -gy*up), ch, 255, font=f, anchor="ls")
                m = np.asarray(im) > 127
                sd = (edt(m) - edt(~m))/up  # texels of the final atlas, positive inside
                sd = sd.reshape(gh, up, gw, up).mean(axis=(1, 3))
                cells.append((ch, np.clip((0.5 + sd/(pad + 1))*255, 0, 255).astype(np.uint8), gx, -gy, adv))
            side = 1024
            atlas, x, y, row, glyphs = np.zeros((side, side), np.uint8), 0, 0, 0, []
            for ch, c, bx, by, adv in sorted(cells, key=lambda c: -(c[1].shape[0] if c[1] is not None else 0)):
                if c is None:
                    glyphs.append((ord(ch), 0, 0, 0, 0, 0, 0, adv))
                    continue
                h, w = c.shape
                if x + w > side:
                    x, y, row = 0, y + row, 0
                if y + h > side:
                    raise SystemExit("font atlas overflow")
                atlas[y:y + h, x:x + w] = c
                # quads are grown by the padding at draw time, like TMP does, so report the bare glyph box
                glyphs.append((ord(ch), x + pad, y + pad, w - 2*pad, h - 2*pad, bx + pad, by - pad, adv))
                x, row = x + w, max(row, h)
            k = size/o.m_FontSize
            atlas = atlas[:-(-(y + row)//32)*32]
            self.font_ids[ref] = self.add_font(atlas, size, o.m_LineSpacing*k, o.m_Ascent*k, (o.m_Ascent - o.m_LineSpacing)*k,
                                               pad + 1, glyphs)
        return self.font_ids[ref]


def screen_space(canvas):
    """Overlay canvases, and camera ones without a camera, which Unity draws as overlays."""
    return canvas["m_RenderMode"] == 0 or canvas["m_RenderMode"] == 1 and not canvas["m_Camera"]["m_PathID"]


IMAGE, TMP, TEXT, SPRITE, MESH = range(1, 6)
NODE_ACTIVE, NODE_CLIP, NODE_OVERLAY, NODE_UI = 1, 2, 4, 8
CAMERA_Z, WORLD_SCALE = -10.0, 72.0  # pixels per unit
DRAW_WORDS = 28


def export(assets, args):
    s = Scene(assets, SCENE)
    solver = Solver(s)
    roots = [t for t, d in s.tr.items() if not d["m_Father"]["m_PathID"]]
    for t in roots:
        solver.solve(t)
    out = Out(assets)
    default_mat = {}
    mats, mat_ids = [], {}

    def material(font, ref):
        ref = ref or assets.ref(font[0], assets.get(*font)[1]["material"])
        if ref not in mat_ids:
            d = assets.get(*ref)[1]
            fl, co = dict(d["m_SavedProperties"]["m_Floats"]), dict(d["m_SavedProperties"]["m_Colors"])
            keys = d.get("m_ValidKeywords") or d.get("m_ShaderKeywords") or []
            g = lambda n: fl.get(n, 0.0)
            mat_ids[ref] = len(mats)
            mats.append((rgba(co["_FaceColor"]), rgba(co["_OutlineColor"]), rgba(co["_UnderlayColor"]),
                         int("UNDERLAY_ON" in keys)) +
                        f2w(g("_OutlineWidth"), g("_OutlineSoftness"), g("_FaceDilate"), g("_UnderlayOffsetX"), g("_UnderlayOffsetY"),
                            g("_UnderlayDilate"), g("_UnderlaySoftness"), g("_ScaleRatioA"), g("_ScaleRatioC"),
                            g("_WeightNormal"), g("_WeightBold"), g("_Sharpness")))
        return mat_ids[ref]

    legacy = set(map(chr, range(32, 127)))
    draws, nodes, buttons, index = [], [], [], {}

    def draw(kind, res, color, flags, order, words, text=0, eff=None):
        w = [kind, res & 0xFFFFFFFF, color, flags, order & 0xFFFFFFFF, text] + list(words)
        e = eff or (0, 0, 0.0, 0.0)
        w += [0]*(DRAW_WORDS - 4 - len(w)) + [e[0], e[1], *f2w(e[2], e[3])]
        draws.append(w)
        return len(draws) - 1

    def visual(g):
        """At most one renderer per object, as Unity enforces through CanvasRenderer."""
        eff, res = None, -1
        order = 0
        for _, t, d in s.comps[g]:
            if t in ("Outline", "Shadow") and d["m_Enabled"]:
                eff = (1 if t == "Shadow" else 2, rgba(d["m_EffectColor"]), d["m_EffectDistance"]["x"], d["m_EffectDistance"]["y"])
            if t == "MeshRenderer":
                order = d["m_SortingOrder"]
        for pid, t, d in s.comps[g]:
            on = 1 if d and d.get("m_Enabled", 1) else 0
            if t == "Image":
                fl = on | (2 if d["m_PreserveAspect"] else 0) | (4 if d["m_FillCenter"] else 0) | (8 if d["m_FillClockwise"] else 0)
                res = draw(IMAGE, out.image(assets.ref(SCENE, d["m_Sprite"])), rgba(d["m_Color"]), fl, 0,
                           [d["m_Type"], d["m_FillMethod"], d["m_FillOrigin"], *f2w(d["m_FillAmount"], d["m_PixelsPerUnitMultiplier"])], eff=eff)
            elif t in ("TextMeshProUGUI", "TextMeshPro"):
                font = assets.ref(SCENE, d["m_fontAsset"]) or args.default_font
                m = d["m_margin"]
                fl = on | (2 if d["m_enableAutoSizing"] else 0) | (4 if d["m_enableWordWrapping"] else 0)
                k = 1.0 if d["m_isOrthographic"] else 0.1
                res = draw(TMP, out.tmp_font(font), rgba(d["m_fontColor"]), fl, order,
                           [material(font, assets.ref(SCENE, d["m_sharedMaterial"])), d["m_fontStyle"], d["m_HorizontalAlignment"],
                            d["m_VerticalAlignment"], *f2w(d["m_fontSize"], d["m_fontSizeMin"], d["m_fontSizeMax"], d["m_characterSpacing"],
                                                           d["m_wordSpacing"], d["m_lineSpacing"], m["x"], m["y"], m["z"], m["w"], k)],
                           out.text(d["m_text"]), eff)
            elif t == "Text":
                q = d["m_FontData"]
                legacy.update(d["m_Text"])
                fl = on | (2 if q["m_BestFit"] else 0) | (4 if q["m_HorizontalOverflow"] == 0 else 0) | (8 if q["m_VerticalOverflow"] else 0)
                res = draw(TEXT, 0, rgba(d["m_Color"]), fl, 0,
                           [q["m_FontStyle"], q["m_Alignment"], *f2w(q["m_FontSize"], q["m_MinSize"], q["m_MaxSize"], q["m_LineSpacing"])],
                           out.text(d["m_Text"]), eff)
            elif t == "SpriteRenderer":
                fl = on | (2 if d["m_FlipX"] else 0) | (4 if d["m_FlipY"] else 0)
                res = draw(SPRITE, out.image(assets.ref(SCENE, d["m_Sprite"])), rgba(d["m_Color"]), fl, d["m_SortingOrder"],
                           [d["m_DrawMode"], *f2w(d["m_Size"]["x"], d["m_Size"]["y"])] + [0]*13 + [d.get("m_SortingLayer", 0)])
            elif t == "TextMesh":
                legacy.update(d["m_Text"])
                res = draw(MESH, 0, rgba(d["m_Color"]), on, order,
                           [d["m_FontStyle"], d["m_Anchor"], d["m_Alignment"], *f2w(d["m_FontSize"], d["m_CharacterSize"], d["m_LineSpacing"])],
                           out.text(d["m_Text"]))
        return res

    def node(t, parent, depth=0):
        d = s.tr[t]
        g = d["m_GameObject"]["m_PathID"]
        me = index[g] = len(nodes)
        o = s.go[g]
        x, y = solver.pos[t]
        sx, sy = solver.scale[t]
        canvas, flags = s.comp(g, "Canvas"), NODE_ACTIVE if o["m_IsActive"] else 0
        order = 0
        if canvas:
            # nested canvases with overridden sorting stay in their parent's space
            flags |= NODE_UI
            if screen_space(canvas) and (parent < 0 or not canvas["m_OverrideSorting"]):
                flags |= NODE_OVERLAY
            order = canvas["m_SortingOrder"]
        for k in ("Mask", "RectMask2D"):
            c = s.comp(g, k)
            if c and c["m_Enabled"]:
                flags |= NODE_CLIP
        vis = visual(g)
        if vis >= 0 and (s.comp(g, "Mask") or {}).get("m_Enabled") and not s.comp(g, "Mask")["m_ShowMaskGraphic"]:
            draws[vis][3] &= ~1
        r = matrix(d["m_LocalRotation"])
        rect = solver.rect.get(t, (0, 0, 0, 0))
        deep = d["m_LocalPosition"]["z"], d["m_LocalScale"]["z"]
        if canvas and parent < 0 and canvas["m_RenderMode"] == 1:  # placed by the engine in front of the camera
            deep = CAMERA_Z + canvas["m_PlaneDistance"], solver.scale[t][0]/WORLD_SCALE
        nodes.append([out.text(o["m_Name"]), parent & 0xFFFFFFFF, flags, vis & 0xFFFFFFFF, order & 0xFFFFFFFF, g,
                      *f2w(x, y, *r, sx, sy, *rect, *deep)])
        b = s.comp(g, "Button")
        if b:
            buttons.append((me, b))
        for c in s.kids(t):
            node(c, me, depth + 1)

    order = sorted(roots, key=lambda t: s.tr[t].get("m_RootOrder", 0))
    for t in order:
        node(t, -1)
    # atlas needs every character first; text drawables carry font 0 until here
    font = out.ttf_font(args.legacy_font, sorted(c for c in legacy if ord(c) >= 32))
    for w in draws:
        if w[0] in (TEXT, MESH):
            w[1] = font
    log.info("%d nodes, %d drawables, %d images, %d buttons", len(nodes), len(draws), len(out.images), len(buttons))
    return s, out, nodes, draws, mats, buttons, index


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("apk", type=Path, help="base APK")
    ap.add_argument("split", type=Path, help="config.arm64_v8a.apk, or libil2cpp.so itself")
    ap.add_argument("-o", "--out", type=Path, default=Path("menu.xpk"))
    ap.add_argument("-v", "--verbose", action="store_true")
    args = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if args.verbose else logging.INFO, format="%(levelname)s %(message)s")
    logging.getLogger("PIL").setLevel(logging.INFO)
    args.default_font, args.legacy_font = ("sharedassets0.assets", 20), ("sharedassets1.assets", 575)
    if zipfile.is_zipfile(args.split):
        with zipfile.ZipFile(args.split) as z:
            so = z.read("lib/arm64-v8a/libil2cpp.so")
    else:
        so = args.split.read_bytes()
    assets = Assets(args.apk, so)
    s, out, nodes, draws, mats, buttons, index = export(assets, args)

    tables = [out.images, out.fonts, mats, nodes, draws]
    head = 12 + 8*len(tables) + 4
    recs = [b"".join(struct.pack(">%dI" % len(r), *r) for r in t) for t in tables]
    at, dirs = head, b""
    for t, r in zip(tables, recs):
        dirs += struct.pack(">2I", len(t), at)
        at += len(r)
    at = (at + 31) & ~31
    body = b"".join(recs)
    size = at + len(out.blob)
    with open(args.out, "wb") as f:
        f.write(struct.pack(">4s2I", b"XPM1", 1, size) + dirs + struct.pack(">I", at))
        f.write(body.ljust(at - head, b"\0") + out.blob)
    log.info("%s: %d bytes", args.out, size)
    return 0


if __name__ == "__main__":
    sys.exit(main())

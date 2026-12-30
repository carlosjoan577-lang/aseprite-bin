#!/usr/bin/env python3
"""Converts a Supreme Duelist Stickman APK into the big-endian XPK1 pack read by the Xbox 360 port.

Everything written comes from the APK: arenas and weapons from the Addressables bundles
(they ship type trees), the ragdoll from scene level2 (built-in Unity components only).
Pixels are stored as u32 B<<24|G<<16|R<<8|A, which is the Xenos framebuffer word order.
"""
import argparse, configparser, io, logging, math, shutil, struct, subprocess, sys, zipfile
from pathlib import Path

import numpy as np
import UnityPy
from PIL import Image

log = logging.getLogger("xpack")
VERSION = 1
CAMERA_Y = 4.61  # Main Camera of fight1.unity; its own ortho size (11.69) only frames close fights
MUSIC = "2playerFight_Game"
WEAPON_PPU, WEAPON_DIM = 32.0, 384
RATE = 48000  # fixed rate of the Xenon DAC
KILL, DYNAMIC, TRIGGER = 1, 2, 4
MAX_VERTS = 8
SCENE_FIGHT = "level2"  # BuildSettings index 2 = Assets/scene/fight1.unity
RAGDOLL = ["Tete", "Corps", "Corps 2", "cuisse 1", "cuisse 2", "pied 1", "pied 2",
           "bras 1", "bras 2", "main 1", "main 2"]


# ---------- 2D affine helpers: (a, b, c, d, tx, ty), x' = a x + c y + tx ; y' = b x + d y + ty

def mat_mul(m, n):
    a, b, c, d, x, y = m
    e, f, g, h, u, v = n
    return (a*e + c*f, b*e + d*f, a*g + c*h, b*g + d*h, a*u + c*v + x, b*u + d*v + y)


def mat_apply(m, x, y):
    return m[0]*x + m[2]*y + m[4], m[1]*x + m[3]*y + m[5]


def mat_inv(m):
    a, b, c, d, x, y = m
    det = a*d - b*c
    if abs(det) < 1e-12:
        return None
    ia, ib, ic, id_ = d/det, -b/det, -c/det, a/det
    return (ia, ib, ic, id_, -(ia*x + ic*y), -(ib*x + id_*y))


def mat_local(tr):
    p, q, s = tr.m_LocalPosition, tr.m_LocalRotation, tr.m_LocalScale
    # upper-left 2x2 of the quaternion matrix, so X/Y flips survive the projection
    r00, r01 = 1 - 2*(q.y*q.y + q.z*q.z), 2*(q.x*q.y - q.z*q.w)
    r10, r11 = 2*(q.x*q.y + q.z*q.w), 1 - 2*(q.x*q.x + q.z*q.z)
    return (r00*s.x, r10*s.x, r01*s.y, r11*s.y, p.x, p.y)


# ---------- hierarchy walk

def components(go):
    for c in go.m_Component:
        ptr = getattr(c, "component", None) or c[1]
        yield ptr.type.name, ptr


def script_name(ptr):
    try:
        return ptr.read().m_Script.read().m_ClassName
    except Exception:  # stripped type tree or missing script: not something we consume
        return ""


class Node:
    __slots__ = ("name", "m", "z", "comps", "scripts")


def walk(go, parent=(1, 0, 0, 1, 0, 0), z=0.0, out=None):
    out = [] if out is None else out
    if out and not go.m_IsActive:  # some prefab roots are saved inactive and enabled on spawn
        return out
    comps = {}
    scripts = set()
    tr = None
    for t, ptr in components(go):
        if t in ("Transform", "RectTransform"):
            tr = ptr.read()
        elif t == "MonoBehaviour":
            scripts.add(script_name(ptr))
        else:
            comps.setdefault(t, []).append(ptr)
    n = Node()
    n.name, n.m, n.z = go.m_Name, mat_mul(parent, mat_local(tr)), z + tr.m_LocalPosition.z
    n.comps, n.scripts = comps, scripts
    out.append(n)
    for ch in tr.m_Children:
        walk(ch.read().m_GameObject.read(), n.m, n.z, out)
    return out


# ---------- colliders

def material_of(col):
    try:
        mat = col.m_Material
        if mat:
            d = mat.read()
            return float(getattr(d, "friction", 0.4)), float(getattr(d, "bounciness", 0.0))
    except Exception as e:
        log.debug("physics material unreadable: %s", e)
    return 0.4, 0.0  # Unity's built-in default PhysicsMaterial2D


def colliders(nodes, disabled=False):
    out, skipped = [], 0
    for n in nodes:
        flags = KILL if "endgame" in n.scripts else 0
        for rb in n.comps.get("Rigidbody2D", []):
            if rb.read().m_BodyType == 0:
                flags |= DYNAMIC
        for t in ("BoxCollider2D", "CircleCollider2D", "CapsuleCollider2D"):
            for ptr in n.comps.get(t, []):
                c = ptr.read()
                if not c.m_Enabled and not disabled:
                    continue
                ox, oy = c.m_Offset.x, c.m_Offset.y
                if t == "BoxCollider2D":
                    w, h = c.m_Size.x/2, c.m_Size.y/2
                    pts = [(-w, -h), (w, -h), (w, h), (-w, h)]
                else:
                    if t == "CircleCollider2D":
                        rx = ry = c.m_Radius
                    else:
                        rx, ry = c.m_Size.x/2, c.m_Size.y/2
                    pts = [(rx*math.cos(i*math.pi/4), ry*math.sin(i*math.pi/4)) for i in range(8)]
                pts = [mat_apply(n.m, x + ox, y + oy) for x, y in pts]
                area = sum(a[0]*b[1] - b[0]*a[1] for a, b in zip(pts, pts[1:] + pts[:1]))/2
                if abs(area) < 1e-3 or not all(math.isfinite(v) for p in pts for v in p):
                    skipped += 1
                    continue
                if area < 0:  # mirrored transforms flip winding; Box2D wants CCW
                    pts.reverse()
                f = flags | (TRIGGER if c.m_IsTrigger else 0)
                out.append((f, pts, *material_of(c)))
        skipped += len(n.comps.get("PolygonCollider2D", [])) + len(n.comps.get("EdgeCollider2D", []))
    return out, skipped


# ---------- sprite baking

_sprites = {}


def sprite_image(ptr, sp):
    key = (ptr.assetsfile.name, ptr.path_id)
    if key not in _sprites:
        _sprites[key] = sp.image.convert("RGBA")
    return _sprites[key]


def premul(img):
    a = np.asarray(img, np.float32)/255.0
    a = a.copy()
    a[..., :3] *= a[..., 3:4]
    return a


def nine_slice(img, border, w, h):
    """border = left, bottom, right, top in source pixels; w/h target size in source pixels."""
    l, b, r, t = (int(round(v)) for v in border)
    w, h = max(1, min(4096, round(w))), max(1, min(4096, round(h)))
    if l + r >= min(w, img.width) or t + b >= min(h, img.height):
        return img.resize((w, h), Image.BILINEAR)
    out = Image.new("RGBA", (w, h))
    sx, sy = (0, l, img.width - r, img.width), (0, t, img.height - b, img.height)
    dx, dy = (0, l, w - r, w), (0, t, h - b, h)
    for i in range(3):
        for j in range(3):
            if sx[i+1] > sx[i] and sy[j+1] > sy[j]:
                part = img.crop((sx[i], sy[j], sx[i+1], sy[j+1]))
                out.paste(part.resize((dx[i+1] - dx[i], dy[j+1] - dy[j]), Image.BILINEAR), (dx[i], dy[j]))
    return out


def tile(img, w, h):
    w, h = max(1, min(4096, round(w))), max(1, min(4096, round(h)))
    out = Image.new("RGBA", (w, h))
    for y in range(h - img.height, -img.height, -img.height):
        for x in range(0, w, img.width):
            out.paste(img, (x, y))
    return out


def draw_list(nodes, layer_rank):
    items = []
    for i, n in enumerate(nodes):
        for ptr in n.comps.get("SpriteRenderer", []):
            r = ptr.read()
            if r.m_Enabled and r.m_Sprite and r.m_Color.a > 0:
                items.append(((layer_rank.get(r.m_SortingLayerID, r.m_SortingLayer), r.m_SortingOrder, -n.z, i), n, r))
    items.sort(key=lambda t: t[0])
    return [(n, r) for _, n, r in items]


def bake(canvas, nodes, layer_rank, cx, cy, ppu):
    """Composites every sprite into canvas (H, W, 4 premultiplied float); returns count, failures."""
    H, W = canvas.shape[:2]
    done = failed = 0
    for n, r in draw_list(nodes, layer_rank):
        try:
            sp = r.m_Sprite.read()
            img = sprite_image(r.m_Sprite, sp)
        except Exception as e:
            log.debug("sprite on %s unreadable: %s", n.name, e)
            failed += 1
            continue
        u = sp.m_PixelsToUnits
        full_w, full_h = sp.m_Rect.width/u, sp.m_Rect.height/u
        px, py = sp.m_Pivot.x, sp.m_Pivot.y
        mode = r.m_DrawMode
        if mode:
            b = sp.m_Border
            size = (r.m_Size.x*u, r.m_Size.y*u)
            img = nine_slice(img, (b.x, b.y, b.z, b.w), *size) if mode == 1 else tile(img, *size)
            full_w, full_h = r.m_Size.x, r.m_Size.y
        m = n.m
        if r.m_FlipX:
            m = mat_mul(m, (-1, 0, 0, 1, 0, 0))
        if r.m_FlipY:
            m = mat_mul(m, (1, 0, 0, -1, 0, 0))
        x0, y0 = -px*full_w, -py*full_h
        # sprite pixel (0,0 top-left) -> world -> canvas pixel
        s2w = mat_mul(m, (full_w/img.width, 0, 0, -full_h/img.height, x0, y0 + full_h))
        s2c = mat_mul((ppu, 0, 0, -ppu, W/2 - cx*ppu, H/2 + cy*ppu), s2w)
        inv = mat_inv(s2c)
        if inv is None:
            continue
        cs = [mat_apply(s2c, x, y) for x in (0, img.width) for y in (0, img.height)]
        bx0, bx1 = max(0, math.floor(min(c[0] for c in cs))), min(W, math.ceil(max(c[0] for c in cs)))
        by0, by1 = max(0, math.floor(min(c[1] for c in cs))), min(H, math.ceil(max(c[1] for c in cs)))
        if bx1 <= bx0 or by1 <= by0:
            continue
        shrink = max(1, int(min(math.hypot(inv[0], inv[1]), math.hypot(inv[2], inv[3]))))
        if shrink > 1:
            red = img.reduce(shrink)
            inv = mat_mul((red.width/img.width, 0, 0, red.height/img.height, 0, 0), inv)
            img = red
        a, b, c, d, tx, ty = mat_mul(inv, (1, 0, 0, 1, bx0, by0))
        warped = img.transform((bx1 - bx0, by1 - by0), Image.AFFINE, (a, c, tx, b, d, ty), Image.BILINEAR)
        src = premul(warped)
        k = r.m_Color
        src *= np.array([k.r*k.a, k.g*k.a, k.b*k.a, k.a], np.float32)
        dst = canvas[by0:by1, bx0:bx1]
        dst *= 1 - src[..., 3:4]
        dst += src
        done += 1
    return done, failed


def to_words(rgba):
    v = np.clip(rgba*255 + 0.5, 0, 255).astype(np.uint8)
    return np.stack([v[..., 2], v[..., 1], v[..., 0], v[..., 3]], -1).tobytes()


# ---------- record extraction

def fixed_name(s, n):
    return s.encode("ascii", "replace")[:n-1].ljust(n, b"\0")


def warm(env):
    try:
        env.container
    except RuntimeError:  # first access can grow env.cabs mid-iteration; the second one is complete
        env.container
    return True


def scripts_of(env, wanted):
    for o in env.objects:
        if o.type.name == "MonoBehaviour" and script_name_obj(o) == wanted:
            yield o


def script_name_obj(o):
    try:
        return o.read().m_Script.read().m_ClassName
    except Exception:
        return ""


def ragdoll(env):
    level = next(o.assets_file for o in env.objects if o.assets_file.name == SCENE_FIGHT)
    root = None
    for o in level.objects.values():
        if o.type.name == "GameObject" and o.read().m_Name == "Player1":
            root = o.read()
    if root is None:
        raise SystemExit("Player1 not found in " + SCENE_FIGHT)
    tr = next(p.read() for t, p in components(root) if t == "Transform")
    parts = {}
    for ch in tr.m_Children:
        go = ch.read().m_GameObject.read()
        if go.m_Name in RAGDOLL:
            parts[go.m_Name] = ({t: p.read() for t, p in components(go) if t != "MonoBehaviour"}, ch.read())
    missing = [n for n in RAGDOLL if n not in parts]
    if missing:
        raise SystemExit(f"ragdoll parts missing: {missing}")
    recs, hip = [], parts["Corps 2"][1].m_LocalPosition
    for name in RAGDOLL:
        c, t = parts[name]
        s, p, rb = t.m_LocalScale, t.m_LocalPosition, c["Rigidbody2D"]
        if "CircleCollider2D" in c:
            hw, hh = c["CircleCollider2D"].m_Radius*s.x, 0.0
        else:
            hw, hh = c["BoxCollider2D"].m_Size.x*s.x/2, c["BoxCollider2D"].m_Size.y*s.y/2
        kind, parent, ax, ay, lim, lo, hi = 0, -1, 0.0, 0.0, 0, 0.0, 0.0
        j = c.get("HingeJoint2D")
        kind = 1 if j else 0
        if j is None and "FixedJoint2D" in c:
            j, kind = c["FixedJoint2D"], 2
        if j is not None:
            parent = RAGDOLL.index(j.m_ConnectedRigidBody.read().m_GameObject.read().m_Name)
            ax, ay = j.m_Anchor.x*s.x, j.m_Anchor.y*s.y
            if kind == 1:
                lim, lo, hi = int(j.m_UseLimits), j.m_AngleLimits.m_LowerAngle, j.m_AngleLimits.m_UpperAngle
        recs.append(struct.pack(">16s6fiIffIff", fixed_name(name, 16), p.x - hip.x, p.y - hip.y, hw, hh,
                                rb.m_Mass, rb.m_GravityScale, parent, kind, ax, ay, lim, lo, hi))
    return recs


def pack_colliders(cols):
    out = b""
    for f, pts, fr, bo in cols:
        flat = [v for p in pts for v in p] + [0.0]*(2*(MAX_VERTS - len(pts)))
        out += struct.pack(">II16fff", f, len(pts), *flat, fr, bo)
    return out


def weapon(go, rank):
    """Returns (CollisionWeapon, mass, colliders, image), all relative to the grip joint anchor."""
    nodes = walk(go)
    if not nodes:
        return None
    root = nodes[0]
    joints = [p.read() for t in ("HingeJoint2D", "FixedJoint2D") for p in root.comps.get(t, [])]
    ax, ay = (joints[0].m_Anchor.x, joints[0].m_Anchor.y) if joints else (0.0, 0.0)
    gx, gy = mat_apply(root.m, ax, ay)
    keep, drop_until = [], None
    for n, depth in zip(nodes, depths(go)):
        if drop_until is not None and depth > drop_until:
            continue
        drop_until = None
        js = [p.read() for t in ("HingeJoint2D", "FixedJoint2D") for p in n.comps.get(t, [])]
        # a child body jointed to nothing inside the prefab belongs to another limb (second glove, boot...)
        if depth and "Rigidbody2D" in n.comps and js and not any(j.m_ConnectedRigidBody for j in js):
            drop_until = depth
            continue
        n.m = (*n.m[:4], n.m[4] - gx, n.m[5] - gy)
        keep.append(n)
    hit = next((p.read() for t, p in components(go)
                if t == "MonoBehaviour" and script_name(p) == "CollisionWeapon"), None)
    cols = [c for c in colliders(keep)[0] if not c[0] & TRIGGER][:8]
    if not cols:  # ranged weapons enable their collider from script
        cols = [c for c in colliders(keep, True)[0] if not c[0] & TRIGGER][:8]
    if hit is None or not cols or "Rigidbody2D" not in root.comps:
        return None
    img = np.zeros((WEAPON_DIM, WEAPON_DIM, 4), np.float32)
    bake(img, keep, rank, 0, 0, WEAPON_PPU)
    return hit, root.comps["Rigidbody2D"][0].read().m_Mass, cols, img


def depths(go, d=0):
    """Depth of every node in the order walk() visits them."""
    if d and not go.m_IsActive:
        return []
    out = [d]
    tr = next(p.read() for t, p in components(go) if t in ("Transform", "RectTransform"))
    for ch in tr.m_Children:
        out += depths(ch.read().m_GameObject.read(), d + 1)
    return out


def decode_clip(clip, limit):
    """AudioClip -> 48 kHz stereo s16 big-endian. FSB5 container by python-fsb5, codec by ffmpeg."""
    import fsb5
    r = clip.m_Resource
    if r and r.m_Size:
        from UnityPy.helpers.ResourceReader import get_resource_data
        raw = bytes(get_resource_data(r.m_Source, clip.object_reader.assets_file, r.m_Offset, r.m_Size))
    else:
        raw = bytes(clip.m_AudioData)
    try:
        bank = fsb5.load(raw)
        data = bytes(bank.rebuild_sample(bank.samples[0]))
    except Exception as e:  # python-fsb5 knows a limited set of Vorbis setup headers; FMOD reads them all
        log.debug("audio %s: %s", clip.m_Name, e)
        try:
            data = next(iter(clip.samples.values()))
        except Exception as e:
            log.warning("audio %s: %s", clip.m_Name, e)
            return None
    p = subprocess.run(["ffmpeg", "-v", "error", "-i", "pipe:0", "-t", str(limit), "-f", "s16be", "-ac", "2",
                        "-ar", str(RATE), "pipe:1"], input=data, capture_output=True)
    if p.returncode or not p.stdout:
        log.warning("audio %s: ffmpeg: %s", clip.m_Name, p.stderr.decode(errors="replace").strip()[:200])
        return None
    return p.stdout


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("apk", type=Path, help="base APK of com.Neurononfire.SupremeDuelist")
    ap.add_argument("-o", "--out", type=Path, default=Path("stick.xpk"))
    ap.add_argument("-c", "--config", type=Path, help="INI file, section [xpack], keys named like the long options")
    ap.add_argument("--width", type=int, default=1280)
    ap.add_argument("--height", type=int, default=720)
    ap.add_argument("--half-height", type=float, default=14.0, help="world units from centre to top of the baked view")
    ap.add_argument("--no-audio", action="store_true")
    ap.add_argument("--only", default="", help="comma separated arena names")
    ap.add_argument("--preview", type=Path, help="also write each arena as PNG in this directory")
    ap.add_argument("-v", "--verbose", action="store_true")
    pre, _ = ap.parse_known_args()
    if pre.config:
        ini = configparser.ConfigParser()
        if not ini.read(pre.config):
            ap.error(f"cannot read {pre.config}")
        sect = {k.replace("-", "_"): v for k, v in ini["xpack"].items()}
        for a in ap._actions:
            if a.dest in sect and a.type:
                sect[a.dest] = a.type(sect[a.dest])
        ap.set_defaults(**sect)
    args = ap.parse_args()
    logging.basicConfig(level=logging.DEBUG if args.verbose else logging.INFO, format="%(levelname)s %(message)s")
    if not args.no_audio and not shutil.which("ffmpeg"):
        ap.error("ffmpeg not found (or pass --no-audio)")
    if not zipfile.is_zipfile(args.apk):
        ap.error(f"{args.apk} is not an APK")
    with zipfile.ZipFile(args.apk) as z:
        names = z.namelist()
        if not any(n.endswith("libil2cpp.so") for n in names):
            log.warning("no libil2cpp.so in this APK (base split only): data converts, game code cannot be lifted")
        scene = UnityPy.load(io.BytesIO(z.read("assets/bin/Data/data.unity3d")))
        content = UnityPy.load(*[io.BytesIO(z.read(n)) for n in names
                                 if n.startswith("assets/aa/Android/") and ("mapgroup" in n or "weapongroup" in n or "music" in n)])

    # UnityPy resolves container entries lazily and may load files while iterating: snapshot it up front
    container = dict(list(content.container.items())) if warm(content) else {}
    layers = next(o.read_typetree() for o in scene.objects if o.type.name == "TagManager")["m_SortingLayers"]
    signed = lambda v: v - (1 << 32) if v >= 1 << 31 else v
    rank = {}
    for i, l in enumerate(layers):
        rank[l["uniqueID"]] = rank[signed(l["uniqueID"])] = i

    parts = ragdoll(scene)
    partial = False
    only = {s.strip().lower() for s in args.only.split(",") if s.strip()}
    aspect = args.width/args.height

    arenas = []
    for o in scripts_of(content, "SO_Arena"):
        a = o.read()
        if not a.Prefab or (only and a.Name.lower() not in only):
            continue
        nodes = walk(a.Prefab.read())
        cols, skipped = colliders(nodes)
        solid = [c for c in cols if not c[0] & (KILL | TRIGGER)]
        if not solid:
            log.warning("%s: no solid collider, dropped", a.Name)
            partial = True
            continue
        xs = [p[0] for c in solid for p in c[1]]
        ys = [p[1] for c in solid for p in c[1]]
        hh = args.half_height
        # centre on the solids; a floor sits in the lower third of the picture
        cx = (max(min(xs), -60) + min(max(xs), 60))/2
        cy = CAMERA_Y
        sky = np.zeros((args.height, args.width, 4), np.float32)
        t = np.linspace(0, 1, args.height, dtype=np.float32)[:, None]
        c0 = np.array([a.StartColor.r, a.StartColor.g, a.StartColor.b, 1], np.float32)
        c1 = np.array([a.EndColor.r, a.EndColor.g, a.EndColor.b, 1], np.float32)
        sky[:] = (c0*(1 - t) + c1*t)[:, None, :]
        done, failed = bake(sky, nodes, rank, cx, cy, args.height/(2*hh))
        partial |= failed > 0
        log.info("arena %-14s sprites=%d failed=%d colliders=%d skipped=%d", a.Name, done, failed, len(cols), skipped)
        if args.preview:
            args.preview.mkdir(parents=True, exist_ok=True)
            Image.fromarray((np.clip(sky[..., :3], 0, 1)*255).astype(np.uint8)).save(args.preview/f"{a.Name}.png")
        arenas.append((a.Name, cx, cy, hh, to_words(sky), cols))
    arenas.sort(key=lambda t: t[0])

    weapons, sounds = [], []
    sound_ids = {}

    def sound(ptr, limit):
        clip = ptr.read()
        if clip.m_Name not in sound_ids:
            pcm = decode_clip(clip, limit)
            if pcm is None:
                return -1
            sound_ids[clip.m_Name] = len(sounds)
            sounds.append((clip.m_Name, pcm))
        return sound_ids[clip.m_Name]

    prefabs = {k: v for k, v in container.items()
               if k.startswith("Assets/WeaponList/Weapon/") and k.endswith(".prefab") and k.count("/") == 4}
    for path, ptr in sorted(prefabs.items()):
        name = path.split("/")[3]
        w = weapon(ptr.read(), rank)
        if w is None:
            log.warning("weapon %s: unusable prefab, dropped", name)
            partial = True
            continue
        h, mass, cols, img = w
        hit = -1
        data = getattr(h, "Arme_Data", None)
        if not args.no_audio and data:
            clips = getattr(data.read(), "soundHit", [])
            hit = sound(clips[0], 2.0) if clips else -1
        if args.preview:
            args.preview.mkdir(parents=True, exist_ok=True)
            Image.fromarray((np.clip(img, 0, 1)*255).astype(np.uint8)).save(args.preview/f"w_{name}.png")
        weapons.append((name, hit, h.DAMAGE, h.chocpowerWeapon, h.chocpowerTete, h.chocpowerMember,
                        h.chocpowerSmallMember, h.TimeReCollision, mass, WEAPON_PPU, WEAPON_DIM, to_words(img), cols))
    music = -1
    if not args.no_audio:
        for k, v in container.items():
            if k.endswith(f"/{MUSIC}.mp3"):
                music = sound(v, 180.0)
        partial |= music < 0
    weapons.sort(key=lambda t: t[0])
    if not arenas or not weapons:
        log.error("nothing converted: arenas=%d weapons=%d", len(arenas), len(weapons))
        return 2

    HEAD, ARENA, WEAPON, SOUND = ">4s8I2Ii", ">24s3f5I", ">24si8f5I", ">24s2I"
    table = struct.calcsize(HEAD)
    off_parts = table
    off_arenas = off_parts + sum(map(len, parts))
    off_weapons = off_arenas + struct.calcsize(ARENA)*len(arenas)
    off_sounds = off_weapons + struct.calcsize(WEAPON)*len(weapons)
    data_at = off_sounds + struct.calcsize(SOUND)*len(sounds)
    blob, a_rec, w_rec, s_rec = bytearray(), b"", b"", b""

    def put(b):
        while (data_at + len(blob)) % 32:
            blob.append(0)
        at = data_at + len(blob)
        blob.extend(b)
        return at

    for name, cx, cy, hh, px, cols in arenas:
        a_rec += struct.pack(ARENA, fixed_name(name, 24), cx, cy, hh, args.width, args.height,
                             put(px), len(cols), put(pack_colliders(cols)))
    for name, ty, dmg, cw, ch, cm, cs, re_, mass, ppu, dim, px, cols in weapons:
        w_rec += struct.pack(WEAPON, fixed_name(name, 24), ty, dmg, cw, ch, cm, cs, re_, mass, ppu,
                             dim, dim, put(px), len(cols), put(pack_colliders(cols)))
    for name, pcm in sounds:
        s_rec += struct.pack(SOUND, fixed_name(name, 24), put(pcm), len(pcm)//4)
    size = data_at + len(blob)
    with open(args.out, "wb") as f:
        f.write(struct.pack(HEAD, b"XPK1", VERSION, size, len(parts), off_parts, len(arenas), off_arenas,
                            len(weapons), off_weapons, len(sounds), off_sounds, music))
        f.write(b"".join(parts) + a_rec + w_rec + s_rec + blob)
    log.info("%s: %d bytes, %d arenas, %d weapons, %d ragdoll parts, %d sounds", args.out, size, len(arenas),
             len(weapons), len(parts), len(sounds))
    return 1 if partial else 0


if __name__ == "__main__":
    sys.exit(main())

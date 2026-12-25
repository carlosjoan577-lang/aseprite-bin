"""Shared greybox helpers for the region generators (materials, boxes, walls, pickups, trees). Original work."""
import math
import random
from tscn import Scn, vec, rot

TEX = {"M_GROUND": "tex_ground", "M_ROAD": "tex_road", "M_WALL": "tex_wall", "M_BARN": "tex_barn", "M_ROOF": "tex_roof", "M_WOOD": "tex_wood",
       "M_HAY": "tex_hay", "M_TRUNK": "tex_trunk", "M_LEAVES": "tex_leaves", "M_STONE": "tex_stone", "M_METAL": "tex_metal", "M_SOIL": "tex_soil"}


class Kit:
    def __init__(self, items=()):
        self.S = Scn()
        S = self.S
        for tex in sorted(set(TEX.values())):
            S.ext("Texture2D", f"res://assets/textures/{tex}.png", tex)
        S.ext("Script", "res://scripts/interaction/collectible.gd", "collectible")
        S.ext("Script", "res://scripts/interaction/inspectable.gd", "inspectable")
        for it in items:
            S.ext("Resource", f"res://resources/items/{it}.tres", f"item_{it}")
        for mid in TEX:
            self.material(mid, 1.0)
        self.tinted = {}

    def material(self, mid, scale):
        sc = f"{scale}, {scale}, {scale}"
        self.S.named_sub(mid, "StandardMaterial3D", f'albedo_color = Color(1, 1, 1, 1)\nalbedo_texture = ExtResource("{TEX[mid]}")\ntexture_filter = 0\n'
                         f'roughness = 1.0\nuv1_scale = Vector3({sc})\nuv1_triplanar = true\nuv1_world_triplanar = true')

    def tint(self, base, rgb, tag):
        """A copy of material `base` darkened/coloured by rgb (r, g, b multipliers)."""
        key = (base, rgb)
        if key not in self.tinted:
            mid = f"{base}_{tag}"
            self.S.named_sub(mid, "StandardMaterial3D", f'albedo_color = Color({rgb[0]}, {rgb[1]}, {rgb[2]}, 1)\nalbedo_texture = ExtResource("{TEX[base]}")\ntexture_filter = 0\n'
                             'roughness = 1.0\nuv1_scale = Vector3(0.5, 0.5, 0.5)\nuv1_triplanar = true\nuv1_world_triplanar = true')
            self.tinted[key] = mid
        return self.tinted[key]

    def box_res(self, size):
        S = self.S
        return S.sub(("shape",) + size, "BoxShape3D", f"size = {vec(size)}"), S.sub(("mesh",) + size, "BoxMesh", f"size = {vec(size)}")

    def box(self, parent, name, size, pos, mat, rot_deg=(0, 0, 0), collide=True):
        S = self.S
        sh, me = self.box_res(size)
        path = f"{parent}/{name}" if parent != "." else name
        if collide:
            S.node(name, "StaticBody3D", parent, {"position": vec(pos), "rotation": rot(rot_deg), "collision_layer": 1, "collision_mask": 0})
            S.node("Shape", "CollisionShape3D", path, {"shape": f'SubResource("{sh}")'})
            S.node("Mesh", "MeshInstance3D", path, {"mesh": f'SubResource("{me}")', "surface_material_override/0": f'SubResource("{mat}")'})
        else:
            S.node(name, "MeshInstance3D", parent, {"position": vec(pos), "rotation": rot(rot_deg), "mesh": f'SubResource("{me}")', "surface_material_override/0": f'SubResource("{mat}")'})

    def wall_run(self, parent, prefix, axis, fixed, a0, a1, y0, height, thick, mat, openings=()):
        cuts = sorted(openings)
        cursor = a0
        idx = [0]

        def emit(lo, hi, ylo, yhi):
            if hi - lo < 1e-4 or yhi - ylo < 1e-4:
                return
            idx[0] += 1
            length, h = hi - lo, yhi - ylo
            mid, ymid = (lo + hi) / 2, (ylo + yhi) / 2
            size, pos = ((length, h, thick), (mid, ymid, fixed)) if axis == "x" else ((thick, h, length), (fixed, ymid, mid))
            self.box(parent, f"{prefix}{idx[0]}", size, pos, mat)

        top = y0 + height
        for c0, c1, b, t in cuts:
            emit(cursor, c0, y0, top)
            emit(c0, c1, y0, b)
            emit(c0, c1, t, top)
            cursor = c1
        emit(cursor, a1, y0, top)

    def house(self, parent, name, cx, cz, w, d, door_side, mat_wall="M_WALL", mat_roof="M_ROOF", h=2.8, tag=None):
        """Hollow house w x d centred at (cx, cz); door in the wall facing `door_side` ('n'|'s'); roof slab on top."""
        S = self.S
        S.node(name, "Node3D", parent, {"position": f"Vector3({cx}, 0, {cz})"})
        p = f"{parent}/{name}"
        t = 0.2
        zn, zs = -d / 2, d / 2
        door = [(-0.5, 0.5, 0.0, 2.0)]
        self.wall_run(p, "WallN", "x", zn, -w / 2, w / 2, 0.0, h, t, mat_wall, door if door_side == "n" else [(-w / 2 + 1.2, -w / 2 + 2.4, 1.0, 2.0)])
        self.wall_run(p, "WallS", "x", zs, -w / 2, w / 2, 0.0, h, t, mat_wall, door if door_side == "s" else [(w / 2 - 2.4, w / 2 - 1.2, 1.0, 2.0)])
        self.wall_run(p, "WallW", "z", -w / 2, zn, zs, 0.0, h, t, mat_wall)
        self.wall_run(p, "WallE", "z", w / 2, zn, zs, 0.0, h, t, mat_wall)
        self.box(p, "Roof", (w + 0.6, 0.25, d + 0.6), (0, h + 0.125, 0), mat_roof)
        self.box(p, "Floor", (w, 0.12, d), (0, 0.06, 0), "M_WOOD")

    def pickup(self, parent, name, item, pos, mat, oid, amount=1, size=(0.35, 0.12, 0.25), y=0.06):
        S = self.S
        mesh = S.sub(("pk",) + size, "BoxMesh", f"size = {vec(size)}")
        S.node(name, "Node3D", parent, {"position": vec(pos), "script": 'ExtResource("collectible")', "object_id": f'&"{oid}"',
                                        "item": f'ExtResource("item_{item}")', "amount": amount})
        S.node("Mesh", "MeshInstance3D", f"{parent}/{name}", {"position": vec((0, y, 0)), "mesh": f'SubResource("{mesh}")', "surface_material_override/0": f'SubResource("{mat}")'})

    def note(self, parent, name, pos, oid, prompt, text, size=(0.5, 0.5, 0.5)):
        self.S.node(name, "Node3D", parent, {"position": vec(pos), "script": 'ExtResource("inspectable")', "object_id": f'&"{oid}"',
                                             "prompt_text": f'"{prompt}"', "text": f'"{text}"', "size": vec(size)})

    def trees(self, parent, count, rng, area, avoid, dead=False, seed_tag="T"):
        """Deterministic trees in area (x0, x1, z0, z1); avoid(x, z) -> True to skip."""
        S = self.S
        placed = []
        tries = 0
        shape = S.sub(f"{seed_tag}_ts", "CylinderShape3D", "radius = 0.25\nheight = 2.4")
        trunk = S.sub(f"{seed_tag}_tm", "CylinderMesh", "top_radius = 0.18\nbottom_radius = 0.26\nheight = 2.4\nradial_segments = 6\nrings = 1")
        crown = S.sub(f"{seed_tag}_cm", "CylinderMesh", "top_radius = 0.0\nbottom_radius = 1.4\nheight = 3.4\nradial_segments = 6\nrings = 1")
        branch = S.sub(f"{seed_tag}_bm", "BoxMesh", "size = Vector3(1.6, 0.1, 0.1)")
        while len(placed) < count and tries < count * 80:
            tries += 1
            x, z = rng.uniform(area[0], area[1]), rng.uniform(area[2], area[3])
            if avoid(x, z) or any((x - px) ** 2 + (z - pz) ** 2 < 3.6 ** 2 for px, pz in placed):
                continue
            placed.append((x, z))
            n = f"Tree{len(placed):03d}"
            S.node(n, "StaticBody3D", parent, {"position": vec((x, 0, z)), "collision_layer": 1, "collision_mask": 0})
            S.node("Shape", "CollisionShape3D", f"{parent}/{n}", {"position": "Vector3(0, 1.2, 0)", "shape": f'SubResource("{shape}")'})
            S.node("Trunk", "MeshInstance3D", f"{parent}/{n}", {"position": "Vector3(0, 1.2, 0)", "mesh": f'SubResource("{trunk}")', "surface_material_override/0": 'SubResource("M_TRUNK")'})
            if dead:
                S.node("Branch", "MeshInstance3D", f"{parent}/{n}", {"position": "Vector3(0.4, 2.0, 0)", "rotation": rot((0, rng.uniform(0, 180), 35)), "mesh": f'SubResource("{branch}")', "surface_material_override/0": 'SubResource("M_TRUNK")'})
            else:
                S.node("Crown", "MeshInstance3D", f"{parent}/{n}", {"position": "Vector3(0, 3.5, 0)", "mesh": f'SubResource("{crown}")', "surface_material_override/0": 'SubResource("M_LEAVES")'})
        return placed

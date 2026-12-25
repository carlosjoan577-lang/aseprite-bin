"""Writes the placeable parts: scenes/building/*.tscn, resources/build/*.tres (part definitions + catalog).
Usage (from tools/): python3 gen_build.py ..   Geometry is placeholder (boxes/cylinders, grid texture)."""
import sys
from tscn import Scn, vec

root = sys.argv[1]
TEXFOR = {"WoodenPlatform": "tex_wood", "WoodenWall": "tex_wood", "Generator": "tex_metal", "LampPost": "tex_trunk", "PowerSwitch": "tex_metal"}

# id, name, size (x, h, z), cost [(item, n)], scene builder name
PARTS = [
    ("wooden_platform", "Plataforma de tábuas", (2.0, 0.2, 2.0), [("plank", 4)]),
    ("wooden_wall", "Parede de tábuas", (2.0, 2.4, 0.2), [("plank", 3)]),
    ("generator", "Gerador", (1.0, 0.9, 0.7), [("scrap_metal", 5)]),
    ("lamp_post", "Poste de lâmpada", (0.4, 2.6, 0.4), [("scrap_metal", 1), ("plank", 1)]),
    ("power_switch", "Interruptor", (0.4, 1.1, 0.3), [("scrap_metal", 1)]),
]


def base(name, script, size, tint, extra_ext=()):
    s = Scn()
    s.ext("Script", f"res://scripts/{script}.gd", "main")
    for typ, path, eid in extra_ext:
        s.ext(typ, path, eid)
    s.ext("Texture2D", f"res://assets/textures/{TEXFOR.get(name, 'tex_wood')}.png", "grid")
    s.named_sub("M_Main", "StandardMaterial3D", 'albedo_color = Color(1, 1, 1, 1)\nalbedo_texture = ExtResource("grid")\ntexture_filter = 0\nroughness = 1.0\nuv1_triplanar = true\nuv1_world_triplanar = true')
    shape = s.sub(("shape",) + size, "BoxShape3D", f"size = {vec(size)}")
    mesh = s.sub(("mesh",) + size, "BoxMesh", f"size = {vec(size)}")
    s.node(name, "StaticBody3D", None, {"collision_layer": 17, "collision_mask": 0, "script": 'ExtResource("main")'})
    s.node("Shape", "CollisionShape3D", ".", {"position": f"Vector3(0, {size[1] / 2}, 0)", "shape": f'SubResource("{shape}")'})
    return s, mesh


def write(path, s):
    open(path, "w").write(s.text())


# platform and wall: single box
for pid, name, size, tint in (("wooden_platform", "WoodenPlatform", (2.0, 0.2, 2.0), "0.62, 0.45, 0.28, 1"), ("wooden_wall", "WoodenWall", (2.0, 2.4, 0.2), "0.7, 0.52, 0.34, 1")):
    s, mesh = base(name, "building/placed_structure", size, tint)
    s.node("Mesh", "MeshInstance3D", ".", {"position": f"Vector3(0, {size[1] / 2}, 0)", "mesh": f'SubResource("{mesh}")', "surface_material_override/0": 'SubResource("M_Main")'})
    write(f"{root}/scenes/building/{pid}.tscn", s)

# generator
size = (1.0, 0.9, 0.7)
s, mesh = base("Generator", "energy/generator", size, "0.5, 0.4, 0.36, 1",
               [("Script", "res://scripts/energy/generator_toggle.gd", "toggle"), ("Script", "res://scripts/energy/fuel_port.gd", "port")])
s.node("Body", "MeshInstance3D", ".", {"position": "Vector3(0, 0.45, 0)", "mesh": f'SubResource("{mesh}")'})
pipe = s.sub("pipe", "CylinderMesh", "top_radius = 0.05\nbottom_radius = 0.05\nheight = 0.4\nradial_segments = 6\nrings = 1")
s.node("Exhaust", "MeshInstance3D", ".", {"position": "Vector3(-0.35, 1.1, 0)", "mesh": f'SubResource("{pipe}")', "surface_material_override/0": 'SubResource("M_Main")'})
s.node("Toggle", "Node3D", ".", {"position": "Vector3(0, 0, 0.36)", "script": 'ExtResource("toggle")', "box_size": "Vector3(0.7, 0.5, 0.2)", "box_offset": "Vector3(0, 0.5, 0.05)"})
s.node("FuelPort", "Node3D", ".", {"position": "Vector3(0.3, 0, 0)", "script": 'ExtResource("port")', "box_size": "Vector3(0.3, 0.25, 0.3)", "box_offset": "Vector3(0, 1.0, 0)"})
write(f"{root}/scenes/building/generator.tscn", s)
# generator root needs socket height
txt = open(f"{root}/scenes/building/generator.tscn").read().replace('script = ExtResource("main")\n', 'script = ExtResource("main")\nsocket_height = 0.6\n', 1)
open(f"{root}/scenes/building/generator.tscn", "w").write(txt)

# lamp post
size = (0.4, 2.6, 0.4)
s, _ = base("LampPost", "energy/lamp", size, "0.45, 0.32, 0.2, 1")
pole = s.sub("pole", "CylinderMesh", "top_radius = 0.05\nbottom_radius = 0.07\nheight = 2.5\nradial_segments = 6\nrings = 1")
bulb = s.sub("bulb", "SphereMesh", "radius = 0.16\nheight = 0.32\nradial_segments = 8\nrings = 4")
s.node("Pole", "MeshInstance3D", ".", {"position": "Vector3(0, 1.25, 0)", "mesh": f'SubResource("{pole}")', "surface_material_override/0": 'SubResource("M_Main")'})
s.node("Bulb", "MeshInstance3D", ".", {"position": "Vector3(0, 2.6, 0)", "mesh": f'SubResource("{bulb}")'})
s.node("Light", "OmniLight3D", ".", {"position": "Vector3(0, 2.6, 0)", "light_color": "Color(1, 0.8, 0.5, 1)", "light_energy": 2.4, "omni_range": 11.0, "visible": "false"})
write(f"{root}/scenes/building/lamp_post.tscn", s)
txt = open(f"{root}/scenes/building/lamp_post.tscn").read().replace('script = ExtResource("main")\n', 'script = ExtResource("main")\nsocket_height = 2.4\n', 1)
open(f"{root}/scenes/building/lamp_post.tscn", "w").write(txt)

# switch
size = (0.4, 1.1, 0.3)
s, mesh = base("PowerSwitch", "energy/power_switch", size, "0.5, 0.5, 0.52, 1", [("Script", "res://scripts/energy/switch_toggle.gd", "toggle")])
s.node("Box", "MeshInstance3D", ".", {"position": "Vector3(0, 0.55, 0)", "mesh": f'SubResource("{mesh}")', "surface_material_override/0": 'SubResource("M_Main")'})
lever = s.sub("lever", "BoxMesh", "size = Vector3(0.06, 0.25, 0.06)")
s.node("Lever", "MeshInstance3D", ".", {"position": "Vector3(0, 0.75, 0.17)", "mesh": f'SubResource("{lever}")'})
s.node("Toggle", "Node3D", ".", {"position": "Vector3(0, 0.75, 0.17)", "script": 'ExtResource("toggle")', "box_size": "Vector3(0.3, 0.35, 0.2)"})
write(f"{root}/scenes/building/power_switch.tscn", s)
txt = open(f"{root}/scenes/building/power_switch.tscn").read().replace('script = ExtResource("main")\n', 'script = ExtResource("main")\nsocket_height = 0.9\n', 1)
open(f"{root}/scenes/building/power_switch.tscn", "w").write(txt)

# part definitions + catalog
for pid, name, size, cost in PARTS:
    exts, subs = [], []
    for i, (item, n) in enumerate(cost):
        exts.append(f'[ext_resource type="Resource" path="res://resources/items/{item}.tres" id="i{i}"]')
        subs.append(f'[sub_resource type="Resource" id="S{i}"]\nscript = ExtResource("stack")\nitem = ExtResource("i{i}")\ncount = {n}\n')
    open(f"{root}/resources/build/{pid}.tres", "w").write(
        f'[gd_resource type="Resource" script_class="BuildPartDef" load_steps={len(exts) + len(subs) + 4} format=3]\n\n'
        '[ext_resource type="Script" path="res://scripts/building/build_part_def.gd" id="def"]\n'
        '[ext_resource type="Script" path="res://scripts/inventory/item_stack.gd" id="stack"]\n'
        f'[ext_resource type="PackedScene" path="res://scenes/building/{pid}.tscn" id="scene"]\n' + "\n".join(exts) + "\n\n" + "\n".join(subs) +
        f'\n[resource]\nscript = ExtResource("def")\nid = &"{pid}"\ndisplay_name = "{name}"\nscene = ExtResource("scene")\nsize = {vec(size)}\n'
        f'cost = Array[ExtResource("stack")]([{", ".join(f"SubResource(\"S{i}\")" for i in range(len(cost)))}])\n')
open(f"{root}/resources/build/catalog.tres", "w").write(
    f'[gd_resource type="Resource" script_class="BuildCatalog" load_steps={len(PARTS) + 3} format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/building/build_catalog.gd" id="cat"]\n[ext_resource type="Script" path="res://scripts/building/build_part_def.gd" id="def"]\n'
    + "".join(f'[ext_resource type="Resource" path="res://resources/build/{p[0]}.tres" id="p_{p[0]}"]\n' for p in PARTS)
    + '\n[resource]\nscript = ExtResource("cat")\nparts = Array[ExtResource("def")]([' + ", ".join(f'ExtResource("p_{p[0]}")' for p in PARTS) + '])\n')
print("build data written")

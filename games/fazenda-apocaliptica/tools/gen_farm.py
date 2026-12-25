"""Generates scenes/world/farm.tscn (V001.2 greybox farm: house, barn, forest, road, pickups, doors).
Usage: python3 tools/gen_farm.py scenes/world/farm.tscn
Geometry is placeholder (grid texture + tints). Marker3D names are used by tests: keep them stable.
Axes: -Z is forward at yaw 0. Ground top surface is y = 0."""
import math, random, sys
from tscn import Scn, vec, rot

S = Scn()
TEX = {"M_GROUND": "tex_ground", "M_ROAD": "tex_road", "M_WALL": "tex_wall", "M_BARN": "tex_barn", "M_ROOF": "tex_roof", "M_WOOD": "tex_wood",
       "M_HAY": "tex_hay", "M_TRUNK": "tex_trunk", "M_LEAVES": "tex_leaves", "M_STONE": "tex_stone", "M_METAL": "tex_metal"}
for tex in sorted(set(TEX.values())):
    S.ext("Texture2D", f"res://assets/textures/{tex}.png", tex)
S.ext("Script", "res://scripts/interaction/door.gd", "door")
S.ext("Script", "res://scripts/interaction/collectible.gd", "collectible")
S.ext("Script", "res://scripts/interaction/inspectable.gd", "inspectable")
S.ext("Script", "res://scripts/farming/farm_plot.gd", "farm_plot")
S.ext("Script", "res://scripts/building/build_manager.gd", "build_manager")
S.ext("Script", "res://scripts/world/day_cycle.gd", "day_cycle")
S.ext("Script", "res://scripts/audio/ambient_audio.gd", "ambient")
S.ext("Script", "res://scripts/world/region_manager.gd", "region_manager")
S.ext("Script", "res://scripts/world/weather_system.gd", "weather_system")
S.ext("Script", "res://scripts/world/night_director.gd", "night_director")
S.ext("Script", "res://scripts/farming/water_source.gd", "water_source")
S.ext("Script", "res://scripts/inventory/storage_chest.gd", "storage_chest")
for item in ("wood_log", "stone", "scrap_metal", "ration", "corn_seed", "potato_seed", "tomato_seed", "wheat_seed", "compost", "hoe", "watering_can", "fuel_can"):
    S.ext("Resource", f"res://resources/items/{item}.tres", f"item_{item}")


def material(mid, tint):
    scale = "0.5, 0.5, 0.5" if mid in ("M_GROUND", "M_ROAD") else "1, 1, 1"
    S.named_sub(mid, "StandardMaterial3D",
                f'albedo_color = Color(1, 1, 1, 1)\nalbedo_texture = ExtResource("{TEX[mid]}")\ntexture_filter = 0\n'
                f'roughness = 1.0\nuv1_scale = Vector3({scale})\nuv1_triplanar = true\nuv1_world_triplanar = true')


material("M_GROUND", "0.36, 0.4, 0.26, 1")
material("M_ROAD", "0.34, 0.29, 0.24, 1")
material("M_WALL", "0.68, 0.6, 0.48, 1")
material("M_BARN", "0.55, 0.2, 0.16, 1")
material("M_ROOF", "0.3, 0.2, 0.18, 1")
material("M_WOOD", "0.55, 0.38, 0.24, 1")
material("M_HAY", "0.8, 0.68, 0.3, 1")
material("M_TRUNK", "0.3, 0.2, 0.12, 1")
material("M_LEAVES", "0.14, 0.3, 0.14, 1")
material("M_STONE", "0.6, 0.58, 0.56, 1")
material("M_METAL", "0.45, 0.36, 0.32, 1")
S.named_sub("M_BULB", "StandardMaterial3D",
            "albedo_color = Color(1, 0.85, 0.55, 1)\nemission_enabled = true\nemission = Color(1, 0.75, 0.35, 1)\nemission_energy_multiplier = 3.0")
S.named_sub("Sky_dusk", "ProceduralSkyMaterial",
            "sky_top_color = Color(0.16, 0.17, 0.3, 1)\nsky_horizon_color = Color(0.85, 0.5, 0.3, 1)\nsky_curve = 0.18\n"
            "ground_bottom_color = Color(0.1, 0.09, 0.08, 1)\nground_horizon_color = Color(0.55, 0.38, 0.28, 1)\nsun_angle_max = 25.0")
S.named_sub("Sky_main", "Sky", 'sky_material = SubResource("Sky_dusk")')
S.named_sub("Env_main", "Environment",
            'background_mode = 2\nsky = SubResource("Sky_main")\nambient_light_source = 3\nambient_light_color = Color(0.45, 0.42, 0.5, 1)\n'
            "ambient_light_energy = 0.7\ntonemap_mode = 2\nfog_enabled = true\nfog_light_color = Color(0.62, 0.45, 0.38, 1)\nfog_density = 0.006")


def box_res(size):
    sh = S.sub(("shape",) + size, "BoxShape3D", f"size = {vec(size)}")
    me = S.sub(("mesh",) + size, "BoxMesh", f"size = {vec(size)}")
    return sh, me


def static_box(parent, name, size, pos, mat, rot_deg=(0, 0, 0), collide=True):
    sh, me = box_res(size)
    path = f"{parent}/{name}" if parent != "." else name
    if collide:
        S.node(name, "StaticBody3D", parent, {"position": vec(pos), "rotation": rot(rot_deg), "collision_layer": 1, "collision_mask": 0})
        S.node("Shape", "CollisionShape3D", path, {"shape": f'SubResource("{sh}")'})
        S.node("Mesh", "MeshInstance3D", path, {"mesh": f'SubResource("{me}")', "surface_material_override/0": f'SubResource("{mat}")'})
    else:
        S.node(name, "MeshInstance3D", parent, {"position": vec(pos), "rotation": rot(rot_deg), "mesh": f'SubResource("{me}")',
                                                "surface_material_override/0": f'SubResource("{mat}")'})


def marker(name, pos, yaw_deg=0):
    S.node(name, "Marker3D", ".", {"position": vec(pos), "rotation": f"Vector3(0, {math.radians(yaw_deg):.5g}, 0)"})


def wall_run(parent, prefix, axis, fixed, a0, a1, y0, height, thick, mat, openings=()):
    """Straight wall along `axis` ('x' or 'z') at coordinate `fixed`, spanning a0..a1, with openings
    [(c0, c1, bottom, top)] in world coordinates (bottom/top absolute y). Emits solid boxes around them."""
    cuts = sorted(openings)
    cursor = a0
    idx = 0

    def emit(lo, hi, ylo, yhi):
        nonlocal idx
        if hi - lo < 1e-4 or yhi - ylo < 1e-4:
            return
        idx += 1
        length, h = hi - lo, yhi - ylo
        mid, ymid = (lo + hi) / 2, (ylo + yhi) / 2
        if axis == "x":
            size, pos = (length, h, thick), (mid, ymid, fixed)
        else:
            size, pos = (thick, h, length), (fixed, ymid, mid)
        static_box(parent, f"{prefix}{idx}", size, pos, mat)

    top = y0 + height
    for c0, c1, b, t in cuts:
        emit(cursor, c0, y0, top)
        emit(c0, c1, y0, b)
        emit(c0, c1, t, top)
        cursor = c1
    emit(cursor, a1, y0, top)


def door(parent, name, pos, yaw_deg=0, width=1.0, height=2.0, mirror=False, locked=False, oid="", locked_text="Trancada.", swing=100.0, tint="0.5, 0.33, 0.2, 1"):
    props = {"position": vec(pos), "rotation": f"Vector3(0, {math.radians(yaw_deg):.5g}, 0)", "script": 'ExtResource("door")',
             "object_id": f'&"{oid}"', "leaf_width": width, "leaf_height": height, "mirror": str(mirror).lower(),
             "locked": str(locked).lower(), "swing_degrees": swing, "leaf_tint": f"Color({tint})"}
    if locked:
        props["locked_text"] = f'"{locked_text}"'
    S.node(name, "Node3D", parent, props)


def lamp(parent, name, x, z, color="1, 0.78, 0.45, 1"):
    S.node(name, "Node3D", parent, {"position": f"Vector3({x}, 0, {z})"})
    p = f"{parent}/{name}"
    pole = S.sub("pole", "CylinderMesh", "top_radius = 0.06\nbottom_radius = 0.08\nheight = 2.8\nradial_segments = 8\nrings = 1")
    bulb = S.sub("bulb", "SphereMesh", "radius = 0.16\nheight = 0.32\nradial_segments = 8\nrings = 4")
    S.node("Pole", "MeshInstance3D", p, {"position": "Vector3(0, 1.4, 0)", "mesh": f'SubResource("{pole}")', "surface_material_override/0": 'SubResource("M_WOOD")'})
    S.node("Bulb", "MeshInstance3D", p, {"position": "Vector3(0, 2.9, 0)", "mesh": f'SubResource("{bulb}")', "surface_material_override/0": 'SubResource("M_BULB")'})
    S.node("Light", "OmniLight3D", p, {"position": "Vector3(0, 2.9, 0)", "light_color": f"Color({color})", "light_energy": 2.2, "omni_range": 11.0, "shadow_enabled": "true"})


def room_light(parent, name, pos, energy=1.4, rng=8.0):
    S.node(name, "OmniLight3D", parent, {"position": vec(pos), "light_color": "Color(1, 0.8, 0.55, 1)", "light_energy": energy, "omni_range": rng})


# ---------------------------------------------------------------- scene
S.node("Farm", "Node3D")
S.node("WorldEnvironment", "WorldEnvironment", ".", {"environment": 'SubResource("Env_main")'})
S.node("Sun", "DirectionalLight3D", ".", {"transform": "Transform3D(0.8660254, -0.2113249, 0.4553, 0, 0.9063, 0.4226, -0.5, -0.366, 0.7849, 0, 8, 0)",
                                          "light_color": "Color(1, 0.72, 0.5, 1)", "light_energy": 1.15, "shadow_enabled": "true",
                                          "directional_shadow_max_distance": 90.0})
for grp in ("Terrain", "House", "Barn", "Forest", "Pickups", "Props"):
    S.node(grp, "Node3D", ".")

# Terrain: flat 220x220 plane (top y = 0) plus road strips (visual only)
static_box("Terrain", "Ground", (220, 1, 220), (0, -0.5, 0), "M_GROUND")
static_box("Terrain", "RoadMain", (220, 0.06, 6), (0, 0.0, 30), "M_ROAD", collide=False)
static_box("Terrain", "RoadLane", (4, 0.06, 30), (0, 0.0, 15), "M_ROAD", collide=False)

# ------------------------------------------------------------ house
H = "House"
FLOOR = 0.36
static_box(H, "Floor", (8.4, FLOOR, 6.4), (0, FLOOR / 2, -4), "M_WOOD")
static_box(H, "PorchStep", (3, 0.18, 0.6), (0, 0.09, -0.5), "M_STONE")
wh = 2.6
# front wall z=-1 with door opening x in [-0.5, 0.5], 2.0 m tall
wall_run(H, "WallFront", "x", -1.0, -4.1, 4.1, FLOOR, wh, 0.2, "M_WALL", [(-0.5, 0.5, FLOOR, FLOOR + 2.0)])
# back wall z=-7 with locked door opening x in [2.0, 3.0]
wall_run(H, "WallBack", "x", -7.0, -4.1, 4.1, FLOOR, wh, 0.2, "M_WALL", [(2.0, 3.0, FLOOR, FLOOR + 2.0)])
# left wall x=-4 with a window opening z in [-4.5, -3.3], y 1.2..2.2 above the floor
wall_run(H, "WallLeft", "z", -4.0, -7.1, -0.9, FLOOR, wh, 0.2, "M_WALL", [(-4.5, -3.3, FLOOR + 1.0, FLOOR + 2.0)])
wall_run(H, "WallRight", "z", 4.0, -7.1, -0.9, FLOOR, wh, 0.2, "M_WALL")
static_box(H, "Ceiling", (8.8, 0.2, 6.8), (0, FLOOR + wh + 0.1, -4), "M_ROOF")
roof_prism = S.sub("roof_prism", "PrismMesh", "size = Vector3(9.2, 1.7, 7.2)")
S.node("RoofGable", "MeshInstance3D", H, {"position": f"Vector3(0, {FLOOR + wh + 0.2 + 0.85}, -4)", "mesh": f'SubResource("{roof_prism}")', "surface_material_override/0": 'SubResource("M_ROOF")'})
door(H, "DoorFront", (-0.5, FLOOR, -1.0), oid="farm.house.door_front")
door(H, "DoorBack", (2.0, FLOOR, -7.0), oid="farm.house.door_back", locked=True, locked_text="Trancada por dentro.")
static_box(H, "Table", (1.6, 0.8, 0.9), (-2.0, FLOOR + 0.4, -5.5), "M_WOOD")
room_light(H, "InteriorLight", (0, FLOOR + 2.4, -4.0))
S.node("NoteOnTable", "Node3D", H, {"position": f"Vector3(-2.0, {FLOOR + 0.8}, -5.5)", "script": 'ExtResource("inspectable")',
                                    "object_id": '&"farm.house.note_table"', "prompt_text": '"Ler bilhete"',
                                    "text": '"Um bilhete amassado, manchado de terra. A letra está borrada demais para ler."',
                                    "size": "Vector3(0.4, 0.06, 0.5)"})

# ------------------------------------------------------------ barn
B = "Barn"
bh, bt = 4.5, 0.3
wall_run(B, "WallFront", "x", -1.0, -21.15, -10.85, 0, bh, bt, "M_BARN", [(-17.6, -14.4, 0, 3.0)])
wall_run(B, "WallBack", "x", -15.0, -21.15, -10.85, 0, bh, bt, "M_BARN")
wall_run(B, "WallLeft", "z", -21.0, -15.15, -0.85, 0, bh, bt, "M_BARN")
wall_run(B, "WallRight", "z", -11.0, -15.15, -0.85, 0, bh, bt, "M_BARN")
static_box(B, "Ceiling", (10.8, 0.2, 14.8), (-16, bh + 0.1, -8), "M_ROOF")
barn_prism = S.sub("barn_prism", "PrismMesh", "size = Vector3(11.4, 2.6, 15.4)")
S.node("RoofGable", "MeshInstance3D", B, {"position": f"Vector3(-16, {bh + 0.2 + 1.3}, -8)", "mesh": f'SubResource("{barn_prism}")', "surface_material_override/0": 'SubResource("M_ROOF")'})
door(B, "DoorLeft", (-17.6, 0, -1.0), oid="farm.barn.door_left", width=1.6, height=3.0, tint="0.45, 0.26, 0.18, 1")
door(B, "DoorRight", (-14.4, 0, -1.0), oid="farm.barn.door_right", width=1.6, height=3.0, mirror=True, tint="0.45, 0.26, 0.18, 1")
for i, (x, z) in enumerate([(-19.4, -13.4), (-18.2, -13.4), (-18.8, -13.4), (-12.6, -14.2)]):
    static_box(B, f"HayBale{i+1}", (1.1, 0.8, 0.8), (x, 0.4, z), "M_HAY")
static_box(B, "HayBale5", (1.1, 0.8, 0.8), (-18.8, 1.2, -13.4), "M_HAY")
room_light(B, "InteriorLight", (-16, 3.6, -8), energy=1.6, rng=11.0)

# ------------------------------------------------------------ props: gate lamps, mailbox, sign
lamp("Props", "LampGateL", -3.5, 24)
lamp("Props", "LampGateR", 3.5, 24)
for name, pos, size, mat in (("MailboxPost", (5.0, 0.6, 25.0), (0.1, 1.2, 0.1), "M_WOOD"), ("MailboxBox", (5.0, 1.3, 25.0), (0.4, 0.3, 0.3), "M_METAL"),
                             ("SignPost", (-5.0, 0.8, 25.0), (0.12, 1.6, 0.12), "M_WOOD"), ("SignBoard", (-5.0, 1.45, 25.0), (1.2, 0.5, 0.08), "M_WOOD")):
    static_box("Props", name, size, pos, mat)
S.node("Mailbox", "Node3D", "Props", {"position": "Vector3(5.0, 1.0, 25.0)", "script": 'ExtResource("inspectable")', "object_id": '&"farm.gate.mailbox"',
                                      "prompt_text": '"Abrir caixa de correio"', "text": '"A caixa de correio está vazia."', "size": "Vector3(0.5, 0.5, 0.5)"})
S.node("GateSign", "Node3D", "Props", {"position": "Vector3(-5.0, 1.2, 24.7)", "script": 'ExtResource("inspectable")', "object_id": '&"farm.gate.sign"',
                                       "prompt_text": '"Ler placa"', "text": '"Placa de madeira torta: FAZENDA. A tinta está descascando."', "size": "Vector3(1.3, 0.6, 0.4)"})

# ------------------------------------------------------------ pickups (placeholder meshes)
log_mesh = S.sub("log_mesh", "CylinderMesh", "top_radius = 0.12\nbottom_radius = 0.12\nheight = 0.9\nradial_segments = 6\nrings = 1")
stone_mesh = S.sub("stone_mesh", "SphereMesh", "radius = 0.2\nheight = 0.3\nradial_segments = 6\nrings = 3")
scrap_mesh = S.sub("scrap_mesh", "BoxMesh", "size = Vector3(0.5, 0.05, 0.35)")


def pickup(name, item, pos, mesh, mat, oid, amount=1, rot_deg=(0, 0, 0), mesh_pos=(0, 0.15, 0), mesh_rot=(0, 0, 0)):
    S.node(name, "Node3D", "Pickups", {"position": vec(pos), "rotation": rot(rot_deg), "script": 'ExtResource("collectible")',
                                       "object_id": f'&"{oid}"', "item": f'ExtResource("item_{item}")', "amount": amount})
    S.node("Mesh", "MeshInstance3D", f"Pickups/{name}", {"position": vec(mesh_pos), "rotation": rot(mesh_rot), "mesh": f'SubResource("{mesh}")',
                                                         "surface_material_override/0": f'SubResource("{mat}")'})


logs = [(-24, -14), (-27, -6), (-26, 8), (24, -20), (27, -9), (25, 6)]
for i, (x, z) in enumerate(logs):
    pickup(f"Log{i+1:02d}", "wood_log", (x, 0, z), log_mesh, "M_TRUNK", f"farm.pickup.log.{i+1:02d}", rot_deg=(0, 25 * i, 0), mesh_pos=(0, 0.14, 0), mesh_rot=(90, 0, 0))
stones = [(12, 0, 12), (-10, 0, 15), (14, 0, 4), (-8, 0, 8), (6, 0, 19)]
for i, p in enumerate(stones):
    pickup(f"Stone{i+1:02d}", "stone", p, stone_mesh, "M_STONE", f"farm.pickup.stone.{i+1:02d}", mesh_pos=(0, 0.15, 0))
scraps = [((-12.5, 0, -13), 2), ((-19.2, 0, -3.5), 1), ((-16, 0, -6), 3), ((22, 0, 27), 1)]
for i, (p, n) in enumerate(scraps):
    pickup(f"Scrap{i+1:02d}", "scrap_metal", p, scrap_mesh, "M_METAL", f"farm.pickup.scrap.{i+1:02d}", amount=n, mesh_pos=(0, 0.06, 0), mesh_rot=(0, 20 * i, 6))

ration_mesh = S.sub("ration_mesh", "CylinderMesh", "top_radius = 0.07\nbottom_radius = 0.07\nheight = 0.12\nradial_segments = 8\nrings = 1")
seed_mesh = S.sub("seed_mesh", "BoxMesh", "size = Vector3(0.18, 0.05, 0.12)")
hoe_mesh = S.sub("hoe_mesh", "BoxMesh", "size = Vector3(0.06, 0.05, 1.1)")
can_mesh = S.sub("can_mesh", "CylinderMesh", "top_radius = 0.12\nbottom_radius = 0.14\nheight = 0.26\nradial_segments = 8\nrings = 1")
for i, p in enumerate([(3.0, FLOOR, -2.2), (-3.2, FLOOR, -6.2), (3.4, FLOOR, -5.0)]):
    pickup(f"Ration{i+1:02d}", "ration", p, ration_mesh, "M_METAL", f"farm.pickup.ration.{i+1:02d}", mesh_pos=(0, 0.06, 0))
for i, p in enumerate([(7.0, 0, 7.0), (12.6, 0, 8.0), (9.3, 0, 12.8)]):
    pickup(f"Seed{i+1:02d}", "corn_seed", p, seed_mesh, "M_HAY", f"farm.pickup.corn_seed.{i+1:02d}", amount=3, mesh_pos=(0, 0.03, 0))
for i, (sid, p) in enumerate([("potato_seed", (7.4, 0, 12.0)), ("tomato_seed", (12.4, 0, 12.6)), ("wheat_seed", (6.4, 0, 10.2)), ("compost", (-18.4, 0, -12.0))]):
    pickup(f"Extra{i+1:02d}", sid, p, seed_mesh, "M_HAY", f"farm.pickup.{sid}.01", amount=3 if sid != "compost" else 2, mesh_pos=(0, 0.03, 0))
pickup("Hoe01", "hoe", (-19.5, 0, -10), hoe_mesh, "M_WOOD", "farm.pickup.hoe.01", mesh_pos=(0, 0.04, 0), mesh_rot=(0, 20, 0))
pickup("WateringCan01", "watering_can", (-12.8, 0, -9.5), can_mesh, "M_METAL", "farm.pickup.watering_can.01", mesh_pos=(0, 0.13, 0))

fuel_mesh = S.sub("fuel_mesh", "BoxMesh", "size = Vector3(0.3, 0.4, 0.2)")
for i, p in enumerate([(-13.0, 0, -4.5), (-20.0, 0, -9.0), (-16.5, 0, -13.2)]):
    pickup(f"Fuel{i+1:02d}", "fuel_can", p, fuel_mesh, "M_WOOD", f"farm.pickup.fuel_can.{i+1:02d}", mesh_pos=(0, 0.2, 0))
for i, (p, n) in enumerate([((-11.8, 0, -3.0), 2), ((-20.0, 0, -13.5), 2), ((14, 0, 26.5), 2), ((-9.0, 0, 26.0), 2)]):
    pickup(f"ScrapB{i+1:02d}", "scrap_metal", p, scrap_mesh, "M_METAL", f"farm.pickup.scrap.{i+5:02d}", amount=n, mesh_pos=(0, 0.06, 0), mesh_rot=(0, 30 * i, 5))
for i, (x, z) in enumerate([(-27.0, -16.0), (-28.0, 12.0), (26.0, -16.0), (28.0, 14.0)]):
    pickup(f"LogB{i+1:02d}", "wood_log", (x, 0, z), log_mesh, "M_TRUNK", f"farm.pickup.log.{i+7:02d}", rot_deg=(0, 40 * i, 0), mesh_pos=(0, 0.14, 0), mesh_rot=(90, 0, 0))

# build zone (eligible area) and the build manager
S.node("BuildZone", "Area3D", ".", {"collision_layer": 32, "collision_mask": 0, "monitoring": "false"})
zone_shape = S.sub("zone_shape", "BoxShape3D", "size = Vector3(62, 12, 66)")
S.node("Shape", "CollisionShape3D", "BuildZone", {"position": "Vector3(0, 5, 8)", "shape": f'SubResource("{zone_shape}")'})
S.node("BuildManager", "Node3D", ".", {"script": 'ExtResource("build_manager")'})
S.node("DayCycle", "Node", ".", {"script": 'ExtResource("day_cycle")'})
S.node("Ambient", "Node", ".", {"script": 'ExtResource("ambient")'})
S.node("Regions", "Node", ".", {"script": 'ExtResource("region_manager")'})
S.node("Weather", "Node3D", ".", {"script": 'ExtResource("weather_system")'})
S.node("NightDirector", "Node", ".", {"script": 'ExtResource("night_director")'})

# garden: 2 x 2 plots (placeholder crop plots)
S.node("Garden", "Node3D", ".")
for i, (x, z) in enumerate([(8.6, 9.0), (10.0, 9.0), (8.6, 10.4), (10.0, 10.4), (11.4, 9.0), (11.4, 10.4), (8.6, 11.8), (10.0, 11.8), (11.4, 11.8)]):
    S.node(f"Plot{i+1:02d}", "Node3D", "Garden", {"position": vec((x, 0, z)), "script": 'ExtResource("farm_plot")',
                                                  "object_id": f'&"farm.garden.plot.{i+1:02d}"'})

# well (water source) and storage chest in the barn
S.node("Well", "Node3D", "Props", {"position": "Vector3(6.2, 0, 8.2)", "script": 'ExtResource("water_source")', "object_id": '&"farm.garden.well"'})
well_mesh = S.sub("well_mesh", "CylinderMesh", "top_radius = 0.55\nbottom_radius = 0.6\nheight = 0.9\nradial_segments = 8\nrings = 1")
S.node("Ring", "MeshInstance3D", "Props/Well", {"position": "Vector3(0, 0.45, 0)", "mesh": f'SubResource("{well_mesh}")', "surface_material_override/0": 'SubResource("M_STONE")'})
S.node("BarnChest", "Node3D", "Props", {"position": "Vector3(-19.2, 0, -5.4)", "script": 'ExtResource("storage_chest")', "object_id": '&"farm.barn.chest"'})
chest_mesh = S.sub("chest_mesh", "BoxMesh", "size = Vector3(1.1, 0.8, 0.7)")
S.node("Mesh", "MeshInstance3D", "Props/BarnChest", {"position": "Vector3(0, 0.4, 0)", "mesh": f'SubResource("{chest_mesh}")', "surface_material_override/0": 'SubResource("M_WOOD")'})

# ------------------------------------------------------------ forest (deterministic)
variants = {}
for tag, k in (("S", 0.8), ("M", 1.0), ("L", 1.25)):
    trunk_h = 2.2 * k
    variants[tag] = (
        S.sub(f"trunk_shape{tag}", "CylinderShape3D", f"radius = {0.25 * k:.3f}\nheight = {trunk_h:.3f}"),
        S.sub(f"trunk_mesh{tag}", "CylinderMesh", f"top_radius = {0.2 * k:.3f}\nbottom_radius = {0.26 * k:.3f}\nheight = {trunk_h:.3f}\nradial_segments = 6\nrings = 1"),
        S.sub(f"crown_mesh{tag}", "CylinderMesh", f"top_radius = 0.0\nbottom_radius = {1.4 * k:.3f}\nheight = {3.4 * k:.3f}\nradial_segments = 6\nrings = 1"),
        trunk_h, 3.4 * k)

rnd = random.Random(1989)
placed = []


def allowed(x, z):
    if abs(x) < 31 and -25 < z < 40:
        return False  # farmyard, house, barn
    if 24 < z < 36:
        return False  # road
    return all((x - px) ** 2 + (z - pz) ** 2 > 3.4 ** 2 for px, pz in placed)


tries = 0
while len(placed) < 110 and tries < 20000:
    tries += 1
    x, z = rnd.uniform(-95, 95), rnd.uniform(-95, 60)
    if allowed(x, z):
        placed.append((x, z))
        tag = rnd.choice("SMMLL")
        sh, trunk, crown, th, ch = variants[tag]
        n = f"Tree{len(placed):03d}"
        S.node(n, "StaticBody3D", "Forest", {"position": vec((x, 0, z)), "collision_layer": 1, "collision_mask": 0})
        S.node("Shape", "CollisionShape3D", f"Forest/{n}", {"position": f"Vector3(0, {th / 2:.3f}, 0)", "shape": f'SubResource("{sh}")'})
        S.node("Trunk", "MeshInstance3D", f"Forest/{n}", {"position": f"Vector3(0, {th / 2:.3f}, 0)", "mesh": f'SubResource("{trunk}")', "surface_material_override/0": 'SubResource("M_TRUNK")'})
        S.node("Crown", "MeshInstance3D", f"Forest/{n}", {"position": f"Vector3(0, {th * 0.55 + ch / 2:.3f}, 0)", "mesh": f'SubResource("{crown}")', "surface_material_override/0": 'SubResource("M_LEAVES")'})

# ------------------------------------------------------------ markers (tests)
marker("PlayerSpawn", (0, 0.05, 26), 0)
for i, p_ in enumerate([(-27, 0.05, 36), (27, 0.05, 36), (28, 0.05, -18)]):
    marker(f"NightSpawn{i+1:02d}", p_)
for i, p_ in enumerate([(-8, 0.05, 20), (8, 0.05, 20), (12, 0.05, 28), (-12, 0.05, 28), (0, 0.05, 12)]):
    marker(f"Patrol{i+1:02d}", p_)
marker("HouseDoorApproach", (0, 0.05, 1.2), 0)
marker("HouseBackInside", (2.5, FLOOR + 0.05, -6.2), 0)
marker("HouseCenter", (0, FLOOR + 0.05, -4.0), 0)
marker("BarnLeftApproach", (-16.9, 0.05, 1.2), 0)
marker("BarnRightApproach", (-15.1, 0.05, 1.2), 0)
marker("GardenApproach", (8.6, 0.05, 7.4), 180)
marker("Log01Approach", (-24, 0.05, -12.5), 0)
marker("Scrap01Approach", (-12.5, 0.05, -11.5), 0)

open(sys.argv[1], "w").write(S.text())
print("farm nodes:", len(S.nodes), "subs:", len(S.subs), "trees:", len(placed))

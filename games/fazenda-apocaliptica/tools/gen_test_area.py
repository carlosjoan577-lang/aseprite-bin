"""Generates scenes/world/test_area.tscn (V001.1 greybox test area). Placeholder geometry only.
Usage: python3 tools/gen_test_area.py scenes/world/test_area.tscn
Markers (Marker3D) are used by tests/integration to place the player; keep their names stable."""
import math, sys

out = []
subs = []     # sub_resources
nodes = []    # nodes
box_ids = {}

def fmt(v):
    return ", ".join(f"{x:.5g}" for x in v)

def box_shape(size):
    key = ("s",) + tuple(size)
    if key not in box_ids:
        box_ids[key] = f"BoxShape3D_{len(box_ids)}"
        subs.append(f'[sub_resource type="BoxShape3D" id="{box_ids[key]}"]\nsize = Vector3({fmt(size)})\n')
    return box_ids[key]

def box_mesh(size):
    key = ("m",) + tuple(size)
    if key not in box_ids:
        box_ids[key] = f"BoxMesh_{len(box_ids)}"
        subs.append(f'[sub_resource type="BoxMesh" id="{box_ids[key]}"]\nmaterial = SubResource("{{mat}}")\nsize = Vector3({fmt(size)})\n')
    return box_ids[key]

def static_box(name, size, pos, rot_deg=(0, 0, 0), mat="MAT_STONE"):
    rot = tuple(math.radians(a) for a in rot_deg)
    sid, mid = box_shape(size), box_mesh(size)
    nodes.append(f'[node name="{name}" type="StaticBody3D" parent="Geometry"]\nposition = Vector3({fmt(pos)})\nrotation = Vector3({fmt(rot)})\ncollision_layer = 1\ncollision_mask = 0\n')
    nodes.append(f'[node name="Shape" type="CollisionShape3D" parent="Geometry/{name}"]\nshape = SubResource("{sid}")\n')
    nodes.append(f'[node name="Mesh" type="MeshInstance3D" parent="Geometry/{name}"]\nmesh = SubResource("{mid}")\nsurface_material_override/0 = SubResource("{mat}")\n')

def marker(name, pos, yaw_deg=0):
    nodes.append(f'[node name="{name}" type="Marker3D" parent="."]\nposition = Vector3({fmt(pos)})\nrotation = Vector3(0, {math.radians(yaw_deg):.5g}, 0)\n')

def lamp(name, x, z, color):
    nodes.append(f'[node name="{name}" type="Node3D" parent="Props"]\nposition = Vector3({x}, 0, {z})\n')
    nodes.append(f'[node name="Pole" type="MeshInstance3D" parent="Props/{name}"]\nposition = Vector3(0, 1.4, 0)\nmesh = SubResource("CylinderMesh_pole")\nsurface_material_override/0 = SubResource("MAT_WOOD")\n')
    nodes.append(f'[node name="Bulb" type="MeshInstance3D" parent="Props/{name}"]\nposition = Vector3(0, 2.9, 0)\nmesh = SubResource("SphereMesh_bulb")\nsurface_material_override/0 = SubResource("MAT_BULB")\n')
    nodes.append(f'[node name="Light" type="OmniLight3D" parent="Props/{name}"]\nposition = Vector3(0, 2.9, 0)\nlight_color = Color({color})\nlight_energy = 2.2\nomni_range = 11.0\nshadow_enabled = true\n')

# --- fixed sub-resources ---
subs.append('[sub_resource type="CylinderMesh" id="CylinderMesh_pole"]\ntop_radius = 0.06\nbottom_radius = 0.08\nheight = 2.8\nradial_segments = 8\nrings = 1\n')
subs.append('[sub_resource type="SphereMesh" id="SphereMesh_bulb"]\nradius = 0.16\nheight = 0.32\nradial_segments = 8\nrings = 4\n')
def material(mid, tint):
    subs.append(f'[sub_resource type="StandardMaterial3D" id="{mid}"]\nalbedo_color = Color({tint})\nalbedo_texture = ExtResource("1_grid")\ntexture_filter = 2\nroughness = 1.0\nuv1_triplanar = true\nuv1_world_triplanar = true\n')
material("MAT_GROUND", "0.42, 0.45, 0.33, 1")
material("MAT_STONE", "0.62, 0.6, 0.58, 1")
material("MAT_WOOD", "0.55, 0.38, 0.24, 1")
material("MAT_RED", "0.72, 0.28, 0.2, 1")
subs.append('[sub_resource type="StandardMaterial3D" id="MAT_BULB"]\nalbedo_color = Color(1, 0.85, 0.55, 1)\nemission_enabled = true\nemission = Color(1, 0.75, 0.35, 1)\nemission_energy_multiplier = 3.0\n')
subs.append('[sub_resource type="ProceduralSkyMaterial" id="Sky_dusk"]\nsky_top_color = Color(0.16, 0.17, 0.3, 1)\nsky_horizon_color = Color(0.85, 0.5, 0.3, 1)\nsky_curve = 0.18\nground_bottom_color = Color(0.1, 0.09, 0.08, 1)\nground_horizon_color = Color(0.55, 0.38, 0.28, 1)\nsun_angle_max = 25.0\n')
subs.append('[sub_resource type="Sky" id="Sky_main"]\nsky_material = SubResource("Sky_dusk")\n')
subs.append('[sub_resource type="Environment" id="Env_main"]\nbackground_mode = 2\nsky = SubResource("Sky_main")\nambient_light_source = 3\nambient_light_color = Color(0.45, 0.42, 0.5, 1)\nambient_light_energy = 0.7\ntonemap_mode = 2\nfog_enabled = true\nfog_light_color = Color(0.62, 0.45, 0.38, 1)\nfog_density = 0.006\n')

# --- scene nodes ---
nodes.append('[node name="TestArea" type="Node3D"]\n')
nodes.append('[node name="WorldEnvironment" type="WorldEnvironment" parent="."]\nenvironment = SubResource("Env_main")\n')
nodes.append(f'[node name="Sun" type="DirectionalLight3D" parent="."]\ntransform = Transform3D(0.8660254, -0.2113249, 0.4553, 0, 0.9063, 0.4226, -0.5, -0.366, 0.7849, 0, 8, 0)\nlight_color = Color(1, 0.72, 0.5, 1)\nlight_energy = 1.15\nshadow_enabled = true\ndirectional_shadow_max_distance = 70.0\n')
nodes.append('[node name="Geometry" type="Node3D" parent="."]\n')
nodes.append('[node name="Props" type="Node3D" parent="."]\n')

# Ground: top surface at y = 0
static_box("Ground", (120, 1, 120), (0, -0.5, 0), mat="MAT_GROUND")
# Wall that blocks a straight walk from the spawn (faces at z=-5.8 and -6.2)
static_box("Wall", (6, 3, 0.4), (0, 1.5, -6), mat="MAT_STONE")
static_box("WallLeft", (0.4, 3, 6), (-3.2, 1.5, -3), mat="MAT_STONE")
# Crates
static_box("Crate1", (1, 1, 1), (3, 0.5, 2), mat="MAT_WOOD")
static_box("Crate2", (2, 2, 2), (-4, 1, 3), mat="MAT_WOOD")
static_box("Crate3", (1, 1, 1), (-4, 2.5, 3), mat="MAT_RED")
# Platform 0.9 m high: reachable by jumping (apex ~1.2 m)
static_box("Platform", (3, 0.9, 3), (7, 0.45, -1), mat="MAT_STONE")
# Pillars at distance (scale / shadow reading)
for i, (x, z) in enumerate([(12, 6), (14, 0), (13, -8), (-12, 8), (-14, -4)]):
    static_box(f"Pillar{i+1}", (0.8, 4, 0.8), (x, 2, z), mat="MAT_STONE")
# Walkable ramp, 25 deg, rises towards -Z. Local box (3 x 0.2 x 5).
th = math.radians(25)
half = 2.5
static_box("Ramp25", (3, 0.2, 5), (-9, half * math.sin(th) - 0.12, -6), (25, 0, 0), mat="MAT_WOOD")
# Steep slope, 55 deg (> floor_max_angle 45 deg): must NOT be climbable
static_box("Steep55", (3, 0.2, 3), (-14, 1.5 * math.sin(math.radians(55)) - 0.12, -6), (55, 0, 0), mat="MAT_RED")

# Stairs: 6 steps, riser 0.18 m, tread 0.3 m, rising towards -Z from z=-12, then a landing (steps must be climbed automatically)
for i in range(6):
    h = 0.18 * (i + 1)
    static_box(f"Stair{i+1}", (2, h, 0.3), (3, h / 2, -12.15 - 0.3 * i), mat="MAT_WOOD")
static_box("StairLanding", (2, 1.08, 2), (3, 0.54, -14.95), mat="MAT_STONE")

lamp("Lamp1", 4, 6, "1, 0.78, 0.45, 1")
lamp("Lamp2", -7, 1, "1, 0.7, 0.4, 1")
lamp("Lamp3", 9, -6, "1, 0.75, 0.45, 1")

# Markers for tests (-Z is forward; yaw 0 faces -Z)
marker("PlayerSpawn", (0, 0.05, 8), 0)
marker("RampStart", (-9, 0.05, -1.0), 0)
marker("PlatformApproach", (7, 0.05, 4), 0)
marker("StairsStart", (3, 0.05, -9.5), 0)

header = '[gd_scene load_steps=%d format=3]\n\n[ext_resource type="Texture2D" path="res://assets/textures/placeholder_grid.png" id="1_grid"]\n\n' % (len(subs) + 2)
body = "\n".join(s.replace("{mat}", "MAT_STONE") if "{mat}" in s else s for s in subs)
# Box meshes use their own material: rewrite so the mesh shares the node material only through override
print_out = header + body + "\n" + "\n".join(nodes)
open(sys.argv[1], "w").write(print_out)

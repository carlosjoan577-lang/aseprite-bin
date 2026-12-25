"""Writes the region scenes (scenes/regions/*.tscn) and resources/world/regions.tres. Usage (from tools/): python3 gen_regions.py ..
Region scenes use local coordinates around their own origin; RegionManager places them at the region centre."""
import random
import sys
from worldkit import Kit
from tscn import vec

root = sys.argv[1]
ITEMS = ["ration", "plank", "scrap_metal", "fuel_can", "repair_kit", "potato_seed", "wheat_seed", "tomato_seed", "compost", "wood_log", "stone", "corn_seed"]
GROUND = (160, 1, 160)

# id, name, centre (world), size, danger, blurb
REGIONS = [
    ("farm", "Fazenda", (0, 0, 5), (100, 90), 0, "Casa, celeiro e horta. O único lugar onde a luz ainda funciona."),
    ("village", "Vila Abandonada", (190, 0, 30), (110, 70), 1, "Casas vazias ao longo da estrada. Alguém saiu com pressa."),
    ("depot", "Depósito Industrial", (-190, 0, 30), (100, 70), 2, "Galpões e silos. Sucata e combustível, e sombras entre os contêineres."),
    ("marsh", "Pântano", (0, 0, -190), (120, 110), 2, "Água parada, árvores mortas e um barraco no meio do nada."),
]
POIS = {  # region -> [(name, local x, local z)] (farm is local to its own centre (0, 5))
    "farm": [("Casa da fazenda", 0, -9), ("Celeiro", -16, -7), ("Horta", 9, 6), ("Poço", 6, 3)],
    "village": [("Igreja", 45, -18), ("Casa da padaria", -45, -16), ("Praça do poço", 0, 0)],
    "depot": [("Armazém", -20, -14), ("Silo", 25, -16), ("Pátio dos contêineres", 0, 18)],
    "marsh": [("Barraco do pescador", 0, 0), ("Trilha morta", 0, 40), ("Lagoa escura", -30, -25)],
}


def village():
    k = Kit(ITEMS)
    S = k.S
    S.node("Village", "Node3D")
    for g in ("Terrain", "Buildings", "Pickups", "Props", "Forest"):
        S.node(g, "Node3D", ".")
    k.box("Terrain", "Ground", GROUND, (0, -0.5, 0), "M_GROUND")
    k.box("Terrain", "Road", (160, 0.06, 6), (0, 0.0, 0), "M_ROAD", collide=False)
    houses = [(-45, -16, "s"), (-15, -16, "s"), (20, -16, "s"), (-35, 16, "n"), (-5, 16, "n"), (28, 16, "n")]
    for i, (x, z, door) in enumerate(houses):
        k.house("Buildings", f"House{i+1}", x, z, 9, 7, door)
    # church
    k.house("Buildings", "Church", 45, -18, 10, 14, "s", mat_wall="M_STONE", h=4.4)
    k.box("Buildings", "Tower", (4, 11, 4), (45, 5.5, -26), "M_STONE")
    S.node("WellRing", "Node3D", "Props", {"position": "Vector3(0, 0, 0)"})
    k.box("Props", "WellBase", (2.4, 0.9, 2.4), (0, 0.45, 6), "M_STONE")
    k.box("Props", "WagonWreck", (3.2, 0.9, 1.4), (-25, 0.45, 4), "M_WOOD", rot_deg=(0, 12, 4))
    loot = [("ration", (-45, -17), 1), ("plank", (-45.8, -14.8), 3), ("scrap_metal", (-15, -17), 2), ("ration", (-14, -14.5), 1),
            ("potato_seed", (20, -17), 3), ("fuel_can", (21, -14.6), 1), ("wood_log", (-35, 17), 2), ("compost", (-34, 14.5), 2),
            ("ration", (-5, 17), 1), ("scrap_metal", (-4, 14.5), 3), ("wheat_seed", (28, 17), 3), ("plank", (29, 14.8), 4),
            ("repair_kit", (45, -19), 1), ("ration", (44, -14), 2), ("scrap_metal", (-60, 8), 2), ("stone", (10, -6), 3)]
    for i, (it, (x, z), n) in enumerate(loot):
        k.pickup("Pickups", f"Loot{i+1:02d}", it, (x, 0.12, z) if abs(z) > 10 else (x, 0, z), "M_METAL" if it in ("scrap_metal", "fuel_can", "repair_kit") else "M_WOOD", f"village.pickup.{i+1:02d}", amount=n)
    k.note("Buildings", "Note1", (-44, 1.0, -17.5), "village.note.baker", "Ler bilhete", "Bilhete na bancada: Fechei a padaria. Quem ficou diz que escuta passos no telhado quando a lua some. Levei o fermento e o cachorro.")
    k.note("Buildings", "Note2", (28, 1.0, 17.5), "village.note.window", "Ler diário", "Diário: dia 9. A luz afasta eles, mas o gerador da igreja secou. Se alguém ler isto: há combustível na casa do lado leste.")
    k.note("Buildings", "Note3", (45, 1.0, -22), "village.note.church", "Ler recado", "Recado no altar: Não toquem o sino. Eles respondem ao sino.")
    rng = random.Random(7)
    k.trees("Forest", 36, rng, (-78, 78, -78, 78), lambda x, z: abs(z) < 28, seed_tag="V")
    return k


def depot():
    k = Kit(ITEMS)
    S = k.S
    S.node("Depot", "Node3D")
    for g in ("Terrain", "Buildings", "Pickups", "Props", "Forest"):
        S.node(g, "Node3D", ".")
    gmat = k.tint("M_GROUND", (0.8, 0.75, 0.7), "depot")
    k.box("Terrain", "Ground", GROUND, (0, -0.5, 0), gmat)
    k.box("Terrain", "Road", (160, 0.06, 6), (0, 0.0, 0), "M_ROAD", collide=False)
    k.box("Terrain", "Yard", (60, 0.04, 36), (0, 0.0, 20), "M_STONE", collide=False)
    k.house("Buildings", "Warehouse", -20, -14, 22, 14, "s", mat_wall="M_METAL", mat_roof="M_METAL", h=5.0)
    S.node("Silo", "StaticBody3D", "Buildings", {"position": "Vector3(25, 0, -16)", "collision_layer": 1, "collision_mask": 0})
    silo_shape = S.sub("silo_s", "CylinderShape3D", "radius = 3.0\nheight = 12.0")
    silo_mesh = S.sub("silo_m", "CylinderMesh", "top_radius = 3.0\nbottom_radius = 3.0\nheight = 12.0\nradial_segments = 10\nrings = 1")
    S.node("Shape", "CollisionShape3D", "Buildings/Silo", {"position": "Vector3(0, 6, 0)", "shape": f'SubResource("{silo_shape}")'})
    S.node("Mesh", "MeshInstance3D", "Buildings/Silo", {"position": "Vector3(0, 6, 0)", "mesh": f'SubResource("{silo_mesh}")', "surface_material_override/0": 'SubResource("M_METAL")'})
    for i, (x, z, yaw) in enumerate([(-12, 14, 0), (-4, 20, 8), (8, 16, -6), (16, 24, 0), (-18, 24, 4)]):
        k.box("Props", f"Container{i+1}", (6.0, 2.6, 2.4), (x, 1.3, z), k.tint("M_METAL", (0.7 + 0.1 * i, 0.55, 0.5), f"c{i}"), rot_deg=(0, yaw, 0))
    loot = [("scrap_metal", (-26, -12), 3), ("scrap_metal", (-24, -16), 3), ("fuel_can", (-14, -13), 1), ("fuel_can", (-12.5, -16), 1),
            ("repair_kit", (-20, -17), 1), ("plank", (-28, -16), 4), ("scrap_metal", (0, 22), 3), ("fuel_can", (4, 18), 1),
            ("ration", (-8, 16.5), 2), ("scrap_metal", (12, 20), 2), ("stone", (30, -8), 4), ("plank", (-16, 28), 3),
            ("fuel_can", (22, -10), 1), ("scrap_metal", (34, 6), 2), ("ration", (-34, 6), 1), ("scrap_metal", (-40, -2), 3)]
    for i, (it, (x, z), n) in enumerate(loot):
        k.pickup("Pickups", f"Loot{i+1:02d}", it, (x, 0, z), "M_METAL", f"depot.pickup.{i+1:02d}", amount=n)
    k.note("Buildings", "Note1", (-19, 1.0, -17.5), "depot.note.shift", "Ler registro", "Registro de turno: gerador 2 ligado às 22h, luzes do pátio acesas. Nada se aproxima do pátio. Nada. Mantenha a luz.")
    k.note("Props", "Note2", (0, 1.0, 20), "depot.note.container", "Ler etiqueta", "Etiqueta riscada: CARGA RETIDA. NÃO ABRIR. (Alguém abriu.)")
    rng = random.Random(11)
    k.trees("Forest", 24, rng, (-78, 78, -78, 78), lambda x, z: abs(z) < 30 or abs(x) < 50 and z > -30, seed_tag="D")
    return k


def marsh():
    k = Kit(ITEMS)
    S = k.S
    S.node("Marsh", "Node3D")
    for g in ("Terrain", "Buildings", "Pickups", "Props", "Forest"):
        S.node(g, "Node3D", ".")
    gmat = k.tint("M_GROUND", (0.55, 0.7, 0.55), "marsh")
    k.box("Terrain", "Ground", GROUND, (0, -0.5, 0), gmat)
    k.box("Terrain", "Path", (4, 0.06, 80), (0, 0.0, 40), "M_ROAD", collide=False)
    water = k.tint("M_STONE", (0.18, 0.32, 0.36), "water")
    for i, (x, z, w, d) in enumerate([(-30, -25, 24, 16), (28, -30, 18, 12), (-12, 22, 14, 10), (34, 18, 12, 14)]):
        k.box("Terrain", f"Pond{i+1}", (w, 0.04, d), (x, 0.03, z), water, collide=False)
    k.house("Buildings", "Shack", 0, 0, 7, 5, "s", mat_wall="M_WOOD", mat_roof="M_WOOD", h=2.6)
    k.box("Props", "Dock", (2.4, 0.2, 8), (0, 0.1, -9), "M_WOOD")
    loot = [("tomato_seed", (1, 0), 3), ("compost", (-2, -1), 3), ("ration", (2, 1), 2), ("wood_log", (-30, 4), 2), ("scrap_metal", (20, 4), 2),
            ("plank", (-3, 22), 3), ("stone", (14, -14), 3), ("wheat_seed", (-24, 12), 3), ("fuel_can", (30, 2), 1)]
    for i, (it, (x, z), n) in enumerate(loot):
        k.pickup("Pickups", f"Loot{i+1:02d}", it, (x, 0.2 if abs(x) < 3 and abs(z) < 3 else 0, z), "M_WOOD", f"marsh.pickup.{i+1:02d}", amount=n)
    k.note("Buildings", "Note1", (-2.5, 1.0, -2.2), "marsh.note.fisher", "Ler caderno", "Caderno do pescador: a água sobe quando eles estão perto. Não entre na lagoa escura. Eu entrei.")
    k.note("Props", "Note2", (0, 1.0, -12), "marsh.note.dock", "Ler placa", "Placa na ponta do cais: PESCA PROIBIDA. Alguém acrescentou: ELES ESCUTAM O ANZOL.")
    rng = random.Random(23)
    k.trees("Forest", 70, rng, (-72, 72, -72, 72), lambda x, z: abs(x) < 3 and z > 0 or (abs(x) < 9 and abs(z) < 9), dead=True, seed_tag="M")
    return k


for name, fn, fname in (("Village", village, "village"), ("Depot", depot, "depot"), ("Marsh", marsh, "marsh")):
    k = fn()
    open(f"{root}/scenes/regions/{fname}.tscn", "w").write(k.S.text())

# region definitions
exts = ['[ext_resource type="Script" path="res://scripts/world/region_def.gd" id="def"]', '[ext_resource type="Script" path="res://scripts/world/region_book.gd" id="book"]']
subs = []
for rid, name, c, size, danger, blurb in REGIONS:
    scene_line = ""
    if rid != "farm":
        exts.append(f'[ext_resource type="PackedScene" path="res://scenes/regions/{rid}.tscn" id="scene_{rid}"]')
        scene_line = f'scene = ExtResource("scene_{rid}")\n'
    pois = POIS[rid]
    names = ", ".join(f'"{p[0]}"' for p in pois)
    pos = ", ".join(f"{c[0] + p[1]}, 0, {c[2] + p[2]}" for p in pois)
    subs.append(f'[sub_resource type="Resource" id="R_{rid}"]\nscript = ExtResource("def")\nid = &"{rid}"\ndisplay_name = "{name}"\n{scene_line}'
                f'center = Vector3({c[0]}, {c[1]}, {c[2]})\nsize = Vector2({size[0]}, {size[1]})\ndanger = {danger}\nblurb = "{blurb}"\n'
                f'poi_names = PackedStringArray({names})\npoi_positions = PackedVector3Array({pos})\n')
open(f"{root}/resources/world/regions.tres", "w").write(
    f'[gd_resource type="Resource" script_class="RegionBook" load_steps={len(exts) + len(subs) + 1} format=3]\n\n' + "\n".join(exts) + "\n\n" + "\n".join(subs) +
    '\n[resource]\nscript = ExtResource("book")\nregions = Array[ExtResource("def")]([' + ", ".join(f'SubResource("R_{r[0]}")' for r in REGIONS) + '])\n')
print("regions written")

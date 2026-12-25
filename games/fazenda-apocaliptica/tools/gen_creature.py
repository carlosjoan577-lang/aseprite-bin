"""Writes scenes/creatures/errante.tscn and resources/creatures/errante.tres (placeholder greybox silhouette:
tall, thin, long arms, small head with a bar of eyes whose colour shows the state).
Usage (from tools/): python3 gen_creature.py .."""
import sys
from tscn import Scn, vec

root = sys.argv[1]
GRID = "res://assets/textures/placeholder_grid.png"
s = Scn()
s.ext("Script", "res://scripts/creatures/errante.gd", "main")
s.ext("Resource", "res://resources/creatures/errante.tres", "cfg")
s.ext("Texture2D", GRID, "grid")
s.named_sub("M_Skin", "StandardMaterial3D", 'albedo_color = Color(0.16, 0.15, 0.17, 1)\nalbedo_texture = ExtResource("grid")\ntexture_filter = 2\nroughness = 1.0\nuv1_triplanar = true\nuv1_world_triplanar = true')
cap = s.sub("cap", "CapsuleShape3D", "radius = 0.38\nheight = 1.9")
s.node("Errante", "CharacterBody3D", None, {"collision_layer": 8, "collision_mask": 3, "script": 'ExtResource("main")', "config": 'ExtResource("cfg")', "floor_snap_length": 0.4})
s.node("Shape", "CollisionShape3D", ".", {"position": "Vector3(0, 0.95, 0)", "shape": f'SubResource("{cap}")'})
s.node("Model", "Node3D", ".")


def box(name, pos, size, rot=None, eyes=False):
    m = s.sub(("m",) + size, "BoxMesh", f"size = {vec(size)}")
    props = {"position": vec(pos), "mesh": f'SubResource("{m}")'}
    if not eyes:
        props["surface_material_override/0"] = 'SubResource("M_Skin")'
    if rot:
        props["rotation_degrees"] = vec(rot)
    s.node(name, "MeshInstance3D", "Model", props)


box("LegL", (-0.14, 0.45, 0.0), (0.16, 0.9, 0.18))
box("LegR", (0.14, 0.45, 0.0), (0.16, 0.9, 0.18))
box("Torso", (0.0, 1.25, 0.0), (0.5, 0.75, 0.28), rot=(8, 0, 0))
box("ArmL", (-0.42, 1.05, -0.08), (0.12, 1.1, 0.12), rot=(-10, 0, 6))
box("ArmR", (0.42, 1.05, -0.08), (0.12, 1.1, 0.12), rot=(-10, 0, -6))
box("Head", (0.0, 1.85, -0.1), (0.24, 0.28, 0.24))
box("Eyes", (0.0, 1.88, -0.23), (0.2, 0.05, 0.03), eyes=True)
open(f"{root}/scenes/creatures/errante.tscn", "w").write(s.text())
open(f"{root}/resources/creatures/errante.tres", "w").write(
    '[gd_resource type="Resource" script_class="CreatureConfig" load_steps=2 format=3]\n\n'
    '[ext_resource type="Script" path="res://scripts/creatures/creature_config.gd" id="1"]\n\n'
    '[resource]\nscript = ExtResource("1")\n')

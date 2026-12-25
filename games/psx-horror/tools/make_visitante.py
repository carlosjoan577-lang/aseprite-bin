"""Builds 'Visitante' (low-poly PSX creature): mesh, armature, walk/idle actions -> GLB.
Run: python make_visitante.py <out.glb> [preview_dir]
Axes: Blender Z-up, character faces -Y. Units: meters. Height ~2.05 m.
"""
import math, sys, os
import bpy, bmesh
from mathutils import Vector, Matrix, Euler

OUT = sys.argv[1]
PREV = sys.argv[2] if len(sys.argv) > 2 else None

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene

def mat(name, rgb, rough=0.9):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    b = m.node_tree.nodes["Principled BSDF"]
    b.inputs["Base Color"].default_value = (*rgb, 1)
    b.inputs["Roughness"].default_value = rough
    return m

M_SKIN = mat("skin", (0.50, 0.49, 0.46))
M_DRESS = mat("dress", (0.42, 0.05, 0.06))
M_DARK = mat("dark", (0.01, 0.005, 0.005))
M_HAIR = mat("hair", (0.03, 0.025, 0.025))
M_EYE = mat("eye", (0.95, 0.9, 0.55))
MATS = [M_SKIN, M_DRESS, M_DARK, M_HAIR, M_EYE]
SKIN, DRESS, DARK, HAIR, EYE = range(5)

def loft(bm, pts, radii, sides=6, mat_idx=0, squash=(1.0, 1.0), cap_start=True, cap_end=True, bone_of=None):
    """Lofted tube along polyline pts (Vectors) with per-point radius (float or (rx, ry))."""
    rings = []
    n = len(pts)
    for i, p in enumerate(pts):
        t = (pts[min(i + 1, n - 1)] - pts[max(i - 1, 0)]).normalized()
        up = Vector((0, 1, 0)) if abs(t.y) < 0.9 else Vector((1, 0, 0))
        a = t.cross(up).normalized()
        b = t.cross(a).normalized()
        r = radii[i]
        rx, ry = (r, r) if isinstance(r, (int, float)) else r
        ring = []
        for k in range(sides):
            ang = 2 * math.pi * k / sides + math.pi / sides
            v = p + a * (math.cos(ang) * rx * squash[0]) + b * (math.sin(ang) * ry * squash[1])
            ring.append(bm.verts.new(v))
        rings.append(ring)
    faces = []
    for i in range(n - 1):
        for k in range(sides):
            f = bm.faces.new((rings[i][k], rings[i][(k + 1) % sides], rings[i + 1][(k + 1) % sides], rings[i + 1][k]))
            f.material_index = mat_idx
            faces.append(f)
    if cap_start:
        f = bm.faces.new(list(reversed(rings[0]))); f.material_index = mat_idx; faces.append(f)
    if cap_end:
        f = bm.faces.new(rings[-1]); f.material_index = mat_idx; faces.append(f)
    return rings, faces

V = Vector
bm = bmesh.new()

# --- torso: hips -> chest, dress flares at hips ---
torso_pts = [V((0, 0.02, 0.62)), V((0, 0.02, 0.82)), V((0, 0.0, 0.98)), V((0, -0.03, 1.22)), V((0, -0.06, 1.42)), V((0, -0.08, 1.54))]
torso_r = [(0.30, 0.20), (0.22, 0.15), (0.15, 0.11), (0.17, 0.11), (0.19, 0.12), (0.14, 0.10)]
rings, faces = loft(bm, torso_pts, torso_r, sides=8, mat_idx=DRESS)
for f in faces:   # upper chest rings use skin (bare, ribbed grey torso above the dress)
    zc = f.calc_center_median().z
    if zc > 1.30:
        f.material_index = SKIN

# --- neck + head (elongated, forward-hunched) ---
loft(bm, [V((0, -0.08, 1.54)), V((0, -0.12, 1.70))], [0.065, 0.055], sides=6, mat_idx=SKIN)
head_c = V((0, -0.16, 1.88))
head_r = [(0.0, 0.0)]
hv = []
hs = bmesh.ops.create_uvsphere(bm, u_segments=14, v_segments=10, radius=1.0)
for v in hs["verts"]:
    v.co = V((v.co.x * 0.125, v.co.y * 0.14, v.co.z * 0.21)) + head_c
for f in {f for v in hs["verts"] for f in v.link_faces}:
    f.material_index = SKIN
# eye sockets / mouth: inset front faces (front = -Y)
bm.faces.ensure_lookup_table()
head_faces = [f for f in bm.faces if all((v.co - head_c).length < 0.25 for v in f.verts)]
front = [f for f in head_faces if f.calc_center_median().y < head_c.y - 0.07]
eyes, mouth = [], []
for f in front:
    c = f.calc_center_median() - head_c
    if 0.0 < c.z < 0.10 and abs(c.x) > 0.035 and abs(c.x) < 0.11:
        eyes.append(f)
    elif -0.15 < c.z < -0.04 and abs(c.x) < 0.06:
        mouth.append(f)
res = bmesh.ops.inset_individual(bm, faces=eyes + mouth, thickness=0.01, depth=-0.012)
for f in eyes:
    f.material_index = EYE
for f in mouth:
    f.material_index = DARK
for f in res["faces"] if "faces" in res else []:
    pass
# hollow dark rim around eyes comes from the inset side walls
for f in bm.faces:
    if f.material_index == SKIN and any(v.co.y < head_c.y - 0.09 for v in f.verts):
        # walls adjacent to eye/mouth faces
        if any(n.material_index in (EYE, DARK) for e in f.edges for n in e.link_faces if n is not f):
            f.material_index = DARK

# --- long black hair strands from the crown ---
import random
rnd = random.Random(7)
for i in range(11):
    a = 2 * math.pi * i / 11
    base = head_c + V((math.cos(a) * 0.09, math.sin(a) * 0.09 + 0.02, 0.12))
    drop = 0.55 + rnd.random() * 0.45
    pts = [base, base + V((math.cos(a) * 0.05, math.sin(a) * 0.06 + 0.02, -0.18)),
           base + V((math.cos(a) * 0.07, math.sin(a) * 0.08 + 0.05, -drop))]
    loft(bm, pts, [0.022, 0.018, 0.006], sides=4, mat_idx=HAIR)

# --- arms (left = +X) : very long, past the knees ---
def arm(side):
    s = side
    pts = [V((s * 0.20, -0.04, 1.50)), V((s * 0.30, -0.02, 1.38)), V((s * 0.34, 0.0, 1.05)),
           V((s * 0.34, -0.04, 0.78)), V((s * 0.33, -0.05, 0.50))]
    r = [0.058, 0.05, 0.036, 0.03, 0.026]
    loft(bm, pts, r, sides=6, mat_idx=SKIN)
    # three long fingers
    for j, off in enumerate((-0.03, 0.0, 0.03)):
        fp = V((s * 0.33 + off * 0.6, -0.05 + off, 0.54))
        loft(bm, [fp, fp + V((0, 0.0, -0.16)), fp + V((0, -0.02, -0.34))], [0.016, 0.011, 0.004], sides=4, mat_idx=SKIN)
arm(1); arm(-1)

# --- legs (digitigrade-ish: knee slightly forward, thin shins) ---
def leg(side):
    s = side
    pts = [V((s * 0.12, 0.02, 0.88)), V((s * 0.12, -0.04, 0.50)), V((s * 0.11, 0.03, 0.26)), V((s * 0.11, 0.0, 0.05))]
    r = [0.075, 0.05, 0.034, 0.03]
    loft(bm, pts, r, sides=6, mat_idx=SKIN)
    # foot: long flat wedge pointing forward (-Y)
    loft(bm, [V((s * 0.11, 0.04, 0.035)), V((s * 0.11, -0.12, 0.03)), V((s * 0.11, -0.24, 0.015))], [(0.035, 0.03), (0.032, 0.026), (0.012, 0.01)], sides=4, mat_idx=SKIN)
leg(1); leg(-1)

mesh = bpy.data.meshes.new("VisitanteMesh")
bm.normal_update()
bm.to_mesh(mesh)
bm.free()
for m in MATS:
    mesh.materials.append(m)
obj = bpy.data.objects.new("Visitante", mesh)
scene.collection.objects.link(obj)
for p in mesh.polygons:
    p.use_smooth = False   # flat shading = PS1 faceting

# --- armature ---
arm_data = bpy.data.armatures.new("VisitanteRig")
rig = bpy.data.objects.new("Rig", arm_data)
scene.collection.objects.link(rig)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode='EDIT')
eb = arm_data.edit_bones
def bone(name, head, tail, parent=None):
    b = eb.new(name)
    b.head, b.tail = head, tail
    if parent:
        b.parent = eb[parent]
    return b
bone("hips", V((0, 0.02, 0.88)), V((0, 0.02, 0.98)))
bone("spine", V((0, 0.02, 0.98)), V((0, -0.03, 1.22)), "hips")
bone("chest", V((0, -0.03, 1.22)), V((0, -0.08, 1.54)), "spine")
bone("neck", V((0, -0.08, 1.54)), V((0, -0.12, 1.72)), "chest")
bone("head", V((0, -0.12, 1.72)), V((0, -0.16, 2.10)), "neck")
for sd, sx in (("L", 1), ("R", -1)):
    bone(f"upper_arm.{sd}", V((sx * 0.20, -0.04, 1.50)), V((sx * 0.34, 0.0, 1.05)), "chest")
    bone(f"fore_arm.{sd}", V((sx * 0.34, 0.0, 1.05)), V((sx * 0.33, -0.05, 0.50)), f"upper_arm.{sd}")
    bone(f"hand.{sd}", V((sx * 0.33, -0.05, 0.50)), V((sx * 0.33, -0.07, 0.24)), f"fore_arm.{sd}")
    bone(f"thigh.{sd}", V((sx * 0.12, 0.02, 0.88)), V((sx * 0.12, -0.04, 0.50)), "hips")
    bone(f"shin.{sd}", V((sx * 0.12, -0.04, 0.50)), V((sx * 0.11, 0.0, 0.05)), f"thigh.{sd}")
    bone(f"foot.{sd}", V((sx * 0.11, 0.0, 0.05)), V((sx * 0.11, -0.24, 0.02)), f"shin.{sd}")
# hair rides on the head
bpy.ops.object.mode_set(mode='OBJECT')

# --- skin: automatic weights, then verify ---
bpy.ops.object.select_all(action='DESELECT')
obj.select_set(True)
rig.select_set(True)
bpy.context.view_layer.objects.active = rig
bpy.ops.object.parent_set(type='ARMATURE_AUTO')

unweighted = [v.index for v in obj.data.vertices if not any(g.weight > 0 for g in v.groups)]
print("VERTS", len(obj.data.vertices), "TRIS", sum(len(p.vertices) - 2 for p in obj.data.polygons), "UNWEIGHTED", len(unweighted))
# hair: bind rigidly to head (hair verts above z<... have material 3)
head_idx = obj.vertex_groups["head"].index
for p in obj.data.polygons:
    if p.material_index == HAIR:
        for vi in p.vertices:
            for g in obj.data.vertices[vi].groups:
                pass
if unweighted:
    from mathutils.kdtree import KDTree
    vs = obj.data.vertices
    kd = KDTree(len(vs))
    for v in vs:
        if v.index not in set(unweighted):
            kd.insert(v.co, v.index)
    kd.balance()
    uw = set(unweighted)
    kd2 = KDTree(len(vs) - len(uw)); n = 0
    for v in vs:
        if v.index not in uw:
            kd2.insert(v.co, v.index); n += 1
    kd2.balance()
    names = {g.index: g.name for g in obj.vertex_groups}
    for vi in unweighted:
        _, near, _ = kd2.find(vs[vi].co)
        for g in vs[near].groups:
            obj.vertex_groups[g.group].add([vi], g.weight, 'REPLACE')
for v in obj.data.vertices:
    tot = sum(g.weight for g in v.groups)
    for g in list(v.groups):
        obj.vertex_groups[g.group].add([v.index], min(1.0, g.weight / tot), 'REPLACE')
# --- actions ---
bpy.context.view_layer.objects.active = rig
bpy.ops.object.mode_set(mode='POSE')
pb = rig.pose.bones
for b in pb:
    b.rotation_mode = 'XYZ'

def key(frame, **rots):
    for name, (x, y, z) in rots.items():
        b = pb[name.replace("_L", ".L").replace("_R", ".R")]
        b.rotation_euler = Euler((math.radians(x), math.radians(y), math.radians(z)))
        b.keyframe_insert("rotation_euler", frame=frame)

def reset_pose():
    for b in pb:
        b.rotation_euler = Euler((0, 0, 0))
        b.location = (0, 0, 0)

def new_action(name):
    reset_pose()
    act = bpy.data.actions.new(name)
    rig.animation_data_create()
    rig.animation_data.action = act
    return act

# walk: 24 frames loop, stiff + uncanny (long stride, arms barely swing, head cocked)
walk = new_action("walk")
N = 24
for f in range(0, N + 1, 3):
    ph = 2 * math.pi * f / N
    sw = math.sin(ph)
    lift_l = max(0.0, math.sin(ph + math.pi / 2))
    lift_r = max(0.0, math.sin(ph - math.pi / 2))
    key(f + 1,
        hips=(0, 0, 4 * sw),
        spine=(6, 0, -5 * sw),
        chest=(4, 0, -4 * sw),
        neck=(-6, 0, 8),
        head=(-4, 0, 14 + 3 * sw),
        thigh_L=(34 * sw, 0, 0), shin_L=(-8 - 40 * lift_l, 0, 0), foot_L=(10 * lift_l, 0, 0),
        thigh_R=(-34 * sw, 0, 0), shin_R=(-8 - 40 * lift_r, 0, 0), foot_R=(10 * lift_r, 0, 0),
        upper_arm_L=(-14 * sw, 0, -6), fore_arm_L=(-8, 0, 0), hand_L=(6 * sw, 0, 0),
        upper_arm_R=(14 * sw, 0, 6), fore_arm_R=(-8, 0, 0), hand_R=(-6 * sw, 0, 0))
# hips bob via location
for f in range(0, N + 1, 3):
    ph = 2 * math.pi * f / N
    pb["hips"].location = (0, 0, -0.035 * abs(math.cos(ph)))
    pb["hips"].keyframe_insert("location", frame=f + 1)
walk.use_fake_user = True

idle = new_action("idle")
M = 48
for f in range(0, M + 1, 6):
    ph = 2 * math.pi * f / M
    s = math.sin(ph)
    key(f + 1,
        hips=(0, 0, 0),
        spine=(3 + 1.5 * s, 0, 0),
        chest=(2 + 2 * s, 0, 2 * math.sin(2 * ph)),
        neck=(-4, 0, 6 * math.sin(ph)),
        head=(-6, 0, 12 + 5 * math.sin(ph + 1.0)),
        upper_arm_L=(2 * s, 0, -8), fore_arm_L=(-6 - 2 * s, 0, 0), hand_L=(4 * math.sin(3 * ph), 0, 0),
        upper_arm_R=(-2 * s, 0, 8), fore_arm_R=(-6 + 2 * s, 0, 0), hand_R=(-4 * math.sin(3 * ph), 0, 0),
        thigh_L=(0, 0, 0), thigh_R=(0, 0, 0))
idle.use_fake_user = True
bpy.ops.object.mode_set(mode='OBJECT')

# linear/constant: set interpolation to CONSTANT-ish stepped feel handled in Godot (stepped sampling);
for act in (walk, idle):
    for fc in act.fcurves if hasattr(act, "fcurves") else []:
        for kp in fc.keyframe_points:
            kp.interpolation = 'LINEAR'
    scene.frame_start, scene.frame_end = 1, N + 1

# --- export ---
rig.animation_data.action = None
os.makedirs(os.path.dirname(os.path.abspath(OUT)), exist_ok=True)
bpy.ops.export_scene.gltf(filepath=OUT, export_format='GLB', export_animations=True,
                          export_animation_mode='ACTIONS', export_apply=False,
                          export_force_sampling=True, export_skins=True, export_yup=True)
print("EXPORTED", OUT, os.path.getsize(OUT))

# --- preview renders (Cycles CPU, low res) ---
if PREV:
    os.makedirs(PREV, exist_ok=True)
    scene.render.engine = 'CYCLES'
    scene.cycles.samples = 24
    scene.cycles.device = 'CPU'
    scene.render.resolution_x, scene.render.resolution_y = 360, 480
    world = bpy.data.worlds.new("w"); scene.world = world
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.05, 0.02, 0.02, 1)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam")); scene.collection.objects.link(cam)
    scene.camera = cam
    def light(name, loc, e, col):
        l = bpy.data.lights.new(name, 'AREA'); l.energy = e; l.color = col; l.size = 3
        o = bpy.data.objects.new(name, l); scene.collection.objects.link(o); o.location = loc
        d = (Vector((0, 0, 1.0)) - Vector(loc)); o.rotation_euler = d.to_track_quat('-Z', 'Y').to_euler()
    light("key", (-2.5, -3, 3), 400, (1.0, 0.45, 0.35))
    light("rim", (2.5, 3, 2.5), 250, (0.4, 0.5, 1.0))
    def shot(name, loc, target=(0, 0, 1.0)):
        cam.location = loc
        cam.rotation_euler = (Vector(target) - Vector(loc)).to_track_quat('-Z', 'Y').to_euler()
        cam.data.lens = 40
        scene.render.filepath = os.path.join(PREV, name + ".png")
        bpy.ops.render.render(write_still=True)
    rig.animation_data_create()
    rig.animation_data.action = walk
    scene.frame_set(1);  shot("walk_f01_front", (0, -5.2, 1.1))
    scene.frame_set(7);  shot("walk_f07_front", (0, -5.2, 1.1))
    scene.frame_set(7);  shot("walk_f07_side", (5.2, 0, 1.1))
    rig.animation_data.action = idle
    scene.frame_set(13); shot("idle_f13_34", (-3.6, -3.8, 1.3))
    shot("head_closeup", (-0.7, -1.3, 1.9), target=(0, -0.16, 1.88))

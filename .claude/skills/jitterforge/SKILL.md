---
name: jitterforge
description: Generate PS1/PSX-style low-poly 3D models as game-ready .glb files from a text description or a reference image, using plain Python (numpy + Pillow, no Blender, no GPU, no API keys). Claude writes the model as code, renders a 4-view preview, looks at it and fixes what is wrong. Use when the user asks for a low-poly, retro, PS1, PSX, N64-style or "boomer shooter" 3D model, game prop, asset pack, or a .glb/glTF model built procedurally.
---

# jitterforge

You build the model as a short Python script out of primitives, run it, **look at the preview image**
and improve it. The script is the source of truth: keep it so the user can tweak and rebuild.

`SKILL_DIR` below means the folder this file is in.

## Setup (once per machine)

```bash
python3 -c "import numpy, PIL" 2>/dev/null && echo ready || {
  python3 -m venv "$SKILL_DIR/.venv" && "$SKILL_DIR/.venv/bin/pip" install -q numpy pillow; }
```
If the venv was needed, use `$SKILL_DIR/.venv/bin/python` instead of `python3` from then on.

## Workflow

1. **Plan before code.** Real-world size in metres, budget class (table below), the 3-8 big masses
   that make the silhouette, then details. With a reference image: read it, note proportions
   (height : width), the main colours and which parts are visible from the side.
2. **Write** `psx_models/<name>.py` in the user's project (see the example below; API in
   [reference.md](reference.md)).
3. **Run** from the project root: `PYTHONPATH="$SKILL_DIR" python3 psx_models/<name>.py`
   It writes `psx_out/<name>.glb` + `psx_out/<name>_preview.png` and prints tris, size and WARNINGs.
4. **Look** at the preview PNG with the Read tool. Every time. Check:
   - every WARNING is fixed (over budget, inside-out, floating, hovering above the ground);
   - nothing floats or sinks wrongly: compare FRONT and RIGHT SIDE, which share one scale;
   - holes (background showing through a solid) mean an inside-out part: `.flip()` it;
   - proportions match the object (or the reference) and the size line is believable;
   - the silhouette reads at a glance in the 3/4 views; colours of neighbouring parts differ enough.
5. **Iterate.** Always do at least one improvement round after the first render. Usually 2-4 rounds.
   Say briefly what you changed each time.
6. **Deliver**: the .glb path, `tris/budget`, the preview image path. Add `gif=True` to `save()`
   only when the user wants a turntable (README, showcase): it renders in the PS1 look
   (320x240, snapped vertices, affine textures, fog, dither).

**Several assets** (a set, a level kit): use `Pack` so they share one look, save each, then
`pack.sheet()` and look at the contact sheet: same detail level, palette and chunkiness across the
set? Fix the odd one out. A diorama: `scene.place(asset, x, y, z, rotate)` copies finished assets in.

## PSX style rules

- **Few sides**: 4-8 for round things (6 is the default), 3-4 rings for spheres. Facets are the look.
- **No bevels, no tiny details.** Anything smaller than ~3 % of the model's height is noise: drop it
  or make it chunkier. Exaggerate what defines the object (a lantern's hook, a sword's crossguard).
- **Chunky proportions**: slightly thicker legs, bars and blades than real life; they must survive
  low resolution.
- **3-6 colours per asset** from the palette, muted. One glow colour at most (`glow`, `fire`,
  `magic`, `toxic` are emissive).
- **Textures come free**: each colour gets a 64 px PS1 texture chosen by its name (`wood*` → grain,
  `stone*` → cracks, `iron`/`rust` → streaks, `dirt`, `grass`, `cloth_*`, `skin`, `bone`...). A hex
  colour gets a cloth-like texture; pass `tex="stone"` to pick a kind or `tex=False` for flat colour.
- **Small features sit in the surface**, not on it: eyes, sockets, buttons, carvings are pushed half
  into their base so they read as part of it and the floating check stays quiet.
- **Ground it**: objects stand on y = 0 (`save()` does this), face +Z, 1 unit = 1 metre.
- **Spend the budget on the silhouette**, not on hidden faces: merge overlapping parts freely,
  nothing needs to be one watertight mesh.

| budget   | tris | for                                  |
|----------|------|--------------------------------------|
| tiny     | 150  | pickups, bottles, coins, small rocks |
| prop     | 300  | lanterns, barrels, tombstones, crates|
| weapon   | 400  | swords, guns, staffs                 |
| furniture| 400  | chairs, tables, shelves              |
| character| 800  | humanoids                            |
| creature | 1000 | monsters, animals                    |
| vehicle  | 1200 | carts, cars, boats                   |
| building | 1500 | huts, shrines, towers                |
| scene    | 5000 | a small diorama of several objects   |

## Example

```python
from jitterforge import *

a = Asset("lantern", budget="prop")
a.add(cylinder(0.11, 0.03).at(0, 0, 0), "iron")                       # base plate
a.add(cylinder(0.06, 0.16).at(0, 0.03, 0), "glow")                    # glowing glass
for k in range(6):                                                    # cage bars
    a.add(box(0.015, 0.17, 0.015).at(0.085, 0.03, 0).rotate(y=60 * k + 30), "iron")
a.add(cone(0.12, 0.09).at(0, 0.2, 0), "iron")                         # roof
a.add(torus(0.035, 0.012, 6, 4).rotate(x=90).at(0, 0.285, 0), "iron")  # hook ring
a.save()
```

`.at(x, y, z)` puts a shape's **bottom-centre** at that point: the easiest way to stack parts.
Order matters: `.rotate().at()` turns a part in place, while `.at(r, 0, 0).rotate(y=a)` swings it
around the origin (the lantern bars: a ring of parts). For a part fixed to a tilted base (a carving
on a leaning slab), place it on the base in the base's own space, then apply one identical
`.rotate().move()` to both (not `.at()`: it re-centres each part on its own bounding box).
Moving parts (doors, lids, wheels): `a.add(mesh, "wood", part="door", pivot=(hinge_x, 0, hinge_z))`
gives them their own node rotating around the pivot.

## Characters and creatures

- Build the upper body **upright around the waist at y = 0**, then apply one pose transform to every
  upper part (`hunch = lambda m: m.rotate(x=20).move(0, waist, 0)`): the head, arms and details stay
  attached when you change the pose.
- Torsos, bellies, hips: `loft([ring(rx, rz, y, 8), ...])`, never plain boxes (they read as crates).
- Limbs: `tube([shoulder, elbow, hand], r, radii=[...])`; get joint positions by transforming a point:
  `up(Mesh([(0.23, 0.44, 0)])).v[0]`.
- Asymmetry sells life: one arm higher, one foot forward, head turned. See `examples/zombie.py`.

## Engines

The .glb is plain glTF 2.0: flat normals, nearest-filtered textures, baked ground shade in
`COLOR_0`, one material per colour, one node per part.
Godot 4 and Blender import it as is; three.js via `GLTFLoader`; Unity needs the glTFast package.

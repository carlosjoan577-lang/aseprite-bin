# jitterforge API

```python
from jitterforge import *
```

Coordinates: metres, +Y up, the model faces +Z. Angles in degrees. Every shape is a `Mesh`,
closed and outward-facing, centred on the origin. Every transform returns a **new** Mesh, so chain them.

## Shapes

| call | what |
|------|------|
| `box(w, h, d)` | box, 12 tris |
| `cylinder(r, h, sides=6, top=None)` | upright cylinder; `top` = other radius (tapered post, bucket) |
| `cone(r, h, sides=6)` | cone pointing up |
| `sphere(r, sides=8, rings=4)` | low-poly sphere |
| `blob(rx, ry, rz, sides=6, rings=4)` | ellipsoid: heads, bellies, bags |
| `rock(size, seed=0, sides=6, rings=3, rough=0.25)` | faceted random boulder |
| `lathe([(r, y), ...], sides=8)` | profile spun around Y, bottom to top: vases, bottles, pillars, bells. `r=0` = a point |
| `extrude([(x, y), ...], depth)` | 2D outline in XY extruded along Z (centred). Concave is fine: tombstones, blades, signs, gears |
| `prism(w, h, d, peak=0.5)` | triangular prism along X: roof (`peak=0.5`), ramp/wedge (`peak=0` or `1`) |
| `tube(points, r, sides=5, radii=None, caps=True)` | tube along 3D points: limbs, branches, pipes, tails, horns (`radii` ending in 0) |
| `torus(R, thickness, sides=8, ring_sides=4)` | ring around Y: hoops, halos, chain links |
| `plane(w, d)` | 2-tri quad facing +Y (open): puddles, decals, banners |
| `loft(rings, cap_start=True, cap_end=True)` | skin your own rings of 3D points (same count each) |
| `ring(rx, rz, y=0, sides=6, cx=0, cz=0)` | horizontal ellipse of 3D points, for `loft`: torsos, hips, sacks |
| `arc(r, start_deg, end_deg, n, cx=0, cy=0)` | n+1 2D points on an arc, for `extrude` outlines |

## Mesh transforms

| call | what |
|------|------|
| `.move(x, y, z)` | translate |
| `.at(x, y, z)` | put the bounding box's **bottom-centre** at the point (stacking!) |
| `.rotate(x=, y=, z=)` | degrees around the origin, X then Y then Z. Before `.at()` = turn in place; after = swing around the origin |
| `.scale(x, y=None, z=None)` | uniform or per axis |
| `.taper(top=0.5, axis="y")` | narrow towards the top: tree trunks, spikes, legs |
| `.bend(deg, axis="y", toward="z")` | curve along an axis: horns, tusks, drooping banners |
| `.jitter(amount, seed)` | random vertex noise: rubble, roots, rough stone |
| `.mirror("x")` / `.symmetric("x")` | mirrored copy / this plus its mirror (build one side only) |
| `.ground()` / `.center()` | lowest point to y=0 / centre on X and Z |
| `.flip()` | reverse winding (fix an inside-out part) |
| `a + b`, `merge(a, b, c)` | combine meshes |
| `.tris`, `.size()`, `.bounds()` | info |

## Asset

```python
a = Asset(name, budget="prop", out="psx_out",       # budget: name from the table in SKILL.md, or an int
          textured=True, tex_size=64, density=128, ao=True)   # density: texels per metre
a.add(mesh, color="stone", part=None, pivot=None, glow=None, tex=None)
a.place(other_asset, x=0, y=0, z=0, rotate=0, scale=1)       # copy a finished asset in (dioramas)
a.check()                                          # warnings: budget, inside-out, floating, hovering
a.save(preview=True, gif=False, ground=True, center=True, gif_zoom=1.0, gif_pitch=16)

pack = Pack("graveyard", out="psx_out", **asset_settings)   # shared look for a set
t = pack.asset("tombstone", budget="prop")         # an Asset; build and t.save() as usual
pack.sheet()                                       # <out>/graveyard_sheet.png: all assets side by side
```

- `tex`: texture kind (`wood`, `stone`, `metal`, `ground`, `foliage`, `cloth`, `skin`, `bone`,
  `smooth`) or `False` for flat colour. Default: picked from the colour name.

- `color`: palette name, `"#rrggbb"` or an `(r, g, b)` tuple in 0..1.
- `part` + `pivot`: separate node whose origin is the pivot (for doors, lids, wheels, arms).
- `glow=True` makes any colour emissive; `glow`, `fire`, `magic`, `toxic` glow by default.

## Palette

wood, wood_dark, wood_light · stone, stone_dark, stone_light · dirt, sand, mud · grass, moss, leaf,
leaf_dark · metal, metal_dark, iron, rust, gold, brass, copper · bone, skin, skin_dark, flesh, blood,
fur, hair_black · red, cloth_red, blue, cloth_blue, green, purple, yellow, orange, white, grey, black,
paper · glow, fire, magic, toxic (emissive) · water, ice, glass

## Recipes

```python
# arched outline (tombstone, window, door)
outline = [(-0.25, 0), (0.25, 0), (0.25, 0.55)] + arc(0.25, 0, 180, 6, 0, 0.55)[1:-1] + [(-0.25, 0.55)]
stone = extrude(outline, 0.1)

# bottle
bottle = lathe([(0.04, 0), (0.045, 0.12), (0.015, 0.17), (0.015, 0.22), (0, 0.22)], sides=6)

# curved horn: tube tapering to a point, then bend
horn = tube([(0, 0, 0), (0, 0.1, 0), (0, 0.2, 0)], 0.04, radii=[0.04, 0.025, 0]).bend(70)

# symmetric pair (arms, legs, wings): build the left one at +X
arms = tube([(0.2, 1.4, 0), (0.35, 1.1, 0.05), (0.4, 0.85, 0.1)], 0.05).symmetric()

# ring of parts
for k in range(8):
    a.add(box(0.05, 0.4, 0.05).at(0.3, 0, 0).rotate(y=45 * k), "iron")
```

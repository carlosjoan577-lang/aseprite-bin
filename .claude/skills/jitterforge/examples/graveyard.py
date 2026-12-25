"""Graveyard pack: nine props sharing one look, plus a diorama built from them.

    PYTHONPATH=. python examples/graveyard.py
"""
from jitterforge import *

pack = Pack("graveyard")


def tombstone():
    a = pack.asset("tombstone", budget="prop")
    outline = [(-0.25, 0), (0.25, 0), (0.25, 0.55)] + arc(0.25, 0, 180, 6, 0, 0.55)[1:-1] + [(-0.25, 0.55)]
    cross = extrude([(-0.07, 0), (0.07, 0), (0.07, 0.12), (0.2, 0.12), (0.2, 0.2), (0.07, 0.2), (0.07, 0.3),
                     (-0.07, 0.3), (-0.07, 0.2), (-0.2, 0.2), (-0.2, 0.12), (-0.07, 0.12)], 0.02)
    lean = lambda m: m.rotate(x=-4).move(0, 0.08, 0)
    a.add(lean(extrude(outline, 0.1)), "stone")
    a.add(lean(cross.scale(0.6).at(0, 0.37, 0.055)), "stone_dark")
    a.add(box(0.62, 0.1, 0.22).at(0, 0, 0), "stone_dark")
    a.add(rock(0.9, seed=3, sides=7).scale(1, 0.25, 0.8).at(0, 0, 0.3), "dirt")
    return a


def celtic_cross():
    a = pack.asset("celtic_cross", budget="prop")
    a.add(box(0.46, 0.16, 0.3).at(0, 0, 0), "stone_dark")
    a.add(box(0.32, 0.12, 0.2).at(0, 0.16, 0), "stone_dark")
    a.add(extrude([(-0.07, 0), (0.07, 0), (0.07, 0.7), (0.3, 0.7), (0.3, 0.84), (0.07, 0.84), (0.07, 1.1),
                   (-0.07, 1.1), (-0.07, 0.84), (-0.3, 0.84), (-0.3, 0.7), (-0.07, 0.7)], 0.1).move(0, 0.26, 0),
          "stone")
    a.add(torus(0.17, 0.05, sides=10, ring_sides=4).rotate(x=90).move(0, 0.26 + 0.77, 0), "stone")
    a.add(rock(0.5, seed=8, sides=6).scale(1.2, 0.35, 0.8).at(0.25, 0, 0.12), "moss")   # moss creeping up
    return a


def fence():
    a = pack.asset("iron_fence", budget="prop")
    for x in (-1.0, 1.0):
        a.add(box(0.24, 1.3, 0.24).at(x, 0, 0), "stone")
        a.add(cone(0.2, 0.16, sides=4).rotate(y=45).at(x, 1.3, 0), "stone_dark")
    for y in (0.22, 0.98):
        a.add(box(1.8, 0.05, 0.05).at(0, y, 0), "iron")
    for k in range(9):
        x = -0.8 + 0.2 * k
        a.add(cylinder(0.018, 1.12, sides=4).at(x, 0.0, 0), "iron")
        a.add(cone(0.045, 0.12, sides=4).at(x, 1.12, 0), "iron")
    return a


def dead_tree():
    a = pack.asset("dead_tree", budget=600)
    a.add(tube([(0, 0, 0), (0.06, 0.8, 0), (-0.05, 1.6, 0.05), (0.04, 2.35, 0)], 0.22,
               radii=[0.24, 0.15, 0.1, 0.03], sides=6), "wood_dark")
    for pts, r in [([(0.02, 1.15, 0), (0.42, 1.55, 0.1), (0.78, 1.7, 0.05)], 0.07),
                   ([(-0.03, 1.5, 0.02), (-0.42, 1.92, -0.1), (-0.62, 2.25, -0.18)], 0.06),
                   ([(0.0, 1.9, 0.03), (0.15, 2.2, 0.36), (0.18, 2.5, 0.52)], 0.05),
                   ([(0.04, 0.9, 0), (-0.3, 1.12, 0.32), (-0.55, 1.16, 0.5)], 0.06)]:
        a.add(tube(pts, r, radii=[r, r * 0.55, 0], sides=4), "wood_dark")
    for ang in (20, 140, 260):
        a.add(tube([(0, 0.12, 0), (0.42, 0.03, 0)], 0.1, radii=[0.1, 0.03], sides=4).rotate(y=ang), "wood_dark")
    return a


def lantern_parts(a, x=0.0, y=0.0, z=0.0):
    a.add(cylinder(0.11, 0.03).at(x, y, z), "iron")
    a.add(cylinder(0.06, 0.16).at(x, y + 0.03, z), "glow")
    for k in range(6):
        a.add(box(0.02, 0.17, 0.02).at(0.085, 0, 0).rotate(y=60 * k + 30).move(x, y + 0.03, z), "iron")
    a.add(cone(0.13, 0.1).at(x, y + 0.2, z), "iron")
    a.add(torus(0.04, 0.022, sides=6, ring_sides=4).rotate(x=90).at(x, y + 0.29, z), "iron")


def lamp_post():
    a = pack.asset("lamp_post", budget="prop")
    a.add(box(0.3, 0.2, 0.3).at(0, 0, 0), "stone_dark")
    a.add(cylinder(0.06, 2.2, sides=6).at(0, 0.2, 0), "wood_dark")
    a.add(box(0.62, 0.07, 0.07).at(0.28, 2.15, 0), "wood_dark")
    a.add(tube([(0.0, 1.8, 0), (0.3, 2.16, 0)], 0.03, sides=4), "wood_dark")        # brace
    a.add(box(0.025, 0.08, 0.025).at(0.5, 2.07, 0), "iron")                        # chain
    lantern_parts(a, 0.5, 1.72, 0)
    return a


def coffin():
    a = pack.asset("coffin", budget="prop")
    outline = [(-0.18, -0.95), (0.18, -0.95), (0.3, 0.45), (0.2, 0.95), (-0.2, 0.95), (-0.3, 0.45)]
    a.add(extrude(outline, 0.32).rotate(x=90).at(0, 0, 0), "wood_dark")
    lid = extrude([(x * 1.05, y * 1.02) for x, y in outline], 0.06).rotate(x=90)
    lid = lid + box(0.06, 0.03, 0.62).at(0, 0.03, 0.25) + box(0.34, 0.03, 0.06).at(0, 0.03, 0.4)  # cross on lid
    a.add(lid.at(0, 0, 0).rotate(y=-14).move(0.12, 0.32, -0.08), "wood", part="lid")  # pushed ajar
    return a


def skull():
    a = pack.asset("skull", budget="tiny")
    a.add(blob(0.1, 0.095, 0.12, sides=7, rings=4).at(0, 0.02, 0), "bone")          # cranium
    a.add(box(0.11, 0.06, 0.07).at(0, 0, 0.055), "bone")                          # upper jaw
    for x in (-0.036, 0.036):
        a.add(blob(0.027, 0.024, 0.008, sides=6, rings=2).move(x, 0.1, 0.094), "black")  # sunken eye sockets
    a.add(prism(0.018, 0.026, 0.012).rotate(x=-90).at(0, 0.06, 0.088), "black")      # nose hole
    a.add(box(0.08, 0.014, 0.01).at(0, 0.012, 0.088), "white")                     # teeth
    return a


def crypt():
    a = pack.asset("crypt", budget="building")
    a.add(box(3.0, 0.25, 3.8).at(0, 0, -0.1), "stone_dark")
    a.add(box(2.5, 2.2, 3.2).at(0, 0.25, -0.2), "stone")
    a.add(prism(3.6, 0.95, 2.9).rotate(y=90).at(0, 2.45, -0.2), "stone_dark")     # roof, ridge front-to-back
    a.add(box(2.7, 0.2, 3.4).at(0, 2.3, -0.2), "stone_dark")                     # cornice
    a.add(box(0.95, 1.6, 0.05).at(0, 0.25, 1.4), "black")                        # doorway
    a.add(box(0.85, 1.5, 0.08).at(0, 0, 0).rotate(y=-35).move(0.42, 0.25, 1.45), "wood_dark",
          part="door", pivot=(0.42, 0.25, 1.45))                                 # door ajar on its hinge
    for x in (-1.0, 1.0):
        a.add(cylinder(0.14, 2.05, sides=6).at(x, 0.25, 1.6), "stone_light")
        a.add(box(0.36, 0.14, 0.36).at(x, 2.16, 1.6), "stone_dark")
        a.add(box(0.36, 0.12, 0.36).at(x, 0.25, 1.6), "stone_dark")
    a.add(box(2.6, 0.12, 0.5).at(0, 2.3, 1.55), "stone_dark")                     # porch lintel
    for k, w in enumerate((1.6, 1.3)):
        a.add(box(w, 0.12, 0.35).at(0, 0.12 * k, 2.05 - 0.3 * k), "stone_dark")    # steps
    a.add(extrude([(-0.05, 0), (0.05, 0), (0.05, 0.3), (0.15, 0.3), (0.15, 0.4), (0.05, 0.4), (0.05, 0.55),
                   (-0.05, 0.55), (-0.05, 0.4), (-0.15, 0.4), (-0.15, 0.3), (-0.05, 0.3)], 0.08)
          .at(0, 3.3, 1.2), "iron")                                              # cross on the gable
    a.add(rock(0.8, seed=5).scale(1.4, 0.4, 0.9).at(-1.25, 0, 1.75), "moss")
    return a


def grave():
    a = pack.asset("grave_mound", budget="tiny")
    a.add(rock(1.6, seed=11, sides=7, rings=3).scale(0.55, 0.32, 1.0).at(0, 0, 0), "dirt")
    a.add(box(0.06, 0.6, 0.05).at(0, 0, -0.75), "wood")
    a.add(box(0.36, 0.06, 0.05).at(0, 0.42, -0.75), "wood")
    return a


props = [tombstone(), celtic_cross(), fence(), dead_tree(), lamp_post(), coffin(), skull(), crypt(), grave()]
for p in props:
    p.save()
pack.sheet()

# ------------------------------------------------------------------ diorama
P = {p.name: p for p in props}
scene = Asset("graveyard_scene", budget="scene")
scene.add(box(7.5, 0.14, 6.5).at(0, -0.14, 0), "grass")
scene.add(box(1.4, 0.02, 4.0).at(0, 0, 1.2), "dirt")                                # path to the crypt
g = -0.01
scene.place(P["crypt"], 0, g, -1.6)
scene.place(P["dead_tree"], -2.6, g, -1.9, rotate=30)
scene.place(P["lamp_post"], 1.25, g, 1.0, rotate=180)
scene.place(P["tombstone"], -1.7, g, 0.4, rotate=8)
scene.place(P["tombstone"], -2.8, g, 0.9, rotate=-12)
scene.place(P["celtic_cross"], 2.4, g, 0.0, rotate=-10)
scene.place(P["grave_mound"], 2.6, g, 1.7, rotate=90)
scene.place(P["coffin"], -1.5, g, 2.0, rotate=75)
scene.place(P["skull"], -0.55, g + 0.01, 2.5, rotate=-30)
scene.place(P["iron_fence"], -2.6, g, -0.4, rotate=0)
scene.place(P["iron_fence"], 2.6, g, -0.4, rotate=0)
scene.save(gif=True, gif_zoom=1.4, gif_pitch=24, gif_yaw=-35)

"""Shambling zombie, ~1.8 m: hunched, one arm reaching, rotten face, torn clothes.
Faces +Z; its left side is +X. Chunky PS1 proportions: big head and hands, thick limbs."""
from jitterforge import *

SKIN, SHIRT, PANTS, SHOE, ROT = "#7f8a62", "cloth_blue", "#4a4038", "#2e2620", "#5c6640"
a = Asset("zombie", budget="character")

# ---------------------------------------------------------------- legs: left foot forward, right dragging
a.add(box(0.14, 0.09, 0.3).at(0.12, 0, 0.12), SHOE)
a.add(box(0.14, 0.09, 0.3).rotate(y=-14).at(-0.13, 0, -0.16), SHOE)
a.add(tube([(0.12, 0.07, 0.08), (0.13, 0.47, 0.11), (0.11, 0.9, 0.0)], 0.08, radii=[0.075, 0.09, 0.11]), PANTS)
a.add(tube([(-0.13, 0.48, -0.1), (-0.11, 0.9, 0.0)], 0.09, radii=[0.09, 0.11]), PANTS)          # torn trouser leg
a.add(tube([(-0.13, 0.07, -0.18), (-0.13, 0.5, -0.1)], 0.07, radii=[0.065, 0.075]), ROT)        # bare rotten shin
for k in range(4):                                                                              # ragged trouser hem
    a.add(cone(0.045, 0.1, sides=3).rotate(x=180).at(-0.13 + 0.06 * (k - 1.5), 0.41, -0.1 + 0.03 * (k % 2)), PANTS)
a.add(loft([ring(0.19, 0.12, 0.82, 8), ring(0.2, 0.13, 0.92, 8), ring(0.19, 0.12, 1.0, 8)]), PANTS)  # hips

# ---------------------------------------------------------------- upper body: built upright at the waist, then hunched
waist = 0.95
up = lambda m: m.rotate(x=22).move(0, waist, 0.02)
P = lambda x, y, z: up(Mesh([(x, y, z)])).v[0]                     # a point in upper-body space -> world

torso = loft([ring(0.18, 0.12, 0.0, 8), ring(0.2, 0.14, 0.28, 8), ring(0.24, 0.13, 0.46, 8), ring(0.1, 0.07, 0.55, 8)])
a.add(up(torso), SHIRT)
for k in range(8):                                                 # torn, uneven shirt hem
    a.add(up(cone(0.06, 0.09 + 0.05 * (k % 3), sides=3).rotate(x=180).at(0.17, -0.07 - 0.03 * (k % 3), 0)
             .rotate(y=360 * k / 8 + 20).scale(1, 1, 0.68)), SHIRT)
rip = extrude([(0, 0), (0.06, 0.03), (0.12, 0), (0.14, 0.09), (0.1, 0.19), (0.05, 0.14), (-0.01, 0.18), (0.01, 0.07)], 0.03)
a.add(up(rip.move(0.03, 0.1, 0.125)), "flesh")                     # rip in the shirt...
for y in (0.15, 0.2, 0.25):
    a.add(up(box(0.1, 0.018, 0.02).at(0.09, y, 0.14)), "bone")     # ...with ribs showing
a.add(up(extrude([(0, 0), (0.08, 0.02), (0.1, 0.09), (0.03, 0.12), (-0.02, 0.06)], 0.02).move(-0.17, 0.26, 0.12)), "blood")

# ---------------------------------------------------------------- head: big, tilted, rotten face, jaw hanging open
a.add(up(cylinder(0.065, 0.12).at(0, 0.5, 0.01)), SKIN)
H = lambda m: up(m.rotate(x=-14, z=8).move(0, 0.6, 0.06))         # head space -> world (head lifted and cocked)
a.add(H(blob(0.135, 0.15, 0.14, sides=8, rings=4).at(0, 0.0, 0)), SKIN)                  # skull, bottom at y=0
a.add(H(box(0.15, 0.06, 0.1).at(0, 0.04, 0.05)), SKIN)                                   # upper jaw / cheekbones
a.add(H(box(0.12, 0.05, 0.1).rotate(x=16).at(0.01, -0.035, 0.065)), ROT)                 # lower jaw, hanging open
a.add(H(box(0.1, 0.045, 0.03).at(0, 0.005, 0.095)), "black")                            # mouth cavity
a.add(H(box(0.085, 0.016, 0.012).at(0, 0.034, 0.104)), "bone")                          # upper teeth
for x in (-0.05, 0.05):
    a.add(H(blob(0.04, 0.034, 0.01, 6, 2).move(x, 0.16, 0.127)), "black")               # sunken eye sockets
    a.add(H(blob(0.01, 0.01, 0.006, 4, 2).move(x, 0.16, 0.135)), "#d9c9a0")             # dull pupils
    a.add(H(box(0.03, 0.06, 0.04).at(x * 2.75, 0.1, 0.0)), SKIN)                          # ears
a.add(H(prism(0.04, 0.05, 0.035).rotate(x=-90).at(0, 0.095, 0.122)), ROT)                # nose
for x, z, s in ((-0.06, -0.02, 1.0), (0.07, 0.03, 0.8), (0.0, -0.06, 0.9)):               # patchy hair
    a.add(H(blob(0.09 * s, 0.026, 0.09 * s, 6, 2).move(x * 0.8, 0.268, z)), "hair_black")

# ---------------------------------------------------------------- arms: left reaches, right hangs; torn sleeves, claws
for side, el_off, ha_off in ((1, (0.03, -0.1, 0.3), (0.0, -0.12, 0.6)), (-1, (-0.05, -0.27, 0.15), (-0.03, -0.44, 0.38))):
    sh = P(0.24 * side, 0.43, 0.0)
    el, ha = sh + el_off, sh + ha_off
    a.add(tube([sh, el], 0.075, radii=[0.085, 0.07]), SHIRT)
    for k in range(3):                                             # torn sleeve end
        a.add(cone(0.035, 0.08, sides=3).rotate(x=180).at(*(el + (0.04 * (k - 1), -0.07, 0.0))), SHIRT)
    a.add(tube([el, ha], 0.055, radii=[0.06, 0.05]), SKIN)
    hand = box(0.12, 0.06, 0.13).at(*(ha + (0, -0.035, 0.05)))
    a.add(hand, SKIN)
    lo, hi = hand.bounds()
    for k in range(3):                                             # long fingers / claws
        x = lo[0] + 0.02 + 0.04 * k
        a.add(tube([(x, hi[1] - 0.02, hi[2] - 0.01), (x, hi[1] - 0.05, hi[2] + 0.07)], 0.016,
                   radii=[0.018, 0.0], sides=4), ROT)
a.save(gif=True)

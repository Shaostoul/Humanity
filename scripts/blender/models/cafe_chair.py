# A chair for a cafe's terrace, 0.42 x 0.84 x 0.42 m, its seat 0.47 m up: the "cafe_chair" row of
# data/machines/catalog.ron. IT FACES THE BACK (+Y), as the "chair" does (chair.py), so that a person sits down
# on it the same way. One bright painted steel tube bent into both front legs and the back, two back legs, oak
# slats. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("cafe_chair", size=(0.42, 0.84, 0.42))
BACK, FRONT = -0.196, 0.196
X, R = 0.196, 0.011

m.pipe("paint_sky", R, [(-X, FRONT, 0.010), (-0.186, 0.172, 0.448), (-0.186, -0.150, 0.440), (-0.190, BACK, 0.829),
                        (0.190, BACK, 0.829), (0.186, -0.150, 0.440), (0.186, 0.172, 0.448), (X, FRONT, 0.010)], 0.050, 6, 12)
for x in (-1, 1):
    m.pipe("paint_sky", R, [(x * X, BACK, 0.010), (x * 0.186, -0.130, 0.436)], 0.02, 1, 12)
    for y in (BACK, FRONT):
        m.cyl("rubber", 0.014, 0.014, (x * X, y, 0.007), "z", 16, 0.002)
m.cyl("paint_sky", 0.008, 0.380, (0, 0.183, 0.250), "x", 12)
m.cyl("paint_sky", 0.008, 0.384, (0, -0.164, 0.220), "x", 12)

# The seat, six slats; the back, three across it, leaning as the tube does.
for k in range(6):
    m.box("oak", (0.388, 0.048, 0.016), (0, -0.128 + 0.056 * k, 0.461), 0.005)
for z in (0.600, 0.680, 0.760):
    m.lean(m.box("oak", (0.372, 0.012, 0.056), (0, -0.150 - 0.046 * (z - 0.440) / 0.389 + 0.016, z), 0.004), 6.7)

m.done()

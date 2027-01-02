# A shelf of the garden shop: pots, watering cans, young plants, soil in bags, 0.92 x 2.44 x 0.62 m: the "shelf_pots" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_pots", size=SIZE)
rack(m, (0.120, 0.620, 1.030, 1.440, 1.840), "canvas_mint")
for k, c in enumerate(("canvas_mint", "canvas_sun")):
    for h in range(2):
        m.cushion(c, (0.400, 0.440, 0.170), (-0.215 + 0.430 * k, -0.030, 0.205 + 0.165 * h), 0.45, 0.25, 28, 10)
        m.box("canvas_white", (0.200, 0.006, 0.070), (-0.215 + 0.430 * k, -0.251, 0.205 + 0.165 * h), 0.002)
# Watering cans, their spouts to the right.
for k, c in enumerate(("paint_sky", "leaf_green", "paint_coral")):
    x = -0.300 + 0.280 * k
    m.cyl(c, 0.082, 0.190, (x, -0.090, 0.715), "z", 28, 0.006)
    m.pipe(c, 0.012, [(x + 0.070, -0.090, 0.660), (x + 0.130, -0.090, 0.720), (x + 0.168, -0.090, 0.845)], 0.030, 5, 10)
    m.cyl(c, 0.014, 0.030, (x + 0.172, -0.090, 0.858), "z", 14, 0.0, 0.030)
    m.pipe(c, 0.008, [(x - 0.078, -0.090, 0.665), (x - 0.125, -0.090, 0.740), (x - 0.080, -0.090, 0.850), (x + 0.040, -0.090, 0.865), (x + 0.050, -0.090, 0.805)], 0.035, 5, 8)
# Clay pots one in another, then single ones.
for k in range(5):
    for n in range(3 - (k % 2)):
        pot(m, -0.350 + 0.175 * k, -0.150, 1.030 + 0.052 * n, 0.078, 0.130, "firebrick", False)
for k in range(4):
    pot(m, -0.300 + 0.200 * k, 0.100, 1.030, 0.092, 0.170, ("ceramic", "firebrick", "tank_blue", "ceramic")[k])
# Young plants.
for k in range(6):
    x = -0.365 + 0.146 * k
    for y in (-0.190, -0.020):
        pot(m, x, y, 1.440, 0.056, 0.085, "firebrick" if y < -0.1 else "seam")
        leaves(m, x, y, 1.522, 0.120 + 0.020 * (k % 3), 6, ("leaf_green", "moulded_green")[k % 2])
for k in range(3):
    tray(m, "paint_graphite", -0.290 + 0.290 * k, -0.100, 1.840, (0.270, 0.340, 0.050))
    for a in range(3):
        for b in range(3):
            leaves(m, -0.370 + 0.290 * k + 0.080 * a, -0.200 + 0.100 * b, 1.866, 0.066, 4)
S = FRONT + 0.012
m.sheet("canvas_white", [[(-0.028, S, 2.232), (0.028, S, 2.232)], [(-0.040, S, 2.286), (0.040, S, 2.286)]], 0.008)
m.box("canvas_white", (0.094, 0.010, 0.016), (0, S, 2.296), 0.002)
for s in (-1, 1):
    rows = []
    for t in (0.0, 0.25, 0.5, 0.75, 1.0):
        w = 0.021 * math.sin(math.pi * t) + 0.001
        rows.append([(s * (0.066 * t - 0.7 * w), S, 2.306 + 0.072 * t + w), (s * (0.066 * t + 0.7 * w), S, 2.306 + 0.072 * t - w)])
    m.sheet("canvas_white", rows, 0.008)
m.done()

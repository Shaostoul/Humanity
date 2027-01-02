# A shelf of the garden shop: seed packets, bulbs, twine, hand tools, 0.92 x 2.44 x 0.62 m: the "shelf_seeds" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_seeds", size=SIZE)
rack(m, (0.120, 0.620, 1.030, 1.440, 1.840), "canvas_mint")
SEEDS = ("apple_red", "canvas_sun", "leaf_green", "canvas_sky", "orange_peel", "petal_white", "cloth_wine", "canvas_coral")
# Bulbs and seed potatoes in crates.
for k, c in enumerate(("bread_crust", "cloth_wine", "petal_white")):
    x = -0.290 + 0.290 * k
    tray(m, "ash_wood", x, -0.030, 0.120, (0.270, 0.460, 0.200), 0.010)
    m.box(c, (0.246, 0.430, 0.090), (x, -0.030, 0.185))
    for a in range(5):
        for b in range(6):
            m.dome(c, 0.030, 0.034, (x - 0.096 + 0.048 * a, -0.205 + 0.070 * b, 0.226 + 0.006 * ((a * 3 + b) % 4)), "z", 8, 3)
# Seed packets, three racks of them in two rows.
for z in (1.030, 1.440):
    for k in range(6):
        packets(m, -0.360 + 0.144 * k, -0.235, z, (0.118, 0.160), [SEEDS[(k * 3 + n + (z > 1.2)) % 8] for n in range(7)])
# Twine, gloves, trowels and hand forks standing in a pot.
for k, c in enumerate(("linen", "leaf_green", "ash_wood")):
    for h in range(2):
        m.cyl(c, 0.052, 0.082, (-0.350 + 0.125 * k, -0.170, 0.662 + 0.084 * h), "z", 20, 0.010)
for k in range(2):
    x = 0.110 + 0.210 * k
    pot(m, x, -0.100, 0.620, 0.085, 0.140, "ceramic")
    for n in range(5):
        a = math.radians(72 * n + 20)
        dx, dy = 0.050 * math.cos(a), 0.050 * math.sin(a)
        m.pipe("ash_wood", 0.011, [(x + dx * 0.5, -0.100 + dy * 0.5, 0.740), (x + dx * 1.3, -0.100 + dy * 1.3, 0.860)], 0.010, 2, 8)
        m.sheet("steel", [[(x + dx * t - 0.018 * w, -0.100 + dy * t, h), (x + dx * t + 0.018 * w, -0.100 + dy * t, h)] for t, h, w in ((1.3, 0.856, 0.4), (1.5, 0.890, 1.0), (1.7, 0.935, 0.9), (1.8, 0.965, 0.2))], 0.003)
for k in range(7):
    jar(m, -0.360 + 0.120 * k, -0.170, 1.840, 0.046, 0.170, ("bread_crust", "petal_white", "canvas_sun", "seam", "leaf_green", "orange_peel", "linen")[k], "ash_wood")
    jar(m, -0.360 + 0.120 * k, -0.040, 1.840, 0.046, 0.200, ("canvas_sun", "bread_crust", "apple_red", "linen", "seam", "petal_white", "leaf_green")[k], "ash_wood")
S = FRONT + 0.012
for k in (-1, 0, 1):
    m.lean(m.box("canvas_white", (0.070, 0.010, 0.110), (0.052 * k, S - 0.002 * k, 2.305), 0.003), k * 16, "y", (0, S, 2.220))
m.box("leaf_green", (0.030, 0.012, 0.040), (0, S - 0.003, 2.310), 0.002)
m.done()

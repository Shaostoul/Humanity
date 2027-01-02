# A shelf of the tool shop: paint in tins, brushes, buckets, boards, 0.92 x 2.44 x 0.62 m: the "shelf_paint" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_paint", size=SIZE)
rack(m, (0.120, 0.640, 1.000, 1.380, 1.780), "tank_blue")
COLOURS = ("paint_sun", "paint_coral", "paint_sky", "leaf_green", "canvas_white", "cloth_wine", "canvas_mint", "tank_blue")


def tin(x, y, z, r, h, c):
    m.cyl("steel", r, h, (x, y, z + h / 2), "z", 18)
    m.cyl(c, r * 1.01, h * 0.66, (x, y, z + h * 0.48), "z", 18)
    m.cyl(c, r * 0.70, 0.003, (x, y, z + h + 0.001), "z", 14)


# Buckets one in another, boards and battens beside them.
for k, c in enumerate(("paint_graphite", "paint_sun")):
    x = -0.320 + 0.240 * k
    for h in range(4):
        m.cyl(c, 0.082, 0.200, (x, -0.110, 0.222 + 0.036 * h), "z", 28, 0.0, 0.104)
        m.ring(c, 0.105, 0.005, (x, -0.110, 0.322 + 0.036 * h), "z", 32, 6)
for k in range(6):
    m.box(("ash_wood", "oak")[k % 2], (0.300, 0.420, 0.024), (0.245 - 0.012 * (k % 3), -0.040, 0.134 + 0.026 * k), 0.002)
for k in range(4):
    m.box("ash_wood", (0.040, 0.440, 0.040), (0.140 + 0.060 * k, -0.040, 0.300), 0.002)
for k in range(5):
    for h in range(1 + (k % 2)):
        tin(-0.340 + 0.170 * k, -0.170, 0.640 + 0.142 * h, 0.072, 0.140, COLOURS[(k + h * 3) % 8])
    tin(-0.340 + 0.170 * k, 0.020, 0.640, 0.076, 0.240, COLOURS[(k + 4) % 8])
for k in range(8):
    for h in range(2):
        tin(-0.364 + 0.104 * k, -0.210, 1.000 + 0.082 * h, 0.046, 0.080, COLOURS[(k * 3 + h) % 8])
    tin(-0.364 + 0.104 * k, -0.090, 1.000, 0.048, 0.160, COLOURS[(k + 2) % 8])
# Brushes in jars, rollers.
for k in range(4):
    x = -0.330 + 0.130 * k
    m.cyl("ceramic", 0.050, 0.120, (x, -0.170, 1.440), "z", 20, 0.004)
    for n in range(5):
        a = math.radians(72 * n + 30 * k)
        dx, dy = 0.026 * math.cos(a), 0.026 * math.sin(a)
        m.cyl("ash_wood", 0.007, 0.120, (x + dx, -0.170 + dy, 1.520), "z", 8)
        m.box("steel", (0.032, 0.014, 0.026), (x + dx, -0.170 + dy, 1.590))
        m.box(("linen", "seam")[n % 2], (0.030, 0.012, 0.046), (x + dx, -0.170 + dy, 1.624))
for k in range(3):
    for h in range(3 - k):
        m.cyl("petal_white", 0.030, 0.220, (0.230 + 0.064 * k + 0.032 * h, -0.140, 1.412 + 0.054 * h), "y", 18, 0.008)
for k in range(6):
    for h in range(2):
        carton(m, -0.345 + 0.138 * k, -0.130, 1.780 + 0.084 * h, (0.126, 0.220, 0.080), ("cardboard", "canvas_white")[(k + h) % 2], COLOURS[(k + h) % 8])
S = FRONT + 0.012
m.box("canvas_white", (0.110, 0.010, 0.044), (0, S, 2.366), 0.006)
m.box("canvas_white", (0.012, 0.010, 0.040), (0, S, 2.326), 0.002)
m.box("canvas_white", (0.024, 0.010, 0.080), (0, S, 2.276), 0.005)
m.done()

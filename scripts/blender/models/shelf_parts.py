# A shelf of the repair shop: small parts in bins, wire on reels, circuit boards, 0.92 x 2.44 x 0.62 m: the "shelf_parts" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_parts", size=SIZE)
rack(m, (0.120, 0.560, 0.980, 1.400, 1.800), "paint_sun")
# Motors and gear in the lowest.
for k in range(3):
    x = -0.290 + 0.290 * k
    m.cyl(("tank_blue", "paint_graphite", "leaf_green")[k], 0.088, 0.230, (x, -0.110, 0.222), "y", 28, 0.008)
    for n in range(8):
        a = math.pi * n / 4
        m.lean(m.box("paint_graphite", (0.008, 0.180, 0.020), (x + 0.090 * math.sin(a), -0.110, 0.222 + 0.090 * math.cos(a))), math.degrees(a), "y")
    m.cyl("chrome", 0.014, 0.060, (x, -0.250, 0.222), "y", 16, 0.002)
    for s in (-1, 1):
        m.box("paint_graphite", (0.040, 0.190, 0.022), (x + s * 0.060, -0.110, 0.131), 0.003)
# Bins of small parts, three rows of them.
BITS = ("steel", "copper", "brass", "seam", "paint_coral", "canvas_white")
for r, z in enumerate((0.560, 0.690, 0.820)):
    for k in range(5):
        x = -0.340 + 0.170 * k
        tray(m, ("paint_sky", "paint_coral", "paint_sun")[r], x, -0.170, z, (0.160, 0.240, 0.110), 0.005)
        for n in range(7):
            m.box(BITS[(k + r * 2) % 6], (0.030, 0.026, 0.022), (x - 0.045 + 0.030 * (n % 4), -0.235 + 0.050 * (n % 3), z + 0.040 + 0.008 * (n % 3)))
        m.box("canvas_white", (0.070, 0.004, 0.026), (x, -0.292, z + 0.046), 0.001)
# Wire on reels.
for k in range(5):
    for h in range(2 + k % 2):
        reel(m, -0.344 + 0.172 * k, -0.150, 0.980 + 0.082 * h, 0.078, 0.078, ("copper", "apple_red", "paint_sky", "leaf_green", "paint_sun")[(k + h) % 5])
# Circuit boards, upright in a rack.
m.box("ash_wood", (0.820, 0.200, 0.030), (0, -0.140, 1.415), 0.004)
for k in range(13):
    x = -0.380 + 0.0633 * k
    m.box("moulded_green", (0.004, 0.180, 0.200), (x, -0.140, 1.520))
    for n in range(4):
        m.box(("seam", "seam", "steel", "copper")[n], (0.014, 0.036, 0.030), (x + 0.007, -0.205 + 0.045 * n, 1.480 + 0.030 * ((n * k) % 4)))
for k in range(5):
    carton(m, -0.336 + 0.168 * k, -0.120, 1.800, (0.156, 0.260, 0.120 + 0.060 * (k % 2)), "cardboard", ("canvas_white", "paint_sky")[k % 2])
S = FRONT + 0.012
m.cyl("canvas_white", 0.050, 0.010, (0, S, 2.310), "y", 28)
for n in range(8):
    a = math.pi * n / 4
    m.lean(m.box("canvas_white", (0.024, 0.008, 0.026), (0.056 * math.sin(a), S + 0.0005, 2.310 + 0.056 * math.cos(a)), 0.002), math.degrees(a), "y")
m.cyl("paint_sun", 0.020, 0.012, (0, S - 0.001, 2.310), "y", 20)
m.done()

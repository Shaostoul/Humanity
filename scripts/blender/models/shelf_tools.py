# A shelf of the tool shop: tool boxes, drills, rope, tape, screws, 0.92 x 2.44 x 0.62 m: the "shelf_tools" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_tools", size=SIZE)
rack(m, (0.120, 0.560, 0.980, 1.400, 1.800), "tank_blue")
# Tool boxes.
for k, c in enumerate(("apple_red", "paint_graphite", "paint_sky")):
    x = -0.290 + 0.290 * k
    m.box(c, (0.264, 0.220, 0.130), (x, -0.120, 0.186), 0.008)
    m.box(c, (0.268, 0.224, 0.046), (x, -0.120, 0.276), 0.014, 3)
    m.pipe("seam", 0.008, [(x - 0.060, -0.120, 0.298), (x - 0.055, -0.120, 0.340), (x + 0.055, -0.120, 0.340), (x + 0.060, -0.120, 0.298)], 0.015, 4, 8)
    for s in (-1, 1):
        m.box("chrome", (0.028, 0.008, 0.050), (x + s * 0.080, -0.234, 0.255), 0.002)
# Drills, each in its own colour.
for k, c in enumerate(("paint_sun", "leaf_green", "tank_blue", "paint_coral")):
    x = -0.315 + 0.210 * k
    m.cyl(c, 0.034, 0.150, (x, -0.130, 0.745), "y", 22, 0.008)
    m.cyl("seam", 0.022, 0.050, (x, -0.225, 0.745), "y", 18, 0.0, 0.014)
    m.cyl("steel", 0.005, 0.060, (x, -0.270, 0.745), "y", 10)
    m.lean(m.box("seam", (0.036, 0.046, 0.130), (x, -0.095, 0.670), 0.010, 3), -10, "x")
    m.box(c, (0.066, 0.100, 0.046), (x, -0.085, 0.585), 0.008)
# Rope in coils, tape.
for k, c in enumerate(("linen", "paint_sun", "cloth_moss")):
    for h in range(4):
        m.ring(c, 0.086 - 0.004 * (h % 2), 0.014, (-0.300 + 0.230 * k, -0.140, 0.995 + 0.024 * h), "z", 32, 8)
for k in range(2):
    for h in range(4):
        m.ring(("steel", "paint_coral", "seam", "paint_sky")[(h + k) % 4], 0.042, 0.018, (0.300 + 0.100 * k, -0.200, 0.994 + 0.030 * h), "z", 24, 8)
# Screws and nails in jars, hammers and pliers in a bin.
for k in range(5):
    for y in (-0.215, -0.110):
        jar(m, -0.366 + 0.096 * k, y, 1.400, 0.040, 0.120, ("steel", "brass", "copper", "steel", "seam")[k], "apple_red", None)
tray(m, "ash_wood", 0.270, -0.140, 1.400, (0.290, 0.280, 0.120), 0.010)
for k in range(5):
    x = 0.165 + 0.052 * k
    m.cyl(("ash_wood", "apple_red", "ash_wood", "paint_sun", "ash_wood")[k], 0.011, 0.240, (x, -0.140 + 0.030 * (k % 2), 1.540), "z", 12)
    if k % 2 == 0:
        m.cyl("steel", 0.014, 0.110, (x, -0.140, 1.665), "y", 14, 0.003)
    else:
        m.cyl("steel", 0.005, 0.120, (x, -0.110, 1.700), "z", 10)
for k in range(5):
    carton(m, -0.336 + 0.168 * k, -0.110, 1.800, (0.156, 0.280, 0.110 + 0.050 * ((k + 1) % 2)), "cardboard", ("paint_sun", "canvas_white")[k % 2])
S = FRONT + 0.012
m.lean(m.box("canvas_white", (0.022, 0.010, 0.150), (0, S, 2.300), 0.003), 32, "y")
m.lean(m.box("canvas_white", (0.090, 0.012, 0.036), (0.038, S, 2.362), 0.004), 32, "y")
m.done()

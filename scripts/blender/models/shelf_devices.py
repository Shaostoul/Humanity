# A shelf of the repair shop: radios, lamps, kettles, fans, put right and waiting, 0.92 x 2.44 x 0.62 m: the "shelf_devices" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_devices", size=SIZE)
rack(m, (0.120, 0.560, 0.980, 1.400, 1.800), "paint_sun")
# Fans.
for k in range(2):
    x = -0.220 + 0.440 * k
    m.cyl("paint_graphite", 0.090, 0.016, (x, -0.120, 0.128), "z", 28, 0.004)
    m.cyl("paint_graphite", 0.012, 0.130, (x, -0.090, 0.200), "z", 14)
    for y in (-0.180, -0.130):
        m.ring("chrome", 0.128, 0.004, (x, y, 0.360), "y", 40, 6)
        m.ring("chrome", 0.066, 0.002, (x, y, 0.360), "y", 32, 5)
    for n in range(12):
        a = math.pi * n / 6
        m.pipe("chrome", 0.0015, [(x + 0.024 * math.sin(a), -0.186, 0.360 + 0.024 * math.cos(a)), (x + 0.128 * math.sin(a), -0.180, 0.360 + 0.128 * math.cos(a))], 0.0, 1, 4)
    for n in range(4):
        a = math.pi * n / 2 + 0.4
        m.lean(m.box(("paint_sky", "paint_coral")[k], (0.056, 0.006, 0.090), (x + 0.064 * math.sin(a), -0.155, 0.360 + 0.064 * math.cos(a)), 0.002), math.degrees(a), "y")
    m.cyl("paint_graphite", 0.030, 0.070, (x, -0.120, 0.360), "y", 20, 0.006)
# Radios.
for k, c in enumerate(("ash_wood", "paint_coral", "canvas_mint")):
    x = -0.290 + 0.290 * k
    m.box(c, (0.260, 0.130, 0.170), (x, -0.160, 0.645), 0.014, 4)
    m.cyl("seam", 0.056, 0.008, (x - 0.058, -0.226, 0.645), "y", 28)
    for r in (0.022, 0.040, 0.054):
        m.ring("steel", r, 0.003, (x - 0.058, -0.231, 0.645), "y", 28, 5)
    m.box("canvas_white", (0.096, 0.006, 0.040), (x + 0.060, -0.226, 0.682), 0.002)
    for s in (-1, 1):
        m.cyl("brass", 0.016, 0.016, (x + 0.060 + s * 0.026, -0.232, 0.615), "y", 18, 0.003)
    m.pipe("chrome", 0.003, [(x + 0.110, -0.120, 0.730), (x + 0.125, -0.110, 0.920)], 0.0, 1, 6)
# Kettles and pans.
for k, c in enumerate(("steel", "apple_red", "canvas_sky", "steel")):
    x = -0.310 + 0.206 * k
    m.turned(c, [(0.0, 0.0), (0.072, 0.0), (0.082, 0.020), (0.078, 0.080), (0.050, 0.128), (0.030, 0.136), (0.012, 0.140), (0.012, 0.156), (0.0, 0.160)], (x, -0.140, 0.980), "z", 32)
    m.pipe(c, 0.011, [(x + 0.060, -0.140, 1.030), (x + 0.088, -0.140, 1.070), (x + 0.100, -0.140, 1.100)], 0.015, 4, 8)
    m.pipe("seam", 0.008, [(x - 0.060, -0.140, 1.080), (x - 0.040, -0.140, 1.190), (x + 0.040, -0.140, 1.190), (x + 0.050, -0.140, 1.100)], 0.040, 5, 8)
# Desk lamps.
for k, c in enumerate(("paint_sun", "paint_graphite", "leaf_green", "paint_cream")):
    x = -0.330 + 0.215 * k
    m.cyl(c, 0.052, 0.016, (x, -0.120, 1.408), "z", 24, 0.004)
    m.pipe(c, 0.007, [(x, -0.100, 1.410), (x - 0.030, -0.070, 1.540), (x + 0.020, -0.150, 1.640)], 0.020, 4, 8)
    m.cyl(c, 0.062, 0.070, (x + 0.024, -0.165, 1.630), "z", 24, 0.0, 0.020)
    m.dome("milk_glass", 0.028, 0.030, (x + 0.024, -0.165, 1.592), "z", 16, 6)
# Screens, and boxes of what was mended.
for k in range(3):
    x = -0.290 + 0.290 * k
    m.box("abs_grey", (0.250, 0.022, 0.170), (x, -0.130, 1.930), 0.006)
    m.box("screen_glass", (0.226, 0.004, 0.144), (x, -0.142, 1.932))
    m.box("abs_grey", (0.030, 0.030, 0.060), (x, -0.120, 1.830), 0.003)
    m.box("abs_grey", (0.120, 0.110, 0.010), (x, -0.120, 1.805), 0.003)
S = FRONT + 0.012
m.box("canvas_white", (0.150, 0.010, 0.090), (0, S, 2.300), 0.006)
m.cyl("paint_sun", 0.030, 0.012, (-0.034, S - 0.001, 2.300), "y", 24)
for s in (-1, 1):
    m.cyl("paint_sun", 0.010, 0.012, (0.040 + s * 0.018, S - 0.001, 2.285), "y", 14)
m.pipe("canvas_white", 0.004, [(0.050, S, 2.340), (0.080, S, 2.400)], 0.0, 1, 6)
m.done()

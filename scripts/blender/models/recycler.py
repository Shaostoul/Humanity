# A recycler, 0.70 x 1.20 x 0.70 m: the "recycler" row of data/machines/*.ron. Scrap goes in at the top,
# is cut up, melted and comes out as beads: the hopper with its lid, the cutters' window, the hot
# chamber's round door, and the drawer the beads fall into. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("recycler", size=(0.70, 1.20, 0.70))
F = -0.320

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.030, 0.040, (x * 0.280, y * 0.270, 0.020), "z", 20, 0.004)
m.box("paint_graphite", (0.700, 0.660, 0.360), (0, 0.010, 0.220), 0.010, 4)
m.box("paint_light", (0.700, 0.660, 0.460), (0, 0.010, 0.635), 0.012, 4)
m.box("seam", (0.688, 0.648, 0.006), (0, 0.010, 0.4025))

# The hopper: four sloped sides standing on the body, a lid with a bar to lift it by.
m.box("paint_graphite", (0.560, 0.520, 0.170), (0, 0.010, 0.945), 0.020, 4)
m.box("paint_graphite", (0.700, 0.660, 0.090), (0, 0.010, 1.070), 0.016, 4)
m.box("seam", (0.660, 0.620, 0.006), (0, 0.010, 1.117))
m.box("paint_light", (0.690, 0.530, 0.034), (0, -0.050, 1.136), 0.012, 4)
m.box("paint_graphite", (0.690, 0.106, 0.030), (0, 0.282, 1.130), 0.008)  # a fixed strip behind the lid
m.pipe("brushed_steel", 0.009, [(-0.140, -0.200, 1.150), (-0.140, -0.200, 1.190), (0.140, -0.200, 1.190), (0.140, -0.200, 1.150)], 0.014, 6, 14)
for x in (-0.220, 0.220):
    m.cyl("brushed_steel", 0.012, 0.080, (x, 0.222, 1.142), "x", 20, 0.002)
m.box("hazard", (0.420, 0.003, 0.030), (0, -0.2515, 0.930))
for k in range(9):
    m.box("seam", (0.020, 0.004, 0.0305), (-0.190 + 0.0475 * k, -0.2515, 0.930))

# The hot chamber's round door on its hinge, with a small window, a wheel to close it.
m.cyl("rubber", 0.152, 0.012, (-0.110, F - 0.002, 0.640), "y", 56)
m.cyl("brushed_steel", 0.146, 0.030, (-0.110, F - 0.014, 0.640), "y", 64, 0.008)
m.ring("steel", 0.052, 0.008, (-0.110, F - 0.030, 0.640), "y", 40, 10)
m.cyl("dark_glass", 0.048, 0.008, (-0.110, F - 0.030, 0.640), "y", 40)
m.box("brushed_steel", (0.040, 0.030, 0.090), (-0.268, F - 0.010, 0.640), 0.004)
for k in range(6):
    a = math.radians(60 * k + 30)
    m.cyl("steel", 0.010, 0.012, (-0.110 + 0.115 * math.cos(a), F - 0.034, 0.640 + 0.115 * math.sin(a)), "y", 6, 0.001)

# On the right: the screen, the start and the stop.
m.box("abs_grey", (0.170, 0.010, 0.230), (0.210, F - 0.004, 0.690), 0.005)
m.box("screen_glass", (0.140, 0.004, 0.100), (0.210, F - 0.010, 0.740), 0.004)
for k in range(4):
    m.box("green_lit", (0.022, 0.002, 0.012 + 0.014 * k), (0.165 + 0.030 * k, F - 0.0125, 0.712 + 0.007 * k))
m.cyl("green_lit", 0.010, 0.008, (0.170, F - 0.011, 0.630), "y", 24, 0.002)
m.cyl("hazard", 0.024, 0.008, (0.235, F - 0.010, 0.625), "y", 32, 0.002)
m.cyl("pipe_red", 0.016, 0.024, (0.235, F - 0.020, 0.625), "y", 32, 0.005)

# Below: the spout, and the drawer the beads fall in, with a window onto them.
drawer = m.box("paint_light", (0.560, 0.024, 0.250), (0, F - 0.006, 0.215), 0.008)
m.cut(drawer, (0.400, 0.100, 0.060), (0, F - 0.006, 0.160))
m.box("steel", (0.400, 0.010, 0.060), (0, F + 0.004, 0.160))
for k in range(20):
    m.dome("brushed_steel", 0.012, 0.010, (-0.186 + 0.0196 * k, F - 0.001, 0.146 + 0.011 * (k * 7 % 3)), "y", 10, 6)
m.box("clear_glass", (0.404, 0.004, 0.064), (0, F - 0.011, 0.160))
m.pipe("brushed_steel", 0.007, [(-0.130, F - 0.014, 0.290), (-0.130, F - 0.040, 0.290), (0.130, F - 0.040, 0.290), (0.130, F - 0.014, 0.290)], 0.012, 6, 12)
for s in (-1, 1):
    for k in range(6):
        m.box("seam", (0.003, 0.240, 0.010), (s * 0.3505, 0.080, 0.540 + 0.026 * k))

# Where the bead pipe comes in (the row's port): a steel collar.
m.cyl("brushed_steel", 0.044, 0.018, (0.240, 0.284, 1.152), "z", 36, 0.003)

m.done()

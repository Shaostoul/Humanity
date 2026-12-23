# A cooker's hob on its cupboard, 0.80 x 0.90 x 0.70 m: the "stove" row of data/machines/*.ron. Black
# glass with four rings under it, four knobs along the front, two deep drawers for the pans. No maker's
# design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("stove", size=(0.80, 0.90, 0.70))
F = -0.325

m.box("seam", (0.76, 0.58, 0.090), (0, 0.035, 0.045))
m.box("paint_light", (0.80, 0.650, 0.780), (0, 0.020, 0.480), 0.006)
m.box("brushed_steel", (0.80, 0.690, 0.022), (0, 0.004, 0.881), 0.006)
m.box("dark_glass", (0.770, 0.600, 0.008), (0, 0.030, 0.896), 0.003)

# Four rings, a fine grey line each, a cross in the middle to set the pan by.
for x, y, r in ((-0.200, -0.110, 0.105), (0.200, -0.110, 0.085), (-0.200, 0.170, 0.075), (0.200, 0.170, 0.105)):
    for q in (r, r * 0.55):
        m.ring("abs_grey", q, 0.0016, (x, y, 0.8995), "z", 48, 4, 0.4)
    m.box("abs_grey", (0.030, 0.0025, 0.001), (x, y, 0.9))
    m.box("abs_grey", (0.0025, 0.030, 0.001), (x, y, 0.9))

# The knobs on their band, a mark on each, and the lamp that says a ring is hot.
m.box("brushed_steel", (0.790, 0.014, 0.100), (0, F + 0.012, 0.815), 0.004)
for x in (-0.270, -0.120, 0.120, 0.270):
    m.cyl("abs_grey", 0.030, 0.004, (x, F + 0.004, 0.815), "y", 40, 0.001)
    m.cyl("paint_graphite", 0.022, 0.030, (x, F - 0.010, 0.815), "y", 40, 0.004)
    m.box("abs_white", (0.003, 0.002, 0.016), (x, F - 0.0255, 0.826))
m.cyl("amber_lit", 0.005, 0.004, (0, F + 0.004, 0.815), "y", 20, 0.001)

# Two pan drawers with bar handles.
for z, high in ((0.590, 0.330), (0.260, 0.310)):
    m.box("paint_light", (0.780, 0.020, high), (0, F + 0.010, z), 0.006)
    m.pipe("brushed_steel", 0.006, [(-0.180, F + 0.004, z + high / 2 - 0.050), (-0.180, F - 0.022, z + high / 2 - 0.050), (0.180, F - 0.022, z + high / 2 - 0.050), (0.180, F + 0.004, z + high / 2 - 0.050)], 0.014, 6, 12)

m.done()

# The ship's power where it comes into the home, 0.40 x 0.60 x 0.12 m on the wall: the "trunk_power" row
# of data/machines/*.ron. A steel board with a clear lid over its switches: the main one, a row of small
# ones, a meter, three cables in from above. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("trunk_power", size=(0.40, 0.60, 0.12))
F = -0.050

m.box("paint_light", (0.400, 0.094, 0.540), (0, 0.010, 0.270), 0.008)
m.box("paint_graphite", (0.340, 0.004, 0.470), (0, F + 0.012, 0.275), 0.004)
# The meter, then the main switch, then two rows of small ones.
m.box("abs_grey", (0.110, 0.014, 0.080), (-0.090, F + 0.006, 0.440), 0.004)
m.box("screen_glass", (0.080, 0.004, 0.034), (-0.090, F - 0.002, 0.452), 0.002)
for k in range(5):
    m.box("green_lit", (0.008, 0.002, 0.016), (-0.116 + 0.013 * k, F - 0.0045, 0.452))
m.box("abs_white", (0.110, 0.016, 0.080), (0.090, F + 0.005, 0.440), 0.004)
m.box("pipe_red", (0.060, 0.020, 0.022), (0.090, F - 0.004, 0.452), 0.004)
for r in range(2):
    m.box("abs_white", (0.300, 0.014, 0.082), (0, F + 0.006, 0.310 - 0.125 * r), 0.003)
    for k in range(9):
        x = -0.132 + 0.033 * k
        m.box("seam", (0.001, 0.0145, 0.080), (x + 0.0165, F + 0.0055, 0.310 - 0.125 * r))
        m.box("seam", (0.014, 0.012, 0.022), (x, F - 0.002, 0.316 - 0.125 * r), 0.002)
        m.box("green_lit" if (k + r) % 5 else "seam", (0.008, 0.002, 0.004), (x, F - 0.0015, 0.290 - 0.125 * r))
m.box("clear_glass", (0.352, 0.004, 0.484), (0, F - 0.012, 0.275), 0.001)
for s in (-1, 1):
    m.box("paint_graphite", (0.010, 0.014, 0.490), (s * 0.178, F - 0.006, 0.275), 0.002)
    m.box("paint_graphite", (0.360, 0.014, 0.010), (0, F - 0.006, 0.275 + s * 0.242), 0.002)
m.box("hazard", (0.050, 0.003, 0.044), (0, F + 0.0095, 0.088), 0.001)
for x in (-0.100, 0.0, 0.100):
    m.cyl("abs_grey", 0.026, 0.026, (x, 0.010, 0.548), "z", 24, 0.003)
    m.cyl("rubber", 0.018, 0.050, (x, 0.010, 0.575), "z", 20)

m.done()

# An air handler hung under a ceiling, 1.831 x 0.242 x 0.56 m: the "air_handler" row of
# data/machines/home_cell.ron. It blows a room's air over a cold coil and gives the water it wrings out
# back: a sheet metal case, a slotted grille along the front, two fans behind it, two copper lines and a
# drain at the end. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("air_handler", size=(1.831, 0.242, 0.56))
F = -0.280

case = m.box("paint_light", (1.740, 0.552, 0.222), (-0.020, 0.002, 0.121), 0.010, 4)
m.cut(case, (1.560, 0.160, 0.130), (-0.020, F + 0.050, 0.120))
m.box("seam", (1.560, 0.004, 0.130), (-0.020, F + 0.126, 0.120))
for k in range(5):
    m.box("abs_white", (1.560, 0.050, 0.005), (-0.020, F + 0.034, 0.072 + 0.024 * k), 0.002)
for x in (-0.420, 0.380):
    m.cyl("abs_grey", 0.056, 0.500, (x, F + 0.090, 0.120), "x", 32)
    for k in range(9):
        m.ring("paint_graphite", 0.056, 0.003, (x - 0.240 + 0.060 * k, F + 0.090, 0.120), "x", 28, 4)
for x in (-0.300, 0.260):
    m.box("abs_white", (0.010, 0.050, 0.130), (x, F + 0.034, 0.120))

# The hangers it is held by, the lines at its right end, the lamp.
for x in (-0.760, 0.720):
    for y in (-0.180, 0.180):
        m.box("steel", (0.060, 0.030, 0.006), (x, y, 0.236), 0.001)
        m.cyl("steel", 0.007, 0.012, (x, y, 0.236), "z", 6)
m.box("paint_graphite", (0.020, 0.300, 0.170), (0.858, 0.050, 0.115), 0.003)
for y, r in ((-0.020, 0.012), (0.050, 0.009)):
    m.cyl("copper", r, 0.050, (0.888, y, 0.150), "x", 20, 0.001)
    m.cyl("brass", r + 0.006, 0.016, (0.878, y, 0.150), "x", 6, 0.001)
m.cyl("abs_white", 0.013, 0.046, (0.888, 0.140, 0.050), "x", 20, 0.001)
m.cyl("green_lit", 0.005, 0.004, (0.800, F - 0.001, 0.045), "y", 16)

m.done()

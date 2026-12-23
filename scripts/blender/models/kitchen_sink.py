# A kitchen sink in its own cupboard, 0.60 m wide and 0.50 m deep, the worktop at 0.86 m and the tap's
# neck to 1.12 m: the "kitchen_sink" row of data/machines/home_cell.ron. A plinth set back for the feet,
# two doors, a stone-like top with a steel bowl let into it, a tap with one lever. No maker's design,
# name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("kitchen_sink", size=(0.60, 1.12, 0.50))
TOP = 0.86                                        # the worktop's upper face
BX, BY, BD = 0.40, 0.30, 0.17                     # the bowl: its width, its depth front to back, how deep
CY = -0.030                                       # the bowl sits a little forward of the middle
F = -0.25                                         # the worktop's front edge

# The cupboard: a plinth, the carcass as a shell round the bowl, two doors with bar handles.
m.box("seam", (0.58, 0.40, 0.10), (0, 0.045, 0.05))
m.box("paint_cream", (0.564, 0.018, 0.720), (0, 0.240, 0.460))
for x in (-1, 1):
    m.box("paint_cream", (0.018, 0.480, 0.720), (x * 0.290, 0.009, 0.460), 0.001)
    m.box("paint_cream", (0.292, 0.020, 0.712), (x * 0.1485, F + 0.030, 0.460), 0.004)
    m.box("paint_cream", (0.200, 0.006, 0.612), (x * 0.1485, F + 0.019, 0.460), 0.0025)
    m.pipe("brushed_steel", 0.005, [(x * 0.030, F + 0.022, 0.560), (x * 0.030, F - 0.004, 0.560), (x * 0.030, F - 0.004, 0.720), (x * 0.030, F + 0.022, 0.720)], 0.010)
m.box("seam", (0.560, 0.006, 0.714), (0, F + 0.044, 0.460))
m.box("seam", (0.560, 0.420, 0.006), (0, 0.010, 0.120))

# The worktop with the bowl's hole in it, and the upstand at the wall.
T = 0.036
m.cut(m.box("worktop", (0.60, 0.50, T), (0, 0, TOP - T / 2), 0.004), (BX, BY, 0.2), (0, CY, TOP))
m.box("worktop", (0.60, 0.014, 0.050), (0, 0.243, TOP + 0.024), 0.003)

# The bowl: a rim on the worktop, four sides, a floor, the waste.
r = 0.018
for x in (-1, 1):
    m.box("brushed_steel", (r, BY + 2 * r, 0.004), (x * (BX / 2 + r / 2 - 0.002), CY, TOP + 0.001), 0.0015)
    m.box("brushed_steel", (BX + 2 * r, r, 0.004), (0, CY + x * (BY / 2 + r / 2 - 0.002), TOP + 0.001), 0.0015)
    m.box("brushed_steel", (0.003, BY, BD), (x * (BX / 2 - 0.0015), CY, TOP - BD / 2), 0.0005)
    m.box("brushed_steel", (BX, 0.003, BD), (0, CY + x * (BY / 2 - 0.0015), TOP - BD / 2), 0.0005)
m.box("brushed_steel", (BX, BY, 0.003), (0, CY, TOP - BD), 0.0005)
m.ring("chrome", 0.038, 0.004, (0, CY + 0.02, TOP - BD + 0.003), "z", 40, 8, 0.6)
m.cyl("seam", 0.034, 0.003, (0, CY + 0.02, TOP - BD + 0.002), "z", 32)
for k in range(-1, 2):
    m.box("chrome", (0.060 - 0.008 * abs(k), 0.004, 0.003), (0, CY + 0.02 + k * 0.016, TOP - BD + 0.0035))

# The tap: a base, a swan neck to 1.12 m, one lever on the right.
Y = 0.178
m.cyl("chrome", 0.026, 0.008, (0, Y, TOP + 0.004), "z", 40, 0.002)
m.cyl("chrome", 0.020, 0.075, (0, Y, TOP + 0.045), "z", 36, 0.003)
m.pipe("chrome", 0.0105, [(0, Y, TOP + 0.080), (0, Y, 1.1095), (0, Y - 0.170, 1.1095), (0, Y - 0.170, 1.020)], 0.085, 14, 16)
m.cyl("chrome", 0.0125, 0.022, (0, Y - 0.170, 1.018), "z", 24, 0.002)
m.cyl("chrome", 0.013, 0.030, (0.030, Y, TOP + 0.055), "x", 24, 0.003)
m.pipe("chrome", 0.005, [(0.042, Y, TOP + 0.058), (0.105, Y - 0.018, TOP + 0.092)], sides=12)

m.done()

# A tall fridge and freezer, 0.84 x 1.80 x 0.57 m: the "freezer" row of data/machines/home_cell.ron and
# home_solo.ron. Two steel doors over two freezer drawers, dark gaskets between them, long bar handles, a
# small lit panel with its temperature marks. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("freezer", size=(0.84, 1.80, 0.57))
F = -0.285

# The body, its foot and grille, the hinge covers on top.
m.box("paint_graphite", (0.836, 0.500, 1.720), (0, 0.035, 0.920), 0.006)
m.box("seam", (0.800, 0.470, 0.060), (0, 0.040, 0.030))
for k in range(14):
    m.box("paint_graphite", (0.040, 0.008, 0.034), (-0.364 + 0.056 * k, F + 0.090, 0.034), 0.002)
for x in (-1, 1):
    m.box("abs_grey", (0.090, 0.110, 0.020), (x * 0.360, F + 0.075, 1.790), 0.005)

# The doors and drawers: brushed steel with rounded edges, each on its gasket.
FACES = ((-0.2085, 1.240, 0.413, 1.080), (0.2085, 1.240, 0.413, 1.080), (0.0, 0.542, 0.830, 0.300), (0.0, 0.230, 0.830, 0.312))
for x, z, w, h in FACES:
    m.box("rubber", (w - 0.016, 0.016, h - 0.016), (x, F + 0.082, z), 0.002)
    m.box("door_steel", (w, 0.052, h), (x, F + 0.050, z), 0.010, 4)

# Handles: two tall bars by the middle, one along the top of each drawer.
for x in (-1, 1):
    m.cyl("chrome", 0.0095, 0.640, (x * 0.042, F + 0.0095, 1.200), "z", 24, 0.002)
    for z in (0.915, 1.485):
        m.cyl("brushed_steel", 0.007, 0.022, (x * 0.042, F + 0.018, z), "y", 16)
for z in (0.650, 0.340):
    m.cyl("chrome", 0.0095, 0.620, (0, F + 0.0095, z), "x", 24, 0.002)
    for x in (-0.270, 0.270):
        m.cyl("brushed_steel", 0.007, 0.022, (x, F + 0.018, z), "y", 16)

# The panel in the left door: dark glass, two rows of marks lit, one light.
m.box("dark_glass", (0.110, 0.006, 0.190), (-0.250, F + 0.0225, 1.450), 0.002)
for k in range(5):
    m.box("blue_lit" if k < 3 else "abs_grey", (0.010, 0.002, 0.016), (-0.278 + 0.014 * k, F + 0.0190, 1.500))
    m.box("blue_lit" if k < 4 else "abs_grey", (0.010, 0.002, 0.016), (-0.278 + 0.014 * k, F + 0.0190, 1.452))
m.cyl("green_lit", 0.0035, 0.002, (-0.250, F + 0.0190, 1.396), "y", 16)

m.done()

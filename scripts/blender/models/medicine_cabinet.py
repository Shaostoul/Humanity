# A cabinet for medicines on wheels, 0.719 x 1.001 x 0.749 m: the "medicine_cabinet" row of data/machines/catalog.ron, for
# who has not downloaded the finer one (data/models/packs.ron). Six drawers told apart by the colour of their
# edge, a lock, a top with a rim, a bar to push it by. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("medicine_cabinet", size=(0.719, 1.001, 0.749))
W, D = 0.719, 0.749
F = -D / 2 + 0.010

for x in (-0.260, 0.260):
    for y in (-0.285, 0.300):
        m.cyl("rubber", 0.050, 0.026, (x, y, 0.050), "y", 32, 0.005)
        m.cyl("abs_grey", 0.030, 0.030, (x, y, 0.050), "y", 24, 0.003)
        m.box("steel", (0.040, 0.040, 0.050), (x, y, 0.112), 0.005)
m.box("abs_grey", (0.640, 0.700, 0.050), (0, 0.010, 0.150), 0.014, 3)
m.box("paint_light", (0.610, 0.664, 0.720), (0, 0.022, 0.530), 0.010, 3)

# The drawers: a dark gap round each, a coloured edge, a shallow grip.
z = 0.190
for high, c in ((0.190, "paint_sky"), (0.150, "moulded_green"), (0.110, "paint_sun"), (0.085, "paint_coral"), (0.085, "canvas_mint"), (0.070, "abs_white")):
    m.box("seam", (0.596, 0.008, high), (0, F + 0.050, z + high / 2))
    m.box("abs_white", (0.584, 0.030, high - 0.010), (0, F + 0.036, z + high / 2), 0.006, 3)
    m.box(c, (0.584, 0.006, 0.014), (0, F + 0.019, z + high - 0.016), 0.002)
    m.box("paint_graphite", (0.160, 0.008, 0.016), (0, F + 0.019, z + high - 0.036), 0.003)
    z += high

# The top with its rim, the lock, the bar, a small bin and a box of gloves on top.
m.box("abs_white", (0.660, 0.724, 0.026), (0, 0.010, 0.905), 0.010, 3)
m.box("abs_white", (0.640, 0.016, 0.050), (0, 0.360, 0.938), 0.005)
for x in (-1, 1):
    m.box("abs_white", (0.016, 0.460, 0.050), (x * 0.318, 0.134, 0.938), 0.005)
m.cyl("chrome", 0.011, 0.010, (0.250, F + 0.018, 0.860), "y", 20, 0.002)
for y in (-0.170, 0.190):
    m.box("steel", (0.060, 0.022, 0.022), (W / 2 - 0.046, y, 0.820), 0.004)
m.cyl("chrome", 0.0125, 0.420, (W / 2 - 0.0130, 0.010, 0.820), "y", 24, 0.003)
m.box("canvas_sky", (0.220, 0.110, 0.074), (-0.170, 0.200, 0.955), 0.006)
m.box("petal_white", (0.090, 0.060, 0.010), (-0.170, 0.200, 0.994), 0.003)
m.cyl("moulded_green", 0.045, 0.080, (0.160, 0.190, 0.958), "z", 28, 0.004)
m.box("steel", (0.240, 0.160, 0.014), (0.020, -0.090, 0.925), 0.006)

m.done()

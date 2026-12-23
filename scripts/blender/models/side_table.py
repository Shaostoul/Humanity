# A low table, 1.32 x 0.46 x 0.80 m: the "side_table" row of data/machines/*.ron. An oak top on four
# splayed legs, a slatted shelf under it with a bowl and three books. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("side_table", size=(1.32, 0.46, 0.80))

for k in range(6):
    m.box("oak", (1.320, 0.1326, 0.028), (0, -0.33335 + 0.13334 * k, 0.446), 0.004)
for x in (-1, 1):
    m.box("oak", (0.030, 0.640, 0.060), (x * 0.540, 0, 0.402), 0.004)
    for y in (-1, 1):
        m.pipe("oak", 0.020, [(x * 0.615, y * 0.355, 0.0), (x * 0.560, y * 0.300, 0.425)], 0.01, 2, 24)
    m.cyl("oak", 0.010, 0.640, (x * 0.592, 0, 0.170), "y", 16)
for y in (-1, 1):
    m.box("oak", (1.060, 0.024, 0.060), (0, y * 0.300, 0.402), 0.004)
for k in range(6):
    m.box("oak", (1.170, 0.052, 0.014), (0, -0.225 + 0.090 * k, 0.187), 0.003)

# On the shelf: a bowl, and three books.
Z = 0.194
m.turned("ceramic", [(0.0, 0.0), (0.050, 0.0), (0.054, 0.008), (0.100, 0.040), (0.130, 0.082), (0.126, 0.084), (0.094, 0.046), (0.046, 0.016), (0.0, 0.014)], (0.290, 0.0, Z), "z", 48)
for cover, w, d, t, z, x in (("pipe_blue", 0.290, 0.220, 0.032, 0.016, -0.300), ("moulded_green", 0.260, 0.190, 0.026, 0.045, -0.292), ("pipe_red", 0.220, 0.160, 0.020, 0.068, -0.306)):
    m.box("linen", (w - 0.010, d - 0.010, t - 0.006), (x, 0.010, Z + z))
    m.box(cover, (w, d, 0.003), (x, 0.010, Z + z + t / 2 - 0.0015), 0.0008)
    m.box(cover, (w, d, 0.003), (x, 0.010, Z + z - t / 2 + 0.0015), 0.0008)
    m.box(cover, (w, 0.004, t), (x, 0.010 + d / 2 - 0.002, Z + z), 0.0012)

m.done()

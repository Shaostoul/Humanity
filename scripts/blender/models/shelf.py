# A low shelf unit, 0.90 x 0.90 x 0.56 m: the "shelf" row of data/machines/*.ron. Oak, two boards with
# storage boxes, folded cloth and jars on them. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("shelf", size=(0.90, 0.90, 0.56))
F = -0.280

for x in (-1, 1):
    m.box("oak", (0.024, 0.550, 0.870), (x * 0.433, 0, 0.435), 0.004)
m.box("oak", (0.900, 0.560, 0.030), (0, 0, 0.885), 0.006, 3)
m.box("oak", (0.842, 0.012, 0.800), (0, 0.269, 0.470))
m.box("oak", (0.842, 0.020, 0.060), (0, F + 0.030, 0.030), 0.002)
for z in (0.073, 0.473):
    m.box("oak", (0.842, 0.530, 0.026), (0, 0, z), 0.003)
# Below: two boxes with a finger hole. Above: folded cloth, four lidded jars.
for x, c in ((-0.212, "moulded_green"), (0.212, "tank_blue")):
    m.box(c, (0.390, 0.440, 0.260), (x, -0.020, 0.216), 0.016, 3)
    m.box(c, (0.404, 0.452, 0.030), (x, -0.020, 0.340), 0.008, 3)
    m.box("seam", (0.090, 0.004, 0.024), (x, F + 0.0395, 0.270), 0.001)
for k, c in enumerate(("linen", "quilt", "blanket", "linen")):
    m.cushion(c, (0.340 - 0.010 * (k % 2), 0.300, 0.062), (-0.215, -0.060, 0.514 + 0.052 * k), 0.30, 0.18, 36, 10)
for x, y, c in ((0.080, -0.150, "firebrick"), (0.215, -0.150, "moulded_green"), (0.350, -0.150, "paint_cream"), (0.148, 0.000, "oak"), (0.283, 0.000, "firebrick")):
    m.turned("milk_glass", [(0.0, 0.0), (0.050, 0.0), (0.054, 0.006), (0.054, 0.140), (0.046, 0.160), (0.0, 0.160)], (x, y, 0.486), "z", 32)
    m.turned("steel", [(0.0, 0.158), (0.050, 0.158), (0.050, 0.180), (0.047, 0.183), (0.0, 0.183)], (x, y, 0.486), "z", 32)
    m.box(c if c != "oak" else "linen", (0.056, 0.004, 0.050), (x, y - 0.0535, 0.560), 0.001)

m.done()

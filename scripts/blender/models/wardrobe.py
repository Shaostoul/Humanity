# A wardrobe, 0.94 x 2.00 x 0.59 m: the "wardrobe" row of data/machines/*.ron. Oak, two framed doors over
# one long drawer, a plinth set back and a plain cornice. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("wardrobe", size=(0.94, 2.00, 0.59))
F = -0.295

m.box("seam", (0.860, 0.500, 0.080), (0, 0.030, 0.040))
m.box("oak", (0.900, 0.550, 1.870), (0, 0.020, 1.010), 0.003)
m.box("oak", (0.940, 0.590, 0.030), (0, 0, 1.985), 0.008, 3)
m.box("oak", (0.920, 0.570, 0.026), (0, 0.010, 1.958), 0.006)
m.box("seam", (0.880, 0.004, 1.830), (0, F + 0.0435, 1.010))

def leaf(x, z, w, h, rail):
    """A framed door or drawer front: two stiles, two rails and the panel set back between them."""
    y = F + 0.032
    for s in (-1, 1):
        m.box("oak", (rail, 0.022, h), (x + s * (w - rail) / 2, y, z), 0.003)
        m.box("oak", (w - 2 * rail, 0.022, rail), (x, y, z + s * (h - rail) / 2), 0.003)
    m.box("oak", (w - 2 * rail + 0.004, 0.010, h - 2 * rail + 0.004), (x, y + 0.004, z))

for x in (-1, 1):
    leaf(x * 0.222, 1.150, 0.438, 1.540, 0.070)
    # A bar handle on two feet, and three hinges' knuckles at the outer edge.
    m.cyl("brass", 0.006, 0.220, (x * 0.040, F + 0.002, 1.120), "z", 20, 0.001)
    for z in (1.035, 1.205):
        m.cyl("brass", 0.0045, 0.020, (x * 0.040, F + 0.012, z), "y", 16)
    for z in (0.500, 1.150, 1.800):
        m.cyl("brass", 0.006, 0.060, (x * 0.4435, F + 0.036, z), "z", 16)
leaf(0, 0.231, 0.882, 0.280, 0.050)
for x in (-0.220, 0.220):
    m.cyl("brass", 0.006, 0.018, (x, F + 0.014, 0.231), "y", 16)
    m.turned("brass", [(0.0, 0.0), (0.014, 0.001), (0.017, 0.007), (0.012, 0.013), (0.0, 0.014)], (x, F + 0.014, 0.231), "y", 28)

m.done()

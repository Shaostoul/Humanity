# A nightstand, 0.56 x 0.55 x 0.45 m: the "nightstand" row of data/machines/*.ron. Oak, a drawer over an
# open shelf with two books on it, on short legs. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("nightstand", size=(0.56, 0.55, 0.45))
F = -0.225

m.box("oak", (0.560, 0.450, 0.024), (0, 0, 0.538), 0.006, 3)
for x in (-1, 1):
    m.box("oak", (0.020, 0.420, 0.410), (x * 0.258, 0.008, 0.322), 0.002)
    for y in (-1, 1):
        m.cyl("oak", 0.012, 0.122, (x * 0.236, 0.008 + y * 0.180, 0.061), "z", 24, 0.0, 0.018)
m.box("oak", (0.500, 0.014, 0.400), (0, 0.208, 0.322))
m.box("oak", (0.500, 0.412, 0.020), (0, 0.006, 0.128), 0.002)
m.box("oak", (0.500, 0.412, 0.016), (0, 0.006, 0.356), 0.002)

# The drawer, its shadow line and its knob.
m.box("seam", (0.496, 0.006, 0.158), (0, F + 0.034, 0.444))
m.box("oak", (0.488, 0.020, 0.150), (0, F + 0.022, 0.444), 0.005)
m.cyl("brass", 0.005, 0.016, (0, F + 0.006, 0.444), "y", 16)
m.turned("brass", [(0.0, 0.0), (0.011, 0.001), (0.014, 0.006), (0.010, 0.011), (0.0, 0.012)], (0, F + 0.012, 0.444), "y", 28)

# Two books lying on the shelf.
for cover, size, at in (("pipe_blue", (0.230, 0.160, 0.030), (-0.070, -0.020, 0.153)), ("pipe_red", (0.200, 0.140, 0.022), (-0.062, -0.030, 0.179))):
    x, y, z = at
    w, d, t = size
    m.box("linen", (w - 0.010, d - 0.010, t - 0.006), (x, y, z))
    m.box(cover, (w, d, 0.003), (x, y, z + t / 2 - 0.0015), 0.0008)
    m.box(cover, (w, d, 0.003), (x, y, z - t / 2 + 0.0015), 0.0008)
    m.box(cover, (0.004, d, t), (x - w / 2 + 0.002, y, z), 0.0012)

m.done()

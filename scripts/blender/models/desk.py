# A desk, 1.40 x 0.75 x 0.70 m: the "desk" row of data/machines/*.ron. An oak top on four legs set 24 mm in
# from its edges (the wall's skirting goes behind them, `clears_skirting`), a wide drawer in the middle
# and two small ones beside it. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("desk", size=(1.40, 0.75, 0.70))
F = -0.350

for k in range(5):
    m.box("oak", (1.400, 0.1392, 0.030), (0, -0.280 + 0.140 * k, 0.735), 0.003)
for x in (-1, 1):
    for y in (-1, 1):
        m.box("oak", (0.052, 0.052, 0.720), (x * 0.650, y * 0.300, 0.360), 0.006)
    m.box("oak", (0.022, 0.560, 0.120), (x * 0.650, 0, 0.660), 0.003)
m.box("oak", (1.260, 0.022, 0.120), (0, 0.300, 0.660), 0.003)
m.box("oak", (1.260, 0.500, 0.012), (0, 0, 0.606))
m.box("seam", (1.250, 0.006, 0.112), (0, -0.300, 0.662))
for x, w in ((-0.460, 0.318), (0.0, 0.588), (0.460, 0.318)):
    m.box("oak", (w, 0.020, 0.106), (x, -0.314, 0.662), 0.004)
for x in (-0.460, -0.150, 0.150, 0.460):
    m.cyl("brass", 0.005, 0.014, (x, F + 0.022, 0.662), "y", 16)
    m.turned("brass", [(0.0, 0.0), (0.011, 0.001), (0.014, 0.006), (0.010, 0.011), (0.0, 0.012)], (x, F + 0.017, 0.662), "y", 28)

m.done()

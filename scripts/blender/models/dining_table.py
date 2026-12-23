# A dining table for six, 2.00 x 0.75 x 1.00 m: the "dining_table" row of data/machines/*.ron. A thick oak
# top of seven boards with a cross board at each end, on two trestles joined by a long bar. No maker's
# design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("dining_table", size=(2.00, 0.75, 1.00))

for k in range(7):
    m.box("oak", (1.800, 0.1422, 0.040), (0, -0.4286 + 0.14287 * k, 0.730), 0.003)
for x in (-1, 1):
    m.box("oak", (0.0990, 1.000, 0.040), (x * 0.9505, 0, 0.730), 0.004)
    m.box("oak", (0.100, 0.840, 0.070), (x * 0.680, 0, 0.675), 0.010, 3)
    m.box("oak", (0.100, 0.780, 0.070), (x * 0.680, 0, 0.035), 0.010, 3)
    for y in (-0.150, 0.150):
        m.box("oak", (0.080, 0.090, 0.580), (x * 0.680, y, 0.355), 0.008)
    # The bar's end comes through and is held by a wedge.
    m.box("oak", (0.030, 0.090, 0.026), (x * 0.770, 0, 0.250), 0.004)
m.box("oak", (1.640, 0.045, 0.110), (0, 0, 0.250), 0.006)
for x in (-1, 1):
    m.box("oak", (0.060, 0.300, 0.110), (x * 0.680, 0, 0.250), 0.005)

m.done()

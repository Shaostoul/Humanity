# Canisters that take carbon dioxide out of a sealed room's air, 0.60 x 0.70 x 0.30 m: the
# "co2_canisters" row of data/machines/*.ron. Six drums of the powder strapped in a rack, two rows of
# three, a hand fan's square mouth on top. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("co2_canisters", size=(0.60, 0.70, 0.30))

for x in (-1, 1):
    for y in (-1, 1):
        m.box("paint_graphite", (0.024, 0.024, 0.640), (x * 0.288, y * 0.138, 0.320), 0.003)
for z in (0.020, 0.325, 0.630):
    m.box("paint_graphite", (0.560, 0.270, 0.018), (0, 0, z), 0.002)
for z in (0.030, 0.335):
    for x in (-0.182, 0.0, 0.182):
        m.turned("paint_cream", [(0.0, z), (0.078, z), (0.084, z + 0.008), (0.084, z + 0.236), (0.078, z + 0.246), (0.0, z + 0.246)], (x, -0.010, 0), seg=36)
        m.turned("abs_grey", [(0.0, z + 0.244), (0.066, z + 0.244), (0.066, z + 0.262), (0.0, z + 0.262)], (x, -0.010, 0), seg=28)
        for h in (0.060, 0.186):
            m.ring("steel", 0.0845, 0.002, (x, -0.010, z + h), "z", 36, 4, 2.0)
        m.box("tank_blue", (0.070, 0.004, 0.070), (x, -0.0935, z + 0.122), 0.001)
        m.box("abs_white", (0.040, 0.004, 0.006), (x, -0.0950, z + 0.134))
        m.box("abs_white", (0.040, 0.004, 0.006), (x, -0.0950, z + 0.116))
    m.box("hazard", (0.556, 0.004, 0.024), (0, -0.140, z + 0.150), 0.001)
m.box("paint_light", (0.260, 0.180, 0.056), (0, 0.010, 0.667), 0.008)
m.box("seam", (0.200, 0.130, 0.004), (0, 0.010, 0.6945))
for k in range(7):
    m.box("paint_light", (0.200, 0.006, 0.006), (0, -0.044 + 0.018 * k, 0.6965))

m.done()

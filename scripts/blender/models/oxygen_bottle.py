# A bottle of oxygen, 0.23 m across and 1.35 m high: the "oxygen_bottle" row of data/machines/*.ron. A
# steel cylinder, white at the shoulder as oxygen's is in Europe (EN 1089-3), a valve with its wheel,
# a regulator with its gauge. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("oxygen_bottle", size=(0.23, 1.35, 0.23))

m.turned("paint_graphite", [(0.0, 0.0), (0.105, 0.0), (0.114, 0.010), (0.114, 1.000)], seg=56)
m.turned("abs_white", [(0.114, 1.000), (0.114, 1.040), (0.100, 1.110), (0.066, 1.165), (0.036, 1.190), (0.036, 1.205), (0.0, 1.205)], seg=56)
m.ring("steel", 0.040, 0.007, (0, 0, 1.196), "z", 36, 8)
m.cyl("brass", 0.017, 0.110, (0, 0, 1.255), "z", 24, 0.003)
m.turned("cast_iron", [(0.0, 1.312), (0.030, 1.312), (0.042, 1.318), (0.042, 1.336), (0.030, 1.342), (0.012, 1.350), (0.0, 1.350)], seg=12)
m.cyl("brass", 0.013, 0.050, (0, -0.030, 1.262), "y", 20, 0.002)
m.cyl("brushed_steel", 0.026, 0.040, (0, -0.066, 1.262), "y", 32, 0.004)
m.cyl("chrome", 0.024, 0.016, (0.030, -0.070, 1.300), "y", 32, 0.002)
m.cyl("abs_white", 0.020, 0.003, (0.030, -0.079, 1.300), "y", 28)
m.box("pipe_red", (0.002, 0.002, 0.016), (0.034, -0.081, 1.305))
m.cyl("tank_blue", 0.010, 0.020, (0, -0.095, 1.262), "y", 20, 0.003)
m.box("abs_white", (0.090, 0.004, 0.130), (0, -0.1125, 0.780), 0.001)
for k in range(4):
    m.box("seam", (0.062 - 0.008 * k, 0.003, 0.005), (-0.004 * k, -0.1145, 0.815 - 0.020 * k))

m.done()

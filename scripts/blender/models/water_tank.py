# A water tank 1.80 m across and 2.20 m tall: the "water_tank" row of data/machines/*.ron. A ribbed
# tank of moulded plastic with a shallow dome and a screw lid, an inlet high on its side and a tap low
# down, and a clear tube beside a scale that shows how full it is. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("water_tank", size=(1.80, 2.20, 1.80))
R = 0.865

# The shell, turned: a rounded foot, seven ribs, the shoulder, the dome, the neck.
line = [(0.0, 0.0), (R - 0.050, 0.0), (R - 0.012, 0.014), (R, 0.055)]
for k in range(7):
    z = 0.150 + k * 0.235
    line += [(R, z), (R + 0.024, z + 0.022), (R + 0.024, z + 0.075), (R, z + 0.097)]
line += [(R, 1.820), (R - 0.018, 1.880), (R - 0.075, 1.930), (0.600, 2.010), (0.330, 2.066), (0.262, 2.075), (0.262, 2.110), (0.0, 2.110)]
m.turned("tank_blue", line, seg=80)

# The lid with its grips, and the vent beside it.
m.cyl("paint_graphite", 0.285, 0.050, (0, 0, 2.130), "z", 64, 0.010)
m.cyl("paint_graphite", 0.200, 0.045, (0, 0, 2.170), "z", 48, 0.012)
for k in range(12):
    a = math.radians(30 * k)
    m.box("paint_graphite", (0.024, 0.024, 0.040), (0.286 * math.cos(a), 0.286 * math.sin(a), 2.130), 0.005)
m.cyl("paint_graphite", 0.030, 0.090, (0.480, 0.150, 2.060), "z", 24, 0.004)
m.cyl("paint_graphite", 0.045, 0.028, (0.480, 0.150, 2.110), "z", 24, 0.008)

# Water in, high on the right; the tap, low in front, on a brass flange with its lever.
m.cyl("paint_graphite", 0.052, 0.040, (0.40, -0.785, 1.745), "y", 32, 0.004)
m.pipe("brushed_steel", 0.021, [(0.40, -0.780, 1.745), (0.40, -0.868, 1.745), (0.40, -0.868, 0.060)], 0.05, 10, 16)
for z in (0.50, 1.10):
    m.box("paint_graphite", (0.070, 0.060, 0.024), (0.40, -0.845, z), 0.004)
m.cyl("brass", 0.045, 0.030, (0, -R - 0.004, 0.110), "y", 6, 0.003)
m.cyl("brass", 0.022, 0.040, (0, -R - 0.012, 0.110), "y", 24, 0.002)
m.box("pipe_red", (0.090, 0.010, 0.016), (0.030, -R - 0.020, 0.143), 0.004)

# How full: a clear tube with the water standing in it, on a white scale.
m.box("abs_white", (0.110, 0.012, 1.500), (-0.300, -0.848, 0.990), 0.004)
m.cyl("water", 0.010, 1.060, (-0.322, -0.862, 0.790), "z", 16)
m.cyl("clear_glass", 0.013, 1.460, (-0.322, -0.862, 0.990), "z", 16)
for z in (0.250, 1.730):
    m.box("paint_graphite", (0.040, 0.036, 0.034), (-0.322, -0.858, z), 0.004)
for k in range(13):
    m.box("seam", (0.040 if k % 3 == 0 else 0.022, 0.002, 0.005), (-0.278 + (0 if k % 3 == 0 else -0.009), -0.8545, 0.300 + k * 0.115))

m.done()

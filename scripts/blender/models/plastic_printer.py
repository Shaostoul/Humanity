# A plastic 3D printer, 0.61 x 1.295 x 0.61 m: the "plastic_printer" row of data/machines/*.ron. An
# open bright chamber behind a glass door: a warm bed, the print head on its two rails, a half made
# part; a hopper for the pellets on top, a drawer for finished things below. No maker's design, name or
# mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("plastic_printer", size=(0.61, 1.295, 0.61))
F = -0.285
LOW, HIGH = 0.440, 1.060  # the chamber's floor and roof

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.026, 0.035, (x * 0.245, y * 0.235, 0.0175), "z", 20, 0.004)
m.box("paint_light", (0.61, 0.57, LOW - 0.035), (0, 0.010, (LOW + 0.035) / 2), 0.010, 4)
m.box("paint_light", (0.61, 0.57, 0.100), (0, 0.010, HIGH + 0.050), 0.010, 4)
m.box("paint_light", (0.61, 0.020, 0.640), (0, 0.285, 0.750), 0.002)
for x in (-1, 1):
    m.box("paint_light", (0.030, 0.560, 0.640), (x * 0.290, 0.012, 0.750), 0.003)
m.box("abs_grey", (0.550, 0.006, 0.620), (0, 0.272, 0.750))
m.box("white_lit", (0.420, 0.014, 0.006), (0, -0.200, HIGH - 0.004), 0.002)

# In the chamber: the bed on its screws, the part on it, the head on its rails.
m.box("abs_grey", (0.420, 0.400, 0.014), (0, 0.020, 0.560), 0.004)
m.box("dark_glass", (0.400, 0.380, 0.004), (0, 0.020, 0.569), 0.001)
for x in (-1, 1):
    m.cyl("brushed_steel", 0.007, 0.600, (x * 0.235, 0.200, 0.750), "z", 16)
    m.cyl("brushed_steel", 0.006, 0.480, (x * 0.250, 0.010, 0.900), "y", 16)
m.cyl("brushed_steel", 0.006, 0.500, (0, -0.030, 0.900), "x", 16)
m.cyl("brushed_steel", 0.006, 0.500, (0, 0.010, 0.900), "x", 16)
m.box("paint_graphite", (0.070, 0.075, 0.090), (0.050, -0.010, 0.900), 0.008)
m.cyl("abs_white", 0.021, 0.006, (0.050, -0.050, 0.905), "y", 28, 0.002)
m.cyl("brass", 0.009, 0.026, (0.050, -0.010, 0.844), "z", 16, 0.001, r2=0.003)
m.pipe("rubber", 0.007, [(0.050, 0.030, 0.940), (0.050, 0.060, 1.020), (0.000, 0.230, 1.040)], 0.06, 8, 8)
m.turned("hazard", [(0.0, 0.572), (0.062, 0.572), (0.066, 0.590), (0.058, 0.680), (0.070, 0.780), (0.078, 0.8325), (0.072, 0.8325), (0.064, 0.780), (0.052, 0.700), (0.0, 0.690)], (0.0, 0.010, 0), seg=40)

# The glass door and its frame.
m.box("clear_glass", (0.510, 0.006, 0.590), (0, F - 0.004, 0.750))
for z in (LOW + 0.012, HIGH - 0.012):
    m.box("paint_graphite", (0.550, 0.016, 0.028), (0, F - 0.004, z), 0.004)
for x in (-1, 1):
    m.box("paint_graphite", (0.022, 0.016, 0.620), (x * 0.264, F - 0.004, 0.750), 0.004)
m.pipe("brushed_steel", 0.006, [(0.262, F - 0.008, 0.690), (0.262, F - 0.032, 0.690), (0.262, F - 0.032, 0.810), (0.262, F - 0.008, 0.810)], 0.012)

# The head of the machine: the screen, the lamp. On top: the pellet hopper and its lid.
m.box("screen_glass", (0.150, 0.006, 0.062), (-0.180, F + 0.008, HIGH + 0.050), 0.004)
for k in range(3):
    m.box("blue_lit", (0.090 - 0.022 * k, 0.002, 0.005), (-0.195 - 0.011 * k, F + 0.0045, HIGH + 0.066 - 0.016 * k))
m.cyl("green_lit", 0.007, 0.006, (0.250, F + 0.009, HIGH + 0.050), "y", 20, 0.002)
m.turned("abs_grey", [(0.0, HIGH + 0.098), (0.060, HIGH + 0.098), (0.120, HIGH + 0.170), (0.150, HIGH + 0.180), (0.150, HIGH + 0.212), (0.0, HIGH + 0.212)], (0.110, 0.080, 0), seg=48)
m.cyl("paint_graphite", 0.156, 0.020, (0.110, 0.080, HIGH + 0.217), "z", 48, 0.006)
m.cyl("paint_graphite", 0.022, 0.012, (0.110, 0.080, HIGH + 0.229), "z", 24, 0.003)

# Below: a wide drawer for what is finished, a cupboard under it.
m.box("paint_light", (0.570, 0.014, 0.140), (0, F - 0.004, 0.340), 0.006)
m.box("paint_light", (0.570, 0.014, 0.190), (0, F - 0.004, 0.160), 0.006)
for z in (0.380, 0.225):
    m.box("paint_graphite", (0.200, 0.018, 0.016), (0, F - 0.012, z), 0.005)

m.done()

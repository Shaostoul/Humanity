# A carbon dioxide scrubber, 0.80 x 1.20 x 0.40 m: the "air_recycler" row of data/machines/*.ron. Two beds
# of a mineral that takes carbon dioxide out of the air, one working while the other is heated clean:
# two upright steel canisters behind a frame, a blower under a grille, valves that swap them, a pipe
# overboard. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("air_recycler", size=(0.80, 1.20, 0.40))
F = -0.190

# A cabinet open in front, the canisters standing in it.
m.box("seam", (0.760, 0.340, 0.040), (0, 0.010, 0.020))
m.box("paint_light", (0.800, 0.380, 0.310), (0, 0.010, 0.195), 0.008)
m.box("paint_light", (0.800, 0.380, 0.150), (0, 0.010, 1.125), 0.010, 4)
m.box("paint_light", (0.800, 0.020, 0.720), (0, 0.190, 0.700))
for x in (-1, 1):
    m.box("paint_light", (0.030, 0.380, 0.720), (x * 0.385, 0.010, 0.700), 0.004)
for x, lamp in ((-0.185, "green_lit"), (0.185, "amber_lit")):
    m.turned("brushed_steel", [(0.0, 0.360), (0.090, 0.360), (0.135, 0.400), (0.135, 0.880), (0.090, 0.930), (0.036, 0.945), (0.036, 0.990), (0.0, 0.990)], (x, 0.020, 0), seg=60)
    for z in (0.460, 0.820):
        m.ring("steel", 0.137, 0.006, (x, 0.020, z), "z", 56, 6, 1.6)
        m.box("steel", (0.034, 0.020, 0.030), (x, 0.020 - 0.148, z), 0.003)
    m.cyl("brass", 0.030, 0.050, (x, 0.020, 1.005), "z", 28, 0.004)
    m.cyl(lamp, 0.009, 0.008, (x, F - 0.003, 1.130), "y", 20, 0.002)
    m.cyl("abs_grey", 0.014, 0.004, (x, F - 0.001, 1.130), "y", 24)
m.pipe("brushed_steel", 0.017, [(-0.185, 0.020, 1.020), (-0.185, -0.040, 1.020), (0.185, -0.040, 1.020), (0.185, 0.020, 1.020)], 0.03, 6, 14)
m.pipe("copper", 0.010, [(0, -0.090, 1.050), (0, -0.090, 0.345)], sides=12)
m.cyl("brass", 0.022, 0.060, (0, -0.090, 0.700), "z", 24, 0.004)
m.box("pipe_blue", (0.012, 0.070, 0.014), (0, -0.130, 0.700), 0.003)

# The blower's round grille, the filter's slots beside it, the screen above.
m.cyl("seam", 0.112, 0.006, (-0.230, F + 0.0, 0.195), "y", 48)
for r in (0.112, 0.084, 0.056, 0.028):
    m.ring("abs_grey", r, 0.004, (-0.230, F - 0.004, 0.195), "y", 40, 6)
for k in range(3):
    a = math.radians(60 * k)
    m.pipe("abs_grey", 0.0035, [(-0.230 - 0.110 * math.cos(a), F - 0.004, 0.195 - 0.110 * math.sin(a)), (-0.230 + 0.110 * math.cos(a), F - 0.004, 0.195 + 0.110 * math.sin(a))], sides=8)
for k in range(9):
    m.box("seam", (0.360, 0.004, 0.010), (0.160, F - 0.0005, 0.100 + 0.024 * k))
m.box("screen_glass", (0.180, 0.006, 0.070), (0, F - 0.002, 1.125), 0.004)
m.pipe("blue_lit", 0.0022, [(-0.070, F - 0.006, 1.110), (-0.040, F - 0.006, 1.140), (-0.010, F - 0.006, 1.118), (0.025, F - 0.006, 1.136), (0.070, F - 0.006, 1.112)], 0.006, 3, 6)

m.done()

# A composter, 0.70 x 0.55 x 0.70 m: the "composter" and "composter_small" rows of data/machines/*.ron.
# A drum on a low frame that is turned to mix what is in it: a sliding hatch, bars to turn it by, holes
# at the ends for air, a tray below for what drips. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("composter", size=(0.70, 0.55, 0.70))
C = 0.300  # the drum's axle over the floor

# The frame: two A shapes and the bars between them.
for x in (-1, 1):
    for y in (-1, 1):
        m.pipe("paint_graphite", 0.014, [(x * 0.330, 0, C), (x * 0.330, y * 0.320, 0.014)], sides=12)
    m.pipe("paint_graphite", 0.014, [(x * 0.330, -0.320, 0.014), (x * 0.330, 0.320, 0.014)], sides=12)
    m.cyl("brushed_steel", 0.026, 0.040, (x * 0.330, 0, C), "x", 28, 0.004)
for y in (-1, 1):
    m.pipe("paint_graphite", 0.014, [(-0.330, y * 0.320, 0.014), (0.330, y * 0.320, 0.014)], sides=12)

# The drum: twelve-sided, ribbed, its hatch at the front of the top.
m.turned("moulded_green", [(0.0, -0.295), (0.180, -0.295), (0.215, -0.262), (0.232, -0.250), (0.232, -0.222), (0.222, -0.212), (0.222, -0.030), (0.232, -0.020), (0.232, 0.020), (0.222, 0.030), (0.222, 0.212), (0.232, 0.222), (0.232, 0.250), (0.215, 0.262), (0.180, 0.295), (0.0, 0.295)], (0, 0, C), "x", 12)
for k in range(6):
    a = math.radians(60 * k + 15)
    m.cyl("abs_grey", 0.009, 0.520, (0, 0.236 * math.cos(a), C + 0.236 * math.sin(a)), "x", 12, 0.003)
for x in (-1, 1):
    for k in range(8):
        a = math.radians(45 * k + 22.5)
        m.cyl("seam", 0.013, 0.004, (x * 0.2955, 0.120 * math.cos(a), C + 0.120 * math.sin(a)), "x", 14)
m.box("abs_grey", (0.170, 0.012, 0.150), (-0.120, -0.222, C + 0.040), 0.005)
m.box("seam", (0.150, 0.003, 0.004), (-0.120, -0.229, C - 0.020))
m.box("abs_grey", (0.090, 0.016, 0.016), (-0.120, -0.234, C + 0.080), 0.005)
m.box("abs_grey", (0.170, 0.012, 0.150), (0.120, -0.222, C + 0.040), 0.005)
m.box("abs_grey", (0.090, 0.016, 0.016), (0.120, -0.234, C + 0.080), 0.005)

# The tray for the drips.
tray = m.box("paint_graphite", (0.520, 0.400, 0.036), (0, 0, 0.022), 0.004)
m.cut(tray, (0.490, 0.370, 0.036), (0, 0, 0.032))

m.done()

# A water purifier, 0.56 m across and 0.70 m high: the "water_purifier" row of data/machines/*.ron. Three
# filter housings and a membrane's steel tube round a small pump on a stand, tubes between them, a gauge
# and a tap to taste it from. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("water_purifier", size=(0.56, 0.70, 0.56))

# The stand: a round foot, a back board the parts hang on.
m.cyl("paint_graphite", 0.278, 0.040, (0, 0, 0.020), "z", 64, 0.008)
m.box("paint_light", (0.460, 0.030, 0.620), (0, 0.130, 0.350), 0.012, 4)
m.box("paint_graphite", (0.460, 0.130, 0.050), (0, 0.060, 0.625), 0.010, 4)

# Three clear-blue housings with their screwed caps, a white filter in each.
for x in (-0.145, 0.0, 0.145):
    m.turned("abs_white", [(0.0, 0.300), (0.034, 0.300), (0.034, 0.520), (0.0, 0.520)], (x, 0.045, 0), seg=20)
    m.turned("clear_glass", [(0.0, 0.262), (0.040, 0.264), (0.052, 0.285), (0.055, 0.530)], (x, 0.045, 0), seg=28)
    m.cyl("pipe_blue", 0.062, 0.070, (x, 0.045, 0.562), "z", 32, 0.006)
    for k in range(8):
        a = math.radians(45 * k)
        m.box("pipe_blue", (0.008, 0.008, 0.060), (x + 0.0625 * math.cos(a), 0.045 + 0.0625 * math.sin(a), 0.562))
for x in (-0.0725, 0.0725):
    m.cyl("abs_white", 0.012, 0.040, (x, 0.045, 0.575), "x", 16)

# The membrane's tube lies across below them, the pump beside it.
m.cyl("brushed_steel", 0.045, 0.400, (0, 0.050, 0.195), "x", 48, 0.006)
for x in (-1, 1):
    m.cyl("pipe_blue", 0.049, 0.030, (x * 0.205, 0.050, 0.195), "x", 40, 0.004)
    m.box("steel", (0.016, 0.100, 0.012), (x * 0.120, 0.070, 0.245), 0.002)
m.cyl("paint_graphite", 0.050, 0.130, (-0.080, 0.030, 0.092), "x", 40, 0.008)
m.cyl("brushed_steel", 0.042, 0.050, (0.012, 0.030, 0.092), "x", 40, 0.004)
for k in range(5):
    m.ring("paint_graphite", 0.050, 0.003, (-0.125 + 0.022 * k, 0.030, 0.092), "x", 28, 4)

# Tubes from one to the next, the gauge, the tap.
m.pipe("tank_blue", 0.006, [(-0.205, 0.045, 0.575), (-0.245, 0.045, 0.575), (-0.245, 0.020, 0.092), (-0.140, 0.030, 0.092)], 0.03, 6, 10)
m.pipe("tank_blue", 0.006, [(0.205, 0.045, 0.575), (0.245, 0.045, 0.575), (0.245, 0.050, 0.195), (0.215, 0.050, 0.195)], 0.03, 6, 10)
m.cyl("chrome", 0.030, 0.018, (0.0, -0.012, 0.626), "y", 36, 0.003)
m.cyl("abs_white", 0.025, 0.004, (0.0, -0.022, 0.626), "y", 32)
m.box("pipe_red", (0.003, 0.002, 0.020), (0.006, -0.0245, 0.632))
m.cyl("chrome", 0.012, 0.050, (0.150, -0.020, 0.625), "y", 20)
m.pipe("chrome", 0.007, [(0.150, -0.045, 0.625), (0.150, -0.080, 0.625), (0.150, -0.080, 0.585)], 0.02, 6, 12)
m.box("pipe_blue", (0.010, 0.040, 0.008), (0.150, -0.030, 0.6445), 0.003)
m.pipe("chrome", 0.006, [(-0.080, 0.130, 0.650), (-0.080, 0.130, 0.694), (0.080, 0.130, 0.694), (0.080, 0.130, 0.650)], 0.014, 5, 12)

m.done()

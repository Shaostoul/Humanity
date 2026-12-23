# The ship's water where it comes into the home, 0.45 m across and 1.00 m high: the "trunk_water" row of
# data/machines/*.ron. A header tank of 150 L with its pump on top, a gauge, a valve in and a valve out.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("trunk_water", size=(0.45, 1.00, 0.45))

m.turned("paint_graphite", [(0.0, 0.0), (0.180, 0.0), (0.190, 0.010), (0.190, 0.060), (0.0, 0.060)], seg=48)
m.turned("tank_blue", [(0.0, 0.050), (0.120, 0.055), (0.200, 0.110), (0.222, 0.180), (0.222, 0.700), (0.200, 0.770), (0.120, 0.825), (0.0, 0.830)], seg=64)
for z in (0.190, 0.440, 0.690):
    m.ring("tank_blue", 0.221, 0.004, (0, 0, z), "z", 56, 6)
m.cyl("brushed_steel", 0.050, 0.030, (0, 0, 0.838), "z", 36, 0.004)
m.cyl("paint_graphite", 0.062, 0.120, (0, 0, 0.912), "z", 40, 0.010)
for k in range(8):
    a = math.radians(45 * k)
    m.box("paint_graphite", (0.010, 0.010, 0.090), (0.065 * math.cos(a), 0.065 * math.sin(a), 0.912), 0.002)
m.cyl("abs_grey", 0.050, 0.028, (0, 0, 0.985), "z", 36, 0.006)
m.pipe("brushed_steel", 0.017, [(0.045, -0.020, 0.845), (0.150, -0.020, 0.845), (0.150, -0.140, 0.845), (0.150, -0.190, 0.845), (0.150, -0.190, 0.300)], 0.03, 6, 14)
m.cyl("brass", 0.027, 0.060, (0.150, -0.190, 0.560), "z", 28, 0.004)
m.cyl("brass", 0.008, 0.030, (0.150, -0.212, 0.560), "y", 12)
m.box("pipe_blue", (0.090, 0.006, 0.014), (0.166, -0.222, 0.560), 0.003)
m.cyl("chrome", 0.040, 0.020, (-0.060, -0.205, 0.560), "y", 40, 0.003)
m.cyl("abs_white", 0.034, 0.004, (-0.060, -0.216, 0.560), "y", 36)
m.box("pipe_red", (0.003, 0.002, 0.028), (-0.052, -0.2185, 0.568))
m.box("abs_white", (0.110, 0.008, 0.080), (-0.060, -0.217, 0.400), 0.002)
for k in range(3):
    m.box("pipe_blue", (0.076 - 0.014 * k, 0.003, 0.008), (-0.060 - 0.007 * k, -0.2215, 0.420 - 0.018 * k))

m.done()

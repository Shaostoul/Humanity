# A valve and a pressure gauge on a wall, 0.16 x 0.30 x 0.10 m: the "pressure_valve" row of
# data/machines/*.ron. It lets the air of one side through to the other by hand: the gauge above, a red
# lever on the pipe below. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("pressure_valve", size=(0.16, 0.30, 0.10))

m.box("brushed_steel", (0.160, 0.008, 0.300), (0, 0.046, 0.150), 0.003)
for x in (-1, 1):
    for z in (0.016, 0.284):
        m.cyl("steel", 0.006, 0.004, (x * 0.064, 0.041, z), "y", 6)
m.cyl("chrome", 0.056, 0.030, (0, 0.028, 0.215), "y", 40, 0.004)
m.cyl("abs_white", 0.048, 0.003, (0, 0.0125, 0.215), "y", 36)
for k in range(9):
    a = math.radians(-30 + 30 * k)
    m.box("seam", (0.003, 0.002, 0.003), (0.040 * math.cos(a), 0.0105, 0.215 + 0.040 * math.sin(a)))
m.box("pipe_red", (0.003, 0.002, 0.036), (0.0, 0.0095, 0.229))
m.cyl("seam", 0.006, 0.005, (0, 0.0095, 0.215), "y", 14)
m.cyl("brass", 0.026, 0.080, (0, 0.002, 0.075), "y", 28, 0.004)
m.cyl("seam", 0.018, 0.002, (0, -0.0385, 0.075), "y", 24)
m.cyl("brass", 0.010, 0.030, (0.034, 0.002, 0.075), "x", 16)
m.pipe("pipe_red", 0.006, [(0.052, 0.002, 0.070), (0.052, 0.002, 0.125), (0.060, -0.020, 0.140)], 0.02, 3, 8)

m.done()

# The garden's watering, 0.45 x 0.30 x 0.45 m: the "irrigation_system" row of data/machines/*.ron. A box
# with its timer on the front, a filter with its clear bowl, and four valves on a pipe that feed the
# beds' lines. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("irrigation_system", size=(0.45, 0.30, 0.45))

m.box("paint_graphite", (0.450, 0.440, 0.024), (0, 0.004, 0.012), 0.004)
m.box("moulded_green", (0.240, 0.170, 0.200), (-0.095, 0.125, 0.124), 0.014, 4)
m.box("abs_grey", (0.200, 0.010, 0.120), (-0.095, 0.038, 0.140), 0.006)
m.box("screen_glass", (0.110, 0.004, 0.050), (-0.120, 0.032, 0.160), 0.003)
for k in range(4):
    m.box("blue_lit", (0.014, 0.002, 0.010 + 0.007 * k), (-0.156 + 0.024 * k, 0.0295, 0.147 + 0.0035 * k))
m.cyl("abs_white", 0.019, 0.016, (-0.028, 0.030, 0.150), "y", 32, 0.003)
m.box("seam", (0.003, 0.002, 0.014), (-0.028, 0.0215, 0.158))

# The filter on the right.
m.cyl("abs_grey", 0.050, 0.050, (0.140, 0.120, 0.235), "z", 36, 0.006)
m.cyl("pipe_blue", 0.034, 0.018, (0.140, 0.120, 0.266), "z", 32, 0.004)
m.cyl("abs_white", 0.024, 0.140, (0.140, 0.120, 0.140), "z", 24)
m.turned("clear_glass", [(0.0, 0.052), (0.030, 0.054), (0.042, 0.070), (0.044, 0.212)], (0.140, 0.120, 0), seg=36)
m.cyl("abs_grey", 0.012, 0.026, (0.140, 0.120, 0.287), "z", 20, 0.003)

# The pipe along the front with four valves, a coil on each, a hose off each.
m.cyl("abs_white", 0.017, 0.420, (0, -0.090, 0.070), "x", 24, 0.002)
m.pipe("abs_white", 0.014, [(0.140, 0.075, 0.232), (0.140, -0.020, 0.232), (0.140, -0.090, 0.232), (0.140, -0.090, 0.080)], 0.03, 6, 12)
for x in (-0.165, -0.085, -0.005, 0.075):
    m.box("paint_graphite", (0.044, 0.050, 0.036), (x, -0.090, 0.070), 0.005)
    m.cyl("paint_graphite", 0.016, 0.034, (x, -0.090, 0.104), "z", 24, 0.003)
    m.cyl("pipe_blue", 0.010, 0.008, (x, -0.090, 0.125), "z", 20, 0.002)
    m.pipe("rubber", 0.008, [(x, -0.112, 0.066), (x, -0.160, 0.066), (x, -0.180, 0.032), (x, -0.218, 0.032)], 0.02, 4, 10)

m.done()

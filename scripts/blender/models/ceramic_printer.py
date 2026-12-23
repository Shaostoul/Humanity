# A glass and ceramic 3D printer, 0.50 x 1.20 x 0.50 m: the "ceramic_printer" row of
# data/machines/*.ron. Clay and glass are laid down cold and then fired, so it is two machines in one: a
# printing chamber behind glass above, a small kiln with a peephole below. No maker's design, name or
# mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("ceramic_printer", size=(0.50, 1.20, 0.50))
F = -0.230
LOW, HIGH = 0.640, 1.060

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.022, 0.030, (x * 0.200, y * 0.190, 0.015), "z", 20, 0.003)
m.box("paint_cream", (0.50, 0.46, LOW - 0.030), (0, 0.010, (LOW + 0.030) / 2), 0.012, 4)
m.box("paint_cream", (0.50, 0.46, 0.090), (0, 0.010, HIGH + 0.045), 0.012, 4)
m.box("paint_cream", (0.46, 0.020, 0.440), (0, 0.228, 0.850), 0.002)
for x in (-1, 1):
    m.box("paint_cream", (0.028, 0.459, 0.440), (x * 0.236, 0.010, 0.850), 0.003)
m.box("white_lit", (0.320, 0.012, 0.005), (0, -0.160, HIGH - 0.003), 0.002)

# The printing chamber: a turntable with a vase half made, the arm that lays the clay.
m.cyl("abs_grey", 0.130, 0.016, (0, 0.010, LOW + 0.012), "z", 56, 0.004)
m.turned("ceramic", [(0.0, 0.661), (0.046, 0.661), (0.050, 0.666), (0.074, 0.720), (0.078, 0.762), (0.062, 0.812), (0.056, 0.832), (0.050, 0.832), (0.056, 0.810), (0.070, 0.760), (0.0, 0.700)], (0, 0.010, 0), seg=48)
m.cyl("brushed_steel", 0.010, 0.420, (0.170, 0.170, 0.850), "z", 20)
m.box("paint_graphite", (0.050, 0.050, 0.060), (0.170, 0.170, 0.900), 0.006)
m.box("paint_graphite", (0.024, 0.200, 0.026), (0.115, 0.085, 0.900), 0.004)
m.box("paint_graphite", (0.090, 0.024, 0.026), (0.085, 0.005, 0.900), 0.004)
m.cyl("brushed_steel", 0.016, 0.080, (0.053, 0.005, 0.895), "z", 24, 0.003)
m.cyl("brass", 0.008, 0.026, (0.053, 0.005, 0.846), "z", 16, 0.001, r2=0.003)

# Its glass door.
m.box("clear_glass", (0.410, 0.006, 0.390), (0, F - 0.004, 0.850))
for z in (LOW + 0.012, HIGH - 0.012):
    m.box("brushed_steel", (0.444, 0.014, 0.024), (0, F - 0.004, z), 0.004)
for x in (-1, 1):
    m.box("brushed_steel", (0.020, 0.014, 0.420), (x * 0.212, F - 0.004, 0.850), 0.004)
m.cyl("paint_graphite", 0.012, 0.026, (0.212, F - 0.020, 0.850), "y", 24, 0.004)

# The kiln: a thick door with firebrick at its edge, a clamp, a peephole to watch the firing through.
m.box("firebrick", (0.400, 0.020, 0.400), (0, F + 0.002, 0.340), 0.006)
m.box("brushed_steel", (0.380, 0.030, 0.380), (0, F - 0.012, 0.340), 0.014, 4)
m.ring("brushed_steel", 0.030, 0.007, (0, F - 0.028, 0.400), "y", 36, 10)
m.cyl("dark_glass", 0.027, 0.004, (0, F - 0.0275, 0.400), "y", 32)
for z in (0.230, 0.450):
    m.cyl("paint_graphite", 0.012, 0.060, (-0.198, F - 0.012, z), "z", 20, 0.002)
m.box("paint_graphite", (0.040, 0.024, 0.060), (0.190, F - 0.012, 0.340), 0.005)
m.pipe("chrome", 0.008, [(0.190, F - 0.022, 0.340), (0.190, F - 0.040, 0.340), (0.110, F - 0.040, 0.300)], 0.016, 8, 12)
for k in range(5):
    m.box("seam", (0.200, 0.003, 0.006), (0, F - 0.0005, 0.076 + 0.014 * k))

# The head: the screen and two lamps.
m.box("screen_glass", (0.130, 0.006, 0.050), (-0.130, F + 0.008, HIGH + 0.045), 0.004)
for k in range(3):
    m.box("amber_lit", (0.080 - 0.02 * k, 0.002, 0.004), (-0.142 - 0.010 * k, F + 0.0045, HIGH + 0.057 - 0.013 * k))
m.cyl("green_lit", 0.006, 0.006, (0.190, F + 0.009, HIGH + 0.045), "y", 20, 0.002)
m.cyl("amber_lit", 0.006, 0.006, (0.165, F + 0.009, HIGH + 0.045), "y", 20, 0.002)
m.cyl("brushed_steel", 0.040, 0.050, (0.120, 0.120, 1.172), "z", 32, 0.004)
m.cyl("seam", 0.034, 0.004, (0.120, 0.120, 1.1985), "z", 28)

# Where the bead pipe comes in (the row's port): a steel collar.
m.cyl("brushed_steel", 0.044, 0.016, (-0.160, 0.140, 1.156), "z", 36, 0.003)

m.done()

# A rolling mill, 0.90 x 1.10 x 0.60 m: the "rolling_mill" row of data/machines/*.ron. Two hardened rolls,
# one over the other in a heavy frame, press hot metal into strip, rod and wire; screws on top set the
# gap, a table leads the metal in and another takes it away. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("rolling_mill", size=(0.90, 1.10, 0.60))
F = -0.280

# The base with its motor inside, a grille on the front.
for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.032, 0.040, (x * 0.380, y * 0.220, 0.020), "z", 20, 0.004)
m.box("paint_graphite", (0.900, 0.560, 0.520), (0, 0, 0.300), 0.010, 4)
m.box("brushed_steel", (0.900, 0.560, 0.030), (0, 0, 0.575), 0.004)
for k in range(9):
    m.box("seam", (0.300, 0.004, 0.010), (-0.230, F - 0.0005, 0.150 + 0.026 * k))
m.box("paint_light", (0.360, 0.012, 0.380), (0.210, F - 0.004, 0.310), 0.006)
m.box("brushed_steel", (0.012, 0.020, 0.100), (0.070, F - 0.018, 0.330), 0.004)

# The frame: two uprights and the beam across them.
for x in (-1, 1):
    side = m.box("tank_blue", (0.080, 0.300, 0.440), (x * 0.230, 0.020, 0.810), 0.012, 4)
    m.cut(side, (0.200, 0.110, 0.230), (x * 0.230, 0.020, 0.790))
    for z in (0.735, 0.850):
        m.box("steel", (0.070, 0.106, 0.090), (x * 0.230, 0.020, z), 0.004)
    m.cyl("brushed_steel", 0.018, 0.090, (x * 0.230, 0.020, 1.060), "z", 24, 0.002)
    m.cyl("cast_iron", 0.045, 0.026, (x * 0.230, 0.020, 1.085), "z", 40, 0.006)
m.box("tank_blue", (0.384, 0.240, 0.060), (0, 0.020, 1.000), 0.012, 4)

# The two rolls, grooves for wire at one end; the gears that drive them, under a guard.
for z in (0.735, 0.850):
    m.turned("chrome", [(0.0, -0.190), (0.056, -0.190), (0.056, 0.080), (0.050, 0.086), (0.056, 0.092), (0.056, 0.106), (0.050, 0.112), (0.056, 0.118), (0.056, 0.132), (0.050, 0.138), (0.056, 0.144), (0.056, 0.190), (0.0, 0.190)], (0, 0.020, z), "x", 56)
    m.cyl("steel", 0.026, 0.560, (0, 0.020, z), "x", 24)
m.box("hazard", (0.110, 0.250, 0.300), (0.350, 0.020, 0.780), 0.016, 4)
for k in range(5):
    m.box("seam", (0.004, 0.160, 0.010), (0.4055, 0.020, 0.700 + 0.034 * k))

# The tables, in front and behind, a strip of metal half way through.
for y in (-1, 1):
    m.box("brushed_steel", (0.340, 0.120, 0.014), (0, 0.020 + y * 0.200, 0.784), 0.003)
    for x in (-0.150, 0.150):
        m.box("steel", (0.014, 0.100, 0.190), (x, 0.020 + y * 0.195, 0.683), 0.002)
m.box("copper", (0.060, 0.540, 0.004), (-0.060, 0.0, 0.7935))

# The controls on the left: a screen, the stop button on its yellow plate.
m.box("abs_grey", (0.110, 0.080, 0.200), (-0.370, -0.180, 0.690), 0.010, 4)
m.box("screen_glass", (0.084, 0.004, 0.070), (-0.370, -0.2215, 0.735), 0.004)
for k in range(3):
    m.box("green_lit", (0.050 - 0.010 * k, 0.002, 0.006), (-0.378 - 0.005 * k, -0.2245, 0.752 - 0.017 * k))
m.cyl("hazard", 0.024, 0.006, (-0.370, -0.2215, 0.650), "y", 32, 0.002)
m.cyl("pipe_red", 0.016, 0.024, (-0.370, -0.232, 0.650), "y", 32, 0.005)

# Where the bead pipe comes in (the row's port): a steel collar.
m.cyl("brushed_steel", 0.044, 0.020, (0.370, 0.180, 0.598), "z", 36, 0.003)

m.done()

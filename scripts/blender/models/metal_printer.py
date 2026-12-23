# A metal 3D printer, 0.61 x 1.295 x 0.61 m: the "metal_printer" row of data/machines/*.ron. A laser
# melts metal powder in a closed chamber full of argon, so the parts to see are a heavy door with a
# small dark window on a rubber seal, a clamp to hold it, the gas gauge, the screen, and below them the
# cupboard the powder goes into. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("metal_printer", size=(0.61, 1.295, 0.61))
F = -0.285  # the cabinet's front face

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.026, 0.035, (x * 0.245, y * 0.235, 0.0175), "z", 20, 0.004)
m.box("paint_graphite", (0.61, 0.57, 0.560), (0, 0.010, 0.310), 0.010, 4)
m.box("paint_light", (0.61, 0.57, 0.640), (0, 0.010, 0.915), 0.012, 4)
m.box("paint_graphite", (0.56, 0.50, 0.030), (0, 0.010, 1.245), 0.008)
m.cyl("brushed_steel", 0.050, 0.040, (0.150, 0.130, 1.275), "z", 40, 0.004)  # where the used gas goes to its filter
m.cyl("seam", 0.042, 0.002, (0.150, 0.130, 1.2945), "z", 36)
m.box("seam", (0.600, 0.560, 0.006), (0, 0.010, 0.5925))

# The chamber door: a plate on two hinges, a window in a bolted frame, the clamp on the right.
m.box("rubber", (0.420, 0.014, 0.440), (-0.060, F - 0.002, 0.925), 0.012, 4)
m.box("brushed_steel", (0.405, 0.026, 0.425), (-0.060, F - 0.014, 0.925), 0.012, 4)
m.box("paint_graphite", (0.262, 0.012, 0.242), (-0.060, F - 0.031, 0.945), 0.020, 4)
m.box("dark_glass", (0.205, 0.006, 0.185), (-0.060, F - 0.0355, 0.945), 0.012, 4)
m.box("melt_lit", (0.036, 0.002, 0.004), (-0.085, F - 0.0385, 0.893), 0.001)      # the spot being melted
m.box("melt_lit", (0.005, 0.002, 0.010), (-0.066, F - 0.0385, 0.898), 0.001)
for k in range(12):
    a = math.radians(30 * k)
    x, z = 0.1165 * max(-1, min(1, 1.25 * math.cos(a))), 0.1065 * max(-1, min(1, 1.25 * math.sin(a)))
    m.cyl("brushed_steel", 0.0055, 0.006, (-0.060 + x, F - 0.038, 0.945 + z), "y", 6, 0.001)
for z in (0.785, 1.065):
    m.cyl("brushed_steel", 0.012, 0.075, (-0.272, F - 0.012, z), "z", 20, 0.002)
m.box("paint_graphite", (0.050, 0.030, 0.090), (0.168, F - 0.014, 0.925), 0.005)
m.pipe("chrome", 0.009, [(0.168, F - 0.026, 0.925), (0.168, F - 0.048, 0.925), (0.168, F - 0.048, 0.800)], 0.02, 8, 12)
m.cyl("rubber", 0.013, 0.060, (0.168, F - 0.048, 0.790), "z", 20, 0.004)

# On the right: the screen, the stop button, the argon gauge.
m.box("abs_grey", (0.082, 0.010, 0.150), (0.247, F - 0.004, 1.085), 0.004)
m.box("screen_glass", (0.066, 0.004, 0.110), (0.247, F - 0.010, 1.098), 0.003)
for k in range(4):
    m.box("blue_lit" if k else "amber_lit", (0.040 - 0.007 * k, 0.002, 0.005), (0.240 - 0.0035 * k, F - 0.0125, 1.132 - 0.018 * k))
m.cyl("hazard", 0.021, 0.008, (0.247, F - 0.004, 0.965), "y", 32, 0.002)
m.cyl("pipe_red", 0.014, 0.022, (0.247, F - 0.014, 0.965), "y", 32, 0.005)
m.cyl("chrome", 0.030, 0.018, (0.247, F - 0.008, 0.850), "y", 40, 0.003)
m.cyl("abs_white", 0.025, 0.004, (0.247, F - 0.0175, 0.850), "y", 36)
m.box("pipe_red", (0.003, 0.002, 0.022), (0.254, F - 0.0205, 0.857))
m.cyl("seam", 0.004, 0.005, (0.247, F - 0.0205, 0.850), "y", 16)

# Below: two cupboard doors, one with the powder's sight glass, and the warning band.
for x in (-1, 1):
    m.box("paint_graphite", (0.288, 0.014, 0.480), (x * 0.149, F - 0.006, 0.310), 0.006)
    m.box("brushed_steel", (0.012, 0.020, 0.110), (x * 0.026, F - 0.020, 0.400), 0.004)
m.box("hazard", (0.200, 0.002, 0.016), (-0.149, F - 0.0135, 0.500))
for k in range(6):
    m.box("seam", (0.014, 0.0025, 0.0165), (-0.236 + k * 0.034, F - 0.0137, 0.500))
m.box("brushed_steel", (0.050, 0.008, 0.200), (0.165, F - 0.014, 0.290), 0.010, 4)
m.box("dark_glass", (0.030, 0.004, 0.176), (0.165, F - 0.0185, 0.290), 0.008, 4)
m.box("steel", (0.026, 0.002, 0.086), (0.165, F - 0.0205, 0.250), 0.004)

m.done()

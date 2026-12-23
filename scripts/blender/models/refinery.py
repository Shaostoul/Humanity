# A refinery for the home, 0.70 x 1.90 x 0.70 m: the "refinery" row of data/machines/*.ron. Rock goes in
# at the top and is taken apart by heat and current: a steel hopper, the tall hot vessel with its heavy
# round door and a peephole, pipes for the gas and the water that come off it, and a drawer for each thing it
# gives. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("refinery", size=(0.70, 1.90, 0.70))
F = -0.300

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.032, 0.040, (x * 0.280, y * 0.260, 0.020), "z", 20, 0.004)
m.box("paint_graphite", (0.700, 0.640, 0.560), (0, 0.030, 0.320), 0.010, 4)
for x in (-1, 1):
    for y in (-1, 1):
        m.box("paint_graphite", (0.050, 0.050, 1.000), (x * 0.325, 0.030 + y * 0.295, 1.090), 0.006)
m.box("paint_graphite", (0.700, 0.640, 0.050), (0, 0.030, 1.590), 0.008)
m.box("paint_light", (0.620, 0.016, 0.960), (0, 0.336, 1.090), 0.004)

# The vessel, banded, its door in front.
m.turned("brushed_steel", [(0.0, 0.600), (0.170, 0.600), (0.245, 0.660), (0.245, 1.440), (0.170, 1.540), (0.080, 1.565), (0.0, 1.565)], (0, 0.040, 0), seg=72)
for z in (0.720, 1.400):
    m.ring("steel", 0.247, 0.012, (0, 0.040, z), "z", 64, 8)
m.cyl("steel", 0.150, 0.130, (0, -0.215, 1.060), "y", 56, 0.004)
m.cyl("cast_iron", 0.180, 0.040, (0, F - 0.006, 1.060), "y", 64, 0.010)
for k in range(8):
    a = math.radians(45 * k + 22.5)
    m.cyl("brushed_steel", 0.013, 0.020, (0.150 * math.cos(a), F - 0.032, 1.060 + 0.150 * math.sin(a)), "y", 6, 0.002)
m.ring("brushed_steel", 0.046, 0.010, (0, F - 0.028, 1.060), "y", 40, 10)
m.cyl("amber_lit", 0.040, 0.006, (0, F - 0.028, 1.060), "y", 40)
m.box("cast_iron", (0.060, 0.050, 0.120), (-0.200, F + 0.020, 1.060), 0.008)

# The hopper on top, its lid.
m.cyl("brushed_steel", 0.130, 0.170, (0, 0.040, 1.700), "z", 56, r2=0.220)
m.cyl("brushed_steel", 0.226, 0.040, (0, 0.040, 1.800), "z", 64, 0.006)
m.turned("paint_graphite", [(0.0, 1.820), (0.222, 1.820), (0.222, 1.836), (0.060, 1.862), (0.0, 1.862)], (0, 0.040, 0), seg=64)
m.pipe("chrome", 0.008, [(-0.050, 0.040, 1.855), (-0.050, 0.040, 1.892), (0.050, 0.040, 1.892), (0.050, 0.040, 1.855)], 0.012, 6, 12)

# Pipes: the gas off the top on the right, the water off the side on the left, a valve on each.
m.pipe("brushed_steel", 0.016, [(0.120, -0.040, 1.520), (0.120, -0.190, 1.520), (0.290, -0.190, 1.520), (0.290, -0.190, 0.590)], 0.05, 8, 16)
m.pipe("copper", 0.013, [(-0.200, -0.040, 1.340), (-0.200, -0.200, 1.340), (-0.290, -0.200, 1.340), (-0.290, -0.200, 0.590)], 0.04, 8, 16)
for x, z, colour in ((0.290, 0.860, "pipe_red"), (-0.290, 0.860, "pipe_blue")):
    m.cyl("brass", 0.024, 0.060, (x, -0.195, z), "z", 24, 0.004)
    m.cyl("brass", 0.008, 0.050, (x, -0.235, z), "y", 12)
    m.ring(colour, 0.032, 0.006, (x, -0.262, z), "y", 32, 8)
    m.box(colour, (0.064, 0.006, 0.008), (x, -0.262, z))
m.cyl("chrome", 0.034, 0.020, (0.290, -0.215, 1.260), "y", 40, 0.003)
m.cyl("abs_white", 0.029, 0.004, (0.290, -0.2255, 1.260), "y", 36)
m.box("pipe_red", (0.003, 0.002, 0.026), (0.282, -0.2285, 1.266))

# Below: a screen, and six drawers, a colour on each for what falls in it.
m.box("screen_glass", (0.220, 0.008, 0.066), (0, F + 0.006, 0.550), 0.004)
for k in range(3):
    m.box("amber_lit" if k == 0 else "blue_lit", (0.140 - 0.030 * k, 0.002, 0.007), (-0.020 - 0.015 * k, F + 0.0015, 0.566 - 0.016 * k))
for r in range(2):
    for c in range(3):
        x, z = -0.220 + 0.220 * c, 0.390 - 0.210 * r
        m.box("paint_light", (0.208, 0.018, 0.195), (x, F + 0.006, z), 0.006)
        m.box("brushed_steel", (0.090, 0.014, 0.012), (x, F - 0.008, z + 0.060), 0.004)
        m.box(("pipe_red", "steel", "copper", "pipe_blue", "hazard", "seam")[3 * r + c], (0.060, 0.002, 0.022), (x, F - 0.0035, z))

# Where the bead pipe comes in (the row's port): a steel collar.
m.cyl("brushed_steel", 0.044, 0.020, (0.270, 0.240, 0.607), "z", 36, 0.003)

m.done()

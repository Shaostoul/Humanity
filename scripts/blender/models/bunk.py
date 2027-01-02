# A barracks bunk, 1.95 x 1.80 x 0.95 m: the "bunk" row of data/machines/catalog.ron. Two single beds one over the
# other in a frame of painted steel tube, a ladder at the foot, a rail so nobody falls out of the upper one, a
# reading lamp at each pillow. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("bunk", size=(1.95, 1.80, 0.95))
W, D, H = 1.95, 0.95, 1.80
X, Y = W / 2 - 0.022, D / 2 - 0.022

# The frame: four posts with their feet and caps, the long and the short rails of both beds.
for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("paint_graphite", 0.020, H - 0.020, (x * X, y * Y, H / 2), "z", 24, 0.003)
        m.cyl("rubber", 0.022, 0.016, (x * X, y * Y, 0.008), "z", 20)
        m.cyl("rubber", 0.022, 0.012, (x * X, y * Y, H - 0.006), "z", 20, 0.003)
    for z in (0.300, 1.180):
        m.box("paint_graphite", (0.026, D - 0.080, 0.050), (x * X, 0, z), 0.004)
    for z in (0.560, 0.700, 1.440, 1.580):
        m.cyl("paint_graphite", 0.011, D - 0.080, (x * X, 0, z), "y", 16)
for z in (0.300, 1.180):
    for y in (-1, 1):
        m.box("paint_graphite", (W - 0.080, 0.026, 0.050), (0, y * Y, z), 0.004)
    for k in range(8):
        m.box("ash_wood", (0.085, D - 0.090, 0.016), (-0.805 + 0.230 * k, 0, z + 0.020), 0.002)
# The upper bed's rails: the whole length at the wall, half of it in front, beside the ladder.
m.cyl("paint_graphite", 0.011, W - 0.060, (0, Y, 1.540), "x", 16)
m.cyl("paint_graphite", 0.011, 1.300, (-0.300, -Y, 1.540), "x", 16)
m.cyl("paint_graphite", 0.011, 0.350, (0.345, -Y, 1.372), "z", 16)

# The bedding of each: a mattress, a sheet turned back over the blanket, the pillow at the left end.
for z, cover in ((0.328, "blanket"), (1.208, "quilt")):
    m.box("linen", (1.840, 0.830, 0.130), (0, 0.004, z + 0.065), 0.035, 4)
    m.box(cover, (1.240, 0.856, 0.100), (0.290, 0.004, z + 0.098), 0.026, 4)
    m.box("linen", (0.180, 0.860, 0.092), (-0.330, 0.004, z + 0.104), 0.024, 4)
    m.cushion("linen", (0.330, 0.560, 0.110), (-0.715, 0.010, z + 0.172), 0.75, 0.32, 32, 12)

# The ladder at the foot, its rungs flat on top for bare feet.
for x in (0.560, 0.880):
    m.cyl("paint_graphite", 0.014, 1.460, (x, -Y - 0.004, 0.745), "z", 20)
for k in range(4):
    m.box("ash_wood", (0.310, 0.030, 0.022), (0.720, -Y - 0.002, 0.320 + 0.290 * k), 0.005)

# A reading lamp at each pillow, on the wall's side.
for z in (0.820, 1.690):
    m.box("abs_white", (0.090, 0.040, 0.050), (-0.780, Y - 0.035, z), 0.008)
    m.box("white_lit", (0.070, 0.006, 0.030), (-0.780, Y - 0.056, z), 0.002)

m.done()

# A double bed, 2.04 m long, 0.68 m high at its head and 1.73 m wide: the "bed" row of
# data/machines/*.ron. Its head is toward the front (-Y), as the row's frame has it (the row's
# `model_yaw` and data/characters/interactions.ron "bed_lie"), and its covers are 0.45 m up. Oak frame
# with a slatted head, a mattress, a quilt turned back, a throw over its foot and two pillows. No
# maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("bed", size=(1.73, 0.68, 2.04))
W, L = 1.73, 2.04
HEAD, FOOT = -L / 2, L / 2

# The frame: the head's posts, rails and slats, a low foot, the side rails, a middle bar on two feet.
for x in (-1, 1):
    m.box("oak", (0.065, 0.055, 0.680), (x * (W / 2 - 0.0325), HEAD + 0.0275, 0.340), 0.010, 3)
    m.box("oak", (0.065, 0.055, 0.330), (x * (W / 2 - 0.0325), FOOT - 0.0275, 0.165), 0.010, 3)
    m.box("oak", (0.028, L - 0.100, 0.150), (x * (W / 2 - 0.030), 0, 0.225), 0.006)
m.box("oak", (W - 0.120, 0.034, 0.080), (0, HEAD + 0.0275, 0.625), 0.010, 3)
m.box("oak", (W - 0.120, 0.030, 0.150), (0, HEAD + 0.0275, 0.250), 0.006)
for k in range(13):
    m.box("oak", (0.052, 0.018, 0.280), (-0.750 + k * 0.125, HEAD + 0.0275, 0.455), 0.004)
m.box("oak", (W - 0.120, 0.030, 0.180), (0, FOOT - 0.0275, 0.225), 0.008)
m.box("oak", (0.060, L - 0.120, 0.050), (0, 0, 0.190), 0.004)
for y in (-0.450, 0.450):
    m.cyl("oak", 0.025, 0.165, (0, y, 0.0825), "z", 20)
for k in range(12):
    m.box("oak", (W - 0.120, 0.080, 0.018), (0, -0.880 + k * 0.160, 0.224))

# The bedding: a mattress, a quilt hanging a little over each side and turned back, a throw, pillows.
m.box("linen", (1.560, 1.920, 0.200), (0, 0, 0.330), 0.050, 5)
m.box("quilt", (1.670, 1.310, 0.215), (0, 0.300, 0.3425), 0.045, 6)
m.box("linen", (1.674, 0.240, 0.200), (0, -0.440, 0.354), 0.040, 5)
m.box("blanket", (1.684, 0.420, 0.216), (0, 0.660, 0.350), 0.045, 5)
for x in (-1, 1):
    m.cushion("linen", (0.660, 0.400, 0.150), (x * 0.375, -0.745, 0.480), 0.75, 0.32)
    m.cushion("quilt", (0.440, 0.200, 0.300), (x * 0.340, -0.880, 0.530), 0.80, 0.35)

m.done()

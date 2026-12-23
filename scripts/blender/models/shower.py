# A corner shower, 0.90 x 2.10 x 0.90 m: the "shower" row of data/machines/*.ron. Seen from its door,
# the wall panels are behind it and on the left and the glass is on the right and in front. A tray a
# step high with a drain, a thermostat bar with a hot and a cold end, a rail with a hand shower and
# its hose, a wide head overhead. No maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("shower", size=(0.90, 2.10, 0.90))
m.seen_from = "right"
E = 0.45     # half its side
GLASS = 1.95 # the top of the glass and its frame

# The tray: a floor, a rim round it, the drain.
m.box("acrylic", (0.90, 0.90, 0.030), (0, 0, 0.015), 0.006)
for x in (-1, 1):
    m.box("acrylic", (0.045, 0.90, 0.055), (x * (E - 0.0225), 0, 0.0275), 0.010, 4)
    m.box("acrylic", (0.90, 0.045, 0.055), (0, x * (E - 0.0225), 0.0275), 0.010, 4)
m.cyl("chrome", 0.055, 0.006, (0, 0.10, 0.032), "z", 48, 0.002)
m.ring("seam", 0.040, 0.002, (0, 0.10, 0.0355), "z", 40, 6)
for k in range(-2, 3):
    m.box("seam", (0.004, 0.044 - 0.006 * abs(k), 0.002), (k * 0.011, 0.10, 0.0352))

# The wall panels, each in three boards with a fine joint, and the shelf in the corner.
for k in range(3):
    z, high = 0.055 + (k + 0.5) * 0.640, 0.637
    m.box("acrylic", (0.895, 0.016, high), (0, E - 0.010, z), 0.002)
    m.box("acrylic", (0.016, 0.880, high), (-E + 0.010, -0.005, z), 0.002)
m.box("seam", (0.880, 0.006, 1.90), (0, E - 0.012, 1.010))
m.box("seam", (0.006, 0.870, 1.90), (-E + 0.012, -0.005, 1.010))
m.box("acrylic", (0.200, 0.110, 0.012), (-0.325, 0.372, 1.240), 0.004)
m.cyl("pipe_blue", 0.026, 0.150, (-0.365, 0.372, 1.321), "z", 32, 0.008)   # a bottle
m.cyl("abs_white", 0.015, 0.030, (-0.365, 0.372, 1.410), "z", 24, 0.003)
m.box("paint_cream", (0.070, 0.045, 0.022), (-0.285, 0.372, 1.257), 0.009, 4)  # the soap

# The frame and the glass: a fixed side on the right, a door in front that slides along its rail.
def post(x, y):
    m.box("chrome", (0.022, 0.022, GLASS - 0.050), (x, y, 0.050 + (GLASS - 0.050) / 2), 0.003)

post(E - 0.013, E - 0.013)
post(E - 0.013, -E + 0.013)
post(-E + 0.013, -E + 0.013)
for z, t in ((0.064, 0.020), (GLASS - 0.012, 0.030)):
    m.box("chrome", (0.018, 0.860, t), (E - 0.013, 0, z), 0.003)
    m.box("chrome", (0.860, 0.024, t), (0, -E + 0.013, z), 0.003)
m.box("clear_glass", (0.006, 0.850, GLASS - 0.090), (E - 0.013, 0, 0.072 + (GLASS - 0.090) / 2))
m.box("clear_glass", (0.430, 0.006, GLASS - 0.090), (0.215, -E + 0.008, 0.072 + (GLASS - 0.090) / 2))
m.box("clear_glass", (0.440, 0.006, GLASS - 0.090), (-0.210, -E + 0.019, 0.072 + (GLASS - 0.090) / 2))
m.box("chrome", (0.010, 0.014, GLASS - 0.090), (0.012, -E + 0.019, 0.072 + (GLASS - 0.090) / 2), 0.002)
m.pipe("chrome", 0.007, [(-0.030, -E + 0.020, 0.94), (-0.030, -E - 0.018, 0.94), (-0.030, -E - 0.018, 1.20), (-0.030, -E + 0.020, 1.20)], 0.015)

# The water: the thermostat bar, the riser to the wide head, the rail with the hand shower.
W = E - 0.055  # how far out from the back wall the bar stands
m.cyl("chrome", 0.021, 0.230, (0.10, W, 1.080), "x", 40, 0.003)
for x, colour in ((-0.030, "pipe_red"), (0.230, "pipe_blue")):
    m.cyl("chrome", 0.025, 0.046, (x, W, 1.080), "x", 24, 0.004)
    m.cyl(colour, 0.0255, 0.004, (x + (0.018 if x > 0.1 else -0.018), W, 1.080), "x", 24)
for x in (0.030, 0.170):
    m.cyl("chrome", 0.030, 0.012, (x, E - 0.022, 1.080), "y", 32, 0.003)
    m.cyl("chrome", 0.012, 0.050, (x, E - 0.040, 1.080), "y", 20)
m.pipe("chrome", 0.0095, [(0.10, W, 1.095), (0.10, W, 2.088), (0.10, 0.06, 2.088), (0.10, 0.06, 2.050)], 0.07, 12, 16)
m.cyl("chrome", 0.110, 0.010, (0.10, 0.06, 2.043), "z", 64, 0.003)
m.cyl("abs_grey", 0.100, 0.004, (0.10, 0.06, 2.037), "z", 56)
m.cyl("chrome", 0.014, 0.034, (0.10, W + 0.024, 1.930), "y", 20, 0.002)
m.box("chrome", (0.034, 0.040, 0.044), (0.10, W - 0.004, 1.640), 0.006)
m.pipe("chrome", 0.011, [(0.10, W - 0.030, 1.600), (0.10, W - 0.075, 1.760)], sides=16)
m.cyl("chrome", 0.045, 0.022, (0.10, W - 0.092, 1.775), "y", 40, 0.005)
m.cyl("abs_grey", 0.038, 0.004, (0.10, W - 0.104, 1.775), "y", 36)
m.pipe("brushed_steel", 0.006, [(0.10, W - 0.030, 1.598), (0.10, W - 0.026, 1.300), (0.02, W - 0.016, 0.740), (0.16, W - 0.012, 0.740), (0.10, W, 1.060)], 0.12, 10, 8)

m.done()

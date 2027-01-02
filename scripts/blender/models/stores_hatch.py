# The counter of a shop that takes no money, 1.60 x 1.10 x 0.80 m: the "stores_hatch" row of data/machines/catalog.ron. An
# oak front of upright boards on a dark plinth, a pale worktop, a screen that says what there is, a tray for what comes
# back, open shelves on the side whoever serves stands at. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("stores_hatch", size=(1.60, 1.10, 0.80))
W, D, TOP = 1.60, 0.80, 0.920
F = -D / 2

# The plinth, the two cheeks, the front's boards between a lower and an upper rail, a line of colour over them.
m.box("paint_graphite", (W - 0.120, D - 0.160, 0.080), (0, 0.010, 0.040), 0.004)
for x in (-1, 1):
    m.box("oak", (0.030, D - 0.070, TOP - 0.110), (x * (W / 2 - 0.045), 0.010, 0.080 + (TOP - 0.110) / 2), 0.004)
m.box("seam", (W - 0.120, 0.010, TOP - 0.130), (0, F + 0.066, 0.080 + (TOP - 0.130) / 2))
for k in range(12):
    m.box("oak", (0.1215, 0.022, TOP - 0.250), (-0.6875 + 0.125 * k, F + 0.052, 0.120 + (TOP - 0.250) / 2), 0.004)
m.box("paint_sky", (W - 0.100, 0.024, 0.070), (0, F + 0.050, TOP - 0.078), 0.004)
m.box("oak", (W - 0.100, 0.026, 0.040), (0, F + 0.051, 0.100), 0.004)

# The worktop, over the front so that a knee fits under it.
m.box("worktop", (W, D, 0.036), (0, 0, TOP - 0.018), 0.008, 3)

# Behind: a floor, a shelf, and what lies on them: two crates and folded linen.
m.box("oak", (W - 0.120, D - 0.170, 0.018), (0, 0.030, 0.090))
m.box("oak", (W - 0.120, D - 0.170, 0.018), (0, 0.030, 0.500), 0.002)
for x, c in ((-0.480, "paint_sun"), (0.020, "moulded_green")):
    m.box(c, (0.440, 0.340, 0.240), (x, 0.130, 0.220), 0.014, 3)
    m.box("seam", (0.400, 0.300, 0.006), (x, 0.130, 0.341))
for k in range(4):
    for x, c in ((-0.460, "linen"), (-0.120, "blanket"), (0.480, "canvas_mint")):
        m.box(c, (0.270, 0.300, 0.046), (x, 0.140 + 0.006 * (k % 2), 0.534 + 0.050 * k), 0.016, 3)

# On it: the screen on its foot, turned to who comes, a tray for what is brought back, a bell.
m.cyl("paint_graphite", 0.070, 0.012, (-0.520, -0.060, TOP + 0.006), "z", 40, 0.003)
m.cyl("brushed_steel", 0.012, 0.090, (-0.520, -0.060, TOP + 0.052), "z", 20)
m.lean(m.box("paint_graphite", (0.300, 0.016, 0.176), (-0.520, -0.075, TOP + 0.092), 0.006, 3), 14.0)
m.lean(m.box("screen_glass", (0.276, 0.004, 0.146), (-0.520, -0.085, TOP + 0.092), 0.002), 14.0)
for k, w in enumerate((0.180, 0.120, 0.150)):
    m.lean(m.box("green_lit" if k == 0 else "blue_lit", (w, 0.003, 0.014), (-0.520 - (0.220 - w) / 2, -0.0885 + 0.0090 * (1 - k), TOP + 0.128 - 0.036 * k)), 14.0)
m.box("ash_wood", (0.460, 0.320, 0.012), (0.420, -0.060, TOP + 0.006), 0.003)
for y in (-1, 1):
    m.box("ash_wood", (0.460, 0.012, 0.050), (0.420, -0.060 + y * 0.154, TOP + 0.025), 0.003)
for x in (-1, 1):
    m.box("ash_wood", (0.012, 0.320, 0.050), (0.420 + x * 0.224, -0.060, TOP + 0.025), 0.003)
m.turned("brass", [(0.0, 0.040), (0.016, 0.039), (0.032, 0.030), (0.040, 0.012), (0.042, 0.006), (0.0, 0.006)][::-1], (0.010, -0.120, TOP), "z", 36)
m.cyl("brass", 0.006, 0.014, (0.010, -0.120, TOP + 0.046), "z", 16, 0.002)

m.done()

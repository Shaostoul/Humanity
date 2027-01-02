# A tailor's dummy in a summer dress, 0.64 x 1.56 x 0.62 m: the "dress_form" row of data/machines/catalog.ron. No maker's
# design, name or mark, and nobody's figure. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from tailoring import BODY, dummy, over

m = Model("dress_form", size=(0.64, 1.56, 0.62))
dummy(m)
# The bodice from the shoulders to the waist, then the skirt, wider and deeper in its folds the lower it hangs.
over(m, "canvas_coral", [(z, w, d, y, 0.0) for z, w, d, y in BODY[3:8]] + [(1.050, 0.152, 0.120, 0.0, 0.015), (0.940, 0.196, 0.160, 0.0, 0.045), (0.780, 0.238, 0.208, 0.0, 0.070), (0.620, 0.268, 0.246, 0.0, 0.085), (0.520, 0.282, 0.262, 0.0, 0.090)], 0.007, 0.005, 72, 9)
# Two straps over the shoulders, a belt with its knot, a hem of another colour.
for s in (-1, 1):
    m.sheet("canvas_coral", [[(s * (0.088 + e * 0.022), y, z) for e in (-1, 1)] for y, z in ((-0.100, 1.372), (-0.078, 1.418), (-0.020, 1.438), (0.040, 1.430), (0.082, 1.376))], 0.005)
over(m, "cloth_wine", [(1.134, 0.128, 0.096, 0.005, 0.0), (1.112, 0.126, 0.094, 0.004, 0.0), (1.090, 0.131, 0.098, 0.003, 0.0)], 0.012, 0.005)
m.cushion("cloth_wine", (0.050, 0.026, 0.040), (0.040, -0.116, 1.112), 0.7, 0.3, 16, 8)
for dx, long in ((-0.012, 0.210), (0.020, 0.170)):
    m.sheet("cloth_wine", [[(0.040 + dx * (1 + k * 0.4) + e * 0.013, -0.122 - 0.030 * k - 0.004 * (k == 1), 1.100 - long * k / 3) for e in (-1, 1)] for k in range(4)], 0.003)
over(m, "cloth_wine", [(0.532, 0.281, 0.261, 0.0, 0.090), (0.508, 0.284, 0.264, 0.0, 0.090)], 0.010, 0.005, 72, 9)
m.done()

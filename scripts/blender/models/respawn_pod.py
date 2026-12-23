# The respawner, 0.90 x 2.20 x 0.90 m: the "respawn_pod" row of data/machines/*.ron. Where you wake: the
# new body grows out of sight, so its curved door is milky glass, closed; a ring of white light at the
# floor and one at the head are what flares when a mind arrives. Ours alone: nothing like it exists.
# docs/design/game-setting-and-intro.md section 2.1, docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("respawn_pod", size=(0.90, 2.20, 0.90))

# The foot and the head: two round caps, a ring of light in each.
m.turned("paint_graphite", [(0.0, 0.0), (0.430, 0.0), (0.450, 0.020), (0.450, 0.100), (0.0, 0.100)], seg=80)
m.turned("white_lit", [(0.0, 0.100), (0.440, 0.100), (0.440, 0.150), (0.0, 0.150)], seg=80)
m.turned("paint_graphite", [(0.0, 0.150), (0.446, 0.150), (0.446, 0.200), (0.420, 0.220), (0.0, 0.220)], seg=80)
m.turned("paint_graphite", [(0.0, 1.930), (0.420, 1.930), (0.446, 1.950), (0.446, 2.030), (0.0, 2.030)], seg=80)
m.turned("white_lit", [(0.0, 2.030), (0.440, 2.030), (0.440, 2.080), (0.0, 2.080)], seg=80)
m.turned("paint_graphite", [(0.0, 2.080), (0.450, 2.080), (0.450, 2.130), (0.380, 2.180), (0.200, 2.200), (0.0, 2.200)], seg=80)

# The body: a milky cylinder, a white shell round its back two thirds.
m.turned("milk_glass", [(0.0, 0.220), (0.405, 0.220), (0.405, 1.930), (0.0, 1.930)], seg=80)
for k in range(17):
    a = math.radians(-20 + 13.75 * k)
    m.pipe("abs_white", 0.046, [(0.392 * math.cos(a), 0.392 * math.sin(a), 0.215), (0.392 * math.cos(a), 0.392 * math.sin(a), 1.935)], sides=16)

# The door's two steel edges, its line down the middle, the handle, the small screen beside it.
for s in (-1, 1):
    a = math.radians(-90 + s * 62)
    m.pipe("brushed_steel", 0.011, [(0.411 * math.cos(a), 0.411 * math.sin(a), 0.220), (0.411 * math.cos(a), 0.411 * math.sin(a), 1.930)], sides=12)
m.box("seam", (0.004, 0.006, 1.700), (0, -0.4045, 1.075))
for s in (-1, 1):
    m.pipe("chrome", 0.007, [(s * 0.034, -0.398, 0.960), (s * 0.034, -0.432, 0.960), (s * 0.034, -0.432, 1.200), (s * 0.034, -0.398, 1.200)], 0.012, 6, 12)
m.box("abs_grey", (0.220, 0.020, 0.060), (0, -0.440, 1.990), 0.006)
m.box("screen_glass", (0.190, 0.004, 0.040), (0, -0.4505, 1.990), 0.003)
m.pipe("blue_lit", 0.0018, [(-0.080, -0.4535, 1.990), (-0.040, -0.4535, 1.990), (-0.028, -0.4535, 2.003), (-0.016, -0.4535, 1.978), (-0.004, -0.4535, 1.990), (0.080, -0.4535, 1.990)], 0.003, 2, 6)

m.done()

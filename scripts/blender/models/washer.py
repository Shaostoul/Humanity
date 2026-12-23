# A front-loading washing machine, 0.60 x 0.85 x 0.60 m: the "washer" row of data/machines/*.ron.
# Proportions are the common ones of a full-size European front loader (a 60 cm kitchen module, a
# door about 0.36 m across low enough to reach into, the controls in a band under the top). No
# maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("washer", size=(0.60, 0.85, 0.60))
W, H, D = m.w, m.h, m.d
F = m.front + 0.03  # the cabinet's front face; the door stands out from it

# The cabinet on four feet, with a worktop and a kick plate.
m.box("enamel", (W, D - 0.03, H - 0.045), (0, 0.015, 0.02 + (H - 0.045) / 2), 0.012, 4)
m.box("enamel", (W, D - 0.005, 0.025), (0, 0.0025, H - 0.0125), 0.008, 3)
for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.022, 0.024, (x * (W / 2 - 0.06), y * (D / 2 - 0.07), 0.012), "z", 20, 0.003)
m.box("seam", (W - 0.03, 0.004, 0.003), (0, F, 0.105))
m.box("seam", (W - 0.03, 0.004, 0.003), (0, F, 0.700))
m.box("seam", (0.050, 0.004, 0.050), (0.225, F - 0.001, 0.062), 0.004)  # the drain filter's hatch
m.box("enamel", (0.044, 0.006, 0.044), (0.225, F - 0.002, 0.062), 0.004)

# The control band: the soap drawer, the dial, the screen, the buttons.
m.box("abs_grey", (W - 0.024, 0.010, 0.105), (0, F - 0.003, 0.762), 0.004)
m.box("abs_white", (0.165, 0.012, 0.082), (-0.195, F - 0.007, 0.762), 0.005)
m.box("seam", (0.100, 0.006, 0.016), (-0.195, F - 0.013, 0.738), 0.004)
m.cyl("chrome", 0.036, 0.008, (-0.040, F - 0.011, 0.762), "y", 48, 0.002)
m.cyl("abs_white", 0.030, 0.026, (-0.040, F - 0.020, 0.762), "y", 40, 0.004)
m.box("amber_lit", (0.003, 0.003, 0.014), (-0.040, F - 0.034, 0.780), 0.001)
m.box("screen_glass", (0.120, 0.004, 0.046), (0.085, F - 0.010, 0.768), 0.003)
for i, on in enumerate((1, 1, 1, 0, 0)):
    m.box("amber_lit" if on else "seam", (0.013, 0.003, 0.006), (0.045 + i * 0.020, F - 0.013, 0.768), 0.001)
for i in range(4):
    m.cyl("chrome", 0.0085, 0.010, (0.175 + i * 0.028, F - 0.011, 0.768), "y", 24, 0.002)
    m.box("seam", (0.014, 0.002, 0.002), (0.175 + i * 0.028, F - 0.008, 0.750))

# The door: a chrome ring, a rubber seal, a domed dark window. The game draws glass solid, so the drum
# behind it is painted on it, as dim as it is through smoked glass: the back plate, the dark of the
# drum, its steel rim. Real bars and rings there read as bolts on the window.
C = 0.405
m.rings("door_glass", "dark_glass", (0, F, C), [
    (0.000, (0.034, 0.035, 0.037)), (0.045, (0.030, 0.031, 0.033)), (0.080, (0.012, 0.013, 0.015)),
    (0.106, (0.010, 0.011, 0.013)), (0.110, (0.085, 0.086, 0.088)), (0.117, (0.060, 0.061, 0.063)),
    (0.121, (0.016, 0.017, 0.019)), (0.148, (0.020, 0.022, 0.025))])
m.cyl("seam", 0.212, 0.010, (0, F - 0.002, C), "y", 64, 0.002)
m.ring("chrome", 0.180, 0.026, (0, F - 0.014, C), "y", 64, 14, 0.9)
m.ring("rubber", 0.150, 0.010, (0, F - 0.020, C), "y", 56, 8)
m.dome("door_glass", 0.148, 0.0325, (0, F - 0.006, C))
m.box("chrome", (0.020, 0.026, 0.085), (0.196, F - 0.036, C), 0.008, 4)  # the handle
m.box("seam", (0.018, 0.018, 0.090), (-0.212, F - 0.010, C), 0.004)      # the hinge

m.done()

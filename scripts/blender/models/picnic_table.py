# A picnic table with its two benches, 1.80 x 0.89 x 1.50 m, the top 0.75 m up and the seats 0.45 m: the
# "picnic_table" row of data/machines/catalog.ron. Oak boards on two slanted oak frames, bolted; a bowl of apples on
# it. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("picnic_table", size=(1.80, 0.89, 1.50))

for k in range(5):
    m.box("oak", (1.800, 0.142, 0.036), (0, -0.300 + 0.150 * k, 0.732), 0.006)
for s in (-1, 1):
    for k in range(2):
        m.box("oak", (1.800, 0.138, 0.036), (0, s * (0.681 - 0.146 * k), 0.432), 0.006)
for x in (-0.600, 0.600):
    # Under the top, under the seats, and a slanted leg each side with its bolts.
    m.box("oak", (0.042, 0.700, 0.090), (x, 0, 0.669), 0.004)
    m.box("oak", (0.042, 1.440, 0.090), (x, 0, 0.369), 0.004)
    for s in (-1, 1):
        m.lean(m.box("oak", (0.040, 0.090, 0.775), (x + 0.041, s * 0.395, 0.373), 0.004), s * 24.0)
        for y, z in ((0.258, 0.669), (0.391, 0.369)):
            m.cyl("steel", 0.010, 0.008, (x + 0.064, s * y, z), "x", 6, 0.001)
            m.cyl("steel", 0.010, 0.008, (x - 0.024, s * y, z), "x", 6, 0.001)
# The braces from the seats' beams up to the middle of the top.
for s in (-1, 1):
    m.lean(m.box("oak", (0.620, 0.070, 0.036), (s * 0.300, 0, 0.545), 0.004), s * 29.0, "y")

m.turned("ceramic", [(0.0, 0.0), (0.060, 0.0), (0.064, 0.006), (0.110, 0.044), (0.128, 0.074), (0.122, 0.074), (0.102, 0.046), (0.056, 0.012), (0.0, 0.010)], (0.300, 0.040, 0.750), "z", 32)
APPLE = [(0.0, 0.0), (0.018, 0.001), (0.033, 0.016), (0.036, 0.036), (0.028, 0.056), (0.010, 0.060), (0.0, 0.054)]
for x, y, z in ((-0.040, -0.030, 0.026), (0.038, -0.034, 0.028), (0.002, 0.044, 0.027), (0.0, -0.002, 0.066), (0.066, 0.036, 0.040)):
    m.turned("apple_red", APPLE, (0.300 + x, 0.040 + y, 0.750 + z), "z", 14)
    m.cyl("ash_wood", 0.0015, 0.016, (0.300 + x, 0.040 + y, 0.750 + z + 0.060), "z", 5)

m.done()

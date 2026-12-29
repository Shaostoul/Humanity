# A street bench for three, 1.80 x 0.85 x 0.64 m, its seat 0.45 m up: the "street_bench" row of
# data/machines/catalog.ron. Oak slats, a little hollow to sit in and a back that leans, on two bent iron
# frames with an armrest each. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("street_bench", size=(1.80, 0.85, 0.64))
F, B = -0.302, 0.302  # the feet, before and behind

for x in (-0.78, 0.78):
    # The front leg, bent back into the armrest; the back leg, bent up into the back; what carries the seat.
    m.pipe("cast_iron", 0.018, [(x, F, 0.012), (x, -0.235, 0.400), (x, -0.275, 0.640), (x, 0.215, 0.660)], 0.070, 7, 12)
    m.pipe("cast_iron", 0.018, [(x, B, 0.012), (x, 0.150, 0.385), (x, 0.272, 0.820)], 0.120, 7, 12)
    m.pipe("cast_iron", 0.015, [(x, -0.250, 0.402), (x, -0.040, 0.392), (x, 0.165, 0.390)], 0.060, 5, 12)
    m.box("oak", (0.052, 0.330, 0.022), (x, -0.060, 0.684), 0.008, 3)
    for y in (F, B):
        m.box("cast_iron", (0.070, 0.036, 0.012), (x, y, 0.006), 0.003)
        m.cyl("steel", 0.008, 0.006, (x + 0.022, y, 0.015), "z", 6, 0.001)

# The seat: five slats, the middle ones a finger lower than the first.
for k, z in enumerate((0.433, 0.424, 0.420, 0.420, 0.422)):
    m.box("oak", (1.800, 0.074, 0.026), (0, -0.222 + 0.083 * k, z), 0.007, 3)
# The back: four slats up the bent leg, each leaning with it.
for z in (0.500, 0.605, 0.710, 0.812):
    y = 0.150 + 0.122 * (z - 0.385) / 0.435 - 0.032
    m.lean(m.box("oak", (1.800, 0.024, 0.076), (0, y, z), 0.007, 3), -15.7)

m.done()

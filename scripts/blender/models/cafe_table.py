# A round table for two on a cafe's terrace, 0.72 m across, its top 0.74 m up, with the pole of the parasol
# over it (parasol.py) through the middle, 2.42 m to the pole's top: the "cafe_table" row of
# data/machines/catalog.ron. Painted steel on a cast foot; two cups and daisies in a jar. No maker's design, name
# or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("cafe_table", size=(0.72, 2.42, 0.72))

# The foot, the stem, the pole, and the collar that holds the pole.
m.turned("cast_iron", [(0.0, 0.0), (0.230, 0.0), (0.234, 0.008), (0.228, 0.020), (0.120, 0.034), (0.046, 0.060), (0.036, 0.110), (0.036, 0.680), (0.110, 0.712), (0.0, 0.714)], (0, 0, 0), "z", 40)
m.cyl("abs_white", 0.019, 1.700, (0, 0, 1.570), "z", 20)
m.turned("abs_white", [(0.0, 2.408), (0.019, 2.408), (0.024, 2.412), (0.014, 2.420), (0.0, 2.420)], (0, 0, 0), "z", 20)
m.turned("steel", [(0.020, 0.740), (0.034, 0.740), (0.034, 0.768), (0.026, 0.774), (0.020, 0.774)], (0, 0, 0), "z", 24)
# The top: a steel plate with a rolled edge.
m.turned("paint_sun", [(0.0, 0.714), (0.342, 0.714), (0.354, 0.716), (0.360, 0.726), (0.356, 0.738), (0.346, 0.742), (0.338, 0.740), (0.0, 0.740)], (0, 0, 0), "z", 56)

for x, y, turn in ((-0.205, -0.050, 0.7), (0.170, 0.150, 2.6)):
    m.turned("ceramic", [(0.0, 0.0), (0.030, 0.0), (0.034, 0.004), (0.066, 0.012), (0.064, 0.015), (0.032, 0.007), (0.0, 0.007)], (x, y, 0.740), "z", 28)
    m.turned("ceramic", [(0.0, 0.008), (0.022, 0.008), (0.026, 0.014), (0.038, 0.050), (0.040, 0.066), (0.037, 0.066), (0.034, 0.048), (0.022, 0.018), (0.0, 0.016)], (x, y, 0.740), "z", 28)
    m.cyl("ash_wood", 0.0345, 0.002, (x, y, 0.795), "z", 24)
    c, s = math.cos(turn), math.sin(turn)
    m.pipe("ceramic", 0.004, [(x + c * r, y + s * r, 0.740 + z) for r, z in ((0.036, 0.058), (0.062, 0.056), (0.056, 0.026), (0.030, 0.024))], 0.014, 4, 8)

# Daisies in a jar.
J = (0.130, -0.170)
m.turned("milk_glass", [(0.0, 0.0), (0.032, 0.0), (0.036, 0.006), (0.036, 0.062), (0.026, 0.076), (0.028, 0.090), (0.024, 0.090), (0.0, 0.084)], (J[0], J[1], 0.740), "z", 24)
for k in range(7):
    a, far = k * 2.399, 0.020 + 0.0065 * k
    top = (J[0] + far * 1.7 * math.cos(a), J[1] + far * 1.7 * math.sin(a), 0.740 + 0.205 - 0.007 * k)
    m.pipe("leaf_green", 0.0016, [(J[0], J[1], 0.815), (J[0] + far * 0.7 * math.cos(a), J[1] + far * 0.7 * math.sin(a), 0.880), top], 0.03, 3, 4)
    m.cyl("petal_white", 0.017, 0.003, top, "z", 10, 0.0, 0.021)
    m.dome("paint_sun", 0.007, 0.005, (top[0], top[1], top[2] + 0.001), "z", 8, 4)

m.done()

# A fig in a big stoneware pot, 0.92 x 1.62 x 0.87 m: the "potted_fig" row of data/machines/catalog.ron, for the halls,
# offices and waiting rooms people share. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("potted_fig", size=(0.92, 1.62, 0.87))
m.turned("ceramic", [(0.0, 0.0), (0.170, 0.0), (0.182, 0.020), (0.226, 0.200), (0.242, 0.380), (0.250, 0.402), (0.250, 0.430), (0.226, 0.430), (0.218, 0.380), (0.0, 0.380)], (0, 0, 0), "z", 40)
m.ring("tank_blue", 0.214, 0.010, (0, 0, 0.140), "z", 40, 8)
m.cyl("seam", 0.216, 0.020, (0, 0, 0.392), "z", 32)
for k in range(14):
    a = 2.4 * k
    m.dome("ceramic", 0.016 + 0.006 * (k % 3), 0.012, (0.170 * math.cos(a) * (0.55 + 0.03 * k), 0.170 * math.sin(a) * (0.55 + 0.03 * k), 0.402), "z", 8, 3)

# Three stems that lean apart, a few boughs, and broad leaves where the light is.
TIPS = []
for s in range(3):
    a = math.radians(120 * s + 20)
    c, n = math.cos(a), math.sin(a)
    top = 1.480 - 0.130 * s
    stem = [(0.040 * c, 0.040 * n, 0.390), (0.060 * c, 0.060 * n, 0.390 + 0.35 * (top - 0.39)), (0.130 * c, 0.130 * n, 0.390 + 0.72 * (top - 0.39)), (0.150 * c, 0.150 * n, top)]
    m.pipe("ash_wood", 0.014, stem, 0.100, 5, 8)
    TIPS.append((stem[3], a, 1.0))
    for b in range(4):
        t = 0.52 + 0.14 * b
        z = 0.390 + t * (top - 0.390)
        base = (c * (0.060 + 0.075 * t), n * (0.060 + 0.075 * t), z)
        out = a + math.radians((-70, 60, -25, 150)[b])
        tip = (base[0] + 0.190 * math.cos(out), base[1] + 0.190 * math.sin(out), z + 0.130)
        m.pipe("ash_wood", 0.007, [base, ((base[0] + tip[0]) / 2, (base[1] + tip[1]) / 2, z + 0.085), tip], 0.040, 3, 6)
        TIPS.append((tip, out, 0.9))


def leaf(at, turn, rise, long):
    """One broad leaf with a crease down its middle, from `at` outward, drooping at its tip."""
    c, s = math.cos(turn), math.sin(turn)
    rows = []
    for t, w in ((0.0, 0.03), (0.18, 0.16), (0.45, 0.30), (0.72, 0.26), (0.92, 0.12), (1.0, 0.01)):
        out = long * t * math.cos(rise)
        up = long * (t * math.sin(rise) - 0.34 * t * t)
        rows.append([(at[0] + c * out - s * e * w * long, at[1] + s * out + c * e * w * long, at[2] + up + (0.0 if e == 0 else 0.10 * w * long)) for e in (-1, 0, 1)])
    m.sheet(("leaf_green", "moulded_green")[int(abs(turn) * 7) % 2], rows, 0.002)


for i, (at, a, size) in enumerate(TIPS):
    for k in range(7):
        turn = a + 2.399 * k
        leaf((at[0], at[1], at[2] - 0.020 * k), turn, math.radians(64 - 11 * k), size * (0.150 + 0.014 * k))

m.done()

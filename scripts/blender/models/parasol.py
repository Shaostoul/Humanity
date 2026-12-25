# A parasol, 2.40 m across and 0.55 m from its hem to its tip: the "parasol" row of data/machines/catalog.ron. It
# hangs over a cafe table, whose pole goes up into its hub (cafe_table.py), high enough to walk under. Eight
# panels of cloth, every other one white, on eight steel ribs. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("parasol", size=(2.40, 0.55, 2.40))
R, RIM, TIP = 1.198, 0.115, 0.500
CLOTH = ("canvas_coral", "canvas_white", "canvas_sun", "canvas_white", "canvas_mint", "canvas_white", "canvas_sky", "canvas_white")

def rib(k):
    a = k * math.pi / 4
    return (R * math.cos(a), R * math.sin(a))

def on(k, out, side):
    """A spot of panel `k`: `out` from the tip (0) to the hem (1), `side` from its first rib to its second. The
    cloth hangs a little between the ribs, and its hem is drawn in."""
    (ax, ay), (bx, by) = rib(k), rib(k + 1)
    slack = 4 * side * (1 - side) * out
    pull = 1 - 0.030 * slack
    return ((ax + (bx - ax) * side) * out * pull, (ay + (by - ay) * side) * out * pull, TIP + (RIM - TIP) * out ** 1.12 - 0.030 * slack)

ACROSS = [i / 6 for i in range(7)]
for k, cloth in enumerate(CLOTH):
    m.sheet(cloth, [[on(k, out, s) for s in ACROSS] for out in (0.0, 0.25, 0.5, 0.75, 1.0)], 0.003)
    # The hem's flap, cut in three scallops.
    top = [on(k, 1.0, i / 12) for i in range(13)]
    low = [(x, y, z - 0.048 - 0.034 * abs(math.sin(math.pi * i / 4))) for i, (x, y, z) in enumerate(top)]
    m.sheet(cloth, [top, low], 0.003)
    x, y = rib(k)
    m.pipe("abs_white", 0.006, [(0, 0, TIP - 0.030), (x * 0.5, y * 0.5, TIP + (RIM - TIP) * 0.5 ** 1.12 - 0.010), (x * 0.985, y * 0.985, RIM - 0.004)], 0.10, 2, 8)
    m.cyl("abs_white", 0.009, 0.020, (x * 0.988, y * 0.988, RIM - 0.004), "z", 10, 0.002)

# The hub under the cloth and the cap over it.
m.turned("abs_white", [(0.0, 0.420), (0.030, 0.420), (0.036, 0.428), (0.036, 0.470), (0.022, 0.482), (0.0, 0.482)], (0, 0, 0), "z", 24)
m.turned("paint_sun", [(0.0, TIP - 0.006), (0.030, TIP - 0.004), (0.012, 0.508), (0.013, 0.516), (0.020, 0.530), (0.013, 0.546), (0.0, 0.550)], (0, 0, 0), "z", 20)

m.done()

# A folding screen, 0.630 x 1.881 x 2.824 m: the "privacy_screen" row of data/machines/catalog.ron, for who has not
# downloaded the finer one (data/models/packs.ron). Three leaves of steel tube on small wheels, hinged to stand in
# a zigzag, pale green cloth gathered between two bars in each. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("privacy_screen", size=(0.630, 1.881, 2.824))
W, H, D = 0.630, 1.881, 2.824

# The four posts, in a zigzag along the depth; every post on a cross foot with two wheels.
AT = [((-1) ** k * 0.190, -1.380 + 0.920 * k) for k in range(4)]
for x, y in AT:
    m.cyl("abs_white", 0.014, H - 0.110, (x, y, 0.110 + (H - 0.110) / 2 - 0.004), "z", 20)
    m.cyl("rubber", 0.016, 0.010, (x, y, H - 0.005), "z", 20, 0.003)
    m.box("abs_white", (0.240, 0.030, 0.024), (x, y, 0.104), 0.006)
    for s in (-1, 1):
        m.cyl("rubber", 0.030, 0.020, (x + s * 0.105, y, 0.030), "y", 24, 0.004)
        m.box("abs_grey", (0.022, 0.028, 0.050), (x + s * 0.105, y, 0.070), 0.004)

# Each leaf: a bar above, one below, the cloth between them in soft folds.
for (ax, ay), (bx, by) in zip(AT, AT[1:]):
    long = math.hypot(bx - ax, by - ay)
    turn = -math.degrees(math.atan2(bx - ax, by - ay))
    mid = ((ax + bx) / 2, (ay + by) / 2)
    for z in (0.420, 1.780):
        m.lean(m.cyl("abs_white", 0.010, long - 0.020, (mid[0], mid[1], z), "y", 16), turn, "z")
    folds = 48
    rows = []
    for z in (0.424, 0.800, 1.400, 1.776):
        row = []
        for k in range(folds + 1):
            t = 0.030 + 0.940 * k / folds
            off = 0.016 * math.sin(k * math.pi / 2.0) * (0.7 if z in (0.424, 1.776) else 1.0)
            nx, ny = (by - ay) / long, -(bx - ax) / long
            row.append((ax + (bx - ax) * t + nx * off, ay + (by - ay) * t + ny * off, z))
        rows.append(row)
    m.sheet("canvas_mint", rows, 0.003)

m.done()

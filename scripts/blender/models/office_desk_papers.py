# The desk of whoever keeps the plans, 1.40 x 1.18 x 0.70 m: a drawing rolled out under a ruler, binders in a row, a lamp bent over it, a
# small screen and a plant (office.py). No maker's design, name or mark. docs/design/blender-models.md
import math, os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import office
from hos_model import Model

m = Model("office_desk_papers", size=(1.40, 1.18, 0.70))
m.max_triangles = 14000
TOP = 0.750
dice = random.Random(9)
office.table(m)
# The plan of a house, its corners curling up: walls, rooms, a stair, and the ruler that lies across it.
rows = []
for j in range(13):
    v = j / 12 - 0.5
    rows.append([(-0.100 + 0.640 * u, -0.110 + 0.420 * v, TOP + 0.0015 + 0.030 * max(0.0, abs(u) - 0.40) ** 1.0 * 4 * (0.4 + abs(v))) for u in (k / 16 - 0.5 for k in range(17))])
m.sheet("canvas_white", rows, 0.0012)
at = office.turned((-0.100, -0.110, TOP + 0.0030), 0.0)
for x, y, w, d in ((0, 0.150, 0.440, 0.005), (0, -0.150, 0.440, 0.005), (-0.220, 0, 0.005, 0.305), (0.220, 0, 0.005, 0.305), (0.020, 0.040, 0.005, 0.220),
                   (-0.100, 0.030, 0.235, 0.004), (0.120, -0.040, 0.200, 0.004), (0.120, 0.060, 0.004, 0.180)):
    m.box("pipe_blue", (w, d, 0.0008), at(x, y, 0))
for k in range(6):
    m.box("pipe_blue", (0.030, 0.0025, 0.0008), at(-0.190, -0.020 - 0.018 * k, 0))
office.put(m.box("paint_sun", (0.300, 0.032, 0.003), (-0.060, -0.215, TOP + 0.0060), 0.001), (-0.060, -0.215, TOP), 17.0)
office.put(m.cyl("pipe_red", 0.0040, 0.160, (0.120, -0.060, TOP + 0.0085), "x", 8, 0.001), (0.120, -0.060, TOP), -35.0)
office.binders(m, (0.300, 0.190, TOP), ("cloth_navy", "pipe_red", "cloth_moss", "paint_sun", "cloth_navy"), dice)
office.screen(m, (-0.120, 0.235, TOP), 5.0, 0.400, 0.250)
office.lamp(m, "paint_coral", (-0.580, 0.190, TOP), 48.0)
office.cup(m, "canvas_sky", (0.480, -0.180, TOP))
office.cup(m, "oak", (-0.500, -0.060, TOP), True)
# Plans that wait, rolled up with a band round each.
for k, (y, z) in enumerate(((-0.260, 0.026), (-0.206, 0.026), (-0.233, 0.072))):
    m.cyl("canvas_white", 0.025, 0.300 + 0.03 * k, (0.505, y - 0.010, TOP + z), "x", 20, 0.001)
    m.cyl("pipe_red", 0.0258, 0.010, (0.480 + 0.03 * k, y - 0.010, TOP + z), "x", 20)
m.done()

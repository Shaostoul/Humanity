# A bookshelf, 0.91 x 2.00 x 0.57 m: the "bookshelf" row of data/machines/*.ron. Oak, five boards of
# books, two boxes and a bowl. No maker's design, name or mark. docs/design/blender-models.md
import math, os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("bookshelf", size=(0.91, 2.00, 0.57))
F = -0.285

COVERS = ("pipe_blue", "pipe_red", "moulded_green", "tank_blue", "paint_cream", "paint_graphite", "quilt", "worktop")
dice = random.Random(7)

def books(x0, x1, z, deep, tall):
    """A row of books standing from `x0` to `x1` on the board at `z`, the last one leaning on them."""
    x = x0
    while x < x1:
        t, h, d = dice.uniform(0.018, 0.045), dice.uniform(0.72, 1.0) * tall, dice.uniform(0.80, 1.0) * deep
        if x + t > x1:
            break
        y = F + 0.045 + d / 2
        cover = dice.choice(COVERS)
        m.box(cover, (t - 0.0015, d, h), (x + t / 2, y, z + h / 2), 0.002)
        m.box("linen", (t - 0.007, d - 0.006, 0.002), (x + t / 2, y + 0.004, z + h + 0.0002))
        x += t

for x in (-1, 1):
    m.box("oak", (0.024, 0.560, 1.970), (x * 0.438, 0, 0.985), 0.004)
m.box("oak", (0.910, 0.570, 0.030), (0, 0, 1.985), 0.006, 3)
m.box("oak", (0.852, 0.012, 1.900), (0, 0.274, 1.030))
m.box("oak", (0.852, 0.020, 0.070), (0, F + 0.030, 0.035), 0.002)
BOARDS = (0.083, 0.463, 0.843, 1.213, 1.583)
for z in BOARDS:
    m.box("oak", (0.852, 0.540, 0.026), (0, 0, z), 0.003)
Z = [z + 0.013 for z in BOARDS]
books(-0.420, 0.130, Z[1], 0.230, 0.300)
books(-0.100, 0.420, Z[2], 0.220, 0.290)
books(-0.420, 0.420, Z[3], 0.210, 0.280)
books(-0.420, 0.020, Z[4], 0.230, 0.300)
for x in (-0.215, 0.215):
    m.box("linen", (0.390, 0.420, 0.270), (x, -0.020, Z[0] + 0.135), 0.014, 3)
    m.box("oak", (0.090, 0.006, 0.026), (x, F + 0.054, Z[0] + 0.190), 0.002)
m.turned("ceramic", [(0.0, 0.0), (0.045, 0.0), (0.048, 0.010), (0.075, 0.060), (0.070, 0.120), (0.035, 0.170), (0.040, 0.200), (0.034, 0.200), (0.029, 0.170), (0.0, 0.160)], (0.290, -0.100, Z[1]), "z", 40)
m.turned("copper", [(0.0, 0.0), (0.060, 0.0), (0.090, 0.040), (0.094, 0.070), (0.090, 0.070), (0.056, 0.010), (0.0, 0.008)], (-0.280, -0.100, Z[2]), "z", 40)
m.box("oak", (0.260, 0.260, 0.150), (0.250, -0.080, Z[4] + 0.075), 0.005)
m.box("seam", (0.262, 0.262, 0.003), (0.250, -0.080, Z[4] + 0.112))
m.box("brass", (0.030, 0.008, 0.030), (0.250, -0.212, Z[4] + 0.112), 0.002)

m.done()

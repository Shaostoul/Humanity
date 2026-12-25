# A box of books to share, on a post beside the way, 0.58 x 1.58 x 0.49 m: the "book_box" row of
# data/machines/catalog.ron. A little painted house with a glass door, two shelves of books and a pitched roof. No
# maker's design, name or mark. docs/design/blender-models.md
import math, os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("book_box", size=(0.58, 1.58, 0.49))
W, D, LOW, HIGH = 0.480, 0.340, 0.880, 1.340  # the little house: across, deep, its floor and its eaves
F = -D / 2
COVERS = ("canvas_coral", "canvas_sun", "canvas_mint", "canvas_sky", "pipe_blue", "pipe_red", "moulded_green", "paint_cream")
dice = random.Random(11)

# The post, on a foot, with two brackets up to the house.
m.box("oak", (0.090, 0.090, 0.870), (0, 0, 0.445), 0.008)
m.box("cast_iron", (0.190, 0.190, 0.012), (0, 0, 0.006), 0.003)
for s in (-1, 1):
    m.lean(m.box("oak", (0.036, 0.040, 0.250), (s * 0.110, 0, 0.785), 0.004), s * 45.0, "y")

# Floor, sides, back, the shelf between, and the front's frame round the door.
m.box("paint_sky", (W + 0.030, D + 0.030, 0.022), (0, 0, LOW), 0.004)
for s in (-1, 1):
    m.box("paint_sky", (0.018, D, HIGH - LOW), (s * (W / 2 - 0.009), 0, (LOW + HIGH) / 2), 0.002)
m.box("paint_sky", (W, 0.014, HIGH - LOW), (0, D / 2 - 0.007, (LOW + HIGH) / 2), 0.002)
m.box("oak", (W - 0.036, D - 0.050, 0.014), (0, 0.004, 1.110), 0.002)
for s in (-1, 1):
    m.box("canvas_white", (0.036, 0.020, HIGH - LOW - 0.022), (s * (W / 2 - 0.018), F - 0.010, (LOW + HIGH) / 2 + 0.011), 0.003)
for z in (LOW + 0.030, HIGH - 0.018):
    m.box("canvas_white", (W - 0.072, 0.020, 0.036), (0, F - 0.010, z), 0.003)
m.box("clear_glass", (W - 0.070, 0.004, HIGH - LOW - 0.080), (0, F - 0.010, (LOW + HIGH) / 2 + 0.006))
m.cyl("brass", 0.009, 0.016, (W / 2 - 0.020, F - 0.028, 1.100), "y", 16, 0.002)
for z in (LOW + 0.090, HIGH - 0.080):
    m.cyl("brass", 0.005, 0.044, (-W / 2 + 0.002, F - 0.018, z), "z", 10, 0.001)

# The roof: a gable before and behind, two slopes, a ridge.
TOP = 1.540
for y in (F, D / 2 - 0.007):
    m.sheet("canvas_white", [[(-W / 2, y, HIGH - 0.004), (W / 2, y, HIGH - 0.004)], [(-0.001, y, TOP - 0.012), (0.001, y, TOP - 0.012)]], 0.014)
for s in (-1, 1):
    m.sheet("paint_coral", [[(0, -0.242, TOP), (0, 0.242, TOP)], [(s * 0.292, -0.242, TOP - 0.226), (s * 0.292, 0.242, TOP - 0.226)]], 0.016)
m.cyl("paint_coral", 0.014, 0.490, (0, 0, TOP + 0.004), "y", 12, 0.002)
m.turned("paint_sun", [(0.0, 0.0), (0.010, 0.0), (0.007, 0.010), (0.016, 0.022), (0.010, 0.032), (0.0, 0.034)], (0, -0.225, 1.546), "z", 14)

def books(x, end, z, tall):
    """Books standing from `x` to `end` on the board at `z`."""
    while True:
        t, h = dice.uniform(0.016, 0.040), dice.uniform(0.74, 1.0) * tall
        if x + t > end:
            return
        m.box(dice.choice(COVERS), (t - 0.0015, 0.150, h), (x + t / 2, 0.020, z + h / 2), 0.002)
        m.box("linen", (t - 0.007, 0.145, 0.002), (x + t / 2, 0.022, z + h))
        x += t

books(-0.215, 0.120, LOW + 0.011, 0.195)
books(-0.080, 0.218, 1.117, 0.190)
m.lean(m.box("canvas_sun", (0.024, 0.150, 0.180), (0.150, 0.020, LOW + 0.104), 0.002), -14.0, "y")

m.done()

# A shelf of the ship's market, 0.92 x 0.62 x 2.44 m: the "market_shelf_fresh" row of data/machines/catalog.ron. Fruit and vegetables in crates, out of the ship's own gardens.
# No maker's design, name or mark: nothing aboard is sold, so nothing here has a price either. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("market_shelf_fresh", size=(0.920, 2.438, 0.615))
W, D, H = 0.920, 0.615, 2.438
SHELVES = (0.120, 0.560, 0.980, 1.400, 1.800)

# The frame: four posts, a tie across each end, five boards with a lip, a back of thin bars.
for x in (-1, 1):
    for y in (-1, 1):
        m.box("paint_graphite", (0.036, 0.036, H - 0.010), (x * (W / 2 - 0.018), y * (D / 2 - 0.018), H / 2 + 0.005), 0.004)
        m.box("rubber", (0.040, 0.040, 0.014), (x * (W / 2 - 0.020), y * (D / 2 - 0.020), 0.007))
    for z in (0.340, 1.190, 2.020):
        m.box("paint_graphite", (0.016, D - 0.060, 0.030), (x * (W / 2 - 0.018), 0, z))
for z in SHELVES:
    m.box("oak", (W - 0.010, D - 0.030, 0.022), (0, 0, z - 0.011), 0.003)
    m.box("paint_graphite", (W - 0.070, 0.010, 0.040), (0, -D / 2 + 0.010, z - 0.016), 0.002)
for z in (0.300, 0.740, 1.160, 1.580, 1.980):
    m.box("paint_graphite", (W - 0.070, 0.008, 0.014), (0, D / 2 - 0.018, z))


def crate(x, z, w):
    """An open crate of ash boards, its front lower than its back."""
    m.box("ash_wood", (w, 0.470, 0.012), (x, -0.030, z + 0.010))
    m.box("ash_wood", (w, 0.012, 0.085), (x, -0.262, z + 0.050), 0.002)
    m.box("ash_wood", (w, 0.012, 0.140), (x, 0.202, z + 0.078), 0.002)
    for e in (-1, 1):
        m.box("ash_wood", (0.012, 0.460, 0.100), (x + e * (w / 2 - 0.006), -0.030, z + 0.058), 0.002)


def fruit(x, y, z, r, what, tall=1.0):
    m.cushion(what, (2 * r, 2 * r, 2 * r * tall), (x, y, z), 0.95, 0.98, 10, 6)


# Roots below: a crate of carrots with their green, a crate of potatoes.
for x in (-0.215, 0.215):
    crate(x, 0.120, 0.410)
for k in range(8):
    x = -0.375 + 0.046 * k
    m.cyl("orange_peel", 0.008, 0.240, (x, -0.100, 0.215 + 0.010 * (k % 2)), "y", 10, 0.0, 0.022)
    m.cushion("leaf_green", (0.050, 0.120, 0.050), (x, 0.060, 0.225 + 0.010 * (k % 2)), 0.9, 0.7, 10, 6)
for k in range(20):
    fruit(0.075 + 0.070 * (k % 5) + 0.012 * (k // 5 % 2), -0.200 + 0.105 * (k // 5), 0.190 + 0.014 * (k % 3), 0.042, "bread_crust", 0.8)
# Cabbages and lettuce.
for x in (-0.215, 0.215):
    crate(x, 0.560, 0.410)
for k in range(6):
    fruit(-0.345 + 0.130 * (k % 3), -0.160 + 0.190 * (k // 3), 0.660, 0.074, "leaf_green", 0.9)
    m.cushion("leaf_green", (0.140, 0.150, 0.110), (0.085 + 0.130 * (k % 3), -0.160 + 0.190 * (k // 3), 0.650), 0.7, 0.9, 14, 6)
    m.cushion("canvas_sun", (0.070, 0.075, 0.122), (0.085 + 0.130 * (k % 3), -0.160 + 0.190 * (k // 3), 0.668), 0.7, 0.9, 12, 6)
# Tomatoes and peppers.
for x in (-0.215, 0.215):
    crate(x, 0.980, 0.410)
for k in range(24):
    fruit(-0.380 + 0.066 * (k % 6), -0.215 + 0.100 * (k // 6), 1.046 + 0.008 * (k % 2), 0.034, "apple_red", 0.86)
for k in range(15):
    x, y = 0.070 + 0.074 * (k % 5), -0.190 + 0.130 * (k // 5)
    fruit(x, y, 1.055, 0.036, ("paint_sun", "leaf_green", "apple_red")[k // 5], 1.25)
    m.cyl("leaf_green", 0.005, 0.022, (x, y, 1.104), "z", 6)
# Apples and oranges, heaped.
for x in (-0.215, 0.215):
    crate(x, 1.400, 0.410)
for side, what in ((-1, "apple_red"), (1, "orange_peel")):
    for k in range(20):
        fruit(side * 0.215 - 0.148 + 0.074 * (k % 5), -0.205 + 0.108 * (k // 5), 1.460, 0.037, what, 0.94)
    for k in range(8):
        fruit(side * 0.215 - 0.111 + 0.074 * (k % 4), -0.150 + 0.110 * (k // 4), 1.518, 0.037, what, 0.94)
# Herbs in pots above.
for k in range(6):
    x = -0.340 + 0.136 * k
    m.cyl("firebrick", 0.040, 0.090, (x, -0.180, 1.845), "z", 16, 0.0, 0.052)
    m.cushion("leaf_green", (0.120, 0.120, 0.110), (x, -0.180, 1.930), 0.9, 0.9, 14, 6)
    m.cushion(("petal_white", "leaf_green", "canvas_mint")[k % 3], (0.060, 0.060, 0.070), (x + 0.020, -0.200, 1.975), 0.9, 0.9, 10, 6)

# Over it a board in the aisle's own colour, with a picture of what lies here instead of a word.
m.box("leaf_green", (W - 0.040, 0.030, 0.230), (0, -D / 2 + 0.030, 2.310), 0.010, 3)
S = -D / 2 + 0.012
m.cushion("apple_red", (0.120, 0.014, 0.110), (0, S, 2.295), 0.9, 0.9, 20, 6)
m.box("oak", (0.008, 0.010, 0.036), (0.004, S, 2.362), 0.002)
m.lean(m.cushion("canvas_mint", (0.052, 0.012, 0.022), (0.032, S, 2.370), 0.9, 0.9, 12, 6), -24.0, "y")
for x in (-0.180, 0.180):
    m.cushion("orange_peel", (0.100, 0.014, 0.100), (x, S, 2.295), 0.9, 0.9, 20, 6)

m.done()

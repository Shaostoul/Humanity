# A shelf of the ship's market, 0.92 x 0.62 x 2.44 m: the "market_shelf_jars" row of data/machines/catalog.ron. Jars, tins and bottles.
# No maker's design, name or mark: nothing aboard is sold, so nothing here has a price either. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("market_shelf_jars", size=(0.920, 2.438, 0.615))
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


def jar(x, y, z, r, h, what, lid):
    m.cyl(what, r, h * 0.84, (x, y, z + h * 0.42), "z", 16)
    m.cyl("canvas_white", r * 1.015, h * 0.30, (x, y, z + h * 0.40), "z", 16)
    m.cyl(lid, r * 0.90, h * 0.15, (x, y, z + h * 0.915), "z", 16)


# Big tins below, two deep.
for k in range(4):
    for y in (-0.150, 0.110):
        x = -0.315 + 0.210 * k
        m.cyl("steel", 0.094, 0.270, (x, y, 0.255), "z", 20, 0.004)
        m.cyl(("paint_sun", "paint_coral", "paint_sky", "canvas_mint")[(k + (y > 0)) % 4], 0.0955, 0.190, (x, y, 0.255), "z", 20)
# Tins, two high.
for k in range(9):
    for h in range(2):
        x, c = -0.352 + 0.088 * k, ("paint_coral", "paint_sun", "leaf_green")[k // 3]
        m.cyl("steel", 0.040, 0.112, (x, -0.190, 0.616 + 0.113 * h), "z", 16)
        m.cyl(c, 0.0408, 0.084, (x, -0.190, 0.616 + 0.113 * h), "z", 16)
m.box("canvas_white", (0.780, 0.300, 0.190), (0, 0.080, 0.655), 0.006)
# Preserves: each row another fruit.
for k in range(8):
    c = ("apple_red", "orange_peel", "leaf_green", "paint_sun")[k // 2]
    for y in (-0.210, -0.090, 0.050):
        jar(-0.350 + 0.100 * k, y, 0.980, 0.043, 0.150, c, "paint_sun" if k % 2 else "steel")
# Dried beans, peas and grain in tall ones.
for k in range(6):
    for y in (-0.180, 0.010):
        jar(-0.338 + 0.135 * k, y, 1.400, 0.058, 0.225, ("bread_crust", "leaf_green", "apple_red", "canvas_sun", "petal_white", "ash_wood")[k], "ash_wood")
# Oil and juice.
for k in range(9):
    for y in (-0.200, -0.090):
        x, c = -0.352 + 0.088 * k, ("orange_peel", "apple_red", "leaf_green")[k // 3]
        m.cyl(c, 0.034, 0.180, (x, y, 1.890), "z", 14)
        m.cyl(c, 0.034, 0.060, (x, y, 2.010), "z", 14, 0.0, 0.013)
        m.cyl("seam", 0.015, 0.030, (x, y, 2.050), "z", 12)

# Over it a board in the aisle's own colour, with a picture of what lies here instead of a word.
m.box("paint_coral", (W - 0.040, 0.030, 0.230), (0, -D / 2 + 0.030, 2.310), 0.010, 3)
S = -D / 2 + 0.012
m.box("canvas_white", (0.090, 0.010, 0.120), (0, S, 2.300), 0.004)
m.box("canvas_sun", (0.076, 0.010, 0.026), (0, S, 2.378), 0.003)
for x in (-0.160, 0.160):
    m.box("canvas_white", (0.070, 0.010, 0.090), (x, S, 2.285), 0.004)
    m.box("canvas_sun", (0.058, 0.010, 0.020), (x, S, 2.345), 0.003)

m.done()

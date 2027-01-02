# A shelf of the ship's market, 0.92 x 0.62 x 2.44 m: the "market_shelf_grain" row of data/machines/catalog.ron. Flour, grain, rice and bread.
# No maker's design, name or mark: nothing aboard is sold, so nothing here has a price either. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("market_shelf_grain", size=(0.920, 2.438, 0.615))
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

# Sacks below, one on another, tied at the neck.
for x in (-0.215, 0.215):
    m.cushion("canvas_white", (0.405, 0.520, 0.215), (x, -0.010, 0.222), 0.55, 0.30, 24, 8)
m.cushion("linen", (0.420, 0.500, 0.190), (-0.190, 0.010, 0.400), 0.55, 0.30, 24, 8)
m.cushion("canvas_white", (0.085, 0.060, 0.050), (-0.190, -0.258, 0.405), 0.7, 0.6, 12, 6)
m.ring("ash_wood", 0.024, 0.006, (-0.190, -0.246, 0.405), "y", 14, 6)
# Flour in paper bags, folded over at the top.
for k in range(7):
    for y in (-0.205, -0.085):
        x = -0.345 + 0.115 * k
        m.box("canvas_white", (0.104, 0.082, 0.205), (x, y, 0.663), 0.010, 2)
        m.box(("paint_sky", "paint_sun", "canvas_coral")[(k // 2) % 3], (0.106, 0.084, 0.070), (x, y, 0.650), 0.010, 2)
        m.box("canvas_white", (0.100, 0.030, 0.026), (x, y, 0.776), 0.006, 2)
# Oats and flakes in boxes.
for k in range(6):
    m.box(("paint_coral", "paint_sky", "canvas_mint")[k // 2], (0.126, 0.240, 0.290), (-0.338 + 0.135 * k, -0.150, 1.125), 0.004)
    m.box("canvas_white", (0.090, 0.004, 0.120), (-0.338 + 0.135 * k, -0.271, 1.140), 0.001)
    m.cushion("canvas_sun", (0.060, 0.010, 0.040), (-0.338 + 0.135 * k, -0.274, 1.140), 0.9, 0.9, 12, 4)
# Two baskets of bread.
for x in (-0.215, 0.215):
    m.box("ash_wood", (0.400, 0.420, 0.020), (x, -0.070, 1.412))
    for y in (-0.275, 0.135):
        m.box("ash_wood", (0.400, 0.014, 0.110), (x, y, 1.455), 0.003)
    for e in (-0.193, 0.193):
        m.box("ash_wood", (0.014, 0.400, 0.110), (x + e, -0.070, 1.455), 0.003)
    for k in range(4):
        m.cushion("bread_crust", (0.085, 0.330, 0.085), (x - 0.138 + 0.092 * k, -0.070, 1.490 + 0.008 * (k % 2)), 0.8, 0.75, 16, 8)
    m.cushion("bread_crust", (0.190, 0.200, 0.110), (x + 0.020, -0.090, 1.565), 0.8, 0.9, 20, 8)
# Rice and lentils, in cloth bags.
for k in range(5):
    m.cushion(("canvas_sun", "canvas_coral", "canvas_mint", "canvas_sky", "linen")[k], (0.150, 0.190, 0.200), (-0.330 + 0.165 * k, -0.160, 1.895), 0.6, 0.45, 18, 8)
    m.cyl("ash_wood", 0.018, 0.016, (-0.330 + 0.165 * k, -0.160, 1.995), "z", 12)
    m.cushion(("canvas_sun", "canvas_coral", "canvas_mint", "canvas_sky", "linen")[k], (0.070, 0.070, 0.050), (-0.330 + 0.165 * k, -0.160, 2.020), 0.7, 0.8, 12, 6)

# Over it a board in the aisle's own colour, with a picture of what lies here instead of a word.
m.box("paint_sun", (W - 0.040, 0.030, 0.230), (0, -D / 2 + 0.030, 2.310), 0.010, 3)
S = -D / 2 + 0.012
# An ear of wheat.
m.box("oak", (0.008, 0.010, 0.170), (0, S, 2.300), 0.002)
for k in range(4):
    for x in (-1, 1):
        m.lean(m.cushion("bread_crust", (0.022, 0.012, 0.048), (x * 0.020, S, 2.310 + 0.024 * k), 0.9, 0.9, 12, 6), x * 28.0, "y")
m.cushion("bread_crust", (0.022, 0.012, 0.050), (0, S, 2.406), 0.9, 0.9, 12, 6)
for x in (-0.170, 0.170):
    m.cushion("canvas_white", (0.110, 0.012, 0.120), (x, S, 2.300), 0.6, 0.6, 20, 6)

m.done()

# A shop's rail of clothes, 1.50 x 1.64 x 0.56 m: the "clothes_rail" row of data/machines/catalog.ron. Fifteen garments on
# wooden hangers, two and three of a colour together as shops hang them, and four pairs of shoes on the board below.
# No maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from tailoring import hung, pair_of_shoes

m = Model("clothes_rail", size=(1.50, 1.64, 0.64))
TOP = 1.600

for s in (-1, 1):
    x = s * 0.715
    m.cyl("paint_graphite", 0.014, TOP - 0.080, (x, 0, 0.080 + (TOP - 0.080) / 2), "z", 20)
    m.box("paint_graphite", (0.032, 0.520, 0.024), (x, 0, 0.082), 0.006)
    m.dome("paint_graphite", 0.016, 0.014, (x, 0, TOP + 0.010), "z", 16, 6)
    for e in (-1, 1):
        m.cyl("rubber", 0.030, 0.022, (x, e * 0.215, 0.030), "x", 24, 0.004)
        m.box("steel", (0.030, 0.020, 0.040), (x, e * 0.215, 0.060), 0.003)
m.cyl("chrome", 0.012, 1.430, (0, 0, TOP), "x", 20)
m.box("ash_wood", (1.400, 0.330, 0.018), (0, 0, 0.103), 0.004)

ROW = [
    ("coat", "cloth_moss"), ("coat", "cloth_moss"), ("coat", "cloth_navy"),
    ("jumper", "cloth_wine"), ("jumper", "canvas_sun"), ("jumper", "canvas_sun"),
    ("shirt", "linen"), ("shirt", "canvas_sky"), ("shirt", "canvas_sky"), ("shirt", "canvas_white"),
    ("trousers", "cloth_denim"), ("trousers", "cloth_denim"),
    ("dress", "canvas_coral"), ("dress", "canvas_mint"), ("dress", "cloth_navy"),
]
for k, (kind, surface) in enumerate(ROW):
    hung(m, -0.620 + 0.0885 * k, TOP, kind, surface, (k * 29 % 5 - 2) / 2)

for x, upper in ((-0.500, "cloth_moss"), (-0.180, "canvas_white"), (0.160, "cloth_wine"), (0.490, "cloth_navy")):
    pair_of_shoes(m, x, -0.020, 0.112, upper)

m.done()

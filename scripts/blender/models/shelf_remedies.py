# A shelf of the apothecary: brown bottles, salves, herbs in stoneware, 0.92 x 2.44 x 0.62 m: the "shelf_remedies" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_remedies", size=SIZE)
rack(m, (0.120, 0.560, 0.980, 1.400, 1.800), "paint_sky")
for k in range(4):
    x = -0.315 + 0.210 * k
    jar(m, x, -0.110, 0.120, 0.092, 0.300, "ceramic", "ash_wood", ("leaf_green", "canvas_sun", "canvas_coral", "canvas_sky")[k])
for k in range(7):
    for y in (-0.200, -0.070):
        jar(m, -0.366 + 0.122 * k, y, 0.560, 0.050, 0.130 if y < -0.1 else 0.200, ("leaf_green", "bread_crust", "petal_white", "cloth_moss", "orange_peel", "seam", "canvas_mint")[(k + (y > -0.1) * 2) % 7], "ash_wood")
for k in range(10):
    for y in (-0.230, -0.145, -0.060):
        bottle(m, -0.378 + 0.084 * k, y, 0.980, 0.030, 0.140 + 0.030 * (y > -0.2), "amber_glass", "seam")
for k in range(8):
    for h in range(3):
        m.cyl("steel", 0.040, 0.030, (-0.364 + 0.104 * k, -0.205, 1.416 + 0.032 * h), "z", 18, 0.004)
        m.cyl(("canvas_mint", "canvas_sun", "canvas_coral", "canvas_sky")[k // 2], 0.033, 0.002, (-0.364 + 0.104 * k, -0.205, 1.4325 + 0.032 * h), "z", 18)
for k in range(7):
    bottle(m, -0.360 + 0.120 * k, -0.070, 1.400, 0.044, 0.240, ("leaf_green", "amber_glass")[k % 2], "ash_wood")
for k in range(6):
    for h in range(2):
        carton(m, -0.350 + 0.140 * k, -0.140, 1.800 + 0.092 * h, (0.124, 0.160, 0.088), "canvas_white", ("canvas_mint", "canvas_sky", "canvas_coral")[k // 2])
S = FRONT + 0.012
m.cyl("canvas_white", 0.046, 0.010, (0, S, 2.268), "y", 24)
m.box("canvas_white", (0.034, 0.008, 0.080), (0, S + 0.0005, 2.335), 0.002)
m.box("amber_glass", (0.044, 0.012, 0.022), (0, S, 2.384), 0.003)
m.done()

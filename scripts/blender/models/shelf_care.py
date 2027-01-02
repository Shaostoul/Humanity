# A shelf of the apothecary: towels, soap, bandages, first-aid bags, 0.92 x 2.44 x 0.62 m: the "shelf_care" row of data/machines/catalog.ron.
# No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from shelving import *

m = Model("shelf_care", size=SIZE)
rack(m, (0.120, 0.560, 0.980, 1.400, 1.800), "paint_sky")
# First-aid bags: a heart, never the emblem that international law keeps for medics in war.
for k, c in enumerate(("canvas_mint", "canvas_coral", "canvas_mint")):
    x = -0.290 + 0.290 * k
    m.cushion(c, (0.260, 0.240, 0.220), (x, -0.120, 0.232), 0.35, 0.25, 28, 10)
    m.pipe("seam", 0.007, [(x - 0.050, -0.120, 0.336), (x - 0.040, -0.120, 0.375), (x + 0.040, -0.120, 0.375), (x + 0.050, -0.120, 0.336)], 0.020, 4, 8)
    heart(m, "canvas_white", x, -0.241, 0.238, 0.078)
# Towels, rolled.
for k in range(7):
    for h in range(3 - k % 2):
        m.cyl(("linen", "canvas_mint", "canvas_sky", "petal_white")[(k + h) % 4], 0.056, 0.360, (-0.345 + 0.115 * k, -0.080, 0.617 + 0.104 * h), "y", 20, 0.012)
# Soap in bars, brushes.
for k in range(7):
    for h in range(3):
        m.box(("canvas_mint", "petal_white", "canvas_sun", "canvas_coral")[(k // 2 + h) % 4], (0.092, 0.060, 0.032), (-0.345 + 0.115 * k, -0.220, 0.998 + 0.034 * h), 0.010, 3)
for k in range(5):
    carton(m, -0.330 + 0.165 * k, -0.040, 0.980, (0.150, 0.180, 0.200), "canvas_white", ("canvas_sky", "canvas_mint")[k % 2])
# Bandages.
for k in range(9):
    for h in range(2):
        m.cyl("petal_white", 0.036, 0.062, (-0.352 + 0.088 * k, -0.215, 1.432 + 0.064 * h), "z", 18, 0.004)
        m.cyl("canvas_sky", 0.0365, 0.014, (-0.352 + 0.088 * k, -0.215, 1.432 + 0.064 * h), "z", 18)
for k in range(8):
    bottle(m, -0.350 + 0.100 * k, -0.080, 1.400, 0.038, 0.230, ("canvas_white", "canvas_mint", "canvas_coral")[k % 3], "canvas_white", "canvas_sky")
for k, c in enumerate(("quilt", "linen", "canvas_mint")):
    for h in range(3):
        m.cushion(c, (0.262, 0.340, 0.062), (-0.290 + 0.290 * k, -0.060, 1.832 + 0.056 * h), 0.30, 0.12, 24, 8)
S = FRONT + 0.012
heart(m, "canvas_white", 0, S, 2.312, 0.150)
m.done()

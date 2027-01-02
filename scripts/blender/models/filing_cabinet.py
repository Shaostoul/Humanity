# Four drawers for papers, 0.46 x 1.37 x 0.67 m: painted steel, a card on every drawer, the third a hand open with its folders
# showing, a plant pot's tray of post on top. No maker's design, name or mark. docs/design/blender-models.md
import os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import office
from hos_model import Model

m = Model("filing_cabinet", size=(0.46, 1.37, 0.67))
m.max_triangles = 8000
F, B = -0.220, 0.300
dice = random.Random(3)
m.box("seam", (0.440, B - F - 0.010, 0.040), (0, (F + B) / 2, 0.020))
for s in (-1, 1):
    m.box("paint_sky", (0.016, B - F, 1.240), (s * 0.222, (F + B) / 2, 0.660), 0.003)
m.box("paint_sky", (0.460, B - F, 0.016), (0, (F + B) / 2, 1.272), 0.004)
m.box("paint_sky", (0.440, 0.012, 1.240), (0, B - 0.006, 0.660), 0.002)
m.box("seam", (0.428, 0.010, 1.220), (0, F + 0.030, 0.655))
for k in range(4):
    z, out = 0.196 + 0.306 * k, 0.110 if k == 2 else 0.0
    y = F - out
    m.box("paint_sky", (0.424, 0.022, 0.294), (0, y, z), 0.005)
    m.box("chrome", (0.120, 0.006, 0.050), (0, y - 0.012, z + 0.070), 0.002)
    m.box("canvas_white", (0.108, 0.003, 0.038), (0, y - 0.0155, z + 0.070))
    for j, w in enumerate((0.080, 0.056)):
        m.box("paint_graphite", (w, 0.001, 0.004), (-0.046 + w / 2, y - 0.0175, z + 0.077 - 0.013 * j))
    m.pipe("chrome", 0.006, [(-0.062, y - 0.008, z), (-0.062, y - 0.034, z), (0.062, y - 0.034, z), (0.062, y - 0.008, z)], 0.012, 4, 10)
    if out:
        for s in (-1, 1):
            m.box("brushed_steel", (0.004, 0.300, 0.180), (s * 0.196, y + 0.150, z - 0.030))
        for j in range(8):
            yy = y + 0.026 + 0.0125 * j
            m.box(("cardboard", "canvas_sun", "canvas_mint", "cardboard")[j % 4], (0.370, 0.0035, 0.232), (0, yy, z - 0.006), 0.001)
            m.box("canvas_white", (0.066, 0.0045, 0.018), (-0.130 + 0.085 * (j % 4), yy, z + 0.118), 0.001)
office.sheets(m, (-0.070, 0.050, 1.280), 9, 8.0, dice)
m.box("cardboard", (0.150, 0.220, 0.090), (0.130, 0.060, 1.325), 0.004)
m.box("canvas_white", (0.090, 0.060, 0.002), (0.130, 0.040, 1.371))
m.done()

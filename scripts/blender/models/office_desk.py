# A desk somebody works at, 1.40 x 1.18 x 0.70 m: the desk of desk.py with a screen and its keys, a lamp, letter trays, a pile of
# papers and a mug of tea (office.py). No maker's design, name or mark. docs/design/blender-models.md
import os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
import office
from hos_model import Model

m = Model("office_desk", size=(1.40, 1.18, 0.70))
m.max_triangles = 14000
TOP = 0.750
dice = random.Random(5)
office.table(m)
office.screen(m, (-0.060, 0.165, TOP), -4.0)
office.keys(m, (-0.070, -0.150, TOP), -3.0)
office.trays(m, (0.535, 0.160, TOP), 3, dice)
office.sheets(m, (-0.480, -0.120, TOP), 6, 11.0, dice)
office.lamp(m, "moulded_green", (-0.560, 0.240, TOP), 28.0)
office.cup(m, "canvas_coral", (0.390, -0.110, TOP))
office.cup(m, "abs_grey", (0.330, 0.230, TOP), True)
m.done()

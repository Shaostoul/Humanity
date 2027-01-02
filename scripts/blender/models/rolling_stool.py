# A stool on wheels, 0.521 x 0.560 x 0.542 m: the "rolling_stool" row of data/machines/catalog.ron, for who has not
# downloaded the finer one (data/models/packs.ron). A padded round seat on a gas spring, five arms with a wheel
# each. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("rolling_stool", size=(0.521, 0.560, 0.542))

m.turned("paint_graphite", [(0.0, 0.482), (0.170, 0.482), (0.176, 0.500), (0.182, 0.522), (0.176, 0.546), (0.150, 0.558), (0.0, 0.560)], (0, 0, 0), "z", 56)
m.ring("chrome", 0.172, 0.007, (0, 0, 0.486), "z", 56, 10)
m.cyl("paint_graphite", 0.060, 0.030, (0, 0, 0.466), "z", 32, 0.004)
m.cyl("chrome", 0.014, 0.170, (0, 0, 0.370), "z", 24)
m.cyl("paint_graphite", 0.025, 0.210, (0, 0, 0.210), "z", 28, 0.003)
m.cyl("chrome", 0.005, 0.120, (0.090, 0, 0.452), "x", 12)
m.turned("chrome", [(0.0, 0.070), (0.046, 0.070), (0.050, 0.086), (0.040, 0.112), (0.027, 0.122), (0.0, 0.122)], (0, 0, 0), "z", 40)
for k in range(5):
    a = math.radians(90 + 72 * k)
    x, y = math.cos(a), math.sin(a)
    m.lean(m.box("chrome", (0.240, 0.030, 0.022), (x * 0.143, y * 0.143, 0.083), 0.006, 3), 90 + 72 * k, "z")
    m.cyl("rubber", 0.027, 0.018, (x * 0.262 + y * 0.012, y * 0.262 - x * 0.012, 0.027), "y", 24, 0.004)
    m.cyl("rubber", 0.027, 0.018, (x * 0.262 - y * 0.012, y * 0.262 + x * 0.012, 0.027), "y", 24, 0.004)
    m.cyl("paint_graphite", 0.010, 0.030, (x * 0.252, y * 0.252, 0.062), "z", 14)

m.done()

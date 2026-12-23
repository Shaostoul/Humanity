# An oven under its own worktop, 0.80 x 0.90 x 0.75 m: the "oven" row of data/machines/*.ron. A glass
# door you see the racks through, a long handle, two knobs and a clock, a warming drawer below. No
# maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("oven", size=(0.80, 0.90, 0.75))
F = -0.340

m.box("seam", (0.76, 0.62, 0.080), (0, 0.035, 0.040))
body = m.box("brushed_steel", (0.80, 0.690, 0.790), (0, 0.025, 0.470), 0.006)
m.cut(body, (0.560, 0.500, 0.340), (0, F + 0.180, 0.505))
m.box("worktop", (0.80, 0.740, 0.035), (0, 0.005, 0.8825), 0.005)

# Inside: a dark enamel box, two racks on their rails, a fan's grille at the back.
for x in (-1, 1):
    m.box("cast_iron", (0.006, 0.420, 0.338), (x * 0.277, F + 0.215, 0.505))
    for z in (0.430, 0.545):
        m.box("steel", (0.008, 0.400, 0.006), (x * 0.270, F + 0.215, z - 0.006))
for z in (-1, 1):
    m.box("cast_iron", (0.560, 0.420, 0.006), (0, F + 0.215, 0.505 + z * 0.167))
m.box("cast_iron", (0.560, 0.006, 0.340), (0, F + 0.424, 0.505))
m.ring("steel", 0.080, 0.004, (0, F + 0.418, 0.505), "y", 40, 8)
m.cyl("seam", 0.076, 0.004, (0, F + 0.419, 0.505), "y", 36)
for z in (0.430, 0.545):
    for y in (F + 0.045, F + 0.385):
        m.cyl("chrome", 0.004, 0.532, (0, y, z), "x", 10)
    for k in range(13):
        m.cyl("chrome", 0.002, 0.340, (-0.240 + 0.040 * k, F + 0.215, z + 0.003), "y", 6)
m.box("white_lit", (0.050, 0.004, 0.030), (0.200, F + 0.419, 0.620), 0.004)

# The door: a frame round clear glass, the handle; the drawer below; the band above.
door = m.box("paint_graphite", (0.740, 0.030, 0.480), (0, F - 0.004, 0.505), 0.008)
m.cut(door, (0.520, 0.100, 0.300), (0, F - 0.004, 0.500))
m.box("clear_glass", (0.530, 0.006, 0.310), (0, F - 0.004, 0.500))
m.pipe("brushed_steel", 0.010, [(-0.310, F - 0.010, 0.705), (-0.310, F - 0.030, 0.705), (0.310, F - 0.030, 0.705), (0.310, F - 0.010, 0.705)], 0.012, 6, 16)
m.box("paint_graphite", (0.740, 0.022, 0.140), (0, F - 0.002, 0.178), 0.006)
m.box("brushed_steel", (0.300, 0.014, 0.012), (0, F - 0.016, 0.226), 0.004)
for x in (-0.280, 0.280):
    m.cyl("abs_grey", 0.032, 0.004, (x, F + 0.0, 0.808), "y", 40, 0.001)
    m.cyl("paint_graphite", 0.023, 0.028, (x, F - 0.012, 0.808), "y", 40, 0.004)
    m.box("abs_white", (0.003, 0.002, 0.016), (x, F - 0.0265, 0.819))
m.box("screen_glass", (0.170, 0.008, 0.050), (0, F + 0.002, 0.808), 0.004)
for k, x in enumerate((-0.045, -0.020, 0.020, 0.045)):  # the clock's four figures, too small to read
    m.box("amber_lit", (0.012, 0.002, 0.020), (x, F - 0.0025, 0.808), 0.002)

m.done()

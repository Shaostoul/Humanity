# The home's server, 0.40 x 0.60 x 0.50 m: the "home_server" row of data/machines/*.ron. A small rack
# with a clear door: the switch with its lamps and cables, two computers, a shelf of four drives, a
# battery that carries it through a cut. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("home_server", size=(0.40, 0.60, 0.50))
F = -0.236

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.018, 0.024, (x * 0.160, y * 0.200, 0.012), "z", 18, 0.003)
case = m.box("paint_graphite", (0.400, 0.480, 0.576), (0, 0.004, 0.312), 0.010, 4)
m.cut(case, (0.340, 0.200, 0.516), (0, F + 0.060, 0.312))
for s in (-1, 1):
    for k in range(8):
        m.box("seam", (0.003, 0.200, 0.008), (s * 0.2005, 0.060, 0.400 + 0.018 * k))
for x in (-1, 1):
    m.box("steel", (0.014, 0.004, 0.510), (x * 0.158, F + 0.040, 0.312))

def unit(z, high, surface="brushed_steel"):
    m.box(surface, (0.330, 0.100, high - 0.004), (0, F + 0.090, z), 0.002)
    return F + 0.040

# The switch: eight sockets, a lamp over each, cables looping down.
y = unit(0.540, 0.044)
for k in range(8):
    x = -0.120 + 0.027 * k
    m.box("seam", (0.015, 0.002, 0.012), (x, y - 0.001, 0.535))
    m.box("green_lit" if k % 3 else "amber_lit", (0.006, 0.002, 0.003), (x, y - 0.001, 0.550))
for k, colour in ((0, "tank_blue"), (2, "hazard"), (3, "pipe_red")):
    x = -0.120 + 0.027 * k
    m.box("abs_white", (0.012, 0.014, 0.010), (x, y - 0.006, 0.535), 0.001)
    m.pipe(colour, 0.0028, [(x, y - 0.012, 0.535), (x, y - 0.026, 0.525), (x + 0.012 * (k - 1), y - 0.022, 0.440 - 0.062 * (k % 2)), (x + 0.012 * (k - 1), y, 0.440 - 0.062 * (k % 2))], 0.012, 4, 8)

# Two computers.
for z in (0.470, 0.408):
    y = unit(z, 0.056)
    for k in range(18):
        m.box("seam", (0.004, 0.002, 0.030), (-0.040 + 0.009 * k, y - 0.0005, z))
    m.cyl("blue_lit", 0.004, 0.003, (0.142, y - 0.001, z + 0.010), "y", 14)
    m.cyl("chrome", 0.007, 0.004, (0.142, y - 0.001, z - 0.008), "y", 20, 0.001)

# The drives, four trays side by side.
y = unit(0.310, 0.130, "paint_graphite")
for k in range(4):
    x = -0.120 + 0.080 * k
    m.box("abs_grey", (0.074, 0.012, 0.112), (x, y - 0.004, 0.310), 0.003)
    m.box("brushed_steel", (0.050, 0.008, 0.010), (x, y - 0.013, 0.345), 0.003)
    for i in range(5):
        m.box("seam", (0.050, 0.002, 0.004), (x, y - 0.0105, 0.322 - 0.012 * i))
    m.box("green_lit", (0.006, 0.002, 0.006), (x + 0.025, y - 0.0105, 0.264))

# The battery at the bottom, its screen.
y = unit(0.146, 0.170, "abs_grey")
m.box("screen_glass", (0.100, 0.004, 0.044), (-0.080, y - 0.002, 0.180), 0.003)
for k in range(4):
    m.box("green_lit", (0.014, 0.002, 0.020), (-0.112 + 0.020 * k, y - 0.0045, 0.180))
for k in range(6):
    m.box("seam", (0.120, 0.002, 0.005), (0.080, y - 0.0005, 0.110 + 0.016 * k))

# The door: a frame round clear glass, a lock.
door = m.box("paint_graphite", (0.396, 0.012, 0.560), (0, F - 0.006, 0.312), 0.006)
m.cut(door, (0.336, 0.050, 0.500), (0, F - 0.006, 0.312))
m.box("clear_glass", (0.340, 0.004, 0.504), (0, F - 0.006, 0.312))
m.cyl("chrome", 0.009, 0.006, (0.184, F - 0.0135, 0.312), "y", 24, 0.002)

m.done()

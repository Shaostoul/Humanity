# A tall, narrow electric water heater of about 150 litres, 0.46 m across and 1.56 m to the top of its
# pipes: the "water_heater" row of data/machines/*.ron. The common parts of the real thing: a painted
# steel jacket on three feet, cold in (blue) and hot out (red) on top, a relief valve that lets go if it
# overheats, with its pipe down the side, two covers over the heating elements, a thermostat dial, a
# drain tap at the foot. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("water_heater", size=(0.46, 1.56, 0.46))
R = 0.218    # the jacket; the covers and pipes reach out to the row's 0.23
TOP = 1.455  # where the jacket ends and the pipes begin

for k in range(3):
    a = math.radians(90 + 120 * k)
    m.cyl("rubber", 0.022, 0.05, (0.15 * math.cos(a), 0.15 * math.sin(a), 0.025), "z", 20, 0.004)
m.cyl("abs_grey", R - 0.004, 0.05, (0, 0, 0.070), "z", 72, 0.006)
m.cyl("enamel", R, TOP - 0.145, (0, 0, 0.095 + (TOP - 0.145) / 2), "z", 72, 0.004)
m.cyl("abs_grey", R - 0.002, 0.045, (0, 0, TOP - 0.025), "z", 72, 0.014)
for z in (0.095, 1.405):  # the bands that hold the jacket
    m.ring("brushed_steel", R + 0.001, 0.005, (0, 0, z), "z", 72, 8)

# Cold in and hot out: a union nut, a coloured ring, the copper stub.
for x, colour in ((-0.10, "pipe_blue"), (0.10, "pipe_red")):
    m.cyl("brass", 0.021, 0.030, (x, 0, TOP + 0.010), "z", 6, 0.002)
    m.cyl(colour, 0.0165, 0.018, (x, 0, TOP + 0.033), "z", 24, 0.002)
    m.cyl("copper", 0.011, 0.070, (x, 0, 1.56 - 0.035), "z", 20)

# The relief valve and its pipe to the floor, on the right.
m.cyl("brass", 0.014, 0.040, (R + 0.002, 0.03, 1.300), "x", 20, 0.002)
m.box("brass", (0.012, 0.008, 0.034), (R + 0.012, 0.03, 1.328), 0.002)
m.pipe("copper", 0.0075, [(R + 0.010, 0.03, 1.296), (R + 0.010, 0.03, 0.120)], sides=12)
m.cyl("brass", 0.012, 0.022, (R + 0.010, 0.03, 1.285), "z", 6, 0.002)

# The two element covers, the upper one with the thermostat and its lamp.
def cover(z, high):
    m.box("abs_grey", (0.150, 0.050, high), (0, -R + 0.013, z), 0.010, 4)
    for s in (-1, 1):
        m.cyl("brushed_steel", 0.005, 0.004, (0, -R - 0.0125, z + s * (high / 2 - 0.018)), "y", 16, 0.001)

cover(1.060, 0.230)
cover(0.420, 0.150)
m.cyl("abs_white", 0.030, 0.012, (0, -R - 0.017, 1.050), "y", 40, 0.003)
m.box("pipe_red", (0.004, 0.002, 0.018), (0, -R - 0.0235, 1.066), 0.0005)
for k in range(9):
    a = math.radians(-120 + 30 * k)
    m.box("seam", (0.003, 0.0015, 0.003), (0.039 * math.sin(a), -R - 0.0122, 1.050 + 0.039 * math.cos(a)))
m.cyl("amber_lit", 0.005, 0.005, (0, -R - 0.013, 1.115), "y", 20, 0.001)

# The plate with its figures (no words: what it says is on the machine's card in the game).
m.box("abs_white", (0.110, 0.006, 0.070), (0, -R + 0.003, 0.780), 0.002)
for k in range(4):
    m.box("seam", (0.080 - 0.014 * (k % 2), 0.002, 0.003), (-0.006, -R - 0.0005, 0.803 - 0.014 * k))

# The drain tap.
m.cyl("brass", 0.014, 0.030, (0, -R + 0.004, 0.170), "y", 20, 0.002)
m.cyl("brass", 0.010, 0.030, (0, -R - 0.004, 0.158), "z", 16, 0.002)
m.box("pipe_blue", (0.034, 0.006, 0.010), (0, -R - 0.006, 0.182), 0.002)

m.done()

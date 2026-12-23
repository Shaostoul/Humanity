# A wood stove, 0.664 x 0.765 x 0.657 m: the "wood_stove" row of data/machines/*.ron. Thick black steel
# plate on a pedestal with an ash drawer, a cast door with a big window onto the logs and the firebrick
# behind them, the air lever, a coil handle that stays cool, the collar the flue goes on. No maker's
# design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("wood_stove", size=(0.664, 0.765, 0.657))
m.seen_from = "front"
F = -0.255  # the body's front plate

# The pedestal, the ash drawer in it, the hearth lip.
m.box("cast_iron", (0.440, 0.420, 0.170), (0, 0.040, 0.085), 0.006)
m.box("cast_iron", (0.560, 0.520, 0.020), (0, 0.010, 0.010), 0.004)
m.box("cast_iron", (0.300, 0.012, 0.100), (0, -0.174, 0.095), 0.005)
m.cyl("brushed_steel", 0.012, 0.030, (0, -0.192, 0.095), "y", 24, 0.004)

# The firebox: a shell with its mouth cut open, lined with brick, two logs on the grate.
body = m.box("cast_iron", (0.600, 0.540, 0.490), (0, 0.015, 0.415), 0.010)
m.cut(body, (0.420, 0.440, 0.300), (0, F + 0.190, 0.430))
m.box("firebrick", (0.420, 0.020, 0.300), (0, F + 0.395, 0.430))
for x in (-1, 1):
    m.box("firebrick", (0.020, 0.370, 0.300), (x * 0.200, F + 0.200, 0.430))
    for z in (0.355, 0.430, 0.505):
        m.box("seam", (0.002, 0.360, 0.003), (x * 0.1895, F + 0.200, z))
for z in (0.355, 0.430, 0.505):
    m.box("seam", (0.380, 0.002, 0.003), (0, F + 0.3845, z))
m.box("cast_iron", (0.400, 0.360, 0.012), (0, F + 0.200, 0.288))
for x, y, z, r, tilt in ((0, F + 0.170, 0.330, 0.036, 0.03), (0.01, F + 0.262, 0.332, 0.038, -0.02), (0.0, F + 0.215, 0.396, 0.033, 0.05)):
    m.pipe("ash_wood", r, [(x - 0.150, y - tilt, z), (x + 0.150, y + tilt, z + 0.012)], sides=16)

# The top: a wide plate to warm a pan on, the collar for the flue.
m.box("cast_iron", (0.664, 0.600, 0.022), (0, 0.010, 0.671), 0.006)
m.cyl("cast_iron", 0.090, 0.010, (0, 0.130, 0.686), "z", 48, 0.003)
m.turned("cast_iron", [(0.066, 0.690), (0.076, 0.690), (0.076, 0.765), (0.068, 0.765), (0.066, 0.700)], (0, 0.130, 0), seg=48)
m.cyl("seam", 0.067, 0.004, (0, 0.130, 0.700), "z", 40)

# The door: a cast frame on two hinges, the window on its rope seal, the coil handle.
door = m.box("cast_iron", (0.520, 0.034, 0.400), (0, F - 0.017, 0.430), 0.010, 3)
m.cut(door, (0.385, 0.100, 0.260), (0, F - 0.017, 0.435))
m.box("clear_glass", (0.390, 0.006, 0.265), (0, F - 0.012, 0.435))
for z in (0.290, 0.560):
    m.cyl("cast_iron", 0.013, 0.050, (-0.270, F - 0.020, z), "z", 20, 0.002)
m.cyl("cast_iron", 0.012, 0.030, (0.228, F - 0.045, 0.430), "y", 20, 0.002)
m.pipe("cast_iron", 0.006, [(0.228, F - 0.056, 0.430), (0.228, F - 0.062, 0.360)], sides=12)
for k in range(9):
    m.ring("brushed_steel", 0.013, 0.0035, (0.228, F - 0.062, 0.360 - 0.010 * k), "z", 20, 8)

# The air lever under the door.
m.box("seam", (0.200, 0.004, 0.012), (0, F - 0.001, 0.200))
m.cyl("brushed_steel", 0.005, 0.040, (0.050, F - 0.016, 0.200), "y", 12)
m.turned("brushed_steel", [(0.0, 0.0), (0.011, 0.003), (0.012, 0.010), (0.0, 0.016)], (0.050, F - 0.034, 0.200), "y", 24)

m.done()

# A workbench, 1.20 x 0.90 x 0.60 m: the "workbench" row of data/machines/*.ron. A thick oak top on four
# square legs, a wood vise at the left end of its front, a bank of drawers at the right, a shelf below
# with a toolbox on it. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("workbench", size=(1.20, 0.90, 0.60))
F = -0.200  # the top's front edge; the vise stands out 10 cm before it

# The top: five boards side by side, and the frame it stands on.
for k in range(5):
    m.box("oak", (1.200, 0.0985, 0.050), (0, -0.150 + 0.100 * k, 0.875), 0.003)
for x in (-1, 1):
    for y in (-1, 1):
        m.box("oak", (0.080, 0.080, 0.850), (x * 0.530, 0.050 + y * 0.190, 0.425), 0.006)
    m.box("oak", (0.050, 0.320, 0.090), (x * 0.530, 0.050, 0.200), 0.004)
m.box("oak", (1.000, 0.040, 0.110), (0, 0.245, 0.790), 0.004)
m.box("oak", (1.000, 0.040, 0.110), (0, -0.145, 0.790), 0.004)
for k in range(4):
    m.box("oak", (1.060, 0.075, 0.022), (0, -0.070 + 0.080 * k, 0.256), 0.003)

# The vise: two jaws, the screw between them and its bar.
m.box("oak", (0.260, 0.030, 0.130), (-0.330, F + 0.002, 0.815), 0.006)
m.box("oak", (0.260, 0.040, 0.150), (-0.330, F - 0.045, 0.815), 0.010, 3)
for x in (-0.085, 0.085):
    m.cyl("steel", 0.009, 0.140, (-0.330 + x, F + 0.020, 0.790), "y", 16)
m.cyl("steel", 0.013, 0.140, (-0.330, F - 0.005, 0.790), "y", 20)
m.cyl("cast_iron", 0.026, 0.034, (-0.330, F - 0.080, 0.790), "y", 32, 0.005)
m.cyl("brushed_steel", 0.007, 0.230, (-0.330, F - 0.086, 0.790), "x", 16)
for x in (-1, 1):
    m.cyl("cast_iron", 0.011, 0.014, (-0.330 + x * 0.115, F - 0.086, 0.790), "x", 20, 0.004)

# The drawers.
m.box("oak", (0.380, 0.360, 0.420), (0.285, 0.050, 0.540), 0.004)
for z, high in ((0.685, 0.105), (0.565, 0.115), (0.415, 0.165)):
    m.box("oak", (0.356, 0.016, high), (0.285, -0.135, z), 0.004)
    m.cyl("brass", 0.006, 0.014, (0.285, -0.147, z), "y", 16)
    m.turned("brass", [(0.0, 0.0), (0.013, 0.002), (0.016, 0.008), (0.012, 0.014), (0.0, 0.016)], (0.285, -0.151, z), "y", 28)

# On the shelf: a steel toolbox with its handle and two catches.
m.box("pipe_red", (0.420, 0.200, 0.160), (-0.260, 0.050, 0.347), 0.010, 3)
m.box("pipe_red", (0.424, 0.204, 0.050), (-0.260, 0.050, 0.450), 0.014, 3)
m.box("seam", (0.426, 0.206, 0.004), (-0.260, 0.050, 0.4265))
m.pipe("chrome", 0.006, [(-0.340, 0.050, 0.472), (-0.340, 0.050, 0.505), (-0.180, 0.050, 0.505), (-0.180, 0.050, 0.472)], 0.012, 5, 12)
for x in (-0.390, -0.130):
    m.box("chrome", (0.024, 0.008, 0.044), (x, -0.055, 0.426), 0.002)

m.done()

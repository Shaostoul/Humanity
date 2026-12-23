# A battery bank, 0.60 x 0.90 x 0.50 m: the "battery_bank" row of data/machines/*.ron. A steel cabinet
# with four battery drawers, each with two handles, a row of charge lamps and its plugs; over them the
# main switch, a small screen and the lamp that says all is well. No maker's design, name or mark.
# docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("battery_bank", size=(0.60, 0.90, 0.50))
F = -0.235  # the cabinet's front edge

for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.022, 0.030, (x * 0.250, y * 0.195, 0.015), "z", 16, 0.003)
m.box("paint_graphite", (0.60, 0.46, 0.040), (0, 0, 0.048), 0.004)
m.box("paint_graphite", (0.60, 0.46, 0.030), (0, 0, 0.885), 0.006)
m.box("paint_graphite", (0.56, 0.010, 0.810), (0, 0.220, 0.470))
for x in (-1, 1):
    m.box("paint_graphite", (0.020, 0.46, 0.810), (x * 0.290, 0, 0.470), 0.002)
    for k in range(9):  # the louvres that let its warmth out
        m.box("seam", (0.002, 0.260, 0.006), (x * 0.3003, 0, 0.560 + k * 0.022))

# Four drawers, 0.155 m apart.
for i in range(4):
    z = 0.150 + i * 0.158
    m.box("paint_light", (0.548, 0.420, 0.148), (0, -0.012, z), 0.004)
    m.box("paint_graphite", (0.548, 0.004, 0.036), (0, F + 0.012, z - 0.050))
    for x in (-1, 1):
        m.pipe("brushed_steel", 0.006, [(x * 0.235, F + 0.014, z - 0.045), (x * 0.235, F - 0.013, z - 0.045), (x * 0.235, F - 0.013, z + 0.045), (x * 0.235, F + 0.014, z + 0.045)], 0.012, 2, 8)
        m.cyl("brushed_steel", 0.005, 0.004, (x * 0.262, F + 0.012, z + 0.058), "y", 12, 0.001)
    # How full it is, in five lamps, and its two plugs (red and black) with the cable down the side.
    m.box("screen_glass", (0.100, 0.003, 0.020), (-0.110, F + 0.012, z + 0.028), 0.002)
    for k in range(5):
        m.box("green_lit" if k < 4 else "seam", (0.013, 0.002, 0.008), (-0.146 + k * 0.018, F + 0.010, z + 0.028), 0.001)
    for x, colour in ((0.085, "pipe_red"), (0.130, "rubber")):
        m.cyl(colour, 0.014, 0.022, (x, F + 0.004, z + 0.026), "y", 16, 0.003)
        m.pipe("pipe_red" if colour == "pipe_red" else "rubber", 0.0055, [(x, F - 0.004, z + 0.026), (x, F - 0.012, z - 0.010), (x + 0.050, F - 0.006, z - 0.060)], 0.02, 3, 8)

# The head: the main switch, the screen, one lamp.
m.box("paint_light", (0.548, 0.030, 0.118), (0, F + 0.026, 0.808), 0.004)
m.box("abs_grey", (0.080, 0.012, 0.086), (-0.200, F + 0.008, 0.808), 0.004)
m.box("pipe_red", (0.022, 0.026, 0.044), (-0.200, F - 0.002, 0.816), 0.004)
m.box("screen_glass", (0.180, 0.006, 0.070), (0.020, F + 0.009, 0.808), 0.004)
for k in range(5):
    m.box("blue_lit", (0.016, 0.002, 0.008 + 0.008 * [2, 3, 4, 3, 5][k]), (-0.030 + k * 0.024, F + 0.0055, 0.786 + 0.004 * [2, 3, 4, 3, 5][k]))
m.cyl("green_lit", 0.009, 0.008, (0.200, F + 0.008, 0.808), "y", 24, 0.002)
m.ring("chrome", 0.012, 0.0025, (0.200, F + 0.010, 0.808), "y", 28, 8)

m.done()

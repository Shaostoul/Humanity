# A sewing machine on its own table, 0.90 x 0.80 x 0.50 m to the top of the machine: the
# "sewing_machine" row of data/machines/*.ron. The parts of any household machine: a flat bed, a
# pillar, an arm with the needle and its foot at the end, the hand wheel, two spools of thread, a dial
# for the stitch; under the table a pedal on its lead. No maker's design, name or mark.
# docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("sewing_machine", size=(0.90, 0.80, 0.50))
T = 0.480  # the table's top

# The table: a board on four splayed legs, a shallow drawer.
m.box("oak", (0.900, 0.500, 0.024), (0, 0, T - 0.012), 0.006)
m.box("oak", (0.760, 0.380, 0.060), (0, 0.010, T - 0.054), 0.004)
m.box("oak", (0.260, 0.010, 0.048), (-0.180, -0.184, T - 0.054), 0.003)
m.cyl("brass", 0.010, 0.016, (-0.180, -0.196, T - 0.054), "y", 20, 0.003)
for x in (-1, 1):
    for y in (-1, 1):
        m.pipe("oak", 0.017, [(x * 0.350, y * 0.160 + 0.010, T - 0.030), (x * 0.410, y * 0.215, 0.0)], sides=16)

# The machine: bed, pillar, arm, head.
m.box("enamel", (0.420, 0.180, 0.060), (0.080, 0.040, T + 0.032), 0.012, 4)
m.box("brushed_steel", (0.075, 0.100, 0.003), (-0.085, 0.030, T + 0.0625), 0.001)
m.box("seam", (0.006, 0.030, 0.002), (-0.085, 0.030, T + 0.0640))
m.box("enamel", (0.110, 0.140, 0.200), (0.225, 0.050, T + 0.150), 0.024, 5)
m.box("enamel", (0.400, 0.120, 0.090), (0.080, 0.050, T + 0.243), 0.028, 5)
m.box("enamel", (0.090, 0.115, 0.120), (-0.080, 0.050, T + 0.215), 0.022, 5)

# The needle bar, the foot, the needle, the lever that lifts the thread.
m.cyl("chrome", 0.0055, 0.070, (-0.085, 0.030, T + 0.130), "z", 16)
m.cyl("chrome", 0.0045, 0.075, (-0.085, 0.052, T + 0.120), "z", 16)
m.cyl("chrome", 0.009, 0.016, (-0.085, 0.030, T + 0.098), "z", 20, 0.002)
m.cyl("steel", 0.0010, 0.034, (-0.085, 0.030, T + 0.078), "z", 8)
m.box("chrome", (0.024, 0.040, 0.003), (-0.085, 0.034, T + 0.068), 0.001)
m.box("chrome", (0.006, 0.006, 0.030), (-0.085, 0.050, T + 0.082), 0.001)
m.box("chrome", (0.004, 0.020, 0.030), (-0.098, -0.014, T + 0.240), 0.0015)

# The hand wheel, the stitch dial, a row of stitches drawn beside it, the lamp.
m.cyl("chrome", 0.012, 0.030, (0.288, 0.050, T + 0.225), "x", 20)
m.turned("abs_grey", [(0.0, 0.0), (0.040, 0.0), (0.046, 0.004), (0.046, 0.018), (0.040, 0.022), (0.0, 0.022)], (0.290, 0.050, T + 0.225), "x", 48)
m.cyl("abs_grey", 0.026, 0.012, (0.225, -0.024, T + 0.170), "y", 40, 0.003)
m.box("pipe_red", (0.003, 0.002, 0.014), (0.225, -0.031, T + 0.182))
for k in range(5):
    m.box("seam", (0.010, 0.002, 0.002), (0.030 + 0.022 * k, -0.0105, T + 0.238 + 0.004 * (k % 2)))
m.box("white_lit", (0.030, 0.020, 0.003), (-0.060, 0.050, T + 0.1545), 0.001)

# Two spools on their pins, one thread running to the needle.
for x, colour in ((0.080, "pipe_red"), (0.150, "pipe_blue")):
    m.cyl("steel", 0.002, 0.032, (x, 0.050, T + 0.302), "z", 8)
    m.cyl("oak", 0.012, 0.0025, (x, 0.050, T + 0.2895), "z", 24)
    m.cyl(colour, 0.0105, 0.020, (x, 0.050, T + 0.3005), "z", 24)
    m.cyl("oak", 0.012, 0.0025, (x, 0.050, T + 0.312), "z", 24)
m.pipe("pipe_red", 0.0008, [(0.070, 0.045, T + 0.302), (-0.050, 0.010, T + 0.2915), (-0.098, -0.022, T + 0.254), (-0.085, 0.022, T + 0.100), (-0.085, 0.029, T + 0.066)], 0.004, 2, 4)

# The pedal and its lead.
m.box("paint_graphite", (0.110, 0.150, 0.030), (0.060, -0.080, 0.018), 0.008)
m.box("rubber", (0.090, 0.110, 0.006), (0.060, -0.085, 0.035), 0.002)
m.pipe("rubber", 0.003, [(0.060, -0.010, 0.018), (0.060, 0.120, 0.010), (0.300, 0.200, 0.010), (0.300, 0.200, T - 0.030)], 0.06, 6, 6)

m.done()

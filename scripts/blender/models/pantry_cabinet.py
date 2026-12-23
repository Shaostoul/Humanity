# A pantry cupboard, 0.86 x 0.90 x 0.90 m: the "pantry_cabinet" row of data/machines/catalog.ron. The
# kitchen sink's cupboard once more, deeper: the same painted doors, bar handles, plinth and worktop, with a
# drawer over each door. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("pantry_cabinet", size=(0.86, 0.90, 0.90))
F, TOP, T = -0.450, 0.900, 0.036

m.box("seam", (0.820, 0.780, 0.100), (0, 0.055, 0.050))
m.box("paint_cream", (0.856, 0.856, 0.764), (0, 0.020, 0.482), 0.002)
m.box("seam", (0.832, 0.004, 0.756), (0, F + 0.0415, 0.482))
m.box("worktop", (0.860, 0.900, T), (0, 0, TOP - T / 2), 0.004)
for x in (-1, 1):
    m.box("paint_cream", (0.418, 0.020, 0.560), (x * 0.2115, F + 0.030, 0.384), 0.004)
    m.box("paint_cream", (0.326, 0.006, 0.460), (x * 0.2115, F + 0.019, 0.384), 0.0025)
    m.box("paint_cream", (0.418, 0.020, 0.180), (x * 0.2115, F + 0.030, 0.762), 0.004)
    m.pipe("brushed_steel", 0.005, [(x * 0.036, F + 0.022, 0.440), (x * 0.036, F + 0.005, 0.440), (x * 0.036, F + 0.005, 0.600), (x * 0.036, F + 0.022, 0.600)], 0.010)
    m.pipe("brushed_steel", 0.005, [(x * 0.2115 - 0.080, F + 0.022, 0.770), (x * 0.2115 - 0.080, F + 0.005, 0.770), (x * 0.2115 + 0.080, F + 0.005, 0.770), (x * 0.2115 + 0.080, F + 0.022, 0.770)], 0.010)

m.done()

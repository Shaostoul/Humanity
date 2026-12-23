# A bench long enough to sleep on, all steel, 1.90 x 0.45 x 0.60 m: the "steel_bench" row of
# data/machines/*.ron, for a refuge, where nothing may burn. Folded steel slats with rolled edges on a
# welded frame, raised a little at one end for a head, its feet bolted down. No maker's design, name or
# mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("steel_bench", size=(1.90, 0.45, 0.60))

# The frame: two long rails, three legs' frames across, and the feet with their bolts.
for y in (-0.262, 0.262):
    m.box("paint_graphite", (1.880, 0.040, 0.050), (0, y, 0.385), 0.005)
    m.box("paint_graphite", (1.700, 0.030, 0.030), (0, y * 0.94, 0.110), 0.004)
for x in (-0.850, 0.0, 0.850):
    m.box("paint_graphite", (0.040, 0.500, 0.050), (x, 0, 0.385), 0.004)
    m.box("paint_graphite", (0.030, 0.480, 0.030), (x, 0, 0.110), 0.004)
    for y in (-0.255, 0.255):
        m.box("paint_graphite", (0.040, 0.040, 0.370), (x, y, 0.190), 0.005)
        m.box("steel", (0.090, 0.082, 0.008), (x, y, 0.004), 0.002)
        for k in (-1, 1):
            m.cyl("chrome", 0.0085, 0.007, (x + k * 0.032, y, 0.0115), "z", 6, 0.001)
            m.ring("steel", 0.0105, 0.0016, (x + k * 0.032, y, 0.0085), "z", 20, 4)

# The top: six slats along it, each folded down at its edges, a finger's gap between them for air.
for k in range(6):
    y = -0.2525 + 0.101 * k
    m.box("brushed_steel", (1.760, 0.090, 0.012), (0.070, y, 0.433), 0.005, 3)
    for s in (-1, 1):
        m.box("brushed_steel", (1.760, 0.004, 0.024), (0.070, y + s * 0.042, 0.422), 0.001)
# The end for a head: one sheet, rolled up 11 mm above the slats.
m.box("brushed_steel", (0.130, 0.595, 0.014), (-0.882, 0, 0.441), 0.006, 3)
m.box("brushed_steel", (0.004, 0.595, 0.040), (-0.946, 0, 0.424), 0.001)
m.box("brushed_steel", (0.012, 0.560, 0.030), (-0.818, 0, 0.424), 0.002)
m.box("brushed_steel", (0.004, 0.595, 0.034), (0.948, 0, 0.421), 0.001)

# A handrail's loop at each end, to get up by.
for x in (-1, 1):
    m.pipe("steel", 0.010, [(x * 0.915, -0.262, 0.360), (x * 0.915, -0.286, 0.360), (x * 0.915, -0.286, 0.300), (x * 0.915, 0.286, 0.300), (x * 0.915, 0.286, 0.360), (x * 0.915, 0.262, 0.360)], 0.018, 5, 12)

m.done()

# A single bed, 2.00 m long, 0.50 m high and 0.90 m wide: the "bed_single" row of data/machines/*.ron.
# Its long side is its front, the pillow at the left end. The parts are those of the single bed in the
# operator's own assets/models/furniture.blend (frame, mattress, covers, pillow), at the row's size. No
# maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("bed_single", size=(2.00, 0.50, 0.90))
W, D = 2.00, 0.90

# The frame: four posts, the rails, a low board at the head and at the foot, the slats.
for x, high in ((-1, 0.500), (1, 0.330)):
    for y in (-1, 1):
        m.box("oak", (0.055, 0.055, high), (x * (W / 2 - 0.0275), y * (D / 2 - 0.0275), high / 2), 0.008, 3)
    m.box("oak", (0.024, D - 0.100, high - 0.170), (x * (W / 2 - 0.028), 0, 0.150 + (high - 0.170) / 2), 0.006)
for y in (-1, 1):
    m.box("oak", (W - 0.100, 0.024, 0.120), (0, y * (D / 2 - 0.026), 0.200), 0.006)
for k in range(9):
    m.box("oak", (0.070, D - 0.110, 0.016), (-0.860 + k * 0.215, 0, 0.232))

# The bedding: a mattress, the covers turned back at the head, one pillow.
m.box("linen", (1.880, 0.820, 0.170), (0, 0, 0.322), 0.045, 5)
m.box("blanket", (1.300, 0.850, 0.120), (0.285, 0, 0.365), 0.030, 5)
m.box("linen", (0.210, 0.854, 0.110), (-0.330, 0, 0.374), 0.028, 5)
m.cushion("linen", (0.360, 0.620, 0.120), (-0.715, 0, 0.436), 0.75, 0.32)

m.done()

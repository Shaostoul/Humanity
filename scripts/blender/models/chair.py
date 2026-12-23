# A chair, 0.39 x 0.90 x 0.39 m, its seat 0.47 m up: the "chair" row of data/machines/*.ron. IT FACES THE
# BACK (+Y), as the row's frame has it: a person sits down from that side (data/characters/
# interactions.ron "chair_seat"). Oak, a back of five spindles, a cushion on the seat. No maker's
# design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("chair", size=(0.39, 0.90, 0.39))
BACK, FRONT = -0.195, 0.195

m.box("oak", (0.390, 0.375, 0.026), (0, 0.0075, 0.427), 0.010, 3)
m.cushion("blanket", (0.360, 0.345, 0.052), (0, 0.012, 0.462), 0.5, 0.22, 40, 10)
for x in (-1, 1):
    m.cyl("oak", 0.013, 0.420, (x * 0.160, FRONT - 0.034, 0.210), "z", 24, 0.0, 0.018)
    m.pipe("oak", 0.0145, [(x * 0.165, BACK + 0.016, 0.0), (x * 0.165, BACK + 0.026, 0.430), (x * 0.165, BACK + 0.0165, 0.850)], 0.150, 8, 16)
    m.cyl("oak", 0.008, 0.310, (x * 0.162, -0.010, 0.200), "y", 16)
m.cyl("oak", 0.008, 0.324, (0, 0.010, 0.200), "x", 16)
for k in range(5):
    x = -0.110 + 0.055 * k
    m.cyl("oak", 0.0062, 0.400, (x, BACK + 0.020 - 0.0028 * (1 - (x / 0.165) ** 2), 0.635), "z", 14)
# The top rail.
m.box("oak", (0.390, 0.024, 0.086), (0, BACK + 0.0165, 0.857), 0.009, 3)

m.done()

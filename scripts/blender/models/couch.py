# A three-seat couch, 1.70 x 0.80 x 0.71 m, its seat 0.40 m up: the "couch" row of data/machines/*.ron.
# IT FACES THE BACK (+Y), as the row's frame has it (data/characters/interactions.ron "couch_seat_*").
# Oak frame and arms, three seat cushions, three behind the back. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("couch", size=(1.70, 0.80, 0.71))
BACK, FRONT = -0.355, 0.355

for x in (-1, 1):
    # An arm: a flat rail on two posts, a bar low between them, three slats.
    m.box("oak", (0.080, 0.690, 0.030), (x * 0.810, 0, 0.585), 0.010, 3)
    for y in (BACK + 0.060, FRONT - 0.045):
        m.box("oak", (0.050, 0.055, 0.570), (x * 0.810, y, 0.285), 0.007)
    m.box("oak", (0.028, 0.560, 0.060), (x * 0.810, 0, 0.230), 0.005)
    for y in (-0.130, 0.0, 0.130):
        m.box("oak", (0.016, 0.050, 0.330), (x * 0.810, y, 0.415), 0.003)
m.box("oak", (1.580, 0.030, 0.070), (0, FRONT - 0.045, 0.230), 0.006)
m.box("oak", (1.580, 0.030, 0.070), (0, BACK + 0.100, 0.230), 0.006)
m.box("oak", (1.580, 0.560, 0.018), (0, 0, 0.258))
m.box("oak", (1.570, 0.028, 0.080), (0, BACK + 0.030, 0.755), 0.010, 3)
m.box("oak", (1.570, 0.024, 0.060), (0, BACK + 0.048, 0.480), 0.005)
for k in range(11):
    m.box("oak", (0.040, 0.014, 0.480), (-0.700 + 0.140 * k, BACK + 0.042, 0.500), 0.003)

for x in (-0.522, 0.0, 0.522):
    m.cushion("blanket", (0.522, 0.600, 0.150), (x, 0.045, 0.335), 0.34, 0.20, 44, 14)
    m.cushion("blanket", (0.518, 0.170, 0.400), (x, -0.205, 0.590), 0.55, 0.40, 44, 14)
m.cushion("quilt", (0.360, 0.130, 0.330), (0.600, -0.060, 0.560), 0.75, 0.40, 40, 12)

m.done()

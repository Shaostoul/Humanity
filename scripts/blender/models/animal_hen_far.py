# The hen of animal_hen.py as one sees her from 15 m and more: the same shape and colours in some seven hundred
# triangles, for the far side of a flock. She is drawn standing and pecking in the same bones.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import grown  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_hen_far", size=(0.22, 0.43, 0.46), px=128)
m.max_triangles = 900
m.seen_from = "right"

# As wide as she is with her feathers on.
BODY = [
    ((0, -0.066, 0.232), 0.082, (0, 0.020, 0.228), 0.100),
    ((0, 0.020, 0.228), 0.100, (0, 0.090, 0.246), 0.080),
]
for s in (-1, 1):
    BODY += [
        ((s * 0.046, -0.010, 0.178), 0.044, (s * 0.047, 0.018, 0.112), 0.016),
        ((s * 0.078, -0.040, 0.246), 0.028, (s * 0.080, 0.090, 0.244), 0.016),
    ]
grown(m, "feather_russet", BODY, 0.014, 3, 300)
grown(m, "feather_gold", [((0, -0.078, 0.270), 0.064, (0, -0.120, 0.322), 0.042), ((0, -0.120, 0.322), 0.042, (0, -0.148, 0.372), 0.027)], 0.010, 3, 120)
grown(m, "feather_black", [((0, 0.100, 0.262), 0.050, (0, 0.165, 0.320), 0.040), ((0, 0.165, 0.320), 0.040, (0, 0.205, 0.372), 0.020)], 0.012, 3, 90)
# Comb and wattles in one red piece each, and the beak.
m.sheet("hen_red", [[(0, -0.176, 0.384), (0, -0.172, 0.398)], [(0, -0.148, 0.390), (0, -0.148, 0.418)], [(0, -0.122, 0.384), (0, -0.118, 0.404)]], 0.006)
m.cushion("hen_red", (0.034, 0.022, 0.038), (0, -0.168, 0.352), 0.9, 0.9, 6, 4)
m.pipe("beak_horn", 0.0062, [(0, -0.168, 0.3715), (0, -0.198, 0.3660)], 0.0, 1, 4)
for s in (-1, 1):
    foot = (s * 0.047, -0.004, 0.008)
    m.pipe("leg_horn", 0.0064, [(s * 0.047, 0.024, 0.112), (s * 0.047, 0.010, 0.056), foot], 0.0, 1, 4)
    for x, y in ((-0.026, -0.044), (0, -0.056), (0.026, -0.044)):
        m.pipe("leg_horn", 0.0046, [foot, (foot[0] + x, foot[1] + y, 0.0046)], 0.0, 1, 3)
m.done()

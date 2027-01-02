# The doe of animal_goat.py as one sees her from 30 m and more: the same shape in a thousand triangles, for the far side of
# a flock. She is drawn standing and grazing in the same bones.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import grown, horn, patched  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_goat_far", size=(0.38, 1.15, 1.25), px=128)
m.max_triangles = 1300

BODY = [
    ((0, -0.290, 0.570), 0.148, (0, -0.090, 0.545), 0.176),
    ((0, -0.090, 0.545), 0.176, (0, 0.160, 0.535), 0.192),
    ((0, 0.160, 0.545), 0.178, (0, 0.330, 0.590), 0.124),
    ((0, -0.270, 0.705), 0.052, (0, 0.290, 0.694), 0.050),
    ((0, -0.330, 0.635), 0.116, (0, -0.450, 0.815), 0.074),
    ((0, -0.450, 0.815), 0.074, (0, -0.510, 0.935), 0.058),
]
for s in (-1, 1):
    BODY += [
        ((s * 0.098, -0.265, 0.560), 0.074, (s * 0.094, -0.290, 0.370), 0.042),
        ((s * 0.092, 0.270, 0.560), 0.094, (s * 0.096, 0.365, 0.370), 0.044),
    ]
o, _ = grown(m, "goat_brown", BODY, 0.022, 3, 620)
patched(m, o, lambda p, n: "goat_black" if abs(p.x) < 0.03 and n.z > 0.5 or p.z < 0.40 else None)
h, _ = grown(m, "goat_brown", [((0, -0.525, 0.965), 0.056, (0, -0.580, 0.940), 0.053), ((0, -0.580, 0.940), 0.052, (0, -0.718, 0.838), 0.033)], 0.012, 3, 130)
patched(m, h, lambda p, n: "goat_black" if p.y < -0.68 else None)
for s in (-1, 1):
    m.sheet("goat_brown", [[(s * 0.044, -0.525, 1.000), (s * 0.044, -0.530, 0.970)], [(s * 0.095, -0.535, 1.030), (s * 0.095, -0.537, 0.972)], [(s * 0.142, -0.542, 1.008), (s * 0.140, -0.542, 0.998)]], 0.008)
    horn(m, "goat_horn", [(s * 0.024, -0.535, 1.005), (s * 0.036, -0.480, 1.085), (s * 0.084, -0.372, 1.158)], [0.018, 0.013, 0.003], 4)
    for knee, foot in (((s * 0.094, -0.290, 0.360), (s * 0.092, -0.306, 0.0)), ((s * 0.096, 0.374, 0.360), (s * 0.094, 0.330, 0.0))):
        m.pipe("goat_black", 0.022, [knee, ((knee[0] + foot[0]) / 2, (knee[1] * 0.45 + foot[1] * 0.55), 0.12), foot], 0.01, 1, 5)
horn(m, "goat_black", [(0, -0.655, 0.835), (0, -0.650, 0.740)], [0.018, 0.004], 4)
horn(m, "goat_black", [(0, 0.420, 0.680), (0, 0.480, 0.770)], [0.022, 0.006], 4)
m.done()

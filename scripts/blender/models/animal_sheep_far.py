# The ewe of animal_sheep.py as one sees her from 30 m and more: the same shape in a thousand triangles, for the far
# side of a flock. She is drawn standing and grazing in the same bones.
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import fleece, grown  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_sheep_far", size=(0.50, 0.94, 1.36), px=128)
m.max_triangles = 1200

WOOL = [
    ((0, -0.320, 0.540), 0.185, (0, -0.120, 0.530), 0.228),
    ((0, -0.120, 0.530), 0.228, (0, 0.160, 0.535), 0.238),
    ((0, 0.160, 0.535), 0.238, (0, 0.360, 0.560), 0.180),
    ((0, -0.360, 0.600), 0.150, (0, -0.480, 0.745), 0.108),
    ((0, -0.480, 0.745), 0.108, (0, -0.525, 0.815), 0.082),
    ((0, 0.500, 0.590), 0.046, (0, 0.545, 0.440), 0.032),
]
for s in (-1, 1):
    WOOL += [
        ((s * 0.125, -0.300, 0.420), 0.088, (s * 0.118, -0.300, 0.325), 0.056),
        ((s * 0.120, 0.270, 0.440), 0.120, (s * 0.120, 0.370, 0.325), 0.056),
    ]
fleece(m, "fleece", WOOL, 0.030, 560, deep=0.030, lock=0.10)
grown(m, "sheep_black", [((0, -0.545, 0.868), 0.070, (0, -0.620, 0.828), 0.060), ((0, -0.620, 0.828), 0.058, (0, -0.742, 0.744), 0.037)], 0.012, 3, 150)
for s in (-1, 1):
    m.sheet("sheep_black", [[(s * 0.05, -0.535, 0.905), (s * 0.05, -0.540, 0.865)], [(s * 0.125, -0.545, 0.890), (s * 0.120, -0.548, 0.845)], [(s * 0.176, -0.550, 0.842), (s * 0.172, -0.550, 0.832)]], 0.008)
    for knee, foot in (((s * 0.118, -0.300, 0.330), (s * 0.116, -0.316, 0.0)), ((s * 0.120, 0.378, 0.330), (s * 0.118, 0.336, 0.0))):
        m.pipe("sheep_black", 0.025, [knee, ((knee[0] + foot[0]) / 2, (knee[1] * 0.45 + foot[1] * 0.55), 0.12), foot], 0.01, 1, 5)
m.done()

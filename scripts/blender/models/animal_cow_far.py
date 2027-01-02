# The cow of animal_cow.py as one sees her from 30 m and more, in some fourteen hundred triangles, for the far side of a herd.
# She is drawn standing and grazing in the same bones.
import os
import sys

from mathutils import Vector, noise

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import grown, patched  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_cow_far", size=(0.74, 1.53, 2.38), px=128)
m.max_triangles = 1700

BODY = [
    ((0, -0.560, 0.960), 0.278, (0, -0.250, 0.930), 0.328),
    ((0, -0.250, 0.930), 0.328, (0, 0.270, 0.905), 0.350),
    ((0, 0.270, 0.930), 0.328, (0, 0.560, 1.030), 0.235),
    ((0, 0.560, 1.060), 0.220, (0, 0.730, 1.090), 0.165),
    ((0, -0.480, 1.250), 0.095, (0, 0.640, 1.265), 0.085),
    ((-0.205, 0.440, 1.185), 0.075, (0.205, 0.440, 1.185), 0.075),
    ((0, -0.640, 1.080), 0.220, (0, -0.930, 1.290), 0.145),
    ((0, -0.930, 1.290), 0.145, (0, -1.010, 1.350), 0.125),
]
for s in (-1, 1):
    BODY += [
        ((s * 0.190, -0.490, 1.030), 0.138, (s * 0.160, -0.525, 0.640), 0.068),
        ((s * 0.185, 0.560, 0.990), 0.174, (s * 0.176, 0.725, 0.640), 0.076),
    ]


def coat(p, n):
    at = Vector((p.x * 1.1 + 4.3, p.y * 1.75 + 1.7, p.z * 1.5 + 8.2))
    dark = noise.noise(at) + 0.30 * noise.noise(at * 2.3) > -0.015
    return "cow_black" if p.z > 0.66 and (dark or p.y < -0.88) else None


o, _ = grown(m, "cow_white", BODY, 0.032, 3, 980, lambda p: (p.x * (0.78 if p.y < -0.66 else 0.97), p.y, p.z))
patched(m, o, coat)
h, _ = grown(m, "cow_black", [((0, -1.030, 1.425), 0.104, (0, -1.110, 1.385), 0.100), ((0, -1.110, 1.385), 0.100, (0, -1.385, 1.125), 0.074)], 0.022, 3, 190)
patched(m, h, lambda p, n: "udder" if p.y < -1.39 else "cow_white" if abs(p.x) < 0.045 and p.y < -1.09 and n.y < -0.1 else None)
grown(m, "udder", [((0, 0.440, 0.690), 0.140, (0, 0.580, 0.670), 0.150)], 0.040, 3, 60)
for s in (-1, 1):
    m.sheet("cow_black", [[(s * 0.085, -1.030, 1.470), (s * 0.085, -1.030, 1.390)], [(s * 0.190, -1.045, 1.475), (s * 0.190, -1.045, 1.360)], [(s * 0.280, -1.055, 1.390), (s * 0.275, -1.055, 1.365)]], 0.012)
    for knee, foot in (((s * 0.160, -0.525, 0.640), (s * 0.155, -0.550, 0.0)), ((s * 0.175, 0.750, 0.640), (s * 0.165, 0.665, 0.0))):
        m.pipe("cow_white", 0.046, [knee, ((knee[0] + foot[0]) / 2, (knee[1] * 0.45 + foot[1] * 0.55), 0.22), foot], 0.02, 1, 6)
m.pipe("cow_black", 0.022, [(0, 0.800, 1.235), (0, 0.885, 1.150), (0, 0.885, 0.620)], 0.04, 1, 4)
m.done()

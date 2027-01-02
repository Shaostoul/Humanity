# A dairy cow: 1.40 m at the shoulder, 2.4 m long, black and white in patches, hip bones and ribs showing as on a cow in milk.
# Polled (born without horns), a pink muzzle, a long tail with a switch.
import math
import os
import random
import sys

from mathutils import Vector, noise

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import Plumage, grown, patched  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_cow", size=(0.72, 1.56, 2.52))

BODY = [
    # A deep chest, the great belly, and a long level back.
    ((0, -0.560, 0.960), 0.270, (0, -0.250, 0.930), 0.320),
    ((0, -0.250, 0.930), 0.320, (0, 0.270, 0.900), 0.345),
    ((0, 0.270, 0.930), 0.320, (0, 0.560, 1.030), 0.225),
    ((0, 0.560, 1.060), 0.210, (0, 0.720, 1.090), 0.150),
    ((0, -0.480, 1.250), 0.090, (0, 0.640, 1.270), 0.078),
    # The hip bones stand out, and the pin bones either side of the tail.
    ((-0.205, 0.440, 1.185), 0.070, (0.205, 0.440, 1.185), 0.070),
    ((-0.100, 0.795, 1.110), 0.066, (0.100, 0.795, 1.110), 0.066),
    # The neck, deep and flat, with a dewlap under it.
    ((0, -0.640, 1.080), 0.215, (0, -0.930, 1.290), 0.140),
    ((0, -0.930, 1.290), 0.140, (0, -1.010, 1.350), 0.120),
    ((0, -0.700, 0.870), 0.090, (0, -0.960, 1.150), 0.055),
]
for s in (-1, 1):
    BODY += [
        ((s * 0.190, -0.490, 1.030), 0.135, (s * 0.170, -0.520, 0.760), 0.085),
        ((s * 0.170, -0.520, 0.760), 0.085, (s * 0.160, -0.525, 0.600), 0.056),
        ((s * 0.185, 0.560, 0.990), 0.170, (s * 0.180, 0.640, 0.780), 0.115),
        ((s * 0.180, 0.640, 0.780), 0.115, (s * 0.175, 0.740, 0.620), 0.062),
    ]


def flat(p):
    # Flatter at the sides than a barrel, and narrow over the shoulders.
    wide = 0.95 if p.z > 1.10 else 1.0
    if p.y < -0.66:
        wide = 0.78
    return (p.x * wide, p.y, p.z)


def patch(p):
    at = Vector((p.x * 1.1 + 4.3, p.y * 1.75 + 1.7, p.z * 1.5 + 8.2))
    return noise.noise(at) + 0.30 * noise.noise(at * 2.3) > -0.015


def coat(p, n):
    if p.z < 0.66 or n.z < -0.72 and p.z < 0.75:
        return None
    return "cow_black" if patch(p) or p.y < -0.88 else None


o, skin = grown(m, "cow_white", BODY, 0.016, 6, 9000, flat)
patched(m, o, coat)

HEAD = [
    ((0, -1.030, 1.425), 0.108, (0, -1.110, 1.385), 0.104),
    ((0, -1.110, 1.385), 0.104, (0, -1.300, 1.205), 0.070),
    ((0, -1.300, 1.205), 0.070, (0, -1.385, 1.125), 0.074),
    ((0, -1.050, 1.285), 0.075, (0, -1.330, 1.110), 0.044),
]


def face(p, n):
    if p.y < -1.385 or p.y < -1.345 and p.z < 1.13:
        return "udder"  # her bare muzzle
    if abs(p.x) < 0.040 - 0.055 * (p.y + 1.20) and p.y < -1.090 and n.y < -0.1:
        return "cow_white"  # a blaze down her face
    return "cow_black"


h, _ = grown(m, "cow_black", HEAD, 0.011, 5, 2600, lambda p: (p.x * (0.95 if p.y < -1.30 else 0.88), p.y, p.z))
patched(m, h, face)

# The udder, four teats.
UDDER = [((0, 0.500, 0.700), 0.150, (0, 0.580, 0.690), 0.150), ((0, 0.400, 0.690), 0.120, (0, 0.500, 0.650), 0.140)]
for s in (-1, 1):
    for y in (0.430, 0.570):
        UDDER.append(((s * 0.062, y, 0.560), 0.032, (s * 0.066, y - 0.006, 0.475), 0.017))
grown(m, "udder", UDDER, 0.014, 4, 1100)

for s in (-1, 1):
    # Ears out to the sides, broad, a little down, hair in them.
    rows = []
    for k in range(8):
        t = k / 7
        half = 0.062 * math.sin(math.pi * (0.16 + 0.80 * t))
        x, y, z = s * (0.085 + 0.195 * t), -1.035 - 0.020 * t, 1.435 - 0.060 * t * t
        rows.append([(x, y + 0.012, z + half), (x, y + 0.032, z + 0.2 * half), (x, y + 0.028, z - 0.4 * half), (x, y - 0.010, z - half)])
    m.sheet("cow_black", rows, 0.011)
    # Large dark eyes under a brow, a nostril, the line of her mouth.
    m.cushion("eye_black", (0.022, 0.046, 0.038), (s * 0.0865, -1.135, 1.385), 0.9, 0.95, 18, 10)
    m.cushion("cow_black", (0.030, 0.074, 0.020), (s * 0.0850, -1.132, 1.410), 0.8, 0.9, 14, 6)
    m.cushion("eye_black", (0.018, 0.016, 0.026), (s * 0.0340, -1.452, 1.140), 0.9, 0.9, 10, 6)
    m.pipe("claw", 0.0035, [(s * 0.006, -1.438, 1.078), (s * 0.044, -1.405, 1.072), (s * 0.062, -1.320, 1.098)], 0.02, 3, 5)
    # Legs: white and bony below the knee, two claws to a hoof and two small ones behind.
    for knee, joint, pastern, foot in (((s * 0.160, -0.525, 0.610), 0.058, (s * 0.155, -0.515, 0.155), (s * 0.155, -0.550, 0.070)),
                                       ((s * 0.175, 0.755, 0.610), 0.058, (s * 0.165, 0.705, 0.155), (s * 0.165, 0.665, 0.070))):
        mid = tuple((a + b) / 2 for a, b in zip(knee, pastern))
        grown(m, "cow_white", [(knee, joint, mid, 0.038), (mid, 0.038, pastern, 0.037), (pastern, 0.046, foot, 0.047)], 0.010, 5, 520)
        for c in (-1, 1):
            b = m.box("claw", (0.050, 0.125, 0.076), (foot[0] + c * 0.0285, foot[1] - 0.018, 0.038), 0.014, 2)
            for v in b.data.vertices:
                if v.co.z > 0.04:
                    v.co.y += 0.026
            m.cushion("claw", (0.022, 0.024, 0.036), (foot[0] + c * 0.022, pastern[1] + 0.045, 0.140), 0.9, 0.9, 8, 6)

# A tail to her hocks with a white switch.
m.pipe("cow_black", 0.020, [(0, 0.800, 1.235), (0, 0.868, 1.190), (0, 0.890, 1.000), (0.006, 0.885, 0.700)], 0.06, 5, 8)
dice = random.Random(11)
hair = Plumage(m, 11)


def locks(p, n):
    # Short hair, laid back along her sides and down her shoulders and thighs.
    if p.z < 0.66 or p.y < -0.92:
        return None
    way = Vector((0.0, 0.35, -1.0) if p.y < -0.42 or p.z < 0.85 and p.y > 0.45 else (0.0, 1.0, -0.42)).normalized()
    if abs(way.dot(n)) > 0.45 or n.z > 0.72:
        return None
    return (coat(p, n) or "cow_white", 0.062, 0.088, way)


hair.over(skin, locks, wide=0.85, lift=0.030, hair=True, cup=0.05)
for k in range(30):
    a = dice.uniform(0, 2 * math.pi)
    t = dice.uniform(0.0, 1.0)
    hair.one("cow_white", (0.006 + 0.016 * math.cos(a), 0.885 + 0.016 * math.sin(a), 0.760 - 0.13 * t), (0.10 * math.cos(a), 0.10 * math.sin(a), -1.0), (math.cos(a), math.sin(a), 0.0), dice.uniform(0.13, 0.19), 0.036, 0.05, hair=True, back=True)
for k in range(16):
    # The tuft between her ears.
    a = dice.uniform(0, 2 * math.pi)
    hair.one("cow_black", (0.030 * math.cos(a), -1.070 + 0.020 * math.sin(a), 1.500), (0.4 * math.cos(a), -1.0, -0.55), (0.3 * math.cos(a), -0.45, 1.0), dice.uniform(0.05, 0.075), 0.026, 0.10, droop=0.10, hair=True, back=True)
hair.done()
m.done()

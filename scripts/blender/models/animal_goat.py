# A milking doe: 76 cm at the shoulder, chestnut with black legs and a black stripe along her back, as a French Alpine's.
# Horns that sweep back, a beard, a short tail held up.
import math
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import Plumage, grown, horn, patched  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_goat", size=(0.40, 1.17, 1.29))

BODY = [
    # Chest, the deep belly of an animal that eats hay all day, and the rump.
    ((0, -0.290, 0.570), 0.142, (0, -0.090, 0.545), 0.170),
    ((0, -0.090, 0.545), 0.170, (0, 0.160, 0.530), 0.188),
    ((0, 0.160, 0.545), 0.172, (0, 0.330, 0.590), 0.118),
    # Her back: the withers, the spine and the hip bones show.
    ((0, -0.270, 0.705), 0.048, (0, 0.290, 0.694), 0.046),
    ((-0.078, 0.250, 0.672), 0.040, (0.078, 0.250, 0.672), 0.040),
    # The neck, thin for its length.
    ((0, -0.330, 0.635), 0.112, (0, -0.450, 0.815), 0.070),
    ((0, -0.450, 0.815), 0.070, (0, -0.510, 0.935), 0.055),
]
for s in (-1, 1):
    BODY += [
        ((s * 0.098, -0.265, 0.560), 0.072, (s * 0.096, -0.290, 0.400), 0.042),
        ((s * 0.096, -0.290, 0.400), 0.042, (s * 0.094, -0.290, 0.345), 0.032),
        ((s * 0.092, 0.270, 0.560), 0.092, (s * 0.096, 0.330, 0.430), 0.060),
        ((s * 0.096, 0.330, 0.430), 0.060, (s * 0.096, 0.372, 0.345), 0.034),
    ]


def coat(p, n):
    if abs(p.x) < 0.020 + 0.012 * math.sin(p.y * 31.0) ** 2 and n.z > 0.35 and p.y > -0.47:
        return "goat_black"  # the stripe along her back
    if p.z < 0.395 + 0.02 * math.sin(p.x * 60.0) and (p.y < -0.2 or p.y > 0.25):
        return "goat_black"  # the legs
    if n.z < -0.45 and p.z < 0.47 and p.y > -0.25:
        return "goat_black"  # under the belly
    return None


o, skin = grown(m, "goat_brown", BODY, 0.010, 5, 3600, lambda p: (p.x * (0.94 if p.z > 0.62 else 1.0), p.y, p.z))
patched(m, o, coat)

HEAD = [
    ((0, -0.525, 0.965), 0.056, (0, -0.580, 0.940), 0.053),
    ((0, -0.580, 0.940), 0.052, (0, -0.680, 0.865), 0.034),
    ((0, -0.680, 0.865), 0.034, (0, -0.718, 0.838), 0.030),
    # The jaw.
    ((0, -0.545, 0.905), 0.036, (0, -0.690, 0.835), 0.021),
]


def face(p, n):
    if p.y < -0.690:
        return "goat_black"  # her muzzle
    if p.y < -0.560 and abs(p.x) > 0.018 and abs((p.z - 0.938) - (p.y + 0.590) * 0.70) < 0.013:
        return "goat_black"  # a stripe from each eye down to it
    return None


h, face_skin = grown(m, "goat_brown", HEAD, 0.006, 5, 1300, lambda p: (p.x * (0.84 if p.y < -0.62 else 0.95), p.y, p.z))
patched(m, h, face)

# An udder with its two teats.
grown(m, "udder", [((0, 0.235, 0.400), 0.070, (0, 0.235, 0.350), 0.062), ((-0.028, 0.222, 0.318), 0.030, (-0.032, 0.215, 0.268), 0.011),
                   ((0.028, 0.222, 0.318), 0.030, (0.032, 0.215, 0.268), 0.011)], 0.009, 3, 420)

for s in (-1, 1):
    # Ears that stand up and out, hollow in front.
    rows = []
    for k in range(7):
        t = k / 6
        half = 0.030 * math.sin(math.pi * (0.14 + 0.82 * t))
        x, y, z = s * (0.044 + 0.098 * t), -0.530 - 0.012 * t, 0.985 + 0.040 * t - 0.022 * t * t
        rows.append([(x, y + 0.006, z + half), (x, y + 0.016, z), (x, y - 0.004, z - half)])
    m.sheet("goat_brown", rows, 0.006)
    # Horns that rise from behind the brow and sweep back and out, thick and ringed below, a point at the end.
    way = [(s * (0.024 + 0.060 * (k / 9) ** 1.5), -0.535 + 0.165 * math.sin(1.45 * k / 9) ** 1.15, 1.005 + 0.155 * math.sin(1.35 * k / 9)) for k in range(10)]
    horn(m, "goat_horn", way, [0.0165 * (1.0 - k / 9) ** 0.75 + 0.0025 for k in range(10)])
    # Eyes at the sides of her head, the pupil a bar that lies level.
    m.cushion("goat_eye", (0.012, 0.024, 0.021), (s * 0.0490, -0.590, 0.944), 0.9, 0.95, 16, 8)
    m.cushion("eye_black", (0.006, 0.016, 0.008), (s * 0.0535, -0.5905, 0.944), 0.9, 0.9, 10, 6)
    m.cushion("eye_black", (0.007, 0.006, 0.010), (s * 0.0130, -0.745, 0.848), 0.9, 0.9, 8, 6)
    # Legs: black and lean from the knee, two claws to a hoof.
    for knee, joint, pastern, foot in (((s * 0.094, -0.290, 0.350), 0.026, (s * 0.092, -0.286, 0.085), (s * 0.092, -0.306, 0.034)),
                                       ((s * 0.096, 0.378, 0.350), 0.028, (s * 0.094, 0.352, 0.085), (s * 0.094, 0.330, 0.034))):
        mid = tuple((a + b) / 2 for a, b in zip(knee, pastern))
        grown(m, "goat_black", [(knee, joint, mid, 0.0185), (mid, 0.0185, pastern, 0.0180), (pastern, 0.0220, foot, 0.0215)], 0.006, 4, 250)
        for c in (-1, 1):
            b = m.box("claw", (0.021, 0.055, 0.038), (foot[0] + c * 0.0122, foot[1] - 0.008, 0.019), 0.006, 2)
            for v in b.data.vertices:
                if v.co.z > 0.02:
                    v.co.y += 0.011

# Hair where hers is long: along the spine, down the back of the thighs, a beard, and a tail held up.
dice = random.Random(7)
hair = Plumage(m, 7)


def locks(p, n):
    # Short and flat all over her, back along her side and down her neck and thighs.
    if p.z < 0.40 or p.y < -0.47:
        return None
    way = (0.0, 0.35, -1.0) if p.y < -0.26 or p.z < 0.52 and p.y > 0.24 else (0.0, 1.0, -0.38)
    return (coat(p, n) or "goat_brown", 0.034, 0.058, way)


hair.over(skin, locks, wide=1.0, lift=0.10, hair=True)
for k in range(34):
    t = k / 33
    at, n = skin.on((dice.uniform(-0.010, 0.010), -0.44 + 0.78 * t, 1.0))
    hair.one("goat_black", at - n * 0.004, (dice.uniform(-0.25, 0.25), 1.0, 0.0), n, dice.uniform(0.040, 0.056), 0.024, 0.34, droop=0.22, hair=True, back=True)
for k in range(46):
    s = dice.choice((-1, 1))
    at, n = skin.on((s * dice.uniform(0.05, 0.15), 0.50, dice.uniform(0.40, 0.64)))
    hair.one("goat_brown", at - n * 0.004, (s * 0.15, 0.25, -1.0), n, dice.uniform(0.040, 0.060), 0.024, 0.22, droop=0.20, hair=True)
for k in range(20):
    x = dice.uniform(-0.012, 0.012)
    y = dice.uniform(-0.685, -0.625)
    a = dice.uniform(-0.5, 0.5)
    hair.one(dice.choice(("goat_black", "goat_brown")), (x, y, 0.828 - 0.45 * (y + 0.685)), (x * 4.0, 0.12 + dice.uniform(-0.08, 0.08), -1.0), (math.sin(a), -math.cos(a), 0.0), dice.uniform(0.075, 0.105), 0.016, 0.02, hair=True, back=True)
for k in range(18):
    a = dice.uniform(0, 2 * math.pi)
    t = dice.uniform(0.0, 1.0)
    hair.one("goat_black", (0.010 * math.cos(a), 0.425 + 0.030 * t, 0.672 + 0.055 * t), (0.25 * math.cos(a), 0.62, 0.78), (math.cos(a), -0.6 * math.sin(a), 0.6 * math.sin(a)), dice.uniform(0.05, 0.075), 0.022, 0.10, hair=True, back=True)
hair.done()
m.done()

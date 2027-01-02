# A ewe in full wool: 72 cm at the shoulder, 1.3 m long, a black face and black legs under a cream fleece, as a Suffolk's.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import fleece, grown  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_sheep", size=(0.56, 0.96, 1.33))

WOOL = [
    # Chest to rump, a deep barrel.
    ((0, -0.320, 0.540), 0.185, (0, -0.120, 0.530), 0.228),
    ((0, -0.120, 0.530), 0.228, (0, 0.160, 0.535), 0.238),
    ((0, 0.160, 0.535), 0.238, (0, 0.360, 0.560), 0.180),
    # The neck up to behind the ears.
    ((0, -0.360, 0.600), 0.150, (0, -0.480, 0.745), 0.108),
    ((0, -0.480, 0.745), 0.108, (0, -0.525, 0.815), 0.082),
    # A short woolly tail.
    ((0, 0.500, 0.590), 0.046, (0, 0.545, 0.440), 0.032),
]
for s in (-1, 1):
    WOOL += [
        ((s * 0.125, -0.300, 0.420), 0.088, (s * 0.118, -0.300, 0.325), 0.056),
        ((s * 0.120, 0.270, 0.440), 0.120, (s * 0.120, 0.370, 0.325), 0.056),
    ]
fleece(m, "fleece", WOOL, 0.014, 5600, deep=0.022, lock=0.052)

HEAD = [
    ((0, -0.545, 0.868), 0.070, (0, -0.620, 0.828), 0.060),
    ((0, -0.620, 0.828), 0.058, (0, -0.700, 0.772), 0.041),
    ((0, -0.700, 0.772), 0.041, (0, -0.742, 0.744), 0.036),
]
grown(m, "sheep_black", HEAD, 0.007, 6, 900, lambda p: (p.x * (0.90 if p.y < -0.66 else 1.0), p.y, p.z))

for s in (-1, 1):
    # Ears out to the sides, a little down, hollow in front.
    rows = []
    for k in range(7):
        t = k / 6
        half = 0.032 * math.sin(math.pi * (0.16 + 0.80 * t))
        x, y, z = s * (0.050 + 0.125 * t), -0.540 - 0.010 * t, 0.885 - 0.045 * t * t
        rows.append([(x, y + 0.008, z + half), (x, y + 0.016, z), (x, y - 0.004, z - half)])
    m.sheet("sheep_black", rows, 0.007)
    # Eyes at the sides of her head, the pupil a bar that lies level.
    m.cushion("eye_amber", (0.012, 0.024, 0.021), (s * 0.0565, -0.604, 0.853), 0.9, 0.95, 16, 8)
    m.cushion("eye_black", (0.006, 0.016, 0.008), (s * 0.0610, -0.6045, 0.853), 0.9, 0.9, 10, 6)
    # A nostril, and the line of her mouth.
    m.cushion("eye_black", (0.008, 0.006, 0.011), (s * 0.0150, -0.776, 0.757), 0.9, 0.9, 8, 6)
    m.pipe("claw", 0.0022, [(s * 0.004, -0.772, 0.727), (s * 0.024, -0.748, 0.722), (s * 0.030, -0.712, 0.732)], 0.01, 3, 5)
    # Legs: bare and black from the knee, two claws to a hoof.
    for knee, pastern, foot in (((s * 0.118, -0.300, 0.330), (s * 0.116, -0.296, 0.085), (s * 0.116, -0.318, 0.034)),
                                ((s * 0.120, 0.378, 0.330), (s * 0.118, 0.352, 0.085), (s * 0.118, 0.330, 0.034))):
        mid = tuple((a + b) / 2 for a, b in zip(knee, pastern))
        grown(m, "sheep_black", [(knee, 0.033, mid, 0.0225), (mid, 0.0225, pastern, 0.0215), (pastern, 0.0255, foot, 0.0250)], 0.007, 4, 260)
        for c in (-1, 1):
            o = m.box("claw", (0.024, 0.062, 0.038), (foot[0] + c * 0.0140, foot[1] - 0.010, 0.019), 0.007, 2)
            for v in o.data.vertices:
                if v.co.z > 0.02:
                    v.co.y += 0.012  # the front of a claw slopes
m.done()

# A hen: 42 cm to her comb, russet with a golden neck and a dark tail, as the brown layers in most backyards are.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
from creature import Plumage, grown  # noqa: E402
from hos_model import Model  # noqa: E402

m = Model("animal_hen", size=(0.22, 0.43, 0.46))
m.seen_from = "right"

LIMBS = [
    # Breast to rump, deepest behind the legs.
    ((0, -0.070, 0.232), 0.070, (0, 0.020, 0.225), 0.088),
    ((0, 0.020, 0.225), 0.088, (0, 0.085, 0.240), 0.070),
    ((0, 0.085, 0.240), 0.070, (0, 0.140, 0.272), 0.034),
    # The neck, and the head on it.
    ((0, -0.080, 0.262), 0.052, (0, -0.118, 0.315), 0.033),
    ((0, -0.118, 0.315), 0.033, (0, -0.140, 0.362), 0.023),
    ((0, -0.140, 0.368), 0.0235, (0, -0.158, 0.372), 0.0205),
]
for s in (-1, 1):
    LIMBS += [
        # The drumstick, down and back to the hock.
        ((s * 0.046, -0.012, 0.185), 0.040, (s * 0.047, 0.016, 0.118), 0.018),
        ((s * 0.047, 0.016, 0.118), 0.018, (s * 0.047, 0.022, 0.100), 0.011),
        # The folded wing.
        ((s * 0.074, -0.040, 0.248), 0.026, (s * 0.080, 0.040, 0.238), 0.022),
    ]
body, skin = grown(m, "feather_brown", LIMBS, 0.006, 5, 1300)


def grows(p, n):
    x, y, z = p
    if y < -0.147 or z < 0.112:
        return None  # her face is bare, and so are her shanks
    d = plumage.dice.random()
    if z > 0.275 and y < -0.075:
        up = min(1.0, (z - 0.275) / 0.08)
        return ("feather_gold" if d < 0.75 else "feather_russet", 0.0135 - 0.004 * up, 0.036 - 0.012 * up, (0, 0.45, -1.0))
    if z < 0.165:
        return ("feather_russet" if d < 0.6 else "feather_brown", 0.016, 0.030, (0, 0.35, -1.0))
    if y < -0.060:
        return ("feather_russet" if d < 0.8 else "feather_gold", 0.0165, 0.036, (0, 0.55, -1.0))
    if y > 0.110:
        return ("feather_brown" if d < 0.7 else "feather_russet", 0.0150, 0.040, (0, 1.0, 0.25))
    dark = 0.25 if z > 0.2 else 0.5
    return ("feather_brown" if d < dark else "feather_russet", 0.0190, 0.042, (0, 1.0, -0.22))


plumage = Plumage(m, 5)
count = plumage.over(skin, grows)

for s in (-1, 1):
    # The wing's long feathers, one under the other along its lower edge.
    for k in range(7):
        t = k / 6
        at, out = skin.on((s * 0.12, -0.004 + 0.046 * t, 0.222 + 0.030 * t))
        plumage.one("feather_brown" if k % 2 else "feather_russet", at + out * (0.004 + 0.0012 * k), (-0.34 * s, 1.0, 0.06 + 0.10 * t), (s, 0.30, 0.25), 0.104, 0.026, 0.0, droop=0.02, fine=True, back=True)
    # The tail, a tent of dark feathers.
    for k in range(8):
        a = math.radians(14 + 8 * k)
        plumage.one("feather_black" if k % 4 else "feather_brown", (s * (0.018 - 0.002 * k), 0.118 - 0.003 * k, 0.262 + 0.005 * k),
                    (s * (0.34 - 0.04 * k), math.cos(a), math.sin(a)), (s * 1.0, -0.45 * math.sin(a), 0.60), 0.128 + 0.004 * k, 0.046, 0.0, droop=0.08, fine=True, back=True)
plumage.done()

# Her face: red skin round the eye, a comb of five points, two wattles, a horn beak.
for s in (-1, 1):
    m.cushion("hen_red", (0.007, 0.026, 0.024), (s * 0.0182, -0.160, 0.3710), 0.9, 0.9, 14, 8)
rows = [[], []]
for k in range(11):
    t = k / 10
    y = -0.176 + 0.054 * t
    foot = 0.386 + 0.008 * math.sin(math.pi * t)
    rows[0].append((0, y, foot))
    rows[1].append((0, y + 0.004 * t, foot + (0.024 * math.sin(math.pi * (0.12 + 0.8 * t)) if k % 2 else 0.009)))
m.sheet("hen_red", rows, 0.0045)
# Two halves, the upper one longer and bent down at its tip.
m.pipe("beak_horn", 0.0062, [(0, -0.166, 0.3715), (0, -0.184, 0.3700)], 0.0, 1, 10)
for low, long in ((0.0, 0.026), (0.0048, 0.018)):
    rows = []
    for k in range(5):
        t = k / 4
        half, y, z = 0.0078 * (1.0 - t) ** 0.7 + 0.0004, -0.176 - long * t, 0.3735 - low - 0.0065 * t * t * (1.0 if low == 0.0 else 0.2)
        rows.append([(-half, y, z - 0.0042 * (1 - t)), (0, y, z + 0.0030 * (1 - t)), (half, y, z - 0.0042 * (1 - t))])
    m.sheet("beak_horn", rows, 0.0030)
for s in (-1, 1):
    m.cushion("hen_red", (0.006, 0.015, 0.024), (s * 0.0065, -0.170, 0.3415), 0.9, 0.8, 12, 8)
    m.cushion("eye_amber", (0.0050, 0.0092, 0.0092), (s * 0.0206, -0.1625, 0.3745), 0.9, 0.95, 14, 8)
    m.cushion("eye_black", (0.0030, 0.0050, 0.0050), (s * 0.0224, -0.1630, 0.3746), 0.9, 0.95, 10, 6)
    # Scaly yellow shanks and four toes, the fourth behind.
    hock, foot = (s * 0.047, 0.024, 0.106), (s * 0.047, -0.004, 0.010)
    m.pipe("leg_horn", 0.0058, [hock, (s * 0.047, 0.010, 0.056), foot], 0.01, 3, 8)
    for turn, long in ((-32, 0.046), (0, 0.054), (32, 0.046), (180, 0.022)):
        a = math.radians(turn)
        to = lambda d, z: (foot[0] + d * math.sin(a), foot[1] - d * math.cos(a), z)
        m.pipe("leg_horn", 0.0042, [foot, to(long * 0.5, 0.0075), to(long, 0.0042)], 0.01, 3, 6)
        m.pipe("claw", 0.0022, [to(long * 0.94, 0.0045), to(long + 0.006, 0.0022)], 0.0, 1, 5)
print("[model] feathers on her body:", count)
m.done()

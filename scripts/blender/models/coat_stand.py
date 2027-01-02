# A stand for coats, 0.50 x 1.80 x 0.51 m: a post of ash wood with eight pegs, two coats, a scarf and a hat on it, an umbrella in
# the ring below. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("coat_stand", size=(0.50, 1.80, 0.51))
m.max_triangles = 12000
m.cyl("ash_wood", 0.021, 1.700, (0, 0, 0.930), "z", 20, 0.004)
m.dome("ash_wood", 0.028, 0.036, (0, 0, 1.775), "z", 20, 8)
for k in range(4):
    a = math.radians(45 + 90 * k)
    c, s = math.cos(a), math.sin(a)
    m.pipe("ash_wood", 0.016, [(0.014 * c, 0.014 * s, 0.300), (0.130 * c, 0.130 * s, 0.170), (0.285 * c, 0.285 * s, 0.020)], 0.05, 5, 10)
    for z, r, up in ((1.640, 0.150, 0.085), (1.400, 0.120, 0.060)):
        b = a + (0 if z > 1.5 else math.radians(45))
        c, s = math.cos(b), math.sin(b)
        m.pipe("ash_wood", 0.010, [(0.016 * c, 0.016 * s, z), (r * 0.8 * c, r * 0.8 * s, z + 0.012), (r * c, r * s, z + up)], 0.03, 4, 8)
m.ring("brass", 0.120, 0.005, (0, 0, 0.420), "z", 36, 8)
for k in range(4):
    a = math.radians(90 * k)
    m.cyl("brass", 0.003, 0.100, (0.070 * math.cos(a), 0.070 * math.sin(a), 0.420), "x" if k % 2 == 0 else "y", 8)


def coat(surface, deg, peg, long, wide, lining):
    """A coat hung by its loop: folds that run down, deeper to the hem, its front open a hand."""
    a = math.radians(deg)
    out, side = (math.cos(a), math.sin(a)), (-math.sin(a), math.cos(a))
    top = (peg * out[0], peg * out[1])
    rows = []
    for j in range(15):
        v = j / 14
        half = math.radians(48 + 92 * min(1.0, v * 2.6) ** 0.6)
        r = 0.022 + wide * min(1.0, v * 2.2) ** 0.55 * (0.80 + 0.20 * v)
        row = []
        for k in range(37):
            u = k / 36 * 2 - 1
            t = u * half
            fold = 1.0 + (0.10 + 0.16 * v) * math.sin(7.3 * t + 0.8 * v) * min(1.0, v * 3)
            x, y = r * fold * math.cos(t) * 0.62, r * fold * math.sin(t)
            row.append((top[0] + out[0] * x + side[0] * y, top[1] + out[1] * x + side[1] * y, 1.655 - long * v - 0.018 * abs(math.sin(2.1 * t)) * v))
        rows.append(row)
    m.sheet(surface, rows, 0.006)
    # Sleeves hang at its sides, the collar stands at the top.
    for s in (-1, 1):
        x, y = top[0] + out[0] * 0.030 + side[0] * s * wide * 0.98, top[1] + out[1] * 0.030 + side[1] * s * wide * 0.98
        arm = [(top[0] + side[0] * s * 0.060, top[1] + side[1] * s * 0.060, 1.610), (x, y, 1.480), (x + 0.006 * s, y, 1.240), (x, y, 1.020)]
        m.pipe(surface, 0.040, arm, 0.09, 6, 14)
        m.cyl(lining, 0.034, 0.006, (x, y, 1.018), "z", 14)
    m.ring(lining, 0.040, 0.012, (top[0] + out[0] * 0.006, top[1] + out[1] * 0.006, 1.652), "z", 24, 8)


coat("cloth_navy", 45, 0.120, 0.880, 0.130, "linen")
coat("cloth_moss", 225, 0.120, 0.760, 0.125, "cardboard")
# A scarf over the third peg, its two ends hanging.
a = math.radians(135)
c, s = math.cos(a), math.sin(a)
for off, low in ((-0.026, 0.980), (0.028, 1.120)):
    rows = []
    for j in range(13):
        v = j / 12
        rows.append([((0.128 + 0.016 * math.sin(5 * u + 2 * v)) * c - (off + 0.062 * u) * s, (0.128 + 0.016 * math.sin(5 * u + 2 * v)) * s + (off + 0.062 * u) * c, 1.668 - (1.668 - low) * v) for u in (k / 8 - 0.5 for k in range(9))])
    m.sheet("canvas_coral", rows, 0.007)
# A felt hat on the fourth.
a = math.radians(315)
c, s = math.cos(a) * 0.150, math.sin(a) * 0.150
m.turned("cloth_wine", [(0.0, 0.110), (0.050, 0.108), (0.078, 0.092), (0.086, 0.020), (0.140, 0.008), (0.152, 0.014), (0.150, 0.006), (0.090, 0.0), (0.0, 0.0)], (c, s, 1.690), "z", 36)
m.ring("seam", 0.0865, 0.006, (c, s, 1.718), "z", 32, 6, 1.6)
# An umbrella, closed.
m.cyl("cloth_denim", 0.012, 0.560, (0.070, 0.060, 0.480), "z", 14, 0.0, 0.030)
m.pipe("oak", 0.008, [(0.070, 0.060, 0.740), (0.070, 0.060, 0.880), (0.110, 0.060, 0.890), (0.112, 0.060, 0.840)], 0.02, 5, 10)
m.cyl("chrome", 0.004, 0.100, (0.070, 0.060, 0.160), "z", 8)
m.done()

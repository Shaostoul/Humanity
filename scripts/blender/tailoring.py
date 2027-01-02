# What the clothes of the mall's clothing shop are cut from: a garment as rings of cloth one under the other, hung on a
# hanger or drawn over a tailor's dummy. Used by clothes_rail, clothes_table, dress_form and dress_form_coat in models/.
# Like hos_model.py it is not part of a model's fingerprint: build those four again after a change here.
import math


def tube(m, surface, rings, thick=0.004, points=28, folds=0, square=1.0):
    """Cloth all the way round: `rings` from above to below, each (middle x, middle y, z, half width along y, half depth
    along x, how deep its folds are). `square` under 1 makes the rings boxier, as a folded or hanging garment is."""
    rows = []
    for cx, cy, z, w, d, fold in rings:
        row = []
        for k in range(points + 1):
            a = 2 * math.pi * (k % points) / points
            s, c = math.sin(a), math.cos(a)
            out = 1.0 + fold * math.cos(folds * a)
            row.append((cx + math.copysign(abs(s) ** square, s) * d * out, cy + math.copysign(abs(c) ** square, c) * w * out, z))
        rows.append(row)
    return m.sheet(surface, rows, thick)


def hanger(m, x, top, lean=0.0):
    """A wooden hanger across a rail that runs along x at height `top`."""
    m.pipe("chrome", 0.0025, [(x, 0.0, top - 0.075), (x, 0.0, top - 0.030), (x, 0.016, top - 0.006), (x, 0.0, top + 0.016), (x, -0.014, top + 0.002)], 0.010, 2, 5)
    m.pipe("ash_wood", 0.008, [(x + lean, -0.195, top - 0.135), (x, 0.0, top - 0.072), (x - lean, 0.195, top - 0.135)], 0.030, 3, 6)


def hung(m, x, top, kind, surface, turn=0.0):
    """One garment on its hanger: "shirt", "jumper", "coat", "dress" or "trousers", its shoulders along y."""
    hanger(m, x, top, turn * 0.03)
    t = top - 0.085
    if kind == "trousers":
        tube(m, surface, [(x, 0, t - 0.035, 0.160, 0.012, 0), (x, 0, t - 0.045, 0.170, 0.020, 0), (x, 0, t - 0.300, 0.165, 0.024, 0), (x, 0, t - 0.640, 0.125, 0.020, 0)], 0.005, 16, 0, 0.7)
        return
    long, wide, flare, arm, deep, fold = {
        "shirt": (0.720, 0.205, 1.02, 0.500, 0.024, 0.05),
        "jumper": (0.620, 0.215, 1.00, 0.520, 0.032, 0.02),
        "coat": (1.000, 0.225, 1.08, 0.560, 0.040, 0.05),
        "dress": (1.080, 0.185, 1.45, 0.150, 0.026, 0.16),
    }[kind]
    parts = [(0.000, 0.060, 0.55), (-0.012, 0.085, 0.70), (-0.050, 0.90 * wide, 0.9), (-0.090, wide, 1.0), (-0.300, 0.93 * wide, 1.05), (-0.420, 0.90 * wide, 1.05), (-0.700 * long, wide * (1 + (flare - 1) * 0.5), 1.15), (-long, wide * flare, 1.25)]
    tube(m, surface, [(x + turn * 0.02 * (k % 2), 0, t + z, w, deep * d, fold * max(0.0, (k - 3) / 4)) for k, (z, w, d) in enumerate(parts)], 0.005, 24, 6)
    for s in (-1, 1):
        y = s * (wide - 0.022)
        end = s * min(wide + 0.030, 0.246)
        tube(m, surface, [(x, y, t - 0.056, 0.022, deep * 0.7, 0), (x, y + s * 0.016, t - 0.110, 0.034, deep * 0.9, 0), (x + turn * 0.006, (y + end) / 2, t - 0.06 - arm * 0.5, 0.032, deep * 0.8, 0), (x + turn * 0.012, end - s * 0.012, t - 0.06 - arm, 0.026, deep * 0.7, 0)], 0.004, 12)


def pair_of_shoes(m, x, y, z, upper, sole="rubber"):
    """Two shoes side by side, their toes to the front (-y)."""
    for s in (-1, 1):
        m.cushion(sole, (0.082, 0.262, 0.030), (x + s * 0.052, y, z + 0.015), 0.5, 0.25, 12, 4)
        m.cushion(upper, (0.076, 0.180, 0.066), (x + s * 0.052, y - 0.036, z + 0.050), 0.8, 0.25, 12, 6)
        m.cushion(upper, (0.074, 0.110, 0.104), (x + s * 0.052, y + 0.066, z + 0.072), 0.6, 0.3, 12, 6)


def folded(m, x, y, z, size, surfaces, step=0.044):
    """A stack of folded clothes, one surface each, from below to above: soft slabs, round at their folded front edge."""
    w, d = size
    for k, surface in enumerate(surfaces):
        off = (0.007 * ((k * 37) % 5 - 2) / 2, 0.006 * ((k * 53) % 5 - 2) / 2)
        m.cushion(surface, (w - 0.012 * (k % 2), d, step + 0.006), (x + off[0], y + off[1], z + step * (k + 0.5) + 0.002), 0.30, 0.10, 28, 8)


# The body of a tailor's dummy from its neck down: height, half width along x, half depth along y, how far it stands to
# the front (-y).
BODY = [(1.500, 0.052, 0.052, 0.000), (1.450, 0.058, 0.060, 0.000), (1.415, 0.120, 0.072, 0.004), (1.385, 0.168, 0.086, 0.008), (1.330, 0.172, 0.108, 0.016), (1.260, 0.160, 0.120, 0.022), (1.190, 0.142, 0.108, 0.014), (1.110, 0.126, 0.094, 0.004), (1.030, 0.146, 0.108, 0.000), (0.940, 0.172, 0.124, -0.004), (0.860, 0.168, 0.122, -0.002)]


def over(m, surface, rows, grow=0.008, thick=0.005, points=48, folds=0):
    """Cloth drawn over the dummy: `rows` of (height, half width, half depth, forward, fold)."""
    out = []
    for z, w, d, y, fold in rows:
        row = []
        for k in range(points + 1):
            a = 2 * math.pi * (k % points) / points
            r = 1.0 + fold * math.cos(folds * a)
            row.append((math.sin(a) * (w + grow) * r, -y + math.cos(a) * (d + grow) * r, z))
        out.append(row)
    return m.sheet(surface, out, thick)


def dummy(m):
    """The dummy itself: linen over its body, a turned neck, a wooden pole on three legs."""
    over(m, "linen", [(z, w, d, y, 0.0) for z, w, d, y in BODY], 0.0, 0.004)
    m.turned("ash_wood", [(0.0, 1.560), (0.014, 1.556), (0.022, 1.540), (0.018, 1.522), (0.030, 1.512), (0.054, 1.506), (0.054, 1.496), (0.0, 1.496)])
    m.cyl("ash_wood", 0.160, 0.012, (0, 0, 0.862), "z", 40, 0.003)
    m.cyl("oak", 0.018, 0.740, (0, 0, 0.492), "z", 24)
    m.turned("oak", [(0.018, 0.300), (0.034, 0.286), (0.040, 0.200), (0.032, 0.130), (0.020, 0.112), (0.0, 0.108)])
    for k in range(3):
        a = math.radians(90 + 120 * k)
        c, s = math.cos(a), math.sin(a)
        m.pipe("oak", 0.014, [(c * 0.030, s * 0.030, 0.200), (c * 0.120, s * 0.120, 0.170), (c * 0.215, s * 0.215, 0.022)], 0.060, 6, 10)
        m.dome("rubber", 0.016, 0.012, (c * 0.217, s * 0.217, 0.010), "z", 12, 5)

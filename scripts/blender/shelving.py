# A shop's shelf, 0.92 x 2.44 x 0.62 m, and what stands on it: used by the shelf_* models in models/ (the garden shop, the
# apothecary, the repair shop, the tool shop). Like hos_model.py it is not part of a model's fingerprint: build those
# again after a change here. No maker's design, name or mark on anything; nothing aboard is sold, so nothing has a price.
import math

W, D, H = 0.920, 0.615, 2.438
SIZE = (W, H, D)
FRONT = -D / 2


def rack(m, boards, sign):
    """Four posts, a tie across each end, a back of thin bars, a wooden board at each height, the shop's colour above."""
    for x in (-1, 1):
        for y in (-1, 1):
            m.box("paint_graphite", (0.036, 0.036, H - 0.010), (x * (W / 2 - 0.018), y * (D / 2 - 0.018), H / 2 + 0.005), 0.004)
            m.box("rubber", (0.040, 0.040, 0.014), (x * (W / 2 - 0.020), y * (D / 2 - 0.020), 0.007))
        for z in (0.340, 1.190, 2.020):
            m.box("paint_graphite", (0.016, D - 0.060, 0.030), (x * (W / 2 - 0.018), 0, z))
    for z in boards:
        m.box("oak", (W - 0.010, D - 0.030, 0.022), (0, 0, z - 0.011), 0.003)
        m.box("paint_graphite", (W - 0.070, 0.010, 0.040), (0, FRONT + 0.010, z - 0.016), 0.002)
        m.box("paint_graphite", (W - 0.070, 0.008, 0.014), (0, D / 2 - 0.018, z + 0.180))
    m.box(sign, (W - 0.040, 0.030, 0.230), (0, FRONT + 0.030, 2.310), 0.010, 3)


def jar(m, x, y, z, r, h, what, lid, label="canvas_white"):
    m.cyl(what, r, h * 0.84, (x, y, z + h * 0.42), "z", 16)
    if label:
        m.cyl(label, r * 1.015, h * 0.30, (x, y, z + h * 0.40), "z", 16)
    m.cyl(lid, r * 0.90, h * 0.15, (x, y, z + h * 0.915), "z", 16)


def bottle(m, x, y, z, r, h, what, cap="seam", label="canvas_white"):
    m.cyl(what, r, h * 0.66, (x, y, z + h * 0.33), "z", 14)
    m.cyl(what, r, h * 0.18, (x, y, z + h * 0.75), "z", 14, 0.0, r * 0.38)
    m.cyl(cap, r * 0.44, h * 0.16, (x, y, z + h * 0.92), "z", 12)
    if label:
        m.cyl(label, r * 1.02, h * 0.28, (x, y, z + h * 0.34), "z", 14)


def pot(m, x, y, z, r, h, what="firebrick", soil=True):
    m.cyl(what, r * 0.70, h * 0.80, (x, y, z + h * 0.40), "z", 18, 0.0, r * 0.90)
    m.cyl(what, r, h * 0.24, (x, y, z + h * 0.88), "z", 18, 0.003)
    if soil:
        m.cyl("seam", r * 0.88, 0.004, (x, y, z + h * 1.0), "z", 18)


def leaves(m, x, y, z, long, n=5, what="leaf_green"):
    """A young plant: `n` leaves that bend outward."""
    for k in range(n):
        a = 2 * math.pi * k / n + x * 9
        c, s = math.cos(a), math.sin(a)
        rows = []
        for t, w in ((0.0, 0.10), (0.35, 0.26), (0.7, 0.20), (1.0, 0.02)):
            out, up = long * 0.62 * t, long * (0.95 * t - 0.42 * t * t)
            rows.append([(x + c * out - s * e * w * long, y + s * out + c * e * w * long, z + up) for e in (-1, 1)])
        m.sheet(what, rows, 0.002)


def tray(m, what, x, y, z, size, wall=0.006):
    """An open box, its middle at x and y, its foot at z: size (w, d, h)."""
    w, d, h = size
    m.box(what, (w, d, wall), (x, y, z + wall / 2))
    for s in (-1, 1):
        m.box(what, (wall, d, h), (x + s * (w - wall) / 2, y, z + h / 2))
    m.box(what, (w, wall, h), (x, y + (d - wall) / 2, z + h / 2))
    m.box(what, (w, wall, h * 0.72), (x, y - (d - wall) / 2, z + h * 0.36))


def packets(m, x, y, z, size, colours, lean=14):
    """Flat packets one behind the other, leaning back, each with a pale strip."""
    w, h = size
    for k, c in enumerate(colours):
        at = (x + 0.004 * ((k * 7) % 3 - 1), y + 0.026 * k, z + h / 2)
        m.lean(m.box(c, (w, 0.008, h), at, 0.002), -lean, "x", (at[0], at[1], z))
        m.lean(m.box("canvas_white", (w * 0.72, 0.0095, h * 0.22), (at[0], at[1], z + h * 0.78)), -lean, "x", (at[0], at[1], z))


def reel(m, x, y, z, r, thick, wire, side="seam"):
    """A reel that lies on its flat side: two flanges and what is wound on it."""
    for k in (0, 1):
        m.cyl(side, r, 0.006, (x, y, z + 0.003 + k * (thick - 0.006)), "z", 24)
    m.cyl(wire, r * 0.82, thick - 0.012, (x, y, z + thick / 2), "z", 24)
    m.cyl("rubber", r * 0.22, 0.002, (x, y, z + thick + 0.001), "z", 12)


def carton(m, x, y, z, size, what="cardboard", band=None):
    w, d, h = size
    m.box(what, (w, d, h), (x, y, z + h / 2), 0.003)
    if band:
        m.box(band, (w * 0.60, 0.004, h * 0.46), (x, y - d / 2, z + h * 0.50), 0.001)


def heart(m, surface, x, y, z, size):
    """A flat heart, `size` across, its middle at x and z, standing at y: one skin, so that no two faces lie in one place."""
    n = 24
    at = [-2.0 + 4.0 * k / n for k in range(n + 1)]
    low = [(x + u * size / 4, y, z + (math.acos(1 - abs(u)) - math.pi + 0.9) * size / 4) for u in at]
    high = [(x + u * size / 4, y, z + (math.sqrt(max(0.0, 1 - (abs(u) - 1) ** 2)) + 0.9) * size / 4) for u in at]
    m.sheet(surface, [low, high], 0.008)

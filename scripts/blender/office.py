# office.py - what stands on a desk somebody works at, for the office models (docs/design/blender-models.md). Every thing's place is
# the middle of its foot on the desk's top, and its front looks to MINUS Y, where one sits. No maker's design, name or mark.
import math


def table(m, top=0.750):
    """The desk itself, as models/desk.py has it: an oak top on four legs, a wide drawer and two small ones."""
    for k in range(5):
        m.box("oak", (1.400, 0.1392, 0.030), (0, -0.280 + 0.140 * k, top - 0.015), 0.003)
    for x in (-1, 1):
        for y in (-1, 1):
            m.box("oak", (0.052, 0.052, 0.720), (x * 0.650, y * 0.300, 0.360), 0.006)
        m.box("oak", (0.022, 0.560, 0.120), (x * 0.650, 0, 0.660), 0.003)
    m.box("oak", (1.260, 0.022, 0.120), (0, 0.300, 0.660), 0.003)
    m.box("oak", (1.260, 0.500, 0.012), (0, 0, 0.606))
    m.box("seam", (1.250, 0.006, 0.112), (0, -0.300, 0.662))
    for x, w in ((-0.460, 0.318), (0.0, 0.588), (0.460, 0.318)):
        m.box("oak", (w, 0.020, 0.106), (x, -0.314, 0.662), 0.004)
    for x in (-0.460, -0.150, 0.150, 0.460):
        m.cyl("brass", 0.011, 0.022, (x, -0.334, 0.662), "y", 20, 0.003)


def turned(at, deg):
    """Puts a thing's own metres on the desk: `at` and `deg` round."""
    c, s = math.cos(math.radians(deg)), math.sin(math.radians(deg))
    return lambda x, y, z: (at[0] + c * x - s * y, at[1] + s * x + c * y, at[2] + z)


def put(o, at, deg):
    """Turns a part about `at` after it was made square."""
    from mathutils import Matrix, Vector
    a = Vector(at)
    r = Matrix.Rotation(math.radians(deg), 4, "Z")
    for v in o.data.vertices:
        v.co = r @ (v.co - a) + a
    return o


def screen(m, at, deg=0.0, wide=0.560, high=0.330):
    """A flat screen on a foot, a page of writing on it."""
    x, y, z = at
    parts = [
        m.box("abs_grey", (0.200, 0.150, 0.010), (x, y, z + 0.005), 0.004),
        m.box("abs_grey", (0.046, 0.022, 0.160), (x, y + 0.030, z + 0.085), 0.006),
        m.box("abs_grey", (wide, 0.022, high), (x, y + 0.008, z + 0.095 + high / 2), 0.006),
        m.box("screen_glass", (wide - 0.022, 0.003, high - 0.030), (x, y - 0.0042, z + 0.098 + high / 2), 0.001),
        m.box("blue_lit", (wide * 0.24, 0.002, high * 0.045), (x - wide * 0.30, y - 0.0062, z + 0.095 + high * 0.86)),
    ]
    for k in range(7):
        w = wide * (0.52, 0.60, 0.44, 0.57, 0.30, 0.55, 0.40)[k]
        parts.append(m.box("white_lit", (w, 0.002, 0.005), (x - wide * 0.42 + w / 2, y - 0.0062, z + 0.095 + high * (0.74 - 0.085 * k))))
    for k in range(4):
        h = high * (0.18, 0.30, 0.24, 0.40)[k]
        parts.append(m.box("green_lit", (0.018, 0.002, h), (x + wide * (0.24 + 0.055 * k), y - 0.0062, z + 0.095 + high * 0.20 + h / 2)))
    return [put(o, at, deg) for o in parts]


def keys(m, at, deg=0.0, wide=0.400):
    """A keyboard: its rows of keys, and a mouse on its mat beside it."""
    x, y, z = at
    parts = [m.box("abs_grey", (wide, 0.130, 0.014), (x, y, z + 0.007), 0.004)]
    step = (wide - 0.020) / 15
    for r in range(4):
        for k in range(15):
            parts.append(m.box("paint_light", (step * 0.84, 0.0195, 0.007), (x - wide / 2 + 0.010 + step * (k + 0.5), y + 0.046 - 0.0235 * r, z + 0.0165), 0.0015, 1))
    parts.append(m.box("paint_light", (step * 5.8, 0.0195, 0.007), (x, y - 0.048, z + 0.0165), 0.0015, 1))
    parts.append(m.box("cloth_navy", (0.200, 0.180, 0.003), (x + wide / 2 + 0.140, y + 0.006, z + 0.0015), 0.001))
    parts.append(m.cushion("abs_white", (0.058, 0.098, 0.034), (x + wide / 2 + 0.135, y + 0.004, z + 0.017), 0.8, 0.5, 20, 10))
    return [put(o, at, deg) for o in parts]


def sheets(m, at, n, deg=0.0, dice=None, surface="canvas_white"):
    """A pile of `n` sheets, none quite on the last, the top one written on."""
    x, y, z = at
    for k in range(n):
        dx, dy, a = (dice.uniform(-0.006, 0.006), dice.uniform(-0.006, 0.006), dice.uniform(-4, 4)) if dice else (0, 0, 0)
        put(m.box(surface, (0.210, 0.297, 0.0022), (x + dx, y + dy, z + 0.0011 + 0.0024 * k)), at, deg + a)
    top = z + 0.0024 * n
    for k in range(11):
        w = 0.150 * (1.0, 0.9, 1.0, 0.95, 0.4, 1.0, 0.85, 1.0, 0.92, 0.97, 0.3)[k]
        put(m.box("paint_graphite", (w, 0.0032, 0.0006), (x - 0.075 + w / 2, y + 0.105 - 0.020 * k, top + 0.0003)), at, deg)


def trays(m, at, n=3, dice=None):
    """Letter trays one over another, papers in them."""
    x, y, z = at
    for k in range(n):
        h = z + 0.066 * k
        m.box("brushed_steel", (0.250, 0.320, 0.003), (x, y, h + 0.006), 0.001)
        for s in (-1, 1):
            m.box("brushed_steel", (0.003, 0.320, 0.030), (x + s * 0.1235, y, h + 0.020), 0.001)
        m.box("brushed_steel", (0.250, 0.003, 0.030), (x, y + 0.1585, h + 0.020), 0.001)
        for s in (-1, 1):
            m.cyl("brushed_steel", 0.003, 0.066, (x + s * 0.1235, y + 0.140, h + 0.033), "z", 8)
        for j in range((9, 4, 6)[k % 3]):
            dx = dice.uniform(-0.008, 0.008) if dice else 0
            m.box("canvas_white" if j % 4 else "canvas_sky", (0.210, 0.290, 0.0024), (x + dx, y - 0.006 + dx, h + 0.0088 + 0.0027 * j))


def cup(m, surface, at, pens=False):
    """A mug with its handle; or a beaker of pens."""
    x, y, z = at
    m.turned(surface, [(0.0, 0.0), (0.034, 0.0), (0.040, 0.006), (0.041, 0.094), (0.038, 0.096), (0.036, 0.092), (0.035, 0.012), (0.0, 0.010)], at, "z", 28)
    if not pens:
        m.cyl("seam", 0.0352, 0.002, (x, y, z + 0.078), "z", 24)
        m.pipe(surface, 0.005, [(x + 0.038, y, z + 0.078), (x + 0.068, y, z + 0.074), (x + 0.066, y, z + 0.030), (x + 0.039, y, z + 0.024)], 0.018, 4, 8)
        return
    for k, colour in enumerate(("pipe_red", "pipe_blue", "paint_graphite", "paint_sun", "moulded_green")):
        a = 2 * math.pi * k / 5 + 0.3
        m.cyl(colour, 0.0042, 0.150, (x + 0.016 * math.cos(a), y + 0.016 * math.sin(a), z + 0.090), "z", 8, 0.001)


def lamp(m, surface, at, deg=0.0):
    """A reading lamp on a bent arm, its light on."""
    x, y, z = at
    p = turned(at, deg)
    m.cyl(surface, 0.080, 0.016, (x, y, z + 0.008), "z", 36, 0.005)
    m.pipe("brass", 0.006, [p(0, 0, 0.012), p(0, 0.030, 0.220), p(0, -0.120, 0.385)], 0.03, 5, 10)
    c = p(0, -0.140, 0.372)
    m.turned(surface, [(0.0, 0.052), (0.022, 0.050), (0.032, 0.034), (0.066, -0.040), (0.062, -0.041), (0.028, 0.028), (0.0, 0.040)], c, "z", 32)
    m.cushion("white_lit", (0.050, 0.050, 0.050), (c[0], c[1], c[2] - 0.006), 1.0, 1.0, 16, 10)


def binders(m, at, colours, dice, high=0.315):
    """Ring binders side by side, a label on each back, one leaning."""
    x, y, z = at
    for k, colour in enumerate(colours):
        w = 0.052
        o = m.box(colour, (w - 0.003, 0.270, high), (x + w * (k + 0.5), y, z + high / 2), 0.004)
        label = m.box("canvas_white", (w * 0.62, 0.002, 0.110), (x + w * (k + 0.5), y - 0.1355, z + high * 0.66), 0.0005)
        ring = m.cyl("chrome", 0.010, 0.003, (x + w * (k + 0.5), y - 0.1355, z + 0.050), "y", 16)
        if k == len(colours) - 1:
            for part in (o, label, ring):
                m.lean(part, -9.0, "y", (x + w * k, y, z))

# Two bins in one frame, 0.90 x 1.10 x 0.40 m: the "street_bins" row of data/machines/catalog.ron. Green for what rots, with
# a leaf on it; blue for what is made into new things, with two arrows chasing each other. The benches' oak before and
# behind, their iron at the corners, a door for each. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("street_bins", size=(0.90, 1.10, 0.40))
F = -0.160                       # the front of the bins themselves, behind the oak

# The frame: four iron posts on feet, a rail below and one above, a little roof against the rain.
for x in (-0.423, 0.423):
    for y in (-0.172, 0.172):
        m.box("cast_iron", (0.030, 0.030, 1.020), (x, y, 0.516), 0.004, 1)
        m.cyl("cast_iron", 0.026, 0.010, (x, y, 0.005), "z", 12, 0.002)
    for z in (0.085, 0.770, 1.016):
        m.box("cast_iron", (0.022, 0.316, 0.022), (x, 0, z), 0.003, 1)
for y in (-0.172, 0.172):
    for z in (0.085, 0.770):
        m.box("cast_iron", (0.818, 0.020, 0.026), (0, y, z), 0.003, 1)
m.box("cast_iron", (0.022, 0.330, 0.680), (0, 0, 0.428), 0.003, 1)
ROOF = [(-0.192, 1.046), (-0.115, 1.076), (0.0, 1.088), (0.115, 1.076), (0.192, 1.046)]
m.sheet("cast_iron", [[(x, y, z) for y, z in ROOF] for x in (-0.449, 0.449)], 0.014)

for s, colour, in ((-1, "moulded_green"), (1, "paint_sky")):
    X = s * 0.209
    # The bin, as wide as its half; over it the hood with a mouth before and one behind, so that it is used from both sides.
    m.box(colour, (0.392, 0.318, 0.670), (X, 0, 0.430), 0.010, 2)
    hood = m.box(colour, (0.392, 0.318, 0.236), (X, 0, 0.902), 0.016, 2)
    m.cut(hood, (0.270, 0.500, 0.108), (X, 0, 0.930))
    m.box("dark_glass", (0.300, 0.016, 0.130), (X, 0, 0.930))
    for side in (-1, 1):
        m.box("steel", (0.290, 0.006, 0.010), (X, side * 0.160, 0.871), 0.002, 1)
        # Oak over the front and the back: five staves, a gap between them where the colour shows.
        for k in range(5):
            m.box("oak", (0.064, 0.014, 0.636), (X + (k - 2) * 0.0765, side * 0.1665, 0.428), 0.004, 1)
        m.cyl("brass", 0.011, 0.014, (X - s * 0.172, side * 0.180, 0.520), "y", 10)
        # The round plate with the picture, over the staves.
        m.cyl("petal_white", 0.078, 0.008, (X, side * 0.1775, 0.560), "y", 28)
        y = side * 0.1825
        def flat(surface, rows):
            m.sheet(surface, [[(X + side * -u, y, 0.560 + v) for u, v in row] for row in rows], 0.002)
        if s < 0:
            # A leaf on its stalk, leaning, with its middle rib.
            turn = math.radians(38)
            def at(u, v):
                return (u * math.cos(turn) - v * math.sin(turn), u * math.sin(turn) + v * math.cos(turn))
            wide = [(-0.046, 0.0008), (-0.036, 0.015), (-0.020, 0.0245), (0.000, 0.0265), (0.020, 0.021), (0.038, 0.011), (0.054, 0.0006)]
            flat("moulded_green", [[at(-w, h), at(-0.0016, h)] for h, w in [(h, max(w, 0.0018)) for h, w in wide]])
            flat("moulded_green", [[at(0.0016, h), at(w, h)] for h, w in [(h, max(w, 0.0018)) for h, w in wide]])
            flat("moulded_green", [[at(-0.0022, -0.066), at(0.0022, -0.066)], [at(-0.0016, -0.040), at(0.0016, -0.040)]])
        else:
            # Two arrows going round.
            for half in (0, math.pi):
                arc = [half + math.radians(a) for a in range(12, 132, 17)]
                flat("paint_sky", [[(0.033 * math.cos(a), 0.033 * math.sin(a)), (0.049 * math.cos(a), 0.049 * math.sin(a))] for a in arc])
                a, b = arc[-1], arc[-1] + math.radians(40)
                flat("paint_sky", [[(0.022 * math.cos(a), 0.022 * math.sin(a)), (0.060 * math.cos(a), 0.060 * math.sin(a))],
                                   [(0.0408 * math.cos(b), 0.0408 * math.sin(b)), (0.0412 * math.cos(b), 0.0412 * math.sin(b))]])

m.done()

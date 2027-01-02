# A notice board for a street corner, 1.80 x 2.20 x 0.35 m, read from both sides: the "notice_board" row of
# data/machines/catalog.ron. Two oak posts in iron shoes, a frame round a board of cork, a little roof of oak shingles.
# The cork's two faces are a surface of their own, flat and empty ("pin_board"), for whoever puts papers on them. No
# maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("notice_board", size=(1.80, 2.20, 0.35))
P = 0.790                                # a post's middle
LOW, HIGH = 0.840, 1.860                 # the board's frame, foot and top

for s in (-1, 1):
    m.box("oak", (0.092, 0.092, 2.020), (s * P, 0, 1.040), 0.008, 1)
    # An iron shoe under each, a foot before and behind it, four bolts.
    m.box("cast_iron", (0.112, 0.112, 0.160), (s * P, 0, 0.092), 0.004, 1)
    m.box("cast_iron", (0.150, 0.330, 0.014), (s * P, 0, 0.007), 0.004, 1)
    for y in (-0.120, 0.120):
        m.cyl("steel", 0.011, 0.009, (s * P, y, 0.018), "z", 6, 0.001)
        m.lean(m.box("cast_iron", (0.014, 0.120, 0.016), (s * P, y * 0.72, 0.066), 0.002, 1), -48 if y > 0 else 48)
    for z in (0.050, 0.140):
        m.cyl("steel", 0.008, 0.122, (s * P, 0, z), "x", 8, 0.001)
    # A brace from the post out to the frame, a carved knob at the roof's end.
    m.lean(m.box("oak", (0.034, 0.040, 0.300), (s * (P - 0.120), 0, LOW - 0.085), 0.004, 1), -s * 45, "y")

# The frame round the cork, a ledge under it, a rod of iron from post to post below.
for z, h in ((LOW, 0.070), (HIGH, 0.070)):
    m.box("oak", (2 * P - 0.092, 0.062, h), (0, 0, z), 0.006, 1)
for s in (-1, 1):
    m.box("oak", (0.060, 0.062, HIGH - LOW), (s * (P - 0.076), 0, (LOW + HIGH) / 2), 0.006, 1)
m.box("oak", (2 * P - 0.110, 0.022, HIGH - LOW - 0.060), (0, 0, (LOW + HIGH) / 2))
for y in (-1, 1):
    m.box("oak", (2 * P - 0.200, 0.030, 0.014), (0, y * 0.044, LOW + 0.040), 0.003, 1)
    m.face("pin_board", 1.368, 0.920, (0, y * 0.0125, LOW + 0.045 + 0.460 + 0.005), y)
m.pipe("cast_iron", 0.011, [(-P, 0, 0.420), (P, 0, 0.420)], 0.01, 1, 8)

# The roof: two rafters, and three courses of shingles on each side, a ridge over them.
TOP, EAVE, OUT = 2.176, 2.040, 0.158
slope = math.degrees(math.atan2(TOP - EAVE, OUT))
for s in (-1, 1):
    m.box("oak", (0.060, 0.240, 0.050), (s * P, 0, 2.030), 0.004, 1)
for y in (-1, 1):
    for k in range(3):
        t = (k + 0.5) / 3
        for j in range(9):
            x = -0.790 + 0.1975 * j + (0.0 if k % 2 else 0.012)
            o = m.box("oak", (0.190, 0.082, 0.011), (x, y * (OUT * (1 - t) + 0.008), EAVE + (TOP - EAVE) * t + 0.006 - 0.0015 * ((j * 5 + k * 3) % 3)), 0.002, 1)
            m.lean(o, -y * (slope - 5.0))
m.lean(m.box("cast_iron", (1.800, 0.046, 0.046), (0, 0, TOP - 0.004), 0.004, 1), 45)

m.done()

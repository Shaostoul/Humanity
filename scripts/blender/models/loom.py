# A loom, 1.20 x 1.00 x 0.80 m: the "loom" row of data/machines/catalog.ron. Two frames of ash wood, the warp from
# the back beam over the breast beam to the cloth already woven, two heddle frames, the beater with its reed, two
# treadles, a shuttle on the cloth. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("loom", size=(1.20, 1.00, 0.80))
W, D, H = 1.20, 0.80, 1.00
X = W / 2 - 0.030

# The two sides, tied by three rails.
for x in (-1, 1):
    for y, high in ((-D / 2 + 0.030, 0.640), (0.0, H), (D / 2 - 0.030, 0.680)):
        m.box("ash_wood", (0.050, 0.056, high), (x * X, y, high / 2), 0.006)
    for z in (0.110, 0.560):
        m.box("ash_wood", (0.034, D - 0.060, 0.060), (x * X, 0, z), 0.005)
m.box("ash_wood", (W - 0.110, 0.034, 0.060), (0, D / 2 - 0.030, 0.110), 0.005)
m.box("ash_wood", (W - 0.110, 0.034, 0.060), (0, -D / 2 + 0.030, 0.420), 0.005)
m.box("ash_wood", (W - 0.110, 0.050, 0.040), (0, 0.0, H - 0.030), 0.006)

# The beams: the warp's at the back, the breast beam in front, the cloth's roll under it, a ratchet on its end.
m.cyl("ash_wood", 0.030, W - 0.110, (0, D / 2 - 0.040, 0.640), "x", 36)
m.cyl("blanket", 0.046, 0.860, (0, D / 2 - 0.040, 0.640), "x", 40, 0.004)
m.cyl("ash_wood", 0.026, W - 0.110, (0, -D / 2 + 0.034, 0.640), "x", 36)
m.cyl("canvas_coral", 0.042, 0.860, (0, -D / 2 + 0.060, 0.500), "x", 40, 0.004)
m.cyl("steel", 0.040, 0.008, (X - 0.040, -D / 2 + 0.060, 0.500), "x", 24)

# The warp, thread by thread, and the cloth already woven in bands of colour.
for k in range(72):
    m.box("linen", (0.0032, 0.480, 0.0028), (-0.426 + 0.012 * k, 0.110, 0.668), 0)
y = -D / 2 + 0.040
for k, (w, c) in enumerate(((0.050, "canvas_coral"), (0.018, "petal_white"), (0.040, "canvas_sun"), (0.018, "petal_white"), (0.052, "canvas_sky"), (0.014, "petal_white"), (0.030, "canvas_mint"))):
    m.box(c, (0.864, w, 0.005), (0, y + w / 2, 0.668))
    y += w

# The two heddle frames hanging from the top rail, one a little higher, and the beater with its reed.
for k, (at, z) in enumerate(((0.060, 0.690), (0.110, 0.660))):
    for dz in (-0.110, 0.110):
        m.box("oak", (0.960, 0.014, 0.022), (0, at, z + dz), 0.003)
    for x in (-1, 1):
        m.box("oak", (0.018, 0.014, 0.240), (x * 0.470, at, z), 0.003)
        m.cyl("linen", 0.003, H - 0.050 - z - 0.110, (x * 0.300, at, (H - 0.050 + z + 0.110) / 2), "z", 8)
    for n in range(36):
        m.box("steel", (0.0022, 0.004, 0.200), (-0.420 + 0.024 * n, at, z), 0)
for z in (0.600, 0.750):
    m.box("oak", (0.980, 0.030, 0.034), (0, -0.060, z), 0.005)
for n in range(60):
    m.box("steel", (0.0025, 0.010, 0.120), (-0.4425 + 0.015 * n, -0.060, 0.675), 0)
for x in (-1, 1):
    m.box("oak", (0.024, 0.030, 0.560), (x * 0.505, -0.060, 0.480), 0.004)

# The treadles, and the shuttle with its blue yarn.
for x in (-0.120, 0.120):
    m.lean(m.box("oak", (0.080, 0.560, 0.020), (x, 0.020, 0.120), 0.005), 5.0)
m.box("oak", (0.260, 0.034, 0.018), (0.200, -0.215, 0.681), 0.008, 3)
m.cyl("canvas_sky", 0.009, 0.110, (0.200, -0.215, 0.688), "x", 16)

m.done()

# A tap to drink from in the street, 0.45 x 1.10 x 0.45 m: the "drinking_tap" row of data/machines/catalog.ron.
# An iron post with oak round it, a basin at a grown person's height with a mouthpiece to drink from and a swan's neck to
# fill a bottle under, a low basin for a child or somebody in a wheelchair, and a dog's bowl at its foot. No maker's
# design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("drinking_tap", size=(0.45, 1.10, 0.45))
PX, PY = -0.050, 0.085           # the post
LX, LY = 0.095, -0.100           # the low basin
DX, DY = -0.120, -0.125          # the dog's bowl

def basin(x, y, rim, r):
    """A round steel basin, its rim at `rim`, hollow, with a drain in it."""
    m.turned("brushed_steel", [(0.018, rim - 0.074), (r * 0.62, rim - 0.062), (r * 0.95, rim - 0.018), (r, rim - 0.004), (r - 0.004, rim),
                               (r - 0.012, rim - 0.003), (r * 0.84, rim - 0.022), (r * 0.52, rim - 0.050), (0.0, rim - 0.055)], (x, y, 0), "z", 20)
    m.cyl("steel", 0.015, 0.003, (x, y, rim - 0.053), "z", 12)

def mouth(x, y, rim):
    """A short bent mouthpiece at the basin's far edge: the water comes up out of it in a bow."""
    m.pipe("chrome", 0.007, [(x, y, rim - 0.030), (x, y, rim + 0.040), (x, y - 0.034, rim + 0.050)], 0.018, 3, 8)
    m.cyl("chrome", 0.013, 0.008, (x, y, rim + 0.004), "z", 10)

# The post: a foot bolted down, a ring where the oak begins and one where it ends, a head that opens to carry the basin.
m.turned("cast_iron", [(0.098, 0.0), (0.098, 0.012), (0.066, 0.022), (0.050, 0.060), (0.046, 0.100), (0.056, 0.108), (0.056, 0.122), (0.040, 0.130),
                       (0.040, 0.560), (0.056, 0.568), (0.056, 0.582), (0.042, 0.592), (0.040, 0.720), (0.052, 0.770), (0.078, 0.800), (0.030, 0.806)], (PX, PY, 0), "z", 18)
for k in range(4):
    a = math.radians(45 + 90 * k)
    m.cyl("steel", 0.008, 0.007, (PX + 0.082 * math.cos(a), PY + 0.082 * math.sin(a), 0.016), "z", 6, 0.001)
for k in range(8):
    # Eight staves of the benches' oak round the post.
    a = 360 / 8 * k
    m.lean(m.box("oak", (0.037, 0.014, 0.430), (PX, PY - 0.047, 0.345), 0.004, 1), a, "z", (PX, PY, 0.345))

# The high basin, its mouthpiece, the button that lets the water come, and the swan's neck over it for a bottle.
basin(PX, PY, 0.870, 0.120)
mouth(PX - 0.082, PY + 0.030, 0.870)
m.pipe("cast_iron", 0.012, [(PX + 0.030, PY + 0.126, 0.700), (PX + 0.030, PY + 0.126, 1.084), (PX + 0.030, PY + 0.010, 1.084), (PX + 0.030, PY + 0.010, 1.050)], 0.052, 4, 8)
m.pipe("cast_iron", 0.012, [(PX + 0.030, PY + 0.126, 0.702), (PX + 0.004, PY + 0.030, 0.690)], 0.010, 2, 8)
m.cyl("brass", 0.016, 0.022, (PX + 0.030, PY + 0.010, 1.046), "z", 16, 0.002)
m.ring("brass", 0.0125, 0.003, (PX + 0.030, PY + 0.126, 0.890), "z", 12, 5)
for z in (0.740, 0.510):
    m.cyl("brass", 0.019, 0.012, (PX, PY - 0.048 if z > 0.6 else PY - 0.058, z), "y", 20, 0.003)

# The low one on an arm of its own.
m.pipe("cast_iron", 0.016, [(PX + 0.020, PY - 0.020, 0.480), (LX - 0.015, LY + 0.012, 0.490), (LX, LY, 0.640)], 0.080, 5, 8)
m.turned("cast_iron", [(0.016, 0.622), (0.046, 0.640), (0.050, 0.646), (0.020, 0.648)], (LX, LY, 0), "z", 20)
basin(LX, LY, 0.708, 0.112)
mouth(LX + 0.076, LY + 0.030, 0.708)

# The dog's bowl, its water, and the thin pipe that fills it.
m.turned("cast_iron", [(0.074, 0.0), (0.086, 0.010), (0.080, 0.074), (0.086, 0.086), (0.080, 0.092), (0.072, 0.086), (0.066, 0.040), (0.0, 0.034)], (DX, DY, 0), "z", 22)
m.cyl("water", 0.069, 0.002, (DX, DY, 0.066), "z", 22)
m.pipe("chrome", 0.006, [(PX - 0.020, PY - 0.046, 0.170), (DX + 0.020, DY + 0.060, 0.176), (DX + 0.012, DY + 0.036, 0.112)], 0.030, 3, 8)

# What it is, without a word: a drop on a blue plate, over the upper button.
Z = 0.655
m.cyl("paint_sky", 0.030, 0.008, (PX, PY - 0.044, Z), "y", 28, 0.002)
drop = [(0.0, 0.021), (0.0045, 0.010), (0.010, 0.000), (0.0115, -0.007), (0.009, -0.014), (0.004, -0.018), (0.0, -0.019)]
m.sheet("petal_white", [[(PX - w, PY - 0.0488, Z + h), (PX + w, PY - 0.0488, Z + h)] for w, h in [(max(w, 0.0002), h) for w, h in drop]], 0.002)

m.done()

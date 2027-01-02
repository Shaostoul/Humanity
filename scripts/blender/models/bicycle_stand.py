# A stand for six bicycles with four in it, 3.48 x 1.04 x 1.76 m: the "bicycle_stand" row of data/machines/catalog.ron.
# Six low iron hoops on two rails; a town bicycle with a basket, a plain one, a child's, and a carrier's bicycle with an oak
# crate over its small front wheel. Two places are free. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from mathutils import Matrix, Vector
from hos_model import Model

m = Model("bicycle_stand", size=(3.48, 1.04, 1.76))
PLACES = [-1.450 + 0.580 * k for k in range(6)]

for y in (-0.330, 0.330):
    m.box("cast_iron", (3.060, 0.060, 0.012), (0, y, 0.006), 0.003, 1)
for x in PLACES:
    m.pipe("cast_iron", 0.019, [(x, -0.330, 0.010), (x, -0.330, 0.560), (x, 0.330, 0.560), (x, 0.330, 0.010)], 0.140, 3, 8)

def tube(surface, r, a, b, verts=6, r2=None):
    """A straight tube from `a` to `b`."""
    a, b = Vector(a), Vector(b)
    o = m.cyl(surface, r, (b - a).length, (0, 0, 0), "z", verts, 0.0, r2)
    o.data.transform(Matrix.Translation((a + b) / 2) @ (b - a).to_track_quat("Z", "Y").to_matrix().to_4x4())
    return o

def wheel(x, r, guard):
    """A wheel in the bicycle's own plane (x ahead, z up): tyre, rim, ten spokes, hub, and a guard over it."""
    m.ring("rubber", r - 0.017, 0.017, (x, 0, r), "y", 20, 5)
    m.ring("steel", r - 0.036, 0.008, (x, 0, r), "y", 20, 3)
    m.cyl("steel", 0.017, 0.072, (x, 0, r), "y", 6)
    for k in range(10):
        a = 2 * math.pi * k / 10 + 0.13
        s = 0.018 if k % 2 else -0.018
        tube("steel", 0.0013, (x + 0.015 * math.cos(a), s, r + 0.015 * math.sin(a)), (x + (r - 0.040) * math.cos(a), 0, r + (r - 0.040) * math.sin(a)), 3)
    if guard:
        arc = [math.radians(a) for a in range(20, 181, 20)]
        m.sheet(guard, [[(x + (r + 0.014) * math.cos(a), y, r + (r + 0.014) * math.sin(a)) for y in (-0.024, 0.024)] for a in arc], 0.003)

def bicycle(place, colour, out, r=0.335, front=None, low=False, reach=1.05, size=1.0, more=None):
    """One bicycle beside the hoop `place`, leaning on it: `out` stands it the other way round, `front` is a smaller front wheel,
    `low` a frame one steps through, `size` a smaller bicycle in all."""
    first = len(m.parts)
    fr = front or r
    R, H = (-reach / 2, 0, r), (reach / 2, 0, fr)          # the two hubs
    K = (-0.055, 0, 0.285)                                 # where the pedals turn
    S = (-0.215, 0, 0.760)                                 # the top of the frame under the saddle
    T, L = (reach / 2 - 0.170, 0, 0.850), (reach / 2 - 0.130, 0, 0.690 if not front else 0.640)  # the head, top and foot
    wheel(R[0], r, colour if more != "plain" else None)
    wheel(H[0], fr, colour if more != "plain" else None)
    t = 0.014
    tube(colour, t, K, S, 8)
    tube(colour, t + 0.003, K, L, 8)
    if low:
        tube(colour, t, (-0.120, 0, 0.475), (L[0] + 0.004, 0, L[2] + 0.060), 8)
    else:
        tube(colour, t, (S[0], 0, S[2] - 0.030), (T[0], 0, T[2] - 0.040), 8)
    tube(colour, 0.019, L, T, 8)
    for s in (-0.040, 0.040):
        tube(colour, 0.008, (K[0], s * 0.6, K[2]), (R[0], s, R[2]))
        tube(colour, 0.007, (S[0], s * 0.3, S[2] - 0.040), (R[0], s, R[2]))
        tube("steel", 0.010, (L[0] + 0.004, s, L[2] - 0.030), (H[0], s, H[2]), 6, 0.006)
    tube("steel", 0.013, (L[0], -0.045, L[2] - 0.024), (L[0], 0.045, L[2] - 0.024), 6)
    # Saddle, handlebar with its grips, a bell, a lamp before and a red one behind.
    tube("steel", 0.012, S, (S[0] - 0.030, 0, 0.880), 8)
    m.cushion("rubber", (0.250, 0.165, 0.065), (S[0] - 0.045, 0, 0.905), 0.5, 0.75, 10, 5)
    top = (T[0] - 0.012, 0, 0.985)
    tube("steel", 0.012, T, top, 8)
    m.pipe("steel", 0.0105, [(top[0] - 0.150, -0.265, 1.000), (top[0] + 0.030, -0.190, 1.005), (top[0] + 0.010, 0, top[2]),
                             (top[0] + 0.030, 0.190, 1.005), (top[0] - 0.150, 0.265, 1.000)], 0.090, 2, 8)
    for s in (-1, 1):
        tube("rubber", 0.016, (top[0] - 0.172, s * 0.274, 1.000), (top[0] - 0.060, s * 0.228, 1.003), 8)
    m.cyl("brass", 0.022, 0.016, (top[0] + 0.018, 0.120, 1.016), "z", 10, 0.0, 0.012)
    m.cyl("steel", 0.028, 0.050, (T[0] + 0.050, 0, T[2] + 0.010), "x", 10)
    m.cyl("milk_glass", 0.025, 0.006, (T[0] + 0.077, 0, T[2] + 0.010), "x", 10)
    m.box("pipe_red", (0.014, 0.040, 0.026), (R[0] - r * 0.72, 0, r * 1.80))
    # Chain ring, chain in its case, cranks and pedals.
    m.cyl("steel", 0.085, 0.006, (K[0], -0.036, K[2]), "y", 16)
    m.lean(m.box(colour if more != "plain" else "steel", (abs(K[0] - R[0]) + 0.060, 0.012, 0.070 if more != "plain" else 0.016),
                 ((K[0] + R[0]) / 2, -0.044, (K[2] + R[2]) / 2 + 0.004), 0.004, 1), math.degrees(math.atan2(r - K[2], K[0] - R[0])))
    tube("steel", 0.009, (K[0], -0.062, K[2]), (K[0] + 0.150, -0.066, K[2] - 0.070))
    tube("steel", 0.009, (K[0], 0.050, K[2]), (K[0] - 0.150, 0.054, K[2] + 0.070))
    m.box("rubber", (0.085, 0.085, 0.022), (K[0] + 0.150, -0.112, K[2] - 0.070))
    m.box("rubber", (0.085, 0.085, 0.022), (K[0] - 0.150, 0.100, K[2] + 0.070))
    if more in ("basket", "crate"):
        # A carrier behind: two rails and four bars.
        for s in (-0.055, 0.055):
            tube("steel", 0.006, (R[0] - 0.190, s, 2 * r + 0.055), (R[0] + 0.210, s, 2 * r + 0.055))
            tube("steel", 0.005, (R[0] - 0.090, s, 2 * r + 0.055), (R[0], s, r))
        for k in range(4):
            tube("steel", 0.005, (R[0] - 0.180 + 0.115 * k, -0.058, 2 * r + 0.055), (R[0] - 0.180 + 0.115 * k, 0.058, 2 * r + 0.055))
    if more == "basket":
        # A wicker basket at the handlebar: staves of ash between four hoops, open above.
        bx, w, d = T[0] + 0.215, 0.330, 0.230
        for k, z in enumerate((0.735, 0.800, 0.865, 0.930)):
            g = 0.86 + 0.045 * k
            for s in (-1, 1):
                m.box("ash_wood", (d * g, 0.007, 0.040), (bx, s * w * g / 2, z), 0.0)
                m.box("ash_wood", (0.007, w * g, 0.040), (bx + s * d * g / 2, 0, z), 0.0)
        m.box("ash_wood", (d * 0.86, w * 0.86, 0.008), (bx, 0, 0.716), 0.0)
    if more == "crate":
        # An oak crate over the small front wheel, on two iron arms.
        bx, z0 = H[0] - 0.010, 2 * fr + 0.050
        for s in (-1, 1):
            tube("cast_iron", 0.009, (bx - 0.180, s * 0.120, z0), (bx + 0.190, s * 0.120, z0))
            tube("cast_iron", 0.008, (bx + 0.100, s * 0.120, z0), (H[0], s * 0.046, H[2]))
            for k in range(3):
                m.box("oak", (0.430, 0.014, 0.074), (bx, s * 0.222, z0 + 0.060 + 0.088 * k))
                m.box("oak", (0.014, 0.430, 0.074), (bx + s * 0.208, 0, z0 + 0.060 + 0.088 * k))
        m.box("oak", (0.420, 0.440, 0.014), (bx, 0, z0 + 0.016))
        for x, y, c in ((-0.10, -0.09, "apple_red"), (0.02, -0.10, "apple_red"), (-0.03, 0.05, "orange_peel"), (0.09, 0.12, "orange_peel")):
            m.cushion(c, (0.095, 0.095, 0.090), (bx + x, y, z0 + 0.070), 0.9, 0.9, 9, 5)
    # Into the stand: smaller if it is, leaning a little on its hoop, its length along y.
    side = 1 if out else -1
    at = (Matrix.Translation((place + 0.062, 0, 0)) @ Matrix.Rotation(math.radians(-3.5), 4, "Y") @ Matrix.Rotation(math.radians(90 * side), 4, "Z") @ Matrix.Scale(size, 4))
    for p in m.parts[first:]:
        p.data.transform(at)

bicycle(PLACES[0], "paint_sky", False, low=True, more="basket")
bicycle(PLACES[1], "paint_graphite", True, more="plain", reach=1.02)
bicycle(PLACES[3], "paint_sun", False, r=0.300, reach=0.98, size=0.74, low=True)
bicycle(PLACES[5], "moulded_green", True, front=0.235, reach=1.06, more="crate")

m.done()

# A hospital bed, 2.283 x 0.885 x 1.007 m: the "hospital_bed" row of data/machines/catalog.ron, for who has not
# downloaded the finer one (data/models/packs.ron). A frame on four wheels with their brakes, the lift's crossed
# arms, a mattress with the head end raised, rails, head and foot boards. No maker's design, name or mark.
# docs/design/blender-models.md
import math, os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("hospital_bed", size=(2.283, 0.885, 1.007))
W, D = 2.283, 1.007

# The wheels: a fork, a grey tyre, a red pedal for the brake.
for x in (-0.850, 0.850):
    for y in (-0.330, 0.330):
        m.cyl("rubber", 0.062, 0.030, (x, y, 0.062), "y", 36, 0.006)
        m.cyl("abs_white", 0.040, 0.034, (x, y, 0.062), "y", 28, 0.004)
        m.box("paint_light", (0.050, 0.048, 0.070), (x, y, 0.135), 0.008)
        m.box("paint_coral", (0.070, 0.030, 0.012), (x + (0.060 if x > 0 else -0.060), y, 0.118), 0.004)

# The lower frame, the lift's crossed arms, the upper frame.
for y in (-0.330, 0.330):
    m.box("paint_light", (1.800, 0.046, 0.046), (0, y, 0.190), 0.006)
    m.box("paint_light", (1.980, 0.040, 0.050), (0, y, 0.455), 0.006)
for x in (-0.850, 0.850):
    m.box("paint_light", (0.046, 0.660, 0.046), (x, 0, 0.190), 0.006)
for s in (-1, 1):
    for y in (-0.240, 0.240):
        m.lean(m.box("steel", (0.900, 0.022, 0.040), (0, y * (1.0 if s > 0 else 0.86), 0.322), 0.004), s * 15.5, "y")
m.box("abs_grey", (0.300, 0.160, 0.110), (-0.560, 0, 0.250), 0.014, 3)

# The bed's floor and its mattress: the head end (left) raised, the sheet and a folded cover.
m.box("abs_white", (1.300, 0.800, 0.024), (0.330, 0, 0.492), 0.006)
m.lean(m.box("abs_white", (0.700, 0.800, 0.024), (-0.655, 0, 0.560), 0.006), 11.0, "y")
m.box("linen", (1.330, 0.820, 0.130), (0.340, 0, 0.566), 0.040, 4)
m.lean(m.box("linen", (0.740, 0.820, 0.130), (-0.650, 0, 0.632), 0.040, 4), 11.0, "y")
m.box("canvas_mint", (0.900, 0.842, 0.060), (0.440, 0, 0.614), 0.024, 4)
m.box("linen", (0.150, 0.846, 0.058), (-0.060, 0, 0.620), 0.022, 4)
m.lean(m.cushion("linen", (0.360, 0.560, 0.110), (-0.800, 0, 0.752), 0.75, 0.32, 32, 12), 11.0, "y")

# The boards at the head and the foot, a card for who lies here on the foot's.
m.box("abs_white", (0.034, 0.900, 0.440), (-W / 2 + 0.040, 0, 0.665), 0.016, 4)
m.box("paint_sky", (0.040, 0.700, 0.030), (-W / 2 + 0.040, 0, 0.800), 0.004)
m.box("abs_white", (0.034, 0.900, 0.330), (W / 2 - 0.040, 0, 0.600), 0.016, 4)
m.box("petal_white", (0.006, 0.210, 0.150), (W / 2 - 0.0215, 0, 0.610), 0.002)
for k in range(4):
    m.box("seam", (0.003, 0.160 - 0.030 * (k % 2), 0.007), (W / 2 - 0.0185, 0, 0.655 - 0.030 * k))
for x in (-1, 1):
    for y in (-1, 1):
        m.cyl("rubber", 0.026, 0.034, (x * (W / 2 - 0.040), y * 0.420, 0.452), "z", 24, 0.005)
        # What carries each board: an arm out of the upper frame, and a post up its inner side.
        m.box("paint_light", (0.150, 0.040, 0.046), (x * (W / 2 - 0.100), y * 0.330, 0.462), 0.006)
        m.box("paint_light", (0.022, 0.040, 0.290), (x * (W / 2 - 0.066), y * 0.330, 0.600), 0.005)

# The side rails, two a side, down to the frame.
for y in (-1, 1):
    for x in (-0.560, 0.420):
        for z in (0.690, 0.790):
            m.cyl("abs_white", 0.012, 0.620, (x, y * (D / 2 - 0.030), z), "x", 16)
        for dx in (-0.310, 0.0, 0.310):
            m.cyl("abs_white", 0.012, 0.330, (x + dx, y * (D / 2 - 0.030), 0.625), "z", 16)
        m.box("abs_grey", (0.130, 0.030, 0.050), (x, y * (D / 2 - 0.018), 0.470), 0.006)

m.done()

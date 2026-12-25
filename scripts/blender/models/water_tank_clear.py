# The water tank you can look into (docs/design/clear-pipes-and-tanks.md), drawn in place of water_tank.py's when
# Settings > Graphics > Clear pipes and tanks is on: the same tank, 1.80 m across and 2.20 m tall, with a clear
# wall. The game draws the water, as high as the tank is full (data/homes/clear_vessels.ron holds the same
# INSIDE, FLOOR, FULL and TOP). Solid are its foot, its shoulder with the dome and lid, two steel hoops, four
# rods, the pipe in, the tap, and a scale with a mark for every 500 liters, a dot for every 1,000 and a red line
# where it is full. No maker's design, name or mark. docs/design/blender-models.md
import math, os, sys
from mathutils import Matrix
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("water_tank_clear", size=(1.80, 2.20, 1.80))
R, WALL_IN = 0.865, 0.852                             # the wall, outside and inside
INSIDE, FLOOR, FULL, TOP = 0.850, 0.060, 1.690, 1.822  # the water: how wide, from where, full, the wall's top
LITERS = 3700
PER_500 = (FULL - FLOOR) * 500 / LITERS  # how much higher each 500 liters stands


def round_to(part, degrees):
    """Carry a part made at the front round the tank, to the right (seen from the front) by `degrees`."""
    part.data.transform(Matrix.Rotation(math.radians(degrees), 4, "Z"))


# The wall: its outside and its inside, the ends of both hidden in the foot and the shoulder.
m.turned("clear_glass", [(R, FLOOR - 0.012), (R, TOP + 0.010), (WALL_IN, TOP + 0.010), (WALL_IN, FLOOR - 0.012)], seg=96)

# The foot, white inside, and the shoulder with its shallow dome, a soft seal where the wall meets each.
m.turned("tank_blue", [(0.0, 0.0), (R - 0.030, 0.0), (R + 0.018, 0.010), (R + 0.024, 0.020), (R + 0.024, FLOOR - 0.006), (R + 0.018, FLOOR), (WALL_IN, FLOOR), (WALL_IN, FLOOR - 0.014), (0.0, FLOOR - 0.014)], seg=96)
m.cyl("abs_white", WALL_IN, 0.012, (0, 0, FLOOR - 0.006), "z", 96)
m.turned("tank_blue", [(0.0, TOP), (R + 0.018, TOP), (R + 0.024, TOP + 0.006), (R + 0.024, TOP + 0.034), (R + 0.014, TOP + 0.044),
                       (R - 0.018, 1.880), (R - 0.075, 1.930), (0.600, 2.010), (0.330, 2.066), (0.262, 2.075), (0.262, 2.110), (0.0, 2.110)], seg=96)
for z in (FLOOR + 0.002, TOP - 0.002):
    m.ring("rubber", R + 0.004, 0.0055, (0, 0, z), "z", 96, 8)

# Two hoops round the wall, halfway between two marks so they hide none, each drawn tight by a bolt through
# its clasp on the right.
HOOPS = (FLOOR + 2.5 * PER_500, FLOOR + 5.5 * PER_500)
CLASP = 70
for z in HOOPS:
    m.ring("brushed_steel", R + 0.0055, 0.005, (0, 0, z), "z", 96, 10, flat=4.0)
    for x in (-0.024, 0.024):
        round_to(m.box("brushed_steel", (0.012, 0.024, 0.038), (x, -R - 0.018, z), 0.003), CLASP)
    round_to(m.cyl("steel", 0.006, 0.086, (0, -R - 0.020, z), "x", 16), CLASP)
    for x in (-0.038, 0.038):
        round_to(m.cyl("steel", 0.011, 0.010, (x, -R - 0.020, z), "x", 6, 0.001), CLASP)

# Four rods from the foot to the shoulder, outside the hoops, a nut at each end.
for degrees in (45, 135, 225, 315):
    y = -(R + 0.022)
    round_to(m.cyl("brushed_steel", 0.010, TOP + 0.050, (0, y, (TOP + 0.050) / 2 + 0.010), "z", 16), degrees)
    for z, tall in ((FLOOR / 2, FLOOR - 0.012), (TOP + 0.020, 0.036)):
        round_to(m.cyl("tank_blue", 0.012, tall, (0, y, z), "z", 24, 0.002), degrees)
    for z in (FLOOR + 0.006, TOP + 0.046):
        round_to(m.cyl("steel", 0.012, 0.014, (0, y, z), "z", 6, 0.002), degrees)

# The lid with its grips, and the vent beside it.
m.cyl("paint_graphite", 0.285, 0.050, (0, 0, 2.130), "z", 64, 0.010)
m.cyl("paint_graphite", 0.200, 0.045, (0, 0, 2.170), "z", 48, 0.012)
for k in range(12):
    a = math.radians(30 * k)
    m.box("paint_graphite", (0.024, 0.024, 0.040), (0.286 * math.cos(a), 0.286 * math.sin(a), 2.130), 0.005)
m.cyl("paint_graphite", 0.030, 0.090, (0.480, 0.150, 2.060), "z", 24, 0.004)
m.cyl("paint_graphite", 0.045, 0.028, (0.480, 0.150, 2.110), "z", 24, 0.008)

# Water in, high on the right: a pipe comes down to its collar (the row's port) and turns in through the wall.
# The tap, low in front, on a brass flange with its lever; the pipe out leaves by it.
m.cyl("paint_graphite", 0.052, 0.062, (0.40, -0.768, 1.725), "y", 32, 0.004)
m.pipe("brushed_steel", 0.018, [(0.40, -0.745, 1.725), (0.40, -0.868, 1.725), (0.40, -0.868, 1.764)], 0.022, 10, 16)
m.cyl("brass", 0.024, 0.020, (0.40, -0.868, 1.756), "z", 6, 0.002)
m.cyl("brass", 0.045, 0.030, (0, -R - 0.004, 0.110), "y", 6, 0.003)
m.cyl("brass", 0.022, 0.044, (0, -R - 0.014, 0.110), "y", 24, 0.002)
m.box("pipe_red", (0.090, 0.010, 0.016), (0.050, -R - 0.020, 0.143), 0.004)

# How full: read the water against this scale. A long mark with its dots for each 1,000 liters, a short one for
# each 500 between, and the red line it is filled to.
SCALE = -22
round_to(m.box("abs_white", (0.100, 0.003, TOP - FLOOR - 0.020), (0, -R - 0.0035, (FLOOR + TOP) / 2)), SCALE)
for k in range(1, LITERS // 500 + 1):
    z, whole = FLOOR + k * PER_500, k % 2 == 0
    round_to(m.box("seam", (0.084 if whole else 0.046, 0.002, 0.006), (0 if whole else 0.019, -R - 0.0055, z)), SCALE)
    for dot in range(k // 2 if whole else 0):
        round_to(m.cyl("seam", 0.0055, 0.002, (-0.036 + 0.017 * dot, -R - 0.0055, z - 0.018), "y", 16), SCALE)
round_to(m.box("pipe_red", (0.100, 0.002, 0.008), (0, -R - 0.0055, FULL)), SCALE)

m.done()

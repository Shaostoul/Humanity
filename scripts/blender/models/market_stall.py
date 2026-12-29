# A stall for what the gardens grew, 2.40 x 2.54 x 1.58 m: the "market_stall" row of data/machines/catalog.ron. An
# oak frame, a board to set things on with crates of apples, oranges, greens and loaves tipped to the front, and a
# striped cloth over it. No maker's design, name or mark. docs/design/blender-models.md
import math, os, random, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model

m = Model("market_stall", size=(2.40, 2.54, 1.58))
dice = random.Random(5)
F, B = -0.500, 0.740  # the posts, before and behind
BOARD = 0.879  # its top

for x in (-1.120, 1.120):
    m.box("oak", (0.060, 0.060, 2.190), (x, F, 1.095), 0.005)
    m.box("oak", (0.060, 0.060, 2.500), (x, B, 1.250), 0.005)
    m.box("oak", (0.044, B - F, 0.070), (x, (F + B) / 2, 0.810), 0.004)
    m.lean(m.box("oak", (0.040, 1.270, 0.050), (x, (F + B) / 2, 2.294), 0.004), 12.4)
for y, z in ((F, 2.175), (B, 2.475), (B, 0.810), (F, 0.180)):
    m.box("oak", (2.180, 0.040, 0.070), (0, y, z), 0.004)

# The board, its front hung with painted boards, a shelf behind them.
m.box("oak", (2.300, 1.060, 0.034), (0, -0.040, 0.862), 0.006)
for k in range(11):
    m.box("paint_sun" if k % 2 else "canvas_white", (0.196, 0.018, 0.620), (-1.000 + 0.200 * k, F - 0.034, 0.525), 0.003)
m.box("oak", (2.180, 0.700, 0.024), (0, 0.120, 0.225), 0.004)

# The cloth: twelve stripes from the back's rail to the front, a flap in scallops at its hem.
def cloth(x, t):
    """A spot of the cloth: `t` from the back (0) to the hem (1)."""
    return (x, 0.785 - 1.570 * t, 2.535 - 0.330 * t - 0.050 * math.sin(math.pi * t))
for k in range(12):
    x0, x1 = -1.200 + 0.200 * k, -1.000 + 0.200 * k
    key = "canvas_white" if k % 2 else "canvas_coral"
    m.sheet(key, [[cloth(x0, t / 6), cloth(x1, t / 6)] for t in range(7)], 0.004)
    hem = [(x0 + 0.025 * i, -0.785, 2.205) for i in range(9)]
    m.sheet(key, [hem, [(x, y - 0.006, 2.205 - 0.090 - 0.050 * math.sin(math.pi * i / 8)) for i, (x, y, z) in enumerate(hem)]], 0.004)

APPLE = [(0.0, 0.0), (0.018, 0.001), (0.034, 0.018), (0.036, 0.036), (0.026, 0.058), (0.0, 0.058)]
ORANGE = [(0.0, 0.0), (0.020, 0.003), (0.037, 0.022), (0.038, 0.042), (0.024, 0.066), (0.0, 0.074)]
GREENS = [(0.0, 0.0), (0.040, 0.004), (0.086, 0.030), (0.100, 0.060), (0.080, 0.052), (0.074, 0.078), (0.052, 0.076), (0.034, 0.102), (0.0, 0.108)]

def crate(x, wide, fill):
    """A shallow crate on the board, tipped to the front, and what `fill` sets in it."""
    made = []
    def add(o):
        made.append(o)
    deep, low = 0.440, BOARD + 0.004
    add(m.box("oak", (wide, deep, 0.010), (x, -0.300, low + 0.005)))
    m.box("oak", (wide - 0.040, 0.024, 0.100), (x, -0.120, BOARD + 0.050), 0.003)
    for s in (-1, 1):
        add(m.box("oak", (wide, 0.012, 0.084), (x, -0.300 + s * (deep / 2 - 0.006), low + 0.042), 0.002))
        add(m.box("oak", (0.012, deep, 0.084), (x + s * (wide / 2 - 0.006), -0.300, low + 0.042), 0.002))
    fill(x, wide, low + 0.010, add)
    # The crate and what is in it lean as one, about the board under its front edge.
    for o in made:
        m.lean(o, 16.0, "x", (x, -0.300 - deep / 2, low))

def round_things(key, shape, r, rows, across):
    def fill(x, wide, z, add):
        for j in range(rows):
            for i in range(across):
                add(m.turned(key, shape, (x + (i - (across - 1) / 2) * r * 2.04 + dice.uniform(-0.003, 0.003),
                                          -0.300 + (j - (rows - 1) / 2) * r * 2.04, z + dice.uniform(0.0, 0.010)), "z", 12))
    return fill

def loaves(x, wide, z, add):
    for i in range(4):
        add(m.cushion("bread_crust", (0.105, 0.300, 0.090), (x + (i - 1.5) * 0.114, -0.300, z + 0.045), 0.7, 0.6, 16, 8))

crate(-0.840, 0.480, round_things("apple_red", APPLE, 0.036, 5, 6))
crate(-0.330, 0.480, round_things("orange_peel", ORANGE, 0.038, 5, 5))
crate(0.190, 0.500, round_things("leaf_green", GREENS, 0.090, 2, 2))
crate(0.720, 0.500, loaves)

m.done()

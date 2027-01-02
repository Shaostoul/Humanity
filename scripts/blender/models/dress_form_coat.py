# A tailor's dummy in a coat and a scarf, 0.60 x 1.56 x 0.50 m: the "dress_form_coat" row of data/machines/catalog.ron. No
# maker's design, name or mark, and nobody's figure. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from tailoring import BODY, dummy, over, tube

m = Model("dress_form_coat", size=(0.60, 1.56, 0.50))
dummy(m)
# The coat hangs straight from the chest, buttoned down its front.
over(m, "cloth_moss", [(z, w, d, y, 0.0) for z, w, d, y in BODY[1:6]] + [(1.110, 0.150, 0.118, 0.014, 0.0), (0.940, 0.178, 0.140, 0.008, 0.012), (0.760, 0.194, 0.156, 0.006, 0.022), (0.600, 0.206, 0.168, 0.004, 0.030)], 0.014, 0.008, 64, 7)
front = [(1.370, -0.112), (1.260, -0.164), (1.110, -0.151), (0.940, -0.166), (0.760, -0.182), (0.604, -0.194)]
m.sheet("cloth_moss", [[(0.012, y - 0.006, z), (0.062, y - 0.002, z)] for z, y in front], 0.006)
for z, y in ((1.230, -0.170), (1.110, -0.161), (0.990, -0.170), (0.870, -0.181)):
    m.cyl("oak", 0.013, 0.006, (0.036, y - 0.004, z), "y", 20, 0.002)
for s in (-1, 1):
    # An empty sleeve, a cuff, a pocket with its flap, a lapel.
    tube(m, "cloth_moss", [(s * 0.176, 0.0, 1.392, 0.052, 0.020, 0), (s * 0.204, 0.0, 1.340, 0.066, 0.040, 0), (s * 0.232, -0.006, 1.160, 0.058, 0.044, 0), (s * 0.248, -0.018, 0.960, 0.052, 0.040, 0), (s * 0.252, -0.030, 0.800, 0.048, 0.037, 0)], 0.007, 24)
    tube(m, "cloth_navy", [(s * 0.252, -0.026, 0.850, 0.053, 0.041, 0), (s * 0.252, -0.031, 0.796, 0.052, 0.040, 0)], 0.006, 24)
    m.lean(m.box("cloth_moss", (0.120, 0.008, 0.050), (s * 0.118, -0.142, 0.880), 0.003), s * 24, "z")
    m.sheet("cloth_navy", [[(s * 0.040, -0.092, 1.452), (s * 0.086, -0.074, 1.440)], [(s * 0.030, -0.138, 1.376), (s * 0.104, -0.110, 1.372)], [(s * 0.016, -0.166, 1.300), (s * 0.050, -0.160, 1.290)]], 0.006)
# The scarf: twice round the neck, one end down the front.
m.ring("canvas_sun", 0.074, 0.026, (0, -0.004, 1.470), "z", 40, 12, 0.9)
m.ring("canvas_sun", 0.070, 0.022, (0, -0.008, 1.506), "z", 40, 12, 0.9)
m.sheet("canvas_sun", [[(-0.010 - 0.004 * k + e * (0.034 + 0.003 * k), y, z) for e in (-1, 0, 1)] for k, (z, y) in enumerate(((1.476, -0.096), (1.420, -0.126), (1.330, -0.174), (1.220, -0.188), (1.120, -0.180)))], 0.009)
m.sheet("cloth_wine", [[(-0.026 + e * 0.048, -0.1885 + 0.004, z) for e in (-1, 1)] for z in (1.180, 1.150)], 0.014)
m.done()

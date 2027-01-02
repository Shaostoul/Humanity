# A shop's table of folded clothes, 1.50 x 1.02 x 0.86 m: the "clothes_table" row of data/machines/catalog.ron. Stacks of
# jumpers, shirts and trousers in two rows, a shelf of blankets below. No maker's design, name or mark. docs/design/blender-models.md
import os, sys
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
from hos_model import Model
from tailoring import folded

m = Model("clothes_table", size=(1.50, 1.02, 0.86))
TOP = 0.780

m.box("oak", (1.500, 0.860, 0.036), (0, 0, TOP - 0.018), 0.006)
for sx in (-1, 1):
    m.box("ash_wood", (0.040, 0.700, 0.060), (sx * 0.690, 0, TOP - 0.068), 0.004)
    for sy in (-1, 1):
        m.box("ash_wood", (0.056, 0.056, TOP - 0.036), (sx * 0.690, sy * 0.370, (TOP - 0.036) / 2), 0.006)
for sy in (-1, 1):
    m.box("ash_wood", (1.324, 0.030, 0.060), (0, sy * 0.370, TOP - 0.068), 0.004)
m.box("ash_wood", (1.330, 0.700, 0.022), (0, 0, 0.190), 0.004)

STACKS = [
    (-0.560, "canvas_sun canvas_sun cloth_wine cloth_wine cloth_wine"), (-0.190, "cloth_navy cloth_navy canvas_sky canvas_sky"),
    (0.190, "cloth_moss cloth_moss cloth_moss canvas_mint linen linen"), (0.560, "canvas_coral canvas_coral canvas_white"),
]
for k, (x, colours) in enumerate(STACKS):
    folded(m, x, -0.215, TOP, (0.300, 0.340), colours.split())
for x, colours in ((-0.560, "cloth_denim cloth_denim cloth_denim cloth_denim"), (-0.190, "linen linen canvas_white canvas_white canvas_white"), (0.190, "cloth_denim cloth_denim cloth_navy"), (0.560, "cloth_moss canvas_sun canvas_sun canvas_coral")):
    folded(m, x, 0.200, TOP, (0.300, 0.330), colours.split())
for x, colours in ((-0.420, "blanket quilt blanket"), (0.020, "quilt quilt"), (0.450, "cloth_wine blanket cloth_moss")):
    folded(m, x, 0, 0.201, (0.380, 0.560), colours.split(), 0.062)

m.done()

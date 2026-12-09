# Materials the 2026-12-08 item sets needed: sources for every column (read 2026-12-08)

**Research date: 2026-12-08** (Pacific). The kitchen, weapons and armor sets
(`kitchen.md`, `weapons.md`, `armor-and-shields.md` beside this file) filed a number of rows under a
stand-in material because `data/materials.csv` lacked the real one. This pass added the eighteen rows
below (each block in the CSV carries a `# Added 2026-12-08` line pointing here), moved the item rows
onto them, and recomputed `volume_l` only where the set's own convention derives it from density.

How each source was used, as in the other notes: **read** = the page or PDF itself was fetched and read
that day; **search** = the fact came from that day's web search results, which quote the page, without
the page being opened; **est.** = no source gave the figure; the reasoning is stated.

## What the columns mean here

The columns follow `schemas/material.toml` and the rows already in the file:

- `density_kg_m3`: air-dry (about 12% moisture) for woods; the bulk material for the rest.
- `tensile_strength_mpa`: for woods the file's existing rows hold the **modulus of rupture** (bending
  strength): oak 100, ash 100, maple 110. The new woods do the same, so they compare with their
  neighbours.
- `thermal_conductivity` (W/m K): for woods, computed from specific gravity with the Wood Handbook's
  relation (USDA Forest Products Laboratory, FPL-GTR-190, chapter 4, equation 4-15):
  k = G(B + C M) + A with A = 0.01864, B = 0.1941, C = 0.004064 and M = 12 (% moisture). The constants
  were checked against the chemics library's code, which cites the equation (**read**,
  https://chemics.readthedocs.io/en/latest/_modules/chemics/wood.html). G is the specific gravity at 12%
  moisture (air-dry density over 1.12 where only a density was given).
- `hardness` (0 to 10, "Mohs-inspired") and `flexibility` (0 to 1) are the game's own scales. For woods
  the hardness steps with Janka hardness against the existing rows (oak 4.0 at about 1,290 lbf, ash 4.0
  at 1,320); for minerals and coatings it follows the Mohs number. Both are **est.** placements on those
  scales; the Janka or Mohs figure they rest on is cited.
- `cost_per_kg` is game credits, a balance figure, not a price: **est.** throughout, set beside the
  neighbouring rows (oak and ash 4, steel 3, kevlar 40).

## Woods

Five woods come from the Wood Database (Eric Meier), each page **read**: dried weight, Janka hardness,
modulus of rupture and specific gravity.

| id | species | density | MOR (tensile column) | Janka | k | page |
|---|---|---|---|---|---|---|
| `yew` | European yew, *Taxus baccata* | 675 | 96.8 MPa (97) | 1,520 lbf | 0.18 (G 0.67) | https://www.wood-database.com/yew/ |
| `hickory` | shagbark hickory, *Carya ovata* | 800 | 139.3 MPa (139) | 1,880 lbf | 0.21 (G 0.80) | https://www.wood-database.com/shagbark-hickory/ |
| `poplar` | black poplar, *Populus nigra* | 385 | 63.7 MPa (64) | 460 lbf | 0.11 (G 0.39) | https://www.wood-database.com/black-poplar/ |
| `linden` | European lime, *Tilia x europaea* | 535 | 85.4 MPa (85) | 700 lbf | 0.15 (G 0.53) | https://www.wood-database.com/european-lime/ |
| `willow` | white willow, *Salix alba* | 400 | 56.2 MPa (56) | 570 lbf | 0.12 (G 0.40) | https://www.wood-database.com/white-willow/ |

American basswood (415 kg/m3) and black willow (415) were read too and not chosen: the rows are
European and ancient-Mediterranean pieces.

- **`cornel`** (Cornelian cherry, *Cornus mas*): 947 kg/m3 air-dry, 904 oven-dry, bending strength
  978.737 kgf/cm2 (96 MPa), from Sancak, S. (2010), an MSc thesis at Kastamonu University on the
  wood's properties (**search**; the thesis repository, acikbilim.yok.gov.tr, did not resolve that day).
  k 0.22 from G 0.85. Hardness 5.0 sits above hickory: no Janka figure for *Cornus mas* was found, and
  its American relative, flowering dogwood (*Cornus florida*), is about 2,150 lbf (**search**). Why
  cornel for the sarissa: Theophrastus, *Enquiry into Plants* 3.12.1-2 (Hort's 1916 Loeb translation,
  **read**, https://archive.org/stream/enquiryintoplant00theo/enquiryintoplant00theo_djvu.txt), says
  the male cornel's wood "is hard throughout, like horn in closeness and strength", and gives its
  height as "the length of the longest Macedonian spear".
- **`mulga`** (*Acacia aneura*): 1,200 kg/m3 air-dry (1,330 green, 1,025 basic), from the Government
  of Western Australia's poster "Inland forests, woodlands and desert timber species of Western
  Australia" (**read**, https://www.wa.gov.au/system/files/2022-02/Arid-timber-poster_700x500_WEB.pdf),
  which notes it was "Traditionally used as fence posts due to its durability." Wikipedia's
  *Acacia aneura* gives 850 to 1,100 kg/m3 and its use for woomeras and shields (**read**). Janka about
  3,820 lbf from a hardness chart (**search**, weak), so hardness 6.0. **No modulus of rupture was
  found**: 130 MPa is **est.**, placed between hickory and the denser tropical hardwoods. k 0.28 is the
  Wood Handbook relation at G 1.07, beyond the densities it was fitted on (**est.**). Mulga boomerangs in
  collections: Museums Victoria item 241568, a hooked boomerang of mulga wood
  (https://collections.museumsvictoria.com.au/items/241568); the Art Gallery of South Australia's
  boomerangs 35394 and 35395 (https://www.agsa.sa.gov.au/collection-publications/collection/works/boomerang/35394/);
  Royal Collection RCIN 94111 (https://www.rct.uk/collection/94111/boomerang) (all **search**).
- **Willow for Greek shields.** Theophrastus 5.3.4 (same translation, **read**): "The wood again of
  willow and vine is tough; wherefore men make their shields of these woods ; for they close up again
  after a blow; but that of the willow is lighter, since it is of less compact texture; wherefore they
  use this for choice." And 5.7.7: "Willow is used for shields hampers baskets and the like." Sean
  Manning's survey of excavated shields (**read**, 2022-05-07,
  https://www.bookandsword.com/2022/05/07/what-woods-were-used-for-shields-in-iron-age-europe/) lists the
  Greek shields from Basel (willow), Derveni ("most likely willow") and Olympia (willow or poplar), and
  the Dura-Europos scutum as plywood of plane wood, so the scutum's plywood filing stands.
- **Linden** is added because the armor brief named it, but **no source read that day names linden for
  any of the thirteen shields in the set** (the one claim found, a lime-wood Marburg heater shield, was a
  hobbyist post that itself said "allegedly"). No row was moved onto it.
- **Hickory** was listed as missing by `weapons.md` with no row standing in for it; it is added and no
  row moved.

## Plant canes and boards

- **`rattan`**: Yang, Xiang, Shang, Liu, Tian and Ma (2020), "Comparison of physical and mechanical
  properties of four rattan species grown in China", *Journal of Wood Science* 66:3, https://doi.org/10.1186/s10086-020-1850-0 (PDF
  **read**): cane basic density 0.43 to 0.48 g/cm3 and modulus of rupture 54.13 to 72.32 MPa across four
  Chinese species (commercial *Calamus manan* 93.88 MPa). Density 500 is the air-dry figure above that
  basic density (**est.**); tensile 65 from the MOR range; k 0.13 from the wood relation at G 0.45
  (**est.**; rattan is a palm, not a wood).
- **`laminated_bamboo`**: Ni, Zhang, Liu, Sun, Song, Yang and Jiang (2016), "Manufacture and Mechanical Properties of
  Glued Bamboo Laminates", *BioResources* 11(2), 4459-4471 (PDF **read**,
  https://bioresources.cnr.ncsu.edu/BioRes_11/BioRes_11_2_4459_Ni_Manufacture_Mechanical_Prop_Glued_Bamboo_Laminates_8858.pdf):
  strips of 0.45 to 0.9 g/cm3, most 0.6 to 0.9; glued laminate MOR 85 to 115 MPa. The set's own bamboo
  board works out at 1.0 kg in 1.44 L, about 694 kg/m3. So 700 and 100; k 0.17 from G 0.62 (**est.**).
  **Decision:** the board is its own material, glued laminated bamboo, and the raw `bamboo` row is left
  as it was. That row's 400 kg/m3 does look low for a bamboo culm wall (Moso bamboo runs roughly 550 to
  1,000), which is a separate question for whoever next touches the woods.

## Metals and coated steel

- **`cast_iron`**: density 7,200 inside Engineering ToolBox's 6,800 to 7,800 for cast iron (**read**,
  https://www.engineeringtoolbox.com/metal-alloys-densities-d_50.html), the figure `kitchen.md` already
  used; k 52 W/m K at 20 C (**read**, https://www.engineeringtoolbox.com/thermal-conductivity-metals-d_858.html);
  tensile 210 from gray iron's ASTM A48 classes, where the class number is the minimum tensile strength
  in ksi (class 30 = 207 MPa; Wikipedia, *Gray iron*, **read**). Wikipedia's *Cast iron* (**read**):
  "Cast iron tends to be brittle", and the grade it tabulates shows 0.5% elongation, hence flexibility
  0.05 against iron's 0.20.
- **`aluminized_steel`** (hot-dip aluminium-silicon coated steel, ASTM A463 Type 1, the usual bakeware
  steel): density 7.67 to 7.86 kg/dm3 (TotalMateria's A463 entry, **search**); typical tensile about
  56 ksi, 385 MPa (Block Steel's spec chart, **search**,
  https://www.blocksteel.com/wp-content/uploads/BlockSteelSpecCharts.pdf); Cleveland-Cliffs publishes a
  product sheet for Aluminized Type 1 (**search**). k 50 is carbon steel's (Engineering ToolBox, 54, **read**;
  rounded down for the coating, **est.**).
- **`enameled_steel`** (porcelain enamel fused on low-carbon steel, the camp mug and plate): density is
  the steel's, the enamel being a thin skin; surface hardness Mohs 5 to 6 for porcelain enamel (Ferro,
  quoted by Machine Design, **search**, https://machinedesign.com/news/article/21829321/metallic-looks-that-last)
  and EN 15771's minimum of Mohs 5 on Polyvision's enamel steel sheet (**search**,
  https://polyvision.com/wp-content/uploads/2024/09/2024-Coil-3-Spec-Sheet-A4.pdf), so hardness 5.5;
  tensile 300 for an enamelling-grade sheet and k 50 are **est.**; flexibility 0.10 because the coat
  chips when the steel bends.

## Ceramics and minerals

- **`cordierite`**: Engineering ToolBox's ceramics table, "Cordierite Refractory" (**read**,
  https://www.engineeringtoolbox.com/ceramics-properties-d_1227.html): specific gravity 1.6 to 2.1,
  tensile 1,000 to 3,500 psi (7 to 24 MPa), thermal conductivity 3 to 4 x 10^-3 cal/(cm s C), 1.3 to
  1.7 W/m K. The set's pizza stone works out at about 3.7 kg in 1.9 L, about 1,900 kg/m3, inside that
  range. Tensile 15, k 1.5; hardness 7.0 for the mineral's Mohs 7 to 7.5 (**ref**).
- **`corundum`** (crystalline aluminium oxide: the synthetic waterstone's abrasive, and also ruby and
  sapphire, whose two existing rows in `data/items.csv` already named `corundum` before it existed):
  Wikipedia's *Aluminium oxide* (**read**): density 3.987 g/cm3, thermal conductivity 30 W/m K,
  corundum "a 9 on the Mohs scale", and "Many types of sandpaper use aluminium oxide crystals."
  Tensile 267 MPa is NIST's figure for sintered alpha-alumina of 99.5% purity or more, "267(30) MPa",
  in its Property Data Summaries for advanced ceramics (**search**,
  https://srdata.nist.gov/CeramicDataPortal/Pds/Scdaos).

## Polymers, fibre and hide

- **`uhmwpe`** (ultra-high-molecular-weight polyethylene fibre, sold as Dyneema and Spectra; the id is
  the material, not a brand): Wikipedia's *Ultra-high-molecular-weight polyethylene* (**read**): density
  0.97 g/cm3 for Dyneema SK75, strengths "as high as 2.4 GPa", and use in cut-resistant gloves and
  armor. Pelican Rope's SK75 sheet (**search**, https://pelicanrope.com/content/PDFs/DyneemaSK75_Tech_Sheet.pdf)
  gives tenacity 35.1 cN/dtex, which at 0.97 g/cm3 is 3.4 GPa: tensile 3,400 (the file's `kevlar` row
  likewise carries the fibre's own strength, 3,600). k 0.20 is across the fibre (Matmatch lists about 20
  along it and 0.2 across, **search**).
- **`butyl_rubber`** (isobutylene-isoprene rubber): Wikipedia's *Butyl rubber* (**read**): the polymer
  0.913 to 0.920 g/cm3, "impermeable to air", "used to create seals in gas masks and other protective
  clothing". Supplier sheets give 0.92 g/ml and tensile 3.4 to 20.7 MPa, a UK spec typical 8 MPa
  (**search**): tensile 10. k 0.13 is natural rubber's on Engineering ToolBox's table (**read**,
  https://www.engineeringtoolbox.com/thermal-conductivity-d_429.html), taken for butyl (**est.**).
  Reusable gas-tight suits are made of it, for example Ansell's AlphaTec SUPER Type CV/VP1, butyl with a
  Viton face on polyamide fabric (**search**, https://www.ansell.com/ca/en/products/alphatec-super-type-cv-vp1);
  many disposable Level A suits are laminated film instead (DuPont Tychem 10000, **search**).
- **`helmet_foam`** (expanded polystyrene at helmet density; added at the coordinator's request after
  the numbers review found `helmet_bicycle_0` on the table's 30 kg/m3 `foam`): Kroeker, Bonin, DeMarco,
  Good and Siegmund (2016), "Age Does Not Affect the Material Properties of Expanded Polystyrene Liners
  in Field-Used Bicycle Helmets", *Journal of Biomechanical Engineering* 138(4):041005,
  https://doi.org/10.1115/1.4032804 (abstract **read** through Europe PMC): in 63 helmets from ten models
  "greater foam density, which varied from 58 to 100 kg/m(3)". Density 75 is mid-range. The EPS Industry
  Alliance's technical bulletin "Properties, Performance and Design Fundamentals of Expanded Polystyrene
  Packaging" (2016, PDF **read**) says "The mechanical properties of EPS foam depend primarily on
  density" and tabulates, at 4.0 pcf (64 kg/m3), 80 psi at 10% compression and 108 psi tensile
  (0.74 MPa): tensile 0.8 for slightly denser foam (**est.** from that row). Its K factor of 0.23
  BTU in/(ft2 h F) at 2.0 pcf and 75 F is 0.033 W/m K: k 0.03. Flexibility 0.20 because the foam
  crushes once and does not spring back (**est.**).
- **`rawhide`** (hide dried without tanning): Wikipedia's *Rawhide (material)* (**read**): "a hide or
  animal skin that has not been exposed to tanning", "hard and translucent", "not pliable when dry"
  (flexibility 0.20). Wikipedia's *Nguni shield* (**read**): "True Nguni shields are made of raw cattle
  hide", pegged out to dry. Density 1,300 is **est.** from dried collagen, 1.3 to 1.4 g/cm3 (Podrazky and
  Sedmerova, "Densities of collagen dehydrated by some organic solvents", *Experientia* 22:792 (1966),
  https://doi.org/10.1007/BF01897416, **search**); tensile 35 from goat parchment, which is rawhide
  scraped and dried under tension, 28.9 to 39.4 N/mm2 (Lungu et al. 2023, *Polymers* 15(4):1034,
  **read**, https://www.mdpi.com/2073-4360/15/4/1034); k 0.20 is **est.**, above dry leather's 0.14
  (Engineering ToolBox, **read**) for the denser hide.

## Not added: aramid

The armor brief listed aramid as missing. The file's `kevlar` row already is the para-aramid fibre
("Extremely strong aramid fiber"); turnout gear shells are para- and meta-aramid blends, so the two
turnout rows stay on `kevlar` and no second aramid row was added. The id is a DuPont trademark, used
across `data/components.csv`, recipes, the glossary and items; renaming it to `aramid` is a separate
question (noted in the hand-off, not done here).

## Item rows moved, and what happened to volume

Kitchen volumes are measured outer sizes (`kitchen.md`) and armor volumes are stowed sizes
(`armor-and-shields.md`), so moving those rows changed no volume. The weapons set's volumes follow
`scripts/gen-item-volumes.js` (weight over density times the weapon packing of 0.35, `weapons.md`), so
those four were recomputed, each old value first checked against the formula with the stand-in's
density:

| row | from | to | volume_l |
|---|---|---|---|
| `skillet_cast_iron_0`, `dutch_oven_0`, `dutch_oven_enameled_0`, `camp_dutch_oven_0`, `griddle_0`, `meat_grinder_0`, `trivet_0` | `iron` | `cast_iron` | unchanged |
| `pizza_stone_0` | `ceramic` | `cordierite` | unchanged |
| `waterstone_0` | `ceramic` | `corundum` | unchanged |
| `proofing_basket_0` | `plant_fiber` | `rattan` | unchanged |
| `loaf_pan_0`, `muffin_tin_0` | `steel` | `aluminized_steel` | unchanged |
| `enamel_camp_mug_0`, `enamel_camp_plate_0` | `steel` | `enameled_steel` | unchanged |
| `cutting_board_bamboo_0` | `bamboo` | `laminated_bamboo` | unchanged |
| `bow_long_0` | `ash_wood` | `yew` | 3.36 to 3.39 |
| `arrow_bodkin_0` | `ash_wood` | `poplar` | 0.25 to 0.45 |
| `sarissa_0` | `ash_wood` | `cornel` | 21.0 to 15.1 |
| `boomerang_hunting_0` | `oak` | `mulga` | 1.52 to 0.95 |
| `lamellar_rawhide_0`, `shield_rawhide_plains_0`, `shield_cowhide_0` | `leather` | `rawhide` | unchanged |
| `cut_resistant_gloves_0` | `hdpe` | `uhmwpe` | unchanged |
| `hazmat_suit_level_a_0` | `rubber` | `butyl_rubber` | unchanged |
| `hoplon_0` | `oak` | `willow` | unchanged |
| `helmet_bicycle_0` | `foam` | `helmet_foam` | unchanged |

`ruby_raw_0` and `sapphire_raw_0` already named `corundum`; the formula at its density gives their
written 0.01 L, so nothing changed there. Left on their stand-ins: `bow_self_0` (ash is a genuine self
bow wood) and the macuahuitl (its source names no wood; `oak`).

## Still missing (found by the same check, not part of this pass)

102 rows of `data/items.csv` name eleven materials the table does not have, ten of them still:
`organic` (42 rows), `essence` (12), `flesh` (11), `chitin` (11), `crystal` (11), `metal` (9),
`sulfur`, `saltpeter`, `beryl` and `black_powder` (one each). `corundum` (two rows) was the eleventh.
The volume script falls back to water's density for them.

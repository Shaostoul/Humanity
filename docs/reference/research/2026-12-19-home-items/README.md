# The home's linens, bathroom and cleaning things: real masses (2026-12-19)

The operator, looking at the website's Play page that day: "Let's fill things out. Furniture,
cutlery, machines, etc." The home's storage (data/places/seed.json) got the things a one-person home
keeps. Most were already rows of data/items.csv; thirteen were not, and were added under the heading
"The home's linens, bathroom and cleaning things (2026-12-19)". This note says where each mass comes
from. Volumes are the space a thing fills on a shelf (cloth folded), worked out from its stated size.

Searched 2026-12-19 through web search summaries of retailer and maker listings; each figure below
names the listing it came from. A listing's weight is sometimes its shipping weight, packaging
included, which is said where it applies.

## From listings

| Row | Mass used | What the listings say |
|---|---|---|
| `bed_sheet_set_0` (twin: flat, fitted, one pillowcase) | 1.5 kg | A poly-cotton jersey twin set, 3.7 lb (1.68 kg): [At Home](https://www.athome.com/3-piece-white-jersey-sheet-set-twin/124374465.html). A 300-thread-count cotton twin set, "Approximate Product Weight: 6 lbs." (2.7 kg): [Room & Board](https://www.roomandboard.com/catalog/bedroom/fort-twin-over-twin-bunk-bed/signature-cotton-percale-sheet-sets/587662). A Wayfair twin listing, 3.12 lb (1.42 kg). A twin set's pieces and sizes (66 x 96 in flat, 39 x 75 in fitted, a 20 x 30 in pillowcase): [Kohl's](https://www.kohls.com/product/prd-4936632/color-sense-cool-crisp-percale-weave-cotton-sheet-set-pillowcases.jsp). Percale at the light end: 1.5 kg. |
| `pillow_0` (standard 20 x 26 in, polyester fill) | 0.7 kg | Standard polyester pillows carry 18 to 23 oz (0.51 to 0.65 kg) of fill: Pacific Coast Feather's Simple Comfort lists a fill weight of 20 oz; BrylaneHome's standard pillow 18 oz ([Lowe's](https://www.lowes.com/pd/BrylaneHome-3-Pack-Pillow/8267372)). The cover adds about 0.1 kg: 0.7 kg. |
| `wool_blanket_0` (twin, 66 x 90 in) | 1.76 kg | L.L.Bean's Washable Wool Blanket, twin 90 x 66 in, "approx. 3 lb. 14 oz." (1.76 kg): [L.L.Bean](https://global.llbean.com/shop/Washable-Wool-Blanket/121540.html). Pendleton's Eco-Wise wool twin, 66 x 96 in, 3.7 lb: [Pendleton](https://www.pendleton-usa.com/product/eco-wise-wool-solid-bedding-set/71202Z.html). Woolino's twin, 3.8 lb. |
| `toilet_paper_0` (one two-ply roll) | 0.13 kg | Hong Kong's Consumer Council weighed rolls from 85 g to 196 g net: [Consumer Council](https://www.consumer.org.hk/en/press-release/499-toilet-paper); an earlier test found 147 g and about 180 g per roll for one brand's two pack sizes: [Consumer Council, 2009](https://www.consumer.org.hk/en/press-release/20090615-3). A Blauer Engel product sheet gives a 27.5 m three-ply roll as 127.56 g. 0.13 kg. |

## Worked out from what they hold or a typical size (no listing cited)

These were not searched. Each is the contents' mass plus a plain container, or a common size's
mass; a listing that disagrees wins, and the row should then cite it here.

| Row | Mass used | How |
|---|---|---|
| `hand_towel_0` (41 x 76 cm) | 0.15 kg | A mid-weight terry towel is about 500 g per square metre; 0.31 m² is about 0.15 kg. |
| `washcloth_0` (33 cm square) | 0.06 kg | The same terry: 0.11 m², about 0.05 kg, rounded up for the hem. |
| `toothpaste_0` (100 ml tube) | 0.14 kg | Toothpaste is about 1.3 times as dense as water: 130 g, and the tube about 10 g. |
| `laundry_detergent_0` (1.5 L bottle) | 1.6 kg | Liquid detergent close to water's density, 1.5 kg, and the bottle about 0.1 kg. |
| `dish_soap_0` (500 ml bottle) | 0.55 kg | The same: 0.5 kg and the bottle. |
| `bucket_0` (10 L plastic pail) | 0.45 kg | A typical moulded HDPE pail of that size with a wire handle. |
| `broom_0` (corn straw, 1.2 m handle) | 0.9 kg | A typical straw broom on a wooden handle. |
| `mop_0` (cotton string, 1.3 m handle) | 1.2 kg | A dry cotton head of about 0.5 kg on a wooden handle. |
| `watering_can_0` (7.5 L galvanized steel) | 1.5 kg | A typical empty galvanized can of two gallons. |

## Not added

Everyday clothes a character always has on are not storage items and not outfit items: the body's
warmth counts them already (crates/humanity-systems/src/body_heat.rs, `BASE_OUTFIT_CLO`). The
wardrobe in storage holds spares, from rows data/items.csv already had.

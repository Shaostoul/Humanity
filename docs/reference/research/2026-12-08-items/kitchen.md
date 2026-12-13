# Kitchen utensils and cookware: weights, sizes and what each is for (researched 2026-12-08)

**Researched 2026-12-08** (Pacific time). Why: the operator, the same day, "Let's fill out a database of
things like kitchen utensils, weapons, their attachments, shields, body armor...". This note backs the
`# --- Kitchen utensils and cookware (2026-12-08) ---` block at the end of `data/items.csv` (123 items)
and the matching block of 13 held tools at the end of `data/equipment.csv`.

**How the numbers were read.** Each group below names the maker or retailer listings its anchor
numbers came from (read through web search on 2026-12-08). Listings disagree by 10 to 30 percent for the
same product (shipping weight against product weight, one model against its sibling), so each row takes a
typical figure from the cluster that agrees, never the outlier. Rows without a listing of their own are
**estimates** scaled from the anchor in their group by size and material; they are marked "est." below.
No product was bought, weighed or downloaded.

**Volume rule (`volume_l`).** One rule for the three 2026-12-08 sets (kitchen, weapons, armor): a rigid
item takes its stowed outer size, and small or soft items may keep their set's existing rule. Here that
is the space one item fills on its own. Round vessels: the body's cylinder with the lid on, handles not
counted (diameter, height). Flat and long things: their box (length x width x thickness). A plate, a
sheet pan or a bowl counts its own outer size too: until the review pass this line said those took "one
item's share of a stack", which no row did (the half sheet pan is its full 45 x 33 x 2.5 cm box, 3.8 L,
and the mixing bowl its whole 6.8 L), so the line was wrong, not the rows. Litres cannot say a thing is
too long for a pack (items.csv has no length column); no kitchen row is long enough for that to matter.
The earlier kitchen rows (`cooking_pot_0`, the canners) are closer to their capacity than their outer
size, so the new pots read a little larger than those for the same capacity.

**Durability tiers** (uses before it wears out, game values, not measurements): cast iron and stone 1000;
stainless cookware 500 to 600; stainless utensils and cutlery 400 to 500; knives 400 (they are resharpened,
not discarded); nonstick coating 200; glass and ceramic 100 to 200; plastic 150 to 200; cloth 30 to 100.

## Sources by group

- **Chef's knife, santoku, boning, bread and cleaver**: Victorinox Fibrox Pro 8 in chef's knife 5.2063.20,
  6.4 oz (181 g), https://www.victorinox.com/en-US/Products/Cutlery/Fibrox-Pro-Chef-s-Knife/p/5.2063.20 ;
  Fibrox Pro 6 in boning knife 5.6413.15, 84 g,
  https://www.victorinox.com/en-CA/Products/Cutlery/Chef%27s-Knives/Fibrox%C2%AE-Boning-Knife/p/5.6413.15 ;
  Swiss Classic santoku 6.8503.17G, 107 g,
  https://rsrc.victorinox.com/global/en/Products/Cutlery/Chef%27s-Knives/Swiss-Classic-Santoku-Knife/p/6.8503.17G ;
  Fibrox 10.25 in bread knife, 4.5 oz (128 g),
  https://cutleryandmore.com/products/victorinox-fibrox-bread-knife-42194 ; 7 in cleaver 7.6059.16, 15 oz
  (425 g), https://www.chefsupplies.ca/products/victorinox-7-x-3-kitchen-cleaver-w-polypropylene-handle-41591
  (heavier restaurant cleavers run to 680 g). Paring knife 50 g: est. between the 20 g stamped Swiss Classic
  (https://the-gadgeteer.com/2026/09/08/victorinox-swiss-classic-paring-knife-2/) and forged ones near
  100 g. Fillet, nakiri, carving, kitchen utility, steak knife, honing steel, shears: est. from these.
- **Waterstone**: Suehiro Cerax 1000/6000, 692 g, 175 x 60 mm,
  https://cutleryandmore.com/products/suehiro-cerax-1000-6000-combination-whetstone-42228 .
- **Maple cutting board**: 18 x 12 x 1.5 in edge-grain maple boards listed at 8 to 12.5 lb,
  https://www.surlatable.com/product/PRO-866475/John-Boos-and-Co-Maple-Edge-Grain-Cutting-Board ; the row
  takes 3.7 kg, the board's volume (5.3 L) at hard maple's density, which sits inside that range.
  Plastic and bamboo boards: est. from their size at the material's density. Keeping one board for raw
  meat: Illinois Extension, "have a dedicated cutting board just for raw meat",
  https://extension.illinois.edu/meat-safety/cutting-boards (USDA FSIS's own pages refuse automated reading).
- **Utensils** (whisk, ladle, tongs and the rest): OXO set listings give a whisk at 0.17 lb and a silicone
  ladle at 0.421 lb, https://www.beyondstyle.us/prod/oxo-20-piece-good-grips-everyday-kitchen-set?id=macys_16194929 ;
  OXO 9.25 in steel tongs 0.3 lb, https://www.target.com/p/oxo-steel-serving-tongs/-/A-95056467 . Other
  hand tools: est.
- **Mortar and pestle**: 6 in 2 cup granite set, 7.05 lb (3.2 kg),
  https://store.177milkstreet.com/collections/all/chefsofi .
- **Food mill**: OXO stainless food mill, 3.25 lb, 2.3 qt, https://pleasanthillgrain.com/oxo-good-grips-food-mill .
- **Meat grinder**: #10 cast-iron hand grinders, 5.7 to 11.5 lb across makers,
  https://www.webstaurantstore.com/weston-36-1001-w-10-deluxe-manual-meat-grinder/943361001W.html and
  https://shopusars.com/products/winco-mg-10-kattex-meat-grinders ; the row takes 3.5 kg.
- **Kitchen scale**: 11 lb (5 kg) by 1 g digital scales, about 8 x 6 x 1.25 in,
  https://www.surlatable.com/escali-digital-scales/PRO-579847.html ; weight est.
- **Thermometer temperatures**: refrigerator at 40 F (4 C) or below and freezer at 0 F (-18 C), checked
  with an appliance thermometer: FDA, "Refrigerator Thermometers: Cold Facts about Food Safety",
  https://www.fda.gov/food/buy-store-serve-safe-food/refrigerator-thermometers-cold-facts-about-food-safety .
  Leftovers "refrigerated or frozen within two hours of serving" and used "within 3-4 days": Illinois
  Extension, https://extension.illinois.edu/food-safety/leftovers (it repeats USDA's advice; the item
  rows say "USDA" because the advice is USDA's, while FSIS's own pages refuse automated reading).
- **Cast-iron skillet**: Lodge 12 in L10SK3, 7.69 lb (3.5 kg), 18.0 x 12.6 x 2.3 in,
  https://www.abt.com/Lodge-12-Cast-Iron-Skillet-L10SK3/p/81743.html . As a held weapon
  (`data/equipment.csv`) it strikes for 13, by the weapons block's mass rule: the 1 kg stone mace is
  11, the 2.5 kg mace and military flail 16 and the 3 kg morning star 17, so 3.5 kg of blunt iron
  belongs among them (13, below the weapons because a pan's broad face and short handle land less
  of its weight), not at the 1 kg wooden club's 9 it had until the review pass.
- **Stainless frying pan, saucepan, saute pan**: All-Clad D3 10 in fry pan 2 lb 3 oz; 2 qt saucepan with lid
  2 lb 10 oz; 3 qt saute pan with lid 3 lb 13 oz,
  https://www.williams-sonoma.com/products/all-clad-tri-ply-stainless-steel-10-piece-cookware-set/pip-print.html .
  Nonstick and carbon steel pans: est. The saucepan row is that 2 qt pan: 1.9 L and 1.2 kg (2 lb 10 oz),
  and its body about 18 cm across and 10 cm tall with the lid on, 2.6 L. Until the review pass it said
  2.8 L, weighed 1.3 kg and took 3.6 L, a pan larger than its source.
- **Stockpot**: 12 qt stainless pots a little over 4 lb without lids (America's Test Kitchen),
  https://www.americastestkitchen.com/equipment-reviews/2026-stockpots ; with lid about 5.3 lb.
- **Dutch ovens**: Lodge Blacklock 5.5 qt, 11.29 lb, https://www.lodgecastiron.com/product/blacklock-dutch-oven ;
  enameled 5.5 qt, 13.69 lb, https://madeincookware.com/products/dutch-oven/marigold ; Lodge 6 qt camp
  Dutch oven L12CO3, 18 to 19 lb across retailers, https://www.basspro.com/shop/en/lodge-6-quart-cast-iron-camp-dutch-oven .
- **Wok**: 14 in carbon steel woks 3 to 4 lb preferred in testing,
  https://www.americastestkitchen.com/equipment-reviews/2120-woks .
- **Pressure cooker**: Presto 6 qt stainless, 5.21 to 5.32 lb, https://www.gopresto.com/uploads/SS_01365[3].pdf .
  "Too small for safe canning": USDA's Complete Guide to Home Canning does not recommend canning in small
  pressure saucepans (a pressure canner holds at least four quart jars),
  https://nchfp.uga.edu/publications/usda-publications .
- **Kettle** (`stovetop_kettle_0`; its id was `tea_kettle_0` until the review pass, renamed to match its
  name, as `wash_basin_0` became `dish_basin_0` for the Dish Basin): 2 qt stainless whistling kettles
  2 lb 8 oz to 3.1 lb,
  https://www.all-clad.com/gourmet-accessories-stainless-steel-stovetop-tea-kettle-2-quart.html . Billy can,
  percolator, griddle, roasting pan, steamer, grill grate: est. Toaster (`toaster_0`, added 2026-12-12 when the
  acre's placed toaster became an item in storage, docs/design/minimum-home.md rung 1; a two-slot toaster's box,
  about 28 x 17 x 19 cm): est.
- **Bakeware**: Nordic Ware half sheet, 1.6 lb, 17.9 x 12.9 x 1 in, https://www.nordicware.com/baker-s-half-sheet ;
  USA Pan 12 cup muffin pan, 2.1 lb, https://foodfanatic.com/products/usa-pans-12-cup-muffin-pan/ ; Pyrex
  3 qt 9 x 13 in dish, 4 lb 2.25 oz, https://www.americastestkitchen.com/equipment-reviews/1719-glass-baking-dishes ;
  20 in tapered maple French rolling pin, 10 oz, https://williams-sonoma.com/m/products/5446472 ; 15 in
  cordierite pizza stone, 8.11 lb, 0.67 in thick,
  https://www.overstock.com/Home-Garden/Beige-Cordierite-15-Inch-Round-Pizza-Stone-with-Heat-Resistant-1450-F-and-Accessories-15-x-15-x-0.67-in/43437618/product.html .
  Loaf pan, cake pan, pie plate, rack, brush, scraper, blender, sifter, bowl, cutters, peel, banneton, lame: est.
- **Canning jars and tools**: Ball 32 oz regular-mouth quart jars, 12 to a case at 11.05 lb shipping,
  https://www.webstaurantstore.com/32-oz-regular-mouth-glass-canning-jar-with-silver-metal-lid-and-band-case/52762000.html
  (about 0.4 kg a jar with its band). Half-pint jar: est. Jar lifter, funnel, bubble tool as the canning
  equipment extension services list (and "a metal knife should not be used" to free bubbles),
  https://extension.illinois.edu/food-preservation/canning-equipment and
  https://hgic.clemson.edu/factsheet/home-canning-equipment/ .
- **Fermentation crock and weights**: Ohio Stoneware 2 gal crock weight set, 3.85 lb, 7.5 in across,
  https://www.everythingkitchens.com/ohio-stoneware-2-gallon-weight.html ; a 2 gal crock 9.75 x 9 in,
  https://www.acehardware.com/p/6169064 . The crock's own 4.5 kg: est. (no listing gave it).
- **Vacuum food jar**: Thermos 16 oz stainless food jar, 1.05 to 1.2 lb,
  https://www.target.com/p/product/-/A-82321907 .
- **Plates, bowls, glass**: a 10.25 in stoneware dinner plate about 2.22 lb against 0.77 lb for a Corelle one
  (Target product answers), https://www.target.com/p/-/A-86058872 ; 12 oz glass tumblers 200 to 450 g,
  https://target.com/p/tremont-glass-threshold/-/A-84284419 . Side plate, bowls, platter, pitcher, teapot: est.
- **Flatware**: 18/10 dinner forks 7 to 8 in, cases working out at 34 to 55 g a fork including packing,
  https://www.webstaurantstore.com/abert-matisse-8-case/552FP474.html . Knife and spoon: est.
- **Camp ware**: 12 oz enamel mugs 3.6 to 5 oz,
  https://www.rei.com/product/233180/alpine-mountain-gear-enamelware-mug-12-fl-oz ; titanium sporks 16 to
  18 g, https://snowpeak.com/products/titanium-spork . Enamel plate, mess kit: est.

## Materials the rows needed that data/materials.csv lacked (added the same day)

The set first filed these rows under the nearest material the table had. The same day's data pass added
each real material to `data/materials.csv` and moved the rows onto it; its sources are in
`materials.md` beside this file. Kitchen volumes are measured outer sizes, so no volume changed.

- **cast iron** (skillet, Dutch ovens, griddle, grinder, trivet): was `iron`, now `cast_iron`. Cast iron
  is about 7,200 kg/m3 and brittle; `iron` is 7,874 and ductile.
- **cordierite** (pizza stone): was `ceramic`, now `cordierite`.
- **aluminium oxide abrasive** (the synthetic waterstone): was `ceramic`, now `corundum`.
- **rattan cane** (proofing basket): was `plant_fiber`, now `rattan`.
- **aluminized steel** (loaf pan, muffin tin) and **enamelled steel** (camp mug and plate): were `steel`,
  now `aluminized_steel` and `enameled_steel`.
- **glued bamboo board** (the bamboo cutting board): was `bamboo`, at 400 kg/m3; glued bamboo board and
  flooring run about 700, and the board's true mass (1.0 kg in 1.44 L) agrees, so it is now
  `laminated_bamboo`. The raw `bamboo` row was left as it was that day; the review pass then raised it
  to a measured 770 kg/m3 (`materials.md`). The bamboo chopsticks keep their measured box, so no kitchen
  volume changed.

# Everything one person needs, with its dimensions (2026-12-15)

The operator, 2026-12-15: "We need a clear list of everything a person needs and its dimensions.
What about all of the machines, crops, etc? From there we can really start sizing the house and the
industrial underside."

This scan lists, for ONE person living for good in the two-level drum homestead of
[minimum-home.md](../../../design/minimum-home.md), every daily flow of the body and every thing
they need, with real dimensions, a use clearance and its power and water. The 15 machines are
matched to real products where any exist. The way between the levels, the utility lines and the
underside's height belong to other scans. The one-row data form is [needs.csv](needs.csv).

How to read the figures:

- Every figure names its source by id (the Sources list at the end). Arithmetic of mine is marked
  **(derived)**; a choice of mine with no source is **(judgement)**, and `J` in the csv.
- Metric first; imperial in brackets where the source is imperial.
- **Clearance** is the clear floor zone in front of (or around) the thing that a person needs to use
  it. The default is England's Approved Document M, category M4(2) "accessible and adaptable"
  dwellings (S3), because it is a real rule for ordinary homes that still works as the occupant
  ages; the ADA (S1) is the wheelchair check. "Area with zone" = width x (depth + zone) unless the
  row says otherwise **(derived)**.
- **Power**: household appliances are yearly averages (EIA's one-person households, kWh a year ÷
  8,766 h); machines are their running draw from the datasheet, because their hours of use are not
  known. Garden lamps are the sunline's 2.78 kWh a m2 a day as a lamp equivalent (R2): 115.7 W a m2
  **(derived)**.
- Tier: comfort ("a life of luxury with current technology") unless a row says bare.

## Short answer

1. **The 40 m2 surface house fits one person at comfort, as one open room.** Its furnished floor
   with M4(2) zones is 33.0 m2 (26.0 m2 at bare minimum), leaving 7.0 m2 for walls, the door and
   routes **(derived)**. It also passes England's space standard for one person (37 to 39 m2, S2).
2. **The garden is 94 m2 of canopy (R2), 122 to 158 m2 of floor** with paths (x1.3 in R1, x1.68 in
   the bed block R2 actually lays out), plus 15 to 23 m2 for two figs, two citrus and a banana. The
   361 m2 of glass holds that twice over at NASA's hydroponic yields, and not at soil yields with
   wide paths (correction 8).
3. **Three hens**, the social minimum (S27): 1.1 to 1.4 hens would cover one person's eggs
   **(derived)**. A 1 m2 coop and a 30 m2 range; their 105 to 164 kg of feed a year is placed
   nowhere yet.
4. **Below deck the machines and storage take 22.3 m2 of floor, 45.7 m2 with working zones**
   **(derived)**. The refinery's 6 m2 (8.7 with its zone) is a judged envelope: no such product
   exists at any home scale.
5. **Every machine but the trunk and the refinery now has a real product or a standard to size it
   from.** The bioreactor is only a composter today, the metal half of the recycler publishes no
   size, and the one real metal printer-mill (4.5 t, 3.2 x 4.65 m) is far too big, so it becomes a
   small powder printer plus a small CNC mill.
6. **Heights:** the banana reaches 4 m and an unpruned tomato 3 m (the 5 m houses); below deck
   nothing a person needs is taller than 2.5 m or heavier than 272 kg, except a 1.1 t rock bin.
7. **The body a day:** 2,600 kcal, 75 g protein, 0.76 kg of oxygen in, 0.92 kg of CO2 out, 126 W of
   heat, 71 L of household water with a dry toilet (85 L with a flush), and the garden breathes out
   343 L that the condensers take back.

## Assumptions

- One adult, comfort tier: 2,600 kcal and 75 g protein a day, 85 L of household water (R3).
- The homestead of R1: a 5 x 8 m house over the trunk, greenhouses on the surface under the
  sunline, life support and makers below deck, freight arriving below.
- The garden grows at NASA's hydroponic yields under the sunline (R2); soil yields need much more
  area (correction 8).
- Human sizes and clearances are Earth standards at 1 g. A drum's spin gravity is assumed close to
  1 g on the floor **(judgement)**.
- Machine service zones: 0.9 m in front, none at the sides **(judgement)**; the electrical code's
  working-space rule was not checked.

## 1. The body's daily flows

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| food | - | - | - | 2,600 kcal and 75 g protein (bare 2,100 kcal); 0.681 kg dry | R3 |
| what the garden gives | - | - | - | 2,672 kcal, 136.1 g protein; 3,133 g harvested, 2,547 g eaten: +72 kcal and +61 g protein over the need **(derived)** | R2 |
| drinking and food preparation | - | - | - | 2.00 L + 0.50 L (NASA HIDH) | R3 |
| household water, comfort | - | - | - | 85 L: drinking and cooking 5, kitchen sink 15, bathroom sink 5, shower 35, toilet 14, laundry 11. **71 L with the dry toilet** (85 - 14, **derived**) | R3 |
| household water, bare | - | - | - | 4.48 kg (BVAD: 2.0 drink, 0.5 food, 1.98 hygiene) | R3 |
| oxygen breathed | - | - | - | 0.762 kg (ISS planning figure 0.85 kg: "assumes 1.874 lb [0.85 kg] oxygen/day/crew metabolic rate") | R3, S12 |
| carbon dioxide out | - | - | - | 0.924 kg | R3 |
| metabolic heat | - | - | - | 126 W comfort, 102 W bare | R3 |
| water vapour out (breath, skin) | - | - | - | 2.946 kg | R3 |
| urine and faeces | - | - | - | urine water 1.420 kg, faeces water 0.101 kg; nitrogen 4.65 kg a year (urine 4.13, faeces 0.52), phosphorus 0.44 to 0.61 kg a year | R3 |
| sleep | - | - | - | 7 hours or more a night: adults should "obtain seven or more hours of sleep per night to avoid the health risks of chronic inadequate sleep" | S7 |
| eggs | - | - | - | 274 a year, 0.75 a day: "an estimated per capita consumption of 274 eggs in 2024" | S30 |

**What this means for the air (derived).** The crops make 1.80 kg of oxygen a day (R2), 2.4 times
what the person breathes, so they also take up 2.48 kg of CO2 (1.80 x 44/32), 1.55 kg more than the
person breathes out. That carbon has to come back from the 679 g of dry residue a day (R2) being
eaten by the mushrooms and the composter inside the same air. The air loop closes only together
with the residue loop (correction 11).

## 2. Living: the surface house (5 x 8 m, 3 m tall, R1)

The kitchen is one wall laid to NKBA's landing rules (S4): fridge 0.60 | 0.915 m of prep and landing
(fridge 381 mm and sink 610 mm combined: "taking the longer of the two landing area requirements and
adding 12 (305 mm)", which also gives the "36 wide × 24 deep (914 mm × 610 mm)" prep area "immediately
next to a sink") | sink 0.60 | 0.762 m between sink and cooktop (457 + 305) | cooktop 0.60 | 0.305 m
end landing. **Run 3.78 m** **(derived)**. Worktop 0.60 m deep ("minimum 600 mm") and 0.90 m high
(EN 1116: "850", "900", "950"), 600 mm modules (S5). Aisle 1.2 m: "A minimum 1200mm clear space is
provided in front of and between all kitchen units and appliances" (S3, 2.24b); NKBA's is "at least
42 (1067 mm) for one cook" (S4).

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| fridge-freezer for one, Liebherr CNd 5204 | 0.597 x 0.675 ("185.5 / 59.7 / 67.5 cm", "319 l") | 1.855 | 1.2 m aisle; 1.12 m2 with zone | 575 kWh a year, 65.6 W (EIA "Most used refri-gerators", 1 member) | S9, S6, S3 |
| sink base and sink | 0.60 x 0.60 | 0.90 | 1.2 m; 1.08 m2 | 20 L (kitchen sink 15 + drinking and cooking 5) | S5, S3, R3 |
| cooktop over oven | 0.60 x 0.60 | 0.90 | 1.2 m; 1.08 m2 | cooking 203 kWh a year, 23.2 W; peak 1.2 kW hob + 2.2 kW oven (catalog) | S5, S6, R4 |
| worktop: prep and landings | 1.982 x 0.60 | 0.90 | 1.2 m; 3.57 m2 | - | S4, S5, S3 |
| microwave (luxury, on the worktop) | on worktop | - | - | 85 kWh a year, 9.7 W | S6 |
| slimline dishwasher (luxury) | under worktop (EN 1116 recess 450 mm) | - | - | 66 kWh a year, 7.5 W | S5, S6 |
| dining table for one and a guest | 0.80 x 0.80 ("dining table 800 x length shown") | 0.75 | a chair zone on two sides: NKBA "32 (813 mm)" with no traffic behind; 1.94 m2 | - | S3, S4 |
| double bed (comfort) | 1.50 x 2.00 ("Principal bedroom double bed 2000x1500") | 0.68 | "750mm wide to both sides and the foot of the bed" (2.25b): 3.0 x 2.75 = 8.25 m2 | - | S3, R4 |
| single bed (bare) | 0.90 x 1.90 ("single bed 1900x900") | 0.50 | 750 mm "to one side of each bed" (2.25d): 3.14 m2 | - | S3, R4 |
| bedside table | 0.40 x 0.40 | 0.6 (judgement) | - | - | S3 |
| double wardrobe | 1.20 x 0.60 ("double Wardrobe 600x1200") | 2.00 | 0.75 m (judgement, after ADM's 750 mm zones); 1.62 m2 | - | S3, R4 |
| chest of drawers | 0.75 x 0.45 | 0.8 (judgement) | 0.75 m; 0.90 m2 | - | S3 |
| armchair (luxury) | 0.85 x 0.85 ("Arm chair ... 850x850") | 0.9 (judgement) | - | - | S3 |
| turning space in living | 1.50 x 1.50 ("Turning circle; or 1500x1500") | - | may overlap other zones | - | S3; ADA "60 inches (1525 mm) diameter minimum" S1 |
| command seat at the trunk's screens | 1.05 x 0.50 ("desk and chair 500x1050") | 1.2 (judgement) | 0.75 m behind (judgement); 1.31 m2 | 47 W, using EIA's "All TVs and related" (412 kWh a year) as a stand-in for the screens | S3, S6 |
| house lighting | - | - | - | 435 kWh a year, 49.6 W | S6 |
| the trunk | 1 x 1 | 3 | - | power, water, drains, coolant, air, data | R1 |
| the way between levels | 2 x 2 (square C) | 3 | - | sized by another scan | R1 |

**The wet corner (square D, 3 x 3 m):**

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| urine-diverting dry toilet, Separett Villa (art. no 1067) | 0.456 x 0.672 ("Width: 456 mm (18")", "Length: 672 mm (26,5")") | 0.541, seat 0.44 | WC access zone 1100 mm deep (ADM Diagram 2.5); ADA wheelchair: "60 inches (1525 mm) minimum ... from the side wall and 56 inches (1420 mm) minimum ... from the rear wall" | no flush water; fan "12 V, 2.5 W", "0.06 kWh /day, 21,9 kWh/year"; "Solid waste container: 23 L"; urine outlet Ø32 mm, vent Ø75 mm | S10, S3, S1 |
| shower | 0.915 x 0.915 inside (ADA transfer shower "36 inches (915 mm) by 36 inches (915 mm) clear inside") | 2.10 | "36 inches (915 mm) wide minimum by 48 inches (1220 mm) long minimum measured from the control wall" | 35 L | S1, R3, R4 |
| wash basin | 0.60 x 0.45 ("Wash hand basin 600x450") | rim at most 0.865 (ADA 606.3) | ADA forward approach 0.76 x 1.22 m | 5 L | S3, S1, R3 |
| washer-dryer | 0.60 x 0.60 | 0.85 | ADA 611.2 parallel approach, 0.76 x 1.22 m | washer 46 + dryer 391 kWh a year, 49.9 W; 11 L | R4, S1, S6, R3 |
| water heater (or a heat-pump unit below deck) | 0.55 x 0.55 | 1.50 | 0.6 m (judgement) | 1,427 kWh a year, 162.8 W (EIA electric water heating, 1 member) | R4, S6 |
| shared turning circle | 1.50 diameter | - | "1500mm diameter clear turning circle - may overlap with shower"; "Access zones may overlap except where noted" | - | S3 |

**Does it fit in 40 m2? (derived)**

| part | comfort (m2) | bare (m2) |
|---|---|---|
| living square E: kitchen 6.85 (6.30 with NKBA's aisle at bare), table 1.94 (1.29 with one chair), bed 8.25 (single 3.14), wardrobe 1.62, chest 0.90, bedside 0.16, armchair 0.72 (none at bare), turning 2.25 | 22.69 of 25 | 15.66 of 25 |
| command seat, square B | 1.31 of 1 | 1.31 of 1 |
| wet corner D: four fittings 1.77 + one shared 1.5 m turning circle 2.25 | 4.02 of 9 | 4.02 of 9 |
| trunk A and the way between levels C | 5.00 | 5.00 |
| **total furnished floor** | **33.0 of 40** | **26.0 of 40** |

The 7.0 m2 left at comfort holds the walls, the door, the entry and the routes between the zones. The
command seat borrows 0.3 m2 from E, so E keeps 2.0 m2 spare. The fit is as one open room: a walled
double bedroom to England's standard ("at least 11.5m2", 2.75 m wide, S2) would leave E only about
4.7 m2 beyond the kitchen and table. To England's standard, a one-bedroom, one-person, one-storey
home is "39 (37)" m2, the 37 "Where a 1b1p has a shower room instead of a bathroom", with 1.0 m2 of
built-in storage, and its area "includes partitions, structural elements, cupboards, ducts, flights
of stairs and voids above stairs" (S2). The 40 m2 house passes, and its 3 m height clears the "2.3m"
minimum (S2).

## 3. The machines (below deck)

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| electrolyser: Proton OnSite HOGEN GC 600, a lab hydrogen generator | 0.368 x 0.521 ("Width 14.5 in", "Depth 20.5 in"); 0.6 x 0.6 in a vented cabinet (judgement) | 0.229 ("Height 9 in"), 27 kg ("60 lbs") | 0.9 m; 0.90 m2 | "Flow Rate 600 ml/min" of hydrogen = 864 L a day, so 0.58 to 0.62 kg of oxygen **(derived)**; at R1's 0.2 kg a day and 6.5 kWh a kg, 1.3 kWh, 54 W; 0.23 L of water (stoichiometry, **derived**) | S11, R1 |
| metal powder-bed printer: Xact Metal XM200C | 0.61 x 0.61 ("24 x 24 x 51 in³ ... (610 x 610 x 1,295 mm³)") | 1.295, about 205 kg (450 lb) | 0.9 m; 0.92 m2 | "1.5 kW, 2.0 kW Peak"; 100 W fibre laser; build 127 x 127 x 127 mm; steels, Inconel, CoCr, bronze, copper | S14 |
| metal powder handling: sieve, depowdering, inert gas bottles | 1.0 x 0.6 (judgement) | 1.2 (judgement) | 0.9 m; 1.50 m2 | - | J |
| CNC mill: Tormach PCNC 440 on its stand | 1.1 x 0.9 ("42" × 36" (1.1 m × 0.9 m)") | 1.8 ("72" (1.8 m)"), 272 kg ("600 lb (272 kg)") | 0.9 m; 1.98 m2 | spindle "0.75 hp (0.56 kW)"; single-phase 115 V, "Dedicated 15 A breaker" | S15 |
| ceramic printer: Lithoz CeraFab Lab L30 | 0.75 x 0.55 ("Size L x W x H (m) 0.75 x 0.55 x 1.60") | 1.60, 250 kg ("Weight (kg / lbs) 250 / 551") | 0.9 m; 1.09 m2 | power not published; build 76 x 43 x 170 mm | S17 |
| sintering kiln: Nabertherm LHT 04/17 | 0.450 x 0.475 outside; 0.6 x 0.6 on a stand (judgement) | 0.61 (+0.335 with the door open) | 0.9 m; 0.90 m2 | 1,750 °C, 4 L, 3.40 kW, single-phase, 39 kg (table row "LHT 04/17 \| 1750 \| 160 \| 175 \| 160 \| 4 \| 450 \| 475 \| 610+335 \| 3.40 \| 1-phase \| 39") | S18 |
| maker bench, holding the next three | 1.80 x 0.70 | 0.85 (work surfaces 710 to 865 mm, ADA 902.3) | 0.9 m; 2.88 m2 | - | R4, S1 |
| polymer printer: Prusa CORE One (on the bench) | 0.415 x 0.444 ("415 × 444 × 555 mm") | 0.555, 22.5 kg | on the bench | "PLA: 90W / ABS: 110W"; build 250 x 220 x 270 mm | S16 |
| shredder: 3devo SHR3D IT (on the bench) | 0.55 x 0.31 ("550 x 310 x 260 (l x w x h)", ex hopper) | 0.26 + hopper | on the bench | "Energy consumption: 1100 Watt"; "5,1 kg per hour / 4 liter per hour" | S19 |
| filament extruder: 3devo Filament Maker TWO (on the bench) | 0.606 x 0.258 ("606 x 258 x 526 mm") | 0.526 | on the bench | "Average: 300–400 W, Maximum: 1300 W" (Wevolver); "Max. 1400 W" (Filament2Print) | S20 |
| metal recycler (powder from scrap) | not published: Amazemet: "Space requirements depend on the system's configuration and optional modules." | - | - | batches "typically ranging from a few to a few hundred grams" | S21 |
| **refinery**: crusher, bake-out kiln, hydrogen reduction, gas cleanup | **3.0 x 2.0 (judgement; no product)** | 2.5 (judgement) | 0.9 m; 8.70 m2 | 3 to 10 kW (judgement). Needs 2.7 to 11 kg of rock a day (1 to 4 t a year, R1, **derived**). Nearest real piece: Carbolite HTR 11/150 rotary reactor, 1,100 °C, 2.6 kW, 950 g a batch, about 100 kg; size not in its manual | J, S22, R1 |
| greywater recycler: Hydraloop H300 | 0.80 x 0.36 ("800 x 360 x 1990") | 1.99 | 0.9 m; 1.01 m2 | "360 liters per day", "280 kWh per year" (31.9 W), "Up to 4 people", "29 to 50 dB". "On 8 December 2026, Hydraloop International B.V. and Hydraloop Systems B.V. were declared bankrupt." | S23 |
| drinking-water polisher | 0.28 x 0.28 | 0.70 | 0.6 m; 0.25 m2 | 13 W | R4 |
| CO2 scrubber, the backup for a crop failure | 0.8 x 0.4 (catalog; size unsourced) | 1.2 | 0.9 m; 1.04 m2 | 860 W (CDRA figure in the catalog) | R4 |
| garden condenser: fan coils, Carrier 42CT class | 1.831 x 0.56 each, hung from the ceiling | 0.242 | none on the floor | 325 W each (catalog). Takes back 343.4 L a day at 27 Wh a litre: 9.27 kWh, 386 W average **(derived)**; latent heat 9.7 kW average at 2,450 kJ/kg **(derived)**. How many units: not sized | R4, R2 |
| bioreactor, today a composter: Joraform JK400 | 1.397 x 0.81 ("139.7cm (55in) L x 81cm (32in) W x 134cm (53in) H") | 1.34 | 0.9 m; 2.39 m2 | "approx. 400 litres"; "Operating capacity: 50-80 litres of compost per week"; hand-turned, 0 W | S24 |
| urine store for the bioreactor | 0.6 x 0.6 (judgement) | 0.9 (judgement) | 0.6 m; 0.72 m2 | 1.42 L of urine water a day (R3) | J |
| mushroom cabinets x 2, North Spore BoomRoom class; one shelf under a UV lamp for vitamin D | 0.69 x 0.48 each (27 x 19 in; search-result summary only) | 1.60 (63 in) | 0.9 m; 0.95 m2 each | the vitamin D shelf needs 0.72 m2 (R2): one catalog shelf (1.2 x 0.6), or three BoomRoom shelves of 0.65 x 0.44 m **(derived)**; residue taken as substrate 203 g dry a day (R2) | S25, R2, R4 |
| electronics bench | 1.80 x 0.70 | 0.85 | 0.9 m; 2.88 m2 | 150 W | R4 |
| workbench | 1.80 x 0.70 | 0.85 | 0.9 m; 2.88 m2 | - | R4 |
| battery bank, about 4 kWh (the power scan sizes it) | 0.60 x 0.50 | 0.90 | 0.9 m; 0.84 m2 | - | R4 |

**Why the printer-mill is two machines.** The only real powder-bed printer that also mills, the
Matsuura LUMEX Avance-25, measures "3200 × 4650 × 2050 mm" and weighs "4500 kg" (S13); its largest
part is 256 x 256 x 185 mm, with a 400 W laser as standard (S13, 2017 release). It is wider than
R1's largest machine rectangle (3 x 5 m) before any clearance. A small powder printer (XM200C) and a
small mill (PCNC 440) do the same two jobs in 2.9 m2 with zones **(derived)**.

**The space-grade reference for the electrolyser.** The ISS's oxygen generator: "At 46.9 A, the cell
stack generates oxygen at 20.4 lb/day (9.25 kg/day). This can support 10.88 crew" (S12). One person
needs about a tenth of that.

**The makers' peak draw (derived).** With every maker running at once: XM200C 2.0 kW peak, PCNC 440
0.56, kiln 3.4, CORE One 0.11, shredder 1.1, extruder 1.4 (maximum), electronics bench 0.15 =
**8.72 kW**, plus the refinery's 3 to 10 kW (judgement) = **11.7 to 18.7 kW**, plus the Lithoz printer,
whose draw is not published.

## 4. The garden (surface, under glass)

The start garden of R2, in 47 beds of 2 x 1 m. Floor: R1 allows x1.3 for paths; R2's own bed block
lays each 2 m2 bed on a 2.1 x 1.6 m pitch with "0.6 m paths", x1.68 **(derived)**. Heights from NC
State's Plant Toolbox (S34), whose rows read like the carrot's "Height: 0 ft. 3 in. - 3 ft. 0 in.";
the bed adds 0.4 m (R4).

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| soybean, 39 m2 | 39 m2 canopy; floor 50.7 (x1.3) or 65.5 (x1.68) | 0.3 to 0.6 (1 to 2 ft); USDA "Height, Mature (feet)=3.0" | 0.6 m paths | light 4.51 kW; 183.3 L to the air | R2, S34, S35 |
| peanut, 18 m2 | 18; 23.4 or 30.2 | 0.23 to 0.46 (9 in to 1 ft 6 in) | 0.6 m | 2.08 kW; 49.9 L | R2, S34 |
| potato, 13 m2 | 13; 16.9 or 21.8 | 0.3 to 0.6 (1 to 2 ft) | 0.6 m | 1.51 kW; 52.0 L | R2, S34 |
| cauliflower, 13 m2 | 13; 16.9 or 21.8 | 0.25 to 0.6 (10 in to 2 ft, Brassica oleracea) | 0.6 m | 1.51 kW; 30.4 L | R2, S34 |
| tomato, 2 m2 | 2; 2.6 or 3.4 | 0.3 to 3.05 (1 to 10 ft): an unpruned vine needs the 5 m house | 0.6 m | 0.23 kW; 5.5 L | R2, S34 |
| strawberry, 2 m2 | 2; 2.6 or 3.4 | 0.15 to 0.3 (6 in to 1 ft) | 0.6 m | 0.23 kW; 4.4 L | R2, S34 |
| kale, 1 m2 | 1; 1.3 or 1.7 | 0.25 to 0.6 (Brassica oleracea) | 0.6 m | 0.12 kW; 4.5 L | R2, S34 |
| carrot, 1 m2 | 1; 1.3 or 1.7 | 0.08 to 0.9 (3 in to 3 ft) | 0.6 m | 0.12 kW; 1.8 L | R2, S34 |
| onion, 1 m2 | 1; 1.3 or 1.7 | 0.3 to 0.46 (1 to 1.5 ft) | 0.6 m | 0.12 kW; 1.7 L | R2, S34 |
| garlic, 1 m2 | 1; 1.3 or 1.7 | 0.3 to 0.46 (1 to 1.5 ft) | 0.6 m | 0.12 kW; 2.5 L | R2, S34 |
| lettuce, 1 m2 | 1; 1.3 or 1.7 | 0.15 to 0.3 (6 in to 1 ft) | 0.6 m | 0.12 kW; 2.1 L | R2, S34 |
| bell pepper, 1 m2 | 1; 1.3 or 1.7 | 0.3 to 1.12 (1 ft to 3 ft 8 in) | 0.6 m | 0.12 kW; 2.8 L | R2, S34 |
| bean, 1 m2 | 1; 1.3 or 1.7 | not verified (NC State gives none) | 0.6 m | 0.12 kW; 2.5 L | R2 |
| **crops, total** | **94 m2 canopy; 122.2 floor (x1.3) or 157.9 (x1.68)** | tallest 3.05 + 0.4 bed | | **10.88 kW of light (261.1 kWh a day, R2); 343.4 L a day to the air** | R2 |
| dwarf fig 'Petite Negri' x 2 | 1.5 x 1.5 each in a pot (judgement); in the ground "Space plants at least 10 feet apart" | 1.2 to 1.8 ("grows to 4-6 ft. in height") | - | pot "minimum of 15 gallons" (57 L); 260 W of light each **(derived)** | S32, J |
| citrus on Flying Dragon rootstock x 2 | 1.8 x 1.8 each: Flying Dragon allows "an in-row spacing of 5–7 feet" (1.5 to 2.1 m) | about 2.1 (judgement) | - | 375 W each **(derived)** | S33, J |
| Dwarf Cavendish banana | 2.0 x 2.0: spread "1.5-2.5 metres" | 2.5 to 4 ("2.5-4 metres"): the 5 m house | - | 463 W **(derived)** | S31 |
| **trees, total** | **15.0 m2 of footprints (derived); R1 allows 23 m2** | | | 1.73 kW on 15 m2 **(derived)**; R1 2.7 kW on 23 m2 | R1 |

The tree footprints from these sources come to 11 to 33 m2 **(derived: figs 2 x 2.25 to 9, citrus
2 x 2.25 to 4.4, banana 2.25 to 6.25)**; R1's 23 m2 sits inside that range.

## 5. Hens (surface)

**How many.** A layer gives "5-7 eggs per week per layer, or about 250 eggs per year, depending on
breed", and "Egg production decreases about 10-20% every year" (S28). A commercial Leghorn "lays
about 265 eggs per year, with backyard breeds laying fewer" (S29). One person eats 274 a year
(S30), so 1.1 hens in a hen's first year and 1.4 by its second **(derived: 274 ÷ 250, 274 ÷ 200)**.
But "Chickens are highly social and should be kept in groups of at least three hens" (S27). **Three
hens**, giving 600 to 750 eggs a year, 1.6 to 2.1 a day, about twice what one person eats
**(derived)**; the rest is trade.

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| coop for 3 hens | 1.0 x 1.0 (judgement, rounding up PetMD's 0.70 to 0.84 m2) | 1.2 (judgement) | 0.75 m for the keeper (judgement); 1.75 m2 | 3 x 0.25 L of water = 0.75 L | S27, S26, R8, J |
| what the coop must hold | PetMD "2.5–3 square feet of indoor space" a hen (0.23 to 0.28 m2); RSPCA "must not exceed 9 laying hens per m2 of usable area" (0.33 m2 for 3); Certified Humane 0.14 m2 a hen (R5) | - | - | one nest box: RSPCA "not less than 1 per 5 hens", PetMD "One nesting box should be provided for every three to four hens"; perch 0.45 m (RSPCA "not less than 15cm per hen") to 0.9 m (PetMD "12-inch-long perch") | S27, S26, R5 |
| range for 3 hens | 30 m2 at 10 m2 a hen (Certified Humane Pasture Raised, R5); 15 m2 at RSPCA's "2,000 hens per hectare over the life of the flock" | - | - | grass, under the sunline | R5, S26 |
| feed for 3 hens | not placed anywhere yet: 36 to 90 m2 of grain under the sunline **(derived)** | - | - | 105 kg dry matter a year (3 x 0.096 kg a day, R8) to 164 kg as fed (3 x 100 to 150 g a day, Alabama Extension in R5) **(derived)** | R8, R5 |

The feed area (derived): R1 section 10.3 grows "4.1 to 7.2 kg of dry matter per m2 a year" of whole
plant; at a grain harvest index of 0.4 **(judgement)** that is 1.6 to 2.9 kg of grain a m2, so 12 to
30 m2 a hen. Kitchen scraps and the spent mushroom substrate lower it; the ship's farms could supply
it instead.

## 6. Storage (below deck)

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| one year of dry food on one rack | 0.92 x 0.615 (catalog steel shelf) | 2.438 | 0.9 m; 1.39 m2 | 0.681 kg a day x 365.25 = 249 kg; at soybeans' 772 kg/m3 that is 0.32 m3 loose, about 0.5 m3 packed (judgement) | R3, R4, S38, S39 |
| freezer for the cellar (luxury) | 0.84 x 0.57 | 1.80 | 0.9 m; 1.23 m2 | 539 kWh a year, 61.5 W (EIA "Separate freezers", 1 member) | R4, S6 |
| spare parts rack | 0.92 x 0.615 (judgement: one rack) | 2.438 | 0.9 m; 1.39 m2 | - | R4, J |
| feedstock rack: filament, pellets, metal powder, ceramic slurry | 0.92 x 0.615 (judgement: one rack) | 2.438 | 0.9 m; 1.39 m2 | - | R4, J |
| rock bin, 1 m3 | 1.048 x 1.256 (the 1,000 L tote's footprint) | 1.202 | 1.2 m for a pallet truck (judgement); 2.57 m2 | holds about 1.1 t; one person's 1 to 4 t a year (R1) is 0.9 to 3.6 m3 at "Bulk Density: 1.10 g/cm3" (S36), so one bin lasts 3 to 13 months **(derived)** | R4, S36, R1 |
| water reserve, 1,000 L tote | 1.048 x 1.256 | 1.202 | 0.9 m; 2.26 m2 | about 1.2 m3 wanted (judgement): 90 days of 2.5 L drinking + 7 days of the 85 L household + 1 day of the garden's 343 L = 1,163 L **(derived)**. Ready.gov's floor: "Store at least one gallon of water per person per day for several days, for drinking and sanitation." | R4, S8, J |
| nutrient solution tote | 1.048 x 1.256 (judgement) | 1.202 | 0.9 m; 2.26 m2 | - | R4, J |

Rock as solid cobble is denser: Orgueil's bulk density is 1.58 ± 0.03 g/cm3 (S37), so 1 to 4 t is
0.63 to 2.5 m3 **(derived)**. The loose simulant figure is the right one for a bin.

## 7. Computer (placeholder)

| item | footprint (m) | height (m) | clearance | daily flows or power | source |
|---|---|---|---|---|---|
| home server or computer | 0.40 x 0.50 | 0.60 | 0.6 m; 0.44 m2 | 30 W | R4 |

## 8. Totals

| group | level | footprint (m2) | with zones (m2) | against | status |
|---|---|---|---|---|---|
| surface house, comfort | surface | - | **33.0** | 40 m2 house (R1): 7.0 m2 left for walls and routes | derived |
| surface house, bare | surface | - | **26.0** | 40 m2 | derived |
| garden crops | surface | 94 canopy | **122.2 (x1.3) or 157.9 (x1.68)** | warm 61 + cool 33 m2 canopy (R1) | canopy repo, floor derived |
| trees (2 figs, 2 citrus, 1 banana) | surface | 15.0 | 15.0 to 23 | 23 m2 (R1) | derived and repo |
| **under glass, total** | surface | | **145 to 181** | 361 m2 of glass (R1): 2.0 to 2.5 times | derived |
| hens: coop and range | surface | 31.0 | **31.75** | 313 m2 of open grass (R1) | derived |
| hens' feed grain (not placed) | surface | 36 to 90 | 36 to 90 | nowhere in R1 | derived (judgement in it) |
| machines | below | 16.0 (refinery 6.0) | **32.8** (refinery 8.7) | squares F and G below (R1) | derived (judgement in it) |
| storage | below | 6.1 | **12.5** | E cellar, H west racks (R1) | derived |
| computer | either | 0.2 | 0.44 | - | derived |
| **below deck, total** | below | **22.3** | **45.7** | a 714 m2 plot | derived |

Before a freight aisle (a 1.2 m aisle along the machine row would be judgement), one person's
machines and stores fill about 6% of the plot's underside **(derived)**. The underside's size is
set by freight and the ship, not by one person's machines.

**Daily power (derived):** household appliances 351 W average at bare (8.4 kWh a day: fridge,
cooking, water heating, washer, dryer, lighting) and 430 W at comfort (10.3 kWh a day, adding the
freezer, microwave and dishwasher), against the repo's solo-home 8.7 kWh a day (R7). Garden light
10.88 kW for the crops and about 2.7 kW for the trees (R2, R1). Condensers 386 W. Electrolyser 54 W.
Greywater 32 W. Makers 8.7 kW at their peak, 11.7 to 18.7 kW with the refinery.

**Daily water (derived):** household 71 L with the dry toilet, all of it greywater within the H300's
360 L; the garden's 343.4 L transpired and condensed back; electrolysis 0.23 L; hens 0.75 L.

**Heights by level:** house 3 m (tallest: shower 2.10, wardrobe 2.00, fridge 1.855); cool house 3 m
(tallest crop 0.9 m on a 0.4 m bed); warm and tropical houses 5 m (tomato 3.05 m, banana 4 m);
below deck 3 m holds every item (racks 2.44 m, refinery 2.5 m judged, H300 1.99 m, mill 1.8 m).
Heaviest single pieces: the mill 272 kg, the ceramic printer 250 kg, the powder printer about 205 kg,
and a full rock bin about 1.1 t.

## 9. What changes in minimum-home.md if these numbers stand

1. **Hens (section 5.1, lines 326 to 327, and section 16 item 3, lines 972 to 973).** Now: "How many
   hens one person keeps waits for an egg-yield source." Change to: three hens, the social minimum
   (S27); 1.1 to 1.4 hens would cover the eggs (S28, S29, S30; derived). Coop about 1 m2 with one
   nest box and 0.9 m of perch; range 30 m2 at 10 m2 a hen (R5) or 15 m2 at RSPCA's figure (S26).
   Add the feed, 105 to 164 kg a year (derived), which no area in the plan carries yet: 36 to 90 m2
   of grain, or a delivery. The older one-person plan in the room program (R6) has "six hens on
   62 m2 with a 2 x 2 m hen house"; three hens halve that.
2. **The printer-mill (section 7, line 544, with line 219's "1 x 1, 1 x 2, 2 x 3 or 3 x 5 m").**
   Now: "Metal printer-mill | F | prints metal parts from powder and mills them true". The one real
   machine of that kind is "3200 × 4650 × 2050 mm" and "4500 kg" (S13), too wide for a 3 x 5 m
   rectangle. Change to two machines: a powder-bed printer (XM200C class, 0.61 x 0.61 m, S14) in a
   1 x 2, and a CNC mill (PCNC 440 class, 1.1 x 0.9 m, S15) in a 2 x 3.
3. **The makers' power (section 12, line 810).** Now: "the makers at full tilt | about 30 kW
   (judgement; no source yet)". One person's makers from datasheets peak at 8.72 kW, 11.7 to 18.7 kW
   with a refinery that has no product (derived; section 3). A five-person household sharing one
   set can keep 30 kW, now with sources for most of it.
4. **The electrolyser (section 7, line 537, and line 170).** Line 170: "The electrolyser makes up
   the small shortfall, about 0.2 kg a day at 6.5 kWh a kg ... and is the backup with the scrubber".
   A real small unit exists: the HOGEN GC 600 (0.37 x 0.52 x 0.23 m, 27 kg, S11) makes 0.58 to 0.62
   kg of oxygen a day (derived), three times the shortfall but 76 to 81% of the 0.762 kg a person
   breathes. As the backup for a crop failure, plan two.
5. **The bioreactor (section 7, line 538, and section 5.1 line 313).** Now: "in part (composter)".
   A household tumbler (Joraform JK125: "up to 1.5kgs daily", S24) is a kitchen-scrap composter;
   the garden alone leaves 679 g of dry residue a day (R2), several kilograms fresh (judgement).
   Size it as the JK400 class at least (1.40 x 0.81 x 1.34 m, "approx. 400 litres", S24). Whether
   one is enough needs a residue bulk density, which this scan did not find.
6. **Section 7's Square column disagrees with section 5.1.** Section 7 puts the electrolyser, the
   refinery and every maker in F, and the bioreactor and the mushroom cabinet in G; section 5.1's
   table puts the makers under G, the bioreactor under D and the mushroom room under H east. Section
   7's column is the one-level studio's; it should follow section 5.1 or say which plan it is.
7. **The command center (section 5.1, line 312).** Now: "A, B, C | 1, 1, 2 x 2 | the trunk, the
   command center, the stair". Square B is 1 m2; a desk and chair ("500x1050", S3) with a 0.75 m zone
   needs 1.31 m2 (derived). It borrows 0.3 m2 from E, which still has 2.0 m2 spare. Say so.
8. **The garden's floor and its yield basis (section 6, lines 354 to 357).** Now: "Floor with paths
   (x 1.3)", 79 m2 warm and 43 m2 cool. The bed block survival-garden.md section 7 actually lays out
   is x1.68: 102.5 m2 warm and 55.4 m2 cool (derived). Both still fit (the warm house's 169 m2 with
   23 m2 of trees; the cool house's 64 m2). The table should also say that its 94 m2 holds at NASA's
   hydroponic yields: at data/plants.csv's field yields the same plots give "41 percent" of the
   calories, 63% with the peanut counted hydroponic (R2, section 7), so a soil garden needs 149 to
   229 m2 of canopy, 194 to 385 m2 of floor (derived). With the trees' 23 m2 that is up to 321 m2 at
   x1.3, which fits the 361 m2 of glass, and up to 408 m2 at x1.68, which does not (derived).
9. **Rock as volume (section 13, lines 863 to 864, and line 824).** Add: "3 to 4 t" is 2.7 to 3.6 m3
   a year at "Bulk Density: 1.10 g/cm3" (S36); "1 to 2 t" is 0.9 to 1.8 m3; a household's "5 to 20 t"
   is 4.5 to 18 m3 (derived). One 1 m3 bin holds 3 to 13 months for one person.
10. **Confirmed, no change (section 5, line 279).** "5 by 8 m, 40 m2 (a golden rectangle), 3 m tall"
    passes England's 1b1p "39 (37)" m2 and its "2.3m" height (S2), and holds M4(2)'s zones with
    7.0 m2 spare (derived).
11. **The air's wording (line 170).** Now: "The crops, sized for food, make all the oxygen and take
    up all the CO2". They take up 2.48 kg of CO2 a day against the person's 0.924 kg (derived); the
    rest comes back only when the residue is eaten by mushrooms and the composter inside the same
    air, so the composter's CO2 belongs in the air balance.

Also worth adding to section 7: a real urine-diverting toilet exists (Separett Villa, 0.456 x 0.672
x 0.541 m, no flush water, 2.5 W, S10), so "toilet, not diverting" can name its model.

## 10. Not verified, and negative findings

- **North Spore BoomRoom size:** from a search-result summary only; the product page and its JSON
  returned HTTP 429 (too many requests) every time.
- **Bean height:** NC State gives none.
- **Citrus height on Flying Dragon:** the spacing is verified (S33); the 2.1 m height is judgement.
- **Lithoz CeraFab Lab L30 power:** not on its datasheet.
- **HOGEN GC power:** not on LabWrench; the one datasheet found sits under a robots.txt that forbids
  crawling, so it was not used. The electrolyser's energy is R1's 6.5 kWh a kg.
- **LUMEX Avance-25 electrical supply:** found only on a resale listing, not used.
- **Metal powder recycler size:** Amazemet publishes none (S21).
- **Refinery:** no home-scale product exists. The envelope and its power are judgement; the Carbolite
  HTR manual gives power and batch size but not dimensions.
- **Residential code fixture clearances (IRC R307):** the ICC site refused access and the county
  copy found is a picture, so ADA and Approved Document M are used instead. NKBA's bathroom
  guidelines PDF was not served.
- **Residue bulk density** (how many litres the garden's residue fills): not found, so the
  composter's count is judgement.
- **Machine service zone of 0.9 m:** judgement; the electrical code's working space rule was not
  checked.
- **CO2 scrubber size** (catalog, unsourced), **fan-coil count** (capacity not in the catalog), and
  the **trace-contaminant unit** (not looked up) are open.
- **Grain harvest index 0.4** for the hens' feed area: judgement.
- **Hydraloop availability:** the maker was declared bankrupt on 8 December 2026 and takes no
  orders (S23); the size stays a fair guide for the class.

## Sources

Repo (read 2026-12-15):

- **R1** `docs/design/minimum-home.md`
- **R2** `docs/design/survival-garden.md` (section 3 comfort tier, section 7 bed block)
- **R3** `data/closed_loop/person.ron` (BVAD and NASA HIDH figures inside)
- **R4** `data/machines/catalog.ron`
- **R5** `docs/reference/research/2026-11-13-mothership-sizes/README.md` (Certified Humane, Alabama Extension)
- **R6** the room program of 2026-11-13, its decisions now in `docs/design/home-grid.md` section 17
- **R7** `docs/design/closed-loop-test.md` (section 6.3)
- **R8** `data/livestock/care.ron` (chicken: `dry_matter_kg_day: 0.096`, `water_l_day: 0.25`)
- **J** judgement in this scan

Web (fetched 2026-12-15 unless marked):

- **S1** U.S. Department of Justice, "2010 ADA Standards for Accessible Design" (2010), hosted by the U.S. Access Board. https://www.access-board.gov/files/ada/ADA-Standards.pdf (sections 304.3, 305.3, 604.3.1, 606.2 and 606.3, 608.2.1, 611.2, 902.3)
- **S2** UK government, "Technical housing standards: nationally described space standard", published 27 March 2015. https://www.gov.uk/government/publications/technical-housing-standards-nationally-described-space-standard/technical-housing-standards-nationally-described-space-standard
- **S3** HM Government, "Approved Document M, Volume 1: Dwellings", 2015 edition incorporating 2016 amendments (paragraphs 2.24, 2.25, Diagram 2.5, Appendix D furniture schedule). https://assets.publishing.service.gov.uk/government/uploads/system/uploads/attachment_data/file/540330/BR_PDF_AD_M1_2015_with_2016_amendments_V3.pdf
- **S4** National Kitchen & Bath Association, "Kitchen Planning Guidelines with Access Standards" (codes based on the 2015 IRC; guidelines 6, 11, 12, 16, 17, 24). https://kb.nkba.org/uploads/2022/05/Kitchen-Planning-Guidelines.pdf
- **S5** CATAS, Andrea Giavon, summary of UNI EN 1116 (kitchen furniture coordinating sizes). https://catas.com/uploads/media/unien1116-eng.pdf
- **S6** U.S. Energy Information Administration, RECS 2020 Tables CE5.3a and CE5.3b, "Detailed household site electricity end-use consumption", kWh sheets, row "1 member" (data release June 2023, revised March 2024). https://www.eia.gov/consumption/residential/data/2020/c&e/xls/ce5.3a.xlsx and https://www.eia.gov/consumption/residential/data/2020/c&e/xls/ce5.3b.xlsx
- **S7** American Academy of Sleep Medicine, "Seven or more hours of sleep per night: A health necessity for adults", 1 June 2015. https://aasm.org/seven-or-more-hours-of-sleep-per-night-a-health-necessity/
- **S8** Ready.gov (FEMA), "Water". https://www.ready.gov/water
- **S9** Liebherr, CNd 5204 product page. https://www.liebherr.com/en-gb/p/cnd-5204-3011684
- **S10** Separett, "Villa art. no 1067" user and installation manual, hosted by Hornbach. https://media.hornbach.de/hb/installationmanual/as.131412116.pdf
- **S11** LabWrench, "Proton OnSite HOGEN GC". https://www.labwrench.com/equipment/15934/proton-onsite-hogen-gc
- **S12** Takada et al., "Status of the Advanced Oxygen Generation Assembly", ICES-2025-345, 54th ICES, July 2025 (NASA NTRS 20250005808). https://ntrs.nasa.gov/api/citations/20250005808/downloads/ICES_2025_345%20AOGA%20Status%205%2022%2025.pdf
- **S13** Matsuura LUMEX Avance-25: 3Dnatives comparison page (size, weight) https://www.3dnatives.com/3D-compare/en/3d-printers/lumex-avance-25/ ; Matsuura press release, 22 March 2017 https://www.matsuura.co.jp/english/pdf/2017/Matsuura_Press_Release_LUMEX_Avance-25_20170322E.pdf
- **S14** Xact Metal, XM200C technical data (hosted by GoEngineer). https://cdn.goengineer.com/xact_metal_3d_printer_xm200c_technical_data.pdf
- **S15** Tormach, "PCNC 440 machine specifications". https://knowledgebase.tormach.com/pcnc-440/machine-specifications
- **S16** Prusa Research, "Original Prusa CORE One". https://www.prusa3d.com/product/prusa-core-one/
- **S17** Lithoz, CeraFab Lab L30 datasheet (2024). https://www.lithoz.com/wp-content/uploads/2024/08/Lithoz_CeraFab_Lab_L30_WEB.pdf
- **S18** Nabertherm, high-temperature furnaces with MoSi2 heating elements (LHT 04/17 row). https://nabertherm.com/en/products/labor/high-temperature/high-temperature-furnaces-mosi2-heating-elements-1800-degc
- **S19** 3DPrint.com, article on the 3devo SHR3D IT. https://www.3dprint.com/166742/3devo-shr3d-it-rapidpro/
- **S20** 3devo Filament Maker TWO: Wevolver https://www.wevolver.com/specs/filament-maker-two ; Filament2Print https://filament2print.com/en/fdm-accessories/2682-filament-maker-two-3devo.html
- **S21** Amazemet, FAQ (rePOWDER). https://www.amazemet.com/faq/
- **S22** Carbolite, HTR rotary reactor furnace manual (MF30-3.07), hosted by Wolf Labs. https://www.wolflabs.co.uk/document/Carcolite_furnaces_HTR_manual.pdf
- **S23** Hydraloop, "H300" page with the bankruptcy notice of 8 December 2026. https://www.hydraloop.com/h300/
- **S24** Quickcrop: Joraform JK400 https://www.quickcrop.ie/product/joraform-compost-tumbler-jk400 ; JK125 https://www.quickcrop.ie/product/joraform-little-pig-composter-jk125
- **S25** North Spore, BoomRoom (search-result summary only; page refused with HTTP 429). https://northspore.com/products/boomroom-mushroom-grow-tent
- **S26** RSPCA, "RSPCA welfare standards for laying hens", July 2025. https://www.rspca.org.uk/documents/d/rspca/rspca-welfare-standards-for-laying-hens
- **S27** PetMD, "Chicken Care Sheet", Maria Zayas DVM, updated 31 December 2025. https://www.petmd.com/bird/chicken-care-sheet
- **S28** UC Cooperative Extension Sonoma County, Randi A. Black, "Poultry 101" blog, 10 August 2020. https://ucanr.edu/blog/ucce-sonoma/article/poultry-101-backyard-poultry-enthusiasts
- **S29** Oregon State University Extension, PNW 565, James Hermes (2003, reviewed 2023). https://extension.oregonstate.edu/pub/pnw-565x
- **S30** Congressional Research Service, IF12949, updated 14 April 2025. https://www.congress.gov/crs_external_products/IF/PDF/IF12949/IF12949.3.pdf
- **S31** Royal Horticultural Society, Musa acuminata 'Dwarf Cavendish' (AAA Group). https://www.rhs.org.uk/plants/56394/musa-acuminata-dwarf-cavendish-aaa-group-f/details
- **S32** University of Maryland Extension, "Growing Figs in Maryland", updated 20 January 2026. https://extension.umd.edu/resource/growing-figs-maryland
- **S33** UF/IFAS, HS1308, "2026–2029 Florida Citrus Production Guide: Rootstock and Scion Selection". https://ask.ifas.ufl.edu/publication/HS1308
- **S34** NC State Extension Gardener Plant Toolbox: glycine-max, arachis-hypogaea, solanum-tuberosum, brassica-oleracea, solanum-lycopersicum, fragaria-x-ananassa, daucus-carota-subsp-sativus, allium-cepa, allium-sativum, lactuca-sativa, capsicum-annuum. https://plants.ces.ncsu.edu/plants/
- **S35** USDA NRCS PLANTS, Glycine max (GLMA4) characteristics. https://plantsservices.sc.egov.usda.gov/api/PlantCharacteristics/79390
- **S36** UCF CLASS Exolith Lab, CI simulant fact sheet (August 2018). https://sciences.ucf.edu/class/wp-content/uploads/sites/23/2018/08/Spec_CI.pdf
- **S37** Metzger and Britt, arXiv 1912.10622 (Orgueil bulk density after Consolmagno and Britt 1998). https://arxiv.org/pdf/1912.10622
- **S38** NIST Special Publication 811, Appendix B.9: "bushel (U.S.) (bu) | cubic meter | 3.523 907 E-02". https://www.nist.gov/pml/special-publication-811/nist-guide-si-appendix-b-conversion-factors/nist-guide-si-appendix-b9
- **S39** USDA NRCS, Agricultural Waste Management Field Handbook, chapter 6, Table 6-6 ("wheat and soybeans 60" lb a bushel), as quoted in `data/garden/nutrients.ron`. 60 lb ÷ 0.0352 m3 = 772 kg/m3 (derived).

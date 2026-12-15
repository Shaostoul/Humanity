# The underside: how tall it should be, and how the floor deck above it is carried

**Dated 2026-12-15** (every source read on 2026-12-15). Research for
[the mothership master plan](../../../design/mothership-master-plan.md) (1.3, 1.6, 3.2, 3.9, 3.11),
[ship geometry](../../../design/ship-geometry.md) (section 4: "How deep that band is per drum class
is data, decided with the drum's structure") and [the minimum home](../../../design/minimum-home.md)
(section 5: two levels). It builds on
[the 2026-11-13 sizes research](../2026-11-13-mothership-sizes/README.md) (the craft classes of its
section 2 and the hoop formula of its section 6) and never redoes them.

The operator, 2026-12-15, verbatim: "Each homestead gets its own small elevator/ramp between the top
and bottom floors. So each point on the drum would be a person and elevator. The bottom layer could
be fairly tall to accomodate the industrial stuff like shipping battlemechs, spaceships, people, and
literal tons of resources around. ... I'm guessing everything will be line a nice neat grid over the
whole surface of the drum of elevators dotted about."

Every figure names its source (section Sources, S1 to S27, plus the repo's own documents). My own
arithmetic is marked **(derived)**, my judgement **(judgement)**. A negative finding is recorded as
carefully as a positive one. The derived numbers come from one script, kept in this session's
scratchpad, whose inputs are all listed in the text.

## Short answer

- **Recommended clear height: 13 m.** It is the tallest underside whose stored goods can still be
  protected by sprinklers at the ceiling alone: NFPA 13's ceiling-only ESFR protection stops at a
  **13.7 m (45 ft) ceiling with storage up to 12.2 m (40 ft)** (S13, S14); above that every rack needs
  sprinklers inside it (S16). 13 m is also what modern warehouses are built to (new UK warehouses
  averaged **11.5 m** in 2025, S6), and it takes the C-130-class craft (11.84 m) towed, the largest
  haul truck with its body down (canopy 7.79 m, S8), containers three high, and walkers up to about
  25 t of the build of the real walker Method-2, standing upright.
- **The stack, outward from the ground (derived):** ground at 250 m (1 g), then 5 m of soil, deck and
  deck structure, then the 13 m underside (ceiling at 255 m, 1.02 g; floor at 268 m, **1.072 g**),
  then a 2 m floor zone (an inner bottom over the hull's frames, like a ship's double bottom, S24),
  and **the hull at 270 m**.
- **What it costs (derived, at the repo's 200 MPa):** the hull wall goes from 17.5 cm (floor on the
  hull at 250 m) to **22.7 cm**, the hull steel from 4.33 to **6.06 million tonnes**; the drum holds
  **65 million m3 more air** (79,000 t, 17% more); the non-spinning water shield grows by about
  **3.2 million tonnes** at the decided 10 t/m2; the deck and inner bottom add about 3.3 million
  tonnes (judgement). 8 m would save about 1.3 million tonnes of that and 21 m would add 2.1 million.
- **The deck:** it carries about 31 kN/m2 (the decided 2.6 t/m2 plus about 0.5 t/m2 of its own
  steel). Steel trusses span economically at 10 to 15 times their depth (S17). **Yes, the columns
  can sit on a neat grid with every home's lift-and-utility core as one column:** on the one-person
  plot (21 x 34 m), one core per plot gives spans of 34 and 21 m, trusses about 3.4 m deep, about
  22 MN per core (derived). Wide clear spans go in **boulevards under the farm bands, greenbelts and
  landings**, where no home needs a core; a 45 m clear span needs trusses **3.0 to 4.5 m deep**
  (derived from S17), which fits the same 3.5 m structure zone at a span-to-depth of 13.
- **Taller needs go up, not out:** where something needs more than 13 m (the tallest walkers, reach
  stackers whose boom rises to 18.2 m, 4-high straddle carriers at 15.7 m, a haul truck tipping at
  15.5 m, high-bay automated stores), the deck opens and a top-side "special building" (the
  operator's own allowance, master plan 1.6) rises over that bay. This keeps the drum's whole hull
  at 270 m instead of 278 m.
- **Walkers:** no free-walking legged machine heavier than **7 t** was found (LW-Mononofu, 8.5 m,
  S11; the 18 m, 25 t Gundam statue is held up by a carrier rig, S12). Scaled from the real
  machines, a 100 t walker is **13 to 21 m tall** depending on how stocky the game draws it
  (derived); that is the operator's choice (open choice 2).
- **Health note:** NASA's 1977 settlement study specified that people living permanently in space
  "should live between 0.9 g and 1 g" (S26). The underside floor at 1.07 g is outside that band;
  spinning a little slower (1.83 rpm) would put the underside at 1.0 g and the ground at 0.93 g
  (open choice 3).

## How this was read

- **Robots first.** Each host's robots.txt was read before any page on it (the rules for Claude-User,
  ClaudeBot, anthropic-ai and the wildcard). Not used because they refuse those readers:
  logisticsmgmt.com and bisnow.com (ClaudeBot refused), up.codes (refuses Claude-User), phys.org
  (ClaudeBot refused under /news/), methodarchitecture.com (its whitepaper sits under a disallowed
  path). Not readable: FM Global's site (no answer), cbre.com (robots.txt 403), the FM data sheet
  copies on eure-et-loir.gouv.fr (403) and biznet.ct.gov (bot block), hapag-lloyd.com pages (403),
  the Mapletree Kobe page (403), the IStructE journal page (403), the Japan Times (402), the
  Hapag-Lloyd booklet copy at uni-hamburg.de (moved), a Linde forklift datasheet (served HTML).
- **Paywalled standards** (ISO 668, NFPA 13, ASME A17.1, BRE Digest 437, MARPOL) were read through
  free primary-adjacent copies: NFPA's own free interim amendment, makers' datasheets, a city
  bulletin, a classification society's interpretation, the steel industry's journal, and for ISO 668
  only an encyclopedia summary. Each is named where used.
- **PDF tables whose columns the text extraction separated** (Konecranes, Kalmar, Liebherr) were
  matched label to value by order and checked against a second figure on the same page; each is
  marked.

## 1. What must fit, with real envelopes

### 1.1 Freight containers (ISO 668)

ISO 668:2020 itself is paid; its external sizes were read from the encyclopedia's summary table
(S1, a reputable summary, medium confidence on cell positions):

| Container | External length | Width | Height | Max gross |
|---|---|---|---|---|
| 20 ft (1CC) | "6.058 m" | "2.438 m" | "2.591 m" | "36,000 kg" |
| 40 ft (1AA) | "12.192 m" | "2.438 m" | "2.591 m" | "36,000 kg" |
| 40 ft high cube (1AAA) | "12.192 m" | "2.438 m" | "2.896 m" | "36,000 kg" |

S1 also: "The worldwide standard heights are 8 feet 6 inches (2.6 m) and 9 feet 6 inches (2.9 m)".
High-cube stacks (derived): 2 high 5.79 m, 3 high 8.69 m, 4 high 11.58 m, 5 high 14.48 m.

### 1.2 Container handling

| Machine | Figure (quoted) | What it means for the ceiling | Source |
|---|---|---|---|
| Reach stacker, Kalmar DRU450 (45 t) | lift height "Duplex 2-stage 5/5 (H4 = 1,15-15,1m/1,25-15,2m)"; "Duplex 2-stage 6/5 (H4 = 1,15-16,2m/...)"; "Boom height, min - max" 4700 - 18200 mm (matched by order); stacking row 1-2-3 "5/5 - 5/4 - 4/3" (8'6" / 9'6") | stacks 5 high, but its boom rises to **18.2 m** | S2 |
| Straddle carrier, Konecranes Noell, "3-high" | "Overall height (unloaded) [H1]" 12.5 m; "Lifting height under twistlocks [H2]" 9.1 m (matched by order); total weight 69 t | carries one box over two: **12.5 m** machine | S3 |
| Straddle carrier, Konecranes Noell, "4-high" | overall height 15.7 m; lifting height 12.0 m; 72 t | one box over three: **15.7 m** machine | S3 |

Konecranes' own caveat: "Important note: These dimensions are examples only, specific dimensions
are as per project / customer requirements" (S3). Its rating basis: "a nominal weight of 30.5 t which
corresponds to the permissible gross weight of an ISO 40' container" (S3).

### 1.3 Forklifts, reach trucks and racking

| Truck | Lift height (quoted) | Source |
|---|---|---|
| Jungheinrich ETV 320 reach truck | "ETV 320", "2,000 kg", "14,000 mm"; "Triplex masts with lift heights up to 14,000 mm." | S4 |
| Jungheinrich EKX 516 very-narrow-aisle truck | "EKX 516", "1,600 kg", "18,000 mm"; "lifting heights up to 18 meters" | S5 |

A negative finding: no maker's page read gave the **extended mast height** at full lift, so the
truck's own top is not sourced; the fire rules (section 2) set the gap above the stored goods anyway.

### 1.4 What warehouses are built to today

- **UK, Knight Frank, Future Gazing 2026 (January 2026, S6):** "the average clear height for
  buildings built or under construction in 2025 is 37'9" (11.5 m). In 2024, it was 35'2" (10.7 m),
  ten years ago (2015) it was 28'0" (8.5 m)". By size: "for a unit greater than 400,000 sq ft, the
  average clear height is 60'4" (18.4 m)." And: "standard big-box logistics buildings typically top
  out at clear heights of around 12–18 metres (39.4–59.1 feet). Heights 30–50 metres (98.4–164.0
  feet) are almost exclusively high-bay AS/RS (often cold storage) where the racking is the
  structure (rack-clad)."
- **US, multi-storey:** Prologis's Georgetown Crossroads (Seattle), the first US warehouse with
  trucks on its second floor: "Georgetown Crossroads offers 28-foot clear height for the first floor
  and 24 feet for the second floor" (8.5 m and 7.3 m; REIT magazine, 28 January 2019, S7).
- **US, single-storey:** a trade article says "Today, most tenants expect 36 to 40 feet." (11.0 to
  12.2 m; CRE Daily, 13 February 2026, S27). It names no data source: low confidence.
- **Japan, multi-storey:** ESR's Namamugi centre, "5 storeys", "Clear height: 5.5m", "Floor loading:
  1.5 ton/m²" (S20): stacked floors stay low.

### 1.5 Mining haul trucks (the repo's heavy cargo)

The repo's envelope is 16 x 10 x 7.5 m and 250 t (sizes research, section 2.1). The Liebherr T 284
brochure (printed 08-2022, S8) gives "Gross Vehicle Weight (GVW): 617 t / 680 ton", "Empty vehicle
weight 242 t/267 ton", "Overall truck width (operating width)* 9,679", and, matched by order from a
shifted table (checked against the wheelbase and dump-clearance rows): overall length 15,690 mm,
**front canopy height 7,787 mm**, **overall height with the body raised 15,526 mm**.

**A small correction for the repo:** the envelope's height should be **7.8 m**, not 7.5 m (the
canopy is 7.79 m). The 2022 brochure's GVW is 617 t against the 605 t in the sizes research's H file.

### 1.6 Craft classes (the repo's, from the sizes research section 2.1)

R44 private craft 3.3 m tall; Class S (S-92) 5.5 m; Class M (ATR 72-600) 7.65 m; Class C (C-130J-30)
**11.84 m tall, 40.41 m span**; Class H heavy lifter 14 m (a design). The bow's heavy-lift bay is
already 21.5 m high. Winged craft can fly inside the drum's air to top-side hangars and reach space
through an end-cap airlock near the axis (ship-geometry.md, section 4), so craft are in the
underside only when moved as cargo, towed (judgement).

### 1.7 Walkers ("battlemechs")

The game defines its own walker classes; BattleTech's names and designs belong to their owners and
are not used (master plan 1.4; the sizes research could not read BattleTech's own unit list, whose
robots.txt refuses Claude). **Real walking machines with a published height and mass:**

| Machine | Height | Mass | Walks? | Source |
|---|---|---|---|---|
| Method-2 (Hankook Mirae Technology, 2016) | "13-foot-tall" (4.0 m) | "1.5-ton" | "took the first baby steps"; piloted | S10 |
| LW-Mononofu (Sakakibara Kikai, 2018) | "8.5 meters tall" | "more than seven metric tons" | "walk forward and backward", "less than one kilometer per hour" | S11 |
| RX-78F00, Gundam Factory Yokohama (2020) | 18 m ("身長18m") | 25 t ("重量25t") | **no**: fixed by a frame behind its waist to the "GUNDAM-CARRIER", which moves it | S12 |

**A negative finding:** no self-supporting walking machine heavier than about 7 t was found, and
nothing near 100 t. So walker heights are judged by scaling (derived): mass over height cubed is
23.4 kg/m3 for Method-2 and 11.4 for LW-Mononofu. Holding those shapes, and adding a stockier,
armoured shape at about 50 kg/m3 (judgement: twice Method-2's, a "tank on legs"):

| Walker class (judgement) | Stocky (50 kg/m3) | Method-2 shape | Mononofu shape | Design height (judgement) |
|---|---|---|---|---|
| Light, up to 10 t | 5.8 m | 7.5 m | 9.6 m | 8 m |
| Medium, 25 t | 7.9 m | 10.2 m | 13.0 m | 11 m |
| Heavy, 50 t | 10.0 m | 12.9 m | 16.4 m | 13 m |
| Super-heavy, 100 t | 12.6 m | 16.2 m | 20.6 m | 17 m |

Width about half the height and depth about a third (judgement). A 100 t walker mid-stride puts its
whole weight on one foot: about 100 t x 1.07 g on, say, 6 m2 is about 175 kN/m2 (derived), the kind
of point load the underside's floor plate must be designed for, like a haul truck's tyre.

### 1.8 The heights side by side

| Item | Height it needs (plus about 1 m working margin, judgement) |
|---|---|
| Containers 2 / 3 / 4 high (high cube) | 5.8 / 8.7 / 11.6 m |
| 3-high straddle carrier | 12.5 m |
| 4-high straddle carrier | 15.7 m |
| Reach stacker, boom fully raised | 18.2 m |
| ATR 72 / C-130J (towed) | 7.65 / 11.84 m |
| Haul truck, body down / tipping | 7.8 / 15.5 m |
| Walkers, design heights | 8 / 11 / 13 / 17 m (light to super-heavy) |
| Modern warehouse, UK average 2025 | 11.5 m clear |

## 2. The fire rules that cap the height

This is the strongest real argument for one height over another.

- **NFPA 13 (2025 edition), Table 23.3.1, "ESFR Sprinkler Ceiling-Only Options for Solid Pile;
  Palletized; and Single-, Double-, and Multiple-Row Rack Storage"**, reproduced in part in NFPA's
  free Tentative Interim Amendment 25-2 (issued 29 August 2024, S13). Its tallest row reads "45 13.7
  40 12.2": a maximum ceiling of **45 ft (13.7 m)** with a maximum storage height of **40 ft
  (12.2 m)**. (The rows the amendment reproduces are those for exposed expanded plastics, where the
  45 ft row offers no ceiling-only option; the 45 ft ceiling as the general ESFR limit is confirmed
  by S14 and S16.)
- **A maker's datasheet (Viking VK510, a K25.2 ESFR, Rev 08 February 2026, S14), under the UL and
  NFPA column:** "Maximum Ceiling Height ... 45 ft. (13.7 m)", "Maximum Storage Height 40 ft.
  (12.2 m)", "Deflector to Top of Storage Minimum of 36 in. (914 mm)", deflector to ceiling for
  "Ceiling/roof heights of 40–45 ft. (12.2–13.7 m): 6–14 in. (152–356 mm)". Its summary: K25.2
  sprinklers can "Eliminate the use of in-rack sprinklers when protecting high-piled storage of
  certain specified materials up to specific heights."
- **One step further, by a special listing (Reliable Model P25, Bulletin 070, June 2025, S15):**
  "cULus Specific Application Listing for Protection of Storage under Ceiling Heights up to 48 ft
  (14.6 m)", for named commodities in open racks, "storage up to 40 ft (12.2 m)".
- **Above that, in-rack sprinklers** (Viking technical article, February 2010, S16): "If the rack
  storage and building ceiling height exceed 12.1 meter storage and 13.7 meter high ceilings as
  defined in Chapters 16 and 17 of NFPA 13, they cannot be considered for use. The designer is then
  limited to the selection of CMDA sprinklers with in-rack sprinklers." For automated high bays: "NFPA
  13 will require a substantial amount of in-rack sprinklers to be installed in applications such as
  this."

**What this means for the underside (derived and judgement):**

- In a 13 m underside the sprinkler deflectors hang up to 0.36 m below the ceiling and need 0.914 m
  clear above the goods, so goods stack to **about 11.7 m** under ceiling-only protection (derived).
  Every metre above 13.7 m buys height for vehicles and walkers but not for storage, unless every
  rack gets its own sprinkler pipes.
- Hangar-type spaces (vehicles, craft) are protected under other rules (foam systems for aircraft
  hangars), which this pass did not read; so the cap bites storage, not vehicles (judgement).
- These rules come from fire tests at 1 g. At 1.07 g, with Coriolis drift on falling water (the
  sizes research's rain table: a drop from 10 m lands about 2 m aside), sprinkler sprays would land
  differently: a real ship would need its own fire tests (judgement).

## 3. Three candidates: 8 m, 13 m and 21 m

### 3.1 The stack

```
 radius   what                                                   g (13 m case)
 250.0    the ground: homes, pastures, forests (decided)         1.000
 250-251.2  soil about 1 m + drainage and waterproofing 0.2 m
 251.2-251.5  the deck plate
 251.5-255  deck structure and services zone, 3.5 m (section 4)
 255.0    the underside's ceiling (bottoms of the trusses)       1.020
 255-268  the underside, 13 m clear
 268.0    the underside's floor                                  1.072
 268-270  floor zone, 2 m: inner bottom, ring frames, tanks
 270.0    the hull skin, the pressure shell                      1.080
 outside  the non-spinning water shield shell (decided 1.5)
```

- **Deck depth 5 m** (judgement, justified in section 4): 1.2 m of soil and drainage, 0.3 m of deck
  plate, 3.5 m of trusses with the pipes and ducts running through them.
- **Floor zone 2 m** (judgement): a second floor plate over the hull's frames, like a ship's double
  bottom, which spreads walker feet and truck wheels into the frames, holds tanks, and is a second
  skin if the hull is holed. The tanker rule for a pump-room's double bottom is "h = B/15(m) or h =
  2 m, whichever is the lesser. The minimum value of h = 1 m." (MARPOL Annex I regulation 22, as
  quoted in IACS interpretation MPC85, Rev.4 September 2008, S24).

### 3.2 The comparison

All derived with the repo's hoop formula (sizes research 6.1) unless marked. Gravity is proportional
to radius at the decided spin (0.198 rad/s gives 9.80 m/s2 at 250 m).

| | **8 m** | **13 m** | **21 m** |
|---|---|---|---|
| Underside floor / hull radius | 263 / 265 m | 268 / 270 m | 276 / 278 m |
| Gravity: ceiling / floor / hull | 1.02 / **1.052** / 1.06 g | 1.02 / **1.072** / 1.08 g | 1.02 / **1.104** / 1.11 g |
| **Fits upright** | R44, S-92; containers 2 high; racking to about 6.5 m; light walkers if stocky | + ATR 72, C-130J towed (1.16 m spare), haul trucks body down, containers 3 high (by overhead crane: a 3-high straddle carrier at 12.5 m clears the ceiling by only 0.5 m), racking to 11.7 m on ESFR alone, walkers to 25 t (stocky ones to 50 t) | + haul trucks tipping, 4-high straddle carriers, reach stackers at full boom, containers 5 high, very-narrow-aisle racking to 18 m (with in-rack sprinklers), walkers to 100 t at the Method-2 shape |
| **Does not fit** | ATR 72 (0.35 m spare), C-130, haul truck (canopy 7.79 m), straddle carriers, reach stackers, most walkers | 4-high straddle carriers, reach stackers' booms, tipping trucks, heavy walkers of the Method-2 shape and taller, every 100 t walker except the stockiest | the slenderest 100 t walker (20.6 m) at the limit |
| Fire protection of storage | ceiling-only ESFR | ceiling-only ESFR, at the limit | in-rack sprinklers, or storage kept to the lower 12 m |
| Underside contents, average (see note) | 0.86 t/m2 | 1.47 t/m2 | 2.45 t/m2 |
| Plus inner bottom and frames (judgement) | 0.5 t/m2 | 0.5 t/m2 | 0.5 t/m2 |
| **Hull wall at 200 MPa** (17.5 cm today) | **21.4 cm** (20.1 empty) | **22.7 cm** (20.5 empty) | **25.0 cm** (21.2 empty) |
| Hull steel (4.33 Mt today) | 5.59 Mt (+1.26) | 6.06 Mt (+1.73) | 6.87 Mt (+2.54) |
| Extra air at 101.3 kPa, 20 C | 48.5 million m3, 58,500 t (+12%) | 65.3 million m3, 78,700 t (+17%) | 92.9 million m3, 112,000 t (+24%) |
| Extra end-cap area (both caps) | 48,500 m2 | 65,300 m2 | 92,900 m2 |
| Extra shield water at 10 t/m2 | 2.4 Mt | 3.2 Mt | 4.5 Mt |
| Deck plus inner bottom (judgement, 0.5 t/m2 each) | 3.2 Mt | 3.3 Mt | 3.3 Mt |
| Rise, ground to underside floor | 13 m | 18 m | 26 m |
| Fits a private-residence lift (50 ft, S23) | yes | no | no |
| 45 t-rated lifting gear (rated at 1 g) lifts | 42.8 t | 42.0 t | 40.8 t |

Notes on the table:

- **The hoop tension** per metre of drum is the air's pressure times the hull radius, plus each
  load's mass per m2 times the spin squared times its own radius squared (a load carried at a smaller
  radius pulls on the hull less than one sitting on it; at the hull's own radius this is exactly
  the repo's formula). The wall is that tension divided by 200 MPa less the steel's own spin stress
  (21.6 to 23.8 MPa at these radii). Check: the repo's 17.54 cm at 250 m is reproduced.
- **The contents' load:** a general-storage floor is designed for 2.4 kN/m2 per metre of storage
  height ("BRE Digest 437 refers to a distributed load on a mezzanine for "general storage" of 2.4
  kN/m2 per metre of available storage height", and "the same values appear in the UK National
  Annex to BS EN 1991-1-1"; New Steel Construction, September 2022, S19). Storage height is the
  clear height less 1 m; half the floor is taken as storage and half as roads, bays and workshops
  (judgement). The underside's contents also sit between the hull and the homes, so they count toward
  the radiation shield once a transport calculation confirms it (decided 1.5); OLTARIS set C
  ([the run plan](../2026-11-16-oltaris-runs/README.md)) should include them.
- **The air's density** from NASA's atmosphere model, "r = p / [.2869 * (T + 273.1)]" (pressure in
  kPa, temperature in C; S25): 1.205 kg/m3 at 101.3 kPa and 20 C (derived). The drum holds 392.7
  million m3 today (master plan 3.2).
- **The shield** grows by the same radius as the hull, over the cylinder and both end caps
  (derived; the shell's actual gap from the drum is not yet set). Drum 1's shield is 35.3 Mt at
  10 t/m2 (sizes research section 7), so 13 m adds 9%.
- **End caps** grow by the area shown; their thickness is not designed anywhere yet (a flat 270 m
  disc holding an atmosphere needs its own sizing).
- **The cost of the height itself** (hull plus shield): 8 to 13 m adds 1.3 Mt; 13 to 21 m adds
  2.1 Mt (derived).

### 3.3 Gravity and health

NASA SP-413 (1977), chapter 3, as hosted by the National Space Society (S26): "it is specified that
humans permanently in space should live between 0.9 g and 1 g. This choice of a 10 percent
variation is arbitrary". (Its Table 3-3 image prints "0.95 ± 0.5 g", which the text shows is a
misprint for a band of 0.9 to 1.0 g, and "≤1 rpm".) The ground at 1.00 g and the top of a 3-storey
home at 0.96 g are inside the band; the underside floor at 1.05 to 1.10 g is outside it (derived).
Workers spend shifts there, not their whole lives, and no newer source on long stays above 1 g was
read in this pass. **Spinning at 1.83 rpm instead of 1.89** would put the 13 m underside floor at
1.00 g, the ground at 0.93 g and a 3-storey home's top at about 0.90 g, the band's lower edge (derived),
and would lighten every wall a little. That is the operator's choice (open choice 3).

## 4. The floor deck over the underside

### 4.1 The load

The decided 2.6 t/m2 (soil, buildings, water) plus about 0.5 t/m2 of deck steel (judgement, checked
in 4.3) is about **31 kN/m2** at the deck's 1.01 g (derived). For scale: a heavy storage floor of
10 m of goods is 24 kN/m2 by BRE 437's rule (S19), and Japanese multi-storey warehouses are rated
1.5 t/m2 (S20). So the deck is a heavy floor, about twice a stacked warehouse floor.

### 4.2 What real structures span at such loads

- **Trusses** (SteelConstruction.info, the UK steel industry's guide, S17): "For efficient structural
  performance, the ratio of span to truss depth should be chosen in the range 10 to 15." "Pratt
  trusses are commonly used in long span buildings ranging from 20 to 100 m in span." "Trusses are
  also used to carry heavy loads and are sometimes used as transfer structures."
- **A planted plaza over a rail yard** (Hudson Yards, New York; Steel Institute of New York course,
  June 2019, S18): "steel plate girders support the plaza area and vary from 35-foot spans up to
  120-foot spans" (10.7 to 36.6 m), "with depth ranging from 4 feet to 6 feet" (1.2 to 1.8 m).
- **Decks carrying buildings over a rail yard** (the same course, on the Sunnyside Yard study):
  "Deck/platform depth—vertical thickness between upper surface and underside—will vary between 9
  and 16 feet." (2.7 to 4.9 m), and "Longer spans of up to 200 feet can technically be achieved at a
  cost premium."
- **Multi-storey warehouse grids:** Georgetown Crossroads, "the column spacing, which is 50 feet by
  45 feet on the first two floors" (15.2 x 13.7 m, S7). Industria, London: "spans of up 8m in the
  unit spaces, and up to 18m in the service yard areas" (S19). The designer's trade-off: "The choice
  of column grid balances the desirability of large columnfree areas against increased structure
  depths required for long clear spans" (Tetra Tech, S21).

### 4.3 One home, one column: the grid

**Yes, the columns can follow the homes (derived and judgement).** On the decided one-person plot
(21 x 34 m, minimum-home 5.1) the trunk stands on the plot's 21/13 split line, 5 to 8 m from the
street. Put one column at every trunk and the columns form a regular 34 x 21 m grid, one node per
plot; the plot lines need not match the column lines.

| Piece | Derived check (31 kN/m2, working stress 0.6 x 355 MPa) |
|---|---|
| Column (the home's core) | 34 x 21 m x 31 kN/m2 = **22 MN** a core (2,240 t at 1 g); 0.10 m2 of steel; a 2 x 2 m lift-and-utility box with walls of a few centimetres (stiffened against local buckling) carries it |
| Primary trusses, 34 m span, 21 m apart | **3.4 m deep** at span/10; chords of about 1,300 cm2 (like the heaviest rolled sections); about 145 kg/m2 of steel |
| Secondary trusses, 21 m span, 3.4 m apart | 1.75 to 2.1 m deep; about 90 to 110 kg/m2 |
| With one plain column more per plot (21 x 17 m bays) | primaries 1.7 m deep, about 70 kg/m2: half the depth, about 70 kg/m2 less steel, one more column per home |
| Household plots (34 x 55 m, decided 1.5) | 55 = 21 + 34: one plain column per plot on that split keeps every span at 34 m or less |

So deck steel is about 0.25 t/m2 of trusses plus the deck plate, close to the 0.5 t/m2 assumed
(judgement). The structure zone of 3.5 m is set by the 34 m primaries at span/10, the heavy end of
S17's range, and holds the services.

- **Closing the ring:** columns stand on radial lines at equal angles, so the grid closes around the
  drum. 75 lines (4.8 degrees) give 20.94 m at the ground, 21.36 m at the underside ceiling and
  22.45 m at its floor; 46 lines (7.83 degrees) give 34.15 m at the ground (derived). Along the
  drum's axis the spacing is free.
- **How many lifts:** one core per 714 m2 is about 1,400 lifts per km2 of homestead land (derived).
- **The hull below:** the hull's ring frames go under the column lines (judgement; ship-geometry.md
  section 3 already writes ribs as "a rib ring every 25 m along Drum 1" as an example).

### 4.4 Boulevards: where the wide spans go

A home's core lands every 21 or 34 m, so a wide lane cannot pass under a block of homes without
cutting their cores. The wide lanes therefore go **under the bands that have no homes**: the sectors'
farm bands, the greenbelt (91 m wide), the landings (120 m) and the bands between rings (master plan
3.4). A neighbourhood cell is about 262 x 263 m (master plan 3.5), so boulevards on its edges put
every home within about 130 m of one (judgement).

| Clear span | Why | Truss depth (derived from S17's 10 to 15) | Steel, trusses 10.5 m apart (derived) |
|---|---|---|---|
| 20 m | haul trucks (9.7 m wide) and walkers pass each other | fits the home grid | as the home grid |
| **45 m** | a C-130-class craft (40.41 m span) towed, with 2.3 m each side | **3.0 to 4.5 m**; at the 3.5 m zone, span/13 | about 0.23 to 0.29 t/m2 |
| 55 m | the same craft with ICAO's 7.5 m all round (sizes research 2.2) | 3.7 to 5.5 m: deeper than the zone, so 0.2 to 2 m of the boulevard's height is lost locally | about 0.28 to 0.35 t/m2 |

- Boulevards **along the drum's axis are straight**; those around it follow the 268 m floor curve.
  A craft parked across a boulevard has its wingtips 0.75 m nearer the curved floor than at its
  centre, and 0.75 m further from the ceiling (derived), so the tail fin at the centre sets the
  clearance.
- If C-class craft never travel below (they can fly in the drum's air instead), boulevards can
  shrink to about 20 m (open choice 5).

### 4.5 The spin gives the deck a second way to carry its weight

A ring spinning with the drum carries an even outward load in pure hoop tension, as the hull does
(derived). The deck is such a ring: carrying its whole 3.1 t/m2 by hoop tension alone at 253 m
needs **about 4.3 cm of steel plate** at 200 MPa (derived), far lighter than trusses, which carry the
load by bending. The trusses and columns would then carry only the uneven part (a building here, a
pond there, a walker's foot) and hold the ring's shape. If the deck takes most of its own load, the
hull wall in 3.2 shrinks toward the "empty underside" figures. How the load splits between the deck
ring, the columns and the hull depends on their stiffness: a question for the structural solver
([construction-architecture.md](../../../design/construction-architecture.md), section (c)), not for
hand arithmetic. Open choice 7.

### 4.6 Between the levels

- **Each home's lift:** the rise from the ground to the underside floor is 13, 18 or 26 m for the
  three candidates (derived). New York's rule for a lift serving one home: "Private residence
  elevators (50 feet maximum rise)", and "a private residence elevator is not permitted to serve more
  than one individual dwelling unit" (NYC Buildings Bulletin 2017-008, 17 July 2017, S23). So at 8 m
  each home's lift is a home lift by that rule; at 13 m and 21 m it is a small lift of the
  commercial class (judgement: a teaching point; the game need not follow New York's code). Coriolis
  on a lift moving at 1 m/s is a 0.04 g sideways push (derived).
- **A ramp per home does not work:** "Ramp runs shall have a running slope not steeper than 1:12",
  "The rise for any ramp run shall be 30 inches (760 mm) maximum", "The landing clear length shall be
  60 inches (1525 mm) long minimum" (2010 ADA Standards, S22). An 18 m rise is 216 m of slope and 23
  landings (derived). Vehicle ramps belong to the sector: multi-storey warehouses use "typical
  gradients (around 1:15)" (S21), 270 m of ramp for 18 m (derived).
- **Big items** (walkers, craft, haul trucks) cross levels through the high bays and large freight
  lifts at the landings; the end caps' freight lifts must take the Class H cargo (16 x 10 x 7.8 m,
  250 t) and open into the underside (judgement).
- **The home's own below-deck rooms** of minimum-home section 5 (cellar, makers, life support, 3 m)
  could stand as a small "home pod" at the foot of each core, or hang from the deck around it,
  leaving the shared floor clear (open choice 6).
- **Fire:** each core is a shaft through the deck and needs fire walls; the underside is its own fire
  zone (judgement, as minimum-home section 5 already says for the basement).

## 5. Recommendation

**13 m clear, the deck 5 m deep, the hull at 270 m, columns on the home grid, boulevards under the
farm bands and greenbelts, and taller bays rising through the deck as top-side buildings.**

The reasons:

1. **The fire line.** 13.7 m is where storage protection changes class (S13, S14, S16). A 13 m
   underside uses the whole ceiling-only envelope (goods to 11.7 m); a taller one needs sprinkler
   pipes in every rack or wastes its extra height for storage.
2. **It is what real warehouses are built to** (UK average 11.5 m in 2025, S6) and takes nearly every
   real envelope: the C-130 towed, haul trucks, containers three high, walkers to 25 t.
3. **Cost.** Against 21 m it saves about 0.8 Mt of hull, 1.3 Mt of shield and 33,000 t of air per
   drum, and keeps the floor at 1.07 g instead of 1.10 g (derived).
4. **The exceptions are few and local.** Reach stackers, 4-high straddle carriers, tipping trucks,
   the tallest walkers and high-bay automated stores need 15 to 21 m or more. They get high bays
   where the deck opens and a top-side "special building" stands over the hole (master plan 1.6),
   for example a walker hangar 13 + 5 + 8 m = 26 m tall. Knight Frank's 30 to 50 m rack-clad stores
   (S6) are such buildings.

### Open choices for the operator

1. **The clear height:** 8, 13 or 21 m. *Recommendation:* 13 m.
2. **How walkers are shaped:** stocky (a 100 t walker 12.6 m tall, so every class walks the 13 m
   underside upright) or tall (16 to 21 m, moving below only kneeling, lying on a transporter, or
   through high bays). *Recommendation:* stocky for the classes that work below, tall ones as a
   showcase in high bays.
3. **Gravity:** keep the ground at 1.00 g (the underside at 1.07 g) or spin at 1.83 rpm (the
   underside at 1.00 g, the ground at 0.93 g, inside SP-413's 0.9 to 1.0 g). *Recommendation:* keep
   1 g on the ground, where people live; the underside is a workplace.
4. **The column grid:** one column per one-person plot (21 x 34 m bays, 3.4 m trusses) or the core
   plus one plain column (21 x 17 m bays, 1.7 m trusses, less steel). *Recommendation:* the core
   plus one, keeping the 3.5 m zone for services and the boulevards.
5. **Boulevard width and spacing:** 45 m if C-class craft are towed below, 20 m if not; on every
   neighbourhood cell's edges or only at sector edges.
6. **The home's below-deck rooms:** a pod at the foot of each core, hung from the deck, or merged
   into the shared industry.
7. **The deck's load path:** columns and trusses only, or the spin-tensioned deck ring of 4.5 tested
   in the solver.

### Corrections for the coordinator to carry

- **Haul-truck envelope:** 7.5 m high should be 7.8 m (the T 284 canopy is 7,787 mm, S8); the T 284
  GVW is 617 t in its 2022 brochure, not 605 t.
- **The drum wall:** the sizes research's 17.5 cm assumed the floor sits on the hull at 250 m. With
  an underside, the hull moves out to 265 to 278 m and needs 21.4 to 25.0 cm (derived), and the shield
  shell and end caps grow with it. space_program.toml's drum and shield figures should follow the
  chosen height.
- **ship-geometry.md section 4:** "How deep that band is per drum class is data": proposed as 20 m
  for Drum 1 (5 m deck, 13 m clear, 2 m floor zone).
- **minimum-home.md section 5:** its basement "4 m further out ... at 1.016 g" becomes the shared
  underside at 1.07 g if this is adopted.

## Sources

Read 2026-12-15 unless stated. "Matched by order" means the PDF's text extraction separated labels
from values and they were paired by sequence and checked against a second row.

- **S1** "Intermodal container" and "ISO 668", Wikipedia, read 2026-12-15,
  https://en.wikipedia.org/wiki/Intermodal_container and https://en.wikipedia.org/wiki/ISO_668. A
  summary of ISO 668:2020 (paid, not read). Quoted: "6.058 m", "12.192 m", "2.438 m", "2.591 m",
  "2.896 m", "36,000 kg"; "The worldwide standard heights are 8 feet 6 inches (2.6 m) and 9 feet 6
  inches (2.9 m)". Medium confidence (the table is flattened in the page text).
- **S2** Kalmar Essential Reachstacker DRU450 brochure, Kalmar, June 2024 (date in its URL),
  https://www.kalmarglobal.com/49ef94/globalassets/dam/2024/06/28/nb_kalmar-essential-reachstacker-dru450_en_web-3403791c5b541914bd8958dec324d3e29f4594.pdf.
  Quoted: "Duplex 2-stage 5/5 (H4 = 1,15-15,1m/1,25-15,2m)", "Duplex 2-stage 6/5 (H4 =
  1,15-16,2m/1,25-16,3m)"; "Boom height, min - max" 4700 - 18200 and stacking "5/5 - 5/4 - 4/3"
  (matched by order).
- **S3** Konecranes Noell Straddle Carriers, technical document 2023 v10, Konecranes,
  https://www.konecranes.com/sites/default/files/2023-05/7358_Konecranes_Straddle_Carriers_tech_document_2023_v10.pdf.
  Quoted: "Overall height (unloaded) [H1]", "Lifting height under twistlocks [H2]" (values 12.5 /
  15.7 m and 9.1 / 12.0 m matched by order); "Important
  note: These dimensions are examples only, specific dimensions are as per project / customer
  requirements".
- **S4** "ETV 318/320/325, ETM 325" reach trucks, Jungheinrich UK, undated,
  https://www.jungheinrich.co.uk/products/forklift-trucks/reach-trucks/etv-318320325-etm-325/.
  Quoted: "ETV 320 | 2,000 kg | 14,000 mm"; "Triplex masts with lift heights up to 14,000 mm."
- **S5** "EKX 410/412/514/516k/516" very narrow aisle trucks, Jungheinrich UK, undated,
  https://www.jungheinrich.co.uk/products/new-forklifts/very-narrow-aisle-truck/ekx-410-412-514-516k-516-108344.
  Quoted: "EKX 516" "1,600 kg" "18,000 mm"; "lifting heights up to 18 meters".
- **S6** Future Gazing 2026: cubic capacity and clear heights, Knight Frank, January 2026,
  https://www.knightfrank.co.uk/content-assets/1c550e416b504843ba08f5cbf4ffa7f1/future-gazing-2026.pdf.
  Quotations in section 1.4.
- **S7** Charles Keenan, "REIT Warehouse Logistics Being Redefined by Prologis", REIT Magazine,
  28 January 2019,
  https://www.reit.com/news/reit-magazine/january-february-2019/reit-warehouse-logistics-being-redefined-prologis.
  Quotations in 1.4 and 4.2.
- **S8** Mining Truck T 284 brochure, Liebherr, printed 08-2022 (LME-11481630-enGB08-2022),
  https://assets-cdn.liebherr.com/versions/914b2380-f24c-491b-b3ca-dc8733ab5a78/original. Quoted:
  "Gross Vehicle Weight (GVW): 617 t / 680 ton", "Empty vehicle weight 242 t/267 ton", "Overall
  truck width (operating width)* 9,679"; length, canopy and raised heights matched by order.
- **S9** (the repo) [2026-11-13 sizes research](../2026-11-13-mothership-sizes/README.md), sections
  2 (craft) and 6 (hoop formula, 17.5 cm, 200 MPa); [master plan](../../../design/mothership-master-plan.md)
  1.3, 1.4, 1.6, 3.2 to 3.5; [ship geometry](../../../design/ship-geometry.md) 3 and 4;
  [minimum home](../../../design/minimum-home.md) 5, 5.1 and 12;
  [space_program.toml](../../../../data/ship/space_program.toml) heavy and mech bays.
- **S10** Carl Engelking, "South Korean Mech Takes Its First, Earth-Shaking Steps", Discover,
  27 December 2016,
  https://www.discovermagazine.com/south-korean-mech-takes-its-first-earth-shaking-steps-40483.
  Quoted: "his 13-foot-tall, 1.5-ton, manned bipedal robot called Method-2".
- **S11** "Japanese Engineer Builds Huge Robot of His Dreams", VOA Learning English (a Reuters story
  by Megumi Lim), 22 April 2018, https://learningenglish.voanews.com/a/4354474.html. Quoted: "The
  robot is 8.5 meters tall, has two legs and weighs more than seven metric tons."; "walk forward and
  backward"; "at a speed of less than one kilometer per hour".
- **S12** Minoru Otsuka (大塚実), Mynavi TECH+, 4 December 2020,
  https://news.mynavi.jp/techplus/article/20201204-1554044/. Quoted: "身長18m、重量25tの巨大ロボット
  ながら" (an 18 m tall, 25 t giant robot) and that it is fixed by "腰の後ろの支持フレーム" (a support frame
  behind the waist) to the "GUNDAM-CARRIER".
- **S13** NFPA 13, 2025 edition, Tentative Interim Amendment 25-2, NFPA, issued 29 August 2024,
  https://docinfofiles.nfpa.org/files/AboutTheCodes/13/TIA_13_25_2.pdf. Quoted: the title of Table
  23.3.1 and its row "45 13.7 40 12.2".
- **S14** Technical Data, ESFR Pendent Sprinkler VK510 (K25.2), Viking, Form F_100102 Rev 08,
  February 2026, https://www.vikinggroupinc.com/sites/default/files/2026-07/100102.pdf. Quotations in
  section 2.
- **S15** Bulletin 070, Model P25 ESFR Pendent Sprinklers, Reliable Automatic Sprinkler Co., June
  2025, https://www.reliablesprinkler.com/files/bulletins/070.pdf. Quotations in section 2.
- **S16** Scott Martorano, "Sprinkler Protection for High Bay and Automated Storage in Warehouse-type
  Storage Facilities", Viking technical article, February 2010,
  https://www.vikinggroupinc.com/sites/default/files/documents/High%20Bay%20Storage.pdf. Quotations
  in section 2 (written against NFPA 13's 2010 edition; S13 and S14 show the 45 ft line still holds).
- **S17** "Trusses", SteelConstruction.info (Steel Construction Institute and BCSA), undated,
  https://www.steelconstruction.info/Trusses. Quotations in 4.2.
- **S18** "Gaining Urban Space: Platforms Over Rail Yards", continuing-education course sponsored by
  the Steel Institute of New York, originally published June 2019,
  https://continuingeducation.bnpmedia.com/courses/the-steel-institute-of-new-york/gaining-urban-space-platforms-over-rail-yards/3/.
  Quotations in 4.2.
- **S19** "Industrial project stacks up" (Industria, Barking) with David Brown (SCI), New Steel
  Construction, 18 September 2022,
  https://www.steelconstruction.info/images/c/c7/Industria%2C_Barking.pdf. Quotations in 3.2 and 4.2.
- **S20** Namamugi Distribution Centre, ESR, undated (completed October 2015),
  https://www.esr.com/our-properties/japan/namamugi-distribution-centre/. Quoted: "5 storeys",
  "Clear height: 5.5m", "Floor loading: 1.5 ton/m²".
- **S21** John Clayton, an insights article on multi-storey warehouses (title not captured; the web
  address names it), Tetra Tech, undated (images uploaded January 2026),
  https://www.tetratech.com/insights/addressing-key-considerations-of-multi-storey-warehouses/.
  Quotations in 4.2 and 4.6.
- **S22** 2010 ADA Standards for Accessible Design, sections 405.2, 405.6 and 405.7.3, US Access
  Board, https://www.access-board.gov/ada/. Quotations in 4.6.
- **S23** Buildings Bulletin 2017-008, NYC Department of Buildings, 17 July 2017,
  https://www.nyc.gov/assets/buildings/bldgs_bulletins/bb_2017-008.pdf. Quotations in 4.6.
- **S24** IACS Unified Interpretation MPC85 (Rev.4, September 2008), quoting MARPOL Annex I
  regulation 22, hosted by the German flag administration,
  https://www.deutsche-flagge.de/de/redaktion/dokumente/interpretationen/marpol/marpol-anlage-annex-i/iacs-ui-mpc-85-rev-4.pdf.
  Quoted in 3.1.
- **S25** "Earth Atmosphere Model - Metric Units", NASA Glenn Research Center, last updated 13 May
  2021, https://www.grc.nasa.gov/www/k-12/airplane/atmosmet.html. Quoted: "r = p / [.2869 * (T +
  273.1)]".
- **S26** NASA SP-413, Space Settlements: A Design Study (1977), chapter 3 "Human Needs in Space",
  hosted by the National Space Society,
  https://nss.org/settlement/nasa/75SummerStudy/Chapt3.html and its Table 3-3 image
  https://nss.org/settlement/nasa/75SummerStudy/table3.3.gif. Quotations in 3.3.
- **S27** "Industrial Upgrades Fuel Demand for Taller Warehouses", CRE Daily, 13 February 2026,
  https://www.credaily.com/?p=214892. Quoted: "Today, most tenants expect 36 to 40 feet." No data
  source named: low confidence.

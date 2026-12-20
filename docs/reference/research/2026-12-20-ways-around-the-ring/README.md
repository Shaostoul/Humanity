# Ways around the ring: walks, ramps, stairs, ladders, lifts, escalators, vehicle ramps, trams, fire walls, sound, roads and doors (read 2026-12-20)

**Dated 2026-12-20** (Pacific). Every source in the Sources list was read that day. This is research
for `docs/design/home-grid.md` (the paths, the shared cells' stair and vehicle ramp, "The ramp,
honestly" and the protected stairs) and for the homestead and decks lane's plan for the ways around
the steel ship. **The recommendations here are this scan's proposal, not the operator's decision.**

It does not repeat the 2026-12-15 home-lift scan
(`docs/reference/research/2026-12-15-home-lift-and-lines/README.md`): the EN 81-70 car types, the
1,600 kg home car, KONE's MonoSpace shaft, spiral stairs, and ADA 405.2 and 405.6 are taken from
there. The underside's 13 m height and the 5 m deck come from
`docs/reference/research/2026-12-15-underside-height-and-deck/README.md`.

**The setting.**
- A pair of spinning rings. Each floor cylinder has r = 2,286 m and is 2,670 m long. The brief gives
  0.63 rpm (96 s a turn), a floor speed of about 151 m/s and 1 g. Section 1.1 checks these.
- Topside: one-storey homes on 34 x 55 m plots, 6 m paths round the ring, cross paths of about 8 m
  along it, and a glass band roof 30 to 66 m up.
- Below: a 5 m structural deck, then the underside, 13 m clear, with hangars and 19 m freight lanes.
  The underside floor is 18 m below the topside floor.
- Each home has a 1,600 kg lift (1.0 m/s) and a backup spiral stair.

**How to read the figures.**
- Every figure names its source as [S1] to [S59], listed at the end, and quotes the exact words or
  table row. For copyrighted standards the section and numbers are cited, not the text.
- My own arithmetic is marked **(derived)**. My judgement is marked **(judgement)**.
- A negative finding is recorded as carefully as a positive one.
- Metric comes first; imperial follows in brackets where the source used it.
- The derived numbers came from short node scripts kept in this session's scratchpad. All of their
  inputs are given in the text.

**Codes I could not read directly.** ICC's codes.iccsafe.org and UpCodes refuse scripted reads, and
ecfr.gov puts up a CAPTCHA. So:
- IBC text is quoted from the 2012 IBC, published as public law on archive.org [S3], and from the
  City of Seattle's adoption of IBC 2021 [S4];
- OSHA text is quoted from Cornell's Legal Information Institute copy of 29 CFR [S5, S6];
- EN 81-72 and EN 115-1 are quoted only through KONE's summaries [S9, S10, S16];
- AASHTO's Green Book (road geometry) is sold, so its figures come through the Texas Department of
  Transportation's Roadway Design Manual [S40] and a curriculum's copy of its design-vehicle table
  [S39].

## Short answer

**The spin, checked first.** 2π/96 s = 0.06545 rad/s, which is 0.625 rpm. At r = 2,286 m that gives
a floor speed of **149.6 m/s** and 0.999 g (derived).
- The brief's "about 151 m/s" does not fit 2,286 m and 96 s. A floor speed of 151.3 m/s needs
  r = 2,312 m, or a 94.9 s turn at 2,286 m, which gives 1.02 g (derived).
- "0.63 rpm" is 0.625 rounded. Exactly 1 g at 2,286 m needs a 95.93 s turn (derived).
- This page uses 149.6 m/s.

**Moving round the ring changes your weight; moving along it does not.** Apparent gravity is
(ωr ± v)²/r, where v is your speed along the floor (derived, section 1.2). Going spinward you are
heavier, going antispinward lighter:

| Speed round the ring | Spinward | Antispinward |
|---|---|---|
| 1.4 m/s (walking) | +1.9% | -1.9% |
| 5 m/s (18 km/h) | +6.8% | -6.6% |
| 10 m/s (36 km/h) | +13.8% | -12.9% |
| 20 m/s (72 km/h) | +28.5% | -24.9% |
| 30 m/s (108 km/h) | +44.1% | -36.1% |

Moving along the axis (parallel to the spin axis) feels no Coriolis force at all, because ω x v = 0
when v is parallel to ω (derived).

**Paths and walks.**
- Keep the 6 m round paths and the 8 m cross paths.
- Footways: at least **1.8 m**, which "can accommodate any amount of non-vehicular traffic without
  the need for passing places" [S2].
  - The ADA's floor is 915 mm (36 in) [S1].
  - Below 1,525 mm (60 in) the ADA requires passing spaces every 61 m (200 ft) [S1].
  - Running slope no steeper than 1:20, cross slope no steeper than 1:48 [S1].
- A 6 m path carries **14,400 people an hour** two-way at Network Rail's planning value of 40 ppmm
  (people per minute per metre) [S26] (derived). That is far more than the ring needs.
- A 6 m path is just under a car park's two-way ramp (6.10 m) and about two one-way lanes (3.04 m
  each) [S18] (derived). It works for two carts passing only if a cart is narrower than a car
  (judgement; no cart widths were read).
- Walking speed: plan on **1.2 m/s** (judgement). Most people walk at 0.6 to 2.0 m/s, and an
  unencumbered adult at 1.5 m/s or more [S26]. A full lap on foot takes 2.9 to 3.3 hours (derived),
  so the trams are how people get round.

**Public pedestrian ramps: only for small level changes; lifts for the 18 m.**
- UK guidance: 1:20 over a 10 m going (500 mm rise), down to 1:12 over 2 m (166 mm). A lift is
  needed "when the total rise is greater than 2m" [S2]. Network Rail says the same for stations [S26].
- ADA [S1]:
  - 1:12 at most, 760 mm (30 in) rise per run, 1,525 mm (60 in) landings;
  - 915 mm (36 in) between handrails, cross slope 1:48;
  - handrails on both sides when the rise exceeds 150 mm (6 in), 865 to 965 mm (34 to 38 in) high,
    with 305 mm (12 in) extensions;
  - edge protection.
- An 18 m ramp would be 24 ADA runs: 216 m of slope plus 23 landings, **251 m** in all. At the UK's
  1:20 it would be 36 flights, **412 m** (derived). Do not ramp the 18 m for people.

**Protected stairs.**
- IBC 2012 exit stair [S3]:
  - width at least 1,118 mm (44 in), or 914 mm (36 in) for fewer than 50 occupants, and at least
    5.1 mm (0.2 in) per occupant where sprinklered;
  - risers 102 to 178 mm (4 to 7 in), treads at least 279 mm (11 in);
  - headroom 2,032 mm (80 in);
  - no flight rising more than 3,658 mm (12 ft);
  - landings as wide as the stair;
  - handrails on both sides.
- 18 m takes 102 risers of 176.5 mm, in 6 flights of 17 risers (3.0 m each) (derived).
  - A switchback of 1,118 mm flights stacks into a plan of about 2.3 x 6.7 m.
  - At 1,422 mm (56 in) the plan is 2.9 x 6.9 m (derived).
  - Enclosure walls and a vestibule come on top.
- Enclosure: 1 hour where it connects fewer than four storeys, 2 hours otherwise [S3].
- Because the underside floor is more than 9.1 m (30 ft) below the level of exit discharge, every
  required stair must be a **smokeproof enclosure or a pressurized stair** [S3, sections 405.7.2 and
  1022.10] (derived: 18 m is 59 ft).
- Recommended: 1,422 mm, 2-hour, pressurized (judgement).

**Travel distance to an exit.**
- **76 m (250 ft)** in sprinklered A, M, F-1 and S-1 occupancies [S3, S4].
- **122 m (400 ft)** in a one-storey sprinklered F-1 or S-1 with a ceiling at least 7.3 m (24 ft)
  high [S4, IBC 2021 section 1017.2.2]. The 13 m underside qualifies (derived).
- UK guidance is far stricter: 45 m where there are alternatives, 18 to 25 m in one direction only
  [S11].

**Fire compartments with horizontal exits: how most of the underside avoids needing a stair within
reach.**
- A horizontal exit is an exit, and travel distance is measured to the entrance of an exit [S3].
  So a door through a fire wall ends the travel distance.
- The separation is a fire wall or a fire barrier, rated at least 2 hours and continuous wall to
  wall. Its doors are self-closing, or close when a smoke detector trips [S3, 1025.2 and 1025.3].
- The refuge must hold its own occupants plus those coming in, at **0.28 m² (3 sq ft) per
  person** [S3, 1025.4].
- A horizontal exit may not be the only exit, and may make up at most half the exits or the exit
  width [S3, 1025.1].
- Fire wall ratings: 3 hours between F-1, M or S-1 spaces, 2 hours between F-2 or S-2 [S3, Table
  706.4]. A 3-hour wall needs 3-hour doors [S3, Table 716.5].
- Openings in a fire wall [S3, 706.8]:
  - each is at most 15 m² (156 sq ft), unless both sides are sprinklered;
  - together they may never exceed 25% of the wall's length, sprinklered or not.
- Area does not force the walls:
  - Type IA construction has unlimited area [S3, Table 503], and an underground floor must be
    Type I anyway [S3, 405.2].
  - The 507 unlimited-area route needs 18.3 m (60 ft) yards open to the sky, which an enclosed
    underside cannot have (judgement).
  - So the walls are for egress and for limiting how much a fire can destroy.
- **Proposal** (derived and judgement):
  - Fire walls run the full 2,670 m along the axis, every **200 m** round the ring: 71
    compartments.
  - Each wall has horizontal-exit doors every **40 m**, so no point is more than 120 m from an
    exit, measured along a right-angled path.
  - For the 76 m limit (mall, town hall), walls every 120 m with doors every 30 m.
  - Each compartment keeps at least one real exit stair. The number of stairs then follows from
    its occupant load.
- **Occupant load decides the stair count.** The code's warehouse factor of 46 m² (500 sq ft) per
  person gives the whole 38.35 km² underside 825,600 design occupants and 4.2 km of exit width
  (derived). At most about 20,500 people live on a ring (derived from the plot size). The code lets
  the actual number be used where the building official approves [S3, 1004.1.2 exception]. Plan the
  stairs on real numbers plus a margin (judgement).

**Ladders: for service only.**
- OSHA [S5]:
  - rungs 254 to 356 mm (10 to 14 in) apart;
  - 406 mm (16 in) clear width;
  - 178 mm (7 in) clear behind;
  - side rails 1.07 m (42 in) above the landing;
  - no pitch past 90 degrees.
- Ladders that put a person more than 7.3 m (24 ft) above a lower level need a ladder safety system
  or personal fall arrest. Cages stop counting: "On and after November 18, 2036, all fixed ladders
  are equipped with a personal fall arrest system or a ladder safety system" [S6].
- ISO 14122-1's bands [S7]:
  - ramp, more than 0 up to 20 degrees;
  - stair, more than 20 up to 45;
  - stepladder, more than 45 up to 75;
  - ladder, more than 75 to 90.

**Lifts.**
- **Firefighters lifts.**
  - EN 81-72 minimum: car 1,100 x 1,400 mm, 630 kg, door 800 mm. For evacuation, 1,100 x 2,100 mm
    and 1,000 kg. The car must reach the farthest floor within 60 s [S9, S10].
  - UK guidance: a basement more than 10 m below the fire service's vehicle access needs
    firefighting shafts containing firefighting lifts [S11, 17.3a]. The 18 m underside does
    (derived).
  - Every point should be within 60 m of hose from a fire main outlet in a shaft [S11, 17.8]. That
    means a shaft about every 120 m along a lane (derived).
  - The home's 1,600 kg car is big enough. A firefighters lift also needs a protected lobby, its own
    power supply and firefighter controls, so put shared firefighting lifts in the firefighting
    shafts beside the protected stairs (judgement).
- **Goods and vehicle lifts:** KONE TranSys [S12]:
  - 1,000 to 5,000 kg at 0.5 to 1.6 m/s;
  - travel up to 40 m (up to 4,000 kg) or 23 m (5,000 kg), so any size suits 18 m (derived);
  - vehicle version: a 3,000 kg car 2.5 x 5.5 m with a 2.2 m door in a 3.62 x 6.055 m shaft, or a
    4,000 kg car 3.0 x 6.0 m;
  - car height up to 2.7 m, door height up to 2.4 m.
- **Passenger speed for an 18 m rise:** **1.6 m/s** takes 14.6 s and 1.0 m/s takes 20.6 s (derived
  from KONE's planning kinematics: 0.8 m/s², 1.2 m/s³ and a 0.7 s start delay [S13]). Use 1.6 m/s in
  public lifts; 1.0 m/s is fine for a home's own lift (judgement).
- **Traffic:**
  - Residential interval 60, 80 or 100 s at 7.5% demand (ISO 4190-6:1984, through [S14]).
  - A worked office example: 30 s and 12% in five minutes [S13].
  - Average wait no more than 20 s in the worst five minutes for a prestige office [S15].

**Escalators and moving walks.**
- 18 m is **one escalator** at 30 degrees. EN 115-1 allows 30 degrees at any rise and any speed up
  to 0.75 m/s; 35 degrees only up to a 6 m rise and 0.5 m/s [S16]. KONE's TransitMaster 140 page
  lists rises up to 18 m [S17].
- One 30-degree escalator is 36.0 m of incline, 31.2 m in plan, plus landings (derived).
- 1,000 mm steps carry 6,000, 7,300 or 8,200 people an hour at 0.5, 0.65 or 0.75 m/s [S16].
- Trolleys are banned on escalators [S16].
- Inclined moving walks run at 10 to 12 degrees and 0.5 m/s [S16]. 18 m at 12 degrees is 84.7 m in
  plan (derived).
- Use them only at public hubs: the mall, tram stops and hangar halls (judgement).

**Vehicle ramps.**
- **Carts and small vehicles** [S18]:
  - at most 12%, with half-grade transitions over 3.66 m;
  - one-way 3.04 m straight or 4.57 m curved; two-way 6.10 m straight or 9.10 m curved, with a
    0.5 m median;
  - inside radius at least 5.5 m; superelevation at most 0.10.
- Singapore: 3.6 m straight and 4.2 m curved for a single lane [S19]. IBC: ramps that hold parking
  no steeper than 1:15 [S3].
- 18 m takes 150 m straight at 12%. A helix with a 12 m inside radius, a 4.57 m lane and 10% on the
  centreline takes 2.0 turns and is 33 m across (derived).
- **Pallet trucks, forklifts and tow tractors** should go by goods lift (judgement):
  - pallet truck, 8% laden maximum [S20];
  - forklift, 11.1% (line 5.7) or 17.8% (line 5.8, maximum) laden [S21];
  - tow tractor, 5% laden maximum [S22].
  - 18 m would take ramps of 225 m, 101 to 162 m and 360 m (derived). HSE gives no numeric limit
    [S23].
- **Haul trucks stay below.** A Liebherr T 284 is 9.68 m wide [S25]. MSHA's rule (clearance on each
  side equal to half the widest vehicle) [S24] gives one lane of 19.4 m, or two of 33.9 m (derived).
  So **a 19 m freight lane is a single lane** for that class.
  - A T 284 climbs a 10% effective grade at 14.9 km/h.
  - Its clearance radius is 19.9 m [S25].
- **Headroom** on car ramps: 2.5 m (judgement). That clears the ADA's van height of 2,490 mm [S1]
  and the IBC garage minimum of 2,134 mm [S3].

**Trams.**
- **Gauge 1,435 mm** [S27].
- **Vehicle:** a low-floor tram of the Siemens Avenio class [S28, S29]:
  - 2.30 to 2.55 m wide, 35 to 37 m long, 3.65 m tall;
  - entrance 300 to 350 mm high;
  - 218 to 232 people at 4 per m²;
  - tightest curve 25 m; steepest gradient 8%;
  - 70 to 80 km/h; starting acceleration 1.2 m/s².
- **Speed round the ring is set by the weight change, not the tram.**
  - Cruise at **7 m/s (25 km/h)**: weight stays within about ±10% (+9.6% / -9.1%) (derived), the
    width of NASA's 0.9 to 1 g living band [S34].
  - **10 m/s (36 km/h)** at most. At 9.7 m/s the spinward change reaches the 1.31 m/s² (4.30 ft/s²)
    that Los Angeles treats as the most a road dip may comfortably impose [S37] (derived; treating a
    sustained change like a brief one is judgement).
  - Half a lap (7.2 km) at 7 m/s takes 17 minutes (derived).
- **Along the axis** there is no spin penalty. Run at 50 km/h between stops (judgement).
- **Platforms** [S30]:
  - level boarding: a step of at most 35 mm and a gap of at most 75 mm;
  - more than 400 mm above rail counts as a high platform;
  - at least 1.5 m from the edge to any structure; island platforms normally 3.0 m;
  - headroom at least 2.3 m.
  - Build at the car's floor height, 300 to 350 mm.
- **Clearances** [S30]:
  - 200 mm between the dynamic kinematic envelopes of two trams, 600 mm with poles between them,
    1,200 mm with a fence;
  - 300 mm to a kerb.
  - A double track of 2.55 m cars needs about 5.9 m before the cars' sway is added (derived), so
    give trams their own band, not a 6 m path (judgement).
- **Automated people mover option:** Alstom Innovia APM 300 [S31, S32]:
  - 80 km/h;
  - 103 people per car;
  - headways down to 60 s;
  - up to 36,000 people per hour per direction.
- **Comfort:** both acceleration and its rate of change (jerk) matter [S33]. The numbers were not
  readable. Lift planning uses 0.8 m/s² and 1.2 m/s³ [S13]. Accelerating round the ring at
  1.2 m/s² changes apparent gravity at only 0.16 m/s³ (derived).

**Sound.** No figure for industry beside homes was found (negative finding).
- Between homes, UK guidance requires at least 45 dB DnT,w + Ctr through walls and floors, and
  impact sound through floors of at most 62 dB L'nT,w [S38].
- It adds that "A higher standard of sound insulation may be required" next to non-domestic spaces
  [S38, 0.8].
- The IBC asks for STC 50 (45 if field-tested), and IIC 50 for floors, between dwelling units and
  between a dwelling and public or service areas [S3, 1207].

**Roads and their doors (section 13).**
- **Lanes:** 3.66 m (12 ft) on industrial roads, 3.35 m (11 ft) urban, 2.74 m (9 ft) the
  residential minimum [S40]. Fire access needs 3.7 m between kerbs. A single lane may narrow to
  2.75 m, which "will still allow for occasional large vehicles" [S41].
- **Design vehicles:** TxDOT makes the WB-67 semitrailer (22.40 m long, 2.59 m wide, 4.11 m high
  [S39]) the minimum design vehicle for industrial streets with heavy truck traffic [S40].
  - At its tightest it turns on a 13.66 m outside and 0.58 m inside radius, sweeping a band 13.1 m
    wide; a single-unit SU-30 needs 12.74 m outside [S40] (derived).
  - No semitrailer can turn round inside a 19 m lane: that takes a 27.3 m circle (derived).
  - A Linde E20 P forklift turns on 1,728 mm [S21].
- **Grades:** 8% on urban local streets, up to 15% "in very constrained conditions", and 5% (6% in
  rolling terrain) where heavy trucks are over 10% of traffic [S40]. No source sets a maximum for a
  laden truck or machine (negative finding). An 18 m truck ramp at 5% is 360 m long (derived).
- **Clearance over roads:**
  - US: 5.03 m (16.5 ft), and 5.33 m (17.5 ft) under signs and footbridges [S40].
  - UK: 5.30 m under bridges, 5.70 m under footbridges and gantries, 6.45 m on high load routes,
    each plus an allowance S [S42].
  - Proposed: 5.7 m under every walkway or structure over a road, 6.45 m over the freight lanes
    (judgement).
- **Speeds:** MfS recommends at most 20 mph (32 km/h) on residential streets [S41]; TxDOT designs
  urban local streets for 25 to 30 mph [S40]. Stopping sight distance is 18 to 23 m at 25 to
  30 km/h (MfS) and 47 to 61 m at 25 to 30 mph (AASHTO, through TxDOT).
- **On the spinning floor** (derived):
  - 25 km/h round the ring keeps everyone within ±10% (+9.5% / -9.1%); MfS's 20 mph gives +12.3% /
    -11.6%. Along the axis nothing changes.
  - The spin lengthens an antispinward stop by 3% at 30 km/h and 7% at 50 km/h, and adds 12% to tyre
    and deck loads spinward at 32 km/h.
  - Proposed: one 25 km/h limit on every topside street; fast and heavy traffic runs along the axis
    (judgement).
- **Big movers and doors:** SPMT modules are 2.43 or 3.0 m wide and carry 40 to 60 t per axle line,
  at about 1 km/h laden [S43 to S46]. ASSA ABLOY's Megadoor VL3116 comes up to 14 x 16 m and opens at
  0.2 to 0.3 m/s; the VL3190 hangar door up to 19 x 20 m [S47, S48].
- **Walking machines:** the real ones near 8 t are Sakakibara Kikai's Mononofu (8.5 m tall, more
  than 7 t, under 1 km/h) [S50] and Menzi Muck's M220 walking excavator (7.1 t) [S56]. The 4 t class
  (Kuratas, Prosthesis) is 4 m tall and up to 5.5 m wide [S52, S53].
  - Proposed for an 8 t home-built mech (judgement): an envelope 6 m wide and 9 m tall, a 7 m lane
    with 9.5 m clear, and a **7.0 x 9.5 m door**, a standard Megadoor size.
  - It fits the underside, not the topside's 6 m paths.
- **The vehicles the game lists without sizes** (length x width x height):
  - a 1.65 t mini excavator is 3.55 x 0.99 to 1.24 x 2.34 m [S57];
  - a 2.3 t farm tractor is 3.51 x 1.86 x 2.47 m [S58];
  - a 6.6 t box-truck chassis is 6.01 x 2.07 x 2.32 m, body excluded [S59].

## 1. The spin

### 1.1 The setting's numbers, checked

ω = 2π / 96 s = 0.065450 rad/s = 0.625 rpm. At r = 2,286 m (all derived):

| Quantity | Value |
|---|---|
| Floor speed ωr | 149.62 m/s |
| Floor gravity ω²r | 9.792 m/s² = 0.9986 g |
| Turn for exactly 1 g at 2,286 m | 95.93 s (0.6255 rpm), floor speed 149.73 m/s |
| 0.63 rpm exactly | 95.24 s, 150.82 m/s, 1.015 g |
| Floor speed 151.3 m/s at 2,286 m | 94.93 s, 1.021 g |
| Underside floor, 18 m further out (r = 2,304 m) | 1.0064 g, 0.8% heavier than topside |
| Gravity difference over a 1.8 m person | 0.08% |

So the brief's figures do not all agree: 2,286 m, 96 s and 1 g fit together (to 0.14%), but 151 m/s
belongs to a slightly faster spin or a larger radius. The tables below use 149.6 m/s. At 151.3 m/s
the percentages change by at most 0.5 points (derived).

The spin rate is far inside every comfort limit read:
- NASA SP-413 (1977): "1 rpm is set as the upper limit of permissible rotation rate", and people
  "can eventually adapt to rates below 3 rpm after prolonged exposure" [S34].
- Globus and Hall (2017): "Up to 2 rpm should be no problem for residents and require little
  adaptation by visitors"; up to 4 rpm needs some visitor training; up to 6 rpm "is unlikely to be a
  problem for residents" [S35].
- SpinCalc tabulates five published comfort charts. Their minimum rim speeds are 6, 7 and 10 m/s
  (two charts give none). Their maximum spins are 3 to 6 rpm [S36].

At 0.625 rpm and 149.6 m/s, the ring is 5 to 25 times beyond those thresholds (derived).

### 1.2 Moving round the ring

In the rotating frame, a person moving at v along the floor in the plane of rotation is, in the
non-rotating frame, moving on a circle at ωr ± v. So their apparent gravity is
**g' = (ωr ± v)² / r** (derived from circular motion). The difference from ω²r is
±2ωv + v²/r: the Coriolis term is ±2ωv, and it points radially, along "down".

SpinCalc puts the same thing as a ratio: "the ratio of Coriolis to centripetal acceleration is twice
the ratio of the relative velocity to the habitat's tangential velocity" [S36]. At 149.6 m/s that is
1.3% per m/s (derived).

| v | km/h | Spinward g' | Change | Antispinward g' | Change |
|---|---|---|---|---|---|
| 1.4 m/s | 5 | 9.977 m/s² (1.017 g) | +1.9% | 9.610 m/s² (0.980 g) | -1.9% |
| 5 m/s | 18 | 10.458 m/s² (1.066 g) | +6.8% | 9.149 m/s² (0.933 g) | -6.6% |
| 10 m/s | 36 | 11.145 m/s² (1.137 g) | +13.8% | 8.527 m/s² (0.870 g) | -12.9% |
| 15 m/s | 54 | 11.854 m/s² (1.209 g) | +21.1% | 7.927 m/s² (0.808 g) | -19.0% |
| 20 m/s | 72 | 12.585 m/s² (1.283 g) | +28.5% | 7.349 m/s² (0.749 g) | -24.9% |
| 30 m/s | 108 | 14.113 m/s² (1.439 g) | +44.1% | 6.259 m/s² (0.638 g) | -36.1% |

All derived, with ω = 2π/96 s and r = 2,286 m. Further derived points:
- ±10% is reached at 7.30 m/s spinward and 7.68 m/s antispinward.
- An antispinward vehicle at 149.6 m/s would be weightless.
- Because round-the-ring Coriolis is radial, it changes weight but does not tilt "down". The floor
  feels level at any speed (derived).

### 1.3 Along the axis: no Coriolis force

The Coriolis acceleration is -2ω x v. For motion parallel to the spin axis, v is parallel to ω and
the cross product is zero (derived). SP-413 says the same in words: the force "depends upon both the
speed of motion and its direction relative to the axis of rotation. The direction of the force is
perpendicular to both the velocity and the axis of rotation" [S34]. A tram, cart or runner moving
along the 2,670 m axis feels exactly the floor's gravity. Only the radial component of a lift's
motion matters there: 2ωv = 0.131 m/s² (1.3% of g) at 1.0 m/s and 0.21 m/s² at 1.6 m/s, pushing
sideways (derived). Globus and Hall note that for a radial ladder or elevator "the Coriolis
acceleration is tangential" [S35].

### 1.4 What the comfort sources say about speed

- SP-413 asks that people living permanently in space "live between 0.9 g and 1 g" and calls the
  10% band arbitrary [S34]. The spinward direction leaves the band at once, because the floor is
  already at 0.9986 g. The antispinward direction drops below 0.9 g at 7.6 m/s (derived). The band was set
  for living, not for a ride of minutes (judgement).
- No source read gives a limit for a sustained change in apparent weight lasting minutes (negative
  finding).
- The nearest numbers read are road-design limits for brief vertical acceleration on dips. Los
  Angeles uses 1.79 ft/s² (0.546 m/s²) as passing unnoticed, and a maximum that "still provides
  comfort" of 4 to 5 ft/s², designing with 4.30 ft/s² (1.311 m/s²) [S37]. The spinward change
  reaches 0.546 m/s² at 4.1 m/s and 1.311 m/s² at 9.7 m/s (derived).
- Walking (±1.9%, ±0.18 m/s²) stays under the unnoticed value; running at 5 m/s (+6.8%) does not
  (derived).

## 2. Paths, walks and walking speeds

**Widths.**
- ADA 403.5.1: clear width "36 inches (915 mm) minimum", narrowing to 32 in (815 mm) for at most
  24 in (610 mm) [S1].
- ADA 403.5.3: "An accessible route with a clear width less than 60 inches (1525 mm) shall provide
  passing spaces at intervals of 200 feet (61 m) maximum". A passing space is 60 x 60 in, or a T with
  48 in arms [S1].
- ADA 403.5.2: turns of 180 degrees need 42, 48 and 42 in widths, or 60 in [S1].
- Approved Document M Volume 2 [S2]:
  - 1.11: "A surface width of 1800mm can accommodate any amount of non-vehicular traffic without
    the need for passing places."
  - Level approach (1.13): 1.5 m wide, with passing places 1.8 x 2 m, clear to 2.1 m high.
  - Corridors at least 1,200 mm, with passing places of 1,800 x 1,800 mm.
- Network Rail: "the minimum clear width for any passageway is 2.2m", which is 1.6 m between wall
  finishes plus 0.3 m of edge effect each side [S26].

**Slopes.** ADA 403.3: "The running slope of walking surfaces shall not be steeper than 1:20. The
cross slope of walking surfaces shall not be steeper than 1:48." [S1]. ADM treats a corridor floor
steeper than 1:20 as a ramp [S2].

**Flow.** Network Rail's station planning values, defined against Fruin's levels of service [S26]:
- level C is "Slightly restricted circulation, with difficulty passing others";
- normal operation: one-way passageways 50 ppmm (level D), two-way 40 ppmm (level C);
- stairs 35 ppmm one-way and 28 ppmm two-way; ramps 36 ppmm; escalators 100 ppmm;
- evacuation values from BS 9992: passageways 80, stairs 56, ramps 56, escalators 75 ppmm.

| Path | One-way, 50 ppmm | Two-way, 40 ppmm |
|---|---|---|
| 6 m round path | 18,000 an hour | 14,400 an hour |
| 8 m cross path | 24,000 an hour | 19,200 an hour |

All derived. Even if every resident of a full ring (about 20,500, section 11.5) walked at once, the
paths would not be the limit (judgement).

**Walking speed.** "most passengers travel at speeds between 0.6 to 2.0m/s on flat surfaces"; an
unencumbered adult "may travel at a speed of 1.5m/s, or above" [S26]. Plan on 1.2 m/s for mixed
groups (judgement; the MUTCD's crossing speed could not be read). Times (derived):

| Trip | At 1.2 m/s | At 1.4 m/s |
|---|---|---|
| Full lap, 14,363 m | 199 min | 171 min |
| Half lap | 100 min | 86 min |
| Along the axis, 2,670 m | 37 min | 32 min |

SP-413's design for comparison: a 400 m walk "is about the greatest distance anyone resides from an
elevator, and the walk takes only 5 min", and residents "walk 60 m to the ring road" to catch a
transport car [S34]. That is a useful target for stop spacing (judgement).

**Cart and vehicle lanes in a path.** A car park's straight one-way ramp is 3.04 m and its two-way
ramp 6.10 m [S18]; Singapore's single lane is 3.6 m [S19]. A 6 m path therefore holds one car-width
lane plus a 1.8 m footway, or two narrow cart lanes and no footway (derived). The home-grid's "two
carts pass and a small emergency vehicle" fits only if carts are narrower than cars. Cart widths were
not read (judgement and negative finding).

## 3. Public pedestrian ramps

**ADA** [S1]:
- 405.3: "Cross slope of ramp runs shall not be steeper than 1:48."
- 405.5: clear width between handrails "36 inches (915 mm) minimum".
- 405.7: landings at the top and bottom of each run, at least as wide as the widest run,
  "60 inches (1525 mm) long minimum". A change of direction needs 60 x 60 in.
- Advisory 405.7: curved ramps with small radii "cannot, by their nature, meet the requirements".
- 405.8: handrails where the rise is greater than 6 in (150 mm).
- 505: handrails on both sides, 34 to 38 in (865 to 965 mm) high, 1¼ to 2 in (32 to 51 mm) round,
  1½ in (38 mm) clear of the wall, extending 12 in (305 mm) at ramps.
- 405.9: edge protection, either a 12 in extended surface or a curb that stops a 4 in sphere.

**UK Approved Document M Volume 2** [S2]:
- Table 1, "Limits for ramp gradients" (going, gradient, rise): "10m 1:20 500mm", "5m 1:15 333mm"
  and "2m 1:12 166mm", interpolated in between ("1:14 for a 4m going or 1:19 for a 9m going").
- 1.26:
  - no flight with a going over 10 m or a rise over 500 mm;
  - a lift "when the total rise is greater than 2m";
  - at least 1.5 m wide;
  - landings at least 1.2 m at the foot and head, 1.5 m intermediate;
  - passing landings of 1,800 x 1,800 mm where there are three or more flights;
  - handrails on both sides; a kerb of at least 100 mm;
  - steps as well when the rise is over 300 mm.

**Network Rail** repeats the 10 m and 0.5 m flight limits and the lift beyond 2 m, and recommends
2 m between handrails at busy stations [S26].

**For an 18 m change of level** (derived):

| Rule set | Flights | Sloped length | Landings | Total length |
|---|---|---|---|---|
| ADA 1:12, 760 mm runs, 1,525 mm landings | 24 | 216 m | 23 | 251 m |
| ADM 1:15, 5 m goings, 1.5 m landings | 55 | 275 m | 54 | 356 m |
| ADM 1:20, 10 m goings, 1.5 m landings | 36 | 360 m | 35 | 412 m |

The ADA permits the 251 m ramp. UK guidance requires a lift anyway once the rise passes 2 m. A ramp
the length of five plots is no way to move people 18 m (judgement), so the shared cell's "vehicle
ramp" should be a vehicle ramp only (section 8), and people use lifts, stairs and escalators.

## 4. Protected stairs

**The rules.** IBC 2012 [S3]:

| Item | Rule |
|---|---|
| Width (1009.4) | 44 in (1,118 mm); "occupant load of less than 50 ... not less than 36 inches (914 mm)" |
| Width by capacity (1005.3.1) | 0.3 in (7.6 mm) per occupant; 0.2 in (5.1 mm) with sprinklers and an emergency voice/alarm system |
| Headroom (1009.5) | 80 in (2,032 mm) |
| Risers and treads (1009.7.2) | risers "7 inches (178 mm) maximum and 4 inches (102 mm) minimum"; treads 11 in (279 mm) minimum |
| Landings (1009.8) | at least the stair's width; on a straight run the depth "need not exceed 48 inches (1219 mm)" |
| Rise per flight (1009.10) | "A flight of stairs shall not have a vertical rise greater than 12 feet (3658 mm) between floor levels or landings." |
| Handrails (1009.15) | on each side |
| Enclosure (1022.2) | "not less than 2 hours where connecting four stories or more and not less than 1 hour where connecting less than four stories"; basements count |
| Lifts (1022.4) | "Elevators shall not open into interior exit stairways and ramps." |
| Spiral stairs as exits (1009.12) | only within dwelling units, or from a space of at most 250 sq ft (23 m²) serving at most five occupants |

IBC 2021 gives the same core numbers [S4, and the 2026-12-15 scan's section 2.2].

UK external stairs (ADM 1.33) [S2]:
- at least 1.2 m wide;
- risers 150 to 170 mm, goings 280 to 425 mm;
- at most 12 risers a flight for goings under 350 mm;
- a central handrail where wider than 1.8 m.

**Underground rules.** IBC 405 covers floors "more than 30 feet (9144 mm) below the finished floor
of the lowest level of exit discharge" [S3]. The underside floor is 18 m (59.06 ft) below topside,
so it applies if exits discharge topside (derived). It requires:
- Type I construction (405.2);
- sprinklers throughout (405.3);
- smoke control (405.5);
- at least two exits from each level (405.7.1);
- standby power (405.8);
- stairs that are smokeproof enclosures (405.7.2), or pressurized stairs (1022.10).

Below 60 ft (18,288 mm), the floor must also be split into at least two compartments of roughly
equal size, separated by smoke barriers, each with direct access to an elevator (405.4). At 59.06 ft
the underside is 0.29 m short of that (derived). A thicker deck or a taller underside would cross
it. The section 11 compartments satisfy it anyway.

Whether a glass-roofed topside counts as "outside" for exit discharge is a judgement. Treat it as
the exterior and public way, because it is one open volume 30 to 66 m tall (judgement).

**For 18 m** (derived):
- 102 risers of 176.5 mm.
- At least 5 flights; 6 flights of 17 risers, each rising 3.0 m with a run of 4.46 m.
- Headroom is no problem: each flight's 3.0 m rise exceeds 2,032 mm.

| Flight width | Switchback plan (2 flights side by side + 2 landings) | Area |
|---|---|---|
| 1,118 mm (44 in) | 2.34 x 6.70 m | 15.7 m² |
| 1,422 mm (56 in) | 2.94 x 6.90 m | 20.3 m² |
| 1,830 mm (72 in) | 3.76 x 6.90 m | 26.0 m² |

All six flights stack in the same plan. Walls, a pressurization shaft or vestibule, and the
firefighting lift lobby (section 6.1) come on top.

**How many people a stair carries.**
- At 5.1 mm per occupant, a 1,422 mm stair counts for 278 occupants (derived).
- Network Rail's evacuation value of 56 ppmm moves 80 people a minute down a 1.42 m stair
  (derived) [S26].

**Recommended** (judgement): 1,422 mm flights, 2-hour enclosures (the 1-hour minimum is for low
buildings, and these stairs are a ring's only way up in a fire), pressurized, each paired with a
firefighting lift. They stand at the compartment spacing of section 11, not on a 76 m grid round
every point.

## 5. Ladders and the ISO 14122 bands

**OSHA 29 CFR 1910.23**, as amended to 17 December 2019 [S5]:
- (b)(2): rungs "not less than 10 inches (25 cm) and not more than 14 inches (36 cm) apart".
- (b)(4): fixed ladders have a clear width of "16 inches (41 cm)" between the rails.
- (d)(2): 7 in (18 cm) clear behind the rungs.
- (d)(4): side rails extend 42 in (1.1 m) above the landing.
- (d)(11): no pitch greater than 90 degrees.
- (d)(13): without a cage, 15 in (38 cm) clear each side of the centre line and 30 in (76 cm) on the
  climbing side.
- Mobile ladder stands: a slope of at most 60 degrees.

**OSHA 29 CFR 1910.28(b)(9)** [S6]:
- Where a fixed ladder extends more than 24 ft (7.3 m) above a lower level, ladders installed
  before 19 November 2018 need a personal fall arrest system, a ladder safety system, a cage or a
  well. Ladders installed on or after that date need fall arrest or a ladder safety system.
- "(D) Final deadline. On and after November 18, 2036, all fixed ladders are equipped with a
  personal fall arrest system or a ladder safety system."
- Rest platforms at most 150 ft (45.7 m) apart where a ladder safety system is used. Where caged
  sections remain, they are offset, with landings every 50 ft (15.2 m).

An 18 m service ladder therefore needs a ladder safety system (a rail and a sliding arrester) and no
rest platform (derived).

**ISO 14122-1:2001** definitions, from the free sample [S7]:
- ladder: "angle of pitch from more than 75 ° to 90 °", with rungs;
- stepladder: "more than 45 ° up to 75 °", with steps;
- stair: "more than 20 ° up to 45 °", with steps;
- ramp: "more than 0 ° up to 20 °".

The sample's contents list "5.2 Preferred means of access" and "5.4 Choice among lift, ramp or
stair", but their text is beyond the sample (negative finding).

A machinery maker's guide calls 30 degrees "ideal for transporting loads" on stairs and 38 degrees
an ergonomic climb, and advises ramps of no more than 10 degrees where possible [S8]. It is a
manufacturer's page, not the standard.

**Recommended** (judgement): ladders only in service shafts and plant, never on a public route. Use
ladder safety systems from the start, since cages stop counting in 2036.

## 6. Lifts

### 6.1 Firefighters lifts and firefighting shafts

**EN 81-72**, through KONE [S9, S10]:
- "Minimum car size 1100 mm x 1400 mm, 630 kg"; "Minimum door width 800 mm".
- "When evacuation required, minimum 1100 mm x 2100 mm for 1000 kg."
- The lift must "reach the highest floor to be served in firefighting operations from the fire
  service access level within 60 sec." Above 200 m of travel, add 1 s per 3 m [S9].
- A roof trap door of 400 x 600 mm for 630 kg cars, 500 x 700 mm for larger ones [S9].

For 18 m, the 60 s limit asks only for an average of about 0.36 m/s after door times (derived), so
speed is not the constraint. The constraints are the protected lobby, water protection, power and
controls (judgement). The standard's current edition is reported as 2020; it was not read.

**UK Approved Document B Volume 2** (2019 edition, as amended to 2026) [S11]:
- 17.2: a storey more than 18 m above the fire service's access level needs firefighting shafts
  with firefighting lifts.
- 17.3a: "There is a basement more than 10m below the fire and rescue service vehicle access level.
  The firefighting shafts should contain firefighting lifts."
- 17.3b: two or more basement storeys each of at least 900 m² need firefighting shafts, without
  lifts.
- 17.5 and 17.6: at least two firefighting shafts where storeys are large.
- 17.8: every part of a storey should be within 60 m of a fire main outlet in a firefighting shaft,
  measured as hose would be laid (45 m from a protected stair in an unsprinklered building).

With the topside as the access level, the 18 m underside is a basement more than 10 m down, so
firefighting lifts are required (derived). A 60 m hose reach along the lanes puts shafts about every
120 m along a lane, or about every 85 m on a square grid if hose can run diagonally (derived).

**IBC** [S3]:
- Fire service access elevators are required only above 120 ft (36,576 mm) (403.6.1), at "not less
  than 3500 pounds (1588 kg)".
- The lobby is at least 150 sq ft (14 m²), with a least dimension of 8 ft (2,440 mm) (3007.7.4).

The home's 1,600 kg car meets that size. Size the shared firefighting lifts the same, so a
stretcher and crew fit (judgement).

**Recommended** (judgement):
- Every protected stair of section 4 shares a firefighting shaft with a firefighting lift of
  1,600 kg (1,400 x 2,400 mm car), opening into a 14 m² protected lobby on both levels.
- The shafts stand at about 120 m along the freight lanes, which also meets the 60 m hose rule.

### 6.2 Goods and vehicle lifts

**KONE TranSys**, EN 81-20 [S12]:
- "Load capacity 1000 – 5000 kg / 13 – 66 persons"; "Speed 0.5 – 1.6 m/s".
- "Max. travel 40 m up to 4000 kg, 23 m up to 5000 kg".
- Car height up to 2,700 mm; car door height up to 2,400 mm.
- EN 81-72 is an option.
- The "KONE VEHICLE LIFT" is "suitable for vehicle transportation from underground or rooftop car
  parks".

Vehicle-lift rows (load, car width x depth, door width, shaft width x depth) [S12]:

| Speed | Load | Car | Door | Shaft |
|---|---|---|---|---|
| 0.5 or 1.0 m/s | 3,000 kg (40 persons) | 2,500 x 5,500 mm | 2,200 mm | 3,620 x 6,055 mm |
| 0.5 m/s | 4,000 kg (53 persons) | 3,000 x 6,000 mm | 2,700 mm | 4,120 x 6,555 mm |

18 m is within every size's travel limit (derived). A 3,000 kg vehicle lift takes a car, a cart or
a laden pallet truck with its driver (judgement). Vehicles taller than 2.4 m (the door) or longer
than 5.5 to 6 m cannot use it (derived).

### 6.3 Passenger speed for an 18 m rise

KONE's planning paper assumes acceleration 0.8 m/s², jerk 1.2 m/s³, speeds of 1 to 2 m/s and a
start delay of 0.7 s [S13]. With those, the flight time is d/v + a/j + v/a + start delay, valid when
d ≥ (a²v + v²j)/(ja) (derived):

| Rated speed | Reaches full speed within 18 m? | 18 m flight time |
|---|---|---|
| 1.0 m/s | yes (needs 1.9 m) | 20.6 s |
| 1.6 m/s | yes (needs 4.3 m) | 14.6 s |
| 2.5 m/s | yes (needs 9.5 m) | 11.7 s |

All derived. 1.6 m/s saves 6 s a trip over 1.0 m/s; 2.5 m/s saves only 3 s more (derived). The
Coriolis side push at 1.6 m/s is 0.21 m/s² (section 1.3).

### 6.4 Traffic: interval and waiting time

- ISO 4190-6:1984, for residential buildings: demand 7.5% of the population in five minutes, and
  "Three values of interval, 60, 80 and 100 seconds" [S14]. Its 2014 revision became ISO 8100-32,
  which could not be read.
- Car areas [S14]: a 1,600 kg car has 3.56 m², and Pmax is 17.0 people at 0.21 m² each.
- KONE's worked example: 12% in five minutes, an interval of 30 s and a nominal travel time of 32 s.
  The paper says such values "do not represent requirements for any specific building type" [S13].
- For a prestige office, the average wait in the worst five minutes is "not to exceed 20 seconds",
  and the transit at most 80 s [S15].

A home's own lift has an interval of zero, because it waits for one household (judgement). Shared
lifts at public places should aim for a 30 s interval or less (judgement, from [S13, S15]).

## 7. Escalators and moving walks

KONE's planning guide, citing EN 115-1 [S16]:
- **Inclination:** "The maximum angle of inclination under EN 115-1 is 35°, subject to the
  following restrictions: The vertical rise must not exceed 6000 mm; The step band speed must not
  exceed 0.5 m/s".
- "Escalators with a 30° angle of inclination or less are permitted at any step band speed (up to
  the EN 115-1 maximum of 0.75 m/s) or vertical rise."
- Above 0.5 m/s: at most 30 degrees, at least three flat steps, an upper transition radius of at
  least 1.5 m. Above 0.65 m/s: radii of 2.0 m (lower) and 2.6 m (upper), and four flat steps.
- **Step widths:** EN 115-1 allows 580 to 1,100 mm; Europe uses 600, 800 and 1,000 mm.
- **Practical capacity**, people an hour:

| Step | 0.5 m/s | 0.65 m/s | 0.75 m/s |
|---|---|---|---|
| 600 mm | 3,600 | 4,400 | 4,900 |
| 800 mm | 4,800 | 5,900 | 6,600 |
| 1,000 mm | 6,000 | 7,300 | 8,200 |

- **Trolleys:** "The use of both shopping trolleys and baggage carts on escalators is unsafe and
  not permitted". On moving walks, trolleys "will reduce capacity by approximately 80%".
- **Moving walks (autowalks):**
  - inclined walks at 10, 11 or 12 degrees (12 most often), 0.5 m/s as standard;
  - "The maximum permitted pallet band speed under EN 115-1 is 0.75 m/s", or up to 0.90 m/s for
    widths up to 1.1 m with at least 1.6 m flat before the combs;
  - 0.65 m/s recommended for level walks;
  - pallets 800, 1,000 or 1,100 mm when inclined over 6 degrees; 1,000, 1,200 or 1,400 mm when
    level;
  - a standby speed of 0.2 m/s.

KONE's TransitMaster 140 page gives "Vertical rise: up to 18 m", "Inclination: 27.3–30º", 1,000 mm
steps and speeds of 0.5, 0.65 and 0.75 m/s [S17]. The same page's comparison table gives 35 m.
That is a discrepancy on the maker's own page.

**For 18 m** (derived):

| Escalator angle | Length on the incline | Length in plan (landings extra) |
|---|---|---|
| 27.3 degrees | 39.2 m | 34.9 m |
| 30 degrees | 36.0 m | 31.2 m |
| 35 degrees (needs 3 escalators of at most 6 m, with landings between) | 31.4 m | 25.7 m |
| Inclined walk, 12 degrees | 86.6 m | 84.7 m |

One 30-degree escalator of 1,000 mm steps at 0.5 m/s carries 6,000 people an hour, which is Network
Rail's escalator planning value of 100 ppmm across 1 m [S16, S26] (derived). The equivalent stair at Network Rail's
one-way 35 ppmm would need to be 2.9 m wide (derived).

**Recommended** (judgement): escalators only where crowds gather (the mall, the town hall, tram
stations and hangar halls), paired up and down, 1,000 mm, 30 degrees, 0.5 m/s. Never use them for
goods: goods go by the lifts of section 6.2.

## 8. Vehicle ramps

### 8.1 Car-park ramps

**City of Kitchener, Urban Design Manual, Parking Structures** (2010) [S18]:
- "Grade - maximum 12%".
- Transition grade at half the ramp's grade over at least 3.66 m.
- "One-way Ramp Width - 3.04 metre minimum"; "Two-way Ramp Width - 6.10 metre minimum".
- "One-way Curved Ramp Width - 4.57 metre minimum"; "Two-way Curved Ramp Width - 9.10 metre
  minimum", including "a 0.50 metre centre median".
- "One-way Curved Ramp Radius - 5.5 metre minimum (inside radius)".
- "Curved Ramp Super Elevation - 0.10 metres/metre maximum".
- Parking floors slope 0.5% to 5%.

**Singapore LTA, Quick Guide 17**, July 2025 [S19]:
- "Min. width of single-lane ramp/accessway (on straight): 3.6m clear (for cars)".
- 4.2 m clear on a curve.
- A transition of 1 to 1.5 m at 1:20 recommended.
- Ramps forming part of a parking aisle "should not be steeper than 1:20".

**IBC 2012** [S3]:
- 406.4.1: a parking garage's clear height is "not less than 7 feet (2134 mm)".
- 406.4.4: vehicle ramps are not exits unless pedestrian facilities are provided, and ramps used for
  parking are at most "1:15 (6.67 percent)".

**ADA 502.5:** van vertical clearance "98 inches (2490 mm) minimum" [S1].

**For 18 m** (derived):

| Grade | Straight length |
|---|---|
| 6.67% (IBC parking ramp) | 270 m |
| 10% | 180 m |
| 12% (Kitchener maximum) | 150 m |

| Helix: inside radius, lane | Centreline grade | Rise a turn | Turns for 18 m | Inner and outer edge grade | Overall diameter |
|---|---|---|---|---|---|
| 5.5 m, 4.57 m | 12% | 5.87 m | 3.07 | 17.0% and 9.3% | 20.1 m |
| 10 m, 4.57 m | 10% | 7.72 m | 2.33 | 12.3% and 8.4% | 29.1 m |
| 12 m, 4.57 m | 10% | 8.98 m | 2.01 | 11.9% and 8.6% | 33.1 m |
| 15 m, 4.57 m | 8% | 8.69 m | 2.07 | 9.2% and 7.1% | 39.1 m |

A helix at Kitchener's minimum radius runs 17% on its inner edge (derived), so the 12% limit only
works on a wider helix. Kitchener does not say where the grade is measured (negative finding). A
12 m inside radius keeps the inner edge at 12% (derived). A one-way pair (up and down), or one
two-way helix of 9.10 m with a median, fits in a shared cell of about 34 x 34 m (derived and
judgement).

### 8.2 Pallet trucks, forklifts and tow tractors

The makers' data sheets follow the VDI 2198 line numbers:
- Jungheinrich EJE 120i walkie pallet truck (as of 02/2025): 2,000 kg, 5.6 km/h, "5.8 Maximum
  gradeability, loaded / unloaded % 8 / 20" [S20].
- Linde E20 P counterbalance forklift, series 1251: 2.0 t, 20 km/h; "5.7 Gradeability,
  laden/unladen % 11.1/18.9"; "5.8 Max. gradeability, laden/unladen % 17.8/29.9" [S21].
- Linde P20 tow tractor, series 1193: rated towed load 2.0 t, rated drawbar pull 400 N (1,760 N
  peak), 8 km/h; "5.8 Max. gradeability, laden/unladen % 5.0/10.0" [S22].
- HSE's HSG136 (3rd edition, 2014) warns that "Steep gradients can make operating vehicles
  difficult" but gives no number [S23] (negative finding).

An 18 m ramp would be 225 m for the pallet truck at 8%, 162 m for the forklift at its continuous
11.1% (101 m at its 17.8% short-term maximum), and 360 m for the tow tractor at 5% (derived). Goods
on wheels should change level by goods lift (section 6.2), not by ramp (judgement).

### 8.3 Haul trucks

- **MSHA's rule**, Roadways and Dumping Locations Inspection Handbook PH20-I-1 (November 2020) [S24]:
  "each lane of travel should provide clearance on both sides equal to one-half the width of the
  widest vehicle using the roadway", plus additional width around curves.
  - Berms are at least as high as the mid-axle height of the largest vehicle.
  - The handbook gives no maximum grade. It asks inspectors to check braking capability and
    encourages cab decals with the maker's maximum speeds on grades (negative finding on a number).
- **Liebherr T 284** brochure (08-2022) [S25]:
  - overall width 9,679 mm;
  - "Speed on grade: Diesel 14.9 km/h ... Trolley 23.9 km/h", at an "Effective grade 10%";
  - "Turning radius tire centerline 17.2 m", and a vehicle clearance radius of 19.9 m (ISO 5010).

Under MSHA's rule a T 284 needs **19.4 m** for one lane, and **33.9 m** for two lanes if the
clearance between them is shared (derived; the sharing is judgement). The underside's 19 m freight
lanes are therefore single-lane for the largest haul trucks: passing needs bays or a one-way loop
(derived and judgement). Turning a T 284 round needs a 39.8 m clear circle (derived). Haul trucks
should never change level (judgement); the 7.8 m canopy (2026-12-15 underside scan) does not fit
any lift.

### 8.4 Headroom

- A car ramp needs at least 2,134 mm (IBC) [S3]; 2,490 mm clears vans [S1]. Use **2.5 m**
  (judgement).
- A vehicle lift's door is at most 2.4 m tall [S12].
- The underside's 13 m clear is for its own traffic and is not a ramp question.

## 9. Trams round and along the ring

### 9.1 Gauge

UK Department for Transport, NTSN Infrastructure, Issue 2, May 2025, 4.2.4.1: "The GB track gauge
shall be the European standard nominal track gauge of 1 435 mm." [S27]. The Siemens Avenio datasheet
gives "Track gauge 1,435 mm" [S28]. Use 1,435 mm (judgement: the world's most common gauge, with the
widest choice of trams).

### 9.2 Vehicle

Siemens Avenio datasheets [S28, S29]:

| Item | The Hague (2014) | Nuremberg |
|---|---|---|
| Length | 35,000 mm | 36,850 mm |
| Width | 2,550 mm | 2,300 mm |
| Height (pantograph lowered) | 3,650 mm | not read |
| Floor | 100% low floor | low floor |
| Entrance height | 350 mm | 300 mm |
| Capacity at 4 people per m² | 232, including 64 seats | 218, including 62 seats |
| Maximum speed | 80 km/h | 70 km/h |
| Minimum horizontal curve radius | 25 m | not read |
| Maximum gradient | 8% | not read |
| Starting acceleration | 1.2 m/s² (maximum) | not read |
| Service deceleration | 1.2 m/s² (mean) | not read |
| Door clear width | 1.3 m | not read |
| Weight | axle load 8.8 t maximum | tare weight about 45 t |

Capacity per direction (derived):

| Headway | Avenio (232) |
|---|---|
| 10 min | 1,392 an hour |
| 5 min | 2,784 an hour |
| 2.5 min | 5,568 an hour |

### 9.3 Speed: the spin sets it round the ring

From the table in section 1.2 (all derived):
- **7 m/s (25 km/h)**: weight +9.6% spinward and -9.1% antispinward, within about ±10%.
- **10 m/s (36 km/h)**: +13.8% / -12.9%. The spinward change (1.35 m/s²) is just past Los Angeles'
  4.30 ft/s² design value for a comfortable dip [S37].
- **20 m/s (72 km/h)**: +28.5% / -24.9%. A standing passenger spinward feels 1.28 g for the whole
  ride (judgement: unacceptable for a public tram).

**Recommended** (judgement):
- Round-the-ring trams cruise at 7 m/s, never more than 10 m/s.
- A half-lap trip of 7.2 km takes 17 minutes at 7 m/s, plus stops (derived).
- For longer trips, an along-the-axis line can carry riders to a faster ring line on the other
  ring. Or riders go by the other direction round, whichever is shorter. That is the lane's design
  call.

The change in apparent gravity as a tram accelerates round the ring is gentle: d(g')/dt ≈ 2(ωr)a/r
= 2ωa, which is 0.157 m/s³ at a = 1.2 m/s² (derived). That is an eighth of the lift jerk of
1.2 m/s³ [S13]. Riders feel the speed, not the transition.

Along the axis, apparent gravity does not change with speed (section 1.3). The vehicle's own limits
rule: 70 to 80 km/h [S28, S29]. Reaching 80 km/h at 1.2 m/s² takes 18.5 s and 206 m, and as much
again to stop (derived). With stops every 400 to 500 m, a cruise of about 50 km/h is realistic
(judgement). End to end, 2,670 m takes about 3 minutes at 15 m/s (derived).

### 9.4 Curves

- **Horizontal:** the Avenio's minimum is 25 m [S28]. Junctions between round and along-the-axis
  lines need curves of at least that radius (derived); larger is gentler (judgement).
- **Vertical:** a track round the ring is a constant concave vertical curve of 2,286 m radius. That
  is far gentler than mainline rail's minimum of 900 m for a hollow (and 500 m for a crest) [S27,
  4.2.3.5] (derived).
- Mainline new lines need horizontal radii of at least 150 m [S27, 4.2.3.4]. That is a mainline
  figure, not a tram one.

### 9.5 Platforms

Commission for Railway Regulation (Ireland), tramway guidelines RSC-G-008-B [S30]:
- 7.4.5.1: platforms more than 400 mm above rail are "deemed to be a high platform".
- 7.4.5.3: for level access, the height difference "should not exceed 35mm".
- 7.4.7.1: the horizontal gap "should not exceed 75mm".
- 7.4.6.2: at least 1,500 mm from the platform edge to any structure; island platforms normally
  3,000 mm wide.
- 7.4.8.1: headroom on platforms "at least 2300mm".

**Recommended** (judgement):
- Platforms at the car's floor height: 350 mm for an Avenio of The Hague's type.
- 3.0 m wide for side platforms, 4.5 m or more for islands at busy stops.
- Platforms at least one car long: 37 m, or 74 m for coupled pairs.

### 9.6 Clearances

CRR RSC-G-008-B [S30]:
- Kinematic envelope and dynamic kinematic envelope (DKE) are defined in 7.2.2. The DKE adds the
  car's sway and track tolerances to the car's outline.
- DKE to DKE: 200 mm with no centre poles, 600 mm with centre poles, 1,200 mm with a centre fence.
- DKE to the edge of a traffic lane 200 mm, to a pole 200 mm, to a kerb 300 mm, to a fence 600 mm.
- 7.3.8.2: in new tunnels, walkways lie outside the swept path.

A double track of 2.55 m cars, kerbs both sides, needs at least 2 x 2.55 + 0.2 + 2 x 0.3 = 5.9 m,
before the sway inside the DKE is added (derived). The Avenio datasheet does not give its kinematic
envelope (negative finding). Trams do not fit a 6 m footpath with people. Give them their own band,
or the underside, with a 1 m walkway each side in any enclosed run (judgement).

Height:
- The car is 3.65 m tall [S28].
- An overhead line adds about a metre more (judgement, not read).
- Battery or ground-level supply avoids the wire under the band roof (judgement).
- A 4.5 m clear tram band is a reasonable allowance (judgement).

### 9.7 Automated people movers

- Alstom's Innovia APM page: "Shortest headways of 60 sec" and "Up to 36,000 passengers per hour per
  direction", in trains of 1 to 6 driverless cars [S31].
- The Innovia APM 300's environmental product declaration: "Max speed: 80 km/h" and "Capacity: 103
  passengers" per car [S32].

A driverless people mover gives short headways without drivers, and suits a closed system like a
ring (judgement). Its 80 km/h is usable only along the axis (section 9.3).

### 9.8 Comfort: acceleration and jerk

- Powell and Palacín (2015) studied tram and metro passengers' balance. Their abstract: "both the
  magnitude of the accelerations and their rate of change (jerk) are important" [S33]. Their numeric
  limits were not readable (negative finding: Springer refuses Claude agents, and the journal host's
  PDF link returned no file).
- The Avenio's 1.2 m/s² starting acceleration and 1.2 m/s² service deceleration are the maker's
  figures [S28].
- Lift planning uses 0.8 m/s² and 1.2 m/s³ [S13].

## 10. Travel distance and the underside as an underground building

**Exit access travel distance, IBC 2012 Table 1016.2** (feet; unsprinklered / sprinklered) [S3]:

| Occupancy | Without sprinklers | With sprinklers |
|---|---|---|
| A, E, F-1, M, R, S-1 | 200 ft (61 m) | 250 ft (76 m) |
| B | 200 ft (61 m) | 300 ft (91 m) |
| F-2, S-2, U | 300 ft (91 m) | 400 ft (122 m) |
| H-1 | not permitted | 75 ft (23 m) |

Travel distance is measured to the entrance of an exit (1016.3).

**IBC 2021, through Seattle** [S4]: Table 1017.2 has the same rows. Section 1017.2.2 adds: "The
maximum exit access travel distance shall be 400 feet (122 m) in Group F-1 or S-1 occupancies" in a
one-storey building where the "minimum height from the finished floor to the bottom of the ceiling
... is 24 feet (7315 mm)", with sprinklers throughout. The 13 m underside meets the height (derived).

**UK Approved Document B Volume 2, Table 2.1** (one direction only / more than one direction) [S11]:
- industrial, normal hazard: 25 / 45 m; higher hazard: 12 / 25 m;
- storage, normal hazard: 25 / 45 m;
- shop, office and assembly: 18 / 45 m.

**Occupant load factors, IBC 2012 Table 1004.1.2** [S3]:

| Use | Factor | People per 1,000 m² (derived) |
|---|---|---|
| Warehouses | 500 gross sq ft | 21.5 |
| Aircraft hangars | 500 gross | 21.5 |
| Storage and stock (mercantile) | 300 gross | 35.9 |
| Parking garages | 200 gross | 53.8 |
| Residential | 200 gross | 53.8 |
| Industrial areas | 100 gross | 107.6 |
| Business | 100 gross | 107.6 |
| Mercantile, other floors | 60 gross | 179 |
| Mercantile, basement and grade floor | 30 gross | 359 |
| Assembly, unconcentrated | 15 net | 717 |
| Assembly, standing | 5 net | 2,152 |

Section 1021.1 requires at least one exit stairway or ramp on each storey above the second [S3].
Section 405 (section 4 above) governs because the underside is underground.

**What this means for the stairs** (derived and judgement):
- A stair on a square grid of spacing S leaves the worst point S from a stair, measured along a
  right-angled path. With 122 m, that is 2,596 stairs a ring; with 76 m, 6,804 (derived).
- Section 11's horizontal exits replace that grid: travel distance ends at the fire-wall doors, and
  stairs are placed by each compartment's occupant load and the 120 m firefighting shaft spacing.

## 11. Fire walls, compartments and horizontal exits

### 11.1 Unlimited-area buildings (IBC 2012 section 507)

From the 2012 IBC [S3]:
- 507.1: in the listed cases, area "shall not be limited".
- 507.2: an unsprinklered one-storey F-2 or S-2 building qualifies if surrounded by public ways or
  yards "not less than 60 feet (18 288 mm)" wide.
- 507.3: a sprinklered (903.3.1.1) one-storey B, F, M or S building, of any construction type,
  qualifies with 60 ft yards. Exception 1 lets rack storage in Type I or II buildings with no public
  access go unlimited in height.
- 507.4: the same for two storeys.
- 507.5: yards may shrink to 40 ft (12,192 mm) along at most 75% of the perimeter, with 3-hour
  walls and 3-hour opening protectives.

The underside cannot have yards open to the sky: it is roofed by the deck (judgement). So 507 is the
wrong route. **Table 503 already gives unlimited area for Type IA construction** in F-1, M and S-1
(the table's key: "UL = Unlimited"), and unlimited area in Type IB for F-1 and M (S-1 in Type IB is
limited to 48,000 sq ft) [S3]. Section 405.2 requires the underground portion to be Type I anyway
[S3]. So, built as Type IA, the underside needs no fire walls for area (derived).

### 11.2 Fire walls (IBC 2012 section 706)

From the 2012 IBC [S3]:
- 706.1: "Each portion of a building separated by one or more fire walls ... shall be considered a
  separate building."
- 706.2: a fire wall must stay standing if the construction on either side collapses, or be built
  as a double fire wall to NFPA 221.
- 706.3: noncombustible.
- Table 706.4, required rating:

| Occupancy | Rating |
|---|---|
| A, B, E, H-4, I, R-1, R-2, U | 3 hours (2 hours in Type II or V construction) |
| F-1, H-3, H-5, M, S-1 | 3 hours |
| H-1, H-2 | 4 hours |
| F-2, S-2, R-3, R-4 | 2 hours |

- 706.8: each opening "shall not exceed 156 square feet (15 m 2 ). The aggregate width of openings
  at any floor level shall not exceed 25 percent of the length of the wall." Exception 2: openings
  are not limited to 156 sq ft "where both buildings are equipped throughout with an automatic
  sprinkler system". The 25% aggregate limit stays.
- Table 716.5, as far as the scanned copy reads: a 4-hour or 3-hour fire wall needs 3-hour doors
  or shutters; a 2-hour wall needs 1½-hour doors.

### 11.3 Horizontal exits (IBC 2012 section 1025; 2021 section 1026)

From the 2012 IBC [S3]:
- **Definition:** "EXIT, HORIZONTAL. A path of egress travel from one building to an area in another
  building on approximately the same level, or a path of egress travel through or around a wall or
  partition to an area on approximately the same level in the same building, which affords safety
  from fire and smoke".
- **1025.1:** "A horizontal exit shall not serve as the only exit from a portion of a building, and
  where two or more exits are required, not more than one-half of the total number of exits or
  total exit width shall be horizontal exits."
- **1025.2:**
  - the separation is a fire wall (706) or a fire barrier (707), or a horizontal assembly, or both;
  - "minimum fire-resistance rating of the separation shall be 2 hours";
  - it extends through all levels unless the floors are 2-hour assemblies without unprotected
    openings;
  - fire barriers are continuous from exterior wall to exterior wall.
- **1025.3:** doors are self-closing, or close automatically when a smoke detector trips.
- **1025.4:**
  - the refuge holds its own occupant load plus the load expected from the adjoining compartment,
    counted by the capacity of the horizontal exit doors;
  - at "3 square feet (0.2787 m 2 ) for each occupant";
  - at least one refuge-area exit leads directly to the exterior or to an interior exit stair or
    ramp.
- **1025.4 exception:** "The adjoining compartment shall not be required to have a stairway or door
  leading directly outside, provided the refuge area into which a horizontal exit leads has
  stairways or doors leading directly outside and are so arranged that egress shall not require the
  occupants to return through the compartment from which egress originates."

IBC 2021 (Seattle) is the same in substance [S4]. It adds that the refuge's incoming load is the door
capacity "or the total occupant load of the adjoining compartment, whichever is less".

**Reading 1025.1 and the 1025.4 exception together** (judgement):
- 1025.1 says horizontal exits are never a compartment's only exits and at most half of them.
- The exception says a compartment need not have its own stair if the refuge it opens into has
  stairs and nobody must come back through the fire.
- A code official would have to settle how these combine for a long chain of compartments.
- The safe reading, used below, is **at least one real exit stair in every compartment**, with
  horizontal exits to the compartments either side.

### 11.4 A compartment layout for the underside

The underside is 14,363 m round, 2,670 m along and 13 m tall: **38.35 km²** (derived).

**Proposal** (derived and judgement):
1. **Construction:** Type IA, sprinklered throughout (an ESFR system, per the 2026-12-15 underside
   scan), with smoke control. Area is then unlimited (section 11.1).
2. **Fire walls:**
   - They run along the axis for the full 2,670 m, at most every **200 m** round the ring.
   - Rated 3 hours, because F-1 and S-1 uses are expected, which also exceeds the 2 hours a
     horizontal exit needs.
   - They rise from the underside floor to the deck. They do not continue into the topside (judgement:
     the deck is the 2-hour-plus floor that 1025.2 allows to stop them, if it has no unprotected
     openings).
   - That makes 71 compartments of 200 x 2,670 m (53 ha) each.
3. **Doors:**
   - A horizontal-exit door at most every **40 m** along each wall: 67 doors per wall.
   - The worst point is 100 m from the wall plus 20 m along it, 120 m in all, which meets 122 m
     (derived).
   - In the mall and town hall compartments (76 m), walls every 120 m and doors every 30 m (worst
     point 75 m; derived).
4. **Openings budget:**
   - 25% of 2,670 m is 667 m of openings per wall (derived).
   - 67 doors of 1.2 m use 80 m. Each 19 m freight-lane crossing uses 19 m, so about 30 lane
     crossings would still fit (derived).
   - A lane opening of 19 x 13 m (247 m²) is allowed only with sprinklers on both sides (706.8,
     exception 2). It needs a 3-hour shutter of that size. No such product was read (negative
     finding).
5. **Stairs:**
   - At least one per compartment (section 11.3).
   - In practice, one in each firefighting shaft at about 120 m along the lanes (section 6.1). With
     lanes every 233 m or so along the axis, that is 10 to 20 per compartment (judgement: depends on
     the lane plan).
6. **Refuge space:** at 0.28 m² per person, refuge for 1,000 incoming people is 279 m² (derived).
   That is one corner of a hangar. Refuge capacity is never the limit in a floor this large
   (derived).

A second set of fire walls across the ring (dividing the 2,670 m length) is optional. It would limit
how much a fire can reach in one compartment, from 53 ha to whatever size is chosen (judgement). UK
compartment size limits were not read (negative finding).

### 11.5 Occupant load: why actual numbers matter

By the code's factors (derived):

| Factor | Design occupants for 38.35 km² | Exit width at 5.1 mm each |
|---|---|---|
| 500 sq ft (warehouse, hangar) | 825,600 | 4,211 m |
| 300 sq ft (stock storage) | 1,376,000 | 7,018 m |
| 100 sq ft (industrial) | 4,128,000 | 21,053 m |

A ring of 34 x 55 m plots holds at most about 20,500 plots, ignoring the paths and bands (derived).
Even if every resident and a crew as large were underside at once, about 41,000 people need about
209 m of exit width in all, half of it through horizontal exits (derived).

The 2012 IBC allows this: "Where approved by the building official, the actual number of occupants
for whom each occupied space, floor or building is designed, although less than those determined by
calculation, shall be permitted to be used" [S3, 1004.1.2 exception].

**Recommended** (judgement): size exits on the real population plus a margin (say 2 times). Let
travel distance, firefighting-shaft spacing and the one-stair-per-compartment rule decide the stair
count, rather than area.

## 12. Sound between industry and homes

- **UK Approved Document E** (2003 edition, as amended to 2015), Table 0.1a, purpose-built homes
  [S38]:
  - walls: airborne DnT,w + Ctr at least 45 dB;
  - floors and stairs: 45 dB airborne, and impact L'nT,w at most 62 dB;
  - conversions: 43 dB and 64 dB.
- AD E 0.8 [S38]: these values are for walls and floors between spaces in normal domestic use. "A
  higher standard of sound insulation may be required" next to communal or non-domestic spaces,
  depending on the noise there, and specialist advice may be needed.
- **IBC 2012** [S3]:
  - 1207.2: walls and floors between dwelling units, and between dwelling units and public or service
    areas, need a "sound transmission class (STC) of not less than 50 (45 if field tested)" (ASTM
    E 90).
  - 1207.3: floors need an impact insulation class (IIC) of at least 50 (45 if field-tested)
    (ASTM E 492).
- **Negative finding:** neither document sets a figure for industry, machinery or vibration beside
  homes.

**Recommended** (judgement): treat the underside as a "public or service area" and a non-domestic
space. As a floor of record, require at least STC 50 / IIC 50, or 45 dB DnT,w + Ctr / 62 dB
L'nT,w, and treat these as minimums. A 5 m structural deck should beat them by a wide margin, but
heavy machinery and vibration need their own study; no calculation was made here.

## 13. Roads for vehicles and walking machines

Roads here are carriageways for vehicles and walking machines, apart from the walkways of section
2, on the topside and in the underside. AASHTO's *A Policy on Geometric Design of Highways and
Streets* (the Green Book, 7th edition, 2018) is sold and was not read. Its figures come through the
Texas Department of Transportation's *Roadway Design Manual* [S40], which applies and cites it, and
through a university freight curriculum that reproduces its design-vehicle table [S39]. FHWA's
summaries could not be read: highways.dot.gov's robots.txt returned 403, and safety.fhwa.dot.gov and
www.fhwa.dot.gov did not answer.

### 13.1 Lane widths

- **TxDOT, local roads** [S40, 5.1.6.2]: "In industrial areas, 12-ft lane widths should be
  provided. Industrial areas with constrained ROW may use 11-ft lane widths. In nonindustrial areas
  with constrained ROW, 10-ft lane width may be used. 9-ft minimum lane width may be used in
  residential areas." That is 3.66, 3.35, 3.05 and 2.74 m (derived). The target lane for an urban
  local road is 11 ft (3.35 m) [S40, Table 5-1].
- **Manual for Streets** (MfS, 2007) [S41]:
  - 7.2.3: where a lightly trafficked street narrows to one lane, the width between bollards or
    other vertical features "should be no more than 3.5 m" (to stop parking). It may be reduced "to
    a minimum value of 2.75 m, which will still allow for occasional large vehicles". Widths
    between 2.75 m and 3.25 m "should be avoided in most cases", because drivers try to squeeze past
    cyclists.
  - Figure 7.1 draws carriageways of 5,500, 4,800, 4,100 and 2,750 mm, captioned "Illustrates what
    various carriageway widths can accommodate. They are not necessarily recommendations." What
    each width lets pass is drawn as pictures, which could not be read as text (negative finding).
  - 6.7.2 and 6.7.3, fire service access: "a minimum carriageway width of 3.7 m between kerbs";
    access for a pump appliance within 45 m of houses and of every entrance to flats; fire
    vehicles should not "reverse more than 20 m". "Simply to reach a fire, the access route could
    be reduced to 2.75 m over short distances".
  - The Newhall worked example uses carriageways of 4.8 to 8.8 m and footways of at least 1.5 m.
- **DMRB CD 127** uses 3.65 m for a running lane [S42].
- **The narrowest one-way lane for a small vehicle:** 2.75 m over short lengths (MfS) [S41]; 2.74 m
  (9 ft) on residential streets (TxDOT) [S40]; a straight one-way car-park ramp is 3.04 m
  (section 8.1) [S18].
- **Lanes left for passing** (derived): a 3.66 m lane leaves 0.53 m each side of a 2.59 m
  (8.5 ft) semitrailer, and 0.61 m each side of a 2.44 m (8.0 ft) single-unit truck.

### 13.2 Design vehicles and turning

AASHTO 2018 Table 2-4a, as reproduced in [S39] (metres derived; feet as printed):

| Design vehicle | Length | Width | Height | Overhang front / rear |
|---|---|---|---|---|
| SU, single-unit truck (the SU-30) | 9.14 m (30.0 ft) | 2.44 m (8.0 ft) | 3.35 to 4.11 m (11 to 13.5 ft) | 1.22 / 1.83 m (4.0 / 6.0 ft) |
| WB-40, intermediate semitrailer | 13.87 m (45.5 ft) | 2.44 m (8.0 ft) | 4.11 m (13.5 ft) | 0.91 / 1.37 m (3.0 / 4.5 ft) |
| WB-62, interstate semitrailer, 48 ft trailer | 21.03 m (69.0 ft) | 2.59 m (8.5 ft) | 4.11 m (13.5 ft) | 1.22 / 1.37 m (4.0 / 4.5 ft) |
| WB-67, interstate semitrailer, 53 ft trailer | 22.40 m (73.5 ft) | 2.59 m (8.5 ft) | 4.11 m (13.5 ft) | 1.22 / 1.37 m (4.0 / 4.5 ft) |

- For the semitrailers the rear overhang is measured from the back axle [S39].
- The legal envelope: width "102 inches" (2.59 m) on the National Network, and for height, "No
  federal limit. State limits range from 13.6 feet to 14.6 feet" (4.15 to 4.45 m) [S39].
- The passenger car P's own dimensions were not found in a readable table (negative finding).

Minimum turning radii, TxDOT Table 4-1 [S40] (metres derived; feet as printed). The swept width is
the outside radius minus the inside radius, the band the vehicle sweeps at its tightest turn
(derived):

| Vehicle | Minimum design turning radius (outside) | Centreline turning radius | Minimum inside radius | Swept width |
|---|---|---|---|---|
| P, passenger car | 7.25 m (23.8 ft) | 6.40 m (21.0) | 4.39 m (14.4) | 2.9 m |
| SU-30 | 12.74 m (41.8) | 11.58 m (38.0) | 8.66 m (28.4) | 4.1 m |
| SU-40 | 15.61 m (51.2) | 14.45 m (47.4) | 11.09 m (36.4) | 4.5 m |
| CITY-BUS | 12.68 m (41.6) | 11.52 m (37.8) | 7.47 m (24.5) | 5.2 m |
| S-BUS40, school bus | 11.92 m (39.1) | 10.79 m (35.4) | 7.71 m (25.3) | 4.2 m |
| WB-40 | 12.16 m (39.9) | 10.97 m (36.0) | 5.88 m (19.3) | 6.3 m |
| WB-62 | 13.66 m (44.8) | 12.50 m (41.0) | 2.26 m (7.4) | 11.4 m |
| WB-67 | 13.66 m (44.8) | 12.50 m (41.0) | 0.58 m (1.9) | 13.1 m |

- TxDOT's note: "If the minimum turning path is assumed, the CTR approximately equals the minimum
  design turning radius minus one-half the front width of the vehicle" [S40, Table 4-1].
- TxDOT 4.3.2: "The WB-67 truck should generally be the minimum size design vehicle considered
  for ... industrialized streets that carry high volumes of truck traffic" [S40].
- **Turning templates:** TxDOT refers to the Green Book and to NCHRP Report 505 for turning
  movements [S40, 4.3.2]. Neither was read (negative finding), so swept paths here are only the
  table's tightest-turn bands.
- **A forklift:** the Linde E20 P (2.0 t capacity, service weight 3,475 kg) is 2,107 mm long to the
  fork face and 1,162 mm wide, with an overhead guard 2,048 mm high. It turns on a 1,728 mm radius
  with an inside turning radius of 0, needs aisles of 3,432 mm (1,000 x 1,200 pallets crossways) to
  3,557 mm (800 x 1,200 lengthways), and travels at 20 km/h laden or unladen [S21].

What the turns mean for the underside (derived, and judgement where marked):
- A WB-67 can turn a right-angle corner from one 19 m freight lane into another: its band is
  13.1 m wide.
- No WB-62 or WB-67 can turn round inside a 19 m lane: a U-turn needs a 27.3 m circle. Lanes need
  a turning place, a loop, or 28 m turning circles at their ends (judgement).
- An SU-30 turns round in a 25.5 m circle, a passenger car in 14.5 m.

### 13.3 Grades

- **TxDOT, Table 4-11** [S40]:
  - urban local roads, 8% at design speeds of 15 to 45 mph; "Up to 15% maximum can be used in very
    constrained conditions"; "grades less than 5% are Preferable";
  - "Where heavy truck traffic is present (over 10%) it is recommended to use a max grade of 5% in
    level terrain and 6% in rolling terrain";
  - rural local roads in level terrain: 9% at 15 mph down to 7% at 30 mph.
- **MfS 7.5.9:** braking figures are for a level road; "A 10% gradient will increase (or decrease)
  the rate by around 0.1g" [S41].
- **What machines can climb, as rated by their makers** (not what a road may be):
  - Linde E20 P forklift: 11.1% (line 5.7) and 17.8% at most (line 5.8), laden [S21];
  - Liebherr T 284 haul truck: a 10% effective grade at 14.9 km/h [S25];
  - Kubota U17-3 mini excavator: gradeability 30 degrees [S57], 58% (derived);
  - Menzi Muck M5x walking excavators work "on gradients of up to 45 degrees in the fall line or 30
    degrees in the shift line" [S56].
- **Negative finding:** no source read sets a regulatory maximum grade for a laden truck or a heavy
  machine. MSHA gives none [S24]; TxDOT's 5 to 6% is a recommendation.
- **The 18 m between topside and underside** (derived): a truck ramp is 360 m long at 5%, 300 m at
  6% and 225 m at 8% (150 m at the car-park 12% of section 8.1).
- A laden box truck of 6,577 kg gross [S59] is heavier than the largest goods lift read (5,000 kg,
  section 6.2) [S12] (derived). Trucks cannot change level by that class of lift when laden.

### 13.4 Vertical clearance

- **US, TxDOT Table 4-13** [S40]:
  - vehicle overpasses over local, collector, arterial and freeway roads: 16.5 ft (5.03 m);
  - overhead sign structures and bicycle or pedestrian overpasses: 17.5 ft (5.33 m);
  - the Texas Highway Freight Network: 18.5 ft (5.64 m), and 19.5 ft (5.94 m) for signs and
    footbridges;
  - each includes "an additional 0.5-ft. to accommodate future resurfacing", as the Green Book
    requires;
  - "Exceptional cases near as practical to 16.5-ft but never less than 14.5-ft" (4.42 m).
    During construction everything over traffic must clear 14.5 ft, and 15 ft (4.57 m) is
    "preferable".
- **UK, DMRB CD 127 Table 4.1** [S42], new construction / maintained:
  - overbridges: 5.30 m + S / 5.03 m + S;
  - footbridges, gantries and other structures vulnerable to vehicular impact: 5.70 m + S /
    5.41 m + S;
  - "All permanent structures over high load routes": 6.45 m + S / 6.18 m + S (not in Northern
    Ireland);
  - S is an extra allowance from its Table 4.3, for sag curves and the like.
- **Over-height loads:** the UK's high load routes at 6.45 m are the tallest standing clearance read.
  No rule for loads taller than that was read (negative finding).
- **For comparison:** the design trucks are 4.11 m (13.5 ft) high, and state height limits run 4.15
  to 4.45 m [S39]; the tram of section 9.2 is 3.65 m.
- **On the ring** (derived): a long vehicle on the concave floor has the middle of its roof nearer a
  concentric ceiling by L²/8r: 5 mm for an SU-30, 27 mm for a WB-67, 75 mm for a 37 m tram. All of
  these are well inside TxDOT's 150 mm (0.5 ft) resurfacing allowance. Round the ring the floor is a
  sag curve everywhere, so nothing grounds out on a crest.
- **Recommended** (judgement): 5.7 m under every walkway or structure crossing a road, topside or
  underside (DMRB's footbridge value: a walkway is what gets hit), and 6.45 m over the freight lanes
  (DMRB's high load route). The underside's 13 m clear exceeds both; these govern pipe bridges,
  walkways and deck beams crossing a lane.

### 13.5 Speeds and stopping sight distance

- **MfS:** "Recommend a maximum design speed of 20 mph for residential streets" [S41] (32 km/h).
- **TxDOT, local roads** [S40, Table 5-1 and 5.1.3.3]: design speed 25 to 30 mph (40 to 48 km/h)
  urban, 20 to 25 mph urban core, 40 mph suburban. Urban core speeds "may be reduced to be as low as
  20 mph".
- **Negative finding:** no separate design speed for an industrial road was read. TxDOT's industrial
  guidance covers lane width and design vehicle, under the same local-road speeds.
- **Stopping sight distance, US** [S40, 4.11.1]: brake reaction 2.5 s and a deceleration of
  3.4 m/s² (11.2 ft/s²): "Approximately 90 percent of all drivers decelerate at rates greater than
  11.2 ft/s 2". Eye height 1.07 m (3.5 ft), object 0.61 m (2.0 ft). Table 4-23:

| Design speed | 15 mph | 20 mph | 25 mph | 30 mph | 35 mph | 40 mph |
|---|---|---|---|---|---|---|
| SSD | 24 m (80 ft) | 35 m (115 ft) | 47 m (155 ft) | 61 m (200 ft) | 76 m (250 ft) | 93 m (305 ft) |

  At 20 mph, Table 4-24 lengthens it on downgrades of 3, 6 and 9% to 116, 120 and 126 ft, and
  shortens it on upgrades to 109, 107 and 104 ft.
- **Stopping sight distance, UK** [S41, 7.5]: 1.5 s and 0.45 g (4.41 m/s²), because "carriageway
  surfaces are normally able to develop a skidding resistance of at least 0.45g in wet weather
  conditions". DMRB used 2 s and 0.25 g (2.45 m/s²); the Highway Code uses 0.67 s and 6.57 m/s².
  Table 7.1 (the second row adds an allowance for bonnet length):

| Speed (km/h) | 16 | 20 | 24 | 25 | 30 | 32 | 40 | 45 | 48 | 50 | 60 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| SSD (m) | 9 | 12 | 15 | 16 | 20 | 22 | 31 | 36 | 40 | 43 | 56 |
| Adjusted SSD (m) | 11 | 14 | 17 | 18 | 23 | 25 | 33 | 39 | 43 | 45 | 59 |

- **Recommended** (judgement):
  - one limit on every topside street, round the ring or along it: **25 km/h** (15.5 mph). It is
    under MfS's 20 mph and inside the ±10% spin band (13.6). Plan for an 18 m SSD (MfS, adjusted).
  - Underside freight lanes: 25 km/h round the ring for anything carrying people, 40 km/h along
    the axis (TxDOT's lower urban speed). Plan for 33 m (MfS) to 47 m (AASHTO at 25 mph).

### 13.6 Roads on a spinning floor

Section 1's physics, applied to vehicles (all derived, with ω = 2π/96 s and r = 2,286 m; the change
is against the floor's own 0.9986 g):

| Speed round the ring | Spinward | Change | Antispinward | Change |
|---|---|---|---|---|
| 10 km/h (2.8 m/s) | 1.036 g | +3.7% | 0.962 g | -3.7% |
| 15 km/h (4.2 m/s) | 1.055 g | +5.6% | 0.944 g | -5.5% |
| 20 km/h (5.6 m/s) | 1.074 g | +7.6% | 0.926 g | -7.3% |
| 25 km/h (6.9 m/s) | 1.093 g | +9.5% | 0.908 g | -9.1% |
| 30 km/h (8.3 m/s) | 1.113 g | +11.4% | 0.890 g | -10.8% |
| 32 km/h (20 mph, 8.9 m/s) | 1.121 g | +12.3% | 0.883 g | -11.6% |
| 40 km/h (11.1 m/s) | 1.152 g | +15.4% | 0.856 g | -14.3% |
| 48 km/h (30 mph, 13.4 m/s) | 1.186 g | +18.7% | 0.828 g | -17.1% |
| 50 km/h (13.9 m/s) | 1.193 g | +19.4% | 0.822 g | -17.7% |

- **The speed for ±10%:** 7.30 m/s (26.3 km/h, 16.3 mph) spinward, 7.68 m/s (27.6 km/h)
  antispinward. For ±5%: 3.69 and 3.79 m/s (13.3 and 13.6 km/h).
- **Round versus along:** a street round the ring at 25 km/h keeps everyone aboard within ±10%
  (+9.5% / -9.1%); MfS's 20 mph does not (+12.3% / -11.6%). A street along the axis has no change at
  any speed.
- **Turning between them:** for any heading on the floor, the spin's Coriolis term is radial, 2ω
  times the round-the-ring part of the velocity, because ω x v has no part in the floor's plane. No
  vehicle is ever pushed sideways by the spin; a car turning from an axial street into a round one
  just grows heavier or lighter as it turns.
- **Tyres, springs and decks:** a tyre's load, its spring's compression and the friction it can
  develop all scale with g'. Spinward at 32 km/h a truck's tyres and the deck under them carry 12.3%
  more than at rest; antispinward 11.6% less, so the grip for braking and cornering is 11.6% lower.
- **Braking:** MfS's distances assume friction of 0.45 g. On the ring the limit becomes 0.45 g', and
  g' returns to the floor's value as the vehicle slows. Integrated over the stop (1.5 s reaction
  included):

| Speed | Earth, or along the axis | Spinward | Antispinward |
|---|---|---|---|
| 20 km/h | 11.8 m | 11.7 m | 12.0 m |
| 25 km/h | 15.9 m | 15.6 m | 16.2 m |
| 30 km/h | 20.4 m | 19.8 m | 21.0 m |
| 40 km/h | 30.7 m | 29.4 m | 32.2 m |
| 50 km/h | 42.7 m | 40.3 m | 45.7 m |

  - The first column reproduces MfS's Table 7.1 (20, 31 and 43 m at 30, 40 and 50 km/h), which
    checks the method.
  - Held to AASHTO's 3.4 m/s² instead, a stop needs friction of 0.347 on Earth or along the axis,
    0.393 antispinward at 20 mph and 0.419 at 30 mph (at the start of the stop, where it is
    highest).
  - So the spin lengthens an antispinward stop by 3% at 30 km/h and 7% at 50 km/h, and shortens a
    spinward one about as much. At 25 km/h it changes nothing a street designer would draw; it
    matters for deck loads and tyre ratings (judgement).
- **Sight lines:** round the ring the floor curves up (a sag curve of radius 2,286 m), so the road
  ahead is never hidden behind a crest. A ceiling can hide it: a straight line of sight rises L²/8r
  above the floor at mid-chord, 0.09 m over 40 m and 2.2 m over 200 m. With AASHTO's eye and object
  heights, a 5.03 m ceiling first cuts the view at 277 m and a 13 m ceiling at 472 m. Every stopping
  sight distance in 13.5 (at most 93 m) fits.
- **Recommended** (judgement): fast and heavy traffic runs along the axis; streets round the ring
  are slow (25 km/h) or short, as for the trams (section 9.3). An uncrewed freight vehicle may run
  faster round the ring only where its deck, tyres and load are rated for the higher g'.

### 13.7 Big movers and big doors

**Self-propelled modular transporters (SPMTs):**
- **Mammoet's Scheuerle datasheet** (2015) [S43]:
  - modules of 4, 5 and 6 axle lines carry 160, 200 and 240 t gross (144, 180 and 216 t payload)
    and weigh 16, 20 and 24 t; maximum axle load 40 t;
  - width 2,430 mm; axle-line spacing 1,400 mm; deck height 1,500 mm ± 300 mm;
  - a 6-line module is 8,400 mm long (8,730 mm overall).
  - Mammoet's page lists modules of 4, 5, 6 and 8 axle lines and up to 44 t per axle line. Its
    brochure says the inching system allows "travel speeds as low as 10 meters per hour".
- **TII Scheuerle** [S44]: 3, 4, 5 or 6 axle lines per module, "up to a maximum of 60 tons per axle
  line", 700 mm axle compensation.
- **Sarens** [S45]: Kamag 2400 modules 2.43 m wide with 1.4 m axle spacing; Kamag 25 SP and
  Goldhofer modules 3.0 m wide with 1.5 m spacing; net capacity up to 43.5 t per axle line.
- **Goldhofer PST/SL-E** [S46]: axle load "45 t at 1 km/h"; vehicle width 3,000 mm; axle spacing
  1,500 mm; dead weight 17.1 t for 4 axles; traction 180 kN per driven axle line; steering ±135°.
- **Speed laden: about 1 km/h at full axle load** (Goldhofer), and down to 10 m an hour for placing
  (Mammoet). An unladen top speed was not found in what was read (negative finding).
- **Width per module: 2.43 m or 3.0 m.** Modules couple side by side and end to end, so the load sets
  the width (judgement).
- **Deck load** (derived): a 6-line module at 240 t over its 8.73 x 2.43 m is 11.3 t/m². A deck that
  SPMTs cross must take axle lines of 40 to 60 t (judgement, from [S43, S44]).

**Doors at the large end:**
- **ASSA ABLOY Megadoor VL3116**, a vertical-lifting fabric door [S47]:
  - standard clear width 5,760 to 14,000 mm, clear height up to 16,000 mm; "Other sizes may be
    available on request";
  - "Operating speed: 0.2 - 0.3 m/sec";
  - wind load resistance 0.45 to 1.6 kPa "depending on size"; it may move in winds below 20 m/s.
  - The space needed above the opening (its over-height) is not given; the datasheet says to
    contact the maker's representative (negative finding).
- **ASSA ABLOY Megadoor VL3190**, the hangar version [S48]: maximum 19,000 mm wide by 20,000 mm
  high, other sizes on request; with swing-up mullions between door leaves, "a virtually unlimited
  opening width"; "No ground tracks are needed".
- **Hörmann industrial sectional doors** (UK page) [S49]: with the right operator the Series 60 "can
  achieve a door travel speed of up to 1 m/s"; a movable centre support links up to three doors,
  "enabling openings of up to 30 metres". A maximum size for one sectional door is not on the page,
  and the catalogue PDFs returned 404 (negative finding).
- **Opening times at 0.2 to 0.3 m/s** (derived): a 5 m door 17 to 25 s, a 9.5 m door 32 to 48 s, a
  16 m door 53 to 80 s.

### 13.8 Real walking machines

Built machines, from makers' or reputable pages:

| Machine | What it is | Height | Footprint | Mass | Speed |
|---|---|---|---|---|---|
| Atlas, Boston Dynamics (electric) [S54] | humanoid robot, sold | 1.9 m (6.2 ft) | not given | 90 kg; weight capacity 50 kg instant | not given |
| Method-2, Hankook Mirae [S51] | piloted biped prototype, first steps reported January 2017 | 4 m | not given | 1.5 t; each hand 130 kg | not given: "taking baby steps", on a power cable |
| Kuratas, Suidobashi Heavy Industry [S52] | piloted, unveiled 2012 | 4 m | not given | 4 t | not given ("it can walk") |
| Prosthesis, eatART [S53] | piloted four-legged exoskeleton, walked 2017 | 4 m (12 ft) | 5.5 m wide x 5.1 m long (18 x 15 ft) | 4,000 kg (8,800 lb) | not given |
| LW-Mononofu, Sakakibara Kikai [S50] | piloted biped | 8.5 m (28 ft) | not given | "more than 7 tons" | "less than 1 kph" |
| Menzi Muck M220 [S56] | walking excavator, sold | not given | not given | down to 7,100 kg | not given |
| Menzi Muck M4x (M425x to M445x) [S56] | walking excavator, sold | not given | M445x wheels up to 710 mm wide | down to 10.6 to 11.5 t | not given |
| Menzi Muck M5x (M525x to M545x) [S56] | walking excavator, sold | not given | "maximum width adjustment of 6 metres" | down to 12.4 to 13.5 t | up to 11 to 15 km/h (driving on its wheels) |
| Hyundai Elevate [S55] | concept, shown as a model | not given | "a 15 foot wide track width" (4.57 m) | not given | drives "at highway speeds" with legs folded |

- Prosthesis is "100% Human Controlled, 100% Electric Powered" and holds a Guinness World Record
  for Largest Tetrapod Exo-Skeleton (2020) [S53].
- Elevate can "climb a five foot wall" and "step over a five foot gap" (1.52 m) [S55].
- **Not found from a maker or reputable page** (negative findings):
  - the Plustech (Timberjack) walking harvester of 1999: no height, mass or speed; secondary pages
    say it never went into series production;
  - Mantis (Micromagic Systems): the maker's page returned 404, so the press figures (about 2 t,
    2.8 m, about 1 km/h) are unverified;
  - Sarcos Guardian XO, an exoskeleton loader: the maker's page returned 403;
  - Elevate's size and mass, Atlas's speed, Mononofu's footprint, and the Menzi machines' heights.

**The vehicles the game lists without sizes:**

| Machine | Mass | Length | Width | Height | Other |
|---|---|---|---|---|---|
| Kubota U17-3 mini excavator [S57] | 1,650 kg operating | 3,545 mm in transport | 990 / 1,240 mm (tracks in / out) | 2,340 mm | bucket 0.04 m³; travel 2.1 / 4.1 km/h |
| Kubota M7060 4WD farm tractor, 64 PTO hp [S58] | 2,280 kg (ROPS), 2,440 kg (cab) | 3,505 mm | 1,860 mm minimum | 2,470 mm (ROPS), 2,565 mm (cab) | wheelbase 2,110 mm; turning radius 3.6 m (11.8 ft) without brake |
| Isuzu NPR-HD diesel, the usual box-truck chassis [S59] | 14,500 lb (6,577 kg) gross | 6,012 mm (236.7 in) at a 150 in wheelbase, for a 16 to 18 ft (4.9 to 5.5 m) body | 2,065 mm (81.3 in) | 2,319 mm (91.3 in) to the cab roof | Class 4 |

- The tractor brochure's table spans columns; its only printed minimum width, 73.0 in (1,860 mm),
  is read here as applying to the 4WD models (judgement).
- The truck's box body is fitted by a body builder and was not read; its width is capped by the
  2.59 m (102 in) federal limit [S39], and its height by state limits of 4.15 to 4.45 m [S39]
  (negative finding on the body itself).

### 13.9 The envelope for an 8 t home-built mech (judgement)

The game's data gives mechs only a mass (light 3,000 kg, scout 2,000, construction 6,000, mining
7,000, heavy 8,000). Sizing doors and roads for the heaviest:
- **The real machines near 8 t:** Mononofu (more than 7 t, 8.5 m tall, under 1 km/h) [S50] and the
  Menzi Muck M220 walking excavator (7.1 t) [S56]. The 4 t class is 4 m tall and up to 5.5 m wide
  (Kuratas, Prosthesis) [S52, S53]. Walking excavators spread to 6 m to stand on slopes [S56].
- **Envelope to plan for** (judgement): **6.0 m wide x 9.0 m tall x 6.0 m long**, 8 t: Mononofu's
  height plus 0.5 m for the stride, the widest stance read (Menzi's 6 m), and Prosthesis's 5.1 m
  length rounded up. Real walkers move at about 1 km/h or less; at a person's 5 km/h the MfS stopping
  distance is 2.3 m (derived), so speed does not size the road.
- **Road:** one lane **7.0 m** wide (0.5 m each side, as a 3.66 m industrial lane leaves a
  semitrailer 0.53 m) with **9.5 m** clear overhead (judgement). It fits a 19 m freight lane beside
  two 3.66 m truck lanes, which together take 14.3 m (derived), and the underside's 13 m. It does
  not fit the topside's 6 m round paths, and fits the 8 m cross paths only with nothing else on them
  (derived). So mechs travel in the underside and reach the topside only through a hangar
  (judgement).
- **Door:** a clear opening of **7.0 m wide x 9.5 m high** (judgement). That is a standard
  Megadoor VL3116 size (5,760 to 14,000 mm wide, up to 16,000 mm high) [S47], and it opens in 32 to
  48 s (derived). In the 13 m underside it leaves 3.5 m above the opening for the door's head, which
  the maker does not size, so ask the maker before fixing the hangar's section (judgement).
- **Floor:** one foot carrying all 8 t presses with 78 kN at the floor's gravity, less than one SPMT
  axle line of 40 to 60 t (390 to 590 kN) [S43, S44] (derived). A deck rated for SPMTs carries
  mechs.
- **If the game caps mechs at the 4 t class's size** (4 m tall, 5.5 m wide), the same door and lane
  serve with room to spare. Capping height at 4.5 m would let mechs use ordinary 5.3 m clearances,
  but no real machine near 8 t was read that short, except the walking excavators, whose heights
  were not read (judgement).

## What could not be verified

- **Cart and small-vehicle widths.** No source was read, so the "two carts pass on a 6 m path" claim
  rests on judgement.
- **EN 81-72, EN 115-1 and ISO 14122's clauses beyond the definitions.** Only KONE's summaries and
  the ISO sample were read.
- **Fire shutters for a 19 x 13 m opening.** No product or listing was read.
- **ISO 21542** (accessibility of the built environment). Not attempted; it is sold.
- **ISO 8100-32's traffic tables.** Elevator World's summary returned 403.
- **Haul-road grade limits.** Kaufman and Ault's Bureau of Mines manual (IC 8758) is on CDC Stacks,
  whose robots.txt returned 403, so it was not read. MSHA's handbook gives no number.
- **NFPA 130 and NFPA 101** (fixed guideway transit and life safety). Not attempted. IBC 405.1
  exempts fixed guideway transit systems, so NFPA 130 would govern the tram tunnels.
- **Rail acceleration and jerk limits.** Powell and Palacín's numbers were not readable. CPUC GO
  143-B, the NASA NTRS ride-quality reports and a 2023 metro comfort paper gave no usable figure.
- **Sustained changes in apparent weight.** No source gives a comfort limit for a ride of minutes
  at +10% to +15%. The speeds of section 9.3 lean on judgement.
- **TCRP Report 165** (Transit Capacity and Quality of Service Manual). nap.nationalacademies.org's
  robots.txt refuses Claude agents, and trb.org reset the connection. Fruin's levels were read
  through Network Rail instead.
- **The Avenio's kinematic envelope**, and its height under a working pantograph.
- **UK compartment size limits** (Approved Document B) were not checked.
- **Walking speed design values.** The MUTCD site was unreachable.
- **Car-park design guides.** IStructE's recommendations are sold, and Birmingham's guide is only
  images.
- **Other sources refused or unreachable:** FRA (railroads.dot.gov, robots 403); LA Metro (robots
  401); LAWA's people-mover fact sheet (robots refuses ClaudeBot); the UT Austin repository (robots
  403); the LRSSB guidelines (unreachable); EUR-Lex's TSI INF (empty reply, so the UK NTSN was used);
  TK Elevator's freight planning guide (not downloaded).
- **Section 13, roads:**
  - AASHTO's Green Book itself (sold), its turning templates and NCHRP Report 505: not read. FHWA's
    pages could not be read (highways.dot.gov robots 403; safety.fhwa.dot.gov and www.fhwa.dot.gov
    unreachable). Iowa DOT's and Minneapolis's design-vehicle pages and Chester County's vehicle page
    returned 404.
  - The passenger car P's dimensions: not found in a readable table.
  - What each of MfS Figure 7.1's widths lets pass: drawn as pictures only.
  - A regulatory maximum grade for a laden truck or heavy machine: none found.
  - Rules for loads taller than the UK's 6.45 m high load routes: not read.
  - SPMT unladen top speed; Goldhofer's brochures returned 404.
  - The Megadoor's over-height above the opening (the datasheet says to ask the maker), and the
    largest single Hörmann sectional door (catalogue PDFs returned 404).
  - Walking machines: the Plustech walking harvester (no maker or reputable page with figures);
    Mantis (maker's page 404); Sarcos Guardian XO (403); Hyundai Elevate's size and mass; Atlas's
    speed; Mononofu's footprint; the Menzi walking excavators' heights and transport sizes; Kuratas's
    speed.
  - A box truck's body dimensions (fitted by body builders, not by Isuzu).

## Sources

Read 2026-12-20.

- **S1.** US Access Board, *2010 ADA Standards for Accessible Design*, sections 403, 405, 502.5, 504
  and 505, web edition. https://www.access-board.gov/ada/
- **S2.** Department for Levelling Up, Housing and Communities, *Approved Document M, Volume 2:
  Buildings other than dwellings*, 2015 edition incorporating 2020 and 2024 amendments, Table 1,
  paragraphs 1.11, 1.13, 1.26 and 1.33.
  https://assets.publishing.service.gov.uk/media/66f6c5eec71e42688b65ee11/ADM__V2_with_2024_amendments.pdf
- **S3.** International Code Council, *International Building Code 2012*, public-law copy on the
  Internet Archive, sections 405, 406.4, 403.6.1, 507, 706, 716.5, 1004, 1005.3.1, 1009, 1016,
  1021, 1022, 1025, 1207, 3007 and Table 503 (text file icc.ibc.2012_djvu.txt).
  https://archive.org/details/gov.law.icc.ibc.2012
- **S4.** City of Seattle, *2021 Seattle Building Code*, chapter 10 (IBC 2021 as amended), sections
  1017.2, 1017.2.2 and 1026.
  https://www.seattle.gov/documents/Departments/SDCI/Codes/SeattleBuildingCode/2021SBCChapter10.pdf
- **S5.** US Department of Labor, OSHA, 29 CFR 1910.23, *Ladders* (81 FR 82981, 18 November 2016, as
  amended at 84 FR 68795, 17 December 2019), Cornell Legal Information Institute copy.
  https://www.law.cornell.edu/cfr/text/29/1910.23
- **S6.** US Department of Labor, OSHA, 29 CFR 1910.28, *Duty to have fall protection and falling
  object protection*, paragraph (b)(9), Cornell Legal Information Institute copy.
  https://www.law.cornell.edu/cfr/text/29/1910.28
- **S7.** ISO 14122-1:2001, *Safety of machinery. Permanent means of access to machinery. Part 1:
  Choice of fixed means of access between two levels*, free sample (iTeh Standards), clause 3
  (superseded by the 2016 edition).
  https://cdn.standards.iteh.ai/samples/22590/af0ef8a149904200b6961712bf2850ec/ISO-14122-1-2001.pdf
- **S8.** item Industrietechnik, "Stairway expertise: pitches and more", item Blog, 19 February 2020
  (a manufacturer's page). https://blog.item24.com/?p=4019
- **S9.** KONE South Africa, "KONE solution for EN 81-72", leaflet, no date shown.
  https://www.kone.co.za/Images/kone-solution-for-en-81-72_tcm39-18592.pdf
- **S10.** KONE Sweden, "KONE elevator EN 81-72" factsheet, no date shown.
  https://www.kone.se/Images/factsheet-kone-elevator-en81-72_tcm27-31305.pdf
- **S11.** Ministry of Housing, Communities and Local Government, *Approved Document B, Volume 2:
  Buildings other than dwellings*, 2019 edition incorporating 2020, 2022, 2025 and 2026 amendments,
  Table 2.1 and paragraphs 17.2 to 17.8.
  https://assets.publishing.service.gov.uk/media/6aa3bb7492e72b8ac437f145/AD_B2_2026.pdf
- **S12.** KONE UK, *KONE TranSys* goods lift brochure (EN 81-20), MC 8716, no date shown.
  https://www.kone.co.uk/Images/MC%208716%20KONE%20Transys%20brochure%20goods-EN81-20%20GBIR_tcm45-18532.pdf
- **S13.** Ruokokoski, M. and Siikonen, M.-L. (KONE), "Lift Planning and Selection Graphs", 7th
  Symposium on Lift and Escalator Technologies, Lift and Escalator Library.
  https://liftescalatorlibrary.org/paper_indexing/papers/00000140.pdf
- **S14.** Barney, G. and Peters, R., "The Evolution of Lift Traffic Design from Human to Expert
  System", 9th Symposium on Lift and Escalator Technologies, Lift and Escalator Library.
  https://liftescalatorlibrary.org/paper_indexing/papers/00000185.pdf
- **S15.** Peters, R., "The Application of Simulation to Traffic Design and Dispatcher Testing", 3rd
  Symposium on Lift and Escalator Technologies, Lift and Escalator Library.
  https://liftescalatorlibrary.org/paper_indexing/papers/00000049.pdf
- **S16.** KONE UK, *Planning Guide for Escalators and Autowalks*, ©2016, Table 4.1 and chapter 5.
  https://www.kone.co.uk/Images/Escalator%20planning%20guide%20GBIR_tcm45-86614.pdf
- **S17.** KONE UK, "KONE TransitMaster 140", product page.
  https://www.kone.co.uk/new-buildings/escalators/transitmaster-140.aspx
- **S18.** City of Kitchener, *Urban Design Manual*, Part C, 1.0 Parking Structures, 2010.
  https://www.kitchener.ca/media/fpgf0ttm/dsd_plan_ud_10_parking_structures.pdf
- **S19.** Land Transport Authority (Singapore), *Quick Guide for Development Proposals*, Issue 17,
  July 2025.
  https://www.lta.gov.sg/content/dam/ltagov/who_we_are/statistics_and_publications/quick_guide_for_development_proposals/quick_guide_17.pdf
- **S20.** Jungheinrich, EJE 120i electric walkie pallet truck specification sheet, as of 02/2025
  (hosted by Mitsubishi Logisnext Americas).
  https://www.logisnextamericas.com/globalassets/migration-blocks/jungheinrich/product-listing/pallet-trucks/eje-120-225/jehn0398---eje-120i-spec-sheet.pdf
- **S21.** Linde Material Handling, E16 to E20 P data sheet, series 1251.
  https://www.linde-mh.com/media/Datasheets/EN_ds_e16_e20_p_1251_en_a_1024_view.pdf
- **S22.** Linde Material Handling, P20 tow tractor data sheet, series 1193.
  https://www.linde-mh.com/media/Datasheets/EN_ds_p20_1193_en_c_0425_view.pdf
- **S23.** Health and Safety Executive, *A guide to workplace transport safety*, HSG136, 3rd edition,
  2014. https://www.hse.gov.uk/pubns/priced/hsg136.pdf
- **S24.** Mine Safety and Health Administration, *Roadways and Dumping Locations Inspection
  Handbook*, PH20-I-1, November 2020, chapter 2.
  https://www.msha.gov/sites/default/files/Directive%20%26%20Guidance/Handbooks/PH20-I-1%20Roadways%20and%20Dumping%20Locations%20Inspection%20Handbook.pdf
- **S25.** Liebherr, *Mining Truck T 284* brochure, printed 08-2022 (LME-11481630-enGB08-2022).
  https://assets-cdn.liebherr.com/versions/914b2380-f24c-491b-b3ca-dc8733ab5a78/original
- **S26.** Network Rail, *Station Capacity Planning*, NR/GN/CIV/100/03, 2 December 2023, sections
  1.1 and 1.2 and the passageway and ramp guidance.
  https://www.networkrail.co.uk/wp-content/uploads/2023/12/NR-GN-CIV-100-03-Station-Capacity-Planning-guidance.pdf
- **S27.** Department for Transport, *National Technical Specification Notice: Infrastructure*,
  Issue 2, May 2025, 4.2.3.4, 4.2.3.5 and 4.2.4.1.
  https://assets.publishing.service.gov.uk/media/68148eed3c3bba3526f03b25/ntsn-infrastructure-issue-2-May-2025.pdf
- **S28.** Siemens, "Avenio Tram: The Hague", product specification, © Siemens AG 2014.
  https://assets.new.siemens.com/siemens/assets/api/uuid:d08bfc2a-0f91-46e7-9b37-abafb2b6438b/product-specification-avenio-e.pdf
- **S29.** Siemens Mobility, "Avenio Nuremberg" datasheet.
  https://assets.new.siemens.com/siemens/assets/api/uuid:feb80f67-6556-4a08-beb2-864a0322b94e/siemens-mobility-avenio-nuremberg-datasheet-en-online.pdf
- **S30.** Commission for Railway Regulation (Ireland), *Guidelines for the Design of Railway
  Infrastructure and Rolling Stock, Section 7: Tramways*, RSC-G-008-B, Issue 01, sections 7.2.2,
  7.3.8 and 7.4. https://www.crr.ie/assets/files/pdf/rscg008b.pdf
- **S31.** Alstom, "Innovia APM" product page. https://www.alstom.com/de/node/48401
- **S32.** EPD International, *Environmental Product Declaration: Innovia APM 300*,
  EPD-IES-0000193:001, validity date 2015-10-12. https://environdec.com/library/epd193
- **S33.** Powell, J. P. and Palacín, R., "Passenger Stability Within Moving Railway Vehicles: Limits
  on Maximum Longitudinal Acceleration", *Urban Rail Transit* 1(2), 95 to 103, 2015, abstract only.
  https://journal.hep.com.cn/urt/EN/10.1007/s40864-015-0012-y
- **S34.** NASA, *Space Settlements: A Design Study*, NASA SP-413, 1977, chapters 3 and 5, as kept by
  the National Space Society. https://settlement.nss.org/75SummerStudy/ (chapter 5:
  https://settlement.nss.org/75SummerStudy/Chapt5.html)
- **S35.** Globus, A. and Hall, T., "Space Settlement Population Rotation Tolerance", *NSS Space
  Settlement Journal*, June 2017.
  https://space.nss.org/wp-content/uploads/NSS-JOURNAL-Space-Settlement-Population-Rotation-Tolerance.pdf
- **S36.** Hall, T. W., "SpinCalc: An Artificial-Gravity Calculator in JavaScript", artificial-gravity.com,
  last revised 2018-09-09, "Comfort Criteria". https://www.artificial-gravity.com/sw/SpinCalc/
- **S37.** City of Los Angeles, *Complete Street Design Manual*, E 422 Vertical Curves, E 422.41 and
  E 422.42.
  https://completestreetdesignmanual.engineering.lacity.gov/e-400-general-roadway-design-elements/e-420-vertical-alignment/e-422-vertical-curves
- **S38.** Ministry of Housing, Communities and Local Government, *Approved Document E: Resistance to
  the passage of sound*, 2003 edition incorporating 2004, 2010, 2013 and 2015 amendments, Table 0.1a
  and paragraph 0.8.
  https://assets.publishing.service.gov.uk/media/5a809c4fe5274a2e87dbacb9/ADE_LOCKED.pdf
- **S39.** Washburn, S. S. and others, *Introduction to Freight Transportation*, open curriculum,
  section 2.4 "Physical dimensions and weights", reproducing AASHTO, *A Policy on Geometric Design of
  Highways and Streets*, 7th edition (2018), Table 2-4a.
  https://swash17.github.io/FreightCurriculum/physical-dimensions-and-weights.html
- **S40.** Texas Department of Transportation, *Roadway Design Manual*, web edition: 4.3.2 Design
  Vehicles; 4.3.3 Control Vehicles (Table 4-1); 4.8.1 Grades (Table 4-11); 4.8.6 Vertical Clearance
  (Table 4-13); 4.11.1 Stopping Sight Distance (Tables 4-23 and 4-24); 5.1 Design Considerations for
  local roads (Table 5-1, 5.1.3.3 and 5.1.6.2).
  https://www.txdot.gov/manuals/des/rdw/chapter-4--basic-design-criteria/4-3-traffic-characteristics/4-3-3-control-vehicles.html
  and its sibling pages under https://www.txdot.gov/manuals/des/rdw/
- **S41.** Department for Transport and Department for Communities and Local Government, *Manual for
  Streets*, 2007, paragraphs 6.7.2, 6.7.3, 7.2.3 and 7.5.4 to 7.5.9, Figure 7.1 and Table 7.1.
  https://assets.publishing.service.gov.uk/media/5a7e0035ed915d74e6223743/pdfmanforstreets.pdf
- **S42.** National Highways, *Design Manual for Roads and Bridges, CD 127 Cross-sections and
  headrooms*, Version 1.0.1, Table 4.1.
  https://www.standardsforhighways.co.uk/tses/attachments/10442706-b592-42c8-85f8-2a0c779a8e37
- **S43.** Mammoet: "SPMT Scheuerle: Dimensions and Specifications", datasheet version 1,
  2015-11-06,
  https://www.mammoet.com/siteassets/06-equipment/transport/self-propelled-modular-transporter/datasheet-SPMT-Scheuerle ;
  the SPMT equipment page,
  https://www.mammoet.com/equipment/transport/self-propelled-modular-transporter/spmt/ ; and the
  SPMT brochure,
  https://mammoet.com/siteassets/06-equipment/transport/self-propelled-modular-transporter/mammoet-spmt-brochure
- **S44.** TII Group, "Scheuerle SPMT" product page.
  https://www.tii-group.com/tii-scheuerle/our-solutions/spmt/scheuerle-spmt
- **S45.** Sarens, SPMT single-page specification sheet, undated.
  https://www.sarens.com/media/20200406/115506_SINGLE%20PAGE_%20SMPT(DIG)_compressed.pdf
- **S46.** Goldhofer, "PST/SL-E" self-propelled heavy-duty module, product page.
  https://www.goldhofer.com/en/heavyduty-modules/self-propelled-pst-sl-e
- **S47.** ASSA ABLOY Entrance Systems, *Product datasheet: Vertical lifting fabric door ASSA ABLOY
  VL3116* (copyright 2006 to 2024), technical facts, 1.5.6.5 Specifications and 4.1.3 to 4.2 space
  requirements.
  https://www.assaabloyentrance.com/master-blueprint/en/product-assets/megadoors/vl31-series/downloads/product-datasheet/Assa%20Abloy%20VL3116%20Megadoor%20Vertical%20lifting%20fabric%20door.pdf
- **S48.** ASSA ABLOY Entrance Systems, *ASSA ABLOY VL3190 Megadoor vertical lifting fabric door*,
  leaflet Q4.0-2017.
  https://assaabloyentrance.com/master-blueprint/en/product-assets/megadoors/vl31-series/downloads/product-leaflets/Assa%20Abloy%20VL3190%20Megadoor%20Vertical%20lifting%20fabric%20door.pdf
- **S49.** Hörmann UK, "Industrial sectional doors" page.
  https://hormann.co.uk/industry-commerce-and-public-authorities/industrial-doors/industrial-sectional-doors
- **S50.** Reuters, "Japanese engineer builds giant robot to realize 'Gundam' dream", *The Japan
  Times*, 2018-04-13.
  https://www.japantimes.co.jp/news/2018/04/13/business/corporate-business/japanese-engineer-builds-giant-robot-realize-gundam-dream/
- **S51.** "'Avatar' style robot takes baby steps in South Korea", *The Jakarta Post*, 2017-01-11.
  https://www.thejakartapost.com/life/2017/01/11/avatar-style-robot-takes-baby-steps-in-south-korea.html
- **S52.** Agency for Cultural Affairs, Government of Japan, Japan Media Arts Festival, 16th
  Entertainment Division Excellence Award: *KURATAS*, Suidobashi Heavy Industry.
  https://www.bunka.go.jp/j-mediaarts-festival/en/award/single/suidobashi-heavy-industry-kuratas/index.html
- **S53.** eatART, "Prosthesis: The Anti-Robot". https://eatart.org/gogo/prosthesis-the-anti-robot/
- **S54.** Boston Dynamics, *Atlas* specification sheet, Rev 10/15/2026.
  https://bostondynamics.com/wp-content/uploads/2026/01/atlas-spec-sheet.pdf
- **S55.** Hyundai Motor Company Australia, "Hyundai walking car concept is the future of the first
  responder industry", CES 2019 release.
  https://www.hyundai.com/au/en/news/design-and-innovation/hyundai-walking-car-concept-is-the-future-of-the-first-responder-industry.html
- **S56.** Menzi Muck AG, walking excavator pages: the overview, the M5x, the M4x and the M2.
  https://menzimuck.com/en/product/walking-excavator/ (and its pages menzi-muck-m5x/,
  menzi-muck-m4x/ and menzi-muck-m2/)
- **S57.** Kubota, *U17-3* mini excavator specification sheet (Singapore).
  https://www.kubota.com/products/machinery/singapore/pdf/U17-3.pdf
- **S58.** Kubota Tractor Corporation, *M6060/M7060* brochure (copyright 2012), specifications page.
  https://www.kubotausa.com/docs/default-source/brochure-sheets/m60.pdf
- **S59.** Isuzu Commercial Truck of America, *2026 Pocket Guide*, N-Series diesel pages (NPR-HD),
  pages 24 to 29. https://www.isuzucv.com/pdfs/2026_Pocket_Guide.pdf

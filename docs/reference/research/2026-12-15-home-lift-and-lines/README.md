# The home's lift, its backup stair, and every line in its trunk (read 2026-12-15)

**Dated 2026-12-15** (Pacific). Every source in the Sources list was read that day, unless its entry
says otherwise. This is research for `docs/design/minimum-home.md`: section 5 (two levels), section
5.1 (squares A, B and C hold the trunk, the command center and the stair) and section 12 (the trunk).
**The recommendations here are this scan's proposal, not the operator's decision.** How tall the
industrial level under the drum floor should be is the sibling research's question
(`docs/reference/research/2026-12-15-underside-height-and-deck/README.md`). This page takes lift
rises of 13 to 24 m as given, and adds 18 m because the sibling's stack produces it: 5 m of deck and
then a 13 m underside.

The operator, 2026-12-15, verbatim: "Each homestead gets its own small elevator/ramp between the top
and bottom floors. So each point on the drum would be a person and elevator. The bottom layer could
be fairly tall to accomodate the industrial stuff like shipping battlemechs, spaceships, people, and
literal tons of resources around. ... The home elevator is however big, then we have the central
computer and server. How about the water/air/power/net lines? How big will each pipe/tube/cable be?
People claiming a home claim an elevator. So, I'm guessing everything will be line a nice neat grid
over the whole surface of the drum of elevators dotted about."

**The setting.**
- A one-person, one-storey house of 40 m2: 5 x 8 m, 3 m tall, 120 m3.
- It stands on the drum floor of a habitat 250 m in radius, spinning at 0.198 rad/s to give 1 g.
- A tall, shared industrial level lies below the floor.
- The home's own lift stands beside a vertical utility trunk.

**How to read the figures.**
- Every figure names its source as [S1] to [S41], listed at the end, and quotes the exact words or
  table row.
- My own arithmetic is marked **(derived)**. My judgement is marked **(judgement)**.
- A negative finding is recorded as carefully as a positive one.
- Metric comes first; imperial follows in brackets where the source used it.
- The derived numbers came from short node scripts kept in this session's scratchpad. All of their
  inputs are given in the text.

**Codes I could not read directly.** ICC's codes.iccsafe.org refused scripted reads (HTTP 403) and
UpCodes disallows them in robots.txt. So current ICC text is quoted through:
- the City of Seattle's adoption of IBC 2021 [S13];
- Washington State's adoption of IBC 3002 [S4];
- the SMA visual guide to IRC 2021, which reproduces ICC text with permission [S14];
- the 2012 IBC, IRC and IPC, the 2017 NEC, NFPA 13D 2010, NFPA 99 2005 and ASME A17.1-2004, which
  are published as public law on archive.org [S6, S16 to S20].

## Short answer

**The car.** Use a **1600 kg machine-room-less traction lift.**
- Car 1400 x 2400 mm, door 1300 mm (side-opening), 1.0 m/s.
- Shaft 2260 x 2785 mm inside, pit 1300 to 2000 mm, headroom equal to the car height + 1450 mm.
  These are the KONE MonoSpace 700 planning guide's row [S8].
- It is at least as large as all five EN 81-70 car types, including turning a wheelchair inside the
  car [S1].
- It takes the IBC's 610 x 2134 mm ambulance stretcher with 790 mm beside it [S4].
- It takes a 1200 x 1000 pallet on a hand pallet truck with 835 mm left over for the person pushing
  it [S12] (derived).
- It takes furniture [S3].
- 1600 kg is the size the IBC's fire-service lifts use: "3500 lbs capacity or greater" [S5].

**Travel time.** At 1.0 m/s, a run takes 15 to 26 s over 13 to 24 m (derived, plus 1 to 2 s of
start delay). Home lifts are capped at 0.15 to 0.20 m/s [S6, S7], so the same run would take 1.5 to
2.7 minutes. They are also too small for a pallet.

**Power.** The motor is about 11 kW (derived). Hong Kong's legal cap for this size is 19.4 kW [S11].
A trip uses at most about 0.04 to 0.07 kWh (derived).

**Spin.** The spin pushes the car sideways at 2ωv = 0.40 m/s2 (4% of g) at 1.0 m/s (derived).

**The backup stair.** A lift never counts as a way out [S13], so a stair is needed. Use a **spiral
1.52 m (60 in) across**, which is the size that gives the code's 660 mm (26 in) clear path [S14, S15].
- It fits the 2 x 2 m square C that minimum-home already gives the stair.
- 21 m takes 88 risers of at most 241 mm, about 6.8 turns, and 5 landings if the 3835 mm rule
  applies (derived).
- A straight switchback stair needs 1.93 x 6.15 to 6.40 m (derived).
- A stair wrapped round the shaft makes a 4.39 x 4.91 m block, shaft included (derived).

**The trunk for one cell** (one home): ODs include insulation; full table in section 5.

| Line | Size | OD |
|---|---|---|
| Cold water, also feeding the house sprinklers | 1 1/4 in Type L copper | 53 mm |
| Hot water | none (heated in the house) | none |
| Drain stack | 3 in (DN80) | 89 mm |
| Vent | 2 in | 60 mm |
| Urine | 2 in (DN50 class) | 60 mm |
| Coolant, supply and return, 40 kW | 1 1/4 in Type L copper, each | 61 mm each |
| O2 | 1/2 in nominal | 16 mm |
| N2 | 1/2 in nominal | 16 mm |
| Air, supply and return | 100 mm ducts | about 100 mm each |
| Power, 100 A at 400 V three-phase | 25 mm2 4-core armoured cable | 28 mm |
| Data | 12-fibre G.657 single-mode riser cable | 6.1 mm |

All of it fits inside a riser about 0.8 x 0.5 m clear, about 1.0 x 0.7 m with its walls (judgement).
That fits the 1 x 1 m square A that the trunk already has.

**The core: lift, spiral stair and trunk together.**
- As one block it is about **4.2 x 3.1 m (12.8 m2)** (derived and judgement). That is 32% of a
  40 m2 house.
- So the proposal is for the shaft to stand just outside the house wall. Its top door opens onto the
  yard by the front door, because pallets and stretchers go to the plot as well as the house.
- Inside the house, only the trunk (square A, 1 m2) and the spiral (square C, 4 m2) remain, as
  minimum-home 5.1 already shows.
- One core per 21 x 34 m plot puts the lifts on a 21 x 34 m grid wherever plots repeat (derived).

**The home's computer.** Six units of a 9-unit wall cabinet:
- a 1U server;
- a 1U 10 Gb/s switch;
- a 1U four-drive storage box;
- a 2U lithium UPS;
- a 1U fibre panel.
At most about 0.28 kW of heat, roughly two people's worth (derived). The cabinet is 599 x 400 x
485 mm and hangs on the wall of the command center [S33 to S37].

**Not verified.**
- No riser-design guide giving maintenance clearances could be read (section 3.9).
- ISO 4190-1:2010's dimension tables.
- The current editions of A17.1 and NFPA 13D.
- Copper tube sizes above 1 1/4 in (copper.org refuses scripted reads).
- The lift motor's own rating.

## 1. The lift

### 1.1 How big a car the codes call for

**EN 81-70:2021 (accessibility to lifts), Table 3**, read in the standard's free preview [S1]:

| Type | Car (W x D, mm) | Rated load | The standard's words |
|---|---|---|---|
| 1 | 1000 x 1300 | 450 kg | "accommodates one wheelchair user without an accompanying person" (existing buildings only) |
| 2 | 1100 x 1400 | 630 kg | "one wheelchair user and an accompanying person"; "Shall be the minimum size for new buildings"; users "are unlikely to be able to turn around ... and have to leave the car backwards" |
| 3 | 1100 x 2100 | 1000 kg | "one user with a wheelchair of class C and some other passengers. It also allows transport of stretchers." |
| 4 | 1600 x 1400 or 1400 x 1600 | 1000 kg | "allows a wheelchair to be rotated within the car" |
| 5 | 2000 x 1400 or 1400 x 2000 | 1275 kg | rotation, as type 4 |

The minimum door clear opening is 800 mm for type 1, 900 mm for types 2 to 4 and 1100 mm for type 5.
Decorative finishes may take at most 15 mm off each wall. KONE's UK page gives the same table [S2].

**ISO 4190-1:1990 (lift sizes)**, in its free sample [S3]. This edition is superseded by the 2010
edition, whose Table 2 was not read.
- The residential class I loads are 320, 400, 630 and 1000 kg. The 1000 kg car is 1100 x 2100 mm.
- On that car: "the large-size car for 1000 kg rated load lift allows, in addition to the medium size
  car capability, the transport of stretchers with removable handles, and of coffins and furniture."
- On class III (hospitals): "cars for 1600 kg and 2000 kg rated load lifts meet the requirements of
  most nursing homes and hospitals".

**IBC 3002.4 (ambulance stretcher)** [S4, S17].
- Washington's adoption of IBC 2021: "The elevator car shall be of a size and arrangement to
  accommodate a 24-inch by 84-inch (610 mm by 2134 mm) ambulance stretcher with not less than 5-inch
  (127 mm) radius corners, in the horizontal, open position."
- It also says: "EXCEPTION: Private residence elevators are not required to comply with this
  section."
- The IBC 2012 text applies the rule "Where elevators are provided in buildings four or more stories
  above, or four or more stories below, grade plane".
- So a home lift is not required to carry a stretcher. Choosing one that does is a decision
  **(judgement)**.

**TK Elevator's stretcher cut sheet** (©2021) [S5]:
- It lists stretcher-compliant cars from 2500 lb (1134 kg, derived) upward.
- It cites IBC 403.6 fire service access elevators: "two stretcher-capable elevators with 3500 lbs
  capacity or greater".
- 3500 lb is 1588 kg (derived). So the 1600 kg class is the one the code chooses for firefighters
  and stretchers in tall buildings.

### 1.2 Home lifts are too slow and too small for this rise

| Rules | Size limit | Speed limit | Rise limit | Source |
|---|---|---|---|---|
| ASME A17.1-2004, 5.3, private residence elevators | "The maximum inside net platform area shall not exceed 1.4 m2 (15 ft2)" | "The rated speed shall not exceed 0.20 m/s (40 ft/min)" | "The rise shall not exceed 15 m (50 ft)" | [S6] |
| ASME A17.1-2004, 5.2.1.16, limited-use limited-application (LULA) | rated load at most 635 kg, net platform area at most 1.67 m2 (18 ft2) | "not be more than 0.15 m/s (30 ft/min)" | "not be more than 7.6 m (25 ft)" | [S6] |
| EN 81-41:2024, lifting platforms | carrier "not completely enclosed", in "enclosed liftways" | "with a rated speed not greater than 0,15 m/s" | none stated on the publisher's page (negative finding) | [S7] |

A 1200 x 1000 pallet on a hand pallet truck covers 1565 x 1000 mm, which is 1.57 m2 without the
person pushing it (derived from [S12], section 1.3). That alone is more than the private-residence
limit of 1.4 m2. At these speeds the 13 to 24 m runs take 1.5 to 2.7 minutes (section 1.4). And 21
or 24 m exceeds A17.1's 15 m rise. So **the home lift has to be a full passenger lift of the EN
81-20 / A17.1 Part 2 kind** (judgement).

### 1.3 The recommended car and its shaft

**KONE MonoSpace 700 planning guide** ("SHAFT DIMENSIONS AND OPTIONS 1.0-3.0 m/s; 320-2500 kg",
"Compliant with EN81-20 code") [S8]. Page 3 gives two-panel side-opening, single-entrance cars.

The row columns are: speed, passengers, rated load, BB (car width), DD (car depth), LL (door clear
width), LR (door raw opening), FW1, FW, WW (shaft width) and WD (shaft depth), all for the narrow
frame, followed by the frame-door values. The two rows used here:

- "1.0 - 1.6 21 1600 1400 2400 1300 1450 185 625 2260 2785 1600 110 550 1100"
- "1.0 17 1275 1200 2300 1100 1250 150 550 1950 2685 1400 75 475 1100"

The guide's other tables:

| Table | Row quoted |
|---|---|
| Headroom (SH) | "1.0 1350 - 2500 CH + 1450 CH + 1850" (700 and 1100 mm balustrade) |
| Headroom (SH) | "1.0 630 - 1275 CH + 1400 CH + 1800" |
| Pit (PH) | "1.0 1350 - 1600 1300 - 2000" |
| Pit (PH) | "1.0 1150 (DD > 2100) - 1275 1250 - 1750" |
| Duty range (travel) | "1.0 1350 Q 2500 60" (60 m) |
| Duty range (travel) | "1.0 Q = 1275 40" (40 m) |

The guide defines "CH = Car clear height".

**Recommended (judgement): the 1600 kg car.**
- Car 1400 x 2400 mm, door 1300 mm, 1.0 m/s.
- Shaft 2260 x 2785 mm inside. That is about 2.56 x 3.09 m outside if the walls are 150 mm
  (judgement; no wall thickness was read).
- Pit 1300 to 2000 mm below the industrial floor.
- Headroom: with a 2200 mm car height (judgement), CH + 1450 is 3.65 m above the top floor. So the
  shaft head rises about 0.65 m above a 3 m house's ceiling (derived).
- The guide's 60 m of travel covers every rise considered here.

Checked against each load (derived unless marked):

| Load | Fits? |
|---|---|
| Wheelchair | 1400 x 2400 is at least as large as type 4's 1400 x 1600 and type 5's 1400 x 2000, and the door is wider than type 5's 1100 mm. So a wheelchair turns inside the car and nobody reverses out. |
| Stretcher, 610 x 2134 mm | Lengthwise: 266 mm spare in length and 790 mm beside it for an attendant. |
| Pallet, 1200 x 1000, on a BT LHM230 hand pallet truck [S12] | The truck's "length to face of forks" is 365 mm and its forks are 1150 mm. The pallet enters 1000 mm side first through the 1300 mm door. Pallet plus truck is 1200 + 365 = 1565 mm of the 2400 mm depth, leaving 835 mm for the person pushing. A 1000 kg pallet + the 63 kg truck + an 80 kg person is 1143 kg, under 1600 kg (the 80 kg person is a judgement). |
| Furniture | ISO 4190-1 already says the smaller 1100 x 2100 car "allows ... furniture" [S3]. |

**The alternative: the 1275 kg car**, 1200 x 2300 mm with an 1100 mm door [S8].
- Shaft 1950 x 2685 mm, which is 1.05 m2 less than the 1600 kg shaft (derived).
- It still takes the stretcher (590 mm beside it), the pallet (735 mm behind it) and furniture.
- It does not let a wheelchair turn: at 1200 mm it is narrower than type 4's 1400 mm.
- At 1.0 m/s its duty limit is 40 m of travel.

A 1000 kg car (1100 x 2100 mm, 900 mm door) fails the pallet, because a 1000 mm pallet does not pass
a 900 mm door (derived).

### 1.4 Speed and travel time

**Peters, "Improvements to the Up Peak Round Trip Time Calculation"** [S10], formula (13): if
d ≥ (a²v + v²j)/(ja), then t = d/v + a/j + v/a + t_start. Here:
- d is the distance;
- v is the speed;
- a is the acceleration;
- j is the jerk;
- t_start is the start delay.

Peters' Table 1 gives a 7.0 s single-floor (3.3 m) flight at "1.00" m/s with 0.4 to 0.7 m/s2, and
6.0 s at 1.50 m/s.

I used a = 0.6 m/s2 and j = 1.0 m/s3 at 1.0 m/s, and a = 0.7 m/s2 at 1.6 m/s (judgement). The
condition holds for every distance here (2.27 m and 4.78 m, derived).
- The formula gives 5.6 s for 3.3 m, against Peters' 7.0 s. So add 1 to 2 s of start delay to every
  time below (derived).
- Door opening, closing and dwell are not included.
- The home-lift rows are simply d/v.

| Rise | 1.0 m/s | 1.6 m/s | 0.20 m/s (A17.1 5.3) | 0.15 m/s (EN 81-41, LULA) |
|---|---|---|---|---|
| 13 m | 15.3 s | 11.1 s | 65 s | 87 s |
| 18 m | 20.3 s | 14.2 s | over the 15 m rise limit | 120 s |
| 21 m | 23.3 s | 16.1 s | over the 15 m rise limit | 140 s |
| 24 m | 26.3 s | 18.0 s | over the 15 m rise limit | 160 s |

All of these are derived. 1.0 m/s is enough for one household (judgement). 1.6 m/s saves 4 to 8 s
a trip, but needs a deeper pit (1400 to 2000 mm) and more headroom (CH + 1600) [S8].

### 1.5 Motor power and energy per trip

**The cap.** Hong Kong's **Code of Practice for Energy Efficiency of Building Services Installation
(BEC 2021)**, Table 8.4.1a, "Maximum Electrical Power (kW) of Traction Drive Lift at Rated Load",
covers a lift "carrying a rated load at its rated speed in an upward direction" [S11]. Its rows:

| Rated load | Vc < 1 m/s | 1 ≤ Vc < 1.5 m/s |
|---|---|---|
| 1000 ≤ L < 1350 kg | 9.5 kW | 13.4 kW |
| 1350 ≤ L < 1600 kg | 11.9 kW | 15.8 kW |
| 1600 ≤ L < 2000 kg | 13.1 kW | 19.4 kW |

At exactly 1.0 m/s the 1600 kg car is in the right-hand column, so **its cap is 19.4 kW**.

**My estimate.** The counterweight balances the car plus half its load (judgement, the usual
practice). So at full load the drive lifts an 800 kg imbalance.
- At the mean spin gravity of 10.2 m/s2 (section 1.6), 1.0 m/s and 75% drive efficiency
  (judgement), that is **about 11 kW** (derived), well under the cap.
- KONE's planning guide does not give the motor rating (negative finding).

**Energy per trip.** The worst case is a full car up or an empty car down (the 800 kg imbalance):
**0.039 kWh over 13 m, 0.054 kWh over 18 m, 0.064 kWh over 21 m and 0.073 kWh over 24 m**
(derived). A trip with one person aboard is lighter than the counterweight, so the drive brakes going
up, and a regenerative drive returns some of that energy (judgement). Standby power was not found.

### 1.6 What the spin does to a lift

**Gravity grows going down.** g = ω²r with ω = 0.198 rad/s gives:
- 9.80 m/s2 at the drum floor (r = 250 m);
- 10.31 m/s2 at 263 m;
- 10.51 m/s2 at 268 m (1.07 g, where the sibling research puts the underside floor);
- 10.74 m/s2 at 274 m (1.10 g).

All four are derived. Rated loads are masses, but their weight, and the car's, is up to 10% higher at
the bottom landing. The car and the counterweight sit at different radii, so their balance shifts as
the car travels. The ropes, the brake and the safety gear must be designed for the local g, not
9.81 m/s2 (judgement).

**The Coriolis push.** In the spinning frame a = -2Ω x v.
- Moving outward (down, toward the hull), the push is antispinward, against the direction of spin.
  Moving inward (up), it is spinward (derived).
- Its size is 2ωv: **0.40 m/s2 (4.0% of g) at 1.0 m/s** and 0.63 m/s2 at 1.6 m/s. At home-lift
  speeds it is 0.06 to 0.08 m/s2 (all derived).
- The guide rails carry it: about 396 N for each tonne moving at 1.0 m/s, car and counterweight
  pushed in opposite directions (derived).
- Riders feel down tilt by about 2.3 degrees during the run (derived, atan(0.396/9.8)).

### 1.7 The shaft keeps its own lines out, and is fire-rated

- **ASME A17.1-2004** [S6], 2.8.1.2: "Only such electrical wiring, raceways, and cables used directly
  in connection with the elevator ... shall be permitted to be installed inside the hoistway."
- **ASME A17.1-2004**, 2.8.2.1.2, on the heating pipes the code does allow: "All risers and return
  pipes shall be located outside the hoistway."
- So **the utility trunk cannot share the lift shaft**. It needs its own shaft beside it.
- **IBC 2012** [S17], 3002.1: "Elevator, dumbwaiter and other hoistway enclosures shall be shaft
  enclosures complying with Section 713."
- **IBC 2012**, 713.4: "not less than 2 hours where connecting four stories or more, and not less
  than 1 hour where connecting less than four stories".
- The house and the industrial level are two storeys, so the lift shaft and the trunk each need a
  1-hour shaft (judgement on counting the tall industrial level as one storey).

## 2. The backup stair

### 2.1 Why a stair at all

- **IBC 2021 1003.7, as adopted by Seattle** [S13]: "Elevators, escalators and moving walks shall not
  be used as a component of a required means of egress from any other part of the building." The
  exception is a lift used as an accessible means of egress under 1009.4.
- **IRC 2012 R311.1** [S16]: the means of egress "shall provide a continuous and unobstructed path of
  vertical and horizontal egress travel from all portions of the dwelling to the exterior of the
  dwelling at the required egress door".

Who the stair serves (judgement):
- The house itself opens at ground level onto the street, so the house does not need the stair.
- Any part of the industrial level that belongs to the dwelling does need it. So does a person who
  rode the lift down and finds it stopped.
- A spiral counts as egress only "within dwelling units or from spaces ≤ 250 ft2 serving ≤ 5
  occupants" (Seattle's [S]1011.10, quoted in full below). So **the per-home spiral is the home's
  backup, not an exit for the shared industrial level.**
- The industrial level needs its own exits within its travel distance. For sprinklered F-1 and S-1
  occupancies, Table 1017.2 gives 250 ft (76 m) [S13]. That is the sibling research's level.

### 2.2 The rules

| Rule | IBC 2021 (Seattle adoption) [S13] | IRC 2021 (SMA guide) [S14] |
|---|---|---|
| Width | 44 in; 36 in (914 mm) for an occupant load under 50 (1011.2) | 36 in (914 mm); 31 1/2 in with one handrail, 27 in with two (R311.7.1) |
| Riser | at most 7 in (178 mm), at least 4 in; R-3 and within dwellings 7 3/4 in (197 mm) (1011.5.2) | at most 7 3/4 in (196 mm) (R311.7.5.1) |
| Tread | at least 11 in (279 mm); R-3 and within dwellings 10 in (254 mm) (1011.5.2) | at least 10 in (254 mm) (R311.7.5.2) |
| Headroom | 80 in; 78 in for spirals (1011.3) | spiral 6 ft 6 in (1982 mm) |
| Rise between landings | "A flight of stairs shall not have a vertical rise greater than 12 feet (3658 mm) between floor levels or landings." ([S]1011.8) | "A flight of stairs shall not have a vertical rise greater than 12 feet 7 inches (3835 mm) between floor levels or landings" (R311.7.3) |
| Landing depth | the stair width or 48 in, whichever is less (1011.6) | at least the width, 36 in (914 mm) in a straight run (R311.7.6) |

The two spiral rules, quoted in full:

- **IBC, Seattle's [S]1011.10** (only within dwellings, or from small spaces): "6-3/4-inch (171 mm)
  minimum clear tread depth at a point 12 inches (305 mm) from the narrow edge ... headroom of 78
  inches (1981 mm) ... riser height shall not be more than 9-1/2 inches (241 mm) ... minimum stairway
  clear width at and below the handrail shall be 26 inches (660 mm)."
- **IRC 2021 R311.7.10.1** [S14]: "The clear width at and below the handrails at spiral stairways
  shall be not less than 26 inches (660 mm) and the walkline radius shall be not greater than 24½
  inches (622 mm). Each tread shall have a depth of not less than 6¾ inches (171 mm) at the walkline.
  Treads shall be identical, and the rise shall be not more than 9½ inches (241 mm). Headroom shall be
  not less than 6 feet 6 inches (1982 mm)."

**What diameter gives the 660 mm clear path.** Mylen's code sheet for spiral stairs [S15]: "Minimum
clear walking path of 26 inches. A 5-foot diameter or larger stair will provide this width." 5 ft is
1524 mm. The same sheet quotes an older IRC (R311.5.8.1), which asked for 7 1/2 in (190 mm) at 12 in
from the narrow edge; the 2021 rule is 6 3/4 in at the walkline.

**Ramps.** IBC 1012.2 sets a slope of 1:12, and 1012.4 a rise per run of 30 in (762 mm) [S13]. A
ramp rising 18 to 24 m is 216 to 288 m long before its landings (derived). That rules out the
operator's "ramp" for this rise.

### 2.3 Footprints

Each option's rise is split into equal risers at the rule's maximum. Flights are as long as the
rise-between-landings rule allows. A switchback is two flights side by side, each 914 mm wide, with
100 mm between them (judgement), and a 914 mm landing at each end. All figures are derived.

| Option | 13 m | 18 m | 21 m | 24 m | Footprint |
|---|---|---|---|---|---|
| Switchback, IBC (178 mm / 279 mm) | 74 risers, 4 flights | 102 risers, 6 flights | 118 risers, 6 flights | 135 risers, 7 flights | 1.93 x 6.85 to 7.13 m (13.2 to 13.7 m2) |
| Switchback, IRC (196 mm / 254 mm) | 67 risers, 4 flights | 92 risers, 5 flights | 108 risers, 6 flights | 123 risers, 7 flights | 1.93 x 5.89 to 6.40 m (11.4 to 12.4 m2) |
| Switchback squeezed beside the 1600 kg shaft, 3.09 m long | 5 risers a flight, 13 to 15 flights | 19 flights | 22 to 24 flights | 25 to 27 flights | 1.93 x 3.09 m (6.0 m2), but a landing every 5 risers |
| Wrapped round the shaft, 914 mm wide, corner landings | 1.4 to 1.7 laps | 1.9 to 2.3 laps | 2.2 to 2.7 laps | 2.6 to 3.1 laps | 4.39 x 4.91 m outside (21.6 m2), 13.7 m2 of it stair |
| **Spiral, 1524 mm, 13 treads a turn** | 54 risers, 4.2 turns, 3 landings | 75 risers, 5.8 turns, 4 landings | 88 risers, 6.8 turns, 5 landings | 100 risers, 7.7 turns, 6 landings | **1.52 m circle; a 1.6 x 1.6 m well (judgement)** |

How the spiral's numbers were reached:
- I took the walkline 305 mm out from a 57 mm-radius centre post. The post size is a judgement.
- That puts the walkline at a 362 mm radius, inside the 622 mm limit.
- 13 treads a turn gives 175 mm of tread at the walkline, at least the 171 mm required.
- A turn rises 13 x 241 = 3.13 m, which leaves room for the 1982 mm headroom.
- Landings: R311.7.10 keeps the rest of R311.7, so read literally R311.7.3's 3835 mm also applies to
  a spiral. That gives a platform every 3835 mm (judgement on the reading).

### 2.4 Recommended (judgement)

The **1524 mm spiral in the 2 x 2 m square C**, beside the trunk.
- It is the smallest stair by far: 2.3 m2 boxed, against 6 to 22 m2 for the others.
- It confirms minimum-home's own guess: "a 2 m square fits one about 1.5 m across, to be checked
  against the residential code's spiral-stair rules".

Honestly stated: climbing 18 to 24 m is a six- to eight-storey climb on a spiral. It is a backup for
a stopped lift, not a daily route. Anyone who cannot climb it relies on the lift and on the shared
level's own exits.

## 3. Every line in the trunk, for one cell

The ship's mains run in the industrial level. The trunk carries one cell's lines up to the house.
Figures are for the decided one-person cell.

### 3.1 Water

**Demand.** IRC 2012 Table P2903.6 [S16] gives water-supply fixture units (w.s.f.u.):
- full-bath group 3.6, kitchen group 2.5, clothes washer 1.4, hose bibb 2.5;
- so 7.5 w.s.f.u., or 10 with a hose bibb (derived).

Table P2903.6(1) (flush tanks) turns those into flow:
- "7" w.s.f.u. gives 11.8 gpm and "8" gives 12.8 gpm, so 7.5 is taken as **48 L/min** (12.8 gpm);
- "10" gives 14.6 gpm, **55 L/min** (derived).

**Size.**
- IRC P2903.7 asks for a water service "not less than 3/4 inch (19 mm)".
- The velocity limit is from Table P2903.8.1's footnote: "Based on velocity limitation: plastic-12
  fps; metal-8 fps". 8 ft/s is 2.44 m/s.
- 1 in Type L copper (bore 26.0 mm, `data/piping/pipe_materials.ron`) carries 55 L/min at
  1.73 m/s (derived). So **1 in serves the fixtures**. Section 3.2 enlarges it to 1 1/4 in so the
  house's sprinklers can share it.

**Pressure.**
- P2903.3 asks for "not less than 40 psi (276 kPa)" at the house, and at most 80 psi.
- Lifting water 13, 18, 21 or 24 m costs 1.31, 1.83, 2.14 or 2.47 bar of static head at the spin
  gravity (derived).
- So the ship's main must deliver at least about 5.2 bar at the base of a 24 m trunk, plus friction
  (derived).

**Hot water: none in the trunk (judgement).**
- A hot riser 24 m long in 3/4 in PEX holds 5.5 L (4.1 L at 18 m) of water that cools between draws
  and runs to waste before hot water arrives (derived, bore from `pipe_materials.ron`).
- A heater in the house, beside the wet corner, avoids both the waste and a second insulated riser.
  Its 4.5 kVA is in the load calculation (section 3.7).

**Insulation.** Against condensation, a 9 mm wall of AF/ArmaFlex Evo ("AF-EVO-1-035") takes a
34.9 mm 1 1/4 in pipe to a **52.9 mm OD** [S25] (derived).

### 3.2 Fire: home sprinklers against water mist, per fire area

**NFPA 13D 2010** [S18]:
- 8.1.1.1.1: "not less than 13 gpm (49 L/min) per sprinkler simultaneously to all of the design
  sprinklers";
- 8.1.1.1.2: "not less than 18 gpm (68 L/min) to any sprinkler in the system", for sprinklers not
  listed with their own criteria;
- 6.1.2: stored water equal to "the water demand rate times 10 minutes";
- 6.1.3: "the two sprinkler water demand rate times 7 minutes" for homes "One story in height" and
  "Less than 2000 ft² (186 m²) in area".

The Home Fire Sprinkler Coalition summarises 13D as "up to a maximum of 40 gpm water supply to
accommodate one or two operating sprinklers for at least 10 minutes" [S22].

**A real listed head.** Tyco's TY2234 residential pendent (TFP400, September 2019, Table A, wet pipe)
[S21]:

| Coverage | Flow and pressure |
|---|---|
| 16 x 16 ft (4.9 x 4.9 m) | 13 gpm (49.2 L/min) at 7.0 psi |
| 18 x 18 ft | 17 gpm at 12.0 psi |
| 20 x 20 ft | 20 gpm at 16.7 psi |

The sheet notes that TY2236 replaces TY2234.

**The house's demand** (all derived):
- Two heads at 13 to 17 gpm each, depending on head layout, is **98 to 129 L/min**.
- Stored water for 7 minutes: 689 to 900 L.
- The 5 x 5 m living square is wider than a 16 x 16 ft head covers, so it may need the 18 x 18 head.

**The pipe can be shared.** IRC 2012 P2904.6 [S16]: "The flow required to supply the plumbing
fixtures shall not be required to be added to the sprinkler design flow." P2904.6.1 adds: "The
minimum pipe size from the water supply source to any sprinkler shall be 3/4 inch (19 mm) nominal."
- So one multipurpose cold line serves both (judgement on using the multipurpose arrangement).
- At 98 L/min, 1 1/4 in Type L runs at 2.02 m/s, under the 2.44 m/s copper limit (derived).
- If the layout needs the 17 gpm heads (129 L/min), that is 2.65 m/s, so step up one size to
  1 1/2 in. Its dimensions were not read: copper.org refuses scripted requests.

**Water mist instead.** Plumis's FAQ on BS 8458, clause 6.8.4 [S23]:
- supply "8 litres per minute (lpm) flow at a minimum of 1.5 bar (150kPa)";
- the pump is "designed to discharge a constant flow of 6 litres per minute";
- "only one Automist spray head will ever discharge at a fire";
- "An outside pipe diameter of less than 28mm is a good indicator that a mains boost system may be
  required."

With mist, the plain 1 in line carries 55 + 8 = 63 L/min at 1.97 m/s (derived). Its 28.6 mm OD is
above the 28 mm indicator. Mist needs about an eighth to a twelfth of the sprinkler flow (derived:
8 against 98 to 129 L/min). A search result said BS EN 14972-17:2025 supersedes BS 8458:2015; that
was not read further.

**Demand is per fire area.** The trunk's fire supply serves one fire area, the house.
- The greenhouses and the industrial level are separate fire areas.
- The ship's fire main in the industrial level serves them, sized for the largest single area, never
  the sum of all homes.
- minimum-home section 12 keeps that reasoning: NFPA 13 light hazard, "a home alone ('Light
  0.1/1500', 100 gpm hose) needs 946 L/min, DN100".

**Recommended (judgement):** the 1 1/4 in multipurpose line (52.9 mm insulated). It serves either
system, and costs 7 mm of OD over the 1 in line.

### 3.3 Drain, waste, vent and urine

**Drain stack: 3 in (DN80).**
- IRC 2012 Table P3004.1 [S16] gives drainage fixture units (d.f.u.): full-bath group 5, kitchen
  group 2, clothes washer standpipe 2. That is **9 d.f.u.** (derived).
- Table P3005.4.1: a 3 in stack carries 48 d.f.u. Footnote b, "No water closets", bars the 1 1/2 and
  2 in sizes from carrying a toilet.
- PVC schedule 40, **88.9 mm OD** (`pipe_materials.ron`).
- The urine-diverting toilet still sends faeces and flush water down this stack.

**Vent: 2 in.**
- IRC 2012 P3113.1: vents are "not less than one-half the required diameter of the drain served ...
  not less than 1¼ inches (32 mm)", one size larger where the vent's developed length passes 40 ft.
- Half of 3 in is 1 1/2 in. A vent stack up an 18 to 24 m trunk is longer than 40 ft (12.2 m), so
  **2 in, 60.3 mm OD** (derived).
- P3114 permits air admittance valves to ASSE 1050 instead. That would remove this line if the
  stack's top is vented through the house roof (judgement).

**Urine: DN50 class, in 2 in PVC.** The SSWM factsheet "Urine diversion flush toilet" (12 May 2019)
[S24]:
- "A pipe diameter of 50 mm is sufficient for steep slopes and where maintenance is easy."
- "Larger diameter pipes (> 75 mm) should be used elsewhere, especially for minimum slopes, and where
  access is difficult."
- Minerals "can precipitate and build up in the fittings and pipes".

A vertical riser with an access door is the steep, easy-maintenance case. So **2 in PVC, 60.3 mm
OD**, with cleanouts at its top and bottom (judgement).

### 3.4 Air

**The house's steady air.** minimum-home 6.1 applies ASHRAE 62.2's "Q fan = 0.03A floor + 7.5
(BR + 1)":
- 47 m3/h for the 40 m2 one-bedroom house (28 cfm, derived).
- The DOE Building America Solution Center, citing ACCA Manual D Table A1-1 [S27], gives "600 FPM
  for rigid supply branches" and "500 FPM for rigid return ducts".
- A **100 mm duct** carries 47 m3/h at 1.68 m/s, under 600 FPM (3.05 m/s) (derived).

**The 4 ACH purge.** minimum-home 6.1 quotes "at least four air changes per hour per room directly
to the outside" (Approved Document F). At 4 ACH (all derived):

| What is purged | Flow | Duct needed |
|---|---|---|
| The house, 120 m3 | 480 m3/h | 218 mm at 700 FPM supply; 259 mm at 500 FPM return |
| All greenhouses and the house, 1797 m3 | 7188 m3/h (2.0 m3/s) | 846 to 1000 mm |

That last size is why minimum-home already purges through windows and louvres straight into the
drum ("about 393 million m3 of air"), never through ducts.

**The greenhouses' make-up.** Half an air change an hour of their 1677 m3 is 839 m3/h. That needs
at least 289 mm of supply and 342 mm of return (derived).
- Their climate units sit below deck under each greenhouse (minimum-home 5.1).
- So those ducts rise under each greenhouse, not through the house's trunk (judgement).

**In the trunk (judgement): one 100 mm supply and one 100 mm return.**
- On the drum, the drum is the air main, and the house could draw from it through a wall fan.
- Two small ducts give the house clean air from the ship's life support when the drum air is smoky
  (shelter in place).
- OD is about 100 mm each: the nominal size; the duct wall was not read.

### 3.5 Nitrogen and oxygen make-up

**The size floor.** NFPA 99 2005 [S19], 5.1.10.10.1.2: "Mains and branches in medical gas piping
systems shall be not less than DN15 (NPS 1/2) (5/8 in. O.D.) size." The fractions are restored from
garbled OCR. PM Engineer's 2004 article says the same [S28]. 5.1.10.10.1.1 asks that piping be
"sized to deliver the required flow rates at the utilization pressures".

**The flow is tiny.** One person consumes 0.895 kg of oxygen a day, which is 0.62 g a minute
(`data/closed_loop/person.ron`, NASA reference value; minute rate derived). Nitrogen only replaces
leakage, which no source quantified.

So both lines are set by the floor: **1/2 in nominal copper, 15.9 mm OD each.** They are not
insulated.

**Routing.** FAA AC 43.13-1B routes wiring above oxygen lines "with a minimum separation of 6 inches
or more whenever possible" (routing findings, finding 32 [S39]). In the trunk the O2 line goes at the
far end from the power cable.

**Whether the house needs them (judgement).** On the drum, gas make-up is the ship's job, done in the
drum air. The two lines matter for a sealed greenhouse or a sealed house. A CO2 line for greenhouse
enrichment would be the same size (judgement, not sized from a source).

### 3.6 Coolant, supply and return

**Flow** (all derived; water, cp 4182 J/kg K, 10 K rise):
- 15 kW is 0.359 L/s (21.6 L/min).
- 40 kW is 0.958 L/s (57.5 L/min).

**Velocity limits.** Caleffi idronics 16 (2015) [S26]:
- "An ASHRAE suggested guideline is to select smaller pipes (2" nominal diameter or smaller) based on
  not exceeding an average flow velocity of 4 feet per second." That is 1.22 m/s.
- "Average flow velocities in piping should be no lower than 2 feet per second to enable the flowing
  water to entrain air bubbles", "especially relevant to vertical piping with downward flow".

**Sizes** (Type L bores from `pipe_materials.ron`; insulation walls from [S25]; all derived):

| Load | Pipe | Velocity | OD with AF-EVO-2 insulation |
|---|---|---|---|
| 15 kW | 3/4 in Type L (bore 19.9 mm; 19.4 mm needed) | 1.15 m/s | 22.2 + 2 x 12 = **46.2 mm** |
| 40 kW | 1 1/4 in Type L (bore 32.1 mm; 31.6 mm needed) | 1.18 m/s | 34.9 + 2 x 13 = **60.9 mm** |

**Recommended (judgement): size for 40 kW, two 1 1/4 in lines.**
- At 15 kW the same pipe runs at only 0.44 m/s, below the 0.61 m/s air-entrainment floor. So an air
  separator and a vent go at the trunk's top (derived from [S26]).
- Both lines are insulated, because the supply temperature is not yet set and may be below the dew
  point (judgement).

**A flag.** If all four greenhouses were sealed and cooled through this trunk, the sunline's
141 W/m2 over 361 m2 is about 51 kW by day. That needs a bore of at least 35.7 mm, so 1 1/2 in
(derived). minimum-home places their climate units below deck, so that heat need not climb the
house's trunk (judgement).

### 3.7 Power

**The legal floor.** NEC 2017 [S20], 230.79(C): "For a one-family dwelling, the service
disconnecting means shall have a rating of not less than 100 amperes, 3-wire." At 120/240 V that is
24 kVA (derived).

**The dwelling, by NEC 220.82 (the optional method).**
- 220.82(B) takes "not less than 100 percent of the first 10 kVA plus 40 percent of the remainder".
- The inputs are "33 voltamperes/m2", 1500 VA per small-appliance and laundry circuit, and the
  nameplates of fixed appliances.
- 220.82(C) adds the largest heating or cooling load.

| Item | VA | Basis |
|---|---|---|
| General lighting, 40 m2 x 33 | 1,320 | 220.82(B)(1) (derived) |
| 2 small-appliance and 1 laundry circuits x 1,500 | 4,500 | 220.82(B)(2) |
| Induction hob and oven | 7,400 | nameplate (judgement) |
| Dishwasher | 1,800 | nameplate (judgement) |
| Water heater (no hot riser, section 3.1) | 4,500 | nameplate (judgement) |
| The home's computer cabinet (UPS rating, section 4) | 1,000 | [S35] |
| **Sum** | **20,520** | |
| 10,000 + 40% of 10,520 | **14,208** | 220.82(B) (derived) |
| Heat pump at 100% | 2,000 | 220.82(C), nameplate (judgement) |
| **Dwelling demand** | **16,208** | (derived) |

**The rest of the cell** (not Article 220; judgement):

| Load | kVA | Basis |
|---|---|---|
| The makers at full tilt | 30 | minimum-home section 12's own "about 30 kW (judgement; no source yet)" |
| The lift | 11 to 19.4 | derived motor (section 1.5) to Hong Kong cap |
| Home life support | 0.5 | `docs/design/closed-loop-test.md` |

**Total about 58 to 66 kVA**, which is **83 to 95 A at 400 V three-phase** (derived). The
sunline lights the greenhouses, so no lamp load is included. On a ship deck without the sunline,
add about 9.4 kW of crop lamps a person (closed-loop-test.md 6.3).

**Service (judgement): 100 A, 400 V three-phase.** That is 69 kVA (derived), almost three times the
NEC's single-phase floor. If the makers and a full lift often run together, go to 125 A on 35 mm2.
The service and its transformer sit at the trunk's base in the industrial level (minimum-home 5.1).

**Cable.** BS 7671:2018 Table 4E4A, reproduced by Eland Cables [S29], for multicore armoured 90 °C
thermosetting copper cable at 30 °C, "1 three- or 1 four-core cable, three-phase AC":

| Size | Clipped direct (method C) | Free air (method E) |
|---|---|---|
| 16 mm2 | 94 A | 99 A |
| 25 mm2 | 124 A | 131 A |
| 35 mm2 | 154 A | 162 A |

So **25 mm2** carries the 100 A service.

Prysmian's BS 5467 1 kV XLPE/SWA/PVC datasheet [S30]:

| Cable | Nominal OD | Weight |
|---|---|---|
| 4-core 16 mm2 | 23 mm | |
| **4-core 25 mm2** | **28 mm** | 2,100 kg/km |
| 4-core 35 mm2 | 31 mm | |
| 5-core 25 mm2 | 31 mm | |

The datasheet gives a minimum bend radius of 8D, so 224 mm for the 28 mm cable (derived).

**Recommended (judgement): 4-core 25 mm2 SWA, 28 mm OD**, using the armour as the protective
conductor, or 5-core at 31 mm if a separate earth core is wanted.
- **Voltage drop.** Table 4E4B gives 2.5 mV/A/m for 16 mm2 three-phase; the 25 mm2 row was not
  captured. On 16 mm2, 100 A over 30 m drops 7.5 V (1.9%). 25 mm2 drops less (derived).
- **Support.** The cable weighs about 50 kg over 24 m (derived). It is clamped at each floor and at
  most every 3050 mm (UFGS 26 20 00, routing findings, finding 31 [S39]).

### 3.8 Data

**The fibre: Corning "MIC® Tight-Buffered Cable, Riser 12 F, ClearCurve® Single-mode (OS2)"**, part
012U81-33131-24 [S31]:
- fibre rated to G.652.D and G.657.B3;
- nominal OD 6.1 mm;
- bend radius 91.5 mm while installing and 61 mm in service;
- tensile load 660 N short-term and 200 N long-term;
- rated OFNR (riser).

**Recommended (judgement): this 12-fibre cable, 6.1 mm OD.** Two fibres are in use and ten spare for
later services and repairs.

**Cat 6A for comparison.** Belden 10GXS24 U/UTP (revision 0.274, 11-06-2026) [S32] has a jacket
nominal diameter of 0.275 in (6.99 mm), about the same size as the fibre.
- UFGS 27 10 00 keeps copper data cable "parallel to power conductors" at "a minimum separation of
  300 mm 12 in" (finding 20 [S39]).
- A dielectric fibre carries no current and has no reason for that gap (judgement). No code text read
  today exempts it.

### 3.9 The riser's cross-section and maintenance clearance

**Negative finding: no riser-design guide with clearance figures could be read.**
- The National Insulation Association's Mechanical Insulation Design Guide has a "space requirements"
  table of minimum distances between insulated pipes. Its installation page on insulation.org carries
  no such table [S41], and the copy on wermac.org shows the values only as an image.
- WBDG's copy of the same guide returned an empty page shell.
- Armacell's EU application manual would not download.
- DIN 4140 is paywalled.

So the layout below uses the clearance rules that were read, plus judgement:

| Rule | Source |
|---|---|
| Communications cables "separated at least 50.8 mm (2 in.)" from power | OSHA 29 CFR 1910.308(e)(2)(iv), finding 27 [S39] |
| 300 mm between parallel copper data cable and power | UFGS 27 10 00, finding 20 |
| Conduit at least 150 mm from hot-water pipes. "Do not share supporting means between electrical raceways and mechanical piping or ducts". Risers clamped at each floor and every 3050 mm | UFGS 26 20 00, finding 31 |
| "Piping and electrical wiring shall not pass through the same holes" | 24 CFR 3280.603(b)(7), finding 30 |
| Working space in front of a panelboard: its width or 762 mm (30 in); 0.9 to 1.2 m deep at 151 to 600 V; 1.98 m of headroom; the space above it kept for electrical equipment | OSHA 1910.303(g), finding 28 |
| "Piping must generally not be run over switchboards" | 46 CFR 56.50-1(d), finding 29 |

The trunk carries no hot pipes, because hot water is made in the house. So the 150 mm rule only bites
if the coolant return runs hot.

**Proposed layout (judgement): 800 x 500 mm clear inside, with a full-width access door on one long
face.**

```
 Plan, inside 800 x 500 mm (walls not drawn)
 +---------------------------------------------------------------+
 | W53 CS61 CR61  D89  V60  U60   O16 N16    <- back wall: pipes |
 |                                              on one strut rail|
 | [P28]                                           [A100 supply] |
 | [F6 ] 50.8 mm min from P     open zone          [A100 return] |
 +------------------- full-width access door ---------------------+
 W water   CS/CR coolant supply/return   D drain   V vent   U urine
 O oxygen  N nitrogen  P power (own cable ladder)  F fibre  A air
```

- The eight pipes have 416 mm of outside diameter. With 25 mm between insulated faces and at the ends
  (a judgement standing in for the unread NIA table), the row is 641 mm long, inside 800 mm (derived).
- The row is about 140 mm deep with clamp standoff (judgement).
- The power cable and the fibre go on their own ladder on one side wall (no shared supports). The two
  ducts go on the other side wall.
- The front zone stays open for reaching every valve and cleanout from the door.
- The O2 line is about 600 mm from the power cable, more than the 6 in aviation rule (derived).
- With 1-hour shaft walls (IBC 713.4) of about 100 mm each (judgement; no wall thickness read), the
  trunk is **about 1.0 x 0.7 m outside**. That fits square A.

**Where the panel goes.** The house's distribution board does not go inside the riser. It goes on a
house wall beside the riser, with its 762 mm wide by 0.9 to 1.2 m deep working space clear and no
pipe above it (judgement, applying findings 28 and 29).

## 4. The home's computer and server

The operator's "central computer and server", with real products. Each item's figures are from its
maker's page or datasheet.

| Unit | Height | Size (H x W x D) | Power | Source |
|---|---|---|---|---|
| Server: Supermicro SuperServer 5019D-FN8TP, Xeon D-2146NT, 8 cores, "80W TDP", 2 x 10G SFP+, 4 x 1 GbE, 2 x 10GBase-T, 4 x 2.5 in bays | 1U ("1U Rackmount") | 43 x 437 x 249 mm | "200W Low Noise AC-DC power supply with PFC" | [S33] |
| Switch: MikroTik CRS309-1G-8S+IN, 8 x SFP+, 1 x GbE, passive cooling, rack ears included | 1U (44 mm tall; "1U" not stated by the maker, judgement) | 272 x 191 x 44 mm | "Max power consumption" 23 W | [S34] |
| Storage: Synology RS422+, 4 x 3.5 in bays | 1U | 44 x 478 x 327.5 mm | 37.93 W in use, 13.43 W with drives asleep | [S36] |
| UPS: APC Smart-UPS SMTL1000RMI2UC, lithium-ion, short depth | 2U | 86 x 438 x 318 mm, 16.33 kg | "Rated power in W 800 W", 1000 VA; battery "239 VAh"; "Heat dissipation 70 Btu/h" | [S35] |
| Fibre patch panel | 1U | not sourced | none | (judgement) |
| **Total** | **6U** | | | |

**The rack.** EIA-310 sets the 19 in rack:
- "Each module has a front panel that is 19 inches (482.6 mm) wide."
- "Racks are vertically divided into regions, 44.45 millimetres (1.75 in) in height."
- Wikipedia cites "EIA-310-D, Cabinets, Racks, Panels, and Associated Equipment, dated September
  1992" [S38]. The standard itself was not read; it is paywalled.

**The cabinet: APC NetShelter 9U wall-mount, AR109** (datasheet dated Nov 30, 2022) [S37]:
- 48.5 x 59.9 x 40 cm (H x W x D), 12.7 kg;
- "Maximum mounting depth 32.89 cm";
- "Permanent permissible load 90.72 kg static";
- "Standards EIA-310E".

Checks (derived):
- **Space:** 6U in a 9U cabinet leaves 3U spare.
- **Depth:** every unit fits within 328.9 mm. The storage box, at 327.5 mm, has only 1.4 mm to spare,
  so its rear cables need checking (judgement).
- **Weight:** the UPS and the storage box together weigh 20.7 kg, well under 90.72 kg. The server's
  and switch's weights were not read.

**Heat** (derived):
- At most 200 W (the server's supply rating, a ceiling) + 23 W + 38 W + 20.5 W of UPS loss
  (70 Btu/h) gives **about 281 W, 960 Btu/h**.
- Typical use is lower, because the server rarely draws its supply's full rating (judgement).
- That is about two people's metabolic heat (100 to 148 W each, `data/closed_loop/person.ron`).
- The house's coolant carries it.

**Ride-through.** 239 VAh at 281 W is roughly 50 minutes before conversion losses (derived, rough;
the maker's runtime chart was not read).

**Where (judgement).** On the wall of the command center, square B, beside the trunk. The cabinet
needs 0.6 m of wall and 0.4 m of depth. The person can reach it there, the fibre arrives through the
trunk, and their own data stays in their own home. The cabinet's 1000 VA is in the load calculation
(section 3.7).

## 5. Summary

### 5.1 The trunk for one cell

| Line | Carries | Design flow or load, how sized | Size | OD with insulation or jacket | Sources |
|---|---|---|---|---|---|
| Cold water, multipurpose | drinking water, and the house's sprinklers | 48 to 55 L/min fixtures (P2903.6); 98 L/min for two 13D heads, not added together (P2904.6); at most 2.44 m/s | 1 1/4 in Type L copper | 34.9 mm, **52.9 mm** with 9 mm AF-EVO-1 | S16, S18, S21, S25 |
| Hot water | none | heated in the house (judgement) | none | none | S16 |
| Drain stack | toilet, shower, basin, sink, washer | 9 d.f.u. against a 3 in stack's 48 | 3 in (DN80) PVC sch 40 | **88.9 mm** | S16 |
| Vent | air to the drain stack | half the drain, one size up past 40 ft | 2 in PVC sch 40 | **60.3 mm** | S16 |
| Urine | diverted urine | "50 mm is sufficient for steep slopes" | 2 in PVC (DN50 class) | **60.3 mm** | S24 |
| Fire (mist option) | 1 head, 8 L/min at 1.5 bar | carried in a 1 in domestic line (63 L/min at 1.97 m/s) | 1 in Type L | 28.6 mm, 45.6 mm insulated | S23 |
| Air supply | clean air from life support | 47 m3/h (ASHRAE 62.2) at most 600 FPM | 100 mm duct | **about 100 mm** | S27 |
| Air return | the house's stale air | the same | 100 mm duct | **about 100 mm** | S27 |
| O2 | oxygen make-up | 0.62 g/min a person; NFPA 99's DN15 floor | 1/2 in nominal copper | **15.9 mm** | S19 |
| N2 | nitrogen make-up | leakage; DN15 floor | 1/2 in nominal copper | **15.9 mm** | S19 |
| Coolant supply | water, 40 kW at 10 K | 0.96 L/s at most 1.22 m/s (ASHRAE via Caleffi) | 1 1/4 in Type L | **60.9 mm** with 13 mm AF-EVO-2 (46.2 mm for 15 kW on 3/4 in) | S25, S26 |
| Coolant return | the same | the same | 1 1/4 in Type L | **60.9 mm** | S25, S26 |
| Power | 400 V three-phase | 58 to 66 kVA (220.82 + makers + lift); service 100 A | 25 mm2 4-core XLPE/SWA, 124 A clipped | **28 mm** (31 mm 5-core) | S20, S29, S30 |
| Data | the ship's network | 12 fibres, 2 in use | Corning MIC riser 12F, G.657.B3 | **6.1 mm** | S31 |
| (Cat 6A, comparison) | 10 Gb/s copper | needs 300 mm from parallel power | Belden 10GXS24 | 6.99 mm | S32 |

The riser is 800 x 500 mm clear inside and about 1.0 x 0.7 m outside, with a full-width access door
(judgement; section 3.9).

### 5.2 The core footprint, in metres

| Piece | Inside | Outside (judgement walls) | Area |
|---|---|---|---|
| Lift shaft, 1600 kg | 2.26 x 2.785 | about 2.56 x 3.09 | 7.9 m2 |
| Spiral stair, 1.524 m | a 1.6 x 1.6 well | 1.6 x 1.6 | 2.6 m2 |
| Trunk | 0.8 x 0.5 | about 1.0 x 0.7, set in its 1 x 1 m square | 1.0 m2 |
| **One block (shaft beside a column of spiral and trunk)** | | **about 4.2 x 3.1** | **12.8 m2** |

```
 +---------------------+-------------+
 |                     |  spiral     |
 |  lift shaft         |  1.6 x 1.6  |
 |  2.26 x 2.785       +-------------+
 |  inside             |  trunk      |
 |  (about 2.56 x 3.09 |  1.0 x 0.7  |
 |  with walls)        |  + its door |
 +---- door 1300 ------+-------------+
   about 4.2 m wide x 3.1 m deep
```

**The other stairs** make the core (derived):
- about 4.5 x 6.2 m with a full-length IRC switchback;
- 4.39 x 4.91 m with the stair wrapped round the shaft;
- about 4.5 x 3.1 m with the squeezed switchback that lands every 5 risers.

**Proposed placement (judgement).** 12.8 m2 is 32% of the 40 m2 house, and the lift carries pallets
and stretchers to the plot as well as to the house.
- **The shaft stands just outside the house wall**, its top door opening onto the yard by the front
  door.
- Inside the house stay only the trunk (square A, 1 m2) and the spiral (square C, 4 m2), as
  minimum-home 5.1 already draws them.
- The shaft's head stands about 3.65 m above the yard (section 1.3).
- One core to each 21 x 34 m plot gives the operator's "nice neat grid" of lifts, 21 m by 34 m apart
  wherever plots repeat (derived).

## What could not be verified

- **The riser's maintenance clearances.** No riser-design guide could be read (section 3.9). The NIA
  table exists, but its values were only seen as an image.
- **ISO 4190-1:2010's dimension tables.** The 1990 sample was read; it is superseded.
- **Current editions.** For ASME A17.1, NFPA 13D and NFPA 99, only the 2004, 2010 and 2005 editions
  on archive.org were read. Current IBC and IRC text was read only through Seattle's and
  Washington's adoptions and the SMA guide, because ICC and UpCodes refuse scripted reads.
- **The lift motor's real rating, and lift standby power.** KONE's guide gives neither.
- **Copper tube above 1 1/4 in.** copper.org returns 403 to scripted requests. This matters if the
  fire line or the coolant must step up to 1 1/2 in.
- **The UPS's runtime chart**, and the server's and switch's weights.
- **Shaft wall thicknesses and the 1-hour wall build-up.** Every "outside" figure assumes walls of
  100 to 150 mm (judgement).
- **EN 81-41:2024's travel limit.** The publisher's page states none.

## Sources

Read 2026-12-15 unless stated otherwise.

- **S1.** CEN, EN 81-70:2021, *Safety rules for the construction and installation of lifts. Particular
  applications for passenger and goods passenger lift. Part 70: Accessibility to lifts for persons
  including persons with disability*, Table 3, read in the free preview of SIST EN 81-70:2021 (iTeh
  Standards), 2021.
  https://cdn.standards.iteh.ai/samples/66363/b93b4feca2d74c2897c9447ff583eeef/SIST-EN-81-70-2021.pdf
- **S2.** KONE UK, "EN 81-70 compliant solutions", web page, no date shown.
  https://kone.co.uk/tools-downloads/codes-and-standards/en81-70-compliant-solutions
- **S3.** ISO 4190-1:1990, *Lift (US: Elevator) installation. Part 1*, free sample (iTeh Standards),
  1990 (superseded by ISO 4190-1:2010).
  https://cdn.standards.iteh.ai/samples/9963/25ec63a953e841c6b097e3af63aa2854/ISO-4190-1-1990.pdf
- **S4.** Washington State, WAC 51-50-30020 (IBC 2021 section 3002 as adopted), effective 3/16/24.
  https://lawfilesext.leg.wa.gov/Law/WAC/WAC%20%2051%20%20TITLE/WAC%20%2051%20-%2050%20%20CHAPTER/WAC%20%2051%20-%2050%20-30020.htm
- **S5.** TK Elevator, "Stretcher and fire service elevators" cut sheet, ©2021.
  https://www.tkelevator.com/media/usa_canada/downloads_1/stretcher-and-fire-service-elevators-cutsheet.pdf
- **S6.** ASME A17.1-2004, *Safety Code for Elevators and Escalators* (sections 2.8, 5.2.1.16, 5.3),
  public-law copy on archive.org. https://archive.org/details/gov.law.asme.a17.1.2004
- **S7.** BSI, BS EN 81-41:2024 product page (vertical lifting platforms for persons with impaired
  mobility), published 31 December 2024.
  https://knowledge.bsigroup.com/products/safety-rules-for-the-construction-and-installation-of-lifts-special-lifts-for-the-transport-of-persons-and-goods-vertical-lifting-platforms-intended-for-use-by-persons-with-impaired-mobility-1
- **S8.** KONE, *KONE MonoSpace 700 planning guide: shaft dimensions and options 1.0-3.0 m/s;
  320-2500 kg*, "Compliant with EN81-20 code", no date shown.
  https://kone.se/Images/planning-guide-kone-elevator-monospace-700_tcm27-17969.pdf
- **S10.** R. Peters, "Improvements to the Up Peak Round Trip Time Calculation", *International
  Journal of Elevator Engineering* Vol 3 No 1 (2000); web version © Peters Research 2009.
  https://download.peters-research.com/library/Improvements_to_the_Up_Peak_Round_Trip_Time_Calculation.pdf
- **S11.** Electrical and Mechanical Services Department, Hong Kong, *Code of Practice for Energy
  Efficiency of Building Services Installation*, 2021 edition (BEC 2021), Table 8.4.1a.
  https://www.emsd.gov.hk/beeo/en/pee/BEC_2021.pdf
- **S12.** Toyota Material Handling (BT), *LHM230 hand pallet truck* datasheet, via Johnston
  Equipment, no date shown.
  https://www.johnstonequipment.com/-/media/dealers/johnston-equipment/literature/bt-lhm230-300.pdf
- **S13.** City of Seattle, *2021 Seattle Building Code*, chapter 10 (IBC 2021 with Seattle and
  Washington amendments).
  https://www.seattle.gov/documents/Departments/SDCI/Codes/SeattleBuildingCode/2021SBCChapter10.pdf
- **S14.** Stairway Manufacturers' Association, *Visual Interpretation of the 2021 International
  Residential Code* (stairs), © 2023, reproducing ICC text with permission; hosted by Viewrail.
  https://www.viewrail.com/wp-content/uploads/2025/04/2021-International-Residential-Code-Visual-Interpretation.pdf
- **S15.** Mylen Stairs, "Building Code Specifications" sheet, no date shown; hosted by Home Depot.
  https://images.thdstatic.com/catalog/pdfImages/0c/0c4a46ae-f27d-461e-9004-38cd4b7d9834.pdf
- **S16.** ICC, *International Residential Code 2012* (R311, P2903, P2904, P3004, P3005, P3113,
  P3114), public-law copy on archive.org. https://archive.org/details/gov.law.icc.irc.2012
- **S17.** ICC, *International Building Code 2012* (713.4, 3002.1, 3002.4), public-law copy on
  archive.org. https://archive.org/details/gov.law.icc.ibc.2012
- **S18.** NFPA 13D, 2010 edition (6.1.2, 6.1.3, 8.1.1.1), public-law copy on archive.org.
  https://archive.org/details/gov.law.nfpa.13D.2010
- **S19.** NFPA 99, 2005 edition (5.1.10.10.1), public-law copy on archive.org.
  https://archive.org/details/gov.law.nfpa.99.2005
- **S20.** NFPA 70, *National Electrical Code* 2017 (230.79, 220.82), public-law copy on archive.org.
  https://archive.org/details/gov.law.nfpa.nec.2017
- **S21.** Tyco, TFP400, *Series LFII Residential 4.9 K-factor Pendent Sprinklers*, TY2234, September
  2019, via QRFS. https://www.qrfs.com/content/attachments/Datasheet_Tyco_T2234_2019_September.pdf
- **S22.** Home Fire Sprinkler Coalition, "Understanding Home Fire Sprinklers: NFPA 13D".
  https://homefiresprinkler.org/?p=4905
- **S23.** Plumis, FAQ "BS 8458 Clause 6.8.4 Mains Water Supplies for Watermist".
  https://plumis.co.uk/faqs/approvers/automist-water-mains-supplies-BS8458
- **S24.** SSWM (Eawag and seecon, adapted from Tilley et al. 2014), factsheet "Urine diversion flush
  toilet", 12 May 2019. https://sswm.info/factsheet/urine-diversion-flush-toilet
- **S25.** Armacell, *AF/ArmaFlex Evo* technical brochure (tube walls AF-EVO-1 to 4 by pipe
  diameter), hosted by Steelsoft.
  https://steelsoft.rs/wp-content/uploads/2024/10/TDS_Brochure_AF_ArmaFlex_Evo_EN.pdf
- **S26.** Caleffi, *idronics* 16, © 2015.
  https://www.caleffi.com/sites/default/files/media/file/idronics_16_na.pdf
- **S27.** US DOE Building America Solution Center (PNNL), "Compact Air Distribution", citing ACCA
  Manual D Table A1-1. https://basc.pnnl.gov/resource-guides/compact-air-distribution
- **S28.** PM Engineer, "Sizing medical gas piping", 5 April 2004.
  https://www.pmmag.com/articles/105796-sizing-medical-gas-piping
- **S29.** BS 7671:2018 Tables 4E4A and 4E4B, as reproduced by Eland Cables.
  https://elandcables.com/media/cnwh0k2l/table-4e4a-and-4e4b.pdf
- **S30.** Prysmian, BS 5467 1 kV XLPE/SWA/PVC datasheet (code GB00_BS54671KV_20261215).
  https://datasheet.prysmian.com/pdf/datasheet/en-GB/312418
- **S31.** Corning, "MIC® Tight-Buffered Cable, Riser 12 F, ClearCurve® Single-mode (OS2)",
  012U81-33131-24.
  https://ecatalog.corning.com/optical-communications/US/en/Products/Fiber-Optic-Cables/Tight-Buffered/MIC%C2%AE-Tight-Buffered-Cable%2C-Riser/p/012U81-33131-24
- **S32.** Belden, 10GXS24 Cat 6A U/UTP technical data, revision 0.274, 11-06-2026.
  https://catalog.belden.com/techdata/EN/10GXS24_techdata.pdf
- **S33.** Supermicro, SuperServer 5019D-FN8TP product page.
  https://www.supermicro.com/en/products/system/1u/5019/sys-5019d-fn8tp.php
- **S34.** MikroTik, CRS309-1G-8S+IN product page. https://mikrotik.com/product/crs309_1g_8s_in
- **S35.** Schneider Electric (APC), Smart-UPS SMTL1000RMI2UC product datasheet, dated Mar 8, 2023;
  copy hosted by Mayflex.
  https://media.mayflex.com/downloads/SAPC001/Smart-UPS_SMTL1000RMI2UC%20Datasheet.pdf
- **S36.** Synology, RS422+ specifications. https://www.synology.com/en-global/products/RS422+#specs
- **S37.** Schneider Electric (APC), NetShelter 9U wall-mount rack AR109 product datasheet, dated
  Nov 30, 2022; copy hosted by Bechtle.
  https://media.bechtle.com/asrc/180712/1c4b3d4ee288fc9434f5175bf56070570/c3/-/57633358dd7c47f58ae3234aee2e8720/apc-netshelter-wx-9u-400mm-flat-adatlap-1
- **S38.** Wikipedia, "19-inch rack", last edited 12 October 2026, citing EIA-310-D (September 1992).
  https://en.wikipedia.org/wiki/19-inch_rack
- **S39.** This repo: `docs/reference/findings/2026-11-01-pipe-and-cable-routing-rules.md`,
  findings 20, 27, 28, 29, 30, 31 and 32 (each with its own primary source and date).
- **S40.** This repo:
  - `docs/design/minimum-home.md`, sections 5, 5.1, 6.1 and 12;
  - `docs/design/closed-loop-test.md`;
  - `data/piping/pipe_materials.ron` (tube and pipe ODs and bores);
  - `data/closed_loop/person.ron` (oxygen use, metabolic heat);
  - `docs/reference/research/2026-12-15-underside-height-and-deck/README.md` (the 18 m rise).
- **S41.** National Insulation Association, *Mechanical Insulation Design Guide*, installation page
  (negative: no space-requirements values on it).
  https://insulation.org/training-tools/designguide/installation/

S9 is not used: the KONE MonoSpace 500 guide was read, but none of its figures are cited.

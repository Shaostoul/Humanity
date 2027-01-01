# Ship life support: the home's air and the garden's water as closed loops

Written 2026-09-26 (built the same day). The operator's direction, 2026-09-27:
"We should focus on the space ship first but, we do need to get farming working
on the planet too. I imagine the spaceship gardens are a great way to figure out
all the physics, like the gasses, liquids, etc. to properly account for things."
The player's home is a station (`data/stations/home.ron`), so this rung makes
its air and water real closed loops around the garden.

**Checked against the code 2026-12-11:** the day record's path is
`crates/humanity-ship/src/machines/day_energy.rs` (it was cited in the systems crate), and section
8's "fleet ledger (not built)" now says which half was built on 2026-10-04. How the machines load
and run: [home-machines.md](home-machines.md).

**Checked against the code 2026-12-19 (BUG-549, BUG-567):** the shipped homes' balance tests are
in `src/engine/crossing_tests/farming_life_support.rs` (they left the systems crate's tests to build
the home the way the engine does): `the_shipped_homes_hold_their_air_and_return_their_water`
measures the acre's two households, home.ron and home_solo.ron, in the frozen two-storey ship, and
`the_cell_home_holds_every_air_and_returns_its_water` the home that ships, the one-person homestead
(`data/machines/home_cell.ron`), on p1 of the generated world ship. Until that day the cell home
placed no air handler, so its own air rose from 42% humidity to 100% in about 25 days; it now
places six (section 11). The air machines' controller lands each air on its setpoint over a slice
(section 2, the air handler).

Where things live:

| What | File |
|---|---|
| Every number, its source, a quotation and the date read | `data/life_support.ron` |
| The physics: gases, the exact balance, the machines' controllers, the home's own air | `crates/humanity-systems/src/life_support.rs` |
| Each grow room's and tent's air, stepped with the home's | `crates/humanity-systems/src/farming/humidity.rs` (`step_rooms`) |
| The crops' gas exchange and the irrigation's kept water | `crates/humanity-systems/src/farming/mod.rs` (the crop loop) |
| The boundary test and the modes | `crates/humanity-systems/src/farming/life_support_tests.rs` |
| The shipped homes' balance, built as the engine builds a home | `src/engine/crossing_tests/farming_life_support.rs` |
| The machines | `air_handler` and `air_recycler` (now the CO2 scrubber) in `data/machines/home.ron`, `home_solo.ron` and the one-person homestead's `home_cell.ron` (its six air handlers since 2026-12-19, BUG-549) |
| The mushrooms' air (2026-09-27): what stale air costs them, what each fungus breathes, the CO2 fans' controller | `data/garden/humidity.ron` (STALE AIR, THE FUNGI'S BREATH, THE CO2 FANS); `tent_co2_fan` and `room_co2_fan` in both home files |
| What the power meter charges a day (2026-09-27; measured since 2026-10-22) | `MachineHome::day_draw` in `crates/humanity-ship/src/machines.rs`: what each machine drew over its last game day (`crates/humanity-ship/src/machines/day_energy.rs`), else its data's estimate (`MachineDef::average_load_watts`, `average_watts` on the air machines in both home files) |
| What it credits a day, and the backstop apart (2026-09-27) | `MachineDef::average_supply_watts` and `backstop_watts` in `crates/humanity-ship/src/machines.rs`; the solar panel's `average_watts`, the wind turbine's day-average `watts` and the generator in both home files (section 7) |
| Who the electrical sim feeds first on a short island (2026-09-27) | `crates/humanity-systems/src/electrical.rs` |
| The ship's reactor, its feed taps and the per-home supply ledger (2026-09-27) | `data/ship_power.ron`, `crates/humanity-systems/src/ship_power.rs` (section 8) |

## 1. What was wrong before

- The home's air was held at 40% humidity forever. Everything the greenhouse's
  crops breathed out (about 541 L a day in the family home), the mushroom tents
  vented and the humidifiers made went into it and vanished.
- A 25 W "air recycler" made oxygen and scrubbed carbon dioxide, and occupancy
  drained 0.012 percentage points of oxygen a second for three people, so a
  power cut suffocated the household in minutes. Real people use about 2 kg of
  oxygen a day out of the several tonnes a sealed home holds.
- The irrigation billed the tanks per real day for water the air received per
  game day (BUG-092 item 7).
- The tanks kept their level in an f32. At 8,000 L its step is about 0.0005 L,
  and at 60 frames a second any net flow under about 0.9 L/min rounded to
  nothing every frame: a household tap's 0.17 L/min never left the cistern.

## 2. The model

**The airs.** Each grow room (a room a grow machine stands in) keeps its own
air; each mushroom rack's fruiting tent keeps its own inside its room; the rest
of the sealed home is the home's own air (`HomeAirState`, saved in
`SoilMemory`). Each holds water vapour and carbon dioxide as grams per cubic
metre, and the home's air holds oxygen too. Nitrogen is the rest.

**The balance** of one gas in one air, per hour: `dx/dt = s - SUM k_j (x - u_j)`.
The sources `s` are the crops, the people, the mushrooms and the humidifiers.
Each sink pulls toward a level `u_j` at a rate `k_j`: the air it exchanges with
(its leakage and fans), an air handler's coil (the vapour air leaving it holds),
a scrubber (zero), the leak overboard (zero). `life_support::relax` solves it
exactly over any slice, holding it under saturation (what goes over condenses on
the walls, counted) and above zero, and reports what each sink took, so the
air's water ledger closes to the gram. A catch-up is cut into slices of at most
a quarter of a game hour, because a crop's uptake follows its air's carbon
dioxide.

**People** breathe in proportion to the food they burn: Hanford 2004's crew
member (0.835 kg of oxygen in, 0.998 kg of carbon dioxide and 2.277 kg of water
out a day at 11.82 MJ) scaled to the household's Food loop (`food_demand_kcal`).
This is `data/home_outline.json`'s method, and at its 2,600 kcal it returns its
0.77 and 0.92 kg.

**Crops** take up carbon dioxide and give out oxygen through the pores they
breathe water out of, so the model ties them to that water: NASA's measured
grams per litre (BVAD 2022 Table 4-91; lettuce 5.1 g of CO2 a litre, wheat 6.5,
potato 11.3, tomato 13.1), in their lit hours at their light rate and their
health, the two things their growth follows. The rates were measured at 1,000
to 1,200 ppm; in thinner air a crop takes up less by Kimball's 33% per doubling
read as a logarithmic law (69% of the reference at 400 ppm, zero near 40 ppm).
Their tissue keeps water on top of what they breathe out (BVAD 2022 Table 4-90:
wheat 2.3%, lettuce 6.3%, tomato 10.0%), which the irrigation now draws.

**Mushrooms** breathe out their tent substrate's 1.09 g of carbon dioxide per kg
an hour (Pavlik 2020, already in `humidity.ron`) and take in oxygen for it at a
respiratory quotient of 1. Since 2026-09-27 only what is planted breathes, each
species at its own rate per "plant": an oyster or shiitake block 2.472 g an hour
(Pavlik's rate on a 5 lb block; the shiitake's is a game choice, no measured
rate was found), a square foot of button mushroom bed 0.929 g (IASRI's 10 g/h/m2
for the first two flushes). A tent used to breathe for its whole ten-block load
as soon as one shelf was planted.

**Stale air** (2026-09-27): a fruiting fungus in air past its CO2 limit grows
long stems and small caps and gives less (Cornell Small Farms; IASRI). The
model caps its health, the way it caps a fungus in dry air, at 100 x (1 -
severity x 0.267 x (ppm - limit) / 1000): Won 2010 measured the oyster's genus
at 102.4 g a bottle at 1,000 ppm and 75.1 at 2,000, a 26.7% loss. The limit is
1,000 ppm (Lin 2022, and Won's best), 1,500 for the button mushroom (IASRI).
The severity is the garden's Off / Gentle / Realistic setting (0, 0.5, 1), the
mode the pests, diseases and weeds follow. The sources disagree on where the
harm starts (Jang 2003 found a Korean bottle strain's best form at 0.3%); the
model takes the cautious end.

**The CO2 fans** (2026-09-27) are what growers do about stale air: an exhaust or
inline fan switched by a CO2 controller (the AC Infinity CO2 controller, sold by
mushroom suppliers for fruiting tents). Each rack's tent has an AC Infinity
CLOUDLINE S4 (226 CFM = 384 m3/h, 28 W) switched at 900 ppm, and each mushroom
room a CLOUDLINE S6 (425 CFM = 722 m3/h, 70 W) at 600 ppm. A CO2 fan is on for
the share of the time that lands its air on its setpoint (`co2_fan_duty`,
solved exactly through `relax`), and draws its watts for that share. Judged once
a slice like the humidity fans, the 384 m3/h fan changed a 1.73 m3 tent's air
two hundred times an hour and flushed it to its room's air, humidity and all.

**The air handler** is a Carrier 42CT size 14 ducted fan coil (1,842 m3/h at 50
Pa, 325 W), its coil on the station's cooling loop, the air leaving at the ISS
condensing heat exchanger's 5.9 C dew point (NASA ICES-2017-241). Pairing the
catalogue's fan with the ISS coil is a stated game choice: the catalogue's own
coil on 7 C water leaves its air at an 11.9 C dew point, too warm to dry a 20 C
home below about 60%. Its controller holds its air at 75% in a grow room (BVAD
2022's "about 75%" for plants) and 50% in the home's own air (the top of the
EPA's ideal 30 to 50%). Over a slice it runs at the one steady share that lands
its air on the setpoint (`life_support::pull_share`, solved exactly through
`relax`, as the CO2 fans' `co2_fan_duty`), flat out only when even that cannot
bring the air down; at the setpoint, the share whose balance settles on it. A
real humidistat cycles the fan about its setpoint, which over a slice is that
share. Until 2026-12-19 (BUG-567) it ran flat out for the whole slice whenever
its air started above the setpoint: two handlers in the one-person homestead's
245 m3 tropical greenhouse dried it from 82% to 57% in one 0.12 h slice, idled
the next while it climbed back to 82%, and never held 75%. Its draw follows the catalogue's three speeds, cycling
on Low below them (permanent split capacitor motors do not follow the fan laws).
Its condensate goes back to the cistern through its plumbing island.

**The CO2 scrubber** is the ISS Carbon Dioxide Removal Assembly: 4.74 kg a day
at a 2 torr inlet (Peters 2017), 860 W average (Hanford 2004 Table 7.3.2),
venting overboard. It runs only above 2,636 ppm (0.267 kPa, BVAD 2022's coming
crew limit) and takes a fixed share of the carbon dioxide in the air it draws. Its
controller is the air handler's (`pull_share`): over a slice, the share that lands
its air on 2,636 ppm.

**Leakage**: BVAD 2022's 0.02 kg of air a day per module, each of the home's
rooms counted as one (23 in the acre, 0.46 kg a day).

**Modes** (the house rule for deep systems): Settings > Gameplay > Ship life
support. Since 2026-09-27 (section 8) Station-supplied, the default, ties every
home power island to the ship's reactor, which supplies whatever the home's own
generation and batteries do not, metered, so nothing browns out; Realistic
unties it and the home runs on what it makes and stores. The air machines draw
the same watts either way (they used to draw 0 W on the home's grid in
Station-supplied). The air, the water and the carbon are modelled identically
either way.

**On a short island** (2026-09-27, found by the review of v0.1377): every solar
island is short at night (no sun from 18:00 to 06:00, the wind 150 W, and the
batteries do not yet carry load). The electrical sim then fed its loads
priority 5 first, so the CO2 scrubber (priority 1, "shed last") was the first
thing off; and it shed every load drawing 0 W, so an idle air handler, or one
the station powers, went off at night and stayed off, because the air step only
drove a powered unit. Now the loads are fed priority 1 first, a load drawing
nothing is never shed, and every air machine writes its draw every step: a
powered one what its controller runs it at, a shed one what it would draw with
power, so the island sees its real request (a shed handler used to keep asking
for its 325 W spawn nameplate in the Station-supplied mode, 3.1 kW of phantom
load on the family grid).

**The static power meter** (the Construction page's Usage and Buildability
figures, `MachineHome::utility_meters` and `buildability_report`) charged every
consumer its full draw for 24 hours: each air handler 7.8 kWh a day in either
mode, the stove 28.8. Since 2026-09-27 it charges each machine what it takes
from the home's grid averaged over a day (`MachineDef::average_load_watts`): a
ship life support machine nothing in the Station-supplied mode and its measured
`average_watts` in the Realistic one; a controller-driven machine its measured
`average_watts` (the shipped-homes test holds each figure to the measured draw);
a work station its idle draw, with its working draw named in the summary instead
of charged for the day; a grow light its timer's 6 hours; every household machine
its sourced daily energy (the water heater, the washer and the freezer EIA's 2020
RECS averages for the household's size, the towers' pumps their maker's rating on
its indoor timer, the fish tanks' air pumps a 17 W HIBLOW HP-20 all day). The
supply side is honest the same way (2026-09-27, `MachineDef::average_supply_watts`):
a panel counts its PVWatts yield at the home's site less the batteries' round trip
(45.3 W averaged, 1.09 kWh a day), the wind turbine its average in the site's
measured wind (4.4 W), and the backstop generator nothing: the meter shows what it
can add while it runs, and the hours and fuel it would take to cover the day. The
Buildability energy balance charges what the Usage meter charges and warns when a
home balances only on the generator's fuel. The figures, sources and tests are in
section 7. Since 2026-10-22 those per-machine averages are only the first day's
estimate: the machines' power tick records what each placed machine really drew
(`crates/humanity-ship/src/machines/day_energy.rs`, moved there from the systems crate in the
crate split's rung 0; its tests stay in `crates/humanity-systems/src/day_energy_tests.rs`), and
once a machine has run a whole game day every
meter, card and the time away charge that day instead (`MachineHome::day_draw`), so
a room resized or a player's own room is charged what its machines really do. The
shipped-homes test checks both: each `average_watts` against the measured day, and
the record against the same day.

**Cost**: one pass over the airs per tick (a few dozen rooms and tents, a few
machines each, a few `exp()` each); gameplay state only, nothing drawn or
networked.

## 3. The boundary between the two clocks

When this rung was built the air ran on game hours and the tanks on the plumbing sim's real
minutes, and which was right was the operator's open question. **Settled 2026-09-27:** one game
clock drives both (closed by v0.1395.0, BUG-092 item 7; the decision and its words are in
[game-clock.md](game-clock.md)). The balance below holds on any one clock.

Every flow crosses as **litres a day on both sides, taken from one physical
state**: the irrigation draws what the crops breathe out plus what their tissue
keeps, plus the humidifiers' mist; each air handler hands back the litres a day
its coil condenses, as a producer on its plumbing island. Each side applies those
daily figures on its own clock. Because they are the same day's figures, a day's
water balances on the tank side exactly as it does on the air side:

    litres drawn for the garden = litres the air handlers return
                                  + litres the crops keep + litres lost

The clocks only decide how long a day lasts. The air's own store (the vapour it
holds, a few hundred litres at most) fills and empties on the air's clock; at
steady state it does neither. (Brief 6's proposed first increment, scaling a crop's water and air
with its growth speed, became unnecessary when the growth speed was deleted.)

`the_gardens_water_balances_across_the_two_clocks` proves it: a greenhouse of
lettuce in a sealed home settles, then over one game day the cistern moves by
exactly the litres that crossed; per day drawn 108.79 L = returned 102.39 +
kept 6.40 + lost 0.0001; the air ledger closes to the gram; and at twice the
game speed the same day moves the same litres.

## 4. The balances, per home

Measured by `the_shipped_homes_hold_their_air_and_return_their_water` over a
game day and night at full planting after a day to settle (the home's own air
at 50%; the 60% column from the ignored
`print_the_shipped_homes_with_the_home_at_60_percent`). Before this rung both
homes' loops treated the home's air as free. Re-measured 2026-09-27 with the
mushrooms' CO2 fans (section 7); a figure that moved shows what it was.

### Family home (three residents, 6,600 kcal)

| Water, litres a day | |
|---|---|
| Into the air: greenhouse crops / court towers | 541 / 106 |
| Into the air: tents breathed / humidified / household | 7 / 29 (was 6) / 5 |
| Condensed and returned: greenhouse (2 units) / court (1) / home (4) | 357 / 75 / 257 (was 234) |
| Total returned, of 689 put in | 689 (was 666; 0 on walls, 0.01 leaked) |
| Drawn by the irrigation | 780 (was 757) |
| of which the outdoor fields' (into the weather) / the crops' tissue | 57 / 40 |
| Garden's net draw on the tanks | 91 |

| Air, kg a day (measured day) | |
|---|---|
| Carbon dioxide out: people / mushroom tents | 2.33 / 3.56 |
| Carbon dioxide taken up by the crops | 4.99 (rising with the air's CO2; it settles near 675 ppm, measured, when uptake meets 5.9) |
| Oxygen given out by the crops / breathed in (people 1.95, tents 2.59) | 3.60 / 4.54 |
| Home air CO2 over the day | 443 to 509 ppm (scrubber idle) |
| Mushroom room / tents CO2 | 600 to 604 / 900 ppm (was about 1,005 / 1,570 to 1,640) |
| Air leaked overboard | 0.46 |

| Energy | Home at 50% | Home at 60% |
|---|---|---|
| Air handlers, average | 1,574 W, 37.8 kWh a day (was 1,496, 35.9) | 965 W, 23.2 kWh a day (was 924, 22.2) |
| Tent humidifiers | 122 W (was 26) | 89 W (was 14) |
| CO2 fans: the room's / the six tents' | 51 W / 10 W | 51 W / 10 W |
| Exhaust fan, CO2 scrubber | idle, idle | idle, idle |

### Solo home (one resident, 2,200 kcal)

| Water, litres a day | |
|---|---|
| Into the air: greenhouse crops / court towers | 199 / 43 |
| Into the air: tents breathed / humidified / resident | 2 / 8 (was 4) / 2 |
| Condensed and returned: greenhouse (1) / court (1) / home (3) | 15 / 12 / 227 (was 224) |
| Total returned, of 254 put in | 254 (was 250) |
| Drawn by the irrigation | 297 (was 293; fields 29, tissue 15) |
| Garden's net draw on the tanks | 43 |

| Air, kg a day | |
|---|---|
| Carbon dioxide out: resident / tents | 0.78 / 1.19 |
| Taken up by the crops | 1.85 at 395 to 423 ppm (settles near 465 ppm, measured) |
| Oxygen given out / breathed in | 1.33 / 1.51 |
| Mushroom room / tents CO2 | 580 to 600 / 900 ppm (was 585 / 1,180 to 1,200) |

| Energy | Home at 50% | Home at 60% |
|---|---|---|
| Air handlers, average | 1,005 W, 24.1 kWh a day (was 999, 24.0) | 461 W, 11.1 kWh a day (was 454, 10.9) |
| Tent humidifiers | 34 W (was 18) | 24 W (was 12) |
| CO2 fans: the room's / the two tents' | idle / 3 W | idle / 3 W |

## 5. What does not balance

- **Energy, both homes, by a lot, in both modes** (re-measured 2026-09-27 on
  the honest meter, section 7). The family home makes about 11.0 kWh a day and
  uses 24.0 Station-supplied and 61.8 Realistic; the solo home makes 4.45 and
  uses 8.6 and 32.8. Neither closes in either mode: about 12 and 4 more panels
  Station-supplied, 47 and 27 Realistic, on the year's average. The Realistic
  gap is the air handlers, about 38 kWh a day in the family home and 24 in the
  solo one (with the mushrooms' CO2 fans and the harder-working tent
  humidifiers). The cause is
  mostly one number: the greenhouse and the court leak 0.5 air changes an hour
  (an Earth greenhouse's, UGA B792) into the drier home air, about 215 L of
  water a day, and condensing a litre out of 50% air costs about 105 Wh of fan
  against 27 Wh out of the 75% greenhouse. The levers, each an operator's call:
  the home's air at 60% (measured above), a tighter bulkhead between the grow
  rooms and the home, EC-motor fan coils (the catalogue's EC option publishes no
  figures), a smaller greenhouse for one person. The Station-supplied mode is
  the other answer: the station's plant pays.
- **Oxygen, both homes, slightly.** The crops give out one molecule of oxygen
  per molecule of carbon dioxide they fix, but people burning fat and protein
  breathe in more oxygen than the carbon dioxide they breathe out (respiratory
  quotient 0.87), and the leak takes a little. Once the carbon settles the
  family home loses about 0.39 kg of oxygen a day and the solo home about 0.22,
  out of about 3,100 kg of oxygen in the home's own air (11,160 m3 since
  2026-10-21, section 9; it was quoted as 2,900): years before it matters, but not
  closed. An electrolyser would make it back for about 6.5 kWh per kg (2.5 and
  1.4 kWh a day); neither home carries one yet.
- **The mushroom tents' carbon dioxide.** FIXED on a game's first days
  (2026-09-27, section 7): a CO2 fan in each tent and one for the mushroom room
  hold every tent at 900 ppm and 90%, and stale air now costs a mushroom its
  crop. NOT fixed once the family home's air settles near 675 ppm: the tents'
  humidifiers cannot wet the air their fans must pull, and the tents fall to 71
  to 82% (section 7).
- **Climate.** The coils take the latent heat of every litre they condense,
  2.45 MJ a litre (FAO-56): about 19 kW in the family home and 7 kW in the solo
  home, on top of the sunlight the glass-roofed greenhouse absorbs. It goes to
  the station's radiators, which the game does not model; the rooms sit at a
  fixed 21 C and the home at 20 C.
- **Nitrogen.** The 0.46 kg of air a day that leaks carries about 0.35 kg of
  nitrogen, which a station has to bring in (raw chemistry inputs).

## 6. Found, and left alone

- The station has a well pump and rain catchment (`water_pump`, the cistern's
  rain port). Aboard, neither exists; which the home is, station or ground site,
  is the BUG-090 decision.
- The "outdoor" fields breathe into the weather: aboard, their room
  (`room-fields`) is inside the hull and their water should reach the home's
  air too.
- The family home's Wi-Fi router (0.6 RF, wired and powered) stunts the whole
  garden to death within minutes at full power; the balance test leaves RF
  emitters out.
- FIXED 2026-09-27: `data/home_outline.json`'s sealed air loop quoted a CO2
  sorbent bed at 0.6 kWh a day per person as "ISS CDRA magnitude" and trace
  contaminant control as "about 200 W = 0.2 kWh/day". From Hanford 2004 Table
  7.3.2 (read 2026-09-27; "Carbon Dioxide Removal Assembly 206" peak "1,487",
  operational average "860" W; "Trace Contaminant Control Subsystem 209" peak
  "250", average "180" W): the sorbent bed is 860 W x 24 h / four crew = 5.16
  kWh a crew member at 1.00 kg of CO2, 4.8 kWh at the outline's 0.922 kg (range
  4.0, the machine's 4.35 kWh per kg of capacity, to 5.2); the TCCS is 180 W x
  24 h = 4.3 kWh a day, one unit however few people share the air. The sealed
  total goes from 5.0 + 0.6 + 0.2 = 5.8 to 5.0 + 4.8 + 4.3 = 14.1 kWh a day, the
  sealed bare minimum from 9.8 kWh a day, 24 panels and 8 banks to 18.1, 45 and
  16 (December: (18.1 - 0.7) / 0.39 = 44.6 panels; five overcast days: 45 x 0.12
  + 0.7 = 6.1 kWh a day, a 60 kWh hole), the LED comparison from 12x to 7x (the
  plants' two jobs against the two machines, 69 / 9.8), and the sealed luxury
  tier no longer closes on its own array (63 panels, not 28). Each changed line
  in its balance and assumptions arrays says what it replaced;
  `data/self_sufficiency/cannot_close.ron` still holds (electrolysis alone is
  more than the 4.0 kWh bare minimum home).
- Trace contaminants (the TCCS) are not modelled.

## 7. 2026-09-27: the mushrooms' air, the meter and a short night

### The mushrooms' carbon dioxide, before and after

Measured by the shipped-homes test (full planting, a day to settle, then a day
and a night; the Realistic mode, which only changes who pays).

| | Family: before | Family: after | Solo: before | Solo: after |
|---|---|---|---|---|
| Tents' CO2, ppm | 1,568 to 1,639 | 900 | 1,180 to 1,203 | 900 |
| Tents' humidity | 90.0% | 90.0% | 90.0% | 90.0% |
| Mushroom room CO2, ppm | 1,005 | 600 to 604 | 585 | 580 to 600 |
| Home air CO2, ppm | 438 to 501 | 443 to 509 | 395 to 423 | 395 to 423 |
| CO2 fans (all), W | none | 60.6 (room 50.7, tents 9.9) | none | 3.1 (room idle) |
| Tent humidifiers, W | 26.5 | 122.2 | 17.5 | 33.8 |
| Tent humidifiers' water, L a day | 6.4 | 29.3 | 4.2 | 8.1 |
| Air handlers, W | 1,496 | 1,574 | 999 | 1,005 |
| Mushroom machines, kWh a day | 0.64 | 4.39 | 0.42 | 0.88 |

The fans cost more in humidifier power than in fan power: the fresh air they
pull through a tent is air its humidifier has to wet to 90%, and the room fan
pulls the room's air toward the home's drier 50%. The air handlers work a
little harder too, condensing that water back out of the home.

**Why 900 and 600.** The setpoints are game choices sized on the model's own
balance (`print_the_mushroom_co2_fans_at_other_setpoints`):

| Tents / room, ppm | Family: tents' humidity | Family: fans + humidifiers, W | Solo: tents' humidity | Solo: fans + humidifiers, W |
|---|---|---|---|---|
| 800 / 600 | 80.5 to 88.6% (humidifiers flat out) | 70.6 + 144.0 | 90.0% | 6.2 + 44.9 |
| 800 / 500 | 80.5 to 88.2% (flat out) | 86.0 + 144.0 | 90.0% | 19.0 + 45.2 |
| 900 / 600 (shipped) | 90.0% | 60.6 + 122.2 | 90.0% | 3.1 + 33.8 |
| 900 / 550 | 90.0% | 77.1 + 122.4 | 90.0% | 6.8 + 33.9 |
| 950 / 650 | 90.0% | 41.1 + 105.9 | 90.0% | 2.2 + 29.8 |

Cornell's growers keep oysters below 800 ppm, but at 800 the family home's
tents draw more air than their T3 humidifiers can wet and fall under the
oyster's 85%. 900 leaves 100 ppm under the 1,000 limit and holds 90%; 950 is
cheaper but leaves 50. Holding the room lower than 600 buys nothing at the
tents and runs its fan harder.

**What stale air costs.** `oysters_in_stale_air_lose_health_and_the_co2_fans_spare_them`:
six full racks with no CO2 fans put their tents at about 1,540 ppm, and the
oysters are held to about 86 health at the Realistic setting (93 at Gentle);
with the fans they keep 100.

### What does not balance: the family home once its air settles

A new game's home air starts at 400 ppm and the measured days above sit at 440
to 510. It does not stay there: the family home's crops only take up all the
carbon dioxide the home makes, 5.89 kg a day (the mushrooms 3.56 of it), near
675 ppm. Measured (`print_the_shipped_homes_with_the_home_air_at_its_settled_co2`):
started at 700 ppm its day ran 597 to 689 with the crops taking up 5.77 kg;
started at 800, 651 to 751 and 5.99. (This doc's first pass estimated 800 from
the law; the measurement puts it near 675.) There the mushroom room sits at
693 to 784 ppm with its fan flat out, the tents' fans hold 900 ppm only by
pulling so much of that air through that their humidifiers run flat out
(144 W), and the tents fall to 71 to 82% humidity, under the oyster's 85%
window: at the driest hour the humidity cap (Kim 2013's curve, `humidity.ron`
FUNGI) holds an oyster to about 91 health, so the family home's mushrooms lose
up to about 9% of their crop once its air settles, where the carbon dioxide
alone would have cost them nothing at 900 ppm. The solo home settles near 465
ppm and holds (tents 900 ppm and 90%).

The mushrooms are 60% of the family home's carbon dioxide and cannot fruit in
the air they enrich. The fixes are design calls: a home of its own for the
mushrooms' air (a small scrubber that hands their carbon dioxide to the
greenhouse, where the crops want it), fewer racks, bigger tent humidifiers
(the T7 is 1.3 L an hour at 100 W), or a greenhouse that takes up more.

### The static power meter

`the_static_meters_charge_what_the_machines_draw`. The family home's Usage
meter read 253.4 kWh a day in either mode, much of it the work stations'
nameplates (the stove 1.2 kW, the oven 2.2 kW) and the air handlers' (325 W
each) for 24 hours; the first pass took it to 79.2 Station-supplied and 117.0
Realistic. The household machines then got their sourced daily energy (EIA's
2020 RECS averages for the water heater, the washer and the freezer; Tower
Garden's pumps on the maker's indoor timer), which brought the demand to the
loops' own figures, and the rest of this subsection is the second half of the
same job, done the same day.

**The supply side** (`MachineDef::average_supply_watts`, `backstop_watts`). The
meter counted every generator's `watts` for 24 hours, the backstop genset
included, and every panel's 400 W for the sun-hours it was given with nothing
lost, so the family meter said it made 69.6 kWh a day, "fully self-sufficient",
against its own Energy loop's 15.1. Each source now counts what it makes at the
home's site (data/self_sufficiency/location.ron: Silverdale, WA), with the
quotation and the date read beside it in `data/machines/home.ron`:

- **A 400 W panel: 45.3 W averaged, 1.09 kWh a day, 0.51 in January.** NREL's
  PVWatts 8.5.0 (queried 2026-09-27, 47.645 N 122.695 W, fixed open rack, tilted
  40 degrees south, the default 14.08% losses, NSRDB tmy-2020): "ac_annual"
  440.68 kWh, less Tesla's Powerwall 2 "Round Trip Efficiency 90%" on all of it.
  It was 1.44 a day in the loops (a generic 4.5 sun-hours x 0.80) and 1.8 on the
  meter.
- **The wind turbine: 4.4 W averaged, 0.11 kWh a day, a 2.8% capacity factor.**
  A Primus AIR 40 (its manual: "Rated Power: 160 watts @ 28 mph (12.5 m/s)",
  "40 kWh/month @ 12 mph (5.5 m/s)", start-up 3.13 m/s) in the nearest measured
  wind, the Bremerton airport's 5.3 mph (2.37 m/s, WRCC 1996-2006), over the
  Rayleigh distribution AWEA 9.1-2009 rates small turbines by. The test
  recomputes it from those figures. It was 0.7 a day in the loops (an unsourced
  19%) and 3.6 on the meter. Its `watts` is the average, since the electrical sim
  has no wind model; its port keeps the 160 W that sizes the cable.
- **The backstop generator: not supply.** A Honda EU2200i class set, "Rated
  output" 1.8 kVA, a 3.6 L tank lasting "3.2hr @ rated load": 1.8 kWh for 1.125 L
  of fuel an hour. The meter shows it apart ("not counted: a backstop generator
  that can add 1.8 kW while it runs") with the hours and litres it would take to
  cover the day. The solo home's generator had no power role at all; it has this
  one now, with a 200 L drum and no refinery to fill it.

**The fish tanks' air pumps** (they had a 50 W stat and no power) are HIBLOW
HP-20s, 17 W for 20 L of air a minute at 9.8 kPa, the top of FAO 589's "5–8
litres of air per minute for each cubic metre of water" for the 2.56 m3 tank:
0.41 kWh a day each, all day, priority 1. And the Buildability energy balance
now charges what the Usage meter charges: it counted only machines with a power
role, 18.3 kWh a day in the family home against the meter's 24.0 (the towers'
pumps and the freezer carry their draw on their ports).

| kWh a day | Family: before | Family: after | Solo: before | Solo: after |
|---|---|---|---|---|
| Makes on its own (meter) | 69.6 (panels 18.0, wind 3.6, generator 48.0) | 11.0 (panels 10.9, wind 0.11) | 10.8 (panels 7.2, wind 3.6) | 4.45 (panels 4.35, wind 0.11) |
| The Energy loop's supply | 15.1 | 11.0 | 5.76 | 4.45 |
| In January (panels at 0.51) | | about 5.2 | | about 2.1 |
| Backstop, shown apart | counted as supply | 1.8 kW, 1.1 L an hour | none | 1.8 kW, 1.1 L an hour |
| Uses, Station-supplied | 22.8 | 24.0 | 8.2 | 8.6 |
| Uses, Realistic | 60.5 | 61.8 | 32.4 | 32.8 |
| Closes, Station-supplied | the meter said yes | no: 13.0 short, 12 more panels (37 for January), or the generator 7.2 h a day on 8.1 L | the meter said yes | no: 4.2 short, 4 more panels (13 for January), or the generator 2.3 h a day on 2.6 L |
| Closes, Realistic | the meter said yes | no: 50.8 short, 47 more panels; the generator all day leaves 7.6 short | no | no: 28.3 short, 27 more panels, or the generator 15.7 h a day on 17.7 L |

The "after" demand includes the fish tanks' air pumps (1.2 and 0.4 kWh a day).
Still not counted, because no data carries them: lighting, small appliances,
cooking in the solo home, and the fish tanks' water pumps (FAO sizes 25 to 50 W
for a 1,000 L unit).

**Found, not changed:**

- The live electrical sim still gives each panel its 400 W at noon on the game's
  twelve-hour sine, 7.6 peak-sun-hours, 3.1 kWh a day: 2.8 times the site's
  PVWatts yield. Making the live home as short of power as the meter now says
  would brown it out every day, and at night the batteries still do not carry
  load (`electrical.rs`: "Discharge tracks state; it does not yet prevent the
  shed above"), so with the wind now at its real 4.4 W every load over it is shed
  after sunset. Both are code changes, and the first is a play-feel call.
- The water heater's RECS figure (9.5 kWh a day for three people) is about twice
  the heat in the family home's own 110 L of hot water a day (4.6 kWh at a 35.8 C
  rise), and 3.9 for one person about two and a half times the 1.5 in 37 L: the
  rest is the tank's standby loss and a US household's larger draw.

### Tests (2026-09-27), each seen red on a deliberate break

In `crates/humanity-systems/src/farming/life_support_tests.rs`:
`the_air_handlers_keep_their_power_through_a_short_night` (red with the old
0 W shedding, and with only powered handlers writing their draw, in a grow
room's air step or in the home's),
`a_short_island_keeps_the_scrubber_before_an_optional_load` (red with the old
priority order), `a_tent_breathes_only_the_blocks_planted_at_each_species_rate`
(red charging the tent's whole load), `stale_air_costs_a_fruiting_mushroom_its_crop`
(red ignoring the mode), `oysters_in_stale_air_lose_health_and_the_co2_fans_spare_them`
(red leaving the CO2 cap out of the crop's ceiling),
`co2_fans_hold_the_tents_and_their_room_at_their_setpoints` (red leaving the
CO2 fans out of the exchange, and drawing a switched fan at the cube of its
share), `a_co2_controller_lands_its_air_on_the_setpoint`
(red with the once-a-slice band controller), and the shipped-homes test
extended (red with the tent fans moved out of the family home, and with the air
handler's `average_watts` at its nameplate). In `crates/humanity-systems/src/electrical.rs`:
`a_short_island_sheds_its_optional_loads_first` and
`a_load_drawing_nothing_is_never_shed`. In `crates/humanity-ship/src/machines.rs`:
`the_static_meters_charge_what_the_machines_draw` and
`every_shipped_mushroom_rack_has_a_wired_co2_fan`.

The meter's supply side, the fish tanks' pumps and the household's hot water
(2026-09-27), in `crates/humanity-ship/src/machines.rs`:
`the_meter_shows_a_backstop_apart_from_what_the_home_makes` (red counting a
fueled genset's `watts` for the day: the test home "made" 44.4 kWh a day),
`the_power_sources_make_their_sourced_daily_energy` (red with the solo
generator's power role removed, the family turbine back at 150 W, and the
backstop counted as supply), `the_household_hot_water_is_each_fixtures_measured_share`
(red with the family shower's hot feed back at 0.20 L/min, the solo washer
without its hot fill, and the family household tap back at 0.17 L/min), and
`the_household_machines_charge_their_sourced_daily_energy` extended (red with
the solo fish tank unpowered, the family loop's supply left at 15.1, the tower
timer note back at "15 min on / 15 off", and the energy balance counting only
machines with a power role). In `crates/humanity-systems/src/self_sufficiency.rs`:
`household_energy_supply_sums_kwh_per_day_components` now holds the component
table to the catalog (red with the table's panel left at 1.44).

## 8. 2026-09-27: the ship's reactor feeds the homes, metered

The operator's decision (PRIORITIES Blocked 3b), verbatim: "For now we can
base power budget on nuclear reactors and then players can build solar and
other means of producing electricity. We could track user resource usage but,
essentially provide unlimited (at least to start) then we could figure out how
to track a whole fleets worth of supplies because, that'll be important once
the MMORPG storyline begins once the game is ready for release in a couple
years."

**The reactor** (`data/ship_power.ron`): *since 2026-12-23* a helium-cooled reactor that turns its own gas
turbine, 302 MW net (Japan's GTHTR300 design at 950 C, 50.4% of its heat), after the operator's "Let's make sure
we go for the best reactors possible." How it was chosen, and that nobody has built one yet:
[mothership-master-plan.md](mothership-master-plan.md) 1.25. Still one for every 500 homes, 68 on the steel ship.

**Before that, 2026-09-27:** one KLT-40S-class plant, 35 MWe. The
class is a game choice: the only ship-mounted reactor plant that supplies a
town's grid today, the floating plant Akademik Lomonosov at Pevek. The figure
is TRADE PRESS, not a primary source: World Nuclear News, 16 January 2025,
"two KLT-40S reactors generating 35 MWe each" (read 2026-09-27). That is the
gross output: the IAEA/OKBM status report for the KLT-40S (read 2026-10-23
through a mirror, during the closed-loop review) gives "Power plant output, net
2x30 MW(e)", and a home draws what the plant delivers, so `data/ship_power.ron`
carried the net 30 MWe from 2026-10-23 to 2026-12-23. At the family home's 61.8 kWh a day
(2.6 kW) one reactor carries about 11,500 such homes, which is what
"effectively unlimited" means: no home comes near it. *Since 2026-12-22* the ship
has one for every 500 homes, the operator's rule of 2026-12-15, so 68 on the steel
ship, counted from the homes its generator gives it (`homes_a_reactor`,
`ship_power::ShipPlant`; [mothership-master-plan.md](mothership-master-plan.md) 1.24
has their weight, fuel and heat). Colony's Power card says how many.

**How the modes behave now.**

- *Station-supplied* (the default): every power island of the home carries a
  feed tap (`ship_power::ShipFeed`, spawned beside the home's machines). The
  electrical sim uses the island's own generation first, then its batteries,
  and the reactor supplies the rest, up to its whole output, so a fed island
  never sheds a load and its backstop generator never burns fuel. What the
  island makes past its loads and past what its batteries take goes back to
  the ship. Both are metered to the watt-hour on the game clock, in f64.
  *Since 2026-12-19* the feed also charges the batteries of an island whose
  own generation covers its loads, up to their charge limit, metered as drawn:
  a home's store for when the ship's power is cut (the cell home's pod battery,
  on the trunk's island with no load and no generator) charges from the ship's
  line. An island that is short still runs its batteries down first, and a
  battery that gave to a load is not charged from the ship in the same tick.
  (Until then the trunk's board was a 69,282 W generator that charged it and
  counted the ship's power twice; it is no generator now.)
- *Realistic*: the tie is off. The home runs on what it makes and stores,
  exactly as before: batteries carry the night, then loads are shed by
  priority.
- The air handlers and the CO2 scrubber draw their real watts in both modes
  (they drew 0 W on the home's grid in Station-supplied before); the mode
  decides only who supplies them.
- A planet build site is never fed: a Solar Panel built there gets the site's
  own island (`ship_power::site_island`, a number no home island uses), and
  the site's electric stations join it.

**Own generation.** The Solar Panel blueprint (`data/blueprints/basic.ron`,
from the Solar Panel item that `build_solar_panel` makes at the electronics
bench) is the first buildable generator: 400 W peak with the sun, the home
catalog panel's figure. Built aboard it joins the home's fed island and takes
its output off the reactor's draw one watt for one watt; built on a planet it
powers the site. Panels placed from the home catalog in the Construction
editor do the same.

**What the meter shows.**

- The Home page's Live power card: the reactor's watts now, the watts going
  back, and the home's metered totals, kWh drawn and returned; in Realistic a
  line saying the home runs on its own.
- The HUD power line adds "reactor N W", and a covered deficit is not red.
- The Usage meter (Construction page, `UtilityMeter::reactor` and
  `returned`): in Station-supplied, what the reactor supplies a day on the
  day's average, the home grid's use past what it makes plus ship life
  support. Family: 50.8 kWh a day (13.0 to the grid, 37.8 to life support, on
  section 7's figures); solo: about 28.4. In Realistic it says the mode
  imports nothing.
- Time away: the machines run on the reactor, and the time away's draw is
  metered on the meter's day averages (`crafting::away::meter_away_reactor`).

**The ledger** (`ship_power::ShipSupplyLedger`, saved as WorldSave
`ship_supply`): home id, then utility id (`Utility::id`: "power" in Wh
today), each a `{drawn, returned}` tally. Water and air are not drawn from a
ship supply in either mode yet (the home's tanks and air are its own closed
loops; the 0.46 kg a day of air leaked overboard is lost, not replaced), so
the ledger has no lines for them; when the ship supplies them they are two
more lines in the same map. One exception since 2026-10-20: a wood stove fed
from outside through its outside air kit (`CombustionAir::Outside`, the
shipped stove; docs/reference/findings/2026-10-20-stove-combustion-air.md)
burns the ship's air beyond the home, not the home's, and the oxygen it burns
is metered on an "oxygen" line in kilograms (`ship_power::OXYGEN`), in both
modes, since the modes decide who powers the home and the ship's air is the
ship's in either. It counts oxygen, not air: the ship's air has no model, so
the nitrogen and excess air the fire pulls through, and where its flue's
exhaust goes aboard, are not counted.

**The fleet ledger: half built (checked 2026-12-11).** Built 2026-10-04: the
relay's per-player fleet ledger (`src/relay/storage/fleet_ledger.rs`, kinds in
`data/ship/fleet_ledger.ron`, shown at Inventory > The fleet). While the player
is in a server's shared world the game sends what its home drew from and
returned to the reactor once a minute (`game_fleet_power`, `src/engine/fleet.rs`),
written as `power_drawn` and `power_returned` lines. What follows below is still
not built: one fleet record summed across homes, the reactor shared among homes,
and water and air metered.

**Next, as written 2026-09-27: the fleet ledger.** The operator's "track a whole fleets
worth of supplies" is the same ledger summed across homes
(`ShipSupplyLedger::fleet_total` already does the sum). What it needs, when
the MMORPG storyline begins: every home's ledger rows reaching one fleet
record (per ship first, federated later, the open question in
`grid-hierarchy.md`); the reactor's output shared among the homes it feeds
rather than offered whole to each; what homes return credited to the fleet;
and the ship's water and air supplies metered the same way. The ledger's
shape is fixed for that now so none of it changes the per-home record.

**Tests** (`crates/humanity-systems/src/ship_power_tests.rs`), each seen red:
`a_fed_home_never_sheds_and_is_metered_to_the_watt_hour` (red with the feed
left out of the island's supply), `realistic_mode_runs_on_its_own_generation_and_batteries`
(red with the feed ignoring the mode), `own_solar_offsets_reactor_draw_one_for_one`
(red with the feed left out, and with the blueprint's `generates` dropped),
`a_planet_site_is_not_fed_by_the_ships_reactor` (red with the site's island
numbered 0, the home's). In `life_support_tests.rs`,
`the_air_handlers_keep_their_power_through_a_short_night` now runs on the
reactor (red with the feed left out) and
`station_supplied_life_support_changes_only_who_pays` holds the same draw in
both modes.

## 9. 2026-10-21: the greenhouse's real air

The balances in sections 4 and 7 were measured on rooms the test built from the home's
ZONES. The running game never reads a zone for air: it publishes the rooms its flood fill
finds (`RoomTypeRegistry::room_bounds`, then `humidity::publish_room_bounds`, one pair of calls the
game and `the_shipped_homes_hold_their_air_and_return_their_water` now share). Since the
homestead's upper floor (ship homes increment 7) the greenhouse has no slab over it and rises
to the 6 m glass roof: 44.5 x 6 x 21 m inside its walls, 5,607 m3, where its storey-tall zone
said 2,970. Every other room is also a little smaller inside its walls than its zone (the
mushroom room 256.5 m3, not 300; the court 430.5). The home's own air, the sealed home less
its grow rooms, is 11,160 m3. Run on those rooms with the old leak, the greenhouse traded half
its whole box an hour with the house and the house's four air handlers held 52.6%, not 50%:
the state the upper floor plan had recorded as red was the one the game ran.

What changed, and why:

- **A grow room leaks through the walls it shares with the home's air, which are a storey
  tall** (`HumidityData::leak_air_changes_per_hour`, data/garden/humidity.ron, HOW THE AIR IS
  EXCHANGED). Above 3 m the greenhouse meets only the glass lids over the house and the hull,
  which hold none of the home's air, and leakage goes with the area of a boundary, not the
  volume behind it (England's Approved Document L, Volume 1, Appendix A: airtightness is "the
  air leakage rate per hour per m2 of envelope area"). So a room taller than `home_storey_m`
  leaks 0.5 air changes an hour of its lowest storey's air: 0.25 of the greenhouse's box, about
  1,400 m3 an hour, what its storey-tall wall with the house passed before it rose. No fifth
  air handler for the house and no vestibule were needed; both stay levers.
- **The home's leak counts the home's own rooms**, 30, not every room of the ship the engine
  publishes (48 with the Commons', the street's and the corridors'), which had made it 0.96 kg a
  day instead of 0.60.
- **The greenhouse's zone rises with its room** to 6.0 m in both copies of the homestead.

Re-measured (both homes at full planting, a day to settle and a day measured, the home at 50%):

| | Family home | Solo home |
|---|---|---|
| Greenhouse / home humidity | 75% / 50.0% | 75% / 50.0% |
| Condensed and returned: greenhouse / court / home, L a day | 367 / 79 / 242 (was 357 / 75 / 257) | 25 / 16 / 213 (was 15 / 12 / 227) |
| Total returned, of what was put in the air | 689 of 689 | 254 of 254 |
| Drawn by the irrigation / the garden's net draw | 780 / 91 | 297 / 43 |
| Water the grow rooms leak into the house's air | about 200 L a day (was about 215) | about 200 L a day (was about 215) |
| Home air CO2 over the day | 445 to 495 ppm (was 443 to 509) | 401 to 421 ppm (was 395 to 423) |
| CO2 taken up by the crops, of what is breathed out | 4.98 of 5.89 kg | 1.86 of 1.96 kg |
| Air leaked overboard | 0.60 kg (30 rooms) | 0.60 kg (30 rooms) |
| Air handlers at 50% | 1,536 W, 36.9 kWh a day (was 1,574, 37.8) | 961 W, 23.1 kWh a day (was 1,005, 24.1) |
| Air handlers at 60% | 950 W, 22.8 kWh a day (was 965, 23.2) | 450 W, 10.8 kWh a day (was 461, 11.1) |
| Tent humidifiers at 50% / 60% | 121 / 88 W | 34 / 25 W |
| CO2 fans: the room's / the tents' | 50 W, on 72% of the time (was 44 on 2026-10-20's zones) / 10 W | 1.6 W, on 2% (was idle) / 3 W |
| Mushroom room / tents CO2 | held at 600 / 900 ppm | held at 600 / 900 ppm |

The catalog's measured average draws followed (`average_watts`): the family air handler
219.4 W (was 224.8), the family room CO2 fan 50.4 (was 44.1), the solo air handler 192.3
(was 201.1), the solo room CO2 fan 1.6 (was 0). The family tent fan's and tent humidifier's
measured 1.65 and 20.1 W are within the test's tolerance of the 1.7 and 20.4 they carry, which
ship.ron shares, and were left. The Energy loops follow the meter: the family home 24.0 kWh a
day Station-supplied and 60.85 Realistic (was 23.8 and 61.6), the solo home 8.7 and 31.8 (was
8.6 and 32.8). Neither closes in either mode, as before.

The family home's air once its carbon dioxide settles, and the mushroom fans at other
setpoints, are re-measured by the ignored `print_the_shipped_homes_with_the_home_air_at_its_settled_co2`
(now started at 700 and 800 for the family home) and `print_the_mushroom_co2_fans_at_other_setpoints`;
the Air loops of data/machines/home.ron and home_solo.ron quote them. The family home's air
settles near 670 ppm (was 675): started at 700 its day ran 595 to 658 with the crops taking up
5.71 kg, started at 800 645 to 714 and 5.93, of the 5.89 breathed out. There the mushroom room
sits at 690 to 810 ppm with its fan flat out and the tents fall to 68 to 82% humidity (was 71
to 82%): the mushrooms still cannot fruit in the air they enrich, as section 7 found. The solo
home's settles near 465 ppm as before (started at 450: 430 to 452, 1.92 kg taken up) and its
tents still hold 90%. Holding the family mushroom room at 550 instead of 600 runs its fan all
but 0.3% of the time and the room still reaches 593 ppm.

## 10. 2026-11-21: re-measured on the household's own machines

A household's figures count only its own machines since 2026-11-21 (the operator's "Yes";
docs/design/ship-homes-and-logistics.md, "A household's figures count only its own machines"):
the Commons' rack, fish tank and towers in data/machines/ship.ron are the ship's. The homes'
Water and Air loops quote `the_shipped_homes_hold_their_air_and_return_their_water` and the
ignored `print_the_shipped_homes_with_the_home_air_at_its_settled_co2`
(src/engine/crossing_tests/farming_life_support.rs), and that measurement spawns only the home
zone's machines, so the Commons was never in it; the static power meter did count the Commons'
loads (the family Energy loop's 24.0 kWh a day Station-supplied is 21.8 for its own machines),
and the tent test in crates/humanity-systems (`the_shipped_homes_keep_every_racks_tent_in_range`)
stood the Commons' rack in the home's mushroom room, and now counts the household's six. Both
homes were re-measured the same day on their own machines (a day to settle and a day measured at
full planting, the home at 50%). The figures drifted a little since section 9 with other changes
to the home (among them, it now publishes 29 rooms of its own where it had 30), not with the
Commons:

| | Family home | Solo home |
|---|---|---|
| Rooms counted for the leak / air leaked overboard | 29 / 0.58 kg a day (was 30 / 0.60) | 29 / 0.58 kg a day (was 30 / 0.60) |
| Returned, of what was put in the air, L a day | 688 of 688 (was 689): crops 647, tents 7 breathed and 29 humidified, people 5 | 254 of 254: crops 242, tents 2 and 8, the resident 2 |
| Drawn by the irrigation / the garden's net draw | 780 / 91 | 297 / 43 |
| Home air CO2 over the day | 444 to 494 ppm (was 445 to 495) | 400 to 421 ppm (was 401 to 421) |
| CO2 taken up by the crops, of what is breathed out | 5.02 of 5.89 kg (was 4.98) | 1.87 of 1.96 kg (was 1.86) |
| Air handlers at 50% | 1,535 W, 36.9 kWh a day (was 1,536) | 961 W, 23.1 kWh a day |
| Tent humidifiers | 120 W (20.1 W a tent), 28.9 L a day | 34 W (17.0 W a tent), 8.2 L a day |
| CO2 fans: the room's / the tents' | 49.6 W, on 71% of the time / 9.9 W (was 50, 72% / 10) | 1.6 W / 3.3 W |

The settled air: the family home started at 700 ppm ran 592 to 656 with the crops taking up
5.76 kg, and at 800 ran 643 to 713 and 5.98, so it settles near 655 ppm (was 670: 595 to 658 and
5.71, 645 to 714 and 5.93). There the mushroom room still sits at 691 to 811 ppm with its fan
flat out and the tents at 68 to 82% humidity, under the oyster's 85%. The solo home started at
450 ran 429 to 451 with 1.94 kg taken up (was 430 to 452 and 1.92), its tents at 90%. The two
homes' Water and Air loops (data/machines/home.ron, home_solo.ron) carry these figures with their
source.

## 11. 2026-12-19: the one-person homestead's air (BUG-549, BUG-567)

The home that ships since 2026-12-18 is the one-person homestead on a cell of the generated ship
(`data/machines/home_cell.ron`), and until 2026-12-19 it placed no air handler: nothing took water
out of its air, which rose from 42% humidity to 100% in about 25 days, and mildew and gray mold
held the survival soak's lettuce at half speed (BUG-549). Each of its four greenhouses holds a
grow machine, so each keeps its own air (section 9), and the pod's workshop, which the mushroom
rack's tent makes a grow room, breathes the home's. Now it hangs six air handlers under its
ceilings: one in each greenhouse, two in the tropical one (its sixteen towers breathe out 236 L a
day, which one handler takes at 74% of its airflow just sown, too little room for a grown canopy),
and one over the living room for the home's own air.

`the_cell_home_holds_every_air_and_returns_its_water` measures it as section 10 measures the
acre's homes: the household's machines (the surface's and the pod's) on p1 of the world ship, every
bed and tower sown, a day to settle and a day measured. The figures are 2026-12-22's, since the home
stands open under the ring's roof (12.9) and its greenhouses have pitched ones: its garden, grass and coop are the ring's air, and its own is
the house and the four greenhouses.

| | One-person homestead |
|---|---|
| The house's own air | 365 m3 (`own_home_air_m3`), airing into the ring at 47 m3 an hour; nothing leaked overboard |
| Grow rooms, m3: humidity held | warm 720, temperate, cool and tropical 245 each, all at 75.0%; the pod's workshop 147, in the house's air: 54.0% over the day |
| The home's own air | 50.0% |
| Breathed into its air, L a day | 363.8: the tropical towers 236.0, the warm beds 64.9, the cool and temperate beds 30.0 each, the person 1.8, the mushroom tent 1.2 |
| Returned by the coils | 284.3 L a day of the 363.8 (at the day's end the tropical pair handing back 221.0 L a day, the warm one 20.8, the cool and the temperate 15.0 each, the house's the rest); none condensed on a wall |
| Gone into the ring's air | 79.5 L a day, through the greenhouses' glass and the house's airing; the ring's own condensers take it from there |
| Drawn by the irrigation / kept by the crops | 381.8 / 19.9 L a day |
| Air handlers | 329 W together over the day, 54.8 W a unit (`average_watts` in home_cell.ron); at the day's end the tropical pair at 36% of their airflow, the warm one at 7%, the cool and temperate at 5% |
| House air CO2 over the day | 747 to 787 ppm, 371 above the ring's 401: one person's breath in 47 m3 an hour. The crops took up 1.81 kg, the person and the tent breathed out 1.37 (the person about 0.78); oxygen 1.30 kg made, 1.08 used; the scrubber idle |

Until 2026-12-22 the whole plot was one sealed air of 7,640 m3, measured 2026-12-20: the coils returned
363.7 L a day, the handlers drew 595 W together (99.1 a unit), and the home's CO2 kept to 376 to 411 ppm,
because the garden's open beds breathed the same air as the person.

Since 2026-12-20 the figures count the household's own breath (BUG-568): the home's air takes it from
the household's Food loop (`food_demand_kcal`, section 2), and home_cell.ron's one person eats
2,200 kcal a day, so 1.8 L of water and about 0.78 kg of carbon dioxide go into the home's air.
Measured again that day; before it, without the person, the home's air held 302 to 354 ppm and the
handlers drew 589 W together. (These are the sealed plot's, before 2026-12-22.)

**The controller (BUG-567).** The tropical greenhouse first showed what the acre's larger
greenhouses never had: a handler strong for its room (two, 15 changes of its air an hour through
the coil) run flat out for a whole 0.12 h slice dried it from 82% to 57%, and the next slice,
below the hold band, idled while it climbed back to 82%, by turns every slice. The coils' litres,
set from the share at a slice's end, read 288.8 L a day of the 362 put in the air. The pull
machines now run, above the setpoint, at the one share that lands the slice on it, as the CO2 fans
have since section 7 (`life_support::pull_share`, `a_pull_machine_lands_its_air_on_the_setpoint_and_holds_it`).

## 12. The whole ship's air (the plan, 2026-12-21)

**Status: rungs a, b and c are built (2026-12-22), and d's data: each ring's air runs on the game clock
with its animals counted, and is saved. The ship's shared places breathe it, and so do the open garden
and grass of a home that stands under the ring's roof; its house airs into it. Things can fail in it, by
a drill the world's owner starts (12.11, e1 and e2), and bad air is felt by a person in it (e3). A hole in
the hull (e4) is to come.** The rungs are at the end of this section; each says when it is built.

The operator, 2026-12-21, asked "Is the game setup to use the plants to scrub carbon dioxide?" His
home's plants do; the ship's did nothing. Offered a lane for the ship's air: "Yes, give it to a
lane", and "It'll also be interesting to add livestock to the mix".

Sections 1 to 11 are one home's air. This section gives each ring of the ship its own, with its
plants, people, soil and animals in one balance.

### 12.1 The answer in short

Each figure is worked out in 12.4 and 12.5 for one ring of the steel ship, from its real size.

| What fails | What a person would notice | How fast |
|---|---|---|
| The machines that take water out of the air | fog and dripping panes | **about 4 hours** in daylight, about 15 if it fails at dusk |
| All the light | CO2 past 1,000 ppm, then headaches | about 4 days, then **about 5 weeks** |
| Half the light | the same | about 2 weeks, then about 6 months |
| Every food crop on the ring | nothing in the air: CO2 levels off near 900 ppm. Hunger comes first | a year to level off |
| Every hen on the ring | nothing: the day's average CO2 settles about 18 ppm lower | about 3 months |
| Oxygen, with no light at all | the first safety line, 19.5% | about 6 months |
| A hole of 1 m2 through the hull, nobody patching it | air as thin as on a 3,000 m mountain (70 kPa) | 75 days; 20 years for a hand's breadth (0.01 m2), 5 days for 16 m2 |

**The dull part, said plainly: the ring is so big that people and animals barely move its air.** Each
home has 122,000 m3 of it, about 150 tonnes. One person would need nearly half a year to take that
from 400 to 1,000 ppm, and ten years to use the oxygen down to the first safety line. What moves the
air is the plants and the soil, which trade about fifty times one person's breath every day. The air
is steady only while the two match.

The hole's times are for air leaving as fast as it can through a rough edge: 119 m3 a second through
each square metre at first, falling with the pressure ([alien-invasions.md](alien-invasions.md)
section 3.3 works it out, and it was worked again here on 2026-12-22 with the same answer). A smaller
space empties far sooner: the same 1 m2 takes one shut hangar there in two minutes. So the ring's air is
never the emergency; the part beside the hole is.

### 12.2 What each ring holds

A ring is sealed by its own edge walls (master plan 1.16, 1.18), so each ring has its own air and its
own balance. The sizes are the generator's (`crates/humanity-ship/src/ship_gen/sizing.rs`), read from
the plan and never written down a second time.

| One ring of `steel_ship.ron` | |
|---|---|
| Floor | 38.96 km2, radius 2,322 m, 2,670 m long |
| Air | 2.12 billion m3, 54.5 m deep on average under the roof's vaults |
| Homes, one person each | 16,005, with 1,080 shared cells, 96 of town centres and 747 in three rows kept free for a race track, a sea and a stream (17,055 and 1,089 until 2026-12-23, when the pasture belt came, the ring grew to 64 blocks round and eight town centres got their cells) |
| The herds' pasture | 94.2 ha, where 484 homes and 20 parks and commons stood |
| A home's share of the air | 126,000 m3, about 150 t, of it 35 t of oxygen |

Four stocks are kept, in grams a cubic metre: **carbon dioxide, oxygen, methane and water vapour.**
Nitrogen is the rest, as in the home's air.

Two more stocks hold carbon outside the air, because without them eaten and rotted plants would
vanish and the crops would empty the air:

- **Fresh sugar in the plants.** Plants burn part of what they catch within days.
- **Everything that rots or gets eaten:** soil, litter, stores of food. It gives its carbon back over
  years, and what people and animals eat comes out of it.

So carbon only moves between places, and a test adds it all up.

### 12.3 Who puts in and who takes out

For one home's share of the ring, kg of CO2 a day, at 400 ppm:

| | Area or count | Takes in | Gives back |
|---|---|---|---|
| Grass and trees: gardens, open grass, parks, commons | 1,320 m2 | 32.2 | 20.1 within days |
| Soil beds in the gardens | 146 m2 (72.8 beds of 2 x 1 m) | 5.7 | 2.8 within days |
| The four greenhouses | as measured in section 11 | 3.0 | 1.5 within days |
| Soil, litter and food scraps rotting | | | 15.4 |
| One person | 1 | | 0.78 |
| Three hens | 3 | | 0.34 |
| **Total** | | **40.9** | **40.9** |

- **The herds' pasture is no home's share,** so it is not in the table: 92.8 ha a ring catch 22.6 t of CO2 a day, beside the
  678 t the homes' share does, and burn or rot the same shares of it as the homes' grass (`pasture` in
  `data/ship/air.ron`; its size is the ship generator's).
- **Areas** come from the garden plans (`data/homes/gardens/`) by their weights (kitchen garden 2,
  market garden 2, orchard 1, lawn and beds 1, wild garden 1 since 2026-12-22, the same bed area a home as
  before), plus the parks and commons shared among the homes. A test holds the
  data file to the plans.
- **Grass**: 24.4 g of CO2 a square metre a day, the middle of two measurements:
  - 18.9, European grassland at its best: "6900 g CO2 m−2 year−1 in intensively managed Atlantic
    grasslands" (Gilmanov et al. 2007);
  - 30, a Singapore lawn that is lit all year as the ring is: "mean ecosystem respiration of 7.9 ± 1.1
    μmol m−2 s−1", and "the system was in approximate carbon balance" (Ng et al. 2015).
- **The share burned within days**: 62.5% for grass and trees, the middle of Ng's "49–76%". For crops,
  half (assumed, near the low end of that range).
- **How many days**: 4.3. When Högberg et al. (2001) cut the sugar off from a forest's roots,
  "decreases of up to 37% were detected within 5 days", heading for "about 54%" (derived from those
  two figures).
- **Crops** use the NASA rates the home already uses (`data/life_support.ron`), with the same law for
  how they slow in thinner CO2. Grass uses the same law, scaled from ordinary air.
- **Rotting**: over 15 years on average, the time near the Equator in Carvalhais et al. (2014). Taking
  5 or 23 instead moves the headache date by less than half a day.
- **The day and night swing** comes out at about 360 to 445 ppm.

**Not counted, and why:**

- **The home's own machines and greenhouses in detail**: they stay in sections 1 to 11.
- **The road verges**: green, but not planned as gardens yet.
- **The animals' water vapour**: at most the 0.25 L a day a hen drinks, against 3,500 L a home from
  the plants.
- **Heat**: the ring stays at 20 C. The lamps put about 160 kW into each home's share of the floor,
  and the coils that dry the air also cool it, so a coil failure would really bring heat as well as
  fog. That needs the soil's and steel's warmth modelled, a later piece of work.

### 12.4 Animals

| Animal, at the game's size | CO2 a day | Methane a year | Source |
|---|---|---|---|
| Hen, 3.5 kg | 0.11 kg | none counted | Pedersen 2008: 43 L a day at 2.4 kg |
| Sheep, 80 kg | 0.94 kg | 9 kg | Pedersen 2008: 471 L at 77.8 kg; EPA |
| Goat, 60 kg | 0.76 kg | 9 kg | scaled from the sheep (no goat measurement found); EPA |
| Pig, 110 kg | 1.9 kg | 1.5 kg | Pedersen 2008: 826 L at 92 kg; EPA |
| Cow in milk, 700 kg | 13.8 kg | 150 kg | Pedersen 2008: 5,856 to 6,148 L at 553 to 584 kg; EPA (dairy cow) |

Sizes between are scaled by weight to the power 0.75, the usual rule for how animals burn food. A
test checks every animal's CO2 against the carbon in its feed (`data/livestock/care.ron`). The paper
counts its litres at 0 C: its hen's 43 L, ratio of 0.88 and 1,012 kJ of heat agree only there.

**Where it is in the code (rung b, 2026-12-22).** Each animal's `breath` is a row of
`data/livestock/care.ron`. `animal_care::herd_breath` adds up the living animals of the home, and
`life_support::step_home` puts them in the home's air beside the people. `data/ship/air.ron`'s
`animals` list counts three hens a home, and `data/ship/animal_sections.ron` the ring's own herds: 440 sheep, 60
goats and 40 cows with their young, breathed into the ring's air by the head since 2026-12-22
([ship-animals.md](ship-animals.md), rung 2). **The ring homestead's three hens stand in its coop's run** since
2026-12-22 (`data/entities/livestock.ron`, `at: Room("room-coop")`; until then the flock stood by the old
acre's fields, which this home does not have). The run is open to the ring, so they breathe the ring's air,
which already counted them (12.9). A home sealed off from the ring breathes with its own animals.
Seen in the game the same day: three hens walking about inside the run, none through the fence. They are
still the small four-legged block every farm animal is drawn as, until [character-animation.md](character-animation.md)
rung 5 gives each kind its own body.

**What animals do to the ring's air: almost nothing.** The ring's 49,731 hens breathe out 5.6 t a day
against the 700 t the plants catch. (The card on Colony says 282 t for the plants: what is left once they
have burned some of it again themselves, 16.5 of the 40.9 kg a home in 12.3.) Methane is duller still:

| Herd on one ring | Methane | After ten years with none removed | Explosive at 5% after |
|---|---|---|---|
| 600 sheep | 15 kg a day | 39 ppm | about 13,000 years |
| 500 cattle units (a cow, a calf, a steer) | 215 kg a day | 560 ppm | about 900 years |

**Where animals do matter is their own barn**: a small room with a big animal in it. minimum-home.md
section 10.4 already gives the barn its own air and a methane burner on its outlet.

**What livestock is really for** is what the operator said in master plan 1.3: "an additional layer of
resiliency that plants alone can't offer". Food that walks, and keeps when a crop fails.

**The recommendation on herds (his decision; nothing is placed in the world):**

1. **Hens at every home**, three each, as home-grid.md section 3 already designs.
2. **About 500 sheep and goats a ring, grazing the parks.** The parks' grass grows about 20 t of dry
   matter a hectare a year (derived). With half of the parks' 78 ha grazed in turn, and 40% of the
   growth eaten (assumed), it feeds about 530 sheep. They mow what the light already grows.
3. **Cattle later, on the farm band's own pasture.** One unit needs about 1.2 ha of grass like the
   parks', so 30 units would take almost all of the grazed half and give each person under half a
   kilogram of beef a year.

*Replaced 2026-12-22 by [ship-animals.md](ship-animals.md).* The parks as now designed have only 37.7 ha of
open lawn, not 78, and a grazed lawn must stay shut to play for three weeks. The 500 sheep and goats, and 40
cows, go on a pasture belt of their own instead.

### 12.5 The machines

- **Condensers are not a backup; the ring needs them every hour.** The plants breathe out about 3,500
  L a home a day (2.34 L a square metre, NASA's median crop; the light carries enough energy for 2.5).
  Between 50% humidity and fog the air has room for only 1,060 kg. This is the ring's most urgent
  machine, and the garden's water comes back through it.
- **CO2 scrubbers are the backup.** They stay off while plants and soil match. Held to the home
  scrubber's efficiency, 4.35 kWh a kilogram:

| Scrubbers sized for | A ring removes | Power | With all light lost, the worst CO2 |
|---|---|---|---|
| none | 0 | 0 | past 4% in a year and a half |
| people and hens | 19 t a day | 3.4 MW | about 27,000 ppm |
| never reaching the headache level | 200 t a day | 36 MW | 3,600 ppm |

  The plan takes **the first real size, 19 t a day**: it covers everyone's breath for good, and five
  weeks is long enough to mend lamps. The size is a number in the data file.
- **What they catch is kept,** and let out again when the ring falls under 300 ppm, so carbon is
  neither lost nor starved from the crops.
- **A methane burner** stands in the data at zero until there are herds.

### 12.6 What bad air does to a person

The effects start well before the danger lines the game has today (CO2 5%, oxygen 10%).

| CO2 | What the source says |
|---|---|
| to 3,300 ppm | "To keep the risk of headache below 1%, average 7-day CO2 needs to be maintained below 2.5 mmHg" (NASA 2026) |
| 3,700 to 5,900 | "Headaches at levels between 2.8-4.5 mmHg" (NASA) |
| over 5,900 | "Fatigue malaise, decreased sleep, and nausea reported at levels above 4.5 mmHg" (NASA) |
| 30,000 | submarine crews "were only slightly affected, provided the oxygen content of the air was maintained at normal concentrations" (NIOSH) |
| 50,000 | "Signs of intoxication have been produced by a 30-minute exposure" (NIOSH) |
| 70,000 to 100,000 | a few minutes "produces unconsciousness" (NIOSH) |

| Oxygen | What the source says (OSHA 2007) |
|---|---|
| under 19.5% | "oxygen-deficient" by law; "workers engaged in any form of exertion can rapidly become symptomatic" |
| 12 to 16% | faster breathing and heartbeat, poor attention, thinking and coordination |
| 10 to 14% | "faulty judgment, intermittent respiration, and exhaustion can be expected even with minimal exertion" |
| 6 to 10% | "nausea, vomiting, lethargic movements, and perhaps unconsciousness" |

**Thinking is left alone below the headache level.** NASA calls the evidence "conflicting", and three
later studies found no clear effect.

**The two modes** (the existing Ship life support setting):

- **Realistic**: the headache, the tiredness and the short breath come on as above, slowly, and go
  away in good air.
- **Station-supplied, the default**: the same air, the same figures on the page and a plain warning,
  and no harm to the person until there is too little oxygen to stay awake on, which comes four times slower.

**Built 2026-12-22** (`bad_air.rs`). A body follows the air it is in: two thirds of the way in a day for
carbon dioxide and in a quarter of an hour for oxygen, both assumed (the sources give days and "rapidly").
Four lines, each a status effect with its own words:

| Line | Effect | What it does |
|---|---|---|
| over 3,700 ppm | headache | shown and said; it slows nothing |
| over 5,900 ppm | tired | energy runs down a quarter faster (assumed) |
| under 15.7 kPa of oxygen | short of breath | walking 15% slower (assumed) |
| under 13.9 kPa of oxygen | light-headed | walking 30% slower (assumed) |

**Oxygen is told by its own pressure, not its percent** (changed the same day; the lines were 19.5% and 16%). A room
losing its air keeps 21% oxygen to the last, and so does a mountain top. What a person breathes is the oxygen's
pressure once the air is warm and wet in the lungs: 21% of what the air presses, less 6.27 kPa of water vapour
(NASA's sum). That is 19.9 kPa at sea level. The two lines are heights that brief gives from the US Army:
1,830 m (6,000 ft), above which people work and think less well, and 2,740 m (9,000 ft), where mood and reaction
time suffer. At sea level's pressure they are 17% and 15% oxygen.

**Without enough to stay awake** the oxygen meter runs down (`food.rs`). It starts under 10.0 kPa, a height of
5,000 m, and how fast is set by how long people think clearly after a fast drop: 5 minutes at 6,700 m, 45
seconds at 9,100 m, 10 at 12,200 m. Under 6.1 kPa, at about 8,000 m, nobody lives however slowly they climbed; above
it the meter settles at a quarter and stays. In good air it is full again in about eight seconds.

On a mountain the air is the weather's own, so on a cold day a summit is a little worse than its height says: at
3,000 m, 13.1 kPa of oxygen where a standard day has 13.4. Until 2026-12-22 the game took everywhere above 8,000 m for
space. Now the wind and the cold go on up there, as they do on a real peak, and only the oxygen decides who breathes.

So with the ring's lamps all out (about 5 weeks to the headache line, 12.1), a person has weeks of
warning on the card first. Nothing is sent: each game works out its own person's body.

### 12.7 What the player sees, and where

On **Colony**, with the mothership chosen, never a new page (corrected 2026-12-22: this said Ship status,
which was folded into Your home on 2026-12-18). The page's lane draws it; this module publishes one
struct, `ShipAirStatus` (DataStore `ship_air_status`, none until the first reading), for the ring the
player lives on, every word a key in `data/i18n/en.json` (`ship_air::words` in the code):

- which ring, counted from 1 at the bow;
- CO2 now, with the last whole day's low and high; oxygen; humidity; methane;
- one word for the state (good, watch, act) and the reason in one sentence: what has failed, else which
  line is passed. The lines are `lines` in `data/ship/air.ron`;
- who takes in and who gives back, kg over the last whole day: plants, soil, people, animals, machines;
- if something is failing, how long until the next line is crossed, worked out by running the same
  balance up to 60 days ahead.

### 12.8 Cost and network

- **Each tick**: one pass a ring over three kinds of plant, five animals and four gases, some tens of
  sums. No garden, plant or animal is stepped. Measured 2026-12-22 in the unoptimised test build:
  3.4 microseconds a ring, once every three game minutes and not every frame. A month away is caught
  up in quarter-hour steps, about 2,900 a ring, in 9.7 ms (`a_step_is_cheap`).
- **Server worlds need one shared answer, and get it from the shared clock alone** (settled 2026-12-22;
  the first plan had the relay hold each ring's stocks). The relay already owns that clock
  (`game_time_sync`). Every game steps the air on the day's own quarter hours, never on the moment its
  frame falls, and starts it settled a month before it is first asked for, so whoever joins when reads
  the same figures (`two_players_on_one_clock_agree`). Nothing is sent.
- **Only the failures are sent** (12.11). A lamp or a herd lost is the one thing a game cannot work out
  from the clock. The relay holds each failure's start, what it took and when it was mended, and sends
  them when a player joins and when one changes.

### 12.9 A home that stands open under the ring's roof

**The home counted its open garden as sealed air.** `own_home_air_m3` measured the whole 34 x 55 m
plot, 7,640 m3, though 1,429 of its 1,870 m2 is garden and grass that has stood open under the ring's
roof since 2026-12-19 (BUG-566). Since 2026-12-22 (rung c2) a home whose design says `open_roof`
has air of its own only under its own lids, the slabs in its design's `floors`:

- **Its own air is its house and its four greenhouses**, 1,820 m3 with the rooms in them
  (`ship_space::home_air_volume_m3`; 1,915 until the greenhouses' glass was pitched, 2026-12-22). A person in the garden, on the grass or in the coop breathes the
  ring's air, and so does a crop planted there.
- **The greenhouses leak into the ring**, not into the house: the ring's air is on every side of them
  and over their glass, so each leaks half its whole box an hour (`AirMap::leak_per_hour`), where a
  tall room inside a sealed home leaks only its lowest storey's (section 9).
- **The house airs into the ring at 47 m3 an hour**, all the time (`airing_m3_h` in
  data/life_support.ron, the figure minimum-home.md 6.1 sets). One person's breath then holds it a few
  hundred ppm of carbon dioxide above the ring's. With the airing stopped it would climb by the hour,
  which is where air becomes something a player acts on: a rung e matter, when an air handler fails.
- **Nothing of it leaks overboard by itself.** The ring's hull does that, for the whole ring.
- **The water it airs away is counted** (`AirWaterLedger::aired_l`) and the ship's main makes it up: with
  every bed and tower sown, 80 L a day (section 11). The purifier's 240 L and the coils' 283 still pass
  the 382 the garden drinks and the 85 or so the household uses, with about 55 to spare. The ring counts its gardens by area already (12.4), so a home hands the ring nothing: it would be counted
  twice.
- **A home's animals breathe the ring's air**, since they live in its open rooms, and the ring counts
  them by the head. In a sealed home they still breathe the home's.

### 12.10 The rungs

| Rung | What | Checked by |
|---|---|---|
| a, **built 2026-12-22** | The ring's air as a balance: `crates/humanity-systems/src/ship_air.rs`, `data/ship/air.ron`, reusing `life_support::relax` | carbon adds up; steady for a year with nothing wrong; the table in 12.1 comes out of the code (`ship_air_tests.rs`), and a second program written apart from it gives the same numbers |
| b, **built 2026-12-22** | Animals breathe: the home's own hens into the home's air, then the ring's herds by count | carbon out stays under carbon eaten (24% for the goat to 71% for the hen); three hens add 336 g a day to a home's air; losing all of the ring's hens takes about 18 ppm off its average |
| c1, **built 2026-12-22** | The ship's shared places (the Commons, the streets, the other plots) breathe the ring's temperature, humidity and oxygen (`engine/survival_env.rs`); every game on one clock works out the same air | a person in the Commons breathes the ring's figure, and foul air on the ring is not the home's (`a_person_in_the_commons_breathes_the_rings_air`); two players agree |
| c2, **built 2026-12-22** | The player's own open garden and grass read the ring's air; the house airs into it (12.9) | the home's own air is its house and greenhouses, not its garden (`each_home_breathes_its_own_air`); the house settles above the ring by one person's breath, and the water adds up (`a_home_open_to_the_ring_airs_into_it`, `the_cell_home_holds_every_air_and_returns_its_water`) |
| d, **built 2026-12-22** | The figures on Colony: `ShipAirStatus` is published, and the card "The ship's air" (`src/gui/pages/colony.rs` `air`) draws it | the reading's own tests; `the_air_card_says_its_readings_and_what_is_next`; seen in the game 2026-12-22: Good, 367 ppm at noon and 359 to 444 over the day, plants 285 t against soil 266, people 13 and animals 5.7 |
| e | Failures that move it: lamps, condensers, a crop, a herd, and a hole in the hull. In four parts, all built: 12.11 | each runs to the times in 12.1 |

**Two questions were the operator's, and he answered both on 2026-12-22:**

1. **Herds.** "Maybe we should grid the drum and assign sections to various animals? What livestock animals
   can share a living area and which can't?" So animals live in sections by kind: a plan of its own, with
   the 500 sheep and goats a ring of 12.4 as its first size: [ship-animals.md](ship-animals.md).
2. **Failures.** The air fails only from a cause, never by itself, and the ship is designed to seal:
   section 13.

### 12.11 Rung e: the failures, planned before they are built (2026-12-22)

**What can fail is data; that something failed is an event.** Two lists, so neither is code:

- **The kinds**, rows of `failures` in `data/ship/air.ron`: its id, what it turns down (the sunline's
  lamps, the condensers, the scrubbers, one kind of plant or one kind of animal), how much of it is lost,
  and how many days it takes to come back once mended. Lamps come back at once. A crop has to grow again
  and a flock has to be raised again, so theirs come back a little each day.
- **What happened**: which kind, on which ring, the day it began and the day it was mended. Nothing else.

**Something always causes it.** The operator's answer (12.10): never by itself, never by chance. Aboard
today nothing in the game can break the ring's machines, so the first causes are these, and each later one
calls the same thing:

| Cause | When |
|---|---|
| A drill the world's owner starts and ends: `air.fail` and `air.mend` in the owner's list of actions (`data/admin/actions.json`), which the app and the website both draw under "Every admin action" and an AI can run | **built 2026-12-22** |
| An attack ([alien-invasions.md](alien-invasions.md)), which can take a ring's lamps, its condensers or a herd | with that plan's own rungs |
| A hole in the hull (section 13): `air.hole` and `air.patch` in the same list | **built 2026-12-22** (13.9 rung 3) |

*Since 2026-12-23 a drill damages nothing* (the operator: "Nothing actually damaged but, it's simulated", master plan 1.25). What the
owner's list calls an air drill is not one in that sense: the shared air really changes until it is mended. So these
actions need another name, such as "Make the air fail", when the drills people practise in are built
([alien-invasions.md](alien-invasions.md) section 5). Such a drill puts no event in this list.

**Every game works out the same answer.** The ring's air is a sum of the clock and the list of events:

- Each quarter hour reads what is working at that moment from the list.
- When the list changes, a game works its ring out again from a month before the first event in it. So a
  player who was there from the start and one who joins on day 40 of a dark ring read the same air.
- An event mended more than a year ago is dropped: the air has long forgotten it.
- The shared world's server keeps the list, saved with the world, and a game takes it for as long as it is
  there. A game played alone has nothing that can start one yet, so its list is empty; the first cause that
  can happen there (an attack, a hole) brings its own list in the save.

**What is sent:** the whole list, with the holes (13.9), when a player joins and when it changes: about 100 bytes an
event and 150 a hole. Nothing otherwise.

**What a person feels:** 12.6, in its two modes. The warning is the card's own line, and names what failed
and how long until the next line.

| Part | What | Checked by |
|---|---|---|
| e1, **built 2026-12-22** | The kinds and the events, in the ring's air | each kind runs to the times in 12.1; a player who joins late agrees with one who stayed; a crop and a flock come back slowly |
| e2, **built 2026-12-22** | The server holds the events (`src/relay/handlers/ship_air_events.rs`) and sends them; the game takes them (`src/engine/ship_air_events.rs`); the owner's drill, in the app and on the web | two games on one server read the same air through a failure (`two_games_on_one_server_read_the_same_air_through_a_failure`); only an admin can start one |
| e3, **built 2026-12-22** | Headache, tiredness and short breath come on slowly in the realistic mode, and only a warning in the other (`crates/humanity-systems/src/bad_air.rs`; the lines and how fast a body follows the air in `data/medical/bad_air.ron`) | the lines of 12.6, each reached and each going away in good air (`bad_air_tests.rs`) |
| e4, **built 2026-12-22** | A hole in the hull takes the ring's air, and its spare air makes it up | 13.9 rung 3 |

### 12.12 Sources, all read 2026-12-21

- Pedersen et al. 2008, "Carbon Dioxide Production in Animal Houses: A literature Review", CIGR
  Ejournal BC 08 008: https://cigrjournal.org/index.php/Ejounral/article/view/1205
- US EPA, Inventory of US Greenhouse Gas Emissions and Sinks 1990-2020, Annex 3 Part B, Tables A-149
  and A-154:
  https://www.epa.gov/system/files/documents/2022-04/us-ghg-inventory-2022-annex-3-additional-source-or-sink-categories-part-b.pdf
- NASA OCHMO-TB-004 Rev D, Carbon Dioxide (2026-03-10):
  https://www.nasa.gov/wp-content/uploads/2023/12/ochmo-tb-004-carbon-dioxide.pdf (pressures turned to
  ppm at 101.3 kPa, derived)
- NIOSH, IDLH value for carbon dioxide: https://www.cdc.gov/niosh/idlh/124389.html
- OSHA interpretation letter, 2007-04-02:
  https://www.osha.gov/laws-regs/standardinterpretations/2007-04-02-0
- Gilmanov et al. 2007, Agriculture, Ecosystems and Environment 121:93-120 (abstract):
  https://nora.nerc.ac.uk/id/eprint/1719/
- Ng et al. 2015, Environmental Pollution 203:227-234 (abstract, AGRIS record)
- Högberg et al. 2001, Nature 411:789-792 (abstract):
  https://ideas.repec.org/a/nat/nature/v411y2001i6839d10.1038_35081058.html
- Carvalhais et al. 2014, Nature 514:213-217 (abstract, as a search result quoted it):
  https://ideas.repec.org/a/nat/nature/v514y2014i7521d10.1038_nature13731.html

## 13. When the ship is holed: sealing (the plan, 2026-12-22)

**Status: decided by the operator, 2026-12-22 (13.10); 13.9 says which rungs are built.** The operator, 2026-12-22, settling 12.10's second question
(the air fails only from a cause): "I guess we should plan for that in the ship design. Like shutters
or something that can seal the area in the event of decompression? An alien invasion is an event
that'll happen. Including of infinite different alien species. From techy to animalistic to demons to
whatever else we can dream up."

The invasions have their own plan ([alien-invasions.md](alien-invasions.md)). This section says what
the ship does when something makes a hole. Every sum is in
[2026-12-22-ship-sealing](../reference/research/2026-12-22-ship-sealing/README.md).

### 13.1 The answer in short

1. **A ring is so big that a hole in it is a repair job.** A 1 m2 hole takes 75 days to thin its air
   to a 3,000 m mountain's. Only a hole about 117 m across would do it in ten minutes.
2. **So a holed hall is left open, not shut.** Open, the ring's own air feeds it for days and the
   people inside walk away. Shut, a hangar with a 16 m2 hole has thin air in 8 seconds.
3. **Shutting a hall airtight would also bring the homes down on it.** The deck under the homes
   carries 31 kN on each square metre. With the ring's air above it and none below, the air alone
   adds 101. So the deck gets flaps that open by themselves and let the ring's air down.
4. **Shutters still have work to do:** they stop smoke, fire and intruders. They need not be airtight
   or fast.
5. **Airtight doors belong where the room is small:** the craft locks, a refuge at the foot of every
   home's lift, and the disc, which has no ring of air to lean on.

### 13.2 How long each space lasts

Time to three pressures, with nobody patching **and no air coming in from beside it**. The same three numbers work for any space:

| Pressure | Like standing at | What it does to a person |
|---|---|---|
| 70 kPa | 3,000 m (10,000 ft) | short of breath; no danger for hours |
| 37.6 kPa | 7,600 m (25,000 ft) | 1.5 to 3.5 minutes of clear thinking after a fast drop |
| 18.8 kPa | 12,200 m (40,000 ft) | 7 to 10 seconds of it |

| Space | Hole 0.01 m2 (a fist) | 1 m2 (a hatch) | 16 m2 (4 x 4 m) | 100 m2 (a craft through the hull) |
|---|---|---|---|---|
| The ring, 2.09 billion m3 | 20 years | 75 days | 4.7 days | 18 hours |
| One hangar hall, right round, 10.3 million m3 | 37 days | 9 hours | 33 minutes | 5 minutes |
| One 228 m block of a hall, shut | 14 hours | 8.4 minutes | 32 s | 5 s |
| One 55 x 55 m hangar, shut | 3.4 hours | 2 minutes | 8 s | 1 s |
| A home's pod, shut, 192 m3 | 60 s | under 1 s | at once | at once |

**Our own halls never do this.** The ring feeds them (13.3), so the two rows for a hall and its block say what would happen if one were cut off,
as on a derelict. A real 1 m2 hole in a hall leaves its pressure 5 Pa under the ring's, which no gauge a person carries
would show. What tells you is the air going out: 517 t an hour, taken from the ring's 25,000 t of spare air.

**These numbers live here.** [alien-invasions.md](alien-invasions.md) 3.3 quotes them and agrees; a change is
made in this table first, from `sealing.js`.

These are to 70 kPa. For any space, the seconds are **0.0031 x volume / hole** to 70 kPa and
**0.0083 x volume / hole** to 37.6 kPa (m3 and m2).

**What can make a hole.** Never a person of the fleet. The operator, 2026-12-22: "Just to specify there will
be a PvP arena. However the lore of the story is humanity is united in peaceful harmony. We don't want humans
doing anything reckless on the fleet ships but, by all means blow holes in the derelict alien station they're
raiding." So a hole here comes from an attacker, from debris, or from an accident. How a player's charge or
cutter refuses to work aboard is [alien-invasions.md](alien-invasions.md) 4.1.

The hull is 592 mm of steel, which no hand weapon or small stone goes through. That leaves an attacker's
craft or big charge, a worn seal, a roof pane, and the ship's own doors:

- **A lost 2 x 2 m roof pane** takes 19 days to thin the ring. On the grass 54 m below nobody would
  feel it. On the roof's walk it blows 34 m/s at 1.5 m away and 3 m/s at 5 m, so roof crews clip on.
- **The biggest hole on the ship is a craft lock with both doors open:** 45 x 35 m. The wind along
  the hall would be 131 m/s, and the ring would thin in about 70 minutes. Section 13.4 makes it
  impossible to open.

### 13.3 Why a holed hall stays open

**The ring's air feeds it.** Air comes in through openings from the ring, and the pressure in the hall
only has to be a little lower to draw it:

| Openings, against the hole's size | The hall sits below the ring by | Like climbing |
|---|---|---|
| 2.2 times | 5 kPa | 410 m |
| 5 times | 1 kPa | 80 m |
| 10 times | 0.24 kPa | 20 m |

**The wind is only bad beside the hole.** Past 15 m/s (a near gale, "inconvenience felt when walking
against the wind") lies only what is within:

| Hole | 15 m/s or more within | Along the open hall |
|---|---|---|
| 1 m2 | 1 m | nothing to feel |
| 16 m2 | 4.5 m | 1.3 m/s, barely felt |
| 100 m2 | 11 m | 8 m/s, a fresh breeze |

**The deck cannot take it shut.** This has happened. In 1972 and 1974 two DC-10 airliners lost a cargo
door. The hold lost its air, the cabin above kept its own, and the floor between them broke, the second time at a
difference of 36 kPa. On the first plane, "Only the rearmost portion of the cabin lacked these holes, and it
was that portion that failed". Makers were then ordered "to strengthen the structure or install vent
flaps". Our deck is that floor, 55 m wide between its columns, with homes on it.

**So the deck gets flaps** (decided 2026-12-22; they are in the air's sums and nothing is drawn yet):

- one flap of 0.5 x 0.5 m by each home's lift, under a street grating, 473 over each hall;
- each held shut by a spring and pushed open by the air at 2 kPa. It needs no power and no signal,
  and opens downward only, so smoke below never comes up;
- together 118 m2 a hall, which holds the difference under 5 kPa for a hole of up to 54 m2. With the
  hall's three helix ramps open too it is 187 m2, and a 100 m2 hole costs 7 kPa;
- **the deck under the herds' pasture has as many** (2026-12-23), in the streets beside it, though no home stands there: it
  carries the same air;
- **the works strips need them too** (found building it, 2026-12-22): the strips between two halls also lie under
  the homes, and no ramp opens into them;
- 5 kPa is 16% more than the deck carries, and 1.4 t on a lift door. The deck and the lift doors are
  designed for that much (the structural solver confirms it).

### 13.4 The layers

| Layer | What shuts | How fast, and on what power | Someone in the doorway | Getting through after |
|---|---|---|---|---|
| **The house** | its windows and vents, against smoke and gas. Its walls cannot hold a vacuum, and need not: it stands inside the ring | by hand, or the vent fan's own flap | nothing heavy moves | open it |
| **The refuge** (decided 2026-12-22): a steel room of 25 m3 at the foot of each home's lift. It is also the storm refuge of master plan 1.16 | one door that opens inward | by hand, a few seconds | they hold the handle | a small valve beside the door evens the pressure first |
| **The hall and the works strip** | the fire walls' shutters (home-grid.md 12.5), and a steel shutter across the hall every 228 m, for smoke and intruders. Not airtight | a warning of 5 to 10 s, then 20 to 40 s, as a ship's doors; a stored charge or falling weight for three moves | a safety edge stops and lifts it once | a small door in every shutter |
| **The craft locks** | two doors, each lifting **inward** | minutes, on tanks and pumps | the chamber is searched before it is emptied | the lock's own cycle |
| **The ring** | its edge walls and its roof, always shut | nothing moves | | the way to the other ring goes through a lock |
| **The disc, the hub, the still homes** | airtight doors between every part, as on a ship | small rooms keep their doors **shut** and open them only to let someone by | the same warning and edge | two ways out of every part |

**Why no walls across the homes' level.** A wall across topside, 54.5 m high, would have to hold 5.5 MN
on each metre, as the ring's edge walls do. It would cut the land and the view for good, to help only
against a hole over 100 m across. Against that, everyone has a refuge one lift ride below.

**The craft lock cannot open the wrong way.** Both doors lift inward, toward the air they hold back. One
atmosphere presses 16,000 tonnes onto a door that size. No motor, and no intruder, lifts it before the
chamber's air is evened out.

**The refuge is a lifeboat.** 25 m3 holds one person for about 42 hours before the air reaches the 3%
carbon dioxide submarine crews have lived in, with a headache after 5. About 15 kg of canisters that take
up carbon dioxide and 10 kg of oxygen make it a week for two. It stands under 4.27 t/m2 of deck and over 4.65 of
hull, which is what a solar storm needs. The home's pod (8 x 8 m, concrete, a roller door) cannot be made
airtight cheaply, so the refuge is its own steel room. One atmosphere is the push of 10 m of water: any
shipyard's bulkhead.

**The disc is the place where doors matter most.** Its rooms are small and nothing feeds them. Any part
that a 1 m2 hole would empty to 37.6 kPa inside a minute (under about 7,200 m3) keeps its doors shut,
because no door wins that race.

**The glass observatory on the mast is the other way round** (2026-12-24, master plan 1.26). It holds up to 500 people and 65,000 m3, so its two
wide doorways stand open and the mast's air feeds it, as the ring feeds a holed hall. Someone in the mast shuts them once nobody is left in the ball.

### 13.5 Rules every airtight door keeps

1. **It opens toward the air it holds,** so the pressure shuts it. The price is that a rise in pressure
   inside also holds it shut, which is how the crew of Apollo 1 were trapped by a fire. So every one has
   rule 2, and no refuge holds anything that burns.
2. **A hand valve on each side** evens the pressure, and a gauge shows the difference from both sides
   (NASA's standard asks for both).
3. **One person can work it by hand, without tools, from either side,** within 60 seconds.
4. **A window,** so you see what is beyond before you open it.
5. **Nothing runs through a doorway.** In 1997 the crew of Mir had to clear cables out of a hatch before
   they could shut off a holed module. Lines cross a wall in sealed fittings.
6. **It shuts without the ship's power,** and says so first in light, sound and words.
7. **It never opens on a command alone** while the two sides differ.

### 13.6 Mending it

**The air holds the patch on.** A plate laid over a hole from inside is pressed down harder than any bolts
would:

| Hole | Steel plate | Weighs | Held down by | Who |
|---|---|---|---|---|
| 0.1 x 0.1 m | 1.3 mm | 1 kg | 0.1 t | anyone, from a box on the wall |
| 0.5 x 0.5 m | 7 mm | 25 kg | 2.6 t | two people |
| 1 x 1 m | 13 mm | 150 kg | 10 t | a pallet truck; stand clear, it slams |
| 4 x 4 m | 53 mm | 7.3 t | 165 t | a craft tug or the hall's crane |

**What a hole costs is air.** It is gone for good:

| Hole, and how long it is open | Air lost |
|---|---|
| 0.01 m2, a day | 124 t |
| 1 m2, an hour | 517 t |
| 1 m2, a day | 12,400 t, half a percent of the ring |
| 16 m2, an hour | 8,300 t |

**Each ring carries 1% of its air to spare** (decided 2026-12-22). That is 25,000 t, about 29,000 m3 as
liquid nitrogen and oxygen. That would fill one 47 x 47 m tank room on the underside. The generator
does not hold that room yet.

### 13.7 Against intruders, and what the invasion plan can use

A shutter across a hall is a wall in the way, 20 to 40 s to close. A person can shut it, crank it by hand,
or weld it. It takes minutes to cut (that plan's to set).

**A hall under homes cannot be emptied on purpose** to stop an attacker: the deck would not hold (13.3).
What can be emptied is anything already built for it: a craft lock (20,000 m3), and the disc's parts.
Draw them into a lock and pump it down.

Answers to what [alien-invasions.md](alien-invasions.md) section 9 asks:

- **Which doors shut themselves:** the shutters, on smoke, on an alarm or by hand. Flaps in the deck open
  themselves. Refuges and disc doors are shut by people, or already shut.
- **How long a shut part lasts:** 13.2's two sums. A hall, shuttered or not, lasts as long as the ring,
  because the deck's flaps feed it.
- **A part's state,** 8 bytes: which part (2), its state (1: open, shut, held, lost), who may open it
  (1), the hole's size (2) and its pressure (2). Sent when it changes, never every tick.
- **Out of a shut part:** the small door in every shutter, and the protected stairs.
- **The first 8 seconds of a 16 m2 hole:** nobody has to be anywhere. The hangar stays open; walk 10 m
  from the hole and the wind is a breeze.
- **The storm refuge is its own sealed part,** one at the foot of each home's lift. An attack from
  outside comes up through the same level, so it is a refuge from air loss and storms, not from
  intruders.

**The Arena cannot harm the ship, because what happens in it is not real (decided 2026-12-22).** The operator:

> "We'd treat any arena combat as simulation, not "real-world" combat. Like a holodeck or VR sim so it can appear a gorey/destructive as it would normally but, "not real" to the fleet."

So the Arena is one place in the town, and every weapon, walker and craft can be used in it, heavy guns and
charges too. (An earlier draft of this section split it in two, with the heavy half off the ship.)

- **Nothing fired there reaches the ship.** No shot, blast or fire in a match touches the hull, the ring's air,
  a home, or a person's real body. In the code that means a match has walls, air and wounds of its own: a hole
  in the Arena is never one of the ship's (13.9). The Arena is not built yet; a test must hold this from its first rung.
- **A match is the only thing that keeps its damage,** and the damage is gone when it ends.
- **It can look exactly as it would for real.** Blood and wreckage at full strength exist, by the two-modes rule,
  and a softer look is what a new player starts with.
- **It can be anywhere.** A simulated place need not be a hall: the same floor can be a street, a wood or a derelict.
- **What a loss costs: nothing.** *Recommended; he has not decided it.* You step out as you went in: no gear
  lost, no waking up elsewhere. A result, and what your hands learned, is all you take out.
- **Nothing real is used up either (J).** You fight with a copy of what you carry, or with an issued kit
  ([loadouts.md](loadouts.md) 13.1).

**A derelict uses the same layers, broken.** A part is the same data on any hull, so a dead station needs no
code of its own: nothing feeds its parts, its flaps and shutters may be stuck, its doors may have no charge
left, and any of its walls may be cut or blown. The sums of 13.2 then decide how long each room lasts. What
is found there is the raid plan's (alien-invasions.md section 13).

### 13.8 What the code has today, and must change

**These are done, 2026-12-22 (13.9 rungs 1 to 3):**

- `atmosphere.rs` emptied any unsealed room by 5% a second, whatever the size of the hole or the room. That rule
  is gone. `sealing.rs` works from the hole's area, the room's volume and the pressure on both sides.
- It judged oxygen by **percent**, which stays at 21 while a room empties, so air counted as breathable down to
  30 kPa, where a person has under a minute of clear thinking. Now everything goes by the oxygen's own
  pressure (12.6).
- The ring's air (`ship_air.rs`) kept a steady pressure. Now a hole takes a share of every gas alike and the
  pressure falls with it.

**Still to do:**

- **Two modes.** Realistic: the times above, and thin air clouds thinking before it hurts. Softened, the
  default: the same air and warnings, and the wind pushes but never carries anyone out.

### 13.9 The rungs

| Rung | What | Checked by |
|---|---|---|
| 1, **built 2026-12-22** | A hole as data: its area, which part, what it opens to, what made it, when it opened. The times of 13.2 in `atmosphere.rs`, oxygen by its own pressure | the table comes out of the code; the old 5% rule fails it |
| 2, **built 2026-12-22** | Parts as data (`data/ship/parts.ron`: volume, what feeds it, what shuts it, and whether each door still works, so a derelict can use it) and the deck's flaps | a 16 m2 hole leaves a hall within 5 kPa of the ring; the same part with nothing feeding it empties by 13.2 |
| 3, **built 2026-12-22** | The ring loses the air (rung e of 12.10) and its spare air makes it up; the server keeps the holes | two players agree |
| 4 | Patching: the plates of 13.6, by hand and by tug | a hole mended in an hour costs what the table says |
| 5 | The shutters and the refuge as things in the world. *The refuge is built, 2026-12-22 (below), and so is its own air; the shutters are not* | with ship-gen and homestead-decks, whose files those are |
| 6 | The craft lock's cycle | master plan 3.22.16, rung 3 |

**How rungs 1 and 2 work** (`crates/humanity-systems/src/sealing.rs`, `data/ship/parts.ron`):

- **A hull is parts joined by openings.** An opening is one that nothing shuts (a ramp), a flap the air pushes
  open from its own side, or a door. The ship's halls and strips take their size from its generator; a
  derelict's file writes every size out. A door there stands open by any share of its width, and works, is stuck, is
  welded or is broken: only one that works moves, until somebody frees, cuts or replaces it.
  The ship's own halls and strips have no doors yet (rung 5).
- **What is outside a hull** is space, unless its file says it stands in air, as a base on a planet does. A holed room
  there comes to the pressure outside, and thicker air comes in.
- **The wind in a room or a corridor** is what goes through it over its narrowest place, where its file gives one.
- **A hole** is a few dozen bytes: its number, the hull, the part it is in, what it opens to, its area, what made it
  (an attack, debris or an accident) and who (nobody, an attacker or a person, never which person), when it opened and when it was mended. Its shape and place are the
  damage record's ([ship-geometry.md](ship-geometry.md) section 6), by the same number.
- **One function makes a hole, and it refuses one that a person makes in a fleet ship, whatever cause is
  given.** A match in
  the Arena never touches the ship's hull: it is a hull of its own, gone when the match is over.
- **Air goes through by the pressure's own law:** 119 m3 a second for each m2 until the far side holds 53% of the
  near side's pressure, then less until they are even. Every gas goes by its share, and what leaves one part
  arrives in the other. It comes out the same whatever the frame rate, so a slow computer empties no room later
  than a fast one.
- **Only the holed part is on its own.** Every other hall and strip goes on holding its ring's air as the hours
  change it. A part mended comes back to its ring's as soon as its air stops moving.
- **Real seconds, whatever the game clock's speed,** because a person has to get out of it.
- **A person breathes the hall they stand in** (`survival_env.rs`), and in the Realistic level gets a short breath,
  then a light head, as 12.6 says. The halls and strips are in none of the ship's zones, so the hull is asked for
  anyone aboard who is in none.
- **A data file saved while the game runs keeps every hole.** The ship's parts are read again with the other lists;
  the holes and the air are kept apart from them, from the start of the program. A door stays
  as it was left, unless its own row in the file was changed.
- **Not yet:** a hall is even all through, so the wind near a hole is known (`wind_m_s`) and nothing is pushed. Air
  moves only from a higher pressure to a lower one, so through an opening between two rooms at the same pressure
  nothing mixes: a room open to a planet's thinner air goes down to its pressure and keeps its own oxygen.
- **Asked for by [alien-invasions.md](alien-invasions.md):** all of it is built but smoke and other gases, which come
  with whatever makes them. Air is oxygen, carbon dioxide and the rest.

**How rung 3 works** (`ship_air.rs`, `crates/humanity-systems/src/sealing.rs`, the server's
`handlers/ship_air_events.rs`):

- **The server keeps the holes beside what has failed (12.11),** saves them with the world, and sends both lists
  when a player joins and when either changes: about 150 bytes a hole, and nothing in between. Every game works the
  loss out from the holes and the shared clock, so one who joins days later reads the same air. It
  keeps up to 256, each for two years after it is patched, and refuses another rather than let a late one go, since
  the air that hole took would be back at once. A game takes no more than that from any server.
- **What it costs to join late:** the sum is done again only when a hole changes or the pressure moves by half a
  kilopascal, not for every quarter hour. Measured 2026-12-22, both rings: 0.02 s for ten holes of 30 days, and 0.6 s
  for the longest lists a server may send, two years old.
- **What a ring loses is what goes out of the hall's hole.** A hall settles in minutes and its ring over days, so
  each quarter hour takes the hall as settled (`Hull::share_left`): one short sum for each holed part. Every gas
  loses the same share.
- **Whose seconds?** A hole lets out so much a real second, and the ring's air runs on the world's clock. So a hole
  keeps the clock's speed, and is told each time its owner changes it, and the ring loses, in each of the clock's
  seconds, a real second's loss divided by it. An hour spent patching costs what 13.6's table says, whatever the speed. New air goes by the
  world's clock like the rest of the fleet's work, so on a server 72 times faster than real time it outpaces a
  16 m2 hole. Servers run in real time unless their owner says otherwise. A night slept through costs the whole
  night's air, because the hole is open all of it.
- **Spare air goes in by itself** (`spare_air` in `data/ship/air.ron`): 1% of the ring, let in at up to 10,000 t
  an hour (J: a little more than a 16 m2 hole takes). The fleet sends a holed ring 7,000 t of new air a day (J:
  about what the yard has to make for each new ring, 2.5 million t in a year), which fills the spare again. Once the
  spare is used up the pressure falls, and the same 7,000 t a day bring it back after the hole is patched.
- **Where new air's nitrogen comes from** is still the master plan's question 22. The yard's own plan does not slow
  down for a holed ring yet.
- **The card on Colony says it:** which halls are holed, tonnes going out an hour, the pressure, the spare air left,
  and how long until the oxygen is too thin to work in: 15.7 kPa of it in the lungs, where 12.6 has a person short of
  breath, with the ring down to 81 kPa. Percent would never say so: 21% of what is left is oxygen to the end.
- **The first cause is a drill,** as with 12.11: the world's owner makes a square hole of 0.1, 0.5, 1 or 4 m in one
  hall or strip (`air.hole`) and patches it (`air.patch`). A Peaceful server refuses the
  hole, and closes any that are open when it is set to Peaceful or starts up so ([game-modes.md](game-modes.md); on main 2026-12-23). An attacker's comes with that plan, through the same call.
- **The card knows at once.** The air is worked out on the quarter hours, and what is holed, patched, failed or
  mended counts from its own moment. A patched ring that is short of air stays on Watch until it is full again.
- **Not yet:** a game played alone does not save a hole, or follow a change of its clock's speed, because nothing makes
  one there.

**The refuge as built, 2026-12-22** (`data/ship/home_pod.ron`, room `pod-refuge`; its pieces in
`data/machines/home_cell.ron`; held by `crates/humanity-ship/src/refuge_tests.rs`). A steel room of
3.5 x 2.6 x 2.75 m, 25 m3, against the aft wall of every home's pod beside its roller door, a few steps
from the lift. Of 13.5's rules it keeps these: the door turns into the refuge (1), a valve with its
gauge hangs on each side (2), it is worked by hand from either side with E (3), a window stands beside
it (4), nothing runs through the doorway (5), and it needs no power (6). It holds two steel benches, 15 kg
of canisters and 10 kg of oxygen, and nothing that burns. What a storm does to someone outside a refuge is
the flare alarm's own work (master plan 1.16).

**Its door looks and moves like what it is, 2027-01-01** (kind `pressure` in `data/blueprints/opening_styles.ron`, whose row says every size;
`crates/humanity-systems/src/door_leaf.rs`, `door_anim.rs` `Wheel`). A ribbed steel leaf 6 cm thick shuts against a strip of rubber in a steel
frame. Four clamps down each side reach into the frame, and an orange handwheel on both faces draws them back, so it opens from either side (3).
The wheel turns for 1.3 seconds and the leaf then swings for 2.2; shutting is the same the other way round, and air counts as sealed in only
once the clamps hold. The doorway keeps 83 cm free, a wheelchair's width, and has no sill to trip on. Any door in a home's or a building's file
that has to hold air takes the same kind. The shutters across a hall come with the halls themselves (rung 5).

**How the refuge holds its air, built 2026-12-22** (`crates/humanity-systems/src/sealing/refuge.rs`, its numbers
in `data/ship/refuge.ron`; the door, the valve and the cards in `src/engine/refuge.rs`):

- **The house and the pod lose their air with the ship.** Until now a person at home felt nothing. The house's
  walls hold no pressure (13.4), so it is at its ring's, with its own mix of gases. The pod stands in the works strip
  under the home and has a roller door, so it breathes the strip's air.
- **The refuge is one more part of the hull,** 25 m3, joined to that strip by its door (1.8 m2) and by the hand valve
  (an 8 cm pipe). Shut, it keeps what it had. Open, it goes where the strip goes, and its stale air mixes out in about
  a minute.
- **The door opens only while the two sides are within 0.25 kPa,** which is 23 kg at the handle (rule 7). Until then
  E at the door turns the valve, and the prompt says how hard the air pushes on the door, in kilograms or tonnes. If
  nobody could breathe outside, it says that E lets your own air out. When the two are even E opens the door
  and shuts the valve. Between a refuge full of air and an empty strip the valve needs about four minutes.
- **People breathe it on the game's clock,** as at home (2,200 kcal a day: 0.65 kg of oxygen, 0.78 of carbon dioxide).
  With the door and the valve shut and somebody inside, the canisters hold carbon dioxide at 0.3 kPa until they
  have taken 13.8 kg, and the bottle holds oxygen at 20 kPa until its 10 kg is gone. Without them one person
  reaches 3% carbon dioxide after 42 hours, as 13.4 says; with them two people last over eight days, and one over
  two weeks. Somebody who shuts the door on thin air has good air in a few minutes.
- **The crew bring new ones** a day after they were last used, once nobody is inside and no hole in the ship is open.
- **The cards say it live:** the gauge which side has more and by how much, the canisters and the bottle how many
  days one person has left.
- **A person is told, once each,** when their ring has a hole under it, when the place they stand in has one, and when
  it is patched, with where their refuge is.
- **Only the refuge of the home your own game keeps is worked out,** never the ship's 33,154. Each game counts for
  itself, and nothing is sent. The save keeps its air and what is used up.
- **Not yet:** a neighbour's refuge holds the strip's air for you. Two people of one household see each other
  in it, but each game has its own door, valve and count. A wind through the doorway pushes on nobody, and never on
  the door, so it can always be shut.

### 13.10 The operator's answers, 2026-12-22

"I like your suggestions, let's go with that." One is different, the Arena.

1. **The halls stay open and the deck breathes,** instead of shutters that seal them airtight. Yes. (The
   other way was a deck about four times as strong everywhere.)
2. **A refuge at the foot of every home's lift,** one room for both storms and lost air. Yes.
3. **Spare air for each ring,** 1% to begin with. Yes. Its room is still to be drawn into the ship (13.6).
4. **The Arena:** not split. It is a simulation, his words in 13.7. What a loss there costs a player is still
   open; nothing at all is recommended.

### 13.11 Sources, all read 2026-12-22

- NASA OCHMO-TB-028 Rev B, Vehicle Hatches (2023-11-29), quoting NASA-STD-3001 Volume 2 Rev D: V2 8022
  (no tools), 8024 ("in no more than 60 seconds, from both sides of the hatch"), 8028 (a hand valve on
  each side), 8029 (a window), 8032 (a gauge on both sides); and Apollo 1, where "increased pressure upon
  the hatch caused it to seal tightly and prevented it from being opened from the inside":
  https://www.nasa.gov/wp-content/uploads/2023/12/ochmo-tb-028-vehicle-hatches.pdf
- IMO MSC.1/Circ.1380, appendix 2, a checklist of SOLAS II-1/13 (the regulation itself was not read):
  "closed in no less than 20 seconds and no more than 40 seconds"; a warning "for at least 5 seconds, but
  no more than 10 seconds, before the door begins to move"; power for "at least three times, i.e.
  closed-open-closed, against an adverse list of 15°": https://puc.overheid.nl/doc/PUC_2185_14
- 14 CFR 25.365(e) to (g), floors must stand a sudden opening "in any compartment", and "The pressure
  relief provided by intercompartment venting may also be considered":
  https://www.law.cornell.edu/cfr/text/14/25.365
- The DC-10 floors, from Wikipedia (the FAA's own pages refuse automated reading):
  https://en.wikipedia.org/wiki/American_Airlines_Flight_96 ,
  https://en.wikipedia.org/wiki/Turkish_Airlines_Flight_981 and
  https://en.wikipedia.org/wiki/Uncontrolled_decompression
- Clear thinking by height, "rapid decompression" column:
  https://en.wikipedia.org/wiki/Time_of_useful_consciousness
- Oxygen by its own pressure, water vapour and the Army's heights: NASA OCHMO-TB-003 Rev A, Habitable Atmosphere
  (2023-11-30), "(PB - PH2O) x (FiO2)".
- The Beaufort scale: https://www.weather.gov/mfl/beaufort
- Air through a hole: NASA Glenn's choked-flow equation, as alien-invasions.md section 12 cites it.
- Mir, 1997, from Wikipedia (NASA's own pages on it moved or were gone): "the crew had to remove the cables
  that were routed through the (open) hatchway": https://en.wikipedia.org/wiki/Spektr

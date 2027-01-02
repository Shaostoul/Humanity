# One network: streets, rails, roads, lifts and what they carry

**Status (2026-12-31):** decided, rung 1 under way. The operator said yes to all three questions of section 10 that night. What stood
in the game before rung 1 is in section 1.
**The operator, 2026-12-31:** "we need to do a massive logistics/roads/rails/etc. procedural gen overhaul."
**The sums:** `node docs/reference/research/2026-12-31-ship-network/network.js` (its
[page](../reference/research/2026-12-31-ship-network/README.md) has the sources, N1 to N12).
**Replaces, rung by rung:** [home-grid.md](home-grid.md) sections 12.6, 12.9 and 12.12 (trams, roads, bicycles and cabs) and
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) section 5 (goods). Until a rung is built, those say how it is.
**Related:** [surface-marks.md](surface-marks.md) (what is painted on a street), [spline-routing.md](spline-routing.md) (pipes and
cables), [crowd-simulation.md](crowd-simulation.md) (who walks there), [vehicles-and-flight.md](vehicles-and-flight.md),
[mothership-master-plan.md](mothership-master-plan.md) 1.29 (rings held without spokes), [ship-inside.md](ship-inside.md) (every kind of
place aboard, what stands in it and what it lacks).

<!-- planned files: data/ways/still.ron -->

## 0. In short

- **One network.** Every way is a row in one list of kinds: a street, a road, a tram, a lift, a belt. A second list says where each
  kind is laid. A third says what happens where two kinds meet. Everything else is worked out: the picture, the crossing, the signal,
  the directions, the timetable.
- **Three levels, and they stay apart.** Feet and bicycles on the grass level. Trams 9 m below it, hung under the deck. Cars, carts
  and craft on the lowest floor, 18 m below. Pipes and cables run inside the deck. Only lifts, stairs and ramps join the levels.
- **The one big change: the tram comes up off the floor.** On the floor, 16 tram lines would cut each of the 37 halls where the
  homes' craft stand, 592 crossings a ring. Hung under the deck there are none, and you look down into the halls as you ride.
- **Homes send very little.** All 16,005 homes of a ring make 286 pallets a day. Seven small carts could carry that. So the
  number of carts follows from how long you wait, not from the load: one cart to every 28 homes comes by each half hour.
- **Everything timed runs by the ship's clock.** Every computer works out the same tram and the same cart at the same place. No
  messages, nobody drives them, and the signal at a crossing is the timetable made visible.
- **First one line, finished completely:** home 1's own berth, out to the road, along one lane to the cargo hall under the first
  town, and back by tram. You send a crate and follow it all the way. Then the rest of the ring.

## 1. What there is today

| Piece | In the game? | Made from | Drawn or run by |
|---|---|---|---|
| Streets and avenues: sidewalk, planted strip, curb, road | Yes | `data/ship/streets.ron` (removed); widths in `data/ship/gen_rules.ron` (`path_min_m`) and `data/ship/shared_places.ron` (`path_m`) | `crates/humanity-ship/src/streets.rs`, `paved_ways.rs` (near) and `plot_floor.rs` (far) |
| Road lines, glowing stones, chalk, the colored lines to places | Yes | `data/marks/paths.ron` | `src/engine/path_stones.rs`, `way_lines.rs`, `street_art.rs` |
| The tiny trains on the sidewalks | Yes, as light | `data/marks/living.ron` | `src/engine/living_lines.rs` |
| Benches, taps, bins and notice boards along the streets | Yes, 2027-01-01 | `data/ship/street_things.ron` | `crates/humanity-ship/src/street_things.rs`, `src/engine/set_out.rs` |
| One hall filled as it is used: the town's workshop, hall 19 under the town hall | Yes, 2027-01-01 | `data/ways/sets.ron`, `things.ron` | `crates/humanity-ship/src/ways/sets.rs`, `src/engine/hall_sets.rs`, `set_out.rs` |
| Goods up into the town: a lift from hall 20 to the mall's yard | Yes, 2027-01-01 | `data/ways/goods.ron`, `things.ron`, `sets.ron` | `crates/humanity-ship/src/ways/goods.rs`, `src/engine/goods.rs` |
| Street lamps and trees | Yes | `data/ship/street_lamps.ron`, garden plans | `crates/humanity-ship/src/street_lamps.rs`, `street_trees.rs` |
| The tram: one line, one car, three stops, hung free from a beam under the deck (section 2.6) | Yes | `data/ways/kinds.ron`, `data/ship/tram_stop.ron` | `crates/humanity-ship/src/tram.rs` (the timetable), `src/engine/trams.rs`, `tram_look.rs` |
| The other 15 tram lines and the line round the ring | Only as bars in the Construction page's model | `trams`, `underside_ways` in `data/ship/gen_rules.ron` | `crates/humanity-ship/src/ship_gen/parts.rs` |
| Each home's lift, the town's two lifts and stair | Yes | `data/blueprints/structure_types.ron` | `crates/humanity-ship/src/lifts.rs` |
| The room at the lift's foot (the pod), 18 m down | Yes; its roller door is locked | `data/ship/home_pod.ron` | `crates/humanity-ship/src/ring_plots.rs` |
| Hall roads, lanes, yards, fire walls down there | Only as bars in the model; nobody can walk there | `underside_ways` | `ship_gen/parts.rs` |
| Spokes with lifts to the middle | Gone from this ship since 2027-01-01, with the spine (master plan 1.32). Drums with closed ends keep theirs | `structure` in `data/ship/gen_rules.ron` | `ship_gen/parts.rs` |
| Rails on the disc's back | Yes, as plain shapes | `discs.back`, role `disc_rail` | `crates/humanity-ship/src/ship_gen/fittings.rs` |
| Cars: three, made of boxes. They pass through walls, and a called car comes in a straight line | Yes | `data/vehicles/kits.ron` | `crates/humanity-systems/src/vehicles/mod.rs`, `src/engine/frame_collide_drive.rs` |
| Directions ("Guide me") | Yes, over doors, lifts and the tram | the ship itself | `crates/humanity-ship/src/route.rs` |
| Goods between homes | No. What you take from the ship's stores is yours at once | `data/ship/stores.ron` | `crates/humanity-systems/src/stores.rs` |
| A list of roads, rails and carriers with costs | **Nothing uses it** | `data/transportation.ron` (removed) | `crates/humanity-systems/src/transportation.rs` (removed), never started |
| Roads and rail tracks drawn by hand in the home editor | Yes: ribbons, and tracks with rails and ties | `road_nodes`, `road_edges` in a home; `data/blueprints/road_types.ron` | `crates/humanity-ship/src/home_structure.rs` |

So the same street's width stands in three files, a tram's numbers in two, and a road's in three. Nothing knows that a way is there to
carry something, and nothing checks that two ways fit where they cross.

## 2. The one network

### 2.1 The levels

```
  0 m     the grass: streets, avenues, sidewalks, bicycles, hand carts
 -1.2     ┐ the deck, 5 m: soil, then 3.5 m of steel trusses
 -5       ┘ with every main pipe, duct and cable inside
 -5..-9   the trams, hung under the deck. Their floor is at -9
 -9.2     the lowest thing of a tram: 8.8 m clear to the floor, and no posts
 -18      the lowest floor: halls with craft, roads, lanes, yards, pods
```

A tram hangs free, with nothing under it (section 2.6), so 8.8 m are clear below. The signs say 8.5, for a little sway and a bump in the floor:

| What goes under a tram line | Height | Fits under 8.5 m? |
|---|---|---|
| A cart, a car, a box truck | 2 to 3.5 m | yes |
| An F-22 on its wheels | 5.1 m | yes |
| The largest mining truck, body down | 7.8 m | yes |
| A walking machine as the plan allows at most | 9 m | no |
| A C-130 | 11.84 m | no |

The tall ones are not stuck. A tram line ends one street short of each end of the ring, so the first and the last hall have no tram
over them: tall things go round there, and use the lanes along the ring everywhere.

### 2.2 The kinds: one file

`data/ways/kinds.ron`. A row is a whole kind of way. To add a monorail, a moving walk or a real railway's track, add a row.

```ron
(
  kinds: [
    (
      id: "hall_road",
      name: "ways.hall_road",            // the word on signs and the map, from data/i18n/en.json
      level: Lowest,                     // Grass, Hung, Lowest, Deck, or Between for lifts, stairs and ramps
      across: [                          // what lies from one edge to the other, as data/ship/streets.ron has it today
        (to_m: 1.60, look: "cart_track", for: [Cart]),
        (to_m: 4.45, look: "deck_road",  for: [Car, Truck], runs: Out),
        (to_m: 7.30, look: "deck_road",  for: [Car, Truck], runs: Back),
      ],
      clear_m: 8.0,                      // kept free over it
      bend_min_m: 12.74, slope_max: 0.0,
      speed_m_s: 7.0,                    // 25 km/h: round the ring speed changes your weight
      moves: Driven,                     // Driven (by whoever is on it), Timed, Called (a lift), Flows (a belt, a pipe)
      goes_first: 40,                    // where two meet: the higher goes first
      bed: [(steel: 0.02), (rubber: 0.01)], // its layers, as data/blueprints/road_types.ron has them today
      parts: "hall_road",                // what it is drawn with: a small kit of pieces, repeated
      lamps: (every_m: 18.0, kind: "hall_lamp"),
    ),
```

The first kinds, with the real thing each is taken from:

| Kind | Room it takes | Speed | Taken from |
|---|---|---|---|
| Street, round the ring | 6 m: a shared lane of 4 m in the grass | walking, 25 km/h at most | home-grid 12.2; a fire engine wants 3.7 m (Manual for Streets) |
| Avenue, along the ring | 7.5 m; at a town 11.5 m | walking, 25 km/h at most | the same. 1.8 m of sidewalk takes any number of people without passing places (Approved Document M) |
| Cycle band, later; on a street only once no car stands at the kerb | 3.0 m, both ways | 25 km/h | one English county's table, up to 300 riders an hour (N9) |
| Hall road, round the ring | 7.3 m: a cart track of 1.6 and two lanes of 2.85 | 25 km/h | a lane is 2.74 m at the least, 3.66 for industry (TxDOT). Together it is still the 7 m a walking machine needs |
| Lane, along the ring | 7.5 m: one lane of 3.66, one way, and a footway of 3.8 | 40 km/h | home-grid 12.9 |
| Yard, between two homes' pods | 47 x 19 m | walking | a tow truck with carts turns round in 3.57 m (N5) |
| Tram along the ring | 5.9 m for two tracks, 4 m high, rails 1,435 mm apart | 20 m/s between far stops, 12 between near ones | home-grid 12.6. Bends of 25 m or more; old streetcars manage 10 m (N6) |
| Tram round the ring | the same, in the middle hall | 7 m/s, never over 10 | the spin: 10% of your weight at 7.3 m/s |
| Home lift, town lift, goods lift | as today | 1.0, 1.6, up to 1.6 m/s | home-grid 12.3 |
| Ramp, a helix | 33 m across, 10% at most | walking, carts | car parks; home-grid 12.3 |
| Belt | 0.8 m, only inside a cargo hall | 0.5 m/s (judgement) | a Euro crate is 600 x 400 mm (N3) |
| Rim car's track, inside a still ring | 4 m (judgement) | up to 543 km/h | Japan's test train has done 603 (N7) |
| Box track, on the still side | one 40-foot box: 12.19 x 2.44 x 2.90 m (N2) | walking | boxes without weight, pulled by a tug |

### 2.3 Where they are laid: one short file for a ring

`data/ways/ring.ron`. The ring is one pattern repeated: 64 blocks round and 36 pairs of rows along. So the file has about a dozen rows,
and the generator works out the rest, in this order; a later row gives way to an earlier one.

```ron
(
  beat_s: 60,                            // everything timed leaves on a beat: see 3.2
  lay: [
    (kind: "street",      at: EveryPairOfRows),
    (kind: "avenue",      at: EveryBlock),
    (kind: "town_avenue", at: EveryTown),
    (kind: "tram",        at: EveryBlock(nth: 4),             stops: EveryPairOfRows(nth: 4), ends_short: 1),
    (kind: "round_tram",  at: MiddleHall,                     stops: WhereItMeets("tram")),
    (kind: "hall_road",   at: EveryHall),
    (kind: "lane",        at: EveryBlock(but_nth: 4),         runs: ByTurns),
    (kind: "yard",        at: EveryPairOfHomes),
    (kind: "home_lift",   at: EveryHome),
    (kind: "town_lift",   at: EveryTown),
  ],
)
```

**No list of ways is ever stored.** "Which ways are near me?" is arithmetic on your place, as it already is for which home stands on a
plot. Written out, one ring would be 52,847 places and 57,359 ways. As a rule it takes no memory, and a ship of any size costs the same.
Only what breaks the pattern is listed: towns, the three rows kept free, the pasture.

**In the app,** the Construction page gets a list of these rows beside the ship it already draws: change a width or a stop there, or in the
file with Notepad, and the ship follows.

### 2.4 What happens where two ways meet

`data/ways/meets.ron`. Rules in order; the first that fits is used. Where none fits, the generator stops and says which two and where.

| | What happens |
|---|---|
| **Street and avenue** | Level. The avenue's sidewalks go on across. People on foot first, then wheels |
| **Street and lift or stair** | The lift stands in a plot or a hall beside the street, never in it. Its door has 1.5 m of free floor before it |
| **Street and tram, road and street** | Never. They are on different levels, and only lifts, stairs and ramps go from one to the other |
| **Road and lane** | Level, with a stop line and corners for a box truck (12.74 m). What needs longest to stop goes first: craft, walking machines, trucks, cars, carts |
| **Road and tram** | The road goes under, with 8.5 m of room |
| **Tram and tram** | Level, by the clock: each line has its own seconds in which the crossing is its own. The generator works all of them out and refuses a timetable where two overlap. What the crossing looks like in a hanging beam: section 2.6 |
| **Tram and lift** | The platform is one of the lift's stops |
| **Lift or ramp and a floor** | It takes its hole in every floor it goes through, from one shape, so the floor and the lift can never disagree (`lifts::floor_openings` today) |
| **Pipe and anything that moves** | Never in the same space. Mains stay in the deck and come down only in a home's trunk or a shaft. A lift's shaft holds no lines but its own (the lift code) |
| **Pipe and pipe** | As today: `data/piping/run_rules.ron` |
| **Belt and people** | Over their heads, 2.1 m clear at least, or under a step-over. Belts exist only in cargo halls |
| **Any way and a fire wall** | A door that stands open and shuts by itself on an alarm: 3.66 m wide for carts and cars, 7 x 9.5 m where machines walk |
| **Something timed and fast, where it must share a floor** | Gates that shut 20 s before, the least a real crossing may warn (N8). On our ring none is needed |

### 2.5 The code

| Part | Does |
|---|---|
| `crates/humanity-ship/src/ways`, `kinds` and `lay` | Reads the files. Answers "which way is this?", "what is near?", "where does this one meet that one?" |
| its `lowest` and `halls` | The lowest floor as arithmetic (halls, strips, lanes, fire walls and their doors) and as shapes, from `data/ways/halls.ron` |
| its `walk`, `plan` and `halls/signs` | The way on foot over that floor, what a map draws of it, and its numbers and boards (`data/ways/signs.ron`) |
| its `carts`, `things` and `cargo` | The carts' rounds by the clock, what stands and moves down there as boxes, and the cargo hall (`data/ways/carts.ron`, `things.ron`, `cargo.ron`) |
| its `check` | Proves one block and every exception: nothing overlaps, every home reaches a hall and a stop, the clock's crossings are free. Part of `just validate-data`, so a modder hears it in seconds |
| its `runs` | Today's `tram.rs`, for anything timed: a tram, a cart, a rim car |
| `route.rs`, as it is | Walks the network's crossings (4,672 a ring) instead of every door of the ship, and the rooms' own floors only inside buildings |
| `src/engine/ways_look.rs`, `carts.rs`, `cargo_hall.rs` | Draw the halls in sight, the carts near you and the cargo hall; `carts.rs` also lets you ride and makes a cart wait |
| `crates/humanity-systems/src/parcels.rs`, `src/engine/parcels.rs` | What you ordered from the ship's stores and what you gave back, on its way by cart, kept in your save |

The server has the same crate. It knows where a tram is, as today, and where a road allows a car its speed.

### 2.6 The hanging tram

The operator, 2027-01-01, of the tram's picture: "could we have the tram actually hang without the exposed rain underneath? Could it be like a
maglev or something on the ceiling that can transition around to the bottom? That way it'd be easier to see everything around?" and "We should
definitely have a way of increasing the torque pushing the car however we do that."

Checked against the code 2027-01-01; not yet looked at in the game.

- **One hollow beam** under the deck, 1.3 m wide and 1.05 m high, with a slot of 26 cm in its underside. It hangs on every beam of the halls' ceiling,
  5.5 m apart. The car hangs from two sleds that run inside it, as the hanging railways in Chiba and Dortmund do. No bridge, no posts.
- **Permanent magnets carry it.** Like poles in the sleds and along the beam push each other apart, with no power at all. A test line in Xingguo,
  China, runs so since 2022, 800 m long ([China Daily](https://www.chinadaily.com.cn/a/202208/10/WS62f30986a310fd2b29e71556.html)). Fixed magnets
  alone hold nothing steady in every direction (Earnshaw), so small wheels at the sides keep the sled in the middle. If the power fails, the
  car still hangs; a brake in the beam brings it to rest, and its battery takes it to the next stop at walking pace. The sign at the stop says it in one line.
- **A long motor in the beam** pushes and brakes. Its numbers are in `data/ways/kinds.ron`, and the timetable follows from them (`Motor::push` in
  `crates/humanity-ship/src/tram.rs`): a weaker motor or a heavier car makes a longer ride. The timetable is a full car's, so it holds for every car.

| | People | Goods (planned) |
|---|---|---|
| Empty and load | 14 + 10 t: 80 people, or 20 in power armor of up to 500 kg | 10 + 30 t: one sea box |
| Hardest start, for who stands | 1.2 m/s2 | no limit but the load's own |
| Push for that on the level | 29 kN of the motor's 35 | 35 kN give 0.88; with the boost, 1.2 |
| Uphill 10 in 100 | 23 kN more: 0.48, or 1.2 with the boost | 39 kN more: needs stronger coils there |
| Up to 20 m/s on the level | 25 s, 250 m | 34 s without the boost |

The weights, the motor and the magnets are sized by judgement: about 3 m2 of magnet under a full goods car, carrying some 140 kN a square metre.

- **More push, three ways:** the boost (1.8 times, for 20 s at most, then the coils are hot); stronger coils in the stretches that need them, as rows with a
  place along the line (planned, with the first slope); and a longer row of magnets on a car or two cars coupled (goods).
- **What a start takes.** 24 t at 20 m/s hold 4.8 MJ, 1.3 kWh, and the start asks for 380 kW at its peak. Braking puts about four fifths of it into
  a flywheel at the stop, and the next start takes it out again, so the ship's net sees some 50 kW a car and no jolt when several start at once.
  That is a load like any other: it joins the ship's power with the wired ship (planned).
- **The car:** glass from the knee up and at both ends, and a strip of glass along both edges of its floor. Benches of three seats on arms, with room to stand at the
  glass between them. Doors 1.6 m wide and 2.2 m high. It sways by about 2 cm at full speed, for the eye alone; not with "Reduce motion".
- **Platforms stay as they were,** and their heights. Nobody can step off one: their glass doors open only where a car stands.
- **Pipes and ducts** that run round the ring step up over the beam and down again (`steps_over` in `data/ways/halls.ron`), for the beam hangs where they ran.
- **Where two lines cross** (rung 2): the slots cross, so the beam there is four corners, each hung by itself. A sled is 3.6 m long and bridges the 26 cm gap.
  By the clock, as section 2.4 has it. **A switch:** a straight piece of beam and a bent one hang side by side on a slide. It moves 1.6 m in 8 s, and nothing goes until it is locked.
- **Down to a floor:** the beam may come down a slope and the car hangs level all the way, so a line can go from the ceiling to any platform without a change of track.
- **What it costs.** Fewer draws than the bridge had: ten pieces for a whole line, and the hangers and lamps of each hall near you. To be measured in the first game that holds it.

**The run along the outside of the hull** (a rung of its own, when the inside works). The operator: "Now that'll be a beautiful trip. Also something I bet players would
love to see happening while looking from another spacecraft or something. We really want to make the ship look lived in and a place people really want to live."

- **It can be done:** the ring's outer face is a bare cylinder with no still shell round it: the hull 20 m below the town's floor, its skin of plates 2.5 m off that, 2,344.9 m from the axis.
  Down is away from the axis there too. The same car hangs under the same beam. What stands proud of the skin are amber lamps, in pairs 4 m off it and 2 m past each end.
- **Out and in.** In the last hall at the bow the car stops in a short piece of beam with a lock round it. That piece goes down through the floor like a
  lift, about 2 minutes. It can't go round the rim: a still ring 70 m wide stands between the two turning ones, 5 m from each, and the hull passes it at 150 m/s. So the lock
  stands well inside the end wall, clear of the plate that runs in the still ring's slot (8 to 14 m below the town's floor), and the line outside ends before the last 20 m
  of skin, which wear the warning stripes. At the stern it comes in the same way. The lock fits closely round the car, and its air is pumped back.
- **Along the hull** 2.6 km at 20 m/s, 2 minutes 40. With both locks about 7 minutes, and back by the line inside. It runs under the town avenue, where no home's craft leaves.
- **Under the glass** the whole sky goes by every 96 s, the ring's own turn, and near a planet the planet. Who gets dizzy turns the floor's glass milky, for themselves.
- **From a craft** it is a row of warm windows gliding along a lit beam: at 1 km the car is some 20 pixels long, at 5 km a few. Beyond that it is a few of the
  hull's own lamps with a place that moves by the same clock, and a pair of amber ones at each end, which out there already mean "this moves". (The hull's numbers are from Ship design, who made it
  and wants to be asked before this rung.)
- **What else would say from outside that people live here,** cheapest first: windows that go on and off with the hour, in the ring's two end walls; the lamps round a berth's hatch that come on before it opens,
  and a home's craft dropping out or coming in by the clock; a small lift with its lamp climbing an end wall; two people in suits with a work lamp at a panel, and their crawler; a
  glass room under the hull halfway along the line, where one gets off and looks. Each is a row in a file and a few draws; none needs a simulation.

### 2.7 How heavy, how big, and where

The operator, 2027-01-01: "We could transport a giant mech that weighs 100 tons. We also want to do people and maybe small human sized power armor. Then there's various cargo."

| Class | Where | Load | With what carries it | Largest thing | Speed |
|---|---|---|---|---|---|
| **People** | hanging tram | 10 t | 24 t | 1.5 x 2.2 m, through its doors | 72 km/h |
| **Goods** | the same beam, a goods car | 30 t | 40 t | one sea box, 2.44 x 2.59 x 6.06 m | 72 km/h |
| **Heavy** | the lowest floor, on a flat carrier with 24 driven wheels (planned) | 150 t | 185 t | 6 m wide, 7.3 m high on its deck of 1.2 m | 5 km/h loaded |
| **Walking by itself** | the lowest floor | 100 t | | 6 m wide, 8.5 m high | 5 km/h |
| **On the grass** | streets | 5 t | | a cart, a car, an ambulance | 25 km/h |

- **So the tram's beam is made for 40 t** and never for a mech. Shipyards move their blocks on such carriers, slowly, and they steer every wheel.
- **Height.** The halls are 12 m clear under their pipes, and nothing crosses a hall but the trams: 8.5 m. So 8.5 m is the height of every heavy way, and the one
  number a builder of mechs has to know. What is taller kneels or lies.
- **Along the ring there is no door at all,** and the hall road is 7.3 m wide: everything heavy fits today. **Across the strips** it doesn't: a lane is 7.46 m wide, but its doors
  in the fire walls are 4.5 m high. One lane in eight, one beside each town, becomes a **heavy lane**: doors 8.5 m high, its lamps up at the ceiling.
  The other lanes stay low: what goes through them is a cart or a truck.
- **No heavy lift is needed between hall, cargo hall and yard:** they are one floor. What goes off the ship goes through the lock under a town centre, which is 12 m high and 18.6 m long
  ([home-grid.md](home-grid.md) section 11.8), set down there by the same carrier. That lock's arm is the one thing to size for 200 t.
- **The floor.** A foot of 2 x 3 m with 100 t on it presses with 164 kN/m2 standing and about 300 walking. The carrier spreads its 185 t to 45. So hall roads and heavy lanes are
  built for 300 and marked by a stripe of their own; berths and the rest for 50, where a heavy mech stands on its carrier or on plates. It isn't let onto the grass: the deck there carries 5 t
  on wheels beside the soil (these floors are judgement; the deck's own sums have to take them). In the game such an edge stops a mech as a kerb stops a wheel, and says why.
- **Who waits for whom.** The 2,259 boxes a day never come under the homes (section 3.1). In a hall a carrier takes the road's two lanes, 7.3 m, and the
  carts' track beside them waits: the clock gives each carrier its stretch, from crossing to crossing, before it sets off. From one crossing to the next, 228 m, takes 165 s at 5 km/h, and a cart loses no more than that.
  Two carriers never meet, for the second is given its stretch when the first has left it.
- **One small file,** `data/ways/loads.ron` (since 2027-01-01): each class with its load, height, width and speed and the kinds of way it may use. Nobody can allow there what doesn't go through: a class
  higher or wider than its way is refused by name (`crates/humanity-ship/src/ways/loads.rs`). White signs with a red ring say how high and how heavy: over every door into a lane (4.4 m, 40 t), and on
  the lowest row of the boards over the hall roads (8.5 m, 185 t). Those boards hung 4.6 m over the road, and hang at 8.7 m now. Vehicles, lifts and "Guide me" read the file when there
  are vehicles that don't fit everywhere (planned).

## 3. What moves, and how much

### 3.1 The sums

One crate out and one back a week for each home is the fleet study's figure, and the crate is a real one: 600 x 400 x 280 mm. The game
has one a day out and one a day in at each home instead (`crates_a_week` in `data/ways/carts.ron`, 2027-01-01): with the study's figure a hall's
crane would put one away every 12 minutes, and with this one every 100 seconds, close to the 72 it can do. The table is the study's.

| On one ring | |
|---|---|
| Crates | 4,573 a day, one every 19 seconds |
| On pallets, 16 crates each | 286 a day; 36 at each of the eight towns |
| In one hall | 124 crates, 8 pallets |
| Carts needed for the load | 7 |
| Carts needed so that nobody waits more than half an hour | 576, each going round its own 16 yards and 28 homes |

**So waiting decides, not weight.** Real factories run the same way and call it a milk run: a small tow truck on a fixed round, whether
there is much to carry or little. Carts nobody can see are not worked out at all, so 576 cost no more than one.

**The big traffic is elsewhere.** Building the next ring takes 2,259 boxes of 25 tonnes a day, one every 38 seconds, and as many empty
ones back. They move on the still side, from the yard to where the ring is laid, never under the homes. That holds because
a new ring is laid beside the disc ([mothership-master-plan.md](mothership-master-plan.md) 3.22.5), and not for one laid farther forward. That is the hall for a
stream: always something gliding past, and every box is a real part of the ring.

Freight under the homes is no invention of ours. Switzerland planned it between its cities: tunnels 6 m across, small cars with two
pallets each, 30 km/h, nobody at the wheel (N11).

### 3.2 The clock drives it

- **The tram's way of working, for everything timed.** A moment goes in, a place comes out. Nobody drives, nothing is sent, and whoever
  joins sees what everybody sees. It works for the one tram today.
- **The beat.** Everything leaves on a whole minute of the ship's clock. So every crossing repeats, and can be proved free once.
  Railways plan their regular timetables the same way (N10).
- **A cart meets a person.** It slows and waits, on your own screen, and catches up after. Two people may see it a few metres apart for a
  while. That harms nothing: what it carries is in the books, and the books do not wait for the cart. A tram never meets anybody,
  because nobody can be on its track.
- **What is in the crate is real.** A crate on a cart stands for something in the game's books: taken from the stores, given back, or
  sent by hand. Nobody sees whose it is, only you see your own. The server keeps one line for it and drops it on delivery, as
  [ship-homes-and-logistics.md](ship-homes-and-logistics.md) 5.10 has it.
- **No money anywhere** ([ship-stores.md](ship-stores.md)). No fee, no fast lane for pay.

## 4. The rungs

Each is finished and seen in the game before the next.

### Rung 1: one line, complete

Home 1's berth, its yard, the road in its hall, the lane under the next avenue, and the cargo hall under the first town; back up by lift
and home by street or tram.

| Step | What is built | How you see that it works |
|---|---|---|
| **1a** | The three files and the code behind them. Today's streets and the tram move over, and the old files go | Nothing looks different. Pictures before and after are the same. Widen a street in the file, save, and the street widens |
| **1b** | The lowest floor from home 1 to the town: yard, hall road, one lane, its doors, lamps, signs. The pod's roller door opens | You take your lift down, open the roller door and walk to the town under the homes |
| **1c** | The cart on its round | It comes by every half hour, stops at your shelf, waits if you stand in its way. You can ride on it |
| **1d** | The cargo hall: 110 m of the hall under the town's street, 55 m wide, with real boxes, shelves, one crane, one lifter, one belt. A crate has its books | You put a crate on your shelf. You follow it, or the dot on the map, to the hall. The crane lifts it into its place |
| **1e** | The tram comes up off the floor. Platforms at the town stair's third landing, 9 m down | You ride with the halls and their craft below you. Under the line, the road is open from wall to wall |
| **1f** | Directions and the map know it all | "Guide me" takes you down, along and up again. The board says when the cart and the tram come |

**Two things the floor itself decided, 2026-12-31.** The cargo hall was first planned 142 m wide, across two halls. The homes' pods stand in the
strip between them, so it is one hall's piece. And the tram keeps its one track and one car in rung 1: the platforms stand on one side
of the line, where the towns' stairs are, and nobody could get on from a second track. It comes in rung 2 with the cars that need it.

**Rung 1 as built.** Checked against the code 2027-01-01.

- **Where.** Home 1's pod opens on its strip, 19 m wide between two halls of 55 m. The carts' round number (8, 0) passes it. The cargo hall is hall 19 (counted
  from the glass end, as the walls say), the piece of it just before avenue 1: 55 x 47 m beside the hall's road, not the 110 m the plan had. A cart drives
  in from the lane, stands at its dock, and turns out again. People come in by a door from the yard beside it, which is also where the town's tram stop comes
  down (`town_doors` in `data/ways/ring.ron`), right by the place to watch from: 266 m from home 1's pod, about 210 m from the tram stop.
- **The cart** comes by every 30 minutes at the same minute, 1 m/s where people walk and faster in the lanes. It stops at a shelf only where a crate comes or
  goes. Who stands in its way makes it wait, on their own screen; it catches up later.
- **The cargo hall** keeps 928 crates in one rack and 145 pallets in the other. The crane puts one thing in and takes one out every 72 seconds, and
  takes the crates off the cart and puts the next ones on it. The lifter does a pallet every 160 seconds. Which thing is where follows from the clock alone.
- **Your own crates.** With Deliveries on "By cart" ([ship-stores.md](ship-stores.md)), what you take at home comes with the next cart that can still load it, and what you
  give back stands on your shelf until the cart takes it. The map shows your crate wherever it is.
- **The tram** hangs 9 m down, free, with nothing under it since 2027-01-01 (section 2.6). Its stop's foot is a room of its own on the lowest floor with a door to the hall.
- **Directions.** The lowest floor is one place in `route.rs`. A walk over it is worked out (`ways/walk.rs`): the doors nearest to where you are or to where you
  go, the strips down their middle with a step
  aside of every pod, the halls beside their road, or along the fore wall between two places there. A stop's own door leads into the stop, never into the
  yard behind it. Over many halls it takes the doors on both sides of a joint, 5 m apart, or the next lane.
- **Signs.** Each hall's number stands 1.7 m tall on both its walls. Before every avenue a board shows a crate and a tram, each with an arrow. A tram's
  picture hangs over every door that leads to a stop.
- **Light and colour.** No day gets down there, whatever the distance. All the lamps together give a floor the same light everywhere
  (`even_light` in `src/engine/ways_look.rs`, `HALL_UNDER` in the shader), and the lamps near you cast shadows: those of the hall or strip you are in, and
  the next one's from 4 m before its wall. They send nothing up, and inside a closed room they are off. A band of colour as high as a cart runs along the walls,
  blue in the halls and green in the strips, and the ground before every pod is painted like the carts' way.
- **When the next one comes** is a line on your screen where you stand at a shelf, in the cargo hall or at a tram stop, not a board on the wall.
- **Sounds.** What runs hums softly from where it is, higher the faster it goes (`data/ways/sounds.ron`, `src/engine/drive_sound.rs`), with the ship's ambience.
- **Doors at the stops.** The fire walls have a door at every home's yard, so under a town, where nobody lives, there was none for 130 m. A strip where a tram stops has the same doors into both halls.
- **Joints.** 18 m down the plates of the ring's floor are 43 cm longer than the plane's numbers say, so whatever crossed a joint would skip that far. What moves (the eye, people, the carts) is drawn up to 21 cm farther round over the last 6 m before a joint and as much less after it (`Floor::over_a_joint`), so nothing skips; walls and floors stand where they did.
- **Who gets into a pod.** The household and whoever it let in. Its roller door (`style: "roll"`) is shut until somebody opens it, and it opens on the
  screen of the one who did: on everybody else's a pod is a closed shell. The server holds the same line for a changed game
  (`ring_plots::PodRooms`, who-may-come-in.md section 4): a step into it without leave is not taken. The yard before it is everybody's.
- **The home editor's own roads and rails** (section 7, step 1a) are one graph: points, and stretches of a kind of
  `data/blueprints/road_types.ron`, where a rail track is one kind more, with its gauge and its ties. It is drawn with its
  rails and ties on a bed of stone, and it bends like a road. These stay a home's own, apart from the ship's ways: a path in
  somebody's garden is drawn by hand and belongs to the home.
- **Still missing:** the line costs more than section 5 allows. That is mended before rung 2 starts, and the simplest setting is measured then.

### Rung 2: the whole ring

Every hall, lane, line, stop and town from the same rows, the trams' second track, and the tram round the ring. **You see it** by riding round the ring, 14.6 km,
getting out at any of the eight towns and walking home under any street. **Checked** by a walk, worked out, from every home to every town.

**And signs of use** (the Orchestrator, 2027-01-01, on seeing the first pictures: the walls and floors are very clean): tyre marks at the docks and
where carts turn, a worn edge on the kerbs, a broom in a corner. Rows of data like the halls' other parts, near the eye only.

### Furnishing: the things along the streets

Asked for by the operator on 2027-01-01 ("We need to finish fully furnishing everything with rooms, logistics, machines, piping, etc."); the whole list of what
is still bare is [ship-inside.md](ship-inside.md). Checked against the code 2027-01-01; not yet looked at in the game.

- **One file, no list.** `data/ship/street_things.ron` has a row for each thing: which machine of `data/machines/catalog.ron` it is, on which kind of
  street, how far across, which way it faces, and where along. The rule (`crates/humanity-ship/src/street_things.rs`) gives those near a place, on every ring, as
  the lamps' does. Nothing of it is sent or saved.
- **Benches first.** On the towns' avenues four between two streets, on both sides under the trees, each in a bay 2 m long where the planted strip is paved
  (`openings_m` in `data/ways/kinds.ron`). More than half of a strip stays planted. On the streets between homes a bench stands beside a lamp about every 55 m, in
  the grass, first on one side and then on the other.
- **Bins at the corners, taps by the gates, notice boards beside the town halls' doors,** in the benches' oak and dark iron (models of our own by Homes and gardens,
  2027-01-01). Nobody can drink from a tap or read a paper on a board yet. A row whose machine an app does not have stands nowhere, and the game's log says so.
- **Bicycles belong on the squares:** their stand is 1.8 m deep and a planted strip 0.85 m.
- **You sit down with the use key,** you cannot walk through them, and others see you sit there (`src/engine/set_out.rs`, by the same rules as the furniture of
  an open home).
- **What it costs.** Those within 90 m are drawn, about forty in a town's street, each kind with one set of shapes and materials. To be measured with the lamps'
  shadows before more is added.
- **Where nothing may stand** is checked by the tests: front walks, gates, berths, lamps, the mouths of streets, the hedges, and the line where the floor bends.

### Furnishing: the tram stops

Their halls and the lifts' foot were long bare corridors with a few chairs (Homes and gardens' walk of 2027-01-01 counts them among its ten
worst places). Since that day:

- **The line is a map on the wall** of all three rooms of a stop: every stop where it lies along the line, its pictures (a tree for a green, a star
  where the ring ends in glass, the town hall), a red ring where you are, and how many minutes the ride to each other stop takes. The trams go along
  it as they do outside, by the same clock. On the platform aft lies on the map where it lies for who stands there.
- **Boards with pictures and arrows** lead to the trams, the lifts and the stair, one before you whichever way you walk, and each door has its own
  picture over it. At the foot they say which hall is behind the door, by its number.
- **One list for every stop:** `stops` in `data/ways/signs.ron`, as every stop is built from one file. Where the stops lie, how long a ride takes
  and which hall is behind the door is worked out (`crates/humanity-ship/src/ways/halls/signs/stops.rs`).
- **What it costs.** One draw for all the signs of the stop you are in, and one for each tram on each of its three maps (`src/engine/stop_signs.rs`).
  Nothing where no stop is within 60 m, and nothing is sent.
- **Not there yet:** a sign on the glass head on the square, which is over the deck, where these paints are not loaded.

### Furnishing: one hall filled as it is used

"The hall itself is a fine building with nothing in it" (the session that leads the ship's work, 2027-01-01, of the tram's picture): one hall is filled first, and
the rest when it is right. Checked against the code 2027-01-01; not yet looked at in the game.

- **The town's workshop,** the cell of hall 19 under the town hall and its square. The lower door of the town's tram stop opens into it, every tram out of town
  looks into it, and no home has its berth there. It is what a town mends, makes and keeps for everybody. On one side a cart's tug stands on a lift table under a
  crane, with benches, tools, a vise, shelves and a cup beside it; behind the wall are four runs of pallet shelves, a good three quarters full. On the other side are
  lockers, a notice board, a tap, bicycles, a kitchen counter, tables with chairs and two couches; behind them the machines that make things, and what they made: benches for the streets and stalls
  for the market. A loader stands at its charging post, and the free ways are painted on the floor.
- **One file, two kinds of rows.** `data/ways/sets.ron` has each set as rows told from its cell's corner, and a list of where each set stands. A `Machine` is a row of
  `data/machines/catalog.ron`: it goes with what stands near you, as the benches on the streets do, so its seats are for sitting. A `Thing` is a few blocks of
  `data/ways/things.ron`, and all of a set's things become one shape for each material, so two hundred pallets cost about a dozen draws. A `Lot` fills places by
  lot, the same on every computer.
- **The ways stay free,** and a test says what stands in one: the walk along the fore wall, the road, 5.5 m across the hall from the tram stop's door, the same at the
  other end, and 4.8 m through the middle for the loader. Another says what stands in something else, or hangs in the air.
- **What it costs.** Nothing where no set is within 140 m, and nothing above the deck. Near it about a dozen draws for the blocks and up to about 200 for the 96
  machines; none of it is sent to anybody or saved. To be measured in the first game that holds it. If the machines are dear there, the ones behind the walls go first.
- **Next from the same file:** the other halls under the towns.

### Furnishing: the homes' berths and yards in use

Every home has a berth in the hall under it, 21.5 by 30 m with a yellow line round it, and 16,005 of them lay bare. Checked against the code
2027-01-01; not yet looked at in the game.

- **Seven ways to use one,** and one in four stands empty: a car under its cloth, a small craft on three legs, another under a cover, a mech being built in
  a frame with its second arm on trestles, a boat keel up that somebody paints, shelves of stores, and a corner with couches and a table to play table
  tennis at. They are sets of `data/ways/sets.ron` like the town's workshop, told from the berth's own corner.
- **Dealt by lot** from the home's own place in the ring (`homes: deal`, each set with how often), so the same neighbour has the same thing today and
  tomorrow on every computer, and nothing of it is sent or saved. Your own berth stays free: it is yours to fill.
- **The yards behind the pods, too,** in the strips: water tanks, tools for the garden, a workbench, stores, a bench with a table, or panes for a glasshouse,
  and three of 17 stand empty. Every pod, your own too, has ribs and a green band on its refuge with air bottles beside it, the pipes that feed it, and on its roof what
  cools its machines; before, it was three grey boxes. A test drives the carts past all of it.
- **A place more is a row more:** each of the three (`berth`, `yard`, `pod`) is a row of `homes` in `data/ways/sets.ron` with where it lies, how big it is, from how far
  it is seen and what is dealt.
- **Smooth shapes, new.** A boat is no box. A `smooth` row in `data/ways/things.ron` is a body told by a few cuts across it, each with its width, foot and top
  (`crates/humanity-ship/src/ways/smooth.rs`); a cloth is the same, hanging, with folds. Four to eight cuts make a boat, a cover or a craft.
- **What it costs.** All berths with the same set share its shapes, so more homes cost no more memory. Berths are drawn to 110 m round the ring, yards
  and pods to 75 m, and half as far along the ship, where the walls hide the rest; they fade out over the last fifth. Their machines are drawn to 45 m. Nothing above the deck. To be measured in the first game that holds it.
- **The walk along the homes' wall stays free,** and a test says what stands over the line or in something else.
- **Next:** a craft of the ship's own designs in place of the plain one (Ship design and films), and the player's own things on the player's own berth and in their yard.

### Furnishing: goods up into the town

Nothing came to the town before: the carts serve the homes alone. Checked against the code 2027-01-01; not yet looked at in the game.

- **The goods lift** (while the ship is attacked its mover stays below; attackers go round its house and the pallets' stands, in a game and on a server) comes up in the mall's service yard, by the shops' stores, 11 m before the ground that the barracks' stair needs
  ([home-grid.md](home-grid.md) section 11.8), and goes down into hall 20, into the half that is no home's berth. In the hall its shaft is open above a person's
  height, so one sees the pallet go up.
- **A low mover** comes out of the store in the hall with a pallet on its back, rides up, sets the pallet on one of five stands by the street, and takes down one that
  has been unpacked since. A pallet comes every 4 minutes and stands there 16, half unpacked after five and empty after eleven.
- **By the clock alone** (`crates/humanity-ship/src/ways/goods.rs`), as the trams and the carts: everybody sees the same pallet, and nothing of it is sent or saved.
  The mover waits for whoever stands in its way, on that person's own screen (`src/engine/goods.rs`).
- **It carries goods alone.** Its doors open only where its platform is, and nobody can step in: people have the two lifts on the square. So no floor needs a hole.
- **What it costs.** Nothing farther than 90 m away. In the yard about 50 draws and in the hall about 20, no lamps of its own. To be measured in the first game that holds it.
- **The yard's guard gun and the attack there** keep their lines: 2.1 m stay free between the lift and the stands.
- **Next:** the goods on the mall's shelves go up and down with what comes (Homes and gardens), and the other seven towns, one line each in `data/ways/goods.ron`.

### Rung 3: from ring to ring, to the disc, and out

- **No spokes, nothing across the middle.** The operator, 2026-12-29: "No ships could fly through that". Done 2027-01-01, with the spine
  (master plan 1.32): on a ring open at both ends the generator lays no hub, spoke or lift to the axis, and no lift up the edge wall.
  The middle is empty from the bow to the disc, and no way of this plan uses it.
- **The rim car.** The still ring between the two turning rings has a track round its inside. A car holds on to the turning ring, lets go,
  and brakes along the still one for two and a half minutes while your weight fades from all to nothing. Then it speeds up again the
  other way to meet the other ring. Five minutes from ring to ring. The braking always takes 78% of one turn round the ring, whatever its
  size; only the time differs (151 s here, 75 s in a ring a quarter the size). So the time is worked out from the radius and stands in no file.
- **To the disc:** the third still ring is clamped to the disc, so from there you float or ride a cart.
- **The bow ring is reached through the stern ring,** because the still rings do not touch each other:
  disc, third still ring, stern ring from end to end, middle still ring, bow ring. For a person that is about ten minutes of moving. For
  freight it is the bow ring's 286 pallets a day, both ways together, one every five minutes. Two lanes, one each way, and one tram line along
  the stern ring are laid for this through traffic, with a tram on that line that stops only at the two ends.
- **The hall of boxes behind the docks,** for the next ring's parts, with the disc's rails as rows of the same files. Freight for the homes goes the
  same way as people. Nothing of it runs along the spine.
- **You see it** by going from your home to the disc's docks without one loading screen.

### Rung 4: your own car

A better 1975 Nova first, then the roads for it. It stands in your own hangar below the home, keeps to the road, stops at walls, and comes
when called by the roads and not through the houses. Others see you drive. The map shows the way. **You see it** by driving from your
hangar to the far side of the ring, 7.3 km, in about 17 minutes at the 25 km/h the spin allows.

### Rung 5: towns on Earth

The same kinds and the same meeting rules, laid by real maps instead of by our pattern: a street in Silverdale is a row with its real
width. The bridges, signals and level crossings we do not need aboard are needed there. Real trains come here, as rows, when the operator says so.

## 5. What it costs

Budgets, to be measured at each rung; a rung that goes over is mended before the next one starts.

| | A strong PC (RTX 4070) | A weak one (the simplest setting, aiming for 20 pictures a second) |
|---|---|---|
| Graphics card, a frame | 0.8 ms at most | 1.5 ms of its 50 |
| Processor, a frame | 0.2 ms | 0.5 ms |
| Draws | 40, each a kind's part repeated | 15 |
| How far carts and trams are seen | 400 m | 80 m |
| Lamps that light | 14, as the tram's tunnel today | 4 |
| Memory for shapes | 4 MB: about 30 parts | 1 MB: plain boxes |
| Memory for the network | none, it is worked out | none |
| Sent over the network | nothing for what moves; one short message when you send something | the same |

**Measured 2027-01-01, 13:35 to 14:14**, on an RTX 4070 and an i7-8700K at 2560 x 1387, in a game that had run for two minutes or more:
what one picture usually takes, in milliseconds, the whole frame.

| Place | Everything at its best | The simplest setting |
|---|---|---|
| The homes' street over the line | 42.8 | 22.2 |
| The hall at the town's stop | 39.2 | 21.6 |
| Riding the tram | 46.8 | 22.8 |
| The hall road under the town | 43.5 | 25.7 |
| The cargo hall | 37.3 | 23.3 |

That is 21 to 27 pictures a second at its best and about 39 to 46 at its simplest. **The processor sets the pace in every one of these places**, above and
below the deck alike, so the line is not what slows the game; but what is spent down there on things nobody sees is still waste:

- on the processor, at its best: the lawns over the deck, 5.9 to 8.4 ms; handing the frame to the graphics card, 3.4 to 6.4; the people, 3.5 near the
  town; on the hall road screens 2.6 and pictures of rooms 2.5; what floats in the air, 1.4 to 1.8. (Some of it may be waiting for the card
  and not work: it is booked to whoever asks next.)
- on the graphics card, at its best: the scene, 8 to 15 ms (20 on the street); the lamps' shadows, 3.0 to 3.7 below the deck. **That is more
  than the 0.8 allowed**, and it is the largest thing to make cheaper. The halls' shapes take 13 to 31 MB instead of 4.
- since these were taken, 2027-01-01: a screen over the deck is not drawn from under it (`before_you` in `src/engine/screens.rs`), nor are the lawns
  that nobody below can see. Not measured yet.

**How to measure it again:** let the game run for two minutes before the first place counts. For its first ninety seconds it is still loading on up to
ten of the computer's twelve threads, and the first three places of one run came out at 75 to 83 ms that way. And look for hung commands
first: the numbers that stood here in the morning were taken beside one that held one and a half cores.

- **Nothing below is drawn from above, and nothing above from below.** The closed-room rule the tram's halls use today
  (`src/engine/closed_rooms.rs`) took 12 of 20 ms off a frame there. Since 2027-01-01 it holds for the lamps too: one over the deck lights nothing below, and its
  shadows are not drawn (they were half of the sharp ones: 35 faces and 48 million triangles a picture in the goods store). The open halls are far longer, and need a limit of their own. A hall
  curves up with the ring, so its own ceiling hides everything past about 480 m. A lane along the ring is straight, so there the
  distance in the table is the limit.
- **Two ways to run it.** Full: carts take their time, a full shelf waits. Simplified: what you send arrives, and the carts are there to look
  at. The full way is a rule of play and costs nothing to draw, so a weak computer can have it too.
- **Every reuse** of worked-out ways obeys the Dev page's one switch.

## 6. What it means for its neighbours

- **Plots and fences.** No way needs a fence. The fences between homes are going (Homes and gardens, `claude/no-fences`): one may walk through the
  gardens, and who wants a fence round their own can still choose one. So no public way is laid across a plot, and "Guide me" keeps to the
  streets: a garden is a neighbour's that anybody may cross, not a way.
- **The 1 m of green between a plot and its street stays 1 m** (`VERGE_M` in `crates/humanity-ship/src/ring_plots.rs`): every home's front walk
  is made to cross just that. A kerb or a cycle band goes inside the street's 6 m, and a kerb at a front walk is no higher than a step.
- The pasture keeps its fence, and a stair that stands in it gets a gate.
- **Doors.** They follow the door plan: a roll-up at the pod, open while you work; steel doors between the halls that stand open
  and shut on an alarm; glass doors at a platform; two doors in a row at the rim car, where the other side is space.
- **Deliveries never come to the garden.** The crate is handed over in the pod, on a shelf by the roller door. The shelf and the cart leave
  three things clear: the door's own 2.5 m, the refuge's door beside it, and the apron in front of both.
- **Pipes and cables** keep their own plan. The network only keeps the deck's trusses free for them.
- **The halls stay whole.** A tunnel on the floor would have made 16 pieces of each, with a way out to space for every piece. Hung, a
  hall keeps the four to ten locks it was planned with.
- **The open middle** stays open for ships to fly through. Everything that links the rings is at the rim.
- **Rings inside rings,** the other mothership in the study: each size there is a pair of rings with a still ring between them, so the same rim
  car and the same files serve it within one size. From one size to the next it is 581 m along still arms, where nothing has weight. That is
  a kind of way of its own, to be added when that ship is built.
- **A smaller ship parked in ours** needs no way in this plan: its people cross by craft, or by a bridge put out for the stay.
- **The town's lower level** ([home-grid.md](home-grid.md) 11.8) keeps its plan, but for the tram round the ring, which goes over it and
  not through it. The cargo hall takes the piece of the same hall behind it, before the lane, that nobody has planned yet.

## 7. What is deleted

With the rung that replaces it, in the same commit, no old name kept:

| Rung | What goes |
|---|---|
| 1a | `data/transportation.ron` (removed), `crates/humanity-systems/src/transportation.rs` (removed) and the `CargoVehicle` part: nothing has ever used them |
| 1a | `data/ship/streets.ron` (removed); `trams` and `underside_ways` in `data/ship/gen_rules.ron`; `trams` in `data/ship/shared_places.ron`. Their numbers move into the kinds. (`data/blueprints/road_types.ron` stays: the home editor draws its own roads from it.) |
| 1a | The home editor's second graph, for rails (removed 2027-01-01): `rail_nodes` and `rail_edges` in every home, its panel and its words. A rail track is a kind of `data/blueprints/road_types.ron` |
| 1e | The tram's closed tunnel on the lowest floor and its platforms there |
| done 2027-01-01 | Spokes and spoke lifts on rings open at both ends, and the lifts up the edge wall with their rule (`edge_lift_m`). Drums with closed ends keep spokes, lifts and hub |
| 3 | The disc's rails as shapes of their own (role `disc_rail` in `data/ship/gen_rules.ron`, `data/ship/drums.ron`, `fittings.rs` and the word list, all together; the lamps in `data/ship/outside_lamps.ron` are checked against them by Ship design and films) |
| 4 | Cars on the streets above, and with them the car's place at the kerb, the straight-line drive of a called car. `HomeBerth` gets a height first, since it holds only a place on the house's own level; then its line moves in all six home designs |

## 8. Rules that must stay true

1. A way's width, height and speed stand in one place, `data/ways/kinds.ron`.
2. Nothing timed that is faster than a walk shares a floor with people unless a gate stands between them. A cart among people goes at
   walking pace and waits for them.
3. No message is ever sent for where a cart or a tram is.
4. Every home reaches a stop, a hall and a town. The check walks it from every home.
5. Nothing that links the rings stands in the open middle.
6. Every crate stands for something in the books, and nobody else can read whose it is.
7. Every floor ends at something that stops a walker. At the two ends of a ring that is the plan's own glass front and steel wall
   (`Lowest::ends_near`, on the lowest floor and up on the grass).

## 9. Not settled, and not for the operator

- **The beam the tram hangs from:** a car of about 30 t (judgement) over a hall 55 m wide, with the deck above. Worked out in 1e. If it must be
  deeper than 1 m, the room under it shrinks, and the largest mining truck no longer fits.
- **No still towers in the middle at all**, folding or not ([mothership-master-plan.md](mothership-master-plan.md) 1.32). Decided
  2027-01-01 with the spine: a tower would lead to nothing. The rim car stays
  the way from ring to ring. The second way off a ring is the still ring at its other end, and every home's own craft.
- **One pair of spiral roads at the disc's end of the stern ring** (the same section): one kind more in the ways file, after rung 4, if the operator wants them.
- **Whether the rim car can take a person's car along.** The bow ring has no spiral road of its own, so its people ask this first. Rung 3 works it out.
- **How the rim car takes hold and lets go** in the 30 cm the magnets leave: rung 3, with Ship design and films. The still ring is 70 m wide in a
  gap of 80, so there are 5 m on each side, and once a day, while the ship turns, the rings lean up to 2.7 m at the rim. What takes hold
  follows that, or the cars wait until the turn is over. The track has room inside the still ring, which takes none from a parked ship.
- **Two lanes of 2.85 m** are tight for two box trucks side by side. At 25 km/h it should do. Seen in rung 1b.
- **A figure still missing:** England's own cycling guide, for the cycle band's width. The copy could not be read.

## 10. What the operator decided

Three questions were put, each with a recommendation. The operator, 2026-12-31: **"Yes, all three."** So it is:

1. **The tram hangs under the deck, 9 m down,** and you look down into the halls with the ships as you ride. Its closed tunnel on the floor goes.
2. **What you take from the ship's stores at home comes with the next cart, within half an hour, in the full game.** In Simplified it is yours at
   once, and so it is at the counter in town, in both.
3. **Cars leave the streets above once the roads below are open.** Your car then stands in the hangar under your home, and the streets are for feet,
   bicycles and hand carts. Until the roads below can really be driven on (rung 4), cars stay where they are: nobody loses theirs in between.

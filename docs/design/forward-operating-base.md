# The forward operating base: the fleet's colony in a lava tube on Agartha

<!-- planned files: data/colonies/fob.ron data/colonies/attacks.ron -->

Status: **proposal, 2026-12-20, from the operator's direction of the same day; its four questions
(section 7) decided the same day** ("Let's go with your recs for the open questions."). Nothing
here is built. This page lays out the base the fleet founds on the planet at
the heart of its main story arc: the storm-bound desert world his canon calls Agartha
([game-setting-and-intro.md](game-setting-and-intro.md) 10.5,
[artificial-planet.md](artificial-planet.md)). The fleet design lane wrote it; the plan for the
arc is in 10.5.

## 0. His words (quoted exactly)

> "It'd be a place people could respawn but, not the homestead ship. It'd probably be a barracks or something packed tight as to fit all the "humans" inhabiting the base."

> "I want to allow them to return to the homeship when they die. However I want arriving and leaving the planet to be an ordeal. The war torn desert covered in a perpetual heavy storm that makes seeing anything difficult (I want to prevent people from just landing anywhere on the planet.) I was thinking they find a seeming dead volcano with a long lava tube to build the FOB in."

> "We'll say a colony. Starting from scratch and building up as the players work things out. We should probably plan a basic layout so that people can build accordingly. I'm not sure what we'd restrict people to building. They'd need defenses at the very least. Walls, towers, turrets, perpetual patrols. Aliens will regularly attack the FOB so, it'll be a constant fight."

## 1. In short

- **The site.** A dead volcano with a long lava tube, the one place the storm lets a craft land.
  It is chosen because the tube gives a roof against the storm and a single mouth to defend.
- **The layout.** A line of zones from the mouth inward:
  - the pad and the gate, with walls, towers, turrets and patrol routes;
  - the dust lock and the hangar;
  - the barracks, packed tight, with its respawn pods;
  - the commons and the plant;
  - the building lots;
  - beyond them, the dark tube nobody has explored.
- **The lane.** One clear lane runs down the middle from the gate to the far end, and nothing may
  be built in it.
- **What players build.** Defences in the gate zone. Anything that fits in the lots. The core
  only with the colony's rank. Outside the walls, anything, at the builder's own risk (section 4).
- **The attacks.** Regular alien attacks come from a schedule in data, each a wave with a warning.
  The damage is real, and repairing it is a standing job (section 5).
- **Infinite-of-x.** The base is one data file among any number. A colony on another planet, an
  asteroid or a station is another file of the same shape.

## 2. The site: a dead volcano and its lava tube

- **Why a lava tube.** A lava tube is the hollow left when the crust of a lava flow hardens and
  the molten lava inside drains away. It is a natural tunnel with a rock roof, often kilometres
  long, opening at a collapsed section or at the flow's end.
- **Real scale.** Earth's longest known tube, Kazumura Cave on Kilauea, is 65.5 km long
  ([Guinness World Records](https://www.guinnessworldrecords.com/world-records/66733-longest-lava-cave)).
  Most tubes are "up to several dozen feet wide"
  ([US National Park Service](https://www.nps.gov/havo/learn/nature/lava-tubes.htm)).
- **The base's tube** (J): 20 m wide, 15 m high and several kilometres long, at the large end of
  Earth's tubes. That is a plausible tube on a 1 g world. The planet is decided at 1.5 g
  (10.5.6), and how wide a natural roof can span falls as gravity rises (J), so 20 m is generous
  for a natural tube there. On a made world a wider tube needs no excuse, but the realistic one
  comes first.
- **The engine already has the shape.** [terrain-detail.md](terrain-detail.md) puts lava tubes
  among the caves built as voxel volumes behind a portal in the heightmap, "exactly how the mining
  loop's asteroids already work, applied planetside". Pieces built in the tube stand in a build
  site, a flat frame pinned to the ground
  ([building-in-the-world.md](building-in-the-world.md), "Building on a planet").
- **The storm and the landing.** His storm "makes seeing anything difficult", and it is what stops
  people landing anywhere. The base's pad on the volcano's flank, by the tube's mouth, is where
  craft land (J): guided down on instruments, which is what makes the descent an ordeal. Jumps
  end only in empty space, where no body pulls harder than 1 m/s2 (both decided 2026-12-20,
  10.5.8.1). At the decided 4 widths that is no nearer the planet than 97,800 km from its centre,
  72,300 km up, so every descent is flown. The
  descent is also when the client moves to the planet's server (10.5.4). The climb back is the
  harder half: at the decided 4 widths and 1.5 g a low orbit needs 19.4 km/s, beyond any chemical
  rocket, so only the fleet's high-thrust craft leave from the pad, and a launch track up the
  volcano's flank is a late goal for the colony (10.5.6).

## 3. The layout, from the mouth inward

Every size here is a judgement (J) and lives in `data/colonies/fob.ron` (planned), so the layout
can be changed in a text editor.

| Zone | What is in it | Size (J) | Built by |
|---|---|---|---|
| The pad | A landing pad on the flank outside the mouth, lit, with a beacon to land on | 60 x 60 m | the first landing |
| The gate | The wall across the mouth, a gate wide enough for vehicles, towers either side, turrets, lights, and the cleared ground outside | the mouth's width, 30 m deep | anyone (defences only) |
| The dust lock and the hangar | A lock that keeps the storm's grit and air out, then a bay for vehicles and small craft | 20 x 60 m | the first landing, then the colony |
| The barracks | Racks of bunks three high, lockers, washrooms, and the respawn pods | 20 x 50 m for 1,000 sleepers | the first landing, then the colony |
| The commons | Mess, medical bay, workshop and fabricators, stores, a briefing room for missions | 20 x 100 m | the colony |
| The plant | Power, water, air, and farms under lamps | 20 x 200 m | the colony |
| The lots | Plots along the tube's sides for players and crews to claim | 8 x 20 m each, both sides of the lane | players |
| The dark tube | The unexplored rest of the tube, past the last light | kilometres | nobody yet |

- **The lane.** A 4 m lane (J) runs the tube's length down its middle, from the gate to the dark
  tube, and nothing may stand in it. Defenders and vehicles move along it, and so does everyone
  when part of the base must be left.
- **The barracks, packed tight.** His word is "barracks or something packed tight". Racks three
  high, each bunk 2.0 x 0.9 m, with half of a 0.8 m aisle, come to about 0.7 m2 of floor a
  sleeper, or about 1 m2 with lockers (J). So 1,000 sleepers fit in 50 m of a 20 m tube. The
  number of racks is data, and the colony adds racks as more people come down. The pods are 5.6's
  "a mission base's pod while you are on that mission"; the room types already exist as
  `quarters` and `respawner` in `data/rooms.ron`.
- **The plant** (J). Power at first comes from what the first landing brings down, as the ships'
  machines do. Heat from the volcano is used only if the planet's design gives a dead volcano heat
  still worth taking. Water comes from what the storm carries or what lies under the desert,
  whichever the planet's design says. Farms grow under lamps, as every ship farm does between the
  stars ([closed-loop-test.md](closed-loop-test.md)).

## 4. What players may build, and where

His words: "I'm not sure what we'd restrict people to building." *Decided 2026-12-20, as
recommended* (section 7): zones, each with its own rule, in data. It is the same model the ship
uses (your own plot, a permit for someone else's, the shared spaces by rank;
building-in-the-world.md, "Building in a shared world").

- **The lane:** nothing, ever.
- **The gate zone:** defences only (walls, towers, turrets, sensors, lights), by anyone. They
  belong to the colony, with their builders credited, as beacons are (game-setting-and-intro.md
  3.6).
- **The core** (lock, hangar, barracks, commons, plant): grown by those the server gives a colony
  rank, as `can_edit_ship` works aboard.
- **The lots:** claimed by a player or a crew like a plot, with anything inside that fits the lot
  and the colony's rules: a workshop, a store, a farm, and later a small room of their own as a
  step up from a bunk.
- **Outside the walls:** anything, at the builder's own risk. Attacks reach it first.

## 5. Defences and the attacks

- **His four:** walls, towers, turrets and "perpetual patrols". The first three are blueprints like
  any built piece. Turrets need power, and ammunition or charge (J), which ties the gate to the
  plant and the stores.
- **Patrols.** Crew walk set routes on the wall top and out on the flank, around the clock. They
  are characters with lives, who do the players' work when no player does it
  ([mothership-master-plan.md](mothership-master-plan.md) 1.15,
  [crowd-simulation.md](crowd-simulation.md)). Players can join a patrol or lead one.
- **The attacks.** His words: "Aliens will regularly attack the FOB so, it'll be a constant fight."
  Each attack is a row in `data/colonies/attacks.ron` (planned): which attacker kinds, how many,
  from which side (the storm, and later the dark tube as a second front, J), and how long the
  warning is. The schedule is data too, and attacks grow with the colony (J), so the fight stays
  constant. Who the attackers are is the story's, and his: the design needs only a row per kind
  in `data/creatures.csv` ([creatures-and-combat.md](creatures-and-combat.md)). How attackers are
  made without end, and how one attack runs step by step, is proposed in
  [alien-invasions.md](alien-invasions.md) (2026-12-22).
- **Real damage.** What is hit breaks where it was hit, and repairs are a standing job: a breach
  welded shut while the wave is still at the wall ([educational-gameplay.md](educational-gameplay.md):
  "weld a barricade shut while aliens pound on the other side").
- **Two modes.** Offline, a setting of its own, Attacks, sets the attacks' size: Off, Drills only, Few
  or Normal, starting at Few (decided 2026-12-22, [alien-invasions.md](alien-invasions.md) section 6). On the story server, the server's rules set it.
- **The budget.** An attack is gameplay state, synced at a low rate: who is where, what was hit,
  and what broke. The storm, the sand and the muzzle flashes are local, never sent over the
  network (CLAUDE.md, compute and bandwidth).

## 6. The rungs, one working before many

1. **The place.** The volcano, the mouth and the tube, carved as a voxel volume behind its portal.
   You can walk in from the pad.
2. **The landing and the barracks.** The pad, the lock and the barracks with its pods. Dying on
   the planet offers the barracks or home on the ship.
3. **The gate.** A wall, a gate and one turret, and one crew patrol on its route.
4. **One attack.** A single wave from the schedule, with its warning, against the gate. Damage and
   repair work.
5. **The lots and the rules.** Claiming a lot, and building by section 4's zones.
6. **The commons and the plant.** The colony feeds, powers and heals itself.
7. **The planet's own server** (10.5.4): players from every mothership meet at the one base.

## 7. His questions, decided 2026-12-20

His words: "Let's go with your recs for the open questions." Each recommendation stands as decided.

1. **What may people build?** *Decided:* section 4's zones: nothing in the lane, defences
   in the gate zone, the core by colony rank, anything in a lot, anything outside the walls.
2. **How many should the barracks hold?** *Decided:* as many as the planet's server lets
   play there at once, in racks the colony adds as it grows, starting from 1,000 (J).
3. **Bunks only, or rooms later?** *Decided:* bunks first, packed tight as he said, with a
   small room of one's own as something players build in a lot.
4. **Where do attacks come from?** *Decided:* the storm side first, and later the dark
   tube as a second front, once there is a reason to go deeper.

## 8. Sources

- His words: the orchestrator's relay of 2026-12-20, quoted exactly in
  [game-setting-and-intro.md](game-setting-and-intro.md) 10.5.2.
- Kazumura Cave's length: [Guinness World Records, "Longest lava cave"](https://www.guinnessworldrecords.com/world-records/66733-longest-lava-cave).
- Lava tube widths: [US National Park Service, Hawai'i Volcanoes, "Lava Tubes"](https://www.nps.gov/havo/learn/nature/lava-tubes.htm).
- The engine's tubes and caves: [terrain-detail.md](terrain-detail.md); building on a planet:
  [building-in-the-world.md](building-in-the-world.md); creatures and the hostile setting:
  [creatures-and-combat.md](creatures-and-combat.md).

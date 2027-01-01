# The mothership master plan: the whole ship, where everyone lives, and the fresh start

<!-- planned files: data/ship/craft.ron data/ship/lanes.ron data/fleet/drive.ron data/ship/sectors/half_ring.toml data/fleet/ships.ron
data/ship/discs/yard.ron data/ship/discs/end.ron
data/ship/orders/fleet_train_1m.ron data/ship/fleet_stock.ron -->

Status: a PLAN, written 2026-11-06. Nothing in it is built, and the wipe waits for the operator to
read it. Every operator decision is quoted with its date and source; everything else is marked
**Proposal** and is this document's reasoning, never his. The audit it rests on is
[world-audit-2026-11-06.md](world-audit-2026-11-06.md). **His answers to section 7, given the same
night, are in section 1.1**, and the plan below is changed to match them: the space program that
measures the ship (3.12), the crew-health rules (3.13), what the drive's thrust feels like aboard
(3.14), the apartment block (3.6) and drone mining ([drone-mining.md](drone-mining.md)). **His
second answers, 2026-11-07, are in section 1.2**: a sector is a community of 500 people (3.15),
the ship aims for 1 billion and 10 billion (3.16, a fleet), the cruise is a jump with no thrust
(3.14, a game fiction; since 2026-12-22 the ships' discs make it, in several hops with stops between
the stars, 1.23), and what was called a craft "cradle" is now a parking spot.

**Words since 2026-11-07.** A **sector** is a community of 500 residents (his unit). A **drum** is a
spinning cylinder that holds sectors. **Drum 1** is the 250 m x 2 km drum he sized on 2026-09-15,
which this plan called "Sector 1" until 2026-11-07. **Sector 1** is now the first 500-person sector,
at the fore end of Drum 1, where rung 1 builds.

The operator, 2026-11-06: "I guess this is further incentivizing our need to get the whole
mothership laid out! Right now our game world is very haphazard with homestead and community
elements weirdly placed with some just floating in space. I was thinking we should do a wipe of
the entire homestead and start fresh to make sure we get all the weird artifacts."

## 0. In short

- **The ship.** The UHS Kintsugi is a straight, non-rotating SPINE with spinning DRUMS strung
  along it, a BOW where craft dock and a STERN for the drive. Drum 1, the first drum, is the one
  the operator sized himself: 250 m radius, 2 km long, 1 g at the floor at 1.89 rpm (2026-09-15),
  a plain cylinder (decided 2026-11-06). Everything walkable in this plan is inside Drum 1, at real
  scale. The rest of the ship is data, drawn from outside and counted, not walked (section 3).
- **Sectors of 500** (decided 2026-11-07, 3.15). Every drum is built from sectors of 500 people:
  three neighbourhoods of about 167 around their mess halls, homes of about 5, clusters of 15 and
  blocks of 50 inside them (the research: 500 is the circle of acquaintances, 150 the group that
  works together; [2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md)).
  A sector needs 0.206 km2 of drum floor: on Drum 1 a half ring 785 m around by 263 m along, every
  home 3.1 minutes from its mess hall and 6.2 from the sector's civic hall. Drum 1 holds about 15.
- **How big.** Measured bottom up by a SPACE PROGRAM (3.12): every kind of space with its area per
  person or per unit, from NASA's 1975 settlement study where it applies, totalled for a
  population by `node scripts/space-program.js`. At the default mix (8% of residents homesteaders)
  and with the ship's farms growing the comfortable garden for everyone they feed, 100 people use
  2% of Drum 1's floor, 1,000 use 13%, and 10,000 need 128%: Drum 1 holds 7,781. Homesteads take
  51% of the drum for 8% of the people.
- **Re-sized for the homestead grid** (2026-12-15, Proposal, 3.17 and 3.18). Since the one-person
  homestead grid (1.7), Drum 1's floor holds 2,816 homes, not the mix's 7,781 (home-grid.md).
  - **The ring:** at Drum 1's radius, a ring 300 m long holds 496 homes, one sector, and spins
    stably on its own.
  - **Pairs and cars:** rings come in pairs spinning opposite ways about a small still hub. Drum 1
    becomes three such pairs ("cars"), coupled into a train behind the bow, and any car can leave.
  - **Power:** between the stars, a ring with every home at full power draws about 40 MW, most of
    it light (3.18.1).
  - **Colony modules** (decided 1.9; sized in 3.19, Proposal): two are left at every solar system
    the fleet colonises. Each is a pair of 1 km rings with 15,882 homes, founded with about 10,000
    people, plus a locomotive, with a way gate back to Earth. Modules of 100,000 and 1,000,000, why
    the rings are about as long as they are wide, and what the hull is made of at each size: 3.20.
    A ribbed glass roof close to the floor instead of end caps, for the big rings: 3.21.
- **A billion and ten billion** (his aim, 2026-11-07; 3.16) are a FLEET, not one ship: 2 million
  and 20 million sectors, in about 204 and 2,033 ships of 332 km, each 246 drums of 1 km radius
  and 4.9 million people. One spine for them all would be 67,500 km long and could not carry its
  own manoeuvring loads. About 5,220 t a person (most of it the 10 t/m2 shield chosen for 5 mSv a
  year, 1.5), about two millionths of the asteroid belt for a billion.
  The game never builds more than the sector you stand in; everything else streams as data.
- **Where people live.** Homes stand on the drum floor at 1 g, grouped in neighbourhoods of a
  few hundred people around a node (a commons with a mess hall, a recreation room, washrooms, a
  garden and a market row), every home within 5 minutes' walk of it. One homestead per plot, never
  stacked; apartments stack inside their own blocks around a planted atrium (decided 2026-11-06,
  3.6). Industry, the reactors, storage and hangars are in the spine, behind the bearing that
  separates it from the drum (sections 3.4 to 3.6).
- **Crew health first** (the operator, 2026-11-06: "We want to maximize crewmember health."):
  rules a layout is checked against, from dated WHO and NASA sources: 30 dB in a bedroom at night,
  40 dB outside, daylight and dark on a shared day, green space within 300 m, no crowding, every
  home step-free (3.13).
- **Arrival.** A transport docks in Hangar Bay 1 in the bow; the receptionist's desk is in the
  Arrivals hall beside it; a lift runs down the fore end cap to the Fore Landing on the drum
  floor, where General Services (barracks, public respawner, medbay) stands next to the lift
  foot; then the walk or the rail to your home (section 3.7).
- **The wipe.** Remove the whole ship file's layout (14 districts, First Street, the South
  Commons, the Commons and its old-home walls, 28 plots), the wild nodes and fixed quest places
  that were authored for a planet, the code that places the hologram and the guest's home, six
  orphaned data files and the relay's Pioneer upgrade. Keep the homestead and cabin designs
  (they are good and tested), the machines, the starts, and the operator's character (section 6).
  Districts out and wild nodes out are decided (2026-11-06): aboard, ore comes from distant
  asteroids by drone ([drone-mining.md](drone-mining.md)).
- **Rung 1.** Neighbourhood 1 of Sector 1 on Drum 1's floor, still flat: a continuous ground under
  everything (no more void), 12 homestead plots and a 16-cabin block side by side (decided
  2026-11-06) around a rebuilt commons whose garden sits in its own room, every placement in
  data, and the new gates (nothing stands in the void, no machine crosses a wall, every light
  inside its body, every frame named), each seen red against today's data first (section 6.4).
  Rung 2 rolls that floor into the drum.
- **The drive.** The cruise between the stars is a JUMP, with no thrust while travelling (his
  answer, 2026-11-07; a game fiction, said so in the game). Thrust is for manoeuvring only, along
  the ship's axis, routinely at most 0.02 g ("down" leans 1.15 degrees, flatter than the cross
  slope a walkway may have) and never above 0.05 g (2.86 degrees, the steepest floor that is not
  yet a ramp). So the floors stay fixed: no gimbals, no tilting decks (3.14). Between manoeuvres
  the spine is weightless and the drum a plain 1 g.
  Since 2026-12-18 those are caps, not pushes: no drive can push the trains that hard (3.22.5).
- **The fleet as a train** (2026-12-18, Proposal, 3.22). Since 1.14 the standard ring is the widest
  steel ring, 2,286 m in radius and 2,670 m long, 16,577 homes on the 34 x 55 m plot (1.12) and a pasture belt, and the
  steel ship (two of them between two discs) is built first; ring D is removed, and there is no
  homes target (1.13). *(The spine was dropped on 2027-01-01: still rings hold the rings at their rims and the middle is open, 1.32.)* The rings ride a still spine like train
  cars between two still discs, and the discs are the spaceships: they build the rings, pull the
  train, and hold the docks, the still homes, the main hub and the jump. Nothing on the train
  carries a water shield, rings, discs or collars (decided 2026-12-19, 1.11 and 1.16): every roof is
  clear glass, a floor is its own shield, and each home sits out solar storms in a refuge on the underside
  below its floor. The discs stay, dry, for their other jobs; each ring is sealed by its own edge
  walls, so a disc can undock and fly off while its rings keep their air and their people. Since
  2026-12-20 a train has one disc, the stern's, holding it all, so the bow end stays open on the
  stars, a planet or the star (decided, 1.18 and 1.19). One ring is built
  each leg between stars. Near a star,
  sunlight is piped down the axis for the crops; lamps take over between the stars.

## 1. What is decided (the operator's words, dated)

| Date | Decision | Source |
|---|---|---|
| 2026-06-29 | The mothership needs a laid-out superstructure: "figure out how we lay out the superstructure of the mothership -- how to lay out rail lines, elevators, teleporters, hangar bays, mech bays, cargo tunnels, storage areas, massive industrial factory areas. We'll want to figure out how to build the public meeting zone / the shopping mall." | [mothership-superstructure.md](mothership-superstructure.md):7-10 |
| 2026-07-01 | Noise travels through the frame: "if the industrial area is too close, no one can sleep, the noise comes through the steel frame of the ship." | mothership-superstructure.md:55-56 |
| 2026-07-01 | The population is an aggregate, not rendered people: "we don't literally have to render everything and do physics for everything, most things are just simple calculations like going to x to spend x time then go to do this for x time, at any given time everything is being done by a certain percentage of people." | mothership-superstructure.md, open questions |
| 2026-09-15 | Two habitat kinds: a SPINE ("skyscraper like blocks that contain everything necessary to survive, like industry, residential, research, in a rough cube shape (or configurable)") and a DRUM ("the inside of a spinning drum where the gardens are visible from the inside... allows for gravity while not accelerating"). | [habitat-generation.md](habitat-generation.md):3-13 |
| 2026-09-15 | **First drum: 250 m radius, 2 km long.** "The smallest comfortable makes perfect sense." | habitat-generation.md:20-23 |
| 2026-09-15 | "The whole point of doing the drum/ring shape is to have the spin and gravity. If the spin were to stop then I'd like gravity to go away." | habitat-generation.md:27-29 |
| 2026-09-15 | The spine has thrust gravity: "the most common state of the fleet is going to be in the perpetually forward motion going between stars so it makes sense the spine has gravity." (Its premise is changed by the 2026-11-07 jump: a ship that jumps does not thrust, so its spine is weightless; 3.3, 3.14.) | habitat-generation.md:62-67; [gravity-and-movement.md](gravity-and-movement.md):3-11 |
| 2026-09-15 | "the spine of the ship has to be at the center of the hyperboloid and the rotating outer mass has to be on the outside of the hyperboloid shape." | gravity-and-movement.md:419-420 (commit 2068406a4) |
| 2026-09-15 | A crowd: "If we can efficiently simulate 500 (or whatever is a doable amount on our weak hardware) simple AI humans in one mothership sector ... Eventually we want a mothership that houses billions of simple AI crew." | [crowd-simulation.md](crowd-simulation.md):3-8 |
| 2026-09-15 | Normal play edits only its own zone ("normal play will have edit area confined to their default zone"); co-op "has to support at least a dozen." | [game-modes.md](game-modes.md):67-68, :273-278 |
| 2026-09-19 | The ship is premade: "the homeship is meant to be premade. Kind of like a giant flying lived in city." It runs without the player: "The player just happens to be one of the crew members." | [the-mothership.md](the-mothership.md):14-22 |
| 2026-09-19 | A player modifies only "their specific home area in the spaceship. Like the 1 acre or whatever it is for that specific ship design." | the-mothership.md:27-30 |
| 2026-09-19 | The Fibonacci homestead "is not a rule": "mostly just me trying to figure out how to lay things out and scale things." | the-mothership.md:39-43 |
| 2026-09-19 | One good home, then many: "When we make a great player home then we can mirror that to all the NPC homes"; homes are data; players may submit designs. | the-mothership.md:117-133 |
| 2026-09-19 | "the mothership has a population of over a billion" (said of NPC cost). | the-mothership.md:89-95 |
| 2026-09-27 | Power: "For now we can base power budget on nuclear reactors and then players can build solar ... essentially provide unlimited (at least to start)". | data/ship_power.ron:3-9 |
| 2026-10-03 | Homes: "I would actually like the player homes in multiplayer to actually have their own locations"; "I'd like for player build area to be limited to their specific home. I don't like the idea of homes overlapping."; "Players could meet anywhere on the mothership ideally. The mess hall, recreation room, crafting areas, hangar where all the private spaceships are stored, or whatever."; goods "transported either by the player or an automated robot or some other method"; "We really want it to logistically make sense. Theoretically HumanityOS could be used for city planning." | [ship-homes-and-logistics.md](ship-homes-and-logistics.md):13-21 |
| 2026-10-03 | The full list of home kinds ("I like the full list as it adds variety and allows for a full spectrum of colony spaceship designs"); the full homestead is the default start; cabins and apartments eat from communal gardens and the ship's farms. | ship-homes-and-logistics.md:25-28 |
| 2026-10-04 | The fleet is unlimited in early development, with a per-player ledger "in the red or black". | ship-homes-and-logistics.md:923 |
| 2026-10-04 | Server worlds start fresh: "only their appearance is kept." Normal mode and his MMO server run in real time ("let's have everything be real time, not the 72x"). About ten more plots so more than two people can have homes. | ship-homes-and-logistics.md:1257, :1265, :1266 |
| 2026-10-20 | The homestead's upper floor: "Sounds like a plan, let's proceed". | [ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md):5 |
| 2026-11-02 | The arrival: "arriving as a new crew member to the main colony ship ... Flying in from space on a transport spacecraft with other people and cargo ... Start the player off with a bedroom of their own. Then upon leaving the ship they check in with admin guy like a receptionist and choose their play style (simple home, advanced, or whatever). If they never check in and something happens to them they go to general services like a barracks and medbay. With a proper home players could respawn at their home or choose where they want to respawn." | [game-setting-and-intro.md](game-setting-and-intro.md):66 |
| 2026-11-03 | "Agreed" to: small craft jump, the motherships never do and cruise under thrust (the motherships' part changed by his 2026-11-07 answer, section 1.2; on 2026-12-25, for the players' own shuttle: "Combat worthy but, no teleportation", [vehicles-and-flight.md](vehicles-and-flight.md) section 8); weapons for things that are not people, sport by consent in the Arena. | game-setting-and-intro.md:1099-1116 |
| 2026-11-06 | The ship's hum: "I was also thinking we could incorporate a subtle brown noise that acts like the hum of the engines and the resonance of everything?" The orchestrator's journal records the decision as a hum "tuned to the music's key and louder near the engines". | [music.md](music.md):37-38; data/coordination/orchestrator_state.json, 2026-11-06 evening |
| 2026-11-06 | "do a wipe of the entire homestead and start fresh" (quoted above), after reading a plan. | this task's brief |
| 2026-11-06 | His answers to this plan's questions (section 7) | section 1.1 below |
| 2026-11-07 | His second answers: sectors of 500, 1 and 10 billion, a cruise without thrust, one level of farms, private craft, drones, the garden wipe | section 1.2 below |

### 1.1 Decided 2026-11-06 (night): his answers to section 7

Quoted exactly as the orchestrator relayed them to this plan's second pass (the journal,
data/coordination/orchestrator_state.json, summarises them in its 2026-11-06 night entry). Where
he asked a question or did not answer, the question stays open in section 7 and its
recommendation stands.

| Question | His words, 2026-11-06 | What the plan does now |
|---|---|---|
| 1. How big is the ship? | "How do we end up measuring the total size of the ship? Do we need to plot the size for each home, hangar, engineering bay, industrial zone, reactor room, bridge, storage areas, transportation like railways and elevetors, etc?" | Answered with a space program (3.12): yes, every KIND of space gets its area per person or per unit, and the ship's size follows from the population. The population to write down is still his (question 1 stays open). |
| 2. Cylinder or hyperboloid? | "I believe this is the best route." | **Decided: Drum 1 (then called Sector 1) is a plain cylinder**, 250 m x 2 km. The hyperboloid stays a candidate for the ship's outer form or a later sector. |
| 3. Where the drum's light comes from | On the sunline: "I look forward to seeing it." | **The sunline is the drum's light**: the spine's light strip on the ship's day cycle (3.2, 3.13). Piped sunlight or lamps follows where the fleet is, still open as game-setting-and-intro.md question 2. |
| 4. One level or many for homes? | "We'll start with one. We might change depending on how the game develops. One floor is easier. However we still want to allow multiple stories so that we can get multiple floors working, just not multiple homesteads stacked vertically. I wouldn't mind apartments and other tight packed arrangements being multiple stories. That way we could have like an atrium with trees and a common gathering area." | **Decided: one level, the drum floor (topside).** One homestead per plot, never stacked; a home may have storeys of its own (the homestead's upper floor); apartments and other tight-packed homes may be multi-storey buildings around an atrium with trees and a common gathering area. The apartment block template is data (3.6). |
| The garden | "Our goal is a minimalist survival garden that provides all the nutrients it possibly can." | **The garden's goal** (3.10). The garden is designed separately by the homestead engineer (`docs/design/survival-garden.md`, in progress). He did not speak to wiping his own planting, so question 6 stays open. |
| 7. The old walls in the Commons | "Let's try it." | **Decided**: the eight-material showroom ring moves to an exhibit room of its own in N1's commons; the 15-wall room block is retired (6.1, 6.2). |
| 8. Ore nodes aboard? | "Correct. Resources come from distant asteroids we send the drones to collect." And: "We can allow players to pilot drones and add a drone mining game for mining but, I don't know how we should do it. Maybe a cargo capacity and fuel limit." | **Decided: no wild nodes aboard**; ore comes from distant asteroids by drone. The drone mining game, automated by default with an optional piloted mode, limited by propellant and hold, is designed in [drone-mining.md](drone-mining.md). |
| 9. The districts | "Sounds good. We want to get close to what a real-life spaceship of this design might be like." | **Decided**: all fourteen out now, each back as a real walkable place in its rung. **Realism is the standard** for the whole ship. |
| 10. Cruise thrust | He asked: "So this means while on the ship we'd be in 5% earth gravity?" | Answered in 3.14 (no: 1 g on the drum floor, leaning 2.86 degrees toward the stern while burning; 0.05 g in the spine). Still open, now with a sharper question: does the ship burn all the time or coast between burns? |
| 11. How far homes sit from loud places | "We want to maximize crewmember health." | **The direction is his**: the strictest health-based value wherever sources differ. The rules come from a dated finding (3.13, [2026-11-06-noise-and-sleep.md](../reference/findings/2026-11-06-noise-and-sleep.md)). |
| 12. Neighbourhood 1's mix | "Ideally both." | **Decided**: homesteads and the cabin block side by side in N1 (6.4). |

Questions 5 (what of today's home to keep) and 6 (his garden and save) had no answer; their
recommendations stand.

### 1.2 Decided 2026-11-07: his second answers

Quoted exactly as the orchestrator relayed them (the journal, data/coordination/orchestrator_state.json,
records them in its 2026-11-07 entry). Where he asked a question, the plan answers it and the
question stays open until he reads the answer.

| Question | His words, 2026-11-07 | What the plan does now |
|---|---|---|
| 1. How many live aboard? | "Let's aim for 1 billion and 10 billion." | **Decided: the aims are 1 billion and 10 billion.** The honest answer is a fleet (3.16): about 204 ships for a billion and 2,033 for ten billion, each 332 km long with 246 drums of 1 km radius and 4.9 million people. One spine cannot hold them. |
| 1. The sector | "Let's start with a sector for 500 people. I've heard that communities of 500 people is about the upper limit for one massive group to work together. Can you research that number?" | **Decided: a sector is 500 people.** Researched ([2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md)): 500 is the circle of acquaintances and the size past which communities need a formal structure; the group that works together is about 150. So 500 is the sector's cap, with three neighbourhoods of about 167 inside it (3.15). The drum he sized is now called Drum 1; Sector 1 is its first sector. |
| 10. Cruise thrust | "We can introduce some sort of mechanic that requires no thrusting. Like a teleportation tech requires no thrusting." | **Decided: the cruise is a jump with no thrust** (3.14), named in the game as made up. Thrust is for manoeuvring only. This changes the 2026-11-03 rule that the motherships never jump (game-setting-and-intro.md 10.1). *Since 2026-12-22* (question 10b, decided): the discs make the jump, the rings cannot, and a crossing is several hops with stops between the stars (1.23). |
| The lean | "I'm wondering how we'd design a drum design that has subsections that are able to adjust to either one or two axis. Gyroscopes start add a lot of excess structure." | Answered in 3.14: five options compared; recommended: fixed floors and a thrust cap (0.02 g routine, 0.05 g at most), because the lean is then no steeper than floors people walk every day, with no structure added. One axis is all any option would ever need. |
| 14. Farms | "Let's start with one but, allow for two or more." | **Decided: one level of farms**, with the data allowing two or more (`[farms] levels` in data/ship/space_program.toml; `--farm-levels 2` lets Drum 1 hold 9,031 instead of 7,781). |
| 15. Private craft | "cradle being the revive mechanic?" | **No: a "cradle" was a parking place for one private craft.** The word misled, so it is now **parking spot** everywhere a person reads it (this plan, the space program's `craft_parking`, the ship file's hangar filler) and in the code (`mesh_kind: "parking_spot"`). Reviving people is respawn-and-revival.md's, whose words (pod, respawner) do not overlap. The question of how many craft (one for every 20 people) stays open with its recommendation. |
| 16. Drones | "Maybe not jump between stars but, at least jump to discovered nearby asteroids/comets/whatever." | **Decided: drones jump only to discovered nearby bodies**, never between stars (drone-mining.md, sections 2 and 4). Where the drone is kept was not answered; the plan keeps its recommendation, the bow's drone bay (section 8 there). |
| 6. The garden | "Wipe it." | **Decided: his garden is wiped** with the rest. The rest of question 6 (his character, car and save) and question 5 stay open with their recommendations. |

The garden's own answers (the comfortable garden as the start, the mushroom room, the crop data
fixes, phosphorus) are in [survival-garden.md](survival-garden.md), section 13.

Standing rules that shape the plan (CLAUDE.md): infinite-of-x (anything that exists more than
once is data); no backwards compatibility before v1.0, except the version-tagged blueprint schemas
that must keep loading old player saves; realistic-first (build the 2030 technique as a rung of
the real thing); every deep system has a full-realism and a simplified mode; compute and bandwidth
are a hard budget; never trim dev or teaching tools.

### 1.3 His thoughts on home styles and sizes (2026-11-12, open)

Before the wipe he raised the sizes of the hangar and the places beyond the home, and the home's style. Verbatim: "I'm a bit mixed about the current house design. I kinda feel like we should go back to the fibonacci styled home. I'm not really sure though. We also gotta figure out how big the other places should be not the player home." Then, after top-down drafts of 21 x 13, 34 x 21 and 55 x 34 Fibonacci homes: "The fibonacci idea is great for one person but, as you said when multiple people are involved it kinda breaks. Also, it gets huge fast. Initially I chose 34x34 for the garden because, that's what I read is supposedly the amount of land required to have a full garden for food year round for one person. However we're in a spaceship and space is limited. I figure from that everything below makes sense for a home and everything above the garden makes sense for utilitarian stuff. Like the garage and everything after is like ranches of ever increasing size. However I'm not sure how that'd fit on a spaceship well."

**Proposal** (the coordinator's, not decided): keep Fibonacci as the scale ladder of the COMMUNITY rather than of one house: squares of 13 m and below are your home; 21 and 34 are a cluster's shared workshop and garden (about 15 people); 55 and 89 a neighbourhood's workshop hall and park or farm (about 167); 144 the sector's civic heart (500). Ranch-scale land belongs to the ship's farm band or to planets, not to homes. Home styles to draft and compare: courtyard house, row houses on the drum's curve, a cluster of homes around shared space, a modular grid, a honeycomb. The planning sheet shows why: at today's mix 16 homesteads (40 people) take about 103,000 m2 of drum floor and the other 460 people about 11,000 m2 (`node scripts/space-program.js`, 2026-11-12). Open: his choice of style, and every size checked against real references (the research pass queued for after the reset, including the hangar sized from a defined transport and the garden from sourced per-person food-growing areas for soil and for controlled-environment farms).

**His second round (2026-11-12, directions, not yet decisions):**

- **Livestock, with good lives:** "The point of the ranches is I was wanting a place to grow livestock. Plants have their place but, livestock offer an additional layer of resiliency that plants alone can't offer. How might we include animals but, provide them good enjoyable living conditions. We can't force them to live in tiny cages."
- **Shared homes:** "I like this idea for the sake of people wanting to play together but, share one garden. Maybe only 1 of the residents is wanting to tend to the garden. I guess this is kinda like dormitories?"
- **A real-world module:** "I kinda like the idea of tatami mats. That'd be immediately applicable to real life for an entire nation. Any design we come up from that is then \"to code\" with them." (Whether a module makes a design "to code" is a building-regulation question: research it into a dated finding before any claim, CLAUDE.md.)
- **Row houses and trees:** "Honestly the row houses makes tons of sense. Also would make designing an orchard real easy. That's another big thing we need to account for, trees."
- **Power shapes the ship:** "We also need to figure out providing power for all the residence. That might help us design the shape and scale. Like I think fission nuclear reactors make great sense. Also we could have fusion reactors but, their benefit is different. Obviously we have solar power. If we incorporate flowing rivers of water we'd have hydro power too. About the only one I can't think of incorporating is wind power unless we like line the walls of the hangar so that as spaceship use their thrusters they generate wind for the wind turbines?"
- **The Fibonacci community and the road home:** "I'm kinda liking this idea." and "Essentially a consistent yellow brick road that's easy to know whether you're headed home or outwards. I guess we'd want to go homes then gardens/parks then industrial then hangars on the outside? Also, for like the ranch area and public spaces... The ranch/gardens/parks and maybe the homes are present on the inside of the ring able to see the other side of the drum. Then like the hangar and other like utilitarian stuff is on the outside to act as a layer of armor between the garden floors vs the outer walls facing the vacuum of space."

**Coordinator's answers, proposals for his decision:** livestock as pasture in the farm band (rotational paddocks, chickens and goats in the orchards, fish in the rivers, bees for pollination), each kind's space per animal from real welfare standards (to research); co-housing is private homes (own kitchen and bath) plus shared spaces, not dormitories, and roles split by interest; modules as data (tatami, metric 600/1200 mm, imperial 4 ft) so a design maps to real materials, with building-code minimums researched per country before "to code" is claimed; row houses with orchard strips behind them; power: fission now and fusion as the upgrade, solar only near a star, rivers as pumped-hydro storage and radiation shielding rather than a net source, wind inside a closed ship costs more than it gives (fans driven by the ship's own power) and thruster wash inside a hangar is unsafe, so no wind; the radial layering he described (homes, parks, orchards and paddocks on the inner floor seeing across the drum; industry, storage and water as armour under the floor against the hull), with the hangar staying at the bow on the spin axis because Drum 1's rim moves at about 50 m/s (0.198 rad/s x 250 m) and craft cannot dock there.

**His third round (2026-11-12, questions for the research pass):**

- **A closed-loop ecosystem:** "There's a very high chance we won't have pests. HOWEVER we may want to intentionally add pests. Like bees are pollinators so we don't manually have to do so or use robots. Bees are much cheaper than robots. Then if we have soil, it makes sense to have worms and what not. How do we do this right so we create a closed loop ecosystem that only receives raw biomatterless space rock powders."
- **A housing tier ladder:** "I think we need to come up with a tier system. Like barracks would be the most extreme version of shared housing. Everyone has excess to everything in giant studio like rooms. Everyone tends to the garden. Then at the other end of the spectrum is like 1 person and the minimum necessary for them to self-sustaining with plants/animals."
- **Building the drum:** "How would we construct the drum? What materials would we use? Let's assume we're using steel. How thick should it be to support the super structure and all the other elements like engineering, hangars, etc. Also, what's other materials we might end up using instead like titanium. What other materials make sense? Also, We'd likely only have furnaces for a certain size. What would the dimensions of the metal sheets be? Would we actually try bending the sheets or would we create them flat then weld them. I guess these sheets also act as the polygons for the structure of the vessel."
- **Distributed reactors and a radiation catastrophe:** "That means we have to account for hydrogen usage and uranium (or whatever others). We may want to consider designing a housing chunk for placing many fusion/fission reactors across the ship. Not just a centralized one. What size reactor would we want. What's the minimum range we'd want homes to be? Gardens? Let's say something fails and a bunch of radioactive material leaks from the reactor chamber into the main room absolutely flooding it with radiation. How do we shield humans/animals/plants for that catastrophe?"
- **Trees need wind:** "We also need to consider the fact trees need wind to grow strong enough roots to support them when they reach peak height." (Trees grown without wind form weak wood; Biosphere 2 reported it. So the orchards and parks need moving air on purpose, from the ship's own ventilation or dedicated fans, as a growing condition rather than a power source; the research pass sizes it.)
- **Materials and the water shield:** "How do basalt fiber and carbon fiber compare? What's basalt fiber used for today?" and "What if the radiation shield was a layer of water in small controlled layered pockets on the outside hull of the spaceships? Like in a foam like material instead of free flowing in an open pool." (Proposal: water in sealed cells on a NON-spinning outer shell, so its weight adds no load to the drum; one puncture loses one cell; cells must survive freezing on the shadowed side or be heated; the research pass sizes the depth against cosmic rays.)
- **Solar surfaces:** "I've seen articles about transparent solar panel windows. We can say all windows are solar panels. The same for all painted surfaces. Nearly every square inch could functionally be a solar panel of some efficiency percentage."

Queued for the research pass after the 2026-11-13 reset, each answer sourced and dated (CLAUDE.md): the closed loop (pollinators, decomposers, nitrogen and carbon sources when the only input is rock powder; Biosphere 2, MELiSSA and BIOS-3 as references), the housing tiers, the drum's structure (hoop stress from spin, air pressure, floor and shielding loads; steel, titanium, aluminium, basalt and carbon fibre; plate sizes and whether to roll or facet them), reactor sizing and siting (power per person including farm lighting, small modular and micro reactors, fuel use, vault shielding and the catastrophe case), and photovoltaic surfaces (efficiency of transparent and painted PV, and that panels inside the ship only recapture the ship's own lamp light).

**Answered 2026-11-13: [the mothership sizes research](../reference/research/2026-11-13-mothership-sizes/README.md)**, every number sourced, dated and quoted, with the operator's decisions listed at its end. The headlines: the hangar as four bays from defined transport classes (an S-92-sized shuttle 1,140 m2, an ATR 72-sized ferry 1,520 m2, a C-130 class freighter 3,290 m2, a heavy lift for one 100-tonne-plus vehicle 5,950 m2 of deck), now in the space program; housing tiers from barracks (6.7 m2 of sleeping floor) to a homestead (372 m2 of soil beds or 40 to 65 m2 under lamps per person to feed one), and a 34 x 55 m household plot that would let Drum 1 hold 10,875; livestock space from welfare standards (a pasture-raised hen 10 m2); rock powder supplies no nitrogen or carbon, which come from carbonaceous asteroids and legumes; the drum's steel 14 cm for air alone and 17.5 cm with soil at a pressure-vessel allowable; a **correction**: 4.5 t/m2 of shield gives about 55 mSv a year, and 7 t/m2 of water gives 16 (he chose 5 mSv, about 10 t/m2: 1.5, carried into 3.16); three RITM-200N-class reactors for a full Drum 1 in unpressurised vaults; basalt fibre not for clothing, linen at about 80 m2 of flax a person; a colony module of at least 2,000 and planned at 5,000 people (1.4); burning hydrogen is a water loop, not a source, and rain from the spine lands tens to hundreds of metres to one side (1.4).

### 1.4 His answers on the world aboard (2026-11-12, directions)

Verbatim, each to one of the coordinator's questions:

- **Heavy transports:** "What do you think about having ships large enough to transport those giant kamatsu trucks as big as a office building used for the biggest mining operations? We're wanting to support battlemech like vehicles the size of the atlas or direwolf. They need a transport ship large enough for 100 tons or more per cargoed vehicle."
- **Livestock in confinement:** "If we need super confined cages I've seen things about testing VR and omnidirectional treadmills for livestock."
- **Housing showcases:** "Could we have sections on the ship that showcase each one? Like hop on the tram to go to the housing style X residential sector. Go here to view barracks. Etc."
- **Craft classes and mooring:** "I like the idea of single crew/pilot ships up to 100 crew or more. I imagine a C130 stratofortress transport spaceship has its purpose. We'll also want to include mooring locations so people with weirdly shaped or too large of ships can still dock."
- **A day aboard:** "What about leisurely hanging out among the gardens where it is healthiest for the human body? I figure hanging out, playing loud music dancing about, playing physical games, paintball, watching movies, walking around, running, etc. Other options include conducting repairs, upgrades, transporting goods themselves, going on expeditions to explore alien stations to find supplies/gear. What do you think?"
- **Weather:** "Weather makes sense because, otherwise we're building drip lines everywhere. Or at least something like that. Well, if we burn hydrogen we generate water, right? What if we incorporate that some how? Or should it just be emitted from sprinklers?"
- **Town names:** "So I guess we need to figure out how we want to name the various \"towns\" aboard a mothership."
- **Vacancy:** "Ideally the mothership has enough vacancy players can always choose whatever they want. We'd have to get ten billion users/crew on the mothership to use up all the home potential."
- **The colony module:** "I figure the colony module would be a single 'vehicle' or space city or something that supports an entire population of humans infinitely without worrying about inbreeding comfortably."
- **Danger:** "The first thing that comes to mind is meteor strikes. Part of the problem of designing an interplanetary spaceship is that it's designed to be so resilient that ideally nothing can harm it. Other options could be alien invasion either from our dimension or others (Warhammer 40k uses something like the geller field to protect its ships in the warp from demon invasions.) Maybe a container of some explosive material explodes damaging the ship. Zombies."

**His answers to the notes, the same day:** on our own walkers, "Of course. Only what we can legally use."; on town names, "We can have a vote that only the residents of the housing sector can vote on. We could choose like a default name. Like Barracks Housing 455B or whatever." (so every housing sector starts with a plain default name of its style and number, and its residents alone may rename it by a signed poll); on danger, "Agreed. Real skills first then we can have fun with fantasy stuff."

**Coordinator's notes (proposals):** heavy-lift transports carry 100-tonne-plus walkers and mining haul trucks (our own designs: BattleTech's Atlas and Dire Wolf and their look belong to their owners, so the game sizes a class, not their mechs); craft from single-seat to 100-plus crew, a C-130-class transport (the Hercules; the B-52 is the Stratofortress) and moorings outside the bays for odd or oversized ships; one sector per housing style on the tram line as a showcase and a choice; livestock get real space and enrichment from the farm band (the research pass sizes it) rather than VR in cages; leisure in the gardens, sport, music and film beside repairs, upgrades, hauling and expeditions to alien stations; engineered rain from the spine on a schedule (fuel cells make water from hydrogen and oxygen, but the oxygen comes from splitting water, so it is a loop, not a new source); towns named by a convention he picks, possibly through the long-form poll; capacity far beyond any population so players always choose; the colony module sized by real minimum-viable-population research plus gene banks; threats real first (meteoroids, solar storms, fire, decompression, reactor faults, disease, crop failure) and the gates as the opening where anything from elsewhere could come through, shielded in transit like his Geller-field example; zombies as an outbreak scenario or a mode.

### 1.5 Decided 2026-11-13: the research pass's twelve

The operator, to the twelve decisions at the end of [the sizes research](../reference/research/2026-11-13-mothership-sizes/README.md), with the coordinator's recommendations (shield: 5 mSv a year): "I'm happy with your recommendations for all 12 things. Let's go with those." So:

1. **Housing:** all five tiers (barracks, dormitory, co-housing cluster, row house, homestead) as home kinds, barracks also as General Services, and one showcase sector per style on the tram line (1.4).
2. **Homestead plot:** 34 x 55 m per household (a Fibonacci rectangle: its squares 34, 21, 13, 8, 5, 3, 2, 1, 1 are the garden, the workshop and vehicle bay, and the home's rooms, the coordinator's draft C of 2026-11-12), plus a 21 x 34 m one-person homestead. *Since 2026-12-19* (1.12): the 34 x 55 m plot is every home's, with a 55 x 55 m hangar on the underside. **Redirected the next day (2026-11-13):** "What if we instead go the route of figuring out which rooms we actually need. Like they're unique enough to justify their own room. Like the kitchen or bedroom." So the homes are designed from a ROOM PROGRAM (each room justified by a function needing walls of its own, sized from the standards in the sizes research), laid out on the decided plots; Fibonacci stays only where it genuinely fits, not as a rule the rooms obey: the home room program, phase 1 proposed 2026-11-13 with two drafts and seven questions (its decisions are in [home-grid.md](home-grid.md) section 17).
3. **Transport classes:** S shuttle (19 seats), M ferry (72), C freighter (C-130J size), H heavy lift (one 100-tonne-plus vehicle a bay); Starship-sized craft later.
4. **Bays:** one S per 2,000 people, one M per 5,000, one C and one H per 10,000, at least one of each; four mooring masts.
5. **Private craft:** an R44-size four-seater, one for every 20 people. His addition the same day: "We could offer an upgradeable hangar spot for users. Start is a small craft and then upgrading to like 12 and then so forth. That way a player could earn the right to lead a 100 man party on a PvE expedition." So a player's hangar spot grows with what they earn: the four-seater first, then a 12-seat craft, and upward to craft for a 100-person PvE expedition.
6. **Reactors:** three RITM-200N-class units for Drum 1 (any two carry its 84 MW), two eVinci-class for a lone first sector; fusion later.
7. **The herd:** hens and bees in the orchards, fish, rabbits, a few goats, at welfare-standard space.
8. **The shield:** 5 mSv a year, about 10 t/m2 of water in sealed cells on a non-spinning outer shell.
   Same day, after the active-shielding research ([2026-11-13-active-shielding](../reference/research/2026-11-13-active-shielding/README.md)):
   the floor, soil and stores count toward the 5 mSv once a transport calculation confirms it ("Makes
   sense to include it"; the data stays at 10 t/m2 until then). He asked why not foam cells beyond the
   thickness, whether one Earth-like field generated from the ship's centre could replace a magnet on
   the shell ("kind of like the warp bubble from Star Trek"), for the OLTARIS link, and what a slag
   layer means; answered in the journal's entry for the day. Decided the same evening: the shell's
   water sits in **valved compartments** of a few cubic metres (a strike drains one, the water stays
   pumpable as the ship's reserve and every tank can be inspected), not foam: "Makes the most sense
   for long term longevity and resiliency." And slag is not a later rung: "Mining technically already
   exists. Players send out drones to mine." So the drones' ore, smelted, leaves slag that is packed
   onto the hull outside the water (rock outside, water inside to soak up the secondary neutrons), a
   loop in which a player's mining thickens the ship's armour. On the mass (he was "mixed": "how
   feasible is it? I imagine the extra mass drastically slows the mothership down. Would we still be
   able to turn?"): slag replacing part of the water adds about 9% to Drum 1 (turns about 5% slower);
   slag on top of the full water adds about a third; the cruise is a jump and the drums turn in pairs,
   so mass costs only manoeuvres (coordinator's estimates). Decided: armour against agility is **a
   player vote per ship** ("Should be a player vote per ship"), and slag is to be justified as an
   endless resource sink by its uses ("We'll have to figure out the various ways we can use the slag.
   That way we can justify it as an infinite resource sink."): armour, reaction mass for a mass
   driver, and the rest a research pass lists ([slag.md](slag.md)). His answers on its questions,
   the same night: the mothership's jump charge grows with its mass ("Agreed"); the vote is the
   ship's residents, a simple majority, at most once a game month, default 0, "And if there's an
   insufficient vote we'll just maintain whatever the last choice was."; voted armour appears at
   once under unlimited supply, "We'd like to have a toggle or something so we can see it with slag
   armor vs without."; surplus rock stays at the asteroid ("Makes sense."); realistic residue ratios
   by asteroid class in realistic mode ("Might as well as to be educational."). He asked what
   agility buys beyond dodging and taking hits, what "outside the water" means, and how slag is
   added to the hull; answered in the journal's entry for the day (agility: dodging and the jump
   charge; slag as cast tiles bolted on the shell's outer face).
   **See also: [slag.md](slag.md)** (2026-11-13): every use ranked by how much it absorbs, the
   loops, the vote's numbers (1 t/m2 over Drum 1 adds about 7% to its mass, 4% to its turn time,
   and takes the dose from 5 mSv to about 3.3 to 4.0), the rungs and eight questions; sourced in
   [2026-11-13-slag.md](../reference/findings/2026-11-13-slag.md).
   *Since 2026-12-19* (question 31): now that a player who dies wakes in a new body, the fleet's
   standard rings (3.22) are bare, "Yes, bare rings", and the same day the rest of the train too
   (1.16): no water shield anywhere. A floor near a star takes about 85 to 150 mSv a year on the
   steel ship (115 to 240 in a ten-ring train of ring D's size), which the realistic mode counts and
   a new body clears, and storms are sat out in a refuge under each floor.
9. **Drum material:** steel for Drum 1, plates rolled to the curve; basalt composite studied for later drums.
10. **Cloth:** a row in the planning sheet, 4 kg a person a year, about 40 m2 of flax.
11. **The colony module:** 5,000 people with a gene bank.
12. **Trees:** a steady breeze plus gusts, proven in an orchard test.

### 1.6 Decided 2026-12-14: levels, and real structure and damage

From his answers on the ship-geometry proposal ([ship-geometry.md](ship-geometry.md), which holds
the detail):

- **Topside is where people live:** "Okay, so let's assume the home level is 0 where the giant pastures
  and forests are. We should technically allow some multi-story buildings on the top side. Maybe
  homes are only 1-3 stories. Special buildings can be taller, like top side spaceship hangars or
  other logistics stuff." So homes are 1 to 3 storeys, special buildings may be taller, and the
  industry, storage and water of 1.3 sit on the underside, between the floor and the hull. Its
  open point, the atrium block's 4 storeys, was set aside with the block on 2026-12-15 (1.7).
- **Physically accurate, damage included:** "Let's do our best to make everything look physically
  accurate. Obviously we can't put this stuff to the test but, if the simulated design can even
  handle deformation/damage way better than voxels and other methods, great. It'd be cool if a
  breaching explosive would create a hole sized to the explosive vs the wall material. Then if
  steel for example the metal tears/bears properly." So plates carry their real material and
  thickness, members their real sections, and damage is a record whose hole, tearing and bending
  come from the load against the material (ship-geometry.md, sections 5 and 6).

### 1.7 Decided 2026-12-15: one person, one plot, one lift; a tall underside

His words, answering the atrium question and building on the levels of 1.6 (the detail and the
sizes are in [home-grid.md](home-grid.md)): "Let's avoid the apartment block for now. Let's focus on
the 1 story house for 1 person. Each homestead gets its own small elevator/ramp between the top and
bottom floors. So each point on the drum would be a person and elevator. The bottom layer could be
fairly tall to accomodate the industrial stuff like shipping battlemechs, spaceships, people, and
literal tons of resources around." And: "People claiming a home claim an elevator. So, I'm guessing
everything will be line a nice neat grid over the whole surface of the drum of elevators dotted
about."

- **The atrium block of 3.6 is set aside**, kept as a later variant, not deleted.
- **The one-storey house for one person comes first**, each with its own lift down to the
  underside; claiming a home claims its lift.
- **The underside is tall and shared**: industry, freight, walkers, craft and goods. home-grid.md
  proposes 13 m clear with the hull moving out to 270 m, and homes on a grid whose cells are each one
  plot, one lift and one column of the deck. Those sizes are proposals.
  *Since 2026-12-19* (1.12): a home's plot is 34 x 55 m, with a 55 x 55 m hangar on the underside
  under each pair of facing homes.

### 1.8 Decided 2026-12-15: every home at full power, heat as the price, parts that work, layers of backup

These are his answers on the one-person homestead's power in the Realistic mode. The detail is in
item 4 of minimum-home.md section 16; that edit is on the parked rung 2 branch,
`refs/heads/home-data-model`, until it merges.

- **A reactor per section, sized for every home at once.** His words: "I figure we could say a
  nuclear reactor. One could be used to power X amount of homes. We could section it off so it's
  all decentralized. Like 1 per drum or one per 500 homesteads or whatever. The exact power usage
  is unknown. I figure we want to make sure every home could be operating at 100% with all
  machines running, in case of catastrophe or war time."
  - This fits the sector of 500 (3.15), whose engineering segment already holds a reactor pair
    (3.8). Those reactors are sized so that all 500 homes can run every machine at once, with no
    diversity factor.
  - Rung 2 measured the one-person homestead on 2026-12-14. Its full connected load is 21.9 kW:
    every machine at its rated draw, the work stations included. Averaged over a day it draws
    about 1.0 kW. So a sector at full draw needs 11 MW.
  - The closed-loop budget of 10.8 kW a person (closed-loop-test.md 6.3) is the larger figure
    once crops are lit at that scale.
  - *Counted for the steel ship 2026-12-22 (1.24):* 35 reactors a ring and 70 in all (34 and 68 since the pasture
    belt took 478 homes a ring, 2026-12-23), and the
    homestead as it is built now draws about 33 kW with everything on, not 21.9.
  - *The kind of reactor, 2026-12-23 (1.25):* "Let's make sure we go for the best reactors possible." A helium-cooled
    one that turns its own gas turbine, 302 MW each, still one for every 500 homes.
- **Heat is the price, and it is a mechanic.** I pointed out that sizing for full draw makes the
  radiators carry the full load too. His answer: "Then that's a mechanic we should design. We can
  power everything at 100% but, the heat of the ship goes up. This could force emergent gameplay.
  We'll want to consider how to increase heat capacity and dissipation rates. That way we have to
  model them onto the mothership."
  - In a crisis, power is never the limit; heat is. Running at full draw raises the ship's heat.
  - Heat capacity (thermal mass, coolant stores) and dissipation become things players build,
    upgrade and repair. Dissipation means the radiators: 67 m2 of fin per person at the stern
    (3.3).
  - Both are modelled on the mothership as real parts.
  - **Not designed yet:** the heat model (where the heat goes, how fast, and what happens as it
    rises), the upgrades, and what players see. It is a design piece of its own, realistic-first
    (CLAUDE.md), and PRIORITIES lists it.
- **Parts that do something, not greebles.** His words: "Greebles are cool and all but, if
  everything actually does something purposeful then even better. A wall panel that actually opens
  to a manual door opening mechanism or something instead of just a marked section on the wall."
  - A visible detail on the ship is a working part wherever it can be. A radiator fin rejects
    heat, a pipe carries a line, and a panel opens onto the mechanism it marks, such as a manual
    door release.
  - This builds on 1.6's "physically accurate" direction. The greeble rows of
    ship-superstructure.md (engines, radiators, comm masts) become rows of working parts.
- **Layers of backup: a mesh of reactors, generation on top, and players' own power.**
  - I proposed tying neighbouring sections together, so that losing one reactor would not black
    out its homes. His first answer: "I guess we'd encourage players to provide their own power in
    different ways. Also gives those 500 players something to protect/upgrade/repair."
  - Later the same day he brought the tie back: "We could still have your idea. Multiple layers of
    backups. The mesh of reactors are static and reliable power sources. Player homes could be
    erratic. On top of the reactors we also have the solar panel windows and other forms of
    generating electricity. Like it'd be cool if one of our reactor types was just a bunch of
    stirling engines that run with the only fuel being temperature difference between sections of
    the ship."
  - **Layer 1, the reactor mesh.** The sector reactors are tied into a mesh: static and reliable.
    When one is lost, its neighbours carry its homes.
  - **Layer 2, generation on top.** Solar panel windows and other ways of generating electricity.
  - **Layer 3, players' own power at home.** It is erratic, and players build it themselves. The
    homestead's 4 kWh battery bank is the first piece. The sector's reactor stays the 500 players'
    shared thing to protect, upgrade and repair.
  - **Reactor types are data.** One type is a bank of Stirling engines whose only fuel is the
    temperature difference between sections of the ship.
  - **Physics to design against (my notes, not his decisions):**
    - **Solar windows make net power only from a real sun outside the hull.** The sunline is the
      spine's electric lamps (3.2). A panel under it only takes back part of the lamps' own power,
      and every watt it takes is light the crops do not get. Between the stars there is no sun to
      harvest, so solar works only while the ship is near a star.
    - **A Stirling engine turns a temperature difference into work.** Its efficiency is at most
      1 - Tc/Th (the Carnot limit, temperatures in kelvin). For two rooms 10 C apart (283 K and
      293 K) that is about 3.4%.
    - **The large temperature difference aboard is the reactors' hot loop against the
      radiators.** The Stirling bank fits there, getting more electricity out of heat that is on its
      way out anyway.
    - **It makes no energy of its own.** The difference exists only because the reactors, the
      sunline and the people make heat and the radiators reject it. That makes the Stirling bank
      part of the heat mechanic above: the colder the radiators run, the more it makes.

### 1.9 Decided 2026-12-15: the colony module, two to every solar system

His answer to 3.17.5's train of cars:

> "Let's plan for one "colony module" to be self-sufficient, comfortably. Then we could drop two
> off at every solar system to colonize. They setup to become a permanent colony with a way gate
> back to Earth. How big would the twice rings and the locomotive be to fit that many people?"

- **One colony module is self-sufficient on its own, comfortably.**
- **Two are dropped off at every solar system** the fleet colonises.
- **They become a permanent colony** with a way gate back to Earth.

The sizing is 3.19. The way gate is a game fiction, like the jump (3.14), and the game says so.

### 1.10 Decided 2026-12-16: the player's home on the 1,000,000 module; a glass roof is open

His words, after 3.20:

> "After the reset on Thursday I'll prompt the orchestrator to build the procedural ships of each
> size. We'll default the player home onto the 1million colony ship so it looks as grand as
> possible. Also, At the larger sizes I'm open to not having the flat caps but instead domes or
> whatever over the ring somewhat close to the surface. Maybe like a glass dome with ribbing for
> functionality and strength? Like transporting repair crews. I figure a single smooth sheet of
> whatever glass isn't a good idea."

- **The procedural ships of every size are built after the usage reset of 2026-12-17,** from
  [ship-generator.md](ship-generator.md).
- **The player's home defaults onto the 1,000,000 colony module** (3.20), "so it looks as grand as
  possible". *Since 2026-12-19* (1.14) it is on the steel ship instead. The module rides in the fleet's train as a car (3.19.4), so the story holds. Drum 1
  stays in the plan.
- **Open: a roof close to the floor instead of flat end caps, at the larger sizes.** It would be
  ribbed glass, never one smooth sheet, and the ribs would also carry the repair crews. Being sized
  in 3.21.

### 1.11 Decided 2026-12-19: bare rings, and a home's mass allotted by where a thing sits

- **Bare rings** (question 31). Asked "Drop the shield from the rings and keep it in the discs?", he
  answered: "Yes, bare rings". Their discs, skirts and collars kept the 10 t/m2 of water until 1.16
  took that out too; a new body clears what cosmic rays do over years. The screens keep the word "mind": "we can keep mind for now."
- **The mass a home** (question 33, 3.22.15). He asked whether to share a home's mass out by thirds
  (structure, static things, mobile things); asked "Adopt the allotment by where a thing sits?", he
  answered: "Yes, adopt it". A home's share of the floor is rated 1 t/m2 above the soil (911 t),
  which the hull is sized to; heavy zones are rated higher with thicker hull; each home has a 100 t
  berth in the still bays for what flies; the ship's own share is never allotted; his thirds live on
  as shares of the fleet's output, a server setting.

### 1.12 Decided 2026-12-19: a 34 x 55 home with a 55 x 55 hangar on the underside

His words, after tables of hangars from 144 m down to 13 m, in the plot or on the underside:

> "Let's do on the deck below and the house size 55x55 hangar on the deck below. That's big enough
> to fit fighter jets like the F22. Unless you think a 89x89 hangar would be better for gameplay."

Asked which house goes with it, he chose "34 x 55 house (Recommended)".

- **A home's plot is 34 x 55 m** (1,870 m2), 34 m along the ring's axis and 55 m round it: 1.5's
  household plot, now every home's, and 2.6 times 1.7's 21 x 34 m cell. The 21 x 34 m layout
  (home-grid.md section 3), turned a quarter, fills the plot's 21 m strip; the 34 x 34 m square
  beside it is new room for the garden to grow.
- **One 55 x 55 m hangar on the underside under each pair of facing homes.** A row pair is 74 m along the
  axis (two plots and a 6 m lane), so the hangar sits under the pair with a 9.5 m strip under each
  home's outer side for its lift, its pod and the freight lanes (since 2026-12-22 freight goes round
  the ring in the hangar halls instead, home-grid.md section 14): 1,512 m2 of hangar a home. Under
  home-grid.md's proposed 13 m underside it takes F-22s (18.9 m long, 13.6 m across the wings,
  5.1 m tall; S, the US Air Force's fact sheet), two or three a home, or a C-130J (29.3 m long,
  40.4 m across, 11.8 m tall; S, the Air Force's and Lockheed Martin's fact sheets), towed.
- **Why 55 and not 89** (his question): the underside's 13 m height limits the hangar as much as its
  floor does. A 55 m square already takes a C-130J-sized craft, and anything much bigger needs a
  taller underside. An 89 m hangar under these homes would be shared by about five homes, the same
  1,500 m2 a home as a 55 shared by two. *Proposal:* a few shared halls of 89 and 144 m to a
  neighbourhood for group craft (the 100-person expedition of 1.5 item 5), where the hull stands
  further out, and the largest craft at the discs' still docks (3.22.5).
- **What it changes** (derived, colony-any-size.js's grid: four plots a block round the ring, row
  pairs of 74 m):
  - Ring D holds **40,420 homes** (100,595 on the 21 x 34 m cell), 2,267 m2 of floor a home, and
    its energy is **172 GWh a home** (69). (Ring D is removed since 1.14; the steel ring holds
    17,055, 2,248 m2 a home.)
  - A million homes would take 25 standard rings; since 1.13 there is no homes target.
  - The allotment of 1.11 gives a home's share of the floor 2,267 t at 1 t/m2; the berth stays 100 t.
  - Per-home figures elsewhere in this plan and in the fleet-train research were worked for the
    21 x 34 m cell: per home, multiply them by 2.49. Per ring and per train they stand.
  - The generator's grid (`data/ship/gen_rules.ron`'s cell sizes, home-grid.md section 8), the
    built plots, the home pod and the roof's spans follow, in the generator's lane.

### 1.13 Decided 2026-12-19: no homes target; a ship is its material's widest ring and what it holds

His words, after question 34 asked whether a million homes take 26 standard rings or ten wider ones:

> "I'm not concerned about hitting a specific number of homes per ring any more. I think the better
> way to measure it is, a max steel ring and the amount it can hold. A max carbon fiber. Etc. The
> various materials."

- **What a ring holds is an outcome, never a target.** Each material's ring is as large as it can
  reasonably be (half the length a rope of it could hang, 3.22.14) and as long along its axis as
  spins steadily (1.2 radii, 3.17.1); the homes, on 1.12's 34 x 55 m plot, are what fits. The
  rings come in counter-turning pairs between two caps.
- **The lineup runs from steel to carbon** (3.22.14's table, derived in `material-rings.js`): S690QL
  steel's ring is 4.6 km across and holds 17,055 homes, at 32 GWh a home; T1100G carbon's is
  113.5 km across and holds 10.9 million, at 1,662. Maraging steel's, 12.1 km across, holds 121,816
  at 31 GWh (the energies since 1.16, with no water in the caps), the most homes for the least energy if its molybdenum is found (not counted).
- **The 100,000-a-ring and million-a-train goals are dropped,** and question 34 with them. The
  player's home stays on the grandest ship (1.10).
- **Which ring the fleet itself builds** was left open here (question 23); 1.14 settles it: ring D,
  no material's widest ring, is removed, and the steel ship comes first.

### 1.14 Decided 2026-12-19: ring D is removed; the steel ship comes first, and the player's home is on it

His words, after ring D was set beside the widest steel, maraging steel and carbon rings:

> "Let's just remove the odd one. We want to stick with the latest calculations/designs for max
> size. Let's start with just the steel ship, to save us time getting the other bits to work."

- **Ring D is removed** (question 23 closed), and every ring is its material's widest (1.13). The
  1,000,000 module ring the game builds today (7,765 x 9,318 m, 1.10, 3.22.3's ring C) is no
  max-size design either: the steel ship replaces it as the player's home ship.
- **The steel ship** (derived, `material-rings.js`; S690QL steel, 3.22.14):
  - Two counter-turning rings, each 4,571 m across at the floor (2,286 m in radius, the hull
    2,306 m) and 2,670 m long along the axis (36 row pairs).
  - 1 g at the floor, a turn every 96 s (0.63 rpm), the rim at 151 m/s; walking feels a sideways
    pull of 1.9% of g.
  - The hull 592 mm of S690QL steel, 4.65 t/m2, weighing as much as its load: the floor and the
    roof (4.27 t/m2), the air's weight (0.65 kPa) and the air's push across the 68 m from the hull
    to the roof's ties (3.0 kPa, 3.22.14).
  - The homes: 252 plots round the ring (63 blocks of four), 36 row pairs, 17,055 homes a ring and
    34,110 the pair, 2,248 m2 of floor a home, so 1.11's allotment is 2,248 t a home. (Since the
    pasture belt, 2026-12-23: 16,577 a ring, 33,154 the pair, 2,313 m2 a home. The sums of this section
    are for 17,055.) The 55 x 55 m hangars on the underside (1.12), where each home also has its storm refuge; no shield water
    anywhere (1.11, 1.16).
  - The two discs (3.22.5) 4.7 km across, their frames holding no water, and the 80 m between the
    rings open, with no collar (1.16); 5.5 km long in all. (With one disc, decided 2026-12-20 in 1.18:
    0.72 Gt, about 1,051 TWh, 31 GWh a home; with the one-day orbit's steel spine (1.19) and the
    roof's 2 m panes (3.21.3), both decided the same day, 0.79 to 0.84 Gt, about 1,185 to
    1,294 TWh, 34.7 to 37.9 GWh a home.)
  - 0.75 Gt (rings 0.70, the discs' frames 0.05) and 1,103 TWh, 32 GWh a home. The frames are kept
    at the size they had for 10 t/m2 of water until the discs' own pass. (With that water in the
    discs and a collar, until 1.16: 1.14 Gt, 1,182 TWh, 35 GWh a home.)
  - If the train grows a ring a leg (3.22), one more steel ring is 348 Mt and 500 TWh: the yard
    builds it in a 365-day leg on 57 GW, where ring D needed about 0.8 TW.
- **Checked against the code 2026-12-19** (`ship_gen::sizing::hull_load_pa` and its test
  `ship_gen_the_steel_ship_matches_master_plan_1_14`): these figures first read a hull of 544 mm
  (4.27 t/m2), 1.12 Gt and 1,124 TWh (33 GWh a home), and one more ring of 334 Mt and 471 TWh on
  54 GW, because `material-rings.js` left the air off the hull. The generator counted it, as
  glass-roof.js case 10 does, and came out at 592 mm. The generator was right; the script now
  counts the air the same way, and both give 45.6 kPa and 592 mm.
- **Checked against the generator 2026-12-22:** with the roof counted whole (3.21.3's note) the hull
  carries 55.6 kPa and is 722 mm thick, 5.67 t/m2, and the ship weighs 0.89 Gt. The weights and
  energies above are from before that count. *Since 2026-12-23* we know the count leaves out the gutters, the columns and the
  frame that holds the hull against the air: with them the ship is about 0.95 Gt under the roof question 43 recommends, and
  1.16 under today's.
- **One working before many:** the other seven ships of 3.22.14's lineup follow once the steel ship
  and its homes work.
- **What follows, in the generator's lane:** the steel ship's order, the ring's radius and length,
  the discs at 4.7 km with no water (1.16), and the player's home moved onto it. Ring D's per-ring and per-train figures
  in 3.22 and the fleet-train research stay as worked examples. *Built 2026-12-19 and 20: the
  order (`data/ship/orders/steel_ship.ron`), its rings and the home on them, and one dry disc at
  the stern (1.18); see the steel ship's entry in docs/FEATURES.md.*

### 1.15 Direction 2026-12-19: the crew do the player's work, and have lives

His words, after 1.14:

> "Okay, cool, great start. Steel makes the most sense. Easier to start prototyping the automated build process with NPCs mimicking player behavior by harvesting materials, launching their mining drone, doing maintenance, etc. What the player has to do is what the other crew member NPCs have to do. We could even add personality traits, NPC memories, and more. Permanent crew are pretty much at a fixed number but, the populations can shift around to different ships based on relationships they form with other crew. Spouses, siblings, children, friends, etc."

The plan is in [crowd-simulation.md](crowd-simulation.md#crew-who-do-the-work-and-have-lives-2026-12-19) (Proposal): a crew member performs the player's
activities through the same actions, so the crew are how the yard's automated build is prototyped;
each has five personality traits, memories and relationships; and a fixed permanent crew moves
between ships to be near the people it is tied to. A home's 85 kg drone cannot feed a ring (one
steel ring would be about 4.1 billion trips), so the crew's share of the build is crewing and
maintaining the yard's industrial haulers and machines. Question 35 asks what is his to choose.
The same evening he asked for a demo character to follow, the captain first, donor-named crew and
a busy hangar feed: the plan is crowd-simulation.md's next subsection, and question 36 asks what
is his.

### 1.16 Decided 2026-12-19: no shield water anywhere; a storm refuge under each floor

His words, after the discs' and collars' water was shown to be 47% of a home's share of the train:

> "Let's go ahead and get rid of it. Since we got rid of the main shields."

- **No water shield anywhere** (question 31's remainder). The rings have been bare since 1.11; now
  the discs, skirts and collars hold no shield water either. The skirts, the collars and the
  closures held nothing else, so they go, and the gaps between rings and the train's ends are open.
  A disc is its frame and machinery: the yard, the docks, the drive, the jump core, the hub and the
  still homes (3.22.5).
- **The discs stay, as dry steel structures.** With no water a disc carries no shield, but it keeps
  its other jobs, and its dry structure is designed for them in the discs' own pass:
  - the locomotive: the drive, the yard, the jump core, and the reactors and radiators that feed
    them (3.22.5, 3.22.7);
  - the still end homes and the main hub (3.22.6);
  - the docks: craft dock on its faces, and the disc couples to the train on the spine, which it
    jacks itself along as the yard (3.22.5).

  Until that pass its frame keeps the size it had for the water, an upper bound. A disc is not an
  air closure: under the band roof each ring is sealed by its own edge walls (3.21.1). So the rings
  are sealed and habitable without a disc.
- **So a disc can undock and fly off, and its rings keep their air and their people.** The operator
  asked the same day whether a disc could detach entirely and leave the ring habitable. It can,
  because nothing a ring needs to stay alive depends on the disc:
  - each ring holds its own air inside its own edge walls;
  - a counter-turning pair cancels its spin through the spine (3.22.4);
  - each ring's air and water plants and batteries stand on its own underside, and its core reactor
    near its own axis (3.18.8).

  What leaves with the disc is what it carries: its drive, its pole of the jump field, its yard and
  docks, its still homes and hub, its reactors and radiators, and on the bow disc the collector that
  feeds the sunline (3.22.9). While a disc is away, its rings live on their own plants and on the
  other disc, if they keep one. A train cannot jump with a yard disc away, since the two are the
  field's poles (3.22.7). Without the bow's collector the crops grow under lamps, as far as the
  power the rings keep allows. How long a pair can live on its own is for the discs' pass.
  *Since 2026-12-22* (1.23) a ring has no jump of its own, so rings whose disc is away stay where they
  are until it comes back, or until another disc comes for them.
- **What it saves** (derived: the fleet-train research's section 12, `shield-depth.js` and
  `material-rings.js`): the steel ship falls from 1.14 to 0.75 Gt and from 35 to 32 GWh a home
  (1.14); a ten-ring train of ring D's size from 9.5 to 5.0 Gt, which nearly doubles its push on the
  yard's power and about halves what a jump charges. The discs' frames are kept at the size they had
  for their water, an upper bound until the discs' own pass.
- **What it costs: the dose** (derived, near a star at the solar minimum; lines through floors
  counted as water, then at three times, because soil and steel shield less a tonne). On the steel
  ship a floor takes about 85 to 150 mSv a year: 89 to 100 at mid-floor, up to 147 on the first row
  by an open end. With water in its discs it would have been 5 to 16. A ten-ring train of ring D's
  size takes 115 to 240, because its carbon hull makes a floor about half the steel ship's shield.
  Between the stars each rises by 1.7 to 3.3 times. It never makes anyone sick quickly. Over years
  it raises the risk of cancer and cataracts, which the realistic mode counts and a new body clears
  (question 31).
- **A storm refuge under each floor.** A big solar storm builds over hours, so the crew implant's
  flare alarm (game-setting-and-intro.md, section 2.4) sends people down to the underside below
  their home. There the floor overhead is 4.27 t/m2 and the steel ship's hull beneath is 4.65, each more
  than twenty times the 0.1 to 0.2 a storm shelter needs (a carbon ring's 0.44 t/m2 hull is twice
  it). On an open floor the storm comes in through the open ends: 17 to 29% of the sphere on the
  steel ship, so a storm like August 1972's, about 1.6 Gy in a space suit, would give about 0.3 to
  0.5 Gy there (a rough scaling). The warning and the walk down are a real event. His idea of the
  same day, "a water encased shelter or like core area or zones throughout the ship", is met by the
  refuge, which needs no water; a home may still wall rooms in water from its own floor allotment
  (1.11).
- **The still homes and the hub** have no floor around them: their walls are their whole shield,
  about 200 mSv a year near a star behind 1 t/m2 and 147 behind 2, and they need a refuge of their
  own. Both are for the discs' pass (the research's section 15).
- **The water's other jobs move into tanks:** the heat buffer (3.18.4), the water reserve and the
  fire mains (3.18), and an aborted jump's charge (3.22.7), whose 3.4 TWh would warm about 97 Mt of
  water by 30 K. Each is sized in its own pass, as working water, not as a shield.
- **Corrected the same day:** the dose figures first given for this choice, 169 to 307 mSv a year,
  came from a dose model that weighed the train's open ends twice and left out the floor under a
  person (the research's section 12). The figures above are the corrected ones.
- **What follows, in the generator's lane:** the steel ship's discs drawn as frames with no water, a
  refuge on the underside under each home, and the comment on `Shield::Bare` in
  `crates/humanity-ship/src/ship_gen/mod.rs`, which still says the discs and collars keep the water.
  *Checked against the code 2026-12-20: the disc is a dry frame (one, at the stern, since 1.18) and
  the `Shield::Bare` comment says so.* The refuge is built since 2026-12-22: one steel room of 25 m3 at
  the foot of each home's lift, for storms and for lost air alike
  ([ship-life-support.md](ship-life-support.md) sections 13.4 and 13.9).

### 1.17 Decided 2026-12-20: the Captain, his day and year, and shared hangar halls

His answers to question 36:

> "Not sure yet. We'll just call him Captain for now."

> "I think a shared hall makes sense. We technically should design a hangar that's single ship, multiship, and fit for the spinning ring and for the static nonrotating ships. Since we're not concerned about radiation that much we could have a single disc per train."

> "Yes, let's have it be the Captain. We'll want to develop a routine. Like a per day routine. We could even figure out how to schedule a full year for special events. Dynamically add/remove them."

- **The Captain is called Captain** until a name is chosen. He is the first person anyone can
  follow, the intro's one voice ([crowd-simulation.md](crowd-simulation.md#following-someone-the-captains-day-the-whole-ship-donor-names-and-a-busy-hangar-2026-12-19)).
- **The website's Avatar page shows the Captain's live home,** in the example's own shape, its
  generated file kept as his day 1 (that subsection, section 1).
- **His routine is a few day shapes, and the year has events added and removed while the world
  runs,** as data a modder edits and in an admin's editor beside the world clock (that subsection,
  section 7).
- **A home's craft leaves by a few locks shared along its hangar hall,** in the underside's floor;
  and hangars come in four kinds, one ship or many, on a spinning ring or a still structure: 3.22.16.
- **One disc a train** is his idea of the same message: 1.18, with question 37.

### 1.18 Decided 2026-12-20: one disc a train, at the stern

His words are in 1.17: "Since we're not concerned about radiation that much we could have a single
disc per train." It holds up. Two discs closed both ends against cosmic rays, split the work
between a yard at the bow and a hub at the stern, and were the jump field's two poles. With no
shield anywhere (1.16) the first reason is gone, and one disc can hold all the work. **Decided the
same day** (question 37): "Also, let's only have one disc." What he wants from the open end is 1.19.

- **What the one disc holds:** the yard, the docks and their hangars (3.22.16), the drive, the jump
  core, the reactors and their radiators, the main hub, the still homes, Arrivals and the gateway
  where transports come out of their jump.
- **At the stern** (*recommended*), the end away from the star: the still homes keep the view he
  asked for ("The vista would be drastically different", 3.22.1), looking out on full planets lit
  from behind, and Arrivals stays where it was. The bow keeps only a light still mast on the
  spine's end, carrying the crops' light (3.22.9), which now goes straight down the axis, since
  with no shield anywhere there is nothing for the bow disc's labyrinth to stop, and the jump
  field's second pole, a fitting, not a disc, with no jump core in it (1.23). (1.19 moves the
  collector beside the bow, out of the view, and leaves the mast a turning mirror.) At the bow instead, the disc would keep the
  collector's mount but its still homes would look down the train.
- **The yard grows the train sternward:** it builds each new ring round its rim and jacks itself
  back along the spine, so the newest ring still sits next to the yard (3.22.5).
- **The drive pushes from the stern,** and the spine carries the push in compression: about 32 MN for
  the ten-ring train of 1.16 at 6.5e-7 g, against about 44 GN to buckle its spine between two hub
  stations (derived: 3.22.4's spine, a tube 150 m in radius with a 25 mm wall, in carbon at
  70 GPa, over the 2,038 m from one hub to the next), some 1,400 times more than it carries.
- **Turning the train** to keep its axis on the star uses thrusters at one end: a push to start the
  turn and the opposite push to stop it cancel in both the turn and the drift, for the same
  propellant as a pair at both ends (about 700 t a year, 3.22.5).
- **Getting about:** the whole train's arrivals come in at one end, and the far rings are reached by
  the spine's rail at 0.1 g: the steel ship's 5.5 km in about 2.5 minutes, a ten-ring train's
  20 km in under 5 (derived).
- **The steel ship** falls from 0.75 to 0.72 Gt, from 1,103 to about 1,051 TWh and from 32 to 31 GWh a
  home (derived: one cap's frame less, 0.026 Gt and 52 TWh in steel, the fleet-train research's
  `material-rings.js`, section 3). Every ship of 3.22.14 drops half its caps' share, 1 to 3.5%. (The
  generator now makes it 0.89 Gt, because it counts the roof whole: 3.21.3's note of 2026-12-21.)
- **What it costs:** one disc is one place where the drive and the jump can fail, but the rings live
  on without it (1.16: each ring is sealed by its own edge walls and has its own plants). A train
  that splits needs a second disc built first, by the yard (3.22.5), for the half that leaves.
  A colony module is a pair of rings and one disc.
- **What follows:** the generator draws one disc, its order naming a `tail` disc and a `head` mast
  (3.22.12), and the research's figures, which count two caps, are re-run with one.

### 1.19 Decided 2026-12-20: the open end, a view of the stars, a planet or the star

His words, deciding question 37:

> "Also, let's only have one disc. That way one side of the ship is always open with a place to see stars or the planet. Like Earth orbit it'd be cool to have the open side facing the planet. Or the sun."

The figures are derived in the fleet-train research's `open-end.js` (section 16), for the steel
ship of 1.14 with one disc (1.18). Proposal, apart from the one disc and the open end.

- **One disc, at the stern; the bow end stays open.** Nothing stands over it but a light still mast
  on the spine's end, for the crops' light and the jump field's second pole (below).
- **What the open end shows from a ring's floor:** the open end itself spans from just over the
  ring's end wall up to 74 degrees from the middle of the bow ring, 60 from its far end, 48 from the
  middle of the stern ring, and the sky through it turns once a spin, every 95 s, as the floor turns
  under it. At the other end the disc fills the view, as before (3.22.6).
- **But the roof hides its low part** (corrected the same day). Looking toward an end, a line meets
  the vaults, which run along the axis, at a grazing angle. The ribs, 0.9 m deep every 2 m, hide
  everything below about 31 degrees up, and the glass itself passes only 24% at 20 degrees and 2%
  at 10 (the band roof research's [follow-up of 2026-12-20](../reference/research/2026-12-18-band-roof-forms/README.md#follow-up-the-ribs-larger-panes-and-the-view-toward-the-ends-2026-12-20)).
  So through the roof the open end shows stars from about 31 degrees up (from about 11 with the
  slim bars 3.21.3 decided the same day, though four bare panes pass little below 20; 1.21 opens it
  further), and a planet dead on the axis, the star or anything near them, never.
- **So the bow ring's front wall is the window** (decided 2026-12-20, 1.21). The ring's edge wall
  facing the open end is glazed like the roof, and a promenade runs along it. Looked through straight on, its four
  panes pass 75% (more with coatings), and dead ahead stands whatever the open end faces: from a
  one-day orbit a planet 17 degrees across, 33 full Moons, turning like a globe once every 95 s as
  the ring turns. When the open end faces the star, the wall's panes darken, as a welder's glass does.
- **Facing the star,** as the train does while it crosses a system (3.22.9: the hulls edge-on to the
  star and shaded), costs nothing new: turning once a year puts 13% of the spine's capacity into
  each ring's gyroscopic couple. The star itself is dead on the axis, so no direct sun falls on a
  floor; the front wall and the mast frame it, and filter it.
- **The crops' collector moves beside the bow** (changing 3.22.9). On the axis ahead of the bow,
  the steel ship's collector (78 km2, 5 km in radius) would fill the middle of the view from the
  end wall up to 19 degrees at 20 km out, hiding the star and anything near it. Beside the bow,
  outside the view, it sends its light to a turning mirror on the mast, and the mirror sends it down
  the axis as a narrow beam, about 300 m in radius round the spine: 368 suns, against a limit of
  about 46,000 for sunlight, so the mirrors hold it as a solar furnace's do. From the middle of
  the bow ring the mast's mirror shows high in the view, 58 degrees up and 13 across. (*Corrected 2026-12-23, 1.26:* 53 and 12, since the whole
  mirror stands clear of the ring; the beam widens to about 850 m in radius by the stern; and the
  collector keeps its place beside the bow and does not swing round the mast.) Sunlight
  pushes on the film with about 350 N, which a tether to the mast holds. And since the collector
  no longer needs the axis on the star, the crops keep their sunlight whichever way the open end
  faces; the collector swings round the mast on its tether to stay in the sun.
- **Facing a planet** (his Earth orbit): to keep the open end on a planet the train turns once an
  orbit, and the spine carries each ring's gyroscopic couple while it turns (3.22.5's pairs), so how
  close the ship can watch from is set by the spine:

| | The spine as sized (25 mm wall) | A one-day orbit | A low orbit (an hour and a half) |
|---|---|---|---|
| From Earth's centre | 564,000 km, beyond the Moon | 42,000 km, today's geostationary height | 6,800 km |
| Earth looks | 1.3 degrees across, 2.5 full Moons | 17 degrees across, 33 full Moons | 140 degrees across: most of the open end |
| The spine where the couple runs | as built | a steel tube, 0.35 m wall: about 14 Mt, 2.0% of the ship, and 28 TWh, 2.7% of its energy | 5.4 m of steel: about 220 Mt, 30%, and 440 TWh, 42% |
| What the floors feel | nothing | a sideways push of 0.2% of a g, too small to feel | "down" leaning 2 degrees one way and back each 95 s turn, like a ship's roll |

  **Decided 2026-12-20: the one-day orbit** (question 38): "Yes, one-day orbit". The spine where
  the pair's couple runs, 5,420 m from one ring's far bearing to the other's, is a steel tube
  150 m in radius with a 0.35 m wall, and the hubs and spokes are sized to match: each bearing
  takes about 340,000 t-force, and the rim's sideways push, 0.2% of its weight, reaches them
  through the spokes. Low orbit is out. (*Corrected 2026-12-23, 1.29:* that was for a ring of 350 million t. The ring of 1.28 weighs 446, so the
  wall is **0.46 m**, about 18 Mt and 37 TWh, and each bearing takes about 436,000 t-force. The spine stays 150 m in radius.)

  *Corrected the same day:* the recommendation first put to him thickened the carbon wall to 1.2 m
  and gave only its mass, 10 Mt. Carbon composite takes 164 kWh a kg with its precursor, so that
  wall would have cost about 1,640 TWh, more than the whole ship's 1,051. Each material at its own
  working stress for a load that never lets up gives steel at 28 TWh and the stronger carbon
  composite (T700S, 0.1 m wall) at 127 TWh, so steel, the steel ship's own material, carries it
  (the fleet-train research's `open-end.js`, part 4).
- **Off the star, the hulls take sunlight on their sides:** about 3 to 7 GW on the steel ship for a
  hull that absorbs 10 to 20% of it (derived: 24.8 km2 side-on at 1,361 W/m2), which the skin's
  louvres shed (3.22.9's thermostat). A planet's shadow, 72 minutes a day at most in a one-day
  orbit near the equinoxes, turns the crops' lamps on.
- **The jump field's second pole** is a fitting on the mast, as 1.18 says. It has no jump core: only
  the disc jumps (1.23).
- **What follows:** the generator draws one disc at the stern and, later, the mast (ship-gen is
  told); the collector beside the bow and its tether are a sunlight rung of their own (3.22.9).

### 1.20 Proposed 2026-12-20: topside and underside, a town centre a ring, the trams and the way to the other ring (open)

The homestead lane's plan for the steel ship's rings, in [home-grid.md](home-grid.md) sections 10
to 16, answering his words of the same day:

> "We have an aboveground and below ground or top deck below deck, i don't know what the right terms are. Top side is residential, gardens, etc. Bottom side is industrial."

> "We also need to come up with a centralized gathering zone like a mall and town hall."

> "We need to figure out the ramps, walls, ladders, elevators, train rails around the ship. All that stuff."

- **The words, settled the same day by that lane** (home-grid.md, "The words"): **topside** is the
  ring's floor and everything on it under the band roof; **the deck** is only the 5 m structure
  under it; the **underside** is the 13 m clear level under the deck, its floor 18 m below topside;
  the hangar hall is a place on the underside. "Level 0", "the deck below", "the hangar deck",
  "the level below" and "negative levels" are retired as names of a level, and this plan uses the
  new words since; his quoted words stay as he said them.
- **Zoning** (section 10): topside quiet, green and on foot (homes, gardens, parks, commons, and
  the cells holding the public stairs, the ramps and the air shafts); the underside loud and heavy
  (home pods, yards, hangars and their halls, freight, the trams, and each ring's air and water
  plants under the shaft cells and the town centre, 3.18.8's note).
- **Two tiers of gathering place** (section 11): a neighbourhood commons cell for about every
  78 homes, about 218 a ring, each within 420 m by the paths of every home it serves, with the
  mess hall the planning rules ask; and one town centre a ring, at its middle on Main Street. The
  centre is two blocks facing across the middle street, 142 x 220 m, with the square, the town
  hall, the ring's hall (1,000 seated), the clinic, the library, the sports hall and a mall of
  12,000 m2 to let: about 25,200 m2 of floor. General Services folds into the town hall's block.
  The rings meet only through the still hub, so the ship's council meets in one ring's hall with
  the other joined by screen.
- **The trams run under the floor, fast only along the axis** (sections 12.1 and 12.6). Moving
  round the ring adds to or takes from the floor's speed of about 150 m/s, and a rider's weight
  with it. So 21 along lines a ring run the ring's length under every third cross path at 12 m/s,
  10 stops each, and one round line cruises at 7 m/s and never above 10 (a rider within about 10%
  of their weight), in a 14 m strip of the middle hangar band, whose berths become 41 m along.
  A stair cell, a public stair and two lifts, stands over each of the 210 stops, and every home
  is within about 490 m of one.
- **Between topside and underside** (section 12.3): each home's own lift and spiral stair, the
  stair cells, helix ramps for carts and small vehicles, escalators from the town square down to
  the central station, and goods lifts at the town centre and the hub ends.
- **The underside is an underground building** (section 12.5): sprinklered, with 3-hour fire
  walls round the ring along the edges of every hangar band and a door through them every 40 m.
  Roads run only there, along the hangar halls and under the cross paths without a tram
  (section 12.9).
- **The way to the other ring** (sections 12.7 and 12.8): an along line to the hub end, a lift up
  the edge wall's 66 m, a spoke lift 2,220 m up to the still hub, a transfer car matching the
  other ring's spin, and down the same way. That is about 32 minutes from hub end to hub end and
  about 70 from far end to far end. The farthest home is about 19 minutes by tram from a town
  centre, 12 on average, since there are eight a ring (1.28); by electric bicycle or cab 8 and 5 (home-grid.md 12.12).
- **Homes are copies now, and every one its own later** (section 13), all of it data.
- **Open:** home-grid.md section 16's questions are his, each with a recommendation the work
  follows until he answers; among them no roads topside (13). What the plan asks of the ship generator went to that
  lane through the orchestrator (home-grid.md section 14).

### 1.21 Decided 2026-12-20: a clearer view toward the open end, cost no object (the turned vaults to judge by eye)

**His decisions, the same day** (question 40, relayed by the orchestrator):

- **The coatings and the bonded panes:** "I like the sound of this." Decided.
- **The vaults turned round the ring:** "I guess we can see how it looks this way." To build and
  judge by eye. The ship generator makes the vaults' direction a field in its data, so both ways
  can be generated and compared.
- **The bow ring's front wall and its promenade:** "I definitely want to keep this. Great idea."
  Decided.
- **The observatory on the mast's tip:** "That could be cool too! Places to visit around the ship
  where people can hang out. There's a chance people could have weddings in-game and other cool
  events, so we want to have cool places to take shots." Decided. His wider words are a
  direction for the whole ship: places worth visiting, for gatherings, events such as weddings,
  and pictures. The promenade and the observatory are the first two.

The proposal as put to him follows.

His words, told that the roof hides the low part of the open end (1.19):

> "Is there any way we could increase visibility in a scientifically accurate way? Let's assume we have unlimited resources for this ship so cost isn't really a problem unless it's like exotic matter that doesn't make sense."

Each technique put to him was worked through with real optics, for the steel ship's band roof as
decided in question 39; the figures are derived in the band roof research's
[follow-up of 2026-12-20](../reference/research/2026-12-18-band-roof-forms/README.md#follow-up-opening-the-view-toward-the-open-end-cost-no-object-2026-12-20)
(`open-view.js`). Elevations are degrees up from the floor, looking toward the open end; a
percentage is the share of the view that comes through.

- **First, a correction.** The slim bars hide 19% only straight up or along their own way. A line
  crossing them loses more as it slants, 26% at 45 degrees, 37% at 30 and 54% at 20, and nothing
  passes below 11 degrees (3.21.3 said 19% at any angle). Through the decided roof the open end
  shows 2% at 15 degrees, 9% at 20, 28% at 30 and 48% at 45.
- *Recommended, all four together:*
  1. **Wide-angle coatings on every glass surface, and the panes bonded.** A graded coating whose
     index rises smoothly from 1.05 at the air to the glass's 1.46 cuts a surface's reflection at
     20 degrees from 16% to 2%. Bonding the scratch pane and both pressure panes into one
     laminated block, as aircraft windscreens are built, leaves four surfaces instead of eight,
     with the debris pane still apart. Through today's roof the open end then shows 19% at
     15 degrees, 39% at 20, 59% at 30 and 72% at 45. Cost: about 18 g of coating and 3.3 kg of
     interlayer a m2 of roof, against the panes' 400 to 800 kg.
  2. **Turn the vaults to run round the ring,** each arch spanning along the axis between valleys
     over every third street (222 m). The bars then run toward the open end instead of across
     it, and each vault turns a flank to the open end, so with the coatings the open end shows
     55% at 5 degrees, 68% at 10, 73% at 15, 74% at 20 and 79% at 30. The bars stay 37 cm, the
     columns about as many (8,200 a ring against 8,000), each holding the same load, and the
     gutters as long, so nothing is added. The price: the view round the ring between about 14
     and 30 degrees, toward the far side's homes, falls from 66% to 29% at 20 degrees (coated);
     and the columns stand in every third street, 2 m wide every 21 m in a 6 m street
     (home-grid.md 12.2), instead of on the cross paths. (Built 2026-12-22 at 28.5 m apart, so that
     none stands in a home's car berth or gate's walk, 5,544 in all: ship-generator.md.) Vaults one row pair long (74 m) do a
     little better and take a third of the bars' steel, with three times the columns and
     gutters, each carrying a third of the load. (*Since 2026-12-23* recommended, over the back fences: question 43. "A little better" holds only above 40 degrees once
     the gutters' depth is counted.)
  3. **The bow ring's front wall, glazed, with its promenade** (1.19): 89% straight ahead, coated,
     and from a ring the only view of the planet, the star or anything else dead on the axis:
     the whole planet from within about 10 m of the wall, its upper half from farther back, a
     slit from the ring's middle (the wall spans 33 degrees up from 100 m back and 2.8 from
     1,335 m). About 0.38 to 0.76 Mt of glass, 0.05 to 0.1% of the ship. (Those figures are for a
     wall 66 m tall. Built 2026-12-22 it is 30 m tall, spans 17 degrees up from 100 m back and
     weighs 0.34 Mt: the last bullet of this section.)
  4. **An observatory on the mast's tip** (its sizes: 1.26), ahead of its turning mirror: a glass dome (25 m in
     radius, a judgement) showing the whole sky ahead, every line through its glass straight on
     (81% coated). The mast is still, so the dome is weightless; it is reached by the spine's
     rail, and storm-shuttered as the ISS's Cupola is. At most about 5 kt and 9 GWh. Not on the
     spine's end, where the mast and the mirror's annulus would stand in front of it.
- **What fails, and why:**
  - **A sawtooth roof facing the bow** works near the angle it is cut for (81% at 15 degrees for
    faces at 75 and 15) and loses on either side (52% at 30). It costs 22 to 37% more glass and
    bars, and dims the view straight up and toward the stern. Turned vaults give the same flank
    toward the open end without the back faces.
  - **A tension roof** is not a new option: question 39's slim bars already hold the air in pure
    tension, with no depth beyond their 37 cm. Their crossing the view is what turning the
    vaults fixes.
  - **A mirror round the spine** squashes what it shows sideways (Earth from a one-day orbit 1.3
    to 3.8 degrees wide and 17 tall), shows it only to people within about 300 m of it along the
    axis, and hangs 1.8 km2 of mirror over the bow end; made of flat facets, its windows change
    every 12 s, since the floor turns under the still spine. **Small flat periscope mirrors above
    the roof,** turning with the ring, do work: a steady window 15 degrees across onto what lies
    dead ahead, straight overhead, 77% coated. Whether to hang them over the streets is a matter
    of taste.
- **Nothing here is exotic:** wide-angle coatings, laminated glass, steel vaults, glazed walls, a
  dome and mirrors are all made today.
- **What follows:** the coatings and the laminate are the glass's data (with ship-gen). Turning the
  vaults is the generator's roof rule, a data field so both ways can be seen, and moves columns
  into the homestead lane's streets if it stays. The front wall and the observatory wait for the
  discs' and the mast's pass. Question 40, decided.
- **Built 2026-12-22: the front wall and its promenade** (ship-generator.md rung 4). With the vaults
  turned, the wall reaches the gutters, 30 m up, not the crown at 66 m, so its figures are smaller
  than item 3's: it bows out 4.5 m on 15 cm bars, and its glass and bars weigh 0.34 Mt (derived).
  Its share of the view back in the ring shrinks with it: 17 degrees up from 100 m, not 33.

### 1.22 Direction 2026-12-22: animals in sections, a gene vault in every ring and disc, and a ship that seals

His words, answering what herds a ring keeps and whether its air may ever fail:

> "Maybe we should grid the drum and assign sections to various animals? What livestock animals can
> share a living area and which can't? We should add a genetic vault to ever mothership ring and disc
> containing the DNA of all the creatures of Earth. Heavily shielded from radiation and damage. Top tier
> materials"

> "I guess we should plan for that in the ship design. Like shutters or something that can seal the area
> in the event of decompression? An alien invasion is an event that'll happen. Including of infinite
> different alien species. From techy to animalistic to demons to whatever else we can dream up."

Planned the same day, each in its own document, with nothing built. Each ends with what is his to decide:

- **Animals:** a pasture belt one row pair deep round each ring's disc end, which the herds walk in 94.5
  days; who can share ground with whom; the parks left to people ([ship-animals.md](ship-animals.md)). It
  takes 478 of a ring's homes, and has stood in the ship generator since 2026-12-23.
- **The gene vault:** every named species, up to 50 individuals each, asleep in a 24 m room behind 2.4 m
  of steel; about 50,000 t each, two in a ring and one in the disc ([gene-vault.md](gene-vault.md)).
- **Sealing:** a holed hall stays open and the ring's air feeds it through flaps in the deck; small rooms
  shut ([ship-life-support.md](ship-life-support.md) section 13).

### 1.23 Decided 2026-12-22: the discs jump, the rings do not, in hops with stops between the stars

His words, answering question 10b (his answers of 2026-11-03 and 2026-11-07 differed on whether the
motherships jump):

> "The discs were what allowed the jumping. The rings don't have jump ability themselves. The discs are kinda like tow trucks with habitats on them for the crew. They wouldn't make the full jump in one go. It'd be some arbitrary distance so that we have stops between stars for gathering material and a recharge time for the jump."

**Decided:**
- **The disc has the jump.** The jump core is in the disc and nowhere else on the train (small craft
  still jump by themselves, decided 2026-11-03). A ring has no jump of its own: a disc tows it, the way
  a tow truck pulls a car. So the mast at the bow (1.18), which holds the far end of the disc's field,
  carries no core and jumps nothing.
- **People live on the disc:** its crew ("habitats on them for the crew").
- **A crossing is several hops, never one.** How far a hop goes is a number we choose.
- **There are stops between the stars,** to gather material and to recharge the jump.

- **A disc can leave its rings and jump alone,** as a tow truck would (decided the same day; asked
  whether it can: "Yes, it can"). It needs reactors of its own for that (1.24).

**What follows from it, which he has not said (J):**
- **The rings a disc leaves** stay where they are, sealed, with their own air and power (1.16), until
  it comes back. Another train's disc could come for them instead, so rings that lose their disc wait
  for a rescue and are not lost.
- **The disc's still homes (3.22.6) are its crew's.** Whether a disc's crew also keep a plot in a ring
  is not asked yet (question 25).

**The hops and the stops** (Proposal; the figures are derived by the fleet-train research's
`stops.js`, its section 17). A hop is 1 light-year to start, the jump reach of
game-setting-and-intro.md 3.3, and neighbouring stars are about 4.2 light-years apart (3.22.8):

| A hop of | Hops to the next star | Stops between the stars |
|---|---|---|
| 0.5 light-years | 9 | 8 |
| **1 light-year (the start)** | **5** | **4** |
| 2 light-years | 3 | 2 |

- **How long a stop lasts: about a week. DECIDED 2026-12-22** (question 42). Asked how long the ship should stop
  before its next jump, he said "About a week". His server runs in real time, so it is a real week, and the way
  to a neighbouring star has four of them. The recharge is what fills it: by 3.22.7's sum a 1 light-year hop takes
  315 GWh for the steel ship, which is a week's work for the rings' spare power and 30 reactors on the disc
  (1.24). *Corrected the same day (1.24):* this first said 16 hours, on 20 GW of reactors, a figure 3.22.7 used
  only for scale.
- **The lamps and the jump share the reactors.** There is no star to light the crops at a stop, and
  so the lamps take most of the reactors by day and the jump gets them at night (1.25, question 41). *Until
  2026-12-23 this said the ship cannot light every floor to crop level; with the best reactors it can. It also let the crew dim
  the lamps to leave sooner. Not since question 41 was decided: a dark street means something needs fixing.*
- **What there is to gather:** small icy and rocky bodies that drift between the stars
  (game-setting-and-intro.md 3.2). The nearest is about 1 AU away, and 11 to 23 of them lie within the
  drones' 3 AU reach ([drone-mining.md](drone-mining.md) section 2). One 200 m across is about 4 Mt,
  some 120 t for each of the steel ship's homes. So a stop offers more than drones can carry off
  while the jump recharges. What the fleet brings home depends on its haulers and on how long it
  chooses to stay. A lone planet with no star is a rare find, and an event.
- **A beacon at each stop** (J): beacons a light-year apart are what would keep the lifeline reaching
  back to Earth (game-setting-and-intro.md 3.6), and the stops are a light-year apart too.
- **Why not one long hop, or many tiny ones:** the jump's sum has an opening term, paid at every hop,
  so short hops cost more in all; long hops give fewer stops to gather at.

**As data** (`data/fleet/drive.ron`, planned): `hop_ly`, how far one hop goes; `charge`, the opening
term and the kilowatt-hours a tonne a light-year; `recharge_power_gw`, what the reactors give it. The
realistic mode works the recharge out from the ship's mass; the simplified mode uses one row,
`recharge_hours`, 168 to start: his week. The crew's upgrades raise the reach (game-setting-and-intro.md 3.4).

### 1.24 Worked out 2026-12-22: the steel ship's reactors, and what does not fit

His rule was set on 2026-12-15 (1.8): "Like 1 per drum or one per 500 homesteads or whatever. ... I figure
we want to make sure every home could be operating at 100% with all machines running, in case of
catastrophe or war time." Until today the game had one reactor for the whole ship. These are the sums for
the steel ship (1.14), from the fleet-train research's `power.js` (its section 18). All are derived.

*Since 2026-12-23 the ship carries a better reactor (1.25):* his rule stays, and each reactor gives
302 MW where these gave 30. The same day the pasture belt took 478 homes a ring, so the counts are 34 a ring and 68 in all. The sums below are the KLT-40S's, kept because they show why it was not enough.

**The rule, as data:** `homes_a_reactor: 500` in `data/ship_power.ron`, beside what one reactor gives (30 MW).
The game counts the ship's homes from its generator, so another ship gets its own number. Each ring counts
by itself, because a ring keeps its own power while the disc is away (1.23).

| | One ring | The ship |
|---|---|---|
| Homes | 17,055 | 34,110 |
| **Reactors (KLT-40S class, 30 MW each)** | **35** | **70** |
| Power | 1,050 MW | 2,100 MW |
| Every machine in every home on at once, and the ship's own machines | 704 MW, 24 reactors | 1,409 MW, 48 |
| To spare then | 11 reactors | 22 |
| An ordinary day | 93 MW | 186 MW |

- **A home's share:** the homestead draws about 33 kW with everything on. The ship's own machines take about
  8 kW a home by day, nearly all of it drying the air the plants breathe out.
- **Why not people times 10.8 kW** (closed-loop-test.md 6.3): that is a person's whole food grown under
  lamps, averaged over a day. For 34,110 people it gives 368 MW, 13 reactors, too few to run every home at
  once.

**Do they fit?**

| | The 70 reactors | Against | Fits? |
|---|---|---|---|
| Weight | 131,000 t, 3.8 t a home, without their turbines | the ship's 0.89 Gt: 0.015% | yes |
| Room | about 2,000 m2 each with its turbines (a guess) | 0.18% of the underside | yes |
| Fuel | 355 kg of uranium split a year on ordinary days, 10 g a home | | yes |
| Heat, near a star, every reactor flat out | 27.9 km2 of hull skin a ring, sunlight included | 38.7 km2 a ring | yes |

**What does not fit:**

1. **Daylight on the whole floor by lamps.** Near a star the light is free. At a stop between the stars
   (1.23), lamps as bright as the game's day over a whole ring take 8.1 GW, 271 more reactors, and their
   heat needs 55.9 km2 of skin where the ring has 38.7. A better reactor (29% instead of 20%) needs 39.0,
   still a little too much. **What does fit:** full light on the gardens and greenhouses alone, and the
   streets, lawns and parks lit like a bright room (400 lux). That takes 1,044 of the ring's 1,050 MW by day
   and 7.6 km2 of skin. It leaves no reactor spare by day, so one that fails dims some gardens until it is
   mended. This is what 3.18.1 already advised. Question 41. *Corrected 2026-12-23:* the greenhouses' beds are 124 m2 a
   home and not 77, and dark lawns need no drying, so that is 1,098 MW, two reactors short. It also left the
   fruit trees in the dark (1.25).
2. **A quick recharge.** The jump's charge is a number we made up (3.22.7), 315 GWh for a light-year. The rings'
   reactors have power to spare only at night, about 22.5 GWh, so alone they need about 14 days. More
   reactors on the disc shorten it, and one face of the disc could shed the heat of 59 at most:

   | Reactors on the disc | A stop lasts | Their heat, of one face's 17.3 km2 | The disc jumping alone is ready in |
   |---|---|---|---|
   | 0 | 14 days | 0 | never: it has no power of its own |
   | **30 (his week)** | **7 days** | 8.7 km2 | 10 hours |
   | 60 | 5 days | 17.4 km2 | 5 hours |

   **He chose about a week (2026-12-22, question 42), so the disc carries 30,** 100 in the whole ship. They are the
   jump's and not the homes': the rule of one for every 500 homes still counts 70. They also let the disc jump
   alone (1.23), which it could not do with none.

   **The week holds for a ship of any length:** a ring adds 153 GWh to a hop, gives back 79 GWh of it in a week's
   nights, and needs 15 reactors more for the rest. One face of the disc can shed the heat of enough for three
   rings. A longer ship puts the rest in its rings, where 15 take 4.4 km2 of a ring's skin and 31 are free at a
   stop.
3. **The yard on reactors.** Its 57 GW is right for the work: 348 million tonnes a year at 1,440 kWh a tonne is
   57.2 GW. By these reactors it would take 1,900 of them and 553 km2 of radiator, seven times the skin
   of both rings. So the yard keeps to what 3.22.8 already says: it works at a star, on sunlight. Its mirror
   is 7.3 km in radius at the Earth's distance from the Sun, if a quarter of the light becomes work. Its data
   file and the Colony page said "its own reactors", and now say sunlight.

**One page still says otherwise:** the ship generator's lineup shows the steel ship at 784 MW with every home on
and 69 on average, from 3.18.1's older homestead and without the drying. Its lane has the new figures.

**Built 2026-12-22:** the count of the rings' 70, on the Colony page. **Not built:** the disc's 30 and the jump they
charge, the reactors as things in the ship, their heat, their share among 500 homes, a reactor failing, the lamps
at a stop. The ship stands by a star today, so
nothing a player sees depends on the lamps yet.

### 1.25 Worked out 2026-12-23: the best reactors, and daylight between the stars

Three things he said about a stop between the stars (question 41), the same day:
- "So, cooling is the issue? What could we do to the hull to improve cooling?"
- "What about the orchards that aren't in the gardens by throughout the habitat area?"
- Told that a better reactor does most of the work: "Let's make sure we go for the best reactors possible."

All sums are derived, by the fleet-train research's `cooling.js` (its section 19). An independent check went over the heat,
the trees and the air twice, and over the choice of reactor once.

**The answer: with the best reactor, the whole floor can have daylight between the stars, orchards and lawns too.** His
rule stays as it is, one reactor for every 500 homes, 34 a ring (16,577 homes, since the pasture belt of
[ship-animals.md](ship-animals.md)). Daylight everywhere takes 28 of them. Six are to spare.

**Decided 2026-12-23 (question 41): an ordinary day everywhere on the ship between the stars, in the rings and the disc
alike.** The light fails only when reactors or cooling panels are damaged or switched off. Then the lawns and streets dim first, the
trees next and the garden beds last, so a dark street means something needs fixing. His answer:

> "Sounds good to me. The fleet should probably be healthy and safe majority of the time. We could add drills as like a test but, make it lore appropriate. Nothing actually damaged but, it's simulated. Like drills on a real submarine."

- **The disc's day** comes from the three reactors it carries for the jump (below). By day they are free, because the rings'
  can charge the jump at night. They would light 4.2 km2 like day, as much floor as 1,817 homes have in a ring (`lamps.js`).
  How much floor the disc's crew live on is not designed yet (3.22.6), so that is the most it can have. While a disc is away
  from its rings, its lamps and its jump share the three.
- **Healthy and safe most of the time.** The light goes the way the ring's air already does: something always causes it, never
  chance ([ship-life-support.md](ship-life-support.md) 12.11).
- **A drill only pretends.** The ship says it is a drill, and nothing is broken or lost: the reactors keep running, and the gardens, the
  air and the ship's heat go on as if there were none. The drills for failed light and for an air leak are planned with the
  others ([alien-invasions.md](alien-invasions.md) section 5).

**Why the reactor and not the hull.** Cooling was the only thing in the way (1.24), and four fifths of the heat was the
reactors' own waste. The KLT-40S turns a fifth of its heat into electricity and throws the rest away barely warm. That is
the hardest heat to be rid of, because what a panel sheds goes with the fourth power of its temperature: 413 W a
square metre at 27 C, 1,306 W at 127 C. So the best reactor is one that wastes little and lets it go hot.

| Reactor | Heat it turns into electricity | For daylight on a ring | Hull used, of 38.7 km2 | How real |
|---|---|---|---|---|
| KLT-40S, water (the ship's until today) | 20% | 276 | 107 | powers Pevek since 2020 |
| BN-800, sodium | 39% | 11 | 51 | runs since 2015 |
| HTR-PM, helium and steam | 40% | 83 | 49 | commercial since December 2023, in China |
| BREST-OD-300, lead | 43% | 28 | 45 | being built, due 2028 or 2029 |
| **GTHTR300, helium turning its own turbine, at 950 C** | **50.4%** | **28** | **27** | **a finished design from Japan, never built** |

(Every row leaves its heat as it is made, so the reactors can run all night too, and counts the 16% more panel that
NASA's 2026 design takes than the bare rule. The three better steam plants fit at 31 to 34 km2 with their panels at 127 C,
and then make only 27 to 31%.)

- **Why this one wins twice.** The helium that cools the core drives the turbine itself, with no steam between. What
  is left over leaves along a slide from about 170 C down to 28 C, where steam lets nearly all of its waste go at one low
  temperature. So a square metre of its panel sheds nearly twice what a steam plant's does at its best efficiency.
- **What is proven and what is not.** Japan's HTTR ran its core at 950 C and full power on 19 April 2004. The reactor
  half also runs in China at 750 C. The turbine is the open part: the one large helium turbine that made power,
  Oberhausen in Germany (1975 to 1988), made 30 MW where 50 was designed, at about 23% where 31% was. If this one
  fell as far short in power, each would give 185 MW: a ring's 34 would light about three quarters of its floor, and the
  whole floor would take 45. The hull would still cool them.
- **The one to fall back on is the lead reactor,** BREST. With its panels at 127 C it lights the whole floor with 38 reactors
  and 31 km2, and one is being built.
- **The price of a cool finish** is a big heat exchanger between the helium and the panels, about four times the surface of
  the Japanese design's. With the design's own, the hull used is 30 km2 and not 27.
- **Fusion** has made no net electricity on any machine yet, so there is nothing to size a ship by. When one does, it
  becomes a row of this table.
- **Fuel is no reason to choose otherwise.** Lead and sodium reactors can make as much fuel as they burn, but the ship
  splits only about 140 kg of uranium in an ordinary year, and 130 kg more in a week of full daylight. Only part of the
  fuel a reactor loads gets split, so it takes on about 1.2 t of enriched uranium for an ordinary year.

**Do 34 a ring fit?**

| | The 34 of a ring | Against | Fits? |
|---|---|---|---|
| Weight | 170,000 t, at a guessed 5,000 t each with turbine and shield | 0.04% of a ring | yes |
| Room | 4,000 m2 each (a guess) | 0.4% of the underside | yes |
| Panels | 0.44 km2 each, about 670 m square, on the hull's outside and insulated from it | 15.1 of 38.7 km2, and the rooms' own heat takes 14.4 | yes |
| An ordinary day near a star | 91 MW | a third of one reactor | the rest stand by |
| Every machine in every home on at once | 686 MW | 3 of them | yes |

**The orchards.** 1.24 lit the garden beds and the greenhouses and nothing else. By the garden plans a ring has 263,000
fruit trees and 193,000 fruit bushes in the open: 15 trees and 12 bushes at an average home, and the rest in the parks, the
commons, the town square and the mall. At 400 lux, about 1% of the game's day, they would probably have lost their
fruit: 5 or 10 days under 92% shade made whole young apple trees drop all of theirs, when it came 18 to 28 days after
bloom. Now they stand in daylight with everything else. If a ring is short of reactors they come right after the
beds: thirteen reactors keep the beds, the greenhouses and every fruit tree and bush at about six sevenths of the day's light.
(Six would do it with lamps close over each plant; from a roof 30 to 66 m up, a lamp lights the ground beside it too.)

**The lawns** would have had a month of it, because the way to a neighbouring star has four stops in a row (1.23). In one
trial of tall fescue kept under a cover, every plot lived through two weeks, 2 of 3 through four, and none through six. Meanwhile the ring's air would have gone from about 400 ppm of carbon dioxide to about 900
after one week and 1,600 after four, stuffy but under the 3,700 where headaches start.

**What was weighed for the hull itself:**

| Idea | Verdict | How real |
|---|---|---|
| Fins on the hull | almost nothing. The ring's outside already faces space all round, so fins mostly shine at each other: 100 m tall all round adds 20% at the very most, 11% of it only for being blacker | |
| Wings standing clear of the ship, both sides shedding | the way, if the hull ever were not enough: 6 km2 a ring. They must stand still, on the spine or behind the disc, so the heat has to cross a turning joint | flown, small: the space station's six shed 70 kW |
| Hotter panels | worth a little here: at a coldest point of 57 C instead of 28 the hull used falls from 27 to 24 km2, for 30 reactors instead of 28 | NASA is developing panels for 550 K |
| Droplet radiators: hot drops sprayed across open space and caught again | 5 to 10 times lighter than panels, but weight is not our problem, and a spinning ring would fling the drops away. For the still disc or small craft | tried on the space station in 2014, and cut short when the drop collector's rotor stopped |
| Boiling water away into space | an emergency measure | flown: the Space Shuttle did it on the way up and down |
| Letting the ship warm up | what happens when the cooling falls short, below | |

**In play** this is the heat mechanic he asked for (1.8: "We can power everything at 100% but, the heat of the ship goes
up"). A whole ship carries full daylight with every machine in every home on, 30 reactors and 29 km2 a ring. The heat bites
when panels are lost, or when a crew keeps the daylight on round the clock (39 to 41 km2: all of the hull, and more).
1. **Reactors and panels can be hit.** Each running reactor is about a twenty-eighth of the day's light. With 21 left, the
   lawns and streets have a little over half of it, with 14 about a tenth, and the gardens still have nearly all of theirs.
2. **What goes dark first is decided:** lawns and streets, then the trees, and the beds last. It is the order of the lines in
   `data/ship/lamps.ron`, so a mod can change it.
3. **A crew that keeps every lamp on with too few panels warms the ring.** With the old reactors' cooling it would have
   been 3 to 6 C the first day, and 15 to 23 C after a week.
4. **A turbine that is worn** makes less electricity and more heat, so mending it helps twice.

**The jump.** The reactors that light the day can charge the jump at night: a light-year in about two nights, where the
old ones needed a week and 30 more reactors on the disc. **His week stands** (question 42). The charge is our own number,
so it is set from his week when the drive is built, and not the other way round. The disc needs three of these for the
power its 30 would have given it.

**What is not settled:** the turbine's real power and efficiency; the reactor's real weight and room in a ship; and what one
person or a small crew can mend on such a reactor. The lamps hang under the roof's bars (on the spine they would need
about 40% more power): [ship-lamps.md](ship-lamps.md) is their plan, with what they cost to draw.

**Built 2026-12-23:** the reactor in `data/ship_power.ron` and on the Colony page, still one for every 500 homes. **Not
built:** the lamps at a stop, the heat, the panels as things that can be hit. The ship stands by a star today.

### 1.26 Worked out 2026-12-23: the bow mast, its mirror and the observatory

*Dropped 2027-01-01 with the spine the mast stood on (1.32). The observatory's new place, if it gets one, is there too.*

The mast (1.18), its turning mirror (1.19) and the observatory on its tip (1.21) were decided on 2026-12-20. The
mirror's beam and the dome had a radius, and nothing else had a size. The ship generator's lane asked for the
rest, to build them. Derived by the fleet-train research's `bow-mast.js` (its section 21) unless marked (J), a
judgement. An independent check the same day agreed with the sizes and corrected several of the reasons.

**Where everything stands,** in metres ahead of the bow ring's open end, along the axis:

| Ahead | What | Size |
|---|---|---|
| 0 | The spine's end. The spine is the still tube of 1.19 | 300 m across |
| 0 to 60 | A steel cone (J) | from 300 m across down to the mast's 40 |
| 60 to 785 | **The mast:** a plain steel tube, its wall 25 mm, the spine's rail inside it | 40 m across |
| 100 to 700 | **The turning mirror,** at 45 degrees, its middle at 400 | an ellipse 600 x 849 m, with a hole 300 x 424 m in it |
| 700 to 720 | The jump field's second pole (J): a plain dark drum round the mast | 60 m across |
| 785 to 825 | **The observatory:** a ball of glass, its middle at 800 | 50 m across, 40 m of it glass |

- **The mast goes through the middle of the mirror,** and holds it by four struts across the hole (J) from a
  collar that can turn. The middle is dark anyway, since the spine stands there, so the mast shades only 2.8% of
  the beam. **The mirror turns only when the ship faces something new.** *Corrected in 1.19:* the film need not
  swing round the mast each day. Standing off the pole of the ship's orbit, it is in the sun all year and never
  moves as seen from the ship; it only tilts to follow the Sun.
- **The whole mirror stands clear of the ring,** 100 m ahead of its spinning end (J). At 45 degrees a beam 300 m
  in radius needs a mirror that also reaches 300 m fore and aft of its middle. *This moves it from 1.19's
  place:* from the middle of the bow ring it is now 53 degrees up and 12 across, and from the bow ring's far end
  37 and 9.
- **The mast is 40 m across for stiffness (J).** The rings turn once in 95 s and the two pass each other every
  48, and whatever is out of balance pushes in time with that. On a spine that held still, a mast this wide
  would sway in 20 s and make those pushes 5% and 23% stronger. One 20 m across would sway in 55 s and make the
  second one nearly three times as strong. The spine's own bending is not in this yet.
  *With the look of 1.31* one thing here changes: the armor's open petals stand where the light came in square, so it comes from 36 degrees ahead of square, and the mirror stands 400 m ahead of the bow and is 1,325 m long. The big leaves are not in its way.
- **It weighs next to nothing:** the mast 20,000 t, the mirror 7,500 (J: 25 kg a m2), the observatory 5,100,
  together 0.004% of the ship.
- **The jump takes the observatory along.** 3.22.7 says the field fills the cylinder between its two poles,
  which would leave the glass ball behind, and the docks on the disc's far face too. So the field reaches past
  each pole, at least 150 m past the mast's (J; the jump is made up, so this is a rule and not a sum).

**The observatory is four fifths of a ball,** cut where it is as wide as the mast, so it sits on the mast's end
with nothing between. Half a ball would show only the sky ahead. This one also looks back, and that may be its
best view: the bow ring's glass front wall, 4.6 km across and 2.4 km away, turning once every 95 s, and through
the ring's open end the streets and gardens of its first 900 m or so, seen from steeply above. The mirror hides
7 to 30% of that, on the film's side. For the weddings and pictures he spoke of (1.21), both views are there at
once.

- **Its glass is the roof's:** the same stack, 27 cm thick with 1.21's coatings, in its own pattern of
  triangles. A ball of squares crowds its bars together dead ahead, where people look most. Triangles come out
  nearly even: each edge of a twenty-sided solid cut in 10 gives about 1,590 panes 2.4 to 3.3 m a side, with one
  whole pane dead ahead. The roof's glass is strong enough for triangles up to 4.1 m.
- **Its bars are round and 10 cm across,** against the roof's 38 and the front wall's 15, because a small ball
  needs far less to hold its air. Each follows the ball, bowing 5 cm over its length, so the air only pulls on
  it; a straight bar would bend under its panes and need about 18. They hide about 12% of the view.
- **The steel fifth** of the ball closes it inside the mast's end, with two wide openings to the mast and its
  rail. Their doors stand open (below). Shut, they hold the ball's air whatever happens to the mast.
- **Storm shutters:** steel, in hinged leaves that fold back to the mast (J). They also shut by themselves if
  the film's light ever strays: a stray ray would pass 58 m behind the glass, as bright as 368 suns and as hot
  as 135, since only the light plants use is sent.

**It holds 300 people at once, and 500 for an event** (asked by the operator, worked out 2026-12-24 by the fleet-train
research's `observatory.js`, its section 22). Nobody weighs anything there, so people fill the room and not a floor. The
air and the room would allow more. Building codes ask for two ways out above 49 people and a third above 500, and this
place has room for two, so 500 is the most. 300 is a judgement (J): everyone gets a place at the glass, and two rail cars take
them all home in 20 minutes.

| | 300 people | 500 people |
|---|---|---|
| Room | 195 m3 each | 117 m3 each |
| A place 2 m from the glass | 18 m2 each, 4% of the sky hidden from the middle | 11 m2 each, 6% hidden |
| Carbon dioxide, if no fresh air came in | up 108 ppm an hour, 27 hours from 1,000 ppm to NASA's limit | up 179 ppm an hour, 16 hours |
| Fresh air wanted | 2.4 m3 a second | 4 m3 a second |
| Everyone out of the ball | about 3 minutes, 5 by one opening | about 4 minutes, 7 by one opening |
| Everyone back at the hub, both cars waiting | 20 minutes | 36 minutes |

At 300 an hour for 12 hours a day, everybody on a full ship has been once in about five weeks.

- **Two wide openings, not one small door.** The plan had one door. Through a door 0.9 x 2 m, 300 people take 20
  minutes, and a lost pane takes the ball's air down to 37.6 kPa, where people stop thinking clearly, in 1 to 2. So the steel
  fifth gets two round openings 9 m across, 26 m between their middles (J). The code asks for half the room's width, 25 m.
- **They stand open, so the mast feeds the ball,** as the ring feeds a holed hangar hall (ship-life-support.md
  13.3). The mast is full of air, 904,000 m3 of it (J: the plan had not said). With one whole pane gone and nobody
  closing anything, the air reaches 70 kPa, like 3,000 m up, after 6 to 11 minutes, and 37.6 after 16 to 29. By then everyone has been
  out for a long time. If one opening is blocked, 500 people are out in 7 minutes, with the air at 65 kPa or better: short of breath,
  cold and in fog, but able to think. They pull themselves along the rails against a wind of 4 to 12 m a second.
- **The refuge is the mast itself.** Once nobody is left in the ball, the crew let the lids close from the mast's side. Each
  opening has a lid on both faces of the steel fifth, and each lid closes the way the wind blows, so the air presses it home against buffers. No
  lid moves by itself, so nobody is shut in with a hole. The mast then holds 500 people for months, as far as the air goes. If the mast is the part that is
  holed, the lids on the ball's side close, and the ball is the refuge for 8 days. Both sides keep water, toilets, and lights that work without the ship's power. The mast's foot, where it meets the
  spine, has airtight doors of its own.
- **A light wall makes the mast two tunnels** (J), each with its own opening and track, so smoke in one leaves
  the other clear. It holds back smoke and not pressure: 25 m2 of flaps in it open at a small push, so both tunnels feed the ball, or lose
  their air, together. A fence keeps people clear of the cars.
- **The rail: two cars of 50,** one on each track. The hub is 3.5 km away, 2 minutes at 0.1 g, and with 2 minutes to
  board at each end a car is back in 8. If one track is out, 300 people take 44 minutes and 500 take 76, and they wait in good air. With
  no cars at all, it is 26 minutes hand over hand to the spine.
- **Rails to hold, inside the glass.** The bars stand outside the glass, where nobody can reach them. So a slim rail follows every
  bar on the inside, about 7 km in all. Seen from the middle it hides behind its bar, and no part of the glass is
  more than 1 m from one. The same rails run over the steel fifth, round both openings and down both tunnels.
- **A belt with a short strap for everyone.** It clips to a rail. Someone who lets go in the middle can touch nothing, and the
  fans might take 3 to 24 minutes to carry them to the glass. The strap also holds people near a lost pane, where
  the wind pulls hard: like 20 to 40 kg at 2 m from its middle, 4 to 8 kg at 3 m, and next to nothing at 10. 300 belts hang beside the openings, and when they are all out, the ball is
  full. For an event the crew bring 200 more. Floating free in the middle is for a few people at a time, each on a long line.
- **The fans run while anyone is inside.** Warm breath does not rise without weight. With still air, an hour's
  breath stays round your own head as a ball of 3% carbon dioxide about 1 m across, however good the average is. NASA asks for enough
  moving air to stop that, and finds 0.08 to 0.61 m a second does it. If the fans fail, or must stop so as not to spread smoke, everyone leaves.
- **What it cannot survive** is a craft flying through it. Ten panes lost at once leave less than a minute. So it empties and its storm
  shutters close at the first alarm, before anything is near.

All of this adds about 2,500 t: the mast's air, its light wall and a stronger steel fifth, 43 mm thick, because the mast's air would push on it from
its outside. The lids and cars come on top. None of it is in the game yet; the generator draws the steel fifth closed. How fast people move, 0.5 m a second hand over
hand, is a judgement (J), since no measured figure for visitors was found.

**What it looks like.** The mirror stands still while the floor turns under it. So from the middle of the bow
ring it opens and closes once every 95 s, always 12 degrees wide, from 17 degrees the other way down to 2,
nearly edge-on, when its dark back shows. With no film out, or between the stars, its face is dark and shows the
stars. At work it is roughly as bright as a sunlit cloud, from the little light that dust scatters, and nobody
on a floor ever stands in its beam. The mast and the cone are mirror-bright. The jump's pole never glows. What a
jump looks like has not been designed, and nothing here should decide it.

**Corrected in 1.19: the beam does not stay narrow.** Light squeezed 368 times leans up to 5.1 degrees either
way, at best. So it is 300 m in radius at the mirror and about 850 at the stern ring's far end, well inside the
roof's 2,220. To do no worse, the mirror is made of facets, each turned to its own piece of the film; one flat
sheet would need the film 56 km away. Four things follow for the sunlight's own rung (3.22.9):

- **The film stands 5 degrees ahead of the mirror, not level with it** (added the same day, 1.29). The light leans on its way in as well, so from straight abeam
  some of it would land on the first 109 m of the spinning bow ring. From 5 degrees ahead it clears the ring by 100 m.
- About a fifth of the light glances along the spine, so **the spine's skin is a mirror too.**
- **The beam meets the spokes** where each ring joins the hub. Bare, they would stop about a quarter of it there
  and nearly half before the stern ring, so all of them need the mirrored knife edges that 3.22.9 gives the
  lifts.
- **At night the film turns its light away.** Nothing on the rings takes it then, and 39 GW would land on the
  stern disc.

**What it needs first: the spine.** The generator has a hub 60 m across between the rings, bearings 30 m out
from the axis, and no spine. The plan's spine is a still tube 300 m across from the disc to the bow ring's open
end (3.22.4, 1.19), seen from every floor as a bar 7.5 degrees wide overhead. The mast stands on its end, and
the hub and bearings have to grow to fit round it.

**Not settled:** what holds the bow ring at its open end. 1.19 counts a bearing at each end of a ring, so there
would be spokes across the open end too, and the generator has them at the hub's end only. The mirror stands
clear either way, but without them the spine's end sways as well, and the mast with it. It waits for the
structural pass, with the film's tether.

### 1.27 Worked out 2026-12-23: how many people the ship can hold

The operator, 2026-12-23: "What's the max amount of people that the drum could house in an emergency? How many could it sustain at
peak indefinite capacity?" Both rings together, by the lowest limit each time
([the sums and sources](../reference/research/2026-12-23-how-many-people/README.md)):

| | People | What stops it there |
|---|---|---|
| Homes, one person each | 33,154 | the plots |
| An emergency, 9 days | about 1.7 million | toilets, then food; the hangars alone have room for 1.2 million |
| An emergency, 30 days | about 550,000 | food |
| The air is lost | 66,308 for 8 days, 132,616 for 4 | the refuges' oxygen |
| For good, as the crops stand | 40,422 | the homes' greenhouses |
| For good, every plot dug as beds | about 125,000 | the ground |
| For good, every plot under water-fed greenhouses | about 215,000 | the ground |
| The underside farmed by lamp too | about 830,000 | the hull's heat; a ceiling, not a plan |

**Plan on 125,000 for good.** It rests on yields people have had, and four to a home is also what the refuges hold for four days. The
backup scrubbers, water recyclers and stored seed then have to grow with the people. The stores carry 175,000 people for the 120 days
until new beds bear, so the ship could take in about 90,000 tomorrow and keep them.

**Where someone lives when every home is taken** is the barracks: 144 bunks for good and 676 more places in an emergency
([home-grid.md 11.7](home-grid.md)), under each of a ring's two full-size town centres, beside the visitors' hangar. None stands yet.

### 1.28 Decided 2026-12-23: eight town centres a ring, and a ring that divides by eight

The operator, offered two or seven: "Let's do 8. That way the drum divides evenly easily." Before that: "If it's a real problem we could put 8 on one ring, 16 for a two
ring ship. Spaced evenly." What a centre holds and how the trips come out: home-grid.md 11.5 and 12.12. What it does to the ring:

- **64 cross paths instead of 63.** 63 does not divide by eight; 64 divides by 2, 4, 8, 16 and 32. The block, the plots and the paths keep their size, so the ring grows to
  fit: the floor from 2,286 to 2,322 m in radius, 14,592 m round. The generator, tried with it the same day, gives
  **16,841 homes a ring and 33,682 on the ship**, 264 more a ring, and refuses nothing. *(2026-12-24: with the eight centres themselves in it, which take 92 homes' plots, it gives **16,749 a ring and
  33,498 on the ship.**)*
- **Its length stays,** 36 row pairs and 2,670 m. At this radius the rule of 1.2 radii would let in a 37th pair. That would move the middle street off the middle, and the
  roof's vaults, one to every three streets, would no longer come out even.
- **It is still a steel ring.** 1.13 takes half the length a rope of the steel could hang; this hull, at 2,342 m, is 50.8% of it. The working stress stays the same.
  Its wall goes from 722 mm to 745, a ring from 433 to 446 Mt, the ship from 0.91 to 0.93 Gt with the parts the generator draws. *(Corrected 2026-12-24: this said 0.89 to 0.92,
  without the spine's 14 Mt. With the spine's thicker wall and the disc's tanks full it is 0.95 Gt: the family study's "What our ship weighs".)*
- **It turns once in 96.7 seconds** instead of 95.9, for the same weight on the floor.
- **Trams under every fourth cross path,** 16 lines instead of 21, every second one at a town centre.
- **Balance:** each centre has its twin opposite, so equal ones cancel out.
- **Each centre is a town's,** about 2,100 homes, with its own town hall and shops (2026-12-24, home-grid.md 11.5): [the town's spec sheet](town-spec-sheet.md).
- **The herds go in two flocks, not three.** Three cannot share 64 blocks evenly. Two of 250 that move on every 3 days come back after 96, and the ground rests 93 of them,
  over the 90 the worms ask for. The belt takes 485 homes and has 94.2 ha of grass; the milk and the wool stay the same.
- **Everything else moves by 1 to 2%.** The sums for power, cooling, the lamps, the refuges, the emergency figures and the ring's frame were run again with the new ring. None of their
  answers changes. Every machine on at once takes 697 MW where it took 686; the gardens' lamps at a stop with everything else running take 1,087 MW where they took 1,070, of the
  1,020 the 34 reactors make.

The generator still makes the ring of 63 (`data/ship/orders/steel_ship.ron`); its lane changes it after the pasture belt and the curved floor are on main. **It has to land before people are
invited:** a home's address holds its column, and the plot just before Main Street is column 251 now and 255 then, so a home saved on that side would point at another plot. Until it changes, every figure in this plan for 17,055 or 16,577 homes, 252 plots or 2,286 m is for
that ring. The reactors stay 34 a ring: one for every 500 homes.

### 1.29 Proposed 2026-12-23: a family of motherships, and what stands on our disc

The operator, with a still from somebody else's film, kept as a feeling only: "is this how the central static structure should look compared to the rings? I'm guessing the
static disc we want kinda the size it is but, I'm trying to figure out how our designs could change for variation sake on other motherships." **Our disc keeps its size and
our spine stays thin;** the rest is a proposal ([the drawings, sums and sources](../reference/research/2026-12-23-mothership-family/README.md)).

- **One piece makes every ring:** eight blocks round with a town centre in it (1.28). One, two, three, five or eight pieces make a ring from 621 to 4,685 m across, at 1 g and 1.8
  to 0.6 turns a minute, all inside the 2 a minute of 3.17.1. Thirteen would be past what steel should carry.
- **Every ring has a twin its own size,** turning the other way, so a ship is balanced at every stage of its building. One of each size could be made to cancel, but only once the last was built.

| | Ours | The growing ship | The port | The factory ship |
|---|---|---|---|---|
| What it is for | a home that travels | a ship whose yard never stops | where ships load, trade and are mended | makes the parts of rings from an asteroid |
| Rings, in blocks round | 2 of 64 | 2 of 24, 2 of 40, 2 of 64 | 2 of 40, thin | 2 of 8 |
| Homes (before the town centres' plots are taken off; ours has 33,498 with them) | 33,682 | 21,048 | 7,220 | 360 |
| Still body across | 300 m | 60, 80, then 200 m | 520 m, with a hall of 70 berths inside | 770 m, with a rock of 589 m inside |

- **What sets the body's thickness is what the ship does:** the pull of a pair of rings when the ship turns, or the ships in it, or the asteroid.
- **Our spine stays bare,** because the daylight runs along it (1.26). It has flush hatches, its rail and the still hub between the rings.
- **On our disc's back,** eight of nearly everything, one for each town centre: piers with 16 berths and 16 cranes, water tanks for a stopped jump's heat, tanks with a ring's air, the main engines, the
  cooling blades of 1.25, the still homes and the thrusters; one repair bay that holds air; three dishes on masts at the rim; 150 hatches, so nobody on it is more than 243 m from one; and figures 200 m
  tall that a pilot reads from 72 km. This is what the generator's own pass over the disc draws from (ship-generator.md section 9, rung 5).
- **What the generator needs for the family:** an order that lists its rings, each pair with its own size and the gap in front of it; a still body as a list of stretches, each with a width
  and what it holds; and what stands on a disc as a list of fittings in data.

**Added 2026-12-24, from his answers to the family's picture.** All of it is a proposal, with drawings and sums in the same study; nothing is in the generator or the game.

- **A fifth ship: rings within rings** ("What if we nest rings within rings?"). Rings of 24, 40 and 64 blocks, each at its own speed, so 1 g on every floor: 64,002 homes in the length of ours, **1.90 times as many**, at 22,370 t of ring a home
  against 26,426. It costs the sky (another hull hangs 851 m over the outer floor, 79 degrees wide), the sunlight (lamps under each inner hull, 31.5 GW), and the doors in the floor for 47% of the homes, whose craft would fall into the next ring's
  glass. Its hard part is 30 GW of heat that has to cross turning joints. **Ours keeps its open middle; nesting belongs to a sister ship.**
- **Two light floors would fit in our own ring:** 40 m wide, one with Mars's weight 871 m from the axis and one with the Moon's at 384 m. Each takes about 1% of the homes' daylight at most, and up to three tenths from the homes right
  under it. For training, sport and play, reached by a lift of 5 or 6 minutes.
- **One way to hold every ring** ("Couldn't we also like standardized the distances between rings. Use giant magnetic gears/docking clamps to keep everything perfectly separated and stable during maneuvers."). A still hoop stands in the 80 m gap between the
  two rims. Each ring's plate runs in a slot of it on permanent magnets and superconductors, 30 cm clear; copper loops and then rollers catch it if they fail; clamps close only on a ring that stands still; 16 magnetic wheels tie the
  two rings' speeds. The same slot, gap and turn do for every size.
  - **No spokes, no cables** ("is there some way of getting rid of the cables connecting things?"): each ring's 113 spokes and 37 lift shafts go, and eight still towers with lifts take their place. The daylight at the gap loses 6% where bare spokes would take 48%. **In the game since 2026-12-29:** the spokes and shafts are no longer drawn (`data/ship/drums.ron`, `members`), after the operator met them in the released game: "They're between the two rings going to the center. No ships could fly through that with the nested colony spaceships". **Since 2027-01-01** the plan (`ship_gen/parts.rs`) lays neither them nor a hub, and what may stand in the middle of a ship that smaller ships fly through is decided: nothing, no towers and no spine (1.32). **Worked out 2026-12-31:** without towers or spine a ship of 48 blocks fits in with 495 m of room all round; the still ring holds the drums, and the daylight hangs on a film that draws back into the disc ([the study](../reference/research/2026-12-23-mothership-family/README.md), "The open middle").
  - **The ship gets a standard turn, once a day,** by leaning its two rings 2.7 m at the rim, opposite ways, with no fuel. Floors sway by 0.22% of your weight. Half a turn in an hour would sway them by 2.7% and is past the magnets.
  - **Sizes stay whole pieces of eight** (24, 40 and 64 blocks). A gear of 5 to 4 would want 26.2, 41.0 and 64.
  - **What it would change above:** the spokes, hubs and bearings of 1.19 (its 436,000 t-force a bearing is this same daily turn, held at the hub) and about 18 million t of the spine's steel, for about 17 million t of hoop, plates and magnets; the light's way
    through the gap (1.26); and the way to the other ring, where 23 of the 32 minutes become a crossing of 5 at the rim.
- **A sail** ("almost like a jellyfish"; "if we can use the sails for anything we should"): the first two, a bell of ribbons that made power and three open wheels ahead of the bow, are dropped, and the big leaves before the disc take their place (1.31). As an engine a sail would need to be 2,188 km across to give our ship 1 km a second in a year.
- **A beefier disc** ("Make it an instrument of war/exploration/recon/etc."): as wide as today, 620 m deep at the core, 113 million t, 8 reactors, 16 docks inside, 360 homes at 1 g in two small rings, a 300 m mirror that sees and burns. A scout and a fighter that
  meets danger far from the homes, and no shield for them. A jump of the whole ship costs 8% more. The rings stay linked without it.
- **Not proved,** and said so in the study: superconducting bearings near this size, and joints that pass heat while they turn.
- **As data, when any of it is built:** a ship is a list of ring pairs (blocks round, rows, gap in front) and one joint record for all of them.

### 1.30 Approved 2026-12-24: a stream round each ring, aquariums, a loop of sea later, and room for a race track

The operator, shown six ideas for a more stunning ship: "Let's do it. The better it looks the more chance people support it", and for aquariums: "What's the largest fish/mammals we could do?" The sums, sources
and pictures are in [the study](../reference/research/2026-12-24-ring-water/README.md). Nothing of it is in the generator or the game yet.

- **The stream** takes the row of plots on the fore side of the middle street, the row where every town's square stands, and makes it one park right round the ring. 6 m wide, 0.45 m deep on average, a bend for
  every plot's length, 16.1 km long, 0.28 m a second: two hours from town to town.
- **It falls 0.45 m every 912 m, and is lifted again:** by 0.45 m halfway between towns, and by 1.45 m in each town, which lets it drop 1 m in its square, a waterfall people walk past; 163 kW a ring. A ring's floor is level all the way round, so without this it would stand still.
- **What it costs:** 43,406 t of water a ring, one part in 10,253, lighter than the soil it replaces; 65 to 177 t a day for the dryers, by how warm it is; about 231 homes of 16,749 (1.4%). It gives 43.2 ha of new park, 6.9 m2 a person. The two car ramps in that row move to another.
- **Crossings:** a bridge at each of the 64 cross paths, two footbridges in a square, stepping stones between. In a square it keeps to the edge along the street, so the planned town hall stands 8 m less deep.
- **Aquariums, in this order:** a tank with tilapia at home; a glass wall 10 m long in a town's square with a reef and a tunnel; and in one or two warm towns a pool for manatees, a large mammal we could keep well (about 500 kg, fresh water, 150 m2
  and 270 m3 for two). Neither the wall nor the pool is sized yet: both need posts of their own, for 3 m of water weighs more than the deck is planned to carry. Whales and dolphins do badly in tanks: the gene vault for them, and lights over the towns at night.
- **The loop of sea is a later step:** 30 m wide, 10 m deep, for whale sharks, the largest fish. 4.5 million t of water and 4.7 million t of steel, 2.1% of a ring, and both rings need one. Waves, spray and food do not stop it. **Balance could:** an eighth of it lost
  would move the ring's middle 2.9 m where its magnets have 0.30. So it stands over a watertight cellar 6 m high, in eight parts with gates; then a hole in its bed moves the middle 8 mm. A hole right down into space needs a second answer: the part across the ring lets out as much. It also wants dryers of its own (1,372 t a day) and 157,385 t of salt, and it is drained before a ring stops.
- **Keep free, in both rings: the first two rows of plots at the bow end** (about 482 homes' plots, 2.9% of a ring), before anybody moves in, and with no ramp, stair or air shaft in them. "It'd also be cool to design a race track into the ring design." The first row, 34 m deep, behind the bow ring's front wall, is for the
  track; the second for the sea, a meadow until then. The street behind them stays, because homes open onto it. In the stern ring the first row stays a meadow. Nobody on foot crosses the track: the cross paths go over it to the promenade.
  - **The road** is 12 m wide and weaves 8.5 m either way in a cutting 6 m deep, whose walls stop cars and hold noise, under a net that closes over all of it. Electric cars only, and shut while the ring changes speed. Built after the invite.
  - **Races go with the turn, never against it.** At 300 km/h a driver weighs 2.41 times as much with it, so tires grip without wings, and a wheel that comes off rises 8 m (up to 20 from a slow car), into the net. Against it they weigh a fifth, and the wheel would rise 95 m, through
    the roof, which is 38 to 56 m over the road. Walkers and bicycles may go either way on open days.
- **As data, when it is built:** `data/ship/stream.ron` (planned; which row, width, depth, bend, swing, how far it falls and where it is lifted, the crossings, what grows on its banks), a kind of row in the generator that holds it, and one shared
  height for the bed that the picture, the footing and the water all read. Water is drawn, never simulated: nothing about it goes over the network.
- **Checks when it is built:** the bed stays inside the 1.2 m of soil; nobody's front door loses its street; a person can step out of it anywhere; the bridges take a cab.

### 1.31 Chosen 2026-12-26: the ship's look, a lotus of armor at the bow, big leaves cupped round the rings, and a dark side that glows

The operator's idea: "the smaller lotus panels in the back could be moved to the front where the armor plates are." Shown twelve drawings, they chose the flatter of two cups: "This one right here". Every number is on [the sheet of the ship's outside](outside-spec-sheet.md); the sums and pictures are in [the study](../reference/research/2026-12-23-mothership-family/README.md) (`cup.js`, `opening.js`, `still-ring.js`, `dark-side.js`). **In the game's code since 2026-12-26 are the big leaves, not yet looked at there; the rest is not.**

- **The lotus of armor:** 3 rows of 13 steel petals round the open bow. Open in peace, clear of every door; shut in 45 minutes under threat, and then the homes live by lamps. It takes the place of the lotus of towers on the disc's rim and of the twelve plates at the bow, both dropped. The 24.7 square km of floor in those towers go with them.
- **The big leaves:** 39 leaves of colored solar film on hinges at the still ring before the disc. They hide who gathers at the ship and when they leave; they stop no shot, and everybody sees the flower itself.
- **Three positions.** **Cupped** round the rings is the everyday state. **Straight out** is how the ship arrives, for it is easier to dock. It gives 17 GW near a star, cupped 18, and back 12: no position is needed for the sake of power. The operator: "Then after the fighting with aliens stars the cupped would be normal for protecting the smaller craft." **Back,** toward the star, shows the whole ship. From straight out to cupped takes 1.8 hours, so it is done before a fight, never in one. For a jump the leaves are put away in 2.5 hours; taken by surprise, the ship can lose them and no home notices.
- **How they open.** The operator: "Opening the petals could start extending out in the direction of the disc and then fan out towards the front." So it is one movement in two parts. For 2.5 hours the keels slide out of their sleeves, straight back past the disc, ends first and the film still folded on them. Then all of them swing round to the front in 4.3 hours, the small leaves first and the large ones last, and the film spreads as they part. No leaf comes near another on the way, to any position. The keels are curved, so the bud is open at its end like a tulip, not a closed point, and a tube 4.8 km across stays free to the docks: no ship has to wait for it. **One thing had to give:** the hinges stand 90 m farther out, 2,570 m from the middle line, or the sleeves would lie in the disc's rim. For a quick jump the leaves can still slide in where they stand.
- **The yard goes on inside the cup:** craft let go from a home stop within it and leave by its mouth, or between two leaves. The last 5 of 72 rows of doors, nearest the stern, stay shut meanwhile.
- **One still ring for every joint:** at the bow with the armor, between the two rings with the 16 great wheels, before the disc with the leaves. **Four sizes only,** 16, 32, 48 and 64 blocks, a smaller pair always inside the larger, one disc for each size. So a ship is a list from bow to stern, and a script says in words what is wrong with one. The disc stands 80 m behind the last ring, not 30, to make room for its joint.
- **The dark side** wears the inverse of the sun side's colors on armor and hull; the big leaves glow along their gold (1.34). It glows along edges and veins in slow waves, never flashing, 20 MW in the Earth's shadow and 6 GW by day, a third of what the leaves' cells make (1 GW looked black in the game's code). White and black stripes on what stands still, and a number on every leaf and petal.
- **Two things change with it.** Daylight comes in past the open petals from 36 degrees ahead of square, so the mast's mirror stands 400 m ahead of the bow and is 1,325 m long, not 849. And all of it adds 40 million t to the ship, 4%, which each jump pays; with the towers on the rim and the old plates it was 73.
- **Lamps outside,** so that the whole ship is easy to find your way round "in pitch black with no sun": one every 50 m along edges and cords, one on every tip, all steady, each of the four colors with a pattern of its own. White stands still, amber moves, green is an open dock, red says keep away. Inside, [ship-lamps.md](ship-lamps.md) holds.
- **The face, toward the homes:** a flower of life so large that six of its dots are in view, because a finer one was "a lot of detail in a small spot". Thin gold lines on deep blue, the dots are stars. Painted, and lit by the gardens by day; at night it glows by itself for 307 kW, never off, never flashing.
  - **A rule for all art on the ship:** small patterns appear only when you are near enough for them to be large, never as fine detail seen from far away.
- **The name** stands round the disc's rim (letters of 180 m) and along both rings' hulls (280 m; it faces you again every 24 seconds). A good eye reads them from 124 and 193 km.
- **Which end goes first:** a jump pushes nothing, so the disc may lead, and in danger it should, for it is 60 m deep. With its engines, which stay on the disc's back and blow away from every home, the ship speeds up bow first and brakes disc first.
- **Which way the ship faces:** its disc to its star, the open bow away. The ship's axis stays in the plane of its orbit; then holding it costs no fuel. **Recommended, and not decided: a one-day orbit that leans 23.4 degrees,** into the plane of the Earth's own path. There the star stands right behind the disc all year, and there is a sunrise over the
  Earth every day, after 72 minutes at the most in its shadow. Over the equator (`inclination_deg: 0.0` in `data/stations/home.ron` today) it works too: the star is then up to 23.4 degrees off, and the shadow comes on 94 days a year.
- **The opening shot,** five stills to look at before any film: the ship black before the full Moon with only its lamps showing; the Earth's dark side; first light; the flower half lit; day.
- **A second scene:** the residents' craft fly to a very large asteroid. The rings throw them, 33,498 within an hour, and the rock is 44 seconds away. In the game the way from rock to finished part works ([ore-to-parts.md](ore-to-parts.md)), but nobody can see the craft fly yet.
- **In the game's data** (written 2026-12-26 and read by `crates/humanity-ship/src/leaves_and_armor/`, which gives the place of every point of a leaf or a petal in any position and of every lamp; the leaves are drawn since 2026-12-26, the rest not yet; each file for a text editor): `data/ship/flower.ron` (the leaves and their positions), `armor_lotus.ron`, `still_ring.ron` (the one part, the four sizes, our ship as a list), `outside_look.ron` (colors by day and night, glow, stripes, numbers) and `outside_lamps.ron` (four kinds, and which edges get which). They are drawn, never simulated, and nothing about them goes over the network but which position the leaves and the armor are in.

### 1.32 Worked out 2026-12-25: spiral roads, an even nest, and two halls where the cargo moves. Decided 2027-01-01: the spine goes

The sums and pictures are in [the study](../reference/research/2026-12-23-mothership-family/README.md). Nothing of it is in the generator or the game.

- **Two spiral roads on each ring, one up and one down** ("That way someone could drive up, create their own gravity, and then make it to the static station maybe?"): 19.3 km from the homes to 350 m from the middle, 2.4 turns, 17 minutes. At 39 to 84 mph your speed gives you back all the weight the climb takes. A magnetic rail in the road holds and brakes every car, for tires hold only
  as well as the car weighs. 0.96 million t with its ribs, 0.22% of a ring. For cars; the still lifts carry goods better.
- **The ship with rings within rings, evenly stacked** ("it kind bugs me that they're not evenly stacked inside each other"): 64, 48, 32 and 16 blocks, every step 581 m, eight rings, 64,004 homes, every ring held at the waist by a still hoop. A road climbs from floor to floor, and a car reaches the next one at that floor's own speed. Half its homes cannot drop a craft and all live by
  lamps, so it is a sister ship; ours keeps its size and its open sky.
- **Two halls where the cargo moves** ("I feel like this industrial place would be perfect for livestreaming"): one inside the disc behind the docks, without weight, where a box passes every 19 seconds because the next ring is being built; and one under each town center, with weight, where the crates of the homes arrive. Recommended: the first for the stream, the second when homes get deliveries.
  Goods are never moved to keep a ring in balance; water does that.

**Decided 2027-01-01: the spine goes, and with it the folding towers.** The operator, asked "Should we remove the spine?": "Yeah, might as well. Or we design a ship that's specifically designed to function as a spine. A role only the spine could fulfill? I don't know."
It is out of the generator, the game, the map and the spec sheet, and with it what stood on it: the bow mast, its mirror, the observatory and the jump field's far pole (1.26), the hub between the rings, the spokes and the lifts to the axis. The middle is empty from the glass front to the disc. The disc is held
by the still ring at the stern ring's end. A ship that serves as the spine while it visits is thought through in [the study](../reference/research/2026-12-23-mothership-family/README.md) ("A ship that is the spine while it is there").

| Left open by it | Proposed, not decided |
|---|---|
| something that shines in the middle, for the eye (the light itself is answered below) | a ship that is our Sun: a tube of woven glass film as wide as the spine was, lit from the disc, that flies out at the bow when a big guest comes in; or the tube alone, 510 t, drawn back into the disc |
| the observatory, which the operator wanted on the mast's tip for weddings and pictures (1.21) | on that ship's front end; or a glass dome in the middle of the disc's inner face, the whole open middle before you and the stars at its far end |

**Two things the mast did, and who does them now** (worked out 2027-01-01, `node spine-ship.js` in the study). Neither needs a mast.

- **The daylight: the lamps under the roof, as decided on 2026-12-23** ([ship-lamps.md](ship-lamps.md)). Both rings' lamps take 16.2 GW: 27 of each ring's 34 reactors. The mast's mirror only saved reactors near a star, for the crops. The big leaves do that now: at the Earth's distance from the Sun they give 17.9 GW cupped and 16.9 straight out, more than all
  the lamps take, and 12.2 folded back, three quarters of it. Farther out the reactors add the rest. *What one sees:* nothing shines in the middle. Look straight up and the bars of your own roof shine; behind them is the far side of the ring. That shine is not built yet (ship-lamps.md, rung 1): today the game lights the floor from straight above and shows no lamp.
- **The jump field's far pole: a ring, inside the bow's still ring.** On the mast it was to be a drum 60 m across and 20 m long (1.26). The same amount laid round the still ring is a tube 2.2 m thick and 14.6 km round, a thousandth of what the still ring is thick, and at most 0.44 million t. The field then runs from the disc to a ring as wide as the ship.
  It must reach 2,350 m past that ring to take the open petals along, 1,170 with the petals shut. That is about the ring's own radius, and a coil's field still has a third of its strength that far out. The jump is made up, so this is a rule and not a sum. Two things get better: the middle stays open during a jump, and a guest inside comes along, for a charge that grows with its weight (44% for a ship of 48 blocks).
  *Weighed and dropped:* the far pole on a ship that serves as the spine. Every jump would need that ship home and every guest out, and if it were lost, the disc could still jump alone but 32,000 homes could not.

**Gone over again 2027-01-01, the spiral roads: not decided. One pair, at the disc.**

- **Towers that fold like an umbrella** were the idea of 2026-12-29 to keep both the towers and the way in. They have nothing left to do:

| If | Then |
|---|---|
| the spine goes (so it was decided) | a tower would lead to nothing, for no still place is left in the middle |
| the spine stays | another colony ship cannot come in, folded towers or not, and small craft need no folding: between two towers that stand fast they have 1,140 m |

  The towers' three jobs are done elsewhere. The still ring holds both drums with 2.7 times to spare. The rim car takes people and goods from ring to ring in five minutes. And there is a second way off every ring, for each has a still ring at both ends, and every home its own craft.
- **The spiral roads, up and down, only at the stern ring's end, before the disc.** They lie in the last 33 m of that ring, so nothing of them stands in the way of a ship that comes in at the bow: one of 48 blocks is 1,335 m shorter than our middle. Without the spine their hoop runs on a rail on the disc's inner face.
  A carriage takes the car from the turning hoop onto the still disc in 23 seconds, right behind the docks. So the road goes from your home to the ships, 12 miles in 17 minutes, at your full weight all the way. The rim car is quicker. This one is for the drive, and for your own car.
- **What they cost:** 0.96 million t; the first 60 m of homes at that end lose 7 to 49% of the light that leans least, and from 150 m on nobody notices. And a ship can no longer fly right through ours, for the roads' ribs close the stern. It would have had to send the disc away first.
- **Two things that were open have an answer.** *If your car stops:* the 16 ribs cross each road 39 times, 150 to 900 m apart, and in each rib runs a small lift to the homes, so nobody walks more than 450 m. *If the tube is holed:* at every crossing stands a pair of doors, open until the air falls. The longest piece holds 40,000 cubic meters, and a hole of one square meter takes three and a half minutes to let two thirds of it out.
- **For the bow ring** there are no roads of its own. Whoever lives there takes the rim car to the stern ring, and whether that carries a car is still to be worked out with Ships in the game.
- **The rungs, when it is decided:** (a) the two roads, ribs and hoop stand in the game and are seen from the town under them and from the open bow; (b) you walk onto the first piece, and your weight is right at every height; (c) you drive up, after your own car runs on the ring's streets (the last rung but one of the network's plan); (d) the carriage and the disc's inner face. In the network's one file the road is one more kind of way.

### 1.33 Asked for 2026-12-25: the arrival, a film first and then the way every player comes in

The operator: "a 3 second fly in from a far distance to the front of the undeployed solar sail mothership. Sit there for 3 seconds in the front slowly flying across. See ships flying in/out. The rings rotating. Then 3 seconds, probably more
(figure out the best pacing for everything) flying around the ship quite close as the solar sails are deploying way faster than the hours it takes. We could say it is a time lapse. ... By the time we finish the full loop we get clearance to dock and fly in." And: "Be raised up a bit so its not it directly on. We want to see the rings rotating and life happening inside the spaceship if possible." The operator wants it in the game. That evening the ending changed: "We have the fly around back to the front and then it zooms in on the player home into the player body. We could introduce the astral ghost this way too." So the film has one path and two ends: home into your own body for everybody who starts to play, the hangar for whoever arrives in a transport. The flower and the lotus of 1.31, moving craft and an arrival hangar aren't in it yet, so a film from the study's models comes first.

**The film** (`arrive.js` in [the study](../reference/research/2026-12-23-mothership-family/README.md), an idea, not decided): one camera path without a cut, 28.5 seconds to your own bed or 31 to the hangar. It was drawn before the look of 1.31 was chosen. What changes: the leaves stand before the disc, open to straight out as you come round, for that is how the ship arrives, and the lotus of armor stands open at the bow. The rows below are drawn again from the path in the game.

| Seconds | What you see |
|---|---|
| 0 to 3.5 | From 150 km off, the ship small beside the Earth; you slow down softly |
| 3.5 to 7.5 | A drift across the open bow from 20 degrees above; a liner, a hauler, a wheel, a bus and a dart pass |
| 7.5 to 20 | Once round the ship while the leaves open ("time lapse"): along the rings' names, past the harbor, and behind the disc while the leaves come out toward you |
| 20 to 22 | The whole flower from ahead, the star behind its glass and the Earth's night side beside it |
| **Home:** 20 to 22.6 | Time runs normally again. You dive at the flower's open heart, and at the picture's edges a see-through hand comes up, then the other: sparkles come off the skin, a little mist goes by. Somebody is flying here |
| 22.6 to 25.8 | In at the ring's open end and round into your own street, 9 m over the gardens, down through the glass roof of your home. Your body lies in bed, asleep |
| 25.8 to 28.5 | The hands fade and the sparkles run into the sleeper. Dark for a third of a second, as when you shut your eyes. Then your eyes open: your room, your garden, the street, and the ring climbing overhead. One soft brightening, no flash, and you can play |
| **Or the hangar:** 22 to 31 | "Cleared to dock, hangar 7": along the ship, through the gap between two leaves, past the craft that wait, into the hangar's warm light |

- **Hurried, not faked:** the leaves open 730 times as fast as in truth. At that pace a ring would turn 7.6 times a second, a blur, so the rings and the craft go only 6 times as fast. Outside the lapse everything has its true speed.
- **Calm enough for a headset:** the horizon never tilts, the camera turns at most 38 degrees a second on the way home (35 to the hangar), and its turning never jumps. In a headset the dive is the hard part: 3.4 km a second at the bow, 80 m a second over the garden, 3 m a second at the bed.
- **Not in it, because the models haven't got it:** people in the rings. From 6 km a person is a tenth of a point wide on a 1080p picture. You see the gardens, the streets and the homes' roofs, and lamps that move: trams, lifts, small craft. The rings' hulls have no windows, so the way to look in is the open bow. The hangar and the craft are new here and are not in the ship's plan. The home, its garden, the street and the sleeper are stand-ins: in the game they are your own. The ring's own glass roof is left out of the dive, because its shape isn't chosen (question 43).

**What the game has** (read 2026-12-25 in `claude/disc-back` 920df47d6c, which is not on main yet): both rings with their roofs and gardens, the far homes, the spine, the mast with its mirror and glass ball, and the disc with 8 piers and 16 berths, all from data. `movie.rs` films a camera path picture by picture, and
`camera_blur.rs` draws out what moves. **It has not:** a ring that turns (its spin is a figure in the plan; nothing drawn uses it), the lotus, the flower, the armor at the bow, the name and lamps outside, ships at the berths or anywhere else, a hangar in the disc, a camera path outside the home's own frame, a button to film.

**The rungs,** each looked at in the game before the next. The milliseconds are goals, judged for an RTX 4070 at 2560 x 1440, and are measured as each rung is built. Nothing is sent while you play but the one line in rung 7 and the one number for the line of craft. Hands, sparkles and mist are drawn on your own computer and never sent.

| Rung | What is built | A frame costs | Where |
|---|---|---|---|
| 1 | **Camera flights as data** (written and seen in the game 2026-12-26): `data/cinema/`, a file a flight, each made of legs that take over from each other without a cut: rows of second, degrees round, degrees up, distance, middle and lens joined by a line that never jerks; a golden spiral; and a way down into a home. `golden_turn.ron` and `way_home.ron` are film 1's, `flower.ron` the flower's own, `arrival.ron` the study's path as a draft. "Films of the ship" on the Dev page plays them (your body stays where it stands) and films them into the pictures folder | nothing in play | `crates/humanity-ship/src/flights.rs`, `src/engine/flights.rs`, `movie.rs`, Dev page |
| 2 | **The rings turn** (written and seen in the game 2026-12-26): the ship is parts turned against each other, each ring once in 97 seconds, the second the other way, and all else still. Each part keeps its own numbers for ever; the eye turns with the part it is in, so aboard a ring that ring stands still and the rest and the sky go round, and outside the ship hangs still. Going out or in, the picture does not jump. The patches are not built again, only placed. Reduce motion stops it; a flight has its own ring clock, so a film is the same each time. Still to come: the doors and craft between a turning ring and what stands still (rung 6) | 0.2 ms of processor for choosing patches three times, to be measured | `crates/humanity-ship/src/ring_turns.rs`, `home_frame.rs`, `src/engine/eye_plate.rs`, `zone_view.rs` |
| 3 | **Craft on paths:** `data/ship/craft.ron` (kinds: size, shape, colors, lamps) and `data/ship/lanes.ron` (circles, and lines through points). Where one is follows from the clock and its number alone. At most 60 on lanes, each kind drawn as copies, three levels; the line's 5,000 as points, the nearest 200 as ships | 0.4 ms graphics, 0.05 ms processor | a new module; `Fitting` rows for ships at the berths |
| 4 | **The flower** (written and seen in the game 2026-12-26): the 39 leaves of `data/ship/flower.ron` with their keels and sleeves. Two things say how they stand: how far open, 0 to 1, and to which position, back, straight out or cupped, which is every day's. There is no mesh: each frame the ship crate works out 65 lines across a leaf for each crown, and the vertex shader puts the corners on them, so a moving leaf costs what a still one does. 3,072 triangles near by and two coarser levels. The pixel shader draws the glass by rule: fields and lead lines, tapes every 12 m, panes of 3 m with clips and here and there one missing, strips of solar cells, the striped edge, the number, the glow on the dark side. A flight says how far they have opened at which second (`leaves` in `data/cinema/`), and a test looks that none goes through glass. Not yet: leaves in a mirror | 1.5 ms when it fills the view, under 5 MB; measured on 2026-12-26 with the shade on them: 1.28 ms close by, 0.72 from afar (without it 0.49 and 0.27) | `leaves_and_armor/flower.rs`, `src/engine/big_leaves.rs`, `src/renderer/big_leaves.rs`, `assets/shaders/big_leaves.wgsl` |
| 5 | **The still rings, the painted hull, the lotus of armor, the dark side's glow and the lamps** (written 2026-12-26, drawn by GitHub, not yet seen in the game). No mesh: a face that goes round the ship is four numbers, a post's bar eight, a petal and a lamp their places (`leaves_and_armor/outside.rs`), and the shader turns them. The hull is painted by rule: slanted stripes at both ends, the block numbers, panels with numbers, the ship's name in four strips along the ship, seams of gold; on the dark side their gaps and seams glow in slow waves, and the leaves' colored light falls on it. The still ring between two drums is left out where they stand nearer than it is wide, as they do until the gap is 80 m. The armor stands open; a rig shuts it (`{"ship_outside":"0.4"}`). **The shade of all of it** comes from one view of the star's over the whole ship ([sun-cascades.md](sun-cascades.md) section 6): the leaves lay their colors on the hull, the armor and the leaves behind them, as church windows do (`straight_on`, `keeps_white`). Not yet: the great wheels in the middle ring | 0.6 ms, every lamp in one draw; the shade 0.4 ms, measured 0.2 to 0.4 | `armor_lotus.ron`, `still_ring.ron`, `outside_look.ron`, `outside_lamps.ron`, `letters.ron` |
| 6 | **The arrival hangars:** a new form in `discs.back`, with a number, green lamps round the mouth (dark when taken) and an inside, drawn only within 3 km | 0.3 ms inside, else nothing | `fittings.rs`, props |
| 7 | **Real time and time lapse.** The flower keeps two things: which position it goes to and since when. Where it stands follows from the clock: 1.8 hours from straight out to cupped, 2.5 to put it away, and 45 minutes for the armor. A film sets three showcase values instead: how far open, how fast the rings go, how fast the craft go. In play only the true speeds exist | nothing; one line sent when somebody opens or shuts it | `ipc.rs`, the relay |
| 8 | **The way home and the ghost.** The path's last rows stand in the home's frame, so they fit every home on either ring. Your own hands see-through (a rim of light, nearly clear inside), the cloud of smoke, sparkles and mist as rows of the effects' data, the eyes that shut and open. The same hands serve astral projection. Seen from its own eyes, a hand that reaches forward pulls dark smoke across that half of the picture: until the smoke is thinner, keep `slow` and `touch` short and what matters on the left. The ghost itself is built before rung 3 (see below) | 0.5 ms, only while the ghost flies | `arrival.ron`, the effects' looks, the player's own body |
| 9 | **The film again, in the game, with both ends,** for every player who comes in | the whole view under 16 ms | all of it |

**A series of films in the game** (2026-12-26; the operator: "We can start with an in-game animation with what we have ship wise. Then when we add new parts we do a new video."). Every film is the same flight, a golden spiral: one turn round the ship, 1.618 times nearer each quarter of it, from 55 km to 8, always looking at the ship's middle. The angle between the way and the look stays 73 degrees, so a passenger has the ship at the same place in a side window while it grows. The arrival and the line of craft are to fly it too. A flight is a file in `data/cinema/`; `node scripts/films.js` films the ones `scripts/films.json` names, in the light it says.

**Film 1 was shot on 2026-12-26** with the ship as it stood in `claude/people-ship` 871559d8ab: the golden turn, 21.85 seconds, and the way down to home 1, 12 seconds, both 1920 x 1080 at 60. The golden turn goes over the Earth's side first, so the dark half passes while the ship is far, and the sunlit half with the Earth behind it when it is near. The rings do not turn and there is no flower yet. What showed, each to be mended before the next film:

- **Clouds seen from the ship's distance are blue patches with hard edges.** The film has them switched off (`films.json`).
- **The far floor is one green** from outside; from inside, 1.6 km up, the homes and gardens show well. The hull is one white, without plates, name or lamps, and its dark side is black.
- **A ring of gray dots stands in the Sun's glow.** Where it comes from is not known yet.
- **One picture is dark** each time the camera is inside a wall or a beam. In the film the two were replaced by the picture before them.
- **`hide_hud` leaves things on:** the notices of the first minute, and the orange outline of a garden bed within reach. Also the player's own jacket came into view in the last eighth of a second of the golden turn; that was cut.
- **Home 1's greenhouse floor is burnt out to white,** and one of its beds hangs a little over it.

**Film 2 was shot on 2026-12-26:** the flower opens, 32 seconds, 2560 x 1386 at 60, `data/cinema/flower.ron` at 17 o'clock, so the Sun stands behind the disc and the leaves glow. The keels slide out toward the disc and the leaves fan round to the front, ending before the open lotus. Every picture was measured for flicker. A flight's long steps were taken for camera cuts, which began the exposure anew at every picture and smoothed no edge; a view carried along a flight is no cut now (`view_jumped` in `src/renderer/taa.rs`). Written since, not yet seen in the game: the marks on the hull, the still rings under the sleeves, the armor, the shade of the leaves; and the Earth has its new clouds, good from 1,500 km up. Still to do: the farms inside the drum, one even green from afar.

**Film 5 was shot on 2027-01-01:** the ship as the game has it now, its bare steel, lotus of armor and 39 petals, opening over one turn; 51.5 seconds, `data/cinema/flower.ron` at 17 o'clock. The ghost of a player flies ahead of the camera on its dark purple smoke, and is there again at the end. That is the operator's wish of 2026-12-29, "like 10 seconds of the camera just sitting in front of the ship watching the drums turn": the camera stands still for 10.5 seconds, 11 km off and 49 degrees round from the bow, for straight ahead of the bow nothing shows that a drum turns. Learned:

- **A longer flight needs more turns:** a spiral's turns count over the whole flight. With 20 seconds added at the end the camera fell behind the leaves as they open and went through one; the flight tests found it.
- **What has a place of its own in a flight's picture gets it after the camera moved** (`ghost_smoke.rs`, `goes_with_the_camera`), or it hangs one picture's way behind, 80 m at 5 km a second.
- **The smoke was made thinner and darker for the film alone** (a fifth of its light, half as thick): in the dark of the first seconds the picture is exposed so far up that the game's own cloud glows pink and hides the ghost. The films are exposed as a camera does it (`eye_own` off in `films.json`); how the cloud looks there to a player's own eyes, which close down on a bright thing, is not looked at yet.
- **Ships flying about are not in it:** the game has none yet. They are film 6's.

**The flower's film, and what rung 4 has to draw for it.** The operator: "The next upgrade is going into the first rotation and the petals folding out over one full turn over however many seconds looks good flying around the colony ship." And of the way through the gap between two leaves while they open: "This, obviously. We have to do the cool thing. ... That way they can really see the detail on the petals. see the solar sail technical aspects of it so it's not just a low res texture."

- **How far open is a value along the path,** shut where the turn begins and open where it ends, not a clock of its own. So is the speed along the path. The flower's film opens them to the cup, the arrival to straight out. 0 to 0.4 is the sliding out, 0.4 to 1 the swing round (1.31). The spiral passes the leaves two thirds of the way round, 15 km from the ship's middle, at 5 km a second: too fast to see a pane. There time slows for 3 to 5 seconds, a glide 20 to 50 m from the glass, then goes on as before.
- **The flight is `data/cinema/flower.ron`** (2026-12-26): the golden turn in 32 seconds, and then back until the whole cup is in the picture, for from 7 km before the bow one sees only the leaves' feet. At second 14 the camera looks from behind into the bud, and from 16 to 23 the leaves come past it on both sides. Its path is tilted 24 degrees, not 17: then it goes midway between two leaves of each crown, 1.5 km from the nearest. The glide close to the glass is not in it yet.
- **The gap is a real one:** the leaves' true shape and swing, and the camera never goes through glass. If the times do not fit, the spiral's start is turned by a few degrees, not the leaves.
- **Drawn by rule in the shader, at every distance:** the fields of colored glass, the net of tapes every 12 m, the panes of 3 m with their hems, and on the inner part the cells with their current lines. Each fades into its own mean color before it is thinner than a pixel, so nothing flickers. A place on a leaf is a pane's number and a fraction, since meters along 14 km are too coarse for the graphics card.
- **Real shapes within some 300 m:** ribs, the keel's lattice of four tubes, tapes, four clips a pane, the boxes and flat cables on the keel, lamps, the numbers of leaf and pane. The film hangs through a little and has fine creases; light comes through it colored, and it mirrors at a flat angle.
- **Signs of use:** some panes newer and clearer than their neighbors, and one empty, where a small machine sets a new one. The whole flower needs one every 15 seconds.
- **All of it from `data/ship/flower.ron`,** which has the parts `flower.js` sized. No picture is stretched over a leaf. How it looks comes first; the triangles and milliseconds in the table are goals, measured afterward.
- **What the cells look like, checked 2026-12-26: narrow strips with hair lines, not ten wide bands.** The study's pane gives 1 kW at 10 V, so ten cells of 30 cm. The clear layer on top cannot carry its current that far: at 10 ohms a square it would lose more than all the power, and stays under 3% only up to 9 mm. Makers of thin-film modules use [cells about 1 cm wide](https://web.stanford.edu/group/mcgehee/publications/EES2011.pdf), and somewhat wider ones only with metal lines. What works by the same sums: 40 strips of 7.5 cm, each crossed every 15 mm by an aluminum line 0.7 mm wide and 6 thousandths of a millimeter thick. That shades 5%, adds 0.8 g to the 19 g a square meter weighs, and loses about 4% in all. A pane then gives 40 V and 25 A instead of 10 V and 100 A. Two things in `flower.js` follow and are still to be worked out: a row of panes would bring 44,000 V instead of 11,000 unless it is split in four, and whether 40 V is still harmless to whoever mends a pane.

**Whose eyes: the ghost's, in every first film** (decided 2026-12-26). The operator: "We'll do the first animations as the astral project of the generic player. We'll deal with the crew transport later." So the golden spiral, the gap and the way home are one flight of a new player's ghost, which ends in its own sleeping body. No window frame, no shuttle. The sleeper is the game's ordinary new player in ordinary clothes, nobody in particular. The ghost trails a dense dark purple cloud of smoke with tiny stars in it. And the waking, in the operator's words: "When you wake up the light could burst in like a pressure wave pushing the smoke away."

**The flight down to Silverdale at sunrise (film 4, asked for 2026-12-26).** The operator: "Flying from the station in a golden spiral down to Silverdale, WA. Preferably from west to east with the sunrise kinda falling back as mount rainier starts blocking the view only for the sunrise to start again." All of it is real on a late December morning. The game takes the Sun from the computer's own date, and the ship hangs over Washington's longitude (0 N, 122.3 W), so the path is laid down in the turning Earth's own frame and only the Sun moves. Worked out with the true heights (GEDTM30) and the Sun of 26 December, 57 seconds (`data/cinema/silverdale.ron`):

| Second | Height | What one sees |
|---|---|---|
| 0 to 6 | 35,800 km | From 40 km over the ship: its open flower, the Earth beyond it. You pass 5 km ahead of the bow, slowly at first; by second 12 the Earth is 30 times nearer |
| 11 to 13 | 3,800 to 390 km | Down toward the coast of British Columbia. You come down faster than the Earth turns, and the Sun sinks back behind the edge |
| 14 to 18 | 255 to 92 km | **Down through the northern lights,** over the sea off Vancouver Island and Oregon, in the dark: the curtains of a storm on both sides, green below and red above, and the first line of the dawn ahead. The Sun is 1.5 to 2 degrees under the edge |
| 20 to 36 | 50 to 4 km | Under the lights, once round to the left over the Cascades, British Columbia and the Olympics, in the dusk, at most 27 degrees a second |
| 36 | 4.2 km | The second sunrise, 4 degrees to the right of Mount Rainier. As you sink, the skyline rises with the Sun and holds it half a degree up |
| 45 to 48 | 1.5 km | Behind Rainier's summit, 120 km off, over the bend of Hood Canal at 47.505 N, 123.045 W. A long lens (17 degrees) shows the Sun 45 pixels wide and the mountain 95 high |
| 48 | 1.1 km | Out again on the summit's left: the third sunrise. The lens opens |
| 49 to 61 | 970 to 2 m | Northeast over the Kitsap Peninsula and Dyes Inlet to the water's edge, 47.645 N, 122.691 W. The Sun over the water, Rainier to its right |

- **The spiral is a true one,** 1.618 times nearer each quarter. Its middle lies 37 km northwest of the waterfront, which is the point on it where you stop: so the last arc still turns, and does not run straight in. From the ship to 400 km it is a fall, else it would take 20 quarters.
- **The ghost flies it** (written 2026-12-26, `ghost` in the flight's file, `flights::tell_ghost`; not yet seen in the game). It is ahead of the camera for the first seconds, with the ship beyond it; at 4.6 the camera is in its head. Its hands spread wide through the northern lights, sink out of the way at 20.5, and one reaches out at the water's edge. Any flight can have it: where it is from the camera, how fast it feels, and marks out of `data/characters/ghost.ron`.
- **The northern lights** (the operator, 2026-12-26, wants them big and down to Silverdale) come from `claude/big-aurora`. In a storm the curtains stand 95 to 325 km up and, on this coast, 36.1 to 39.4 degrees from the magnetic pole; the path goes through that ring from 36.5 to 39.3. The film sets the storm with showcase `cloud_clock` 23040, which stands at its height for 120 seconds, and lets that clock run with the film.
- **The landmarks it can show** (the operator wants them in the picture; places and sizes worked out for 1,440 lines): both Tacoma Narrows bridges from second 38 on, 14 lines high at second 44, and at second 48 right under the Sun as it comes out from behind Rainier; Seattle at the left edge from second 52 to 57, the Space Needle 13 lines high, with Rainier on the right. The two floating bridges on Lake Washington lie behind Seattle's hills, and the Hood Canal Bridge is behind the camera: neither is seen on this path.
- **Rainier was a hump:** 3,110 m and three cells wide, for outside the two home packs the heights come from the grid of 5.6 by 3.8 km. Three packs mend it, cut 2026-12-26, and they join the home pack's edges: `f00-320201` (15.3 MB; Rainier from the west, the south of the Sound), `f00-210102` (11.5 MB; its east side, for the tiles' edge runs 3 km from the summit, and the Cascades behind it) and `f00-320233` (11.9 MB; the Olympics' part of the way). Rainier's highest sample is 4,410 m at the finest level and 4,379 m at the one the game reads from about 100 km; measured outside the game, not yet seen drawn. Olympia and the bend of Hood Canal are in the home pack `f00-320230`, and Mount Olympus is in `f00-320231`, which comes with the rest of the state. They lie outside the repo: `HUMANITY_MAP_PACKS` names their folder.
- **Built in this order, each seen before the next:** (1) the packs, built by Play pages and map as part of Washington into `E:\HumanityOS\map-packs`; the game reads them with `HUMANITY_MAP_PACKS` set to that folder once `claude/washington` is joined, in a world where the ship stands by the Sun (the default); (2) a way `ToGround` (`flights_ground.rs`, written 2026-12-26): rows for the turns left, the height, the look, the lens and how high the Sun stands at the landing, from which the clock follows; (3) written with it: the camera passes from the ship's frame to the Earth's 2,000 km from the ship, where the ship is four pixels; (4) snow on the ground above a line that goes by place, height and day, or Rainier is brown: written by Effects and street art on `claude/snow-caps` (`data/weather/lasting_snow.ron`), it draws nothing until measured temperature and rain are in, so join it before the first try in the game; (5) looked at in the game: the Sun's glare goes by what the picture's depth hides, so Rainier should dim it, but the light shafts and the light on the ground know only the round Earth (`sun_occlusion_factor`); (6) the hands and the smoke of rung 8 at the start. Clouds low and few.

**So the rungs' order is now 1, 2, then the ghost of rung 8, then 3 and 4.** The body and the hands are made by whoever makes the people, once for the films and for astral projection; the smoke is an effect like all others. The path of rung 1 is the path of the ghost's head, and it gives four things for every picture, beside the marks below:

- **`outside`:** where the camera stands from the head, in meters. Nothing means it sees through the ghost's eyes. Only then are the see-through hands drawn; as long as it is not nothing, the whole ghost is.
- **`way`:** the direction of flight as the eyes see it. **On the spiral it is not straight ahead:** the ghost looks at the ship and flies to one side, 73 degrees off its look (to the right as film 1 was shot, to the left the other way round). So the cloud trails off to the other side and a little back, and from inside the head it is out of the picture (the edge is 42 degrees off the middle). It is seen whole at `behind`, and again from `slow` on.
- **`pace`:** how fast the flight feels, 0 to 1, for the smoke, the sparkles and the sound. Not kilometers a second: at 55 km the ghost does 18.5 km/s, 300 m from one picture to the next, and smoke left behind at that speed is gone at once.
- **Everything of the ghost is reckoned from its head,** never in the ship's meters: at 55 km these come in steps of 4 mm, and the hands would tremble.

| Mark | In the first draft | The camera | The cloud | The hands |
|---|---|---|---|---|
| `behind` | 0 s | 14 m from the ghost on the side away from the ship, a little above: the ghost low, toward the side it flies to, 130 points tall, the ship beyond it | Whole, some 12 m long, across the picture to the other side | Seen from outside, arms a little spread |
| `enter` | 2.5 s | Glides into the head in 1.5 seconds; the head and shoulders fade from 1.2 m on | Leaves the picture at that side; now and then a wisp at the edge | Left hand up 1.5 s after the mark, right hand half a second later, each in 1.2 s. After 4 s both sink to the picture's lower edge, so that they do not cover the ship |
| `slow` | 12.5 s | Two thirds of the way round: time slows for 4.5 seconds, and the ghost looks around | Catches up from that side and wraps round it | One hand reaches out |
| `touch` | 14 s | Within 0.6 m of the glass for 1.5 seconds, slower than 1 m a second | Thin before the glass, so that one sees it | The palm glides along the glass. Later one fingertip may go through it |
| `dive` | 26 s | In at the bow and down to the home. Now look and way are one | Straight behind | Both come forward and spread |
| `roof` | 34.5 s | Through the home's glass roof | Pours in after it, dark | Close together |
| `sink` | 35 s | The last meters into the bed; the eyes shut 0.6 s after the mark, in half a second | Closes over the eyes | Turn downward and go apart into sparks in 0.95 s, which run into the sleeper |
| `wake` | 37 s | After 0.85 s of dark (half a second longer than drawn) the eyes open. Quite still for 1.5 seconds, then a slow look round | The light pushes it away in one wave, its stars fly out | None: from here on they are the body's own |

- **The ghost's body is written** (2026-12-26, the engine's `ghost.rs` on the branch `claude/people-next`, not yet seen in the game). Each frame the path says where it is, before the people are drawn: `state.ghost.told`, with its eyes from the camera (worked out in f64, then made f32), its look, `way`, `pace`, the marks with their seconds and the second now, how far ahead the glass is, and the sleeper's chest. The hands' places at each mark are rows of `ghost.ron`, among the characters' data.
- **At `touch` the ghost looks at the glass,** not at the ship: its hand stops short of what is straight ahead of its eyes. So the look turns from the ship's middle to the leaf after `slow` and back afterward, never faster than 20 degrees a second.
- **The seconds are a first draft** and move with the path; what hangs on a mark is timed from the mark. Effects and sound look for the name, never for a second.
- **`wake` starts the same effect as every waking** (`data/effects/awakening.ron`), so there is one light to tune, and "Soften flashes" works on it. It rises once.
- **`touch` asks something new of the gap:** its rows are reckoned from a leaf (its number, meters along, across and above the glass), as the last rows are from the home, for the leaves move. The glide 20 to 50 m off stays; the hand's moment lies inside it. Whether it fits is checked when the cup's shape is chosen, and which hand it is follows from that.

Rungs 1 and 2 already give a film worth showing, of the ship as it stands. Outside, the ship's own surfaces take 1 to 5 ms today and the Earth's clouds about 4.6 ([ship-generator.md](ship-generator.md), section 8), so rung 9's 16 ms is within reach, but nobody has measured it.

**What has to be loaded by when.** The film runs while the world loads. Today that takes 22 seconds, and the gardens' pictures for the far floor come some seconds later still:

| By second | What has to be there | Why then |
|---|---|---|
| 0 | The ship from outside, the Earth, the flower, the craft | The first picture. Small, and the same for everybody, so it loads first |
| 7.5 | Which ring and which plot is yours, and that ring's turn | The loop is timed so that your home comes round when you do |
| 20 | Both rings' floors with every far home's picture, about 118 MB | The dive looks right into the bow |
| 22.6 | The homes and trees along your street, a kilometer each way, in their coarse shape | You are 140 m above them, and they fill the view |
| 24.3 | Your home with its garden, and the plots beside it, in full | 30 m above the roof |
| 25.5 | Your room with your furniture, and your body in its clothes | You look down at it through the glass |
| 27 | Everything the game needs to play | Your eyes open, and the keys work |

- **If something is late,** the film does not stop and shows nothing half built. The drift round the ship simply goes on, up to another full round, until the next row is there. The dive starts only when all rows up to 25.5 are in.
- **Any key skips it,** from the first picture on. If the world is ready, your eyes open at once; if not, the drift goes on with a line saying what is loading, and the eyes open the moment it is done. In a shared world the server lets you in as soon as you are ready, film or no film.
- **How often:** the whole film the first time. After that only the dive, 8 seconds, or nothing at all: a setting, and a number in `arrival.ron`.
- **With less movement chosen:** no dive. The picture fades from the drift to dark, and your eyes open.
- **Without a home:** the same path ends at your bunk in General Services. If the hall has no glass above the bunks, the last rows go in at its door instead.
- **No ghost for whoever comes in a transport:** they have their body with them. Their film ends in the hangar.

**The line for the shared world becomes a line of craft** ([flood-defense.md](flood-defense.md), section 15). The operator, the same night: "I guess we could also draw all the transport ships of people sitting in queue wanting to join." So everybody in line sits in a small ship of their own, their personal shuttle ([vehicles-and-flight.md](vehicles-and-flight.md) section 8). The app already asks for its place, at most every five seconds, and nothing more is needed. `line()` in `loop.js` is the rule:

- **Where it is:** on circles just ahead of the bow, 9 km from the axis: before the cup's mouth, outside the armor's petals and the way of the homes' craft, which come out within 6 km of the axis. 628 ships stand on a circle, 90 m apart, and a full line of 5,000 is 8 circles, 1 km deep. Your spot follows from your place in line and the clock (55 m a second, once round in 17 minutes). Two people in line see the same ship in the same place, and nobody was told.
- **How it is drawn:** up to 200 of the nearest as ships, the others as points of light. No names are shown.
- **Moving up:** when places come free, your ship glides forward to its new spot over a few seconds, on your own computer.
- **Your turn:** the two minutes to say yes are "cleared to dock". The server's answer to that person gets one small number more: which hangar is free. Whoever says no, or nothing, stays on the circle as the line's rules say.
- **What it must never do:** make anybody wait for the film. The world loads while the craft flies in, and whoever is ready goes in.

**The same ship on the website's front page.** The operator: "When the video is ready we can put it on the homepage. On the website we could just do an undetectable loop in front watching the ring rotate. We could even have that be a livestream from the game server."

First comes the loop as a film (`loop.js`, 12 seconds, wide and upright). Then the same view as a small 3D scene, drawn by the visitor's own browser and fed with a few true numbers. **A real video stream from the game server can't be done:** it has no graphics card to draw one, and its host lets it send 3,000 GB a month. A stream of 3 megabits a second is 1.35 GB an hour, so that would be used up by three people watching round the clock. The scene is just as live, and costs a few bytes.

| What the server says, at `GET /api/ship-live` | What the visitor sees |
|---|---|
| Its clock | How far each ring has turned, where every craft stands, the ship's time of day |
| How many people are aboard | A line of words: "87 people aboard" |
| How many wait in line | That many small ships on the circles |
| How many seconds ago the last ten came in | A shuttle leaves its circle for the harbor, for each of them |

- **How much it sends:** about 100 bytes of numbers, some 600 with the wrapping every web answer has, asked for every ten seconds. Five minutes on the page are 18 KB. The server works the answer out once in ten seconds, however many ask. It holds no names and no keys, only counts.
- **How large the model is:** under 0.3 MB in all, against 4 MB for the film and 1.8 MB for the ship's model on the website today (`ship.glb`). Few shapes are different ones; most are copies of one:

| Part | Triangles in the file | Copies | Triangles drawn |
|---|---|---|---|
| A ring: hull, edges, floor, roof | 4,100 | 2 | 8,200 |
| Spokes and lifts | 12 | 298 | 3,600 |
| Spine, mast and mirror, the disc's face and rim | 4,000 | 1 | 4,000 |
| The lotus: four kinds of petal | 1,200 | 92 | 27,600 |
| A leaf of the flower | 700 | 39 | 27,300 |
| A petal of the bow | 120 | 14 | 1,700 |
| Craft: four kinds, and the shuttle | 1,900 | up to 230 | up to 69,000 |
| **All** | **about 12,000** | | **70,000 to 140,000** |

  That is about 150 KB of shapes, 100 KB of pictures (an eighth of a ring's gardens from above, the disc's face) and 40 KB of script. The patterns of the leaves, the bow's cells and the lamps are drawn by rule. These are sums, nothing is built. A phone of the last six years should draw it in a few milliseconds; the first rung measures that.
- **What to expect of the ships in line:** from the front page's view, 15 km off, a 16 m shuttle is one point wide. There they are all lights, a belt round the ship. Their shapes show when somebody presses "Look around" and flies nearer.
- **When it can't run:** no WebGL 2, less movement chosen, data saving on, or the page out of sight: then the still picture stands there and nothing is drawn. If the server doesn't answer, the ship goes on turning by the visitor's own clock and the numbers are left out, never made up.
- **It must not become a second ship.** The app writes the scene's file from the same data as the game's ship, as it does with `ship.glb` today, and a test fails when the two differ. The app's own title screen shows the same view with the game's renderer.

| Rung | What is built | Needs |
|---|---|---|
| A | The loop as a film, with a still picture for whoever has movement switched off | nothing; the files come from `loop.js` |
| B | The app writes the scene's file; the page draws it and turns it by the clock | rungs 2, 4 and 5 above, so that there is a flower to write |
| C | `/api/ship-live`, the people aboard, the line, the arrivals | B |
| D | "Look around": turn it, fly nearer, a word about each part you touch | C |

**The film has a price too.** At 4 MB a visit, 25,000 visits a day would use all of the 3,000 GB, with nothing left for the game. So the page fetches the film only once everything else is there, takes the smaller file where the browser can play it, and lets the browser keep it. Past some thousands of visits a day the film belongs on another host, or rung B takes its place.

### 1.34 Chosen 2026-12-26: the big petals are butterfly wings

The operator picked the butterfly out of the petals tried: one design in three sizes and colors. It replaces the stained glass and the striped edges of 1.31. "I don't mean like gem stones in it but, more like the colors are more gem like. Transluscent. They shine more interestingly than just flat colors."

| Petals | Numbers | Colors, inside to outside | Lights and ring | The number stands |
|---|---|---|---|---|
| 13 large, 14.3 km long | 1 to 13 | violet to sapphire | the crown's brightest color | highest, past the tips of the inner ones |
| 13 medium, 11.0 km | 14 to 26 | emerald to teal to blue | the same | above the middle |
| 13 small, 8.3 km | 27 to 39 | topaz to ruby | the same | where nothing covers it |

- **What it is made of:** the film of 1.31 as it was, with clear color over a grooved ground, so light goes in, comes back from the ground and is colored by its way. Between the panes run golden wires, down the middle a golden shaft, round it all a dark margin with small lights. The number stands in a round window of dark clear glass that mirrors nothing, so that no glare crosses it.
- **Every piece has the same size on every petal,** in meters: a large petal has more panes, not larger ones. Panes 1,590 m long and up to 495 wide, wires 26 m, grooves every 48 m: `data/ship/outside_look.ron` (`leaves`, `wing`, `numbers.on_leaf`), read again when it is saved.
- **Layers** (Settings > Graphics, "The ship's outside"; showcase `outside_detail`): Simplified draws colors, wires, window and number; Detailed adds panes that stand out and grooves; Full the finest grooves. From afar every fine layer becomes its average, in all three, so nothing shimmers.
- **At night** the lights, the ring and the number glow from within, and light runs along the gold.
- **Near by and from the front** (asked for 2026-12-26 after the first picture of all 39): with the star behind them the veins and rims keep their gold, from the light the hull and the other petals throw back (`gold_from_ship`); the small petals are topaz toward their tips and ruby at the foot (`tips`); and near by a pane is covered with overlapping scales of 3.6 m with ridges of 30 cm, whose color turns as one moves past, and the gold has rivets and engraved lines (`near`). Scales and rivets come with Detailed, ridges and engraving with Full.
- **Mended by the first pictures of all three sizes** (2026-12-26): the lights in the dark edge are as large on every petal, so on narrow ones they stand farther in, clear of the edge's dark line; the shaft goes round the number's window in its golden ring, so no dark seam crosses the glass; the lines across a petal are closest where its outline turns fastest, at the foot of the blade and at its point, so neither looks cut from straight pieces.
- **The number can be read** from both sides, by day and in the shadow: 4.5 to 1 against what is round it at least (WCAG 2.2, 1.4.3). `snapshot_one_petal` draws a large, a medium and a small petal and measures it.
- **39, not 63** (worked out 2026-12-26 with the study's `flower.js`): the same film in 63 narrower petals would weigh 1.29 instead of 1.19 million tonnes, for the keels and sleeves grow in number. It would open as well and as fast, with a lane of 3 instead of 4.8 km for ships between the large ones, but each wing and its number would be 38% narrower.
- **Later:** the solar cells still lie on the inner third of each petal and dim it a little. They could move into the dark margin, where nobody sees them.

Code: `assets/shaders/leaf_wing.wgsl` and `big_leaves.wgsl`, `src/engine/big_leaves_fill.rs`, `crates/humanity-ship/src/leaves_and_armor/look.rs`. Drawn by GitHub on 2026-12-26, not yet seen in the game.

### 1.35 Chosen 2026-12-27: the natural look, nothing painted that need not be

**By night the drums are dark steel with small lights:** a work lamp every 36 m in the frames, and beside each frame that runs round the drum a row of small windows of the repair crews' walk (an idea; hangar mouths wait until their places are decided). The numbers stand in `data/ship/outside_look.ron`, `hull_lights`.

"Let's stick to the least painted surface of the mothership exterior for now. I actually want to see how these natural materials look in-game now." So every part shows what it is made of. The butterfly (1.34) and the painted hull stay in the files as looks to choose later.

| Part | What one sees | Where the numbers are |
|---|---|---|
| Petals | clear amber film; stars, planet and ship show through it, and where two overlap the amber is deeper | `data/ship/outside_look.ron`, `natural.film` |
| Their inner 6,400 m | thin solar cells, brown and clear too, with hair lines of aluminum: open, the flower is a sunflower | `flower.ron` `cells_to_m` |
| Keel, ribs, hem, tapes | black carbon; a rib every 500 m, a strong tape every 12, panes of 3 m on four clips | `natural.film.ribs`, `flower.ron` |
| Drums, still rings, posts, armor | rolled steel in plates of 12 by 2.5 m and blocks of 60 by 30, with weld seams and the colors heat leaves beside them; all plates are rolled round the drum; frames, pipes and lids of aluminum | `natural.metal` |
| Disc, hub, tanks, towers | bare steel and aluminum | `data/ship/drums.ron`, `natural` of each row |

- **Paint and coatings only where they do a job:** the slanted stripes where a drum turns past a still ring, cranes, barriers and hatches, the white radiator blades on the disc. The drums send the ship's heat into space through their skin, and bare steel is bad at that, so a clear coat of glass lies over it.
- **Numbers** are bare aluminum on carbon cloth on the petals and cut into the armor's steel. At night lamps light them, the ribs and the frames.
- **The armor at the bow looks like armor** (2026-12-27, after "These are steel plates, right? As to offer armor? Or are they solar sails too?"). Outside: courses of plate with open joints. Inside: girders within the 30% the plan adds to the plate's weight, a rib every 90 m and a beam every 110, 8 m deep; every third rib and the middle beam are lattices 24 m deep; a box along the edge, and beside it the plate's own cut, 25 mm thick. At the foot four brackets hold the axle and two rams 10 m thick pull the petal shut; they reach from open to shut, and a test holds them to it. The number stands upright, as seen from the bow, on a round sign. By night: dark steel, a lamp at every rib along the edges, one at each bracket, and a thin line of light in the numbers. Numbers: `outside_look.ron`, `natural.armor`; girders in `ship_outside.wgsl` (`vs_frame`), hinges and rams in `leaves_and_armor/outside.rs`.
- **One word changes the look:** `wears: (petals: Natural, hull: Natural)` in `outside_look.ron` (or `Butterfly`, `Painted`), and `wears` in `drums.ron` for disc and towers.
- **Order of drawing:** all that is solid, then its near shade and mirrors, then the petals, the farthest first: each first multiplies what is behind it by what it lets through, then adds its own light. The star's light on the ship and on the next petal takes the film's color the same way.
- **The film's color is the drawing's, not yet the film's own.** Measured film about 40 thousandths of a millimeter thick lets some 80% of the light through beyond 600 nanometers and nearly nothing below 500: amber ([MDPI, Engineering Proceedings 105, 7](https://www.mdpi.com/2673-4591/105/1/7), read in a search's summary 2026-12-27). The plan's film is 5 thousandths thick (1.33), and by the law of absorption an eighth of the thickness would be a pale yellow. So for this amber the film needs a dye or more thickness. Open, and only `film` in the file changes with it.

Code: `assets/shaders/leaf_film.wgsl`, `ship_metal.wgsl`, `src/renderer/big_leaves.rs`, `src/engine/ship_outside_fill.rs`. Pictures: `snapshot_bare_petal`, `snapshot_big_leaves`, `snapshot_ship_outside`.

### 1.36 Asked for 2026-12-28: lights to be found by

"I love the ship but, how does the dark side look? We need to make sure the darkside is visible at night for ship navigation and long range spotting." Rung 1 and the paint are built and were seen in the game on 2026-12-28; rungs 2 to 4 are a plan. Cost, highest settings, seen from behind: petals, hull and all lamps together 0.1 to 0.7 ms of graphics time a frame, of 10 to 12 ms in all.

**What was there before, looked at in the game in the Earth's shadow:** from the bow the glowing flower is easy to find and to read. From the side too, out to 1,000 km. **From behind the petals cannot be seen at all:** they glow only toward the bow, so a pilot sees a dim hub 5 km across and not the flower round it, 31 km across. Nothing says which side is port. The lamps of `data/ship/outside_lamps.ron` show the way near the ship: the brightest, 200 candela, is seen from 32 km.

**Which color is where** follows ships and airplanes: red to port, green to starboard, white behind ([finding of 2026-12-28](../reference/findings/2026-12-28-navigation-lights.md)). Port and starboard need an "up": the one the numbers on the petals have (`numbers.up_deg`). Every light hangs on what stands still, never on a turning drum.

| Light | Where | Seen from | Candela | Naked eye, up to |
|---|---|---|---|---|
| Red, steady | port: the end of the large petal nearest nine o'clock, seen from behind, and the still ring before the disc | ahead to 22.5 degrees behind the side | 20 million | 10,000 km |
| Green, steady | starboard: the same at three o'clock | the same | 20 million | 10,000 km |
| White, steady | the middle of the disc's back | the 135 degrees behind | 20 million | 10,000 km |
| White flash, 0.2 s | the ends of all 39 petals, one row of 13 at a time, each row every 3 s | all round | 2 million, as the eye takes it | 3,200 km |
| The petals' backs | ribs, hems and numbers glow as in front | behind | a share of the front's glow | as far as the front, less that share |

The distances are the sea's rule with no air in between: the square root of the candela over 2 x 10^-7 lux. At 1 km such a light gives 20 lux, a well lit street, so it blinds nobody. All of them take about 4.5 MW; the glow takes 20, and the backs as much again.

**The rungs, each looked at in the game before the next:**

1. **Found and read from every side:** the backs glow; port, starboard and stern lights; the flashes. Two new things in the lamps' data: an arc a lamp shines into, counted from the ship's middle axis (the two side lights hang 31 km apart, and counted from each lamp nobody right ahead would see either), with a soft edge of 5 degrees, and a beat (`every_s`, `lasts_s`, `starts_s`). At most one flash a second over the whole ship, held by a test. With "reduce motion" on, the flashes burn steadily. A far lamp is drawn as a point already, its light by candela and distance, so it never falls under a pixel. This adds some 45 lamps to 6,400; the cost of a frame is read before and after and written here.
2. **The whole ship as one star**, past the distance where she is drawn: one point with the sum of her lights toward the watcher, in their color, and with the sun's light on her by day.
3. **Soft floodlights** on the hull, the drums' outer walls and the disc's back: planned in full below.
4. **Docking lights.** The berths' green rows and the engines' red ones came with the paint below.

**THE FLOODLIGHTS, worked out 2027-01-01, nothing of it built.** Asked for so that whoever flies in at nine sees the ship as well as whoever films her at twenty, and so that "it looks like a ship at night and not like a stage". Sums: `node floodlights.js` in [the study](../reference/research/2026-12-23-mothership-family/README.md), with the steel as the game's own shader draws it.

*First, what lights the hull today,* with the disc kept to the star:

| When | What falls on the hull | Is a lamp needed? |
|---|---|---|
| The leaves are open and the star shines on them, at any hour | 2,100 lux at the disc to 5,300 at the bow, amber, through the film (an overcast day). The Earth adds its own around twenty | No. If the ship looks black then, the fault is in the leaves' light or in how the picture is exposed, and is mended there |
| The ship is in the Earth's shadow: at most 72 minutes a day, on 94 days a year, about three weeks before and after each equinox (from the end of February to mid April, from the end of August to mid October), round the ship's midnight | nothing but her own lamps | **Yes** |
| The leaves are put away while the star shines: at a jump, and the first 12 seconds of the flight `flower` | nothing, for the disc's shade lies on all of her | **Yes** |

*The lamps.* All of them hang on still rings and shine toward the bow, low along the steel:

| | Lights | Where | Warmth | On the steel | Each lamp |
|---|---|---|---|---|---|
| 1 | the rear drum | 13, one on each post of a large leaf on the still ring before the disc, 228 m off the hull | 3,000 K | 0.6 lux at the foot of a pool, 0.2 at its end, 0.18 on average | 0.9 million lumens, 7 kW, a face of 2 square meters |
| 2 | the bow drum | 13, each on a new mast of 150 m on the middle still ring, set between those of the rear drum, so that the pools do not stand in rows | 3,000 K | the same | the same light, a narrower beam: a face of 12 square meters |
| 3 | the disc's back | 8, on an arm at the inner edge of each cooling blade, 430 m up, shining in toward the hub and down over the docks. The star lights this side whenever the ship is not in shadow, so it comes last | 4,000 K, the color of work, in which numbers and stripes keep theirs | to be worked out with its rung | |

- **Why from behind toward the bow.** Rolled steel is half a mirror. Light that runs low along it toward whoever arrives comes back as long flames on the steel, and every seam and frame shows. Lamps out on the petals would light it evenly, like a wall on a stage, and would shine elsewhere whenever a leaf turns.
- **The turning is seen.** The lamps stand still and the hull goes past under them at 152 m a second, so plates and frames run through the pools. Between two pools it stays nearly dark.
- **Darker than her own windows.** A lit window is 25 candela a square meter. Of the steel, seen from ahead, half lies under 0.04, a tenth over 0.16, a hundredth over 0.5. A row of windows mixed by the distance still has 1.1 there. So the order is always windows, then the pools, then the hull. One number (`lx`) makes it lighter or darker, and a test holds the brightest steel under the windows.
- **Warmth.** The windows and work lamps are a little whiter (about 4,500 K), so the eye takes them for the people aboard and the amber steel for what lies round them.
- **Nobody is dazzled.** Each lamp has a hood that ends its light at the far end of its own drum. From ahead one sees the pools and not the lamps.
- **No blinking and no waves.** They come up as the star goes, over the minutes the shadow takes, and go down as it comes. At "lights out" they are out with the rest.
- **With the leaves put away and the star shining,** the whole glow burns 300 times as bright (`glow.day_cd_m2`), or it would look black beside sunlit film. The pools go with it, or they would be lost beside the windows. Open: a lamp for that would need a face 20 to 60 m square. Whether it is wanted is seen in the game first.

*One list as data:* a second list, `floods`, in `data/ship/outside_lamps.ron`, where the ship's other outside lamps are. A new ring of lamps is a new row, and it holds for a ship of any size:

```
floods: [
    (on: LeafPosts,                  lights: Hull, lx: 0.6, far_end: 0.35, half_deg: 8.0, kelvin: 3000),
    (on: Masts(ring: 1, high_m: 150.0, turned: 0.5), lights: Hull, lx: 0.6, far_end: 0.35, half_deg: 8.0, kelvin: 3000),
],
```

*What it costs,* an estimate until it is measured:

| | |
|---|---|
| Graphics time | The shader works the lamps out by rule: for each point of the hull the three nearest, about 250 steps of arithmetic, no lamp list, no shadow maps. With the hull filling a picture of 2560 x 1440 about 0.1 ms on an RTX 4070, in the films' views 0.02. **The limit is 0.1 ms,** of 10 to 12 in all. Over it, two lamps a point instead of three |
| Simplified setting | the same pools without the flames: a third of it |
| Processor, memory, network | 64 bytes a ship; nothing is sent |
| Aboard | 180 kW for both drums, a thousandth of the ship's ordinary power |

*The rungs, each looked at in the game before the next:* (a) the rear drum from the leaves' posts, without one new part: in the Earth's shadow, in the bud, and from near by with the flashes counted, for plates of different tone run through a pool there; `gpu.ship_outside` before and after; (b) the masts and the bow drum; (c) the disc's back. Code: `leaves_and_armor/lamps.rs` and `outside.rs`, `src/engine/ship_outside_fill.rs`, `assets/shaders/ship_metal.wgsl`; the disc is drawn by the game's ordinary shader, so (c) uses its ordinary lamps.

**Paint that glows, asked for the same day:** "Okay, now I want to see this backside at night time with the highviz stuff. Like glow in the dark and lights?" On the disc's back (`data/ship/gen_rules.ron` `discs.back`, roles `disc_glow` and `disc_edge`; the looks `glow_paint`, `hazard_stripes` and `marking_dark` in `data/ship/looks.ron`):

- **What glows:** a field behind each of the 16 numbers, two lines in to each pier and one along each of its edges, a square round each hatch, a ring at the disc's rim.
- **How bright:** 0.09 candela a square meter, what is left an hour after dark. Strontium aluminate paint takes light from the star and gives it back blue-green, without power. NASA's markers for the way out of the space station are rated 600 millicandela a square meter after 10 minutes in the dark and 90 after 60 ([J. C. Maida, NASA Johnson Space Center, 20 March 2014](https://ntrs.nasa.gov/api/citations/20140013117/downloads/20140013117.pdf), page 11, read 2026-12-28). The ship is at most some 70 minutes in the Earth's shadow. The game holds the hour's value all night; fading from the first minute on is a later step.
- **What it is for:** a pilot near by, with eyes used to the dark. The petals glow at 10 candela a square meter, a hundred times as bright, so beside them the paint hardly shows. From afar the lamps do the work.
- **By day:** the numbers are near black on pale paint, and both sides and the outer end of each pier wear stripes of orange and near black, 6 m a pair.
- **To fly in by:** green lamps every 40 m along both sides of each berth, 500 candela, seen from 50 km; four red ones round each engine (`Edge::DiscRows` in `data/ship/outside_lamps.ron`).

**Two rules change.** The lamps' file says "Steady, never flashing": that stays true for the lamps that show the way, and only the petals' ends flash. And red means "keep away" and green "an open dock" there: the ship's own side lights are single lamps 100,000 times as bright, the others stand four in a square and in two rows. A captain can put every light out at once: `lights_out`, for a ship that hides.

## 2. Where the pieces disagree, and how this plan settles them

| Conflict | The sources | This plan (Proposal unless quoted above) |
|---|---|---|
| How big is the ship? | A 250 m x 2 km first drum (decided); "a population of over a billion" (decided wording); "Let's aim for 1 billion and 10 billion." (decided 2026-11-07); docs/game/humanity_one.md's 500 km x 100 km ship for 10 billion (vision, never decided); today's 1.2 km flat slab (built) | Measured by the space program (3.12): Drum 1 holds about 7,800 at the default mix, about 15 sectors of 500. A billion and ten billion are a fleet of about 204 and 2,033 ships of 1 km drums (3.16); humanity_one.md's single hull fails the spine and spin-stability limits. Drum 1 is the decided drum and the only walkable one. Since 2026-12-16 (1.10) the player's home defaults onto the 1,000,000 colony module once the generator builds it. |
| Cylinder or hyperboloid? | The operator's hyperboloid line (2026-09-15); the 150 m waist and its gravity table are an agent's elaboration (gravity-and-movement.md:430-448) | **Decided 2026-11-06: a plain cylinder** ("I believe this is the best route."). At those numbers a hyperboloid's floor slopes 9.1 degrees along the axis at the flared ends; it stays a candidate for the ship's outer form. |
| At Earth or between the stars? | The ship orbits over Silverdale today (data/stations/home.ron); the lore says between the stars (game-setting-and-intro.md question 2; leaving-the-ship.md question 1) | Inside a drum the light comes from the spine's sunline either way: piped sunlight near a star, lamps between stars. Question 3. |
| Where do you wake? | Today: your front door (the home's `spawn`); the 2026-11-02 brief: home, or a place you choose, or General Services; GSI: a pod beside the bedroom | Respawn places are data rows (section 3.7); a home's pod waits for respawn-and-revival.md's answers. |
| The old intro | docs/game/intro_sequence.md: private landing ports, quarters on a habitat ring | Superseded by the 2026-11-02 brief; game-setting-and-intro.md question 13 asks to retire it. |
| One flat deck or a drum? | Everything built stands at y 0; every decision says drum | Rung 1 lays out the drum floor unrolled (flat, in drum coordinates); rung 2 rolls it. One layout, one set of coordinates, a curvature switched on. |

## 3. The ship at real scale

### 3.1 The mothership: a bow, sectors on a spine, a stern

```
 SIDE VIEW (not to scale between parts; along the axis, the bow faces the direction of travel)

  gateway          BOW                 DRUM 1                DRUM 2 ... DRUM N           STERN
  (a point     +----------+   +=========================+   +======== ... ========+   +-----------+
   in space)   | Hangar   |   | 250 m radius, 2,000 m,  |   | 1 km drums (3.16),  |   | drive,    |
  transports   | Bay 1,   |===| 1.89 rpm; ~15 SECTORS   |===| 40 sectors each,    |===| reactors, |
   arrive -->  | Arrivals,|   | of 500 (Sector 1 first) |   | counted, drawn      |   | radiators |
               | freight  |   |  <- SPINE (non-rot.) -> |   | from outside        |   |           |
               +----------+   +=========================+   +======== ... ========+   +-----------+
                 weightless   ^ fore end cap  aft end cap ^                            the hum is
                 between      (spoke lifts)  (risers,                                  loudest here
                 manoeuvres                   freight lifts)
```

| Part | Size | Gravity | Holds | Status |
|---|---|---|---|---|
| Bow | Proposal: 120 m across, 300 m long, non-rotating | weightless, except a light push during manoeuvres (3.14) | Hangar Bay 1 and further bays, the Arrivals hall and the desk, mech bays, the drone bay and ore intake, freight intake | Proposal |
| Drum 1 | **250 m radius, 2,000 m long, a plain cylinder** (decided 2026-09-15 and 2026-11-06) | 1.00 g at the floor (0.988 g at 3 m up, 0.976 g at 6 m) | about 15 sectors of 500 (3.15), the Concourse, General Services | Proposal for its contents; its length against spin stability is question 1b |
| Drum 1's spine segment | Proposal: 60 m across, 2,000 m long, decks across the axis every 5 m (10 m for industry) | weightless, a light push during manoeuvres | drum engineering (reactors, air, water, waste), industry, storage, the freight rail | Proposal |
| End caps | discs of 250 m radius at each end of the drum | 0 at the axis to 1 g at the rim | spoke lifts (4 a cap), bearings, utility risers | Proposal |
| Further drums | data rows: 1 km drums of 40 sectors each, in ships of 246 drums (3.16) | | the rest of the population, as an aggregate | Proposal |
| Stern | Proposal: data; the main radiators, the reactors that charge the jump | weightless | the ship's loudest machinery | Proposal |

**The arithmetic of size** is now the space program's (3.12) and its scale study (3.16). Drum 1
holds about 7,800 people at the default mix of homes, 11,500 with no homesteads and 1,200 if
everyone is a homesteader. A billion people need 2 million sectors; at Drum 1's radius that is a
million drums. So the ship grows in drums of a larger radius (1 km, 40 sectors each) and the
population in ships: about 204 ships of 246 drums for a billion, 2,033 for ten billion (3.16).
The aggregate tier of crowd-simulation.md counts them at no per-frame cost.

### 3.2 Drum 1

```
 END VIEW (looking aft), to scale: 1 character = about 25 m

                    . - ~ ~ ~ - .
               .'   drum floor   '.        floor radius 250 m (1.00 g)
             /    (homes, farms)    \      spin: 0.198 rad/s = 1.89 rpm, a turn in 31.7 s
            |                        |     rim speed 49.5 m/s
            |       ( SPINE )        |     spine 60 m across, non-rotating, on bearings
            |       sunline ->       |     the sunline: the spine's light strip, 220 m above
             \                      /      every point of the floor
               '.                .'        air: 3.93 x 10^8 m3 (the whole drum)
                    ' - ~ ~ ~ - '
```

- **Numbers** (computed from the decided 250 m x 2 km): floor area 3.14 km2 (776 acres),
  circumference 1,571 m. The air of the whole drum is 393 million m3, so one home's leak or one
  fire is a small change to the ship's air (a buffer the per-home model in
  [ship-life-support.md](ship-life-support.md) does not yet have).
- **With the underside (proposed 2026-12-15, [home-grid.md](home-grid.md) section 7):** the floor
  stays at 250 m and 1.00 g, and a 20 m band below it (a 5 m deck, a 13 m clear underside, a 2 m
  floor zone) puts the hull at 270 m. The hull's wall goes from 17.5 to 22.7 cm, and the drum holds
  65 million m3 more air, 17% more (derived in the underside scan).
- **Spoke lifts** run down the end caps, rim to axis 250 m: 100 s at 2.5 m/s, with about 0.1 g of
  sideways Coriolis push at that speed (ship-homes-and-logistics.md section 2.6). Full realism
  rides it; simplified mode fades through it.
- **During a manoeuvre the floor leans**: 1.15 degrees at the routine 0.02 g, 2.86 degrees at the
  0.05 g cap, only while the thrusters push; the cruise is a jump with no thrust (decided
  2026-11-07). What that feels like, and why no floor needs to move, is 3.14.
- **Spin stability**: Drum 1 is 8 radii long, and a cylinder flying free spins stably only up to
  1.3 radii (325 m here; Kalpana One, a 250 m radius settlement, was cut to 325 m for this reason;
  [2026-11-07-drum-limits.md](../reference/findings/2026-11-07-drum-limits.md)). Held on its
  bearings around the spine, with the ship actively damped, it can still work; or its 2 km can be
  built as a row of short drums, each one ring of two sectors (3.15). Question 1b.
- **The sunline** (accepted 2026-11-06: "I look forward to seeing it.") lights the whole floor
  from the axis on one shared day: daylight bright enough at the eye by day, dim evenings, dark
  nights (the light rules of 3.13).
- **A flat home does not fit a 250 m floor.** A 55 m wide homestead built flat on the curve
  stands 1.51 m off the floor at its edges and its floor leans 6.3 degrees there against local
  gravity (computed). So homes are not placed flat on the drum: their designs stay authored flat in
  their own metres and are ROLLED with the drum, walls radial, floors following the curve (rung
  2). That is the same "one generator, a curvature parameter" idea habitat-generation.md:77-86
  proposes.

### 3.3 The spine, the bow and the stern

The spine does not rotate, so its only gravity is a manoeuvre's push, and the cruise is a jump
with no thrust (decided 2026-11-07): the spine is weightless nearly all the time (3.14). Its decks
are discs across the axis, stacked like a skyscraper lying along the axis, with handholds and
magnetic boots. Weightlessness is right for what habitat-generation.md:56-60 says a spine is for
(moving mass, big structures, docking), and wrong for daily life, so nobody lives there
(ship-homes-and-logistics.md section 2.8, Proposal). This changes the premise of the 2026-09-15
decision that the spine has gravity ("the most common state of the fleet is going to be in the
perpetually forward motion"): steady motion and the jump give no weight (3.14).

**Drum 1's spine segment** (Proposal), fore to aft:

| Segment (axial m) | What | Why there |
|---|---|---|
| 0 to 150 | Fore hub: the spoke lifts' tops, the passenger rail station | the lifts meet the axis at the end cap |
| 150 to 900 | Storage and the cargo tunnels (freight rail along the axis) | goods physically moved (decided); low gravity eases handling |
| 900 to 1,500 | Industry: fabrication, the factory district, machine shops | the noise rule: as far as possible from the fore landing's homes, isolated from the drum by the bearing |
| 1,500 to 1,850 | **Drum engineering**: a reactor pair of the game's class (two KLT-40S class, 60 MW net, closed-loop-test.md:64-66), switchgear, the air plant, water recovery, waste processing | near the aft end cap's utility risers; one pair feeds about 5,560 people at 10.8 kW each (computed) |
| 1,850 to 2,000 | Aft hub: freight lifts down to the Aft Landing, utility risers | |

**The bow** (Proposal): Hangar Bay 1 (today's district is 50 x 12 x 40 m; it becomes a walkable
zone with big doors, parking spots for craft and a launch lane, as [mothership-superstructure.md](mothership-superstructure.md)
M5 describes), more bays as arrivals grow (game-setting-and-intro.md:811), mech bays beside them,
the Arrivals hall with the receptionist's desk, freight intake and customs, and the drone bay
(drone-mining.md section 8). The transports dock here because docking "does not fight a rotating
frame" (habitat-generation.md:56-60). The manoeuvring thrusters that pull the ship sit here too
(3.16: a long spine is pulled, never pushed).

**The stern** (Proposal): the main radiators, the reactors that charge the jump, and attitude
thrusters. Radiators matter at this scale: 67 m2 of fin per person (closed-loop-test.md:84), about
0.34 km2 for 5,000 people, mounted on the non-rotating spine outside the drums.

### 3.4 Drum 1's floor, cut into sectors

Since 2026-11-07 the drum floor is cut into **sectors of 500** (3.15), each a self-contained
community with its own homes, mess halls, civic hall, workshops and farms. On Drum 1 a sector is a
half ring, 785 m around by 263 m along, so two sectors fill one ring of the drum. The drum's own
places (the Fore Landing, the greenbelt the sectors share, the Aft Landing) sit between the rings.

```
 DRUM 1'S FLOOR, UNROLLED (to scale: 1 character = about 33 m around, 50 m along)
 around (s) ->  0 ......................... 785 ......................... 1571 (= 0 again)
 along (a)
   0 +-----L1--------------------------L2-------------------------L3--------------L4-+
     | FORE LANDING: spoke-lift feet L1-L4, Arrivals foot (L1), General Services,    |
 120 | the Concourse (market, food hall, fleet board, memorial), rail station        |
     +---------------------------------------+---------------------------------------+
     | SECTOR 1 (rung 1 builds its N1)       | SECTOR 2                              |
 383 | three neighbourhoods, a civic hall,   | the same template                     |
     +---------------------------------------+---------------------------------------+
     | SECTOR 3                              | SECTOR 4                              |
 646 +---------------------------------------+---------------------------------------+
     | SECTOR 5                              | SECTOR 6                              |
 909 +-------------------------------------------------------------------------------+
     | GREENBELT shared by the drum's districts: park, the lake (water store and     |
1000 | thermal mass), orchards, the arena field, the mid-drum rail station           |
     +---------------------------------------+---------------------------------------+
     | SECTORS 7 to 12, three more rings of two (1,000 to 1,789)                     |
1789 +-------------------------------------------------------------------------------+
     | spare: a 13th ring, or the drum's district places (hospital, large market)   |
1880 +-------------------------------------------------------------------------------+
     | AFT LANDING: freight lifts, depot, food processing, recycling and compost,    |
2000 | the utility risers (the drum floor's noisiest band)                           |
     +-------------------------------------------------------------------------------+
```

| Band (a, m) | Area | Use | Rules it serves |
|---|---|---|---|
| 0 to 120 | 0.19 km2 | Fore Landing: Arrivals foot, General Services, Medical Bay, the Concourse | game-setting-and-intro.md:730-732 (General Services beside the Medical Bay and near Arrivals); mothership-superstructure.md M3 (the civic heart) |
| 120 to 909 | 1.24 km2 | Rings 1 to 3: sectors 1 to 6 (3,000 people) | each sector self-contained (3.15) |
| 909 to 1,000 | 0.14 km2 | Greenbelt and the drum's district places | at least 10% parks (Perry, section 2.5); every district of 1,500 shares larger places (the community-size finding) |
| 1,000 to 1,789 | 1.24 km2 | Rings 4 to 6: sectors 7 to 12 (3,000 people) | |
| 1,789 to 1,880 | 0.14 km2 | a spare ring's width, or the drum's district places | |
| 1,880 to 2,000 | 0.19 km2 | Aft Landing | freight and noise kept from homes (section 2.8) |

Laid out like this Drum 1 holds **12 sectors, 6,000 people**, with room for the places the drum
shares; the space program's area bound is about 15 (7,781 people) if the shared places pack
tighter. All Proposal. The bands are rows of a data file (section 4), not code. If Drum 1 is built
as a row of short drums (question 1b), each ring above is one drum of 263 m plus its end walls,
and the landings move into the end caps.

### 3.5 Neighbourhoods

A neighbourhood is about 167 people (a third of a sector; the research's layer of about 150 that
works together, split rather than grown past about 200) around one NODE. On Drum 1 its cell is
about 262 m around by 263 m along, a third of its sector's half ring (3.15); rung 1's N1 keeps the
393 m by 300 m cell below until rung 3 re-cuts it (Proposal):

- **The node, the neighbourhood commons:** a mess hall with its serving counter and food store, a
  recreation room, washrooms, a garden court (the commons garden in its own glass-roofed room), a
  market row, parcel lockers on the freight side, a clinic room and a Library room as those
  systems arrive (ship-homes-and-logistics.md section 2.5's node list).
- **Walking:** the farthest door is 345 m from the node along the streets in rung 1's N1 (4.1
  minutes at 1.4 m/s), inside the 5-minute rule for a home without a kitchen, which is a test
  (`every_home_reaches_a_mess_hall_in_time`; a home that cooks has 13 minutes since 2026-12-23).
- **Size:** about 167 people, three to a sector of 500 (decided 2026-11-07, sized by
  [2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md); it replaces
  the unsourced "150 to 500" of mothership-superstructure.md, 2026-07-01).
- **Streets** are paved strips of the ground; homes face them; freight lanes run behind homes and
  never share passenger paths (planning rule, section 2.9 of ship-homes-and-logistics.md).

**Capacity of Drum 1** is the space program's (3.12): about 7,800 people at the default mix (8%
homesteaders), about 11,500 with no homesteads (then the bow's parking spots for private craft are
the limit), about 1,200 if everyone homesteads. The bands above are one way to lay that out; the
program says how much of each band's area the population needs. (2026-12-15: the 1,200 is for the
old 55 x 89 m acre. On the grid of one-person 21 x 34 m cells, [home-grid.md](home-grid.md)
section 8, the two home bands hold about 2,816 homesteaders, derived.)

The mix is a per-drum setting in data (`data/ship/space_program.toml`, the `share` of each home
kind; ship-homes-and-logistics.md section 2.7). Food land and power set the dense ceiling: the
farms take 122.2 m2 a person fed (the comfortable garden, 3.10), and 10.8 kW a person
(closed-loop-test.md) means one 60 MW reactor pair for each 5,560 people, plus a spare pair.

### 3.6 How a player's home sits in it

- **The plot is the acre** "or whatever it is for that specific ship design" (decided
  2026-09-19). Plot kinds are the home kinds (decided 2026-10-03): Cabin (3.15 x 2.5 m inside a
  block), Apartment (37 to 70 m2 in a block around a common house), Townhouse, House,
  Smallholding, Homestead (55 x 89 m, the default start), Farm. Each kind is a row of
  data/homes/starts.ron with its shipped design; Cabin and Homestead are offered today.
- **One level for homes, one homestead per plot** (decided 2026-11-06, section 1.1; homes 1 to 3
  storeys and the drum floor as topside, decided 2026-12-14, section 1.6): homes stand
  on the drum floor; homesteads are never stacked one above another; a home may have storeys of
  its own (the homestead's upper floor, 2026-10-20); apartments and other tight-packed homes may
  be multi-storey buildings around an atrium (the block below). Cabin blocks may stack too (the
  space program counts them at two storeys).
- **No overlap, build only inside your own plot** (decided 2026-10-03): `validate()` and
  `may_build` already enforce both.
- **Every plot stands on the ground.** A plot is a box ON the drum floor's ground layer, never
  floating in a gap. Its door opens onto a street of the ground; the corridor tubes of today exist
  only where a building joins another building (a cabin's door into its block's hall).
- **Plots turn** (quarter turns, rung 3) so a street can have homes on both sides; until then all
  homestead doors face spinward (+s), as today they all face east.
- **Tiered starts** (decided 2026-10-03): the Homestead grows its own food on its acre; the Cabin
  eats crew meals at the node's mess hall; the Apartment (when built) shares a common house.
- **Unclaimed plots are lived in.** The ship is "a giant flying lived in city" (decided): every
  plot no player holds is an NPC household's, drawn as its kind's shipped design (built since
  increment 2), lit at night and furnished once the cosmetic tier carries lights and furniture
  (the-mothership.md: cosmetic crew are welcome first). Proposal.

**The atrium apartment block** (set aside 2026-12-15, section 1.7: "Let's avoid the apartment block
for now"; kept here for when it comes back. The operator, 2026-11-06: "I wouldn't mind apartments and other
tight packed arrangements being multiple stories. That way we could have like an atrium with trees
and a common gathering area."). A template in data, `data/ship/blocks/apartment_atrium.toml`,
which the space program reads and checks (`node scripts/space-program.js --block`) and rung 3's
generator turns into a design file. Proposal throughout:

```
 ONE RESIDENTIAL STOREY, to scale (1 character = about 2 m)
     +--------------------+
     | U  U  U  CORE U  U |   outer 40 x 40 m; homes 8 m deep, a window on the street side
     | U +------------+ U |   and one on the gallery (dual aspect)
     | U | gallery    | U |   gallery 2 m wide, open to the atrium: every front door
     | U |  ATRIUM    | U |   atrium 20 x 20 m: four trees, the common gathering area,
     | U |  trees     | U |   a glazed roof, the sunline overhead
     | U +------------+ U |
     | U  U  CORE  U  U U |   two cores at opposite corners, a lift and a stair each
     +--------------------+
```

| Part | The template | Why |
|---|---|---|
| Storeys | 4: the ground floor is the common house and the block's services; storeys 2 to 4 are homes; 3.2 m each | the top floor feels 0.96 g on a 250 m drum (computed), within 4% of the street's 1 g |
| Homes | each residential storey: 4 one-person (37 m2), 8 two-person (50 m2), 4 four-person two-bedroom corners (70 m2), the Nationally Described Space Standard's sizes | 48 homes for up to 108 people: the cohousing band of 20 to 50 homes (ship-homes-and-logistics.md section 1.2) |
| Fit | a storey's ring (1,200 m2) minus the gallery (176) and the cores (70) leaves 954 m2; the homes take 828; 126 m2 for walls and services | checked by the script |
| The atrium | 20 x 20 m, planted, with the gathering area (120 m2), seating and four trees; glazed, open to the sunline | every home faces it, so every home has trees in view (3-30-300, 3.13); the sunline reaches the atrium floor from straight overhead |
| Common house | 420 m2 on the ground floor: kitchen, dining room, laundry, workshop, children's room, guest room; with the lobby and parcel room, the plant room, residents' stores and a corner room (cafe, clinic room or shop) | inside the 186 to 743 m2 band of real common houses |
| Lifts and stairs | two cores, each with a lift to every storey and a stair; the farthest door 30 m from a stair along the gallery (Proposal) | every home step-free (WHO, 3.13); two stairs so no single blocked stair cuts a storey off |
| Quiet | bedrooms on the atrium side, away from the street; walls and floors between homes at least 45 dB (England's minimum for new flats) | the noise rules of 3.13 |
| The plot | 50 x 50 m (5 m around the walls for the forecourt, planting and parcel lockers) | 23.1 m2 of drum floor per resident, against about 2,600 for a homesteader (computed) |

### 3.7 Where a new player arrives

```
 THE ARRIVAL PATH (Proposal; the 2026-11-02 brief in order)

 gateway --transport (12+ seats, cargo)--> HANGAR BAY 1 (bow) --walk--> ARRIVALS HALL
                                             cargo unloaded,             the receptionist's desk:
                                             other craft parked          welcome, your bedroom, where
                                                                         you live (Cabin / Homestead
                                                                         / ...), death mode, where you
                                                                         wake, privacy, "Go home"
                                                                              |
                                                     arrival lift down the fore end cap (100 s)
                                                                              |
 never checked in? <-- GENERAL SERVICES (barracks, public respawner,  <-- FORE LANDING
                       medbay) beside the lift foot                         | the Concourse
                                                                            | the axial rail or
                                                                            v a walk
                                                                      YOUR HOME (N1: 4 minutes)
```

- **The transport** is a design file built with the construction tools (game-setting-and-intro.md:645-647),
  12 seats to start (data/ship/arrivals.ron, proposed there).
- **The desk** is a site for the relay's crew; the conversation is a panel on each player's own
  screen, so nobody queues (game-setting-and-intro.md:687-690).
- **Respawn** (the 2026-11-02 brief): at your home, or where you choose, or at General Services if
  you never checked in. Respawn places are DATA rows (a home's pod, a block's shared pod, the
  public respawner, a friend's with a permit), per game-setting-and-intro.md:747-760; how a body
  comes back is respawn-and-revival.md's.
- **Until rung 4 builds this**, a new player starts at their front door as today, and a guest at
  N1's commons.

### 3.8 Life support, power, engineering, the drive, and the hum

- **Sector engineering** sits in the spine's aft segment (3.3); its utility risers come down the
  aft end cap to the Aft Landing; the farms beside it are the biological half of life support
  (the crops make 0.62 to 0.76 kg of oxygen a person a day, closed-loop-test.md:85).
- **Homes keep their own loops** (ship-life-support.md models each home's air and water), drawing
  on the ship when short, as the Station-supplied mode does today; the ship's own supply,
  ledger and meter replace the household battery that powers the Commons' machines today (audit
  section 2.1). Fleet supply stays unlimited in early development (decided 2026-10-04).
- **The hum.** The operator, 2026-11-06: "I was also thinking we could incorporate a subtle brown
  noise that acts like the hum of the engines and the resonance of everything?"
  ([music.md](music.md):37-38). The music design makes hum sources data,
  `data/audio/hum_sources.ron` (kind, position in ship metres, strength, colour), each falling
  with distance and with every room boundary crossed, and places its first drive source at
  today's stern because "The ship has no engine space yet" (music.md:333-339). This plan gives
  those rows their places: the reactor pair, pumps and air plant of each sector's engineering
  segment (3.3), the farms' lamp power plant, the stern's drive. Proposal: the same rows feed the
  sleep-disturbance planning rule mothership-superstructure.md proposed on 2026-07-01 (one source
  list, two readers), and a zone type may carry a default source so every built engine room
  hums without a hand-placed row. On the drum floor the hum is loudest at the Aft Landing
  (structure-borne through the aft end cap) and quietest at the fore homes. Today the ambient
  bed is one non-spatial loop (data/sounds.toml, `[ambient.space_station]`, `spatial = false`).
- **The noise buffer** between homes and industry (open question 14 of
  ship-homes-and-logistics.md) is now a rule computed from the same source rows, not a fixed
  distance: every bedroom's facade under 40 dB at night from all sources together (3.13). This
  plan still puts every loud source in the spine or at the Aft Landing, so most homes pass by
  distance alone. **The hum has two readers with two falloffs**: the music's audible falloff
  (about 6 dB a room boundary, music.md) so the player hears it, and the health rule's real wall
  attenuation (45 dB for a machine room's walls) for the crew who live with it.

### 3.9 Hangars, vehicle bays, industry, storage, cargo

| Place | Where | Notes |
|---|---|---|
| Hangar Bay 1 and further bays | bow | transports, private craft (decided: "hangar where all the private spaceships are stored"), mission groups gather at a waiting transport (decided 2026-10-03) |
| Mech bays | bow, beside the hangars | work stands with port hookups (mothership-superstructure.md) |
| Vehicle bays | inside homes (the homestead's 35 x 22 m bay exists) and at the landings | ground vehicles drive the drum floor's streets |
| Industry, storage, cargo tunnels | spine | the freight rail runs the spine's length, freight lifts at both hubs |
| Freight depots | Fore and Aft Landings | parcel lockers at every node (ship-homes-and-logistics.md section 5) |

### 3.10 Medical, school, markets, mess halls, gardens, farms, sport

| Place | Where |
|---|---|
| Medical Bay and General Services | Fore Landing (3.7) |
| Clinic and Library rooms | each node, as those systems arrive |
| School and Library hall | greenbelt |
| The Concourse (the market, a food hall, the fleet projects board, the memorial) | Fore Landing |
| Market rows | each node |
| Mess halls | each node (the 5-minute rule) and the Concourse's food hall |
| Gardens | each node's garden court; each homestead's own; the greenbelt's orchards. **The garden's goal** (the operator, 2026-11-06): "Our goal is a minimalist survival garden that provides all the nutrients it possibly can." Designed in [survival-garden.md](survival-garden.md); every new homesteader starts with its comfortable garden (decided 2026-11-07: "The comfortable one."), which fits the homestead's greenhouse (the space program checks it) |
| The ship's farms | each sector's farm band (3.15); 122.2 m2 of growing floor for each person they feed, the comfortable garden's own figure (3.12), on one level (decided 2026-11-07) |
| The Arena and the Armory | greenbelt (the field) and the bow (target ranges): sport by consent (decided 2026-11-03). The Arena is a simulation, so any weapon can be used in it and none touches the ship (decided 2026-12-22, [ship-life-support.md](ship-life-support.md) 13.7) |

*Since 2026-12-20* (1.20, a proposal): the table above is Drum 1's. On the steel ship each ring
has a neighbourhood commons, with its mess hall, for about every 78 homes, and one town centre at
its middle with the clinic, the library, the hall, the sports hall and a mall
([home-grid.md](home-grid.md) section 11).

### 3.11 Transit

| Mode | Route | Numbers |
|---|---|---|
| Walking | streets on the ground | 1.4 m/s design; the game walks at 5 m/s |
| Axial rail on the drum floor | Fore Landing, greenbelt, Aft Landing | 2 km in 3.4 to 4.8 minutes at 25 to 35 km/h (section 2.6 of ship-homes-and-logistics.md) |
| Spoke lifts | 4 down each end cap | 100 s rim to axis at 2.5 m/s; every lift step-free, with a stair beside it (3.13) |
| Spine passenger rail | along the spine, bow to stern | between sectors |
| Spine freight rail | along the spine | goods only (planning rule) |
| Small craft | bow hangars | between motherships and out to nearby bodies (they jump, decided 2026-11-03; since 2026-11-07 the motherships cross between stars by a jump too, 3.14) |

The resilience rule of docs/game/ship_zoning_transit.md:77-110 stands: every critical place has a
fast route and a slow one, and no single lift or line failure isolates a district (the stairs in
each end cap are the slow route).

*Since 2026-12-20* (1.20, a proposal): the table above is Drum 1's. On the steel ship the trams
run on the underside, 21 along lines a ring and one round line, and the way to the other ring is
through the still hub ([home-grid.md](home-grid.md) section 12).

### 3.12 The space program: how the ship's size is measured

His question (1.1): "How do we end up measuring the total size of the ship? Do we need to plot the
size for each home, hangar, engineering bay, industrial zone, reactor room, bridge, storage areas,
transportation like railways and elevetors, etc?"

**The answer: each KIND of space, once, as a row; never each instance.** This is how architects
size a building (a "space program": the list of every kind of room with its area) and how NASA's
1975 summer study sized a 10,000-person settlement (NASA SP-413, Table 3-2: every space use with
its area per person, its storeys and its height). A row gives an area per person, or an area per
unit and how many people one unit serves; the population multiplies; circulation and structure
are added where a figure is a bare room; the rows add up by zone (the drum floor, the spine's
decks, the bow's decks); and the room Drum 1 offers is the check. The layout then places the
instances (sector and neighbourhood templates, rung 3), and the planning tests check the layout
against the same rows. Change a number and the ship changes.

- **The program**: [data/ship/space_program.toml](../../data/ship/space_program.toml), each row
  naming its source. **The sources**, quoted and dated:
  [2026-11-06-space-program-sources.md](../reference/findings/2026-11-06-space-program-sources.md),
  [2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md) (the sector),
  [2026-11-07-drum-limits.md](../reference/findings/2026-11-07-drum-limits.md) (the scale study).
- **The tool**: `node scripts/space-program.js 1000` (the totals for 1,000 people and whether
  Drum 1 holds them), `--mix homestead=0.05,cabin=0.25,apartment=0.70`, `--farm-levels 2`,
  `--rows` (every row), `--sector` (the 500-person sector, 3.15), `--scale` (1 and 10 billion,
  3.16), `--block` (the apartment block), `--sources`. Its tests are in `just rig-tests`.

| Group | The rows (m2 a person unless noted) | Zone | Source |
|---|---|---|---|
| Homes | a homestead plot of 4,895 m2 plus 31.5% for its street and gap, for 2.5 people; a cabin of 7.5 m2 plus 2 m2 of shared rooms, with circulation and structure, on 2 storeys; an apartment from the block template (23.1 m2 of floor a resident) | drum | the home kinds (ship-homes-and-logistics.md 1.2), the block template |
| Community | shops 2.3 (2 storeys), offices 1 (3), schools 1 (3), hospital 0.6 (2 storeys, at least 300 m2; modern area a bed, 2026-11-13), assembly halls 1.5, recreation 1, public open space 10 (at least 0.5 ha a neighbourhood), workshops 4 (2), streets and paths 12, the rest 2.9 (3) | drum | NASA SP-413, Table 3-2 |
| Neighbourhoods and landings | a commons for each 167 people (1,870 m2, today's Commons; three to a sector), General Services for each 2,500, 3 rail stations and 8 spoke lifts a drum | drum, end caps | the ship file, the community-size finding, Proposal |
| The ship's farms, for everyone whose home does not feed them | growing floor 122.2 (the comfortable garden with its paths) on one level under the sunline, `[farms] levels` allowing two or more; animals 5, processing 4, drying 8, on 3 levels | drum | survival-garden.md (comfort tier), SP-413 |
| Life support and power | water and waste 4, electrical 0.1, communications 0.05, the air plant 0.3 (at least 500 m2), a reactor pair (4,000 m2) for each 5,560 people plus a spare pair, a control room a drum | spine | SP-413, closed-loop-test.md, Proposal |
| Storage, industry, freight | storage 5, heavy industry 6, freight rail and tunnels 1 | spine | SP-413, Proposal |
| The bow | the bridge 800 m2 and the Arrivals hall 1,500 m2 once; a bay for each transport class, sized from a real craft and a real clearance: shuttle (S-92 class) 1,140 m2 for each 2,000 people, ferry (ATR 72 class) 1,520 m2 for each 5,000, freighter (C-130 class) 3,290 m2 and heavy lift (one 100-tonne-plus vehicle) 5,950 m2 of deck for each 10,000, at least one of each; a parking spot for a private craft (200 m2, a four-seat R44's size with its clearance) for each 20, a mech bay (600 m2) for each 2,000, a drone bay (300 m2) for each 500 | bow | [the sizes research](../reference/research/2026-11-13-mothership-sizes/README.md) section 2; the counts Proposal |
| Outside the hull | radiator fin 67 | exterior | closed-loop-test.md |
| Allowances | circulation x 1.4 and structure + 10% on rooms given bare | | GSA 2012 (1.4 to 1.6), Proposal |

**The room Drum 1 offers** (computed): the drum floor, 2 pi x 250 m x 2,000 m = 3.14 km2; the
spine segment's 340 decks of 2,827 m2 at 80% usable = 0.769 km2; the bow's 20 decks of 11,310 m2
at 70% usable = 0.158 km2.

**Results at the default mix** (8% of residents homesteaders, 22% in cabins, 70% in apartment
blocks; Proposal), from `node scripts/space-program.js` (2026-11-07, with the ship's farms growing
the comfortable garden; until then they used NASA's 65.29 m2 and Drum 1 held 9,437):

| People | Drum floor | Spine decks | Bow decks | Floor a person | Drum 1 |
|---|---|---|---|---|---|
| 100 | 0.053 km2 (2%) | 0.011 km2 (1%) | 0.017 km2 (10%) | 798 m2 | holds them |
| 500 (one sector) | 0.206 km2 (7%) | 0.017 km2 (2%) | 0.021 km2 (13%) | 488 m2 | holds them |
| 1,000 | 0.407 km2 (13%) | 0.025 km2 (3%) | 0.026 km2 (16%) | 458 m2 | holds them |
| 10,000 | 4.03 km2 (128%) | 0.179 km2 (23%) | 0.130 km2 (82%) | 434 m2 | **does not**: two drums |

(The bow column changed on 2026-11-13, when the bays were sized from defined transport classes and
the parking spot from a real craft; the drum floor did not move.)

The most Drum 1 holds: **7,781** at the default mix (about 15 sectors); 9,031 with the farms on two
levels; 11,500 with no homesteads (then the bow is full, of parking spots for private craft); 1,187
if everyone homesteads. At 10,000 people it holds them with at most 4% homesteaders.

What the numbers say (computed from the program):

- **Homesteads are the ship's hungriest use of floor**: about 2,600 m2 of drum per homesteader (the
  plot, its street and its own food) against about 130 to 150 m2 for a cabin or apartment
  resident's home plus their share of the farms (both before the streets, parks and civic places
  everyone shares, about 36 m2 a person). At 7,781 people the 8% who homestead take 51% of the drum.
- **The farms come next**: 1.18 km2 for the 9,200 people they feed at 10,000. A second level under
  lamps frees 0.56 km2 (the lever when the floor runs short, at a cost in power; the operator's
  "allow for two or more").
- **Small populations pay for minimums**: a hospital, a hangar bay and a bridge for 100 people
  make 798 m2 a person; at scale it settles near 435.
- **The spine has room to spare** (23% at 10,000): industry and storage can grow.
- **The bow is the limit of a dense drum**, because of one private craft's parking spot for every
  20 people (question 15).
- **Against NASA's settlement**: SP-413 planned 67 m2 of projected area a person at about 15,000
  people a km2; Drum 1 at the default mix gives about 400 m2 of drum a person, about 2,500 people a
  km2, because homesteads, one-level sunlit farms and a garden that meets every nutrient are
  generous choices.

### 3.13 Crew health: the rules a layout is checked against

The operator, 2026-11-06: "We want to maximize crewmember health." So every rule below takes the
strictest health-based value where sources differ (the finding's judgement, labelled there). The
sources are quoted and dated in
[2026-11-06-noise-and-sleep.md](../reference/findings/2026-11-06-noise-and-sleep.md) (F numbers
below). Each rule is a check over the layout's data; the last column says which rung builds it.

| Rule | The value | Source | Checked in |
|---|---|---|---|
| Night noise outside every home | at most **40 dB Lnight** at the facade, all ship sources together, over the sunline's 8-hour night; never the 55 dB interim target | F4 | rung 5, the noise rule over the source rows |
| Inside bedrooms at night | at most **30 dB LAeq** over the night; no event above **45 dB LAmax**, and none more than 10 dB above the background | F3, F5 | rung 5 |
| Low-frequency sound (the hum, fans, pumps) | 5 dB below the bedroom values (Proposal: the WHO says "a still lower guideline value" without a number) | F3 | rung 5 |
| Inside homes by day | at most 35 dB LAeq over 16 hours | F3 | rung 5 |
| Streets, parks, gardens by day | at most 50 dB LAeq over 16 hours | F3 | rung 5 |
| Between homes | walls and floors at least 45 dB airborne insulation (DnT,w + Ctr), floors at most 62 dB impact | F7 | the home and block designs (the template carries it) |
| A home's shell | counted as 25 dB (a closed window); a better wall is a design choice, never assumed | F2 | constant in data |
| Workplaces in the spine | continuous noise within NC-50; never above 85 dBA | F5 | rung 5 |
| Daylight | at least **250 lux melanopic EDI at the eye** in homes, schools and workplaces during the sunline's day | F8 | rung 2, the sunline and windows |
| Evening | at most **10 lux** melanopic EDI from 3 hours before bedtime: the sunline dims, street lights are shielded and warm | F8 | rung 2 |
| Night | at most **1 lux** in sleeping rooms | F8 | rung 2 |
| One shared day | a day and a night in every home (NASA's 1975 criterion); farms may run their own light in enclosed fields | F9 | rung 2 |
| Green space | public green space of at least 0.5 ha, 1 ha preferred, within **300 m** in a straight line of every home | F10, F11 | rung 3, the planning tests |
| Trees | at least 3 trees in view from every home; at least 30% tree canopy in every neighbourhood | F11 | rung 3 |
| Open space in all | at least 10 m2 a person | F12 | the space program (built) |
| Walking | a mess hall within 5 minutes (a test since increment 6); every daily need within 15 minutes | ship-homes-and-logistics.md 2.9 | rung 3 |
| Air | homes never share an air zone with industry or the reactors (the bearing's seals separate the drum's air from the spine's); every home's zone within the WHO's 2021 levels (PM2.5 5 µg/m3 a year, 15 a day; NO2 10 a year, 25 a day; and the rest) and carbon dioxide below 0.4 kPa | F15, F16 | rung 5, the zones and the life support model |
| Crowding | no household above its home's design occupancy; occupancy set by bedrooms (at most two a bedroom, by the bedroom standards the WHO lists) | F13 | the block template (built); NPC households in the crowd tiers (rung 9) |
| Access | every home step-free; a lift to every storey of every multi-storey building, with a stair beside it | F14 | the block template (built) |
| Warmth | homes kept warm enough (the WHO's 18 °C for cold seasons as the floor) | F14 | ship-life-support.md's model |

Not yet a rule: **how fast the drum may spin**. NASA's 1975 study set "≤1 rpm" (its Table 3-3);
Drum 1 spins at 1.89 rpm (its size decided on 2026-09-15; habitat-generation.md notes the spin is under "the ~2 rpm Coriolis comfort limit"); the bulk drums of 3.16 spin at 0.95 rpm, inside NASA's figure.
The later research on adapting to rotation has not been read; it is the next finding for crew
health, and the size stays decided meanwhile.

**How far is far enough** (Proposal, the standard free-field estimate over a hard floor): a source
of sound power Lw, at distance r metres, through boundaries that each take off A dB, gives
Lp = Lw - 20 log10(r) - 8 - (sum of A) at a facade. For the 40 dB night target:

| The source | Distance it needs (computed) |
|---|---|
| A 100 dB(A) machine standing in the open | 398 m |
| A 90 dB(A) machine standing in the open | 126 m |
| The same 100 dB(A) machine in a room with 45 dB walls | 2.2 m |

So enclosure beats distance: the rule is computed per bedroom from the source rows, every loud
machine stands in a room whose walls take off at least 45 dB, and the loudest stay in the spine
behind the bearing. Sound carried by the ship's frame itself (the operator's 2026-07-01 "the noise
comes through the steel frame") has no sourced figure yet (the finding's open questions): every
machine row carries a vibration mount, and the bearing between drum and spine is the break.

**The hum's two readers**: the brown-noise ship hum (music.md) is an audio effect the player hears
at the player's own volume, and a low-frequency sound the simulated crew lives with. Only the
second counts against these rules, at the low-frequency values.

### 3.14 The cruise is a jump; thrust only to manoeuvre; how the floors take the lean

His question, 2026-11-06: "So this means while on the ship we'd be in 5% earth gravity?" **No**
(answered then: the spin gives 1 g on the drum floor, and thrust only leans it). His answer,
2026-11-07: "We can introduce some sort of mechanic that requires no thrusting. Like a teleportation
tech requires no thrusting." **Decided: the motherships cross between the stars by a jump, with no
thrust while travelling.** **Decided 2026-12-22: the disc makes the jump and tows the rings, in
several hops with stops between the stars** (1.23).

**Why a jump, in real physics.** Steady motion gives no weight at all (Newton's first law); only a
change of speed does. Burning all the time at 0.05 g reaches 5.2% of light speed in a year and 47%
in ten, and any drive that throws propellant must then start about 5.6 times as heavy as it ends
for one year and about 30 million times for ten (with an assumed exhaust speed of 3% of light, the
rocket equation; computed in this plan's 2026-11-06 pass). Burn, coast, burn takes about 88 years
to Alpha Centauri. So a fleet that moves between stars within a lifetime needs a fiction either
way, and the jump is the one the game already has for small craft.

**The jump, as the game plays it (a game fiction, said so in the game's words, like the link in
game-setting-and-intro.md 2.5):**

- The jump drive is charged from the reactors over hours, again at every stop between two hops (1.23;
  the charge time, the reach and the energy are data rows, Proposal: `data/fleet/drive.ron`, beside
  the fleet's upgrade lines of game-setting-and-intro.md 3.4, where "Cruise speed" becomes the motherships' jump reach).
- During the jump nothing pushes: the drum floor is a plain 1 g straight down and the spine is
  weightless. The ship arrives "moving with whatever it jumped to" (game-setting-and-intro.md 3.1),
  so no burn is needed to stop.
- **Real thrust is for manoeuvring only**: docking, station-keeping beside a body, turning, small
  course changes. Thrusters at the bow pull the ship along its axis (3.16: a long spine is pulled,
  never pushed), and small attitude thrusters turn it.
- **This changes two earlier decisions**, which the plan records rather than hides: the 2026-11-03
  "small craft jump, the motherships never do" (game-setting-and-intro.md 10.1; he confirmed the
  change on 2026-12-22, question 10b), and the premise of the 2026-09-15 decision that the spine has
  gravity, since a jumping ship's spine is weightless (3.3).

**What you feel during a manoeuvre.** The push adds along the axis, at right angles to the spin's
pull, so "down" leans toward the stern by arctan(a/g) and the total is a hair above 1 g:

| Manoeuvre | Lean | The floor, compared with floors people walk | A 10 m pool laid along the axis | In the spine (a 70 kg person) |
|---|---|---|---|---|
| Routine, 0.02 g | 1.15 degrees (1 in 50) | flatter than the 1 in 48 cross slope the ADA allows on any walkway | 0.2 m deeper at its stern end | weighs 1.4 kg |
| The cap, 0.05 g | 2.86 degrees (1 in 20) | exactly the steepest walking surface the ADA does not call a ramp; a ramp may be 1 in 12 | 0.5 m deeper | weighs 3.5 kg |

(The ADA's 2010 Standards, sections 403.3 and 405.2, quoted in
[2026-11-07-drum-limits.md](../reference/findings/2026-11-07-drum-limits.md), F8.) An emergency that
would need more than 0.05 g is a jump instead, so no burn ever exceeds the cap.

*Since 2026-12-18 (3.22.5, Proposal):* at the masses of the trains no drive reaches these pushes.
Drum 1 alone at 0.02 g would need 321 TW of electric drive, a 10-ring train 27,900 TW, against the
world's 3.5 TW of electricity. Real pushes are what the fleet's power allows: about a third of a
millionth of g for a 10-ring train on the yard's 0.79 TW, a lean of 0.00002 degrees. The table above
gives the caps the floors are built to, never a push.

**His drum question**: "I'm wondering how we'd design a drum design that has subsections that are
able to adjust to either one or two axis. Gyroscopes start add a lot of excess structure."

First, **one axis is always enough.** The lean is along the ship's axis whenever the push is along
the axis. A sideways push on a spinning drum would turn with the spin, so in the drum's own frame
the floor would rock back and forth once a turn (every 31.7 s at 1.89 rpm): no slow mechanism can
follow that, and it would feel like a boat in a swell. So the ship never pushes sideways while the
drums spin; it turns first (slowly, by attitude thrusters), then pushes along its axis. Every
option below then needs at most a tilt toward the stern and back.

| Option | Structure it adds | Mass | How it fails | What a player feels |
|---|---|---|---|---|
| **A. Fixed floors and a thrust cap** (do nothing to the floors; cap the push at 0.02 g routine, 0.05 g at most, axial only, ramped over about half a minute) | none | none | nothing structural; a burn above the cap is refused by the drive's controller | during a manoeuvre a gentle slope toward the stern: a ball or a wheeled cart rolls aft, water in pools and tanks tilts, a chime and an on-screen "manoeuvring" mark; at 0.02 g flatter than the cross slope any walkway may have |
| **B. Pendulum decks** (deck segments hung on trunnion pins along a circumferential axis, swinging passively like a ship's gimballed stove, with dampers) | pins, bearings and dampers under every segment; a gap at every segment joint; flexible links for every pipe, cable and duct crossing a joint; buildings built as hung boxes | the hangers carry the whole deck (homes, soil, water) in bending to the pins: a second floor structure under the first | a pendulum on 3 m arms swings with a 3.5 s period (2 pi root(l/g), computed) at the start and end of each burn unless damped; a failed damper keeps it swinging (sickness); a seized pin makes it a fixed floor again; a joint that steps is a trip hazard | the floor stays level, but the joints shift: a 20 m segment tilted 2.86 degrees moves its ends 0.5 m, so every door and street crossing a joint steps during a burn, and the neighbourhood sways briefly |
| **C. Floors on jacks** (floor plates on actuators that tilt a few degrees) | actuators, sensors, control and power under every plate | moderate | a stuck jack leaves a floor tilted after the burn; a control fault tilts the wrong way; power loss mid-burn | the floor moves under you; only small plates can tilt (a 55 m homestead tilted 2.86 degrees rises 2.75 m at one end, breaking every threshold), so in practice it is the bed, the bath, the pool's floor |
| **D. Tilt the whole drum's frame** (gimbal the drum against the thrust) | the gimbal rings around a 500 m drum: the "excess structure" he named | enormous | tilting the spin axis puts part of the push across it, and that part turns with the spin: the lean would wobble once a turn instead of holding still, which is worse | a slow rocking every 31.7 s |
| **E. Items, not floors** (the sailor's answer: gimbal only what must stay level; baffle what sloshes) | baffles in pools, fish tanks and water stores; lips on shelves; a gimballed stove top where a pot boils | small | none that matters | pools and tanks barely move; nothing falls off a shelf |

**Recommended: A with E**, because the lean is then never steeper than floors people walk every
day without noticing (the ADA's cross slope at the routine push, its walking-surface limit at the
cap), it adds no structure and no failure, and it keeps the physics honest and visible (balls roll,
water tilts) at a level that teaches rather than annoys. B and C solve a problem the cap removes,
at the cost of joints that step and machinery that can jam; D makes it worse. **Simplified mode**
keeps every floor visually level during a manoeuvre and gives everyone in the spine magnetic
boots that are always on. The drive's state (jumping, charging, manoeuvring at a push) is data,
and the lean and the spine's weight follow it.

### 3.15 The sector: a community of 500

His words, 2026-11-07: "Let's start with a sector for 500 people. I've heard that communities of
500 people is about the upper limit for one massive group to work together. Can you research that
number?"

**What the research says** ([2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md)):
500 is real, but it is the outer ring, not the working group. In Dunbar's layers about 500 is the
circle of acquaintances, people known well enough to talk with (F5); the group held together by
personal relationships is about 150, and communities that govern themselves without written law
split between about 150 and 200 (Hutterite colonies at a mean of 166, Alpine commons at 140 to 176
for six centuries; F12, F13, F15). 500 is also where the record shows communities starting to need
a formal structure: officials, roles, shared rules (kibbutzim settle near 468, campsites cluster
near 500; F12, F16). Every one of these is an average with a wide spread, and the brain-size
regression behind 150 is disputed (intervals of 4 to 520 in the 2021 critique, F8; Dunbar's reply,
F9). **So his 500 is right as the largest community in which everyone can still know everyone by
sight, and the sector keeps it as its cap; the group that works together is built in at about
150.**

**Sector 1's role (decided here, Proposal):** Sector 1 is now **one 500-person sector**, the first,
at the fore end of Drum 1, and the drum he sized is **Drum 1**, holding about 15 by area (12 as
laid out in 3.4). Why: his word "sector" now names the 500-person community, and one concept keeps
one word (CLAUDE.md, account words; the same rule for names); his 250 m x 2 km drum is kept whole
under its own name; rung 1 still builds in Sector 1, so nothing already planned moves; and at a
billion people the sector is the unit everything repeats (2 million of them), which only works if
the word means one thing.

**The layers, built into the space** (the finding's judgement table, at a ratio of about three):

| Layer | People | Built as, aboard | Shared places |
|---|---|---|---|
| Home | about 5 (1 to 6) | one home: a homestead (2.5 at the default), an apartment, a cabin | its own rooms |
| Cluster | about 15 | a cabin hall of 16 cabins; six homesteads on one lane; one corner of an atrium storey | a small common room or court |
| Block | about 50 | one storey of the atrium block (16 homes, 36 people); a homestead street (16 homesteads, 40) | a garden court, laundry, play space |
| Neighbourhood | about 167, split rather than grown past about 200 | the node (3.5) and the homes within 5 minutes of it | the mess hall, the commons garden, a room where every adult fits for an assembly |
| **Sector** | **500** | three neighbourhoods and a civic heart | the civic hall (the assembly rows give each sector 750 m2), the school, the clinic, the workshops, the market row, the sector's council |
| District | about 1,500 | three sectors | General Services, a rail station, the greenbelt's arena and lake |

**What one sector holds** (`node scripts/space-program.js --sector`, the default mix): 16
homesteads (40 people), 110 cabins (110 people, seven halls of 16), 4 atrium blocks (350 people,
432 places), 3 commons, the civic rows, and the farms for the 460 people the homes do not feed
(56,212 m2 of growing floor on one level, the comfortable garden; plus animals, processing and
drying). **Drum floor 0.206 km2** for a sector on its own (413 m2 a resident, minimums such as a
hospital and a hangar bay included); 0.202 km2 once a full drum shares them. Spine decks 0.017
km2, bow decks 0.021 km2 (one bay of every transport class). It draws 5.4 MW at the closed-loop test's 10.8 kW a person.

**Its drum size and its walks.** On a drum of Drum 1's radius (250 m, 1.89 rpm):

| Cut | Around x along | Farthest home to its mess hall | Farthest home to the civic hall | Walking rules (5 and 15 minutes) |
|---|---|---|---|---|
| A whole ring | 1,571 x 131 m | 328 m, 3.9 min | 851 m, 10.1 min | met |
| **A half ring** | **785 x 263 m** | **262 m, 3.1 min** | **524 m, 6.2 min** | **met** |
| A quarter ring | 393 x 526 m | 284 m, 3.4 min | 459 m, 5.5 min | met |

(Streets, around plus along, at 1.4 m/s; the three neighbourhoods side by side along the longer
side, each mess hall at its middle, the civic hall at the sector's middle.) **Recommended: the half
ring.** It has the shortest walk to the mess halls, and two half-ring sectors fill a ring 263 m
long, 1.05 radii: inside the 1.3-radius spin-stability limit (3.16), so one ring of two sectors
could be a drum of its own, stable even flying free. The quarter ring walks a minute less to the
civic hall but is 526 m long, past the limit for a drum of its own.

```
 ONE SECTOR, a half ring of Drum 1, unrolled (to scale: 1 character = about 20 m around, 22 m along)
 s (around) ->  0                   262                  524                  785
 a (along)   0 +--------------------+--------------------+--------------------+
               | N1  about 167      | N2  about 167      | N3  about 167      |
               |  homes, its green  |  homes, its green  |  homes, its green  |
               |      [node]        |  [node] [CIVIC]    |      [node]        |
               |                    |  school, clinic,   |                    |
               |                    |  market, hall      |                    |
           188 +--------------------+--------------------+--------------------+
               | workshops in 45 dB rooms | THE FARM BAND: the comfortable garden for |
           263 | the 460 the homes do not feed, on one level; animals, drying     |
               +-----------------------------------------------------------------+
```

- **Homesteads are half the sector's floor** (16 plots, 0.103 km2). A neighbourhood is equal to the
  others in people, not in area: one that holds all 16 homesteads and the cabins is about 430 m
  around (its farthest home 4.1 minutes from its mess hall, 8.8 from the civic hall, computed),
  and the other two, of atrium blocks, are compact. The layout generator (rung 3) places them.
- **The quiet-bedroom rule (3.13)**: the workshops, the loudest place on the floor (a 90 dB(A)
  machine, Proposal), stand in rooms whose walls take off 45 dB, which keeps a bedroom's facade
  under 40 dB at night from 0.7 m; in the open they would need 126 m (computed, `--sector`). So
  they sit in their rooms on the sector's aft edge beside the farms, a street from the nearest
  home, and the atrium blocks keep their bedrooms on the atrium side (3.6).
- **Rung 1** (6.4) builds N1 of Sector 1 flat, with its 12 homestead plots (most of the sector's 16
  at the default mix), the 16-cabin hall and its commons, in the 393 m x 300 m cell it already
  has; rung 3 re-cuts the whole sector from its template.
- **Data**: `[sector]` and its layers in data/ship/space_program.toml (built); a sector template,
  `data/ship/sectors/half_ring.toml`, for rung 3's generator (Proposal).

### 3.16 One billion and ten billion: a fleet

His words, 2026-11-07: "Let's aim for 1 billion and 10 billion."

**Sectors**: 2,000,000 for a billion and 20,000,000 for ten billion. Everything below is real
physics, computed by `node scripts/space-program.js --scale` from data/ship/space_program.toml,
the limits sourced in [2026-11-07-drum-limits.md](../reference/findings/2026-11-07-drum-limits.md);
the jump that moves the ships is the one game fiction, and it plays no part in the sizes.

| Limit | What decides it | The number |
|---|---|---|
| How wide a 1 g drum can be | hoop stress: the rim carries its own weight as density x g x radius (F1), plus air and contents; working strength = strength / 2 | steel at most 4.5 km even empty; aramid composite 62.8 km; carbon composite 83.3 km. A carbon rim is 2.2 cm thick at 250 m (34 kg/m2), 8.8 cm at 1 km (138 kg/m2) |
| How long a drum can be | spin stability: a free cylinder spins stably only up to 1.3 radii long (F2) | 325 m at 250 m radius (Drum 1 is 2,000 m: question 1b); 1,300 m at 1 km |
| How long a ship can be | the spine carries every drum ahead of or behind the thrusters during a 0.05 g manoeuvre; held to a tenth of the ship's mass, a carbon composite spine may be 333 km | ships of 332 km |
| How a spine is pushed | Euler buckling: pushed from the stern, a spine sized for that load buckles past about 1.4 km between braces (computed) | the manoeuvring thrusters pull from the bow, or each drum carries its own |
| Mass | the shield (10 t/m2 of water for 5 mSv a year, decided in 1.5; the sizes research, section 7, corrected the old 4.5 t/m2, which gives about 55) dominates, held in a non-rotating shell around the drums so it carries no spin and loads no drum (F1's "unattached" design) | about 5,220 t a person in 1 km drums (2,650 at the old 4.5 t/m2) |
| Where it comes from | the main asteroid belt holds about 2.4 x 10^21 kg (F7) | a billion people's fleet is about two millionths of it; ten billion's about two hundred-thousandths |

**See also: [the active-shielding research](../reference/research/2026-11-13-active-shielding/README.md)**
(2026-11-13), on whether anything beats the water shield. Drum 1's steel is 17.5 cm and the shell
10 m of water (about 11.5 m in foam cells); magnets cut the cosmic-ray dose by tens of percent, not
the factor of about 100 needed, and add less the thicker the water, so they are not proposed for
the drums (a [dated negative finding](../reference/findings/2026-11-13-active-shielding.md)); the
ship's own floor, soil and stores are probably worth 2 to 3 t/m2 of the water, to be confirmed by a
transport calculation before the 10 t/m2 here changes.

**Which drums.** Drum 1 keeps its decided 250 m radius. For the billions the study compares two
drum sizes, each as long as the stability limit allows:

| Drum | Spin | Length | Floor | Sectors | People | Mass of one drum |
|---|---|---|---|---|---|---|
| Drum 1's radius, 250 m | 1.89 rpm | 325 m | 0.511 km2 | 2 | 1,000 | 6.4 x 10^6 t |
| **The bulk drum, 1 km** | **0.95 rpm** | **1,300 m** | **8.17 km2** | **40** | **20,000** | **9.5 x 10^7 t** |

The 1 km drum is recommended for the bulk of the population: it spins under NASA's 1975 "1 rpm"
(3.13), holds four times the people per kilometre of spine, and its carbon rim is still thin. Its
40 sectors sit as patches around and along the floor (13 districts of three).

**One ship cannot hold them.** In 1 km drums a billion people make a spine 67,500 km long (0.23
light-seconds end to end); carrying its own manoeuvring loads it would weigh about 20 times what it
carries, by an estimate that leaves out its own weight, which only makes it worse. Ten billion:
675,000 km, past the Moon's distance, and 200 times. humanity_one.md's single 500 km hull fails the
same two tests (it is past the spine's length and many radii long).

**The honest answer is a fleet:**

| | One ship | A billion | Ten billion |
|---|---|---|---|
| Ships | 1 | **about 204** | **about 2,033** |
| Drums (1 km) | 246 | 50,000 | 500,000 |
| Sectors | 9,840 | 2,000,000 | 20,000,000 |
| People | 4.92 million | 1 billion | 10 billion |
| Length | 332 km | 204 ships of 332 km | 2,033 ships of 332 km |
| Mass | 2.6 x 10^10 t | 5.22 x 10^12 t | 5.22 x 10^13 t |
| As one rock (2,000 kg/m3) | about 2.9 km across | 17.1 km across | 36.8 km across |

(In drums of Drum 1's radius it would take about 1,127 and 11,262 ships of 888,000 people each.)
The shield sets the mass, not the ship count: the spine's longest length does not depend on what
it carries, so moving the shield from 4.5 to 10 t/m2 (1.5) about doubled every mass above and
changed no count of ships, drums or sectors.
**Every new sector is about 2.6 million tonnes, one rock about 135 m across**, most of it the
shield's water, the bulk the fleet's mining (drone-mining.md, at industrial scale, not the
personal drone) brings in. Growing the fleet is a fleet project, a row in the fleet ledger.

**The ship's drums turn in pairs** (Proposal): two drums spinning opposite ways cancel each other's
spin, so the ship turns without fighting the gyroscopic push of 246 spinning drums; the spine
carries each pair's equal and opposite push between them. People cross between drums through the
end caps and the spine rail, as they already cross between Drum 1 and any later drum.

**What the game builds and what streams** (CLAUDE.md, infinite-of-x and the compute budget). The
game never instantiates the fleet. A sector is a template plus a seed, so 20 million sectors are
generated on demand from (ship, drum, sector) and stored only when someone touches one (a claimed
plot, an edit). The tiers of section 5 grow two more:

| Tier | What | Cost (Proposal) |
|---|---|---|
| L0 to L2 | your room, your neighbourhood, your sector and drum's floor (section 5) | as section 5 |
| L3 | your ship's spine, end caps and other drums: one silhouette per drum class, instanced 246 times | 0.5 ms |
| L4 | the fleet: other ships as distant impostors, drawn only when in view | 0.1 ms |
| Population | every sector beyond yours is a counter in crowd-simulation.md's aggregate tier, updated a slice per frame, obeying the Dev page's "turn off all reuse" switch | under 0.1 ms CPU |
| Network | a server sends only your sector's state and the fleet's ship positions and jump states, at a low rate; a server holds only the sectors players have touched | |

### 3.17 Rings, pairs and the train: the ship re-sized for the homestead grid (2026-12-15)

His question, 2026-12-15:

> "Each home has it's own "main support lines." Each community is connected to a core reactor but,
> also has various other methods of supporting power. We need to figure out how big each ring
> should be. How many we should have. How big the static not rotating structure should be. Would
> it be easier to just have ring ships without static sections? Could/should the rings/drums be
> undockable from the main static ship? That idea kind of comes from the anime Macross where a
> ship seems to tow the colony module with the residential city in it. What are all the
> zones/structures we're needing to account for? We have reactors, what about substations,
> routers, etc.? What about the industrial zones for processing water/oil/etc.? Let's try to put
> some real numbers to things."

**Why the sizes change.** Sections 3.12 to 3.16 sized the ship for a mix of homes, with 8% of the
residents on the old 55 x 89 m acre. Since 2026-12-15 (1.7) the drum floor is a grid of one-person
homesteads: one person, one 21 x 34 m plot, one lift. home-grid.md section 8 lays that grid on Drum
1 and gets 2,816 homes. This section re-sizes the ship for that grid.
- **No longer applies to the grid:** the space program's head counts for the mixed homes (7,781
  people on Drum 1, 20,000 in a 1 km drum).
- **Still applies:** its per-person rows for everything else (3.12).

Everything marked **derived** is this section's own arithmetic. The research and the scripts are
in [the sizing research](../reference/research/2026-12-15-ship-sizing/README.md). Every figure from
there names its scan:
- A, power and data;
- B, industry and processing;
- C, spin, bearings and detachable drums.

#### 3.17.1 The ring: Drum 1's radius, one sector long

**The rule that limits a drum's length is spin stability.** A free cylinder spins steadily only if
it is no longer than about 1.3 radii (3.2; the drum-limits finding, F2). A ring that can fly on its
own therefore has to be short.

**The grid then decides how many homes a ring holds** (derived):
- **Around:** 44 cells of 34 m, in 11 blocks of four, with 6.8 m paths between the blocks. This is
  home-grid.md's own layout, exactly 1,570.8 m round.
- **Along:** back-to-back pairs of 21 m rows, with a 6 m path between pairs.
- **Shared cells:** 6% of cells are commons, civic places, stairs, ramps and shafts.

| Ring (radius x length) | Spin | Homes | Sectors | Drum floor a person |
|---|---|---|---|---|
| **250 x 300 m** | **1.89 rpm** | **496** | **0.99** | **950 m2** |
| 500 x 600 m | 1.34 rpm | 1,985 | 3.97 | 950 m2 |
| 1,000 x 1,300 m | 0.95 rpm | 8,602 | 17.2 | 950 m2 |

**A ring at Drum 1's decided radius, 300 m long, holds one sector of 500 almost exactly.** It is 1.2
radii long, inside the stability limit with margin. So the sector (3.15), the ring and his "one per
500 homesteads" reactor (1.8) become one unit.

**How it feels at the floor** (derived unless marked):

| | 250 m ring | 1 km drum |
|---|---|---|
| Spin | 1.89 rpm, a turn in 31.7 s | 0.95 rpm |
| Gravity at your head (1.8 m up) against your feet | 0.7% less | 0.2% less |
| Heavier or lighter, walking at 1.4 m/s with the spin or against it (*corrected 2026-12-23: this said "sideways push"*) | 5.7% of g | 2.8% of g |
| Sideways push in a lift moving 2.5 m/s | 10.1% of g | 5.0% of g |
| NASA's 1975 limit, "<= 1 rpm" (C, F1) | over | inside |

**What the sources say about 1.89 rpm** (C):
- NASA's 1975 study itself worked out a relaxed case of "0.85 +/- 0.15 g and 1.9 rpm" (F2).
- Globus and Hall (2017): "Up to 2 rpm should be no problem for residents and require little
  adaptation by visitors" (F3).
- Every study behind these figures used "very few subjects, usually 10 or less" (F3).
- The 1975 study warns that adapting "will be inhibited by frequent, repeated changes of the rate
  of rotation" (F1).

**So daily work belongs inside the rings, not in the weightless spine.** The rings' 13 m underside
(home-grid.md section 7) has the room for it (3.18.7). The spine is for occasional visits.

**Recommended:**
- **The sector ring, 250 x 300 m,** as the unit the ship is built from: one community, one core
  reactor, one ring.
- **The 1 km drum (3.16) as the bulk drum** if the fleet grows to millions. It spins inside the
  1975 limit, and its 8,600 homesteaders are a colony big enough for long-term genetic health on
  their own: the sizes research's colony module puts that at 2,000 to 10,000 people.

#### 3.17.2 Pairs: a spinning ring cannot turn on its own

A spinning ring is a gyroscope. To point its axis somewhere new, something must push on it the
whole time it turns (derived, for one 250 x 300 m ring):

| | Without its shield | With its shield on the ring |
|---|---|---|
| Angular momentum | 2.3 x 10^13 kg m2/s | 1.3 x 10^14 kg m2/s |
| Spin energy | 0.64 GWh | 3.57 GWh |
| Steady push at the hull to turn it 90 degrees in a day | 159 t-force | 891 t-force |
| The same in an hour | 3,800 t-force | 21,000 t-force |

- **A flywheel is not the answer.** One in the hub, big enough to cancel the ring's spin, would
  weigh more than the ring itself (derived).
- **Two equal rings spinning opposite ways cancel each other**, so the pair turns like any other
  body. O'Neill (1974) paired his cylinders for exactly this, "zero axial angular momentum" (C,
  F15).

So rings come in **pairs**, each pair spinning opposite ways about one non-rotating hub between
them:
- **Spin-up:** motors at the hub spin the two rings up against each other, with no thrusters and no
  net spin. O'Neill planned the same: motors pushing his two cylinders apart for three years at 3%
  of their power (F33).
- **Time:** a sector ring's spin-up takes 0.64 GWh, about 19 hours of its own reactor at full
  draw (derived). With its shield on the ring, 3.57 GWh, about 4.5 days.

**Drum 1 becomes three pairs**, 1,980 m long with 2,976 homes, inside the decided 2 km (derived):
- six sector rings of 300 m;
- three hubs of 40 m;
- a 10 m bearing gap at each ring's end cap.

This answers question 1b the way it recommended (short rings turning in pairs), now one sector a
ring.

#### 3.17.3 What stands still, and how big it is

*For rings that are open at both ends the hub, the bearings and the spokes are gone: a still ring holds them at their rims (1.29), and since 2027-01-01 nothing stands on the axis (1.32).*

Two designs have been studied in detail, and they differ in where the shield goes:

| | Shield on a still shell (the Stanford torus, 1975) | Shield on the spinning hull (Kalpana One, 2007) |
|---|---|---|
| What stands still | the shell, 9.9 million t, and the dock: about 93% of the torus's mass (C, F20, F21) | only the docks |
| The gap | 1 to 2 m between the shell and the spinning hull, given "no attention in detail" (F21) | none: Kalpana One calls contact between the two "a catastrophic failure mode" (F22) |
| The hull | the shield adds nothing to it | 10 t/m2 at 1 g presses 98 kPa on the hull, about as much as the air inside (derived): "Rotating the shielding requires a stronger hull than earlier designs" (F22) |
| Spin-up | 0.64 GWh a ring | 3.57 GWh a ring, 5.6 times as much (derived) |
| Water per person, for this ship (derived) | 16,700 t around each pair; 14,000 t in one shell around a whole 2 km drum | 19,500 t a ring, because each ring shields both its end caps |
| Heat and power | the shell blocks the ring's view of space, so the radiators stand on the shell, and tens of megawatts of heat or electricity cross the bearing | the reactor and radiators spin with the ring; nothing big crosses |
| The bearing's push in a manoeuvre at 0.02 g (derived) | the bare ring, 37,400 t-force | the ring and its shield, 231,000 t-force; at 0.003 g, 34,600 |

**What crosses between spinning and still parts has never been built at this size** (C):
- **The biggest flown joint:** the space station's Solar Alpha Rotary Joint, 3.2 m across. It turns
  once per 90-minute orbit, carries 60 kW, and its race was badly damaged within five months
  (F6, F7).
- **Electricity across joints:** it crosses on roll rings, designed for 65.5 kW and tested to
  400 kW (F8, F9). A sector ring draws up to about 40 MW (3.18.1), a hundred times that.
- **Coolant across joints:** the station's ammonia coupling was designed for 300 kW of heat at 0.01
  rpm (F11). A ring rejects tens of megawatts and turns 189 times as fast.
- **Bearings:** the largest built on Earth are 23 to 30 m crane bearings (F12). A ring's bearing at
  the hub would be about 30 m in radius and slide at 5.9 m/s (derived).
- **Seals:** no pressurised rotating seal for people to pass through has ever been flown (F13).
- **A still docking port can wobble:** Hempsell (2019) finds it moves beyond docking tolerances,
  because a spinning section is never perfectly balanced (F24). So each ring needs active
  balancing, moving water between tanks as the people and goods in it move.

**Recommended (Proposal; it reverses part of 1.5's decision 8, so it is his to decide, question 18
in section 7): each ring carries its own shield, core reactor, radiators and sunline, and spins as
one unit, the Kalpana One way.** What crosses a hub is then only:
- the push that pairs the two rings;
- data;
- people, in a transfer car that matches the ring's spin at the axis, with no big seal;
- the reactor mesh's ties, carrying the critical load (3.18.2), not a full ring.

Why, weighing the table:
- **What it removes has never been built:** a shield passing a spinning hull a few metres away at
  53.5 m/s, and tens of megawatts of heat or power across a bearing.
- **What it costs is ordinary engineering:**
  - about 17% more water per person;
  - a hull about twice as strong;
  - manoeuvres about seven times gentler for the same bearing.

  The fleet travels by jumping (3.14), so it seldom needs to push hard.

**So the still structure is small.** It is only the hubs (60 m across, 40 m long, one per pair),
the bow and the stern. Each hub holds the docking collars, the couplers, the transfer cars, the
pair's motors, its data room and the zero-g works.

#### 3.17.4 Rings with no still part at all

This is the simplest ring ship: no bearing, no seal, docking at the spin axis, where the spin looks
like a slow roll.

**It has been studied.** NASA's all-rotating Mars vehicle cost about 5% more mass and needed no
joints between spinning and still parts (C, F27).

**The costs are named in the same sources:**
- **Docking:** the vehicle must stop spinning to dock (F23). Docking while it spins is far outside
  practice: Orion is required to handle a target rotating up to 0.4 degrees a second, and a 250 m
  ring turns 11.3 degrees a second, 28 times that (F25, derived).
- **Turning:** a lone ring cannot be pointed (3.17.2), so ring ships would fly in pairs joined at
  the axis. That is a hub again.
- **Shared works:** each ring ship would repeat the freight, docks and works that a hub shares
  between two rings.

**Recommended: the pair with its small still hub.** It keeps what the all-rotating ring is good at
(no shield gap, nothing big crossing a joint) and adds a still place to dock.

#### 3.17.5 The train: pairs that can leave (the colony module)

**No published study has a populated drum that undocks from its carrier** (C, F32, a negative
finding). The nearest examples:
- Nautilus-X's small station centrifuge, with "Independent internal separation capability from
  ISS" (F28);
- Gemini XI's spun and released pair of craft (F29).

So this ship would be the first. **It works with real physics if the ship is built like a train:**
- **A car** is one pair: two sector rings, each with its shield, core reactor, radiators and
  sunline, and the hub between them with couplers at both ends.
- **The locomotive** is the bow: the docks, Arrivals, the drive and the jump.
- **The tail** is the stern: the main radiators, the reactors that charge the jump, and the
  backbone of the reactor mesh.

**Any car can uncouple and fly as a ship of its own.** Its two rings cancel, so it can be pointed.
It carries its own shield, power and heat rejection, and it docks and moves along its axis.

**What a car cannot do alone is found a colony.** At 992 people it is below the 2,000 to 10,000
that long-term genetic health needs (the sizes research's colony module). So a group leaving
to settle takes at least 3 to 10 cars and a locomotive of its own: a small train, which is also
what tows the city in his reference.

*Since 1.9, the same day:* the colony module is one pair of 1 km rings with its own locomotive (3.19), not a
train of sector cars.

**Recommended:**
- The first mothership is Drum 1 as three cars (2,976 people), with the bow and the stern.
- It grows car by car.
- At ten cars, about 9,900 people, it reaches the top of the range for genetic health and can send
  a colony train away.

### 3.18 Every zone and line, with numbers (2026-12-15)

Figures are for one sector ring of 496 homes unless marked. Drum 1, as three cars, is six rings.
"All-on" means every home running every machine at once, the operator's sizing rule (1.8): "make
sure every home could be operating at 100% with all machines running".

#### 3.18.1 What a ring draws: the light decides

A home uses about 1.0 kW averaged over a day and 21.9 kW all-on (measured, minimum-home.md rung 2).
What dominates a ring is how the sunline lights its floor between the stars. The ring's floor is
0.471 km2: 0.090 km2 of gardens, 0.155 km2 of grass, and 0.226 km2 of roofs, paths and commons
(home-grid.md section 2; derived).

**How much light each surface needs** (A):

| Surface | Light it needs | Source |
|---|---|---|
| Crops | 28 mol per m2 a day (decided 2026-11-07), from 2.8 umol/J lamps | decided; A |
| Lawn | 10.3 to 11.8 mol a day for shade-tolerant zoysia or St. Augustine; 19.6 to 21.0 for bermudagrass | F33 |
| Pasture | all 43 forages tested yielded as well at 45% of full summer sun, about 16 to 20 mol (in pots, not a grazed field) | F35 |
| People | at least 250 lux melanopic at the eye by day (3.13): 397 lux from 4000 K LEDs at 158 lm/W, about 2.5 W/m2 | F29 to F31 |

**What the ring draws** (derived; the ship's services are the closed-loop test's 1.0 kW a person
for air, water and industry, 6.3, since each home's household load is inside its measured 1.0 kW):

| What the sunline lights at crop level | All-on | Average | Average a person |
|---|---|---|---|
| A. Gardens at crop light, grass as a shade-tolerant lawn (11 mol), the rest at daylight | 39.6 MW | 18.8 MW | 38 kW |
| B. As A, with grass as pasture (18 mol) | 47.3 MW | 23.3 MW | 47 kW |
| C. As A, with ground cover that needs only daylight instead of lawn | 27.9 MW | 12.0 MW | 24 kW |
| D. The whole floor at crop light (the old "the sunline lights it anyway") | 93.2 MW | 55.6 MW | 112 kW |
| E. Near a star, with sunlight piped in | 11.4 MW | 1.0 MW | 2.0 kW |

*These are the older 500-home ring. The steel ship's figures are in 1.24, where drying the air the plants
breathe out, left out here, is the largest of the ship's own loads.*

- **Where the fleet spends its time matters more than any machine.** Near a star the light is
  free (E). Between the stars a homestead costs 24 to 112 kW a person, against the 1.45 kW the
  average American used in 2023 (the sizes research, 8.1).
- **The cruise is a jump** (3.14), so if jumps are short, the fleet lives near stars almost all
  the time. That makes question 3 the biggest number in the ship. *Since 2026-12-22* the fleet also
  stops between the stars, about four times a leg, to recharge and gather (1.23). The lamps are on
  through every stop, and a stop lasts about a week (question 42): four weeks of lamplight a leg.
- **Lighting the whole floor at crop level (D) is not sensible between the stars.** A line of lamps
  on the axis cannot put 28 mol on a garden and 2.5 W/m2 on the path beside it. So the gardens
  have their own lamps under their glass, and the sunline gives daylight plus what the grass
  needs. *Since 2026-12-23* the whole floor does have an ordinary day at a stop, by lamps under the roof's bars and better
  reactors (1.25, question 41).

#### 3.18.2 Power: the layers, sized

His layers (1.8), each sized for one ring at all-on (derived):

| Layer | What | Size for one ring |
|---|---|---|
| 1. The core reactor | one per ring, in a vault in vacuum near the axis (the sizes research 8.4) | case A needs about 40 MW: one RITM-200N class (55 MWe) fits; case C fits one KLT-40S class (35 MWe); near a star (E) three eVinci class (5 MWe each) fit |
| 1. The mesh | ties between rings, through the hubs | sized for each ring's critical load, about 1.6 MW: the homes' average, the services and daylight. That is still 4 times the 400 kW that roll rings have been tested to (C, F9), so the tie is new engineering, said plainly |
| 2. Generation on top | a Stirling bank on each reactor's heat path; photovoltaics on the outside of the hull near a star | Stirling converters ran at 35% (KRUSTY, 650 C to 100 C; A, F37) and 38% (NASA's ASC, F36); near a star, 1 km2 of 20% panels makes about 270 MW (the sizes research, 8.5) |
| 3. Players' own | each home's battery and whatever it generates | 4 kWh a home, 2 MWh a ring |
| Storage | the ring's batteries | 2 Megapack-class units (3.9 MWh each, 8.8 x 1.65 m; A, F17) carry the critical load for 4 hours; 116 of them, 1,700 m2, would carry a whole average day of case A |

**Reactor types are data.** The game's rows include:
- the small pressurised-water reactor (RITM-200N: 55 MWe from 190 MWt, about 29%);
- the heat-pipe reactor with Stirling converters he asked for (KRUSTY: 25% for the whole system,
  A, F37);
- the Stirling bank on any reactor's waste heat.

#### 3.18.3 Distribution: from the reactor to each home

**The chain** (derived from A unless marked):
1. **The reactor's switchboard,** in the ring's underside below the hub end.
2. **Five 11 kV feeders,** each a 300 mm2 aluminium cable carrying about 8 MVA (A, F2), run as open
   rings through ring main units (F4). One feeder's section can be back-fed after a fault by
   switching. That is UK practice: "normally operated radially (i.e. as open rings)" (F5). At 33 kV,
   two feeders would carry the same load (F3).
3. **31 block substations, one for each block of 16 homes,** each 11 kV to 400 V at 1,000 to 1,250
   kVA (F7 to F9). 16 homes x 66 kVA is 1,056 kVA. A packaged unit takes about 7 m2 per MVA, so all
   31 take about 230 m2.
4. **Each home's 100 A, 400 V three-phase service,** on its own 28 mm cable up its core
   (home-grid.md section 5).

**What the "no diversity" rule costs.**
- **On Earth:** a UK network plans 0.9 to 2.3 kW for a home (F13), so 500 homes need about 0.85 MW
  of transformer.
- **Here:** every home at its full 66 kVA is 32.7 MVA, 39 times as much.
- **Aboard, the cost is copper and space, and the space is there.** The substations take 230 m2 of
  a 0.47 km2 underside. The rule is his and it stands. The game can show the ratio as the price of
  readiness.

#### 3.18.4 Heat: the price of all-on, and the shield as a buffer

**Every watt ends as heat.** Radiators sized by the closed-loop test's ratios (6.4: 15 m2 of habitat
radiator and 52 m2 for the reactor's own heat, per 10.8 kW) take 6.2 m2 a kW. For one ring at
all-on (derived):

| Case | Radiator fins |
|---|---|
| A | 0.25 km2 |
| B | 0.29 km2 |
| C | 0.17 km2 |
| D | 0.58 km2 |

The ring's shield has 0.53 km2 of outer surface for fins to stand off.

**The heat mechanic he asked for (1.8) has a real buffer: the ring's own shield water** (derived):
- **Mass:** 9.7 million tonnes.
- **Liquid:** warming it 1 K stores 11.3 GWh. With the cooling loops piped through it, radiators
  sized for case A's average (19 MW) let all-on (40 MW) warm the shield about 1 K every three
  weeks.
- **Ice:** if the shield is frozen (the sizes research, section 7, recommends letting it freeze),
  melting it absorbs about 900 GWh, nearly five years of the same surplus.

So the gameplay is real:
- **Heat capacity** is shield water.
- **Dissipation** is radiator area.
- **In a crisis** a ring can run hot for weeks, then must shed load or add fins.

*Since 2026-12-19* no ring or disc carries shield water (1.11, 1.16), so the buffer is working water
in tanks, sized in its own pass; the arithmetic above holds a tonne for a tonne.

#### 3.18.5 Data

**From the home to the ship** (derived from A):
- **Each home:** 12 fibres, 2 in use (home-grid.md section 5).
- **Each block of 16 homes:** an XGS-PON splitter at 1:16. That gives 625 Mbit/s each with all 16
  pulling at once (10 Gbit/s both ways; F22). The US floor is 100/20 Mbit/s (F28).
- **The ring:** 31 PON ports, two 16-port line cards at 89 W each (F24).
- **The ring's data room, in its hub:** one leaf-spine switch class, 64 ports of 800G in 2 rack
  units at 640 W (F25), plus racks at about 8 to 11 kW each (F26).
- **The ship's core data centre,** in the bow, at a PUE near 1.5 (F26).
- **Each home also keeps its own small server** (home-grid.md section 6), so people's data stays at
  home.

How data crosses a hub, by an optical rotary joint, is not sourced yet.

#### 3.18.6 Water, air and waste

**Water in use** (derived from B and closed-loop-test.md 6.3):
- **Use:** about 85 L a person a day in a comfortable home (closed-loop-test.md section 1), so
  42 m3 a day for a ring.
- **Losses:** at the space station's 98% recovery (B, F10), 1.7 L a person a day, about 310 t a
  year for a ring.

**Treating it** (B, F12, F14, F15):

| Method | Energy | For one ring |
|---|---|---|
| Distil all of it (NASA's measured vapour-compression distiller, 80.5 Wh a litre) | 6.8 kWh a person a day | 141 kW |
| Treat it biologically (Earth's membrane bioreactors, 0.4 to 1.15 kWh a m3) | 34 to 98 Wh a person a day | 0.7 to 2.0 kW |

- **Recommended: biological treatment as the main line,** because it returns nutrients to the soil
  the way the closed-loop test needs. **Distillers as the backup,** and to polish drinking water.
- **Floor:** no primary source gives a treatment plant's floor area a person (B, F17, a negative
  finding), so SP-413's 4 m2 stands: about 2,000 m2 a ring, in the underside.

**Making up the losses from rock** (B, F1 to F6):
- Carbonaceous asteroid rock holds 6.8 to 12.7% water by weight, bound in clay. It gives it up at
  300 to 800 C.
- With the rock heated to 600 C, that costs 2.0 to 3.8 kWh of heat per kg of water.
- For one ring a year: 2,700 to 5,000 t of rock and 69 to 134 kW of heat (derived). The heat can be
  concentrated sunlight near a star, so it need not be electricity.
- **No asteroid water plant has been demonstrated at scale** (B, a negative finding). The largest
  test drove 130 g of volatiles out of a 1.32 kg simulant (F7).

**The reserve is the shield.** The space station keeps 117 to 202 L a person (B, F33). A ring's
shield holds 9.7 million m3, about 630 years of the ring's whole use (derived). Drawing on it thins
the shield where it is taken, so using the reserve has a price in radiation: another real trade
for the game.

**Fire water:**
- The US military's facilities code wants hose streams of 950 L a minute for 60 minutes (light and
  ordinary hazard) or 1,900 L a minute for 90 (extra hazard), stored at 120%. That is 68 to 205 m3 a
  fire area before the sprinklers (B, F34).
- Each block's fire main draws from the shield through the treatment plant.

**Air:**
- **The air plant:** at SP-413's minimum, 500 m2 a ring.
- **Backup machines** for when the crops fail: 7 to 9 kWh a person a day while they run
  (closed-loop-test.md 6.3). That is 145 to 186 kW a ring, and it belongs in the critical load.

#### 3.18.7 Industry and processing

**Where it goes.** The ring's underside is about 0.5 km2 of floor, 13 m clear (home-grid.md section
7). SP-413's rows for industry, storage, water, freight and the electrical and data rooms come to
about 12,500 m2 a ring, so they fit 40 times over (derived). So:
- **In each ring's underside, in gravity:** workshops, repair, light and heavy fabrication,
  storage, and water and waste treatment. This is where people work every day (3.17.1).
- **Out of every ring:** bulk rock. Moving thousands of tonnes of it through a ring shifts the
  ring's balance (C, F24), and its tailings are dust and slag.
- **The works car, Proposal:** a still car in the train, or a processing ship alongside, mostly
  automated. It turns rock into water, metal and carbon, and presses the tailings into shield
  blocks (the slag research, C12). What it makes reaches the rings as freight.

**What industry has to make, and what it costs** (B; derived per ring of 496):

| Product | How it is made aboard | Energy | For one ring |
|---|---|---|---|
| Water | heat clay-bearing rock to 600 C | 2.0 to 3.8 kWh of heat a kg (F6) | 310 t a year, 69 to 134 kW of heat |
| Iron, nickel, cobalt | carbonyl (Mond) refining of asteroid metal, which is about 91% iron and 8% nickel (F5) | the reaction heat alone is 871 kWh a tonne of iron and 755 of nickel; no source gave a whole plant's (F18 to F21) | |
| Aluminium | electrolysis | 15.1 kWh a kg typical, 11.7 best, 6.0 theoretical (F22) | |
| Oxygen and metals from rock | molten regolith electrolysis | 100 to 135 kWh a kg of oxygen (F23) | |
| "Oil": plastics | CO2 and water to methanol (10.4 kWh a kg), then olefins (30 to 33 kWh a kg), then polyethylene and polypropylene (F24, F25) | at Earth's 52.5 kg a person a year (F27), 180 to 200 W a person | 26 t a year, 90 to 100 kW |
| "Oil": fuels and lubricants | Fischer-Tropsch liquids from CO2 and water | 52% from power to fuel; about 19 kWh a litre of diesel equivalent (F24) | |
| Methane | the Sabatier reaction | 27.6 kWh a kg, nearly all of it making the hydrogen (derived, B) | |

**Materials over time** (B, F28 to F32):
- **Stock:** the industrial countries keep 335 t of built stock a person.
- **Replacement:** in 2010 the world replaced about 1.8% of its stock a year. At the industrial
  level that is still about 6 t a person a year, about 3,000 t a ring (derived).
- **Steel:** 209 kg a person in new products a year, 104 t a ring.

**Energy:** the closed-loop test's 0.5 kW a person of industry has no source (6.3). Against these
figures:
- **New production at Earth's rate** would use most of it: water from rock 0.14 to 0.27 kW of heat
  and plastics 0.18 to 0.20 kW a person.
- **So 0.5 kW holds only if most material is recycled,** not made new. That suits a ship.

**Floor:** SP-413's 6 m2 of heavy industry a person (2,976 m2 a ring) looks generous, not short. The
US has 3.5 m2 of enclosed manufacturing floor a person, and only 0.54 m2 of it is primary metals,
chemicals and petroleum (B, F37).

#### 3.18.8 Every zone, in one table

For one ring of 496 homes unless the row says otherwise (derived from the sections above and the
space program's rows):

*Since 2026-12-20* ([home-grid.md](home-grid.md) section 10.2): this table is for a ring of 496
homes, the sector ring of 3.17.1. A steel ship ring (1.14) holds 17,055 homes, 34 times as many,
so its plants grow with it: about 69,000 m2 of water and waste plant and 17,000 m2 of air plant
(derived), standing on the underside under the shaft cells and the town centre (that page's
proposal), together less than half the 204,000 m2 under a ring's 109 shaft cells. Its commons,
clinic, shops and halls are, in 1.20's proposal, the neighbourhood commons and the town centre.
And no ring carries shield water since 1.11 and 1.16: the Shield row is gone, and the fire water
comes from tanks.

| Zone | Where | Size | Power |
|---|---|---|---|
| Homes | topside, the ring's floor | 496 plots of 21 x 34 m | 10.9 MW all-on, 0.5 MW average |
| Gardens' lamps | each home's greenhouse | 90,000 m2 of garden | 15.6 MW all-on |
| The sunline | the ring's axis | a lamp line 300 m long | 12.7 MW all-on in case A (grass and daylight) |
| Commons, schools, clinic, shops, halls, parks | the 32 shared cells on the floor | about 22,800 m2. The space program's civic rows and parks need about 12,500 | in the services |
| Core reactor and switchboard | a vault in vacuum near the ring's axis | the space program's 4,000 m2 for a reactor pair | makes about 40 MW (case A) |
| Batteries | the underside | 2 Megapack-class units, about 30 m2 plus fire spacing (A, F18) | store 7.8 MWh |
| Feeders and ring main units | the deck's truss zone, where every main line runs (home-grid.md section 7) | 5 feeders at 11 kV | |
| Block substations | the underside, one per block of 16 homes | 31 units, about 230 m2 | |
| Data | splitters per block in the underside; the ring's data room in the hub | 31 PON ports, 1 leaf-spine switch, a few racks | a few kW, plus 8 to 11 kW a rack |
| Water and waste plant | the underside | about 2,000 m2 | 0.7 to 2 kW biological; 141 kW if all distilled |
| Air plant | the underside | 500 m2 | 145 to 186 kW while the backup machines run |
| Workshops and fabrication | the underside | about 5,000 m2 (4 m2 workshops and 6 m2 heavy industry a person) | 0.25 MW (0.5 kW a person, unsourced) |
| Storage | the underside | about 2,500 m2 at least; the underside has about 490,000 m2 more | |
| Freight | the underside's lanes and lifts, the hub's freight dock | about 500 m2 | |
| Fire water | the shield, through each block's main | 68 to 205 m3 a fire area | |
| Radiators | standing off the ring's shield, spinning with it | 0.25 km2 at case A all-on | |
| Shield | sealed cells on the ring's hull | 9.7 million t of water | |
| Hub, one per pair | still, between the two rings | 60 m across, 40 m long: docking collars, couplers, transfer cars, the pair's motors, the data room, the zero-g works | the mesh's ties |
| Works car | a still car in the train, or a ship alongside | rock for water alone: 2,700 to 5,000 t a year a ring | 69 to 134 kW of heat a ring, for water |
| Bow, the locomotive | the front of the train | the space program's bow rows (3.12): bays, Arrivals, the bridge, parking | |
| Stern | the back of the train | the main radiators, the jump's reactors, the mesh's backbone | |

**For Drum 1 as three cars (six rings)** (derived):
- 2,976 homes;
- six core reactors, about 240 MW all-on in case A, against 1.5's three RITM-200N-class units for
  84 MW, sized before the all-on rule of 1.8;
- 30 feeders and 186 block substations;
- 1.5 km2 of radiators at all-on;
- 58 million t of shield water.

The underside's spare room, nearly all of it, is the ship's warehouse, vehicle bays and shelter
space.


### 3.19 The colony module: a pair of 1 km rings and a locomotive (2026-12-15)

**What it has to be** (1.9):
- self-sufficient on its own, comfortably, genetically and in skills;
- able to leave the fleet and stay as a permanent colony;
- one of two left in every solar system the fleet colonises.

#### 3.19.1 How many people

The research is [D-colony-population.md](../reference/research/2026-12-15-ship-sizing/D-colony-population.md)
(D below). It asks three questions.

**Genetics: how many keep a population healthy for good?**

| Source | Figure | What it assumes |
|---|---|---|
| Frankham, Bradshaw and Brook 2014 (the sizes research, section 10) | an effective population of at least 1,000 keeps the ability to adapt | wildlife genetics |
| Human effective-to-census ratio, 0.60 to 0.66 measured, "Humans generally exhibit higher values (0.3–0.9)" (D, F6) | so 1,500 to 3,300 people (D, F7, derived) | an unmanaged population |
| Smith 2014, for a 150-year voyage: "anywhere from roughly 14,000 to 44,000 people", with 40,000 "safe" (D, F1) | 14,000 to 44,000 | "at least one severe population catastrophe" and no gene bank; in a later comment signed with his name he calls 10,000 "closer to reality" and 18,000 "ideal" (D, F2, a blog comment) |
| Moore 2002: 150 to 180 (D, F3) | 150 to 180 | strict pairing rules; a later simulation found such a crew arrives at about a third of its size, 20% of it inbred (D, F4) |

Real small founder groups show the cost of starting small (D, F8 to F10):
- **Tristan da Cunha:** 28 founders, and 36% of islanders asthmatic.
- **The Hutterites:** fewer than 90 ancestors, and more than 28 recessive diseases.

**A gene bank helps, but no source read puts a number on how many people it saves** (D, F11, a
negative finding). The plan carries one as insurance, not as a reason to send fewer people.

**Skills and industry: how many keep an economy running?**
- **Pre-modern survival:** Salotti's 110 is the figure for survival with no computers or robots,
  and half of everyone's time then goes to raising children, health and culture (D, F12 to F14).
- **A modern economy:** it has 867 detailed occupations in the US classification (D, F21). Small
  isolated peoples lose skills: the Polar Inuit lost the kayak and the bow when a plague killed
  everyone who knew them (D, F19).
- **O'Neill** put an economic space colony at "greater than 10,000" people (as cited by Metzger
  and others 2013, D, F15). Metzger argues robots close most of the loop, with chip-making the
  hardest part.
- **No published estimate gives the population a full modern economy needs without trade** (D, a
  negative finding).

**Growth: how fast a colony fills.** Years to grow by half again (x1.6), derived from D, F27:

| Growth a year | Years |
|---|---|
| The Hutterites' 4.15% in 1950, near the human maximum | 11 |
| 2% | 23 |
| 1% | 46 |

A population that grows fast from a small start stays genetically small (D, F6). So a colony starts
with enough people, rather than counting on growth.

**Recommended, Proposal:**
- **Found each module with about 10,000 people,** the figure Smith calls "closer to reality" and O'Neill's
  threshold for an economic colony.
- **That fills about two thirds of its 15,882 homes** (3.19.2), so it has room to grow for a
  generation or two. Children live with their parents until they claim plots of their own.
- **Alone,** a module clears the genetic floor of 1,500 to 3,300 several times over.
- **Two in a system, about 20,000 people,** sit inside Smith's 14,000 to 44,000, and the way gate
  adds Earth.

#### 3.19.2 The rings: the bulk drum, one pair

**The ring is the 1 km drum** (3.16), held to 1.2 radii long so it keeps the same margin for spin
stability as the sector ring (3.17.1). One drum size then serves both the fleet's bulk and every
colony, which keeps the design simple.

| | One ring | The pair |
|---|---|---|
| Radius x length | 1,000 x 1,200 m | two rings, a 60 m hub and two 10 m gaps: 2,480 m long, 2.04 km across at the hull |
| Spin | 0.95 rpm, inside NASA's 1975 "<= 1 rpm" (C, F1) | the two rings spin opposite ways |
| Homes on the grid | 7,941 | **15,882** |
| Drum floor | 7.54 km2 | 15.1 km2 |
| Sideways push walking at 1.4 m/s | 2.8% of g, half the sector ring's | |
| Hull speed | 101 m/s | |

All derived with the 2026-12-15 sizing scripts.

**For comparison, a pair at exactly 1 rpm** (895 x 1,074 m) holds 12,904 homes. That is still a
comfortable colony, but it is a third drum size.

**Mass** (derived):
- **Floor, soil and contents:** about 30 million t a ring.
- **Shield, at 10 t/m2 for 5 mSv a year (1.5):**
  - on each spinning ring (question 18): 142 million t a ring, 17,900 t a person;
  - on a still shell around the pair: 227 million t, 14,300 t a person, about 20% less.
- **The hull wall,** from the drum-limits finding's rim formula at a working strength of half the
  material's strength:

  | Hull material | Shield on a still shell | Shield on the ring |
  |---|---|---|
  | Steel | 4.1 t/m2 | 7.0 t/m2 |
  | Carbon composite | 0.18 t/m2 | 0.30 t/m2 |

  *Checked against the code 2026-12-17 (the ship generator, `crates/humanity-ship/src/ship_gen/`):*
  with 3.20.3's structural steel, S690QL working at 355 MPa by NASA-STD-5001B's factors, the
  steel wall with the shield on the ring is 6.9 t/m2. The 7.0 above was worked at about 350 MPa.

  At this radius a steel hull carrying its shield is heavy. A composite hull makes the difference
  small.
- **Spin energy:** about 42 GWh a ring bare, and about 240 GWh with its shield, so spin-up takes
  weeks of the colony's own reactors.

**Power for the pair** (derived from 3.18.1's per-home figures):

| Case | Every home at full power | Average |
|---|---|---|
| Near its star, sunlight piped in (where a colony lives) | 365 MW | 32 MW |
| The mirrors lost: the gardens under lamps, everything else dark except daylight-level light | 883 MW | |
| Everything under lamps (case A) | 1,268 MW | 602 MW |

- **Recommended, Proposal: size the reactors for the middle row, about 900 MW.** That means about
  17 RITM-200N-class units or 12 NuScale modules (the sizes research, 8.2). Food then always
  grows, even if the mirrors fail.
- **Radiators** for that case: about 5.5 km2 of fin (derived, 6.2 m2 a kW).

#### 3.19.3 The locomotive

It holds everything that does not spin:
- **Bays, halls and parking:** the space program's bow rows for 15,882 people (3.12), with its
  allowances of 1.4 for circulation and 10% for structure:

  | What | As the rows list it | Gross |
  |---|---|---|
  | The bridge, the Arrivals hall, 8 shuttle bays, 4 ferry bays, 2 freighter bays, 2 heavy-lift bays, 8 mech bays and 32 drone bays | 50,400 m2 | 50,800 m2 |
  | 795 parking spots for private craft (one for every 20 people, 1.5's decision 5) | 159,000 m2 | 159,000 m2 |

  On decks 15 m apart in a cylinder **200 m across**, that is about 9.5 decks: **about 143 m long**
  (derived; the bow's own model, 3.12). The parking is three quarters of it.

  *Corrected 2026-12-17 (the ship generator, rung 0):* the space program's allowances apply only
  to a row it marks `net = true`, and of the bow rows only the bridge is. A bay's area is already
  the whole deck its craft and clearances take, and so is a parking spot's. Until this date the
  table applied them to every row (77,600 and 244,900 m2, about 15 decks and 220 m long).
  `colony-locomotive.js` was corrected the same day; the generator reads the rows from
  `data/ship/space_program.toml` itself.
- **The works,** which is 3.18.7's works car carried along. It processes rock for water at 87,000 to
  159,000 t a year, with 2.2 to 4.3 MW of heat. It also refines metal, makes plastics from CO2 and
  water, and builds the colony's next rings. Its floor area has no source yet.
- **The drive,** for manoeuvring along the axis (3.14). Its size has no source yet.
- **The way gate's core,** carried, with the gate built on arrival from local rock by the works.
  Its size is a game choice, because the gate is fiction.

**The whole module is about 3 km long and 2 km across:** the locomotive (143 m of decks, plus the
works and the drive), the 2,480 m pair, and the radiators standing off the rings.

#### 3.19.4 Two to a solar system

**Two modules in one system are one population.** People move freely between them by shuttle, so
for genetics they count together: 31,764 homes in all.

**Each is the other's lifeboat.** A module has 950 m2 of drum floor a person, so the people of a
failed module can double up in the other until it is repaired.

**The way gate adds Earth's gene flow and trade.** Each module is still planned to stand alone,
because a gate can fail.

**How the fleet carries them:** two colony modules ride in the mothership's train as cars, each
behind its own locomotive. At the new system they uncouple, and the fleet jumps on. The fleet
needs two modules for every system it means to colonise, built as the fleet grows.

### 3.20 Colony modules of 100,000 and 1,000,000, and what the hull is made of (2026-12-16)

His three questions, 2026-12-16:

> "What if we size the colony module for 100,000 people? 50k per drum. How big would things be
> then? How thick would the ring floor/shell be? What would be the proper metal alloy to use for
> the shell/super structure?"

> "Why are the drums equal in radius/length? Why not more drastic rings with like a 10km diameter?"

> "What if we move each colony module up to 1 million homes? 500k per ring"

Everything here is **derived**, unless a source is named, with these scripts from
[the sizing research](../reference/research/2026-12-15-ship-sizing/README.md):
- `colony-any-size.js` (the rings);
- `ring-shapes.js` (the shapes);
- `hull-materials.js` (the walls);
- `colony-locomotive.js` (the locomotive).

The materials research is
[E-hull-materials.md](../reference/research/2026-12-15-ship-sizing/E-hull-materials.md) (E
below). The generator that draws all three sizes side by side in zone colours is planned in
[ship-generator.md](ship-generator.md).

#### 3.20.1 Three sizes side by side

Every ring is held to 1.2 radii long (3.17.1) on the homestead grid, at 950 m2 of drum floor a
person.

| | 10,000 (3.19) | 100,000 | 1,000,000 |
|---|---|---|---|
| A ring, radius x length | 1,000 x 1,200 m | 2,465 x 2,958 m | 7,765 x 9,318 m |
| Homes a ring | 7,941 | 50,000 | 500,395 |
| Spin, and one turn | 0.95 rpm, 63 s | 0.60 rpm, 100 s | 0.34 rpm, 3 min |
| Hull speed | 101 m/s | 157 m/s | 277 m/s |
| Sideways push walking at 1.4 m/s | 2.8% of g | 1.8% of g | 1.0% of g |
| Air pressure at the axis, against the floor's | 94% | 86% | 63% |
| Air a person | 565 t | 1,290 t | 3,460 t |
| The pair: length, and across at the hull | 2.5 km, 2.04 km | 6.0 km, 4.97 km | 18.7 km, 15.57 km |
| Drum floor, one ring | 7.5 km2 | 45.8 km2 | 455 km2 |
| Floor, soil and contents, the module | 0.06 billion t | 0.36 billion t | 3.6 billion t |
| Water shield on the rings, and a person's share | 0.28 billion t, 17,900 t | 1.7 billion t, 17,000 t | 16.7 billion t, 16,700 t |
| The same on a still shell | 0.23 billion t, 14,300 t | 1.33 billion t, 13,300 t | 13.0 billion t, 13,000 t |
| Spin-up of both rings with shields, at the all-on power near the star | 1.8 months | 4.2 months | 12.9 months |
| Power, every home on, near the star | 0.37 GW | 2.3 GW | 23 GW |
| Power, average near the star | 0.03 GW | 0.2 GW | 2.0 GW |
| Power, food under lamps if the mirrors fail | 0.88 GW, 12 NuScale-size modules | 5.6 GW, 73 | 55.6 GW, 723 |
| Radiators for that case | 5.5 km2 | 34 km2 | 345 km2 |
| Rock a year, for water alone | 87,000 to 159,000 t | 0.55 to 1.0 million t | 5.5 to 10 million t |
| The locomotive | 200 m across, about 143 m long | 300 m across and about 386 m long, or 500 m and about 139 m | 1 km across and about 347 m long, or the craft berth in the end caps |

**What changes as the ring grows:**
- **The spin gets gentler.** The 1,000,000 ring pushes a walker sideways a third as hard as the
  10,000 ring. All three sizes are inside NASA's 1975 limit of 1 rpm (3.17.1).
- **The air gets tall.** At the 1,000,000 ring's axis, 7.8 km above the floor, the pressure is 63%
  of the floor's, like the air on a high mountain (derived for air at 15 C throughout). Air that
  deep could make clouds and weather of its own. Nobody here has modelled that; it is a question
  for the weather work, not a finding.
- **The shield a person hardly changes:** about 17,000 t at every size. A drum held to the same
  shape keeps the same ratio of skin to floor, and the floor a person is fixed.
- **Power, heat and the works grow with the people.**
- **The hull grows faster than the people** (3.20.3).
- **The locomotive outgrows its shape.** At 1,000,000 the parking for 50,000 private craft is
  15.4 km2 of decks with allowances. Either the locomotive is 1 km across, or the craft berth in the
  rings' end caps, 15.5 km across.

**What the bigger modules buy:**
- **Genetics:** 10,000 founders already pass the tests of 3.19.1 at their low end. 100,000 is 2.5
  times Smith's "safe" 40,000 (D, F1). Two modules in a system make 200,000.
- **Skills:** this is the real gain. The division of labour is limited by the size of the market
  (D, F20), and small isolated populations have lost technology (D, F19). So a town of 100,000
  can keep far more of a modern economy's 867 occupations (D, F21) alive than one of 10,000.
- **1,000,000** is the population of a small country. The figure is also the one Mars plans name,
  which D, F17 calls a plan figure, not an economic analysis.

#### 3.20.2 How thick the floor and the shell are

**The stack, outward from the grass** (home-grid.md section 7). It is the same at every size,
because the floor is at 1 g in every ring:

| Layer | Thickness | Mass a m2 |
|---|---|---|
| The deck: 1.2 m of soil and drainage, the deck plate, 3.5 m of trusses with every main line in them | 5 m | about 4.0 t with the homes on it (the sizes research, section 6) |
| The underside, clear | 13 m | air, and what is stored there |
| The floor zone: an inner bottom over the hull's frames, with tanks | 2 m | 5 m if question 43 is a yes: the girders that hold the hull against the air are that deep |
| **The hull** | **depends on the material and the size (3.20.3)** | |
| The shield, if it rides on the ring (question 18) | about 10 m of water, or 10.9 m of ice | 10 t |

**So from the grass to the outside of the shield is about 31 m, plus the hull.**
- **The deck does not grow with the ring.** It carries soil and homes at 1 g, whatever the radius.
- **The hull does.** Its wall carries everything pressing outward (the air, the floor and the
  shield) and also its own spinning weight. That weight grows with the radius until the wall
  can hold only itself: the drum-limits finding's widest drum.

#### 3.20.3 The hull, and which alloy

**At these sizes the wall's own weight is the problem.** A spinning wall pulls on itself with a
stress of its density times g times the radius (E's table):
- **Steel:** 79 MPa at the 1 km ring, 191 MPa at 2.5 km, 599 MPa at 7.8 km.
- **Against its strength:** a good structural steel works at about 350 MPa.

**The wall in each material, with the shield on the ring** (`hull-materials.js`). Working stress
is NASA-STD-5001B's habitable-module factors, the lesser of yield / 1.65 and ultimate / 2.0, as E
applies them. The load is the air and about 4.0 t/m2 of floor, plus the shield's 10 t/m2. With the
shield on a still shell instead, every wall is about 60% of these.

| Material (source) | Widest drum, holding only itself | 10,000 (1 km) | 100,000 (2.5 km) | 1,000,000 (7.8 km) |
|---|---|---|---|---|
| Maraging steel C-250, typical (E, F1) | 11.4 km | 30 cm, 2.4 t/m2 | 84 cm, 6.7 t/m2 | 6.5 m, 52 t/m2 |
| Maraging steel T-250, cobalt-free, typical (E, F4) | 12.1 km | 28 cm, 2.2 t/m2 | 78 cm, 6.3 t/m2 | 5.5 m, 44 t/m2 |
| Titanium alloy Ti-6Al-4V, minimum (E, F9) | 10.2 km | 60 cm, 2.7 t/m2 | 1.7 m, 7.8 t/m2 | 17.4 m, 78 t/m2 |
| Aluminium-lithium 2195-T8, minimum, thin plate only (E, F11) | 10.7 km | 95 cm, 2.6 t/m2 | 2.7 m, 7.4 t/m2 | 24.1 m, 65 t/m2 |
| Aluminium 2219-T87, minimum (E, F10) | 7.6 km | 1.3 m, 3.7 t/m2 | 4.1 m, 11.7 t/m2 | cannot hold itself |
| High-strength steel S690QL, 100 to 200 mm (F-structure F2) | 4.6 km | 88 cm, 6.9 t/m2 | 3.6 m, 28.4 t/m2 | cannot hold itself |
| Basalt fibre composite, along the fibres only (E, F30) | 32 km | 38 cm, 0.8 t/m2 | 98 cm, 2.0 t/m2 | 3.7 m, 7.7 t/m2 |
| Aramid fibre composite (drum-limits F4) | 63 km | 30 cm, 0.4 t/m2 | 74 cm, 1.0 t/m2 | 2.6 m, 3.4 t/m2 |
| Carbon fibre composite, T700S (drum-limits F5) | 83 km | 19 cm, 0.3 t/m2 | 48 cm, 0.7 t/m2 | 1.6 m, 2.5 t/m2 |

**Reading the table:**
- **Mass a square metre is what matters,** not thickness. The three best metals (maraging,
  titanium alloy and aluminium-lithium) all land near 6 to 8 t/m2 at 2.5 km. Plain high-strength
  steel is four times that, and composites a tenth.
- **The values are typical or minimum figures, not design allowables,** which would be lower
  (E, open question 5).
- **No real plate is this thick.** The welded 260-inch rocket case was 18.5 mm (E, F8). A real hull
  is a stiffened shell of many plates, or plates and cables, which the structural solver sizes
  (ship-geometry.md section 5). Kalpana One adds "Cables passing completely through the interior"
  to "reduce hull material strength requirements" (E, F19).
- **The 100,000 module's hull would weigh** (shield on the rings, with the end caps treated like
  the wall):
  - maraging steel about 1.1 billion t; titanium alloy 1.3; aluminium-lithium 1.25;
  - S690QL steel 4.8;
  - carbon composite 0.13, aramid 0.17, basalt 0.34.
  - For scale, the module's shield is 1.7 billion t and its floor 0.36.

**What real and studied habitats chose** (E):
- **SP-413's Stanford torus:** aluminium, a 2.1 cm skin (F16). It would have preferred titanium,
  and chose aluminium "only because information concerning titanium processing is somewhat less
  definite" (F15).
- **O'Neill (1974):** steel cables at a 150,000 psi working stress, for a 3.2 km radius (F17).
- **MIT (1976):** steel, AISI 4130, because aluminium needed 10 to 15 times the thickness (F18).
- **Kalpana One (2007):** names no alloy at all (F19, a negative finding).
- **The space station's US, European and Japanese modules:** 2219-T87 aluminium, 3 to 5 mm walls
  on a grid of ribs (F20).

**Each material's catch** (E):
- **Maraging steel,** the strongest weldable metal family here (typical yield 1,420 to 2,344 MPa,
  F1):
  - every grade cracks under stress in humid air, and high humidity did more harm than salt water
    (F6). This hull would sit beside farms and a water shield;
  - the welded 260-inch case burst at 56% of its proof pressure, from defects under weld repairs
    (F8);
  - it needs an ageing bake at 480 to 510 C after welding (F2). Nobody has done that at a drum's
    size (E, open question 2);
  - **molybdenum** (derived from F22): iron asteroids hold 7.2 ppm. The 100,000 module's hull in
    C-250 holds about 55 million t of molybdenum. Getting that from asteroid metal means refining
    about 7.7 trillion t of it, 6,700 times the hull's own mass (T-250's 3%: about 4,200 times). So a
    maraging hull needs molybdenum from a richer source, or a grade without it (E, open question 1).
    Nickel and cobalt are no problem: asteroid metal has plenty (F24).
- **Titanium alloy:** there is no titanium in asteroid metal (F23). It comes from silicates and
  oxides such as lunar ilmenite (F15). The newer FFC-Cambridge electrolysis takes 17 to 33 kWh a kg,
  against about 50 for today's Kroll process (F27).
- **Aluminium-lithium:**
  - registered only as plate up to 0.499 in on the page read (F11);
  - asteroids hold about 1% aluminium, so its source is the Moon's highlands, as in SP-413 (F28);
  - the lithium supply was not searched.
- **High-strength steel:** carbonyl refining turns asteroid iron-nickel into pure iron and nickel
  to mix as wanted (F26). But at 2.5 km it is four times the best metals' mass, and past 4.6 km it
  cannot hold itself.
- **Carbon fibre:** 148 kWh a kg of fibre on site (F29), from a precursor that is about 26%
  nitrogen, which asteroids hold little of.
- **Basalt fibre:** 1,310 MPa along the fibres, only 49.8 MPa across them (F30). So a real layup,
  with fibres running both ways, is weaker than the table's row.

**Recommended** (Proposal; question 21):
- **The 1 km ring (10,000): high-strength steel of the S690QL class.** It is 6.9 t/m2 with the
  shield on, its bulk is the iron and nickel that asteroid metal holds, and it is the
  best-understood way to build.
- **Past about 2.5 km: a fibre composite hull, carbon first.** It is 0.7 t/m2 at 2.5 km and
  2.5 t/m2 at 7.8 km. The metals are 6 to 12 t/m2 at 2.5 km and 44 to 78 t/m2 at 7.8 km, and each
  light metal's key ingredient (molybdenum, titanium, lithium) is missing from asteroid metal. The
  composite's costs are energy and nitrogen.
- **If the 2.5 km hull must be metal:**
  - **Maraging steel** is the lightest metal, but only with a molybdenum source, dry air on every
    surface of it, and every weld inspected.
  - **Otherwise titanium alloy,** which SP-413 would have chosen if its refining had been proven.
- **No metal at 7.8 km.** The best is 44 t/m2 with the shield on; two of the table's metals cannot
  hold themselves there at all.
- **The ribs and frames are of the same material as the wall they stiffen.** The station machines
  its ribs into its 2219 wall as one grid (F20).
- **In the game the material is a field of the ship's order** (ship-generator.md section 3). Every
  material can be tried, and one past its limit is refused with the reason.

#### 3.20.4 Why the drums are about as long as they are wide

**A drum wraps its floor and its two end caps.** Shield and hull cover both:
- **For a drum of radius R and length L,** that is 1 + R/L square metres of skin for every square
  metre of floor.
- **A long drum is cheapest,** but a free drum longer than about 1.3 radii tumbles (3.17.1).
- **So about 1.2 radii is the cheapest shape that spins stably.**

**For the same floor as 50,000 homes,** 47.5 km2 (`ring-shapes.js`):

| Shape | Skin a m2 of floor | Air a m2 of floor | Spin |
|---|---|---|---|
| Drum 2,465 m in radius, 3,067 m long (1.24 radii) | 1.80 m2 | 1.48 t | 0.60 rpm |
| Drum 3,500 m, 2,160 m long (0.62 radii) | 2.62 m2 | 2.10 t | 0.51 rpm |
| Drum 5,000 m (10 km across), 1,512 m long (0.30 radii) | 4.31 m2 | 3.00 t | 0.42 rpm |
| Drum 10,000 m, 756 m long (0.08 radii) | 14.2 m2 | 6.00 t | 0.30 rpm |
| Roofed band, 5,000 m radius, 1,512 m wide, its roof 100 m up | 2.13 m2 | 0.12 t | 0.42 rpm |
| Tubes side by side, the floor across each one | 3.14 m2 or more | | |

**So a 10 km ring is fine in two forms:**
- **A drum 1.2 radii long:** 10 km across and 6 km long, holding about 206,000 homes a ring
  (derived on the grid). Its hull must be a composite: steel's own spinning weight there is 386 MPa,
  more than it can work at. Carbon is 0.92 t/m2 with a still shield and 1.56 t/m2 with it on.
- **A roofed band,** like a torus with a flat floor: about as much skin as the stable drum and a
  twelfth of its air, but a low sky instead of the far side overhead.

**A 10 km ring holding only 50,000 is a short, wide drum.** Its two end caps make up most of its
skin, so it costs 2.4 times the shield of the stable drum for the same floor.

### 3.21 A glass roof close to the floor, instead of end caps (2026-12-16)

His idea, 1.10: "not having the flat caps but instead domes or whatever over the ring somewhat close
to the surface. Maybe like a glass dome with ribbing for functionality and strength? Like
transporting repair crews. I figure a single smooth sheet of whatever glass isn't a good idea."

Every figure is **derived** by `glass-roof.js` in
[the sizing research](../reference/research/2026-12-15-ship-sizing/README.md) unless a source is
named. The glass, light and access research is
[F-glass-roof.md](../reference/research/2026-12-15-ship-sizing/F-glass-roof.md) (F below). The
worked example is the 1,000,000 ring: 7,765 m in radius, 9,318 m wide, 0.34 rpm.

#### 3.21.1 What changes

- **The ring becomes an open band.** A roof covers the floor a few tens of metres up. From the roof
  to the axis is empty space, and so are both ends of the ring.
- **The end caps go.** Each edge of the band gets a wall as high as the roof, about 66 m, instead of
  a disc 15.5 km across.
- **The view stays grand.** Looking up through the ribbed glass you see the far side of the ring
  arching overhead across empty space, and the dark through the open ends. How clear it looks
  depends on the shield (3.21.4). In the full drum the same far side is seen through 15.5 km of
  air, hazy blue like distant mountains.
- **The weather goes.** With 55 m of air instead of 7.8 km there is no room for clouds.

#### 3.21.2 Why it cannot be one sheet, or one vault

He is right that one smooth sheet is a bad idea, and the reason is the size of the push. Air at
1 atm presses on every square metre of roof with 10.3 tonnes-force.
- **A roof that curves (a vault) carries the push as a pull along its curve.** The pull per metre
  is the pressure times the curve's radius.
- **A shallow vault across the whole 9,318 m width has a huge radius,** so a huge pull:

| One vault across the width, rising | Its curve's radius | Pull per metre | Carbon composite needed |
|---|---|---|---|
| 100 m | 108.6 km | 11,000 MN | 8.6 m thick |
| 500 m | 22.0 km | 2,220 MN | 1.7 m |
| 2,000 m | 6.4 km | 650 MN | 0.5 m |
| 4,659 m, a half circle | 4.7 km | 470 MN | 0.37 m |

- **Close to the surface means many small vaults.** Only a roof kilometres high can be one vault,
  and that is a tube round the ring, the Stanford torus's shape. Small spans keep the radius small
  and the pull small.

#### 3.21.3 A greenhouse at ship scale

The way real big roofs are built (F, F17, F22, F34) is the answer at ship scale too: many small vaults side by
side, each a grid of ribs with glass panes between them, the low lines between vaults (the
gutters) carried on columns.

**How it sits on the grid:**
- **Valleys over the cross paths.** The vaults run along the axis, the ring's whole 9.3 km width, each
  one a long barrel parallel to the spin axis (corrected 2026-12-18: this line said "along the
  ring", which reads as around it; the generator builds them along the axis, as the research
  `docs/reference/research/2026-12-18-band-roof-forms/` found). Each spans one block
  around the ring, 142.8 m between cross paths. So the columns stand on the paths, never on a home.
- **Gutters 30 m up,** on columns every 21 m along each cross path. Under them there is room for
  three-storey homes, trees and the taller special buildings (1.6).
- **Each vault rises 36 m more,** a quarter of its span. The crown is 66 m above the grass.
- **Ribs every 2 m along the vault,** with panes between them.

**The loads** (one rib every 2 m; columns every 21 m along each valley):

| Vault span and rise | Pull per metre | One rib carries | Rib in steel / carbon, per m2 of roof | Roof a m2 of floor | Air, average depth | One column holds |
|---|---|---|---|---|---|---|
| 48 m, 12 m | 3.0 MN | 6.1 MN | 67 / 4 kg | 1.16 m2 | 8 m (plus 30) | 10,400 t-force |
| **142.8 m, 36 m** | **9.0 MN** | **18.1 MN** | **200 / 11 kg** | **1.16 m2** | **25 m (plus 30)** | **31,000 t-force** |
| 142.8 m, 71 m, a half circle | 7.2 MN | 14.5 MN | 160 / 9 kg | 1.57 m2 | 56 m (plus 30) | 31,000 t-force |
| 300 m, 75 m | 19.0 MN | 38.0 MN | 420 / 23 kg | 1.16 m2 | 52 m (plus 30) | 65,000 t-force |

- **The columns hold the roof down.** The air pushes the roof toward the axis, so with air alone
  each column holds it like a tent's guy rope and passes the pull down to the hull. With the
  water shield on (3.21.4) the balance changes.
- **What carries the air's push on the hull to the columns (2026-12-23, Proposal, question 43).** The hull's steel is sized for the weight in
  the ring, not for the air, which pushes it out with 10.3 t a square metre between the columns. The steel ship's stand 222 m apart
  along the ring, and holding the push over that distance would make a ring a third heavier than we count. With **a vault over every
  street** (74 m wide, rising 18.5 m) it is 7%, on girders 5 m deep under the hangar halls' floor. **The columns stand along the
  back fences,** two to a plot, and go on down between the halls to the girders, so no street or hangar hall has one in it.
  The members, the weights and the check: [the ring's frame](../reference/research/2026-12-23-ring-frame/README.md).
- **The panes are small and layered,** the way every pressure window is built (F, F1 and F5: the
  station's Cupola and NASA's standard for glass). Each has two pressure panes, either able to hold
  the air alone, an outer debris pane and an inner scratch pane, all replaceable.
  - **How thick:** at 1 atm a pane must be about 4 to 8% as thick as the gap it spans: 2 to 4 cm
    across 0.5 m, SP-413's rib spacing, and 9 to 16 cm across 2 m (F, F16, derived).
  - **So:** between the main ribs every 2 m, light mullions every 0.5 m hold panes 0.5 m wide. The
    two pressure panes weigh about 100 to 180 kg a square metre.
  - **Why so careful:** glass breaks without warning, and its flaws grow slowly in damp air, which a
    farm has. NASA designs it for three times its load and proof-tests every pane (F, F5, F6).
- **The seals need spacecraft practice.** Biosphere 2, the largest sealed glass building, leaked
  65% of its air a year at 150 Pa. The same holes per square metre at 1 atm would lose more than
  this roof's whole air every year (F, F20 and F21, derived, rough). So the joints get double
  seals, as windows do.
- **The ribs and gutters carry the repair crews,** as he pictured. Windows in space are pitted all
  the time: the Shuttle's took 1,385 impacts over 43 missions, and 76 panes were replaced (F, F10).
  Real glazed vaults are kept by machines on their ribs: at Leipzig a cradle runs along the apex of
  a 25,000 m2 glass vault and lowers a robot onto the panes, which hang under its outside steel
  ribs (F, F34). The space station's arm rides a rail car along the truss to fixed work sites
  (F, F36). So here:
  - each gutter is a rail 9.3 km long for maintenance cars;
  - cradles ride the ribs across the vault to any pane;
  - a failed pane is first covered with a pressure cover, as on the Cupola, then its frame lifted
    out and a spare set in (F, F1, F36).

**The ribs, larger panes and the view (2026-12-20, Proposal).** The operator, under the band roof at
night: "Can we make the railings dark or something? While they're bright they make it almost
impossible to see outside the roofs." Then: "Do they have to be 2m spacing or is there a way to
have larger windows?" The arithmetic is the band roof research's
[follow-up of 2026-12-20](../reference/research/2026-12-18-band-roof-forms/README.md#follow-up-the-ribs-larger-panes-and-the-view-toward-the-ends-2026-12-20)
(`rib-view.js`), for the steel ship's 225 m vaults (39 MN a rib).
- **Dark, as asked:** black or dark bronze, the finish real glass walls use where people look out
  (with ship-gen).
- **Depth hides the sky, not spacing.** The rib drawn today, an I section 0.4 m wide and 0.9 m deep,
  hides 20% of the sky straight through it but 65% at 45 degrees, and toward the ring's ends
  everything below 31 degrees, which is why the roof reads as a white sheet from the floor.
- **With the air in, every rib is in pure tension** (a round vault under pressure pulls evenly; the
  panes' own 1 to 2 kPa is a sixtieth of the air's push), so it needs no depth: a round bar of the
  same steel, 37 cm across, hides 19% straight up and, for a line crossing the bars, 26% at 45
  degrees and 37% at 30, and lets the sky show toward the ends from about 11 degrees, near where
  the glass itself stops passing light (24% at 20 degrees). (Corrected 2026-12-20: this line said
  19% at any angle and 15 degrees; that holds only along the bars' own way, 1.21.) A maraging steel
  bar, 23 cm, hides 11%; bars every 4 m, 53 cm, hide 13%.
- **Without its air** (before a ring is filled, or after a breach) the roof must stand as arches
  under its own weight, and a 37 cm bar buckles at about that load. So a deep arch every 21 m, over
  each pair of columns, carries the roof then (a judgement, sized in the generator's structural
  rung).
- **Larger panes cost glass.** A pressure pane is 4 to 8% as thick as its span, and the hull follows
  the load (1.14):

| Panes | Each pressure pane | Mullions hide | A home's mass | A home's energy |
|---|---|---|---|---|
| 0.5 m (as planned) | 2 to 4 cm | about 10% | as now, 21,100 t | as now, 30.8 GWh |
| 1 m | 4 to 8 cm | about 5% | +2.5 to 4.9% | +3.4 to 6.8% |
| 2 m (between the bars, no mullions) | 8 to 16 cm | none | +7 to 15% | +10 to 20% |
| 4 m (bars every 4 m) | 16 to 32 cm | none | +17 to 35% | +24 to 47% |

- *Recommended first:* slim bars every 2 m, dark, with the deep arches, and the panes kept at
  0.5 m.
- **Decided 2026-12-20: the bigger panes** (question 39). His words: "I think we should go with the
  bigger panes. What do you mean by no strips? Just less metal in the panes? The better view might
  be worth it despite the extra cost." Then, asked which: "Let's proceed with the 2m ones."
  - **Slim round bars every 2 m**, dark bronze, each with a seat along it for the panes' edges and
    their double seals.
  - **Panes 2 m wide, spanning bar to bar,** so no mullions: between two bars the glass is one clear
    sheet, with only a thin sealed seam where two panes meet along the arch, every few metres
    (a judgement: panes about 2 by 3 m). Each pressure pane is 8 to 16 cm thick, still two of them,
    either able to hold the air alone, with the debris and scratch panes.
  - **The deep arches every 21 m** carry more without the air: the panes weigh 3.9 to 7.8 kPa
    under 1 g, still a thirteenth or less of the air's push, so with the air in every bar stays in
    tension.
  - **What the sky looks like:** the bars hide 19% straight up and along their own way, and nothing
    else does, against 30% straight up and most of the sky at a slant before; a line crossing them
    loses 26% at 45 degrees and 37% at 30, and toward the ends the stars show from about 11 degrees
    up, where the glass itself fades. (Corrected the same day: this line said 19% at any angle
    and 15 degrees, 1.21.)
  - **What it costs, the steel ship with one disc and the steel spine (1.19):** 0.79 to 0.84 Gt
    instead of 0.72, about 1,185 to 1,294 TWh instead of 1,051, 34.7 to 37.9 GWh a home instead of
    31 (derived: `rib-view.js`'s +7.4 to 14.8% mass and +10.2 to 20.3% energy a home, with the
    hull following the load, and the spine's 14 Mt and 28 TWh).
  - **Checked against the generator 2026-12-21:** 0.89 Gt. `rib-view.js` added only the thicker
    glass; the generator counts the roof whole, the glass, the 38 cm round bars and the deep
    arches, 1,240 kg a square metre of roof (1.32 t a square metre of floor against the 0.3 t
    judgement before), and the hull follows it to 55.6 kPa and 722 mm (`ship-generator.md`,
    section 3).

#### 3.21.4 The shield and the light

**The roof must carry the shield itself.** With no end caps, a person on the floor sees space
through the two open ends of the ring. About half of the space radiation reaching the floor would
come straight through those ends without crossing the far side: 50% at the middle of the band,
65% at its edge (derived, for any ring 1.2 radii long; counting directions by their flux through
the floor instead gives 53% and 64%). So the roof needs the same 10 t/m2 shield as the rest.

**The water sits between two glass skins, in sealed cells.** On a curved vault loose water would run
down to the gutters, and a leak must empty one cell, not the roof.

**Water on the roof nearly cancels the air's push.** 10 t of water on a square metre of roof weighs
97.5 kPa; the air pushes with 101.3 kPa.
- **At the crown** the glass feels the difference, 3.8 kPa.
- **On the steep sides,** 54 degrees at the gutter, the water presses less squarely: the glass feels
  43 kPa, and the cell walls and ribs carry 78 kPa down the slope.
- **Over a square metre of floor** the curved roof holds 1.16 m2 of water, 113 kPa against the air's
  101.3: the water wins slightly, and each column is pushed with about 3,600 t-force instead of
  pulled with 31,000.
- **Built for either one alone:** a leak of air leaves the water, pushing a column with about
  34,600 t-force and pressing the vaults down, a buckling case for an arch; a drained roof leaves
  the air's full 31,000 t-force pull.

**But light through water changes colour.** Pure water absorbs red. Through 10 m of it, 91% of blue
light passes (450 nm), 57% of green (550 nm), 3% of red (650 nm) and 0.2% of deep red (700 nm),
from Pope and Fry's measurements (F, F28, derived).
- **The view:** from below, the roof looks deep blue, and the far side, seen through two such roofs,
  blue on blue.
- **The crops** need red, so they grow under lamps hung from the ribs, as they would between the
  stars anyway (3.18.1). The glass is for the view.

**Without water: a still shield.** SP-413 kept its shield off its spinning torus, because "rotating
the massive shield would produce high stresses that would require a much stronger structure" (F,
F24). It let light in through mirrored chevrons, which pass light but no view (F, F25).
- **A still shell around the whole ring, ends included,** would leave the glass clear: the far side
  in its true colours, and the hull carrying a fraction of the load (3.21.7).
- **Question 18 recommends the shield on each spinning ring instead,** for its own reasons: a shield
  passing a spinning hull a few metres away is the failure mode Kalpana One warns of. The roof
  follows whichever he picks.
- *Since 2026-12-18:* the band-roof research and 3.22.11 propose a third way. The shield stays on
  each spinning ring's hull, and still discs (their faces reaching to skirts over the end rings)
  and collars cover the open ends, so the roof is clear glass holding only air. *Since
  2026-12-19* (question 31) the rings are bare, and since 1.16 nothing holds shield water.

#### 3.21.5 Domes instead of vaults, and domed caps on the drums

- **The open band spins more steadily than the drum.** With no caps, all its mass is near the rim:
  its spin axis has 1.61 times the cross axis's inertia, against 1.32 for the drum with flat caps,
  and it would stay stable up to about 2.4 radii long (derived). The plan keeps 1.2 radii.
- **Domes over each block** pull half as hard as a vault of the same radius (a sphere carries its
  pressure both ways). But round domes leave gaps between them that need their own covers. Vaults
  tile a band; domes tile a band only as a geodesic grid of many small domes, the Eden Project's way
  (F, F17).
- **For the rings that keep end caps, domed caps are what pressure vessels use** (F, F38 to F41): a
  flat plate carries pressure by bending, and an unstiffened flat cap 15.5 km across would be 120 to
  220 times thicker than a half-sphere (derived). But a big dome on a drum adds length:
  half-sphere caps on the 1,000,000 ring would make it tumble. Its spin axis must have the most
  inertia; with flat caps it has 1.32 times the cross axis's, with half-sphere caps 0.70 (derived,
  thin shells carrying the floor and shield). So a drum's caps stay flat, held by spokes and cables
  like a wheel, or become shallow domes with the drum shortened to match.

#### 3.21.6 Heat: the roof is a radiator

Through the open ends about half of the roof's view is cold space (derived), and glass radiates
heat well.
- **Bare glass at 20 C** would lose about 190 W a square metre: 99 GW from the ring, more than three
  times the 27.8 GW its lamps make (half the module's 55.6 GW, 3.20.1). The glass's emissivity, about 0.9, is from memory, to
  check.
- **So the roof's coating is a heat control.** At an emissivity of about 0.25 the roof carries away
  all the lamp heat, in place of most of the ring's radiators (3.18.4). A low-emissivity coating,
  about 0.1 (also from memory), keeps the heat in.
- **A cold roof gathers dew** from the farm's damp air, and the panes' flaw growth must allow for it
  (F, F5).
- **In the full drum** the end caps hold the heat in behind their shield.

#### 3.21.7 What the roof saves, and what it costs

One ring of the 1,000,000 module, the full drum against the greenhouse roof:

| | Full drum, flat caps | Greenhouse roof |
|---|---|---|
| Air | 1.73 billion t, 3,460 t a person | 0.031 billion t, 61 t a person |
| The nitrogen in that air | 1.31 billion t | 0.023 billion t |
| Rock to get it from, at Bennu's 0.24% nitrogen (B, F3) | 545 billion t | 10 billion t |
| Skin to shield | 837 km2, 1.84 m2 a m2 of floor | 989 km2, 2.18 m2 a m2 of floor |
| End caps | two discs 15.5 km across | none; edge walls 66 m high |
| Clouds and weather | possible | none |
| Upkeep | the caps and hull | about 530 km2 of glass in ribbed panes, each replaceable |
| The hull's hoop load, per m2 of floor, shield on the ring | 238 kPa | 255 kPa: the roof's water weighs about what the drum's air pushed |
| The same with a still shield | 140 kPa | 43 kPa |
| Heat | caps hold it in | the roof is a radiator; its coating sets how much |

Neither counts the underside, 13 m of clear space under the floor (3.20.2): up to about 15 t of air
a person more in both. With the roof counted whole, the generator makes the roof column's two loads 266
and 55 kPa (checked 2026-12-22).

**The roof's saving grows with the ring.** A drum holds about half its radius of air over every
square metre of floor; the roof holds 55 m whatever the ring:

| Ring | Drum air a person | Roof air a person | The drum has |
|---|---|---|---|
| Drum 1's sector ring, 250 m | 144 t | 64 t | 2.3 times as much |
| 10,000, 1 km | 565 t | 64 t | 8.8 times |
| 100,000, 2.5 km | 1,290 t | 62 t | 21 times |
| 1,000,000, 7.8 km | 3,460 t | 61 t | 57 times |

**The air's nitrogen is a problem at every size,** and this plan had not counted it. Three quarters
of air's mass is nitrogen:
- **The 1 km drum:** about 426 t of nitrogen a person.
- **The 1,000,000 drum:** about 2,600 t a person.
- **The greenhouse roof:** about 47 t a person, at any size.
- **The source:** the richest asteroid rock measured holds 0.23 to 0.25% (B, F3). Where the fleet
  gets nitrogen at this scale (comets and icy bodies are the obvious places) is not yet researched;
  question 22.

**Recommended** (Proposal; question 22):
- **The 1,000,000 and 100,000 rings: the greenhouse roof,** the larger sizes he named. It needs under a
  fiftieth and about a twentieth of the drums' air and nitrogen, drops their end caps, and keeps the far
  side overhead. The costs are about a fifth more skin to shield and a glass roof to keep up; with
  the shield on the ring the hull stays as thick.
- **The shield and the view follow question 18:** with the shield on the ring, 10 m of water in
  the roof and a blue view; with a still shield, clear glass and a hull carrying under a fifth of
  the drum's load.
- **The 10,000 ring and Drum 1 stay drums,** with flat caps held like a wheel. The roof would save
  the 1 km ring 8.8 times its air, so it is the next candidate; at 250 m the saving is small.
- **In the generator the roof is a `shape`:** `Band(roof: Vaults(span_m, rise_m, spring_m))`
  (ship-generator.md section 3). Every number in it is data.

### 3.22 The fleet as a train: standard rings, disc locomotives, still homes and the jump (2026-12-18)

**Proposal.** Nothing here is decided until he answers questions 23 to 30. His six messages of
2026-12-18 came after the band roof's research
([2026-12-18-band-roof-forms](../reference/research/2026-12-18-band-roof-forms/README.md)), which
moved the water shield off the roof into still discs over the open ends. The arithmetic for this
section, every figure marked as sourced, derived or a judgement, is in
[the fleet-train research](../reference/research/2026-12-18-fleet-train/README.md) and its seven
scripts. Corrected the same day after an independent check re-derived every figure: the ends were
not closed, the ring's energy was low, the hull materials and the sunline were misjudged, and the
drive had no power behind it. The research's opening lists each change. **Decided 2026-12-19:
bare rings** (question 31): a ring carries no water shield, and every figure here is for the bare
ring. **The same day, no shield water anywhere** (1.16): where this section counts water in the
discs, skirts and collars it is the record of the design before; the dry figures are in 1.16 and the
research's section 12. **Decided 2026-12-20: one disc a train** (1.18 and 1.19): where this
section gives a train two discs, the stern's holds all their work, the bow end is open with a light
mast on it, and the crops' collector stands beside the bow. Hangars of every kind are 3.22.16.

#### 3.22.1 His words

In order, verbatim:

1. > "I like the clear true color roof for the view of space and planets and what not. However the
   > discs would block the view of the planets and space with the thin clear roof."
2. > "What if the discs themselves were spaceships. They need to be stationary. What if they're
   > what manufacture the rings? Like a mobile factory/scaffolding/etc. We could design them to be
   > self-sufficient and have a permanent ring acting as an extra habitat module. Rings could be
   > fixed radius/thickness."
3. > "We could design the rings to link together like a train and the disc is like the locomotive?"
4. > "We should also consider the exposed to empty space ends be nonrotating homes. The vista would
   > be drastically different. We could have a main hub where people from rings could even hang
   > out. It'd make for spectacular views while things happen around the fleet. We also need to
   > figure out how to make it the main teleportation module for the fleet jumping through space."
5. > "I figure ideally the process of building one ring take about the time it takes to travel
   > between two stars. I'm open to faster but, we'd have to do a lot of testing. I imagine more
   > people want to focus on combat so, that'll be a massive resources sink on the resources the
   > fleet generates."
6. > "What's the best ring design that works best as a habitat module around a star that allows
   > the ship to grow food using sunlight on the inside of the ring?"

#### 3.22.2 In short

- **One standard ring**, 7,765 m in radius (the ring the player's home stands on now) and 1,878 m
  wide (39 row pairs): about 100,000 homes on the 21 x 34 m cell, a city a ring, ten to a million.
  *Since 2026-12-19* the home is 34 x 55 m (1.12), there is no homes target (1.13), and ring D is
  removed: the standard ring is the widest steel ring, 2,286 m in radius and 2,670 m long, 17,055
  homes, and the steel ship is built first (1.14).
- **Rings ride a still spine like train cars**, in counter-turning pairs, with a still disc at each
  end. The discs' faces, reaching past their rims to skirts over the end rings, and collars over
  the gaps carry the end shielding, so every roof is clear glass holding only air. The rings are
  bare (question 31): their floors are their shield. *Since 2026-12-19* the discs hold no water
  either, and the skirts and collars are gone (1.16).
- **The discs are the spaceships.** A yard disc is the locomotive or the tail: the yard, the jump
  pole, the docks, the drive, the radiators. It builds rings round its own rim the way a
  tunnel-boring machine lines a tunnel, then walks forward along the spine. An end disc caps a
  colony module. A disc never travels without a pair of rings.
- **Still homes and the main hub** sit in the stern disc. They see out through mirror relays (true
  colour, no radiation), and a small shuttered dome in the hub gives bare glass for short visits.
  From a ring they are 17 to 21 minutes away, door to door.
- **The disc makes the jump and tows the train** (decided 2026-12-22, 1.23). Its field spans the train
  from the disc to a second pole on the bow's mast (it was between two yard discs until 1.18).
  Everything inside is carried along: the rings, and craft parked in the bore or docked on the disc. The charge is
  data, proportional to mass and distance.
- **One ring a leg**, about 440 Mt and 6,960 TWh, 95% of the energy in the carbon hull. A leg
  is the dwell at a star plus about 5 jumps, with 4 stops between them (1.23). Combat draws on the same refined lines and fabricator
  hours, so the ledger counts those, not tonnes.
- **Food by sunlight**: the train's axis on the star, a still collector ahead of the bow, a mirror
  labyrinth through the bow disc, and a beam down the axis that each ring spreads out as a
  sunline aimed at that ring's own floor. Lamps between the stars; across a star's planets the
  collector wins, and its size is the limit.
- **A finding:** no drive can push trains of this mass at 3.14's 0.02 g. The push is what the
  fleet's power allows, about a third of a millionth of g for ten rings (two thirds since 1.16);
  0.02 and 0.05 g stay as
  the caps the floors are built to.

#### 3.22.3 The standard ring

*Since 2026-12-19* (1.14) ring D is removed and the standard ring is the widest steel ring
(3.22.14). This section is kept as the record of how ring D was chosen.

His "Rings could be fixed radius/thickness". The radius sets the spin, the hull and the disc. The
width along the axis sets the homes and the work. The thickness (deck, underside, floor zone, hull)
is the cross-section of 3.20.2, already the same at every size, with no water outside the hull.

| Ring | Radius x width | Homes | Spin | Hull | Mass | Energy a home |
|---|---|---|---|---|---|---|
| A | 1,000 x 1,200 m | 7,941 | 0.95 rpm | steel, 1.21 t/m2 | 0.04 Gt | 6 GWh |
| B | 2,465 x 2,958 m | 50,000 | 0.60 rpm | carbon, 0.13 t/m2 | 0.21 Gt | 23 GWh |
| C, today's 1,000,000 module ring | 7,765 x 9,318 m | 500,395 | 0.34 rpm | carbon, 0.44 t/m2 | 2.18 Gt | 69 GWh |
| **D, recommended** | **7,765 x 1,878 m** | **100,595** | **0.34 rpm** | **carbon, 0.44 t/m2** | **0.44 Gt** | **69 GWh** |

(Derived: the research's sections 1 and 8, for bare rings. Energy a home counts the materials'
making, the carbon fibre's precursor included, section 8. Shielded, the first version's ring D was
1.46 Gt and 225 GWh a home.) *Since 2026-12-19* (1.12) every ring above holds 0.40 times the homes,
at 2.49 times the energy a home: ring D 40,420 homes and 172 GWh a home.

- **The radius:** 7,765 m, because it is the ring the player's home already stands on (1.10, "so it
  looks as grand as possible"), the generator's ring, the gentlest spin (a turn in 177 s, 1.0% of g
  of Coriolis when walking), and one disc size for the whole fleet.
- **Its cost:** the hull. The carbon hull is 9% of the ring's mass and about 95% of its energy,
  401 t a home against 120 at 2,465 m.
- **Which hull** (the research's section 11). Steel cannot hold itself at this radius; aramid,
  basalt, maraging steel and titanium can. But a hull's load never lets up, and a fibre must then
  work far below its strength: carbon may carry 55% of it for life, aramid about 30%, basalt only
  13 to 18% (tested in bars for concrete).
  - **Carbon,** 0.44 t/m2 (T700S), 0.31 with T1100G. Recommended.
  - **Aramid,** 1.11 t/m2: 2.5 times carbon's mass, no saving in energy found, and 12% of the fibre
    is nitrogen the fleet must find.
  - **Basalt,** 8.6 to 52 t/m2: melted from rock with no nitrogen, but 2 to 12 times the rest of the
    ring's mass. Out for a permanent hoop at this radius.
  - **Maraging steel,** 7.7 t/m2: 1.8 times the rest of the ring, its molybdenum about 3,000 Gt of
    asteroid metal mined a ring, and it cracks under stress in humid air.
  - **Titanium,** 13.7 t/m2, and 3 to 6 times carbon's energy a ring.
- **The width:** in a train the end caps are shared discs, so 3.20.4's reason for rings 1.2 radii
  long (the cost of the caps) goes away, and the width becomes a free choice: per home ring D costs
  what ring C does. Choose it so one ring is one leg's work (3.22.8). At 39 row pairs it is about a
  city.
- **The alternative** is ring B: about a third of the energy a home, a disc a third the size, a
  faster spin (0.60 rpm, 1.8% of g walking). It would mean leaving 1.10's grand ring.
- **The largest ring** (his question, relayed by the orchestrator the same day: "What's the maximum
  radius ring we can build?"). The research's section 11 has the figures.
  - **In theory:** a carbon T700S wall can hold only itself out to 83 km. The stronger T1100G fibre,
    in production now, reaches 113 km, and the best nanotube fibre made would reach about 160 km.
    Under the stress they may carry for life, aramid reaches 38 km and basalt 8 to 12.
  - **In practice** the bare hull outweighs the floor and roof it carries past about 42 km, and the
    energy a home climbs all the way: 69 GWh at 7.8 km, 143 at 15 km, 276 at 25 km.
  - **So the radius is a trade, not a wall.** For ring D's energy a 15 km ring could be 468 m wide
    (9 row pairs, 44,871 homes) and a 25 km ring 145 m (2 row pairs, 16,634 homes). A bigger radius
    buys a slower spin and a grander sky and costs homes for the same work. The reasons for
    7,765 m are 1.10's and the gentle spin, not a limit. (The first version called 7.8 km the
    largest radius at which a ring a leg is still a city; that was circular, since the yard is
    sized to build ring D in a leg.)
  - **The 2030 hull:** T1100G thins the hull from 0.44 to 0.31 t/m2. If a kilogram of it takes the
    same energy to make as T700S (its figure was not found), the ring's energy falls about 27%, and
    ring D's energy would build a ring 2,579 m wide (136,706 homes). Recommended as a new hull
    material row for the generator.
  - **A Bishop ring** (1,000 km) needs a material 12 times stronger for its weight than T700S
    composite, 9 times T1100G. That strength exists only in single nanotubes, never yet in bulk.
- **What it does to colony modules** (question 21's 1 km pair of 15,882 homes): with one standard,
  a colony module is one standard pair between two end discs, 201,190 homes and 5.5 Gt. Its
  founders fill a few sectors and the rest grows into it. Question 23 asks.

#### 3.22.4 The train and the spine

*The spine was dropped on 2027-01-01 and nothing stands on the axis any more (1.32). What follows is how it was meant.*

- **Order:** [yard disc] ring ring ... ring [yard disc]. Between rings, 80 m: a 60 m hub station and
  two 10 m bearing gaps, as 3.19's module. A still collar of 10 t/m2 water, 120 m wide, covers each
  gap from 25 m outside the bare hull, reaching 20 m over each ring. (The first version made them
  200 m; with bare rings the floors give most of a home's dose, and the wider collars would save
  about 0.5 mSv a year: 3.22.5.) Each disc's face reaches past its rim to a skirt over its end
  ring (3.22.5). *Since 2026-12-19* (1.16) neither: no collars or skirts, and the gaps and ends
  are open.
- **Pairs:** rings spin in counter-turning pairs (3.17). The spine carries the torque between the
  two of a pair, so they need not be neighbours, and it carries each ring's gyroscopic torque while
  the train turns to follow the star (1.86e11 N m a ring).
- **Spin-up:** 4.7 TWh a ring. Done in 30 days it puts 3.60e11 N m through the spine, a 25 mm
  carbon wall on a tube 150 m in radius; in 90 days, 8 mm. A new ring must spin up against a ring
  that is also new, or it would brake a spinning one, so **rings are added in pairs**: the first
  of a pair is fitted out still, and the two spin up together.

| Train | Homes | Length | Mass | Shield, m2 a m2 of floor |
|---|---|---|---|---|
| 2 rings (a colony module) | 201,190 | 4.0 km | 5.5 Gt | 2.19 |
| 10 rings | 1,005,950 | 19.7 km | 9.5 Gt | 0.49 |
| 20 rings | 2,011,900 | 39.3 km | 14.5 Gt | 0.28 |
| today's two 9,318 m rings, with the same discs | 1,000,790 | | 9.0 Gt | 0.44 |

With bare rings the shield is only the discs, collars and skirts, so its share falls as the train
grows, and the discs are much of the mass: 47% of a 10-ring train, 81% of a colony module.
(Shielded, the first version's 10-ring train was 20.0 Gt.) *Since 2026-12-19* (1.16), with no water in
the discs and no collars or skirts: 1.46, 5.0 and 9.4 Gt for 2, 10 and 20 rings, the discs' frames
kept at the size they had for their water (12% of a 10-ring train).

#### 3.22.5 The discs

*Since 2026-12-19* (1.16) the disc holds no water: it is its frame, its solid centre's machinery and
its fittings, and the closure, the skirts and the collars are gone. What follows about its water and
the closed ends is the record of the designs before.

**One disc design; what it carries is a list of fittings in data.** The disc is still. Its own rim
is 7,650 m in radius, 49 m inside the roof's crown, so the yard can build a ring round it. Its face
reaches on to 7,820 m, a still annulus of clear water from the rim to its skirt, which reaches
120 m back over the end ring. Its solid centre, 1,500 m in radius, holds the machinery; the other
96% of its face is 10 m of clear water, the shield. It weighs about 2.2 Gt, five times a bare ring,
but nearly all of it is water: about a seventh of a ring's energy, most of that in its steel frame,
and it is built once a train, not once a leg.

**The ends, closed.** The independent check found that a disc inside the crown left an annulus open
at each end, from the disc's rim to a skirt standing outside the shield, since a ring's edge walls
hold only air. An end ring's first row of homes saw 18% of the sky bare, about 81 mSv a year
against the public limit of 1; 300 m in, 24 mSv; at mid-floor, 9. The closure is that annulus, on
the disc's own plane: disc, annulus and skirt make one still cup, like a tunnel-boring machine's
face and tail skin. The yard builds behind the face, inside the skirt, so the annulus is never in
its way, and it is clear water, so the view reaches the disc's edge. Tracing the closure found a
second, smaller leak, past the collars (3.22.4). With both fixed, the first version's shielded
rings left no line from any floor under 10 t/m2 of shield (the research's section 2).

**With bare rings** (2026-12-19) a ring's floors are its shield, above and below, and a slanting
line can again slip through a gap, under a collar and out through a ring's bare underside: about
0.1% of the sky, 0.5 mSv a year with 120 m collars, against the floors' 30 to 110. Collars 200 m
wide would cut it to under 0.1 mSv for 39 Mt more water each, so they are 120 m. The closures stay:
without them the end ring's first homes take about 82 mSv a year more.

| | Yard disc (locomotive, tail) | End disc (colony module) |
|---|---|---|
| Role | pulls a train, builds rings, carries the jump | caps a colony module; the "cab car" at its far end |
| Yard | yes: the rim is the jig | no |
| Jump core | yes: the only thing on a train that can jump (1.23) | no, so a colony stays (J) |
| Jump pole | yes (3.22.7) | no |
| Way gate core | carried | yes (3.19.3) |
| Docks, Arrivals hall, parking | yes | yes, smaller |
| Drive | manoeuvring, on the yard's power while it idles | the same, on the colony's power |
| Works (3.18.7) | the fleet's | the colony's |
| Collector and labyrinth | the bow's | yes, facing its star |
| Still homes, main hub | the stern's | a smaller hub |

**The yard, like a tunnel-boring machine.** A tunnel-boring machine builds the tunnel's lining ring
by ring around itself and pushes off it. The disc's rim is the jig: arms reach past the ring's
skin and build it one 48 m bay at a time, behind its face and inside its skirt (39 bays a ring,
the hull's hoop rib spacing). The disc then jacks itself forward along the spine: 1,958 m a ring,
about 2.5 hours at 1e-5 g, the train recoiling 456 m. No propellant: it pushes against the train.
The newest ring always sits next to the yard. (The other way, towing finished rings round the
outside of the train to its end, means moving 0.44 Gt sideways past spinning hulls; the yard's way
never moves a ring at all.)

**"Self-sufficient and have a permanent ring"** reads as: a disc never travels without a pair of
rings, its own, which make it a habitat. A single ring would have to cancel its spin against
something; its twin is the cheapest thing. When a train splits, each disc keeps the pair nearest
it. A yard disc is also how trains multiply: a yard can build a disc as well as a ring. *Since
2026-12-19* (1.16) a disc can also leave on its own, undocking and flying off, and its rings keep
their air and their people: each ring is sealed by its own edge walls, not by the disc.

**Facing the star.** The train's axis points at the star (3.22.9), so the bow disc faces it. A still
collector ahead of the bow, a thin film 11 km in radius for ten rings at 1 AU, shades the bow disc
and every hull behind it. Without that shade, the star would shine straight down the bore through
the bow's clear water. The collector furls against the bow disc for a jump.

- **Bow face:** the collector's mount, the labyrinth through the solid centre, the yard, the bow
  docks.
- **Stern face:** the clear view end, looking away from the star. The main hub, the still homes,
  Arrivals and the gateway (game-setting-and-intro.md question 12: the gateway is where
  transports come out of their jump) are here.
- **Rim:** more still homes, the drive's thrusters, and the reactors' own hot radiators standing
  edge-on to the star.

**Thrust through the train: a finding about 3.14.** At these masses no drive can push at 0.02 g:
the 10-ring train would need 27,900 TW of electric drive. Even Drum 1 alone would need 321 TW, and
the world used 3.5 TW of electricity on average in 2024. So the drive is sized by the power the
fleet has, and the push follows from the train's mass. The largest plant is the yard (0.79 TW for
a ring a year, 3.22.8), borrowed while it idles. At 30 km/s, with 60% of the power reaching the jet:
- **the 10-ring train** gets about 3.4e-7 g, burning 1.05 t of propellant a second (about 91,000 t
  a day). Each ring's bearing carries 150 t-force, the floor leans 0.00002 degrees, and a 10 m/s
  change takes 35 days and 3.2 Mt of propellant. A colony module of two rings gets 5.9e-7 g. (The
  bare train is half the first version's mass, but the yard is under a third the size, so the push
  is a little lower than the first version's 5e-7 g; since 1.16 the train is 5.0 Gt and gets about
  6.5e-7 g, a 10 m/s change taking 18 days and 1.7 Mt of propellant);
- **1e-5 g** would need 23 TW, 30 times the yard; from chemical propellant even 1e-6 g burns 1.8 Mt
  of water a day;
- the drives sit on both discs, coupled to the spine through the hub stations. The train travels
  by jumping and otherwise sits in natural orbits;
- **turning the train** once a year to keep its axis on the star takes about 700 t of propellant
  at the discs' rims;
- 3.14's 0.02 g and 0.05 g stay as the caps the floors and fittings are built to, never as pushes;
  its recommendation of fixed floors (A with E) stands, more strongly.

#### 3.22.6 Still homes and the main hub

**Why people would live there:** his "The vista would be drastically different." From the stern
face you look away from the star: the planets are full, lit from behind you. Craft come and go
from the docks around you, the trains of the fleet hang in line, the far yard builds its next
ring, and when the fleet jumps the sky changes at once. The rings show only a blue-tinted
starfield through the discs; the stern is where space is seen as it is. (*Since 2026-12-19* (1.16)
the discs hold no water, so the rings too see the sky in true colour past the discs' frames; the
stern's draw is the open view all round.)

**The dose behind a window.** The open sky gives about 38 uSv an hour behind a window onto half of
it, 0.67 Sv a year from the whole sky (MSL's measurement). A home may add 1 mSv a year, the public
limit:
- **bare glass** in a home must stay under about 0.25 m2 seen from 3 m: a 3 x 2 m picture window
  would give 20 mSv a year;
- **mirror relays** are the answer: the view turned twice through the wall by front-surface
  mirrors, like a periscope. True colour, about 90% of the light, and no straight path for a
  cosmic ray. A whole wall can be a mirror-relay window;
- **clear water** works too, but tints the view blue (since 1.16 the disc has none of its own);
- **the hub's dome** is bare glass under shutters: an hour a week there adds about 2 mSv a year, so
  it is for visits and storms close it.

*Since 2026-12-19* (1.16) a still home's walls are its whole shield, and it needs a storm refuge of
its own.

*Since 2026-12-22* the disc is a tow truck "with habitats on them for the crew" (1.23), so the still
homes are read as the disc's crew's (J): they go where the disc goes, with or without the rings.

**Getting there**, from a ring's floor to the stern disc: a spoke lift up to the axis (13 minutes at
10 m/s, 7.2% of g sideways, weight falling from 1 g to none on the way), a transfer car at the hub
that spins its riders down from the ring's 0.34 rpm in 30 seconds, and the spine's rail at 0.1 g
to 100 m/s (1 to 5 minutes). From any ring of ten, 17 to 21 minutes door to door.

**Weightless living.** Without countermeasures people lose about 1% of weight-bearing bone a month
(NASA), and station crews exercise about 2 hours a day. Recommended: still homes are a choice with
a health rule. In the realistic mode the game tracks bone and muscle, and daily time in the rings
or in a small centrifuge in the hub keeps them; the simplified mode asks only for the daily
exercise. Question 25.

#### 3.22.7 The disc as the jump module

His "the main teleportation module for the fleet jumping through space". The jump is fiction
(3.14); everything around it follows the physics. **Decided 2026-12-22** (1.23): the disc makes the
jump, the rings cannot, and a crossing is several hops with stops between the stars.

- **Where the hardware sits:** a jump core in the disc's solid centre, and nowhere else. The field's
  other pole has no core (1.18); since 2027-01-01 it is a ring in the bow's still ring (1.32), until then a fitting on the mast. So **the field fills the cylinder
  between them** and reaches some way past each (1.26: the observatory and the disc's docks stand
  beyond the poles). (Until 1.18 the poles were two yard discs, each with a core.)
- **What it carries:** everything inside the field, which is the rings, the spine, craft docked on
  the disc, and craft parked in the bore. The bore is the vacuum inside the
  rings around the spine, sheltered by the rings and the discs: a harbour (since 1.16 from debris and the drive's exhaust,
  not from cosmic rays). Craft hold still there,
  clear of the spokes' planes and the sunbeam.
- **A disc alone** closes its field round itself, so it can leave its rings, jump, and come back
  (decided 2026-12-22, 1.23).
- **How the fleet gathers:** each train jumps on its own disc's field. A fleet jump is the trains
  jumping together, on a countdown, to arrive together, at a stop as at a star. Small craft come into a train's field to travel
  with it.
- **The charge, a data row** (`data/fleet/drive.ron`, 3.14): energy = mass x (an opening term +
  c x distance). For a sense of scale: a 10-ring train (9.5 Gt) charged over 7 days at 20 GW for
  one light-year gives c about 0.35 kWh a tonne a light-year (the 5.0 Gt train of 1.16 charges
  1.8 TWh at that c). No ship here has 20 GW: the steel ship's reactors give 2.1 (1.24). Drones keep the same law
  (drone-mining.md); at that c alone their jumps of a few AU would cost almost nothing, so the
  opening term is the drone lane's lever.
- **Power and heat:** charging draws on the reactors; its losses are heat at the discs' radiators.
  An aborted charge dumps into water: 3.4 TWh warmed both discs' shield water by 0.8 K; since 1.16
  each disc keeps a tank for it, about 97 Mt warmed by 30 K for that charge.
- **The gates.** He wants teleportation limited to physical gates, and the mothership to carry a
  gate and make more (game-setting-and-intro.md 10.4). The yard disc is that factory: it carries
  the way gate core home and builds gates as it builds rings; a colony's end disc carries its
  own way gate core.
- **The jump reach and the link range** stay as game-setting-and-intro.md 3.3: one light-year each
  at the start. The reach is how long one hop can be.

#### 3.22.8 Build pace, the fleet's budget and the ledger

**One ring a leg.** His "building one ring take about the time it takes to travel between two
stars". Neighbouring stars are about 4.2 light-years apart on average (derived from the census of
the nearest 339 systems), so at the starting reach of 1 light-year a leg is about 5 jumps, plus
the dwell at the star where the work happens. *Since 2026-12-22* the leg also has 4 stops between the
stars of about a week each, where the jump recharges and drones gather (1.23): four weeks on the way, before
the dwell. The yard's furnaces run on starlight, so
what is gathered there waits for the next star (J).

**What one bare ring D takes:** about 440 Mt and 6,960 TWh (69 GWh a home).
- **By mass:** soil and homes 238 Mt, steel deck 126 Mt, carbon hull 40 Mt, roof 30 Mt, air 8 Mt.
  (Shielded, the first version's ring carried 919 Mt of water and a 135 Mt hull: 22,600 TWh.)
- **By energy:** the carbon fibre is 88%: 60% to make it on site (148 kWh/kg) and 28% for its
  precursor, acrylonitrile made from CO2, water and nitrogen (71 kWh a kg of fibre). Its resin is
  7%; the steel, soil and everything else, 5%. (The first version took the fibre as 60% of the
  hull by mass, which is its share by volume, and left the precursor out.)
- **Nitrogen:** the precursor passes 15 Mt of it a ring, most recoverable from the furnaces' gases
  (a judgement). Question 22's nitrogen research covers it.
- **The lever:** a cheaper fibre route, or a smaller radius (3.22.3).

| Leg | Material a day | Power on average | Collector at 1 AU |
|---|---|---|---|
| 90 days | 4.8 Mt, 0.9 times the world's steel output | 3.2 TW | 55 km in radius |
| 1 year | 1.2 Mt, 0.2 times | 0.79 TW, about a fifth of the world's electricity | 27 km |
| 5 years | 0.24 Mt | 0.16 TW | 12 km |
| 10 years | 0.12 Mt | 0.08 TW | 8.6 km |

(Derived; the collector turns a quarter of the light into work, a judgement.)

- **Where the materials come from** (3.18.7, drone-mining.md): water and nitrogen from icy bodies
  and comets; carbon, organics and soil from carbonaceous asteroids; iron and nickel by carbonyl
  from metal asteroids; glass from any rock. The fleet's harvesters bring the bulk and players'
  drones add to it.
- **The yard works during the dwell, on sunlight.** Its collector is the lights' collector grown
  larger, and while the rings sleep the light goes to the yard's furnaces.
- **"Faster after testing"** is the yard's growth: a second yard on the tail doubles it.
- **The two modes:** in the realistic mode the yard's pace follows from its plant and power; in the
  simplified mode a ring takes a set time (the leg), as data. The game's leg length is his choice
  (question 27; gravity-and-movement.md: "I don't want gameplay between stars to take literal
  years").

**Combat as a sink.** By mass combat is small: a million one-tonne missiles a leg is 0.23% of a
bare ring. It competes for the refined lines, the fibre plant, energy and fabricator hours. The world
spends 2.5% of its output on arms (SIPRI, 2024); the United States spent 35.8% at the height of the
Second World War. At 10% of the fleet's output on combat, a year's ring stretches to 406 days; at
35.8%, to 569. **So the fleet's budget counts value and fabricator time, and combat is a line in
it beside the yard.**

**The fleet ledger, from unlimited to real stock**
([ship-homes-and-logistics.md](ship-homes-and-logistics.md), the ledger as built; his rule of
2026-10-04, "For the sake of simplicity during early development we'll say the fleet has unlimited
of everything and just track what they player uses and contributes."):

| Rung | What it adds |
|---|---|
| 0, today | unlimited stock; each player's used and given lines (meals, items, power drawn and returned) |
| 1 | the fleet's own stock lines shown beside them (water, carbon, metal, fibre, energy, food, ammunition), counted from harvests and use; still nothing refused |
| 2 | the yard draws on stock: a ring's progress shown bay by bay, waiting on its bill of materials |
| 3 | real stock for optional goods (ammunition, gear, craft), which wait when stock runs out; essentials (meals, water, air, a home's power, medical care) are never refused |
| 4 | trade with the colonies and Earth through the way gates; each colony keeps its own ledger |

Each rung is a server setting in the app (GUI-first) with its numbers in a Notepad-editable data
file (`data/ship/fleet_stock.ron`, Proposal). The stocked store already built behind a server
setting (increment 3) is where rung 3 starts.

#### 3.22.9 Food by sunlight: his question 6

**The classic ring designs, judged by how they grow food:**

| Design | How light reaches the crops | On the standard ring |
|---|---|---|
| Stanford torus (NASA SP-413, 1975) | a still mirror over the hub sends sunlight "parallel to the axis of rotation" to mirrors on the ring; windows a third of the surface, behind chevrons that pass light but not cosmic rays; farms at 1000 W/m2 | on a band the chevrons would be the roof: light but no view |
| O'Neill cylinder (1974) | window strips between land strips, foil mirrors spinning with the cylinder, axis on the Sun; "agriculture is carried on elsewhere" | window strips of half the floor lose 50,298 homes a ring, each window shielded |
| Bernal sphere, Island One | farms in thin rings outside the shielded sphere | farm rings in the train beside home rings |
| Lamps only | electricity | 10.6 GW a ring for crop light everywhere; between the stars, the only choice |

**Recommended: O'Neill's axis on the star, SP-413's still mirror, and a light pipe down the axis.**
1. The train's axis points at the star. The hulls are edge-on to it and shaded.
2. A still thin-film collector ahead of the bow sends its light through a cold mirror. The light
   plants use (400 to 700 nm) goes on; the infrared goes to space or to solar cells, as Nakamura's
   waveguide system did.
3. A mirror labyrinth through the bow disc's solid centre turns the light and stops the cosmic rays.
4. An annular beam runs down the axis around the spine, about 1.44 km in radius where it enters
   (inside the labyrinth's 1.5 km) and 2.16 km at the stern. Each ring's lift shafts stand in its
   path, so they wear mirror knife-edge covers and the light glances past them.
5. Each ring's extractors turn its share out of the beam, and diffusers aim it at that ring's own
   floor: the **sunline**, a line of light along the axis 300 to 1,200 m wide. Aimed, it is about
   0.7 to 2.8 million cd/m2, 640 to 2,600 times dimmer than the Sun's disc and too bright to stare
   at. (A line shining every way would send 85% of a ring's light to other rings, the gaps and out
   of the ends, so no ring could keep its own day.)
6. At night a ring's extractors turn out of the beam and its light passes on. Rings share one
   16-hour day by default; staggered days need a third less collector.

*Since 2026-12-20* (1.19) the bow end is open for the view, so the collector stands beside the bow,
not ahead of it, and a turning mirror on the bow's mast sends its light down the axis as a beam
about 300 m in radius round the spine (368 suns); with no shield there is no labyrinth (step 3).
The axis still points at the star while the train crosses a system, for the shaded hulls, but the
crops no longer depend on it.

**The numbers** (a Sun-like star; 50% of the light reaches the crops, against the 40.5% Nakamura
measured for a whole fibre system):
- **Crop light** (28 mol a day on the whole floor) at 1 AU takes a collector of 39 km2 a ring,
  0.43 of its floor, or 486 umol/m2/s through a 16-hour day; summer sun on Earth is about 2,000.
  **Daylight** for homes and lawns (15 mol) takes 21 km2.
- **With distance:** at 1.52 AU, a collector the floor's size; at 2.5 AU, 2.7 floors; at 5.2 AU, 11.6.
- **Collector or lamps:** lamps for crop light take 93 TWh a year a ring. The film collector takes
  0.02 to 4 TWh once out to Jupiter and pays for itself within 17 days; for a year's stay the film
  costs as much as the lamps only at 24 to 77 AU. So sunlight across a star's planets, and lamps
  between the stars. The collector's size is the practical limit (11 km in radius for ten rings at
  1 AU, 58 km at Jupiter), a data row. (The first version's "lamps take over past about 2.5 AU" was
  a judgement the figures do not support.)
- **The star's colour matters:** a red dwarf puts 10.5% of its light where plants use it, against
  the Sun's 36.6%, so at a red dwarf the collector is about three times larger or the lamps stay on.
- **Heat:** sunlit at crop light a ring holds about 10.3 GW, 112 W/m2 of floor, counting the light
  the roof and the extractors lose inside the ring. The hull's outer skin, 91.9 km2 of it, is the
  radiator: it would freeze at a plain finish, so its emissivity (louvres or a variable coating,
  0.07 to 0.39 across the cases) is the thermostat. With bare rings the heat reaches the skin
  through a coolant loop under the floor, about 246 t of water a second a ring at a 10 K rise.
- **Farm rings** (the Bernal idea) are a per-ring choice in data: a farm ring takes crop light
  everywhere, a home ring takes daylight with its greenhouses topped up by lamps (question 19's
  lawn and 3.18.1's gardens).

#### 3.22.10 The view down the train

His first message: the discs block the view. Mostly they do not, and the train adds more to see.
From the middle of each ring's floor in a train of ten (share of the sky):

| Ring | Own far side | Other rings | Collars and skirts | The bow disc | The stern disc |
|---|---|---|---|---|---|
| 1, by the bow | 11.6% | 38.1% | 2.0% | 44.1% (its centre 83 degrees up) | 4.2% |
| 3 | 11.6% | 53.4% | 2.7% | 25.7% | 6.7% |
| 5, mid-train | 11.6% | 59.4% | 2.9% | 14.8% | 11.3% (its centre 36 degrees up) |
| 10, by the stern | 11.5% | 38.1% | 2.0% | 4.2% | 44.1% |

Every line ends on something, so each row adds to 100%. A disc's share is its clear water, the
closure's annulus included, and its solid centre, 0.2 to 1.2% of the sky. *Since 2026-12-19* (1.16)
the discs and collars hold no water, so where the table says disc or collar the sky is seen as it
is, in true colour, past the discs' frames and solid centres.

- **Mid-train** the sky is a valley of rings: your own far side overhead, and the insides of the
  next rings along, each turning the opposite way to its neighbours, with thin bands of blue-tinted
  stars where the collars are.
- **At the ends,** a disc fills nearly half the sky. Through the stern disc it is the night sky,
  blue-tinted, with full planets. Near a star the bow disc shows the collector's shaded back, and
  between the stars, the stars. *Since 2026-12-20* (1.18, 1.19) there is no bow disc: the bow end
  is open on the stars, a planet or the star, with the mast's mirror high in it.
- **True colour** is in the stern's still homes and the hub (3.22.6).

#### 3.22.11 The two roof questions, answered

1. **The shield on the roof, or in end discs?** End discs, their faces reaching past their rims to
   skirts over the end rings, plus collars 120 m wide over the gaps between rings (3.22.4, 3.22.5),
   and since 2026-12-19 no shield on the rings either (question 31), then none anywhere (1.16).
   The roof is then clear glass holding only air (about 3 kPa of its own weight), never loaded
   with water and never a compression arch. The band-roof research's option (e), arranged as a
   train.
2. **Which way do the vaults run?** Round the ring, 48 m across, one vault over each row pair, with
   the valleys over the round paths, which are the streets the homes face.
   - **The view:** looking toward the ends the eye meets each vault's flank, no more than 37 degrees
     off straight on, and four panes pass about 74%. Vaults running along the axis pass 2 to 50%
     at the low angles where the ends are.
   - **The load:** the rib pull falls from 9.0 MN/m to 3.0. With the water gone the columns in the
     valleys only ever pull: about 10,400 t-force each, 21 m apart, a carbon tie about 32 cm thick
     (61 cm of steel). They stand in the streets like street lamps.
   - **The air:** the lower vaults hold less of it, and the disc grows to stay 49 m inside the new
     crown.

#### 3.22.12 For the generator: data shapes

For the ship generator's lane ([ship-generator.md](ship-generator.md)). Sketches, not code: the
order struct refuses unknown fields today, so each new field needs its code, and there is no
`tail` field yet.

```ron
// data/ship/orders/fleet_train_1m.ron (Proposal, 3.22): the 1,000,000 train
(
    name_key: "ship.order.fleet_train_1m",
    size: Radius(7765),                     // the standard ring
    width: RowPairs(39),                    // new: 1,878 m along the axis
    rings_per_car: 2,                       // a counter-turning pair
    cars: 5,
    shape: Band(roof: Vaults(direction: RoundRing, span: RowPair, rise_m: 24, spring_m: 0)),
    gravity_g: 1.0,
    shield: Bare,                           // no shield water anywhere (1.11, 1.16): the generator's Shield::Bare
    hull_material: "carbon_t1100g_composite", // a new row (3.22.3); "carbon_t700s_composite" today
    head: Mast,                             // since 1.18: no disc at the bow, an open end and a still mast (1.19)
    tail: Disc("yard"),                     // replaces Locomotive { diameter_m, parking }
)
```

```ron
// data/ship/discs/yard.ron (Proposal): one disc design, its fittings a list
(
    name_key: "ship.disc.yard",
    radius: FromRing(clearance_m: 49),      // its rim 49 m inside the roof's crown
    solid_centre_m: 1500,
    shield: None,                           // no water since 1.16; its water's other jobs are tanks
    gap_to_ring_m: 30,
    fittings: [
        Yard(bay_m: 48),
        JumpPole,
        Collector(furls: true),
        Labyrinth,
        Docks(space_program_rows: "bow"),
        Drive(power: FromYard, exhaust_km_s: 30), // the push follows from the mass (3.22.5)
        Radiators(edge_on: true),
        Hub(dome: Shuttered),
        StillHomes(windows: MirrorRelay),
        WayGateCore,
    ],
)
```

An end disc is the same file with fewer fittings (`data/ship/discs/end.ron`); a colony module is
an order with `cars: 1` and `head` and `tail` both `Disc("end")`. The vault's `rise_m` above is a
placeholder for a semicircle over 48 m. Every number is data.

#### 3.22.13 Rungs

One working before many: one ring and one disc first.

0. **This plan** (this section, the research).
1. **One standard ring and one disc, drawn**: the width field, round-the-ring vaults, the disc's
   frame and solid centre (no water since 1.16), colours at full size.
2. **The train of ten drawn**, with both discs (no collars, skirts or closures since 1.16). The view from each ring's floor is
   checked against 3.22.10.
3. **The hub, walkable:** the spoke lift, the transfer car, the spine's rail, the hub with its
   mirror-relay walls and shuttered dome; weightless movement there (gravity-and-movement.md).
4. **The sunline:** the collector, the beam and the sunline lighting the floor, shutters for the
   day, lamps between the stars, the light read from the star's data.
5. **The ledger's rungs 1 to 3 and the jump's charge**, from `data/ship/fleet_stock.ron` and
   `data/fleet/drive.ron`.
6. **The yard at work:** a ring built bay by bay over a leg, a pair spun up, a train splitting,
   colony modules left behind, combat drawing on the stock.

The material lineup of 3.22.14 can come after rung 1, since each of its ships is one pair and two
caps.

#### 3.22.14 One mothership per material, for teaching

His words, 2026-12-19: "What if we design a mothership cap and ring our of the different materials.
Like this one is steel. This one is titanium. This one is carbon fiber. Etc. Just aim for the
reasonably largest they should be in diameter. Maybe the thickness could be variable to fit capacity
numbers. That way everyone gets to learn the science behind it all." The figures are in
[the research's section 13](../reference/research/2026-12-18-fleet-train/README.md#13-one-mothership-per-material-2026-12-19)
and `material-rings.js`.

- **The rope rule.** A ring spinning at 1 g pulls on its own wall with density x gravity x radius,
  so the widest ring a wall can make holding only itself has the same radius as the longest rope of
  that material that could hang in Earth's gravity. Strength for its weight is all that counts.
- **The reasonably largest** is half the rope, where the wall spends half its strength holding
  itself and half holding its load, so the hull weighs as much as everything it carries (the air's
  push counted as a weight, below). So each ring is as wide across as a rope of its material could
  hang. Past it the hull grows fast (four times the load at four fifths of the rope).
- **The air pushes on the hull too** (glass-roof.js case 10, as the generator counts it). The roof
  is tied down to the hull by its columns, so the air pressing the floor out and the roof in does
  not cancel: cut the ring in half along its axis, and the air in the cut, 101.3 kPa over the 68 m
  from the hull to the roof's ties, pushes the halves apart, a load on the hull of 101.3 x 68 / R
  (3.0 kPa on the steel ring, 0.12 on carbon T1100G's). The air's own weight adds 0.65 kPa. So a
  hull at its ceiling weighs 4.65 t/m2 on the steel ring and 4.35 on carbon's, against 4.27 for the
  floor and roof alone. Until 2026-12-19 the fleet research left the air out (1.14's Checked line).
- **The widest, and the homes it holds** (1.13): each ring as long along its axis as spins
  steadily, 1.2 radii, rings in counter-turning pairs, the homes on 1.12's 34 x 55 m plot what
  fits. More storeys would also fit more: the load thickens the hull but does not move the limit.
- **The caps** are the still discs of 3.22.5. A still cap carries almost no load, so any material
  makes it as big as its ring. Since 1.16 a cap holds no water, only its frame, kept for now at the
  size it had for 10 t/m2 of water.

| Material | Ring across | A turn | Hull thick | Each ring long | Homes a ring | The pair holds | Energy a home |
|---|---|---|---|---|---|---|---|
| S690QL steel | 4.6 km | 96 s | 592 mm | 2,670 m | 17,055 | 34,110 | 32 GWh |
| aluminium 2219-T87 | 7.6 km | 124 s | 1.59 m | 4,520 m | 48,166 | 96,331 | 174 to 210 |
| basalt fibre composite | 8.4 km | 130 s | 2.19 m | 4,964 m | 58,445 | 116,890 | 144 to 152 |
| Ti-6Al-4V titanium | 10.2 km | 143 s | 1.00 m | 6,074 m | 86,946 | 173,892 | 196 to 373 |
| maraging T-250 steel | 12.1 km | 156 s | 555 mm | 7,184 m | 121,816 | 243,632 | 31, its molybdenum not counted |
| aramid fibre composite | 37.7 km | 275 s | 3.26 m | 22,576 m | 1.20 million | 2.40 million | 607 to 791 |
| carbon T700S composite | 83.3 km | 409 s | 2.79 m | 49,956 m | 5.87 million | 11.7 million | 1,670 |
| carbon T1100G composite | 113.5 km | 478 s | 2.80 m | 68,086 m | 10.9 million | 21.8 million | 1,662 |

(Derived, on the 34 x 55 m plot, the air on the hull counted and the caps' water taken out since
2026-12-19 (1.16). Energy a home for the whole pair with its caps, the caps' frames in the ship's own
material. The announced T1200 fibre
would make a ring about 130 km across, and a nanotube composite, a what-if, about 159 km.) Until 1.13 this table fitted each material to
100,000 homes on the 21 x 34 m cell; the ring sizes do not change: they follow from the material alone.

**What the lineup teaches:**
- **Every hull at its own ceiling weighs about the same a home,** 9,700 t on the 34 x 55 m plot for
  carbon to 10,500 for steel (the air's push is a larger share of a smaller ring's load), so a
  home's cost follows what a kilogram takes to make: about 21 GWh of hull a home in steel, 1,590 in
  carbon. Carbon makes the grandest ring, steel the cheapest.
- **The caps are a small share since 1.16:** with no water a cap is its frame, 2% of a carbon
  ship's mass to 7% of a steel one's. While they held water the caps and the collar were about a
  third of every ship (33% for carbon to 39% for steel), and a narrow giant ring was mostly cap
  (carbon fitted to 100,000 homes was 99% cap).
- **Strong, light material where the spin pulls; cheap material where nothing does.** At the widest
  the rings take most of the energy, so steel cap frames save the carbon ship only 4%; on a narrow
  ring they saved it sevenfold.
- **Against ring D** (question 23; ring D removed since 1.14): steel at its own ceiling costs about a fifth of ring D's energy
  a home (32 GWh against 178, both with the air on the hull), if steel's 2 kWh/kg (a judgement) holds and its alloying elements are found in asteroid
  metal, and it means a ring 4.6 km across at 0.63 rpm instead of 1.10's grand one.

**The lineup in the game** (Proposal, for the generator's lane):
- One order per material in `data/ship/orders/materials/` (planned), drawn side by side in the Compare ships
  view on the Maps page, both modes, each with a card: the rope's length, the ring across, the
  hull's thickness, the homes it holds, the mass, the energy a home and the lesson in a line.
- The radius is never typed: the generator works it out from the material's row, so a modder who
  edits a material sees its ring resize. The width is a field anyone can change, the widest by
  default; the homes are counted, never typed (1.13).
- `gen_rules.ron`'s `hull_materials` rows gain the stress a material may carry for life
  (basalt 170 MPa, aramid 497; the others as their working stress), its stiffness, and its energy a
  kilogram, and a row for T1100G (3.22.3).
- A Library page teaches it in plain words: [How Big a Ring Can Be](../user/story/how_big_a_ring_can_be.md).

```ron
// data/ship/orders/materials/steel.ron (Proposal, 3.22.14): one ship of the lineup
(
    name_key: "ship.order.material_steel",
    size: Ceiling(hull_to_load: 1.0),       // the radius where the hull weighs what it carries
    width: Widest(radii: 1.2),              // rings in pairs, each as long as spins steadily; the homes are what fits (1.13)
    shape: Band(roof: Vaults(direction: RoundRing, span: RowPair, rise_m: 24, spring_m: 0)),
    gravity_g: 1.0,
    shield: Bare,                           // no shield water anywhere (1.11, 1.16)
    hull_material: "steel_s690ql",
    cap_material: "steel_s690ql",           // new: the caps' frame; any material holds a still cap
    head: Mast,                             // one disc a train (1.18): the bow end open (1.19)
    tail: Disc("end"),
)
```

#### 3.22.15 The mass a home, and how to share it out

His question, 2026-12-19: "I guess at this point we can also calculate the weight/mass allotment per
home? Should it be like the rule of thirds? 1/3 is mother structure. 1/3 is static stuff like
reactors, machines, homes. The 1/3 is mobile stuff like spaceships, tanks, mechs, gear, power armor,
etc. Unless there's a better way to calculate that allotment?" The figures are in
[the research's section 14](../reference/research/2026-12-18-fleet-train/README.md#14-the-mass-a-home-and-how-to-share-it-out-2026-12-19)
and `mass-per-home.js`.

**Today a home's share of the 10-ring train weighs 4,969 t** (9,433 until 1.16 took out the discs'
and collars' 4,464 t of water): soil 1,457, the steel deck 1,251, buildings and everything in them
911, the discs' frames and machinery 573, the hull 402, the roof 298, air 76 (derived). *Since 2026-12-19* (1.12) a home's share is 2.49 times each
figure, on 2,267 m2 of floor; the allotment of 1 t/m2 above the soil is then 2,267 t a home (2,248 t on
the steel ship's 2,248 m2, 1.14).

**Thirds by mass do not fit.** Nearly a third of the train is none of the three (soil and air are 31%,
and with the water before 1.16, 64%); the structure is not a choice, since the hull follows what the
floor carries; and a mobile third on top of today's train would be 2,485 t a home, 2.5 Gt, more than
all the cars and trucks on Earth, taking nearly three quarters of a ring D's energy to make in steel
(with the water: 4,717 t, 4.7 Gt, more than a whole ring D).

**Decided 2026-12-19 (question 33: "Yes, adopt it"): allot by where a thing sits, because that sets
what it costs.**
- **The ship's own share** (4,058 t a home; 8,522 with the water before 1.16) is never allotted: physics sets it from what the homes
  carry.
- **On the floor:** 1 t/m2 above the soil, 911 t a home's share of the floor, for whatever is built
  and kept there; the hull is sized to it, the way building codes rate a floor (a home's 0.20 t/m2 of
  people, furniture and goods; heavy storage 1.22). A heavy zone (a hangar, a workshop, an armoury) is
  rated higher where it stands and its strip of hull is thicker.
- **In the still bays** (the discs, the hub): 100 t a home for what flies, a tank or a small
  spacecraft. No hull; 2.0% more charge for every jump (1.1% with the water).
- **Everything made** draws on the fleet's output, the server's setting of 3.22.8 and the research's
  section 9. His thirds fit there: a third of the output on mobile things is about what the United
  States spent on arms in 1945.

To build: the Home page shows, beside the home's power, the floor's rating and the berth,
each with what the home holds against it. Nothing is refused until the ledger's rung 3, and the
simplified mode only shows it, so play never waits on a scale.

```ron
// data/ship/orders/fleet_train_1m.ron (decided 2026-12-19, to build; 3.22.15): a home's allotment, beside the order's other fields
    allotment: (
        floor_t_per_m2: 1.0,    // above the soil, for whatever a home builds and keeps; the hull is sized to it
        still_berth_t: 100,     // a home's share of the still bays, for what flies
    ),
```

`gen_rules.ron`'s `loads.floor_t_m2: 3.974` then splits into its parts, the deck (1.374), the soil (1.6)
and the order's allotment (1.0), so the hull follows the allotment when anyone edits it.

#### 3.22.16 Hangars: one ship or many, spinning or still (2026-12-20)

His words (1.17): "I think a shared hall makes sense. We technically should design a hangar that's
single ship, multiship, and fit for the spinning ring and for the static nonrotating ships."
(Proposal; the shared hall decided; every figure derived here unless a source is named.)

**One hangar design, four kinds from its data:** a hangar stands on a spinning ring or on a still
structure (a disc, a still ship, a hub station), and holds one craft or many. What the frame
changes is the physics:

| | On a spinning ring (the underside, under the homes) | On a still structure |
|---|---|---|
| Weight | the ring's 1 g: craft stand on their gear and are towed or taxied; the underside's 13 m sets the tallest craft | none: craft float, held by clamps, and height is free |
| Air | inside the hull, at the ring's own air, so craft leave through a lock | may be open to space: craft berth in vacuum, people board through docking tubes, and only a maintenance bay holds air |
| The way out | down through a lock in the underside's floor, the outer hull: the craft drops out at the rim's speed (151 m/s on the steel ship) as a load leaves a bomb bay | straight out of an open door, at a walking pace |
| Coming back | for a small craft, matching the rim's speed and coasting up to an arm that catches it (below); for any other, matching the rim's speed, then climbing up into the lock against the ring's 1 g, as a jet that lands vertically rises into a hangar above it, onto a cradle that takes its weight | matching the structure's own motion and drifting in, as a ship docks at a space station today |
| What it suits | the homes' own craft, near the people who fly them | big craft, cargo, the yard's haulers, the fleet's visitors |

**One craft or many:**
- **One:** a bay that is its own lock on a ring, or a single berth with its own door on a still
  structure: for a craft that must come and go at once, alone (a rescue craft, a test bay).
- **Many:** berths along a taxiway, sharing their way out: on a ring, a hall with a few locks; on a
  still structure, an open hall.

**The home hall** (the shared hall decided; the underside as ship-gen built it, `642f281e2`):
- Each pair of facing homes keeps its 55 x 55 m hangar (1.12) as its berths, open to the hall that
  runs round the ring under their path. The hall is the taxiway, and a few locks along it are
  every craft's way out.
- **How many locks** follows from a lock's cycle. With a cycle of 10 minutes (a judgement) taking one
  craft out and one in, a hall's 950 or so movements a day (at one round trip a day for each of
  its 470 or so homes) need about 4 locks at an average hour and about 10 at a busy one, taken as
  three times the average.
- **A lock keeps its air:** a chamber for the hall's largest craft (the C-130 class of 1.12, about
  45 x 35 m and the underside's 13 m) holds about 20,000 m3, some 25 t of air at sea-level density, so
  its air is pumped into tanks and back, never let out, and smaller craft use smaller chambers. Both its
  doors lift inward, toward the air they hold, so no motor and no intruder can open one against
  the pressure; the chamber is a strong box of its own, not hung from the deck
  ([ship-life-support.md](ship-life-support.md) sections 13.3 and 13.4, 2026-12-22, proposed).
- **Drones:** a home's drone can then live in its own hangar and leave by the hall's lock, which
  [drone-mining.md](drone-mining.md)'s question 3 (the drone's home, recommended the bow's bay
  while no hangar had a way out) can now weigh.
- The neighbourhood halls of 89 and 144 m (1.12's proposal) are the same many-craft kind for group
  craft, and the busy hangar feed watches a hall's locks
  ([crowd-simulation.md](crowd-simulation.md#following-someone-the-captains-day-the-whole-ship-donor-names-and-a-busy-hangar-2026-12-19),
  section 5).

**On still structures:**
- **The disc's docks** (3.22.5) are the many-craft kind: open berths on the disc's face and rim, a
  maintenance bay that holds air, and docking tubes. With one disc a train (1.18) every large craft
  comes here, and every visitor whose craft the arm below cannot catch.
- **A single still berth** with its own door suits a hub station between rings, which already carries
  docking collars (3.18.8).

**The visitors' hangar and its arm** (2026-12-23; the operator: "We could also make that area a visitor hangar area underneath."
The plan is [home-grid.md 11.8](home-grid.md), the sums [2026-12-23-town-centres](../reference/research/2026-12-23-town-centres/README.md)):
- **Under each full-size town centre** (two a ring), four berths for craft up to about 19 x 13.6 m, with a lock of their own.
- **The catch.** A craft flies past on a straight line that just touches a circle 8 m under the hull, at that circle's speed, 152 m/s.
  Seen from the ring it rises like a ball thrown up, is 5 m below one second before, and stands still at the top, where an arm
  takes it. The airships Akron and Macon took their aeroplanes aboard this way. The ship flies the last seconds: the arm
  moves 1.5 m in a hundredth of a second, and the craft must pitch 3.75 degrees a second to stay level with the hull. The two rings turn opposite
  ways, so an approach is cleared for one ring by name.
- **Why this and not hovering:** the match costs 4.7% of the craft's weight in storable propellant; hovering under the lock costs
  9.1% more for each half minute. A craft that is not caught falls away from the ship; stopping
  and matching again costs 9%, so one without that to spare goes to the disc.
- **The lock** is 17.4 x 21.2 m and 12 m high. Its hatch's two halves lift inward and stand up along the sides. The opening cuts 15.6 m of
  the hull's hoops, which have to be led round it, as at every lock in the hull; the ring frame's sums do not count that yet.
- **Why not the disc for all:** by the disc a visitor reaches the square in about 29 minutes, by the arm in about 11.

**Data** (each kind a file, so a modder adds one in Notepad):

```ron
// data/ship/hangars/home_hall.ron (Proposal): one hangar kind
(
    frame: Spinning,                      // Spinning (a ring's underside) or Still (a disc, a still ship, a hub)
    berths: Many(berth_m: (55.0, 55.0)),  // One or Many; a pair of facing homes' hangar (1.12)
    taxiway_m: 55.0,                      // the hall round the ring under the round path
    way_out: Locks(per_hall: 4, chamber_m: (45.0, 35.0, 13.0), cycle_min: 10),
                                          // Still kinds: Open(maintenance_bay_m: (x, y, z))
    largest_craft_m: (29.3, 40.4, 11.8),  // a C-130J, towed (1.12)
)
```

**Rungs** (the generator's lane, each checked before the next):
1. The home hall as built, with its shared locks drawn in its floor and its berths marked: the busy
   feed's first rung follows.
2. The kinds as files, the home hall read from its own.
3. A lock that works: a craft's cycle (in, pump down, open, drop out; back: climb in, cradle, close,
   fill) as a timed machine, derived like the crew's slots.
4. The still kinds on the disc and the hub stations, once the disc is generated.
5. The neighbourhood halls.

## 4. From one player to an MMO server (infinite-of-x)

Everything above is rows, not code (Proposal for the shapes):

| Data | What a row is | Example |
|---|---|---|
| `data/ship/drums.ron` | a drum: its class (radius, length, spin), its band rows, its spine segments, its sector instances | `(id: "d1", radius_m: 250.0, length_m: 2000.0, ...)` |
| `data/ship/bands/*.ron` | a band of a drum floor: from, to, use | `(from_m: 120.0, to_m: 383.0, use: "sectors")` |
| `data/ship/sectors/*.toml` | a sector TEMPLATE (3.15): its cut (half ring), its three neighbourhoods, its civic heart, its farm band, its workshops | `half_ring` |
| `data/ship/neighbourhoods/*.ron` | a TEMPLATE: the node's design, street pattern, plot slots by kind, size | `n-mixed-a` (12 homesteads, 16 cabins, a commons) |
| `data/fleet/ships.ron`, `data/fleet/drive.ron` | a ship of the fleet (its drums by class and seed, its position, its jump state); the jump drive's reach, the length of a hop, the charge and recharge (1.23), and the manoeuvring cap (3.14) | 204 ships for a billion (3.16) |
| ship file (data/blueprints/ship_structure.ron) | the authored or generated instances: neighbourhoods placed by (drum, sector, s, a), the ground layer, zones, plots with stable ids | plot `d1-s1-n1-h03` |
| `data/blueprints/zone_types.ron` | each zone type's colour, its default hum source and `thermal_output` | |
| `data/audio/hum_sources.ron` (music.md) | a hum source: kind, the ship's part it stands at, strength, colour | the sector's reactor pair |
| `data/homes/starts.ron`, `data/homes/shipped/*.ron` | home kinds and their designs | existing |
| `data/ship/space_program.toml` (built 2026-11-06, the sector and the scale study 2026-11-07) | a kind of space: its zone, area per person or per unit, storeys, source; the home mix; the sector of 500 and its layers; the drum it is checked against; the materials and drum classes of the scale study | `streets`: 12 m2 a person, SP-413 |
| `data/ship/blocks/*.toml` (built 2026-11-06) | a building TEMPLATE: storeys, unit kinds and counts, atrium, cores, common rooms, the rules a design from it keeps | `apartment_atrium` |
| `data/asteroids/*.ron`, `data/mining/drones.ron` ([drone-mining.md](drone-mining.md) section 9) | a rock with its frame, distance and ores; a drone class with its propellant and hold | the drone mining rungs |

- **Offline, one player**: N1 is built in full; your home stands on the default plot; every other
  plot is drawn as its kind's shipped design (built since increment 2). The rest of Sector 1 and of
  Drum 1 is drawn from the same templates at lower detail (section 5).
- **A server**: the relay hands out plots in a claim order (N1's first, then N2's, then the next
  sector's), by stable id (`game_plots`, built in increment 1b). A full kind gets a waiting list
  (open question 4 of ship-homes-and-logistics.md). Players meet anywhere; the relay delivers what
  is within 250 m and drops it past 300 m (data/ship/shared_world.ron), about one neighbourhood.
- **An MMO**: a neighbourhood is the unit of interest, a sector of 500 the unit of sharding (3.15);
  a full sector opens the next, like a Hutterite colony splitting; the population beyond the
  players is crowd-simulation.md's three tiers (an aggregate per sector, a roster for the loaded
  sector, an embodied few near you), so the cost scales with what you can see, not with who lives
  aboard. At a billion and ten billion the fleet streams as 3.16 says.
- **Generated or authored**: rung 3 adds a generator that turns a template plus a placement into
  plots with stable ids; any neighbourhood may instead be authored by hand in the editor (the
  construction tools serve both, decided 2026-09-19). The planning rules (5 minutes to a mess
  hall, 15 minutes to every daily need, no home within the noise buffer, freight apart from
  passengers, no single failure isolating a district) run as tests over whatever the data says,
  and so do the crew-health rules of 3.13 and the space program's totals (3.12).

## 5. Budgets: per frame, memory, network

**The frame**: 8.3 ms at 2560 x 1440 and 120 fps (game-setting-and-intro.md:884-885; his display
runs 120 fps). Today's interior deck measured 18.84 ms, most of it not NPCs (PRIORITIES section D,
rung 0.5), and increment 7's frame costs are still owed (ship-homes-increment-7-plan.md:278-281),
so these are targets to measure against, not readings.

| Tier | What is loaded | Detail | GPU target (Proposal) |
|---|---|---|---|
| L0 | the room you are in and the rooms of your home in view | full meshes, machines, lights, room GI | 3.0 ms |
| L1 | your neighbourhood: the node, neighbour plots within about 300 m | neighbours as baked shell groups of their kind's design (built), instanced since every neighbour of a kind is the same design; lights only on an open plot | 1.5 ms |
| L2 | the rest of the drum floor, the far side 500 m overhead included | one merged roof-and-canopy mesh per neighbourhood, rebuilt when a plot in it changes: in-memory, version-tagged, and obeying the Dev page's "turn off all reuse" switch (CLAUDE.md's no-caches rule) | 1.0 ms |
| L3 | the spine, the end caps, other drums, the exterior | silhouettes from data, one per drum class, instanced (3.16) | 0.5 ms |
| L4 | the other ships of the fleet | distant impostors, only when in view (3.16) | 0.1 ms |
| | sky, post, UI | | 2.2 ms |

- **Memory** (Proposal, to measure): L2 at about 5,000 triangles a neighbourhood of 167 (a third
  of the old 300-person cell's 15,000), about 45 in Drum 1 (15 sectors of three), about 225,000
  triangles; one homestead design's shell is shared by every instance of it. The
  draw-call cap (raised to 1024 in v0.528) argues for instancing neighbours, not more calls.
- **Simulation**: your own home's machines run in full; neighbours' homes are theirs and are not
  simulated in your game; the ship's machines run on the ship's supply in aggregate; crowds per
  crowd-simulation.md.
- **Network**: gameplay state only, at a low rate; cosmetic simulation is local and never
  networked (decided 2026-09-24, CLAUDE.md); the relay's view of 250 m in, 300 m out stays.

## 6. The wipe and the rebuild

### 6.1 What the wipe removes

**Data** (all in this tree; the operator's installed copy is in 6.3):

| Remove | Where | Why |
|---|---|---|
| The whole layout of the ship file: zones `commons`, `street-1`, `cabins-1`, `commons-2`; 3 corridors; 28 plots; 14 districts; `id: "mothership-1"` | data/blueprints/ship_structure.ron:100-1661 | Rebuilt for Sector 1 (rung 1); the new `id` starts every plot afresh on a relay, which is intended (no compatibility before v1.0). The districts' removal is decided (2026-11-06: "Sounds good.") |
| The Commons' 15-wall room block (the superseded 12-room house) | ship_structure.ron:327-720 | Audit finding 5; retiring it is decided (2026-11-06: "Let's try it.") |
| The Commons' six lights outside its box | ship_structure.ron:757, 768, 779, 790, 812, 823 | Audit finding 4 |
| The Commons' machine positions (garden, stalls, mess, recreation) | data/machines/ship.ron | Re-placed in N1's commons; ids kept so the garden's crops carry |
| All nine wild-spawn rows | data/entities/wild_spawns.ron:24-49 | Planet-era absolute positions (audit section 5); decided 2026-11-06: no wild nodes aboard, ore by drone ([drone-mining.md](drone-mining.md)) |
| The four fixed quest places | data/entities/destinations.ron (`outdoor_fields`, `wild_thicket`, `flax_hollow`, `wolf_ridge`) | Replaced by anchors that follow the player's plot, or retired with their steps |
| Orphaned files | data/world/spawn.ron, data/blueprints/habitat.ron, data/ships/bridge.ron, layout_medium.ron, reactor.ron, starter_fleet.ron (and their entries in crates/humanity-core/src/embedded_data.rs) | No reader (audit section 6) |
| `train-1`, `ramp-1`, `teleporter-1`, `teleporter-2` from the home | data/homes/homestead.ron and data/homes/shipped/homestead.ron | Tech-demo pieces; transit belongs to the ship (question 5) |

**Code that decides where things go:**

| Remove or change | Where |
|---|---|
| The hologram's fallback and `hologram_spot`: the hologram becomes a placed fixture of the home design | src/engine/world_load.rs:208, :1312-1314 |
| `HOME_AWAY_ORIGIN`: a guest's home is kept as data, not parked 1 km off and simulated | crates/humanity-ship/src/ship_structure.rs:423 and its users |
| Wild spawns and quest places read in the ship frame: rows name their frame (`Home`, `Ship`, `Planet { lat, lon }`) | src/engine/world_load.rs:951; crates/humanity-systems/src/quests/mod.rs:158-160 |
| The relay's furniture ring: the relay reads the same positions the game draws | src/relay/handlers/game_state.rs:679-695 |
| Unclamped light offsets: a light outside its body is refused at load | src/engine/home_meshes.rs:3100-3103 and the loader |
| The "respawner" room id lookup: room actions only | src/engine/world_load.rs:698 |
| The relay's Pioneer upgrade (compatibility code) | src/relay/handlers/ship_world.rs:304-380, game_state.rs:1631, tests/fixtures/relay/pioneer_world_v9.json |
| District drawing as floating filler | crates/humanity-ship/src/structure.rs (filler parts), until districts are real zones |
| Every zone's lights billed to each home's meter | the house lighting consumer in src/lib.rs (ship_structure.ron header :43-44) |

**Save fields** (no migration; CLAUDE.md, 2026-06-30 and 2026-10-23): `ship_place` (a plot id is
not trusted after a ship change and the home goes to the default plot of its kind: already the
code, src/engine/save_slot.rs:612-616), `home_plot_box`, `player_position`, `deployed_vehicles`
positions, `left_packs` positions. The relay's `game_plots` and `world_pieces` start empty under
the new ship id; the stored relay world (`PERSIST_KEY`) starts fresh. Server saves
(`saves/servers/<hash>-<key>.json`) are keyed by the old hash and are simply never found again.

**The version-tagged blueprint rule stays**: blueprint schemas that must keep loading old player
saves keep their version tags (CLAUDE.md); the ship file and home designs are not blueprints of
that kind, and this wipe touches no blueprint schema.

### 6.2 What the wipe keeps

- **The homestead design** (data/homes/homestead.ron, shipped copy): the 2026-09-19 redesign the
  operator asked for and the 2026-10-20 upper floor he approved; 29 rooms (the screens den part
  of the great room since 2026-11-13), every machine in its
  room, 55 lights inside its box, its screens (the screens den's desk monitor showing chat, the
  study's Library, the bedroom's mirror) and its tests. It becomes the template every homestead
  plot draws.
- **The cabin design** and its machines.
- **The machine catalogue**, home.ron and home_solo.ron (positions are home-local, so they move
  with the home), ship.ron's catalogue and ids.
- **The starts** (data/homes/starts.ron) and the fleet ledger.
- **The eight-material showroom ring**, moved into a room of its own in N1's commons (decided 2026-11-06: "Let's try it.").
- **zone_filler.ron** as the registry real districts will use.
- **The operator's character** (6.3).

### 6.3 The operator's own save, his garden, and his data folder

His save `%APPDATA%\HumanityOS\saves\offline_home.json` (audit section 8):

- **Kept**: his name, appearance and outfit, inventory (56 stacks, 66 placed items in containers),
  10,164 credits, skills, quests. Nothing in the wipe touches these fields.
- **Reset by the ship change itself**: his plot (the home lands on rung 1's default homestead
  plot), the player's position (front door).
- **His car**, parked in the void at (91.07, 0, 148.29): reset to his home's vehicle bay (one
  rule for every save: a vehicle outside every box is moved home).
- **His garden**: 1,976 crops, 1,575 of them dead (80%). **Wiped with the rest** (decided
  2026-11-07: "Wipe it."). The showcase replants itself whenever a Dev or Creative world has no
  crops (data/world/showcase.ron), and a new homestead starts with the comfortable garden
  ([survival-garden.md](survival-garden.md), decided the same day).
- **His installed data folder** (`%APPDATA%\HumanityOS\data`, stamped v0.1525.0): the refresh
  replaces every file nobody edited with the new version and KEEPS one he saved from the editor
  (crates/humanity-core/src/storage/refresh.rs). Before the wipe ships, check Settings > Data for
  a kept ship file, home design or machine file; "Use the game's copy" moves his aside.

### 6.4 Rung 1: Neighbourhood 1, flat

The smallest correct slice the game can stand on. It is a rung of the real thing: the layout,
the coordinates and the relations are Drum 1's, and N1 is Sector 1's first neighbourhood (3.15);
only the curvature waits for rung 2.

**The frame.** Drum 1's floor, unrolled: x is the distance around the drum (s), z the distance
along it from the fore end cap (a), y up from the floor. N1 is the cell s 0 to 393, a 120 to 420,
at the fore end of Sector 1 (3.4); rung 3 re-cuts it into the sector's half-ring template. In rung
2 one transform rolls every point: angle s / 250 m, radius 250 m minus y.

**What it holds** (Proposal; the implementer authors the exact rows):

```
 N1, rung 1, to scale: 1 character = about 6.5 m around, 10 m along (N1-local metres)
 s (around) ->
 0      55 65    120 130   185 195   250 260                         393
 +-------+--+------+--+------+--+------+--+-------------------------------+  a = 0
 |  A1   |  |  B1  |  |  C1  |  |  D1  |  |    cabin block (16 cabins     |
 |  door>|st| door>|st| door>|st| door>|st|    on a 48 m hall)            |
 |  @ 40 |  |      |  |      |  |      |  |                               |
 +-------+  +------+  +------+  +------+  |        N1 COMMONS             |  a = 89
 |  A2   |  |  B2  |  |  C2  |  |  D2  |  |   (mess hall, recreation,     |
 |       |  |      |  |      |  |      |  |    washroom, garden court,    |
 |       |  |      |  |      |  |      |  |    market row, exhibit room)  |
 +-------+  +------+  +------+  +------+  |        guest arrival          |  a = 188
 |  A3   |  |  B3  |  |  C3  |  |  D3  |  |                               |
 |       |  |      |  |      |  |      |  |       green / paths           |
 +-------+--+------+--+------+--+------+--+-------------------------------+  a = 300
   12 homestead plots, 55 x 89 m, doors spinward onto streets "st";
   everything stands on ONE ground layer (no gaps, no void)
```

1. **The ground layer** (new in the ship file): floor slabs under the whole cell with their
   materials (paving for streets, a planted ground elsewhere), walkable, allowed under plots and
   zones by `validate()`. It replaces the void and First Street. Shared air (the ship's).
2. **Twelve homestead plots** in four columns of three (55 x 89 m, 10 m streets, 10 m gaps), doors
   spinward onto the streets; the farthest door is 345 m from the commons (4.1 minutes).
3. **The cabin block**: the existing hall and sixteen 3.15 x 2.5 m cabins, moved beside the commons.
4. **N1's commons** (rebuilt): the mess hall, the recreation room and the washroom as labelled
   volumes; the garden in its own glass-roofed court (the towers, fish tank, composter, racks and
   apothecary towers, ids kept); the three market stalls along a wall; the showroom ring in its own
   exhibit room (decided 2026-11-06); the guest's arrival point in the open. Its machines on the ship's
   own meter.
5. **The hologram** placed by the home design (a fixture row in the study or the great room's screens den).
6. **No districts, no wild nodes, no fixed quest coordinates aboard.** The Survey quests read their
   ore from the drone mining loop (decided 2026-11-06; [drone-mining.md](drone-mining.md)).
7. **The hull wrap off by default** (it would put a lid over open ground; the drum of rung 2 is
   the real structure). The code and its H toggle stay (forever-development rule).
8. **The relay**: the same ship file, so its rooms are N1's commons, its volumes and the ground;
   chores, crew posts and the stores re-authored for the new commons; furniture from the game's
   own rows.

**The gates** (each written first and seen RED against today's data; the red line goes in the
test's comment, per this wave's rules):

| Test | Red today, expected message |
|---|---|
| `every_placed_thing_stands_on_a_floor` (machines of every file, lights, wild spawns, quest places, crew spots, store spots, spawns, structures, vehicles in the shipped saves) | 11 wild nodes in the void, e.g. "berry_bush#0 at (55.3, 82.0) is in no zone, plot, corridor or ground" |
| `no_ship_machine_crosses_a_wall` | "mush_c1 (mushroom_rack) at Commons (11.5, 29) stands on the wall (4,29)-(20,29)" |
| `every_light_is_inside_its_body` (ship zones and home designs) | "commons light warm_lamp at (-27.4, 0.8, 12.75) is outside the Commons" (six) |
| `no_district_without_a_floor` (a district is a walkable zone or absent) | "hangar-1 is outside the hull and no corridor reaches it" (thirteen) |
| `every_spawn_row_and_place_names_its_frame` | every row of wild_spawns.ron and four of destinations.ron |
| `the_hologram_stands_where_the_design_puts_it` | "the hologram is at (-0.5, 1, 2.5), outside the home" |
| `no_orphaned_data_file` (every compiled-in data file has a reader, exceptions listed in the test) | data/world/spawn.ron and five more |
| `no_ship_light_on_a_household_meter` | "the Commons' 25 lights are on household p1's meter" (today every zone's lights bill every home) |

Kept and re-pointed: `every_home_reaches_a_mess_hall_within_five_minutes`,
`every_plot_spawn_is_where_the_game_stands_on_it`, `the_shipped_ron_has_no_wall_coplanar_with_a_corridor_mouth`,
the relay's crew and furniture walks (`every_crew_walk_between_its_sites_is_clear_of_walls`,
`every_crew_walk_is_clear_of_the_ships_furniture`, `no_crew_figure_is_ever_on_a_plot`,
`every_room_of_the_ship_has_a_floor_of_its_own`), the home's own layout tests (unchanged: the home
design is kept).

**Runtime checks**: `just verify-runtime` (boot and enter the world), `just verify-starts` (a
homestead and a cabin land on N1), `just verify-copresence --plots` (two players walk from their
doors to the commons and meet), `just verify-household`, `just verify-shared-build`,
`just verify-storeys` and `just verify-falls` (the home's stairs, now on a plot that is not at the
origin), `just verify-screens` (the screens den's screens, the chat monitor among them), the
audit's six vantages re-shot as "after" pictures, and new vantages `n1-overview`,
`n1-commons-garden`, `n1-cabin-row` judged by the visual-sweep.

### 6.5 The rungs after

Each rung is shippable alone, has its tests (red first) and its runtime check.

| Rung | What | Tests | Runtime check |
|---|---|---|---|
| 2. The drum | Roll Drum 1's floor: the transform (f64 on the CPU, CLAUDE.md's planet-scale rule), up is radial, homes rolled with it (walls radial, floors following the curve), the spin as a frame (the planet surface walk already takes `up` as an argument, habitat-generation.md:131-158), the far side drawn (L2), the sunline lights the floor on one shared day (3.13: 250 lux melanopic EDI at the eye by day, 10 in the evening, 1 in bedrooms at night) | the transform round-trips within 1 mm at 250 m; a walk around the whole circumference returns to its start; footing on a rolled floor at every storey; the light rules over every home's rooms | a new `verify-drum` rig (walk 100 m spinward and back, up vector and footing judged); vantages `drum-floor-noon`, `drum-far-side` |
| 3. Sectors and neighbourhoods as data | the sector template (3.15: a half ring of three neighbourhoods, its civic heart, farm band and workshops), neighbourhood templates, the generator, stable plot ids, plots that turn, Sector 1 whole and the next sectors of Drum 1, apartment blocks drawn from `data/ship/blocks/` | the planning rules over the generated layout (green space within 300 m, 3 trees in view, 30% canopy, the walking limits: 3.13); the layout's areas within the space program's (3.12); ids stable under regeneration; no overlap | `verify-copresence` with a dozen players (the co-op floor) |
| 4. Arrival | the bow, Hangar Bay 1 as a walkable zone, the Arrivals hall and desk, the arrival lift down the fore end cap, General Services at the Fore Landing, the transport (game-setting-and-intro.md rungs 2 and 3) | the arrival path is floor end to end; every desk step reachable; respawn rows resolve | a new `verify-arrival` rig |
| 5. Engineering and the ship's supply | the spine's engineering segment, ship machines and lights on the ship's meter and ledger, hum sources at the engineering segment and the stern (`data/audio/hum_sources.ron`), the noise rule reading the same rows (each with its sound power and its room's wall loss), air zones | no ship machine on a household meter; every bedroom inside the night noise rules of 3.13; no home in an industrial air zone | `verify-runtime`; the hum level read at three vantages |
| 6. Farms and freight | the farm band as real machines filling the mess halls' stores (replacing the stand-in "36 meals a game day"), parcel lockers, freight lanes, the Aft Landing depot, the spine freight rail | a meal's food traces to a farm row; freight never shares passenger paths | `verify-starts` (a cabin eats from the farms) |
| 7. Civic | the Concourse, the Medical Bay, the greenbelt (park, lake, arena field, school and Library hall) | 15 minutes to every daily need | vantages and a walk rig |
| 8. The exterior | the bow, the sectors, the stern drive, the radiators, the drums turning, at the size question 1 settles; the hull wrap retired | the exterior is built from the sector rows | `verify-runtime` exterior vantages |
| 9. MMO scale | claim order across neighbourhoods and sectors, interest by neighbourhood, crowd tiers 1 to 3 | per-frame cost flat as population grows (crowd-simulation.md); no NPC household above its home's design occupancy (3.13) | `npc-crowd-stress` measurements |

Drone mining has rungs of its own ([drone-mining.md](drone-mining.md) section 10). Its rungs 0 and
1 (distances, propellant and hold in the automated loop) should land with this plan's rung 1, so
the Survey quests, re-pointed from the wild nodes to the drones, have a working ore source; the
bow's drone bay and ore intake arrive with rung 4 (arrival builds the bow).

### 6.6 What depends on today's placements, and how each moves

| Depends | Today | Moves how, and when |
|---|---|---|
| tests/visual/vantages.json: 30 aboard-the-home vantages (11 home views, 3 ship-scale, 3 screen-faced, 13 Maps) and their `expect` text (the golden specs) | 14 of them carry a pose in ship metres that assumes p1 at the origin (the camera request's "home-frame") | Rung 1 adds a plot-relative pose (`frame: "plot"`) to the camera request; home poses move to it unchanged; screen-faced ones need nothing (they park by screen id); `ship-first-street`, `ship-cabin-row`, `mess-hall-counter` are re-authored for N1 |
| scripts/home-vantages.json (32 poses) and scripts/photograph-home.js | "on plot p1 the home sits at the ship's origin, so they are ship metres too" | the same plot-relative frame, rung 1 |
| `just verify-copresence` | spawn (27.5, 1.7, 143.5) inside p2, meet pose (76, 1.7, 64) in the Commons, the door-points fixture scripts/tests/fixtures/door-points-p1.json | re-authored for N1 in rung 1; the fixture regenerated (it is regenerated on every ship change by design) |
| `just verify-falls`, `just verify-storeys` (scripts/lib/falls-judge.js, storeys-judge.js) | walk the home's stair in home-local metres | plot-relative; the home design is unchanged, so the walks are too |
| `just verify-screens`, `verify-live-screen` | park by screen id in the great room's screens den | nothing (the home design is kept) |
| `just verify-starts` (scripts/lib/starts-judge.js) | cabin row and homestead plots on First Street; a cabin's meal at the Commons | re-pointed to N1, rung 1 |
| The farm | crops keyed by machine and tower ids | ids kept (home and commons), so crops carry; the showcase replant is unchanged |
| The in-world screens, the wall screen showing chat (desk_monitor_2, page:chat, data/machines/home.ron:3709) | in the home design | nothing; the recreation room's screen (`rec_screen_1`) moves with N1's commons, id kept |
| Reactor metering per home | every zone's lights and the Commons' machines on each home's meter | rung 1: ship lights and ship machines leave household meters (the ground could not be lit otherwise); rung 5 builds the ship's own supply |
| The relay's world (rooms from the ship file), crew chores (data/npc/chores.ron), posts (crew.ron), the stores (data/food/ship_stores.ron) | spots chosen to dodge the room block | re-authored for N1's commons, rung 1 |
| Rust tests that read the shipped ship or home files | 52 files, 145 call sites; constants such as `P1_DOOR`, `P2_DOOR`, `COMMONS` (src/engine/home_plot.rs:1881-1884), the relay's `room_for_position` points (ship_world.rs:540-541), the stair tops (survival_env.rs:565-568) | rung 1 updates each; the home-local ones stay |
| crates/humanity-ship/src/hull.rs tests | count neighbours and lids of the twelve plots | rung 1 (the hull off by default; its tests keep testing the code on a fixture) |
| The ship's hum (music.md): `data/audio/hum_sources.ron`, positions in ship metres, the first drive source at "the ship's stern" | not yet built; if it lands before the wipe, its stern is today's slab's end past p12 | rung 1 keeps one engine source at Drum 1's aft end (axial 2,000 m, the spine) so the hum already rises toward the Aft Landing; rung 5 adds the engineering segment's sources |
| The Maps page's ship symbol and its rigs (scripts/lib/map-ship-check.js and the others) | the ship as one symbol in orbit | nothing in rung 1; rung 8 (the exterior) |
| Quests: Initial Survey, Distant Expeditions, the explore quest, getting_started | ore from the wild outcrop and vein; fixed places; "find your home" | rung 1 re-points the ore to the mining loop and the places to anchors (question 8) |

## 7. Questions for the operator

Each with a recommendation. The wipe itself waits for his read of this plan. His answers of
2026-11-06 are in section 1.1 and of 2026-11-07 in section 1.2; a question marked DECIDED is
settled, one marked OPEN keeps its recommendation until he answers.

1. **How big is the whole mothership, and how many live aboard?** DECIDED 2026-11-07: aim for 1
   billion and 10 billion, in sectors of 500 ("Let's start with a sector for 500 people."). The
   research on 500 is in 3.15. OPEN, the consequence: the honest answer is a **fleet**, about 204
   ships for a billion and 2,033 for ten billion, each 332 km long with 246 drums of 1 km radius
   (3.16). *Recommendation:* accept the fleet (one spine cannot carry them), with the bulk of the
   population in 1 km drums spinning at 0.95 rpm and Drum 1 kept at your 250 m as the first.
1b. **Drum 1's length against spin stability** (new). A cylinder flying free spins stably only up
   to 1.3 radii long; Drum 1 is 8 (3.2, 3.16). *Recommendation:* keep its radius and its 2 km,
   built as a row of short drums of one ring each (263 m, two sectors), each stable on its own,
   turning in pairs, with active damping on the spine as well; the other choice is one 2 km drum
   held by active control alone, which the sources name but which fails dangerously if the control
   fails (a slow tumble end over end). *Updated 2026-12-15* for the homestead grid: rings of 300 m,
   one sector each, in three counter-rotating pairs (3.17.2; question 17).
2. **Cylinder or hyperboloid for Drum 1?** DECIDED 2026-11-06: a plain cylinder.
3. **Where does a home's light come from inside the drum?** DECIDED in part 2026-11-06: the
   sunline ("I look forward to seeing it."). OPEN: piped sunlight at a star, lamps between the
   stars, which follows "is the fleet at Earth or between the stars" (game-setting-and-intro.md
   question 2). *Recommendation* as before: glass roofs and the homestead's solar panels read the
   sunline's light, and between the stars the ledger shows that every panel watt was a reactor
   watt first. *Since 2026-12-15 this is the biggest number in the ship* (3.18.1): near a star a
   homestead ring averages about 2 kW a person, and between the stars 24 to 112 kW, depending on
   what the lamps light. If jumps are short (3.14), the fleet lives near stars almost all the time.
   *Since 2026-12-22* it also stops between the stars to recharge and gather, about four times a leg
   (1.23), about a week each time, and the lamps are on for all of it.
4. **One level or many for homes?** DECIDED 2026-11-06: one level, the drum floor; one homestead a
   plot, never stacked; homes may have their own storeys; apartments stack around an atrium (3.6).
5. **What do we keep of today's home?** OPEN. *Recommendation:* the homestead design whole (your
   2026-09-19 redesign and the upper floor) as every homestead's template; drop the train
   platform, its ramp and the teleporter pair from it (transit belongs to the ship); a respawn pod
   beside the bedroom when respawn-and-revival.md settles how waking works.
6. **Your garden and save.** The garden: DECIDED 2026-11-07, "Wipe it." The rest OPEN.
   *Recommendation:* keep your character (name, look, outfit, skills, inventory,
   quests); move your car home.
7. **The old walls in the Commons.** DECIDED 2026-11-06: the showroom ring to its own exhibit room,
   the room block retired.
8. **Berry bushes, salt flats and ore veins aboard?** DECIDED 2026-11-06: none aboard; ore from
   distant asteroids by drone ([drone-mining.md](drone-mining.md)); fibre, berries and wood from the
   ship's farms and orchards; the Survey quests change to match.
9. **The districts.** DECIDED 2026-11-06: all fourteen out now, each back as a real walkable place
   in its rung; realism the standard.
10. **Cruise thrust.** DECIDED 2026-11-07: a mechanic with no thrusting, the jump ("Like a
    teleportation tech requires no thrusting."), named as made up; thrust only to manoeuvre, at
    most 0.05 g, routinely 0.02 g; floors fixed (3.14).
10b. **Do the motherships now jump?** **DECIDED 2026-12-22** (1.23): "The discs were what allowed the
    jumping. The rings don't have jump ability themselves." In several hops, "so that we have stops
    between stars for gathering material and a recharge time for the jump." As asked: your
    2026-11-07 answer replaces the 2026-11-03 "small
    craft jump, the motherships never do" (game-setting-and-intro.md 10.1). *Recommendation:* yes,
    the whole fleet jumps between stars, small craft and drones jump short distances from it, and
    game-setting-and-intro.md's question 1 is re-read with that.
11. **How far must homes be from the loud places?** DECIDED in direction 2026-11-06 ("We want to
    maximize crewmember health."). The rule is computed, not a fixed distance: every bedroom under
    40 dB outside and 30 dB inside at night from all sources together (3.13).
12. **Neighbourhood 1's mix.** DECIDED 2026-11-06: homesteads and the cabin block side by side.
13. **The mix of homes.** OPEN. At 8% homesteaders Drum 1 holds about 7,800; at no homesteads
    about 11,500; at all homesteads about 1,200 (3.12). A sector of 500 at 8% has 16 homesteads.
    *Recommendation:* keep 8% as the default and let each server set its own mix in data, so a
    server that wants more homesteads opens its next sector sooner.
14. **One level of farms under the sunline, or two under lamps?** DECIDED 2026-11-07: "Let's start
    with one but, allow for two or more." (`[farms] levels`, 3.12.)
15. **The bow's room for private craft.** The word: DECIDED 2026-11-07 (a "cradle" was a parking
    spot for one craft, not a way of reviving people; it now says parking spot). The number: OPEN.
    One parking spot for every 20 people fills the proposed bow (120 m across, 300 m long) at
    about 11,500 people (the spot is 200 m2 since 2026-11-13, a real four-seat craft with its clearance). *Recommendation:* keep one for every 20 people for Drum 1, and give later
    drums hangar decks of their own in their spine hubs rather than one ever-growing bow.
16. **Drone mining.** DECIDED 2026-11-07: drones jump only to discovered nearby asteroids, comets
    and the like, never between stars ("Maybe not jump between stars but, at least jump to
    discovered nearby asteroids/comets/whatever."). OPEN: where the drone is kept.
    *Recommendation* as before: in the bow's drone bay, the home's drone hangar becoming the console
    you fly it from ([drone-mining.md](drone-mining.md) sections 2, 4 and 8; its open questions in
    section 12).
17. **Ring size and the train** (new, 2026-12-15). OPEN. *Recommendation* (3.17):
    - **Build the ship from sector rings,** 250 m radius and 300 m long, 496 homes each.
    - **Pair them,** spinning opposite ways about a small still hub: a car of 992 people.
    - **Drum 1 is three cars** (2,976 homes, 1,980 m) between the bow and the stern, and it grows
      car by car.
    - **The bulk drum stays the 1 km drum** (3.16).
    - **A colony that leaves** is a colony module: one pair of 1 km rings and its locomotive
      (1.9, 3.19; question 21).
18. **The shield on each spinning ring, or on a still shell?** (new, 2026-12-15). OPEN, and it
    reverses part of 1.5's decision 8 ("on a non-spinning outer shell"), which you approved on
    2026-11-13. *Recommendation:* on each spinning ring, with its reactor and radiators, the way
    Kalpana One does it.
    - **What that removes:** the shield passing a spinning hull a few metres away, which Kalpana
      One calls "a catastrophic failure mode", and tens of megawatts of heat or power crossing a
      bearing, a hundred times anything built.
    - **What it costs:** about 17% more water per person, a hull about twice as strong, and gentler
      manoeuvres (3.17.3).
    - *Since 2026-12-18:* question 29 keeps the shield on each ring and adds still discs and
      collars over the ends, so the roof is clear glass (3.22.11). *Since 2026-12-19* (question
      31) the rings are bare instead, and since 1.16 nothing carries a shield.
19. **What the grass is** (new, 2026-12-15). OPEN. Between the stars, the grass is the second
    biggest load after the gardens' lamps (3.18.1). The choices for 0.155 km2 a ring:
    - a shade-tolerant lawn, about 11 mol a day: 12 MW at all-on;
    - pasture, about 18 mol: 20 MW;
    - ground cover that needs only daylight: under 1 MW.

    *Recommendation:* the lawn as the default, with pasture as a per-sector choice in data for
    sectors that keep grazing animals.
20. **Where bulk rock is processed** (new, 2026-12-15). OPEN. *Recommendation:* never inside a ring.
    A still, mostly automated works car in the train, or a processing ship alongside, turns rock
    into water, metal and carbon, and presses its tailings into shield blocks (3.18.7).
21. **The colony module's size** (new, 2026-12-15, after 1.9). OPEN. *Recommendation* (3.19):
    - **The rings:** one pair of 1 km rings, 1,200 m long, holding 15,882 homes.
    - **The founders:** about 10,000, so the homes are two thirds full with room to grow.
    - **The reactors:** about 900 MW, so food grows even if the mirrors fail.
    - **The locomotive:** 200 m across, with about 143 m of bays and parking (corrected
      2026-12-17, 3.19.3), plus the works and the drive.
    - **Two to a system:** about 20,000 people with the way gate.
    - *Since 2026-12-16 (3.20), for larger modules:*
      - **Sizes:** a module of 100,000 is two rings 4.9 km across; one of 1,000,000 is two rings
        15.5 km across. Both are rungs of the same design, not a new one.
      - **Shape:** every ring stays about 1.2 radii long, the cheapest shape that spins stably. A
        roofed band is the other way to a 10 km span (sized in 3.21; question 22).
      - **Hull:** high-strength steel for the 1 km ring. Past about 2.5 km, carbon fibre
        composite. If that hull must be metal, maraging steel with a molybdenum source, or else
        titanium alloy. No metal at 7.8 km.
22. **A glass roof for the big rings** (new, 2026-12-16, after 1.10). OPEN. *Recommendation* (3.21):
    - **The 1,000,000 and 100,000 rings:** a greenhouse roof of ribbed glass vaults, 142.8 m across
      and 66 m high at the crown, on columns over the cross paths, with no end caps.
    - **The shield follows question 18.** On the ring (its recommendation): about 10 m of water
      in sealed cells between two glass skins, which nearly cancels the air's push, and a deep blue
      view. Still: clear glass, and a hull carrying under a fifth of the drum's load.
    - **The roof's coating sets its heat:** about half its view is cold space, so it can be the
      ring's radiator.
    - **The 10,000 ring and Drum 1:** drums with flat caps.
    - **To research next:** where the fleet gets nitrogen for its air. A drum of 1,000,000 needs
      about 2,600 t a person; the roof about 47 t.
    - *Since 2026-12-18:* question 29 moves the roof's shield into still discs and collars, so the
      roof is clear glass holding only air, and its vaults turn to run round the ring (3.22.11).
      The roof is then no longer the radiator; the hull's outer skin is (3.22.9). Since 1.16 there
      is no shield water anywhere.
23. **The standard ring** (new, 2026-12-18, after his "Rings could be fixed radius/thickness").
    **DECIDED 2026-12-19: ring D is removed; the standard ring is the widest steel ring, and the
    steel ship is built first** (1.14). His words: "Let's just remove the odd one. We want to stick
    with the latest calculations/designs for max size." What was recommended, kept for the record (3.22.3):
    - **The ring:** 7,765 m in radius and 1,878 m wide (39 row pairs), with 3.20.2's cross-section:
      about 100,000 homes, a city a ring. Ten make a million. (40,420 homes since the 34 x 55 m
      home, 1.12; no homes target since 1.13. Ring D is no material's widest ring: of 3.22.14's
      lineup, maraging steel's widest ring holds three times its homes at a fifth of its energy a
      home, and carbon's is the grandest.)
    - **The trade:** the big radius keeps 1.10's grand ring and the gentlest spin, but costs about
      three times the energy a home of a 2,465 m ring (69 GWh against 23), nearly all of it in the
      carbon hull. Ring B is the cheaper standard.
    - **The hull:** carbon. Aramid, basalt, maraging steel and titanium can hold a hull this size,
      but under a load that never lets up they weigh 2.5 to over 100 times as much, with no saving
      in energy found.
    - **The consequence:** a colony module becomes one standard pair between two end discs, 201,190
      homes, instead of question 21's 15,882; its founders fill a few sectors and grow into it.
    - *Since 2026-12-19* (question 32's lineup): steel at its own ceiling, a pair of rings 4.6 km
      across, costs about 13 GWh a home against ring D's 69, with smaller caps, if steel's 2 kWh/kg
      holds and its alloying is found in asteroid metal (3.22.14).
    - **The largest ring** (your question): 83 km in theory for today's carbon fibre. A bigger ring
      is a trade, not a wall: the energy a home climbs with the radius, so for ring D's energy a
      15 km ring holds about 45,000 homes and a 25 km ring about 17,000. Keep 7,765 m, and give it
      the T1100G fibre's hull as its 2030 material: about 27% less energy a ring, assuming a
      kilogram of it takes what T700S does to make (its figure was not found).
24. **The discs** (new, 2026-12-18). OPEN. *Recommendation* (3.22.5):
    - **One still disc design**, its fittings a list in data (since 2026-12-20 one disc a train,
      decided, 1.18 and 1.19). Yard discs at both ends of a train:
      the bow builds rings and carries the collector, the stern holds the hub, the still homes and
      Arrivals. End discs cap colony modules.
    - **The yard** builds each ring round its own rim, a bay at a time, like a tunnel-boring
      machine, then walks forward along the spine. Rings are added in pairs, spun up together.
    - **"A permanent ring"** read as: a disc never travels without a pair of rings of its own; when
      a train splits, each disc keeps the pair nearest it. Since 1.16 a disc may also undock and fly
      off alone, and its rings keep their air and their people.
    - **The ends:** each disc's face reaches past its rim to a skirt over the end ring, and collars
      120 m wide cover the gaps; with bare rings what slips past them is about 0.5 mSv a year.
      *Since 2026-12-19* (1.16) none of them holds water: the skirts, collars and closures are gone,
      and the discs stay as dry structures for the locomotive, the still homes and the docks.
25. **Still homes and the hub** (new, 2026-12-18). OPEN. *Recommendation* (3.22.6): mirror-relay
    windows (true colour, no radiation), bare glass only in the hub's shuttered dome; weightless
    living with a health rule, tracked in the realistic mode and a daily exercise in the simplified
    one. *Since 1.16* a still home's walls are its whole shield, and it needs a storm refuge of its
    own. *Since 1.23* the still homes are read as the disc's crew's (J). *Recommendation:* each of
    them keeps a plot in a ring too, so nobody has to live weightless all the time.
26. **The jump module** (new, 2026-12-18). **PARTLY DECIDED 2026-12-22** (1.23): the jump core is in
    the disc and the rings have none; a crossing is several hops with stops of about a week to gather and
    recharge (question 42); a disc can leave its rings and jump alone. The rest is OPEN. *Recommendation* (3.22.7): the field filling the train from the disc to the
    bow's mast, craft travelling docked or parked in the bore; a hop of 1 light-year to start;
    the charge a data row, mass x (an opening term + c x distance); the yard disc as the factory
    that "produce[s] more gates" (game-setting-and-intro.md 10.4).
27. **The pace, the budget and the ledger** (new, 2026-12-18). OPEN. *Recommendation* (3.22.8):
    - **One ring a leg**, the leg's length a data row in two modes. The game's leg is yours to set:
      a year's leg asks the yard for 1.2 Mt a day and 0.79 TW, a 90-day leg for 4.8 Mt and 3.2 TW.
      A bare ring D is about 6,960 TWh, nine tenths of it the carbon fibre and its precursor.
    - **Combat** is a line in the fleet's budget, counted in fabricator time and value, not tonnes.
    - **The ledger** moves from unlimited stock in rungs: stock shown, the yard drawing on it, real
      stock for optional goods (essentials never refused), then trade.
28. **Food by sunlight** (new, 2026-12-18, his question 6). OPEN. *Recommendation* (3.22.9): the
    train's axis on the star, a still collector ahead of the bow, a mirror labyrinth through the bow
    disc, a beam down the axis, and a sunline in each ring aimed at its own floor, so each ring
    keeps its own day; the collector across a star's planets (out to Jupiter it pays for itself
    against lamps within 17 days), lamps between the stars; farm rings a per-ring choice in data;
    one shared day by default.
29. **The roof's shield and its vaults** (new, 2026-12-18). OPEN. *Recommendation* (3.22.11): the
    roof's shield moved into still end discs, their faces reaching past their rims to skirts over
    the end rings, and collars 120 m wide over the gaps, so the roof is clear glass holding only
    air (the first version left a slot open at each end: 3.22.5; the rings bare since 2026-12-19,
    question 31); the vaults
    run round the ring, 48 m across over each row pair, their ties standing in the streets like
    street lamps. Since 1.16 no disc, skirt or collar holds water either: nothing on the train is a
    shield.
30. **The thrust caps** (new, 2026-12-18; a correction to 3.14). OPEN. At these masses no drive can
    push at 0.02 g. *Recommendation* (3.22.5): the drive's data row is its power and exhaust speed,
    and the push follows from the mass. On the yard's 0.79 TW that is about 3.4e-7 g for a 10-ring
    train and 5.9e-7 g for a colony module (6.5e-7 and 2.2e-6 g since 1.16), burning about 91,000 t
    of propellant a day; 1e-5 g
    would take 30 times the yard. 0.02 and 0.05 g kept only as the caps the floors are built to.
31. **Radiation, now that bodies come back** (new, 2026-12-19). His words:
    > "Okay, so, space radiation keeps coming up as a problem. How much of a problem is it actually? We need to keep in mind that when players die in combat or whatever they appear in a new body at their home. We'll say our specific DNA acts as the antenna for our soul. Only the most recent body can be active so only one version of ourselves can be alive. I'm not sure what the animation for resurrection should be yet. What if we stopped caring about the radiation other than like high dose local radiation or is interstellar radiation insanely strong?"

    **DECIDED 2026-12-19: bare rings, then no shield water anywhere** (1.11, 1.16). Asked "Drop the
    shield from the rings and keep it in the discs?", he answered: "Yes, bare rings". Asked whether the screens say "soul" or keep the
    design's word, "mind": "we can keep mind for now." The numbers ([the fleet-train research, section 12](../reference/research/2026-12-18-fleet-train/README.md#12-how-much-radiation-matters-now-that-bodies-come-back-2026-12-19)):
    cosmic rays between the stars are slow, 1.5 to 3 Sv a year with no shield at all. They never
    make anyone sick quickly, only raise cancer and cataracts over years, and a new body grown from
    the genes a person was born with carries none of it. What is strong is local: a big solar storm
    (1972's would have given 1.3 to 1.6 Gy within hours), a giant planet's belts, a reactor, the
    drive's exhaust, a weapon. What follows:
    - **Play,** as his question put it, only the strong local doses matter: Simplified does not
      count cosmic rays at all; Realistic counts a lifetime dose as a slow health figure that a new
      body clears; both keep the strong local sources real, with the
      crew implant's dose and flare alarms (game-setting-and-intro.md, section 2.4) and shelters.
    - **The ship, decided first:** the shield's depth a data row per ring and per disc: bare rings,
      and discs, skirts and collars that kept their 10 t/m2, the collars back to 120 m (3.22.4). A
      ring D falls from 1,456 to 442 Mt and from 22,600 to 6,960 TWh, a year's leg asks the yard
      for 0.79 TW instead of 2.58, a 10-ring train halves to 9.5 Gt, and a floor near a star takes
      about 35 to 125 mSv a year instead of 1 to 2 (first written 30 to 110; corrected in 1.16).
      The floors still stop solar storms everywhere. For the train's rings this replaces the 5 mSv
      a year chosen on 2026-11-13 (section 1.5, point 8).
    - **The rest, decided the same day: no shield water anywhere** (1.16). Asked about the discs'
      and collars' water, he answered: "Let's go ahead and get rid of it. Since we got rid of the
      main shields." The steel ship falls to 0.75 Gt and a ten-ring train to 5.0 Gt; a floor near a
      star takes about 85 to 150 mSv a year on the steel ship and 115 to 240 in that train; storms
      are sat out in a refuge on the underside below each home, and the water's other jobs move into
      tanks. The discs stay, dry, for the locomotive, the still homes and the docks; each ring is
      sealed by its own edge walls, so a disc can undock and fly off and its rings keep their air
      and their people.
    - **Not chosen: storm-proof only** (the discs and collars keep 20 cm of water): 5.1 Gt, at about
      110 to 225 mSv a year in the ten-ring train. The refuges stop storms with no water at all.
32. **One mothership per material** (new, 2026-12-19). His words:
    > "What if we design a mothership cap and ring our of the different materials. Like this one is steel. This one is titanium. This one is carbon fiber. Etc. Just aim for the reasonably largest they should be in diameter. Maybe the thickness could be variable to fit capacity numbers. That way everyone gets to learn the science behind it all."

    OPEN. *Recommendation* (3.22.14; since 1.14 the steel ship is built first and the others follow
    once it works):
    - **Eight ships,** one each of S690QL steel, aluminium, basalt, titanium, maraging steel, aramid
      and the two carbon fibres, each pair of rings as wide across as a rope of its material could
      hang (4.6 km for steel to 113.5 km for T1100G carbon), where its hull weighs what it carries.
    - **"The thickness"** read as the rings' width along the axis, the widest that spins steadily
      by default and a field anyone can change, the homes what fits (1.13); the caps in the ship's
      own material.
    - **Shown** side by side in Compare ships with a card each, and taught on a Library page.
    - **What it found:** a home's cost follows what a kilogram takes to make, so steel at its
      ceiling is the cheapest ship and carbon the grandest; and the caps, a third of each while
      they held water, are 2 to 7% since 1.16.
33. **The mass a home** (new, 2026-12-19). His words:
    > "I guess at this point we can also calculate the weight/mass allotment per home? Should it be like the rule of thirds? 1/3 is mother structure. 1/3 is static stuff like reactors, machines, homes. The 1/3 is mobile stuff like spaceships, tanks, mechs, gear, power armor, etc. Unless there's a better way to calculate that allotment?"

    **DECIDED 2026-12-19: allot by where a thing sits** (1.11, 3.22.15). Asked "Adopt the allotment
    by where a thing sits?", he answered: "Yes, adopt it". What was adopted:
    - **Allot by where a thing sits, not by thirds of the mass.** On the floor, 1 t/m2 above the soil
      (911 t a home's share of the floor), which the hull is sized to; in the still bays, 100 t a home
      for what flies; heavy zones rated higher, their hull thicker.
    - **The ship's own share** (8,522 t a home; 4,058 since 1.16 took out the discs' water) is not
      allotted: it follows what the homes carry.
    - **The thirds as shares of the fleet's output** instead, a server setting: a third on mobile
      things is a world-war economy (the United States spent 35.8% of its GDP on arms in 1945).
    - **Not chosen: thirds by mass.** A mobile third on top of today's train is 4,717 t a home, 4.7 Gt,
      50% more charge for every jump and a third less push (2,485 t and 2.5 Gt since 1.16).
34. **A million homes on the bigger plot** (new, 2026-12-19, after 1.12). **DECIDED 2026-12-19: no
    homes target** (1.13). His words: "I'm not concerned about hitting a specific number of homes per
    ring any more." What was asked, kept for the record: with the 34 x 55 m
    home a standard ring holds 40,420 homes. *Recommendation:* keep ring D as it is and let the
    million-home train grow to 26 rings (1,050,920 homes, about 52 km long). The yard still builds one
    0.44 Gt ring a leg on 0.79 TW, the fleet grows by 40,420 homes a leg, and every ring stays a city.
    - *The other way:* ten rings about 4,600 m wide (62 row pairs, 100,241 homes each, inside the
      1.2 radii a ring may be), 1.08 Gt each: a ring every two and a half legs on the same yard, or
      1.94 TW for a ring a leg. Fewer collars and bearings, the same energy a home.
    - Neither train is a goal now; the fleet-train research's ten-ring figures (its sections 2 to
      10) stay as a worked example.
35. **The steel ship's crew** (new, 2026-12-19, after 1.15). OPEN. *Recommendations*
    ([crowd-simulation.md](crowd-simulation.md#crew-who-do-the-work-and-have-lives-2026-12-19)):
    - **How many:** one adult per home less a tenth kept free for players and for moves, about
      29,800 of the 33,154 homes. A free share is what lets a household move or a player arrive.
    - **Children and a fixed number:** the fixed number counts adults. A child is born into a
      household and, once grown, takes a free home on their ship, or moves to a ship that has one,
      so families spread through the fleet as he describes.
    - **Respawn:** crew come back in a new body at home as players do (the one mind, one body rule of [game-setting-and-intro.md](game-setting-and-intro.md#21-the-rule-one-mind-on-two-supports-never-copied); question 31), so a death is a memory, not a hole in the crew.
36. **The Captain, and the hangar's way out** (new, 2026-12-19 evening, after his ideas of a demo
    character to follow, the captain's duties, donor-named crew and a busy hangar feed).
    **DECIDED 2026-12-20** (1.17): the Captain is called Captain for now ("Not sure yet. We'll just
    call him Captain for now."), a hall shares its locks ("I think a shared hall makes sense."), and
    the website shows the Captain's home ("Yes, let's have it be the Captain."). The
    plan is in [crowd-simulation.md](crowd-simulation.md#following-someone-the-captains-day-the-whole-ship-donor-names-and-a-busy-hangar-2026-12-19)
    (Proposal): the Captain is the first person anyone can follow, in the app with a camera and
    on the website as his day, his whereabouts and his live home.
    - **The Captain's name.** The intro's address calls him only "your Captain"; the plan works with
      any name.
    - **How a craft leaves the underside** (1.12 set the hangar's size, not its door).
      *Recommendation:* a few locks in the underside's floor shared along each hangar hall, not one for
      every home: fewer holes in the hull, a place where neighbours meet, and the busy hangar feed
      (a hall's 470 or so homes pass its locks about every 90 seconds at a trip a home a day).
    - **The website's example home** becoming the Captain's live home. *Recommendation:* yes, in
      the example's own shape, its generated file kept as his day 1.
37. **One disc a train** (new, 2026-12-20, after his "Since we're not concerned about radiation that
    much we could have a single disc per train"). **DECIDED 2026-12-20** (1.18, 1.19): "Also, let's
    only have one disc. That way one side of the ship is always open with a place to see stars or
    the planet." *Recommendation* (1.18): adopt it, the disc
    at the stern holding the yard, the docks, the drive, the jump core, the hub and the still homes,
    with a light mast at the bow for the crops' collector and the jump field's second pole.
38. **How close a ship watches a planet** (new, 2026-12-20, after his "Like Earth orbit it'd be cool
    to have the open side facing the planet. Or the sun."). **DECIDED 2026-12-20** (1.19): "Yes,
    one-day orbit". Earth looks 17 degrees across; the spine where the pair's couple runs is a
    steel tube with a 0.35 m wall (14 Mt, 2.0% of the steel ship; 28 TWh, 2.7%; 0.46 m for the ring as it is now, 1.29). The first figure
    put to him, a 1.2 m carbon wall, hid its energy (1,640 TWh) and is withdrawn.
39. **Larger windows in the roof** (new, 2026-12-20, after his "Do they have to be 2m spacing or is
    there a way to have larger windows?"). **DECIDED 2026-12-20** (3.21.3): "I think we should go
    with the bigger panes. ... The better view might be worth it despite the extra cost." Panes 2 m
    wide between slim bars every 2 m, with no mullions, confirmed: "Let's proceed with the 2m
    ones." What hides the sky is the ribs' depth, not their
    spacing (3.21.3's note of 2026-12-20). *Recommendation:* slim round tension bars in place of
    the deep ribs, still every 2 m, with a deep arch every 21 m to hold the roof up without its air,
    and the panes kept at 0.5 m. Panes 1 m wide halve the mullions (10% of the sky to 5%) for 2.5 to
    4.9% more mass and 3.4 to 6.8% more energy a home; 2 m panes drop them for 7 to 15% and 10 to
    20%.
40. **A clearer view toward the open end** (new, 2026-12-20, after his "Is there any way we could
    increase visibility in a scientifically accurate way?"). **DECIDED 2026-12-20** (1.21): the
    coatings and bonded panes ("I like the sound of this."), the front wall and promenade ("I
    definitely want to keep this. Great idea.") and the observatory ("That could be cool too!"),
    with his direction of places to visit for events and pictures; the turned vaults to be built
    and judged by eye ("I guess we can see how it looks this way."). *As recommended:*
    wide-angle coatings on every glass surface and the panes bonded into one block, the debris
    pane apart; the vaults turned to run round the ring, with valleys over every third street; the
    bow ring's glazed front wall with its promenade; and an observatory on the mast's tip. Through
    the roof the open end then shows 55% of the view at 5 degrees and 68 to 81% from 10 degrees
    up, against nothing below 11 today. The price is the view round the ring between 14 and
    30 degrees and columns in every third street. The sawtooth, a new tension roof and a mirror
    round the spine are worse (1.21).
41. **The light at a stop between the stars** (new, 2026-12-22, after 1.24's sums). **DECIDED 2026-12-23** (1.25):
    "Sounds good to me." An ordinary day everywhere, in the rings and the disc alike: gardens, orchards, lawns and streets, on 28 of a
    ring's 34 reactors. The light fails only when reactors or cooling panels are damaged or switched off, and then the lawns and
    streets dim first, the trees next, and the beds last. So a dark street means something needs fixing. He added that the fleet
    is healthy and safe most of the time, and that drills are simulated, with nothing damaged. The order is in
    `data/ship/lamps.ron` ([ship-lamps.md](ship-lamps.md)). *Until 2026-12-23* we thought lamps could never light the whole floor,
    because the ring could not shed the heat. With the best reactors it can, if their turbine, which nobody has built yet, works
    as designed.
42. **How long a stop lasts** (new, 2026-12-22, after 1.24's sums). **DECIDED 2026-12-22:** "About a week". His
    server runs in real time, so that is a real week, four times on the way to a neighbouring star. It takes 30
    reactors on the disc, which also make it ready to jump alone in 10 hours (1.24). The jump's charge is our own
    number, so if a week ever feels too long, halving the charge halves the stop with nothing else to build.
    *Since 2026-12-23* better reactors could charge it in about two nights (1.25), so the charge is set from his week.
43. **One glass vault over each street** (new, 2026-12-23, found while sizing what holds the hull against the air). Today each vault of
    the roof covers three streets, 222 m, and rises 36 m, with its columns down the middle of every third street. That width was our
    suggestion (1.21), to be judged by eye. *Recommendation:* a vault over every street, 74 m wide and rising 18.5 m, with its columns along
    the back fences between gardens, two to a plot. No street or hangar hall then has a column in it, more of the ring's
    far side shows overhead (56% gets through at 30 degrees, not 31), and a ring comes out 7% heavier than we count today, not 32% (3.21.3). The price: the roof's crown is
    48.5 m up, not 66, a gutter runs over every back fence, each garden has two columns on its fence, the mall's covered walk and
    the pasture have columns down their middle and the town square along its edge, and more gutters cross the view low
    toward the open end (50% gets through at 10 degrees, not 58). He asked to see both first (2026-12-23). Both roofs are data, so
    they can be drawn side by side before he chooses.

## 8. Sources

Design documents read for this plan: [the-mothership.md](the-mothership.md),
[mothership-superstructure.md](mothership-superstructure.md), [ship-superstructure.md](ship-superstructure.md),
[ship-homes-and-logistics.md](ship-homes-and-logistics.md) and its increment plans
[5](ship-homes-increment-5-plan.md), [5b](ship-homes-increment-5b-plan.md), [6](ship-homes-increment-6-plan.md),
[7](ship-homes-increment-7-plan.md), [ship-life-support.md](ship-life-support.md),
[leaving-the-ship.md](leaving-the-ship.md), the six earlier home docs (folded into
[home-grid.md](home-grid.md) section 17 on 2026-12-20), [homes-as-profiles.md](homes-as-profiles.md),
[gameplay-loop-map.md](gameplay-loop-map.md), [game-setting-and-intro.md](game-setting-and-intro.md),
[habitat-generation.md](habitat-generation.md), [gravity-and-movement.md](gravity-and-movement.md),
[crowd-simulation.md](crowd-simulation.md), [closed-loop-test.md](closed-loop-test.md),
[game-modes.md](game-modes.md), [two-realities.md](two-realities.md),
[../game/ship_zoning_transit.md](../game/ship_zoning_transit.md), [../game/humanity_one.md](../game/humanity_one.md),
[../PRIORITIES.md](../PRIORITIES.md) (sections Day 4 and D), [../STATUS.md](../STATUS.md).
Data: data/blueprints/ship_structure.ron, data/homes/, data/machines/, data/entities/,
data/npc/, data/food/ship_stores.ron, data/stations/home.ron, data/ship_power.ron, data/sounds.toml.

Added with his answers (2026-11-06): the findings
[2026-11-06-space-program-sources.md](../reference/findings/2026-11-06-space-program-sources.md)
(NASA SP-413's space program, the GSA's circulation guide) and
[2026-11-06-noise-and-sleep.md](../reference/findings/2026-11-06-noise-and-sleep.md) (the WHO's
noise, green space, housing and air guidelines, NASA's spacecraft noise limits, light at the eye);
[drone-mining.md](drone-mining.md); [music.md](music.md) (the hum); the data
[data/ship/space_program.toml](../../data/ship/space_program.toml) and
[data/ship/blocks/apartment_atrium.toml](../../data/ship/blocks/apartment_atrium.toml), read by
`scripts/space-program.js`.

Added with his second answers (2026-11-07): the findings
[2026-11-07-community-size.md](../reference/findings/2026-11-07-community-size.md) (Dunbar's layers,
Hutterite and Alpine community sizes, the 500 threshold, the 2021 critique and the reply) and
[2026-11-07-drum-limits.md](../reference/findings/2026-11-07-drum-limits.md) (hoop stress, the
1.3-radius spin-stability rule, steel, aramid and carbon composite strengths, the main belt's mass,
the ADA's floor slopes); [survival-garden.md](survival-garden.md) (the comfortable garden the
farms now grow); game-setting-and-intro.md 10.1 (the 2026-11-03 jump rule this plan's 3.14
changes).

Added for the sizing of 2026-12-15 (3.17 and 3.18):
[the ship-sizing research](../reference/research/2026-12-15-ship-sizing/README.md):
- A, power and data;
- B, industry and processing;
- C, spin, bearings and detachable drums;
- D, how many people a colony needs;
- the scripts behind every derived figure.

The same day's home-grid scans are in [home-grid.md](home-grid.md).

Added for the fleet as a train (2026-12-18, 3.22):
[the band-roof research](../reference/research/2026-12-18-band-roof-forms/README.md) and
[the fleet-train research](../reference/research/2026-12-18-fleet-train/README.md):
- the standard ring, the train and its discs, thrust, sunlight, heat, still homes, the jump, build
  pace and combat's share, with the scripts;
- NASA SP-413 chapters 4 and 5, O'Neill 1974, Nakamura's light pipes, the 10 parsec census, MSL's
  dose and ICRP 103, NASA on bone loss, worldsteel, UNEP, Ember, SIPRI and CRS RS22926.

Also [ship-homes-and-logistics.md](ship-homes-and-logistics.md) (the fleet ledger as built) and
[ship-generator.md](ship-generator.md) (the order).

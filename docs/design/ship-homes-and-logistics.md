# Ship homes, plots and moving goods

<!-- planned files: scripts/split-ship-home.js src/relay/storage/holdings.rs src/relay/storage/shipments.rs
data/transit/lines.ron -->

**Line references (checked 2026-12-16):** every `src/lib.rs` line number above 1,233 on this page is from before `lib.rs` was split into the frame stages (`src/engine/frame_<stage>.rs`, [frame-loop.md](frame-loop.md)); it no longer points at the code. Find the function a reference names in `docs/ai/code-map.md`.

**Since 2026-12-18** (ship generator goal 3, on the operator's "Yes, delete them"): the seed ship's file, its Commons, First Street, districts, cabins and
hull are deleted, and the plots are the generated colony module's (`crates/humanity-ship/src/ring_plots.rs`,
[home-grid.md](home-grid.md)). The sections below that name the seed ship's files record what was built
then.

**Status, 2026-10-03.** The operator decided the direction on 2026-10-03. Everything in this document about *how* to do it is an agent proposal. It was judged from three proposals (engineering build order, the player's view, logistics and city planning) and four read-only surveys done the same day. Nothing in this document had been built or booted when it was written.

**Since then (2026-10-12):** increments 1 to 6 have been built. Section 7 says, increment by increment, where what was built differs from this plan (and links the build plans of increments 5 and 6); sections 1.1, 1.2b, 2 and 9 carry short "as built" notes where increment 6 changed them.

**Checked against the code 2026-12-11:** increment 7 (stacked homes and decks) is built too, 2026-10-20 and 21 (v0.1534.0, v0.1537.0); its entry in section 7 now says where. Increments 8 onward are not built. **2026-12-21:** what a home's move carries, the berth at its kerb included (`src/engine/home_plot.rs`).

**Since 2026-12-23** the plan for making every plot of the ship a home, moving house, and the map on the town square's floor is section 10. Built of it by 2026-12-24: the ids, the open columns, the flat floor, moving house, the map on Your home and on the website, and bunks and the transport list; not the map on the square's floor (10.4).

How claims are marked:
- Repo facts cite `file:line`.
- World facts cite a link and the source's own date.
- "Computed" means arithmetic on cited figures.
- "Assumption" means a number of ours that data should replace later.

**What the operator decided on 2026-10-03, in his words:**
- "I would actually like the player homes in multiplayer to actually have their own locations."
- "on the MMORPG game mode there technically won't be any 'main player' but, a bunch of equal tier players."
- The starts: "the default full homestead with everything"; "a like apartment complex where players have a smaller home and several areas are shared with the group, like the mess hall"; "a bare minimum player style, like for kids or people with just not enough time to deal with the farming stuff."
- "I'd like players trading goods have to actually have the goods transported either by the player or an automated robot or some other method." Goods going to a different mothership take longer, and "That's why we also want trains, elevators, and other fast travel methods for getting around."
- "I'd like for player build area to be limited to their specific home. I don't like the idea of homes overlapping."
- "Players could meet anywhere on the mothership ideally. The mess hall, recreation room, crafting areas, hangar where all the private spaceships are stored, or whatever."
- "Embarking on certain missions could require grouping up in the hangar at a specific transport ship waiting for players."
- "We really want it to logistically make sense. Theoretically HumanityOS could be used for city planning."

**What he asked and left open:** "What starts do you think we could/should have?" and "I don't know what the proper terms or tiers would be." Section 1 answers both as proposals.

**His follow-ups the same night (decided):**
- Food for cabins and apartments is still physically accounted for: they eat from communal gardens and the ship's farms instead of tending their own, "kind of how homes in real-life are since most aren't homesteads"; a suburban house is limited to what its lawn can do. Section 1.3 already has this shape; it is now his decision, not a proposal.
- He is "fairly happy" with Cabin, Apartment and Homestead, asked which other styles exist, and then chose the FULL list: "I like the full list as it adds variety and allows for a full spectrum of colony spaceship designs." So every home type in section 1.2b is a data-defined kind, not just three starts.
- The full homestead is the default start ("the default full homestead with everything").

**Proposed here, not decided:** the names and contents of the starts, plot sizes, the neighbourhood layout, carrier speeds, the server tables, the order of increments, and every item in section 9.

**Earlier operator decisions this builds on:**
- The ship is premade. A player changes only "their specific home area in the spaceship" (docs/design/the-mothership.md:20-24, 2026-09-19).
- Editing in normal play is "confined to their default zone" (docs/design/game-modes.md:67-68, 2026-09-15).
- Co-op must "support at least a dozen" (docs/design/game-modes.md:260).
- The reactor should "essentially provide unlimited (at least to start)", metered (docs/PRIORITIES.md:453, 2026-09-27).
- No FTL (docs/design/gravity-and-movement.md:322-344).

---

## 0. In short

- **A full spectrum of home types, all with equal standing, every one a data file** (the operator chose the full list, 2026-10-03; section 1.2b). The three below are the core; Townhouse, House, Smallholding and Farm fill in between, and group forms (housing co-op, commune) are ways a block or a set of plots is run. The Homestead is the default start.
  - **Cabin** is the minimum: a private room; you eat at the mess hall and grow nothing.
  - **Apartment** is a small home in a block that shares a common house with a mess hall. The real-world term is cohousing.
  - **Homestead** is the full acre we have now.
  - A **group farm** is something homesteaders grow into later. It is never a start you pick.
  - A start sets how much space you hold and how much upkeep you carry. It never sets rank or how deep the simulation runs.
- **Homes are plots in one ship frame.** Plots never overlap. A player builds only inside their own plot. The relay assigns plots, and each player spawns at their own.
- **People meet in the ship's shared places.** Those places draw people because they do things a home cannot.
- **Missions gather in person** at a transport in the hangar, which leaves on a timetable.
- **Goods always sit in exactly one place:** a locker, someone's hands, a carrier, or a shop. Moving them takes real seconds at real speeds. Goods travel without you, so nobody waits at a menu.
- **The relay holds four new things:** who owns each plot, holdings, shipments in transit, and departures. Geometry, starts, carriers and lines live in data, shaped so the same model could load a real neighbourhood.
- **The first increment this week:** two players, two homes, each spawning at their own plot, proven by `just verify-copresence` in both join orders.

---

## 1. The starts

*Taken from:*
- the name Cabin, the UI words and the household rule: Proposal 2;
- floor areas and cohousing figures: Proposal 3;
- "starts, not tiers": all three;
- the group farm: Proposals 2 and 3.

*Contradictions resolved:*
- **The minimum start's name.** Berth (Proposal 1), Cabin (Proposal 2) or Quarters (Proposal 3). **Cabin.**
  - "Quarters" already names the rooms.ron type for *shared bunks* (data/rooms.ron:433-443) and the relay's Pioneer room `quarters` (src/relay/handlers/game_state.rs:897).
  - "Berth" is what docs/design/room-purpose-architecture.md:102 calls a home's id.
  - Either word would then mean two things. A cabin is the ship word for a private room, and children know it.
- **The middle start's name.** On screen it is **Apartment**, in a **block** with a **common house**. "Cohousing" is the accurate real-world term and is used in the design and in the Library page that explains it (Proposal 3 suggested the same fallback).
- **The Cabin's washroom.** Proposal 2 gave each cabin a private wet room, about 16 m2 in all. Proposal 3 shared washrooms per block of 40 or fewer.
  - This document recommends shared washrooms: that is how real berthing works, it saves floor area, and it gives the block a place where people cross paths.
  - It is open question 2.

### 1.1 The rule underneath

- **No start changes how deep the simulation runs.** The engagement design rejected that: "One simulation = one code path = far fewer failure modes than a tier matrix" (docs/design/engagement-modes.md:43).
- **A start is two things:** a home size, and a default engagement mode for each need. Modes are chosen "per-domain (water, food, fertilizer, energy), not globally" (engagement-modes.md:39). A player can change any of them later.
- **Difficulty is a separate axis,** chosen per world: no-fail or Hardcore (docs/design/game-modes.md:102-124, 245-253). A child can live in a Homestead on a no-fail world, and an expert can pick a Cabin.
- **The screen never says "tier".** The word reads as rank. The picker says **"Choose where you live"**, and changing later is **"Moving house"**.
- **Starts belong to a household, not a person.** The existing Family/Solo choice (src/config.rs:716-717, src/gui/pages/settings.rs:3585-3602) stays as the household-size dial inside any start, so you can have a Family Apartment or a Solo Homestead.
  - *As built (increment 6, 2026-10-12):* each start lists its own households in data/homes/starts.ron (the Homestead "A family of three" and "Just you", the Cabin "Just you" only), and the household belongs to the save, not the install: `AppConfig.home_variant` is gone, and the dial is Settings > Gameplay > Where you live (src/gui/pages/where_you_live.rs). Nothing on screen says tier, rank or level (a test holds it). The words "Moving house" are not on screen yet; a refusal says "Moving to another kind of home comes in a later update."

### 1.2 The three starts

| | **Cabin** | **Apartment** (in a block) | **Homestead** |
|---|---|---|---|
| Real-world term | crew quarters, berthing | cohousing (Danish *bofaellesskab*) | homestead (US), smallholding (UK) |
| Private | one room: bed, locker, desk, wall screen | small home: bedroom(s), bathroom, kitchenette, living space | the full acre: house, greenhouse, barn, fields, workshop, forge, vehicle bay, power terrace |
| Floor | 7.5 m2 single, 11.5 m2 double | 37 to 70 m2 | 55 x 89 m = 4,895 m2 |
| Shared | washrooms per block, mess hall, recreation, laundry, workshops, everything else | the common house (mess hall, big kitchen, dining, laundry, recreation, workshop, kids' and guest rooms), block garden, small animal pens | the ship's public places |
| Food | mess hall (Background mode; better meals by Trade or a crew shift) | Cooperative: common dinners on a rota, or cook at home | Direct |
| Energy, water | metered, pure consumer | metered, pure consumer | Direct (own power terrace) |
| Upkeep | nothing at home can fail | your small home plus optional rota shifts | real work on crops, animals, machines and power |
| You build | furnishing inside your cabin | inside your home | anything inside your acre |
| Suits | children, short sessions, newcomers, people who come to socialise or fly missions, life-tool users | busy adults, friend groups, families who want company | dedicated players, families who play together |

**Cabin.**
- **Size:** the UK space standard sets a single bedroom at "no less than 7.5 m2" and a double at 11.5 m2 ([Nationally Described Space Standard](https://assets.publishing.service.gov.uk/media/6123c60e8fa8f53dd1f9b04d/160519_Nationally_Described_Space_Standard.pdf), published 2015-03-27, notes added 2016-05-19).
- **Privacy at the smallest size:**
  - An ISS crew quarter is 2.1 m3 ([Wikipedia, Habitation Module](https://en.wikipedia.org/wiki/Habitation_Module), edited 2026-03-27).
  - NASA lists "sensory stimulation, communication, autonomy, and privacy" as habitat design factors for long missions ([NTRS 20160014500](https://ntrs.nasa.gov/citations/20160014500), 2016-12-04).
  - So the Cabin is private and quiet, and everything else is shared.
- **Washrooms:** shared per block of 40 cabins or fewer. The Ford-class carrier moved to "40-man or smaller berthings to reduce noise and distractions", each with "an associated head" ([Navy Times](https://www.navytimes.com/story/military/tech/2014/10/13/crews-ship-sailors-comfort-a-centerpiece-of-new-supercarrier-ford/17180325/), 2014-10-13).
- **Food:** the player is crew ("The player just happens to be one of the crew members", docs/design/the-mothership.md:15). The mess hall serves a free, metered basic crew meal. That matches the reactor decision, and engagement-modes' rule that Background always shows its upkeep.
- **Utilities:** grid-hierarchy already allows "A player CAN choose to be a pure consumer" (docs/design/grid-hierarchy.md:45).
- **A first step into growing:** a window-box plant is the optional first Direct step.

**Apartment.**
- **Home size:** 37 to 70 m2, from the same standard's one-bedroom one-person flat with a shower (37 m2) to its two-bedroom four-person flat (70 m2).
- **Block size:**
  - Real cohousing is "usually limited to around 20-50 homes" ([Wikipedia, Cohousing](https://en.wikipedia.org/wiki/Cohousing), edited 2026-08-23), or "around 40 to 100 people" (McCamant and Durrett, [In Context](https://www.context.org/?p=634), Spring 1989).
  - The first block should be 12 to 30 homes. That seats the operator's dozen as one block. The number goes in data, not code.
- **Common house size:** common houses "average 2,000 ft2 (186 m2) to 8,000 ft2 (743 m2)" (Coldham, ["Cohouses Are Smaller"](https://www.buildinggreen.com/node/11978), 1999-03-01, citing Meltzer 1996).
- **Food:** "Common dinners, prepared by small teams on a rotating basis, have proven enormously popular" (In Context, Spring 1989).
- **Upkeep:** rota shifts are how a resident contributes. A missed shift is metered and shown, never punished. That is the operator's utilities rule applied to food: "we help them understand how much they consume" (docs/design/grid-hierarchy.md:8).
- **Lessons from games:**
  - Shared space must not belong to one leader. WoW's garrison designer said the guild master would have fun "and everybody else would just show up on occasion" ([PCGamesN](https://pcgamesn.com/wow/why-world-warcraft-warlords-draenors-garrisons-arent-guilds), updated 2017-08-17).
  - Every member must be able to move shared projects forward. Animal Crossing's second player became "a glorified visitor" ([Kotaku](https://kotaku.com/it-sucks-being-player-2-in-animal-crossing-1842477024), 2020-03-24).

**Homestead.**
- **What the plot is:** the shipped acre, 55 x 89 m, 1.21 acres, 23 rooms in bands along z (data/blueprints/ship_structure.ron:28-40).
- **Growing space,** computed from those bands: about 2,270 m2. That is the greenhouse 990, fields 640, plant room 252, mushroom and aquaponics room 220, and orchard court 168.
- **The real word:** "A smallholding is a small farm operating under a small-scale agriculture model", typically supporting "a single family" ([Wikipedia](https://en.wikipedia.org/wiki/Smallholding), edited 2026-08-22).

**The group farm** is something players grow into, never a start.
- Neighbouring homesteaders join their plots by a signed agreement: the same certificate as a build permit (section 4). The plot rows do not change.
- This is the operator's own instinct: "requiring users to join groups to form larger farms than just the 1 acre" (docs/design/habitat-generation.md:291-292, 2026-09-15).

### 1.2b The full list (operator decision, 2026-10-03)

The operator asked which other home styles exist and chose the full list, "as it adds variety and allows for a full spectrum of colony spaceship designs." Every row is a home kind in data (`data/homes/*.ron`, increment 6), so a ship designer can mix them, and new kinds need no code.

| Kind | Real-world term | Private | Food |
|---|---|---|---|
| **Cabin** | crew quarters, berth, dormitory | one room | all from the commons |
| **Apartment** | flat, studio; **cohousing** with a common house | a small home in a block | mostly commons, maybe a balcony planter |
| **Townhouse** | row house, terraced house | a narrow home sharing side walls, a small private yard | a few raised beds, the rest bought |
| **House** | suburban detached house | a house with a yard or lawn | a kitchen garden or a fruit tree at most; "limited to what it can do with its lawns" (the operator) |
| **Smallholding** | hobby farm | a large plot | much of your own food, some surplus |
| **Homestead** (default start) | homestead, smallholding at full self-sufficiency | the full acre (section 1.2) | all your own |
| **Farm** | a working farm | land worked for others | feeds part of the ship and sells to the commons |

Group forms are ways of RUNNING homes, not home kinds: a **housing co-op** (residents own and run the block together), a **commune** or **kibbutz** (shared work and shared food), an **intentional community**. They map onto the block and plot rows as data (who decides what, who shares what), and onto the group farm below.

Whether every kind is offered at the first "Choose where you live", or some are reached by moving house, is open question 1. The recommendation: offer all of them, with the Homestead highlighted as the default and one plain sentence per kind saying what it asks of you.

*As built (increment 6, 2026-10-12):* the kinds are rows of `data/homes/starts.ron` (read through crates/humanity-ship/src/starts.rs), each naming a design in `data/homes/shipped/` and the plot kind it lives on. Three rows today: Cabin and Homestead offered, Apartment shown greyed with "Apartments come with the first apartment block, in a later update." Townhouse, House, Smallholding and Farm join as rows when each has a design and plots, with no code change. Question 1's answer is in section 9.

### 1.3 Why the starts need each other: food land

Every resident needs growing area somewhere on the ship, whatever their start.
- Ecology Action claims 2,800 to 3,403 ft2, which is 260 to 316 m2, for "a complete year's diet for one person" ([growbiointensive.org](https://growbiointensive.org/About_highlights.html), no page date).
- docs/design/self-sufficiency.md:82 gives 700 to 1,000 m2 with no source. Reconcile the two in a dated findings document.

What follows from that:
- Cabins and Apartments do not remove farmland. They move it out to the ship's agriculture zones, and the freight network has to carry the food.
- A Homestead's 2,270 m2 feeds about 2 to 9 people (computed).
- Its surplus stocks the mess halls. Cabin and Apartment residents give back in work, crafts, hauling and services.
- That is "A player who hates gardening buys food with mining credits" (docs/design/gameplay-loop-map.md:190) made physical.
- Eco shows players accept this shape: "you achieve the most when you specialize and trade both goods and services" ([Steam](https://store.steampowered.com/app/382310/Eco/), fetched 2026-10-03).

### 1.4 Day one and a month later

- **A child in a Cabin.**
  - Day one: they wake in their cabin, and the screen says breakfast is in the mess hall, a 4 to 6 minute walk. The recreation room has games and shared screens. Nothing at home can die.
  - A month later: the cabin is decorated with things they found or made, a window-box plant grows, and they ride the train alone. They lost nothing in the week they did not play.
- **A busy adult in an Apartment.**
  - Day one: they meet the block at tonight's common dinner and pick one way to contribute (a Thursday cooking shift, a market stall, courier jobs).
  - A month later: the block covers their food, and parcels arrived while they were offline. They have a regular hangar-mission group. If the block garden hooked them, they can move to a Homestead; if life got busy, to a Cabin. They keep everything either way.
- **A dedicated homesteader.**
  - Day one: an acre with seed stock and tools, and metered reactor power. The first jobs are planting, water and a meal cooked at home. The mess hall is the backstop, so a bad first week cannot starve them.
  - A month later: harvests come in. How many depends on the open clock decision: at 1x, "a lettuce take[s] 45 days" (docs/PRIORITIES.md:119). Surplus goes by freight to mess halls and the market.

### 1.5 Moving between starts

- **When:** a free choice, any time a home of that kind is free. A cooldown (a Server Settings row) stops daily hopping.
  - Animal Crossing's loans carry no deadline ([Nookipedia](https://nookipedia.com/wiki/Home_loan), edited 2026-03-12).
- **Moving costs time, not progress:**
  - Your locker and placed items are packed and sent as a shipment (section 5). That makes moving day the first real job of the logistics system.
  - Moving to a smaller home never destroys anything. What does not fit goes to a storage unit.
  - The old plot returns to the pool.
- **One home per player per mothership.**
  - In FFXIV two players bought 28 homes, and the fix became "one personal plot each" ([Kotaku](https://kotaku.com/final-fantasy-xivs-director-talks-housing-shortage-ps4-1827024591), 2018-06-21).
  - FFXIV allows "one apartment per character" ([wiki](https://ffxiv.consolegameswiki.com/wiki/Housing), edited 2026-07-27).
- **When a kind of home is full:** a first-come waiting list, never a lottery.
  - FFXIV's lottery was "the best that the team could come up with" ([Destructoid](https://www.destructoid.com/square-enix-clarifies-the-upcoming-final-fantasy-xiv-housing-lottery/), 2022-04-01).
  - WoW's housing promises "no lotteries, and no onerous upkeep" ([Blizzard](https://worldofwarcraft.blizzard.com/news/24230692), dated "September 2nd"; the year was not shown, and other coverage places it in 2025).
- **Absent owners: never demolish.**
  - FFXIV demolishes a house not visited in 45 days (wiki above), and that is the most disliked part of its housing.
  - Here, a home is mothballed only when the ship is full, someone is waiting, and the owner has been away a long time. Its contents go into storage, and the owner gets the next free home of that kind on return.
- **Children:** the picker offers "Cabin + simplified mode" as a suggested pair. They stay two separate settings, because the start decides what you own and the mode decides how hard the simulation pushes back.

---

## 2. Homes on the ship

*Taken from:*
- the frame, the plot record, the first test layout and the planning rules as data tests: Proposal 1;
- drum numbers, capacity and the walking-time sizing: Proposal 3;
- placement by density: Proposal 2 (transit-oriented development) and Proposal 3 (von Thünen).

*Contradictions resolved:*
- **Where plot geometry lives.** Proposal 1 keeps it in data with only ownership in the database. Proposals 2 and 3 put geometry columns in the database. **Data:**
  - one source of truth;
  - hot-reloadable;
  - the same file the client draws from;
  - a database row whose plot has left the data is simply dropped.
- **How neighbourhoods are sized.** Proposal 3 uses walking time. mothership-superstructure.md:68-86 uses Dunbar layers with no source, and a 2021 reanalysis found "95% confidence intervals (4-520 and 2-336)" for Dunbar's figure ([Wikipedia](https://en.wikipedia.org/wiki/Dunbar%27s_number), edited 2026-09-10). Walking time can be measured, so it wins.
- **Nesting.** Cabins and Apartments are child plots inside a block plot (Proposal 3's parent id). Block membership then comes from where your home is, never from a member list (all three agree).
  - *As built for cabins (increment 6, 2026-10-12): a cabin block is a ZONE, not a parent plot.* A walkable shared hall cannot sit inside a plot (`validate()` refuses a zone that overlaps a plot), and a parent plot's own door tube would overlap its cabins' tubes. So Cabin Block A is the zone `cabins-1`, and a cabin's block is the zone its door opens on (`plot.door.zone`): membership still comes from where your home is. `Plot::parent` stays for apartment blocks.

*Section 2.1 describes the code as it was on 2026-10-03, before increment 1; it is kept as the record of why the work was needed.*

### 2.1 What the code does today, and why homes overlap

**There is one home, and it sits at the origin.**
- "Home" is the zone whose id is `home` (crates/humanity-ship/src/ship_structure.rs:652-654).
- World load uses the home's authored spawn as a *world* position and never adds the zone origin (src/engine/world_load.rs:115-120, 199-202).
- Machine x and z are "ABSOLUTE world metres, clamped into the named zone's footprint" (crates/humanity-ship/src/machines.rs:553-558). Moving a home's origin would pile every machine against the box edge.

**The mothership plan lives inside the player's home.**
- The 13 districts (residential, hangar, mall, transit and the rest) are sub-zones of the home body (ship_structure.ron:1653-1741).
- The 11 Commons machines are rows in the player's own data/machines/home.ron.

**Nothing prevents overlap.**
- `validate()` checks ids and corridors only (ship_structure.rs:252-275).
- The only allocator places a new zone in a row along +X (ship_structure.rs:684-692).
- The render-only neighbour clones in `res-1` (origin 57,0,0, 120 x 200 m, ship_structure.ron:1653-1658) already overlap the Commons (65,0,20, 34 x 55 m, ship_structure.ron:1749-1752) and the corridor between them.

**The relay lives in another ship.**
- A fresh join spawns at [0,1,0] (src/relay/handlers/msg_handlers.rs:2981-2983). spawn_player turns that into the Pioneer's Crew Quarters centre (game_state.rs:585-589, 894-903): room (0,4,7), size (8,3.5,6) in data/ships/starter_fleet.ron, so the point is (4, 5, 10).
- An update more than 100 m from the stored position is refused, and the stored position is not moved (msg_handlers.rs:3285-3296).

**Other single-home assumptions:**
- "aboard" is a 400 m sphere (src/lib.rs:3424);
- collision ignores height (crates/humanity-ship/src/wall_collision.rs:1-11);
- there is one 14,000 m3 air volume (src/engine/home_spawn.rs:62);
- there is one `PLAYER_HOME` (crates/humanity-systems/src/ship_power.rs:43).

**Anyone in a shared world can edit the ship.** The shipped PlayMode defaulted to Dev (src/config.rs) until 2026-10-04, when fresh installs moved to Normal (v0.1461.0), and ship editing is Dev-only.

**Already in place and reused:**
- Clients send their camera position in the ship frame, and draw others at that position plus `station_off`, the same offset as home content (src/engine/net_route.rs:262-283, 375-380). A shared ship frame needs no new maths on the wire.
- Moving a zone's origin and rebuilding is an existing editor path (src/gui/pages/construction.rs:1712-1745, then src/engine/home_meshes.rs:206).
- `ship` and `machines` compile into the relay (src/lib.rs:18-21; only `engine` is native-only, lib.rs:66-67).
- The co-presence rig (scripts/verify-copresence.js), the scripted player (scripts/second-player.js), and the remote-player recorder. The recorder logs each remote player's *drawn* position every frame, whether or not it is on screen (src/engine/ipc.rs:2956-2962).

### 2.2 The ship frame

- **One frame per mothership:** metres, Y up, with the origin at today's home corner. Plot `p1` is exactly today's home, so nothing moves.
- **Precision:** within ±2 km, f32 resolves about 0.12 mm (2^-13 m spacing between 1,024 and 2,048 m), which is fine for one ship. Never use one frame for a fleet (the f32-at-planet-scale rule in CLAUDE.md).
- **Plot frames are local.** A plot's place in the ship is its origin, plus a quarter-turn yaw later.
  - Zones have no rotation today, and the homestead's door is in its east wall (ship_structure.ron:28-41). So the first street has homes on one side only.
  - On the drum, the ship frame is the unrolled interior sheet. Curvature changes only the plot-to-ship transform, never plot-local coordinates.

### 2.3 Plots

**A plot record** (data, stored with the ship):

| Field | Meaning |
|---|---|
| `id` | stable, never a list index |
| `parent` | the block plot, if any |
| `kind` | which starts and designs fit |
| `origin`, `size` | where the plot sits and how big it is |
| `door` | the street zone id and the lateral position of the door along it |
| `neighbourhood` | which neighbourhood it belongs to |

**Rules, checked by `validate()` and a data test:**
- no plot overlaps another plot, a shared zone or a corridor tube;
- a child plot lies inside its parent;
- the player builds only inside their plot's box.

**Plot sizes for each start:**

| Start | Plot | Source |
|---|---|---|
| Cabin | 7.5 m2 single, 11.5 m2 double, inside a block plot of up to 40 cabins with shared washrooms. The block's corridor and washroom share is set by walking it in the rig (assumption). *As built (increment 6): single cabins only, plots c1 to c16 of 3.15 x 3.0 x 2.5 m, each 7.54 m2 inside its 0.06 m shell, along the hall zone `cabins-1` (a zone, not a block plot), whose one washroom is shared by all sixteen* | NDSS 2015; Navy Times 2014 |
| Apartment | 37 to 70 m2, inside a block plot of 12 to 30 homes (later up to 50) around a common house of 186 to 743 m2 | NDSS; Wikipedia Cohousing 2026-08-23; Coldham 1999 |
| Homestead | 55 x 89 m = 4,895 m2 | ship_structure.ron:28-40 |
| Group farm | adjacent Homestead plots joined by certificate | habitat-generation.md:291-292 |

The operator called the acre "whatever it is for that specific ship design" (the-mothership.md:24). So plot sizes are per ship in data, not constants.

### 2.4 The first test layout (increment 1)

Worked out from the shipped numbers:
- **p1** at (0,0,0), 55 x 89 m. This is today's home. Its corridor to the Commons is unchanged, at lateral position 40 (ship_structure.ron:2656-2665).
- **street-1** at (65,0,85), 10 x 110 m, covering x 65..75 and z 85..195.
- **p2** at (0,0,99), 55 x 89 m, covering z 99..188: a 10 m gap south of p1. Its corridor to street-1 runs along x at lateral position 139, because its door sits at local z 40, the same as p1's.
- **Commons to street-1:** a corridor along z at lateral position 70. The Commons ends at z 75, the street starts at z 85, and both cover x 65..75.

Both new corridors meet the corridor rules: straight, level, with a clear gap on one axis (ship_structure.rs:280-360).
- p2 to street: the gap is x 55..65, and z overlaps across 99..188.
- Commons to street: the gap is z 75..85, and x overlaps across 65..75.

**Spawns, and why p2 is the failing case:**
- p2's spawn is (53.5, 1.7, 139.5), from the authored point (53.5, 40.5) at ship_structure.ron:1420. That is 138.7 m from the Pioneer spawn (4, 5, 10), so today's relay refuses that player's first update.
- p1's spawn is 58.2 m from it.
- Everything stays inside the 400 m "aboard" sphere.

### 2.5 Neighbourhoods and districts

| Level | Rule | Size | Source |
|---|---|---|---|
| Plot | one household | 7.5 m2 / 37-70 m2 / 4,895 m2 | NDSS; ship_structure.ron |
| Block | homes around a common house or shared washrooms | 12-50 homes, 40-100 people | [Cohousing](https://en.wikipedia.org/wiki/Cohousing), 2026-08-23; In Context 1989 |
| Neighbourhood | daily needs within about 400 m, a 4 to 6 minute walk | Perry: "a child's walk to school is only about one quarter of a mile"; 5,000 to 9,000 residents on 160 acres on Earth; at least 10% parks | [Neighbourhood unit](https://en.wikipedia.org/wiki/Neighbourhood_unit), 2026-09-26 |
| District | everything daily within 15 minutes | 1,260 m at 1.4 m/s (computed) | [15-minute city](https://en.wikipedia.org/wiki/15-minute_city), 2026-10-03 |
| Ship | rail, elevators, tubes | the drum plus the spine | |
| Fleet | shuttles | other motherships | |

- **Walking speed:** design guides use 1.4 m/s, and observed speeds run 1.10 to 1.65 m/s ([Preferred walking speed](https://en.wikipedia.org/wiki/Preferred_walking_speed), edited 2026-07-27). So 400 m takes 4.0 to 6.1 minutes (computed).
- **A game precedent:** WoW neighbourhoods hold "roughly 50 plots of the same size" (Blizzard, above).
- **Each neighbourhood is built around one node:** a transit stop, a common house or mess hall, a clinic, a school or Library room, and a recreation room.

### 2.6 The first drum, worked through

All computed from the 250 m radius by 2 km drum (habitat-generation.md:18-29).

- **Shape:** the interior unrolls to a sheet 2,000 m long by 1,571 m around. That is 3.14 km2.
- **The whole drum is one 15-minute district.** A concourse at mid-length is at most 1,271 m from any point, which is 15.1 minutes at 1.4 m/s.
- **Neighbourhood nodes:** one every 500 m along and two around gives 8 nodes. The farthest home is 466 m (5.5 minutes) from its node. That is close to Perry: 3.14 / 0.65 is about 5 Perry units.
- **End to end on foot:** 24 minutes. The farthest pair of points (2,148 m apart) is 26 minutes.
- **Rail:** a line averaging 25 to 35 km/h including stops covers 2 km in 3.4 to 4.8 minutes, plus the wait.
  - Copenhagen's metro "has a scheduled average speed of about 35 km/h, with only 1 km between stations".
  - Paris Line 1, with "an average of 700 m between stations", rose from "24·4 km/h to 30 km/h" when automated ([Metro Report](https://www.railwaygazette.com/45910.article), 2018-02-07).
- **On bigger drums, rail stops being optional.** A 500 m by 8 km drum is 95 minutes on foot end to end, against about 16 minutes by rail.
- **Spoke elevators,** rim to axis, 250 m:
  - 100 seconds at 2.5 m/s, the top of the geared-traction range ([APPA](https://www.appa.org/elevator-systems), no date shown).
  - At 1 g on a 250 m radius, the spin is ω = 0.198 rad/s. A car moving radially at 2.5 m/s feels 0.99 m/s2 of sideways Coriolis push, about 0.1 g. At 10 m/s it would feel 0.4 g. So spoke lifts stay slow, which is a detail for the full-realism mode.

### 2.7 Capacity

Assumption: 25% of the drum goes to streets, civic buildings and parks. Perry's floor is 10% for parks alone. That leaves 2.36 km2.

- **All Homesteads:** 481 plots, housing 481 to 1,443 people.
- **Small homes with shared fields:** food land is the limit. 2.36 km2 divided by 260 to 1,000 m2 per person gives about 2,400 to 9,000 residents. That only works if goods move.
- **The "~780 one-acre allotments"** in habitat-generation.md counts 4,047 m2 acres with no streets. It has to be recomputed for a mix of starts.
- **The mix of starts is a per-ship setting in data.** The game can then show the trade between self-sufficiency and land on one side, and density and logistics on the other.
- **Energy is a second limit** under artificial light: about 4.8 kWh per m2 per day for staple crops (docs/design/self-sufficiency.md:91-96).

### 2.8 Placement

- **Homes go in the drum, at 1 g. None go in the spine.** The spine runs on cruise thrust of 0.05 to 0.1 g (docs/design/gravity-and-movement.md:60-70), which suits hangars, freight, industry and storage, not daily life.
- **Density follows transit.** Transit-oriented development puts "The densest areas ... within a radius of 1/4 to 1/2 mile (400 to 800 m) around the central transit stop" ([Wikipedia](https://en.wikipedia.org/wiki/Transit-oriented_development), fetched 2026-10-03).
  - Cabin blocks sit at the station.
  - Apartment blocks come next.
  - Homesteads form a ring beyond, next to the agriculture zones.
- **Perishables sit nearest the people.** Von Thünen: perishables "must get to market quickly" and so are "produced close to the city" ([Wikipedia](https://en.wikipedia.org/wiki/Von_Th%C3%BCnen_model), edited 2026-03-04).
  - Around each node, from the centre out: mess hall, then greens, herbs and eggs, then homes.
  - Bulk fields, orchards and bulk storage go furthest out.
- **Noise and freight get their own space.**
  - Industry, the reactor, hangars and storage go in the spine, behind a noise buffer. The operator, 2026-07-01: "if the industrial area is too close, no one can sleep" (docs/design/mothership-superstructure.md:47-66).
  - Freight lanes run behind the homes, apart from passenger paths.
  - No single elevator or line failure may isolate a district (docs/game/ship_zoning_transit.md:77-110).
  - Each home or block has a parcel locker on the freight side.
- **New zone types, as data:** `mess_hall`, `recreation`, `cabin_block`, `apartment_block` (with its common house) and `street`.
  - data/blueprints/zone_types.ron:9-93 has none of them at district scale. *Built since: `mess_hall` in increment 3, the other four in increment 6 (data/blueprints/zone_types.ron). The ship uses `mess_hall` (the Commons' and the South Commons' mess halls) and `recreation` (the Commons' recreation room) as types of labelled volumes. `cabin_block`, `apartment_block` and `street` are in the registry (each a colour and an editor label for a labelled volume or a district, and the Apartment start's "Shared:" line reads `apartment_block`'s label), but no shipped volume uses them yet: Cabin Block A and First Street are zones, which carry a purpose ("residence", "street") rather than a type.*
  - The `commons` room type already covers "dining, meetings, and recreation" (data/rooms.ron:481-491).

### 2.9 Planning rules as data tests

These keep "it makes logistical sense" true as the ship grows. They are also what makes the ship file usable as a planning model (section 6).

- Every home plot reaches a mess hall within **5 minutes** along the corridor graph. *(Since 2026-12-23 a home without a kitchen of its own: section 10.2.) A test since increment 6 (crates/humanity-ship/src/ship_structure.rs `every_home_reaches_a_mess_hall_in_time`, at 1.4 m/s). The twelve homesteads alone broke it (p5 to p12 were 5.0 to 13.3 minutes from the Commons' mess hall), so increment 6 added the South Commons halfway down First Street, with a mess hall of its own; the farthest home is now p5, at 4.6 minutes.*
- Every home plot reaches every daily need (mess hall, clinic, school or Library, recreation, station) within **15 minutes**.
- No home plot lies within **M metres** of an industrial or reactor zone. M is open question 14. *Answered 2026-11-06 (the operator: "We want to maximize crewmember health."): not a fixed distance but a computed rule, every bedroom under 40 dB outside and 30 dB inside at night from all sources together, from a dated WHO finding ([mothership-master-plan.md](mothership-master-plan.md) section 3.13, [2026-11-06-noise-and-sleep.md](../reference/findings/2026-11-06-noise-and-sleep.md)).*
- Freight routes never share passenger corridors.
- No single elevator or line failure isolates a district.

---

## 3. Meeting places and missions

*Taken from:*
- the place table: Proposal 3;
- "draw people with what only a shared place can do" and the free crew meal: Proposal 2;
- the in-person mission departure: all three, with Proposal 2's early-departure rule.

*No contradictions.* Proposal 1 left free meals as part of the open NPC question. They are recommended here as a separate decision (question 11).

**The principle:** each shared place offers something cheaper to share than to own, and runs on a timetable, so people are there at the same time. No stat bonuses.
- Cohousing's paths between homes are "the opportunity for interaction" ([PBS](https://www.pbs.org/newshour/nation/balancing-privacy-community-design-cohousing), 2017-02-18). So paths are routed past each other.
- The ship's places belong to the ship, never to a leader (the WoW garrison lesson in 1.2).

| Place | Level | Why people come | Rhythm |
|---|---|---|---|
| Mess hall (in the common house) | neighbourhood | free metered crew meals (the Cabin's food), better meals from homesteaders' produce, the block's rota kitchen, parcel lockers, a board for courier and crew jobs | meal times |
| Recreation room | neighbourhood | games, music, shared in-world screens for watching together, a small arena | events |
| Clinic, school or Library room | neighbourhood | care, learning, the Real Skills curriculum | opening hours |
| Station | neighbourhood | rail stop and freight depot | departures |
| Concourse (mall-1) | district | the market: stalls with owners and listings, goods drop-off and pick-up | market days |
| Crafting halls | district (spine) | machines too big for any home, a tool library, people to learn from | booking slots |
| Hangar | spine | private ships in bays, mission transports, the freight hub | departure times |

**Details:**
- **The mess hall has several entrances.** The Ford rebuilt its mess decks with a "hub-and-spoke design that provides three entry points" to end the queues (Navy Times, 2014-10-13). rooms.ron's commons equipment already lists a notice board (data/rooms.ron:486).
- **The Concourse.** Move the three `trading_post` machines from the player's data/machines/home.ron into ship data.
- **Screens.** Watching YouTube, Twitch and Rumble on in-world monitors is the operator's stated goal (CLAUDE.md, the 2026-09-18 amendment). The recreation room is where people watch together.
- **Two civic tiers:** the neighbourhood node and the district Concourse. This answers the open question in mothership-superstructure.md:68-86 if the operator agrees (question 13).
- **The NPC crew keeps these places alive.** The mall or hangar is already the first planned crowd test (docs/design/npc-crowd-stress.md:3-15).

**Missions from the hangar.**
- **A departure is a record:** transport, bay, time, seats and mission.
- **Signing up:** from anywhere, through the departure board in the hangar or on your home screen.
- **Boarding is in person.** You must stand inside the bay's boarding zone at departure time. There is no matchmaking teleport.
- **When it leaves:** on schedule, or early once every seat is filled. Deep Rock Galactic launches when the host waits 15 seconds, cut to 5 "if the entire team is inside" ([wiki](https://deeprockgalactic.wiki.gg/wiki/Space_Rig), edited 2026-03-15).
- **Why in person matters.** WoW's lead designer on finding a group in person: "these are real people, these aren't just faceless automatons" ([PCGamesN](https://pcgamesn.com/world-of-warcraft-warlords-of-draenor/warlords-of-draenor-group-finder-will-return-world-of-warcraft-to-being-a-place-where-you-can-actually-meet-new-people), updated 2017-08-17).
- **Depends on the speed check** (increment 4). Without it, a client can simply claim to be standing in the bay.

**Hangar or home bay.** The acre's own vehicle bay keeps ground vehicles and drones, and spacecraft live in the shared hangar (question 15).

---

## 4. Build rights

*Taken from:*
- the plot frame and `may_build`: Proposal 1 and the server survey;
- the permit certificate: Proposal 3 (it also covers Proposal 2's household members);
- the server-granted rank: all three.

*Contradictions resolved:*
- **Proposal 2's household certificate versus Proposal 3's build permit.** These become one certificate. The owner signs `hum/permit/v4\n{audience}\n{plot}\n{grantee}\n{may}\n{serial}\n{expiry}` with their Dilithium3 key (`{audience}` is the address their app opened the server by, so a permit works only on the server it was given on; `{may}` is `come_in` or `build`, 2026-12-25, docs/design/who-may-come-in.md; the `serial` since 2026-10-12, so the owner can take a permit back through the relay's withdrawal list), and the grantee holds it. Every permit ends, 90 days at most, renewable (decision 3 of 2026-10-05): a household member holds a renewed permit, not an endless one (docs/design/ship-homes-increment-5b-plan.md).
- **Who may take pieces down.** Proposal 1 said the owner alone; Proposal 3 said owner and permit holders. Resolved:
  - the owner may remove any piece on their plot;
  - a permit holder may remove only pieces they placed (shared-building.md's stored `owner` field already supports this);
  - visitors may remove nothing.

**The rules:**

1. **Your plot: you build.**
   - Once the districts leave the home body (increment 1a), the B-key editor in normal play edits only your home.
   - Blueprint pieces placed with E go aboard the ship only inside your plot's box. Dev mode is exempt. Planet sites are unaffected.
2. **Household and helpers** build through the permit certificate. The relay checks it without storing it. This is the house pattern: "the certificate pattern (client-held, statelessly verified) is the house answer" (CLAUDE.md, storage schema; the precedent is `verify_friend_cert` in crates/humanity-protocol/src/pq_crypto.rs).
3. **Visitors** never build.
4. **Block shared areas:**
   - premade and kept up by the ship;
   - later, residents furnish marked fit-out areas;
   - later still, changes go to a vote using the signed voting that is already live.
   - Planting the block garden is farming, not construction, and is open to residents from the start.
5. **Ship spaces** need a server-granted rank, `can_edit_ship`, in the relay's roles table. That rank is still the unratified Mode/Rank proposal (game-modes.md:26-76; question 9).
   - Local Dev mode no longer grants ship editing while joined to a shared world.
   - Today it does: Dev is the default (config.rs:130-131).
6. **Today's defect, fixed in increment 1a.** The Zones, Rail and Roads panels edit the home body, which holds the 13 districts. A Normal-mode player can therefore move the hangar (construction.rs:1640-1680, 2321-2350).
7. **How the relay enforces it:** `may_build(did, frame, box)` is true when:
   - the frame is `plot:<id>`;
   - the box lies inside [0, size];
   - the builder owns the plot or holds a valid permit for it.

   The relay can only check pieces it is sent. A purely local build stays unchecked, but it is also invisible to everyone else.
8. **Materials** are trusted until holdings exist (increment 8). After that, the relay charges them.
   - The operator's 2026-10-03 words settle only *where* a player builds, so Blocked item 5 ("does multiplayer enforce anything", docs/PRIORITIES.md:523-525) stays open on materials.
   - The uncommitted PRIORITIES edit that drops "co-op trust or enforced rules" from the Waiting list reads more into his answer than he said.

---

## 5. Goods transport

**Since 2026-12-31** the ways, carts and timetables aboard are planned in [one network](ship-network.md). Who owns what, the size classes and the
ledger stay here.

*Taken from:*
- "one place at a time" and the size classes: Proposal 3;
- the carrier table: all three, with speeds from the world survey;
- "friction in choices, never in menus": all three;
- shipment mechanics and drawing robots locally: Proposal 1;
- the two modes and the worked trade: Proposals 2 and 3.

*Contradictions resolved:*
- **Data speeds versus sources.** data/transportation.ron has no sources, and some of its figures exceed real ones:
  - the AGV is 2.0 m/s (data/transportation.ron:275-279), while real ones run about 1 m/s;
  - the pneumatic tube is 8.0 m/s with 10 kg capsules (:226-229), while real ones run 5.5 to 7.6 m/s with loads up to 5 lb;
  - the rail speed limits (light_rail 22.2 m/s at :93, cargo_rail 27.8 m/s at :127) are unsourced.

  Travel times here use the sourced figures. The data file is corrected through a dated findings document before it sets any time in the game.
- **Rail.** Proposal 2 used cargo_rail's top speed (72 s for 2 km). Proposal 3 used metro averages including stops (3.4 to 4.8 minutes). Planning figures use averages including stops. Line data carries a top speed plus a dwell time per stop, so the average falls out of the data.

### 5.1 The rule

**An item sits in exactly one place:** a locker, someone's hands, a carrier, or a shop. Trades stop teleporting.

What exists today:
- A completed trade only flips a status (src/relay/storage/trading.rs:175-186). Each client then edits its own backpack (src/gui/pages/trading.rs, `settle_completed`).
- The header comment at trading.rs:1-3, "Items are locked in DB", is wrong, because the relay holds no items. Correct it.
- `TransportationSystem` and `data/transportation.ron` (removed) were never used and went on 2026-12-31 ([ship-network.md](ship-network.md)).
- The mining drone, with its away-time catch-up (crates/humanity-systems/src/mining.rs:358), is the one working carrier with a travel time. It is the precedent for courier robots.

### 5.2 Size classes (a data file)

| Class | Limit | Carried by | Source |
|---|---|---|---|
| Parcel | up to 2.3 kg | tube | carriers "can hold up to five pounds" ([MIT Technology Review](https://www.technologyreview.com/2024/06/19/1093446/pneumatic-tubes-hospitals/), 2024-06-19) |
| Carry | 50 kg, 65 L | the player | src/gui/pages/inventory.rs:38-40 |
| Tote | robot load | courier robots, cart track | |
| Pallet | 800 x 1,200 mm, 1,500 kg | freight lift, freight rail, forklift | [EUR-pallet](https://en.wikipedia.org/wiki/EUR-pallet), 2026-09-28 |
| Container | | hangar, shuttle | |

### 5.3 Carriers, speeds and times

Times are computed for a neighbourhood (400 m) and for the 2 km drum.

| Carrier | Speed | 400 m | 2 km | Source |
|---|---|---|---|---|
| Player on foot | 1.10-1.65 m/s (1.4 design) | 4.0-6.1 min | 20-30 min | [Preferred walking speed](https://en.wikipedia.org/wiki/Preferred_walking_speed), 2026-07-27 |
| Courier robot (AGV) | about 1 m/s; fast systems 3.3 m/s | 6.7 min | 33 min (10 min fast) | "At 60 meters per minute ... you don't implement AGVs for speed" ([MMH](https://www.mmh.com/article/building_the_faster_safer_agv), 2014-05-01) |
| Pneumatic tube, parcels only | 5.5-7.6 m/s | about 1 min | 4.4-6.1 min | MIT TR 2024-06-19; [Stanford Medicine](https://med.stanford.edu/news/all-news/2010/01/gone-with-the-wind-tubes-are-whisking-samples-across-hospital.html), 2010-01-11 |
| Cart track | 10 m/s | 40 s | 3.3 min | Heathrow T5 carts "operating at 10m a second" ([Airport Technology](https://www.airport-technology.com/?p=20120), 2008-03-26) |
| Freight rail | 25-35 km/h average with stops (assumed equal to passenger metro) | | 3.4-4.8 min plus the wait | Metro Report 2018-02-07 |
| Freight lift | 0.76-2.5 m/s | | 40-132 s per 100 m of rise; a 250 m spoke takes 100-330 s | [APPA](https://www.appa.org/elevator-systems), no date; freight lifts carry up to 100,000 lb ([TK Elevator](https://www.tkelevator.com/us-en/company/insights/service-elevator-freight-elevator-differences.html), 2022) |
| Shuttle between ships | orbital mechanics | | tens of minutes and up | nearest real hop: a 43-minute Soyuz port relocation ([Spaceflight Now](https://spaceflightnow.com/2021/09/28/soyuz-ms-18-relocation/), 2021-09-28) |

Handling time per transfer is a per-node value in data. It has no verified source yet: the survey's quay-crane figures came from a search summary and are not used.

### 5.4 A worked trade (computed)

A homestead at one end of the drum sells 20 kg of potatoes to a Cabin resident at the other end:
1. A robot takes the crate from the seller's locker to the neighbourhood depot, 400 m away: 6.7 minutes.
2. Freight rail carries it 1.5 km between depots: 2.6 minutes, plus half the headway. With a 10-minute headway (assumption), that is 5 minutes.
3. It lands in the parcel locker beside the buyer's mess hall, and the buyer collects it on the way to dinner.

The total is about 15 minutes plus handling. Carried by hand it is about 24 to 26 minutes. The tube cannot take it, because 20 kg is far over its 2.3 kg limit.

### 5.5 Who carries

1. **You,** free, within your backpack's mass and volume. Inside a neighbourhood this is the fastest choice.
2. **The ship's freight service,** for a small fee: tube for parcels, cart track for totes, rail and lifts for pallets.
3. **Your own courier robot:** slow, but free once built. On the relay it runs the existing crew chore cycle (assign, travel, work, done; src/relay/handlers/game_state.rs:142-176), carrying a shipment id instead of a chore.
4. **Another player,** on a courier contract with collateral.
   - The package is sealed: the courier carries it but cannot use it.
   - In EVE the game holds the package in escrow, and the hauler's collateral is forfeited on failure ([EVE University](https://wiki.eveuniversity.org/Contracts), edited 2023-07-19).
   - Hauling becomes a real profession: Red Frog handles "around 600-700 contracts daily" ([EVE Online](https://eveonline.com/article/community-spotlight-red-frog-freight), 2013-06-21).

**Carry it yourself, or pay for slower automatic handling.** Star Citizen 3.24 made the same choice: hand loading, or loading "at an aUEC cost with reduced speed" ([starcitizen.tools](https://starcitizen.tools/Update%3AStar_Citizen_Alpha_3.24.0), released 2024-08-29).

### 5.6 Keeping it interesting rather than tedious

- **Goods travel without you.** Sending is one action that shows the arrival time. Deposits and withdrawals at a locker are instant. Parcels arrive while you are offline.
  - Foxhole's 49-day logistics strike ended with "quicker pull times" and changes to make logistics "less cumbersome" ([NME](https://www.nme.com/news/foxhole-logistics-union-ends-49-day-strike-after-demands-met-3173270), 2022-03-02).
  - Players accept distance. They revolt against waiting in menus.
- **Route, arrival time and price are shown up front.** The player picks cheap and slow, or fast and paid.
  - "Each day in transit is equivalent to an ad-valorem tariff of 0.6 to 2.1 percent" (Hummels and Schaur, [AER 103(7)](https://ideas.repec.org/a/aea/aecrev/v103y2013i7p2935-59.html), December 2013). That supports an express tier, especially for perishables and between ships.
  - The last mile is "41% of total logistics supply chain costs" ([Capgemini](https://www.capgemini.com/insights/expert-perspectives/navigating-the-complex-web-of-last-mile-deliveries/), 2023-10-05). Shared parcel lockers at the mess hall are the real-world fix, and they give people a reason to visit.
- **Riding should be pleasant.** Trains get windows onto the drum and other players aboard, so a trip is a short scene, not a loading screen.
- **Distance makes places matter.** Produce is cheaper near where it grows, so hauling between neighbourhoods is worth doing.
- **Food keeps flowing whatever players do.**
  - When EVE slowed long jumps, freighters got a 90% exemption "to ease the impact of these changes on alliance logistics" ([EVE Online](https://www.eveonline.com/news/view/phoebe-travel-change-update), 2014-10-30).
  - Here, NPC freight runs as aggregate flows per route and keeps every mess hall stocked.

### 5.7 Two modes (the CLAUDE.md house rule)

- **Simplified:** one button, and the ship's service picks the route and carrier. Fixed time per hop from the lines data, unlimited capacity, nothing lost. Travel time is still real, so trade stays fair.
- **Full realism:** capacity per departure, handling time, robot energy, outages with fallback routes, spoilage in transit, and sealed packages with collateral.

Both modes write the same shipment record. Only the arrival-time maths and the failure rules differ.

### 5.8 Teleporters

- If teleporters carry goods, travel time disappears. So: **never goods.**
- **People:** developer or rank only for now, as in the lore (docs/game/humanity_one.md:56-61).
- Question 10 asks whether players later get them between transit hubs at an energy cost.

### 5.9 Between motherships

- **Same relay:**
  - a `world_id` on plots, holdings and shipments, and one frame per ship;
  - a shuttle line with real travel time (no FTL).
  - Ships in formation: hangar handling, a shuttle hop of tens of minutes, and the far ship's internal leg, about an hour in all (assumption until fleet geometry exists).
  - Elsewhere in the system: hours, set by orbital mechanics. The travel table in gravity-and-movement.md now carries 1x columns beside its original 72x figures (2026-10-04, the real-time clock lane).
- **Different relays:**
  - the origin server moves the goods into `shipment:<id>` and sends a `cargo_manifest_v1` object signed with its Dilithium key over the existing federation;
  - federation already drops duplicate object ids (src/relay/handlers/federation.rs:720), which stops a manifest being replayed;
  - manifests are accepted only from peers the server admin has pinned, because a federated server could otherwise create goods from nothing (question 16).

### 5.10 What the server holds

**Three fixes come first:**
1. **Replace the 100 m rule** with a speed check on the sender's own clock: distance at most a maximum speed times the time between updates, plus slack.
   - A refused update sends the sender a correction instead of freezing their stored position.
   - Registered transit jumps (lifts, rail, rank teleporters) carry a link id that the relay checks against the ship file.
   - The rule today has no time component. It still lets a modified client claim about 1.5 km/s by staying under 100 m per update at 15 Hz (msg_handlers.rs:3285-3296).
2. **Deliver game events by zone,** or to the people involved, not to every socket (src/relay/relay.rs:28-62). Positions alone are about 45 KB/s per socket at 12 players (docs/design/shared-building.md section 5).
3. **The relay's world becomes this ship** instead of the six-room Pioneer (game_state.rs:313-418).

**New tables.** Each is new and gets its own batch, so the BUG-046 rule is met trivially.

| Table | Holds | Lifetime |
|---|---|---|
| `game_plots (world_id, plot_id, owner_did, assigned_at)`, primary key (world_id, plot_id), UNIQUE (world_id, owner_did) | ownership only; geometry stays in data | while owned |
| `world_pieces` (shared-building.md) | built pieces, frame `plot:<id>` | permanent |
| `holdings (holder, item_id, wear, quality, qty)` | holders `locker:<plot>`, `carried:<did>`, `trade:<id>`, `shipment:<id>`, `stock:<zone>`. Every move is one transaction that fails if any line is short (the `fill_trade_order` pattern, trading.rs:324-391) | permanent |
| `shipments (id, world_from, world_to, to_holder, carrier, depart_ms, arrive_ms, status)`, indexed on (status, arrive_ms) | goods in flight | deleted on delivery |
| `departures`, `seats` | mission transports | until departure |

**Kept as data, not tables:**
- starts (`data/homes/starts.ron`);
- each ship's plot layout;
- carriers;
- the freight and passenger graph;
- lines and timetables, shaped after GTFS: stops, routes, trips, stop_times, and frequencies for "Headway (time between trips)" ([gtfs.org](https://gtfs.org/documentation/schedule/reference/), revised 2026-04-27).

The next departure is computed from a start time plus the headway, never stored.

**Delivery and the clock:**
- A sweep once a second, inside the existing 50 ms loop (src/relay/mod.rs:645-677), delivers due shipments in one transaction and tells only the people involved.
- Arrivals run on the server's wall clock, never on `game_time`, which restarts when the snapshot key changes (game_state.rs:319).
- Clients already receive `server_time` every 5 s (relay/mod.rs:762-793), so "next train in 2:13" needs no new message.

**Never held by the server:**
- cosmetic simulation: robot and cart motion (each client interpolates along the route from depart and arrive times), scaffold growth;
- the private save;
- a home's full layout, until the owner opens it to visitors. home.ron alone is 172 KB, over the relay's 128 KB message cap (relay/mod.rs:1244), so it would travel in parts.

**Privacy:**
- `owner_did` is used only for build and delivery checks. No endpoint lists who lives where, and door nameplates are opt-in and sent by the client.
- Block membership is derived from location, never stored as a list.
- Shipments keep no sender column and are deleted on delivery, the sealed-sender mailbox pattern, so the relay never builds a record of who trades with whom.
- Completed rows in `trades` should be purged the same way, since today they keep both parties' keys.

**Settings.** Plot counts, the waiting list, inactivity rules, the moving cooldown and express fees are Server Settings rows (the GUI-first rule).

---

## 6. How this serves city planning

*Taken from:* Proposal 3 section 7, with Proposal 1's planning rules as data tests.

**The same model works in real units:**
- plots are parcels;
- starts are housing types, and their space minimums are validation rules (the UK standard's figures make a ruleset);
- zones map to OpenStreetMap land-use values such as "residential", "retail", "industrial", "farmland" and "allotments" ([OSM wiki](https://wiki.openstreetmap.org/wiki/Key:landuse), edited 2026-05-11);
- lines shaped like GTFS mean a real city's transit feed can be loaded.

**The outputs are cheap graph queries, not simulation:**
- **Walk-time coverage:** the share of homes within 5 and 15 minutes of a mess hall, clinic, school or station. Run it at several speeds (1.10, 1.33 and 1.4 m/s, and slower). That answers the criticism that 15-minute maps misjudge how far elderly people can get.
- **Food land per resident** against the farmland available.
- **Freight arrival times and vehicle-kilometres.**
- **Capacity for each mix of housing types,** as in 2.7.
- **The planning rules of 2.9** reported as pass or fail per plot.

**Where it shows up:** the Real side of "two realities" (docs/design/two-realities.md:7-36), as a "plan a neighbourhood" page running on the same engine. Label it a sketching and teaching tool, not professional planning advice.

---

## 7. Increments, in build order

*Taken from:* Proposal 1's order and proofs (the only one with a rig check for each step), with Proposal 2's mess hall moved next to the Cabin and Proposal 3's height gate before any stacked home.

*Contradictions resolved:*
- **When the relay stops simulating the Pioneer.** Proposal 3 makes it a prerequisite of plots; Proposal 1 does it after the target. **After.**
  - Increment 1 needs the relay only to spawn players at their plots.
  - The Pioneer's rooms keep driving the starter quest until increment 3. A spawn outside every Pioneer room just records "quarters" as the first room visited (game_state.rs:591-593), which is odd but harmless for one increment.
- **When the speed check lands.** Proposal 3 makes it a prerequisite; Proposal 1 puts it after the target. **After.**
  - Spawning at the plot keeps walking under 100 m per update, and the rig respects that.
  - Anything faster (transit, carried goods, boarding) waits for increment 4.

Each increment is proven on the state the player reaches, and its failing case must be seen before its passing case is trusted.

### Increment 1, this week: two players, two homes

It comes in two halves, and each one ships.

**1a. The ship and the home come apart** (data and client; ships alone).

What changes:
- **One rewrite, by script, with no compatibility path** (the pre-launch rule):
  - the ship file keeps the Commons, the 13 districts (moved up to ship level), street-1, the corridors and a `plots` list (p1, p2);
  - the home's 55 x 89 m body moves to its own design file.
- **The loader assembles the ship:** the ship file, plus "my home" as zone id `home` at my plot's origin, plus my plot's door corridor.
  - Offline play uses the ship's default plot, p1.
  - `home` becomes a local alias for the viewer's own home, so the eleven call sites that assume it, the machines' default zone and `PLAYER_HOME` keep working unchanged.
- **Machine offsets become zone-local.**
  - The home rows do not change numerically, because p1 is at the origin.
  - The 11 Commons rows move to a ship machine file, made Commons-local by subtracting (65, 20).
- **Spawn:** the world-load spawn adds the zone origin.
- **Overlap:** `validate()` rejects overlapping plots, zones and corridor tubes.
- **Clones:** the `res-1` clone tiling is switched off, because it overlaps the Commons. Increment 2 draws one shell per real plot instead.
- **Saving:** the home file is written always, and the ship file only with ShipStructureEditing. The home's origin is never saved, because it comes from the plot. This also fixes the Normal-mode hangar-moving defect.
- **E-key pieces** go aboard only inside your own plot box (Dev exempt).

Files:
- `data/blueprints/ship_structure.ron` (removed; rewritten);
- NEW `data/homes/homestead.ron` (body, spawn 53.5/40.5, door at local z 40);
- NEW `data/machines/ship.ron`;
- `data/machines/home.ron` (Commons rows removed);
- `crates/humanity-ship/src/ship_structure.rs` (the `Plot` struct, `plots`, overlap rules in `validate`, `assemble`, tests);
- `crates/humanity-ship/src/home_structure.rs` (clone tiling off, 1004-1100);
- `crates/humanity-ship/src/machines.rs` (zone-local resolve at 553-561, ship machine file);
- `src/engine/world_load.rs` (load and assemble, spawn at 199-202);
- `src/engine/editor.rs` (263-268) and `src/lib.rs` (7279-7292) for saving;
- `src/gui/pages/construction.rs` (1640-1680, 2321-2350);
- `src/engine/build_place.rs` (E-key plot bound);
- every other reader of ship_structure.ron, which must go through `assemble`. grep finds `crates/humanity-ship/src/hull.rs` (removed), `crates/humanity-ship/src/room_types.rs`, `src/engine/room_gi.rs`, `src/gui/mod.rs`, `crates/humanity-systems/src/farming/humidity_tests.rs`, `crates/humanity-systems/src/farming/life_support_tests.rs`, `scripts/photograph-home.js` and `scripts/home-vantages.json`;
- NEW `scripts/split-ship-home.js`, run once and deleted in the same commit.

Proof:
- **Lib tests:**
  - assembling at p1 reproduces today's room count and wall-segment count, pinned from numbers taken before the split;
  - moving the plot by (dx, 0, dz) moves every room box, collision segment, machine and the spawn by exactly (dx, 0, dz). Today this fails on the spawn and the machines, and that failure is the case to see first;
  - an overlap table test.
- **Unchanged rigs:** `just verify-copresence` and `just verify-screens` pass as they are, because the rig's pose (30, 1.7, 20) is still inside p1 (scripts/verify-copresence.js:92).
- `just validate-data`.

**1b. The relay hands out plots** (relay and client; one release).

The two halves must land together. A relay that spawns a player at p2 while that client still draws its home at p1 freezes the player under the 100 m rule.

What changes:
- **The relay loads the ship's plots** through the `ship` module. It has an embedded fallback, because the throwaway relay runs in a folder with no data (scripts/lib/throwaway-relay.js:209).
- **The table:** a new `game_plots` table.
- **On a fresh `game_join`:**
  - find the player's plot by DID; otherwise claim the first free plot (not since 2026-12-28: they are a guest until they pick one, question 20). The unique constraint means two simultaneous joins cannot share a plot;
  - spawn at the plot's origin plus the design's spawn point;
  - `game_welcome` gains `home_plot {id, kind, origin, size}` and `ship {id, hash, built}`;
  - if the ship is full, `home_plot` is null and the player spawns in the Commons as a guest.
- **The client applies the welcome:** it moves its `home` zone to `home_plot.origin`, attaches the plot's corridor, rebuilds through the existing dirty path, and puts the camera at the plot's spawn.
- **Ship hash:** on a mismatch the client refuses to join, with one plain sentence: positions only agree when everyone has the same ship.
- **The same ship** (since 2027-01-02, `crates/humanity-ship/src/same_ship.rs`). Two ships are the same when what one stands on and rides is the same.
  Before, one fingerprint covered the whole written ship, so a shop's new name shut out everybody whose game was a day older (the released game and
  the servers' ship of 2027-01-01).

  | What differs | What happens |
  |---|---|
  | Names, colors, materials, lamps, what a place is for | They come in, and nothing is said |
  | A wall, a door, a guard rail (`built`) | They come in. On arriving they read once that others may seem to walk through a wall. Each game minds its own walls, and a body that arrives inside one is put beside it (`wall_collision::resolve`) |
  | A place's outline, floors, stairs, lifts, passages, plots, trams, the ring, the lowest floor (`hash`) | They stay out. The sentence names a newer version when there is one to get, and says that there is none yet when there is not (`gui/areas/world_people.rs` `refusal_now`) |

  A doorway that only their own ship shows leads nobody into a closed home: the server goes by its own ship and puts them back outside
  (`relay/handlers/home_doors.rs` `shut_home`). The home is no part of either fingerprint: everybody has their own. A new field of a place does not compile until it is sorted into one of the three.

Files:
- NEW `src/relay/storage/plots.rs`;
- `src/relay/storage/mod.rs` (module and table);
- `src/relay/handlers/game_state.rs` (plots on GameWorld, spawn at 581-589);
- `src/relay/handlers/msg_handlers.rs` (join at 2905-3091, welcome at 3085-3091);
- `src/relay/features.rs` (tests);
- `src/net/protocol.rs` and `src/engine/net_route.rs` (the welcome arm at :32);
- NEW `src/engine/home_plot.rs` (the pure apply function and its test);
- `src/engine/ipc.rs` (the recorder's one-frame probe reports the viewer's plot);
- `scripts/second-player.js` and `scripts/tests/second-player.test.js` (log `home_plot`, start paths at your own plot's spawn);
- `scripts/verify-copresence.js` (a `--plots` mode that runs both join orders);
- `scripts/lib/copresence-judge.js` and `scripts/tests/copresence-judge.test.js`;
- `Justfile`.

Proof:
- **Real-relay tests in features.rs:**
  - two keys get different plots;
  - the same key keeps its plot across a socket close and across a relay restart;
  - swapping the join order swaps the assignments, so the first joiner gets no privilege;
  - the spawn equals the plot's spawn;
  - a full ship gives null.
- **The red case first:** on today's code, a player on p2 has their first position update refused (138.7 m from the Pioneer spawn).
- **The rig, `just verify-copresence --plots`, run twice:**
  - Walker first: the walker gets p1 and the game gets p2.
  - Game first: the game gets p1 and the walker gets p2.
  - In each run the judge checks:
    - the two `home_plot` ids differ;
    - after joining, the game's camera is inside its own plot's box;
    - every position the game *drew* for the walker (from the recorder, which records off-screen figures too) lies inside the walker's plot;
    - the existing smoothness checks pass on those samples.
  - The in-view and screenshot checks wait for increment 2, because the two players cannot see each other yet.
  - With 1b reverted, "camera inside p2" fails in the walker-first run.

**1b as built (2026-10-03), where it differs from the plan above:**
- **The ship got an id.** The ship file had none, so `id: "mothership-1"` was added; it is the `world_id` of `game_plots`. The hash is 16 hex digits of FNV-1a (`ShipStructure::ship_hash`; since 2027-01-02 over what one stands on and rides, "The same ship" above), so comments and number formatting do not change it, and an assembled ship hashes the same as its file.
- **The player arrives at their OWN door, and the game stands where the relay holds it.** (Corrected after the first review: the first build claimed the relay's spawn and the game's camera "cannot drift" because both used `ShipStructure::plot_spawn`. They could: the relay used its own copy of the default design, and the player can move their door with the build-mode avatar, up to 72 m away on this ship.) Now:
  - the game's `game_join` carries `home_spawn`, its own home's door in plot-local metres (`ShipStructure::home_arrival_local`), and the relay spawns the player there on whichever plot it hands out, kept inside the plot (`PlotArrival::arrival`);
  - a home with NO authored door names none, and the relay and the game both take the middle of the plot actually handed out (the second review: the game used to send the middle of the plot it was built on, which matched the relay only while every plot was the same size, and planned apartment plots will not be). A scripted player, which draws no home, also arrives in the middle of its plot;
  - every welcome says whether the relay found the player still in the world (`rejoin`: true for a reconnect inside the 90 s grace, false for a fresh spawn). The game stands the player where the relay holds them (their own entry in the welcome's `world_snapshot`) when `stand_where_held` says so: on an ARRIVAL (the first welcome since the world loaded, or one from another server), on ANY fresh spawn, and whenever the game stands more than 90 m from that point (`FAR_FROM_HELD_M`, inside the relay's 100 m rule). Otherwise, a reconnect near where the relay kept them, the player keeps walking where they are. (The second review found the first rule, "only on an arrival", froze every player who stepped out to the launcher's offline home, Dev travel or fly mode and back, outlasted the grace, or met a relay restart: the relay respawned them at their door or in the Commons while the game left them standing up to 148 m away, and every update was refused);
  - the first build sent a reconnecting guest back to the Commons, 148 m from where the relay held them at the end of street-1: a reconnect inside the grace keeps walking where it is.
- **Only a join naming this relay's ship holds a plot.** The `game_join` carries `ship_hash` (empty when no ship assembled). A join naming ANOTHER ship is refused at the join, before anything is spawned or broadcast (`game_join_denied`, reason `other_ship`, with the one plain sentence and the relay's ship): the first build spawned it, welcomed it, and everyone saw a player join and leave at once. A join naming NO ship (an AI agent, a test bot that did not ask) is a guest in the Commons: the first build claimed a plot for it, held for good, so a few test bots could fill the ship. The ship `{id, hash}` is on the public `/api/server-info` (it was already in every welcome), and the rig's walker (`scripts/second-player.js`) and `scripts/ai-sample-client.js` read it there and name it.
- **A plot can be given back.**
  - An admin releases a plot from Server Settings > Homes (native, `src/gui/pages/game_admin.rs`; the web chat's Game Admin window mirrors it): `game_release_plot` naming the plot's id (`p1`) or the holder's public key (`src/relay/handlers/home_plots.rs` `handle_game_release_plot`), refused while the holder is in the world (their home stands on the plot, and the next joiner would build on it too). The check is by the id the plot is held under, the same one the release deletes by (`plot_holder_in_world`): the third review found a key pasted in upper case got past a check that compared keys as text. A plot id is the one name an admin always has: nothing lists who lives where, so once a holder's key is gone (an erased account) no key can be typed. The admin action registry (`data/admin/ops_registry.json`) lists it, and a test now checks every code pointer in that registry names a function its file defines (the entry pointed at msg_handlers.rs).
  - Erasing an account gives its plot back, and the account's export lists it first (`storage/account.rs`, `ship_plots`; the third review: an erased account held its plot for good, so two erasures filled the shipped two-plot ship).
  - A game whose home cannot stand on the plot it was given ("does not fit") refuses to join and leaves with `give_up_plot`, so the plot goes back for the next player instead of being held by someone who never lives there.
  - The home of somebody who stays away goes to somebody who asks, and only when the ship is full: question 19, built 2026-12-24 (`src/relay/handlers/homes_away.rs`).
- **A relay whose ship file does not load keeps the ship built into it** (`ShipPlots::load`), the one the same version of the game draws. With no ship at all it refuses a game's join with its own reason (`no_ship`, `NO_SHIP_SENTENCE`): the third review found it told every game "a different ship from yours".
- **A refusal says what to do and stays on screen.** The other-ship sentence ends with "update whichever of the app and the server is older and reconnect", and the HUD shows "Not in the shared world" with the sentence for as long as the refusal holds (`copresence_refused_note`). It holds until a fresh connection to that server, a switch away and back, or a fresh world load (`follow_server`), not, as the comments said, "until the world loads afresh", which only ever happened at app start.
- **What the home holds goes with it.** The rebuild redoes walls, collision, lights, machines and doors. The move also carries the farm animals and decoration plants (each by the shift of the machine it was placed around, `home_plot.rs` `machine_shifts`, so they keep their health, yield timers and deaths), the pieces the player built aboard and their parked vehicles (`carry_built_pieces`: anything without a planet site standing over the old plot, kept with its uid, so a chest keeps its contents; the first two builds left them on the old plot, by then someone else's home), the vehicles parked on the home's berth (since 2026-12-20: the kerb on its street, outside the plot's box, `carry_berth_vehicles`; BUG-578, [home-grid.md](home-grid.md) section 12.10), the hologram, and the Respawn point (`fps_spawn`). On the player's own plot the Respawn point is their door there, and a guest's is the Commons (the second review: the Stay case left it wherever another server's welcome had put it). The recorder reports all of these (`home_things`, now with `structures` and `vehicles`) and `--plots` judges each against the game's plot.
  - Since the third review the pieces, vehicles, hologram and stage go with the home inside the rebuild itself (`home_meshes.rs` `rebuild_homestead` calls `home_plot.rs` `follow_home_box`): whenever the plot the home stands on has moved since the last rebuild, whatever moved it (a welcome, the Dev Plots panel's `move_plot`, an undo of either), they are carried by the move and the save's frame is republished. A resize or a new default plot only republishes the frame.
  - A welcome that moves the home starts the editor's undo history again from the moved home (`history_after_move`): with the editor open across the move, one edit and one Ctrl+Z used to put the home back on its old plot, someone else's, 99 m from everything the move had carried.
  - A player whose plot was released while they were out, and who comes back as a guest, has their home put back on the default plot (`WelcomeHome::Guest` `home_back`); it used to stay on the plot its new holder lives on.
- **The save records where its home stood.** Built pieces and vehicles are saved where they stand, beside the box of the plot the home stood on (`WorldSave::home_plot_box`, from the `HomeFrame` kept with the live ship, or before the world loads the box of the save applied at startup, `save_load::frame_for_save`). A load carries the ones that stood in that box to wherever the home stands then (`carry_saved_pieces`), and since 2026-12-20 the vehicles that stood on the berth beside it to the berth beside the home now (`carry_saved_berth`): the world load for the save applied at startup (`carry_loaded_save_home`), the launcher's character pick and a restored snapshot for a save loaded into a running world (`carry_saved_pieces_home`; a save with no box is read as the default plot's, `saved_or_default_box`). A vehicle the save shows standing OUTSIDE the home, on the plot (or, since 2026-12-20, at the kerb) a boot then builds the home on, is marked (`NotTheHomes`) so the welcome's move does not take it into the home, and the mark is saved with it (`outside_home`) until a move of the home has done its work. (The second review's frame, "as if the home stood on the default plot", broke when a Dev made another plot the default, stranding every piece 99 m away on the next launch, and would have broken with increment 2's remembered plot.)
- **Round 4 of the review (2026-10-03)** found eleven more; each was seen red first (the failure text is in each test's comment):
  - **The first world entry no longer joins before the ship exists.** A returning player's game identifies on the title screen, and lib.rs runs the co-presence block before `load_world` in the frame Enter World or Play is pressed, so the join went out with no ship (`ship_hash: ""`), the relay refused it as another ship, and the refusal landed after the world load had cleared refusals: "Not in the shared world" and the false "update the app" sentence until a reconnect. The join gate (`home_plot.rs` `join_step`) now waits for the world and its ship; a world that loaded on the legacy layout says its own ship did not load instead of joining; `add_join_fields` refuses to build a join with no ship; and the relay refuses an empty `ship_hash` with its own reason (`no_ship_named`, `OWN_SHIP_SENTENCE`) on any relay (on a relay with no ship, "" equalled the relay's empty hash and was taken as this ship's). The rig did not see it because the autopilot creates the identity as it enters, so its socket identifies after the world loads; `--plots` game-first now comes in the returning player's way (`--entry menu`: the autopilot's `"enter": false`, wait for the handshake, answer the privacy window, press the menu's own Enter World), and the judge's `entered_from_menu_after_identify` fails a run on which the race did not really run. Seen red on this branch before the fix (296d70679 with the menu entry added to the rig), run 20261004-040343-plots-game-first: `game_in_world` failed with `refused=true` and the other-ship sentence, the relay log `join refused (other_ship, theirs Some(""))`.
  - **Standing the player where the relay holds them ends a drive and a follow** (`stand_player_at`, `step_out_of_vehicles`, which Respawn uses too): the cab and the follow cam put the camera back on their vehicle every frame, so a welcome's move was undone the next frame and every update was refused.
  - **A welcome while the character showroom is open** moves the point the showroom closes onto, instead of the showroom's camera, so closing it no longer undoes the welcome.
  - **Erasing an account in the world** takes the figure out and frees the plot in one step, under the world's write lock that every join holds while it claims a plot; the next joiner was handed the plot while the holder's figure still stood on it. Their progress in the shared world (`player_progress`) is now exported and erased too, and taking them out does not write it back. The three lists of what an erase removes (Settings, the web chat, `docs/reference/retention_and_deletion_semantics.md`) name the plot and the progress.
  - **A save written before the world loads** (on quit from the menu, or the periodic save) records the box of the save applied at startup, which its pieces still stand in (`save_load::frame_for_save`); it recorded none. On the legacy layout that box is kept for the session (`carry_loaded_box`), so its saves record it too.
  - **A save that records no box** (written before 1b, or a snapshot from then), loaded into a running world, is read as standing on the live ship's default plot (`saved_or_default_box`), where every home stood then: loaded while the home stood on p2, its pieces were not carried.
  - **The `NotTheHomes` mark is saved** with what it marks (`outside_home` on vehicles and built pieces), so a save written before the welcome no longer adopts a truck left on the boot plot into the home on the next launch.
  - **One refusal sentence per cause, each with a next step:** the game's own ship not loading, a welcome with no plot id, a plot our ship does not have and a plot our home does not fit each have their own (the first two read "a different ship from yours"; the last two named no next step, and the assembly error, which can be a sentence of its own, now goes to the log).
- **Round 5 of the review (2026-10-04)** found six more, each confirmed by two skeptics; each was seen red first (the failure text is in each test's comment):
  - **Shutting the build editor no longer jumps the player out of the relay's reach.** B works anywhere aboard, and shutting the editor stood the player at their build spot (the build-mode avatar, else the home's spawn): from the far end of First Street that was about 150 m, so every update after it was refused and the others saw the figure frozen on the street. In the shared world a build spot more than 90 m (`FAR_FROM_HELD_M`) from where the relay holds the player now leaves them where they stood, with a notice saying why (`home_plot.rs` `editor_close_spot`, `EDITOR_HELD_BACK`). Stepping out and joining again, as Respawn does, was the other option, and it was not taken: a fresh join stands the player at their door, which is neither where they stood nor where the avatar stands, and the others would see the figure leave and arrive. A welcome that lands while the editor is open moves the point the editor closes onto and leaves its orbit camera alone, as for the showroom (`stand_player_at`). `--plots` now opens and shuts the editor at the door (the showcase `build_editor` verb, which runs the B key's own function, `editor.rs` `toggle_build_editor`), walks to the far place and opens and shuts it again; `judgeEditorClose` checks the game still stands where the relay holds it and its next move reaches the walker. Seen red 2026-10-04 on a build of this branch with `editor_close_spot` and `stand_player_at` carrying the c8b3a8d54 rule, run 20261004-053342-plots-game-first: `editor_stands_where_held` failed with the camera 154.38 m from where the relay held the game, and `editor_moves_reach_others` with no update seen (the relay log shows 43 refused updates at dist=153.4 m). On the build of this branch merged with main, `--plots` passes 30/30 in both orders, by autopilot and by the menu entry, and the default rig 21/21; the leg nudges 1 m back along its walk, because the far place can stand at the end of street-1, where a nudge along +Z stops at the end wall.
  - **An erase in the world tells the erasing game it left.** The relay sends it `game_join_denied` with reason `account_erased` and one sentence (`ERASED_SENTENCE`); the game leaves the shared world on its side, shows the sentence under the HUD, and does not join that server again until a fresh connection (`join_denied_sentence`). It used to read the game_player_left everyone gets as somebody else leaving and go on showing the shared world, its updates dropped, and Respawn joined it again, claiming a new plot for the account just erased.
  - **An erase rewrites the stored world in the same step** (`leave_world_for_erase` calls `GameWorld::save_to_db`), so a crash before the next 30 s save no longer restores the erased figure, whose ghost reap wrote the erased account's progress back for good. (Since 2027-01-01 no stored world holds anybody who is aboard; an erase still takes its figure out of one stored before that.)
  - **Any welcome settles what stands in the home** (`welcome_settles_the_home`): a stay on the plot the home already stands on, or a guest's, clears every `NotTheHomes` mark, not only a move. Since round 4 the mark is saved, so a truck marked at one boot and then standing in a home the next server let it keep stayed marked through every launch and was left behind by the next move.
  - **A save loaded on the legacy layout is the box later saves record** (`carry_loaded_save`): with no home to carry to, the box waiting in the DataStore becomes the loaded save's (or none), so after a snapshot restored there, the saves no longer record the startup save's box while the restored pieces stand in their own.
- **The rebuild is called directly, not through the dirty flag.** The dirty path arms the autosave and checkpoints the undo history; a plot assignment is not an edit (src/engine/home_plot.rs).
- **The shared world is joined only from aboard, and a late welcome is dropped.** The join waits until the player is aboard (`aboard`: not on a Dev trip, not held in a planet's frame), and a welcome is applied only while the game is still joined, not solo, and aboard (`accept_welcome`). The third review: a reconnect while Dev-travelling joined from a planet and the welcome moved the player by ship coordinates in the planet's frame; a welcome landing one round trip after the game stepped out yanked the player to their door.
- **Respawn goes through the relay.** The relay still holds a dead player where they died, up to 154 m from their door, so in the shared world the Respawn button steps out and joins again (`respawn_through_relay`): the relay spawns them afresh at their door and the welcome stands them there. The others see the figure leave and arrive at the door.
- **Switching servers leaves the one the game joined.** A click on a saved server swaps in its live background connection within one frame, so the game never saw a disconnect: it never left the first server (whose relay held its figure frozen for good) and never joined the second, while its updates went to a relay that held nothing for it. `follow_server` notices the switch, sends `game_leave` on the first server's parked connection and forgets the shared world, so the join gate joins the second, whose welcome is an arrival.
- **Nothing is sent before the welcome is applied** (not in the plan). p1's spawn is 99.0 m from p2's, under the 100 m rule, so an update sent from the default plot before the welcome arrived would be ACCEPTED and show the player inside p1, someone else's home, for a moment. `game_welcomed` gates the sending.
- **`src/net/protocol.rs` is untouched.** The welcome is read as JSON in `net_route.rs`; no NetMessage field was needed.
- **A non-hex key** (a server bot's `bot_` key) holds its plot under `key:<key>`, which can never collide with a `did:hum:`.
- **The rig's walker walks back and forth for the whole run** (in walker-first order it joins before the game even boots), so the judge picks ONE forward leg by the clock (`forwardLegStart`, `fromEpochMs`) and the in-view check is switched off (`checkView: false`). The plot each side should hold comes from the join order alone, so a build that hands out no plots fails "camera inside p2" with where the camera really was.
- **`--plots` also steps out of the shared world and back** in each order (the showcase `solo` verb, the switch the launcher's offline home and Dev travel flip): out of the world the game is moved to the place on the ship farthest from its door (127 to 154 m), then rejoins; the relay respawns it at its door, and `judgeRejoin` checks it stands there and that its next move reaches the walker through the relay (the walker logs every other player's join and relayed moves). Seen red 2026-10-03 on an exe with the 65b3e2c0c rule (stand only on an arrival): walker-first failed `rejoin_stands_where_held` with the camera 126.58 m from where the relay held it, and `rejoin_moves_reach_others` (the relay log shows 58 refused updates at dist=126.58); the same rig passes 23/23 in both orders on this build, and its walker-first run also carried the sandbox's parked vehicle from (14, 0, 10) to (14, 0, 109).
- **`--plots` then walks away and presses Respawn** (the third review): back in the world, the game walks to the same far place in steps of at most 40 m (`respawnRoute`, each one the relay accepts), the walker sees the relay hold it there, and the showcase `respawn` verb presses the death screen's button. `judgeRejoin` with the `respawn` prefix checks the game then stands where the relay respawned it and that its next move reaches the walker. Seen red 2026-10-03 on a build of the merged tree with `respawn_through_relay` doing nothing: walker-first failed all three `respawn_*` checks (the walker never saw the game join again, and the relay log shows 243 refused updates at dist=127.5 m from where it still held the game); the same rig passes 26/26 in both orders on the real build, and the default rig 21/21.
- **The default rig mode changed one check.** Its walker now joins on p2 and walks to the line in front of the camera from there, so "approach from behind the line's start" became "the straight approach never runs along the line" (`approachClear`).
- **The default rig waits for the welcome before posing the camera** (`welcomed`), because an arrival's welcome stands the player at their door and would undo a pose set before it.
- **Left for later:**
  - a guest keeps drawing its own home on the default plot (someone else's); *done in increment 2: the home is put away*;
  - every world entry builds the home on the default plot first and the welcome moves it, until increment 2 remembers the plot (the save no longer depends on it: it records where its home stood); *done in increment 2: the remembered plot*;
  - a Dev edit that moves the plot the home stands on (the ship editor's `move_plot`) carries the built pieces, vehicles, hologram and stage, but not the farm animals and decoration plants, which follow their machines only on a welcome's move (the machine shifts are taken around that rebuild); Dev-only, for increment 5's build rights;
  - plots are released by an admin, by a home that does not fit, or by erasing the account, never by time; *since 2026-12-24 also on a full ship, to whoever asks, when the holder has been away more than 30 days: question 19*.

### Increment 2: meet in the Commons

What changes:
- **Door points.** A debug request has the game report every corridor's door points, computed by the Rust corridor geometry, so the rig never re-implements corridor maths in JavaScript.
- **The walker** goes from its door through its corridor into the Commons.
- **The game** is moved in steps of 90 m or less from its door into the Commons.
- **Back in force:** the in-view and screenshot checks, with the line inside the Commons, in both join orders.
- **Neighbours.** Other plots are drawn as their kind's default-design shells: render only, no machines, no collision. This replaces `tile_home_clones`.
- **Remembered plot.** The client remembers its plot per server, so the next boot builds the home in the right place before it joins.

Files:
- `src/engine/ipc.rs`;
- `crates/humanity-ship/src/ship_structure.rs`;
- `crates/humanity-ship/src/home_structure.rs`;
- `src/config.rs`;
- `scripts/verify-copresence.js`;
- `scripts/second-player.js`;
- `scripts/lib/copresence-judge.js` and its test.

This is what the week plan's Day 5 two-person session needs.

**Increment 2 as built (2026-10-04), where it differs from the plan above:**
- **Door points are a request of their own, with the places.** `debug/door_points_request.json` (engine/ipc.rs `door_points_json`, crates/humanity-ship/src/door_points.rs) answers with every shared zone and every plot as a PLACE (a plot's door: where its holder arrives, at eye height and in plot-local metres) and every corridor as a DOOR (its two mouths and a STEP a metre inside each end, at eye height). The rig's router (scripts/lib/copresence-judge.js `doorRoute`) goes breadth first over places through doors and crosses each door step to step; nothing of the corridor rules lives in JavaScript. It also replaced the 1b rig's hard-coded walk (`respawnRoute`, the junction at (70, 80) and the corridor x and z), and the far places of the 1b legs are now the shared zones' corners read off the report (`farPlaces`). A Rust test keeps the rig's own copy of the report (scripts/tests/fixtures/door-points-p1.json) equal to what the game reports.
- **The walker names its door, and walks a route.** second-player.js gained `--home-spawn x,z` (its join names a door, as a desktop player's does, so the relay spawns it there instead of in the middle of its plot), `--route` (points walked through in order before its path) and `--route-speed` (3 m/s in the rig), and stops cleanly on a "stop" line on its input: Windows gives a child process no signal it can catch, and a kill leaves the figure in the relay's 90 s grace. In the rig the walker of the 1b legs steps out once they are judged and comes back at its own door for the meeting (the same identity keeps its plot).
- **The meeting.** The game is moved from its door, through its door corridor (and First Street, from p2), to the clear south strip of the Commons in steps of at most 40 m, and stands at (76, 1.7, 64) facing south; the walker walks out through its own corridor into the Commons and along (72..80, 70), 6 m in front. Judged under `meet_*`: every step one the relay accepts and the relay holding the game in the Commons (the walker at home saw its moves), the walk's smoothness and timing, the VIEW, both screenshots (the walker's teal body counted under its nameplate, and the nameplate moving the way it walks), the walker drawn inside its own corridor before it is drawn in the Commons, and the walker seeing the game there. The last needed one more log line in second-player.js, `player present`, the other players its welcome's snapshot holds: a player standing still sends no updates, so the relay's word in the welcome is how the walker sees them.
- **Neighbours are drawn, render only** (crates/humanity-ship/src/neighbours.rs, called from `ShipStructure::generate_meshes`). Every plot but the one the home stands on is drawn as its kind's SHIPPED design (`HomeDesign::built_in`, never this player's own edited home), with its door corridor and the hole that corridor makes in its own shell and in the shared zone it runs to. No machines, no rooms (so no lights, no "you are in" room, no sealed volume) and no collision: the hole in First Street's wall is cut in its mesh only, so the wall still stops anyone walking into a neighbour's corridor. The design said "no collision"; this is where that rule bites, and the reason the street's collision is not cut. (Since the review, below: each neighbour corridor mouth has a sliding door pair that opens only for the other players, and the sight check sees the neighbours.)
- **The shipped design is read from the exe, and fingerprinted.** A neighbour is drawn from the design built into the exe (`embedded_data::shipped_home_design`), never the disk copy, which is this player's own home. Since BUG-133 (merged into this branch from main) every rig refuses an exe whose compiled-in data differs from the tree's, so the shipped designs joined build.rs `FINGERPRINT_INPUTS`: an edit to a shipped design now asks for a rebuild before a rig will run. (Since the review, below: the shipped designs live in `data/homes/shipped/`, the only part of `data/homes` that is stamped; `data/homes/<kind>.ron` is the player's own home.) (The read names its file with a literal, so scripts/lib/compiled-in.js can attribute it; a path formatted at run time cannot be.)
- **The hull wraps every plot**, whoever holds it (crates/humanity-ship/src/hull.rs `hull_geom`), so the hull is the same in every player's game and no neighbour's home stands out through the plating. Not in the plan: until this increment the other plot was empty, so nothing showed it.
- **`tile_home_clones` is gone, with its walkway connectors and the `corridor_types` registry (data/blueprints/corridor_types.ron) only they read** (and its line in build.rs `FINGERPRINT_INPUTS`, which main had added meanwhile). Its bake lives on as `HomeStructure::bake_shell_groups`, the neighbour shell, keeping the BUG-045 fix (floors, ceiling and trim are part of the shell). A residential zone draws nothing; its homes are the plots.
- **A guest draws no home of its own: the home is PUT AWAY** (`ShipStructure::put_home_away`). The plan's wording allowed drawing nothing or the default shell on the default plot. Drawing nothing is not enough by itself, because the home's machines, animals, plants, built pieces, vehicles and hologram are all things the world draws where they stand; hiding each one at its own draw site would be a dozen gates, and removing the home zone would send its machines to the ship's first zone (the Commons) and lose their state (`sync_machine_entities` despawns a machine it no longer places). So a guest's home is moved, with everything it holds, by the same carry a welcome uses to move a home between plots (1b's `move_home`, `follow_home_box`, the machine shifts), to `HOME_AWAY_ORIGIN`: a kilometre off the ship's plan and 200 m below its deck, a footprint nothing of the ship shares (1.5 km off since 2026-12-23: the homes fill the ring, and Street 3 stood over the old spot) (the carry tests x and z only). There it is drawn as no zone, walked into by no one (wall_collision), lights nothing (`home_lights`) and is wrapped by no hull; every plot, the default one included, is then drawn as a neighbour's. Nothing is lost or reset: it comes back the same way when the game leaves the shared world (stepping out, a refusal, a server switch, a dropped connection; `bring_home_back`, onto the plot remembered for the server it now talks to, else the default plot), or onto a plot a later welcome gives. A guest cannot build aboard (`outside_own_plot`) or open the build editor, and each says why in one sentence. What still draws at the place it is kept (its machines, animals and plants) is out of every view from aboard.
- **The remembered plot** (AppConfig `home_plots`, `RememberedPlot { ship_hash, plot }`, keyed by this identity's public key and the server's normalised URL since the review; first by the URL alone). Each applied welcome teaches it (`plot_memory_after`): a Move or a Stay remembers the plot, a guest welcome, a plot given back as one the home does not fit, and an account erased forget it; a refusal over the ship leaves it. The world load builds the home on it before it joins (`assemble_for_boot`, `boot_plot`), so a returning player's welcome is a Stay. Thought through:
  - *A server that forgot or released the plot*: the boot builds on the remembered plot, which may now be someone else's for a moment, and the welcome corrects it (a Move to the new plot, or a guest's put-away). Nothing is sent before the welcome is applied (1b's `game_welcomed`), so nobody sees the player there.
  - *A changed ship hash*: a plot id names a place only on the same ship, so a memory from another ship is not trusted (the default plot), and the next welcome overwrites it.
  - *"Start every session from the default home"* (on by default until 2026-10-04, off since v0.1461.0): that setting is about what the home holds, not where it stands, so the remembered plot still applies; the fresh home is built on it.
  - *An old config.json* has no `home_plots`: `#[serde(default)]` reads it as empty, so it loads, and its first world entry builds on the default plot as in 1b.
- **The rig boots the game a second time** (`reboot_*` checks, not in the plan): after the 1b legs the game steps out, quits, and boots again against the same relay the same way it came in; its world load must build the home on the plot it held, and its welcome must only confirm it. Only walker-first tells a remembered plot from the default (the game holds p2 there); the judge says so in game-first.
- **The probe reports** `boot_plot` (the plot the world load built on), `last_welcome` ("stay", "move", "guest" or "refused") and `home_away`.
- **The rig, as run (2026-10-04, release builds of the ship-homes-2 branch):** `--plots` 56/56 in both orders (runs 20261004-085131-plots-walker-first and -game-first), `--plots --entry menu` 56/56 in both orders (20261004-084312-plots-*), and the default rig 21/21 (20261004-085912). Again on the branch merged with main (BUG-133's rules, which add `no_builtin_data` to both): `--plots` 57/57 in both orders (20261004-094913-plots-*), `--plots --entry menu` 57/57 in both orders (20261004-095546-plots-*), the default rig 22/22 (20261004-100226). Each run also leaves `neighbour.png`, a picture (not judged) of the neighbour's plot from the zone its corridor runs to: the hole in the zone's wall, the corridor, and the default home's door with its interior dark (a neighbour has no rooms, so no lights). Three things the first runs taught the rig, each a rig fault, not the game's:
  - *The first-run privacy window* covered the meeting line in the autopilot's walker-first game, and both pictures read "0 teal px under its nameplate" (runs/20261004-081513-plots-walker-first, every other meet_* check passing): the default rig's step that answers it (`clearFirstRunWindows`) now runs at the meeting too, judged as `meet_view_clear`.
  - *A screenshot holds the game for one long frame* (465 ms with another session compiling on the same machine), the figure's buffer runs dry, and the frames after it ease back at up to 1.86 m/s for a 1.4 m/s walk (runs/20261004-082314-plots-walker-first): the meeting's walk is now judged on the first forward leg after the pictures (`meet_leg_recorded`), as the walk at home is judged on a forward leg.
  - *The capture can land a second after the nameplate is asked for*, and the figure walks 200 px in that time (asked at x 1505, captured at x 1286, runs/20261004-083557-plots-game-first): the rig asks again right after the capture and `figurePixels` counts the box spanning both.
  - One run (20261004-083557-plots-walker-first) also met a 1.3 s freeze of the whole game process while another session compiled, logged by nothing in game.log: the walk after it caught up at 4.9 m/s and failed `meet_steady_speed`, `meet_no_jump` and `meet_on_time`. The rig ran it again on a quieter machine and it passed; a freeze like that is what the smoothness checks exist to catch, so they were left as they are.
- **Every new rig check was seen to fail.** On copies of a green run re-judged with `--dry-verdict` and one thing broken each (the relay refusing the last move, one 130 m jump, the walker never in its corridor, the walker never seeing the game, pictures with no figure, a second boot built on the default plot and moved), each failed its own check and no other. On a build: with `boot_plot` ignoring what was remembered (the 1b world load, always the default plot), walker-first failed `reboot_built_on_its_plot` ("the second boot built the home on p1 before joining; it held p2") and `reboot_welcome_confirms` ("its welcome did \"move\"") and nothing else, 54/56 (runs/20261004-090853-plots-walker-first); the green exe was put back and the tree checked fresh after.
- **Left for later:**
  - a neighbour's home is always the default design; drawing each player's own published design is a later step (homes are not shared yet);
  - a guest's home at the place it is kept is still simulated (its garden grows, its machines run) and its machines are drawn there, out of view from aboard; seen from outside the ship (Dev travel), they float under it;
  - the default rig (`just verify-copresence` without `--plots`) still stands the camera in p1's vehicle bay and has the walker walk straight there from p2, through the neighbour's walls; the walk it judges is unchanged.

**The review of increment 2 (2026-10-04).** Fifteen findings, each confirmed by two skeptics; every one fixed, each new test seen red first (the texts are in the tests' comments).
- **A guest is never left on a plot (findings 1 and 9).** A guest whose connection dropped got its home back on the default plot (`bring_home_back`, someone else's plot), walked into it and reconnected inside the relay's grace: the welcome put the home away again but left the guest standing in a neighbour's home with no collision, the Commons wall solid behind it and no Respawn button. Now a guest's welcome stands it off every plot (`home_plot::guest_stand`, `plot_ground_of`: a plot's box or its door corridor): where the relay holds it when that is off the plots, else the Commons; and when the relay holds it on a plot farther from the Commons than it lets anyone jump, the game steps out and joins again (`join_afresh`) so the relay spawns it there. An editor opened between the reconnect and the welcome shuts, and its close never stands the player at a build spot in a home put away. The home still comes back on a bare disconnect, where the design put it: the person may stay offline, and the welcome stands them right when they return.
- **The guest has a rig (finding 2).** `verify-copresence --plots --order guest`: the plots walker and a second identity take both plots and the game comes in third. guest_* checks: the welcome and the put-away, none of the home's things on a plot, the Commons and Respawn there, B refused with its sentence, Respawn from the far end of First Street, the home back on the default plot with everything it holds after stepping out and away again after stepping back in, and the DROPPED CONNECTION: the showcase `drop_link` verb drops the connection with no game_leave, the home comes back on p1, the camera walks into it, the reconnect comes inside the grace (the probe's `last_welcome_rejoin`), and the guest must stand off the plot where the relay holds it. `--order all` (the default) runs the three orders. Its first run (20261004-120512-plots-guest, before the merge with main) passed 20 of 21: the judge asked for the hologram to be inside the plot, while it hangs half a metre outside the west wall by design (fixed, as judgePlots judges it; re-judged 21 of 21). On a build with finding 1's fix reverted, the run 20261004-121409-plots-guest failed exactly `guest_reconnect_off_plot`: the camera stood at p1's door, 29.35 m from where the relay held the guest, and its next move was accepted there, so everyone saw the guest in p1's home. Finding 1 reproduced in a game, and the leg catches it.
- **Erased accounts forget the plot, and plots are per identity (finding 3).** The receipt of an erase on the active or a parked link forgets the plot remembered there (gui/connections.rs), and `home_plots` is keyed by the identity's public key and the server (`plot_memory_key`, the erased-server key), so a second identity on the same app does not build on the first one's plot.
- **Comments (finding 4)** say what offline play builds on: the plot remembered for the configured server, else the default plot.
- **The shipped default is a file of its own (finding 5).** `data/homes/shipped/homestead.ron` is embedded (the neighbours, and the fallback for a game with no home file) and fingerprinted; the player's own `data/homes/homestead.ron` is read from disk and out of the stamp, so a Save in a repo checkout no longer makes every rig refuse the exe, nor becomes every neighbour at the next build. To change the default every newcomer gets, edit the shipped file and rebuild.
- **Neighbours are built once (finding 6).** The view is kept per thread and made again only when the plots or the zones change (`NeighbourKey`), the shipped designs parse once (`HomeDesign::built_in_ref`), and one shell is baked per design and door. In a debug build, the rebuild an editor drag makes every frame (the meshes and the hull) went from about 240 ms to 115 ms on p1 (`neighbour_rebuild_timing`, ignored; the drag itself was not timed in the running game). Each neighbour as an object of its own, culled and reduced in detail far away, is later.
- **Nested plots, and plots too small (finding 7).** A plot that holds the home's plot, or sits in it, is never a neighbour, and a plot the default design does not fit is not drawn (`design_fits_plot`, `assemble`'s own rule).
- **A neighbour's corridor has doors (finding 8).** Each neighbour corridor mouth, both ends, has a sliding door pair that opens for the other players and never for this one (`PanelPlacement::others_only`, `door_actor_distance`): the neighbour walking home is seen to open it. The sight check sees the neighbours' walls and corridors, with the street's hole open to it and a shut door blocking it (`wall_collision::ship_sight_segments`); walking collision is unchanged. This departs from the finding's plan of a locked door, which the neighbour would have walked through shut.
- **Docs (finding 10)** stop describing `tile_home_clones` as current.
- **The meeting's checks read what the relay said (findings 11 to 15).** `in_view`, asked for, fails when the recording carries no camera; `meet_game_steps_relayed` finds every planned step, in order, among the positions the relay passed on (the old check, now `meet_game_steps_planned_short`, read only the plan); `meet_walker_from_its_door`; and `meet_routes_clear_of_walls`, against every wall a person walks against (the door points' new `walls`, `wall_collision::everyones_walls`). That check found a real fault at once: from p1, the game's way into the Commons went straight through the room block in every green run of the branch (the `cam` verb stands the camera anywhere). `doorRoute` now goes round a wall by one corner. A missing record fails instead of vanishing (`meet_view_clear`, the capture times, `no_builtin_data`, the entry). On copies of a green run re-judged with one record broken each (the relay passing on only the first and last step, the walker spawned in the middle of its plot, a wall stretched across the way in), each failed its own check and no other; a copy with every `cam` removed fails `meet_in_view`.
- **The rigs on the branch merged with main (v0.1449.2), release build:** `--plots` 60/60 walker-first and game-first and 21/21 guest (runs 20261004-123259-plots-*), `--plots --entry menu` the same (20261004-124053-plots-*), and the default rig 22/22 (20261004-124908). On this machine each pair order took about 3 minutes and the guest about 1. Each `neighbour.png` now shows the neighbour's corridor mouth shut by its door.

- **The final review (2026-10-04)** found no high or medium problem in the fix round, and five small ones, fixed before the merge: tests that meant the shipped default read the player's own home (a Save in a repo checkout turned them red), so they now use `ShipStructure::load_and_assemble_shipped` / `HomeDesign::built_in`; a fresh install's own home no longer carries the shipped file's "THE SHIPPED DEFAULT" paragraph (`embedded_data::own_home_text`); the guest judge's two conditions are tested apart; the sight-segment pin counts neighbours independently; `drop_link` holds its reconnect delay to at most 120 s. Not yet seen in a game: `join_afresh` (a guest held deep inside a plot), which only unit tests cover. Merged into main for v0.1451.0.

### Increment 3: the relay's world becomes this ship

What changes:
- The relay's rooms come from the ship's shared zones instead of data/ships/starter_fleet.ron.
- The crew's chores move to the Commons and mess hall.
- The explore quest visits shared places and gains a "find your home" step that reads the plot.

Files:
- `src/relay/handlers/game_state.rs` (313-418, 581-631, 1217);
- `data/npc/chores.ron`;
- `data/npc/crew.ron`;
- `src/relay/features.rs`;
- the rig, which records the crew figures.

Proof: no chore target lies inside a plot box, and no crew figure is ever drawn inside a plot.

**Increment 3 as built (2026-10-04), where it differs from the plan above:**
- **The relay's rooms are the ship file's places** (src/relay/handlers/ship_world.rs `shared_rooms`): every ZONE of the ship file (the Commons, First Street; homes are not zones there, so "every zone" is exactly "every place outside the plots"), and every labelled VOLUME in a zone's body (`HomeStructure::zones`, the records that name a home's rooms), which is a room of its own inside its zone; a point in both is in the smaller (`room_for_position`). The plots and the rooms come from one load of the ship file (`ShipStructure::ship_for_relay`, disk first, else the built-in copy), so they cannot disagree. Exits come from the corridors (compass words worked out from the ship frame: north is -z, the game's own compass), from each plot's door corridor ("plot:<id>") and between a volume and its zone. The room list in the welcome is the same list.
- **The ship's DISTRICTS are not rooms.** The plan's list named the hangar; the hangar is a district (`hangar-1`), a labelled area with no floor and no corridor in (the ship file's header), so no person can reach it yet and a quest step or a chore there could never be done. It becomes a room when it gets a zone.
- **The mess hall is new data.** The ship file had no mess hall, and the plan moves the crew's chores there. It is a labelled volume of the Commons (`mess-hall`, the Commons' north strip, ship x 65..95, z 20..28; zone type `mess_hall`, new in data/blueprints/zone_types.ron; rooms.ron type `commons`, the dining room). The zone type was planned for increment 6; increment 3 needed the place. It has no zone_filler entry, so the game draws nothing for it but its editor wireframe: its tables and serving line are increment 6's.
- **A chore is a SPOT in a place** (data/npc/chores.ron `place`, `spot`, room-local metres), not a room's centre: the Commons' centre is inside its room block, behind walls. A chore whose place is unknown, whose spot is outside its room, or whose site stands on a plot is dropped at load with a warning. The crew walk in straight lines (no pathfinding yet), so the shipped sites stand only in the mess hall and the Commons' east aisle, where every walk one crew member makes crosses no wall (a relay test checks every pair against everyone's walls, the rig's own list). Each crew member names a POST (crew.ron `post`, replacing the Pioneer's `room_type`; their greeting fires on a player's first visit there) and starts AT WORK on the first site of its rotation. "Every role's chores span two rooms" became "two sites at least 5 m apart": the Commons is 34 x 55 m.
- **"Find your home" counts only after every room.** Every player arrives at their own door, so a step that counted the plot whenever they stood on it would be done on arrival. The relay records the plot it holds for each player on their entity (`home_plot`) at every join (`set_home_plot`), the quest's total becomes every room plus one, and their first step onto their own plot after the last room finishes it (step id `home`, room id `plot:<id>`); someone else's plot does not count; a guest's quest has no home step. Spawning on a plot is in no room: the old fallback that counted every such spawn as the Pioneer's "quarters" is gone. (Relay quests are seen by AI agents; the game's Quests page does not show them yet.)
- **NPCs eat from the same stores as players** (the operator's decision of 2026-10-04 on question 12; src/relay/handlers/ship_stores.rs, data/food/ship_stores.ron). The ship's food stores are entities (`food_store`) holding a stock of meals, kept with the stored world. A crew member who eats (crew.ron `eats`; CB-7 does not) walks to its own seat in the mess hall when a meal is due (every `meal_interval_hours` of the GAME clock, 8: three a game day, staggered so the crew do not all come at once), eats for the meal chore's 40 real seconds (chores.ron `meal: true`, never in the rotation) and takes one meal from the store there; an empty store is a missed meal and another try in 30 game minutes. A player takes one with the `take_meal` action on the store within 5 m, one a meal interval by their key: the same stock (`draw_meal` is the one function both use). The game's own hunger does not read a taken meal yet: serving meals into the food system is increment 6, so until then a taken meal is counted on the player's entity, which is what an AI agent sees. NPC homesteads mostly feed themselves: an NPC of a "homestead" household eats `npc_homestead_self_provided` (0.8) of its meals at home and the rest from the stores, and puts `npc_homestead_fleet_meals_per_day` into them, which is the operator's still-open question and a named placeholder of 0.0. No shipped NPC lives on a homestead (the crew are the ship's company, household "crew"), so both values wait for the first NPC homesteads. What fills the stores today is `ship_farms_meals_per_day` (18 a GAME day), a stand-in for the ship's farms until shipments (increment 9); players put nothing in yet.
- **The stored world.** `PERSIST_KEY` moved to `game_world_snapshot_v10`. A relay that finds none of that version but a v9 world (the Pioneer's) upgrades it once at startup (`upgrade_previous_world`): every player in it is a ghost, so each one's progress is written to `player_progress` as a restore does for its own ghosts; the clock and the entity-id mark carry over; nothing the Pioneer built (its crew, furniture and windows) survives; the old row is deleted and the new one written. The old blob is read loosely, entity by entity, so an entity this code cannot read is skipped, and a blob that is not JSON keeps only its row's clock and id mark. Tested on the blob the previous code really wrote (tests/fixtures/relay/pioneer_world_v9.json, produced on 1297cde96 and not edited). No table changed shape; the only new SQL is a DELETE of that row.
  **Since 2026-12-24 a stored world is read entry by entry** (`src/relay/handlers/stored_world.rs`). Until then one entry that could not be read (an infinite number is stored as nothing) cost all of it, and the next save wrote a fresh world over the row. Now it costs that entry. The clock and the count of ids come from the row's own columns when the text has none. Each start that reads everything keeps a copy with nobody in it (`..._before`), and that copy is used when the newest row is no world at all: the stores and the crew as they were then, the clock as it is, the air whole, the next meals counted from now. What could not be read is kept as it was (`..._unread`), the owner is told in the alert channels and in System health, and an erased account is taken out of all three rows.
- **data/ships/room_equipment.ron** furnishes the new room types (`commons`, `mess_hall`, `street`) for AI perception and the survey_storage quest; the game draws none of it.

Tests (relay, each seen red first, the failure texts in the tests' comments): in ship_world.rs `the_world_is_built_from_the_ship_file`, `a_point_is_in_the_smallest_room_holding_it`, `no_chore_target_lies_inside_a_plot_box` (the shipped chores file read raw, before load_chores filters it), `no_crew_figure_is_ever_on_a_plot` (two real hours of ticks with a meal due every 15 game minutes, every crew position and every `game_npc_update` on no plot and in the ship file's Commons), `every_crew_walk_between_its_sites_is_clear_of_walls`, `an_old_stored_world_upgrades_to_the_ship`, `an_unreadable_old_world_still_upgrades`, `the_explore_quest_ends_by_finding_your_home`, `a_player_with_no_place_named_arrives_in_the_commons`; in ship_stores.rs the shared stock (`the_crew_and_the_players_eat_from_the_same_store`), the empty store, the reach of `take_meal`, the homestead share and the farms' restock; in features.rs, on a real relay, `the_shared_world_is_the_ship_and_its_quest_ends_at_home` (the welcome's rooms, the crew in the Commons and on no plot, a walk from the door through the three rooms and home that finishes the quest, a meal taken off the crew's stock). The "red" for most of them was the Pioneer put back through the new code (its rooms read from data/ships/starter_fleet.ron, the previous chores each at its room's centre, the previous crew posted to the rooms of their old types): "chore helm_diagnostics's site (3.0, 5.0, 2.5) is on plot p1", "crew Chief Tan at (3.9, 1.0, 17.0) is on plot p1".

The rig (scripts/verify-copresence.js --plots, scripts/lib/copresence-judge.js `judgeCrew`): the recorder (engine/ipc.rs `remote_crew_json`) records every crew figure the game draws, every frame, beside the players. After the meeting the game walks (steps the relay accepts) to CREW_POSE (91, 1.7, 58), up the Commons' east aisle, facing north toward the mess hall; it asks the HUD for each drawn crew member's nameplate (the ui `find` verb; the HUD names a crew member only within 40 m and not behind a wall), photographs it (crew.png) and records 6 s (crew_samples.json). Judged under crew_* ids: `crew_recorded` (every recording carries its crew), `crew_drawn` (every crew member of the tree's crew.ron drawn), `crew_never_on_a_plot` (no crew figure, in any frame of the walk at home, the meeting or the look, on a plot), `crew_in_the_commons` (every crew figure in the Commons during the look) and `crew_seen` (a crew member named on screen, drawn in the Commons in front of the camera, and a crew figure's amber body counted under the name in crew.png). The crew colour is the one the game DRAWS, measured off the first crew.png: the crew material (0.92, 0.62, 0.18) comes out about (176, 151, 71) in the Commons, and a test written from the material colour passed the first run by counting the HUD's orange activity line under each name instead (caught on that picture; `isFigureAmber` now counts 17,302 pixels there, all but 19 on the crew). Crew standing in a line up the aisle share a screen column, so the count under a far crew member's name is the nearest one's body; the check says so.
- **The rig, as run (2026-10-04, release builds of the ship-homes-3 branch, with the main checkout's own rig runs waited out):** `--plots` 65/65 walker-first and game-first and 21/21 guest (runs 20261004-155649-plots-*; judged live with the material-colour test, re-judged with `--dry-verdict` and the measured colour, still 65/65), `--plots --entry menu` 65/65 in both orders (20261004-162238-plots-*), the default rig 22/22 (20261004-163043). In every pair run all six crew were drawn, none of 11,220 to 16,140 drawn crew positions stood on a plot, and five of the six were named on screen from the look (CB-7, at the mess hall's west end, is 24 degrees off the view and more than 40 m away). **Seen red** on a release build with the Pioneer put back through this code (its rooms read from data/ships/starter_fleet.ron, the previous chores at their rooms' centres, the previous crew posted to their old rooms' types), run 20261004-163805-plots-game-first: exactly the three crew checks failed and nothing else, 62/65: `crew_never_on_a_plot` "15954 drawn crew position(s) ON A PLOT; first: Helm Officer Vex at (3.2, 1.0, 2.2) on p1", `crew_in_the_commons` "1092 of 1092 drawn positions OUTSIDE the Commons", `crew_seen` "0 of 6 crew seen" (none named on screen in 45 s of looking). The tree was put back and the release exe rebuilt from it after.

**Review of increment 3 (2026-10-04), on main's 72x shared clock.** Two skeptics confirmed sixteen findings; each is fixed or answered below, every new test seen red first with its failure text in its comment (src/relay/handlers/ship_stores.rs, ship_world.rs, scripts/tests/copresence-judge.test.js). The branch was merged with main twice on the way (the 72x clock and its admin control, then v0.1452.2 and BUG-143).
- **One clock for meals and restocking (findings 1 and 7, the serious one).** The branch was cut before main's shared clock: meals came on the game clock (72x) and the farms filled on real seconds, so the 90 meals were gone in about two real hours and every crew meal and every `take_meal` failed after that, with the empty state saved with the world. `tick` now restocks with `dt * time_scale`, and `ship_stores.ron` says every time in it is game time. `the_stores_hold_steady_at_the_shared_clocks_speed` runs three real hours at 72x, 1x and 500x with nobody missing a meal and the store no lower than it began; red on the merged tree: "at 72x: 91 meals missed in three real hours". **For the operator:** walking and eating are real seconds while meals come on game time, so at 72x each crew member who eats walks to its seat and eats for 40 s about every 400 real seconds, about a fifth of its real time; a slower clock spreads that out.
- **The crew keep their meal stagger through the upgrade (findings 2 and 9).** The meal clocks were started at the fresh world's clock 0 and the upgrade then moved the clock a day and more on: every eater overdue at once, all five at one spot on the first tick and in lockstep after ("5 of 5 eaters' meals are already due at 129600 s"). `restart_meal_clocks` is now the one stagger (populate, the upgrade, restore, the tests). And no two crew stand on one spot: every eater has a seat of its own (`meal_<role>` in chores.ron, `meal_chore_for`), and `garden_pump_check` moved off `notice_board`'s spot (`no_two_crew_stand_on_one_spot`: "notice_board and garden_pump_check stand 0.00 m apart", then "Crewmate Nia and Dr. Kel eat at the same seat").
- **Earned progress is proven to carry over (finding 3).** A second unedited v9 blob (tests/fixtures/relay/pioneer_world_v9_progress.json), written by the code live today (main at 13affbd52, the same snapshot shape and key as 1297cde96, with the 72x clock, a day and a half on): a player who finished explore_ship, now on meet_the_crew with 100 XP and 5 reputation. `an_old_stored_world_keeps_earned_progress` checks all four fields and the join's re-seed (red with progress_of zeroing XP: "the xp they earned carried over / left: 0 / right: 100"). The related edge: an upgrade that runs twice (the v10 save failed the first time) no longer writes the old world's progress over a row that is ahead of it (`an_upgrade_never_writes_older_progress_over_newer`).
- **A player takes one meal a meal time (finding 4)**, by their key (`GameWorld::player_next_meal`, kept across stepping out and back in, not saved with the world); sooner is `not_yet` with `next_meal_in_s` (`a_player_takes_one_meal_per_meal_time`). The design's question 11 already said "free, metered".
- **The ship hash changes in this increment (finding 5).** The mess-hall volume added to the Commons' body is part of `ship_file()`, so the hash every join is checked against changes: every game built before this commit is refused at `game_join` as "a different ship" by a relay running it until the operator delivers the new build, and a remembered plot (`RememberedPlot.ship_hash`) is not trusted once (the home builds on the default plot and the welcome moves it, as designed). Installs whose data folder was extracted from an earlier build keep the old ship file (`extract_data_if_needed` runs once) and stay refused, the class 1b already has. Plot claims survive: `game_plots` is keyed by the ship id, not the hash. The rigs' door-points fixture was regenerated (`write_the_rigs_fixture`) and matches.
- **The stores file is range-checked (finding 6):** every number finite (RON reads `NaN` and `inf`), a store's capacity not negative and its meals between 0 and it. And a homestead NPC's home share is credited once per MEAL TIME: one that finds the store empty misses that meal and waits for its next meal time instead of retrying every half hour, which credited 0.8 again each time and turned missed fleet meals into extra home meals ("within two game hours of its missed store meal it ate at home: 1 home meal(s)"). The crew, who have no other food, still try again in 30 game minutes.
- **Inspecting the store is not meeting the crew (finding 8).** The interaction handler counted any entity with a `name` on Meet the crew, so one look at the food store was one crew member met. Only an entity with a name AND lines to say counts (`crew_name_of`, the same test `crew_npc_count` totals by), and only such an entity is a `speaker`; `record_interaction_quest` is the one place both quests are recorded (red: "inspecting the store counted as meeting a crew member: [\"The mess hall's stores\"]").
- **A stored world is rebuilt from the files (finding 10).** A snapshot restored whole kept the store, the furniture and each crew member's walk where the OLD files put them, for good, and the plot and room checks never ran again. Now the crew, furniture and stores (`ship_built`) are built from the files at every start, and only what changes about them carries over (`carry_over_ship_state`: each store's stock by `store_id`, kept to its capacity; each crew member's meal clock, meals and place in its rotation, by name); everything else in the snapshot is put back. `a_stored_world_stands_the_ship_built_things_where_the_files_put_them` edits a saved snapshot the way an old ship file would have left it (red: "notice_board stands on plot p1 at (10.0, 1.0, 10.0)").
- **The chores have a built-in copy (finding 11)**, used when data/npc/chores.ron is missing or does not parse, so a relay with no data/ no longer stands its crew in the Commons' middle, inside the room block, wandering through its walls ("no chores without the file: 0 of 16"). It is named only after the disk read, which the rigs' compiled-in check requires (the first version failed it: "UNCLASSIFIED data/npc/chores.ron").
- **The AI onboarding and QA tasks describe the ship (finding 12):** docs/ai/onboarding.md (and its Library copy), data/ai/onboarding.json and data/testing/qa_tasks.json; perception drops the hardcoded "Earth LEO, 400km altitude" and reports the clock's `time_scale`.
- **The rig's crew checks (findings 13 to 16).** `crew_seen` reads the moment of the picture (one recorder frame and every nameplate straight after crew.png) and says "at least one crew figure visible", since the amber under a name is any crew figure's. New `crew_clear_of_walls`: no drawn crew position, in any recording, within 0.3 m of a wall of the door points (the relay test judges the walks it means; this, where the game draws them). The rig records 4 s of the crew after the step back into the world and after Respawn, judged like the rest, and `crew_back_after_rejoin` needs the whole crew drawn in each. The six guards no case could fail are pinned: a mutation script put each back into a copy of the judge and every one turned the suite red.
- **On the ring the crew are looked for where they can be seen (2026-12-24).** The second home handed out there, `r0-35-1`, stands 307 m from the nearest place the crew work, past the relay's 250 m view, so with the walker joining first `crew_back_after_rejoin` could never pass. After the step back in and after Respawn the game now walks towards the Commons until three of the crew work in view, records there and walks back (`crewWatch` in scripts/lib/copresence-stage.js); from the first home that is no walk. The check itself is unchanged. The plan is tested; the run in the game is still to be made. On the ring of 64 blocks, the same day, the second home is `r0-33-0`, across the street from the first, and sees them from its door; a test holds the walk with a shorter view.
- **The rig after the review (2026-10-04, a release build of the merged tree, `check-fresh-exe` PASS, another session's rig runs on the main checkout waited out):** `--plots` 67/67 walker-first, 67/67 game-first, 21/21 guest (runs 20261004-185154-plots-*); `--plots --entry menu` 67/67, 67/67, 21/21 (20261004-192147-plots-*); the default rig 22/22 (20261004-193042). The two new checks in every pair run: `crew_clear_of_walls` 6,540 to 17,670 drawn crew positions at least 0.3 m from all 202 walls, `crew_back_after_rejoin` all six crew drawn again after the step back in and after Respawn. With the meal clock on the shared 72x, the crew's meal walks to their seats now fall inside the recorded minutes (the look at 72x found Helm Officer Vex at his seat, (94.0, 1.0, 21.5)), and from the look all six crew were named on screen in one run and five in the rest.

**Left for later:**
- the crew still walk in straight lines; the shipped sites are placed so no walk crosses a wall, and a Dev edit that moves a Commons wall across one is named by the relay test, not avoided by the crew;
- the mess hall has no tables, serving line or meal times on a timetable: increment 6 (a meal a player takes is eaten in their game since the fleet ledger, 2026-10-04: the relay names the good, a Basic Ration);
- no NPC lives on a homestead yet, so the homestead share and the fleet contribution (answered 2026-10-04: 0 for now, question 12) change nothing until one does;
- the stores are filled by a stand-in farm rate until goods are carried aboard (increment 9);
- the relay's furniture stands on a ring around each room's middle (in the Commons that ring crosses its room block); it is for AI perception only and the game does not draw it;
- data/ships/starter_fleet.ron stays in the tree and in the embedded data list (with bridge.ron, reactor.ron and layout_medium.ron, the `ship::layout` samples); no relay reads it now;
- scripts/ai-sample-client.js already cannot sign in (second-player-relay.test.js says so), and its room tour assumed the 30 m Pioneer: on this ship it would need hops under 100 m and a walk home;
- the guest order (`--order guest`) does not run the crew look; its recordings are not judged for the crew;
- the ship's guest spot (`ShipStructure::guest_spawn`, (82, 1.7, 47.5)) stands inside the Commons' room block (ship x 69..85, z 29..49), where an agent joining with no ship arrives; it predates this increment and is not moved here. *Moved in increment 4: the Commons' `spawn`, (87.5, 1.7, 67.5) on the ship, at least 7 m from every wall.*

**Since 2026-12-24 nothing in the ledger has a price** ([ship-stores.md](ship-stores.md)): things count in kilograms and power in
kilowatt-hours, each with a balance of its own. The paragraphs below describe it as first built, with values in credits (CR).

**The fleet ledger, as built (2026-10-04, the operator's answer to question 12; reworked the same day after a review of 18 findings).** "We'll keep it to 0 for now. Once we get the player stuff sorted we'll worry about NPCs for the market. For the sake of simplicity during early development we'll say the fleet has unlimited of everything and just track what they player uses and contributes. That way they can be in the red or black so they can gauge what they're actually using/contributing."
- **Two modes, a server setting** (`fleet_supply_mode`, guarded ALTER, default `unlimited`). Unlimited: `draw_meal` answers `Draw::Unlimited` and never touches the stock, so no meal is ever refused, crew or player (a `take_meal` reply says `supply: "unlimited"` and `meals_left: null`). Stocked: increment 3's stores exactly, kept as the realistic mode per the dual-mode rule. An admin switches it live from Server Settings > Rules of the game > Fleet supply (native, `src/gui/pages/fleet_ledger.rs` `draw_admin`) or the chat's Game Admin window (web); a change never touches a ledger. Both controls are listed in the Admin map (`data/admin/ops_registry.json`). NPC homesteads still give 0.
- **The ledger** (table `fleet_ledger`, src/relay/storage/fleet_ledger.rs; src/relay/handlers/fleet_ledger.rs): per player key, one line per thing used or contributed, with its kind, item, quantity and value in CR at the price of that moment. WHEN, honestly: the real day (unix days), and the shared world's clock rounded down to the start of its game day. At 72x a game day is 20 real minutes, so a line says when it was written to within about 20 minutes; at the default real-time clock (from 2026-10-04) a game day is a real day, so a line dates its event to within a day (more finely than the sealed mailbox's real day, which the first version claimed to match while it kept the clock to the second). Kinds and prices are data (`data/ship/fleet_ledger.ron`). What the code shows the fleet supplying a player in a shared world is exactly two things, both recorded as USED: meals from the stores (`take_meal`), and the reactor's power to their home (systems::ship_power meters it in the game; the game reports what was drawn and returned once a minute while joined, from a baseline set at each welcome, `game_fleet_power`). CONTRIBUTED: items given at a fleet store (`game_fleet_give`), and the surplus power a home returns. Power is one line a day per direction, each report held to one home's electrical service (`home_service_watts`, 48 kW, a large house's 200 A at 240 V) over the time it covers; it was the reactor's whole 35 MW, which let one report claim about 63,000 CR. Gives are capped at 500 lines a player a day (`max_lines_per_day`), since lines are kept until the account is erased. The balance is contributed minus used: black above 0.05 CR, red below -0.05, even between (the panel prints credits to a tenth, so it never says "0 CR more").
- **The prices and why**: a meal is one Basic Ration (`ration_basic_0`, 10 CR, the one complete meal trade_goods.ron prices); a kWh is 1.5 CR (the EIA's US household average, 18.31 cents a kWh in July 2026, over the $7.25 federal minimum wage's 12.1 cents a minute, by trade_goods.ron's rule that 1 CR is about a minute of unskilled labour); an item given is its trade_goods.ron base value, and an item with none is refused (`no_price`). A meal taken is eaten: the reply names the good (`meal_item`), and the game puts one in the backpack and eats it through the Eat button's path.
- **A give's items are in one place at a time, although the relay holds no inventories** (holdings are increment 8; src/engine/fleet.rs). The panel asks; the next frame the game takes the items OUT of the backpack and holds them with the give (`TradeSettlements.fleet_held`, saved with the backpack in `WorldSave.fleet_held`), so nothing else (a trade, a move to storage, eating, another give) can take them too. Items promised to a trade the player confirmed, or already on their way out, are not free to give. The held give goes to the server it was given at and no other (a switch of server leaves it held, tagged with its server, and the panel says where it is), one give at a time, spaced past the relay's 200 ms. The relay writes one line per give id (a unique index; a repeat is answered `already: true`), and the game's answer handling is: yes, the held items are given and the id goes in the backpack's settled set in the same step; a refusal, the items go back to the backpack (queued like a trade's moves, so a full backpack sends the rest to home storage); `rate_limited` (now answered WITH the give's id, where it used to be a bare game_error the game never matched), sent again half a second later. One give waits at a time, so a double click cannot send two.
- **Settled again after a save load, never into another home.** Every give carries the id of the home its backpack belongs to (`TradeSettlements.home_id`, saved as `WorldSave.home_id`, made at the first give). After each welcome, and after any save is put back over the backpack (`fleet_recheck`, set by save_load's rewind), the game asks `game_fleet_gives_request` {home} and settles any of THAT home's recorded gives its backpack has not: the game closed before saving, or a snapshot from before the give was restored. When fewer of a give's items are there than it says, one `game_fleet_give_adjust` makes the relay count only what was delivered, once (`adjusted`). Another character's save has another home id, so its backpack is never charged for this one's gives (the first version replayed a session's confirmed gives into whatever save was loaded next). A fresh home ("Start every session from the default home") is a new home each session.
- **What is taken on trust, said plainly**: the relay takes the game's word that a gift was in the backpack and for its home's power, until it holds inventories (increment 8) and meters homes. An altered game can write gifts it never had. So can an unaltered one in one way: with "Start every session from the default home" on (the default until 2026-10-04) each session starts with the starter kit again, and giving the kit each session counts each time. Gifts made while the game is in Creative mode, which makes things from nothing, are recorded as `item_creative`, worth 0, and the panel says so at the give form; the Dev play mode (the default until 2026-10-04) has Creative on, so a player there sees their gifts recorded and not counted until they turn it off.
- **Seeing it**: the player's own ledger is a section of the Avatar page (in the red or in the black in plain words, the totals, power's share and a sentence saying power is counted by itself while in the shared world, the mode, each kind and the newest lines; Take a meal and Give to the fleet at a store within 5 m; held gives and where they are). Away from the shared world the ledger is labelled "as of your last visit", and a switch of server forgets the old server's ledger. `game_fleet_ledger_request` answers only the asker's own ledger, and no answer carries the table's row numbers (shared by every player's lines, their gaps would tell how much everyone else did; the export leaves them out too). THE WEB shows the player's own ledger read-only (the chat's command palette, "Your fleet ledger", web/chat/chat-fleet.js): the ledger is the server's record, so a browser signed in as the player can show it with no game world; taking a meal and giving stay in the game. (The first version said the web could show no ledger because it has no game world: true of giving, never of reading.) An admin's `game_fleet_totals_request` sums everyone, naming no one, and is held back while fewer than three players other than the admin have a ledger (with one, the totals minus the admin's own lines are that player's ledger); the admin panel says that even then, watching the totals while knowing who is online can hint at who did what. Erasing an account deletes its ledger, and the export lists it.
- **A database from before** opens: tests/fixtures/relay/relay_v0_1456.sql is the database the previous code (86eafead9) wrote, dumped to SQL unedited (the settings at 24x and 7 days, a player's progress, the stored v10 world after a meal and ten real minutes); it opens with its settings kept, the fleet unlimited, the ledger table new, and its world restored with the store's stock (93) carried over. The ledger table has never been on a live server, so its new columns (`home`, `adjusted`) are in its CREATE TABLE.
- Tests (each seen red first, its failure text in its comment). Relay: the shipped file's kinds and prices, an unlimited fleet over five game days, a meal is a used line naming its good, a give is a contributed line recorded once, refused gives record nothing, power held to one home's service and kept per day, one player cannot read another's ledger, no reply carries a row number, the totals withheld below three other players, a line keeps no time finer than a game day, gives past the daily cap record nothing, a Creative-mode gift recorded but not counted, a home's gives come back and a short one is corrected once, a rate-limited give answered with its id, ledger and setting survive a restart, the previous code's database, an erased account's ledger is gone; storage: the balance's sign and the even band, own lines, a give once, a flow a day, a home's gives its own, a correction once, the daily cap; on a real relay `the_fleet_ledger_end_to_end` (two gives sent at once, the second answered `rate_limited`; the admin's totals withheld). Native: a give's items in one place at a time, loaves promised to a trade not given, a give from one home never settling into another, an answered give the save lost settled again once (through the relay's own functions, with the correction), a give turned away for coming too soon sent again, held gives one at a time and only to their own server, a meal taken is eaten, one give waits at a time, the headline's words and the even band, a line's game day and date, the panel in words (power note, power's share, no "nobody goes without", Creative named), the ledger from the last visit, a server switch forgetting the old ledger, the admin told why totals are held back, the admin map's entries, the web window's parity and the web ledger's words, held gives and the home id riding the save. Snapshot `fleet_ledger`.
- **Left for later**: contributions do not fill the stocked mode's meal stock (turning goods into meals is the mess hall's job, increment 6); the relay holds no inventories (increment 8), so gives are trusted to the game; a give held for a server the player never joins again stays held (it cannot be taken back safely: that server may have counted it); the native panel is reached through the Avatar page, with no in-world prompt at the store; nothing yet uses the balance (no NPC market, no limits on the red).
- **The fleet's real stock, planned (2026-12-19).** The operator, 2026-12-18: "Then down the road the fleet could end up with real stock numbers so lead could run out, or whatever. Giving players things to focus on. At the very least the fleet always needs resources for producing ammo and gear players lose while on missions." Inventory's fleet column (top-menu-and-game-pages.md section 8) shows ∞ for each kind while the supply is unlimited, with the player's used and given beside it. The later rungs: the relay sends each player's totals per good (lead, steel, rations), not only per kind; then, with the supply set to stocked, the column shows the fleet's real numbers, and the fleet has standing needs: the materials for the ammunition and gear players lose on missions are drawn from its stock as missions run, so lead can run out and the column shows what the fleet is short of, which is what players can bring in. That needs the relay to hold the fleet's stock per good (increment 8's holdings) and missions that spend it.

### Increment 4: getting around at ship scale

What changes:
- the speed check and the correction message (section 5.10);
- transit links with stable ids. This also fixes the teleporter at structures index 3, which is paired with index 5, a ladder (ship_structure.ron:1421-1461);
- "aboard" becomes "inside the ship's bounds" (lib.rs:3424);
- game delivery by zone (relay.rs:28-62);
- an air volume per home (home_spawn.rs:62, survival_env.rs:270-281).

Files:
- `src/relay/handlers/msg_handlers.rs` (3285-3296);
- `src/relay/relay.rs`;
- `src/lib.rs`;
- `src/engine/home_spawn.rs`;
- `src/engine/survival_env.rs`;
- `crates/humanity-ship/src/ship_structure.rs`.

Proof: a relay test for the speed check, and a rig run that sends one oversized jump and sees a correction instead of a freeze.

**Increment 4 as built (2026-10-04), where it differs from the plan above:**
- **The code went into new modules, not ship_structure.rs, msg_handlers.rs or relay.rs** (their line budgets, tests/file_size_ratchet.rs): the shared rules and the wire form of a declared move are `crates/humanity-ship/src/moves.rs`, transit links `crates/humanity-ship/src/transit.rs`, the ship's bounds and air spaces `crates/humanity-ship/src/ship_space.rs`; the relay's speed check is `src/relay/handlers/move_check.rs` and its delivery `src/relay/handlers/game_interest.rs`; the game's half is `src/engine/move_check.rs`. relay.rs gained one message variant (`GameTo`, a game message for some players by key) and one branch of its send loop; msg_handlers.rs swapped the 100 m block for one call.
- **The speed check builds its allowance on the RELAY's clock, not the sender's** (5.10 said "on the sender's own clock"). A game's `timestamp` is whatever that game says it is, and a modified one could claim ten seconds between two updates to move 250 m; the relay's own clock cannot be told anything. Every player has an allowance across the floor and up or down that builds at the fastest a person goes on foot with a margin for uneven arrival, and keeps at most `banked_s` of it (data/ship/shared_world.ron: 25 m/s, a quarter more, 1.5 s, so at most 46.9 m in one update, plus 1 m of slack that forgives one update's rounding and is not handed out again on every update). 25 m/s is not a walking speed: it is the walk times the sprint times the most every speed buff in data/status_effects.csv and the fastest boots can stack to (24.1), and a test (`the_on_foot_limit_covers_the_fastest_legitimate_walk`) fails the day a buff passes it. Updates held up by the network and then delivered together are what the banked seconds are for (`every_honest_walk_is_taken` delivers a whole second of them at one instant).
- **A correction is a message, and the game echoes it.** A move past the allowance is answered privately with `game_position_correction` {position: where the relay holds the player, seq, reason, message}. The game stands the player there (`put_player_at`, the welcome's own, which also leaves a cab and the follow cam), shows the sentence (at most one every 10 s) and from then on sends `correction: <seq>` in every update. Updates still saying an older number were sent before the game applied it and are dropped quietly; after 2 s without one that says the new number, the correction is sent again. A welcome forgives a pending correction, and a fresh spawn starts both counts again.
- **The real fast moves, each checked against what the relay knows** (a game's word alone counts for nothing):
  - spawning (a first join, Respawn, stepping out and back in, the guest's `join_afresh`): a fresh allowance at the relay's own spawn point, which the welcome stands the player at;
  - a reconnect that finds the player still in the world: one move as far as they could have gone since their last accepted update (on foot, with the margin), at most `FAR_FROM_HELD_M` (90 m, now in crates/humanity-ship/src/moves.rs for both sides), the distance the welcome lets a game keep standing where it is;
  - a teleporter (`moved: {by: "link", zone, from, to, from_at, to_at}`, declared by lib.rs's teleporter pads): in a shared zone it must be a link of the relay's own ship file, found by its ids, and the relay uses its own ends; in the player's home, which the relay has no copy of, both ends must stand on their own plot. Only the walk to the entry pad and from the exit pad comes off the allowance;
  - shutting the build editor (`moved: {by: "editor"}`): the build spot must be on the player's own plot and at most 90 m away. The game's own rule (`editor_close_spot`) gained the same own-plot condition, so a Dev's build-mode avatar left in a shared zone it was editing holds the player back with the notice instead of making a jump the relay corrects;
  - driving (`moved: {by: "vehicle", vehicle}` on every update in a cab): that vehicle's own speed from data/vehicles/kits.ron, when faster than on foot (none shipped is: the fastest is 12 m/s);
  - a ladder needed nothing of its own: climbing is 3 m/s, inside the vertical allowance (20 m/s; a fall from the Commons' 8 m ceiling lands at 12.5 m/s), and the "ladder" of this increment's plan was the teleporter's mispaired partner;
  - the follow cam (watching a summoned vehicle drive up) is a camera, not a move: in the shared world the game reports where the body stood when it began and puts the camera back there when it ends (`body_position`). Its first frame behind a vehicle anywhere in the home used to be a jump of any length.
- **Transit links have stable ids, in the data.** Every placed structure has an `id` ("<type_id>-<n>", what the editor gives a new piece) and `pair` names the partner's id. A home saved with list-index pairs still loads: `settle_structures` turns each index into the id of the piece at it, drops a pair naming no piece or a piece of another type, and gives an unpaired pad the one pad of its type that names it. That is what repairs the shipped homestead's mispairing in a home saved before this increment (its west teleporter, index 3, named index 5, the ladder; the east one, index 6, named 3): the ladder pair is dropped and the west pad takes the east one. The shipped file and the repo's own home now carry ids; tests/fixtures/homes/homestead_pairs_by_index.ron is the file as the previous code wrote it. The editor's four removers no longer shift pairs (`remove_structure`).
- **"Delivery by zone" is delivery by VIEW, a distance with a gap, not by room.** The relay's rooms are not lines of sight: the walker in its corridor is seen from the Commons through the open door (the rig judges exactly that), and a room boundary would hide a person across the street. A mover's news (a row in `game_moves`, `game_npc_update`, crew chatter, a join, a leave) goes to the players who have it in view: within `in_view_m` (250), out again past `out_of_view_m` (300). One that comes into a player's view is sent whole (`game_in_view`, its welcome-snapshot entry, then its moves), because nothing about it reached them while it was away and a crew member at work sends no moves; one that goes out is taken off their screen (`game_out_of_view`, the sync's `EntityDespawn`). A welcome lists only the movers in view. Nothing positional goes to a socket that is only chatting any more, which was the bulk of the 45 KB/s per socket. On this ship every place is within 210 m of every other, so everyone aboard sees everyone, and the rig's pictures are unchanged.
- **Aboard is the ship's box** (`ShipStructure::aboard_bounds`: every zone not put away, plot, corridor tube and district, grown by 50 m, `ABOARD_MARGIN_M`), used where lib.rs's station block used the 400 m sphere for boarding and for departure. Before a ship assembles (the legacy layout) the sphere still applies.
- **Each home has its own air**: the HomeAir space is the player's own home design's box, floor to roof (`home_air_volume_m3`: 14,685 m3 for the homestead, where 14,000 m3 stood for every home), and the survival context breathes it only inside the player's own home. The Commons, First Street, the corridors and the other plots are the ship's air (`Whereabouts::InShip`): sealed and breathable at the standard a home starts at, since the ship's life support has no model of its own yet. Until now the home's air was everywhere in the box around every room of the ship, and a guest, whose home is put away a kilometre off, stretched that box over the kilometre.
- **A guest arrives in the open** (not in the plan; increment 3 left it for later). The Commons had no `spawn`, so a guest arrived in its middle, (82, 47.5), inside the walled room block; the first rig run on the merged tree found the guest, walking now, stood against the block's south wall at (81.33, 48.85) for its whole walk to First Street (run 20261004-225607-plots-guest: `guest_respawn_far_from_spawn`, `guest_respawn_stands_where_held` and `guest_reconnect_off_plot` failed), and with the speed check nobody can be teleported out. The Commons' spawn is now (22.5, 47.5) in its own metres, (87.5, 67.5) on the ship, at least 7 m from every wall. **The ship hash changes again**: a game built before this increment is refused by a relay running it, as "a different ship", until both are updated, as in increment 3.
- **The rig WALKS the game** (the showcase `walk_to` verb, at 6 m/s), where it used to move it in 40 m `cam` teleports the 100 m rule let through; `cam` is left for turning in place, nudges of a metre, moves while out of the shared world, and THE OVERSIZED JUMP. The walker (scripts/second-player.js) keeps under 20 m/s (its approach used to cover any distance in 4 s), steps at most 30 m after a pause, logs and applies a correction ("corrected to"), and logs who comes into and goes out of its view.

Tests (each seen red first; the failure texts are in the tests' comments): src/relay/handlers/move_check.rs `every_honest_walk_is_taken`, `an_oversized_jump_is_corrected_never_frozen`, `a_teleporter_is_taken_by_its_ids`, `shutting_the_editor_lands_only_on_your_own_plot`, `a_vehicle_goes_at_its_own_speed`, `a_reconnect_may_move_as_far_as_the_time_away_allows`, `a_world_answers_a_jump_with_where_it_holds_the_player`, `the_relays_links_resolve_by_id`, `an_old_stored_world_loads_under_the_speed_check` (tests/fixtures/relay/ship_world_v10.json, written by the increment 3 code, unedited); game_interest.rs `players_out_of_view_are_not_sent_each_others_moves`, `the_crew_are_in_view_only_near_them`, `on_the_shipped_ship_everyone_aboard_sees_everyone`; features.rs, on a real relay, `an_oversized_jump_is_corrected_and_the_next_move_reaches_the_others` and `game_moves_go_only_to_the_players_who_have_them_in_view` (red with the relay put back to the 100 m rule and to sending everything to everyone); crates/humanity-ship/src/transit.rs `the_west_teleporter_jumps_to_the_east_one`, `a_home_saved_with_index_pairs_loads`, `removing_a_piece_leaves_the_other_pairs_alone`; crates/humanity-ship/src/ship_space.rs `aboard_is_inside_the_ships_bounds`, `each_home_breathes_its_own_air`; crates/humanity-ship/src/moves.rs `the_on_foot_limit_covers_the_fastest_legitimate_walk`, `the_rules_are_read_from_disk_first`, `rules_that_mean_nothing_are_refused`, `a_declared_move_survives_the_wire`; engine/survival_env.rs `the_commons_breathes_the_ships_air_not_the_homes`; engine/home_plot.rs `shutting_the_editor_stands_us_only_on_our_own_plot`; engine/move_check.rs the stamp, the correction's reading and the walk verb; scripts/tests/second-player.test.js the speed cap and the correction; scripts/tests/copresence-judge.test.js judgeJump and judgeHonestMoves on good and broken records. One existing relay test, `the_shared_world_is_the_ship_and_its_quest_ends_at_home`, jumped 76 m between its quest steps and now walks them.

The rig (scripts/verify-copresence.js --plots, scripts/lib/copresence-judge.js `judgeJump`, `judgeHonestMoves`): after the crew look, THE OVERSIZED JUMP. The game stands still where the relay holds it, then the `cam` verb jumps it to the shared zones' place farthest away, more than the relay's allowance for one update (read from data/ship/shared_world.ron). Judged under jump_* ids: `jump_far_enough`, `jump_corrected` (the probe's new `moves`: a correction, "too_fast", standing it where the relay held it), `jump_stands_where_held`, `jump_never_relayed` (nothing near the target reached the walker) and `jump_moves_reach_others` (its next move did). And over the whole run, `moves_game_honest_never_corrected` (the game's corrections, both boots, are exactly the jump's) and `moves_walkers_never_corrected` (no walker logged "corrected to"): every door walk, Respawn and the step out and back taken as the honest moves they are. (As first written this also claimed the build editor and a reconnect; the review below found that both editor closes were moves of 0 m and that the guest's reconnect stood back where it was held, and added the legs that prove the declared jumps.)
- **The rig, as run (2026-10-04, release builds of the ship-homes-4 branch, `check-fresh-exe` PASS):** on the branch before main's v0.1457 commits, `--plots` 74/74 walker-first (the autopilot entry), 74/74 game-first (the menu entry), 23/23 guest (runs 20261004-220948-plots-*), the default rig 22/22 (20261004-222241). On the branch merged with main (v0.1457.1) with the guest's spawn moved: `--plots` 74/74, 74/74 and 23/23 (runs 20261004-232524-plots-*), the default rig 22/22 (20261004-233746). In each pair run the game walked from its door into the Commons (186 and 93 of its moves passed on to the walker at home), then jumped from the crew look (91, 1.7, 58) to the far end of First Street (66, 1.7, 194), 138.3 m against the 47.9 m the relay lets anyone move in one update: the relay corrected it once ("too_fast", correction 1), the game stood back at (91, 1.7, 58), the one position passed on in between was it standing there, and its next move reached the walker. Over each run the relay corrected the game that once and no walker ever (one "Game: corrected" line in each pair run's relay.log, none in the guest's).
- **Seen red** on a release build with the relay's judging put back to the increment 3 rule (refuse past 100 m without a word, take anything else), run 20261004-222932-plots-walker-first: exactly the three jump checks failed, 71/74: `jump_corrected` "no correction reached the game (0 before the jump, 0 after)", `jump_stands_where_held` "the game's camera at (66.00, 1.70, 194.00) is 138.28 m from where the relay holds it (91.00, 1.70, 58.00)", `jump_moves_reach_others` "its next move to (65.00, 1.70, 194.00) never reached the walker (0 update(s) seen after it): frozen". That is the freeze this increment removes. On copies of the green walker-first run re-judged with `--dry-verdict` and one record broken each: the relay passing the jump on fails `jump_never_relayed` and nothing else; one more correction of the game fails `moves_game_honest_never_corrected` alone; a walker's "corrected to" line fails `moves_walkers_never_corrected` alone. The tree was put back and the release exe rebuilt from it after.

**The review of increment 4 (2026-10-04), and what it changed.** Three independent reviews (movement, persistence, the rig) found four medium and thirteen low problems. Each fix was written test first and seen red on the code before it; the failure texts are in the tests' comments.
- **Third person and the orbit camera are cameras around a body standing still** (M1). Third person's WASD moves `tp_target`, which has no collision, no gravity and no figure drawn, and the orbit camera moves only the point it circles, so neither moves the body; but coming back to first person stood the body at the other camera's eye (`Camera::switch_mode`): in the shared world a jump of any length (a 60 m third-person walk corrected and lost, an orbit eye within 47.9 m passed through walls). Coming back now leaves the body where it stood, everywhere (`returning_to_first_person_leaves_the_body_where_it_stood`). Every other caller that switches back stands the player somewhere itself.
- **A space's air reaches over the highest thing built in it** (P2). The home's box stopped at its roof (3 m), so its own elevator, ladder and stairs, which climb a storey, carried a person's eye out of every air space: vacuum. Its air box now reaches the top of its tallest piece plus `HEADROOM_M` (3 m: the eye height and a jump at 1 g, held to the camera's numbers by a test), for every zone; the air's volume stays floor to roof (`ship_space::air_top`, `the_top_of_the_homesteads_own_elevator_breathes_the_homes_air`).
- **A one-way pair stays one-way** (P1). `settle_structures` step 4 paired every unpaired pad with the one naming it, on every load, so "(no pair)" on B never kept while A named it. Step 4 now repairs only a piece whose own saved pair was dropped; the shipped mispairing is still repaired (`a_one_way_pair_stays_one_way`).
- **The repo's own home keeps list-index pairs** (P3, checked first: an older build's `pair: Option<usize>` cannot parse an id, and its loader moves the file aside). data/homes/homestead.ron names its pairs by index again, the repaired pairing (6 and 3), which an older build reads the same way; this build settles them into ids and writes ids on Save (`the_repos_own_home_still_reads_in_an_older_build`). The shipped design is built in, so it keeps ids.
- **The fast moves that are declared are proven end to end** (R1). The rig walks the game onto its home's own west teleporter (judged `tele_*`: arrived at the east pad, 60.6 m off, passed on to the walker, not corrected), and from its build spot walks about 60 m into the ship and shuts the build editor there (`editorjump_*`: stood back at the build spot, passed on, not corrected). Each new check was shown failing on doctored records. The claims of the earlier text that the rig did not prove are gone.
- **The game's books end with the session** (M2, M6). Forgetting the shared world (stepping out, Respawn, a dropped connection, a switch of server, a refusal) forgets where the body stood when a follow cam began, which had stood the player back there after the next welcome, and the newest correction applied, which had made the next server's first corrections look old (`ClientMoves::forget_session`).
- **A declaration never makes a walk fail, and a pad never bounces** (M3). A link's walk is the shorter of the walk through it and the walk straight across. The pads re-arm only once the player has stood on no pad for 1.2 s (`teleport_rearm`): the pad a jump lands on is the entry of the way back, and a plain timer jumped a player standing there back and forth.
- **A reconnect gets the time away or the allowance, never both, and only a reconnect gets it** (M4). The grant now takes the place of the allowance for that move (137.8 m after 3 s away was taken); and a `game_join` that finds the player in the world grants and forgives only when the relay held them for the grace or a new socket took their seat (`JoinKind`): a join repeated on the same socket changes nothing.
- **Declared jumps land where a person can, as often as a person can** (M5). An editor close stands the player on their own plot's floor at standing height, within the up-and-down check; and declared jumps of either kind come at most one a second, two in reserve (data/ship/shared_world.ron `jump_every_s`, `jump_burst`). The relay cannot see an editor open, so "one per editor close" became this rate.
- **Sent in the order of the world they describe** (P4). The relay sends a move, a join, a leave and the crew's news before it lets the world go, so no later move can overtake them; and the game ignores an update about a mover taken out of its view until something brings it back, where a late one used to stand a frozen "Player N".
- **Who used what goes to those who see it** (P5): `game_entity_interacted` went to every socket, chat-only ones included.
- **An updated app with an old ship file is told which file** (P6): the refusal names the data folder's ship file when the server runs the ship built into the app. That read of the built-in copy is in the log (BUG-133). The class: an installed game's data folder is written once and never refreshed by an update; a button to fix it is owed (docs/design/in-app-ops.md).
- **Nobody is told who lives where** (P7, checked first: nothing in the game reads another player's plot; a neighbour's home is drawn from the ship file's plots). Another player's entry in a welcome, `game_in_view`, `game_query_entity` and `game_interact` carries no `home_plot`, and their quest names no plot (`player_told`, [names-in-the-world.md](names-in-the-world.md)).
- **The rig's own checks** (R2 to R7): the on-foot limit's test folds the buffs with the game's own `net_stat_multiplier` (an `add` buff was not counted); the view test measures the farthest two corners aboard (209 m, where it had picked a pair 193.6 m apart); a walk that never arrives fails `walks_all_arrived`, and a turn in place is refused anywhere but where the walk ended (`walks_turns_in_place`); the walker's correction line and the rig's pattern are one (`CORRECTED_RE`); the game's handling of `game_in_view` and `game_out_of_view` has a test; the jump is judged once, with one sentence on screen, measured from where the game says it landed, and over the run the relay must have sent exactly the corrections the game applied (its relay.log, `moves_relay_sent_what_the_game_took`). The follow cam's report has a test.
- **Two problems the first run of the new legs found.** The Respawn walk from p2 to the Commons' far corner had no clear single corner, so the rig's planner went straight at the room block's wall and the walk stopped there (`walks_all_arrived` failed; a low frame rate had sometimes let the game step through the wall, which is how it had passed before): a walk with no clear corner now goes round on a grid that keeps 0.75 m from every wall and stays aboard (`clearPath`). And opening the build editor armed the autosave (the rebuild it asks for as it opens was taken for an edit), so a minute later the run rewrote the checkout's home, ship and machine files, comments dropped, with nothing changed: the opening rebuild no longer counts as an edit (`arms_autosave`, `opening_the_editor_is_not_an_edit`).
- **The rig after the review, as run (2026-10-04, a release build of the branch with every fix and main's v0.1458.0 merged, `check-fresh-exe` PASS):** `--plots` 88/88 walker-first (the autopilot entry), 88/88 game-first (the menu entry), 26/26 guest (runs 20261005-030831-plots-walker-first, 20261005-031522-plots-game-first, 20261005-032153-plots-guest); `--plots --entry menu` 88/88, 88/88 and 26/26 (20261005-032408-plots-walker-first, 20261005-033045-plots-game-first, 20261005-033739-plots-guest); the default rig 22/22 (20261005-034016); `scripts/tests/second-player-relay.test.js` 2/2. In each pair run the game stepped onto its home's west teleporter and stood at the east one, 60.6 m off, where the walker saw it, uncorrected, and came back through the link to its door; then from its build spot it walked 57.6 m (walker-first) or 60.1 m (game-first) into the ship, opened and shut the build editor there and stood back at the build spot, seen by the walker, uncorrected. Over each pair run the relay corrected the game once, for the oversized jump, and the game applied that one; every walk arrived (33 walker-first, 28 game-first, 5 for the guest) and both turns were made where the walk ended. No tracked file changed in the checkout. On copies of the walker-first run with one record broken each, re-judged with `--dry-verdict`: the teleporter's declaration lost (corrected, left at the west pad) fails `tele_arrived`, `tele_relayed` and `tele_never_corrected` (85/88); the editor close's lost fails the three `editorjump_*` checks (85/88); the crew walk stopped 13.3 m short fails `walks_all_arrived` and `walks_turns_in_place` (86/88); a relay.log with one more "Game: corrected" line than the game applied fails `moves_relay_sent_what_the_game_took` (87/88); a second correction notice on screen fails `jump_said_once` (87/88).

**Left for later:**
- the view radii and the speed limits are data only; an admin needs a shell to change them (docs/design/in-app-ops.md, "How fast a person may move aboard");
- a move declared as driving is taken at that vehicle's speed on the game's word that it drives one: vehicles are the player's own, in their home, and the relay has no copy of them (no shipped vehicle is faster than on foot, so today the word changes nothing);
- the relay does not check walls: a modified game may still walk through one at walking speed (collision is the game's), and the default rig's walker still walks straight from p2 through the neighbour's walls to the line in front of its camera;
- a movie clip recorded in the shared world (`engine::movie`) moves the camera along its path and is corrected back each half second: record clips out of the shared world, as the clip maker does;
- scripts/ai-sample-client.js, which already cannot sign in, tours the rooms by jumping to their centres; on this ship it would need walks;
- the ship's shared air has no life-support model of its own (always breathable), and a neighbour's home is breathed as the ship's;
- the guest order (`--order guest`) has no oversized jump of its own; it is judged only on never being corrected;
- no rig leg exercises a reconnect's grant (the guest's reconnect stands back where the relay held it; the relay tests `a_reconnect_may_move_as_far_as_the_time_away_allows` and `joining_again_on_the_same_socket_moves_nobody_further` cover it), nor the follow cam (its report has a unit test);
- the rig reaches the home's west teleporter in one `cam` step under the relay's allowance, because it plans no routes through a home's walled rooms;
- the relay limits how often a declared jump may come, but cannot tell an editor close a person made from one a modified game claims on its own plot.

### More plots along First Street, as built (2026-10-04 and 05)

The operator accepted the recommendation "add plots along First Street (about ten) so more than two people can have homes" on 2026-10-04. With only p1 and p2, the third person to join any server was a guest who could not build (the first-hour audit's B2).

- **Twelve homestead plots, all on the west side of First Street** (data/blueprints/ship_structure.ron; its header says the same). p1 and p2 stand where they stood, because a relay's stored claims (`game_plots`) and a player's remembered plot name plots by id. pN is at (0, 0, 99(N-1)), 55 x 89 m, 10 m past the one before (the gap p1 and p2 already had), with its door corridor to the street at the homestead's door (local z 40), so its door lat is 99(N-1) + 40:

  | Plot | Origin | Door |
  |---|---|---|
  | p1 | (0, 0, 0) | the Commons, lat 40 |
  | p2 | (0, 0, 99) | First Street, lat 139 |
  | p3 | (0, 0, 198) | First Street, lat 238 |
  | p4 | (0, 0, 297) | First Street, lat 337 |
  | p5 | (0, 0, 396) | First Street, lat 436 |
  | p6 | (0, 0, 495) | First Street, lat 535 |
  | p7 | (0, 0, 594) | First Street, lat 634 |
  | p8 | (0, 0, 693) | First Street, lat 733 |
  | p9 | (0, 0, 792) | First Street, lat 832 |
  | p10 | (0, 0, 891) | First Street, lat 931 |
  | p11 | (0, 0, 990) | First Street, lat 1030 |
  | p12 | (0, 0, 1089) | First Street, lat 1129 |
- **Not on the east side.** The plan said "on both sides where that fits", and the east side does not fit: the homestead's door is in its east wall and a plot cannot turn yet (section 2.2), so a home east of the street would face away from it, which `assemble` refuses (`assembly_refuses_what_does_not_fit_and_splits_back_into_its_files` keeps that case, its plot renamed `east` now that p3 is real). Homes on both sides wait for turned or mirrored plots, and every carry of a home's things between plots (machines, animals, plants, built pieces, vehicles, the save's box) would have to turn with them: today they move by translation only.
- **First Street runs z 85 to 1,185** (1,100 m, ending 7 m past p12 as it ended 7 m past p2). The residential district res-1 now covers the plots, their corridors, the street and the Commons: (0, 0, 0) by 100 x 4 x 1,195 m. The Concourse and the Transit Hub, which stood where the street now runs, moved 20 m east (mall-1 to (80, 0, 205), transit-1 to (130, 0, 205)). No street lamps: every zone's lights are charged to each player's own home meter today (`ShipStructure::lighting_watts`), so lamps would bill every home; that wants fixing first. The street is lit through its glass roof, as before.
- **What a 1.2 km ship changes**, each checked:
  - *aboard* is the ship's own box since increment 4, and it grows with the plots: every plot's box and door are aboard, where the old 400 m sphere would have let go of p5 to p12;
  - *each home's air* stands on whichever plot the home is on, and every other plot is the ship's air (`every_plot_is_aboard_and_breathes_its_own_air`, all twelve);
  - *the speed check and transit links* judge an editor close or a home teleporter against the player's own plot box, read from their entity (move_check.rs `own_plot_of`), so they hold on any plot; the ship file's links are by id;
  - *delivery by view*: twelve homesteads cannot all stand within the 250 m view of each other (they cover 58,740 m2, and the largest area whose points are all within 250 m of each other is a circle 250 m across, 49,087 m2), so the view now does the job it was made for: neighbours, 99 m apart, see each other come and go, the Commons and the doors of p1 and p2 see each other, and the far end of the street is out of the Commons' view until someone walks up it. "Everyone aboard sees everyone" is restated as `on_the_shipped_ship_neighbours_see_each_other_and_the_far_end_is_out_of_view`, and data/ship/shared_world.ron says the same;
  - *walking time*: from p12's door to the mess hall is about 1.1 km, 13 minutes at the 1.4 m/s of section 2.5 (about 4 at the game's 5 m/s). Section 2.9's rule, a mess hall within 5 minutes of every home, is not met for the far plots; a second neighbourhood node at the street's south end (with transit, increment 11) is what meets it; *met since increment 6 by the South Commons halfway down the street, without transit (every home within 4.6 minutes of a mess hall, section 2.9);*
  - *room GI* gives the 1.1 km street about 6,400 probes at 2.6 m spacing (a room coarsens alone past 8,192), where the 110 m street had about 6,100 at 1 m: the total budget barely moves.
- **The ship hash changes**, so a game built before this change is refused by a relay running it ("a different ship") until both are updated, as in increments 3 and 4. Plot claims survive (`game_plots` is keyed by the ship's id, not its hash). A remembered plot is not trusted once: the home builds on p1 and the welcome moves it.
- **The built-in copy, and the source stamp.** The ship file is compiled into the exe (embedded_data.rs `SHIP_STRUCTURE_RON`), the copy a relay or game with no data folder uses; `the_shipped_ship_has_twelve_homes_along_first_street` checks it is the same twelve-plot ship. The brief for this work said a compiled-in ship file must be in build.rs `FINGERPRINT_INPUTS`; it stays out, deliberately, because that list is for files compiled in with no disk read on any path, and this one is read from disk first everywhere (scripts/lib/compiled-in.js classifies it data-disk-first, and its one embedded-only read, the P6 comparison, is on FALLBACK_SITES and logs itself, so a rig run that touches it fails `no_builtin_data`). The rigs' throwaway relay has had the tree's data/ mirrored into its folder since 2026-10-03. Stamping the file would make every Dev ship save in a checkout turn the rigs away until a rebuild, the increment 2 review's finding 5 for the home file.
- **Five new accounts an hour from one address.** The relay signs up at most five NEW accounts an hour per address (handlers/sign_ups.rs), read from X-Forwarded-For as nginx writes it, and every connection without the header shares one address, so twelve households joining one test relay are past it. The relay tests give each household its own address (features.rs `bind_socket_from`), and so does the rig (second-player.js `--forwarded-for`, new). The cap is unchanged: on a live server twelve households are twelve addresses. (Since 2026-12-24 the sixth answers a puzzle instead of being refused, up to 100 an hour: flood-defense.md section 3.)
- **The rig** (scripts/verify-copresence.js, scripts/lib/copresence-judge.js):
  - *the guest order fills the ship* (until 2027-01-01: since 2026-12-28 nobody is given a home by joining, so the game is a guest because it has picked none, homes are free, and `guest_others_at_home` took the place of `guest_plots_taken`; the plots each should hold go by the homes' numbers, home 1 first): the plots walker and a second identity take p1 and p2 and stay walking at home, then households (`TestBotPlotsFill<n>`, each from its own address) take the next free plot one after another and step out again, until one is given none; the game comes in after them all, a guest. `guest_plots_taken` checks every plot is held, and the new `guest_told` checks the guest's own sentence (home_plot.rs `GUEST_ARRIVAL`, the first-hour audit's Blocker 1, merged from main the same night) was on screen when it arrived;
  - *the far places stay in view*: every far leg judges what a walker logged the relay passing on, and the relay sends nothing about a player out of a walker's view, so the far place is now the point of the shared floors farthest from where the leg starts that every watching walker still has in view (`farPlaceInView`: within `in_view_m` less 25 m of both ends of the walker's line). On the two-plot ship that was First Street's far corner; now it is about 290 m down the street, still well past the 100 m the rejoin legs need.
- **A dev pin for the hull**: showcase `{"hull":"0"}` hides it as the H key does (engine/ipc.rs `hull_pin`), released with "1" before every other vantage (scripts/lib/showcase-pins.js). The hull's plating covers every plot but the player's own, so the vantage `ship-first-street` hides it to see the twelve homes.
- **Probe rigs dialled the live server** (found on the way): the probe rig's config kept united-humanity.us among its saved servers, and the game dials every saved server in the background whatever the autopilot's empty server says. With this ship differing from the live one, the live relay refused the probe's join and the game read its built-in ship to word the refusal, which the sweep reports as BUILT-IN DATA; the captures also showed the live chat and a privacy prompt. The same night main's lane for rigs that never dial the live server fixed it for every rig (scripts/lib/rig-gameplay.js, merged here before the final runs below); before that merge the captures here were kept offline by clearing that rig's saved servers by hand.

Tests (each seen red first):
- crates/humanity-ship/src/ship_structure.rs `the_shipped_ship_has_twelve_homes_along_first_street` (the layout above, each plot taking the shipped homestead through its own door, the file valid, the built-in copy the same ship). Red on the two-plot file: "the shipped ship has twelve plots, in the order a relay hands them out: [\"p1\", \"p2\"]".
- crates/humanity-ship/src/ship_space.rs `every_plot_is_aboard_and_breathes_its_own_air` (the home on each plot in turn). Red on the two-plot file ("the twelve plots along First Street: 2") and, on the twelve, with `is_aboard` put back to the old 400 m sphere ("p5's corner [55, 3, 485] is aboard").
- src/relay/features.rs, on a real relay: `twelve_households_get_twelve_homes_and_the_thirteenth_is_a_guest` (twelve different plots in the ship's order, each at its own door; the thirteenth home_plot null, in the Commons) and `a_full_ship_of_twelve_gives_homes_back_by_release_and_by_erase` (an admin's release of p7, refused while its holder is in the world, and the erase of p11's holder each give the plot to the next household). Red on the two-plot file: "household 3 of 12 (Plots12H2) was given no plot: a guest, on a ship of 2 plot(s)" (Plots13H2 for the second).
- src/relay/handlers/game_interest.rs `on_the_shipped_ship_neighbours_see_each_other_and_the_far_end_is_out_of_view`. Red on the two-plot file: "the farthest two corners aboard, zone street-1 at [75, 4, 195] and plot p1 at [0, 0, 0], are 209.0 m apart: inside the 300 m it takes to go out of view, so everyone aboard still sees everyone".
- scripts/tests/copresence-judge.test.js: "far places: the farthest shared place every watching walker still has in view" (red with the old rule: "the far place [74,1.7,1184] is 1114.0 m from the walker at [72,1.7,70], past the 225 m it may be") and the `guest_told` cases (red before the check: "a guest told nothing on arriving should fail guest_told; failed: nothing"); src/engine/home_plot.rs `the_rig_knows_the_guest_arrival_sentence` keeps the judge's start of the sentence equal to `GUEST_ARRIVAL` (red with the judge's start changed: "the rig looks for \"This server has no plot free\"").
- scripts/tests/second-player.test.js "--forwarded-for takes an address and only an address" (red before the option existed: "unknown option \"--forwarded-for\" (try --help)").
- The hull pin: src/engine/ipc.rs `the_hull_pin_hides_and_shows_the_hull_and_a_typo_changes_nothing` (red with `hull_pin` answering None: "the vantage's {\"hull\":\"0\"} hides the hull: None") and scripts/tests/showcase-pins.test.js "the hull pin is released" (red before the list had it: "hull resets to 1 (the hull shown again): undefined").
- Existing tests that counted two plots now count the ship's (neighbours, door points, the hull's holes, the Plots panel, whose headless frame is taller so "Add plot" under twelve plots is drawn), tests that used "p9" as a plot the ship lacks use "p99", and the door points fixture (scripts/tests/fixtures/door-points-p1.json) was rewritten by `write_the_rigs_fixture`.

**In the running game (2026-10-05):** `node scripts/verify-copresence.js --plots` passed in all three orders on the release build of this tree with main's first-hour lanes and real-time clock merged: walker-first 88/88, game-first 88/88 and guest 27/27 (evidence .probe-rig/copresence/runs/20261005-122921-plots-*). In the guest order the plots walker and a second identity held p1 and p2, ten households took p3 to p12 and stepped out, the eleventh was given none, and the game came in after them as a guest and was told so (`guest_told`); every far leg went about 290 m down First Street, to (74, 1.7, 290.6), and the oversized jump 234 m. After main moved on to v0.1461.0 (Normal mode by default, rigs pinned to Dev and off the live server, the scripted first ten minutes, death by mode) and was merged again, game-first passed 88/88 and guest 27/27 (runs 20261005-141219-plots-*); walker-first failed 6 of 88 in that run, every failure a walk that ran out of time because the game's frames went from 33 ms to about 350 ms partway through (14 frames in 4.1 s at the pose where the same run had drawn 121 a minute earlier), and alone on a quiet machine it passed 88/88 (run 20261005-145326-plots-walker-first).

The vantage `ship-first-street` (tests/visual/vantages.json), captured with `node scripts/probe-sweep.js --only ship-first-street --exe target/release/HumanityOS.exe --game-only` (panics 0, no built-in data, on the build with v0.1461.0 merged; the picture is .probe-rig/sweeps/20261005-143833/ship-first-street.png in the worktree that built it): from 55 m above the north end, p1 open under its glass roof with its rooms, machines and plants; the Commons beside it to the east, with the corridor from p1's door; First Street leaving the Commons' south end as a long glass-roofed strip; and along its west side the eleven neighbour homesteads, plain opaque roofs with a dark 10 m gap between each and a short corridor bridging each to the street, the nearest four or five distinct and the rest closing up toward the far end, where the street and the row end together 1.2 km away. Three small rare-ore veins stand in the street near its north end (main's B5 nodes). From the street at eye height (the first candidates) a neighbour shows only as its door corridor's mouth, a dark slit at a grazing angle, which is why the vantage looks from above with the hull hidden.

### Increment 5: building only on your own plot

**Build plan (2026-10-05):** [ship-homes-increment-5-plan.md](ship-homes-increment-5-plan.md),
read against the code after increments 1 to 4 and the twelve plots: the contract (Wave 0), the
relay's storage and rank, the client's save seams and Dev mode while joined (Wave 1), the
relay handler and the client's net and engine (Wave 2), the proof rig and permits in the game
(Wave 3). Its four questions were answered with their recommendations, for the operator to
confirm (listed at its end). Wave 0 started 2026-10-05.

What changes:
- the stopped shared-building increment, in plot frames (section 8 below);
- `may_build` and `may_remove` as in section 4;
- the permit certificate, verified in `crates/humanity-protocol/src/pq_crypto.rs`;
- ShipStructureEditing switched off while joined unless the relay grants `can_edit_ship`. That is a column added to the roles table through the ALTER block, with no index before it (BUG-046 rule).

Files: shared-building.md section 8's list, plus:
- `src/config.rs` (158-170);
- `src/relay/storage/mod.rs` (roles, 1229-1245);
- `crates/humanity-protocol/src/pq_crypto.rs`;
- `src/net/dm_pq.rs` (permit building, beside `build_friend_cert`).

Proof: verify-shared-build (shared-building.md section 7), plus a refused build inside the other player's plot.

### Increment 6: the starts as data, the Cabin, the mess hall

**Build plan (2026-10-12):** [ship-homes-increment-6-plan.md](ship-homes-increment-6-plan.md),
read against the code after increment 5b: the contract (Wave 0), seven lanes (Wave 1), the
session and the picker (Wave 2), the rig (Wave 3). Its six questions were decided by the
orchestrator while the operator slept, each as recommended except the furniture download, which
was left to him (its section 8; he can overrule any of them). The answers that close this
document's questions are in section 9.

What changes:
- **NEW data:**
  - `data/homes/starts.ron`, with three rows: design, plot kind, default engagement modes per domain, shared facilities;
  - `data/homes/cabin.ron` (removed), with a single-storey cabin block plot.
- **Zone types:** `mess_hall`, `recreation`, `cabin_block`, `apartment_block` and `street` in data/blueprints/zone_types.ron.
- **The picker.** "Choose where you live" replaces Settings' Home Design (settings.rs:3585-3602), built in native first, then mirrored on the web. `game_join` carries the requested start.
- **The mess hall** serves free, metered crew meals.
- **Saves.** The home is stored per save, not per install. WorldSave gains a plot id and a ship id (crates/humanity-systems/src/persistence.rs:12-49).

Files:
- the data files above;
- `src/gui/pages/settings.rs`;
- `app/web/pages/settings-app.js`;
- `crates/humanity-systems/src/persistence.rs`;
- `src/relay/handlers/msg_handlers.rs`;
- `src/relay/storage/plots.rs`;
- the food system that serves meals.

Proof: the walker joins as a Cabin, and the rig sees it reach the mess hall.

**Increment 6 as built (2026-10-12), where it differs from the plan above.** Wave 0 and Wave 1 shipped in v0.1490.0; Wave 2 (one save per world, and the picker) merged after it, the same day. Wave 3, the rig, is not built yet (the last bullet). The plan's file list was out of date: the web half is web/chat/chat-home.js (there is no settings-app.js for this), and the relay's change lives in game_state.rs, storage/plots.rs and handlers/home_plots.rs, with one line in msg_handlers.rs.
- **The starts are data** (`data/homes/starts.ron`, read by the relay and the game through `crates/humanity-ship/src/starts.rs`, disk first, else the built-in copy `embedded_data::STARTS_RON`). Three rows: Cabin (offered), Apartment (shown, not offered: "Apartments come with the first apartment block, in a later update.") and Homestead (the default). A row holds the design it builds, the plot kind it lives on, its households, how each of food, water, energy and fertilizer is looked after by default (shown in words; nothing simulates by it yet), the ship's shared places it relies on, its kit, its storage at the start, its opening quest, whether the home has its own air, and which of the homestead's world content it carries. The old Family/Solo choice is now the Homestead's two households (data/machines/home.ron, home_solo.ron); the Cabin has one, "Just you" (data/machines/cabin.ron). The homestead's kit moved here verbatim from data/world/player.ron's `starting_items`, which is gone. The plan's "data/homes/cabin.ron, with a single-storey cabin block plot" became a design (next bullet) and a zone of the ship file (the one after).
- **The Cabin** (`data/homes/shipped/cabin.ron` (removed), built into the exe; the player's own copy `data/homes/cabin.ron` (removed)) is one room 3.15 x 2.5 x 2.6 m with its door in the west wall's middle, not the plan's 3.0 x 2.5 m: England's Nationally Described Space Standard measures a single bedroom's 7.5 m2 inside the walls, and the 0.06 m steel shell takes 0.03 m off each side, so the room is 3.09 x 2.44 m, 7.54 m2, inside (the 3.0 m box was 7.17 m2). Its furniture: a single bed (`bed_single`, new, 0.9 x 2.0 m, where E sleeps the night), a nightstand, a wardrobe, a desk, a chair and a wall screen; no power rows and no loops. The single bed and the serving counter are drawn as plain boxes: the furniture models on disk hold only a double bed and no counter, and a download of the CC0 kit's pieces is the operator's call (plan decision 5), so nothing was fetched.
- **The cabin block is a zone, not a parent plot** (plan 3.3). `cabins-1`, "Cabin Block A", stands east of First Street's north end (x 77..80, z 88..136), under a glass roof with no lights of its own (every zone's lights are charged to each player's own meter today), reached by a corridor from the street at z 92. The hall is the zone's own floor, not a volume as the plan drew it: the relay makes every zone and every labelled volume a room and its explore quest asks a player to visit each, and a zone wholly divided into volumes has no floor of its own to visit (`every_room_of_the_ship_has_a_floor_of_its_own`). The zone's one volume is the block's shared washroom (`washroom-1`, behind an interior wall with a door); its fixtures wait, because a toilet, shower or basin would count on the merging household's water budget. Sixteen cabin plots, c1 to c16, kind `cabin`, 3.15 x 3.0 x 2.5 m at x 80.5 and z 88 + 2.5(i - 1), each door a 0.9 x 2.0 m door in a 1.2 m tube into the hall. A cabin's block is the zone its door opens on.
- **The South Commons was built, not cut** (zone `commons-2`, x 77..101, z 770..810, a glass roof; its mess hall `mess-hall-2` with a serving counter, tables and chairs, and a second fleet store in data/food/ship_stores.ron). With it every home is within 4.6 minutes' walk of a mess hall (section 2.9, now a test). The farms' stand-in fills both stores, 36 meals a game day, 18 into each. The Commons gained a recreation room in its south-west corner (volume `recreation`, couches, a rug and a screen), clear of the guest's arrival spot, every crew walk and every corridor mouth. Every new zone and volume is a room of the relay's world, so the explore quest has more places to visit. Zone types `recreation`, `cabin_block`, `apartment_block` and `street` joined `mess_hall`. The ship hash changed, so a game built before this is refused by an updated relay as "a different ship" until both are updated; plan decision 6, BUG-163 part 2, was built as its own lane so an installed data folder follows the game's updates without overwriting a player's edited file (crates/humanity-core/src/storage/refresh.rs; Settings > Data > Data folder).
- **The mess halls' furniture** (`data/machines/ship.ron`, which now has a catalog of every type its rows use, byte-equal to home.ron's where both define one): a serving counter 1.1 m behind each store's spot, four tables with sixteen chairs, the crew's long table east of their meal seats (so their walks never cross it), and the recreation room's and the South Commons' furniture. The three `battery_7` wires to the Commons moved to home.ron, and machines.rs `split_for_save` keeps a wire with the household when either end is a household row, so a cabin merges ship.ron with nothing dangling.
- **The relay** (src/relay/handlers/game_state.rs, src/relay/storage/plots.rs, src/relay/handlers/home_plots.rs). `game_join` may carry `start` (a start id; anything else, or none, asks for the default). A join naming this ship claimed among the plots of that start's kind until 2026-12-28; now it only arrives at the plot already held, whatever kind it asks for, and a choice claims (`Storage::claim_plot(world, owner, all, free_order)`). The welcome's `home_plot` names its `start`; a guest's welcome carries `home_full` (the start asked for, when none of its kind was free) and `home_free` (every offered start with its count of free plots). `game_home_request` is answered with `game_home`: the asker's own plot here (`plot: {id, kind, start}`, or null) and every start with its free count. `game_choose_home {start}` claims a plot of that kind only while the asker holds none, else it is refused as `holds_one`, `full`, `not_offered`, `again` (within 200 ms of the last ask, or a storage error) or `no_ship`, each with its sentence in `message`. A choice takes the game world's write lock, as a join's claim does, and is refused the way a join would be for an account erased here or someone banned from the game world (`game_join_denied`). Every answer goes to the asker alone and names only their own plot and counts. Log lines name the kind or the refusal, never a key or a plot. Nothing new is stored: a choice is the existing `game_plots` claim. Two sentences read differently from the plan: Full says "No cabin is free on this ship right now. You can have a homestead instead." (the plan: "... are free."), and HoldsOne names the plot's kind, "You already have a home on this ship: a cabin, c2."
- **One save per world** (src/engine/save_slot.rs, src/save_load.rs, crates/humanity-systems/src/persistence.rs). Your own home is `saves/offline_home.json`; each server you play on keeps a save for you on this computer at `saves/servers/<first 16 hex digits of the BLAKE3 hash of the server's address>-<first 16 hex digits of your public key>.json`, so no file name holds an address (the save itself records the address, in `server`). Which save is live follows the pairing the picker made (`save_slot::wanted`), never a moment's step out of the shared world (Dev travel, fly mode). A server's save is made FRESH from the start chosen there (`save_slot::fresh_save`): the start's kit and opening, the default credits, a fresh body, a new mining drone with no standing order, the asteroid belt (moved from lib.rs into data/asteroids/belt.ron), the start's storage, and no skills, own home, crops, vehicles or builds. Only the character's name, look and outfit come from the world you were in, and they cross again at every entry (the operator's rule of 2026-10-04, question 6). `WorldSave` replaced `design` with `start` and gained `household`, `server`, `ship_place` (ship id, ship hash, plot) and `ship_meals`; a save from before loads as a homestead for a family with no place (the fixture is a save the v0.1484.0 exe wrote, tests/fixtures/saves/offline_home_v1484.json, not the plan's v1487). AppConfig lost `home_variant`, `home_plots` and `RememberedPlot`: the household and the plot are the save's. An install whose Settings said Solo comes back as a family once. "Start every session from the default home" applies to your own home only; a server's save always keeps its progress. The picker's load, a snapshot restore and the swap share `save_load::apply_onto_running_world`, lifted out of lib.rs, and a server save's snapshots sit in backups/saves/ with every other save's.
- **The swap.** Every frame after `home_plot::follow_server`, `save_slot::follow` writes the live save and takes up the one the pairing wants (reading it, or making it fresh), and the join waits for `save_slot::slot_ready`, so a switch of server never joins with the previous server's start. When the server's answer says this identity already holds a home there (one kept on another computer), the fresh save there takes that start and plot. A swap that cannot read or write a save stays in the live one, says so once and tries again after 30 s; a server save this version cannot read is set aside beside itself (`<name>.unreadable-<ms>.json`) and a fresh one made.
- **The home a save builds** (`save_slot::home_for`): the save's start on the save's plot when its `ship_place` was taken on this same ship (a changed ship hash is not trusted) and that plot takes the start's kind, else the ship's first plot of that kind (`ShipStructure::default_plot_of_kind`). On a server the design is the SHIPPED one (`HomeDesign::built_in`), never data/homes/<kind>.ron, which an offline Dev edit can change, so a home on a server is the one the server and every neighbour draw; a snapshot restore of a server save rebuilds the shipped design too (own_home.rs `reapply_saved_home`). The join carries `start` (`home_plot::add_join_fields`). A welcome naming a plot of another kind builds that kind's home on it and keeps the plot: the game no longer gives a plot up over a kind mismatch. A plot a welcome moves the home to is written into the live save at once. A cabin breathes the ship's air (`own_air: false`; ship_space.rs `air_spaces_for`) and spawns none of the homestead's herd, wild spawns, decoration plants, showcase garden planting or hologram (`home_content`; world_load.rs `refresh_home_content`).
- **A guest is told which homes are free** (home_plot.rs `guest_arrival`, its first words unchanged because the rig reads them): "This server has no home plot free for you: no cabin is free on its ship, so you are a guest for now. You cannot build, and the ship's shared places are open to you. Homesteads are free: choose one on this server's card in Characters (Play)." A home chosen while standing in the world as a guest steps out and joins again, so the next welcome gives the plot (the relay hands out plots only at a join).
- **An erased account's server save is set aside**, never deleted, when the app is told its account on that server was erased (gui/connections.rs `account_erased_on_server`, persistence/live_save.rs `set_aside_erased`): renamed beside itself to `<name>.erased-<yyyy-mm-dd>.json`, so signing up there again starts fresh. docs/reference/retention_and_deletion_semantics.md says what that leaves on the device.
- **The mess hall serves** (src/engine/mess_hall.rs, crates/humanity-systems/src/ship_meals.rs, src/gui/pages/hud.rs). E at a serving counter opens its card with Take a meal and Fill your bottles. In a server's world the counter asks the nearest fleet store in reach (`game_interact take_meal`, shared with Inventory > The fleet as `fleet_ledger::take_meal_at_nearest`): the server counts the meal on the fleet ledger and the game eats it; while joined the counter never serves a meal of its own. Away from a server it serves the ship's stores on this computer, one a meal time on the game clock (`meal_interval_hours` from ship_stores.ron, the meal good from data/ship/fleet_ledger.ron), counted in the save's `ship_meals`, the meal eaten through the Eat button's path so the food system and the Cabin's opening both hear it. Meals any time, one a meal time (plan decision 4). Fill your bottles fills every empty water vessel carried, online and offline, and counts the litres on the same meter. Away from a server, Inventory > The fleet says "On this computer the ship's stores have fed you 3 meals and 1.5 L of water." A store coming into view (`game_in_view`) joins the game's list of stores, which the South Commons needed.
- **Choose where you live** (src/gui/pages/where_you_live.rs, one widget). Settings > Gameplay "Where you live" replaced Home Design: "In this world you live in a Homestead (a family of three).", the household sub-choice for the live save (it never touches AppConfig), and where to go to live somewhere else. The Home page shows the same line, and its homestead section (design, loops, what one home cannot close) only for a household file with loops, so a Cabin's page has none. In Characters (Play) (src/gui/pages/showroom.rs) the new-home row is "A new home", and the connected server's card asks the server where you live there (once each time the picker opens) and shows your home there, or the choice with each start's free count and Choose, and the note "On a server you start fresh: only your name and look come with you. Your home there is kept on this computer." Every start's name and sentence comes from starts.ron or the server's answer, and no word on the choice says tier, rank, level or berth (a test). The website's chat has the same window, "Where you live" in the command palette (web/chat/chat-home.js), every word from the relay's answer; a relay from before this that never answers is reported after ten seconds.
- **The new-home row offers the choice only while your own home has no save yet.** There is one save for your own home, so once it exists a new character moves into it and the row says so (`NEW_HOME_TAKEN`); the plan's "Enter makes the offline save with that start" holds only for a first home on a computer. Settings > Gameplay therefore says only what is true (fixed after v0.1491.0, `where_you_live.rs` `ELSEWHERE`): "Your own home on this computer stays the one you have. To live somewhere else, choose a home on a server's card in Characters (Play). Moving house comes in a later update."
- **The Cabin's opening, "Settling In"** (gone with the cabin on 2026-12-18; it was `gs_first_steps_cabin` in data/quests/getting_started.ron): check your vitals, walk to the mess hall, take a meal, visit the recreation room, head home to your cabin door. The mess hall and the recreation room are destinations of a new kind, `NearestVolume(zone_type)` (data/entities/destinations.ron, crates/humanity-systems/src/quests/mod.rs): the ship's labelled volume of that type nearest the player's own front door (nearest where they stand, for a guest), measured as the crow flies. A place is the volume's whole floor plus a 1 m margin, not the plan's 4 m circle round its middle: the mess hall is a 30 x 8 m strip with its counter at one end, 13 m from the middle. The Quests page never offers another start's opening (`starts::opening_quests`).
- **The dev IPC** (src/engine/ipc.rs) has the verbs the rig will drive, `{"choose_start":"cabin"}`, `{"pairing":"home"}` or `{"pairing":"server"}`, `{"meal":"1"}` and `{"water":"1"}`, and a `home_session` block in the remote-players recorder (which save, its start, household and place, the home built, the backpack, skills, credits, quests, look, meals, the server's answer and both saves).
- **The in-game proof passes: `just verify-starts`, 18/18 (2026-10-12, Wave 3, on v0.1491.0's game code).** One game and one scripted walker on a throwaway relay (scripts/verify-copresence.js `--starts`, judged by scripts/lib/starts-judge.js against the tree's data read at run time): the game chose a Cabin on the server and was given c2, arrived fresh (the cabin kit, none of its home's things), walked through the hall, First Street and the Commons to the counter, ate (food 80 to 100, the ledger one meal used), was refused a second meal ("Your next meal is in 480 game minutes."), filled two bottles, went home to its homestead on p1 untouched and came back to c2 ("stay"); the walker joined as a Cabin on c1 and ate too. **Seen red on a real build:** with `save_slot::follow` returning at once, the same run fails 6/18, `fresh_on_server` (the live save stayed "offline" with the homestead's backpack on the server) and `cabin_plot` among them. Its first green attempt failed 3/18 on the rig's own pattern: a walker that asks for a start prints "(asked for a cabin)" in its in-world line (now one shared pattern, second-player.js `IN_WORLD_RE`). What ran on the merged lane 2A: the lib tests (4,295), `just verify-relay` (2,766) and `just rig-tests` (745). A later `--plots` run went right and was failed by its own judge (26/27, `guest_plots_taken`): the guest leg's households ask for no start and are given homesteads, so the game came in a guest with the cabins free, and the judge counted every plot. The rig now reads the default start's plot kind from starts.ron and counts only plots of that kind (scripts/verify-copresence.js, scripts/lib/copresence-judge.js). The rigs also delete a sandbox's server saves at each run's start, and a rig with no relay of its own pins `last_world` to "home:", so its boots stay the fresh default home.

Tests (each seen red against its named break first; the failure text is in each test's comment):
- the contract: starts.rs `the_starts_are_data_and_none_is_called_a_tier`, `the_built_in_starts_are_the_file`, `an_unknown_or_unoffered_start_is_the_default`, `the_wire_reads_as_written`; ship_structure.rs `a_cabin_is_seven_and_a_half_square_metres`; persistence.rs `a_save_from_before_this_increment_loads_as_a_homestead_with_no_place`, `server_saves_are_one_file_per_server_and_identity`; machines.rs `the_household_file_comes_from_the_start`;
- the ship: ship_structure.rs `the_shipped_ship_has_a_cabin_block_beside_first_street`, `every_home_reaches_a_mess_hall_in_time` (its name since 2026-12-23); starts.rs `each_offered_start_has_plots_and_its_places_aboard`; machines.rs `no_household_overrides_a_type_the_ship_places` (until minimum-home rung 1, 2026-12-12, `a_type_two_machine_files_define_is_defined_the_same`), `a_household_wire_to_a_ship_row_stays_with_the_household`, `every_fleet_store_has_its_serving_counter`; ship_world.rs `every_crew_walk_is_clear_of_the_ships_furniture`, `every_room_of_the_ship_has_a_floor_of_its_own`; neighbours.rs `a_cabin_neighbour_is_drawn_with_its_door`;
- the relay: plots.rs `a_held_plot_is_kept_whatever_kind_is_asked`, `free_counts_count_only_plots_nobody_holds`; game_state.rs `a_join_asking_for_a_cabin_gets_a_cabin_and_an_unknown_start_the_default`, `a_full_kind_makes_a_guest_and_says_what_is_free`; home_plots.rs `choosing_a_home_claims_one_only_when_you_hold_none`, `the_answer_names_only_the_askers_own_home`; on a real relay (features.rs) `a_cabin_and_a_homestead_on_one_ship`, `a_guest_chooses_a_free_cabin_and_the_next_welcome_gives_it`; the walker's options in scripts/tests/second-player.test.js;
- the saves: save_slot_tests.rs `a_fresh_server_save_carries_only_the_look`, `the_slot_follows_the_pairing_not_a_step_out`; save_load_slot_tests.rs `a_server_save_applies`, `a_fresh_save_resets_every_machines_level`, `the_active_save_path_follows_the_slot`, `a_restore_reloads_the_active_slot`, `the_asteroid_belt_is_data_and_the_same_as_before`, `the_ship_meals_meter_round_trips`; save_slot_home_tests.rs `a_server_home_is_the_shipped_design_never_the_disk_file`, `a_cabin_save_builds_a_cabin_on_its_plot_and_a_homestead_save_a_homestead`, `switching_servers_swaps_saves_before_the_join`, `the_look_crosses_at_every_entry`, `a_home_chosen_as_a_guest_joins_again_to_take_it`; home_plot.rs `a_welcome_of_another_kind_builds_that_kinds_home_and_keeps_the_plot`, `the_join_names_the_saves_start`, `the_plot_is_remembered_in_the_save`, `a_guest_is_told_which_homes_are_free`; connections.rs `an_erased_account_sets_its_server_save_aside`; title.rs `a_relaunch_on_a_server_pairing_loads_that_servers_save`; world_load_tests.rs `a_cabin_home_spawns_none_of_the_homesteads_world`; ship_space.rs `a_cabin_breathes_the_ships_air`;
- the mess hall: ship_meals_tests.rs `the_counter_serves_a_meal_offline_once_a_meal_time`; mess_hall_tests.rs `in_the_shared_world_the_counter_asks_the_server`, `filling_bottles_at_the_counter`, `only_a_serving_counter_offers_a_meal`; fleet_tests.rs `a_store_coming_into_view_is_listed`; hud.rs `the_counter_card_in_words`;
- the choice: where_you_live_tests.rs `where_you_live_in_words`, `the_household_choice_is_the_saves`, `no_tier_word_on_the_choice`; showroom_tests.rs `the_new_home_row_offers_the_starts_from_data`, `a_server_card_shows_where_you_live_or_the_choice`, `the_pickers_hint_says_each_server_keeps_its_own_save`; ipc.rs `the_verbs_parse`, `the_probe_reports_the_home_session`; scripts/tests/chat-home.test.js (ten tests on the website's window, built to starts.rs's wire); the snapshots tests/snapshots/where_you_live.png, gameplay_settings.png, homes.png, picker_new_home.png and picker_where_you_live.png, each rendered and looked at;
- the opening: engine/crossing_tests/quests_opening.rs `the_cabin_opening_walks_on_this_data`, `the_mess_hall_is_the_nearest_one`; quests/mod.rs `a_shared_place_aboard_is_its_whole_floor`.

Left for later:
- moving house, with its cooldown (question 3 below): a home is chosen once per server, and an admin's release (Server Settings > Homes) frees one for someone who wants another kind;
- a second home of your own on one computer, so the new-home row can offer the choice after the first (Settings says so meanwhile);
- a server-held character: a home on a server lives on the computer that played it, so two computers give one person two separate characters there until the server holds inventories (increment 8), and a modified app could still bring things in (plan decision 3, accepted and said on the server card); characters-and-servers.md's closed realm is the real fix;
- the washroom's fixtures, laundry and workshops, and a meal timetable (hot meals at set times come with cooking and the block's rota, increment 10);
- a fleet ledger line for water drawn at the counter, and turning goods given to the fleet into meals for the stocked mode;
- the single bed's and the counter's models (a download only the operator can approve);
- Apartment plots and an apartment design (increment 10); the other kinds of section 1.2b as each gets a design and plots.

### A household's figures count only its own machines (2026-11-21)

The operator, asked "Should a household's figures count only its own machines? I recommend yes, with the ship's machines shown as the ship's.": "Yes". Increment 1a moved the Commons' machines into data/machines/ship.ron but left the family home powering three of them and counting the Commons garden in its loops ("a later increment"); this is that increment.

- **Whose a machine is** is data: a row in a ship zone of a layout that links the ship's file is the ship's, every other row the household's (`crates/humanity-ship/src/machines/owner.rs`, `MachineHome::owner_of`), the rule `split_for_save` already sends rows back to their files by.
- **A household's figures** (its food, the power, water and data meters, each loop's live line, the Energy gauge, the grow-light meter, the buildability report and its power circuit) count only its own machines. The family home now grows about 4,890 kcal a day of its 6,600 (74%; the Commons garden's 1,110 was counted as its own, 91%) and draws 21.8 kWh a day Station-supplied (24.0 before).
- **The ship's machines are the ship's**: `ship_share` counts them (75 rows, about 1,110 kcal a day for everyone aboard, 2.1 kWh a day), shown above the Home page's loops and under the Construction page's meters. The live sim meters their power under the ship's own line (`ship_power::SHIP_MACHINES`); a fleet-level view of them is left for later (below).
- **Power**: the ship's machines are on the ship's own bus in either Ship life support mode (an island of only the ship's machines is tapped as the ship's), never on a household's battery; the family home's three wires to the Commons are gone. A household may still wire one of its own machines to a ship row; that wire and its island stay the household's.
- **Every household draws the ship's pods**: home_solo.ron links ship.ron like the rest (its composter and wall screen are its own smaller types, `composter_small` and `wall_screen_small`, so the ship's same-named machines keep the ship's definitions), and the death screen's "its pod is not drawn" note is gone.
- **One definition for a shared type** (decided in the review, 2026-11-21): a type the ship's file defines and a household's file uses too (the tent humidifier and the tent CO2 fan of the Commons' rack) is ONE definition in every file that merges the ship's rows (since minimum-home rung 1, 2026-12-12, the one catalog's, which no household may override: `no_household_overrides_a_type_the_ship_places`), its `average_watts` the draw measured in the family home's tents (20.4 W a humidifier, `the_shipped_homes_hold_their_air_and_return_their_water`). The one-person home's tents draw less (17.0 W measured), and its meter charges each tent's real draw once it has run a game day (`machines::day_energy`), so the shared estimate shows only on a new game's first day. No per-household variant of a shared type.
- **The loop words' measured figures**: the family home's Water and Air loops quote the life-support measurement, which reads only the home zone's machines (the Commons' rack, fish tank and towers were never in it); they were re-measured on the household's own machines on 2026-11-21 and moved only a little, with other changes to the home (docs/design/ship-life-support.md section 10; data/machines/home.ron names each figure's source).

Left for later:

- **A fleet-level view of the ship's machines** (decided in the review, 2026-11-21): how many there are, the food they grow and what they draw for everyone aboard, summed across the ship, belongs on the fleet ledger page (Inventory > The fleet, `src/gui/pages/fleet_ledger.rs`), beside what each player used and contributed. Until then each household's Home page and Construction page show the ship's share apart from its own figures.

### Increment 7: stacked homes and decks

**As built (2026-10-20 and 21, v0.1534.0 and v0.1537.0).** Built to its own plan,
[ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md) (a dated record), in lanes on
2026-10-20 and follow-ups on 2026-10-21; the homestead's upper floor is the first stacked home, as
built in [ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md). Where each item below
lives now: collision by height (`crates/humanity-ship/src/wall_collision.rs`, "BY HEIGHT"); the
floor found by height across storeys (`src/engine/footing.rs`, "STOREYS"; the `src/lib.rs` lines
cited below predate the frame split); elevators by their stops, keyed by zone id and piece id
(`crates/humanity-ship/src/lifts.rs`); where a person may stand on a storey
(`crates/humanity-ship/src/standing.rs`); the build editor one storey at a time
(`crates/humanity-ship/src/storey_edits.rs`, `src/engine/editor_storeys.rs`). The list below is
the plan as written.

This is the gate for any multi-storey Cabin block or apartment above the ground floor.

What changes:
- collision per storey (crates/humanity-ship/src/wall_collision.rs:1-11, 130-134);
- footing chosen by height (src/lib.rs:3697-3706, now `src/engine/footing.rs`);
- lifts that climb more than one storey (data/blueprints/structure_types.ron:28-46);
- teleport jumps that set y.

### Increment 8: holdings and lockers

*(No trade escrow since 2026-12-24: there is no trading in the game, [ship-stores.md](ship-stores.md). A gift moves the
same way, out of one holding and into the other.)*

What changes:
- the `holdings` table;
- `game_deposit` and `game_withdraw`;
- giving moves a thing out of one person's holding and into the other's, in one step the server does;
- the mess hall's `stock:<zone>`;

Files:
- NEW `src/relay/storage/holdings.rs`;
- `src/relay/handlers/msg_handlers.rs`.

### Increment 9: shipments, version 1

What changes:
- the `shipments` table;
- the lines data file;
- the once-a-second sweep;
- courier robots;
- parcel lockers at the mess hall;
- the arrival-time view.

Simplified mode comes first. Player-carried goods need increment 4.

Files:
- NEW `src/relay/storage/shipments.rs`;
- `src/relay/mod.rs` (645-677);
- `src/relay/handlers/game_state.rs` (the chore cycle);
- NEW `data/transit/lines.ron`;
- `data/ways/kinds.ron` (the speeds of everything that runs);
- the client's locker and arrival-time UI.

### Increments 10 to 14

| Increment | What it is | Notes |
|---|---|---|
| 10 | The Apartment block, its common house, the rota | Cooperative food. Shared utilities need the substation tier (S3), which is not built |
| 11 | Transit | Rideable rail cars on the rail graph (empty today, ship_structure.ron:1744), timetables, spoke lifts, the tube network, full-realism capacity |
| 12 | Hangar departures and seats | Needs increment 4 |
| 13 | Planner readouts | Section 6 |
| 14 | Between motherships | Section 5.9 |

---

## 8. What this changes in docs/design/shared-building.md

That file is untracked and already carries a "SUPERSEDED IN PART (2026-10-03)" header (shared-building.md:3-9).

**What changes:**
1. **The frame.** `frame = "home"` (every home at the same coordinates) is retired.
   - Pieces use `plot:<id>`, with poses relative to the plot, so today's home coordinates stay valid for p1.
   - `zone:<id>` is reserved for shared spaces and needs `can_edit_ship`.
   - `site:<id>` for planets is unchanged.
   - The "Where players meet" options in its section 6 collapse to this one answer.
2. **Co-op trust becomes enforced location.**
   - `may_build` = the builder owns the plot or holds a permit, and the piece's box lies inside it.
   - `may_remove` = the owner, or the permit holder who placed it, or `is_game_admin`.
   - Refunds go to the owner.
   - This was its section 6 "enforced rules" path. Only the location half is decided; materials stay on the client's word until increment 8.
3. **Its status line.**
   - "Where players meet": answered, anywhere aboard, in shared places.
   - "Co-op trust vs enforced rules": answered for location only.
4. **Snapshots per plot.** With homes spread across the ship, a join should send the pieces of plots near the player, not all 2,048 at once. That is the interest management already listed as "later" in its section 9.
5. **Its place in the order:** after increments 1 to 4. It is increment 5.
6. **What survives unchanged:**
   - the Wave 0 contract;
   - the seq and snapshot protocol;
   - `SharedPiece`;
   - save separation;
   - the seven `shared: true` blueprints;
   - the bandwidth budget;
   - the file waves in its section 8, to which increment 5 adds the plot lookup and the permit check.
7. **Its test plan** gains one case: a build inside another player's plot is refused with `not_allowed`.

---

## 9. Open questions for the operator

Each question has a recommendation.

1. **Names, and which kinds the first picker offers.**
   - DECIDED 2026-10-03: the full list of home kinds (section 1.2b), the Homestead as the default start.
   - Still open: whether the first "Choose where you live" offers every kind or some are reached by moving house. Recommend offering all, Homestead highlighted.
   - Recommend "Choose where you live" and "Moving house" as the screen words.
   - Recommend **"plot"** as the one word for a home's place, and renaming the "berth id" in room-purpose-architecture.md:102 to match.
   **DECIDED 2026-10-12 for increment 6, by the orchestrator while the operator slept (ship-homes-increment-6-plan.md section 8, decision 1; he can overrule it):** the first choice offers the kinds that have a design and plots, offline and on servers: the Cabin and the Homestead, the Homestead marked as where most people start ("Homestead (most people start here)"). The Apartment is shown greyed with "Apartments come with the first apartment block, in a later update." The other kinds of section 1.2b appear as rows of data/homes/starts.ron as each gets a design and plots. Onboarding is unchanged: a new player starts in the default Homestead, alone, and the choice is made in Characters (Play) and on a server's card there. Built: "Choose where you live" is the screen's title; "Moving house" is not on screen yet (moving is not built, question 3).
2. **The Cabin's washroom.** Recommend shared per block of 40 or fewer, as real berthing does. The alternative is a private wet room, about 16 m2 in all.
   *Built as recommended in increment 6 (one washroom for Cabin Block A's sixteen cabins, behind a door at the hall's south end; its fixtures are not built). Not separately confirmed by the operator.*
3. **Earned or free?** Recommend free: move any time a home is free, with a cooldown.
   **ANSWERED 2026-10-04 (the operator, recorded in the journal as "Moving homes with a cooldown: yes"; docs/history/journal-archive-2026-10.md).** **For increment 6, decided 2026-10-12 by the orchestrator (the plan's decision 2; he can overrule it): no moving yet.** A player chooses a home once per server (and a first home of their own offline); the relay refuses a second choice (`holds_one`, "Moving to another kind of home comes in a later update."), and an admin's release (Server Settings > Homes) frees a home for someone who wants another kind. Moving house, with its cooldown, arrives with shipments (increment 9), so a move carries your things instead of taking down what the server keeps on your plot.
4. **When a kind of home is full.** Recommend a waiting list, plus blocks an admin opens from premade designs, plus a new deck, drum section or mothership when the ship is truly full. Never a lottery, never invisible copies.
5. **Absent owners.** Recommend never demolishing. Mothball into storage only when the ship is full, someone is waiting, and the owner has been away longer than a Server Settings period.
6. **A server home versus your offline home.** Recommend that a server gives you a fresh home of your chosen start, and your offline home stays offline. An open server may let you bring your design: the layout, not its contents.
   **ANSWERED 2026-10-04 (the operator):** a server's home is fresh. "I don't want people cheating in MMO servers by loading homes fully kitted out and cheated inventory." Arriving through the mothership's gateway, "only their appearance is kept. Any upgrades, cybernetics, genetic modifications, etc. would be removed upon entering the server world so they're fresh." (docs/history/journal-archive-2026-10.md). **Built in increment 6:** each server keeps its own save for you on this computer, made fresh from the start you choose there; only your name, look and outfit come along, and the home there is the shipped design, not your own (section 7, increment 6 as built). Bringing your design to an open server is not built.
7. **Trust inside a home.** Recommend owner plus permit holders, as in section 4. The relay checks and charges materials once holdings exist, and Blocked item 5 stays open on materials until then.
8. **Block shared areas.** Recommend not editable at first, garden planting open to residents, and a resident vote later.
9. **Mode and Rank.** Recommend ratifying `can_edit_ship` as a rank the relay grants. Local Dev mode in a shared world would no longer edit the ship.
10. **Teleporters.** Recommend never for goods. For people: Dev or rank only now, and perhaps later between transit hubs at an energy cost.
11. **The clock, and free meals.**
    - Recommend that people and goods move in real seconds whatever the world clock speed, while growing runs on the game clock. This joins the open 1x versus 72x question: at 72x a 20-minute rail trip spans a game day.
    - Recommend a free, metered basic crew meal for everyone, matching the reactor decision.
    **ANSWERED 2026-10-04 (late evening, the operator), the clock:** "For normal mode, especially for my MMO server, let's have everything be real time, not the 72x. That way anyone joining isn't dealing with accelerated death. We'll wait until we have everything actually working before we accelerate everything for fast mode." So the shared world's clock defaults to 1x (the morning's 72x default, v0.1452.0, is reversed; the admin control stays), the solo game's default was already 1x, and an accelerated "fast mode" waits until the game works end to end. People and goods already move in real seconds, so nothing in transit changes.
    **ANSWERED the same evening, more plots:** the operator accepted the recommendation to add plots along First Street (about ten), so more than two people can have homes on the ship.
12. **Do NPC residents eat from the same stores?** DECIDED 2026-10-04 (the operator): yes, NPCs eat from the same food stores as players, and NPC homesteads should mostly provide for themselves. Built in increment 3 (the ship's food stores, data/food/ship_stores.ron; "mostly" is `npc_homestead_self_provided: 0.8`). Still open: how to balance NPC homesteads' contribution to the fleet against human players'. It is the named placeholder `npc_homestead_fleet_meals_per_day: 0.0` in that file, and no NPC lives on a homestead yet, so it changes nothing until he sets it.
    **ANSWERED 2026-10-04 (the operator), and a change to the stores:** "We'll keep it to 0 for now. Once we get the player stuff sorted we'll worry about NPCs for the market. For the sake of simplicity during early development we'll say the fleet has unlimited of everything and just track what they player uses and contributes. That way they can be in the red or black so they can gauge what they're actually using/contributing." So: the NPC homestead contribution stays 0; NPC economics wait until the player side is sorted. During early development the fleet's stores are UNLIMITED (they never run out, so nobody misses a meal), and each player has a ledger of what they used from the fleet and what they contributed to it, with a balance in the red or in the black that they can see in the app. The stocked behaviour built in increment 3 (a store that can run empty) stays in the code as the realistic mode behind a server setting, off by default, per the dual-mode rule.
13. **Two civic tiers.** Recommend yes: a neighbourhood node with a common house or mess hall, and the district Concourse.
14. **The planning numbers.** Recommend 5 minutes' walk from every home to a mess hall, 15 minutes to every daily need, and a minimum distance from homes to industry. That distance is his number to set; this document has no source for one. *2026-11-06: the distance became a computed noise rule (mothership-master-plan.md section 3.13).*
15. **Hangar or home bay.** Recommend the home bay keeps ground vehicles and drones, and spacecraft live in the shared hangar.
16. **Goods between relays.** Recommend off by default, switched on per pinned peer by the server admin.
17. **Retire the Pioneer** from the relay and move the crew into the shared places (increment 3). Recommend yes. Built in increment 3 (2026-10-04): the relay no longer reads data/ships/starter_fleet.ron.
18. **Children.** Recommend offering "Cabin + simplified mode" as a suggested pair at the picker, while keeping them two separate settings.
19. **When does an idle plot go back?** Today a plot is kept until an admin releases it (Server Settings > Homes) or the player's home does not fit it; nothing releases one by time, so on a busy relay the ship fills with the plots of people who left. This is a policy only the operator can set, and it meets question 5 (absent owners): recommend releasing only after a Server Settings period of absence, only when someone is waiting for a plot, and telling the returning player plainly that their plot went back (their home itself lives in their own save, not on the relay, so nothing of it is lost).
   **ANSWERED 2026-12-24 (the operator):** "Each home must be tied to a user key. If the key doesn't respond on the chat server within a month the home slot is freed if/when the server(s) is full." One home a key was already so (`game_plots`, UNIQUE on world and owner). The rest is in `src/relay/handlers/homes_away.rs` (when) and `src/relay/storage/homes_away.rs` (what is kept):
   1. Nobody loses a home while any is free, of whatever kind. Only when somebody without one asks (a join of the shared world, or a choice in "Where you live") and no home of any kind on offer is free does the server look for homes of the kind they ask for whose key has been away for more than 30 days, and it frees the one away longest: exactly one for each person who asks. The counts of free homes that people are shown then count these too, since they can be had by asking.
   2. "Responds" is any signed sign-in to this server: the game, the app's chat, or chat on the website or a phone. Whoever stays connected is here all the while, and nobody who stands in the shared world loses a home. A day on which the server did not run counts for nobody, as nobody could sign in.
   3. The day of the last sign-in is kept with the plot, in a column of its own (`game_plots.last_here_day`): the day only, never sent to anyone else or shown, and gone with the plot when the account is erased. The person's own export of their account has it. `server_members.last_seen` is not read for it: whoever hides their presence has it cleared, so they would seem to be away for ever. A home from before the column counts from the day the server first starts with it.
   4. The pieces built on a plot are packed when it goes this way, whoever built them (`world_pieces.packed_for`): they stand in no view, and are put back when the person returns and gets a home of that kind. An admin's release and an erased account take them down for good, as before. Each stands from the new plot's corner as it stood from the old one's, and turned with the home when one of the two is on an odd row (`crates/humanity-ship/src/half_turn.rs`). A piece that does not fit there (its blueprint is gone, it would reach past the plot, or something stands there) stays packed, and is tried again each time the person joins.
   5. Whoever comes back can pick the next home that can be had (until 2026-12-28 the join gave it to them), or have a bunk, and is told in one plain sentence that says what happened and that their things are safe: in the game's notices and in "Where you live", in the app and on the website. Once they have a home it is said once; until then every time they join. The rule stands in one line where people choose a home.
   6. The 30 is `away_days` in `data/server/homes.ron`, with its field in Server Settings, "Homes on the ship", in the app and on the website (the registry's `homes.status` and `homes.set`). 0 keeps every home for good.
   7. Each server judges for itself. It neither asks nor tells other servers when a key was last there.
   8. **A plot that leaves the ship** (a new ship file has a park or a street where a home stood, as the ring of 64 cross paths has where six homes were, 2026-12-24) goes the same way, however lately its holder was here (`left_the_ship`): their pieces are packed until they pick another home, and a sentence says that the ship was rebuilt. The home itself and all that is in it were never the server's: they are in the person's own save and come along.
   9. **The list of homes begins at the first town hall, and a home can be held for one person** (2026-12-24, the operator: "I want to be the first home in the list closest to the town hall."). Homes are given out by how far their middle is from the first town hall's, the nearest first (`ShipPlots::nearest_first`), so number 1 is 2 Street 18, `r0-33-0`. EACH RING COUNTS ITS OWN, 1 to 16,005, so there is one of every number on each ring (the Orchestrator, for the numbers players want); a number said without a ring is the first ring's, and the second ring's reads "ring 2, home 69". Every home has its number whether it is free, lived in or not open yet, so opening more of the ship changes none: from the ring's first town hall outward, straight across the floor to the whole square metre (`home_cells::numbered`, `RingMap::numbers`; the website counts the same in web/shared/home-map.js, held by scripts/tests/fixtures/home-map.json). The map of homes shows it and finds a home by it; one that is not to be had is shown all the same, with the free home of the nearest number beside it. In the world it stands on a small board by each front walk, with the address under it ("1", "2 Street 18"; built 2026-12-25, not seen in the game yet: `data/ship/house_sign.ron` has its size, its words and the shapes of its letters, `crates/humanity-ship/src/house_sign.rs` and `src/engine/house_signs.rs` draw the ones within 60 m, at most 0.05 ms of graphics time a frame, nothing networked. On a ship rebuilt after its numbers were written down the boards count for themselves until the page Your home has asked the server for its map). A server's owner holds a home by its number or its address, for a person by their name there, their key or their `did:hum:` id: `held` in `data/server/homes.ron`, or Server Settings, "Homes held for somebody", in the app and on the website (the registry's `homes.hold`). It is the first that person is given, before homes are open too; nobody else gets it by joining, choosing or moving; on the map it reads as taken to everybody else, and to them the page says that it is held for them, with a button that shows it; and it stays theirs however long they are away. Whoever lives there when it is named keeps it until they move, and a person who has another home moves with the button on the map of homes. The file ships with none, and no log line names a person, because who lives where is nobody else's business. A home nobody can live in yet can be promised the same way.
   10. **Home numbers kept aside, for the operator to give** (2026-12-24: homes given as gifts and prizes by number, 69 or 420; never sold). `aside` in `data/server/homes.ron`, or Server Settings, "Home numbers kept aside" (`homes.aside`), lists numbers that go to nobody by a join, a choice or a move, on any ring, until the owner holds one for somebody or takes it off the list. The box takes a whole list at once, "69, 420, 1000-1009". On the map of homes one reads "Kept for a prize". A number of a home that is not open yet may be on the list for the day it opens. The file ships with none: the list is each server's own. `never` beside it lists the numbers nobody is given at all: home 1488 of each ring is the hens'.
   11. **The numbers are written down on opening day** (2026-12-24, the Orchestrator: "write the order down once, on opening day, and read it from then on"). A number is worked out from the ship's layout, and before the opening the layout may still change (the operator, 2026-12-24: "We don't care about rearranging homes"); the pages and Server Settings say so. The first time a server finds its homes open it writes the order into its database (`homes_away.rs` `numbers_stay`, `server_state`'s `home_numbers`) and reads it from then on: a home keeps its number whatever is rebuilt, one that is gone leaves its number to nobody, and one added since has the next at the end (`RingMap::write_down`). The map is told of them only on a ship that would count them otherwise.
20. **When do homes open?** Checked against the code 2026-12-28: joining gives nobody a home, open or not (the operator: "We'll have people go through the in-game sign-up process to claim their first home"); whoever has none is a guest at the map in Town 1's square and picks one on that map, on Home or under "Where you live", and turning homes on turns the map on too (`homes.set`). ANSWERED 2026-12-24 (the operator, through the Orchestrator): every home counts as unclaimed except the operator's own, and nobody can choose one until Flood Day, the day people are invited. Built as a setting of the server, `open` in `data/server/homes.ron` and in Server Settings, "Homes on the ship"; a new server starts with it off.
   1. While homes are not open the server gives nobody one, on any way there is: joining the shared world, choosing one in "Where you live", picking one on the map or moving house (`homes_away.rs` `homes_for` and `refusal`, which every way asks). Nobody who is away loses theirs for somebody else either.
   2. Whoever has a home keeps it, so turning the switch off later puts nobody out. The homes given out before Flood Day go by an action of the owner's, "Let every home go" (All actions, `homes.start_over`): every one but the one lived in by the person it is held for, with what was built on each kept for whoever lived there, and the homes are counted anew. It is refused while homes are open.
   3. Whoever joins is a guest, is told that homes are not open yet (never that every one is taken), and can take a bunk in the barracks.
   4. `map` beside it says whether the map of homes is shown, in the app and on the website (`GET /api/ship/homes` answers 404 while it is not). It starts off, until the new ship is there. With the map shown and homes not open, people can look and pick nothing.
   5. **A hold wins over homes that are not open** (the Orchestrator, 2026-12-24: "whoever holds a home may take it or move into it at any time, everybody else is refused"). They get it by joining, by choosing or by moving, and they see the map before the others do, because it is where one moves. `homes_away_tests.rs` `a_hold_wins_while_homes_are_not_open` holds the four cases.
   6. **What somebody brand new meets while they are closed** (2026-12-27; the operator: "Our main focus is getting the mmo test
      without home claiming up and running"). They arrive on the square of the first town, on or round the map in its floor
      (section 10.4; the operator, the same day: "Let's have people spawn randomly at the town square at the map of the ring. Town 1."),
      each at a random free spot of their own, looking at the map: the server picks it (`crates/humanity-ship/src/arrivals.rs`, the
      place and the distances in `data/ship/newcomers.ron`), so hundreds coming at once stand apart, 2.5 m while the square has room
      for it, then 1.5 m, then 1 m. The town's own people step aside for them. The map shows the ring, its towns and "You are here"
      to everybody, and while `map` is off says of no home that it is free or somebody's. Nothing speaks of a home they do not have: what a home
      says on its own (beds in flower, the feeder, a drone back) has a channel of its own (`humanity_systems::notices::HOME`),
      waits for the server's answer on the way in and is never said to a guest; the power and battery lines go with it; and
      Home, Your home and Settings say that homes on this server are not open yet. They are given the quest "Around the Ship"
      (since 2027-01-02 every new character's opening, in a world of their own as well: `opening` in `data/homes/starts.ron`): the square's mirror,
      a hello, a free meal at the mall's food hall, the garden on the town hall's roof, the tram, a home to look at, the way shown on the floor. Quests done at home (`needs_home`) wait, off the HUD. A guest who
      dies still wakes at General Services, all at the one pod there. The check: `just verify-newcomers`.
   7. **Homes may still be reset** (2026-12-28). A second switch beside it, `may_reset` in `data/server/homes.ron`, on as
      shipped: while it is on, the app and the website say above "Live here" that homes may be reset later and what is kept,
      the map in the square says it under a free home, and so do "Where you live" and the words after somebody moved
      in. It resets nothing by itself; the owner turns it off once homes are there to stay.
   8. **The server's owner can have a home while they are closed, with one button** (2026-12-31; the operator: "I don't technically have a home in the
      MMO so I can't visit my home."). `src/relay/handlers/owner_home.rs`: the answer to "where do I live?" names a home to the owner and nobody else
      (`own_home`): the one held for them, or the nearest to the first town hall that is free, held for nobody and not kept aside. `game_own_home`
      holds it for them and gives it to them; `game_give_home_back` undoes both and packs what was built there for their next home. The buttons:
      Characters (the server's card), Your home, and the website's Where you live. They say first which home it is and that homes stay closed for
      everybody else. Tests: `owner_home_tests.rs`, `the_servers_owner_takes_a_home_and_gives_it_back`, chat-home.test.js.

---

## 10. Every plot a home, and the floor map (plan, 2026-12-23)

The operator, 2026-12-23: "Let's make every plot assignable." And: "In the town square let's add a map on the floor
like a mural. Something stylistically beautiful. Incorporating fractals if possible. It can be a simple 2D surface like
a giant marble chessboard in a park or something. However if you could make it more fancy, space like. Make use of the
particle effects. Then each player once per minute change where they're located by walking over to the appropriate spot
on the map carpet thing and holding F for 3 seconds. Make sure to show the RGB charging wheel widget so people know
something is happening and display the text." The same evening, of the people on it: "I was just thinking players could
show up as little stars on the map in town center.. A little 20 sided sphere like 5cm diameter (or whatever is
appropriate for the scale of the map and the amount of players) that looks like an actual sun. Every player could be
randomized at the start for color and other visual star properties." And: "Yeah, people can be anonymous by default."

He chooses the map's look from drawings before the map is built. More homes come first: he is preparing a post that
invites people to the server, and with twelve homes the thirteenth person is a guest.

### 10.1 What there is today

- The steel ship's grid has 18,432 plots a ring: 256 round it by 72 rows along it. 16,005 of them are homes; the rest
  are eight town centres, parks, commons, tram stops, ramps, lifts, the pasture and three rows kept free for a race track, a sea and
  a stream. Two rings make 32,010 homes.
- 3,003 can be lived in since 2026-12-25: every home's plot in the 48 columns nearest to Main Street on the first ring (`data/ship/homes.ron`'s
  `columns`; twelve homes until 2026-12-23, listed by hand as `p1` to `p12`, then those beside Main Street). The others are drawn as copies nobody can own
  (`plot_copies.rs`).
- The relay hands out the first free one (`claim_plot`, `src/relay/storage/plots.rs`). Nobody can choose which, and
  nobody can move. The app can already move a home with its machines, pieces, vehicles and berth when the relay's
  welcome names another plot (`WelcomeHome::Move`, `src/engine/home_plot.rs`). A move by hand uses the same code.

### 10.2 What stands in the way, and the answer to each

**1. The ids are a list, `p1` to `p12`.** A plot is a cell of the ship's grid, and since 2026-12-23 its id says which: `r0-32-0` is ring 0,
row 32, the first column past Main Street (`home_cells.rs` `PlotKey`). A person reads its address, worked out from the same three numbers: "1
Street 17". Streets are numbered 1 to 37 from the ring's glass end. House numbers go up outward from
Main Street, odd on one side of the street and even on the other: 1, 5, 9 on one side of Main Street, 3, 7, 11 on the other, up to 504
at the ring's far side. **They never move** (2026-12-24, before anybody is invited): the id's last number counts how far out the home lies,
the two sides taking turns, so a ring with more columns keeps every name it had. (For a day it counted right round the ring, and the home
across Main Street from number 1 was number 503.) Nothing lists the homes: the plan
answers "is this a home?" and "where does it stand?" for any cell, for the app, the relay and the website alike. The
old ids go outright (the names rule).

**2. The floor is curved.** The game's world is flat, with up the same everywhere. 55 m further round the ring, up has turned by
1.4 degrees, and a quarter of the way round a house would stand on the wall.
- *The answer* (the ship generator's, [ship-generator.md](ship-generator.md) section 11): the floor laid flat. Ship metres run
  along the ship and round its floor, every plot is level on one plane, and only the picture is curved. The first
  plan here, a frame for each column with everything moved from one to the next at the line between two plots, is not
  built.
- The floor is written (ship-generator.md 11.3, F1 and F2), and 48 columns are open. How many more is for the game's own measurements to say.

**3. Odd rows face the other way.** Their street is on their far side.
- *The answer:* the same home turned half round about the middle of its plot, its pod, lift and trunks with it. Every box
  stays a box, words and models stay the
  right way round, and one design serves both. A mirror would turn left-hand doors and words over. Written 2026-12-23
  (ship-generator.md 11.3, F5), the far copies and the car's berth with it.

**4. Only homes near you can stand with their rooms.** The dozen nearest to where you are stand whole
(`data/ship/homes.ron`, `stand`) and change as you walk, and the rest stay copies (ship-generator.md 11.3, F3). How many the frame
affords is still to be measured.

**5. The relay tries the free plots one by one.** It reads once which plots are held and takes the first free home in the
plan's own order, the middle of the ring first. The table `game_plots` stays as it is: one holder
to a plot, one plot to a person.

**6. A home far from the middle is a long walk from a mess hall.** Section 2.9's five minutes stood for a household with no
kitchen of its own, and every home aboard has one. Of the 56 homes of rung 1 the furthest is about twelve minutes from
one of the Commons. The rule keeps its five minutes for a home without a kitchen, and the walk of the others is
measured by the same test. Every seventh cell round the ring is to be a commons, so the walk shortens again with the curved
floor.

### 10.3 Moving house

Built 2026-12-23 as rung 2: `src/relay/handlers/home_plots.rs` (`move_house`), `src/engine/home_address.rs`,
`crates/humanity-ship/src/home_cells.rs` (`RingMap`). Checked against the code the same day.

- The app sends `game_move_home` with the address. The relay checks, in one step: the
  address is a home of their kind, nobody holds it, and their last move was a minute ago or more. That time is
  `assigned_at`, which the table has already, so the limit is the server's and outlives a restart. A refusal says which
  of these it was and, for the minute, how many seconds are left. Somebody with no home here, a guest on a ship that was
  full, gets the plot they name as their first home.
- The home goes with everything in it: machines, beds and what grows in them, storage, built pieces, vehicles, the car in
  the berth. The old plot is free at once and shows the ship's standard house again. The pieces the relay holds for the
  plot move in the same step of its table as the home. A household permit names its plot, so your app gives each one
  that is still running again for the new address, to the same end date. Across the street, where homes stand turned half
  round, the pieces turn with the home.
- You, inside the house when it moves, are put on the street at its old door. A friend inside can walk out.
- The map is the ring in one letter a plot: a home that is free, taken or not open yet, a park, stairs, a ramp, a shaft,
  another place everybody shares. An ask that names its ring (`"ring": 0`) is answered with it, and the page's map, the
  website's and the one on the square's floor are drawn from it.
- Which homes are lived in is told to everyone anew once a minute, all changes together (`homes.shown_every_s`).
  Someone still in their minute is told only to wait, never whether the home they ask for is taken.
- You stay where you are when your home moves. The map then says how to get there. On your own ship, offline, the same
  function moves the home with no server and no wait.
- Two people choose the same plot at once: one gets it, the other is told that it has just been taken.

**From outside the game** (the operator, 2026-12-23: "we have to limit people in the server running around but, we could still
add an interface to the website"). Built 2026-12-24.

- `GET /api/ship/homes?ring=0` gives anybody, without a key, the same map, how many homes and bunks are free and taken, how
  many people wait and how much each grew in the last seven days (`new_7_days`). It is made once a minute and sent from
  memory. Nothing in it is of any person. A ring the ship has not, or a server with no ship: 404.
- Picking a home there is the same signed `game_move_home` over the same connection as in the game: once a minute, one home
  for each identity. New identities from one address are limited already ([sign-ups](../../src/relay/handlers/sign_ups.rs)).
- A home picked outside is kept by the one rule for every home (the operator, 2026-12-24): "Each home must be tied to a user
  key. If the key doesn't respond on the chat server within a month the home slot is freed if/when the server(s) is full."
  Any sign-in counts, in Chat or the game, and nothing is freed while a home is empty (question 19,
  `src/relay/handlers/homes_away.rs`). Asking for a bunk or a place on the list frees one the same way, so somebody who
  waits is told that a home is free.

**A place for everybody** (the operator, 2026-12-23: "we could have a barracks. Then we could have the emergency transport list
of people that need a new server for a mothership so they can have a home, even a barracks"). Nobody is told "full".

- A home while one is free; else a bunk in the barracks (`game_take_bunk`); else a number on the emergency transport list
  (`game_transport_list`), in the order they asked. The server refuses a bunk while a home is free and the list while a bunk
  is, so the length of the list says what the ship is really short of. Leaving the list is never refused.
- One place for each person: picking a home gives the bunk or the number back in the same step.
- How many bunks there are is the ship's: the barracks that stand, times the bunks in one (`data/ship/barracks.ron`). None
  stand yet, so after the last home comes the list.
- When a home comes free it goes to whoever picks it first; the page tells everyone who is waiting that one is free. When a new
  mothership opens, the people on the list are asked first, in their order, and choose for themselves (not built: there is
  one ship).
- The tables are `game_waiting` and `game_homes_by_day`, the totals of each day (`src/relay/storage/plots.rs`).

**Before Flood Day nobody chooses** (the operator, 2026-12-24). Flood Day is the day people are invited. Until then one setting of the
server refuses every claim and every move, and its answers say `open: false`. The map on Your home, in the app and on the website, can be
looked at, and in place of its offers stands the hens' sign: "Sorry, not yet! Homes open on Flood Day. Until then the hens are
checking every single one for comfy spots." A page that is told nothing takes it for closed, so a home is never offered by mistake.
A person's own world, played alone, has no such day: every home there is theirs to move to at once. The
sign's words are `flood_day.*` in `data/i18n/en.json`, and its hens and their meadow are files in `data/gui/pictures/`.

### 10.4 The floor map

**The look, picked by the operator (2026-12-23).** Of four drawings he chose the one with streets whose houses you can see: "I
really like the this one but, the floor is circle instead of a square like the map should be for the drum floor. We want to include
the whole drum." So the map is a rectangle of the whole drum, laid flat, in that look: a dark glassy ground with a slow violet mist
under it, every plot with its house and garden, free homes faint, taken ones amber, yours pink, parks green, tram stops blue,
commons red, lifts and ramps grey, the streets and the frame gold.

**Where, and how big.** In the town square, 34 by 55 m, at square x 12.5 to 31.6 and z 2.9 to 52.1: 19.1 by 49.3 m, beside the
tram's stair. Both rings lie side by side at 1 to 296, the same both ways, so every home has its true shape, 11.5 by 18.6 cm. Main
Street lies across it a quarter of the way along, so that both town centres stand on it whole. The six planters and the lamp
posts that stand there move to the square's edges ("Looks like we have to remove trees").

**One in each town centre.** Eight town centres stand evenly round a ring (home-grid.md section 11.2), each with the same map.
Under each are the hangar for visitors and the barracks, for whoever has no home yet.

**Choosing.** A foot covers several homes, so a person points at one rather than standing on it. Stand near the place and look
at the plot: it lights up with its street and number, and with whether it is free. Hold F for three seconds. The ring that cycles
through the colours fills round the plot and in the middle of the screen, with the words "Hold F to move your home to 21 Street 18"
and the seconds left. Let go and nothing happens. On a taken plot the words say that it is taken, and no ring starts.
On a server whose homes are not open yet (`open` in `data/server/homes.ron`) every home is shown and none can be chosen:
the words say when homes open, and the key does nothing.

**Finding one address among thousands** is the page Your home's work: it searches by street and number, and draws the same map
without the suns, so that a person can choose there while the square is full of walkers. An earlier plan opened one
neighbourhood on the floor with E; with every house drawn on the one map there is nothing left to open.

**The people on it are suns.** Each player aboard is a small sun of 5 cm, a ball of twenty sides, floating over the map.
- It is a real kind of star. Its surface temperature gives its colour, from red dwarf to blue giant, and it has spots, a
  corona and a slow turn of its own. The kinds, how often each is dealt and their sizes are rows of a data file. One is
  dealt at random when a character is made and saved with them, and they may change it later.
- It carries no name unless its owner has switched their name on, and anyone can hide their star. The server sends no
  hidden star at all, not even that there is one.
- *Where it floats.* Never over a home, and not where the person stands: a star that came to rest on one plot every
  evening would say who lives there. It floats over the smallest part of the ship round them that holds at least 50
  homes people can have, at a place in it dealt anew each time. All stars move together, once a minute.
- Built for 500 at once: one draw for all of them.

**F is also the swing.** `attack_swing` is F in `data/keybinds.toml`. A place can have keys of its own: a group in the same
file, `[floor_map]`, with `choose_home = ["F"]`. While you stand on the map its keys win, the swing is not sent, and the
screen shows the key. Off the map F is the swing again. The check that one key does one thing then runs for each group.

**If holding a key is hard.** Settings has "Press once instead of holding" (built 2026-12-23 for every hold on
the app's and the website's pages): one press starts the three seconds, a second press stops them. The map's hold
obeys it too.

**One place for the job.** The floor map and the map on the page Your home (`src/gui/pages/home_map.rs`, the website's twin
`web/shared/home-map.js`) are drawn from the same `RingMap` and leave the plot asked for in the same place
(`HomesArea::move_house`, done by `src/engine/home_address.rs`). The page adds finding by address, for anyone who cannot or
would rather not walk to the square.

**Who sees what.**
- The map shows which plots are taken, never by whom. A name stands on a plot only where its owner has switched on "Show my
  name at my home", a choice of its own, apart from the one for the name on their star.
- The plot that lights up under your eyes is drawn for you alone, and nobody is sent that you are holding F.
- A dot that changed while someone stood on it would give them away. So other people's maps change once a minute, all
  dots together. On a quiet server a watcher could still guess, and the page's way of moving shows nothing at all.

**The light and the cost** (the Visual effects session's measurements, 2026-12-23, RTX 4070 at 2560 x 1387):
- The mist is a picture that repeats, 512 dots a side, read twice at two sizes that slide over each other:
  1.4 MB of the card's memory with its smaller copies. Those swirls are metres wide, so round your feet a third read of
  swirls as wide as a few homes joins them, and the mist there is `mist_near` times as strong (2026-12-24), always under
  the lines of the homes and never over them.
- The homes are one small picture, a dot a plot: two dots change when somebody moves. The lines of a house, its beds and its trees
  are worked out for each dot of the screen, sharp at your feet and calm from afar.
- The dust, the filling ring and the small burst of light at your new plot: under 0.01 ms each. The map has one lamp or none, at
  about 0.1 ms.
- Budget: 0.3 ms a frame standing on the map. On the network: one list of taken plots when you come near (18,432 bits,
  2.3 KB), then the changes once a minute.
- No more than two flashes a second for the whole screen, one with Reduce motion on. With it on, the dust and stars stand still, and the ring fills in three steps with the seconds in words.

**The stone** (the 3D models session's advice, 2026-12-23): honed, not polished, roughness 0.4 to 0.5 in the data. The depth comes from the
drawing, dark stone with thin inlaid metal and lights for the homes. A polished floor would mirror the lamps over the
homes, and its reflections cost 0.5 to 1 ms.

**After dark** the map dims with the daylight, from what it is at noon to 40 nits for its brightest line (`after_dark_nits`), and comes
back with the morning. The lines painted on the streets glow at 16 nits and the square's screens at about 80. Until 2026-12-25 it
shone as at noon all evening, a white hole beside the lamps (`shines` in `src/renderer/floor_map.rs`).

**What a person can change in Notepad:** the look, the colours, the size, the stone, the hold's seconds and the server's minute, in
`data/ship/floor_map.ron`. The words are in `data/i18n/en.json`.

### 10.5 The rungs, each checked before the next

| Rung | What it gives | How it is checked |
|---|---|---|
| 1. Both sides of Main Street | Cells and addresses in place of `p1` to `p12`; every even row's plot beside Main Street a home: 30 on this side and 26 across it, 56 in all. Only the near ones stand with their rooms; the rest are copies, which stand on the curved deck and so up to 0.76 m lower than their level street until the curved floor's first rung | Each address there and back again for every plot of both rings; the app, the relay and the website agree; milliseconds a frame against today; a walk to the furthest home |
| 2. Moving house | `game_move_home`, the minute held by the relay, the ring's map for every page that shows it | Two apps and one relay: a move, a plot taken by both at once, too soon, a restart in between, nothing lost from the home |
| 3. The floor map | The whole drum on the first town centre's square, its trees and lamp posts at the edges; the hold, the keys, the press-once setting, the suns; plots not open yet are shown dim, with why | Seen by day and night; the cost; F never swings on the map; Reduce motion; a home found and taken by someone who was told nothing |
| 4. Every column (the ship generator's F1 to F4; the claim, the save and the address are this section's) | A home at any cell of an even row, and streets to walk all the way round | A home a quarter of the way round: level floor, water and plants; one save lived in at column 0 and then at column 126; two people in different columns see each other in the right place; a whole lap on foot |
| 5. The odd rows (F5) | Twice as many homes | Every door, lift and stair of a turned home walked; turned twice, its file is the same file |
| 6. The second ring (F6) | 32,010 homes | As rung 4 |

---

## Appendix: stale or conflicting items found while writing this

- **Sources:**
  - docs/design/self-sufficiency.md:82 gives 700 to 1,000 m2 of food land per person with no source; Ecology Action publishes 260 to 316 m2. Settle it in a dated findings document.
  - data/transportation.ron's speeds carry no sources, and the AGV and tube figures exceed real ones (section 5).
  - mothership-superstructure.md:68-86 uses Dunbar layers without a source, and the figure is disputed.
- **Out-of-date docs:**
  - gravity-and-movement.md's travel table: 1x columns added beside the 72x figures (2026-10-04).
  - ROADMAP.md:336-338 and mothership-superstructure.md still list "one editor or two" as waiting on the operator. He answered it on 2026-09-15 and 2026-09-19.
- **Code comments:** trading.rs:1-3 says items are "locked in DB"; the relay holds none.
- **Data:**
  - Clone slot 0 of `res-1` overlaps the Commons and its corridor today (computed from ship_structure.ron:1653-1658, 1749-1757, 2656-2665).
  - The home's teleporter at structures index 3 is paired with index 5, which is a ladder (ship_structure.ron:1421-1461). Links will need stable ids.
- **Uncommitted edits:**
  - The edit to PRIORITIES' "Waiting on the operator" list drops "co-op trust or enforced rules". His words settle only where a player builds.
  - PRIORITIES Day 4 (docs/PRIORITIES.md:88-108) and journal entry 108 were uncommitted working-tree edits when read.
- **Not researched:**
  - a sourced handling time per freight transfer;
  - washroom and corridor ratios for cabin blocks;
  - mess hall seats per resident;
  - a walking speed for children;
  - travel times between motherships, which wait on fleet geometry.
# The player's home

**Since 2026-12-18** (ship generator goal 3, on the operator's "Yes, delete them"): the home is the one-person homestead on one 21 x 34 m cell of the
generated colony module's first ring ([home-grid.md](home-grid.md), [minimum-home.md](minimum-home.md)).
The 55 x 89 m homestead this page designs is deleted with its starts, so what follows is the
2026-09-19 design and its later passes as they were.

**Checked against the code 2026-12-11:** where the home lives ("The footprint"): its own design
file, `data/homes/homestead.ron`, 55 x 89 x 6 m, not a zone of `ship_structure.ron`. The "Files this
touches" table records the 2026-09-19 pass as it was. **Again 2026-12-19:** the bedroom's screen
wall names `_your_home` where it named `_ship_status` (`data/machines/home.ron` and `home_solo.ron`,
the cell id `<id_prefix>_<page>` from `crates/humanity-ship/src/machines/screen_walls.rs`).

Written 2026-09-19, from the operator's brief: "feel free to redesign the whole
initial player home to better utilize the full space we have. You can base it on
the fibonacci sequence or you can figure out something better. When we make a
great player home then we can mirror that to all the NPC homes so they're
aesthetically pleasing should the player enter one for whatever reason."

His verdict on what was there before: "we have a kinda crappy player home that's
poorly designed arranged as we've just been using the giant empty room as a tech
demo area."

The wider decisions this sits under are in [the-mothership.md](the-mothership.md):
the ship is premade authored content, the player's acre is the only thing they
modify, and a home has to be DATA so premade designs can become a library that
players contribute to.

Seeing and running this home without the 3D world (its crops, animals, tanks, power, air,
storage and machines on a phone or on the desktop's Your home page, from the same state the world
runs on) is planned in [companion-play.md](companion-play.md).

## The footprint, and what was wrong with it

The player's home is its own design file, `data/homes/homestead.ron` (the shipped
default is `data/homes/shipped/homestead.ron`, built into the exe), which the game
places at the player's plot as zone `home` ([home-and-ship-structure.md](home-and-ship-structure.md)):
a box **55 m by 89 m by 6 m** in two 3 m storeys, with a ground floor of 4,895 square
metres, which is 1.21 acres. That is already the operator's "1 acre or whatever it
is for that specific ship design", so the shell was never the problem. (When this
was written, 2026-09-19, the home was one zone in `data/blueprints/ship_structure.ron` (removed)
and the box was 3 m tall; it moved to its own file in ship homes increment 1a,
2026-10-03, and gained its second storey in increment 7, 2026-10-20, see "The plan".)

What was wrong was the inside. Before this pass the acre held 19 interior walls,
all crowded into a 16 by 23 m corner, partitioning about 330 m2. The other **4,565
square metres, 93 percent of the home, was one continuous open hall**, and the
machines standing in it were arranged in straight demo rows: seventeen crafting
stations in three lines on open floor, the whole power and water plant in a grid
with nothing around it, five garden arrays in the middle of nowhere. Six of the
seven in-world screens were on the walls of one 3.5 by 3 m booth, which is the
"corridor of identical monitors" the brief asks to avoid.

The new plan partitions the whole acre. Twenty-three rooms, every one of them
named and functional, and no unclaimed floor left over.

## The plan

**Two storeys since ship homes increment 7 (2026-10-20).** The plan below is
the ground floor. A floor slab at 3.0 m covers the whole acre but the
greenhouse, which rises to the 6 m roof, and three openings (the stairwell, the
elevator shaft and a ladder hatch): over the house's north half it is the upper
floor, everywhere else a lid nobody walks on, the ceiling of the room under it
at 2.75 m. The quiet wing went upstairs and the dining room and a second bedroom
took its ground floor. The full layout, and what was built differently from its
draft, is [homestead-upper-floor.md](homestead-upper-floor.md), section 12 "As
built".

```
        x=0        12   20        34                      55
  z=0   +----------------+-------------------------------+
        |  POWER TERRACE |         VEHICLE BAY           |
        |   20 x 22      |          35 x 22              |
  z=22  +----------------+----------+--------------------+
        |     SERVICE WAY 34 x 8    |  ORCHARD COURT     |
        |                           |     21 x 8         |
  z=30  +------+---------+----------+--------------------+
        |PLANT | FORGE   | WORKSHOP |     THE HOUSE      |
        |12x21 | 8 x 21  |  14 x 21 |      21 x 21       |
  z=51  +------+---------+----------+--------------------+
        | MUSH |                                         |
        | 10x10|          THE GREENHOUSE 45 x 22         |
  z=61  +------+                                         |
        |AQUA  |                                         |
        |10x12 |                                         |
  z=73  +------+----------------------+------------------+
        |     THE FIELDS 40 x 16      |   BARN 15 x 16   |
  z=89  +-----------------------------+------------------+
```

The house, at 441 m2, is 9 percent of the acre. The rest is the work that keeps
it alive, and the ratio is the point: this is a homestead, not a house with a
garden.

Inside the house (x 34..55, z 30..51), entered from the ship's corridor on the
east wall at z 39..41. The ground floor, its rooms 2.75 m to the ceiling:

| Room | Rect (x, z) | Size |
|---|---|---|
| Entry | 52..55, 38..43 | 3 x 5 |
| Hall (the stair up along its north wall, x 36.5..41) | 34..52, 38..43 | 18 x 5 |
| Dining room | 34..42, 30..38 | 8 x 8 |
| Second bedroom | 42..50, 30..38 | 8 x 8 |
| Shower room | 50..55, 30..34 | 5 x 4 |
| Boot room | 50..55, 34..38 | 5 x 4 |
| Pantry | 34..42, 43..46 | 8 x 3 |
| Kitchen | 34..42, 46..51 | 8 x 5 |
| Great room, the screens den at its east end (x 52..55) | 42..55, 43..51 | 13 x 8 |

The upper floor, 3.0 m up, over the house's north half and the workshop's and the
service way's edges, its rooms 3 m to the glass roof:

| Room | Rect (x, z) | Size |
|---|---|---|
| Bedroom | 34..42, 30..38 | 8 x 8 |
| Dressing room | 42..45, 30..38 | 3 x 8 |
| Bathroom | 45..50, 30..34 | 5 x 4 |
| Wet room | 45..50, 34..38 | 5 x 4 |
| Study | 50..55, 30..38 | 5 x 8 |
| Upper hall (the stair arrives at its west end) | 34..55, 38..40.5 | 21 x 2.5 |
| Back corridor | 32..34, 30..40.5 | 2 x 10.5 |
| Lift lobby (the elevator and the ladder arrive here) | 30..34, 26.9..30 | 4 x 3.1 |

## Walking through it

You arrive through the corridor from the Commons and step into the **Entry**, a
3 by 5 m vestibule with a coat rack, a bench shelf and a rug. It is deliberately
the smallest room in the house: you are compressed for two steps before anything
opens up.

Ahead of you, west, the wall opens into the **Hall**. This is not a corridor. It
is 18 m long and 5 m wide, a gallery with two rugs, a bench, bookshelves and a
light strip running its length, and the ground floor's rooms open off it or off
the entry, so you never cross one room to reach another (the shower room aside,
which is reached through a bedroom or the boot room).
Along its north side the **stair** rises west, between the hall's north wall and
a wall of its own, its foot on your right 12.5 m in; past it, at the hall's west
end, a wide sliding door into the dining room, and east of the stair's foot a
door into the second bedroom. On its south side, a door to the pantry and a
4 m cased opening into the great room. At its far west end, a door straight into
the workshop, which is why the work wing does not have to be reached through the
kitchen.

Turn south through that opening and the ceiling stays where it is, 2.75 m under
the floor above, but the room widens:
the **Great room**, 13 by 8 m, with the whole south wall in tempered glass
looking into the greenhouse. Couches face the north wall, where the stream screen
hangs, so the glass is behind you and never glares. The dining table sits at the
west end by the kitchen pass, under its own rug.

**West through a 2.4 m opening is the Kitchen**, a 8 by 5 m galley with the sink,
stove and oven in one run along the outer wall, a work island in the middle, and
its own door into the greenhouse. That door is the single most-used thing in the
house: three steps from a pot to the beds. Behind the kitchen, off the hall, is
the **Pantry**, deliberately the one room with no glazing.

**At the great room's east end, the screens den.** It is the last 3 m of the room,
8 m deep, glazed at the far end like the rest, and since 2026-11-13 there is no wall
between it and the couches ([home-room-program.md](home-room-program.md), section 3:
the den goes with the living room). You sit at the desk against the east wall with
the web screen above it and the garden camera beside it on the same wall (it hung
on the wall opposite until that wall came out), and the greenhouse glows at the end
of the room. Six screens used to be crammed in here; now there are two and a desk
monitor, and the den is a place to sit rather than a display case.

**North of the hall, on the ground floor, the shared rooms.** The **Dining
room**, 8 by 8 m, has the old bedroom's windows and its garden door into the
**Orchard court**, an 8 m deep planted strip between the house and the works,
which exists so that the house does not look at a forge. The **Second bedroom**
beside it is a double of the same size, the one bedroom you reach without the
stair. Beyond it the **Shower room**, the ground floor's WC, reached through the
bedroom or through the **Boot room** off the entry, where coats and boots come
off.

**Up the stair is the quiet half.** The flight arrives at the west end of the
**Upper hall**, a 2.5 m gallery over the ground hall's north half, an oak
balustrade along the stairwell. The **Bedroom**, the old bedroom's 8 by 8 m
exactly over the dining room, has the bed against the west wall, a desk under the
north window, a standing mirror and, since 2026-11-27, a wall of screens with every game page
(the command center, below); its north windows look out over the court's
glass roof. Through the bedroom's east door is the **Dressing room**, a 3 by 8 m
walk-through with three wardrobes, and 3.5 m along the hall the **Wet room**, with
the **Bathroom** through it. That is the classic sequence: bed, clothes, water,
and you can do the whole morning without leaving the floor. At the north-east
corner, off the upper hall, the **Study**: desk, three bookcases, the home server
and the network uplink. West of the stair top, a **Back corridor** on the
workshop's roof leads to the **Lift lobby**, where the elevator from the service
way arrives and a ladder climbs through a hatch, the way up that needs no power.

**West of the house** the hall's back door puts you in the **Workshop**, 14 by
21 m, benches under a screen playing whatever clip you left running. Through a
door, the **Forge**: smelter, forge and kiln in a concrete-walled cell of its own,
because a hot shop should not share air with a loom. Through another, the **Plant
room**: batteries, generator, air recycler, the water train and the cistern, the
only room in the house you can turn off and kill everything else.

**North of all three**, doors into the **Service way**, an 8 m belt with a light
strip and storage racks, which connects to the **Vehicle bay** (drone pad, vehicle
assembler, trading post, train platform, loading dock with stairs and a ramp) and
to the **Power terrace** (the solar array and the wind turbine, placed at the
terrace's south end so the cable run to the batteries is 12 m instead of the 20 m
it used to be).

**South of the house** is the **Greenhouse**, 990 m2 of glass-roofed growing,
the one room that rises the home's full 6 m:
eighteen potato beds, ten oilseed beds, eight grain trays, a 24-tower block, a
potting bench, and a pair of chairs and a table at the east end, because a
greenhouse you cannot sit in is a factory. The planting calendar hangs on the
wall beside the great room's door. West of it, two rooms that need their own
climate: the **Mushroom room**, dark by design, and the **Aquaponics** room with
the fish tanks.

**At the far end**, past a wide opening, the **Fields** and the **Barn** with the
silo. This is the longest walk in the home, roughly 70 m of corridor and room from the front door, and
it is deliberately the thing you visit least. A teleporter pad at each end (the
vehicle bay and the fields) makes the trip instant when you are carrying a
harvest.

## Why these proportions

The operator offered Fibonacci and also said "or you can figure out something
better", and separately that his earlier Fibonacci work was "mostly just me
trying to figure out how to lay things out and scale things. Not like a fixed all
players or ships follow this rule."

So here is the honest case for using it here, and it is a practical one rather
than a mystical one.

**The shell is already a golden rectangle.** 55 and 89 are consecutive Fibonacci
numbers, and 89/55 is 1.618. Whoever sized this allotment chose those numbers.
Given a golden rectangle, the one division the shape offers for free is the
gnomon: take the largest square out and the remainder is another golden
rectangle. That single fact suggested the band structure, and the bands landed on
sizes that were already the right sizes for what goes in them: 22 m is a
generous yard, 21 m is a deep enough house, 22 m of greenhouse is four bed rows
plus aisles, 16 m is enough for four field plots.

**The room sizes tile without offcuts, and that is the real argument.** 3, 5, 8,
13 and 21 metres are all genuinely good room dimensions: 3 m is a shower or a
dressing aisle, 5 m is a bathroom or a study, 8 m is a bedroom or a kitchen,
13 m and 21 m are halls and shops. Because each is the sum of the two below it, a
5 m room and a 3 m room stack exactly against an 8 m room, and an 8 and a 13 make
a 21. Walls line up across the plan and no leftover slivers appear. In the house:
21 = 8 + 3 + 5 + 5 across the north wing, 21 = 8 + 5 + 8 down the depth, and
21 = 8 + 10 + 3 across the south wing, where the great room took the extra metre
off a 13 because a 10 m living room and a 3 m den read better than 13 and 0.

That last sentence is the part worth keeping. **The sequence was used where it
helped and abandoned where it did not.** A layout that reads well to a person
standing in it beats a layout with an elegant derivation, and every room here was
sized by asking what goes in it first.

**One rule decides every door.** Up to 1.2 m it is a hinged leaf that swings;
wider than that it is a pocket door that slides into the wall, 2.4 m tall
instead of 2.1, and its approach distance grows with its width so it is already
open when you reach it. That is why the great room's 4 m opening onto the hall,
the kitchen pass, the greenhouse slider and the vehicle bay's roller all behave
like the openings they are, rather than like a 4 m panel on a hinge.

**Material is doing as much work as proportion.** The wall material ids
(1 steel, 2 concrete, 3 oak, 4 tempered glass, 8 white HDPE) are chosen per wall
rather than per house: the dwelling is oak, the wet cells and the forge are
concrete, the works are steel, the grow rooms are white plastic, and the two
faces that matter for the view, the house's south wall onto the greenhouse and
the screen wall between the vehicle bay and the orchard court, are glass. The
shell roof is glass everywhere, so every room in the home has stars above it.

## The screens, and where each one earns its place

The operator's standard, verbatim: "the player bedroom could have like a standing
mirror like display that also doubles as a touchscreen for changing character
appearance."

So the rule applied here is that a screen goes where a person would already be
standing when they wanted that thing, and a room that does not need one does not
get one. How screens work at all is [in-world-screens.md](in-world-screens.md).

| Screen | Room | Shows | Why there |
|---|---|---|---|
| `wall_screen_1` | Entry | `page:inventory` | Over the bench where you drop your kit. Coming home, the first question is what you are carrying and what is in the house. |
| `wall_screen_2` | Kitchen | `page:tasks` | The household board by the work island. This is where a family's to-do list actually lives. |
| `wall_screen_3` | Great room (screens den) | `camera:camera_post_1` | The watch post, on the east wall beside the reading screen. The camera looks down the greenhouse tower rows. |
| `wall_screen_4` | Great room | `watch:shaostoul` | The television, on the wall the couches face. |
| `wall_screen_5` | Workshop | the demo clip | Over the two main benches. A clip playing while you build is what a workshop screen is for. |
| `wall_screen_6` | Great room (screens den) | `web:united-humanity.us` | The reading screen, above the desk. `verify-screens.js` parks here. |
| `wall_screen_7` | Forge | `page:crafting` | Above the smelter and the forge, where you are standing when you want a recipe. |
| `wall_screen_9` | Hall | `page:quests` | By the front of the hall, on the way out. What is on today. |
| `wall_screen_10` | Greenhouse | `page:calendar` | On the wall beside the great room's garden door. A planting calendar at the greenhouse threshold. |
| `desk_monitor_1` | Study | `page:library` | On the study desk, among the bookcases. |
| `desk_monitor_2` | Great room (screens den) | `page:chat` | On the den's desk. Comms at the comms station. |
| `standing_mirror_1` | Bedroom | `page:profile` | The operator's own example. A 1 by 2 m portrait panel beside the bedroom door. Since 2026-11-21 a real mirror (docs/design/mirrors.md); the Profile page moved to `profile_screen_1` beside it. |
| `profile_screen_1` | Bedroom | `profile` | Added 2026-11-21 when the standing mirror became a real mirror: a wall screen on the east wall south of the mirror, 1.2 m up. |
| `bedroom_inventory`, `_crafting`, `_quests`, `_maps`, `_your_home`, `_homes` | Bedroom, south wall | one page each | The command center (2026-11-27), two rows of three 87-inch screens on the hall-side wall, clear of the door. The fifth showed Ship status until 2026-12-18, when that page folded into Your home. |
| `bedroom_chat`, `_tasks`, `_calendar` | Bedroom, west wall | one page each | One row over the bed. |

**The Bedroom is the command center (operator, 2026-11-21).** Verbatim: "We can treat the
bedroom as the battlestation/command center for one player. So, we can setup multiple TVs to
cover all the game menu pages." So the one-screen-where-you-stand rule above has one deliberate
exception: the Bedroom carries every game page at once, nine screens in two `screen_walls`
entries (data/machines/home.ron and home_solo.ron) plus the Profile screen by the mirror. The
south wall (the hall side) has two rows of three, the west wall one row over the bed; the north
wall keeps its windows and the respawn pod, the east wall its mirror, shelf and dressing room door.
The chair and the coffee table moved back to face the south wall from about 1.9 m, west of the
walk in from the hall door. Which pages, why some
are left out, how far each reads, and what the frame pays for nine live screens:
[in-world-screens.md](in-world-screens.md), section 6. The screens den keeps its own screens.

There is no `wall_screen_8`; the number was skipped rather than shuffling the
others, because `1`, `2` and `6` are named by `scripts/verify-screens.js` and
renaming them would quietly shrink that gate.

**How big each one is, and why that changed (v0.1324).** A wall screen is
1.8 by 1.05 m and a desk monitor 0.9 by 0.54 m, up from 1.2 by 0.7 and 0.6 by
0.36. The operator, looking at the study: "Can we make the TVs larger? The one
in the library is tiny and kinda on the floor. It's hard to read and access."

The pixel size did NOT change with them, and that is the point. A screen draws
its page at one egui point per pixel, so 1280 by 720 on a bigger panel means
bigger text on the wall, not more of it. Raising the resolution instead would
have made the page harder to read, not easier. A wall screen based at 1.2 m now
reaches 2.25 m, still clear of the 3 m ceiling, and its centre lands at 1.72 m,
which is eye height for a standing player.

Part of "tiny and kinda on the floor" was not the screen at all: the study desk
it stands on was being drawn at half size, so a correctly-placed monitor floated
over a doll's-house desk. See the model-scale entry in the known gaps below.

**Rooms deliberately left without a screen:** the bathroom, the wet room, the
dressing room, the pantry, the plant room, the service way, the vehicle bay, the
fields and the barn. The second bedroom has none; the Bedroom's are the command center above. The
temptation with a page registry this large is to hang one of everything on a
wall, and that is exactly the showroom the brief is trying to get away from.

**The mirror does two things.** The panel itself is a screen showing your
profile, and walking up to it and pressing E opens the appearance editor. That
second half was dead code before this pass: `src/lib.rs` matched the room id
against the literal strings `"wetroom"` and `"bedroom"`, but room ids in the live
home come from the zone that covers them (`room-bedroom`, `room-wetroom`), so
neither ever matched and there was no way to reach the look editor from inside
the world at all. It now reads the room's **actions**, which come from
`data/rooms.ron`: a room offering `customize_appearance` is a mirror, one
offering `change_outfit` is a wardrobe. The bedroom has the first, the dressing
room has the second, and any home anyone authors gets both for free by naming a
room type.

## The captures, and an honest verdict on each

`node scripts/photograph-home.js` boots the release build, enters the world and
stands in every room. The evidence folder is
`.probe-rig/home-photos/runs/<stamp>/`, one PNG per vantage plus a manifest
naming the pose each was taken from. 29 of 29 captured, zero panics.

The screens gate runs against the same build:
`node scripts/verify-screens.js` parks in the screens den and passes 12 of 12,
which proves the wall inventory is still clickable, the web wall still
navigates, and the task board still draws, from their new rooms.

The question the brief asks is whether it looks like somewhere a person lives.
Room by room, and not flattering it:

| Capture | Verdict |
|---|---|
| **Overview** | The acre reads. From above you can name every space without being told, which is the thing that was not true before. |
| **Entry** | Good. A narrow bright vestibule, then the hall opens through a framed aperture. The compression and release works. |
| **Hall** | Good as a route, thin as a room. The light strip runs its length, three doors on one side and the great room's wide opening on the other, and you can see the workshop door at the far end. |
| **Great room** | The glass wall onto the greenhouse is the best thing in the plan. The room itself is too big for what is in it: a seating group at one end, a dining set at the other, and bare floor between. |
| **Kitchen** | Good. The garden beyond the glass is right there, and the galley run reads. The appliances are featureless dark boxes. |
| **Screens den** (then a room of its own, x 52..55; the great room's east end since 2026-11-13) | The best room in the home. Three metres wide, the web screen over the desk on one side and the garden camera opposite, the greenhouse glowing at the far end. It is a place to sit, which is what it was not before. |
| **Bedroom** | Weak. Eight metres square is a real bedroom size, but with one bed, two nightstands and a rug in it the room reads empty, and the service runs cross its ceiling. |
| **Bedroom mirror** | The concept works: a full-height panel showing the Profile page, and walking up to it opens the look editor. The page is laid out for a wide screen, so in portrait it fills the top third and the rest is black. |
| **Dressing room** | Good. Three wardrobes down one side, shelves down the other, and the bedroom visible through the open door. It reads as exactly what it is. |
| **Bathroom, wet room** | Utilitarian and fine. The pipe drops to each fixture read correctly HERE, which is the one place they help. |
| **Study** | Good. Book-lined, a monitor on the desk showing the Library, a window onto the court. |
| **Orchard court** | The window from the court into the lit bedroom is the nicest detail in the home. The planters read as empty boxes, because nothing is planted in them. |
| **Workshop** | Was the weakest: the first sweep came back mostly black. The lighting is roughly doubled now and the benches, racks and the clip screen all read. The service runs still dominate the frame. |
| **Forge, plant room** | Legible, industrial, correct. |
| **Greenhouse** | Strong. Walking down the tower avenue with plants growing on both sides is the most convincing thing in the acre. |
| **Vehicle bay, service way, power terrace** | A big apron with a drone pad, a loading dock, a transit platform and a solar array around the edges. An apron is supposed to be mostly floor, so this is the intended emptiness, but it is at the limit of it. |
| **Mushroom room, aquaponics** | The mushroom room works: eight racks in a dark cell. The aquaponics room does not: two fish tanks in 120 square metres. |
| **Fields, barn** | Nearly empty, and not intentionally. Four plots and a silo in 1,120 square metres is a lot of floor for very little. |

**The honest summary: about two thirds of it reads as somewhere a person lives,
and the third that does not fails for reasons that are not the plan.**

1. **Nothing is textured.** Walls are flat colour with no trim, skirting or
   material detail, so a room's character comes entirely from its shape.
2. **Fifty-five of seventy-one machine types have no model.** A kitchen whose
   stove, oven and sink are three grey boxes cannot read as a kitchen no matter
   where they stand. The sixteen that DO have one are now drawn at the size
   their data declares (v0.1324); until then they were drawn at whatever scale
   the model file happened to be authored at, which for this pack is about half,
   so the whole house was furnished like a doll's house.
3. **The service runs cross the living rooms.** Power and water are drawn as
   coloured cylinders at ceiling height between the machines they connect, with
   a bracket every couple of metres, and a central plant room feeding a house
   means long runs. In the bathroom that reads as plumbing; across a bedroom
   ceiling it reads as a building site. They can be switched off today (the
   construction editor's "Pipe" visibility filter), and the real fix is either
   routing them through the conduit NODE GRAPH that already exists in the data
   and is empty, or a per-room ceiling to hide them above, which is the same
   change a second storey needs.
4. **The rooms are sized for a furniture set that does not exist yet.** An 8 m
   bedroom and a 10 m great room are ordinary real sizes. They look empty
   because fifteen furniture models is not a house's worth of things.

That last one is a deliberate choice rather than an oversight. Shrinking the
rooms until today's fifteen models fill them would make the captures look better
now and produce a cramped home later, and the project's standing rule is to build
the version a 2030 release would ship and fix the fidelity underneath it.

**One room is genuinely mis-sized and it is the aquaponics room.** Two fish tanks
do not fill 120 square metres, and unlike the bedroom there is no furniture
coming to fill it. The machine SET is frozen by the `loops` block at the bottom
of `home.ron`, which states counts in prose ("2 aquaponic fish tanks", "26
towers", "8 solar panels"), so adding a third tank makes that text a lie. The
right order is to revise the loop sizing first and the room second. The fields
are the same shape of problem with a better excuse: four plot machines are a
TOKEN for a field rather than the field itself, and a field is supposed to be
big.

## Where you wake up, and the doll in the dressing room

Two things followed from partitioning the acre that were not obvious until it
was partitioned.

**World entry used to put the player in the largest room.** That was a sane
fallback while the acre was one open hall with a house in the corner. The moment
it became twenty-three rooms the largest one was the greenhouse, so a player
would have woken among the beds instead of at their own front door. The home
body already carries a `spawn: Some((x, z))` that the build-mode avatar gizmo
sets, and it was being read for build mode only. World entry now prefers it, and
this home's spawn is just inside the front door facing west down the hall, which
is the first thing the design wants you to see. The largest-room fallback is
still there for a home that declares nothing.

**The character-select avatar is drawn in the world, not only in the showroom.**
It stands on a podium at the spawn room, which would have put a blockman among
the tower rows. A figure on a podium is a dress form, so it now goes to the room
whose type offers `change_outfit`, which is the dressing room, falling back to
the appearance room and then to the spawn room. Same rule as the walk-up: the
room's data decides, not a hardcoded id.

## What the data could not express

Four things, in the order they cost the design something.

1. **A room cannot have its own ceiling.** `HomeStructure` renders one roof plane
   at the body's `height`, so every room in the acre is 3 m and the greenhouse,
   the workshop and the vehicle bay cannot be taller than the bathroom. A 3 m
   ceiling over 990 m2 of glasshouse is the one thing in this plan that is
   genuinely wrong, and the fix is the same one a second storey needs: a base Y
   and a top Y on a wall, and a ceiling plane per room rather than per body. The
   smallest change that would help on its own is an optional `ceiling_height`
   on `Zone`, drawn as a lid where it is lower than the shell.

2. **Openings are cut per wall, not per room, so a door is a number along a
   segment.** `at: 9.5` on the wall from (34,38) to (50,38) is a door into the
   dressing room, and nothing in the file says so. When a wall is re-drawn every
   opening on it has to be re-measured by hand. The smallest fix is an optional
   `label` on `Opening`, which costs one field and makes the file readable.

3. **The flood fill ignores doors.** `detect_rooms` blocks every cell a wall
   passes through regardless of its openings, which is what keeps rooms separate,
   but it also means nothing in the data model knows which rooms CONNECT. There
   is no adjacency graph, so nothing can check that every room is reachable from
   the front door. That check was done by hand here. A door-aware second pass
   over the same grid would give the engine a room graph for almost nothing, and
   NPC pathing will want it anyway.

4. **A machine's declared SIZE now scales its model (FIXED, v0.1324).** It used
   to drive only the primitive fallback, the screen quad and the click box, so a
   model was drawn at whatever scale it was authored at. This pack is authored at
   about half real scale: a chair 0.46 m tall, a bookcase 0.88 m, a desk 0.38 m,
   beside a player whose eyes are at 1.7 m. The operator, walking into his own
   bedroom: "Seems like either all the furniture is small or I'm just really
   big."

   The mesh is now scaled UNIFORMLY at parse time so its height matches the
   declared height (`GltfCpuMesh::scale_to_height`, through
   `GltfCpuMesh::fit_for_machine` in `src/engine/home_meshes.rs`). Height,
   because that is the dimension a person reads scale from and it does not care
   which way round the model was authored. (The double bed's long axis disagreed
   with the `size` beside it; since 2026-11-15 a row turns its model inside its
   box with `model_yaw`, and every catalog box matches its fitted model,
   docs/design/model-inspector.md section 4.) Uniform,
   because a per-axis stretch to the declared box would visibly distort every
   piece. About the origin, because these models stand on y = 0 and should stay
   on the floor.

   The look that this entry asked for found four declared sizes that were simply
   wrong, and they showed up as outliers the moment the fit was applied: every
   other piece wanted a factor between 1.6 and 2.35, while `side_table` wanted
   3.26, `shelf` 4.50 and `pantry_cabinet` 4.44. All three had been given the
   size of the thing they are NAMED after rather than the thing their model IS:
   a coffee table asked to be 0.75 m tall, a low bookcase asked to be 1.8 m, a
   base cabinet asked to be 2 m. `tool_rack` was the fourth, declared 1.5 m wide
   and 1.0 m tall for a narrow standing rack. All four now carry the real-world
   size of what their model actually is, and the whole catalog sits in one band.

   Gated by `every_modelled_machine_in_the_home_is_drawn_at_its_declared_height`
   (`src/assets/mod.rs`), which walks the shipped home and also refuses to pass
   if every model were already correct, since the fit would then prove nothing.

5. **Furniture has no collision.** Machines are drawn and clicked but not
   collided with, so a wardrobe placed half inside a wall looks wrong and plays
   fine. Every placement in this pass was checked by arithmetic in a throwaway
   script; that check is now a real test
   (`every_placed_machine_stands_inside_the_room_it_names`), but it proves the
   machine is in the right ROOM, not that it clears the furniture beside it.

None of the five changed the design. The first one constrained it: the greenhouse
and the vehicle bay would both be taller if they could be.

## What a second storey needs

**Shipped (ship homes increment 7, 2026-10-20): the homestead has its upper
floor.** The layout, and what was built differently from this plan, is in
[homestead-upper-floor.md](homestead-upper-floor.md), section 12 "As built";
the build plan is [ship-homes-increment-7-plan.md](ship-homes-increment-7-plan.md).
This section was written when multi-storey interiors did not work, and the
assessment on the `worktree-agent-a6dc7a9251136237c` branch listed four
blockers. What became of each:

1. **`InteriorWall` had no base Y.** It has one now (`InteriorWall::base`, with
   an opening's sill measured from it), so an upstairs wall stands on its storey.
2. **Collision was flattened to one plane.** A wall segment carries the heights
   it spans (`WallSegment`'s `y0` and `y1`, `crates/humanity-ship/src/wall_collision.rs`), so an
   upstairs wall stops a body upstairs only.
3. **The footing sampler took the first room whose XZ box held the player.**
   Footing now reads the floor slabs (`HomeStructure::floors`) and the storeys
   they make (`HomeStructure::storeys`, `src/engine/footing.rs`), so a body
   stands on the floor it is over, upstairs or down.
4. **There was no single canonical layout schema.** The storeys are derived from
   the one the renderer, the relay's room checks and the game all read,
   `HomeStructure`: the bands between the ground, each slab's top and the roof,
   with a wall in the band of its base and a zone in the band of its floor.
   `ShipDef`/`DeckDef` and `data/ships/layout_medium.ron` were not part of that
   work.

What the plan below asked for, and what the homestead now has: the quiet wing is
upstairs, the dining room and the second bedroom took its ground floor, and the
greenhouse rises to the 6 m roof (its air, 5,607 m3, is the room's own: see
homestead-upper-floor.md section 12 and the Air loop in
`data/machines/home.ron`). The greenhouse mezzanine and the vehicle bay's gantry
are not built.

What this plan would do with a second storey, so the work had a target:

- **The quiet wing goes up.** Bedroom, dressing room, bathroom, wet room and
  study move to a first floor over the house's north half, reached by a stair off
  the hall's north side where the bedroom door is now. That frees 168 m2 on the
  ground floor for a proper dining room and a second bedroom.
- **The greenhouse gets its height back** and a mezzanine walkway at 3 m over the
  tower block, which is how real tall-crop glasshouses are worked.
- **The vehicle bay gets a gantry** at 4 m, which is what the existing stairs and
  ramp in it are actually for.

The elevator already placed in the service way at (31, 26) is there for this: it
is the shaft a second storey would land in, and it is in the data now so the
position is decided before the code exists.

## Reusing this as the NPC home

**Changed by ship homes increment 2 (2026-10-04).** This section described
`HomeStructure::tile_home_clones`, which stamped the player's OWN shell into every
slot of the residential district; it is gone, with `home_design_roster()`. Every
plot of the ship that is not the player's own is now drawn as its kind's SHIPPED
design, `data/homes/shipped/<kind>.ron` (`crates/humanity-ship/src/neighbours.rs`, the shell
baked by `HomeStructure::bake_shell_groups`), so editing your own home no longer
changes how your neighbours' look; changing the default every newcomer gets is an
edit of that shipped file. Drawing each player's own published design on their
plot is a later step (homes are not shared yet).

What the neighbour drawing does not carry is everything inside: it draws walls,
structures, floors, the ceiling and trim, and deliberately not rooms, lights or
machines, so a neighbour's quarters is a correct, dark floor plan with nothing in
it. Two things would close that, in order of value:

1. **Carry the lights.** They are already per-zone data with world positions, and
   a translated copy is the same arithmetic the walls get. A lit empty house
   reads far better than an unlit one.
2. **Carry a furniture subset.** Machines resolve through `MachineHome`, which is
   a separate file from the structure, so this needs a rule about which machines
   are personal (a player's own trading post, their drone) and which are
   architectural (a bed, a stove, a sink). The honest split is the `category`
   field that already exists: Furniture and Kitchen and Water copy, Power and
   Production and Displays do not.

Neither is in this pass. The brief asked what makes the home reusable as the
template; since ship homes increment 2 the answer is the shipped default design
each neighbour's plot is drawn as, and what is missing is that the drawing
carries only the bones.

## Files this touches

| File | What changed |
|---|---|
| `data/blueprints/ship_structure.ron` (removed) | The whole `home` zone: 27 interior walls, 43 placed lights, 7 structures, 23 room zones plus the 13 unchanged mothership districts. |
| `data/machines/home.ron` | Every instance repositioned and re-roomed; 5 new screens; the `standing_mirror` def; the arrays moved into the greenhouse and the mushroom room. |
| `data/machines/home_solo.ron` | The one-person variant retargeted onto the same rooms, with three screens and the mirror. |
| `data/rooms.ron` | New room types `dressing`, `hall`, `entry`; the appearance station moved from the wet room to the bedroom. |
| `data/blueprints/zone_types.ron` | New zone type `room_dressing`. |
| `src/lib.rs` | The character-station walk-up reads what a room's actions OPEN instead of matching two hardcoded room ids, which were never going to match. |
| `crates/humanity-ship/src/room_types.rs`, `src/gui/state_types.rs`, `src/engine/home_meshes.rs` | `RoomTypeRegistry::action_pages` and `RoomBounds::action_pages`: the semantic half of a room's actions, separate from the labels, plus the test that the home has exactly one appearance room and one wardrobe room. |
| `crates/humanity-ship/src/machines.rs` | The test that every placed machine really stands inside the room it names, in both home files. |
| `src/engine/world_load.rs` | World entry prefers the home's authored spawn point over the largest room; the character-select avatar goes to the room that changes clothes. |
| `crates/humanity-ship/src/home_structure.rs` | The shipped-home test now derives its bounds from the authored zones and checks every room, rather than pinning one room's coordinates. |
| `scripts/photograph-home.js`, `scripts/home-vantages.json` | The rig that took the pictures below. It boots the release build, enters the world, stands at each authored pose and captures the viewport. `node scripts/photograph-home.js`, or `--only 05-great-room` for one. |

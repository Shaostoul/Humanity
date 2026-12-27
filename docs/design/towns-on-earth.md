# Towns on Earth: a town hall, and the town as the planet's own triangles

<!-- Code: crates/humanity-terrain/src/towns.rs, town_map.rs; src/engine/town_halls.rs
     Data: data/towns/*.ron (one file a town), data/towns/halls/*.ron (the buildings) -->

The operator, 2026-12-26: "Maybe design the town hall there and make the map of the triangles that make up Silverdale? Then
we could do Bremerton, Seattle, etc. All of Washington theoretically. We can just put the townhalls either where the real one
is or ... in the middle or like Silverdale ... the water front park." One town first, working and looked at, before the next.

## 1. What stood in the way (checked against the code, 2026-12-26)

- **A building on the planet's ground.** Built pieces already stand on Earth: `PlanetSite` is a flat frame of metres at a place
  on a planet, in f64 to the body's centre, and pieces in it are drawn, walked into and stood on. A whole building of the
  ship's kind (`HomeStructure`: walls, openings, slabs, roofs, finishes) had never stood in one. It can: its meshes, its walls
  for the walk (`wall_segments`) and its floor are all in its own metres, so it needs a place and a direction to face.
- **Walls you cannot walk through, a floor you stand on.** The planet's walk asks two functions, one for walls and one for
  floors, and both only knew built pieces. The hall is asked beside them.
- **Level ground.** The map pack already holds the ground flat under every real building (a pad at the middle height of the
  ground there, with a slope back to it). The hall's lot is one more pad, made from the town's file. The coast still wins
  within 27 m of the sea, so a lot by the water has to lie low.
- **Trees and grass.** The mask that keeps them off real buildings keeps both out of the house, and the trees off the green.
- **How far the packs reach.** Two packs ship with the app, each a triangle of about 110 km. Bremerton, Port Orchard, Seattle,
  Bainbridge Island, Poulsbo, Everett, Tacoma and Olympia all lie inside them; Mount Rainier and the rest of Washington do
  not, and need their own packs first (whole-earth-maps.md, rung 3).
- **The spot first named was in the water.** 47.6455, -122.693 lies about 50 m off the shore on our map. The open strip of the
  waterfront park is 280 m south-west of it: 2.1 to 2.6 m above the sea, and Mount Rainier stands 1.8 degrees up at bearing
  141, over hills that reach 0.8.
- **Still in the way:** rain falls through the roof, since the shelter test knows built pieces only; there are no lamps
  inside, so it is dark at night; doorways have no doors; and no furniture yet, since machines and furniture stand in the
  ship's frame only.

## 2. A town is a file

`data/towns/<id>.ron`: its name, what it lies in (county, state, country), its triangles, and where its hall stands: which
building, the place on Earth, the way its front faces, and why there. The next town is one more file. Where a town has a real
hall ours stands by it; otherwise in the middle or at the nicest public spot.

- **Only public things.** A town's file and its map say nothing about anybody's home, and no home is marked.
- **A real place is not taken over.** The hall is ours, in the game. The lot keeps clear of every real building, street and
  the beach, and a test holds each town to that against the map pack.

## 3. The triangles

The planet's ground is made of triangles that split into four, and each has a name: `f00-320230121201` is face 0 and the
way down from it, a digit a split. The map packs' files are named the same way. At depth 12 a side is about 1.7 km, at 14
about 430 m.

- A town lists triangles of any depth from 10 to 16, mostly 12, with smaller ones where two towns meet.
- **A triangle belongs to one town only**, and so do those inside it. Loading checks this over every town's file.
- Silverdale's thirteen are OUR drawing of the town round the head of Dyes Inlet. They are not a legal boundary, and the
  census has its own.

## 4. The map in the floor

`town_map.rs` makes the town flat: its triangles, water, islands and streets in metres east and north of its middle, from the
map packs. The hall lays it in its floor at the scale that fits (Silverdale: 9 m across, about 1 to 960), turned so that north on
the map is north. Thin lines show the depth-14 triangles, and the one the hall stands in, which is where you are when you
look at it, glows round its edge. The same flat map
is meant for the Places page (Earth, country, state, county, town) and must stay free of anything only the hall needs.

OpenStreetMap draws the streets and the shore, so its credit is on the screen wherever the map packs' is.

## 5. The shore hall

`data/towns/halls/shore_hall.ron`, for a town by the water: timber boards, a low wide roof of dark standing-seam steel far out
over the walls, and glass along the whole front. In the middle is the hall with the town in its floor; the council room is on one side, the town desk
and a meeting room on the other. The door from the town is at the back, the doors to the green and the water at the front. The
green is level and has no trees on it, for a landing craft.

**Lamps (2026-12-27).** The building's own list of `lights` is drawn and lights it (`src/engine/hall_lamps.rs`): bars hung on two
wires under the ceiling, lanterns on the wall beside the doors. A home's lamps turn with the ship; a hall stands on a planet that
turns under you, so its lamps are placed where the hall is drawn this frame (`TownHalls::stands`). The first look, on 2026-12-27,
found every one of them dark: they asked for the planet's place in the frame after the built pieces had used it up.

**Rooms for the room light (2026-12-27).** `src/engine/hall_rooms.rs` finds the hall's roofed rooms and their windows and doorways
with the ship's own finder (`room_gi`), in the hall's metres. Within 60 m of its walls `town_halls::before_scene` gives them to the
room light on every frame, with where the hall is drawn, and it takes them in place of the ship's (`docs/design/room-gi.md`, "A hall
that stands on a planet"). Not seen in the game yet.

**The green (2026-12-27).** `data/towns/halls/<design>_grounds.ron` says where the paths and the beds lie and what grows in them
(`crates/humanity-terrain/src/grounds.rs`, `shrubs.rs`). At the shore hall: salal, evergreen huckleberry, sword fern, dune grass
and beach stones, low enough to hide neither the hall nor the water, and none in the middle, where a ship lands (a test holds
8.5 m free round it). A design without such a file has a bare green.

## 6. Where it is played

The town halls on Earth are places for single player and private servers. In the shared world the fleet leaves the solar system,
and its people do not come back to Earth (decided 2026-12-26), so nothing real about anyone on Earth is ever kept there.

## 7. Rungs

1. The town's file, its checks, level ground, the hall standing there with its walls and floor, the map in its floor.
2. Seen in the game: pictures from the green, from the water and inside, with the cost of each. Then corrections.
3. Lamps (done 2026-12-27) and the room's own bounced light, doors, shelter from the rain, and the furniture of the ring's town hall.
4. Native plants round the hall: the low ones are planted (2026-12-27); vine maple, red cedar and Douglas fir at the lot's back.
5. The map on the Places page.
6. The next town: Bremerton at its real hall.

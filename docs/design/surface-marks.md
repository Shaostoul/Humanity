# Surface marks: stains, scorches, prints and wear

Code: `src/renderer/surface_marks.rs`, `assets/shaders/pbr/87-marks.wgsl`, `src/engine/marks.rs`,
`src/engine/tread.rs` (grass), `grass_leans` in `assets/shaders/pbr/00-bindings-vertex.wgsl`;
`src/engine/path_stones.rs`, `assets/shaders/pbr/87-path-stones.wgsl` (glowing stones);
`src/engine/path_art.rs`, `assets/shaders/pbr/87-path-art.wgsl` (what else lies among them);
`src/engine/way_lines.rs`, `src/engine/street_ways.rs`, `src/engine/street_names.rs`, `assets/shaders/pbr/87-way-lines.wgsl`
(lines that show the way);
`src/engine/living_lines.rs`, `src/engine/way_tracks.rs`, `src/engine/living_strips.rs`, `src/engine/miniatures.rs` (what lives on
them);
`crates/humanity-art/` ([card](../crates/humanity-art.md)), `src/renderer/surface_art.rs`, `src/engine/street_art.rs`,
`assets/shaders/pbr/87-art.wgsl` (chalk and paint).
Data: `data/marks/` (`kinds.ron`, `feet.ron`, `placed.ron`, `paths.ron`, `living.ron`, `levels.ron`), `data/effects/little_steam.ron`, `data/art/` (`drawings.ron`,
`letters.ron`).
Checked against the code: 2026-12-26.

A place people live in is marked by them: mud by the door, a ring where a cup stood, prints across fresh
snow, black ground where a fire burned. Before this every floor was as clean as the day it was made.

## How it works

1. **Gathering** (`engine/marks.rs`, once a frame). Three sources: the marks a place has by its data
   (`placed.ron`), the scorched ground under every campfire, and the prints feet leave. Each is kept in a frame
   that does not move under it (the home's, or the planet's in f64) and turned into the render frame.
2. **Finding** (`surface_marks.rs`). The nearest marks go into one storage buffer (group 0 binding 14) with a
   hashed table of 1 m cells, made again every frame. A pixel reads one cell of it.
3. **Drawing** (`87-marks.wgsl`). The surface shader works each mark's shape out where it lies and lays it on
   the surface BEFORE any light is added up. So a wet mark shines, soot swallows the light, a print has a lit
   side and a shaded one, and rain and snow (84-ground-cover.wgsl) then lie over it all.

But for chalk there are no pictures: a kind is a shape (a pool, a splash, soot, a shoe's sole, a bare foot, a scuff) and what
it does to the surface. So a mark is sharp at any distance, takes no video memory, and no two are alike.

## Prints

The feet's solver (`humanity-animation`, `feet.rs`) says when a foot comes down and where its sole is. What it
leaves is `leaves` in `engine/marks.rs`, by the numbers in `feet.ron`: snow deep enough takes a print, wet ground
takes a softer one and dirties the soles, and dirty or wet soles then mark the next floor, fainter each step.
Prints fade over the second half of their life and the oldest go first past `keep`. Only people near enough to
have their feet solved leave them.

## Grass

On a planet the same steps push the grass over (`engine/tread.rs`, the numbers `grass` in `feet.ron`). Every tuft
within 32 cm of a sole leans away from it and the way the foot goes, about its own foot, and stays down while
the foot stands there. When it lifts, most of the lean springs back within seconds; the rest was broken down and
rises over four minutes, so a walk through a meadow leaves a path that closes behind you.

The lean is worked out for each tuft that is drawn, where its place is worked out anyway, from a grid of the
steps near it: with no steps near, nothing is asked. It goes to the graphics card in two numbers a tuft already had to
spare. Only the strands near the eye are tufts (22 m); the grass past them is part of the ground.

## Glowing stones

Pebbles of glass and glaze set close together in warm sand, a mosaic in full color by day, which glows by itself all the time and
which the dark makes visible: on every street of every ring of the ship, each street in colors of its own. The glow is paint that
runs on a little electricity (electroluminescent paint, which exists for cars).
The operator, 2026-12-24, on a photo of such a path: "like this is an option for a simple sparkle effect." And the same
night: "For the sake of visual beauty let's just do the whole ship, not just the town. That way when we fly around
everything looks stunning."

- **No picture and no list.** The streets lie on a regular lattice, so the shader works out from a spot which sidewalk it
  is on, as it does for the street lamps ([ship-generator.md](ship-generator.md), section 9), and then which stone: a net
  of 3.8 cm squares, a stone in some of them, its size (1.5 to 4.5 cm), outline and brightness from the square's own number.
  So everybody sees the same stones, nothing is sent, and the sidewalk overhead costs what the one underfoot does.
- **They lie as a mosaic does.** Where two stones would lie over each other they share the ground between them, with 2.5 mm of
  sand left (each keeps the part nearer to it by its size, a "power diagram"). Most take after their neighbors, so that loose
  ones lie in twos, threes and fours. The sand between the pattern's stones takes some of their color, so the drawing holds
  together from further off than its stones can be told apart.
- **A palette draws the pattern, two colors are strewn over it.** See "A palette for each street" below.
- **The pattern and the stones are two things.** The pattern says how thick they lie at a spot (`Drifts`, `Swirls`,
  `Waves`, `Sunflowers`, `Mandalas`), and the palette what color they are. Palettes, sidewalks (which side of which street, how wide)
  and what a town may be dealt are rows of `data/marks/paths.ron`; only a new pattern is code (`path_pattern`).
- **Three widths of street**, as the ship lays them ([home-grid.md](home-grid.md), 12.2): a town's own Main Street with a
  sidewalk of 2 m on both sides (`Main`), the other 56 streets along the ring with 1.5 m (`Avenue`), and the streets round
  the ring, one lane that walkers and carts share, with stones along both its edges (`Round`). A test reads the ship's own
  `data/ways/kinds.ron` and refuses a stone, a line or a drawing that lies on anything it is not meant for.
- **Towns differ, and run into each other.** Each ring has eight towns, and each is dealt a pattern by its number,
  never its neighbor's. The colors belong to the streets.
- **The town centres shine** (`shines`): from high up the streets glow unevenly, as a city does. All of the light is round the
  eight centres and along their own Main Streets, less than a third far from them, and there it differs from one stretch between
  two crossings to the next. The grass beside them does as the stones do.
- **Only what shows is worked out** (2027-01-01). Of the stones near a spot the shader works out the light of the one that lies there, and
  goes on to the next only where that one's edge lets it through; the average of a street's colors is asked once for a pixel. The
  single stones had taken 3.9 ms of the card's 53 at the town square by day.
- **Three distances, one light.** Near, each stone is drawn, never narrower than a pixel and as much dimmer. Further,
  where a square is smaller than a pixel, the pixel takes the average of its stones and a chance of being brighter or
  dimmer, less of it the more stones it holds, and none past about 100 m. Far, where a sidewalk is thinner than a pixel, the
  pixel takes as much of it as it covers, fading to its sides. So a path glimmers as you walk, the land overhead is a fine
  net, and neither flickers. Tests run the shader and add the light up at each distance.
- **The glow is always the same** (the operator, 2026-12-26: "We can just say it permanently glows, no recharge needed."). Nothing
  charges, fades or waits for an hour. In the daylight it is too faint to see, and after dark it is what the street is drawn with.
  It is far brighter than such paint is: a street lamp would drown that. The light they would throw on people and walls is left
  out, for it is weak beside the lamps.
- **By day** they are what the street is bright with (the operator, 2026-12-24: "I don't want daylight to be boring"): each
  color has one for the day and one for the night, and one stone in twenty is polished and glints as you pass. The sand has
  grains and is darker right beside a stone, so that the stones sit in it.
- **Each bed is framed**, as masons finish a mosaic: a row of plain dark stones that do not glow goes round it (`border` in the file),
  and the patterns end inside. The whorls are a vine that sways down the bed, with a tendril that curls up round a bud in
  each bend, as Roman floors have it; the waves sway less the nearer they are to the edge.
- **Orange stays orange at night.** Light with more than a little of all three colors looks pale, so an orange or yellow glow has
  next to no blue in the file. A test holds each glow to the hue of the same stone by day.
- **No strong stripes.** Swirls, waves and rows of flowers are light and dark bands, and more than five clear pairs over
  more than 40% of the view can harm some people ([the finding](../reference/findings/2026-12-23-flash-and-pattern-limits.md), B5). So
  the vine's bends lie 2.6 m apart, the waves' two ribbons 1 m and the flowers 4.4 m. By day and by
  night, with one sidewalk in view or both of a street, they then stay under the limit from every height, also on a wide
  screen (about 30% at the worst, which is both sidewalks from 9 m up); over a whole street they would not. A test looks, and nothing
  flashes or moves. From high up the streets are thin lines far apart, a fiftieth of the ground, and uneven.
- **Kept off the road.** Roads get lines and reflectors, and chalk only where it wears off again.

### A palette for each street

The operator, 2026-12-26: "We have the full rainbow available to us. We don't just have to do blue."

- **Every stone glows in one strong color.** `colors` in `data/marks/paths.ron` names each once: what the glaze is by day and what it
  is as a light. All palettes together are made as bright as each other (`nits`), so no street outshines the next.
- **A street has a palette** (`palettes`): one to eight of those colors, which run one into the next along the pattern, round after
  round (`runs_m`, 9 to 14 m). Between two colors a stone has the one or the other, more and more of the next, so none is a muddy
  mix. The two ribbons of a pattern are a part of the round apart, and a flower's heart is the color across from its petals.
  The rainbow is the first town's (the operator, 2026-12-26: "I definitely want to see the rainbow one around the first town!"):
  `first_town` lays it on the whole of its Main Street and on every stretch of street whose middle is within 260 m of the town's.
  All other streets, the other towns' Main Streets too, are dealt the other seven one after the other, so that no two side by side
  are alike. A palette changes at a crossing, never in the middle of a street.
- **What the stones glow beside what they are by day** is `glow`: `Same`, their own color; `Inverse`, the opposite one, as it is now (orange stones
  glow blue and green ones pink; a rainbow stays a rainbow); or `Named([...])`, a color for each. The opposite is half way round the color wheel as the eye has
  it (Oklab, Björn Ottosson, 2020, in the public domain), as strong as a screen can show, and all of them nearly as bright as
  each other: else blue stones would glow brown, and a palette would make strong stripes. (`src/engine/path_colors.rs`)
- **No gray at dusk.** Paint and a light of the opposite color add up to gray. So a glow of another color than the paint comes up
  while the daylight goes from 60 to 15 lux, stone by stone and not all together: hardly any stone is ever both.
- **The lines and their names keep their color** day and night, whatever the palette's glow: "follow the green vine" is true at any
  hour. No stone in a line's own color shines right beside it: within a few centimetres of the line there is only sand where one would be.

### Layers of the mosaic

The operator, 2026-12-26: "could they each have special detail to themselves? We could even do metallic rocks to show off the shaders", and
"add another layer of art to it. There's a lot of empty space. That extra layer can be toggleable as max graphics." Three layers are
always there: the pattern in its border, the stones strewn loose over it, and the lines that show the way. Five more are `among` in
`data/marks/paths.ron`, and `art` in `data/marks/levels.ron` says which of them a level of the setting draws:

| Layer | What it is | Detailed | Full |
|---|---|---|---|
| Gold | thin strips of metal along the pattern: beside the vine's stem and the waves, and in arcs from flower to flower | yes | yes |
| Pieces | leaves, flowers, stars, fish, butterflies and jewels cut from glass, in the empty places of each pattern | yes | yes |
| Tiles | a ground of tiles a centimetre and a half large, in place of the sand, one in 36 gold | yes | yes |
| Looks | what each stone is made of: glass, agate, a cut gem, hammered gold, copper or silver, pearl, speckled stone, or a dark crust with light in its cracks | | yes |
| Detail | the fine drawing inside: swirls and bubbles, bands, facets, dents, veins of a leaf, scales of a fish | | yes |

- **How it is done.** Nothing is a picture. A stone's drawing is worked out from where in the stone a spot is and from the stone's own
  numbers, so it is sharp however near you are. A piece is a shape in formulas (`art_shape`), which stands in a list with its
  place, turn, size and color; the list comes again along the bed and is mirrored every other time. The strips follow from how far a
  spot is from the pattern, which the pattern knows (`path_vine`).
- **No stripes.** Two gold lines side by side, as first drawn, made strong stripes over up to 63% of a view; one of 8 mm stays at 35%, with
  the test that counts them. The pieces lie one by one and differ, and a view of five rounds of them is mostly road; a test holds the
  file to that.
- **As bright as before.** The kinds of stone differ in how much light they send (metal almost none), so all of them are raised by what
  their mix lacks. The pieces add light of their own, up to half as much again where a pattern has much empty room. A test holds
  both: near against far, and with the layers against without.
- **Gone before they flicker.** Each drawing fades to its average before a pixel is as large as its parts, from 2 cm stones at about
  3 m to the pieces at some 40 m. From there on the pieces are one even color, as much of it as there is of them.
- **Off is free.** A layer that is left out sends no rows, and the shader skips it.
- **Adding one.** A piece, a kind of stone with a color, or a tile is a row in the file; a new shape or a new material is code (`Shape` and
  `art_shape`, `Made` and `stone_look`).

Room for more: a bed is only about 45 stones wide, so past these eight a new layer would cover another. What is left is depth (light that
moves inside the glass as you pass) and art for more patterns.

The idea of counting how many small lights share a pixel is from Zirr and Kaplanyan 2016, "Real-time Rendering of
Procedural Multiscale Materials". `just snapshot glow_stones` draws a ring's streets with the shader itself, without the
game.

## Road lines

What is painted on the streets of the ship, beside the glowing sidewalks: yellow dashes down the middle of the streets that
run along the ring (a lane each way), white lines at the sides of a town's own, bars where people cross, and reflectors
between the dashes. The streets round the ring are one shared lane, so they have no line in their middle. The dark road
itself is the ship's.

- **Rows of the same file**, `roads` in `data/marks/paths.ron`: a color from here to there across a street and along it,
  whole or cut into bars and dashes. The kinds of street are the three above, and
  `MainCrossing` and `Crossing`, the squares where one along the ring crosses one round it.
- **Worked out from the spot**, as the stones are (`87-road-paint.wgsl`): how much of a pixel a line covers is a sum, so
  a line is as much of the road from far off as from near. Paint wears thin in patches.
- **Reflectors** send a lamp's light back the way it came: the road lights up ahead of whoever carries the lamp, a third
  as much one degree beside it, and next to nothing from five degrees on. They glow for nobody else and cost nothing where
  no lamp shines. They stand for the glass studs of real roads.
- **No crossing has more than five bars**, for the same limit on strong stripes as above; a test counts them.

## Glowing grass

Real blades stand on the planted strips of every street of the ship: between sidewalk and curb, which leaves them out where
people cross to a door, and on both sides of the lanes round the ring. Their edges and ribs glow, and where a foot comes
down they swell brighter and fade again over a few seconds.

- **Where they stand**: `grass` in `data/marks/paths.ron` (which strips, how many tufts, how tall, which plants). Each tuft's
  place comes from its own square of ground, so everybody sees the same ones and nothing is sent
  (`src/engine/street_grass.rs`). The blades are the planet's (one shared tuft drawn many times,
  `src/renderer/grass_draw.rs`) and follow the same settings for grass: cover, detail and distance.
  No tuft stands on the front walk of a home: the gardens keep one list of them (`plot_gardens::front_walks`), and the tufts on them are taken
  away when they are looked up (`Walks`, 2027-01-01).
- **Up to five plants** (`plants`, 2026-12-26), each with a leaf, a height and a glow of its own by the name of a color: green,
  violet, turquoise, orange and pink. They grow in patches a few steps long, the same for everybody, and never change color.
- **How they glow**: a row of `glows` in `data/plants_visual.ron`: brightness, how much brighter a step makes them, how far from the
  sole, how fast it rises and fades. Leaves and flowers have rows of their own ("Plants that glow", below).
- **Only along the lines of a blade**: its two edges, soft toward the inside, and a thin line along its rib, stronger the higher up the
  tuft. Between them it stays dark. And not everywhere alike: some patches a step or two across shine strongly and others hardly at all
  (`grass_patches` in `87-road-paint.wgsl`, `Grass::patches` for the tufts). The ground sends the same light, patch for
  patch, for the tufts too far off to be drawn, so the strips are uneven from above as well.
- **It is brighter than life, on purpose.** Some mushrooms glow, and since 2024 a petunia on sale in the United States
  shines a faint green with a mushroom's genes. These colors and this brightness are the ship's own breeding.
- **Feet** are the ones that bend the grass (above), now remembered aboard too, by where they are in the ship.
- **It never flashes.** A step may not rise faster than 0.3 s nor fade by half in less than 0.8 s, whatever the file says, and
  steps together never light a tuft more than one can. A test walks, runs and marches on the spot and counts.
- **Far off** no tufts are drawn, and the ground shines as much as they would, so the strips stay part of the fine net the
  land overhead makes. A test adds up the drawn tuft's glowing leaf and compares.
- **Settings > Graphics > Glowing plants**: from 0 (none, the grass stays) to 2.

## Plants that glow

After dark the leaves and flowers of the ship glow (2026-12-26), in the strips, beds and meadows, on the crops and on the trees: along their outline and their veins,
fading inward, never one brightness over a leaf. Most round the middle of each town (`town_m`), and all but none
away from it (`away`), so a home's garden is dark enough to sleep in. What one eats is dimmer than what grows for its looks.

- **By kind of leaf**: `leaf_lights` in `data/plants_visual.ron` has a row for each shape of `leaf_shapes` that glows: its
  pattern, how deep the light reaches, how large and how wild the pattern is, how bright, its color (left out, the leaf's or
  the petal's own), how much deeper that is toward the stalk, and how bright its veins are. A shape without a row stays dark.
  A plant's leaves and its petals are different shapes, so each has a light of its own.
- **Six patterns** (`assets/shaders/pbr/88-leaf-light.wgsl`): `Smooth`; `Wisps`, a cloud with dark threads; `Cells`, each with bright
  walls; `Freckles`, smaller and fewer the farther in; `Frost`, needles from the outline inward; `Ripples`, rings that follow
  the outline. Lobed leaves have cells, long ones ripples, petals wisps, freckles or frost.
- **The leaf's own picture says where**: how far each place is from the outline and how thick it is there
  (`leaf_look`, [lighting](lighting.md)). Nothing more is drawn or stored. A number of each clump
  and of each leaf shifts the pattern, so that two flowers side by side are not alike.
- **No shimmer**: a pattern has the smooth one's light on average, and melts into it before its lines are finer than a dot of
  the screen. A leaf a few dots long has one brightness, its average, which the table holds (`src/engine/leaf_lights.rs`), and only
  `from_afar` of that: with all of it a tree across the street was one solid lit shape (2026-12-28).
- **No lamps**: the light is the leaf's own and lights nothing beside it.
- **Health** (0 to 1) is in the shader: a sick plant is dimmer, its pattern breaks up and its veins go dark from the tip toward the
  stalk. A crop's faces carry it, in four grades from how far it has wilted (`PlantMeshBuilder::next_plant`), beside a number of each
  leaf's own; lawns, strips and beds of flowers always count as well. A tree seen as a picture from afar does not glow.
- **Two sets of numbers**: `uses: Show`, the ship's own breeding; `uses: Real`, a faint even green, about what a plant with a
  mushroom's genes gives today, seen once your eyes are used to the dark.
- **Settings > Graphics > Glowing plants** turns it up, down or off. Nothing glows with Surface marks off, whose table it reads.
- **Pictures** without the game: `just snapshot leaf_lights`: the six patterns, every kind that glows, and a leaf from well to dying.

## Lines that show the way

A bundle of thin colored lines lies over the stones, one to each kind of place, as some hospitals and stations have them:
follow yours and you get there. They are `ways` in `data/marks/paths.ron`, at most five.

- **Where they lead.** Each goes along the sidewalks to the nearest place of its kind by the shortest way, and ends at its
  door: the park, the town hall, a tram stop, the reactors (by the tram stop at the hub end, since the reactors are in the
  ship's spine) and your own home. `engine/street_ways.rs` reads the doors off the ship's grid when the ship is read, and
  `engine/way_lines.rs` finds the ways (Dijkstra, 1959, "A note on two problems in connexion with graphs").
- **Quiet streets stay quiet.** The whole bundle lies on each town's own Main Street and on the street round the ring past the
  town centres. A line forks off where its way does. Every other street has only what passes through it, most have none.
- **The line home is yours alone.** It is laid on your own computer, and nothing about it is sent. From your own front door the
  other lines start too.
- **Each has a look of its own**, so nobody needs to tell colors apart: a band with arrowheads, a vine with leaves, a bolt of
  lightning, rails with sleepers, dashes with little houses. They are thin (none reaches 4 cm to a side) with a dark outline of
  their own shape, so that they read against the stones and most of the mosaic shows between them. The operator, 2026-12-24:
  "We can make the lines thinner too so more of the under art shows." Only a name has a dark plate under it.
- **Names** stand in the lines every 6.5 m, in English, and beside it in the language the person has chosen (`i18n::on_signs`; English alone for who chose English), upright for whoever walks
  the way the line leads. They are drawn once from the app's fonts and words (`engine/street_names.rs`) and sent with the
  rows, so they take no place among the shader's pictures. Languages whose letters join, or that read from the right, need a
  proper layout first and are left out until then.
- **How it is drawn.** Every piece of street between two crossings has two numbers that say which lines lie on it and which
  way they lead. The shader reads them where a spot lies, and in a crossing those of the four pieces that meet there, so a
  line rounds a corner in one bend (`87-way-lines.wgsl`).
- **From higher up each grows bolder**: a few metres off its look fades into one nearly twice as large with wider strokes and no
  name, so that from 30 m up a vine is still a vine and a bolt a bolt. From some 100 m on a line is a plain band as bright as that is on average, and
  where a pixel takes in half a metre it is gone.
- **No flashing and no strong stripes.** One soft swell of light runs along the reactors' line toward them, one in six seconds
  at a walker's pace of 2 m a second, and none with Reduce motion. The file refuses more than one in three seconds, and a
  sixth line (more than five pairs of light and dark, the finding above).

### Living lines

Near you each line comes alive, a hand's breadth across. The operator, 2026-12-26: "I'd love to see real trains as tiny versions on
that tiny track in game. They don't need physics. They're holograms." and "The vine could just be leafy with the leaves pointing the
proper direction." Everything on a line points or goes toward its place.

- **To the tram, a little railroad**: ties in loose stones, steel rails, and small steam trains that run to the stop.
- **To the park, a vine**: three stems wound round each other, sprays of veined leaves that point the way, flowers, butterflies.
- **To the town hall, a stream**: pebbles, moss, reeds and lilies on its banks, ripples that drift with it, and koi.
- **To the reactors, lightning** from coil to coil. It never blinks: a bolt is always there and always as bright, and only turns
  about the line between its two coils.
- **To your own home, a village path**: small houses with their lights on after dark, trees, stepping stones that light up as you come near,
  fireflies, and a cat on its way home.

How the railroad works, and the others with it:

- **What runs.** An engine as they were built in the 1870s (a boiler with brass bands, a wide chimney, a bell, two domes, a lamp, four
  small wheels and four large ones), its tender with cut wood, and behind it coaches, a goods car, cars with a garden on them and a
  caboose. Two trains take turns. An engine is 11 cm high and 27 cm long.
- **What moves.** Wheels turn as far as the train goes, so they never slip, and the rods go round with them. Steam comes from the
  chimney and the cylinders of the nearest engines (`little_steam` in `data/effects/`), with a few embers. It hangs behind the train
  for some seconds and holds a little light of its own (`emissive` in `data/particles.ron`): what glows on the ground lights nothing
  beside it, so after dark the steam was there and black (2026-12-28). After dark the coaches'
  windows light up; the lamp and the fire burn all day.
- **Everybody sees the same train.** Where a car is follows from the ship's clock and the metres left to the door
  (`way_tracks.rs`), so nothing is kept, saved or sent. Trains that come together where two ways meet are the same distance from the
  door, so they are one train there: they never run into each other.
- **How it is drawn.** Cars, wheels and pieces of track are copies of a few small shapes (`src/renderer/copies.rs`), drawn by the same
  pipelines as furniture, so the street's own light falls on them. A bend is laid in short straight pieces. Nothing about them stops
  a foot: they are light, and people walk through them.
- **Where it ends.** The trains come up out of the ground 26 m off, the track 14 m off (`seen_m`, `track_m`) and the other lines about
  18 m off; beyond, and on Simplified, the flat lines lie as before. Nothing stands on a line's name.
- **Each leaf in its place.** Leaves, stones, houses and fish are numbered by the metres left to the door, and the number deals each its
  look, its size and how it is turned (`living_strips.rs`). So nothing is kept or sent, and everybody sees the same one.
- **Real or show.** The file holds both sets of numbers (`real`: a train every 14 m at 0.2 m a second; `show`: every 7 m at 0.34), and
  `uses` says which. Show is what ships. One setting in the app for all effects is still to come.
- **Reduce motion**: everything stands still and no steam comes out.
- **In Notepad.** `data/marks/living.ron` is every part of every car in the meters of a real railroad, and of everything else in
  centimeters: blocks, turned shapes, leaves, twisted stems, bolts and strewn stones, with what each is painted with. A new car or a
  new animal is a few lines, and it is on the street when the file is saved.

### Colored glass over the avenues

Built and seen in the game 2026-12-26. Over the avenues of the town centres, Main Street first, a thin wire goes from every lamp to
the next one across and back again, all the way along, and on it hang water lilies, bells, moons, stars and drops of colored glass,
40 to 48 cm wide. By day the light comes through them and lies on the paving in their colors; after dark each is a small lantern with a
soft pool of its color under it. They sway a little, each in its own time.

- **From lamp to lamp**, so nothing new stands in the street: the two rows of lamps are staggered, and the wire zigzags between them
  (`StreetLamps::across`). Its lowest piece hangs 2.9 m over the street or higher; the file refuses less than 2.8 m for the wire.
- **`strings` in `data/marks/living.ron`**: how high, how far apart, how they sway, which pieces and which pairs of colors. The pieces are
  `things` of the same file, made of the same parts as the little trains. The glass is white there and each piece is dyed
  (`engine/living_strings.rs`).
- **The light on the ground** is a mark for each piece, shape `Light` in `data/marks/kinds.ron`: it dyes what the day's light shows, and
  after dark it sends the lantern's own (`mark_light` in `87-marks.wgsl`). It lies on the grounds of streets alone, so a person or a bench
  under the glass is not dyed.
- **Real or show.** The ship's light comes from a strip 600 m wide, so a real pane this small would throw a faint wide blur and no clear
  spot: that is `real`, with fewer and smaller pieces. `show` has clear spots, a little brighter than the day around them.
- **Never a flicker**: a piece takes two seconds or more to sway there and back, and the file cannot say less. With Reduce motion they hang
  still.
- **Everybody aboard sees the same glass**: which piece hangs where comes from the avenue and the place along it. Nothing is kept or sent.
- **Budget, stated before it was built**, looking down an avenue: 500 copies in 20 draws, 0.1 ms of processor time and 0.2 ms of graphics
  time; 80 marks. The avenue with its glass took no longer than Main Street without: 51.7 ms a frame at noon and 55.2 at 20:00, beside 51.2 and
  55.1 (2026-12-26). Not measured alone.

## Chalk and paint

Children draw on the ship's quiet streets with chalk: suns, houses, a rocket, a hopscotch, a greeting in English and in
Chinese. Others come with spray cans: fat words with a rim and a fade, a great flower. The operator, 2026-12-24: "Like glow in
the dark chalk and graffiti."

- **A drawing is strokes, in metres.** `data/art/drawings.ron` lists each one's lines, curves, rounds and words with the
  color and how hard the stick is pressed; `data/art/letters.ron` has the letters, strokes too. `humanity-art` draws them as
  a hand does: a line wanders a little, is pressed harder here than there, and a filled shape is rubbed to and fro. A can
  covers evenly, soft at the edge, with a mist of drops round it (`can`, `fade`). The same picture comes out on every
  computer, so nothing is sent and no picture file ships. It is done once, beside the game.
- **Chalk catches on the grains.** Near, the shader lets the chalk lie on the tops of the road's grain and not in its
  hollows; far off, where the grains are smaller than a pixel, it is the same amount of chalk as an even film
  (`art_grain`; a test holds the two equal).
- **Where, and for how long.** `art` in `paths.ron`: a place every 12 m along the middle of the round streets and at the
  edge of the roads along the ring, of which a share is painted and a larger one chalked. A place's own number and the ship's date
  deal the drawing, so everybody aboard sees the same one. Feet wear chalk for seven days and paint for 28, and then
  somebody draws another; each place has its own day.
- **Some of it glows after dark** and fades through the night as the stones do. Words are never mirrored, other
  drawings may be.
- **Kind words only**, and no names or marks of real companies.

### Papers on the notice boards

Along the towns' avenues stand notice boards (ship-network.md section 4), and since 2027-01-01 something hangs on them: a lost
cat with slips to tear off, a concert, seeds to swap, a child's drawing of home, bicycles mended, a pie, a game on the green,
somebody's key, a note with an answer under it, and a map of the streets round the board.

- **Pictures, not words,** so that everybody can read them and nothing waits for a translation. What looks like writing is a
  scribble (`Scribble`). No brands, no real people, nothing to buy.
- **A paper is strokes too.** `data/art/papers.ron` is a file like `drawings.ron`, with a `sheet` to draw on and a `pen` beside
  the chalk and the can: even, with a sharp edge, for what is printed. The child's drawing is chalk strokes, which pass for crayon.
- **Which hang where** is `data/art/boards.ron`: six sets of eleven to thirteen papers, each with its place, its turn, its size
  and its pin. One that hangs over another lies over it, and the foot of a sheet comes a centimeter off the cork. A board's
  place deals its sets, another on each side, and two boards in a row never have the same (a test walks the avenues).
- **The map** is drawn from the ship's own, for the board nearest to you: homes, parks, the town's places, and a red dot where you
  stand. What lies before you is up. It is drawn again when another board is the nearest.
- **What it costs:** one picture of all papers (16 MB with its smaller copies) and the map's 1 MB, 1,400 triangles in 2 draws for a
  board in view, to 40 m. `humanity-art::boards` makes the picture and the sheets, `src/engine/board_papers.rs` hangs them. With
  Surface marks off the cork is empty.

### Signs of use

Where people sit, drink, read and throw things away, the paving shows it (2027-01-01): the stone is polished where shoes rest before
a bench, a few crumbs and now and then a spilled coffee lie there, drops lie round a tap, and before a notice board two worn places say
where one stands to read. `data/marks/used.ron` has it by machine, each row a kind of mark, where it lies, how many and how likely; where
a thing stands deals its own, so everybody aboard sees the same. Only on paving: a bench in the grass of a street has none
(`src/engine/signs_of_use.rs`). They are marks like the others and come out of the same number of them.

## Settings and modes

Settings > Graphics > Surface marks: Full (512 marks to 60 m, and all eight layers of the mosaic), Detailed (256 to 40 m, six layers), both with
the living lines, Simplified (128 to 20 m, three layers), Off (nothing is worked out, and grass on a planet stands still). The page names the layers of the level you are on. The
lines over the stones, the drawings and the grass beside the streets are the same on every level but Off. The dev request `{"marks":"off"}` is the red twin.

## What it costs

On the RTX 4070 at 2560 x 1440, off, on and off again in one running game with a few dozen marks in view: 0.0 to 0.2 ms, which
is no more than the readings differ by themselves. (Measured 2026-12-23; not yet with all 512.)

Only the grounds a street can lie on carry the stones, the lines, the paint and the drawings in their shader (2026-12-26): a pipeline of
their own (`pipeline::PAVED`, `HAS_PAVING`) for the floors of the home's ship and the rings' ground, soil and lawns
(`Material::paved`, set where those materials are made), drawn after whatever stands on them. Before that every wall, thing and plant
carried them, and the empty square at 20:00 took 74 to 76 ms a picture where it had taken 45 (BUG-840). Paintings on
walls need no flag: they are sheets of their own (home-grid.md, "Murals").

**Measured on Main Street in the game (2026-12-26, 2560x1440, Full): all of the street's art together takes 6.5 ms of a frame of 51.2 ms at
noon and 8.5 of 55.1 at 20:00**, the stones, the paint, the five layers among the stones, the drawings and the living lines. The stones and
the roads' paint were 4.7 ms before, so the layers and the lines are 2 to 4 together, as guessed.

The living lines' budget, stated before they were built: 0.5 ms of processor time and 1.0 ms of graphics time with all five in view,
5 MB of shapes. They are in the street's measured sum above, not measured alone. Everything has a second, simpler shape for more than `fine_m` (4.5 m) away: fewer sides, a third of
the pebbles, no veins. That took a street with all five lines from 8.9 million triangles to under 2 million, which a test holds.

In a crowd on the town square they took about 3 ms of the main thread (profile of 2027-01-01, build c7fdf26758), six times the
budget. Two thirds of it was asking where on the ring's floor each point stands, for every point of every street near, one every
5 cm, before most of them were left out as too far off. Since then only the part of a street within reach of the eye is looked at
(`Tracks::near_part`), and the turn of the floor's plate is worked out once for what lies on it (`NearStreet::on_plate`). Nothing is
kept from one picture to the next. Not measured again yet.

The drawings take 8 MB of video memory for good (`ART_BYTES`), written once. A pixel on a drawing reads four to sixteen dots of it.

## Rules

- A mark is the picture only. Prints are neither saved nor sent: each player's game leaves its own.
- A new kind is a row in `kinds.ron`; only a new SHAPE is code (`mark_shape`, and `Shape`).
- Marks lie on things that stay put. People, screens, the sea and what is seen through take none.

## Not built yet

- Marks people make themselves (paint, chalk, a poster or a sign). Painted art on walls is no mark but a sheet of its own (home-grid.md,
  "Murals").
- Signs laid in glowing stones.
- Ferns, mushrooms and trees that glow, and a night garden with fireflies.
- Blood, bullet marks and blade cuts: combat says where it hit, nothing asks for a mark there yet.
- Prints of animals and tyres made as they move, and grass that parts for them; other players' prints when their feet are not solved.
- Marks on things that move (a vehicle's mud).
- Colored light on people and benches under the glass over the avenues.

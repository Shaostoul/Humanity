# Snow: lying deep, trodden, and played with

Code: `src/engine/snow.rs` (where its squares are, making and drawing them), `src/engine/snow_field.rs` (how it lies, the holes, the
shape), `assets/shaders/pbr/84-ground-cover.wgsl` (the white on everything else, no snow under a roof),
`crates/humanity-systems/src/ground_cover.rs` (how much lies there). Data: `data/weather/snow.ron` (the shape), `data/weather/ground_cover.ron`
(falling and thawing). Both reload live.

Operator, 2026-12-24: "It'd be cool to have snow pile up and be able to be turned into snowballs and snow men and igloos."

## a. Depth and holes (built and seen in the game 2026-12-26)

- **How deep it is** is what fell less what thawed at the place you are (docs/design/open-sky.md). Under 3 cm (`from_m`) it is white
  ground with prints on it, as before.
- **From 3 cm on the ground round you has a surface of snow over it**, that high, in the long low waves that wind leaves. Your feet go to
  the ground, so you stand in it, and so does everything else that stands on the ground: stones, stems and fences are up to their height
  in it. It thins out on slopes and none lies on cliffs, on the sea or under a roof.
- **Every step presses a hole**, yours, other people's and the crew's, however fast somebody runs and however few frames a second there
  are: steps are counted by the stride (`Animator::steps`), not by whether a foot is seen on the ground. The hole is the shape of a sole, 80% of the way down, with sloping sides and a
  pushed-up edge. New snow fills it; the last 400 squares of 2 m with holes in them are kept.
- **Squares**: the surface is made of squares 2 to 32 m wide, the finest (3 cm a face) within a few metres of the eye, the coarsest
  (1 m) out to 130 m. A square gives way to its four quarters once all four are made, so there is never a gap, and each has a border
  hanging down. A foot makes one or two squares anew, on heights of the ground that are kept.
- **Shadows**: near you the Sun draws the shade in the holes and behind the waves (the near sun view); it is no roof over the grass that
  stands in it, so it is left out of the views that ask how open a place is (`local_shadows.rs`).
- **It glitters**: within some six metres three spots of 6 mm in ten have a flake that lies like a little mirror, each its own way, and is
  seen where it sends the Sun to the eye (`84-ground-cover.wgsl`, `flake_lies`), on all snow, thin or deep. The others stay snow:
  turned as well, they were dark specks (seen in the game, 2026-12-26).
- **Nobody is a roof**: deep snow has no surface under a roof, and the view straight down that says so has no people in it
  (`local_shadows.rs`, `body_sets`): a square hole went along with whoever walked.
- **Picture only**: each game works the holes out from the feet it sees. Nothing is sent or saved.
- **Two modes**: with Settings > Graphics > Surface marks at "Simplified" or off the ground is only white, with prints on it at
  "Simplified": no surface and no holes.

Published basis: a field of heights that feet press down, drawn as a finely divided surface near the eye, as described for Batman: Arkham Origins (Barré-Brisebois,
GDC 2014) and Rise of the Tomb Raider (Michels and Sikachev, GPU Pro 7, 2016). Ours is made on the processor, for few feet and full physics
of its own shape; no code of theirs is used.

## Not yet

- Drifts behind walls and in corners, by the wind; snow on a lake's ice; car and wheel tracks; a shovel that clears it.
- Walking in it: slower and more tiring the deeper it is.
- The blue that comes through the edge of a hole.
- **b. Snowballs**: hold F on snow, throw. A hit leaves a white mark and knocks a hat off, nothing worse. Peaceful too.
- **c. Rolling**: push a ball; it grows with what it picks up and leaves a bare track. Three on top of each other are a snowman, dressed with
  what you carry.
- **d. Igloo**: blocks cut from hard snow, laid in a rising spiral, warm inside from body heat, with an air hole. A real survival skill,
  so its facts are looked up in good sources first.
- **e. Hail, and a wall of dust** rolling in. Planets only.
- **f. In the ship**: gentle rain at night, and a snow park, one a ring.

## Far trees

A tree farther off than its model is one flat card that is lit as a whole crown. Snow lies on part of it: on boughs, more on the upper ones, and
where a bough ends against the sky (`snow_on_card`); a wood a kilometer off and more shows four tenths of it. Until 2026-12-26 the whole card
was white, and behind the snowy trees near by stood one gray band.

## Snow caps

**State (2026-12-27): built, on the branch `claude/effects-together`, not yet seen in the game.** Asked for by the operator: "We could also probably add snow caps to the mountains."

What falls today is the weather's snow (`ground_cover.rs`). What lies for weeks on mountains and winter plains is this. The two are added.

**The rule** (`crates/humanity-systems/src/lasting_snow.rs`, numbers with their sources in `data/weather/lasting_snow.ron`). For every 2.5
degrees of the Earth a year of snow is kept like an account: what falls in cold air is put in, what warm days thaw is taken out (a melt for
each degree over freezing, Hock 1999, and more the higher the Sun stands at noon, as in the US weather service's SNOW-17). What is left at a height is the snow there. From that come two heights for each cell and day: where
patches begin, and where it covers everything. Where the account never empties, a glacier can live.

**Measured and worked out.** `scripts/climate-grid.js` makes `data/environment/earth_climate_grid.csv` (575 KB) from four files of NOAA's
NCEP/NCAR Reanalysis 1, monthly means 1991 to 2020: air near the ground and at about 1,500, 3,000 and 5,500 m, rain, and the height of the land. The cells are some 200 km wide, far wider than a mountain, so the air at a
summit is taken from its own height between those levels and not from the cell's ground. Worked out by us, by trying some thousands of sets of
numbers against 18 ranges, Paradise on Mount Rainier and ten cities: how much more a mountain catches than the plain, that showers of hot lands
do not leave more on the heights, how much colder slopes are than the air round them. And by eye: the ragged edge, and how much lower snow
reaches in the shade.

| Snow lies all year above | Measured | Here |
|---|---|---|
| Mount Rainier | 2,060 m | 2,260 m |
| South Cascade Glacier | 1,900 | 2,010 |
| The Alps | 2,950 | 3,000 |
| Alaska (Gulkana) | 1,770 | 1,750 |
| Sweden (Storglaciaren) | 1,450 | 1,510 |
| Svalbard | 300 | 500 |
| Himalaya (Cho Oyu) | 5,900 | 5,510 |
| Ecuador (Cotopaxi) | 5,000 | 5,260 |

In late December snow begins at some 780 m in the Olympics and on Mount Rainier and covers everything from 950; Silverdale, at the sea, is green.
Farthest off: west Greenland (750 m and not 1,500) and the Tien Shan (4,500 and not 4,050).

**Drawing it** (`assets/shaders/pbr/84-lasting-snow.wgsl`). A pixel asks only where it is: straight up there in the planet's frame, and how
far from its middle. So orbit, far ground and the ground at your feet get one answer. The edge goes up and down in hollows of 2,200, 500 and
110 m; the ones a pixel is too wide to show make the edge soft there. Steep rock stays bare by the rule all snow has. The table lies at the
end of the marks' buffer, some 42 KB, written when the day changes. The processor adds the same depth where the player stands, so the deep
snow and its footprints follow.

**Held against** (`lasting_snow_tests.rs`, both of them, and the pictures `snow_world` and `snow_mountain`): the measured height glaciers
live at, from Cotopaxi to Svalbard; Paradise month by month; Silverdale, London and Tokyo green in winter; Moscow and Yakutsk white; and the
high plains of Tibet and Bolivia brown in summer; the fall and summer air at the line against the curve Ohmura, Kasser and Funk found for 70 glaciers (1992).

**What it does not do.** Glacier tongues that flow far below their snow line; snow blown off ridges; sea ice. The August picture of the
Earth has its own white, so the southern half keeps some winter snow in every month. Only the Earth has a table.

## Cost

About sixty to a hundred squares, some 300,000 triangles, and up to three squares made in a frame (a step: one or two). Nothing while no
snow lies. In the game (2026-12-26, 2560x1440) a whole frame took 36.5 ms on open snow and 50.3 in a snowy forest; not measured alone.

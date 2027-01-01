# Effects

Each `.ron` file here is one effect: what is seen and heard when something happens. Open one in
Notepad, change a number and save it while the game runs, and the effect changes on the spot. A file
with a mistake in it is not used; the game's log says what is wrong and the effect stays as it was. A new
file is a new effect, and it gets a stand on the effects row by itself (turn Developer mode on and walk
along the first street outside your home).

What starts each effect is in `../effects_when.ron`. What "Surprise me" deals to a cloud of stars is in `../cloud_dice.ron`.

## The file

| Line | What it means |
|---|---|
| `lasts_s` | How long it lasts, in seconds. 0 goes on until what started it stops |
| `layers` | Everything it does, a list of the kinds below |
| `still` | What it is with Reduce motion or Soften flashes on: `AsItIs`, or `Instead([...])` with layers of its own. A file without it is not used |

Every layer may say `at_s`, how many seconds after the start it begins; `for_s`, for how many seconds it
goes on (0 is to the end); and `from`, where: (sideways, up, the way the effect points), in metres.
Colours are (red, green, blue), 0 to 1. A list such as `strength: [0.0, 1.0, 0.5, 0.0]` is how something
changes through its time, in as many steps as you like, evenly spaced.

However a file is written, the screen never flashes more than three times in a second. The game lets two flashes
through in a second (one with Reduce motion or Soften flashes on), since one light that fades beside another that still comes up makes a
third; a light or a burst that would be one more is left out, and its sound still comes. So an effect is drawn whole
when it flashes twice in a second at most: each thing in it that grows is a flash for as long as it grows and a second
more, and all its lights that come up together are one. What moves in an effect never makes a place flicker either:
lines, patches, beads and a trail that goes round pass one point at most once in three seconds, and a bolt takes that
long to go over into its next way. What asks for more goes that fast and no faster.

## The kinds of layer

**Particles**: a row of `../particles.ron`, sent out from here. On the effects row it is seen on this
effect's stand, whose panel opens it. `effect` is the row's name; `amount`, `size`
and `speed` multiply its own, and `tint` multiplies its colours.

**Light**: falls on the walls, the floor and the people, as a lamp's does. `color`; `power` (240 lumens
each: a ceiling lamp is about 6); `reach_m`; `strength` through its time; `waver`, how much it flickers (0.045 at most).

**Water**: a fountain of `../water/fountains.ron`, by `fountain`: water that is thrown, falls and lands in its pool.
`runs` is whether its spouts are open (`true`); shut, its water lies still. How high it goes and how the water looks is in
that file.

**Sound**: one of `../sounds.toml`, by `id`, once, quieter the farther away it is.

**Surface**: something that glows. What is left out is as in the last column.

| Line | What it means | |
|---|---|---|
| `form` | `Ball`, `Dome`, `Tube`, `Box`, `Sheet` (upright), `Disc` or `Ring` (both flat on the floor) | `Ball` |
| `size` | Metres across: (sideways, up, the way it points) | 1, 1, 1 |
| `grow` | Its size through its time, a part of `size` | whole |
| `flare` | A tube's top beside its foot: 1 is as wide, 2 twice as wide | 1 |
| `rise_s` | How long one that goes on takes to come up, in seconds | 0 |
| `turns` | How many times it turns round in a second | 0 |
| `color`, `edge_color` | Its face; and its edge, where it touches something and where it is struck | white |
| `light` | How bright all of it is | 1 |
| `covers` | How much it hides what is behind it: 0 only adds light, 1 is solid | 0 |
| `face`, `edge` | How strong its face is, and its edge | 0.15, 1 |
| `edge_width` | How far in from the edge that goes, 0 to 1 | 0.4 |
| `top` | How strong a tube's or a dome's top is beside its foot | 1 |
| `touch_m` | It glows within this many metres of a wall or a floor it goes through | 0 |
| `lines`, `lines_speed` | Lines across it: how many in a metre, and how fast they climb, metres a second | 0 |
| `uneven`, `uneven_m`, `uneven_speed` | Patches over it: how strong (0 to 1), how big in metres, how fast they drift | 0, 0.4, 0 |
| `strength` | How strong it is through its time | whole |
| `gone` | How much of it is eaten away through its time, with a glowing edge where it goes | none |
| `filled` | How far round it is there through its time, from the way it points and on as a clock's hands go: a ring that fills as a key is held down. Not beside `gone` | all round |
| `rainbow` | How much of its light is the rainbow's colours, one after another round it, 0 to 1 | 0 |

**Beam**: a line from `from` to `to`. The game may end it somewhere else (at whom it hits). `width_m`,
`color`, `light`, `covers`, `strength` and `rise_s` as above. `jagged` makes it lightning: how far it strays, a part
of its length (0.15 is a bolt). `forks` is how many thinner ones leave it, `again_s` how often it goes over into
a new way. `beads` is how many bright spots there are in a metre of it, and `beads_speed` how fast they run.

**Trail**: what a moving thing leaves behind it. `lasts_s` is how long a piece of it is seen; `width_m`, `color`,
`light`, `covers` and `strength` as above. With `circle_m` and `circle_s` its head goes round in a circle: how far
out, and how many seconds once round takes.

**Bend**: something that bends the picture behind it. `kind` is `Wave` (a shockwave), `Haze` (hot air, rising
from its place) or `Pull` (a heavy thing: what is behind it is seen spread outward round it). `size_m` is how big it is, `push` how far it bends, a part of its size
(0.5 at most); `grow`, `strength` and `rise_s` as above. There is none with Reduce motion on, and none at the
Light level of Settings, Graphics, Effects.

**Smoke**: a thick smoke with tiny stars in it. It trails what moves, catches up when that slows, and lies round the feet of
who stands. Each puff leaves when the one before it has gone, so a smoke never begins or ends at once.

| Line | What it means | When it is left out |
|---|---|---|
| `color` | The smoke itself, as light shows it | dark purple |
| `edge_color`, `edge_light` | The glow of its thin edges, and how bright (0 to 20) | violet, 0.17 |
| `behind_light` | Soft light from behind it and below, as a planet's and the stars' is, so that all of its outline shows before black space: a share of the strongest light there, 0 to 1 | 0.2 |
| `thick` | How much it hides: 2 is a haze, 8 dense, 20 black | 8 |
| `lasts_s`, `streams` | How long a puff stays, and how fast it goes back at full speed, metres a second: together the length of the trail | 2.6, 4 |
| `wide_m`, `widens_m` | How wide a puff is when it leaves, and how much wider it gets, metres | 0.36, 0.6 |
| `curls`, `turns` | How much it curls (0 to 2), and how fast it goes round one who stands (0 to 3) | 1, 1 |
| `finer` | How many times finer its billows are, a whole number from 1 to 6 | 1 |
| `carried`, `slows_s` | How much of the speed a puff takes along (0 to 1), and how soon it comes to rest, seconds | 0.55, 0.55 |
| `wisps` | How much comes off the skin in thin wisps, 0 to 4 | 1 |
| `stars`, `star_color`, `star_light`, `star_m` | How many tiny stars, their color, how bright they are and how big, metres | 3200, white, 9, 0.006 |
| `clear_m` | How near the eye there is none of it, metres | 0.45 |
| `own_hides` | How much of your view the smoke off your own body may hide from you, at most (0 to 1) | 0.4 |
| `most_light` | How bright the light on it may be for your eyes before it is held back: daylight is 3 to 4. In black space your eyes open wide for the dark, and without this the Sun burns the smoke out to pink (0.1 to 1000) | 4 |
| `shape` | What the smoke has the shape of. `Trail`: nothing, it only trails. `Body`: the body it comes off, with its hair and clothes, and no skin is drawn. `Star`: a ball round one bright star, for who has no body yet. `Inside`: dark billows all round the eye, and a doorway of white light that holds them off | Trail |
| `bulges_m` | How far the billows of a shape bulge out of it, metres (0.01 to 0.6) | 0.06 |
| `flows` | How fast the stars of a shape run in their streams, 0 to 3 | 1 |
| `inner_light` | How brightly those stars light the smoke from within, 0 to 20 | 1 |
| `room_light` | How brightly eight gatherings of them light the walls and the floor: 1 is a lamp of 240 lumens for each (0 to 2) | 0 |
| `heart` | How bright the star in the middle of a ball, or the doorway, is beside one gathering, 0 to 100 | 3 |
| `cloud`, `billows` | How much cloud there is and how big its billows are, each 1 as the other lines have it (0.3 to 2.5, 0.4 to 3) | 1, 1 |
| `glow`, `moves` | All of its light together, and how fast it all moves, each 1 as the other lines have it (0 to 5, 0.05 to 3) | 1, 1 |
| `steady` | Up to 12 stars that keep their places, each for a page of the app: `(id: "chat", height: 0.8, round: 0.24, size: 1.1, color: (0.55, 0.80, 1.35))`. `height` is 0 at the feet and 1 at the head, `round` is in whole turns from the way it faces (0.25 is its left) | none |

**Flames**: a fire with a body, which you can walk round: its flames, the glow of the wood and the ground in it, and its
own smoke, lit from below. It stands on `from` and rises the way the effect's place does. It has two sets of numbers,
`show` and `real`, and `uses` says which one is played: `Show`, livelier than life, or `Real`, as it would be.

| Line | What it means | When it is left out |
|---|---|---|
| `uses` | `Show` or `Real` | `Show` |
| `hot`, `cool`, `foot` | The colors of its hottest parts, of its tips and edges, and of the thin edge at its foot. Copper in the wood makes them green | orange, red, blue |
| `rise_s` | How long it takes to catch, seconds | 1.5 |
| `wide_m`, `tall_m` | In each set: from its middle to its edge, and how high its tallest flame reaches, metres | 0.42, 1 |
| `pace` | How fast its gas rises, metres a second, at most 2.6 times its width, so that it never flickers too fast | 0.8 |
| `curl` | How much its flames bend and tear: 0 is a still cone, 1 a fire in calm air, 3 a wild one | 1 |
| `light` | How bright its flames are | 1 |
| `smoke`, `smoke_m` | How thick its smoke is (0 is none), and how high it goes, metres | 0.5, 3 |
| `coals` | How strongly what lies in it glows in its cracks | 1 |

It gives no light to the room by itself: put a **Light** beside it.

**Wave**: a wave of pressure that runs out from `from` and pushes the smoke of every effect away. `reach_m` is how far it
runs, `grow` how much of that through its time, `strong` how hard it pushes, `ahead_m` and `behind_m` how wide its edge
fades to either side, and `ripples` how many softer ones follow it. `color` and `light` are a light that comes with it, on the
smoke only. To see the wave itself, give the effect a **Bend** of the kind `Wave` that grows the same way. There is none
with Reduce motion on.

**Look**: one of `../looks.ron` on the whole picture, for whoever stands in the effect. `look` is its name,
`within_m` how far from the middle they may stand, `strength` how much of it through its time, and `rise_s` how
many seconds one that goes on takes to come up. `own: true` keeps it to whoever the effect happens to: somebody beside
them does not have it.

Used by: `src/renderer/effect_player.rs`, `src/renderer/effect_shapes.rs`, `src/renderer/effect_bend.rs`,
`src/renderer/smoke.rs`, `src/renderer/effect_flames.rs`, `src/renderer/effect_looks.rs`.

# Effects

Each `.ron` file here is one effect: what is seen and heard when something happens. Open one in
Notepad, change a number and save it while the game runs, and the effect changes on the spot. A file
with a mistake in it is not used; the game's log says what is wrong and the effect stays as it was. A new
file is a new effect, and it gets a stand on the effects row by itself (turn Developer mode on and walk
along the first street outside your home).

What starts each effect is in `../effects_when.ron`.

## The file

| Line | What it means |
|---|---|
| `lasts_s` | How long it lasts, in seconds. 0 goes on until what started it stops |
| `layers` | Everything it does, a list of the kinds below |
| `still` | What it is with Reduce motion on: `AsItIs`, or `Instead([...])` with layers of its own. A file without it is not used |

Every layer may say `at_s`, how many seconds after the start it begins; `for_s`, for how many seconds it
goes on (0 is to the end); and `from`, where: (sideways, up, the way the effect points), in metres.
Colours are (red, green, blue), 0 to 1. A list such as `strength: [0.0, 1.0, 0.5, 0.0]` is how something
changes through its time, in as many steps as you like, evenly spaced.

However a file is written, the screen never flashes more than three times in a second. The game lets two flashes
through in a second (one with Reduce motion on), since one light that fades beside another that still comes up makes a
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

**Look**: one of `../looks.ron` on the whole picture, for whoever stands in the effect. `look` is its name,
`within_m` how far from the middle they may stand, and `strength` how much of it through its time.

Used by: `src/renderer/effect_player.rs`, `src/renderer/effect_shapes.rs`, `src/renderer/effect_bend.rs`,
`src/renderer/effect_looks.rs`.

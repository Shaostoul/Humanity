# Making a visual effect

**Checked against the code 2026-12-22:** the player of effect files
(`src/renderer/effect_player.rs`), what starts each effect (`src/engine/effects.rs`), the particles
(`src/renderer/particle_defs.rs`), the looks (`src/renderer/effect_looks.rs`) and the row on the
first street (`src/engine/effects_row.rs`). **Again 2026-12-26:** how many effects fit on the street, and the lines
the section "More that a file can do" names (`data/effects/README.md`, `data/particles.ron`, `data/effects_when.ron`).

This guide shows how to change what a campfire, a welding torch or a spell looks like, how to make
an effect of your own, and how to have something in the game start it. You do not need any
programming experience.

If you have never changed one of the app's files before, read
[Modding basics](/library#modding-basics) first: it explains where your data folder is and how to edit
a file safely.

## What an effect is

An effect is one text file in `effects/` in your data folder. `effects/campfire.ron` is the
campfire: a list of what it does, called its *layers*. This one has flames with
their smoke, a few sparks, a light that falls on the ground around it, and hot air that makes what is behind it waver.

| File (in your data folder) | What it holds |
|---|---|
| `effects/<name>.ron` | One effect. `effects/README.md` beside them says what every line means. |
| `particles.ron` | The kinds of particle: how smoke, sparks or snow come out, move and look. An effect sends them out by name. |
| `effects/pictures/<name>.png` | The picture a particle wears. |
| `effects_when.ron` | What in the game starts which effect. |
| `looks.ron` | Looks for the whole picture, such as Cartoon and Night glasses (Settings > Graphics > Look), and the line round what you can use. |

The game reads all of these again the moment you save them.

Settings > Graphics has a **Colour look** too (Warm, Cool, Soft, Vivid, Old photograph). That one only finishes the colours,
as a photographer does, and does not redraw the world. Its file is `lighting/picture_looks.ron`
([Tuning numbers](/library#tuning-numbers)).

## See them all

1. In **Settings > Gameplay**, set the play mode to **Dev**.
2. Walk out of your home's gate onto the first street. The effects stand there, each with its name on a
   sign, three times: calm, as it is, and strong. There are more than fit, so they come in parts: use the first stand by
   the gate, **More effects**, to see the next ones.
3. Stand at one and press the use key (E, unless you changed it). A panel opens that changes the
   effect while it runs. **Save** writes your change into the effect's file, and **Put back** undoes
   what you have not saved. **Try it on me** plays it round you at its full size.

If all you want is a bigger campfire, that panel is enough. The rest of this guide is about the files.

## A first change: a green campfire

1. **Open `effects/campfire.ron`** with Notepad.
2. **Find the light's colour:** `color: (1.0, 0.55, 0.22),`. The three numbers are red, green and
   blue, each 0 to 1.
3. **Change it to `color: (0.3, 1.0, 0.4),`** and save. The ground round every campfire turns green
   at once.
4. **Color the flames too:** under the line `Flames(`, add a line
   `hot: (0.65, 1.0, 0.75), cool: (0.03, 0.8, 0.25),` and save. `hot` is the color of the flames
   where they are hottest, `cool` the color of their tips. Copper burns like this.

The two lines `show` and `real` are the same fire twice: livelier than life, and as it would be.
`uses: Show,` picks the first. Write `Real` there to see the other.

## Make one of your own

1. **Copy `effects/campfire.ron`** in the same folder and name the copy `green_fire.ron`. Use small
   letters, numbers and `_`. The name may not be one that `particles.ron` already has.
2. **Change it.** Take layers out, add others: `effects/README.md` lists all eleven kinds
   (particles, light, sound, surface, beam, trail, bend, smoke, flames, wave and look) and what each of their lines does.
3. **Save it.** It has a stand of its own on the street right away.

Two lines matter in every effect:

- **`lasts_s`** is how long it lasts, in seconds. `0.0` goes on until what started it stops, which is right
  for a fire. An explosion has a number, such as `2.5`.
- **`still`** is what people see who have Reduce motion or Soften flashes on (Settings, Basics), because
  moving pictures make some people ill and bright flashes trouble others. `AsItIs` says the effect is calm enough as it stands. `Instead([...])` gives other
  layers to play in its place, for example only the light. A file without this line is not used.

## More that a file can do

The files named here ship with the game, so you can open them and see the rest.

- **When each layer plays.** `at_s` is how many seconds after the start it begins, and `for_s` for how long it goes on. In
  `blast.ron`, `Particles(effect: "smoke", at_s: 0.15, for_s: 0.8, ...)` lets the smoke come just after the flash.
- **How strong it is through its time.** `strength: [1.0, 0.55, 0.25, 0.08, 0.0]` fades a light away: the numbers are
  spread evenly over its time.
- **How much of a kind of particle.** `amount`, `size` and `speed` multiply what `particles.ron` says: `amount: 2.0` is
  twice as many.
- **How bright a light is.** `power` counts in steps of 240 lumens (a ceiling lamp is about 6), and `reach_m` is how far it
  goes, in metres.
- **Something that glows**, such as the ball of `shield.ron`: a Surface has a `form` (Ball, Dome, Tube, Box, Sheet, Disc or
  Ring), a `size`, a `color` and an `edge_color`. `lines` draws lines across it, `uneven` lets patches drift over it, `grow`
  is its size through its time, and `gone` eats it away.
- **A line from one place to another**, such as `bolt.ron`: a Beam goes `from` one place `to` another. `jagged: 0.1` makes it
  lightning, `forks` gives it branches, and `beads` lets bright spots run along it.
- **Bending what is behind it**, such as the hot air of `campfire.ron`: a Bend is a `Wave`, a `Haze` or a `Pull`, and `push`
  is how far it bends.

In `particles.ron`, `gravity` lifts particles or lets them fall, `drag` is how fast the air slows them, `swirl` makes them
eddy, `bounce` lets them jump from the floor, `spin` turns them, and `covers` says whether they hide what is behind them,
like smoke, or only add light, like a spark. `burst` sends that many out at once, `soft_m` lets them fade near a wall, and
`streak_stretch` draws them as streaks.

## Have something start it

`effects_when.ron` says what starts each effect. To give every campfire your green fire, find this
line in it:

```
"campfire": (effect: "campfire", from: (0.0, 0.03, 0.0)),
```

and change the second `campfire` to `green_fire`. The first is the thing that burns, the second is the
effect. `from` is where on the thing it plays: metres sideways, up and forward.

Each list in the file is one way to start an effect:

| List | It plays | The name in front is |
|---|---|---|
| `burning` | while the thing burns | a built piece, such as `campfire` |
| `building` | while it is being built or mended | a built piece, or its category, such as `machine` |
| `running` | while it is switched on | a machine's type, such as `aquaponic_tank` |
| `working` | while something is being made at it | a machine's type, such as `metal_printer` |
| `moving` | while it drives | a vehicle's item id, such as `truck_pickup_0` |
| `open` | while a teleporter leads somewhere | `teleporter` |
| `once` | once, when it happens | an ability's id, what an ability does, such as `heal` or `fire`, or `wake`, `leave` and `arrive` |

So to give another vehicle an exhaust, copy the pickup's line in `moving`, change the name in front to that vehicle's item
id, and move `from` to its tailpipe. A thing the file has no list for cannot start an effect without a developer.

## A picture of your own

A particle's picture is a PNG with a see-through background. Draw it in white and the effect
colours it; draw it in colours and they show too. A square picture is one page. A picture four times as wide as
it is tall is four pages, played in order over each particle's life, which is how flames lick.

Put it in `effects/pictures/`, then name it in `particles.ron`, without `.png`: `picture: "my_star",`.

## What the game will not do, whatever a file says

- **No more than three flashes in a second, on the whole screen.** Faster flashing can cause seizures in some
  people. The flash that would be the fourth is left out, and its sound still comes.
- **Nothing that flickers.** Lines, patches and beads go past a point at most three times a second, however fast a
  file sends them, and a bolt goes over into its new way in no less than a third of a second.
- **No bending with Reduce motion or Soften flashes on, and no streaks with Reduce motion on.**
- **No fewer controls for a weaker computer:** Settings > Graphics > Effects has a Light level that draws every
  effect more simply, so you do not need to make a second version.

## If something goes wrong

**Nothing changed after you saved.** The file has a mistake in it, and the effect stays as it was. Open
`game.log` ([Modding basics](/library#modding-basics), section 4) and look for the file's name: the line says
what is wrong, for example `there is no "smok" in data/particles.ron`.

**My effect is not on the street.** Its file was not read (see above), or the play mode is not **Dev**, or
**Show the effects row** is off on the Dev page.

**It is on the street and never in the game.** Nothing starts it: see "Have something start it".

**It goes off once and never stops, or stops at once.** Look at `lasts_s`.

To give your effect to other people, see [Sharing a mod](/library#sharing-a-mod).

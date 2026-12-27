# Surface finishes: skin, cloth, clear coats, eyes and hair

Code: `src/renderer/surface_finishes.rs`, `src/engine/eyes.rs`, `crates/humanity-animation/src/eyes.rs`,
`assets/shaders/pbr/88-surface-finishes.wgsl`.
Data: `data/materials/surface_finishes.ron`; a body's regions name theirs in `data/characters/bodies/*.ron`.
Checked against the code: 2026-12-25.

A surface used to be a colour and a gloss, so a face was painted plaster, a shirt was matt plastic and an eye
three flat rings. A finish says how a surface takes light past that. It is a row in a data file, and a material
names one or none. (A room's trim and wall choices are "room finishes", a different thing:
[room-finishes.md](room-finishes.md).)

## The kinds

- **Skin.** Light goes in and comes out again a little way off, red furthest (0.75 mm, against 0.32 green and
  0.18 blue). So the edge of a shade has no hard line, and it is red. How far follows from how much skin
  scatters and soaks up, measured by Jensen and others in 2001
  ([table](https://graphics.stanford.edu/papers/bssrdf/bssrdf.pdf)), and from the person's own colour, by
  [Christensen's 2015 formula](https://history.siggraph.org/wp-content/uploads/2022/10/2015-Talks-Christensen_An-Approximate-Reflectance-Profile-for-Efficient-Subsurface-Scattering.pdf).
  How sharply the surface bends says how much of it shows: a nose is softer than a cheek. The Sun behind an
  ear shines through it: how thick it is comes from the near view of the shadows. Over it all lies an oily
  film with a sharper shine. Skin tones are measured with that shine on them, so it is taken out of the colour
  before the shader lays its own over it. Until 2026-12-25 it was in there twice, and the darkest skins looked grey.
- **Skin from close** (2026-12-25, `88-skin-relief.wgsl`). A texel of a skin's picture is 0.37 mm on the face and a pore is 0.2 to
  0.4 mm across, so a face from half a metre was as smooth as wax. Pores, the net of fine lines between them and the
  creases of the lips are worked out in the shader where a pixel is finer than about a third of a millimetre: on the character
  page, in photo mode, zoomed in, or nose to nose. A pore under two pixels wide is drawn that wide and as much
  shallower, or it is one pixel that glitters. Most pores are on the nose, then the cheeks and the forehead; an arm
  has few. Past that distance their part in the shine stays (the skin is as much rougher as their slopes come to), so a
  face does not begin to gleam as one walks away. The shine follows every pore, the light that went into the skin only a
  third of the way, for it comes out a millimetre or more from where it went in. How large, how deep, how many and where
  are data (`relief` in `surface_finishes.ron`); a depth of 0 leaves one out. Not there yet: hairs of a beard's stubble
  that stand up, sweat, and lines that deepen as a face moves.
- **Cloth.** Fibres stand up from it and catch light where you look along them, so a shirt is paler at its
  edges. The lobe is Estevez and Kulla's (2017) as
  [Filament writes it](https://google.github.io/filament/Filament.md.html). What a garment is made of goes by
  its kind (clothes cotton, hats felt, shoes leather) or by its own id.
- **Clear coat.** A clear layer with a reflection of its own over the colour: a car's paint, polished shoes.
- **Eye.** The whole eye is worked out in the shader, so it is as fine as the screen and there is no picture to load. The
  iris follows a recipe: fibres in four sizes that run out from the pupil and wander, a raised zigzag a third of the
  way out with a colour of its own, openings beside it where the fibres part, specks, folds near the rim, a brown ruff round
  the pupil and a dark rim that melts into the white. Everybody has one of 1,024 irises in the colour they chose, and
  a second one for their other eye; a player's comes from their identity key, so everybody sees the same eyes. What is finer
  than a pixel gives way to its average, and the whole iris keeps the chosen colour (within a tenth, measured, but for a gold
  ring round some). It lies behind a clear dome that bends the look on its way in, and a wet front that mirrors the
  room. The white is not white: fine vessels run in from the corners.
  Where somebody is near enough to have a body mesh of their own, the opening between their lids is measured on it
  (`eyes::Ball::opening`), so the shader draws what lies along it: the upper lid's shade, tears along the lower lid that
  catch the light, and the pink corner by the nose. The ball turns behind the lids and the lids blink (`face.rs`,
  [character-animation.md](character-animation.md) section 20), so each frame the shader is told where both are. Until 2026-12-25 the iris was drawn for a ball of 12 mm on
  eyeballs of 15 to 16 mm, so it was about a quarter too wide, and people looked like dolls. The dome's curve, 7.83 mm, is from
  [Navarro's review](https://pmc.ncbi.nlm.nih.gov/articles/PMC3972707). Pupils are wide in the dark and small
  in the Sun, by how bright the picture is.
- **Hair**, brows and lashes. A strand is a clear, tinted cylinder: light comes off its outside, goes through it, or goes in, off
  the far side and out again. The three lobes are
  [Karis's (2016)](https://blog.selfshadow.com/publications/s2016-shading-course/karis/s2016_pbs_epic_hair.pdf). What the
  strands throw on among each other comes out softly, past the edge of the shade too. Hair names no row in the file: it is known by
  its material (type 26), and the picture of its strands says which way they run and how far they wind. Until 2026-12-25 only the
  Sun made it shine, so by a lamp, indoors and in the shade it was matt.

The oil, how rough each cloth is, the pupil's two sizes and the eye white's colour are estimates; the data file
says so beside each.

## How it works

`Renderer::set_finish` puts the row's numbers, worked out once for that person's colour, into the material's own
block. People have a shader of their own for it since 2026-12-25 (`fs_people`, types 25 and 26), the only one that keeps
the switch `HAS_FINISHES`: walls, ground, water, plants and clouds are compiled without it. While walls carried it,
an empty town square took 2.4 ms longer. No pictures, no
extra pass, no video memory past 128 bytes a material. Eyes near you have materials nobody shares, handed on when their
person has gone.

Every light goes through it: the key light, a room's lamps and screens, a light you carry, and since 2026-12-25 the ship's street
lamps, which until then lit a face as they light a wall ([lighting.md](lighting.md) 2.4d).

Every light goes through it: the key light, a room's lamps and screens, a light you carry, and since 2026-12-25 the ship's street
lamps, which until then lit a face as they light a wall ([lighting.md](lighting.md) 2.4d).

The softness is a short formula in place of a look-up picture: light's flat edge run through the published
profile. `surface_finishes_tests.rs` lays the profile over a ball the long way and compares. It also adds up a
strand's lobes over every way light can come from: white hair must not send on more than it gets.

The bodies' eyes have their picture coordinates laid flat round the front of the ball
(`scripts/gen-makehuman-body.js`), with no seam and no pole where the iris is.

## Settings and modes

Settings > Graphics > Skin, cloth and paint: on, or off (colour and gloss alone, as before). The dev request
`{"surface_finishes":"0"}` is the red twin; `{"skin_pores":"0"}` leaves out the pores, lines and creases alone and
`{"own_eyes":"0"}` the eyes, to see and time each by itself ("1" puts it back).

## Not yet

- Light that crosses from one feature to the next (a nostril's edge into the cheek) needs the skin's light in a
  picture of its own, blurred. It waits for the reflections' targets (roadmap rung 3b).
- Teeth and tongue: the bodies have no inside of a mouth.
- Varnish on wood and lacquer on furniture: the coat is there, but no furniture names it.

## What it costs

Too little to measure on the RTX 4070 at 2560 x 1440: 0.0 to 0.1 ms on the front promenade, on the street and in a room
at night, on and off in one running game.

# Open sky: what stands over a place, and what the weather leaves on it

Started 2026-12-22 (docs/design/renderer-roadmap.md, gap rows 3, 4 and 5).

- **Code:** `src/renderer/open_sky.rs` (the views), `src/renderer/local_shadows.rs` (draws them into the
  shadow atlas), `crates/humanity-systems/src/ground_cover.rs` (wet ground and snow, the sums),
  `src/engine/frame_ground_cover.rs` (runs them), `src/engine/frame_sky_light.rs` (where the ground is).
- **Shaders:** `assets/shaders/pbr/83-open-sky.wgsl`, `84-ground-cover.wgsl`.
- **Data:** `data/gui/shadow_levels.json` (`sky_views`, `sky_tile`, `sky_extent_m`),
  `data/weather/ground_cover.ron`.
- **Settings:** Graphics > Light and sky > Shade under roofs and trees.

## 1. What was wrong

On a planet the light in the shade is the sky's (lighting.md 2.2), and every place had all of it. The
inside of a closed hut was as bright as its roof, ground in full sun threw no light on the wall over it,
rain fell through roofs, and neither rain nor snow left anything behind.

## 2. The views

A ring's deck has one view from straight above, and that is enough there because nearly all of the light
comes from straight above. A planet's sky lights from all round: from straight above, a porch and a closed
hut look the same. So the shadow atlas also holds one view along each of 16 directions of the sky, an equal
share of it each, plus the one straight down. They are 512 texels and 128 m across, drawn every frame, and
nothing of them is kept.

A surface asks each direction it faces how far behind the nearest thing it lies, straight that way but for a chance step
of up to 20 cm to the side. Where nothing is there it looks to both sides, as far as a thing could matter (1.5 m), so shade
begins softly before its edge and no direction ends at a hard line. (Without the chance step the outline of a strip of wall
before the door showed on the inside of a hut as a pale patch with sharp edges: a step of 0.06 of the sky in 2 cm, now 0.02.) Then two more looks, opposite each other, within as much as that thing's
distance widens a sixteenth of the sky, say how much of the share it hides. Which way they go changes with the
pixel and the frame. The four pixels the card shades together share their answers (`quad_mean`), and temporal
anti-aliasing averages the rest; its sharpening leaves differences of a few hundredths alone (`taa.wgsl`), or
it would draw what is left of the averaging as a weave.

They sit in the shadow atlas because the shaders are close to the 16 pictures a stage may read.

**How good it is**, against 20,000 rays a place (`open_sky_tests.rs`), as shares of the sky a place faces:

| Place | Rays | This |
|---|---|---|
| The middle of a closed hut | 0.00 | 0.00 |
| Its floor, right beside a wall | 0.00 | 0.03 |
| A metre in from an open door | 0.09 | 0.08 |
| The wall across from the open door | 0.02 | 0.15 |
| A porch, its floor | 0.31 | 0.31 |
| Under a tree | 0.80 | 0.81 |
| Open ground | 1.00 | 1.00 |

**Limits.** The wall straight across from a small opening gets several times the sky it should (0.15 where 0.02 is
right): there is one direction for a sixteenth of the sky, and a door is less than that. An eave
narrower than a texel (25 cm) is missed. The ground itself, hills and cliffs, is not in the views.
Past 64 m every place has the whole sky, faded in over the last 13 m.

## 3. Light from the ground

What the ground sends up was a fixed part of the sky's light, at noon the same under a roof as in the open.
Now a surface asks the ground it faces how much of the sky falls on it and whether the Sun (or the Moon) shines there.
It asks at fixed places, two metres apart, that stand still in the world, and joins the four nearest by how near each is.
Each of the four pixels the card shades together asks one of them, at two heights, and `quad_mean` adds them up: 16
looks for the Sun and 16 for the sky in all. (Until 2026-12-23 every pixel asked three spots of its own by chance. The Sun
is on a spot or not, so the inside of a hut, which has hardly any other light, was full of grain.) Sunlit ground lights the wall over it; the floor of a hut
passes on what comes in at the door. From under a roof, ground out in the open counts by the share of the sky seen
from there, since both are seen through the same openings.

## 4. Wet ground, puddles and snow

`ground_cover.rs` keeps two figures for where the player stands: water and snow on open level ground, in mm
of water. Rain fills a film (0.4 mm), then the hollows (2.5 mm), and the rest runs off. Drying is Penman's
equation from the air, the wind and the Sun there: a puddled street is dry after an afternoon of sun and
still wet after a night. Snow lies until the air is over freezing and melts into the film. They run on game
time and are neither saved nor sent: whoever arrives finds ground that has been under the weather a while.

The shader lays that on every surface the view straight down shows open to the sky. Wet: a rough thing
darkens and smooths, because water fills its pores; a smooth or metal thing only shines more. Puddles: the
hollows of level ground, flat water with the drops' rings while it rains. Snow: what faces up, the hollows
first, nothing steeper than about 50 degrees. People get wet and gather no snow, since they move.

**Limits.** One figure for everywhere near the player, so a slope to the north keeps its snow no longer than
one to the south. Snow has no thickness of its own; feet mark it by shading alone
([surface-marks.md](surface-marks.md)).

## 5. How to check it

- `{"open_sky":"0"}` and `"1"` in one running game: the same frame with the whole sky everywhere, and its cost
  (`gpu.open_sky` for the views; the looks are inside `gpu.celestial` and `gpu.scene`).
- `{"ground":"1,0.6,0,0.5"}`: wet, hollows, snow in metres, rain now, whatever the weather.

## 6. Cost

On the RTX 4070 at 2560 x 1440, on and off in one running game: drawing the views is 0.16 ms (`gpu.open_sky`). The looks
cost by how much stands about: too little to measure over a town and on the front promenade, 1 to 1.5 ms in a forest, 3 ms with
the inside of a hut filling the view. A place past a view's edge asks nothing more of it, and one more than 20 m off looks along
half of the directions, its neighbours and the next frame along the others: both together took the forest's from 4.8 ms.

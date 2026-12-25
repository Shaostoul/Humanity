# Render scale: a smaller world, built up to the window's size

Code: `src/renderer/render_scale.rs` (a child of `taa.rs`), `assets/shaders/upscale.wgsl` (compiled behind
`taa.wgsl`). Data: `data/lighting/render_scale.ron` (reloads live). Checked against the code: 2026-12-23.

Settings > Graphics > Image > Render scale, offered under Temporal anti-aliasing, draws the world with fewer pixels
than the window has and builds the picture up to the window's size over the next frames. **Native, every pixel drawn,
is where everyone starts** (operator: "I prefer native resolution with no upscaling"). It is for a computer whose
graphics card cannot keep up: the scene's passes cost close to what their pixels cost.

| Level | Share of the width and the height | Drawn for a 2560 x 1440 window |
|---|---|---|
| Native | 1 | 2560 x 1440 |
| Quality | 0.667 | 1708 x 960 |
| Balanced | 0.588 | 1505 x 847 |
| Performance | 0.5 | 1280 x 720 |

Settings says how many pixels each level draws for the window as it is, and that fewer than 720 lines are blurry.

## How it works

Every frame is drawn a different part of a pixel to one side, as under Temporal at Native, but over more places
(eight for every pixel of the window: 32 at half size), so over a cycle every pixel of the window gets samples that
fell near its own middle. The blend (`cs_upscale`) keeps a history of the window's size:

- **A sample counts by how near it fell** to the pixel's middle (Karis 2014, "High Quality Temporal Supersampling",
  SIGGRAPH Advances; Yang, Liu and Salvi 2020, "A Survey of Temporal Antialiasing Techniques", section 6).
- **The history counts what each pixel was told** in its alpha. A place just uncovered starts at nothing, so its
  first frames weigh the most and it is sharp again in a few. "Just uncovered" is read from the depth and the
  motion: something nearer stood there on the last frame, or a drawn pixel beside it, and moved another way.
- **Thin things hold.** A wire half a drawn pixel wide is missed by every other frame, and the clip that rubs out a
  wrong past would rub it out too. So the clip is left off where a place stands still and nothing stood before it.
- **A light that changes is seen at once.** When the darkest and the brightest of the past over the same few pixels
  both lie to one side of the frame's, it is the light that changed and not a wire that was missed: the past is
  clipped and soon forgotten.
- **Textures stay crisp**: their level of detail is picked for the window's pixels (`camera.taa_hash.z` scales the
  screen-space rates in `frag_prologue`), and the blend puts that detail together.

Then the two sets of pictures change places. The scene, the depth, the motion and the distances each exist once at
the world's size and once at the window's; `fs_stretch` fills the window's from the world's, and the lines, the
particles, a camera's blur, the glow, the eyes and the present all work at the window's size as they always did.
`start_world_size` changes them back at the next frame. At Native there is one set and the old resolve runs, so the
picture is what it was.

What a pass asks for its size: `Renderer::world_size()` before the resolve, `surface_size()` after it. The menus and
the text are never drawn smaller.

## What it costs and saves

On the RTX 4070 with a window of 2560 x 1440, Performance (a world of half the width and height) takes the kitchen at noon
from 37.1 ms of graphics time to 18.2, and a forest from 38.5 to 19.1. Building the picture up again costs 0.27 ms more than
Temporal does by itself (`gpu.taa`).

It takes memory of its own, because both sets are kept: at 2560 x 1440, 24 bytes for each drawn pixel and 4 for each
of the window's (37 MB at Performance, 54 MB at Quality).

## Limits, said plainly

- A thing seen through glass or under water moves as the glass does, which nothing writes down, so half of what is
  shown there is the frame alone, soft.
- While you move, a wire thinner than a drawn pixel comes and goes.
- DLSS, XeSS and FSR 4 are not offered: this project's own rule (open source only), said in Settings. AMD's FSR 3.1
  is open source and could be measured against this one; it is not needed for anything today.

## Checks

`render_scale_tests.rs` runs the real passes over a world worked out point by point: a slanted edge, a picture finer
than a drawn pixel and a wire one window pixel wide come within 0.45 of what one stretched frame misses by, and no
pixel swings by more than an eighth over a cycle; a panning one stays sharper than one frame; a bright thing that leaves
is gone in the next frame, and one that moves on trails nothing; a wire before a far wall stays; a light that goes down
is down within twelve; and the window gets the world's depth, motion,
distances and alpha. The rig's pin is `{"render_scale":"performance"}`, `"auto"` for Settings.

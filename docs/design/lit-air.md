# Light in the air: dust, fog and smoke

Code: `src/renderer/lit_air.rs`, `assets/shaders/lit_air.wgsl`, `assets/shaders/lit_air_through.wgsl`,
`src/engine/air.rs`. Data: `data/air/` (`kinds.ron`, `levels.ron`).
Checked against the code: 2026-12-23.

Air is seen when something in it throws light aside. A beam from a window, the glow round a street lamp in fog
and the smoke over a campfire are one thing: light, scattered on its way. Before this the weather's fog was a
colour that grew with distance, no lamp lit it, and nothing indoors had any air at all.

## How it works

The space in front of the eye is cut into cells, narrow near by and deeper far off (Wronski 2014, "Volumetric
Fog", SIGGRAPH; Hillaire 2015, "Physically Based and Unified Volumetric Rendering in Frostbite"). Each frame:

1. **The ground's distance** (`cs_ground`): a planet's ground is drawn by the celestial pass, whose depth the
   scene pass clears, so it is kept first at half the picture's size. Only within 2 km of the ground.
2. **The cells** (`fs_air`): how much light each sends toward the eye per metre and how much it takes. All cells
   lie in one flat picture, so this is a plain fragment shader that calls the surface shader's own functions: the
   same lamps, cones, floors, shadows, rooms and Sun as the wall behind. Each frame looks at a slightly different
   place in every cell and nine tenths of the last answer stays, found again through last frame's camera.
3. **The sums** (`cs_through`): front to back along each column, exact for each layer, so thick smoke never adds
   more light than it can hold.
4. **Over the picture** (`fs_over`), before anti-aliasing: the light added, what is behind dimmed.

## What is in it

| What | Where | Lit by |
|---|---|---|
| Dust | every room of the ship, 0.11 mg a cubic metre | the Sun through windows, lamps, the room's own light |
| Fog | outdoors, as thick as the weather makes it | lamps only: the Sun's and the sky's light in fog is already drawn out to the horizon by `aerial_apply` |
| Smoke | over every burning fire, thinning as it widens, leaning with the wind | everything |

A plume carries as many grams a second through every height as the fire gives off, so its thickness follows from
the fire and not from taste. The numbers and where they come from are in `kinds.ron`.

In a room the Sun is let in only as far as the near view of its shadows reaches; past it nothing knows what the
walls keep out.

## Settings and modes

Settings > Graphics > Light in the air: Full (160 x 90 x 64 cells to 96 m, posts throw shadows through fog),
Simplified (96 x 54 x 32 to 48 m, no lamp shadows in the air), Off (no time, no memory). With Anti-aliasing off
the cells are not smoothed over frames, so beams have softer, stiller edges. The shaders are compiled the first
time there is something to show, beside the game, so it appears a moment after the world does.

Dev requests: `{"air":"off"}` is the red twin, `{"smoke":"1"}` sets a fire's smoke 4 m ahead of the eye.

## What it costs

Measured on the RTX 4070 at 2560 x 1440 (`gpu.lit_air` and `gpu.lit_air_over`): 0.8 ms in the kitchen at noon, 0.6 ms on
the street at midnight, 0.25 ms in a room at night. Turning it off gives that back.

Memory: 22 MB at Full, 4 MB at Simplified, and 4 MB more near a planet's ground at 2560 x 1440.

## Rules

- A picture only: nothing is saved or sent, and nothing in the game asks how thick the smoke is.
- What scatters is a row in `kinds.ron`. A fire's smoke follows its kind; nothing is placed by hand.
- Whatever is put in the air must take its thickness from grams, or say plainly that it is an estimate.

## Not built yet

- Things of the home drawn on a planet (a hut, a tent) are not themselves faded by the weather's fog.
- Smoke does not know a roof: it goes up through one. Steam from a kettle or a shower, exhaust, a welder's fume.
- Smoke seen in a mirror or on a camera screen, and shadows that smoke itself throws.
- On a ring's deck smoke in the shade takes only the sunline's own light, not the deck's.

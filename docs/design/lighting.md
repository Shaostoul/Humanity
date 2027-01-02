# Lighting: where the light in a frame comes from and how a surface adds it up

**Status (2026-12-22):** Built: the Sun as a directional light coloured by the air it crosses
(v0.915), the Moon as the leading light by night, with shadows of its own (2026-12-22), clouds that dim
the Sun over everything under them (2026-12-22), sky light
as real hemispheric irradiance from the sky table (v0.1104), room lights as data with points, spot
cones (v0.639) and line lights (v0.786), no cap on the light count (v0.782) with optional screen-tile
lists for up to 2048 lights (v0.951), per-room bounced light probes (room GI, 2026-09-27), shadows
from the Sun (a far map plus a near tile, 2026-11-10) and from room lights, ambient occlusion
(v0.901, rebuilt v0.1100), a scene target that holds light, shown through one tone curve, light in real
units (lamps in lumens, the Sun in lux), eyes that adapt, and a glow round bright lights (all
2026-12-22). Not built: emissive surfaces that light their surroundings.

**Code:** `assets/shaders/pbr/80-fragment-shared.wgsl` (`frag_tail`, the shared lighting ending),
`50-brdf.wgsl` (`evaluate_light`), `90-fragment-main.wgsl` (`sky_ambient`), `85-room-gi.wgsl`;
`src/renderer/key_lights.rs`, `sky_ambient.rs`, `light.rs`, `light_tiles.rs`, `lamp_slabs.rs`, `local_shadows.rs`,
`room_gi.rs`, `near_shade.rs`, `view_distance.rs`, `exposure.rs`, `street_light.rs`, `exposure_curve.rs`, `eye_white.rs`, `eye_night.rs`, `eye_own.rs`, `bloom.rs`; `src/engine/frame_sky_light.rs`, `home_meshes.rs` (`home_lights`),
`frame_world_passes.rs` (the light list). **Data:** `data/lighting/light_types.ron`, `data/lighting/exposure.ron`, `data/lighting/bloom.ron`,
`data/gui/shadow_levels.json`, `data/gui/bounced_light_detail.json`, `data/gui/graphics_settings.ron`.
**Related:** [atmosphere-and-sky.md](atmosphere-and-sky.md), [room-gi.md](room-gi.md),
[local-light-shadows.md](local-light-shadows.md), [sun-cascades.md](sun-cascades.md),
[hdr-scene-target.md](hdr-scene-target.md), [renderer-roadmap.md](renderer-roadmap.md) section 6,
[graphics-settings.md](graphics-settings.md), [docs/ai/renderer.md](../ai/renderer.md).

## 1. What it is for

Every pixel of the world is lit by the same few sources: the Sun, the Moon at night, the sky, the
lamps in a home, and the light that bounces between walls. This document names each source, where
its numbers come from, and the order the shader adds them in, so a "too dark" or "too blue" report
can be traced to one term.

## 2. How it works

### 2.1 The sources in one frame

| Source | Kind | Set by | Shader term |
|---|---|---|---|
| The leading light: the Sun, or by night the Moon | directional, the Sun's intensity 2.5 | `frame_sky_light.rs` via `set_sun_light` (the planets' own pass: `celestial_light`) | `evaluate_light(sun, body_sun())` in `frag_tail` |
| The sky | hemispheric irradiance | the sky-view table (sky stage) | `sky_ambient` (`90-fragment-main.wgsl:70`) |
| Room lights | point, spot, line | `home_meshes.rs`, `frame_world_passes.rs` | the light loop in `frag_tail` |
| Bounced light indoors | per-room probes and room colours | `room_gi.rs` | `room_gi_irradiance` (`85-room-gi.wgsl:297`), `room_gi_ambient` |
| Occlusion | material cavity and ground AO; screen-space | the material; `near_shade.rs` | the `ao` factor multiplies only the indirect term; the near shade dims each pixel's light from everywhere, and its strongest lamp's, by their own shares ([near-shade.md](near-shade.md)) |

**One unit.** Every light value is a real one, divided by 51,200 (`LUX_PER_UNIT`, `exposure_curve.rs`): 1 unit
is 51,200 lux of light falling on a surface, or 51,200 nits seen. The Sun above the air is 2.5 units, 128,000
lux; white paper in the noon Sun is 0.8 units, about 41,000 nits; a home's ceiling panel is 2,160 lumens;
a full Moon is about a quarter of a lux. Nothing is brightened to be seen: that is the exposure's work (2.8).

### 2.2 The Sun and the Moon as lights (`key_lights.rs`)

`src/renderer/key_lights.rs` decides, on the CPU, which light each thing gets. It is the CPU twin of
the shader's `body_sun()` and `layer_sun()` (`80-fragment-shared.wgsl:243` and `:272`) and holds the
tests for every lighting decision about the sky:

- **The Sun** (`SUN_RGB`, `CELESTIAL_SUN_I` = 2.5): each body is lit by the Sun from its own
  position (`celestial_sun_for`, :208), so the planet under you and the Moon overhead each get the
  right side lit. The camera's own sun is the Sun after the air's transmittance, and is released to
  full strength above the air (`released_camera_sun`). What the air takes from it on the way, and how much
  of its disc is over the ground's edge, are the sky model's (`atmo_luts::AirParams::sun_colour`,
  `atmo_luts::sun_share`).
- **The Moon** (`leading_moon`, 2026-12-22): once the Sun is more than 6.4 degrees under the ground's edge,
  nothing in sight is sunlit any more (from orbit the edge lies lower, so the Sun leads for longer), and the
  Moon takes the Sun's place as the ONE leading light. So shadows, light through leaves and windows, the
  clouds' shade and glitter on the sea are the same code by night as by day. A full Moon gives 0.25 lux
  above the air (`FULL_MOON_LUX`), less by its phase (`moon_phase_light`) and its distance, coloured
  `MOON_RGB` and by the air it crosses; it grows from nothing to that between 6.4 and 9 degrees, while the
  sky's own light still drowns it. The shaders ask for the Sun itself by name (`true_sun()`,
  `08-sky-light.wgsl`): the sky's light, the bodies in it, the aurora. Without a Moon the Sun keeps the
  place with no strength, and the light is the sky's (`NIGHT_SKY`). Until then moonlight was a second light
  with no shadow, which shone through roofs (renderer-roadmap.md, O3 and O7).
- **What shows by day**: `sky_disc` (:292) picks the daytime Moon to show through the blue sky;
  `fog_share` (:334) and `dome_cover` say how much fog and air hide it.

`frame_sky_light.rs:232` sets the Sun's intensity to 2.5, or 0 when the construction page's
"Sun / global light (off = local lights only)" checkbox is off (`gi_enabled`, not saved). While
building, the construction editor can swap the light's direction for a chosen hour
(`construction_sun_override`) without moving the drawn Sun.

### 2.3 Sky light and the floor

The sky lights everything under it. `sky_ambient` asks `sky_on` (`assets/shaders/pbr/08-sky-light.wgsl`) for the
light on a surface facing its way: seven sums over the same sky picture the sky is drawn from, the light
from the ground (22% albedo) included, so a wall that faces a sunset is lit orange and its other side blue
([atmosphere-and-sky.md](atmosphere-and-sky.md) 2.2). There is no strength of its own to tune: a brighter sky
lights more. Under no sky (ship
interiors, deep space) the indirect term is exactly `AMBIENT_FLOOR` = (0.005, 0.005, 0.006) on the screen,
whatever the exposure (it is divided by it: a floor to see by, not light), and the
test `zero_sky_is_bit_exactly_the_old_ambient_floor` holds that. A full shadow therefore shows only
sky light, which reads cool and blue (`a_noon_shadow_lands_in_the_physical_band_and_is_blue`);
"Shadow strength" below 1 lets sunlight leak into shadows.

### 2.4 Room lights

**Types are data.** `data/lighting/light_types.ron` lists each kind (`ceiling_panel`, `hall_panel`,
`warm_lamp`, `post_lamp`, `cool_panel`, `spotlight`, `strip`) with its colour, lumens, range, cone angles, strip length
and electrical watts; the watts of the home's own lights and its pod's feed the house power meter
(`ShipStructure::lighting_watts`; the rest of the ship's lamps are on no home's meter), not the brightness. `LightKind` is a
closed set because each kind is shader work: `Point`, `Spot` (a real cone, v0.639), `Bar` (a line
light since v0.786: the shader takes the closest point on the segment) and `Emissive` (still drawn
as a point).

**Which lights exist.** `home_lights` (`home_meshes.rs:3334`) takes every placed light of every zone
of the home (`placed_room_lights`, :3386, with per-instance colour, lumens and range overrides; a
strip becomes several line segments sharing its light). With none placed, and the global-light
checkbox on, each room gets an automatic light sized to the room. A lit neighbour's plot adds its
design lights. `frame_world_passes.rs` adds a green or red light at each energy door, sorts all
lights by how far the camera is outside each light's reach (distance minus range), and keeps 256, or
2048 with "Many lights at once" on.

**How they are evaluated.** `set_point_lights` (`src/renderer/mod.rs`) writes every light into a
storage buffer that doubles when it fills; nothing in the renderer caps the count. Each light
gives `intensity * falloff(d)`: `LightType::intensity` spreads its lumens over the whole sphere, or a
spotlight's over its cone, and `falloff` is `1 / (1 + d^2)` brought to nothing at its range by
`(1 - (d / range)^4)^2`, which leaves the light near a lamp as it is. The same function is written in the
shader, in the rooms' probes and in the ship's baked lamps, held together by a test. Spots fade between their inner and
outer cones, and far lights are rejected early.

**A pixel asks only the lamps that can reach it** (checked against the code 2026-12-23). One box round
every lamp's reach (`light::reach_rows`, BUG-631) lets a pixel outside it skip them all. Inside it,
the box is cut into 64 slices along each of its three sides, and each slice lists the lamps whose
reach touches it (`src/renderer/lamp_slabs.rs`, BUG-685); a pixel weighs only the lamps in all three
of its slices. This is the ordinary way, with "Many lights at once" off and up to 256 lamps. It leaves
no lamp out, so it changes no pixel, and it serves mirrors and camera screens as well as the main view.

With "Many lights at once" on, `light_tiles.rs`
bins every light's sphere into a 16 x 9 grid of screen tiles on the CPU (at most 64 per tile,
v0.951), and each pixel loops only its tile's list. That setting is for a scene of more than 256
lamps; with fewer it saves no time. The tiled loop skips indices at or past the
pass's declared light count (v0.1155), which fixed interior lights glowing on the night terrain.

**Trying a lamp** (2026-12-25, `src/engine/tried_lamps.rs`). The dev verb `{"try_lamps":"x,y,z,lumens,reach,r,g,b;..."}` hangs lamps at places
of the ship in a running game, with `,down` at the end shaded ones, and one that is put where a lamp hangs takes its place; `"0"`
takes them away. So a lamp is seen, and its cost measured on, off and on again, before anybody builds it.

### 2.4b A light you carry (2026-12-23)

The light key (L as shipped, Settings > Controls) turns on the light you carry
(`src/engine/held_light.rs`): the first of `data/lighting/held_lights.ron` whose item is in your pack, a
headlamp before a flashlight before a lantern, and with none of them a small flashlight, so nobody has
to own one to see in the dark. It is one more lamp in the frame's list, so everything a lamp does it
does: a beam in lumens over its own cone, shadows (its one view is drawn again every frame it moves),
the bounce off the walls of the room it is in, and eyes that adapt to it. It is held a little to one
side and ahead of the body, whose own shadow would fill the beam, and crosses the middle of the view
8 m ahead; from over the shoulder it stays in the player's hand, not the camera's. The dev request
`{"held_light":"1"}` turns it on. Batteries do not run down yet, and other players do not see yours.
What it costs is not measured yet.

### 2.4c The light of screens (2026-12-23)

A wall screen, a television or a control panel lights the room with the colours of what it shows. Each frame a
small compute pass averages the pictures of the few nearest screens (`assets/shaders/screen_light.wgsl`, 1,296
places on each) and the answer is read back two or three frames later without waiting, as the exposure meter's
is (`src/renderer/screen_light.rs`). `src/engine/screens/light.rs` then puts one lamp in front of each, so
everything a lamp does a screen does: shadows, the bounce off the walls, eyes that adapt.

- **How strong**: the mean of the picture, times what the screen's white sends out (`screen_white` in
  `80-fragment-shared.wgsl`, 80 to 2,500 nits as the light around it asks), times its area. That is its candela
  straight ahead; to the side it falls as a flat sheet's light does and nothing goes behind it
  (`RoomLight::sheet`).
- **Its shape**: a surface smooth enough to show a lamp's shape (`86-shiny.wgsl`) shows a rectangle the size of
  the screen in the screen's mean colour, not a pinprick.
- **Which screens**: the 8 nearest within 25 m, reaching 8 m (`data/lighting/screen_light.ron`, read again when
  saved). Setting: "Screens light the room". Dev pin: `{"screen_light":"0"}`.

Budget: under 0.05 ms for the averages, and what the lamps cost the surfaces they reach. Measured on the RTX 4070 at 2560 x 1440: 0.05 to 0.1 ms for the averages
(`gpu.screen_light`), and in all 0.1 ms on the street at midnight and 0.6 ms in a room at night, where the screens' shadow maps
are drawn again too.

Left out: a screen lights with one colour, so a picture red on the left and blue on the right throws their
mix; and the light of a screen on another plot's home.

### 2.4d The streets' lamps on the ship (2026-12-25)

A ring's streets have about 55,000 lamps (`data/ship/street_lamps.ron`), and they stand in no list: the shader works out from
the spot itself which stand near it (`pbr/87-street-lamps.wgsl`, called at the end of `frag_tail`; `renderer/street_light.rs` is its
copy on the processor, for the eye). A plain surface takes each as a point (`evaluate_light`), and one with a finish as it takes a
room's lamps (`finish_light`): skin with its soft edge, cloth with its fibres, an eye with the lamp itself in it, as large as its shade shows.

**What the lit ground sends back up.** Under a lamp the paving is the brightest thing about, and at night nearly all that lights a
chin, the underside of a table, or the side of a face turned from the lamp. One lamp's pool, sent back as chalk sends light and added
up over the ground, is the lamp's own light on the floor from a little higher: 0.6 of the height of what is lit, times 1.15. That is on average
within 5% of the most there is at that height, and 16% off at worst (`the_light_a_lit_street_sends_back_is_its_pool_added_up`). It is
weighed as the day's light from the ground is (`ring_env`): by how far the surface faces down, how much of the ground it sees, and the
ground's own colour there (`ring_visibility`). One bounce, and none of it reaches the walls across the street by way of another wall.
**The lamps that are no street's** (2026-12-26). A square's own lamps and a garden's are lamps like a room's, one by one in the light loop, and
their pools sent nothing back. Each that hangs in no closed room (`light::in_the_open`) now adds its pool by the same sum (`lamp_back`), wherever
no room's own light has it already. And what shines mirrors that ground: `ring_env`, which a mirror asks for the deck, knew only the strip's
light, so black hair turned from the lamps mirrored a black deck (`street_seen`).
By day none of this runs. Worked out for every dot of a 2560 x 1440 picture on an RTX 4070, in a small program of its own, all the lamps' light takes
0.12 ms on plain things and on cloth and 0.16 ms on skin (0.10 ms before skin, cloth and the ground's light had their share). What it adds
to the game's own picture has not been measured yet.

Not yet: the street lamps cast no shadows, so a person under one has no shadow of their own on the paving.

### 2.4e Leaves and grass (2026-12-25)

A leaf is a thin sheet: what falls on its near side it sends back, and what falls on its far side comes through it. Four things a
plant's light was without, each with a switch of its own (`data/lighting/leaves.ron`, `renderer/leaves.rs`; Settings > Graphics >
Leaves and grass in the light, whose Simplified has none of them; showcase `leaf_light`: `none`, `through`, `shade`, `sheen`, `veins`, `shade+sheen`):

- **Light through a leaf** (`pbr/81-leaves.wgsl`, `g_through`). Until now only a little of the Sun's or the strip's came through, by
  a lobe looked up along one direction, so with the strip overhead a leaf seen from its shaded side had next to nothing. Now the key
  light, every lamp and the light from all round come through from the far side, spread evenly, as strong as a measured leaf lets
  them: a fresh poplar leaf sends back 0.065, 0.104 and 0.056 of red, green and blue and passes on 0.073, 0.145 and 0.021 (S. Jacquemoud
  and S. L. Ustin, "Modeling leaf optical properties", Figure 1). So a leaf with the light behind it is about as bright as one with the
  light on it, and yellower. That is one kind of leaf: no numbers were found for grass, which is given the same, and for petals 0.8 of
  their own colour is a choice. The two sides never give more than the light there is (`leaf_shares`): a petal of a white that would
  send back 0.83 sends back 0.53 and passes on 0.42. The shade of a leaf is looked up once, from the side the light is on, where it was twice.
- **Shade inside a plant** (`renderer/leaf_depth.rs`). Every plant was lit as if it saw six tenths of what is round it. Now, when a
  plant's mesh is built, on its worker, the leaves are counted in cells of 6 cm (`inside.cell_m`; coarser in a garden of more than a million
  of them) and the light walked through them along nine directions, from above and then from the ground up, by Beer and Lambert's
  law. Each corner is told how open it stands in front and behind, in the direction's own three numbers, so a frame pays nothing for
  it. All plants of a garden's bed are counted together; a flower in a lawn and a border's plant each by itself, because one mesh
  stands in many places, so what its neighbours take from it is not in it yet. A lawn's blades are not told: a lawn, and what is planted
  in it, looks up twice a dot (`ring_visibility`, a quarter
  of what the ground takes), so it is dark under a tree and beside a wall, and only where the strip does not reach it.
- **Sheen.** A leaf's skin has the roughness 0.55, a blade's 0.5 (measured leaves go from 0.28, a laurel, to 0.71, a hazel: Bousquet and
  others 2005). Each blade of a lawn is told the way its own face looks, turned to its two sides so that it shines as a hollow one
  does; it is still lit by mostly the sky's direction, as the ground under it is, so a lawn stays as light where its blades end. The
  wind turns the shine as it bends the blade (`blade_ways`), so a gust runs over a lawn as light.
- **What it costs**, all of it together, on an RTX 4070 at 2560 wide (2026-12-26): 0.2 to 0.8 ms in most views of home 1's garden,
  its gate and its trees at noon and at 20:00, 1.7 at most.
- **Ribs and veins** (`renderer/leaf_pictures.rs`, `leaf_look`). The operator, 2026-12-25: "Then leafs have veins and stuff in them. They're
  not all perfectly opaque, many are translucent." Each kind of leaf or petal can have one picture of 256 by 256 dots, shared by all of its
  leaves: how thick it is at each place, against an ordinary leaf, and how its upper face rises and falls. Light comes through by
  Beer and Lambert's law, so twice as thick passes on what a second leaf lets through of the first one's light, a tenth or so: ribs
  are dark with the light behind them, what lies between is bright and yellower, and with the light on it a rib is the paler one.
  The ribs stand out by the same picture, sunk on one side and raised on the other (Mikkelsen, "Bump Mapping Unparametrized
  Surfaces on the GPU", 2010: no corner carries a tangent). A corner says which kind its leaf is and where on it it lies in what is
  left of its direction's three numbers (`humanity_core::vertex::LeafSpot`), so a corner is as large as it was. All kinds lie side by
  side in one texture, where a plant's material has no colours of its own to keep, with smaller copies down to a dot a kind. The
  picture's fourth number is how far each place is from the leaf's outline, lobes and teeth and all (`LeafLook.inside`), for what
  follows an edge, as a glow does; the light does not use it. A leaf that
  names no kind keeps the net of veins worked out in the shader, which now also holds light back, about as much as a second leaf.

The far plants' pictures (`plant_impostor.wgsl`) have the shade in their colours and the light from all round through their green.

Left out, on purpose: the light from all round through a lawn's blades, because a lawn's colour is what the whole of it sends back,
and it would end in a ring where its blades do; the planet's grass, whose blades would glow over a dark ground at dawn (BUG-060)
until something says how much light comes down between them when the Sun is low; a tree's cards, which stand for a cluster of leaves,
pass on three tenths of a single leaf's. Hedges are drawn with a look of the ship and have none of this yet.
What each costs has not been measured yet.

### 2.5 Bounced light indoors (room GI)

Ship and home interiors get per-room irradiance probes in the rooms nearest you; rooms farther away
show one colour each, worked out from their own lamps and windows (the setting's own words). The design,
budgets and limits are [room-gi.md](room-gi.md). Setting: "Bounced light detail", whose levels and
video memory (`max_probes x 3,392 B + 712,800 B`) are `data/gui/bounced_light_detail.json`.

### 2.6 Shadows

- **The far sun map**: 4096 x 4096 over 3 km (`SUN_SHADOW_MAP_SIZE`, `SUN_SHADOW_EXTENT_M` = 1500,
  `src/renderer/mod.rs:165-167`), about 0.73 m a texel, for terrain, plants and buildings. Setting:
  "Sun shadows".
- **The near sun tile and room light shadows** share one atlas (`local_shadows.rs`, 2026-11-10): one
  near sun tile (2048 texels over 32 m on Full, about 1.6 cm a texel) multiplied into the sun term
  (`sun_shadow_offset`, `00-bindings-vertex.wgsl:601`), and tiles for the room lights that matter
  most where you look. Levels are `data/gui/shadow_levels.json` ("takes effect at the next start").
  Setting: "Room light shadows" (Off, Simplified, Full). Plans: [local-light-shadows.md](local-light-shadows.md)
  and [sun-cascades.md](sun-cascades.md).
- **Clouds** dim the leading light over everything under them, and grey the sky's (2026-12-22,
  `cloud_shade.rs`): each frame a 256 x 256 map of the land to 48 km round the camera is worked out along the
  Sun's rays, the light from overhead from the clouds' own atlas ([cloud-sun-shadow-cache.md](cloud-sun-shadow-cache.md)), and every surface, the haze and
  the light shafts read it (`cloud_shade`, `08-sky-light.wgsl`): how much of the Sun gets through toward this
  place, how much of the sky is cloud, and how much daylight the clouds pass on. Until then only textured
  ground darkened, by up to 35%. Not yet shaded: the rooms' bounced light.

### 2.7 The order in `frag_tail`

`frag_tail` (`80-fragment-shared.wgsl:349`) is the one lighting ending every material class
calls: the leading light's term (Cook-Torrance GGX, `evaluate_light`, `50-brdf.wgsl:11`) times its shadows and a
terminator gate (v0.1052, so the night side of a planet takes no sun); the shadow tint; light
through frosted film; the room lights; the indirect term (sky or floor, plus room GI
indoors, times the material's `ao`, which occludes the hemisphere and nothing else, v0.1104);
emission; screens (type 24) replace the result; aerial haze (`aerial_apply`) and the underwater fog.
The result is light: the tone curve is the present pass's (section 2.8). What stands close by keeps off its share after that, on the picture of everything that is
not see-through, ground and home alike: the near shade ([near-shade.md](near-shade.md), 2026-12-23; it took the place of
the ambient occlusion of v0.901, which only terrain had). Setting: "Near shade".

### 2.8 Exposure, eyes that adapt, the glow, and the tone curve

A noon street is a thousand times brighter than a lamp-lit room and a hundred million times brighter
than a starlit field; a screen shows about a thousand to one. So every frame has one more number, its
exposure: how much light is multiplied by before the tone curve (`exposure.rs`, `exposure_curve.rs`).

1. **Counting.** A compute pass (`exposure_meter.wgsl`) counts the finished picture's light into 128 bins, the
   middle of the view more than its edge. Each pixel says what it is (the motion target's w): a colour chosen
   for the screen is not counted, and a surface whose sunlight was held back (below) counts as it is shown. The Sun's light
   spread inside the lens (its glare, `sun_glare.wgsl`) is counted with the rest. The processor reads the
   counts two or three frames later without waiting.
2. **Reading.** The middle of what lies between the darkest 40% and the brightest 12% is how bright the view is,
   so a dark corner, a bright window and the Sun's disc do not decide. Empty sky (space, or a starry night) counts a
   thousandth of anything else, so a sunlit Earth in a black sky decides once it fills a six-hundredth of
   the view: the scene target's alpha says how much of a pixel is something other than stars. Over that comes
   `scatter`, 8 parts in 100 of all the light in view, which spreads inside the eye: beside lit windows an eye
   cannot open for the dark. Without it a house front at midnight looked like day between its windows.
   By day out of doors (`own.dark.by_day`) all the light in view, shared out over it, decides where that is more (`by_light`,
   2026-12-24, BUG-784). The middle is an average in stops, so the ship's dark roof filling half the view opened the eye
   by a third to two thirds of a stop, and the street under it came out near white. A forest, a hut, a garden and the sea read as before:
   there the two agree.
3. **Showing.** `shown` in `data/lighting/exposure.ron` says how bright a view of that many nits is shown. A
   night is shown darker than a day: eyes that adapted fully would make every place look the same.
4. **Walking there**, in 0.6 seconds toward bright and 3 toward dark; at once after a jump, with "Eyes get
   used to the light gradually" off, and with the reuse switch off.

Shaders multiply their light by the exposure as they write it (`light_seen`, `07-tone-curve.wgsl`), because
moonlight is under what a half float holds well. A colour chosen for the screen (a map line, a build guide)
goes through `tone_curve_inverse` instead and is not multiplied. What is kept from the last frame
(anti-aliasing's history, the clouds') keeps the exposure it was written at and is brought to this one's.

**What the Sun lights keeps its face.** The Moon's ground is in full sun, so at an exposure that shows our
ground by moonlight it would be a white hole, and so would the garden seen from a dim room. The sunlight on
what is drawn is held to where a white surface is shown at `sunlit` (`sun_shown`, `80-fragment-shared.wgsl`),
as an eye's few cells that look at something bright adapt by themselves. Out of doors by day nothing is held back.
At night that is 4 (7.24 is full white); for an eye used to a lit room, 30 nits or more, it is 2, or a pale street outside the
window would be all but white (`Look::sunlit_at`, 2026-12-25). In a ring of the world ship the light in the shade,
from the panes, the far side and the ground, comes from the same strip, so it is held back by as much (`RingShade::rows`):
what is outside a window keeps the light and dark it has to somebody standing there. Test:
`from_a_room_the_shade_outside_is_held_back_as_the_sunlight_is`.

The present pass then mixes in **the glow** (`bloom.rs`, `bloom.wgsl`): 4 parts in 100 of every pixel's light
lands round it, as in a lens and an eye (`data/lighting/bloom.ron`), with no threshold, so an evenly lit wall
is unchanged and a lamp glows. Last, the Sun's glare is added and the one tone curve
([hdr-scene-target.md](hdr-scene-target.md)) turns light into the screen's colours.

### 2.8b What is much brighter than the rest

One exposure cannot show a midnight street and the room behind a window in it: the room is two hundred times brighter, so it was a white
hole. An eye there sees the lamp, the furniture and who is home, because the few cells that look at the window close down
by themselves (that is what `sunlit` above already did for the Sun's light on things). So the present pass holds back what is more than `own.beyond`
times as bright as what the eye is used to (8; in a street under its lamps 4.5, or the brown wood in a lit room is shown so bright that it is pink), and leaves `own.keeps` (0.1) of every doubling past that
(`eye_own.rs`, `own_share`). By day nothing on the ground is that bright. An HDR display shows a
lit window really brighter than the street, so there only half as much is held back.

How far it closes down goes by the bright things round a spot, not by the spot alone: twelve looks over a disc a twentieth of the
picture's height wide, in doublings, at what is itself bright. What is up to three times brighter or darker than that keeps all of
its difference, so the chair stays dark in front of the lamp. This is what games call local exposure, without its fault: a blurred
picture of the brightness puts a dark or a bright rim round a window's edge, and here the dark wall beside the window does not
count, and nothing dimmer than a third of where it begins is touched. It costs nothing for the pixels that are not bright. (Until 2026-12-24 it went by
the pixel alone, which left a quarter of the contrast too: seen from the street, rooms were flat bright panels.) Showcase
`{"eye_own":"0"}` shows bright things as a camera does.

**And what is much darker, by day** (2026-12-24). At noon on the town square the roof's dark steel gets five to nine hundredths of the
light the ground does. That is right, but a screen shows it as black, where a person there sees ribs and bolts: the cells that look at the
roof have opened. So by day what is under `own.dark.below` (0.25) times what the eye is used to is lifted by half of what it lacks
(`keeps` 0.5 of every halving is left), at most 2.5 times (`most`). It goes by the dark things round a spot, as above, so the sky beside a
beam puts no rim on it and a rib stays darker than its plate. A spot is lifted the less the brighter it is itself, not at all at 1.2 times
where it begins; and what is darker than the spot itself counts for nothing, black space or paint (2027-01-01: each of the twelve looks that
met a dark number on a lit wall printed a pale copy of it, up to 27 steps of 255 beside it; seen in a hall under the homes). It begins where the eye is used to 300 nits and is in full from 1,500
(`by_day`): out of doors by day. In rooms and under the stars nothing is lifted, nor are the stars.

**And under a street's lamps** (`at_night`, 2026-12-26). In a lit square at 20:00 the palest face in a row sent back five times the light of the
darkest, which is what their skins differ by, and the screen showed it twelve times as bright: near black the tone curve makes a tenth as much light
a thirtieth as bright. So a very dark face three metres off had hardly any eyes or mouth. The opening of the day put on there did nothing for it (tried 2026-12-26):
a face under lamps is a fifth of what the eye is used to, just where the day's rule begins, and the dark roof over it, a tenth, came out twice as
bright. So the night has numbers of its own: it begins sooner, at `below` 0.6, and does less (`keeps` 0.6, `most` 1.8), from 0.4 nits, in full
from 1 to 8, and gone at 30, where a lit room begins. The meter does not follow it: `by_day` alone tells the meter that it is day.
Seen in the game that evening with these numbers: the darkest of five faces is shown at 0.58 percent of white in place of 0.31, the others up to a third
brighter, paving and garden as before. Beginning at 1.0 lifted that face to 0.84, but pale ghosts of the clothes lay on the asphalt round them. Showcase `{"eye_own":"bright"}` leaves only the
first half on.

**Stars beside something sunlit** (2026-12-26). In space they were drawn as if nothing else were in view. Now they step back by what the eye is used
to (`sky_frame.rs` `beside_light`): the Milky Way between 0.02 and 2 nits, the brightest stars' halos last, at 300, and no star shows more than its
own light. Settings > Graphics > Sky, Stars beside bright things, says how much stays: 0 is an eye's black space, 1 a film's sky, a quarter
when you start. Aboard and on the ground nothing changes. Not seen in the game yet.

### 2.9 What an eye takes for white

Until 2026-12-23 a street under its lamps at midnight was orange all over, and a kitchen under grow lights yellow: right for a
camera set for daylight, wrong for anybody standing there. Each kind of cone in an eye turns itself down to the
light it gets, so paper looks white by the Sun and nearly white under a lamp with a third as much blue. The
present pass now does the same to the picture (`eye_white.rs`), just before the tone curve:

- **Von Kries' rule**: red, green and blue are each multiplied so that the light's own white comes out as the screen's. A white
  thing keeps its brightness. Until 2026-12-25 it was done to the three cones' answers (CAT16's matrix) instead. The renderer lights a
  paint channel by channel, so only the first gives every paint its own colour back: by calculation, the town hall's yellow under a
  deep amber lamp came out grey and the red of its parasols purple.
- **Part of the way** (`share`, 0.85): real eyes never quite get there. The white settled on lies between the
  lamp's and the screen's, on their geometric mean weighted by that share (Shen and Fairchild, 2023, PLoS ONE 18(8)
  e0290017). The number is CIECAM02's degree of adaptation: 0.83 in a street of one nit, 0.87 in a room of thirty, 0.99 on a
  dull day. Until 2026-12-24 it was those authors' own fit, 0.64, and rooms lit by day from a lawn were green.
- **Most of it at once, the rest slowly** (`at_once` 0.6, `half_life_s` 20): Rinner and Gegenfurtner (2000, Vision
  Research 40) found about 60% of it there within 25 thousandths of a second and the rest coming with a half-life of 15
  to 20 seconds. After a jump all of it is there.

**The light, not the view.** It goes by the light that falls where you stand, so a forest stays green and a desert red. In
a room that is its lamps and what its walls send back (one texel of the probes' picture); in the open the lamps
near, the Sun, a ring's own light and the sky's; in a yard or a street with no roof, both. In the open the lamps are counted over the
ground before you as well, at fifteen places as far as 60 m ahead (`light_before` in `exposure.rs`): between two street lamps
next to nothing of either falls on you, so until 2026-12-25 the ship's town square at midnight was seen by the ring's quarter of a lux of amber,
and its yellow and red walls, which stand in the lamps' much whiter light, came out green and purple. A ring's 55,000 street lamps
stand in no list, so the processor does the shader's own sum for them (`street_light.rs`, the copy of `pbr/87-street-lamps.wgsl`); and on a
ring's deck the places are half a metre over the deck however high the eye is, so from a balcony the street's lamps still count. The compute pass that counts the brightness reads the sky's and the room's
colour on its way, and the processor reads them with the counts. In next to no light it drifts back to white.

**A low Sun is not white** (2026-12-26, `on_level_ground` in `exposure.rs`). Under a sky the Sun counts as much as level ground gets of it: in full
from 30 degrees up, a fourteenth at two degrees, nothing when it sets. The ground and an eye get the sky's light then, so that is the
evening's white, and what still faces the Sun is golden and then red. Counted in full, eyes took the sunset's own orange for white, and
clouds were gray before a green sky.

**Nobody takes a sunset for white** (2026-12-26, `Numbers::evening_at`). Seen in the game with the rule above alone, clouds at sunset were a brown
gray and the sky from 5 km up olive: the eye got used to the blue of the sky and to the violet after it, and took both away. With the Sun low
the light under a sky now counts as strongly as ever and has no colour for the eye: from 12 degrees over the horizon down to 4 by and by, whole until
8 under it, and back at 14 under it (`evening`, `data/lighting/exposure.ron`). Lamps keep their colour for the eye, so a lamp-lit street at dusk is
as white as at night. By day nothing changes.

**Only what that light lights** (`White::shown`, `as_used_to` in `present.wgsl`). Each part of an eye gets used to what it looks at, so a lit
window across an amber street is the colour it is; while the whole picture was whitened for the amber, every such window and glasshouse at night
was bright blue. Under amber light not even white paper sends back more than a little blue, so the test is how much a pixel holds of what the light
lacks: up to twice a white page's share it is seen by that light and whitened in full, from eight times that it has a lamp of its own and is
left as it is, and between them it is part of the way. A strong paint holds little blue in any light, so what is 128 times as bright
as the page is taken to have a lamp of its own whatever its colour (from 32 times part of the way): the walls of a lit room
seen from a dark street were pink (2026-12-25). It must also lean from the page's colour toward white, but a little is
enough: what a warm street lamp lights is only a third of the way from the ring's amber night, and while that made it a third a lamp's
own and two thirds the night's, every pool of lamplight was grey.

A camera screen in the world keeps its light's full colour: a camera has no such habit unless it is given one.
Showcase `{"eye_white":"0"}` and `"1"` compare in one running game.

### 2.10 Colours fade in the dark

An eye's cones see colour and need light; its rods see by starlight and know no colour. So by night in the open reds are nearly
black, blues are the bright ones and everything leans a little to blue. The present pass does it (`by_night`,
`eye_night.rs`), on the light, before a person's own colour look and the tone curve:

- **How much colour is left** is `m` of CIE 191:2010, the standard for lighting that dim: 0.7670 + 0.3334 times the
  logarithm of the brightness, which is all of it at 5 nits and none at 0.005. A street lamp's pool is 1 to 3 nits, a full Moon's
  ground 0.02, a starlit field 0.0005. The brightness is the middle (by the logarithm) between the pixel's own and what the
  eye is used to, so a dark coat in a lit room keeps its colour, and the pixel's own where that is more, so a lit window in a dark
  street does too. The half and half is ours.
- **Some always is** (`colour_left`, 0.35). By the standard a starlit field has none, and on a screen that reads as an old film
  and not as a night; painters and film makers keep some. A choice, not a measurement. The northern lights as shown keep more of
  theirs (`keeps_color`, environment-fields.md, "Curtains").
- **What is left without it** is the rods' answer: 0.018, 0.597 and 0.386 of a screen's red, green and blue, the row Google's
  Filament (Apache-2.0, `ColorGrading.cpp`) works out from the rods' measured curve, so white keeps its brightness.
- **The tint** (`night.tint` in `exposure.ron`) is an estimate. Rods feed the cones' own paths, blue the most (Cao and others, 2008), but
  how blue a night looks has no agreed number.

A screen shows even a starlit field at tens of nits, where the person's own eye sees every colour: that is why the picture has to do it.
Camera screens in the world keep their colours. Showcase `{"night_sight":"0"}` and `"1"` compare in one running game.

## 3. Data and modding

- `data/lighting/exposure.ron` and `data/lighting/bloom.ron`: how eyes adapt and how bright lights glow. A
  saved change shows in the running game at once.
- `data/lighting/light_types.ron`: add an entry (id, name, kind, colour, lumens, range, cone or
  length, watts) and it is placeable. It is compiled in (`include_str!` in `light.rs:65`): a change
  takes a rebuild, which falls short of the "moddable with a text editor" rule.
- `data/gui/shadow_levels.json` and `data/gui/bounced_light_detail.json`: the shadow and probe
  levels, their sizes and their words; read at start.
- Graphics settings in "Light and sky" (`data/gui/graphics_settings.ron:124` onward): Sun shadows,
  Room light shadows, Many lights at once, Bounced light detail, Shadow strength, Aerial haze
  strength, Light shafts, Sun glare, Near shade; and in "Image": Brightness, Eyes get used to the light
  gradually, Eyes get used to a light's colour, Colours fade in the dark, Glow around bright lights. Each row names what it costs.

## 4. Interfaces

- `Renderer::set_sun_light`, `set_fill_light`, `set_point_lights`, `update_light_tiles`: called once
  a frame from the engine's sky and world-pass stages.
- `light::gpu_packed` / `gpu_packed_with_slabs`: the 64-byte GPU light layout, shared with the
  room GI probe update (which rewrites the buffer with each light's floor-slab run).
- `light::light_type(id)`: lookup by id for placed lights.

## 5. Rules that must stay true

- **The CPU twins move with the shader**: `key_lights.rs` with `body_sun`/`layer_sun`, `atmo_luts.rs` with
  `sky_view_lut.wgsl`, `light::falloff` with its three shader copies; the lockstep tests fail otherwise.
- **Light is measured, never tuned to be seen.** A lamp has the lumens on its box. If a place looks too dark,
  it needs another lamp, or `exposure.ron` says the wrong thing about places that dark.
- **No light cap in software**: the count is bounded by the storage buffer and the 256/2048 list,
  and the F2 overlay shows the live count against the frame rate.
- **Each pass honours its own light count**, tiled or not (v0.1155).
- **No sky means exactly the floor**: interiors must stay bit-identical to `AMBIENT_FLOOR` with no
  sky.

## 6. Limits and known gaps

- **One exposure for the whole picture**, but for what the Sun lights: from a dim room the sky in the window is
  white, where an eye would still see it blue. Not built: an exposure of its own for each part of the view.
- **Sharpness by starlight.** Rods see coarsely, so an eye cannot read by the stars. Not built: a starlit picture is as
  sharp as any other.
- **Emissive surfaces do not light their surroundings** (a TV, a screen, lava); `Emissive` lights
  resolve to points, and only the energy door adds a light, hard-coded in `frame_world_passes.rs`.
- **The global-light checkbox** is construction-page only, unsaved, and its label is an English
  string in code (`construction.rs:815`), outside `data/i18n/en.json`.
- **Stale comments** (code this document cannot edit): the header of `light.rs`
  says the shader "evaluates up to 8 lights" and that bars render as points (both
  untrue since v0.782 and v0.786); `frame_world_passes.rs:107` says "up to 8 nearest";
  `frame_sky_light.rs:25` says the default restores "the cool fill (0.6)", deleted in v0.1104.
- **Unresolved here**: `celestial.rs:128` writes the live light count into the celestial pass's
  uniform (v0.976, so room lights reach the planet terrain), while the v0.1155 comment in
  `frag_tail` says that pass's count is 0. Which is current was not settled by reading.

## 7. What is next

Written plans: [renderer-roadmap.md](renderer-roadmap.md) section 0, and the two lists of
what lighting still lacks (0a outdoors, 0b indoors). The later rungs of room light shadows are in
[local-light-shadows.md](local-light-shadows.md).

## 8. Where to look

- A surface too dark or too bright: `frag_tail`, then the source's own file in the table of 2.1.
- Night too black or too lit: `key_lights::leading_moon` and its tests
  (`key_lights.rs`), then `data/lighting/exposure.ron`.
- Shadows too blue or too weak: `sky_ambient.rs` tests and the "Shadow strength" setting.
- A lamp not lighting: the 256/2048 truncation and the tile cap in `frame_world_passes.rs` and
  `light_tiles.rs` (tests `enclosing_light_reaches_every_tile`, `side_light_stays_on_its_side`).
- History: BUG-057 (the night side glowed from four unlit-light leaks, fixed v0.1083.0), BUG-061
  (strip-light endpoints tracked the player, fixed v0.1095.0), BUG-062 (the ambient occlusion aura
  round every tree, fixed v0.1100.0), in `docs/BUGS.md`.

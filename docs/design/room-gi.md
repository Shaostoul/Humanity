# Room GI: per-room irradiance probes

Written 2026-09-27 with rung 1. Line numbers drift; grep the names.

**Checked against the code 2026-12-11:** the sun limit in section 5 and Next item 1 updated for
the near sun view (landed 2026-11-10); the "no memory size" note rechecked for wgpu 30.

## 1. The problem

Ship interiors had no indirect light at all. The interior passes write the whole
camera uniform and zero the pad that carries the local up, so `frag_tail`
(`assets/shaders/pbr/80-fragment-shared.wgsl`) decides the fragment is not
under a sky, `sky_ambient` returns 0, and the indirect term is exactly
`AMBIENT_FLOOR` = 0.005: a silhouette floor, not light. Point lights cast no
shadows and have no indirect term either.

Measured at `25b-mushroom-racks`, 1600x900 (photograph-home rig): the floor box
(900,700)-(1300,850) reads sRGB 146 (about 0.20 before the tone map) and the
wall box (1000,350)-(1300,480) reads 4.0, which is the ambient floor. The wall
sits at 2.5% of the floor. A closed room at mean reflectance 0.5 returns about a
quarter of the floor's light to its walls by interreflection alone (the
integrating-sphere relation `E_ind = rho * Phi / (A * (1 - rho))`, about 0.24 to
0.31 of the floor's direct illuminance for a 10 x 10 x 3 m room).

## 2. The destination: DDGI, one grid per room

Dynamic Diffuse Global Illumination: a lattice of irradiance probes, each
updated every frame by tracing a rotated set of rays and blending the result
into an octahedral irradiance map and a depth-moment map, with the previous
frame's probes supplying every bounce after the first (Majercik, Guertin,
Nowrouzezahrai and McGuire, "Dynamic Diffuse Global Illumination with Ray-Traced
Irradiance Fields", JCGT 8(2), 2019). A shading point blends the eight probes
around it, weighted by a smooth backface term and a Chebyshev visibility test on
the depth moments. Relocation and classification (Majercik, Mara, Shirley and
McGuire, "Scaling Probe-Based Real-Time Dynamic Global Illumination for
Production", JCGT 10(2), 2021) move probes out of geometry and switch off the
ones that can see nothing.

The change this project makes: ONE GRID PER ROOM, and a fragment samples only
its own room's grid. DDGI's classic failure is light leaking through a thin wall
from a probe on the far side; the Chebyshev test reduces it but cannot remove it
where a wall is thinner than the probe spacing. Here the probe on the far side
belongs to a different grid, so the leak cannot happen by construction. The ship
is authored as rooms (`HomeStructure::detect_rooms`), so the partition comes for
free.

## 3. Rung 1, as built

Rung 1 is the whole architecture with the simplest scene representation: each
room's probes trace against the room's own box, analytically. The storage
format, the update, the blending and the sampling are DDGI as published; rung 2
replaces only the box intersection.

**Rooms.** `engine/room_gi.rs` turns the detected rooms (`RoomInfo`, flood-filled
AABBs) into `RoomBox`es on every home build or edit. Each vertical face snaps out
to the room-side surface of the wall it stands against (the flood fill stops up
to one 0.5 m cell short) and takes that wall's exposed material colour from
`data/blueprints/wall_materials.ron`, overlap-weighted where several walls share
a face and the zone shell's colour for any bare stretch. The floor takes the
shell material, the lid the roof material. A glass roof passes `1 - alpha` of
the light (that is what the renderer's alpha blend lets through a pane) and
reflects `alpha * colour`. Every reflectance is clamped to 0.95.

**Lattice.** 1 m target spacing, `ceil(size / 1 m) + 1` probes per axis (never
fewer than 2), probes at cell centres so none sits on a surface. The mushroom
room is 11 x 4 x 11. A room that alone would hold more than 8,192 probes
coarsens by itself (the 8 m commons hall holds 17,640 at 1 m, the 1.1 km street
60,555), so one hall cannot coarsen every bedroom. The whole ship is capped at
32,768, and the player's OWN HOME comes first (`lattice_for`, 2026-10-20): its
rooms keep 1 m, the rest of the ship takes the finest common spacing that fits
in what the home leaves, and only a home that alone holds more than the cap
coarsens too, which the `[RoomGI] N rooms, M probes of 32768: home ..., others
...` log line then says. The shipped ship on 2026-10-20 (the ship file with the
shipped homestead on plot p1, counted by
`engine::room_gi::tests::the_shipped_home_keeps_its_designed_probe_spacing`
with `--nocapture`, which prints every room): 41 rooms that would hold 109,497
probes at 1 m; the home's 23 rooms hold 22,092 at 1 m, the other 18 hold 9,878
at 2.50 m (6,630 of them the street's), 31,970 in all. Before the priority,
the rooms added elsewhere on 2026-10-05 (the street, the second commons, the
cabins) had coarsened every room together to 1.33 m, 26,804 probes, the home
included, without anyone choosing that. The 31,874 this paragraph gave until
then was the 34-room ship of 2026-10-03.

**Bounced light detail (2026-10-20).** The 1 m spacing and the 32,768 cap are
the defaults of a setting, Settings > Graphics > Light and sky > Bounced light
detail, not constants: `lattice_for(rooms, budget)` takes a `ProbeBudget`
(the home's target spacing and the ship's cap; one room's cap is a quarter of
the ship's, 8,192 at the default). The levels are data,
`data/gui/bounced_light_detail.json`, read once at start and held to what the
atlas can hold (spacing 0.25 to 64 m, a cap whose atlas stays within 8,192
texels, about 156,000 probes). Each probe takes 3,392 bytes of video memory
(its 10 x 10 and 18 x 18 tiles at 8 bytes a texel), so a level's memory is its
cap x 3,392 bytes, which the setting shows beside each level. The table below is
the layout BEFORE probe streaming (2026-10-20), when every room of the ship held
probes at once and the home kept its spacing by coarsening the rest; since probe
streaming (2026-10-21, "Probe streaming" below) the cap is the residency budget,
the rooms nearest the player hold probes at the level's spacing, and the "home"
and "rest of the ship" columns no longer describe what is held. The Ambient level
(no probes, 712,800 bytes since 2026-12-22) sits below Low. On the shipped
ship (2026-10-20, `engine::room_gi::tests::every_bounced_light_detail_level_fits_the_shipped_ship`
with `--nocapture`; the real atlas is up to one more row of each tile kind,
under 1.8 MB, above the figure shown):

| Level | Home spacing | Cap | Memory | Probes laid out | The home | The rest of the ship |
| --- | --- | --- | --- | --- | --- | --- |
| Low | 2 m | 8,192 | 27 MB | 8,178 | 4,806 at 2.00 m | 3,372 at 3.90 m |
| Medium | 1.5 m | 16,384 | 54 MB | 16,331 | 8,328 at 1.50 m | 8,003 at 2.12 m |
| High (default) | 1 m | 32,768 | 107 MB | 31,970 | 22,092 at 1.00 m | 9,878 at 2.50 m |
| Ultra | 0.75 m | 65,536 | 213 MB | 65,522 | 49,280 at 0.75 m | 16,242 at 2.00 m |

High is exactly the lattice this section describes above.

The frame's work does not change with the level: the update traces at most
4,096 probes a frame whatever the count, so a finer level costs memory, and
the rooms far from the camera are relit less often (every 16 frames at Ultra's
cap instead of every 8). A change applies the next frame (`engine::room_gi`
hands the level to `Renderer::set_room_gi_budget` before every rooms
hand-over and once a frame): the rooms are laid out again, the atlas is made
again at the new level's size (smaller too: a lower level is chosen to give
the memory back, `atlas_probes_after`), the camera bind groups are rebuilt,
and the cleared probes fill back in over the next updates. The setting also
names the graphics card and its own memory, and warns when a level would take
more than a twentieth of it: wgpu reports no memory size (checked in wgpu 30.0.2, the version since
2026-12-07: `AdapterInfo` carries name, ids, type, driver and backend, and the memory budget the
DirectX 12 backend reads is used only for its own out-of-memory thresholds), so on Windows it
is read from the card's driver install record
(`HardwareInformation.qwMemorySize` under the Display class key, matched by
PCI vendor and device id, read only), recorded once at renderer start
(`bounced_light_detail::note_adapter`). An integrated GPU shares main memory and is
not checked.

**Storage.** One Rgba16Float atlas, 8100 texels wide: every probe's 8x8
octahedral irradiance tile (10x10 with the 1-texel border) in the top region,
its 16x16 depth-moment tile (18x18) below. The border holds the octahedral wrap
(edges mirrored, corners from the opposite corner) so a bilinear tap at a seam
reads the right neighbour. The irradiance texels' alpha carries the probe's
update count. The atlas grows with a quarter of headroom and is zeroed by a
compute clear whenever the rooms change.

**Update** (`assets/shaders/room_probes_update.wgsl`, one compute pass before the
scene pass). `cs_trace`: one workgroup of 64 threads per probe, one ray each,
from a spherical Fibonacci set turned by a fresh random rotation every update.
A ray hits the box face it exits through. The hit is shaded as a Lambert surface
of that face's reflectance lit by:
- the room's OWN lights, with exactly the fragment loop's attenuation (the line
  light closest point, the range window, `intensity / (1 + d^2)`, the spot cone
  and the 0.001 floor). A light belongs to the room its position (a line light's
  midpoint) lies in, so one room's lamp never reaches another's probes;
- the sun, only if the way from the hit to the sun leaves through a glass lid,
  times the lid's transmittance (the box is convex, so that is the whole test);
- the previous update's probes of the same room, sampled exactly as a fragment
  samples them, which is every bounce after the first.

A ray that meets a glass lid also brings back the sky through it from this
frame's sky-view table (zero when there is none, as aboard a station in orbit).
Each thread then folds the 64 rays into one irradiance texel (cosine-weighted
mean radiance, DDGI's normalisation) and four depth texels (mean distance and
mean squared distance, weighted `cos^50`), blends into the previous values and
writes the tile and its border into a scratch texture; `cs_resolve` copies the
finished tiles into the atlas (a probe's bounce reads its neighbours while they
are being rewritten, so the atlas is read-only in the trace). The blend is a
running mean over a probe's first updates (1, 1/2, 1/3, ...) settling at DDGI's
hysteresis of 0.97, so a fresh or cleared probe is right after one update
instead of creeping up at 3% a frame.

Budget: at most 4096 probes a frame, the camera's room first (all of it every
frame, or a moving window of three quarters of the budget through a room bigger
than that) and the rest of the ship round-robin, so the acre is refreshed about
every eight frames. Past 60 m from every room the update stops and the probes
keep what they have.

**Sampling** (`assets/shaders/pbr/85-room-gi.wgsl`, shared text between the
megashader and the update shader). The room is picked half a metre along the
normal and accepted within 0.25 m of a box: an inside wall face picks the room
it faces, and the outside of the hull picks nothing. The room table is written
in pick order (`room_probes::pick_order`): the smallest room first, so every room
is ahead of any room whose box contains it (the commons hall's box contains nine
small rooms). A pixel asks the ROOM GRID which of them to test ("The room grid", below), and the
first box containing the point wins. Then DDGI's sample: the 8 probes of the cell around the point
offset 0.1 m along the normal, each weighted by the smooth backface term, the
Chebyshev test on its depth moments, the weight crush at 0.2 and its trilinear
weight, blended in square-root space. A probe with no trilinear weight is
skipped with its fetches, which is four of the eight on any floor, wall or
ceiling. In `frag_tail`:

    if (HAS_ROOM_GI && !under_sky && !screen_emitter && out_alpha >= 0.999) {
        ... indirect = max(room_light, AMBIENT_FLOOR)
    }

Two kinds of fragment keep the old floor. A screen, whose colour replaces the
lit result, so the sample would be thrown away. And a see-through surface (a
pane, a tent's film): its colour in this renderer is the tint of an alpha blend,
not a diffuse reflectance (clear glass and film reflect almost nothing
diffusely; what shows on them is what is behind them and the specular), and in
the tent overdraw of the mushroom room its sample was a third of the sampling
cost.

**The visibility test runs only where it can change the answer.** Inside a room
whose probes trace only its box, DDGI's Chebyshev test is an identity: the box is
convex, so a probe's ray toward any point inside it leaves the box no nearer than
that point, the stored mean depth is never short of the point's distance, and the
weight is 1. The twin checks this on every face and through the interior
(`visibility_is_an_identity_inside_a_box`: no sample moves by 0.05%). The test
and its depth fetch were also half the sampling cost, so a per-room flag
(`ROOM_FLAG_VISIBILITY`, WGSL `GI_ROOM_VISIBILITY`) decides whether a room runs
it: rung 1 leaves it off everywhere, rung 2 sets it for the rooms whose contents
it traces, and `showcase {"room_gi_vis":"1"}` forces it on for A/B. The depth
moments are written every update regardless, so rung 2 finds them converged.

`HAS_ROOM_GI` is a FEATURE switch, a second kind beside the three shell
switches: it guards a block in the shared tail and is live in more than one
class, the surface and vegetation PSOs (the classes that draw the inside of a
room), and compiled out of the terrain, water, shell and cloud PSOs.
`pipeline.rs` (`ShaderClass::live_features`, `ALL_SWITCHES`) and
`shader_loader::validate_wgsl` hold it to the same rules as the shell switches.
Outside every room the old floor stands, bit for bit.

**Bindings.** Group 0 bindings 5 to 7: the atlas, a bilinear clamp sampler, and
the room table (a 64-byte header, then 160 bytes per room). All four camera bind
group sites go through `pipeline::camera_bind_group`, and every grow path
(lights, environment regions, the room GI atlas and table) now calls one
`Renderer::rebuild_camera_bind_groups`, which rebuilds the sun-shadow pass's
camera bind group too (the lights grow used to leave that one stale).

**Units.** Nothing new. A probe stores the cosine-weighted mean radiance, E/pi,
the same quantity `sky_ambient` returns, so the tail's `albedo * indirect * ao`
reads it directly. `watts` is not read.

**Dev switch.** `showcase {"room_gi":"0"}` makes the room table say "off" (every
fragment keeps the old floor) and skips the dispatch, so a capture and its
room-GI-off twin in one boot differ by exactly the light the probes add, and the
cost is `gpu.room_probes` plus the difference in `gpu.scene` and
`gpu.transparent`. `{"room_gi_vis":"1"}` forces the visibility test on in every
room. `{"bounced_light_detail":"low"}` sets the Bounced light detail level
(any id the levels file lists; the rigs release it to `"high"` between
vantages, `scripts/lib/showcase-pins.js`), so one boot can photograph and time
every level; give the light a few seconds to settle after each change. The rigs: `node scripts/photograph-home.js --ab room_gi` photographs every
home vantage both ways (`--vantages FILE` tries poses without touching the
shipped list), the home vantage `25c-oyster-rack-close` is the close shelf-and-
block pose the acceptance reads, and the probe-sweep vantage
`great-room-face-6-room-gi-off` is `great-room-face-6`'s twin (probe-sweep resets the
switch between vantages with the other sticky pins). The Performance page counts
`gpu.room_probes` in the homestead row, `cpu.room_probes` in the uploads row, and
the atlas with the render targets.

**Files.** `src/renderer/room_probes.rs` (layout, math, CPU twin, tests),
`src/renderer/room_probes_gpu.rs` (atlas, table, update, bind group rebuild,
`RoomGi::set_budget`), `src/renderer/bounced_light_detail.rs` (the Bounced
light detail levels, their memory and words, the card's own memory),
`src/engine/room_gi.rs` (rooms to boxes, the per-frame hook, the level),
`assets/shaders/pbr/85-room-gi.wgsl`, `assets/shaders/room_probes_update.wgsl`,
and one line each in `lib.rs`, `world_load.rs`, `home_meshes.rs`.

**Tests** (the CPU twin is the WGSL transcribed name for name; each test was
seen failing first against a deliberate mutation, recorded in its comment):
- `closed_box_converges_to_the_integrating_sphere_value`: uniform direct light
  in a closed box converges to `rho * E0 / (pi * (1 - rho))`. Measured 0.7424
  against 0.7427 at rho 0.7.
- `closed_box_with_a_lamp_matches_the_mean_direct_light`: a real lamp in a 4 m
  cube, against the area-mean direct light. Measured +7.4% (the lamp's brightest
  patches are also nearest the probes).
- `with_the_lights_off_the_glow_decays_to_the_floor`: no self-sustaining energy.
- `a_probe_never_reads_the_neighbouring_rooms_light`: room B stays exactly 0 with
  a lamp in room A, and the shared wall's faces pick their own rooms.
- `visibility_is_an_identity_inside_a_box`: why rung 1 skips the Chebyshev test.
- `octahedral_encode_decode_round_trips`, `tile_border_copies_the_texel_across_the_seam`,
  `the_sun_comes_in_through_the_glass_lid_only`, `lattice_and_layout_are_what_the_design_says`
  (a hall coarsens alone, a bedroom keeps 1 m).
- `room_probes_gpu::tests`: the update shader validates with its three entries,
  naga's layout of `GiHeader`, `GiRoom`, `GiParams` and `GiLight` matches the
  Rust records byte for byte, and the shader's constant tiles-per-row match
  `AtlasLayout`.
- `pipeline.rs` `the_room_gi_sample_is_guarded_by_its_switch_in_the_tail` and the
  updated permutation tests; `shader_loader` refuses a megashader without
  `HAS_ROOM_GI`.
- `engine::room_gi::tests`: the shipped ship's rooms become sane boxes; a face
  takes the wall it stands against; every Bounced light detail level fits the
  shipped ship with the home at its spacing.
- Bounced light detail (`bounced_light_detail::tests`): each level's spacing
  and cap reach `lattice_for`; the words beside each level are its cap x 3,392
  bytes; the levels file is held to what the atlas can hold; a level over a
  twentieth of the card is warned about; a card finds its own install record.
  `room_probes_gpu::tests`: a level change marks the atlas for rebuild, smaller
  as well as bigger (and, ignored because it needs a GPU,
  `a_level_change_remakes_the_atlas_on_a_real_device` drives
  `RoomGi::set_budget` itself).
  `config::saved_servers_tests::every_offered_bounced_light_detail_survives_a_restart`.

### Floors between storeys (ship homes increment 7, lane L, 2026-10-21)

A solid floor slab stops lamp light and sunlight, in the lighting and in the room GI. One switch,
`HAS_SLAB_OCCLUSION` (05-overrides), live in the Surface and Vegetation entries (the
`HAS_ROOM_GI` set) and dead in the rest; it is the first operand of both of its guards, and
`validate_wgsl` refuses a megashader without it. Glass slabs are never occluders.

- **Data, no layout change.** The room table (group 0 binding 7) carries, after the rooms, the
  sun's list of solid slabs (its count in `header.atlas.w`), then each light's RUN of slab rows,
  which the light names in its unused `cone_inner.yzw` (first row, row count, and its one layer's
  mid-plane height). `update_room_gi` writes the rows in render space every frame and rewrites
  the scene light buffer only when slabs exist or existed last frame, so a one-storey home takes
  exactly the old path. Runs carry any count: the light-budget analysis allowed 3 slabs a light,
  but in the homestead 12 of its 49 lights reach more than 3 and the workshop's 15 m panels 11,
  and an unlisted slab leaks.
- **Lamps.** In frag_tail's light loop, after the range reject, a light with a run skips the
  fragment when the line to it crosses a slab of the run.
- **On a ring** (2026-12-24, BUG-785): the floor is laid in flat plates, each turned a little to the next, and a slab on
  another plate than the eye's is turned with what is drawn there (`OccluderSlab::laid`). A layer row carries its plane,
  how much it leans and its height where z is 0, in the w of its two corners. A light's one-layer shortcut is for level layers only.
- **The sun.** `sun_shadow_offset` asks the floors first (then the map, now `sun_map_offset`),
  ahead of the map's shadows-off return, so a floor stops the sun with sun shadows off; the tail's
  sun term and the four in-entry `sun_shadow` sites all go through it (the BUG-060 rule by
  construction). It runs only within 1 m of the rooms' box, so planet vegetation never walks the
  list.
- **Exact speed-ups, each measured:** rows nearest the eye or light first; slabs sharing an
  underside and top grouped into one LAYER so the crossing is computed once per layer; a
  one-layer plane shortcut; a 16 x 14 occupancy grid per layer row in its spare integer lanes.
  The CPU twin (`OccluderSlab::blocks_segment`, `sun_blocked_by_slabs`) is the per-slab
  reference; `run_blocks`, `segment_walk`, `sun_walk` and `layer_grid_holds` transcribe the
  WGSL, and two tests hold the layered walks to the per-slab answer (69,540 sun cases, 6,007 lamp
  points).
- **Room boxes per storey** (`src/engine/room_gi.rs`): a room under a solid slab gets an opaque
  lid at the slab's underside; under glass the lid passes the glass transmittance times what
  reaches it from above; an upstairs room's floor reflects as its slab does; only walls standing
  in a room's storey (2 m or more of overlap) face it. No room box holds a solid slab, so the
  probe update tests none (a test pins that).
- **Dev pin:** showcase `slab_occlusion` "0" off, "1" on, "sun" or "lamps" one half alone.
- **Cost** (gpu.scene, 2560 x 1387, same-boot same-park pairs, DXC): nothing measurable with no
  slabs; on the shipped homestead great-room-face-6 +0.14 ms, home-racks-noon +0.08, the upstairs
  bedroom (vantage home-upstairs-bedroom-noon) +0.53 (sun +0.08, lamps +0.45; about 0.22 ms at
  1600 x 900). Upstairs most lamps in range are ground-floor lamps lighting up through the glass
  lids, which nothing blocks, so each pays its layer-row read (~8.5 ps a lamp). Next if it
  matters: pack the layer rows (fewer loads a walk), cull runs per light tile, the near sun
  cascades for walls.

### The room's ambient colour (the "Ambient" level, 2026-10-21)

**Why.** On 2026-10-20 the operator asked why a room needs thousands of probes
when its textures could simply be brighter. A brighter texture is light that is
always on: it would not dim when a lamp is switched off, and a room with no lamp
would glow. The middle answer, promised to him that day and built here: one
colour per room, worked out from that room's own lamps and windows. It is the
lowest Bounced light detail level, "Ambient", below Low, and it is also what
every room shows while its probes are not resident (probe streaming, below).

**What it is** (`room_probes::room_ambient`). The integrating-sphere relation the
probes are already held to (`closed_box_converges_to_the_integrating_sphere_value`),
in the form progressive radiosity's AMBIENT TERM takes (Cohen, Chen, Wallace and
Greenberg, "A Progressive Refinement Approach to Fast Radiosity Image
Generation", SIGGRAPH 1988): every bounce after the first returns the area-mean
reflectance rho_bar of what reached the walls, so for a room box of area A whose
faces f take direct flux Phi_f, with Phi_sky coming in through a glass lid,

    E / pi = ( Phi_sky + (sum_f rho_f Phi_f + rho_bar Phi_sky) / (1 - rho_bar) ) / (pi A)

Phi_f is exactly the probes' direct light (`direct_irradiance`: the room's own
lights with the fragment loop's attenuation, and the sun only where the way to
it leaves through the glass lid); the sky's first arrival counts whole because
the fragment has no sky term indoors (the probes carry it the same way), the
lamps' and the sun's first arrival do not because the fragment lights those
itself. A glass lid reflects its `alpha x colour`, so what it lets out is lost
from the bounce, as in the probes. The integral is a FIXED grid, 8 x 8 cells on
each face and 64 cosine-weighted sky directions: no noise and no hysteresis, so
a room never shimmers and a lamp switched off darkens its room that very frame.

So it **follows the lamps** (`a_lamp_switched_off_darkens_its_room_s_ambient_and_no_other`),
**keeps rooms apart** (a lamp lights only the room it is in, `assign_lights`, as
for the probes), and is **flat within a room**: the wall by the lamp and the far
corner read the same, which is what the probes add.

**On the GPU.** `cs_ambient` (room_probes_update.wgsl): one workgroup of 64 per
room, every frame (a cell of each of the six faces and one sky direction per
thread, a tree sum, the closed form on thread 0) into the scratch's last row;
`cs_ambient_resolve` copies that row into the ATLAS'S LAST ROW, one texel per
room at the room's own index (`GiRoom.lights.w`; the table is in pick order,
which changes every frame). The fragment: `room_gi_irradiance` now returns the
probes' share (the sample times the room's PROBE WEIGHT, `GiRoom.bmin.w`, with
no fetch at all at weight 0) and the room's row; in frag_tail,
`if (HAS_ROOM_AMBIENT && room_gi_weight(room_light.a) < 1.0)` adds
`room_gi_ambient`, `(1 - weight)` times that one texel. `HAS_ROOM_AMBIENT` is a
feature switch (05-overrides), live in the Surface and Vegetation entries like
room GI, the first operand of its one guard; `validate_wgsl` refuses a
megashader without it and `the_room_ambient_colour_is_guarded_by_its_switch_in_the_tail`
pins the guard. On the Ambient level every weight is 0: one texel load per
fragment, no probe fetch, and no probe update at all.

**Memory.** The Ambient level's atlas is the rooms' own rows alone: this row, 8100 x 1 texels, 64,800
bytes (63 KB), and since 2026-12-22 the ten rows of the rooms' faces above it (below), 712,800 bytes
together (696 KB, `bounced_light_detail::ROOM_ROWS_BYTES`); its scratch the same. Before the faces,
measured 2026-10-21 in the running
game, the 32 home vantages of `scripts/photograph-home.js` each taken twice in one
boot (`--ab bounced_light_detail --ab-values low,ambient --ab-settle 5000`, with
`HUMANITY_FRAME_COSTS=1`; no repeat arm, so no noise floor was measured), means
over the 32: the room GI's atlas 29,354,400 bytes at Low against 64,800 at
Ambient; `gpu.room_probes` 0.268 ms against 0.073; `cpu.room_probes` 0.400 ms
against 0.364; `gpu.scene` 8.52 ms against 8.24.

### What a shiny thing sees: the rooms' faces (2026-12-22)

A chrome ring reflects the room it stands in, and the probes cannot give it one: each holds light
gathered from half the room at once. But `cs_ambient` already worked out, every frame, the light
arriving on 8 x 8 spots of each of a room's six faces, summed it into the room's one ambient colour and
threw the spots away. It now keeps them, as what each spot sends BACK:

`refl x (E / pi + the light that has already bounced)`

with `E` the lamps and the sun through a glass lid, and the bounced light read where a probe ray that
hits the same spot reads it. A glass lid adds the sky seen through it. Each face is a 10 x 10 tile, its 8 x 8 spots
and a border that repeats the edge, so a plain bilinear read never bleeds into the next face; six
tiles a room, side by side, in the ten atlas rows just above the ambient row (`gi_face_at`; Rust
`AtlasLayout::faces_y0`, `FACE_TILE`). The first 135 rooms keep theirs (the atlas's width over six
tiles): your own, then the neighbours' in their order. `cs_ambient` writes the scratch, and
`RoomGi::encode` copies the rows across after the pass.

A reflected ray (`gi_room_seen`, 85-room-gi.wgsl) meets the room's box once and reads the spot it hits.
The rougher the surface the wider the cone it stands for: near an edge the light of two or three faces is mixed by
how much of the cone each fills, and by roughness 0.76, where the lobe is as wide as a probe's own, the
probes answer alone. Only a model with its own metal and gloss (material type 30) asks;
[blender-models.md](blender-models.md) section 3 has the rest of what it does with the answer.

Memory: ten rows of 8100 texels, 648,000 bytes, in the atlas and again in its scratch, at every level.
`the_gpu_ambient_colour_seed_and_packing_are_the_twin_s` holds the tiles to the CPU twin on a real card.

**What is not in it:** anything standing in the room. The reflection is of an empty box, the room's own
average colour on each face (`refl`), with no windows, doors or pictures on it. A picture of each room
with its furniture, and reflections of what is on the screen (renderer-roadmap.md rungs 3b and 3c), go over it.

### Probe streaming (2026-10-21)

**The question.** Until now the atlas held every room of the ship at once, so
the ship's size decided every room's spacing. The street, the second commons and
the cabins (2026-10-05) took the home from 1 m to 1.33 m without anyone choosing
it, and the home-first priority (2026-10-20) kept the home at 1 m only by taking
everything else to 2.5 m, the shared Commons included. The operator asked
whether there was another way (2026-10-20); the answer he accepted: only the
rooms near the player hold probes, so the ship's size stops mattering. Hardware
ray-traced GI on cards that support it is the later upgrade, with the probes
kept as the fallback.

**A room near the player** (`room_probes::room_priority`): the distance from the
eye to the room's box (0 inside it), plus 8 m (`STOREY_PENALTY_M`) when the
eye's height is outside the box by more than 0.5 m, a room on another storey
behind a floor. The room the player stands in is first; a room inside another's
box (the Commons hall's nine) is nearer than its container from inside it.

**The budget.** A level's `max_probes` is now the probes held AT ONCE: Low 8,192
(27 MB), Medium 16,384 (54 MB), High 32,768 (107 MB, the default), Ultra 65,536
(213 MB), Ambient 0. The atlas is made at exactly that size when the level is
chosen and never grown or shrunk while it stands. Every room is laid out at the
level's spacing (`lattice_for`); only a room that alone would hold more than a
quarter of the budget (the Commons hall, the street) coarsens, by itself.

**Who holds them** (`Residency::step`, every frame, pure CPU and tested without
a GPU). The WANTED set is the rooms nearest first while their probes fit the
budget; a room too big for what is left is passed over and a smaller, farther
one may still fit. A resident room counts 4 m nearer (`RESIDENCY_HYSTERESIS_M`),
so a player standing at the boundary does not swap two rooms in and out every
frame (`residency_does_not_swap_rooms_at_a_boundary`). A wanted room that is
not resident is placed in the smallest free gap that holds it (best fit),
within 16,384 seeded probes a frame (`MAX_SEEDS_PER_FRAME`, more than the
largest room at any level).

**Eviction.** A resident room no longer wanted FADES OUT over 20 frames
(`LEAVE_FADE_FRAMES`): its probe weight falls from 1 to 0, so its fragments
blend from the probes to its ambient colour, a twentieth of the way a frame,
its probes are no longer traced, and its slots are given away only when the
weight reaches 0 (`a_room_going_out_fades_to_its_ambient_colour`). A room wanted
back mid-fade turns round and rises again. FRAGMENTATION: when the atlas has
the probes a wanted room needs but in pieces, it is PACKED that frame
(`Residency::pack`): every resident room, fading ones included, slides down to
the end of the room before it, so the free probes become one gap at the end,
and the room comes in. On the GPU each move copies the room's tiles down
through the scratch, `scratch_slots` probes at a time, lowest first, before the
compute pass (`RoomGi::encode_moves`; a move is always down, so a chunk never
lands on probes still to be read), so a room of any size moves in one frame and
keeps its light (`a_fragmented_atlas_is_packed_and_takes_the_room_it_needs`, and
on a real device `the_gpu_ambient_colour_seed_and_packing_are_the_twin_s`). The
first cut evicted the farthest room whose place would open a gap instead; on the
shipped ship at Low the street then stayed out in the Commons, every room in the
way nearer than it while 2,000 free probes lay in pieces between them. The
wanted set always fits the budget, so once the rooms fading out are gone,
packing always makes room. Only the space a fading room still holds makes a
newcomer wait.

**A room without resident probes** shows its ambient colour, worked out every
frame for every room (above), so no room goes dark for want of probes. A room
COMING IN is seeded with that colour the same frame (`cs_seed`, `Twin::seed`):
every irradiance texel the colour with an update count of 8 (`SEED_COUNT`), every
depth texel the exact distance to the room's box. The frame before, the room
showed its colour; the frame it comes in, its probes read that same colour (to
float rounding: `a_seeded_room_starts_at_its_ambient_colour_and_converges`);
from then on its own updates take over, the seed weighing as 8 updates in the
running mean, so the first moves it only part of the way.

**Relayout.** A level change makes the atlas again: every room starts out, at
its ambient colour, and the nearest come back in, seeded, in that same frame.
(The old clear-and-refill could leave a far room black for up to eight frames.)
A home edit in the construction editor carries over every room whose box, faces
and lattice did not change, its probes where they were
(`a_relayout_keeps_the_probes_of_rooms_that_did_not_change`); the edited rooms
come back in seeded. The global atlas clear is gone: wgpu zero-fills a new
atlas, and a room's tiles are written whole by its seed before any fragment or
update reads them.

**Slab rows (lane L).** Unaffected. The table still lists every room, resident
or not, before the slab rows, so `info.x + atlas.w` and the lights' run offsets
mean what they did; a room's row carries its weight and its own index in lanes
the slab rows never used. The probe update still tests no slab (a room box never
holds one) and the ambient colour takes exactly the probes' sources, so neither
reads the slabs.

**How it is measured.** On the CPU: the twin tests named above, and on the
shipped ship `engine::room_gi::tests::the_shipped_ship_streams_its_probes_from_the_home_to_the_commons_and_back`
(every level: the home, the Commons, the home again; the budget never passed,
the player's room in within a fade, every room with a lamp lit). In the running
game: the `[RoomGI] resident ...` log line on every change, and the dev drop
`debug/room_gi.json` (once a second with `HUMANITY_FRAME_COSTS=1`: the rooms and
probes held, the atlas's bytes, each room's weight, priority and ambient colour
as the twin works it out), read by the rig walk below. The walk, 2026-10-21, at
High (`photograph-home.js --vantages` over twelve stops: the screens den (a room of
its own then), the great room and the workshop at home, the Commons hall, mess and recreation, First
Street north and far, the South Commons, then back through the Commons hall to
the screens den and the mushroom room): resident probes 30,815 to 32,764 of the
32,768 budget at every stop, 19 to 45 of the ship's 48 rooms resident by where
the player stood, the player's own room at full weight every time with an
ambient colour well off black (0.05 to 0.16 linear), the room GI's video memory
a steady 127.6 MB, 12 of 12 captured with no panic.

**Later increments.** Moving a room's tiles through the scratch instead of
evicting for fragmentation; residency that looks ahead of the player's motion;
hardware ray-traced GI on cards that support it, the probes and the ambient
colour kept as its fallback.

### The reuse switch (2026-11-13)

The probes are data kept across frames three ways: each probe blends its new
estimate into what it held (the hysteresis), only a slice of the resident probes
is traced each frame (the round-robin), and which rooms hold probes is decided
against last frame's placements (the residency's hysteresis and fades). So they
obey the one "turn off all reuse" switch (CLAUDE.md's reuse rule,
`humanity_core::reuse`, the Dev page, `HUMANITY_NO_REUSE=1`). With it off, each
frame works the probes out from scratch: the residency forgets every placement
(`Residency::begin_frame`), so the nearest rooms are placed again and every
resident probe is seeded from this frame's ambient colour, and every traced
probe takes its fresh 64-ray estimate whole (`settled_hysteresis` is 0, the
update's `misc.x`), its bounce read from those seeds. A traced probe is then this
frame's estimate and an untraced one this frame's ambient colour: nothing older.
It reads like the converged probes apart from per-frame ray noise (the twin: one
reuse-off frame from a cold atlas lands 3% from the converged mean, and a
lamp switched off leaves nothing one frame later, where reuse on keeps most of
it), and costs a seed of every resident probe each frame, at most
`MAX_SEEDS_PER_FRAME` (rooms past it show their ambient colour, as an
out-of-atlas room always does). Measured 2026-11-13 at home-racks-noon, reuse on
against off: gpu.room_probes 0.24 to 0.40 ms, cpu.room_probes 0.71 to 0.99 ms,
and the room looks the same in the two captures.

### When the light outside jumps (2027-01-01, `src/renderer/room_day.rs`)

A probe takes over 3 % of what it sees at each of its turns, so a day that passes is followed calmly. From noon to midnight the light outside grows some
hundred thousand times weaker, and that takes about 400 turns: 20 seconds in the room you stand in, minutes in one you look into. A bed, a loaded save, a
picture tour and a walk back in after hours away jump like that, and the eye, open for the night, showed what was left of the day as glow (BUG-NEW-23).
Now `Day` follows the light outside as slowly as the probes do. Once what comes in is four times brighter or darker than what they hold, or the Sun's
way has turned by 0.15 radians within one picture, the rooms forget for that one picture what the reuse switch makes them forget in every one: each begins
with the color its own lamps and windows give it now, and the pictures its shiny things mirror are drawn again. Written and reckoned, not yet seen in the game.

### The neighbours' rooms: ambient-only rooms and unlit lamps (2026-11-14)

Row Street's open green (deleted with the draft homes on 2026-12-11) showed what a
closed shell hid: a neighbour is drawn
without rooms, so its yard and house back took no indirect light at all. Since
2026-11-14 the neighbours within 72 m of the eye hand the table their designs'
rooms and lamps (`engine::neighbour_rooms`, `Renderer::set_room_gi_neighbours`;
the room program's follow-up, docs/design/home-grid.md section 17.6). They come AFTER
the own rooms (`RoomGi::own_count`), are laid out with them, and never hold
probes (their probe count is 0, so `Residency::step` never wants one): each
shows its ambient colour. Their lamps are UNLIT: assigned to the room they stand
in like any light, packed last in its run, their count in bits 8 and up of the
room's flags (`ROOM_UNLIT_SHIFT`, WGSL `GI_UNLIT_SHIFT`), and kept out of the
fragment loop. Since nothing else lights them, `cs_ambient` adds their first
arrival to the colour (the twin: `room_ambient_with_unlit`, held by
`an_unlit_lamp_lights_its_room_with_its_first_arrival` on a grid four times finer
than the colour's own). The next rung for a near neighbour is its lamps in the
fragment loop once its party wall's shadow is assured, and then its rooms
resident, when the probes would need the unlit lamps' first arrival the same way.

**The open home you are in** (2026-12-25, `ShipRooms::aboard`) is no neighbour to the light any more: while you
are in it (`OpenPlots::lit`, which already puts its lamps in the fragment loop) its rooms are given with the
ship's own, first in the list, so they hold probes, have windows, and their floors keep a lamp's light on its
storey. Before, a visitor saw one colour a room, and the lamps upstairs shone through the ceiling. It costs no
more probes: the budget goes to the rooms round you, as in your own home. The other half of two homes with a room
between them is lit so too, from either half.

### The room grid (the pick's cost, 2026-12-23)

A pixel in no room (the street, a
lawn, a house's outside wall, every home past the first dozen) had to test every room
to learn that it is in none. The neighbours' 175 to 201 rooms were first gathered into
a row a plot (2026-11-14), but the ship's own rooms were still walked one by one, and
aboard the generated ship those are 115: its halls, streets and pods count as own.
Now the ground the rooms stand on is cut into 128 x 128 squares
(`room_probes::RoomGrid`), and each lists the rows of the rooms that come within
0.35 m of it, in pick order; a pixel tests those of its own square. The answer is the
whole table's, held by `the_room_grid_picks_what_the_whole_table_picks` and, over the
real ship, `a_pixel_tests_the_few_rooms_that_can_hold_it`. The grid is worked out when
the rooms change (128 KB, sent once), and on every frame with the reuse switch off.
The plot rows and the sorting by the eye's place, done every frame, went with it, so
two boxes that overlap now pick the same way from everywhere.

### A room on another plate of the ring (2026-12-25)

A ring's floor is laid in flat plates, each turned a little to the next, and a room on another plate than
the eye's is drawn turned with it. The table's boxes stay square to the axes and are only moved, which is a
hand's breadth off at the ends of a room two plates on and over a metre at those of the mall's arcade from
150 m. `renderer/room_turn.rs` works out each room's turn from two of its places each frame. Its lamps are
asked, and sent to `cs_ambient`, as they hang in the room's own box, so its colour is the one you would see
standing on its plate; a box whose ends pass the pick's reach (0.65 m) is made that much taller, so no floor
or ceiling falls out of its room. All of it is processor work, a few turns a room; a pixel's cost is the same.
Held by `a_room_on_another_plate_keeps_its_lamps_and_its_corners` on the shipped town centre and mall.

### Windows and doorways (2026-12-23)

Until now only a glass roof let the day in: a room's four walls were whole to its own light, so a
kitchen with a window onto a sunlit garden was as dark at noon as at midnight, and an open door gave
the next room nothing. Every window and doorway of the home is now a rectangle on a face of its room's
box (`engine::room_gi::room_openings`, from the list of doors and windows the home already keeps), with
how much it passes and what is beyond it. A pane passes what the roof's glass does; a door passes the
part of the doorway it leaves clear, so opening one lights the room as you watch.

The rows are in a buffer of their own that only the probe update reads (binding 12,
`renderer/room_openings.rs` `pack_openings`), so the table every surface reads is as it was. The update
uses them three ways:

- **A probe's ray** that meets a wall inside one brings back what is beyond: over a planet the sky's
  table above the horizon and the lit ground under it (`GROUND_ALBEDO`), on a ring's deck the two halves
  of its open air (`renderer/ring_shade.rs`), in space nothing, and through a doorway the other room's own
  colour. That colour is the mean light arriving at the room's walls, which in a closed room is the mean
  leaving them, since the box's form factors are reciprocal.
- **Under a ring's deck** there is no open air (checked against the code 2027-01-01). A door, a window or an open side of a room down there gives onto the halls of the lowest
  floor, which send in their lamps' light and never the Sun (`Beyond::Halls`; `hall_boxes` and `room_openings` in `engine/room_gi.rs` go by `UNDER_DECK_M`, 3 m down).
  The halls' light is `camera.ring_shade` row 3, and its twin for the probes is `GiParams.halls`.
- **The Sun** reaches the floor or a wall through one, as through a glass roof.
- **The room's one colour** takes the light entering at each. The Sun's beam is followed IN from 64
  spots of the opening to the face it meets, never by asking 64 spots of the floor whether they see the
  Sun: a small window's beam would jump from spot to spot as the Sun moved. A face with a hole in it
  sends back that much less.

A garden with no roof counts as the open air, and takes the light of the rooms round it: a lit window
lights the ground before it. Open ground is a box too, but its sides send nothing back except where a wall or a
building stands along them (`walls_of`). The dev request `{"windows_light":"0"}` makes the walls whole again.

**A wall that is glass from end to end is one opening** (2027-01-01; `glass_walls` in `engine/room_gi.rs`), cut only where a room beside
it begins or ends, and it passes what its glass does. A door in it has no opening of its own. Until then such walls were whole to the room's
light and only their doors counted, so the glass hall on the square was black inside at noon.

Left out: what stands outside a window (the house next door) does not hide the sky from it; a wall that
is not square to the room has no openings; nor do a neighbour's rooms. The kick board at the foot of a greenhouse's glass
counts as glass, and so does a solid door in a wall of glass, as if it were not there.

**A hall that stands open to a garden** (2026-12-24): the Commons' mess hall has no wall over 6.8 m of its south side. The
walk that finds a ship's rooms goes on through the gap, so hall and court were one room, over half of it under the open air. A
room under the open air takes the ring's own light by how much open air lies within 4 m of a spot: at noon the hall's walls and
the middle of its ceiling were black, and the ceiling's edges white. `humanity-ship`'s `open_halls.rs` finds such a hall by its
roof instead, and `engine/room_gi.rs` `hall_boxes` gives the room light a closed box for it, with an opening from floor to
ceiling where no wall stands. Being the smaller box it is the one its walls, floor and tables pick. A roof with more than 0.4 of its edge
open, a porch or a market's awning, stays part of the open air. A home's half of the room it shares with the home behind
(joined-homes.md) is left out too: what is past its open side is the other half, not a garden.

It costs nothing that can be told from the noise: the rays are the same number, and what a wall's opening lets in is worked
out once a frame (measured 2026-12-23 in the kitchen and in the hut, on and off).

### Rung 2: what stands in the room (2026-12-23)

A probe's ray used to see six bare walls. It now meets the furniture, the machines, the plants and the
people in the room too, so it is darker under a table and behind a cupboard, and a red sofa throws a
little red on the wall beside it. The storage and the sampling are as they were: only the meeting changed.

**Blocks, not one volume a room.** The plan (section 6 as it stood) was a small volume for each room's
fixed things. As built there is ONE grid of blocks a quarter of a metre wide round the eye, 96 x 32 x 96
of them (24 m by 8 m by 24 m), emptied and filled again every frame (`src/renderer/room_blocks.rs`,
`assets/shaders/room_blocks.wgsl`). So nothing in it can be stale: an opened door, a moved chair and a
person walking past are where they are drawn. A room further off than the grid is an empty box, as before.

**Filling it is cheap because a thing is its spots, not its triangles.** When a mesh is made, its surface
is cut into one spot for each eighth of a metre it passes through, with the area the spot stands for and
the way that faces (`shape_of`). A person's spots each hang on the joint that moves them most, so they
sit and lie as the body does (`Skinning::spots_now`). Every frame `cs_fill` turns each thing's spots to
where it is and adds their areas to the blocks they land in, as seen along x, y and z; `cs_pack` writes
how much of each block is covered each way, and the colour of what is in it, into one number.

**A ray walks the grid a block at a time** (`gi_first_thing`; Amanatides and Woo, "A Fast Voxel Traversal
Algorithm for Ray Tracing", Eurographics 1987). A block that is part covered stops it by chance, as often
as it is covered, so a chair's legs let most light by and a cupboard lets none. What it meets is lit by the
room's lamps, by the Sun and by the probes: one lamp is drawn for each ray, as often as its share of the light
there, and one more ray asks whether something stands in its way (the mean over many rays is the light of
them all, with every shadow in it). That light is sent back in the thing's own colour (its material's, times the mean of its picture). The room runs DDGI's visibility test
while there are things in it (`ROOM_FLAG_VISIBILITY`), which rung 1 had no use for.

**What is left out of the grid.** What gives off light (a lamp's glass would shade the lamp), what is within
`wall_m` of the room's own wall, floor or ceiling (that is the wall), and anything over 8 m or under 12 cm
in radius. Nothing nearer a lamp than `lamp_m` shades it. These two and a person's colour are in
`data/lighting/room_things.ron`, read again when saved. The room's one ambient colour, and so the Ambient
level and the reflections off chrome, still know an empty room.

**Which levels.** High and Ultra of Bounced light detail (`things` in
`data/gui/bounced_light_detail.json`), and the setting's hint says so. 15 MB of video memory, held only once it
has run. Dev request: `showcase {"room_things":"0"}` empties the rooms again.

**A probe inside a cupboard is not listened to.** The probes stand in even rows, so one may land inside a
freezer and see the dark in there. The visibility test alone let some of that out: until this was added the
wall over the kitchen's freezer had a dark smudge on it. Each probe now also keeps how shut in it is: how few of
its rays get past 1.2 m to a thing or 0.6 m to a wall. With fewer than one in ten it counts for a thousandth, so
it lights the inside of the cupboard and nothing else (DDGI's classification, JCGT 2021, by distance: blocks have
no back to see). The block a ray starts in is never asked, so a probe among a plant's leaves still sees the room.
It costs 0.6 ms in the room with the clock (RTX 4070, 2560 x 1440), 0.05 to 0.08 ms of it in the probes' own pass and the rest
where surfaces read them (measured 2026-12-23, on, off and on in one running game).

## 4. Measured

All same-boot A/B with the dev switch, 2026-09-27. Pictures at 1600x900
(photograph-home); costs from the rig's live 2560x1387 window with
`HUMANITY_FRAME_COSTS=1`. The rig does not pin the clock, so the sun differs a
little between boots (the off floor read 146 in the baseline boot, 140 here).
The earlier boot of the same build read 153.9 / 48.0 / 77.0 / 110.9.

| Where | Box | Room GI off | Room GI on | Target |
| --- | --- | --- | --- | --- |
| `25b-mushroom-racks` | floor (900,700)-(1300,850) | 139.5 | 153.5 | 147 to 175 |
| `25b-mushroom-racks` | wall (1000,350)-(1300,480) | 4.0 | 46.3 | 38 to 84 |
| `25b-mushroom-racks` | wall / floor, before the tone map | 0.024 | 0.17 | 0.15 to 0.40 |
| `25c-oyster-rack-close` | shelf underside (600,20)-(1100,60) | 2.3 | 76.2 | at least 25 |
| `25c-oyster-rack-close` | oyster block front (600,250)-(720,320) | 43.1 | 110.4 | at least 25 |

The wall/floor ratio of 0.17 sits under the integrating-sphere estimate of 0.24
to 0.31 for two reasons that are the rung's known limits: the probes see the
sun through the glass lid at the lid's 0.65 transmittance and only where the
box's walls let it in, while the floor on screen takes the full sun with no
wall shadow at all (section 5); and the glass lid returns space, which is black.

Cost at `great-room-face-6` (the acceptance fixture; three runs of six on/off
cycles each): the probe update `gpu.room_probes` 0.21 ms; the sampling (the
`gpu.scene` difference; `gpu.transparent` moves by less than 0.02 ms) 0.38 to
0.44 ms; together 0.58 to 0.65 ms. Looking down the screens den to the
greenhouse glass (`09-great-room-east`) 0.80 ms, and through the great room's
glass wall into the greenhouse (`06-great-room-south`) 0.67 ms, both after the
pick order change below. The development path, for the record:

| Step | Update | Sampling | Total |
| --- | --- | --- | --- |
| first cut (25b, 25c-like poses) | 0.30 to 0.33 | 2.1 to 3.2 | 2.4 to 3.5 |
| skip probes with no trilinear weight, pick walk stops at the first box | 0.22 | 0.6 to 1.5 | 1.3 to 1.8 |
| screens skip the sample, see-through surfaces sample without visibility | 0.23 | 0.76 (great-room-face-6) | 1.00 |
| visibility test only in flagged rooms, constant tile rows | 0.25 | 0.61 | 0.86 |
| see-through surfaces keep the floor | 0.21 | 0.38 to 0.44 | 0.58 to 0.65 |
| pick order nearest-first with containment (final) | 0.21 | 0.38 | 0.59 |

Forcing the visibility test on everywhere (`room_gi_vis`) costs 0.05 ms more in
the update and 0.14 ms more in the sampling at `great-room-face-6`, and moves the
picture by 0.9 sRGB codes on average (two default captures a minute apart differ
by 0.2; room GI itself moves it by 17), which is the convexity argument holding
on the GPU to within the probes' own frame-to-frame noise.

CPU: `cpu.room_probes` (building the table and the update list, the uploads and
the submit) reads 0.3 to 0.6 ms a frame. It is not in the GPU budget above;
the obvious cuts are writing the table only when the lights or the pick order
change and folding the dispatch into the scene pass's encoder.

World entry: `probe-sweep --only blue-marble-12000km,great-room-face-6,great-room-face-6-room-gi-off`
captured 3/3 with panics=0, and every photograph-home run above entered the
world with 0 panics.

## 5. Known limits of rung 1

- **A room with no lid, since 2026-12-22.** A garden or a stretch of street on the world ship stands
  open to the deck's air (`RoomBox::open`, `GI_ROOM_OPEN`): its probes and its colour hold its lamps
  alone, and the shader adds the deck's own light (`ring_env`, ship-generator.md section 9, 3f).
  Before that the ring's glass stood in for its lid, as this file's older figures have it.

- **The room's contents, since 2026-12-23** are traced on High and Ultra, within 12 m of the eye
  (section 3, "Rung 2"). On the lower levels, and further off, a probe sees the six faces of its box alone:
  a shelf underside reads the floor below it as if nothing stood between.
- **The sun in the probes and the sun on the surfaces, mostly agreed since 2026-11-10.** The probe
  update lets the sun in through the glass lid only where the box's walls do not block it. When
  this was written the fragment's direct sun had no such test, because the home never cast into
  the sun shadow map. Since 2026-11-10 the shadow atlas holds a near sun view drawn from the scene
  lists, the home included (`view_from_above`, `src/renderer/local_shadows.rs`;
  [sun-cascades.md](sun-cascades.md)), so walls now shade the on-screen floor too. What
  is left: that view covers only `sun_extent_m` either side of the camera (16 m on Full, 12 m on
  Simplified, `data/gui/shadow_levels.json`) and is off when Room light shadows or Sun shadows is
  Off, so beyond it (on a ring's deck, beyond the wide view's 128 m on Full), or with it off, the old disagreement returns.
- **Glass walls that are not square to their room, or stand in the middle of it, are opaque to the probes** (the others are openings
  since 2027-01-01). A glass partition reflects its
  `alpha * colour` and passes nothing to the room behind it. Windows and open
  doorways pass light since 2026-12-23 (section 3).
- **Rooms are boxes.** An L-shaped room is its bounding box. A room wholly
  inside another's box wins the pick (the commons hall contains nine); where
  two boxes only partly overlap, the one nearer the eye does.
- **Glass mirrors one broad light.** A clear pane takes no room light on itself. What it mirrors is
  its room's light where it stands well inside a closed one (a shower, a cupboard's door; each of its corners
  asks, `pane_room` in 85-room-gi.wgsl, since 2026-12-23) and the open air's in a window, never a picture of a thing.
- **See-through surfaces keep the floor.** Panes and tent film take no room
  light (section 3). If a translucent material that genuinely scatters (frosted
  glass, fabric) arrives, it wants the sample back, flagged per material.
- **No fill light.** The fixed fill light was retired in v0.1104; the probes do
  not model it.
- **The CPU twin has no sky term.** The GPU adds the sky through a glass lid
  when a sky-view table exists; the twin does not model the table. Aboard the
  orbiting station the term is zero anyway.

## 6. Next

1. **Near sun cascades with the home as a caster** (`docs/design/sun-cascades.md`):
   its increment 1 LANDED 2026-11-10 as the shadow atlas's near sun tile (see section 5). What
   remains are its increments 2 to 4 (the full ladder past the near tile, PCSS, glass), now
   planned as more tiles of that atlas.
2. **Rung 2, the room's contents, LANDED 2026-12-23** (section 3). What is left of it: DDGI's relocation
   (JCGT 2021), so a probe that lands inside a cupboard moves out of it and is of use.
3. **Portals.** Windows and doorways pass the next room's one colour since 2026-12-23
   (section 3); glass walls, and the neighbouring room's own probes read at the opening, are next.

## A hall that stands on a planet (2026-12-27)

Every room is a box square to the rooms' axes, and all the room light's sums count on that. Aboard, those are the picture's own axes. A town hall
on Earth stands turned in the world, so its rooms keep the hall's own metres and only what goes in is turned (`src/renderer/room_stands.rs`):

- **On the processor**, once a frame in `update_room_gi(shift, hall, eye, sky_up)`: the eye, the lamps, the Sun and the sky's up, and in
  `gather_room_things` what stands in the rooms, people included.
- **On the graphics card**, by three rows in the room table's header (`GiHeader.to_rooms`): `gi_at` turns a point, `gi_way` a direction. Whoever asks for
  a room with a point of the picture goes by them; `every_way_into_a_room_is_turned` reads the shaders and holds them to it. Aboard the rows change nothing.
- **Under a planet's sky** a place in such a hall has its room's light and not the sky's (`in_a_hall`). Outdoors it is the 16 looks round
  (83-open-sky.wgsl); indoors those gave bands, and they are not asked there any more. The hall's windows still mirror the sky.
- **Who says so:** `engine/room_gi.rs` `stand_in`, on every frame, with the hall's rooms, openings and where it stands. While there is a hall it alone has room light.
- **Not yet:** pictures of its rooms for mirrors (shiny things take the room's six faces, as on Medium), and its roof as a floor slab (the
  Sun's shadow maps keep the Sun out). **Not seen in the game yet, and the graphics card's own test (`pane_room_tests`) not run.**

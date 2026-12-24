# Real oceans (design, 2026-07-17)

**Status (2026-12-11):** Stage 0 and Stage 1 are built (the ocean mask v0.869, the water shell
v0.876, diving and swimming v0.903); Stage 4's analytic events are built as far as a dev pin
(v0.1238-v0.1241); Stages 2 and 3 are not built. What the renderer draws today, in detail:
[water-rendering.md](water-rendering.md); the wave spectrum: [water-fft.md](water-fft.md).

**Checked against the code 2026-12-11:** the wave field is six plain vertical cosine trains (or,
with the experimental spectrum on, three of them plus two FFT cascades), not "a sum of Gerstner
waves"; the mask path is fixed in `src/engine/engine_boot.rs`, not a `PlanetDef.ocean_mask` field;
per-stage status added below; the tile tier exists but ships empty.

> Operator direction (2026-07-16 night): "we don't actually have an swimmable
> ocean but, a solid textured shader. Can we some how have an actual ocean with
> physics similar to the video game From The Depths but, better? I'd love to be
> able to sail ships, pilot submarines, crash spaceships, and drop asteroids in
> the oceans with semi-realistic wave effects and displacement. I'd love to
> experiment with deep diving vehicles and extreme pressures on vessels deep
> under water (or elsewhere.) Obviously we can't do real but, we at least
> actually want water."

## The one structural insight

**No uniform water sphere.** Parts of Earth's land sit below sea level (Death
Valley, the Dead Sea shore, the Caspian depression); a sphere of water at
0 m would flood them. The fix is an **ocean mask**: flood-fill the heightmap
from a known open-ocean seed cell across every cell with elevation <= 0 m.
Cells reached by the fill are ocean; below-sea-level cells NOT reached are dry
basins. Precompute once to `data/planets/earth_ocean_mask.bin` (1 bit per
heightmap cell, ~3.2 MB at today's 7200x3600 grid), derived from the shipped
heightmap by `scripts/build-ocean-mask.js`. ETOPO already carries bathymetry, so depth under
the ocean surface is real data - submarines get a real seafloor.

## The golden rule (from the v0.835 see-through-ground incident)

Whatever the water DRAWS must be exactly what physics SAMPLES. The wave field
is an analytic function `wave_height(lat, lon, t)` evaluated identically in
the water shader (vertex displacement) and on the CPU (buoyancy, swim, ship
physics). Never two sources of truth. (As built: six vertical cosine trains,
`ocean_wave_height` in `00-bindings-vertex.wgsl` with its twin
`crates/humanity-terrain/src/ocean_waves.rs`; the spectrum mode's twin samples
the very array the GPU texture is uploaded from.)

## Stages

**Stage 0 - groundwork (cheap, do first)** (BUILT v0.869.0, 2026-07-17:
`crates/humanity-terrain/src/ocean_mask.rs`; the mask path is hard-coded for
Earth in `engine_boot.rs`, and no `PlanetDef.ocean_mask` field exists)
- `scripts/build-ocean-mask.js`: flood fill -> `earth_ocean_mask.bin`; loader +
  tests in `terrain/` mirroring `planet_heightmap.rs`.
- Data plumbing: `PlanetDef.ocean_mask: Option<String>`.

**Stage 1 - a real water surface + swimming** (BUILT: the water shell v0.876.0,
2026-07-17; diving and swimming v0.903.0, 2026-07-19; the waves are vertical
cosine trains rather than Gerstner waves)
- Ocean rendered as its own chunked patch sphere at sea-level radius, only
  where the mask says water (reuses the terrain quadtree/skirt machinery).
- Gerstner wave displacement in the shader; the SAME function on CPU.
- Player: below `wave_height` = submerged -> buoyancy toward the surface,
  swim controls (slower, damped), camera underwater tint + fog (the tint gave way to light that fails with depth on
  2026-12-23, [water-rendering.md](water-rendering.md) 2.5).

**Stage 2 - things float** (NOT BUILT as of 2026-12-11: the player floats and
swims; no vehicle, ship or debris buoyancy was found in the code)
- Archimedes on a submerged-volume proxy (AABB slices or a few sample
  points per vehicle): buoyant force, water drag, wave-following tilt.
- Ships sail (thrust first, wind later); crates/debris bob.

**Stage 3 - depth, pressure, submarines** (NOT BUILT as of 2026-12-11: no
`hull_rating_m` exists)
- Pressure p = rho * g * depth; every vessel gets a data-driven
  `hull_rating_m` (kits.ron / machines): past rating -> creak warnings ->
  damage -> implosion. Ballast control for subs.
- Two-realities tie-in: the Library teaches the REAL dive/pressure math the
  sim runs (it is the same formula).

**Stage 4 - displacement events** (PARTLY BUILT: analytic tsunami, rogue,
maelstrom and hurricane fields in `crates/humanity-terrain/src/ocean_events.rs`
with a WGSL twin, v0.1238.0 to v0.1241.0, 2026-08-28, started only by a
showcase dev pin; impact packets from ships or asteroids, splashes and the
weather-driven lifecycle are not built)
- Impacts (crashing spaceship, dropped asteroid) spawn analytic radial wave
  packets superposed on the Gerstner field, decaying with distance/time -
  localized math, not a global fluid sim. Splash particles + sound.

**Non-goals:** real CFD, global dynamic sea level, erosion. Analytic waves +
masks + Archimedes gets "semi-realistic" at simulation-game cost.

## Higher-detail terrain for the same space (the star-catalog pattern)

When this was written: one global 0.1-degree grid (11.1 km cells, from
ETOPO1) - why Mount Fuji rendered as a pyramid; the mesh (54 m triangles) far
out-resolves the data.

Planned tiers, mirroring the star catalogs (ship small, download big):
1. **Shipped base** (done, v0.870.0): rebuilt at 0.05 deg (7200x3600, ~52 MB)
   from the ETOPO 2022 15-arc-second tiles by `examples/build_earth_grid.rs`;
   bicubic sampling (shipped v0.868) smooths between cells and mildly restores
   averaged-away peaks.
2. **Downloadable region tiles** (built v0.875.0 as the tile tier,
   `terrain_tiles.rs`, built locally by `examples/build_earth_tiles.rs`;
   releases do not carry the tiles: see [planet-terrain.md](planet-terrain.md)):
   quadtree tiles cut from ETOPO 2022
   15-arc-second (~460 m cells, global INCLUDING bathymetry - the successor
   to ETOPO1), int16 + compression, streamed by the existing patch quadtree
   (tile granularity matches patch granularity). Fuji becomes a cone here.
3. (Later, optional) land-only 30 m tiles (Copernicus GLO-30) for hero
   regions.

Source data: ETOPO 2022 (NOAA, public domain). The 15-arc-second global
grid is ~7 GB - a one-time download to the dev machine; we cut and ship
derived artifacts only.

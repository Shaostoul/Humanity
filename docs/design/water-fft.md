# Water FFT: the Tessendorf ocean

**Status (2026-12-11):** PARTLY BUILT. Increments 1 (v0.1029.1), 2 (v0.1031.1), 3a (v0.1040.1)
and 3b' (v0.1042.1) shipped on 2026-07-28/29, followed by the wind-driven spectrum (v0.1050.0),
storm-sized seas and Monahan foam (v0.1051.0), cascade B at 208 m (v0.1055.0) and the wind at the
player (v0.1409.0, 2026-09-28). Increments 3b, 4, 5 and 6 are not built. The spectrum is the
Settings > Graphics > Experimental checkbox "Ocean wave spectrum (experimental)", still OFF by
default; the six analytic trains remain the default sea. How the water is drawn today, both modes:
[water-rendering.md](water-rendering.md).

**Checked against the code 2026-12-11:** the spectrum is realized on the MAIN thread each frame
(`src/engine/frame_env_publish.rs`), not on a worker; cascade B is a 208 m tile on a 208 m anchor,
not 256 m; the upload is the whole 128 x 256 Rgba32Float texture, 512 KB a frame; the setting is one
checkbox, not a "Wave trains | FFT ocean" choice; wind regeneration is as built below; the fork
points' status is noted under them.

Originally: DESIGN for operator review, 2026-07-28. Hyper-realism rock #1
(PRIORITIES roadmap; companion: weather-water-roadmap.md). Replaces the
six hand-tuned wave trains with a statistical sea computed from a real
oceanographic spectrum - the technique behind Sea of Thieves, AC, and
most modern game oceans.

## Why FFT beats more hand trains

The 6-train sum gives six wavelengths. A 128x128 FFT gives ~16,000
simultaneously, with the ENERGY DISTRIBUTION real oceans measure
(short chop rides long swell in the statistically correct ratio), and
its byproducts are exactly the maps we currently fake by hand:
displacement (geometry), slope (normals), and the Jacobian (foam where
waves pinch - whitecaps emerge from the math instead of a threshold).

## Spectrum: JONSWAP, wind-driven

- JONSWAP over Phillips: fetch-limited peaks, less low-frequency mush,
  one extra parameter (peak enhancement gamma ~3.3).
- Parameterized by wind speed U10 + direction from the WEATHER SIM (the
  HUD wind), with directional cos^k spreading about the wind vector.
  This is the operator's "clouds move at varying rates depending on the
  weather" principle applied to the sea: calm mornings glass out, storm
  wind builds real steep seas, and the transition is physical.
- Regional variation: the spectrum/FFT field is GLOBAL per cascade;
  the existing sea_state machinery (live MODIS storm cells) keeps doing
  what it does today - modulating local AMPLITUDE - so a storm cell
  still darkens and roughens its own patch of ocean.
- Wind changes REGENERATE h0(k) when the delta is material (> ~1.5 m/s
  or > ~20 deg), crossfaded over ~5 s so the sea never snaps.
  (As built, v0.1050/v0.1409: the wind SPEED at the player is smoothed over
  30 s (2 s under the manual weather panel or a rig pin), and the spectrum is
  rebuilt when the smoothed speed drifts more than 1 m/s, at most once a
  second, with no crossfade. The direction is fixed at 0.6 rad and the fetch
  at 200 km in `OceanCascades::build`'s call.)

## Tiling and the f32 discipline

Cascade tiles must respect the camera-anchored 64 m-modulus domain
(CLAUDE.md f32-at-scale gotcha - the anchored-chop precedent).

CORRECTION (v0.1029, found during increment 1): the tile must DIVIDE the
64 m anchor modulus, not be a multiple of it. ground_anchor snaps in
exact 64 m steps, so a 256 m tile would shift by a QUARTER tile per snap
(a visible sea jump); a 64 m tile shifts by exactly one whole period
(invisible). So:

- Cascade A (shipped, increment 1): 64 m tile, 128x128 -> 0.5 m texels.
  Replaces the three anchored chop trains; the three long swells
  (> 64 m wavelength) stay analytic in both modes.
- Cascade B (chop, increment 3): 32 m or 16 m tile (divide 64), finer
  texels for sub-half-metre ripple.
- A LONG-swell cascade (256 m) needs its own mod-256 anchor uniform -
  one extra vec3 pad, increment 3 work.
- Shader samples displacement at (anchw + dvw) / tile via triplanar
  projection (a single 2D plane degenerates at the equator; three
  axis planes blended by radial^2 cover every latitude, matching the
  trains' three axis-aligned directions). Anchor snaps shift UVs by
  whole tiles. No planet-radius f32 dots anywhere in the path.
- As built (increment 3a, then v0.1055): the second cascade went the other
  way, LONGER rather than finer. Cascade B is a 208 m tile on its own
  208 m anchor (`FFT_B_TILE_M`, `FFT_B_ANCHOR_MOD_M`), carrying 32 m and up;
  no finer chop cascade exists.

## Drawn == sampled, stronger than ever

The FFT runs on the CPU (as built: on the main thread, each frame, in
`frame_env_publish.rs`; the design said a worker thread) in increment 1; the buoyancy
twin BILINEARLY SAMPLES THE SAME ARRAY the GPU texture is uploaded
from. Physics and pixels cannot disagree because they are the same
numbers - stronger than today's re-derived cos-sum twin. Determinism:
h0(k) seeds from terrain_seed, so every client computes the identical
sea (multiplayer-honest without sync traffic).

## Performance envelope

128x128 complex IFFT x 2 (height + one gradient pair packed) is well
under a millisecond on a worker thread; the upload is 128 KB/frame.
(As built: on the main thread, "~0.4 ms release" by the code's own comment,
not re-measured on 2026-12-11; with both cascades the upload is 512 KB/frame.)
GPU compute (increment 4) removes even that and unlocks 512x512. The
existing light_tiles.rs compute pass is the wgpu compute precedent.
(Correction, 2026-12-11: `light_tiles.rs` bins lights on the CPU and
only uploads the lists; it is not a compute pass.)

## Migration path (no rug-pulls)

- Settings > Graphics > Water simulation: "Wave trains" | "FFT ocean"
  (the cloud-quality-tier precedent). Trains remain the fallback tier
  and the low-end path; their lockstep tests stay untouched. (As built:
  one checkbox, "Ocean wave spectrum (experimental)", in the Experimental
  section of `data/gui/graphics_settings.ron`, setting `water_fft`.)
- The FFT path gets its own drawn==sampled test (trivially strong: the
  test samples the same buffer the upload reads).
- The type-16 shader keeps its shading/foam/shore machinery; increment
  1 only swaps WHERE vertex displacement comes from.

## Increments (each shippable)

1. SHIPPED v0.1029.1 - CPU 128^2 JONSWAP -> vertical displacement
   texture (64 m tile); VS samples it in the anchored domain
   (triplanar); buoyancy samples the same array; behind Settings >
   Graphics "FFT ocean (experimental)", trains stay default.
2. MECHANICS SHIPPED v0.1031.1 - spectral slope maps (i*k*h) + choppy
   field realized for a finite-difference JACOBIAN whitecap mask, all
   packed with height into one Rgba32Float tile; the type-16 FS swaps
   its normalized texture-detail chop + crest heuristic for the
   physical FFT slopes + Jacobian foam when the flag is on, so shading
   agrees with the displaced geometry. GEOMETRY stays vertical-only
   (buoyancy drawn == sampled holds exactly); horizontal chop moves the
   verts in increment 3. Known gap in FFT mode: sub-texel (< 0.5 m)
   micro-ripple sparkle is absent until cascade B lands. Default still
   OFF - flips after the operator rules on the fork points below.
3a. SHIPPED v0.1040.1 (operator live feedback: 64 m repeat read as a
   grid, seams, flat mid-distance) - SECOND CASCADE: B = 256 m tile,
   band-limited 32-256 m, on its OWN mod-256 anchor
   (light4_cone_inner.xyz); A band-limited to 0-32 m. One 128x256
   texture (A rows then B rows - deliberately NO bind-group layout
   change). Per-cascade resolution fades: A dies ~1 km (the seam fix),
   B carries the mid field. RMS split 0.18/0.34 keeps the trains
   envelope. (Cascade B became a 208 m tile on a 208 m anchor in
   v0.1055.0.)
3b'. SHIPPED v0.1042.1 - GEOMORPH WELD (operator: "fix the welds on
   the water polygons"): odd lattice verts carry their coarser-level
   parents' half-offset in the free normal slot; the VS morphs their
   displacement onto the parents' mean across the window
   [1.43, 1.74] x cell x K (K = px_per_rad/split_px, fed per frame),
   which dovetails exactly with the selection's 1.15/0.7 hysteresis -
   cross-LOD borders agree by construction. First attempt guessed the
   window scale and plated the sea; the shipped one derives it from
   screen_error_px.
Not built as of 2026-12-11 (3b, 4, 5, 6):

3b. Geometric horizontal displacement (sample h at the chop pre-image
   for the buoyancy twin) + possibly a finer sub-cascade.
4. GPU compute FFT (512^2, frees the worker).
5. Depth buffer for water: screen-space reflections + refraction (the
   Subnautica look; also enables real underwater god rays later).
6. Shore-wave simulation (depth-driven breaking, foam advection) - the
   weather-water roadmap's beach payoff.

## Operator fork points (the taste calls)

1. Sea character default: JONSWAP fetch ~200 km reads "open Pacific";
   shorter fetch reads "coastal chop". Tunable live; pick a default.
2. How calm is calm: true glass at 0 wind, or keep a residual 0.5 m swell
   so the ocean never looks frozen? (Recommend: tiny residual swell.)
3. Storm ceiling: JONSWAP at 25 m/s wind is genuinely violent (8 m+
   significant height). Cap for playability or let hurricanes be
   hurricanes? (Recommend: let events own the extremes.)

Where the code stands on these (checked 2026-12-11; no recorded operator
ruling on 1 or 2 was found): (1) the fetch is 200 km, the "open Pacific"
reading; (2) the spectrum's wind is clamped at 0.2 m/s, and the three
analytic long swells stay in spectrum mode, so the sea never fully glasses;
(3) v0.1051.0 let storm seas grow after the operator wrote "I'd love to see
full proper waves of proper heights" (quoted in `ocean_waves.rs`): the
cascades' RMS cap is 3.5 m (`FFT_MAX_TOTAL_RMS_M`), crests near 10 m, inside
a 12 m envelope (`MAX_SEA_HEIGHT_M`). The default is still off.

# The sea's waves

**Checked against the code 2026-12-23:** written with it.

**Status (2026-12-23):** BUILT, off by default: Settings > Graphics > Real waves. Off is the simple sea of six fixed
waves ([water-rendering.md](water-rendering.md) 2.3). Which one is the default is the operator's word. Not built: waves
that rise and break on a shore.

**Code:** `crates/humanity-terrain/src/sea_waves.rs` (which waves a wind raises, and how high they stand under what
floats), `assets/shaders/sea_waves.wgsl` and `src/renderer/sea_waves.rs` (the same waves on the graphics card, every
frame), `assets/shaders/pbr/94-sea-waves.wgsl` (reading them), `src/engine/sea.rs` (the frame). **Data:**
`data/water/sea_waves.ron`. **Related:** [water-rendering.md](water-rendering.md) (what light does on the water),
[ocean.md](ocean.md).

## What it is

A sea is thousands of waves at once, short ones riding on long ones. How high the waves of each length stand under a
given wind has been measured, and this draws that sea: some 27,000 waves, from 1.5 km long down to 16 cm. In a calm it
is glass with an old swell under it; a gale stands it up to six metres and more, and whitens it. When the wind turns, the waves turn.

It replaces a first version of July 2026 (v0.1029 to v0.1409), which drew its waves on two squares of 64 and 208 m. You
could see it repeat from the air, its waves travelled against their wind and never turned with it, and it took the
processor's time in every frame.

## How it works

- **How high.** The JONSWAP spectrum (Hasselmann and others 1973): the height at each length from the wind's speed and
  how far it has blown over water, up to the sea that wind can raise anywhere. A young sea has one length that stands
  out; a grown one has not (Pierson and Moskowitz 1964). Against the Beaufort scale's wave heights:
  `a_wind_raises_waves_as_high_as_the_beaufort_scale_says`.
- **Which way.** Hasselmann and others 1980: the longest waves keep to the wind, short ones go every way.
- **The swell.** Waves of storms far away, always there: their height, time and way are in the data file.
- **Four sizes of water.** Squares of 1543, 311, 61 and 13 m, 256 by 256 points each, repeat side by side, and each
  carries the waves the others do not. Their sides have no common divisor, so the whole does not repeat.
- **Added up by the fast Fourier transform** (Tessendorf 2001; the transform after Govindaraju and others 2008), on the
  graphics card. Smaller copies of each square serve water that is far off, and the glitter's width takes over the
  steepness of waves finer than a pixel.
- **Sideways too.** Water in a wave goes round, not up and down, which draws crests sharp and leaves troughs wide.
- **Foam** is where that draws the water together until it breaks. How much of the sea is white follows
  what was measured at sea (Monahan and O'Muircheartaigh 1980): 1% at 10 m/s, 7% at 18. Short waves break on the crests of the long
  ones (2026-12-26): a smaller square's white is there only where the larger squares draw the water together, and is so much more there.
  Without that a square was white in the same places every time it repeats, and from the air the white stood in straight rows, 61 and
  311 m apart (`the_white_of_the_sea_stands_in_no_rows`). It costs no more pictures read: a few sums a pixel.
  As it ages it falls apart into a net of strands that grows thinner (`sea_strands`), and as much of the strands is white as there was of the
  water (`as_much_white_in_strands_as_there_was`). Before that a pattern was multiplied with it and the most a pixel could be white was half,
  so the game showed a third of what the wind makes and the sea from the air looked bare (seen in the game 2026-12-26).
- **On a round planet** the squares lie on a flat sheet with its own two directions, touching the planet under you. After 190 km
  a new sheet is laid there with every wave left in its place.

## What floats

A swimmer rides the drawn water. The processor adds up the same waves, from 2.4 m long up, at the one place asked for;
shorter ones pass under a swimmer. Water that has moved sideways came from somewhere else, so it looks four times for the
piece that is here now. `the_water_drawn_is_the_water_that_holds_a_swimmer` works the sea out on a graphics card and
compares: 13 mm apart in waves of 0.93 m (root mean square).

## Rules

- **The spectrum is written twice**, in `sea_waves.rs` and `sea_waves.wgsl`. Change both; the test above sees a difference.
- **Every wave comes round a whole number of times in 1024 seconds**, so the clock can start again without a jump.
- **Nothing is sent** for the look of the sea.

## Limits

- **Two players do not see the same waves.** They see the same kind of sea, but the clock starts with each game and the
  sheet depends on the way travelled. A boat two people share needs both settled first.
- Waves flatten towards the shore and do not break on it. The sea is one wind's at a time: the wind where you are.
- Up to 40 km above the sea; higher up the simple sea is drawn, where neither one's waves can be told apart.
- Only Earth has a sea of this kind.

## Costs

On the RTX 4070 at 2560 x 1440 the waves take 0.12 ms a frame to work out (`gpu.sea_waves`), and the water they are read by
is 0.2 ms cheaper to draw than the simple sea, so on and off cost the same: 0.1 ms either way on the shore, 0.2 ms more over a
storm.

It holds 32 MB of video memory while on; 11 MB of it, the texture every material can read, is there always.

## Checks

`sea_waves_tests.rs` beside each half: heights against the Beaufort scale and the spectrum, the way waves travel, the new
sheet, the clock's round, drawn against felt, slopes against heights, and foam against the measured share. Each was seen
failing with a fault put in. The dev request `{"real_waves":"1"}` turns them on in a rig, `{"sea":"0.8"}` sets the wind.

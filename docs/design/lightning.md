# Lightning and thunder

**Checked against the code 2026-12-23:** written with it.

**Status (2026-12-23):** BUILT, on by default: Settings > Graphics > Lightning in storms. Not built: a shadow thrown by a
flash, flashes seen from space, and anything a strike does to what it hits (nothing is hurt or set alight).

**Code:** `src/engine/lightning.rs` (when it flashes and where, the flash limit, thunder on its way),
`src/renderer/lightning.rs` and `assets/shaders/lightning.wgsl` (the cloud lit from inside, the bolt), `flash_on` in
`assets/shaders/pbr/08-sky-light.wgsl` (its light on the land), `crates/humanity-core/src/audio/thunder.rs` (the sound).
**Data:** `data/weather/lightning.ron`, read again when it is saved. **Related:** [clouds.md](clouds.md),
[lighting.md](lighting.md), [visual-effects.md](visual-effects.md) (the flash limit).

## What it is

In a storm the clouds light up from inside, most often without a bolt to be seen; about one flash in four comes down to
the ground. For that moment the land, the sea, the rain and the fog are lit too, and in the dark you see where you are.
Then the thunder comes, three seconds later for every kilometre: a crack from near by, a long roll from far off.

## How it works

1. **When and where.** The weather's event (`thunderstorm`, `tornado`) or the weather itself (`storm`) says how many
   flashes a minute there are. They come at random, never two at once, and every square kilometre within 11 km has as
   many. Each has a crooked channel through the cloud, two to five kilometres long, and a bolt under it or none.
2. **The cloud.** Its light wanders through the cloud as heat goes through a wall (diffusion), so the near side of a
   cloud is as bright as its way from the channel says: the fluence `3 P / (4 pi l r)`, less by the cloud's depth. The
   way comes from the clouds' own picture, which knows how far off each begins. It begins at the first trace of one, so a
   shred of cloud in front stood dark round a near bolt, like the shadow of a hand: the cloud's side is looked for round
   the pixel too, a fifth as wide as the light reaches (2026-12-26). Land in front of the cloud hides it.
3. **The bolt** is a strip that is never thinner than a pixel; a far one is fainter instead. Hills in front hide it.
4. **The land** takes its light where it takes the sky's: half straight from the flash and half from the lit clouds all
   over. So a roof, a tree and a wall keep it out as they do daylight, and it falls in through a window.
5. **How bright** is in lumens, as every light is. A flash near by at night would be thousands of times what the eye is
   open for, so a white page never shows more than `at_most` (1 is a bright day).
6. **The thunder** is made from the same channel. Every thirty metres of it send out one sharp wave, and each arrives
   when its own distance lets it: a near channel's all at once, a long one's for as long as sound takes from end to end
   (Few 1969; Ribner and Roy 1982). The air takes the high tones on the way (ISO 9613-1). It is heard at the volume of
   the sound `sfx.thunder` (Settings > Audio > Sound levels).

## It never flashes too often

A real flash is three or four strokes in a fifth of a second. Pictures that flicker so fast can cause a seizure in some
people, so this one never does: a second stroke comes 0.45 s after the first or later, and every stroke first asks the
guard that lets at most three flashes a second reach the screen (`src/renderer/flash_guard.rs`). One that may not be
seen is dark, and its thunder comes. With Reduce motion or Soften flashes on, the cloud swells and fades over a second and a half, with a third
of the light and no bolt.

## What it costs

Nothing without a flash. While there is one, one pass over the clouds and the bolt (`gpu.lightning`), 0.9 ms over the sea at 2560x1440 (2026-12-26).

## Looking at one

The developer's request `{"lightning":"hold bolt 1500 20"}` holds one at its brightest, 1,500 m off and 20 degrees to
the right of where the camera looks; `cloud` for `bolt` leaves out the bolt, without `hold` it flashes once with its
thunder, `off` stops them and `auto` hands them back to the storm. `{"weather":"storm"}` makes the storm.

The numbers are ours, from what is known of real storms; the file says which are guesses.

# Visual effects: the unreal ones, and the building blocks every effect shares

Status: **being built since 2026-12-22, by a session of its own.** The operator, that day: "Let's make sure we have absolutely
everything we need to make the game look realistic and all kinds of cool not realistic visual effects."
The realistic half is `docs/design/renderer-roadmap.md` (its section 0 says what is built and in what
order). This is the other half: teleports, shields, beams, holograms, portals, the ship's jump, cartoon
looks. Costs below are estimates for an RTX 4070 at 2560x1440, not measurements.

Code today: `src/renderer/particles.rs`, `src/renderer/particle_defs.rs`, `src/renderer/flash_guard.rs`,
`src/engine/effects_row.rs`, `src/gui/effects_row.rs`, `src/renderer/particles_gpu.rs`, `src/renderer/emission_pass.rs`,
`src/renderer/film_blur.rs`, `src/renderer/hologram.rs`, `src/renderer/mirror.rs`. Data today:
`data/particles.ron`, `data/dev/effects_row.ron`.

## 1. What exists (checked against the code, 2026-12-22)

| Piece | In play? |
|---|---|
| Particles on the graphics card (`particles_gpu.rs`) | Rain and snow only |
| `data/particles.ron` | Read live since 2026-12-22. All 15 run on the effects row (section 3a); the game itself starts eight, welding only while somebody grinds or welds a door broken in an attack. Not started by it yet: fire, smoke, explosion, engine exhaust, healing, magic sparkle, bubbles |
| Glow drawn by adding light (`emission_pass.rs`) | The aurora only |
| A blurred copy of the picture (`film_blur.rs`) | Mushroom tents' film; the copy can be reused |
| Dissolve, per object | Only when a thing swaps to a simpler shape far away |
| `hologram.rs` | Not reached in play; it draws plain solid balls |
| `assets/shaders/ghost_preview.wgsl` | Loaded by nothing. Build mode's ghosts are see-through materials |
| Lines | One pixel wide, mostly build tools and planet rings |
| Abilities (about 110) | They work and draw nothing |
| `vfx_id` on disasters (`crates/humanity-systems/src/disasters.rs`) | Named on every disaster, read by nothing |

## 2. Eight blocks, not one-off effects

Each effect is a file that names blocks, so a new one is a text file and no new code.

1. **Effect files and one player.** `data/effects/*.ron`, reloaded live: a timeline of layers with curves
   for size, colour and strength, a brief light and a sound. Abilities, doors, the respawn and `vfx_id`
   name a file. This block also holds the safety rules (section 4), so no file can skip them.
2. **General particles on the graphics card.** Many sources at once, bursts, pictures, soft edges where they
   meet a wall, light from lamps, and adding light for sparks and magic. 0.2 to 0.6 ms.
3. **Strips.** Ribbons with width that face the camera: beams, lightning, trails. Under 0.1 ms.
4. **The effect surface.** A shader in a pipeline of its own (the main one has two picture slots left): glow
   at the edges, scan lines, moving noise, glow where it meets a wall, a list of hit points, and a dissolve
   with a burning edge. 0.1 to 0.3 ms.
5. **A copy of the scene, and a bend buffer.** Heat haze, shockwaves, bent space, clear glass and water that
   bend what is behind them. 0.15 to 0.3 ms.
6. **Outlines.** A mask of the chosen things and a line around them. The heat view colours the same mask by
   temperature. 0.1 to 0.2 ms.
7. **The final picture's style.** After brightness is set and before the interface is drawn: a colour table,
   drawn edges, big pixels, a painted look. 0.1 to 0.5 ms.
8. **A second view.** What `mirror.rs` does, from another place: portals. It can cost as much as drawing the
   scene again, so one portal at a time.

## 3. The effects, most used first

| Effect | Today | Blocks (1 drives all) |
|---|---|---|
| Teleport, and the respawn's burst of light (decided 2026-12-19) | An instant move, no picture | 2, 4, 7 |
| Abilities and magic | Nothing drawn | 2, 3, 4 |
| Outlines on things you can use | None | 6 |
| Dissolve and appear | The fade exists, with no glowing edge | 4, 2 |
| Beams, lightning, trails | One-pixel lines | 3 |
| Shields with ripples where they are hit | None | 4, 5 |
| Holograms | A plain glowing material | 4 |
| Shockwaves, heat haze | None (heat haze is F9 in `docs/design/fire-props-and-combustion.md`) | 5 |
| Cartoon, sketch, big pixels, night and heat views | None | 7, 6 |
| The ship's jump | None | 3, 5, 7 |
| Portals and other dimensions | None | 8, 4, 5, 7 |

**The order.** The one brightness step and bloom come first (`docs/design/renderer-roadmap.md`, rung 5):
without them every glow looks like flat paint. Then block 1 together with 2, then 4, 3, 6, 5, 7, 8. The
sketch and cartoon looks also want the thin G-buffer (rung 3a). Particles are built once, here, and the
realistic fire, smoke and steam use them too.

**Who uses them first.** "How a hit feels" (`docs/design/alien-invasions.md`) needs sparks and the hit
light; the campfire needs flames; the respawn needs its burst.

## 3a. The effects row: every effect on one street

The operator, 2026-12-22: "Let's implement everything and along that first street outside the player home
let's do all the particle effects in a line so we can see them all in action. We could also allow adjusting
properties of the effects. Or we could have several rows with various property settings."

Both, because each answers a different question:

- **A line of stands** along the first street outside the home, one for each effect, with its name on a sign.
  A new effect file gets a stand by itself. The line starts with the 15 effects of `data/particles.ron` and
  grows with every block.
- **Three rows:** calm, as it is, and strong, so a person sees the range without touching anything.
- **A panel at each stand** changes that effect while it runs: amount, size, speed, colour, life, light,
  wind. Save writes the effect's file, so what looks right on the street is what the game uses. Put back
  returns it.
- **Where the stands go is data**, and they show while Developer mode is on, so a player's street is a
  street. The home's and the street's own files stay as they are.
- The bursts take turns, so the row never passes three flashes in a second (section 4).
- One button stops them all, and each stand shows what it costs a frame.
- **Measured in the game 2026-12-23** (RTX 4070, 2560x1387, one running game, the row on, off and on again):
  all 45 stands together take 0.005 ms a frame on the graphics card; fifty fires at once 0.006 ms, fifty
  smokes 0.014 ms, where the whole frame takes about 18.6 ms.

## 4. Safety, built into block 1

- **At most three flashes in any one second, on the whole screen,** because faster flashing can cause
  seizures (WCAG 2.3.1). Bursts, lightning, shield hits, explosions, the jump and strobing styles all count,
  and overlapping effects count together: a fourth is not drawn, while its sound and its words still come.
  The attack alert broke this rule until BUG-686; its test,
  `no_style_flashes_more_than_three_times_in_any_second` (`src/gui/attack_alert_tests.rs`), counts flashes
  the way block 1's own test should.
- **Reduce motion** turns off bending, shockwaves, the jump's streaks, camera shake, moving scan lines and a
  portal's swirl. Each effect file names its still version, and a file without one does not load.
- **Two modes**, as every deep system has: a simple version of each effect for a weaker graphics card, and
  Settings says what each level changes and costs.
- **Never sent over the network.** The event is ("this shield was hit here"); each computer draws its own.

## 5. How it is checked

- No effect file, at any speed, passes three flashes in a second.
- With Reduce motion on, a frame and the next one differ only by the still version.
- Each block holds its cost on the frame-cost readout, one effect and fifty at once.

<!-- planned files: data/effects/ -->

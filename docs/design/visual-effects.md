# Visual effects: the unreal ones, and the building blocks every effect shares

Status: **being built since 2026-12-22, by a session of its own.** The operator, that day: "Let's make sure we have absolutely
everything we need to make the game look realistic and all kinds of cool not realistic visual effects."
The realistic half is `docs/design/renderer-roadmap.md` (its section 0 says what is built and in what
order). This is the other half: teleports, shields, beams, holograms, portals, the ship's jump, cartoon
looks. Costs below are estimates for an RTX 4070 at 2560x1440, not measurements.

Code: the player of effect files `src/renderer/effect_player.rs`, the flash limit `src/renderer/flash_guard.rs`,
particles `src/renderer/particles.rs`, `src/renderer/particle_defs.rs`, `src/renderer/particle_pool.rs` and
`src/renderer/effect_pictures.rs`, surfaces, beams and trails `src/renderer/effect_shapes.rs`, bending
`src/renderer/effect_bend.rs`, looks and outlines `src/renderer/effect_looks.rs` and `src/engine/looks.rs`, portals
`src/engine/portals.rs` with `src/renderer/mirror.rs`, the levels `src/renderer/effect_levels.rs`, what starts each
effect `src/engine/effects.rs`, the row `src/engine/effects_row.rs` and `src/gui/effects_row.rs`. Data: `data/effects/`
(its README says what each line means), `data/effects_when.ron`, `data/particles.ron`, `data/looks.ron`,
`data/gui/effect_levels.json`, `data/dev/effects_row.ron`.

## 1. What exists (checked against the code, 2026-12-22)

All eight blocks of section 2 are built. What stood here before them, and what became of it:

| Piece | In play? |
|---|---|
| Particles on the graphics card | Every effect's, in one pool (`particle_pool.rs`) |
| `data/particles.ron` | Read live. Every row of it is used by an effect file or by the weather |
| Glow drawn by adding light (`emission_pass.rs`) | The aurora only |
| A blurred copy of the picture (`film_blur.rs`) | Mushroom tents' film. The bend pass has a copy of its own, made only while something bends |
| Dissolve, per object | Only when a thing swaps to a simpler shape far away. An effect's surface has one with a glowing edge (`gone`) |
| `hologram.rs` | Not reached in play; it draws plain solid balls |
| `assets/shaders/ghost_preview.wgsl` | Loaded by nothing. Build mode's ghosts are see-through materials |
| Lines | One pixel wide, mostly build tools and planet rings. Beams, bolts and trails have width (`effect_shapes.rs`) |
| Abilities (about 110) | Each one that can be used is seen, by its own effect or its kind's (`data/effects_when.ron`). One that neither harms, heals nor builds is still refused by the ability system, so a shield or a summoning is seen only on the row |
| `vfx_id` on disasters (`crates/humanity-systems/src/disasters.rs`) | Named on every disaster, read by nothing |

## 2. Ten blocks, not one-off effects

Each effect is a file that names blocks, so a new one is a text file and no new code.

1. **Effect files and one player.** `data/effects/*.ron`, reloaded live: a timeline of layers with curves
   for size, colour and strength, a brief light and a sound. Abilities, doors, the respawn and `vfx_id`
   name a file. This block also holds the safety rules (section 4), so no file can skip them.
   **Built:** `effect_player.rs`; what starts which file is `data/effects_when.ron`.
2. **General particles on the graphics card.** Many sources at once, bursts, pictures, soft edges where they
   meet a wall, light from lamps, and adding light for sparks and magic. 0.2 to 0.6 ms.
   **Built:** `particle_pool.rs`, up to 262,144 particles in one buffer that each effect has a run of; effects
   are drawn farthest first, and rain and snow use it too. The processor's way of simulating them is gone.
3. **Strips.** Ribbons with width that face the camera: beams, lightning, trails. Under 0.1 ms.
   **Built:** `effect_shapes.rs`. Lightning is midpoint displacement (Fournier, Fussell and Carpenter 1982).
4. **The effect surface.** A shader in a pipeline of its own (the main one has two picture slots left): glow
   at the edges, scan lines, moving noise, glow where it meets a wall, a list of hit points, and a dissolve
   with a burning edge. 0.1 to 0.3 ms.
   **Built:** `effect_shapes.rs` and `effect_surface.wgsl`: seven forms (ball, dome, tube, box, sheet, disc, ring).
   A surface may fill round like a clock (`filled`): a key that is held down.
5. **A copy of the scene, and a bend buffer.** Heat haze, shockwaves, bent space, clear glass and water that
   bend what is behind them. 0.15 to 0.3 ms.
   **Built** for effects: `effect_bend.rs`. Every bend adds to a picture of how far to push, half the screen's size;
   the scene is then copied once and pushed where that picture says. Glass and water may use the copy.
6. **Outlines.** A mask of the chosen things and a line around them. The heat view colours the same mask by
   temperature. 0.1 to 0.2 ms.
   **Built:** `effect_looks.rs`. The line is round what the use key would work on now, and round everything in reach
   while Tab is held. The heat view is a look (block 7) that is told where the warm things are.
7. **The final picture's style.** After brightness is set and before the interface is drawn: a colour table,
   drawn edges, big pixels, a painted look. 0.1 to 0.5 ms.
   **Built:** `effect_looks.rs`, eleven looks in `data/looks.ron`, chosen in Settings, Graphics, Look; an effect may put
   one on for a moment. The painted one is a Kuwahara filter (Kuwahara and others 1976). Dark places keep some tone
   in the drawn ones (`dark_tone`), a line lies on the darker side of its edge so that words stay readable, and what
   is behind smoke draws no line through it.
8. **A second view.** What `mirror.rs` does, from another place: portals. It can cost as much as drawing the
   scene again, so one portal at a time.
   **Built:** `portals.rs`. A teleporter with a pair is one: its frame shows the place it leads to, as far as
   the eye reaches. The picture stands 5 cm behind the shimmer: in one plane they show through each other.
   The effects there are in it (2026-12-23, BUG-836): the same ones at the same moment, painted a second time from the eye
   beyond, with their lamps' light; none is simulated twice or counted twice as a flash. What goes
   first where a frame costs too much: what bends the view is never in a portal's picture; soft edges go with Effects at Light;
   the picture gets smaller, and with it the cost of every effect in it, with Mirrors and portals at Low. What else is not in it yet:
   [mirrors.md](mirrors.md), section 3.
9. **Thick smoke with a body.** Smoke that casts its own shade, hides what is behind it and hangs on somebody who
   moves. Particles are flat cards and cannot do that.
   **Built:** `smoke.rs` and `smoke.wgsl` (2026-12-26), a `Smoke` layer. Section 3b.
10. **A wave of pressure.** A shell that grows, and one number from 0 to 1 for any place that says how much of it is
   there. Whatever should move in it reads that number.
   **Built:** `Wave` in `smoke.rs`, a `Wave` layer; `EffectPlayer::waves` hands out the ones there are now. Smoke reads
   it, wherever either is played (somebody wakes aboard, and their ghost's smoke hangs in the scene); cloth, grass and hair can.

## 3. The effects, most used first

| Effect | Now (2026-12-22) | Blocks (1 drives all) |
|---|---|---|
| Your home moves to another plot, on the floor map in the town square (2026-12-23) | `home_hold`: a ring round the plot you look at that fills while you hold the key; `home_moved`: a column of light on the spot. Not started by the game yet: the map is being drawn | 2, 4 |
| The players on that map, each a small sun (2026-12-23) | `src/renderer/player_suns.rs`: twenty faces, a colour from its heat, bubbles, spots, a glow, a slow turn. One number of each person's makes theirs, from the kinds in `data/player_suns.ron`. One draw for all, 500 or more. Not in the game yet: the map says who stands where | 4 |
| Teleport, and the respawn's burst of light (decided 2026-12-19) | `teleport`: a column of light, sparkle, and the picture itself for whoever is in it. `asleep`: the picture dims from a death until you wake. `awakening`: a white burst for whoever wakes, which clears as a wave runs out and pushes smoke away, and one rise of light that others near by see too (game-setting-and-intro.md 2.1) | 2, 4, 5, 7, 10 |
| Abilities and magic | An effect for each kind of harm and for healing, and one of their own for some (`bolt`, `gravity_well`, `singularity`) | 2, 3, 4, 5 |
| Outlines on things you can use | Built; Settings, Graphics turns them off | 6 |
| Dissolve and appear | `dissolve` on the row; nothing in the game dissolves yet | 4, 2 |
| Beams, lightning, trails | `beam`, `lightning`, `electric_arc`, `orbit` | 3 |
| Shields with ripples where they are hit | `shield`; seen on the row, as shields cannot be used in play yet | 4 |
| Holograms | `hologram` | 4 |
| The smoke of who dreams or has left their body | `star_smoke`, on the row, and on your ghost (`src/engine/ghost_smoke.rs`; the line `ghost` in `data/effects_when.ron`) | 9 |
| Shockwaves, heat haze | In `blast`, `force_push`, `campfire`, `thruster`, `tailpipe` | 5 |
| Cartoon, sketch, big pixels, night and heat views | Settings, Graphics, Look | 7, 6 |
| The ship's jump | `ship_jump`: what it looks like from aboard. Nothing in the game makes the ship jump yet; it is on the row, and "Try it on me" there shows it full size | 4, 5, 7 |
| Portals and other dimensions | `portal` in every teleporter with a pair, with the other side seen through it; two on the row | 8, 4 |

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
  The stands are low, with a sign on each side that leans back, so a near one does not hide the names behind.
  A new effect file gets a stand by itself. The line starts with the 15 effects of `data/particles.ron` and
  grows with every block.
- **Three rows:** calm, as it is, and strong, so a person sees the range without touching anything.
- **A panel at each stand** changes that effect while it runs: amount, size, speed, colour, life, light,
  wind. Save writes the effect's file, so what looks right on the street is what the game uses. Put back
  returns it. "Try it on me" plays it in its full size round the player. Particles that an effect file sends
  out are seen on that file's stand and opened from its panel, which says what else they are used in.
- **Where the stands go is data**, and they show in the Dev play mode only, so a player's street is a
  street. The home's and the street's own files stay as they are.
- The bursts and the blows on the shields take turns: the stand you come to goes off at once, then the effect you look at, on each of its three stands,
  then those by you (`burst_within_m`). Each waits until nothing flashes any more, so that it is seen whole
  (section 4).
- **More effects than fit** (2026-12-23): no two stand closer than 0.9 m (`least_m`), and at that the street holds
  22 since the flood hall took the end of it (2026-12-26). With more, the row comes in parts, as few and as even as can be, and the first stand by the gate, "More
  effects", shows the next one when you use it. So does a button on the Dev page.
- One button stops them all, and each stand shows what it costs a frame.
- **Measured in the game 2026-12-23** (RTX 4070, 2560x1387, the graphics card's time a frame, one running game,
  the row on, off and on again, each time the same within 0.5 ms), on the version with one tone curve:

  | Where you stand | Without the row | With all 105 stands |
  |---|---|---|
  | By the gate, a portal in front of you | 12.4 ms | 14.7 to 15.2 ms |
  | At the far end, looking back along it | 13.2 ms | 14.4 ms |

  Every particle, surface, beam and trail together is 0.09 ms of that, and the bending 0.03. The rest is what
  they do to the street: the view through a portal 3.0 ms (by the gate it also covers part of the street, which
  saves some), and the light of their lamps on the street 1 ms. Two hours earlier, before that tone curve and
  the day's other changes, the same places took 17.5 and 17.6 ms without the row, and 22.7 and 19.2 with it.
- **Fifty at once,** by the gate, on top of the row (in the earlier version): fires (flames alone) 0.03 ms; shields 0.5 ms and the light
  of their fifty lamps 6.4; campfires 0.5 ms and their lamps 11. A lamp costs far more than what it belongs to,
  so each level says how many of the effects' lamps light the place at once: 64 at Full, 8 at Light, the ones that
  light it round you best, the last of them dim (`lamps` in `data/gui/effect_levels.json`, `EffectPlayer::keep_lamps`).
  Measured with that limit, by night in the middle of the row: fifty campfires add 4.5 ms at Full and 1.0 at Light.
- **Looks:** cartoon 0.17 ms, sketch 0.19, night glasses 0.67, painted 0.87.
- **More than 256 lamps and every pixel asks every lamp.** The first boot added the effects' lamps after the list
  was cut to 256, and the same street took 47.4 ms. The nearest 256 are kept now, theirs among them
  (`lamp_slabs::keep_nearest`).

## 3b. Smoke with a body (2026-12-26)

The operator wanted a dense, dark purple smoke full of tiny stars that trails a player's ghost, catches up when they slow
and lies round their feet when they stand. Its look is our own.

- **Where it comes from.** All of the skin (the operator: "Let's have all the skin surface be the emitters"): the ghost says where a
  thousand points of its skin and clothes are each frame, which way is out there and how that limb moves
  (`src/engine/ghost_skin.rs`), and every puff leaves one of them, any of them as often as another. Thinner wisps do the same. From the
  ghost's own eyes only its hands and forearms are there: they give off the wisps, which stream past the edges of the view, and
  the thick smoke comes off the rest of the body behind. However thick it gets there, to their own eyes it hides at most `own_hides`
  of the view (0.4), so that nobody is blinded by their own arm. Who has no such points smokes as a plain body does (`plain_body`).
- **In black space it stays violet** (2027-01-01). The light on it follows the eye, and eyes open wide for the dark, so the Sun burnt it out
  to pink and hid the ghost. Beyond `most_light` (4, a sunny day) all its lights are held back alike: at most a quarter brighter, however much there is
  (`Seen::held` in `src/renderer/smoke.rs`). Its own glow and its stars are as bright on the screen everywhere.
- **How it moves.** While the ghost flies the smoke streams back along it; where it stands, the smoke runs down its body in
  thin veils and lies round its feet as a low cloud up to the knees, which goes round once in twelve seconds, its billows with it. A puff keeps a part of the speed and comes to rest
  in its own air. It is told the way the body flies and a pace from 0 to 1, never the true speed: at thousands of kilometres an hour
  the trail would be one straight line.
- **How it is drawn.** Every frame a box round the puffs is divided into 128 x 88 x 88 cells, closest together where the smoke
  leaves. Each cell is told how thick the smoke is: the puffs, turned in on themselves by the curl of a noise (Bridson,
  Houriham and Nordenstam 2007) and torn by billows. Then how much of the strongest light, of the nearest lamp and of the light
  all round gets there through the smoke. One light more comes from behind the smoke and below it, as the eye sees it: a small
  share of the strongest one (`behind_light`), as a planet and the stars give, so that all of its outline can be made out before
  black space while its heart stays dark. Then a ray for every second dot of the picture each way adds it up in 96 steps, with finer
  billows eating the edges, and those are brought up to the picture's size by what stands where (Kopf and others 2007, "Joint Bilateral
  Upsampling"), so that a post before the smoke keeps its edge. The stars are drawn after that at full size. Red and blue go further through it than green, so an edge with a light behind it shines violet.
- **The stars** belong to their puffs and shine evenly. Most are white, some gold, some blue.
- **Safety.** A puff at a time comes and goes, so nothing is dark and light in turns. The light a wave brings asks the flash guard as every
  other does. With Reduce motion on the smoke hangs and does not swirl, and there is no wave.
- **Limits.** The nearest eight smokes are drawn (a body's smoke and its wisps are two). A room's shadows are not asked, as for all
  particles. **Cost** (RTX 4070, 2560 x 1440): with a ray for every dot 9 to
  10 ms from close by and 1 ms from 40 m (2026-12-26), which is why there are a quarter as many now. From a step behind
  it the rays took 9 to 10 ms more, one for every dot (2026-12-26); since then they are drawn for every second dot each way
  (`src/renderer/half_up.rs`): 1.1 ms for the smoke's cells and 2.2 for its picture, from two steps away (2026-12-27).
- Pictures without the game: `just snapshot star_smoke`, and `star_smoke_film` for one that moves.

### A smoke with a shape (2026-12-28, a first look for the operator to judge; not what a ghost is yet)

The operator: "I think it's the skin of the ghost that's bothering me. The bright blue." So here nothing of a skin is drawn: the body is only
where the smoke is thickest. `shape` in a `Smoke` layer says it: `Body` (`data/effects/own_shape.ron`), or `Star`, a ball round one bright
star for who has not made a character yet (`data/effects/star_cloud.ron`). The code is `src/renderer/smoke_form.rs` and the "shaped" parts of
`assets/shaders/smoke.wgsl`. A thin, even line of light goes round the body itself, seen through the smoke (`outline` there, 2026-12-28), so that
head, arms and legs are found at a glance in the dark. `{"ghost_effect":"own_shape"}` shows it in a running game, and `data/effects_when.ron` makes it the ghost's.

- **The shape.** The thousand points of the body, now with the hair, tell each cell of a cube of 64 x 64 x 64 round them how far outside the body it
  lies (Hoppe and others 1992, "Surface Reconstruction from Unorganized Points", weighted as in Kolluri 2008). Billows of four sizes push
  that skin outward, `bulges_m` far. A ray takes long steps in clear air and short ones along the billows.
- **Folds and ridges.** Only the side of a billow that faces a light gets its color; what lies between two billows stays nearly black.
- **Its stars.** Nine of twenty sit just outside the skin and shine most where it turns away from the eye, so they trace the outline. Seven of
  twenty run in 24 streams over the body, up while it stands and back along it while it flies. The rest are in the trail, as before.
- **Its light.** The first eight streams each carry a gathering of stars. Those eight light the smoke from within, and the same eight are lamps
  for the walls and the floor (`room_light`). Each comes up at the one end of its stream, goes slowly along it and goes down at the other, so
  nothing flickers. With Reduce motion on they hardly move.
- **From its own eyes** there is no hand and no arm, only what streams past the edges of the view.
- **Sliders on yourself.** The key of `cloud_sliders` (F5 as shipped) and "Be this cloud, with sliders" on the Dev page open the effects row's panel
  on your own ghost (`src/engine/cloud_panel.rs`): which cloud you are, how far back you see yourself from, then how much cloud, its billows, its stars,
  its glow, its pace and its two colors, and everything else under "More", beside what it costs a frame. You fly on with it open. Save writes the effect's file.
- **"Surprise me".** One press deals another cloud on the spot, and "The one before" steps back. The operator, 2026-12-28: "Let the particle
  effect for their cloud be their first selection. With a randomizer. When they press play." `data/cloud_dice.ron` says from where to where each
  plain slider may fall, and ten lines of colors that belong together; one number of up to six figures says where they fall
  (`src/renderer/cloud_dice.rs`), so the same number is the same cloud on every computer. The panel shows the number. What was set by hand stays
  until the button is pressed.
- **Later: everybody's own cloud**, chosen when they press Play and seen by the others. What has to be sent of it is the name of its shape and its
  number, or, moved by hand, its ten plain numbers instead; each computer draws no more smoke and stars of somebody else's than `others` in the same
  file allows. What a crowd costs is seen with the showcase `{"effect":"star_cloud*30"}`; in the game itself the nearest four clouds are
  drawn (`MOST_SMOKES`), so a crowd needs a cheaper cloud for who is farther off.
- While the game runs for its developer (`HUMANITY_DEV_MCP`), `smoke.wgsl` is taken anew each time it is saved.
- Pictures without the game: `just snapshot shaped_smoke`.

## 3c. Fire with a body (2026-12-26)

A campfire was flame pictures on flat cards over a grey box. Now its flames, the glow of what lies in it and its smoke are one
thing you can walk round (`Flames` in an effect's file; `src/renderer/effect_flames.rs`, `assets/shaders/effect_flames.wgsl`).

- **The flames.** A flame's light comes from the thin sheet where hot gas meets air, and from soot that glows inside it. So for
  each dot of the picture a line of sight walks through one box, up to 72 steps, and adds up the sheets and the soot it goes through.
  The sheet is the skin of nine tongues that melt into each other, each reaching up and sinking back at its own time. Two sizes of
  eddy bend it, carried up with the gas and stronger the higher they are, so the foot stands still and the tips tear off. White-hot
  where a sheet is seen along itself, orange and red where it cools, a thin blue edge at the foot.
- **The bed.** The shader knows from the scene's depth what stands in the fire, whatever it is. There, low and in the middle, wood and
  ground glow in their cracks and breathe slowly.
- **The smoke** climbs out of the tips, widens, sways and comes apart. The fire lights it from below, less the more smoke lies between;
  by day the sky lights it too.
- **What it stands on.** A built campfire is a ring of thirteen stones round five leaning logs and their ash (`src/renderer/campfire.rs`).
- **Two sets of numbers** in `data/effects/campfire.ron`: `show`, 1.2 m high and livelier than life, and `real`, 0.75 m and calmer.
- **Safety.** Its gas never rises more than 2.6 of its widths a second, however fast it is played, and the light of all of it is tested as a
  flash would be. With Reduce motion on it moves at two fifths of its pace. A light beside it wavers by 4.5 % at most, as before.
- **Limits.** Its light does not come from the flames' own shape: one lamp stands in the middle. It does not lean with the wind yet.
  **Its cost**: 1.9 to 3.1 ms of the graphics card from four steps away, 3.5 ms of the whole frame (2026-12-26, 2560x1440); close up it fills
  the screen with 72 steps a dot. Without soft edges (the Simplified level) its steps are
  nearly twice as long.
- Pictures without the game: `just snapshot fire`.

## 4. Safety, built into block 1

- **At most three flashes in any one second, on the whole screen,** because faster flashing can cause
  seizures (WCAG 2.3.1). Bursts, lightning, shield hits, explosions, the jump and strobing styles all count,
  and overlapping effects count together.
  **Two are let through in a second, and one with Reduce motion or Soften flashes on** (`LET_THROUGH`,
  `SettingsState::soft_light`; both are in Settings, Basics, and play the version of an effect its `still` line names); the next is not drawn, while its
  sound and its words still come. It is not three, because the light itself makes more of them than were asked for: one
  effect fades while another still comes up, and lines and patches move on by.
  The attack alert broke this rule until BUG-686; its test,
  `no_style_flashes_more_than_three_times_in_any_second` (`src/gui/attack_alert_tests.rs`), counts flashes
  the way block 1's own test should.
  What is counted is what a layer really does to the screen, by its strength, its size and how much of it is there: its
  light and what it hides, at its brightest point, over a dark place or a street in the sun. What all of them together
  may add without asking is under half a flash (`UNASKED`), beside a fire's ripple; a saturated red counts 1.6 times.
  A lamp counts as the eyes see it at that moment (`seen_with`): a spark's light that is nothing in a lit room is a flash
  by starlight. That the eyes get used to the dark, or to the day, is none, so a fire burns on through it.
  A lamp that made room for others (Effects at Light) asks before it comes back.
  A flash counts for as long as it goes on, and a second more: a light that still comes up, a ball or a ring that
  grows (its edge passes one point after another, and each point flashes then), the ring where a shield was struck.
  One that shrinks and grows again, or comes back after it was eaten away, is a new one.
  What moves in an effect (lines, patches, beads, a trail that goes round, a bolt's way) passes a point at most once in
  three seconds (`MOST_PAST`): each pass is a flash there too, and nobody asked for it.
  The tests count as WCAG does, at points of the screen, on every shipped effect; the longest,
  `no_mix_of_the_shipped_effects_flashes_more_than_three_times_in_any_second` (each effect at twenty paces, all at
  once, every pair, each beside one that stays), is run by name after a change to an effect, the player or the guard. A file must also fit by
  itself: `every_shipped_effect_fits_by_itself` fails when one asks for more flashes than it can get.
  A storm's lightning asks the same guard for every stroke ([lightning.md](lightning.md)).
  Not counted yet (2026-12-23): single particles of a stream (a flame's, a welder's sparks), the sun between posts as
  you walk and the light changing as you dive. Left as they are: the hour slider and the build editor's lamp switch,
  which only your own hand moves.
- **Films and live streams ask the same guard** (2026-12-23, `src/media/flash_limit.rs`): on a wall screen, in the chat, on
  the Media page and on the Watch page. Every picture passes it before it is shown, in the two places all of them come
  from (`VideoPlayer::poll`, `LiveViewer::take_latest`), so a new page with a film has it too.
  - A flash is a quarter of the film's own picture that gets lighter by a tenth of white after it was darker, or turns to
    a saturated red however dark. It is measured on the picture, never on its size in the view: somebody may stand right
    in front of the screen. Only the points that changed just now count, so that a thing that goes by is as large as
    what it covered in that moment. An ordinary film would be darkened otherwise.
  - Getting darker is always shown. Getting lighter waits for a yes, and a film gets one only while nothing else on the
    screen flashes: one a second for all films together, so they never take the effects' places.
  - After a no the whole picture is darker, just enough to be no flash, or in weak colours when it is red that comes. It
    stays so while the film goes on flashing. An ordinary film changes only where it cuts from dark to light more than
    once a second. There is no off switch, and Settings, Audio, Videos says so.
  - What it takes for each picture of 1920 by 1080 (`how_long_it_takes`, 2026-12-23, on the PC with other work going on):
    0.25 ms as it is, 1.3 to 2.3 ms while it is shown darker, 1.8 to 3.8 in weak colours. Darker took 11 ms before the
    cores shared the painting.
  - **A screen in a dark room is to light the room too** (being built, not on main on 2026-12-23). That light comes
    from the film as it is after this limit, so it flashes no oftener than the film. What the limit lets go by can still move
    the film's whole light a little many times a second, by a quarter of the picture at most; on a wall, which gives back a
    part of what a part of the screen sends it, that stays near a tenth of white, where a flash begins. Worked out
    2026-12-23, not measured yet: to be looked at in the game, in a dark room, when that light is on main.
  - **The app's own pages** may stand on a wall screen, and nothing limits them there, so a test does:
    `no_page_flashes_by_itself` (`src/gui/page_flash_tests.rs`) draws every page for three seconds, empty and in use, and
    counts as the web's standard does, a quarter of any box of 341 by 256 dots. It touches nothing: what a click
    changes is a person's own doing. The world's own page (the HUD) needs the running game and is not drawn there.
  - **The website** has a script of its own, `web/shared/flash-limit.js`, with the same numbers; a test compares them. Watch
    draws its pictures itself, so it is held as here. A `<video>` is drawn by the browser, which tells the page only
    afterwards: a second flash is seen before anything can be done. Such a video is then shown at a third of its light, where
    black and white themselves are no flash, until it was calm for a second. A moving picture (GIF) is that dark until all
    of it was looked at; one that flashes stands still and says why, and any other plays.
  - **Not covered:** stripes and other patterns inside a film; on the website also videos of other sites that a page may
    not read, and the browser's own small video window. The moving pictures of a web page (GIF, WebP, PNG) stand
    still in the app's own reader, which shows their first picture; whoever makes them move sends them through this
    limit. The same goes for the web engine for video platforms, when it is built (docs/design/embedded-browser.md).
- **What the standards say, read 2026-12-23:** `docs/reference/findings/2026-12-23-flash-and-pattern-limits.md`. Film
  grain is no flash: its specks are one dot, and balanced. Still stripes over the whole picture have a limit of their
  own, which the scan lines of "Old screen" and the strokes of "Sketch" and "Blueprint" went past. The pencil goes over the
  picture in small patches that each turn a little now, and a scan line takes at most 7% of white away. A test measures
  the strongest even stripe of every look (`no_look_draws_even_stripes_over_the_whole_picture`).
- **Reduce motion** turns off bending, shockwaves, the jump's streaks, camera shake, moving scan lines and a
  portal's swirl. Each effect file names its still version, and a file without one does not load. Bends and
  streaks go whatever a file says.
- **Two modes**, as every deep system has: a simple version of each effect for a weaker graphics card, and
  Settings says what each level changes and costs.
- **Never sent over the network.** The event is ("this shield was hit here"); each computer draws its own.

## 5. How it is checked

- No effect file, at any speed, passes three flashes in a second.
- With Reduce motion on, a frame and the next one differ only by the still version.
- Each block holds its cost on the frame-cost readout, one effect and fifty at once.
- What each looks like, without starting the game: `just snapshot effects` paints every file of `data/effects` in a
  bare room at four moments of its life, `just snapshot particle_rows` every row of `data/particles.ron`,
  `just snapshot effects_through` a portal with a fire beyond it, `just snapshot player_suns` the players' suns
  (`src/renderer/effect_gallery.rs`; GitHub can draw them too, `.github/workflows/pictures.yml`).

## 6. Known limits

- A planet's ground is drawn at a depth of its own, which the looks and the soft edges do not read: standing on a
  planet, the drawn lines and the heat view see the ground as sky, and smoke is cut off along it instead of fading.

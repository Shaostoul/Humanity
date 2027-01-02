# Many cores: the whole game on every core, and nothing that freezes the window

**Checked against the code 2026-12-25** (`claude/every-core`, on the ship's branch): the plan, its order and what is built.
The parts on the simulation, on what already runs on other threads and on the other ways were read out of the code on
2026-12-23 and not gone over again. The client and relay tables at the end are from 2026-05-28.

Operator, 2026-12-23, about spreading the game over many cores: "I'm liking the sound of this. Let's prep
for that. The spreading sim over many cores would be good even now. I only have the hardware I have so we
can just max it out software wise." And his line for the picture: 20 frames a second is enough, with everything at its best.

---

# The plan for every core

## The short version

1. **One thread prepares the whole picture.** At 20:00 it works about 37 to 50 ms a picture, while the processor's other cores do
   next to nothing.
2. **The graphics card is close behind it.** The same views cost the card 34 to 51 ms. So sharing the processor's work can take a
   view down to the card's time and no further: about 21 to 23 pictures a second in the garden, on the balcony and in the
   Commons, 29 on Main Street, and nothing on the town square, which the card holds back already.
3. **The largest single part of the processor's work was the main scene pass** (10 to 19 ms): every solid thing of the list
   handed over one by one, in view or not. That is step 1, built 2026-12-25.
4. **The simulation is not it:** all systems together took 0.3 to 0.6 ms on 2026-12-23.

## Where the time goes

Measured 2026-12-25, 13:36 to 13:44, build 27ab36b12e, on the operator's PC (i7-8700K, six cores and twelve threads, RTX 4070),
2560 x 1387, everything at its best. Milliseconds a picture. "Own" is the main thread's own processor time, which other
programs do not stretch; the scene pass is by the clock.

| View | Picture | Main thread, own | of it all world passes | The scene pass (clock) | Graphics card, all passes | its scene pass | What holds it back |
|---|---|---|---|---|---|---|---|
| Garden, 20:00 | about 47 between freezes (read as 72.3) | 52.0 | 31.1 | 18.6 | 47.7 | 30.4 | processor, the card close behind |
| Balcony over the greenhouse, 20:00 | about 45 between freezes (read as 60.8) | 50.5 | 27.4 | 15.3 | 43.6 | 23.2 | processor, the card close behind |
| Commons, 20:00 | about 44 (read as 63.4) | 36.8 | 24.4 | 10.2 | 44.4 | 29.4 | both |
| Main Street, 20:00 | 38 to 45 (read as 53.6) | 39.5 | 22.6 | 10.7 | 34.5 | 18.7 | processor |
| Town square, 20:00 | 50.6 | 42.1 | 25.0 | 12.3 | 51.2 | 32.8 | graphics card |

**Corrected the same afternoon:** the times first written here for a picture were too long. They were the game's running average, which follows the
last six or seven pictures, read in the moment the rig saved its screenshot; on Main Street and in the Commons the saving was in it (and
in the main thread's own work: 8.3 and 7.2 ms, taken off above), in the garden and on the balcony some single pictures had frozen for 120 to
240 ms (by what: the next paragraph). The new times are the running average from before each slow picture. The card's times are its own clock's.
Since then the cost file also says what a picture usually costs, over the last 120 without the slowest and the fastest tenth
(`usual`, `crates/humanity-core/src/frame_costs/usual.rs`): read that one.

**What the single frozen pictures were** (measured 2026-12-26, twelve half minutes at 20:00 in the garden, on Main Street and on the
square, no other game or build open): pictures of 110 to 210 ms among the usual 38 to 60, 36 in all. 35 of them came within a second and a half of
one of the measuring session's own small commands (a search, a text edit, a script started from the shell), though those moments were a third of the
time; in the other two thirds, some three and a half minutes, there was one. Each such start has every core busy for about a tenth of a second, and a
game booted by a script stands below normal priority, so it waits. So with nothing else on the PC the game does not freeze, and what
someone sees freeze beside working sessions is their commands. Not measured:
a game at normal priority, as the operator starts it, beside the same commands.

**Measured 2026-12-26** (i7-8700K and RTX 4070, 2560x1387, everything at its best, five runs each, no other game or build open), one core and all of
it sent against the cores and only what is in view; the solid things' depth did not go first yet:

| Place | Main thread's own work, ms | The scene on the processor, ms | A picture, ms | Things sent |
|---|---|---|---|---|
| Commons, 20:00 | 48.4, now 29.5 | 11.8, now 4.6 | 58.5, now 52.0 | 1,388 of 3,510 |
| Home 1's garden, 20:00 | 51.4, now 36.1 | 12.3, now 6.2 | 61.4, now 59.1 | 2,462 of 3,552 |
| The garden looking back, 20:00 | 50.1, now 36.9 | 11.7, now 5.9 | 53.1, now 50.9 | 1,575 of 3,217 |
| Main Street, 20:00 | 43.7, now 33.3 | 10.9, now 6.0 | 45.3, now 41.7 | 1,995 of 3,157 |
| Town square, 20:00 | 53.0, now 36.4 | 12.5, now 6.5 | 57.7, now 57.8 | 2,214 of 3,488 |
| Town square, noon | 53.6, now 40.1 | 11.5, now 5.8 | 55.4, now 54.1 | 2,309 of 3,584 |

The pictures gained less than the main thread because the graphics card was the slower of the two (41 to 59 ms). Its hidden things
stay unlit since that day (render-frame.md, row 11). The same moment drawn each way was the same picture byte for byte in 48 directions at all
six places.

The next largest parts of the processor's work on the balcony, by the clock: far trees 4.9, the ship with its far homes and lamp posts 3.8
(`cpu.zone_view`, which was two things: choosing the ship's own patches, and placing what stands on its floors), people's movements 3.8,
screens 3.4, lamp shadows 3.1. Since the same day what stands on the floors has times of its own, one after another: `cpu.standing.lawns` (walls'
stones, pipes, lawns), `.homes`, `.posts` (lamp posts, fences, house numbers) and `.order`. On 2026-12-26 at 20:00, in home 1's garden and on the
square: lawns 8.8 and 5.4 ms, homes 0.7 and 0.6, order 0.5 and 0.4, posts 0.1. The lawns' patches (`src/engine/lawns.rs` `groups`) are the next to
be worked out on several cores, each area by itself.

**The same on 2027-01-01 at noon** (RTX 4070, 2560x1387, the operator's highest graphics): lawns 11 over the gardens, 9 in home 1's
kitchen, 7 on the square, 6 under the deck and 4 far outside the ship, where there is no lawn at all. So some 4 ms of that row were something else, asked
before the lawns in every picture: which homes stand as themselves, for which the names of all the ring's plots were read. Since that day only the
nearest plots' names are (`ShipStructure::standing_from`), and it has a row of its own, `cpu.standing.which`.

**Asking the running game itself** (2027-01-01): `node scripts/where-time-goes.js` looks at the main thread's stack (or a helper's, `--thread "helper 0"`) a hundred times a second
and adds up in which functions it was, whether anybody timed them or not. A release built with `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`
names every function; an ordinary one names many of them, and the rest by where they start.

**Read these without adding them twice.** `cpu.zone_view` is inside `cpu.span.lists_home`, `cpu.standing.*` inside `cpu.span.world_passes`;
`cpu.shadow_local` and `cpu.shadow_near` are inside `cpu.span.shadow_atlas`, which is a span of its own and
NOT part of `cpu.span.world_passes`; `cpu.screen_ui` is inside `cpu.span.screens`; `cpu.patch_build` is
inside `cpu.span.sky_bodies`; `cpu.film_blur` is inside `cpu.transparent`; every `cpu.system.*` is inside
`cpu.systems`, inside `cpu.span.ecs`. Only the `cpu.span.*` numbers add up to the frame.

**Like things are one draw, and no thing has a binding to itself** (2027-01-01, written, not seen or measured in the game yet; `renderer/scene_share.rs`): the
scene's things, 2,300 to 2,700 a picture aboard and nearly all of them twice with their depth first, each had a binding and a draw of their own, and writing
those down and finishing them is most of the main thread's two dearest rows (the scene 7 to 10 ms, handing in 7 to 10). Now the numbers of 64 things are bound
at once and each draw's instance says which are its own (`row_told`, 00-bindings-vertex.wgsl); neighbours with the same mesh and material go as one draw.
What has a binding to itself, every other pass, is drawn as before. It is the first half of step 5: one buffer of objects, asked by number. The twin is the showcase
`{"one_by_one":"1"}`; `{"by_kind":"1","triangles":"1"}` says in the log how many things became how many draws.

## The steps, in their order

| Step | What it is | How it is proved | State |
|---|---|---|---|
| **1. The main scene from every core** | what is certainly outside the view is not sent; the rest is cut into pieces, written down and finished side by side, handed in as one | every draw once and in order, for any list and any number of hands (tests, no card needed); one moment drawn seven ways within one frame, byte for byte (`just same-picture`) | built 2026-12-25; not run in the game yet, gain not measured |
| **2. The shadow and glass passes** | each pass is finished on another core while the main thread writes down the next; the numbers a pass reads travel with it | the same random row of writes and passes through the old way and the new gives the same bytes; the same picture | written 2026-12-25 (`src/renderer/hand_in.rs`); not run in the game yet, gain not measured |
| **3. Far trees, homes, lamp posts** | the lists worked out in pieces, straight into the memory the card copies from (`renderer/rows.rs`) | the same bytes wherever it is cut and however many write it | far trees written 2026-12-25, not run yet; homes and lamp posts after them |
| **4. Terrain never waited for** | patches chosen and built ahead, taken up next frame | the same patches a frame later | later |
| **5. The card decides what to draw** | one buffer of objects, the card leaves out what is hidden, a few indirect draws | the picture; the shadow pass's own tests as the pattern | later, large |
| **6. The simulation side by side** | groups of systems, then crops and creatures split | one game hour, one core and all, the same save | when a garden or a crowd makes it cost something |

Because of the card's own time, what step 1 brings is measured before step 2 is begun; where the card holds a view back, a cheaper
picture is what helps it.

**Step 3 comes before step 2** as far as it can: the far trees (4.9 ms on the balcony) and the far homes stand alone, while step 2 changes
how some seventy places hand in their work, for less.

### Step 1 in detail

- **The order of the passes is as it was** ([render-frame.md](render-frame.md)), and so is the order within this one: class by
  class, the near things, the copies of the far homes, the ship's own floor and frame, then the bodies in the middle distance.
- `src/renderer/in_view.rs`: each view asks, with the very matrix it draws with, which things can show; a mirror, a camera screen and
  a map tile so keep what THEY see. A thing is held in a sphere round every place its corners can be. Whatever is not certain
  is drawn: a mesh of unknown size, people and animals near the eye (posed on the card), the sea, the ground, the air, the
  clouds and the grass; what the wind can move is held in a sphere as much larger as the strongest wind can push it. Only the draw
  is left out: the list, its numbers, the shadows, the room probes and the last frame's places stay whole.
  What stands behind the player still throws its shadow in front of them and stands in the mirror: the shadow
  pass and the mirrors are given the whole lists and each asks for itself (one test holds it, `in_view_tests.rs`).
- `src/renderer/scene_share.rs`: the row of things is cut into one piece for each hand, none smaller than a hundred things. Each
  piece is a pass of its own on the same targets; the first clears what the one pass cleared. The copies and the bodies are
  written down by the main thread, whose books they read, and finished by whoever is free. All go to the card in one submit.
- `crates/humanity-core/src/cores.rs`: the helper threads. The main thread takes pieces like every helper does, and does whatever
  nobody has begun, so it never waits for a busy pool.
- **How many cores.** A whole core is always left free (operator, 2026-10-22: "1 CPU core and 1 GPU core to whatever I want to do on
  my PC"), and a frame uses five at the most:

| Processor | Helpers beside the main thread | Cores a frame's work is shared between |
|---|---|---|
| six cores, twelve threads (the operator's) | 9 | 5 |
| four cores, eight threads | 5 | 3 |
| four cores, four threads | 2 | 3 |
| two cores | 1 or none | 1: as before, one pass on the main thread |

- **Switches**, Dev > Performance: "Use one core only" (`one_core` for a rig, or `HUMANITY_ONE_CORE=1`) and "Draw what is out of view
  too" (`draw_unseen`), with a line that says how many things were sent, of how many. Nothing is kept between pictures, so
  "Turn off all reuse" has nothing to turn off here.

### Step 2 in detail

- `src/renderer/hand_in.rs`: the renderer's queue keeps the order things come in. The numbers written since the last pass travel as
  copies just ahead of the pass they were meant for, so each pass still reads its own camera, though all go to the card in one
  submit. A helper finishes a pass while the main thread writes down the next.
- **Nothing can get ahead of it by mistake.** Whatever asks for the bare queue (a texture, a page, a picture read back, the present)
  makes it send all that waits first. So a pass nobody has moved over is as right as before; it only costs the main thread the
  wait. `RUST_LOG=humanity_engine::renderer::hand_in=trace` names each such place: the list of what to move over next.
- **A pass that reads its own answer back** (the eye, the light of the screens, the lens) asks in its encoder
  (`map_buffer_on_submit`), because the submit comes later than the asking.
- **Rows several cores write** (step 3) go into a buffer of their own and are copied to their place in the same order.
- The switch is step 1's: with one core, every write and every pass goes to the card as it comes.
- The proof without a card: 300 made-up frames on wgpu's own device that draws nothing (`src/renderer/hand_in_tests.rs`).

## What already runs on other threads

| Work | How | Where |
|---|---|---|
| Terrain patches | a burst of threads, the main thread WAITS for them, up to about 4 ms | `src/engine/frame_sky_body.rs` |
| Near trees, far homes, plants, garments, looks, star sky, map meshes, machine models | a thread of its own, the result taken up on a later frame | `src/engine/`, `src/renderer/` |
| The cloud's noise, ground textures, light tables | threads at load time only | `src/renderer/clouds.rs`, `src/renderer/ground_textures.rs`, `src/renderer/atmo_luts.rs` |
| Bark, the flash limiter | rayon | `src/renderer/tree_mesh.rs`, `src/media/flash_limit.rs` |
| Music, saves, settings, the network, decoding | a thread each | |
| **Everything a frame does to be drawn** | **the main thread, one step after another** | `src/engine/frame_world_passes.rs` |
| **All 28 systems** | **the main thread, one after another** | `crates/humanity-core/src/ecs/systems.rs` |

The shared pool is made at the app's start (below); about twenty places still size a burst of their own from the core count.

## What wgpu 30 allows

Read in its documentation and its source, not remembered:

- `CommandEncoder`, `RenderPass`, `CommandBuffer` and `Queue` are all `Send` and `Sync`; a
  `RenderBundleEncoder` is neither. (https://docs.rs/wgpu/30.0.2/wgpu/struct.CommandEncoder.html,
  "Auto Trait Implementations"; the assertions stand in wgpu 30.0.2's own source, `render_bundle_encoder.rs`.)
- **Recording is only taking notes.** In wgpu-core 30.0.2 a pass's calls are pushed on a list;
  `CommandEncoder::finish` (its `command` module, through `encode_commands`) then checks every one of
  them, works out the barriers and writes the Direct3D command list. It takes the encoder and shared read
  locks, nothing of the queue's. So several encoders can be finished at once, on any threads.
- `Queue::write_buffer` begins "only on the next call to Queue::submit()", and "the staging memory will be
  a new allocation" every time (https://docs.rs/wgpu/30.0.2/wgpu/struct.Queue.html#method.write_buffer).
  Our frame makes dozens: the celestial pass alone about twenty for one buffer.
- Direct3D 12 itself: one command allocator may be "associated with no more than one currently recording
  command list", so lists on different allocators may be recorded side by side
  (https://learn.microsoft.com/en-us/windows/win32/direct3d12/recording-command-lists-and-bundles). wgpu
  gives every encoder its own.

**What stands in the way: the shared buffers.** `camera_buffer` and `object_buffer` are written again
before nearly every pass, and each write takes effect at the next submit. That is why there are 20 to 30
submits a frame, and why the passes cannot simply be handed over in one go: the last camera would be used
by all of them. The smallest change that frees them is one object that takes the writes and the encoders
in the order they come and hands them in together, each write as a copy recorded just ahead of the
encoder it was meant for (step 2).

## What can be spread, and what it depends on

| Part of the frame | Reads | Writes | What blocks it | Smallest change |
|---|---|---|---|---|
| Finishing each pass | its own encoder | its own command list | nothing | step 2 |
| Submitting | finished passes, in order | the queue | order | one submit for many (step 2); a thread of its own later |
| Object uniforms (matrix, its inverse, last frame's matrix), 3,000 a frame | the list, the motion book | one block of bytes | the motion book hands out last frame's matrices in list order | look the previous ones up first, then fill the block in pieces |
| Sending an object | the mesh, the material | the pass | a `RenderPass` is one thread's | cut the pass into several (step 1, built); later the card decides (step 5) |
| Moving the lists to the home's place | each object alone | itself | nothing | split the loop |
| Shadow casters: which light's face sees which object | the lists, the meshes | the caster lists, the arena's places | `&mut` on the arena inside the loop | gather first (side by side), place after |
| Room probes: the light lists | rooms, lights | the renderer's own lists | `&mut self` on the renderer | build the lists aside, then take them |
| `zone_view`: which plots and machines are near | the ship, the eye | its own keep list | runs inside `lists_home`, `&mut EngineState` | a function of what it reads, run ahead |
| Terrain: which patches | the eye, the patch cache | the selection | the cache is changed while it is chosen | choose for next frame on another thread |
| Terrain: building patches | read only | its own mesh | the main thread waits | take them up next frame, as near trees do |
| Stars, sky, god rays, near shade, TAA | the uniforms | their own target | order at the queue only | step 2 |
| The pages (egui) | everything | everything | egui is one thread's | stays |

## The simulation

**What reads and writes what** (from the code of `crates/humanity-systems/src/`): the systems meet in two
places, the entities and the DataStore. The DataStore is only read while they run; what changes sits in
`Mutex` slots inside it (`game_time`, `weather`, `power_status`, `water_status`, `air_status`,
`ShipAir`, `hand_water_draw_l`, `interaction_prompt`, `build_status` and more), so two systems may hold it
at once today.

| Group | Systems | What ties them |
|---|---|---|
| First, alone | time | everything reads `game_time` |
| House machinery, in this order | solar, electrical, plumbing, atmosphere, ship air, sealing | generators, then consumers, then `power_status`, `water_status`, `air_status` |
| The garden | farming | reads the machinery's results, writes crops, soil and the air handlers' power |
| The person | player, interaction, inventory, containers, crafting, bad air, food, skills, quests, economy | the player's `Inventory`, `Vitals`, `StatusEffects`: one chain |
| Building | construction, manufacturing | spawn and remove pieces |
| Everyone else | weather, drones, vehicles, livestock, abilities, combat, attacks, AI | `Creature`, `Health`, `Transform`: combat, attacks and AI are one chain |

**Side by side:** the garden, the house machinery and the creatures barely meet, so three or four chains
could run at once. **hecs allows it:** `World` is `Sync`, and `World::query` on a shared `&World` checks each
component's borrow while it runs. What does not allow it is our own trait, whose `tick` takes `&mut World`.
Smallest change: a second method that takes a shared `&World` and a `hecs::CommandBuffer`, for the systems that only change components in place; what they spawn, insert or remove goes in their command
buffer, applied in the registered order at the end of the group. A system without it runs alone, as now.

**Splitting one system's own loop** pays only where there are thousands of the same thing: ripe crops
(`crates/humanity-systems/src/farming/`) and creatures (`crates/humanity-systems/src/ai/`).
[crowd-simulation.md](crowd-simulation.md) already measured the trap: six cores bought 1.25 times for
particles, and below a few thousand items the handing out cost more than the work.

**The same results, so saves and tests do not change:** each piece of a split loop writes to its own place
in the entities' order, sums are added up afterwards in that order (floating point adds differently in
another order), random numbers come from each system's own seeded stream (`sim_seed.rs`, already so), and
nothing walks a `HashMap` to decide an order. The test: the headless runner
([headless-sim-runner.md](headless-sim-runner.md)) plays one game hour with one core and with all of them,
and the two saves are the same bytes.

**One frame beside the drawing (pipelining).** The simulation works on frame N+1 while the main thread
draws frame N from a copy of what it needs. It costs a frame of delay between a key and the picture (24 to
35 ms at his frame rates), softened by turning the camera with the newest mouse reading just before
drawing. It gains the simulation's time, 0.5 ms at home. Not worth a frame of delay until a crowd or a
garden makes the simulation a few milliseconds; it is the last rung for that reason.

## One pool for the whole app

- **One rayon pool, made with the window** (`cores::start`); the places that size a burst of their own move onto it one at a time.
- **The web build has no threads:** the same calls run in place, in the same order.
- **A bug that stays with "Use one core only" on is not a threading bug.**

## The other ways, and which is the 2030 one

- **rayon or our own pool?** rayon: it is here already, is well tested, shares work out by stealing it, and
  runs in place on the web. A small pool of our own would only win a few microseconds a job. The one thing
  rayon lacks, "never wait for a busy pool", is a small slot on top of it.
- **Render bundles** (recorded once, played back): measured in this repo at 0.67 microseconds a draw against
  0.72 recorded afresh ([local-light-shadows.md](local-light-shadows.md)). Nothing to win on Direct3D
  through wgpu, and their encoder cannot leave its thread.
- **A frame graph** (passes declare what they read and write, a planner orders them): the tidy form of rung
  2, and it would also let the card run compute beside drawing. But it means describing all of our forty
  passes first. Step 2's queue gives the threading without that, and its records of what each pass writes
  are what a graph would be built from.
- **GPU-driven drawing** (one buffer of objects, the card culls and draws them by indirect calls): **this is
  the 2030 answer** for `cpu.scene`, and it beats many cores there, because the processor's work stops
  growing with the number of objects. The repo has two rungs of it: shadow casters (1,017 draws became
  301, 39 to 43 % of the pass's processor time gone) and terrain patches. The first step toward it is rung
  1: the spheres and the view test it needs are the same ones, only moved to the card.
- **How the big engines share the frame** is the same shape as steps 2 and 7: the renderer records
  platform-neutral commands, a thread behind it turns them into the card's, in parallel where it may
  (https://dev.epicgames.com/documentation/en-us/unreal-engine/parallel-rendering-overview-for-unreal-engine).

---

# Keeping the window and the relay free (2026-05-28)

> Produced 2026-05-28 from a 4-agent parallel read-only audit (UI-thread blockers / engine
> parallelism / relay concurrency / backlog triage). This is the **verified map**, file:line
> grounded, so we never have to re-run that audit. Update as items land.
>
> **Framing (do not conflate):** two different goals.
> - **Responsiveness**, keep the *UI/render thread* free so nothing freezes. Latency, not
>   throughput. Helps on any CPU. Pattern: `std::thread::spawn` + `std::sync::mpsc` + `try_recv`
>   drained each frame (the P2P-group loader in `chat.rs` is the reference implementation).
> - **Throughput**, spread heavy *independent* CPU work across cores (`rayon`). Pays off only at
>   scale and only for CPU-bound + parallelizable work.
>
> **Hard constraints:** egui/winit UI MUST stay on the main thread. Every added thread needs ONE
> discipline: message-passing, disjoint-data partitioning, or read-only fan-out. Shared mutable
> state is the "breaks catastrophically later" trap. **Measure before parallelizing throughput**, 
> threads on a 50-entity test world do nothing.

## Status legend
✅ done · 🔜 next · ⏸ deferred (reason) · ⚠ needs-care

---

## Client: keep the UI thread free (responsiveness)

| # | Item | file:line | Cost if on UI thread | Status |
|---|------|-----------|----------------------|--------|
| C1 | **Vault unlock PBKDF2** (600k iters, ×2 on legacy-vault migration) | `gui/widgets/passphrase_modal.rs` `draw_unlock` | ~200ms–1s freeze on the **most common** interactive path | ✅ v0.306.0 (`draw_unlock`: PBKDF2 decrypt + legacy re-encrypt on a worker thread + "Unlocking…" spinner; post-steps on main thread). ⏸ FOLLOW-UP: the rarer `draw_change` / `draw_pin_unlock` / `draw_pin_change` flows still do inline PBKDF2. |
| C2 | P2P group OPEN + periodic 4s reload + 6s list refresh | `chat.rs spawn_group_load / spawn_groups_list_refresh / drain_p2p_loaders` |, | ✅ v0.303.0 (background thread) |
| C3 | P2P group **message SEND** | `chat.rs send_p2p_group_message` | tens–hundreds ms **every message** | ✅ v0.304.0 (background POST + optimistic echo) |
| C4 | Per-poll Dilithium+Kyber **keygen** in message-apply | `chat.rs replace_p2p_messages` | ~1–3ms every ~4s (waste) | ✅ v0.304.0 (cheap hex+BLAKE3 from `profile_public_key`) |
| C5 | Dead synchronous first-render group-list fetch | `chat.rs draw_groups_section` | latent (was preempted) | ✅ v0.304.0 (removed) |
| C6 | P2P group **create/join/leave/disband** one-shots | `chat.rs` create/join modals + cog menu → `refresh_p2p_groups` (sync) | tens–hundreds ms, but one-shot deliberate clicks | ⏸ lower priority (one-shots tolerate a brief hang); finish the group async migration when convenient |
| C7 | Connect-time channel **history GET** (blocking) | `lib.rs:2653` | tens–hundreds ms on every startup/reconnect | 🔜 background it (or reuse the WS history path) |
| C8 | Clipboard **image upload** (blocking multipart POST) | `chat.rs:~5406` | hundreds ms–seconds for big paste | 🔜 background (mirror `image_cache::download`, which is already off-thread) |
| C9 | `try_encrypt_dm` Kyber keygen per DM send | `chat.rs:~5681` | ~1–3ms per DM | ⏸ minor; cache the keypair if touched |

Already off-thread (reference patterns): `widgets/image_cache.rs` (image fetch+decode), `updater.rs`.

## Relay: throughput (already tokio-concurrent; sharpen it) ⚠ live security/concurrency surface, each its own tested pass

| # | Item | file:line | Impact | Status |
|---|------|-----------|--------|--------|
| R1 | `verify_dilithium` (ML-DSA-65) runs **inline in async handlers** | chat verify, object ingest, + lower-volume sites | CPU-bound verifies starve the tokio worker pool under load | ✅ v0.306.0 (hot paths: chat-message verify + object ingest → `spawn_blocking`, fail-closed) + ✅ v0.309.0 (R1-tails: identify-challenge, federation gossip, 13 `api.rs` REST-auth sites, all fail-closed `unwrap_or(false)`). Ed25519 federation trust path deliberately untouched. |
| R2 | **Duplicate** Dilithium verify on object ingest | `api_v2_objects.rs` (post_object) **and** `signed_objects.rs:72` (put_signed_object) | full ML-DSA verify twice per `POST /api/v2/objects` | ✅ v0.306.0 (dropped post_object's pre-verify; the single authoritative verify lives in put_signed_object; an IngestError enum preserves the 401/400/500 statuses). |
| R3 | SQLite **single `Mutex<Connection>`**, all queries (incl. reads) serialize | `storage/mod.rs` (`with_conn`), WAL **is** on | one-lane DB; negates WAL's concurrent readers | ✅ v0.307.0 (read pool foundation: `with_read_conn` + 8 read-only conns, `pool.rs`) + ✅ v0.308.0 (57 hot read paths migrated to the pool). Writer stays single (WAL = 1 writer). Lower-traffic domain modules (governance/trust/civilization/credentials) still on the writer, audit later only if profiling shows contention. |
| R4 | Blocking `std::fs` in async `upload_file` (+ re-scans `data/uploads` every upload) | `api.rs` `upload_file` | concurrent uploads starve workers | ✅ v0.309.0 (the fs+db section, create_dir_all, dir scan, body write, record_upload, FIFO cleanup, runs in `spawn_blocking`; 507/500 statuses + FIFO retention preserved; JoinError → 500 fail-closed). |

Already correct: WAL on; `systemctl` uses spawn_blocking; federation outbound fully async; rate-limiter guards dropped before `.await`; `put_signed_object` does NOT hold the DB lock during verify.

## Kept from the May 2026 engine audit

Its ranking is replaced by the rungs above. What is still true and not in them:

- **Loading, not frames:** asteroid voxels (`crates/humanity-terrain/src/asteroid.rs`), room meshes
  (`crates/humanity-ship/src/rooms.rs`) and terrain sampling (`crates/humanity-terrain/src/heightmap.rs`)
  depend only on their seed, so they can be split with no change in the result; worth it only where a
  person waits for them.
- **rapier's own `parallel` feature** adds its floating point in an order that changes with the number of
  threads. It stays off wherever the result is saved or shared.
- **Before any simulation is run in step on two computers:** seeded random numbers (done:
  `crates/humanity-systems/src/sim_seed.rs`, held by `tests/sim_random_lint.rs`), and no order taken from a
  `HashMap` (open).

---

## Status of the window and relay work: done (v0.296 → v0.309)
1. ✅ **C1 vault-unlock off-thread** (v0.306.0) + ✅ **PIN unlock** (v0.307.0).
2. ✅ **R1+R2 relay verify offload + de-dup**, hot paths (v0.306.0) + tails (v0.309.0).
3. ✅ **R3 SQLite read pool**, foundation (v0.307.0) + 57-path migration (v0.308.0).
4. ✅ **C8 clipboard upload** off-thread (v0.307.0). (C7 history: left, startup-masked + fragile dedup path.)
5. ✅ **R4 upload-handler fs** off the executor (v0.309.0).

**Remaining (low-value / deliberate / conditional, NOT blocking):**
- change-passphrase / change-PIN unlock flows (rare deliberate clicks, expected pause; left).
- C6 group create/join/leave/disband one-shots (deliberate clicks; `refresh_p2p_groups` still sync, tolerable).
- C9 `try_encrypt_dm` per-DM Kyber keygen cache (~1-3ms; minor).
- Lower-traffic relay read paths (governance/trust/civilization/credentials) → `with_read_conn` only if profiling shows contention.

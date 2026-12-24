# Many cores: the whole game on every core, and nothing that freezes the window

**Checked against the code 2026-12-23** (`main` at cf48bacead, and `claude/refl-trial-light` for the
light and glass passes about to land). The first half of this page, "The plan for every core", is new
that day. The old Engine section said "latent, defer"; that was true in May 2026 and is not any more, so
the plan replaces it, and what is kept of it is marked. Also corrected: 28 systems are registered (not
24), the processor's particles moved to the graphics card (`src/renderer/particle_pool.rs`) and rayon is
now used by the bark bake (`src/renderer/tree_mesh.rs`) and the flash limiter
(`src/media/flash_limit.rs`) only. The client and relay tables at the end were not audited again.

Operator, 2026-12-23, about spreading the game over many cores: "I'm liking the sound of this. Let's prep
for that. The spreading sim over many cores would be good even now. I only have the hardware I have so we
can just max it out software wise."

---

# The plan for every core (2026-12-23)

## The short version

1. **The simulation is not what holds his PC back.** All 28 systems together take 0.3 to 0.6 ms of a 34
   to 48 ms frame. Spread over his six cores (twelve threads) with no loss at all, that is half a
   millisecond.
2. **One thread preparing the drawing is.** At home at noon the frame is 34.5 ms, the main thread works for
   32.4 of them, and 22 of those are the world's passes. The graphics card is busy for 23.5 ms and waits
   for the rest. The other eleven threads of the processor do nothing.
3. **Part of it is waste, not work to spread.** The scene pass sends every object in its list to the card,
   seen or not: 3,180 at home. How many of them are in view nobody has counted yet; a mirror, which does look
   first, sends 744, but a mirror is a narrow window.
4. **The rest can move with very little change,** because wgpu 30 does the expensive half of a pass in
   `CommandEncoder::finish()`, and that may run on any thread.
5. **At home the graphics card is the floor:** about 23 ms, 42 frames a second at his settings, whatever
   the processor does. Where the card is quick (the ring from outside: 11 ms) the processor is the whole
   story.

## Where the time goes now

Measured 2026-12-23 at 47 places, version 0.1598.0 with the new light passes in it, on his PC (i7-8700K, 6
cores and 12 threads, RTX 4070) while other builds ran. "Own" is the main thread's own processor time
(`thread_ms`), which a busy PC does not stretch as it stretches the clock. **Trust the shares, not the
milliseconds:** on a quiet PC on 2026-10-31 the world's passes were 6.6 ms and the whole frame's work 13.0
([sim-frame-cost.md](sim-frame-cost.md), Survey 2); how much of the difference is new passes and how much
is the busy PC has not been told apart.

| Place | Frame | Main thread, own | World passes and shadows, own | The scene pass alone | Graphics card, all passes | What holds it back |
|---|---|---|---|---|---|---|
| Home garden, noon | 34.5 | 32.4 | 22.2 | 9.2 | 23.5 | processor |
| Street, lamps, night | 38.3 | 35.8 | 25.5 | 9.8 | 24.0 | processor |
| The ring from outside | 42.5 | 36.5, of it 7.4 the rig taking its picture | 20.6 | 6.8 | 11.1 | processor, by far |
| A planet's open ground, night | 43.2 | 38.4 | 25.6 | 6.8 | 27.3 | processor |
| Under the sun on the ground | 48.6 | 41.2 | 30.1 | 8.9 | 36.5 | both |
| Home window light, noon | 39.8 | 37.9 | 23.4 | 9.9 | 33.4 | both |
| Middle of the 24 calmest places | 49.6 | | 28.8 and 3.4 | 11.0 | about 24 | processor |

The world's passes at the 24 calmest places, middle values, by the clock: scene 11.0, transparent 2.9,
celestial 2.8, room probes 1.8, impostors 0.7, TAA 0.65, celestial lines 0.6, near shade 0.5, stars 0.5,
present 0.8, and **3 to 5 ms that no stage names** (taking the window's image, the submits, moving the
lists to where the home is drawn, and the passes that have no timer of their own).

**Read these without adding them twice.** `cpu.zone_view` is inside `cpu.span.lists_home`;
`cpu.shadow_local` and `cpu.shadow_near` are inside `cpu.span.shadow_atlas`, which is a span of its own and
NOT part of `cpu.span.world_passes`; `cpu.screen_ui` is inside `cpu.span.screens`; `cpu.patch_build` is
inside `cpu.span.sky_bodies`; `cpu.film_blur` is inside `cpu.transparent`; every `cpu.system.*` is inside
`cpu.systems`, inside `cpu.span.ecs`. Only the `cpu.span.*` numbers add up to the frame. And `cpu.span.tail` (up to 124 ms
in these files) is the measuring rig copying its picture, which nobody playing pays for.

**What is only waiting.** Not the card: `cpu.present_wait` is 0.3 to 0.5 ms and own time is nearly clock
time at the calm places. The big planet numbers are: `sky_bodies` read 47 ms by the clock over the ocean
and 16 ms of its own, 1,300 against 58 at Silverdale at dusk, most likely because the main thread waits there
for its own terrain helpers, which the other builds had pushed off the cores (it does wait for them in the
code; that this is where the seconds went was not measured).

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

Nobody makes the shared pool: rayon makes its own with one thread for each of the processor's twelve the
first time it is asked, and about twenty places size their own burst from the core count.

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
encoder it was meant for (rung 2).

## What can be spread, and what it depends on

| Part of the frame | Reads | Writes | What blocks it | Smallest change |
|---|---|---|---|---|
| Finishing each pass | its own encoder | its own command list | nothing | rung 2 |
| Submitting | finished passes, in order | the queue | order | one submit for many (rung 2); a thread of its own later |
| Object uniforms (matrix, its inverse, last frame's matrix), 3,000 a frame | the list, the motion book | one block of bytes | the motion book hands out last frame's matrices in list order | look the previous ones up first, then fill the block in pieces |
| Sending an object | the mesh, the material | the pass | a `RenderPass` is one thread's | leave out what is not seen (rung 1); later the card decides (rung 5) |
| Moving the lists to the home's place | each object alone | itself | nothing | split the loop |
| Shadow casters: which light's face sees which object | the lists, the meshes | the caster lists, the arena's places | `&mut` on the arena inside the loop | gather first (side by side), place after |
| Room probes: the light lists | rooms, lights | the renderer's own lists | `&mut self` on the renderer | build the lists aside, then take them |
| `zone_view`: which plots and machines are near | the ship, the eye | its own keep list | runs inside `lists_home`, `&mut EngineState` | a function of what it reads, run ahead |
| Terrain: which patches | the eye, the patch cache | the selection | the cache is changed while it is chosen | choose for next frame on another thread |
| Terrain: building patches | read only | its own mesh | the main thread waits | take them up next frame, as near trees do |
| Stars, sky, god rays, near shade, TAA | the uniforms | their own target | order at the queue only | rung 2 |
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

- **One rayon pool, made at start-up,** used by every burst; the places that size their own burst move
  onto it one at a time.
- **Its size: the processor's threads less two** (his standing rule: "1 CPU core ... to whatever I want to
  do on my PC"), so 10 on his PC, 1 on a machine with two threads, 190 on 96 cores with 192. The main
  thread is one more, and on his PC that leaves one of the twelve. A work rig's copy is held off the
  last core by the share guard as well ([../ai/game-boots.md](../ai/game-boots.md)).
- **The main thread never waits for a busy pool:** work nobody has started when its result is needed, the
  main thread does itself. So the worst case is today's speed, on two cores or under a bark bake.
- **On 96 cores** a frame has about thirty passes to finish, so rung 2 stops gaining at a dozen helpers;
  what grows with cores is splitting lists (rung 3), terrain (rung 4) and crowds (rung 6).
- **The web build has no threads:** the same calls run in place, in the same order.
- **One switch, "Use one core only",** on the Dev page beside "Turn off all reuse", and `HUMANITY_ONE_CORE=1`
  for rigs: every shared-out piece runs in place, in order. A bug that stays with it on is not a threading
  bug.

## The rungs, in the order of what he gains

The milliseconds are for the home at noon on tonight's busy PC (34.5 ms a frame); on a quiet PC take about
half. **They are estimates**: nobody has timed how much of a pass is recording and how much is finishing, and
nobody has counted how much of the home's list is out of view. Both are measured first thing in the game.

| Rung | What it is | What he notices | Expected | How it is proved | Size and risk |
|---|---|---|---|---|---|
| **1. Draw what is in view** | the scene and glass passes leave out an object whose sphere is wholly outside the view | more frames, most when he faces a wall or the garden's edge | **3 to 5 ms** of the main thread, and the card's work on hidden shapes | a test throws thousands of moved, turned, swaying shapes at it: anything with a point in view is kept; the same picture with the switch on and off | small, one new file. Low risk: a wrong sphere would make a thing vanish at the screen's edge |
| **2. Passes finished on other cores, handed in together** | the writes and passes of a frame kept in order; helpers finish the passes while the main thread records the next; one submit for many | more frames everywhere, most outside the ring and on planets | **7 to 11 ms** | the same random list of writes and passes through the old way and the new gives the same bytes on a real wgpu device with no card (runs on GitHub); the same picture in the game | medium, two new files and one line at each submit. Medium risk: order |
| **3. Lists shared out** | object uniforms, moving the lists, shadow casters, room probe lists, `zone_view` | a little more | 3 to 5 ms | each list equal, item by item, to the one-core list | medium, one list at a time |
| **4. Terrain never waited for** | patches chosen and built ahead, taken up next frame | no stutter coming down to a planet, most when the PC is busy | 1 to 2 ms at ease, tens of ms on a busy PC | the same patches a frame later; the flight rig's worst frame | medium |
| **5. The card decides what to draw** | one buffer of objects, the card culls, a few indirect draws | homes, machines and crowds stop costing frames | what is left of the scene, 2 to 3 ms, and room for ten times as much | the picture; the shadow pass's own tests as the pattern | large; touches the big shader, so after the light and glass land |
| **6. The simulation side by side** | groups of systems, then crops and creatures split | nothing at home today; a full garden and a crowded ring keep their frames | 0.2 ms today; several ms with thousands of crops or people | one game hour, one core and all, the same save | medium |
| **7. The simulation a frame beside the drawing** | | nothing until rung 6 is not enough | the simulation's time | as rung 6 | large, and a frame of delay |

### What stays on one thread, and the best this can reach

Taking the window's image, the present, egui, the input, the order of the queue, and recording itself (until
rung 5) stay on the main thread. At home at noon, from tonight's numbers:

| After rung | Main thread | Graphics card | Frame | A second |
|---|---|---|---|---|
| today | 32 to 34 | 23.5 | 34.5 | 29 |
| 1 | about 30 | 23 or a little less | 30 | 33 |
| 2 | about 20 | 23 | 23 to 24 | **42, the card's limit** |
| 3 to 5 | 10 to 13 | 23 | 23 | 42 |

So **rungs 1 and 2 take him to what the card can do at home**, and past them the card's own work is the next
thing to cut there (the scene pass is 14 of its 23.5 ms). Rungs 3 to 5 still count where the card is quick:
the ring from outside could go from about 29 frames a second (the rig's picture taken off) to about 60, and they are what a computer with
96 cores and a bigger card would live on. On a quiet PC everything here is quicker, and which of the two
holds the frame back has to be read again there.

## The other ways, and which is the 2030 one

- **rayon or our own pool?** rayon: it is here already, is well tested, shares work out by stealing it, and
  runs in place on the web. A small pool of our own would only win a few microseconds a job. The one thing
  rayon lacks, "never wait for a busy pool", is a small slot on top of it.
- **Render bundles** (recorded once, played back): measured in this repo at 0.67 microseconds a draw against
  0.72 recorded afresh ([local-light-shadows.md](local-light-shadows.md)). Nothing to win on Direct3D
  through wgpu, and their encoder cannot leave its thread.
- **A frame graph** (passes declare what they read and write, a planner orders them): the tidy form of rung
  2, and it would also let the card run compute beside drawing. But it means describing all of our forty
  passes first. Rung 2's queue gives the threading without that, and its records of what each pass writes
  are what a graph would be built from.
- **GPU-driven drawing** (one buffer of objects, the card culls and draws them by indirect calls): **this is
  the 2030 answer** for `cpu.scene`, and it beats many cores there, because the processor's work stops
  growing with the number of objects. The repo has two rungs of it: shadow casters (1,017 draws became
  301, 39 to 43 % of the pass's processor time gone) and terrain patches. The first step toward it is rung
  1: the spheres and the view test it needs are the same ones, only moved to the card.
- **How the big engines share the frame** is the same shape as rungs 2 and 7: the renderer records
  platform-neutral commands, a thread behind it turns them into the card's, in parallel where it may
  (https://dev.epicgames.com/documentation/en-us/unreal-engine/parallel-rendering-overview-for-unreal-engine).

## Built so far

**Rung 1 (2026-12-23).** `src/renderer/in_view.rs`: the scene pass and the glass pass each ask, with the
very matrix they are about to draw with, which objects can show. A mirror, a camera screen, a portal and a
map tile so keep what THEY see. Only the draw is left out: the lists, the objects' numbers, the shadows, the
room probes and the last frame's matrices stay whole. Drawn whatever the answer: a mesh of unknown bounds,
people and animals near the eye (posed on the card), the sea, the ground, the air and the clouds, whose
vertices the shader carries away from the mesh; what the wind can move is held in a sphere as much larger as
the strongest wind can push it. Switch: Dev > Performance, "Draw what is out of view too", or
`{"draw_unseen":"1"}` in a showcase request; the line under it says how many things were sent, of how many.

**Rung 2 (2026-12-23).** `src/renderer/hand_in.rs` and `crates/humanity-core/src/cores.rs`: the renderer's
`queue` is now a `FrameQueue`, which takes the passes and the numbers written for them in the order they come.
A helper finishes each pass while the main thread records the next, and all of them go to the card in one
submit when the frame is shown. Anything that reaches for the bare queue (a picture read back, the pages, a
texture loaded) has everything given so far sent ahead of it, so a place not yet moved over keeps its exact
order; `RUST_LOG=humanity_engine::renderer::hand_in=trace` names each such place. Switch: Dev > Performance,
"Use one core only", `{"one_core":"1"}`, or `HUMANITY_ONE_CORE=1`: every pass finished and submitted in
place, as before.

**How they are proved.** Tests without a graphics card: `src/renderer/in_view_tests.rs` (60,000 moved, turned,
stretched and blown shapes before lenses, mirrors and plans: none that shows is left out),
`src/renderer/hand_in_tests.rs` (300 random frames through the old way and the new, the same bytes). In the
game, `just same-picture`: at thirteen places, one frame draws the same moment with each switch, in 48
directions, and the pictures are held against each other dot for dot
(`src/engine/same_picture.rs`). It also draws with a fault put in on purpose, which has to be found.

**Not measured yet:** what either rung saves on his PC. The table above still holds estimates.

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

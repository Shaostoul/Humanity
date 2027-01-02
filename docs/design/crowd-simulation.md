# Crowd simulation: how a mothership holds a population

**Line references (checked 2026-12-16):** every `src/lib.rs` line number above 1,233 on this page is from before `lib.rs` was split into the frame stages (`src/engine/frame_<stage>.rs`, [frame-loop.md](frame-loop.md)); it no longer points at the code. Find the function a reference names in `docs/ai/code-map.md`.

> **Operator direction, 2026-09-15.** "If we can efficiently simulate 500 (or
> whatever is a doable amount on our weak hardware) simple AI humans in one
> mothership sector that live their lives and actually do stuff throughout the
> ship visually that'd be amazing. Eventually we want a mothership that houses
> billions of simple AI crew. Once we have the base framework running right, when
> we add the LLM AI player then it'll work right."
>
> The LLM-driven AI player is explicitly BACKBURNERED in favour of this. The point
> of building the crowd framework first is that an LLM agent later becomes one more
> inhabitant in a system that already works, rather than a special case.
>
> This doc is the architecture. The measurement protocol for the first crowd test
> lives in [npc-crowd-stress.md](npc-crowd-stress.md), whose inventory table was
> corrected the same day and should be read alongside this.

**Checked against the code 2026-12-11:** the "What does not exist" list was corrected: walking on
a navigation mesh (rung 1 of [crowd-navigation.md](crowd-navigation.md), the walking half of this
design, 2026-11-13), skinned animated bodies (character animation rungs 0 and 1, 2026-11-08 and 09,
[character-animation.md](character-animation.md)) and the relay's delivery by view (ship homes
increment 4, 2026-10-04) have been built since this was written. The `src/lib.rs` line numbers
elsewhere in this document predate the frame split.

**Operator direction, 2026-12-19:** the crew do the player's work and have lives (personality,
memories, relationships), a fixed permanent crew moving between ships to be near the people they
are tied to. His words and the plan: [Crew who do the work and have lives](#crew-who-do-the-work-and-have-lives-2026-12-19),
below; it answers two of the open questions. The same evening: the Captain as the first person
anyone can follow, the whole ship populated in steps, donor names by the donor's choice and a busy
hangar feed, in [its own subsection](#following-someone-the-captains-day-the-whole-ship-donor-names-and-a-busy-hangar-2026-12-19).

**Checked against the code 2026-12-24:** the first people who are derived and not streamed exist: the
town square's, [One town's day](#one-towns-day-2026-12-24), below. Three things this page said were wrong or are
now out of date. The seed and the timetable need not be sent either: they are a file every computer has. The
crew's chore timer is counted down in `tick_chore_agent` (`src/relay/handlers/game_state.rs`), no longer at
line 1161. And a derived crowd cannot use the walkers' steering, which holds where everybody was a step ago: each
person's whole visit is planned at once instead.

## The trap to avoid

"Simulate 500 agents" is a dead end at 501. Anything that ticks every inhabitant
every frame, or streams every inhabitant's position to every client, has a hard
ceiling set by whichever bill saturates first, and no amount of optimisation moves
a ceiling that is structural.

The operator arrived at the escape independently on 2026-07-01, before seeing the
research that reached the same place (recorded in
[mothership-superstructure.md](mothership-superstructure.md) "Open questions"):

> "We don't literally have to render everything and do physics for everything,
> most things are just simple calculations like going to x to spend x time then go
> to do this for x time, at any given time everything is being done by a certain
> percentage of people."

That is the whole architecture. Written out, it is three tiers.

## The three tiers

| Tier | Scope | Count | Cost model | What it answers |
|---|---|---|---|---|
| 1. Aggregate | whole ship | unbounded (billions) | O(zones), arithmetic only | Do the ship's numbers close? |
| 2. Roster | loaded sector | thousands | O(1) per query, evaluated lazily | Who is this person, and where are they right now? |
| 3. Embodied | what you can see | hundreds | O(visible) per frame | What is walking past me? |

**Tier 1 (aggregate).** A `population: u64` per zone plus shift fractions, feeding
per-capita demand into the resource model. This is the layer that makes "ten
billion" an honest number rather than a rendering fantasy: it costs the same
whether the zone holds 500 people or 500 million, because the cost scales with
zone count, not headcount. It reuses the aggregation pattern the utility trio's
`PowerCircuit` / `PlumbingCircuit` islands already implement one tier down.

**Tier 2 (roster).** Individual identities for the loaded sector: name, role, home
room, work room, shift. The critical property is that a roster member's state is
**derived, not stored**. `where_is(agent_id, t)` is a pure function of the agent's
id, the timetable, and the clock. Nothing ticks. Nobody integrates. Ask where
someone is at any time, past or future, and get an answer in constant time.

This is the layer that makes a crowd feel like people rather than traffic. The
person you bump into has a name, a job, and a bunk in a sector you will never
visit, because all of that is computable from their id and a seed.

**Tier 3 (embodied).** Roster members inside the player's volume get promoted to
real ECS entities with a transform, collision, animation and a draw call. They are
demoted when the player leaves. Promotion state comes from `where_is()`, so there
is no "the world froze while you were away" artefact: the schedule never stopped,
because the schedule was never running.

**The property that matters:** per-frame cost scales with what is VISIBLE, not
with population. A billion-inhabitant ship costs the same per frame as a
500-inhabitant one. 500 is not a limit, it is just how many happen to be promoted.

## The consequence for networking: derive, do not stream

Today crew NPCs are simulated on the relay and broadcast to every client (see the
bills below). At 500 that is a firehose, and it is the single hardest bill to pay.

If tier 2 is a pure function, the relay does not send positions at all. It sends
the **seed and the timetable**, once. Every client computes the identical crowd
from the identical inputs. Only DEVIATIONS need syncing: an NPC a player talked
to, one that got interrupted, one that a player's action displaced.

The network cost of an ambient crowd becomes approximately zero, which is the only
way 500 inhabitants work over a modest VPS. This is not an optimisation to add
later; it is the reason to shape tier 2 as a function in the first place.

**This is also the thing that blocks reuse of the current chore system.** Today a
chore is a running timer: the relay holds `remaining` in a JSON value and does
`remaining -= dt` every tick (`src/relay/handlers/game_state.rs:1161`). That is
stateful integration and it cannot be derived. Converting chores from
"timer counting down" to "timetable entry with a start and an end" is the central
refactor of this arc, and everything else follows from it.

## Players are just embodied agents

A player is an inhabitant whose brain happens to be a human. If tier 3 is built
properly, the dozen co-op players the operator wants are twelve more tier-3
entities in the same pipeline: the same interest management, the same instanced
draw, the same interpolation.

This is why the crowd arc and the co-op arc are one arc and not two. Every piece
of interest management built for 500 NPCs is what a dozen players also need, and
the reverse.

## What exists today

Verified against code 2026-09-15. Good news first, because there is more of it
than the docs suggest.

- **The "live their lives" loop already works.** Crew pick a chore, walk to the
  room, dwell, pick the next one. `data/npc/crew.ron` (who they are) and
  `data/npc/chores.ron` (what they do, 14 chores across 6 roles) are already
  data-driven and infinite-of-x compliant since v0.937. The chore label is
  already synced and already shows as "Botanist Yara: Inspecting the hydroponic
  racks".
- **Appearance variety is already modelled.** The `Appearance` component
  (`crates/humanity-core/src/ecs/components.rs:749`) carries body type, height scale, skin tone, hair
  style and colour, eye colour, and there is a 14-row cosmetics catalogue with
  per-slot colours. Hash an agent id into that and 500 people look like 500
  people, using the same component the player uses rather than a fork.
- **A proven instanced draw path already ships.** Grass is a genuine single
  instanced draw (`src/renderer/mod.rs:4658`, `0..self.grass_n`) on the same
  pipeline the classic loop uses, with a 48-byte per-instance record
  (`src/renderer/mesh.rs:110-118`) and a growable buffer that rebuilds every
  frame. Terrain additionally runs real multi-draw-indirect
  (`src/renderer/patch_arena.rs:144`, submitted at `mod.rs:4611`) with a
  per-draw fallback, because the feature is requested as an intersection with
  adapter support and can never fail a boot.

  **Precise correction to the record:** `mothership-superstructure.md:129` says
  "the renderer's instancing path is confirmed dead code." That is still true of
  `Renderer::render_instanced` (`src/renderer/mod.rs:5266`), which has zero
  callers and is unusable anyway since it clears the surface and owns a whole
  frame. It is NOT true of the engine: v0.1091 shipped the live grass path
  above. The conclusion that doc draws (aggregate population) stands; only its
  renderer premise is stale.

  **Gotcha for whoever implements this:** `src/renderer/mesh.rs:731-751` pins the
  48-byte stride with a test that also asserts `PatchInstance`
  (`patch_arena.rs:125`) is the same size, because both write the same slot. Grow
  the record for NPC data and you must update the patch arena in the same commit,
  or every batched terrain patch after the first renders at another patch's
  anchor. An upright crowd probably does not need to grow it: position, local up,
  drawn height, yaw and a packed 8:8:8 colour are already in there, and yaw plus
  up is a sufficient orientation for a walking human.
- **A shared clock exists.** `GameTime` accumulates `elapsed_seconds` as f64.
  (Caveat: it accumulates by `+= dt`, which drifts between clients. A derived
  crowd needs the relay authoritative on the clock, or a tick count rather than a
  float accumulator.)
- **Private worlds are already possible.** Host-a-node runs a full relay from
  inside the app (`src/gui/pages/host_node.rs`); the isolation unit for "a world
  for my dozen friends" is the relay process, not a world id.

## What does not exist

Also verified (2026-09-15). These are the real work, and none of them are hinted at by the
"crew NPCs work" surface.

- **Pathfinding: built for the dev crowd, not yet for the crew.** Both
  `crates/humanity-systems/src/ai/flow_field.rs` (removed) and `crates/humanity-systems/src/ai/behavior.rs` (removed)
  were 26-line dead stubs with zero call sites and non-existent data files (both removed
  2026-11-29, [kiss-pass.md](kiss-pass.md)). Since 2026-11-13 a navigation mesh, A* with the
  funnel and ORCA avoidance live in `crates/humanity-ship/src/crowd_nav/`, and the dev crowd
  (`src/engine/crowd_walk.rs`, the `crowd` IPC verb) walks on it through doors and round furniture.
  The relay's crew still walk in straight lines to their chores, which `data/npc/chores.ron`
  documents as an accepted first-step limitation; putting them on the mesh is crowd navigation
  rung 4. At 6 crew it reads as a quirk. At 500 it is the whole scene.
- **Character animation: built.** `src/engine/animation.rs` draws every humanoid (the player in
  third person, other players, the crew, the dev crowd) as one skinned, animated body from
  `data/characters/`, with a locomotion state machine. It replaced the two-primitive body-and-head
  markers this line described.
- **No spawn path to 500.** The crew are a roster, one member per row of `data/npc/crew.ron`
  (six rows today), each at the room it names as its post; there is still no knob to spawn
  hundreds of them. The `crowd` verb's stand-ins are client-side measuring figures, not crew.
- **Interest management: built at the relay.** Since 2026-10-04 a mover's news, crew updates
  included, goes only to the players who have it in view (`src/relay/crowd/beat.rs`,
  `in_view_m` in `data/ship/shared_world.ron`), not to every socket.

## The frame budget, measured 2026-09-15

There was no interior vantage cost capture on disk (all 577 were cloud and
altitude ladders), so one was taken: `home-clock-noon` / `home-clock-night`,
v0.1312.2, 2560x1387, real GPU timestamp queries, operator's live graphics
settings mirrored, panics 0. Capture in `.probe-rig/sweeps/20260915-202858/`.

| GPU pass | ms | | CPU stage | ms |
|---|---:|---|---|---:|
| `gpu.scene` | **12.619** | | `cpu.scene` | 1.474 |
| `gpu.transparent` | 5.072 | | `cpu.celestial` | 0.820 |
| `gpu.stars` | 0.967 | | `cpu.system.ai` | **0.017** |
| everything else | 0.18 | | everything else | 1.08 |
| **GPU TOTAL** | **18.84** | | **CPU TOTAL** | **3.39** |

**Read this carefully, because it reframes the whole question.** That is the
interior deck with the SIX crew that ship today. It is already over a 16.6 ms
budget before a single extra inhabitant exists. The blocker at 60 fps is not the
crowd; it is 17.7 ms of unattributed `gpu.scene` plus `gpu.transparent`.

30 fps is the honest target, and that is this project's own bar rather than a
lowered one: 48 of 343 vantages carry a `perf_floor_fps`, the range is 5 to 30,
and not one of them is 60. At 30 fps there is roughly 14.5 ms of GPU and 30 ms of
CPU headroom to spend on a crowd.

Two caveats stated plainly. The rig runs backgrounded at a 30 fps cap, so the GPU
may be downclocking and 18.84 ms should be read as an upper bound on true busy
time; relative pass ranking is unaffected. And `home-clock-noon` is the homestead,
not a mothership sector, because no interior sector exists to measure yet.

### What 500 costs, against that budget

Per-draw cost is anchored on this repo's own measurement, from the terrain
batching work (`patch_arena.rs:16-21`): 2,049 draws at 15.8 ms versus 8,718 at
25.8 ms in the same scene, which is **1.50 us per bare `draw_indexed`**.

| Item | Today | One instanced draw | Basis |
|---|---|---|---|
| Draw submission | 1,000 draws, **3.0-6.0 ms** | 1 draw, **~0.02 ms** | est. on measured 1.50 us |
| Object uniforms | 1,000 `Mat4::inverse`, 256 KB staging | one 24 KB write | estimated |
| Crowd raster | 174k tris, 1-3 ms | same | estimated |
| AI tick | **2.5-11 ms** (O(n squared)) | 0.2-0.5 ms with a grid | est.; measured 0.017 ms at n=6 |
| Animation | **0, does not exist** | +0.2-0.5 ms + bone buffer | no system to measure |
| Nameplates | 0.4-1.0 ms | same, reorder two tests | estimated |

The measured 0.017 ms AI tick at six NPCs is exactly the kind of number that
must not be extrapolated: at n=6 the quadratic term is invisible.

**Threading will not save the AI tick, and the repo already proved it.**
`particles.rs:25-28` records that rayon across six cores bought only 1.25x on this
CPU, and `particles.rs:214-223` sets `PAR_THRESHOLD = 50_000` because at 10k the
parallel path measured SLOWER than serial (0.319 ms versus 0.168 ms): fork/join
costs more than a working set that already fits in cache. 500 agents is two orders
of magnitude below that. Fix the algorithm with a spatial grid and stop allocating
a `String` per decision; keep it on one core.

## The bills, structural

Each of these is a structural ceiling, not a constant factor, and each is ranked
by what breaks first rather than by how bad it sounds.

1. **The join handshake breaks around 200 crew.** `game_welcome` sends every
   entity's full components JSON including `dialog[]` and `greetings[]` at roughly
   640 bytes each, against a 128 KB WebSocket message cap
   (`src/relay/mod.rs:1217`). This one bites before any rendering cost does.
2. **Broadcast overrun disconnected clients.** 500 travelling NPCs produce 500
   messages per half-second window into a 256-slot channel. **Fixed 2026-09-15**
   (post.rs): a lagged socket now skips to the present instead of
   being torn down. Before the fix, falling behind evicted the user from the game
   world and chat alike.
3. **Client receive is O(messages x NPCs).** Each NPC update does a full linear
   ECS scan to find its entity (`src/net/sync.rs:300-318`), with no id index. At
   500 that is roughly 250,000 comparisons per broadcast window.
4. **1000 unbatched draw calls per frame.** Each NPC pushes two `RenderObject`s
   (body + head) with no frustum or distance test on the push side
   (`src/lib.rs:8851`), each drawn as `draw_indexed(.., 0..1)`
   (`src/renderer/mod.rs:4579`). The object cap is 16384 so the cap is not the
   wall; draw submission cost is, on a renderer that already spent an arc getting
   4x on exactly that.
5. **1000 string allocations per frame** rebuilding nameplate labels
   (`src/lib.rs:18361-18377`), before any distance test runs.
6. **Relay tick does JSON tree-walks under one global write lock**
   (`game_state.rs:1037-1167`): roughly 10k JSON walks and 20k string allocations
   per second at 500 NPCs, serialised behind a lock the 20 Hz sim also wants.
7. **`AISystem` is O(n-squared)** with multiple all-pairs loops and no spatial
   index (`crates/humanity-systems/src/ai/mod.rs:400-491`). **Not on the crew path today** (crew
   lack `Health` so they fail its query), but it becomes the bill the moment
   crowd NPCs get `AIBehavior`. Do not put them on it without a spatial index.
8. **Every player spawns at the identical point** `[0.0, 1.0, 0.0]`
   (`msg_handlers.rs:3246`), so a dozen joiners stack inside each other.
9. **Relay and client do not share a world.** The relay simulates a multi-deck
   ship; the client renders the flat homestead. Remote Y is clamped to a constant
   to stop crew floating in the sky (`src/net/sync.rs:33`). Co-presence today is
   floating XZ avatars over private unshared worlds. A crowd cannot be placed
   correctly until this is resolved, and it is upstream of everything else here.

## Build order

Each rung is separately shippable and separately measurable. The order is chosen
so that every rung's cost is observable before the next rung depends on it.

0. **Reconcile the two worlds** (bill 9). Until relay and client agree on what the
   world IS, crowd placement is undefined. Nothing below is meaningful first.
0.5. **Attribute the interior frame.** 17.7 of the measured 18.84 ms is
   unexplained, and it is unrelated to NPCs. One rig run settles the biggest
   question: capture `home-clock-noon` at a quarter of the pixel count. If
   `gpu.scene` falls about 4x it is fill-bound (and the fix is a depth prepass or
   front-to-back sorting, neither of which exists: the loop at `mod.rs:2808-2840`
   does no sorting and there is no prepass); if it barely moves it is vertex or
   state bound. Noon and night measured 12.619 and 12.626, identical to 0.06%,
   which already argues the cost is lighting-invariant. Do this before optimising
   anything interior, crowd included.
1. **The `npcs:N` spawn knob plus `[npc-diag]` counters**, local-only, copying the
   `lights:N` pattern. Counters before content, so even the first wander rung is
   measured. This is the protocol already specified in npc-crowd-stress.md.
2. **Instanced crowd rendering.** One draw call for bodies, one for heads, with
   per-instance colour and height from `Appearance`. This simultaneously fixes
   bill 4 and delivers visual variety, since per-instance data is exactly what
   both need. The grass path is the template.
3. **The timetable refactor.** Chores stop being countdown timers and become
   schedule entries; `where_is(agent, t)` becomes a pure function. This is the
   keystone: it unlocks tier 2, kills the network bill, and makes promotion and
   demotion trivial. Do not attempt tiers before this. (*Begun 2026-12-24* with a town square's people,
   who were never on the relay: [One town's day](#one-towns-day-2026-12-24). The six crew follow at its rung 4.)
4. **Promotion and demotion** on a volume boundary, with interest management. Now
   bills 1, 3 and 6 stop scaling with population at all.
5. **Navigation.** A real flow field or navmesh per deck, replacing both dead
   stubs. Crowds that walk through walls read as broken no matter how many there
   are, and flow fields are the correct technique precisely because their cost is
   per-cell, not per-agent.
6. **Animation.** A skinned pipeline with a walk, an idle, and a work cycle, and
   an impostor rung for distance. The whole animation plan (the body, the solvers, the
   near, middle and far tiers, what crosses the network) is
   [character-animation.md](character-animation.md) (2026-11-08); this rung is its rung 4. Last because it is the largest content-pipeline
   investment and every rung above is visible without it. Note that skinning and
   instancing only coexist if poses ride a bone-matrix storage buffer; storage
   buffers are available (`wgpu::Limits::default()`) but per the v0.782 incident
   that must be proven by a real boot, not by a passing test.

   The impostor rung has a head start and a gap. `crates/humanity-core/src/lod_registry.rs` already
   parses `data/lod/categories.ron`, which has `animal_small` and `animal_large`
   rows, and `src/renderer/billboard_bake.rs` already bakes side-on sprites into
   an atlas for trees. But **every row in that file has `billboard_m: 0.0`** and
   the only consumer anywhere is the `tree` row, so no card or billboard stage
   exists for creatures at all. A humanoid impostor is the existing baker aimed at
   a different mesh. Convenient coincidence: past roughly 40 m an impostor is
   indistinguishable from a 348-triangle box-and-sphere, and 40 m is already where
   `CREW_NAME_DIST` retires the nameplate, so the two culls agree for free.

## The scaling ladder

| Visible | What it needs | Verdict |
|---|---|---|
| **500**, one sector | instanced draw + spatial-grid AI + a net HashMap | comfortable at 30 fps; blocked at 60 by the unattributed 17.7 ms, not by NPCs |
| ~5,000 | + humanoid impostors + frustum and distance culling + tick budgeting | reachable, still 1-2 draws |
| ~50,000 | + GPU culling writing `IndirectArgs` (the engine already has this shape) + GPU animation | reachable on the 4070, not on the platform floor |
| billions | tier 1 aggregate | never a rendering problem |

Two things bite before the draw does. **Simulation caps around 8,000 agents on one
core** even after the O(n squared) is fixed, at roughly 2 us per agent in a 16.6 ms
budget, and threading cannot buy past that until ~50k (above). And **the CPU work
that FEEDS the instance buffer** is the real trap: the grass draw scales
beautifully while the grass HARVEST that fills it measures 16-31 ms
(`crates/humanity-terrain/src/grass.rs:702`), runs inline on the frame thread every 4 m of camera
movement, and produces "one doubled frame every few seconds of walking". The
documented fix (time-slice it) is unbuilt. A crowd harvest must not repeat that.

Everything in the first two rungs helps WEAK hardware most, which matters given
the platform floor: the current cost is CPU submission (a low-clock CPU pays
1.50 us per draw harder) and unmanaged overdraw (a small GPU pays fill harder).
Collapsing 1,000 draws into 1 is a pure win on integrated graphics. Only the GPU
culling rung is 4070-specific.

## Crew who do the work and have lives (2026-12-19)

The operator, after the steel ship was chosen as the first ship
([mothership-master-plan.md](mothership-master-plan.md), section 1.14):

> "Okay, cool, great start. Steel makes the most sense. Easier to start prototyping the automated build process with NPCs mimicking player behavior by harvesting materials, launching their mining drone, doing maintenance, etc. What the player has to do is what the other crew member NPCs have to do. We could even add personality traits, NPC memories, and more. Permanent crew are pretty much at a fixed number but, the populations can shift around to different ships based on relationships they form with other crew. Spouses, siblings, children, friends, etc."

**What his words settle:**
- **Two of the open questions below.** How much does an inhabitant matter? They do the ship's real
  work, the same work the player does. Do inhabitants persist? Yes: their memories and relationships
  are kept, and because the permanent crew is a fixed number, what is kept has a ceiling.
- **The-mothership.md's rule becomes the method.** A real crew member performs the loop the player
  performs, through the same systems ([the-mothership.md](the-mothership.md), "Crew, and why they
  come later"), and the crew are how the automated build is prototyped: every loop a player can play
  is exercised by every crew member who does it, on every ship, all day.
- **The first population is the steel ship's:** 32,010 homes in two rings (the master plan's 1.14).
  That is tier 2's scale ("thousands") for the whole ship, so every crew member aboard can be a
  named person with a home, a job and a history, with tier 1 kept for whatever lies beyond.

**The plan** (Proposal, this document's; nothing below is built):

- **One set of actions.** An activity's actions ([activities.md](activities.md)) are the same for a
  player and a crew member: a crew member harvests with the harvest action, launches the home's
  drone with the same commission and services a machine with the same repair, through the same
  checks of reach and range the AI Perception API already makes for AI agents (FEATURES.md, "AI
  Perception API"). No action exists only for crew. Off screen the same activity resolves as its
  outcome when its timetable slot ends (derive, do not stream, above), into the same stores and
  ledgers a player's work goes to, so a crew member's day costs nothing until someone looks.
- **The build is crew work, at the right scale.** The yard's ring a leg is the sum of the crew's
  work and the players'. A home's drone carries 85 kg ([drone-mining.md](drone-mining.md)), so one
  more steel ring (348 Mt, the master plan's 1.14) would be about 4.1 billion personal drone trips,
  334 a day for each of the 32,010 crew (derived). So the ring needs industrial haulers and the
  yard's own machines, and the crew's share of the build is crewing, loading and maintaining them:
  personal drones feed homes, the yard's haulers feed rings.
- **A crew member** (data, an extension of today's `data/npc/crew.ron`, its `post`, `skills` and
  `persona` kept):
  - *who:* a name, a home plot, a ship, a post, born on a date of the game's calendar;
  - *personality:* five numbers from 0 to 1, the "Big Five" of personality psychology (openness,
    conscientiousness, extraversion, agreeableness, neuroticism; Goldberg 1993, "The structure of
    phenotypic personality traits", *American Psychologist* 48(1)). They weigh which activity a
    crew member picks for a free slot and colour their written lines; generated from the seed for
    the roster, set by hand for a named character;
  - *memories:* a list of events (who, what, where, when, and how much it mattered), written only
    when something happens that the derived routine does not cover: a player talked to them or
    helped them, a relationship changed, a disaster, a death and respawn. Recalled by importance
    and recency, the method of Park and others 2023 ("Generative Agents", UIST '23) without its
    language model, and capped (64 events): the least important old ones go first;
  - *relationships:* edges to other people, crew or a player's character. Kin (spouse, parent,
    child, sibling) are set by events; chosen ties (friend, colleague, rival) carry an affinity
    that grows with time spent at the same activity or place and with good dealings, and fades
    without them. Neighbours and workmates become friends most often, as they do in life
    (Festinger, Schachter and Back 1950, *Social Pressures in Informal Groups*, the Westgate
    housing study). At most about 150 ties a person (Dunbar 1992, *Journal of Human Evolution*
    22(6), the group size people keep track of).
- **Households and moving.** Every adult keeps their own plot (one person, one plot, one lift,
  [home-grid.md](home-grid.md)); families take neighbouring plots, and a child lives with a parent
  until grown. A household weighs its ties on each ship (the affinity of everyone it is tied to who
  lives there, kin counting most) against the cost of moving, and moves when another ship pulls
  harder and has a free home, at a time the ships are near each other. The fleet's permanent crew
  is fixed; each ship's share of it drifts. Until a second ship exists, moves are between the
  steel ship's neighbourhoods and rings.
- **Safe by default.** A crew member's memory of a player's character is an in-game fact (which
  character, what happened in the world), never chat text or anything about the person playing;
  it lives with the world (the save, or a server's world) and goes when the character is deleted.
  A tie between a crew member and a character is world state, not a social link between two people,
  so the removed tables stay removed; a link between two people still uses the certificate pattern.
- **AI optional.** Everything above works with no model installed: traits and memories pick the
  written lines. A model a person chose may read them for "Say anything"
  ([embeddable-ai.md](embeddable-ai.md)); it is never needed.
- **Budgets.**
  - Per frame: only the crew in view (tier 3), as above.
  - Routine: derived, so free. Social life (affinity growing and fading, kin events, moves) is
    settled once a game day as a batch spread across the day on a frame budget, never in one
    frame: at most about 2.4 million ties on the steel ship (32,010 people, 150 ties each, each tie
    shared by two), far fewer in practice.
  - Storage: about 4.6 KB a person at the caps (memories 2 KB, ties 2.4 KB, the rest under 0.2 KB),
    about 150 MB for the whole steel ship if everyone reached them, which almost nobody does.
  - Network: the seed and the timetable once; memories, ties and moves as deviations, at a low
    rate; never positions for crew out of view.

**Rungs** (each checked working before the next; they sit on the build order above, and the first
needs the steel ship the generator is building, the master plan's 1.14):
- A. **One crew member does the player's work:** on the steel ship, harvests their plot, launches
  their drone and services a machine through the player's own actions, watched in a rig.
- B. **A day as a timetable** (build order rung 3): their slots derived; off screen each slot
  resolves to its outcome in the same stores.
- C. **Personality:** the five numbers in crew data, weighing free-slot choices, said in words on
  the talk card.
- D. **Memories:** the event list, written by the events named above; the talk card's lines draw
  on the most important.
- E. **Relationships and households:** ties, affinity from shared time, kin events, families on
  neighbouring plots.
- F. **The whole steel ship:** the permanent crew as a roster of named people, their work summed
  into the yard's build.
- G. **Moving between ships,** once a second ship exists.

**For the operator:** how many permanent crew the steel ship holds, how children square with a
fixed number, and whether crew respawn as players do are the master plan's question 35.

### Following someone: the Captain's day, the whole ship, donor names and a busy hangar (2026-12-19)

The operator, the same evening:

> "Could we have an NPC living out its life in the game world be the demo character that people can follow and see how things change. Then we could work on the map for looking for people/places/things on the mother ship. Like a GPS or whatever we'd call it. We could have NPCs named after donors? Have them populate the whole ship? Like we could have the captain of the ship be followed around doing his captainly duties. For a CCTV feed we could showcase a busy hangar with ships coming and going all the time. I feel like we're close to having hangars in procedural ship gen. Wish the motherships were fully generating already! Maybe in a few days."

(Proposal, this document's; nothing below is built. Each figure says whether it is derived here,
measured or estimated.)

**In short.** The first person anyone can follow is the Captain: one crew member living a whole day
on the steel ship, at home, on his plot, at work, at the mess hall, then asleep. In the app you
follow him with a camera. On the website, where nobody plays, you see where he is, what he is doing
and his home changing, from his day sent once and his changes sent at a low rate. The crew then grow
from him to the whole ship in steps; a donor may choose to give a crew member their name; and a
camera at a hangar's way out shows the crew's craft coming and going on their real timetable.

#### 1. The demo character: the Captain's day, followed

- **Who.** The Captain (section 2 says why him first). He is the Captain who speaks once over the
  gantry in the intro ([game-setting-and-intro.md](game-setting-and-intro.md) 10.3,
  [intro-departure.md](intro-departure.md) 3.4), so the voice a new volunteer hears is a person
  they can later find aboard. He is called Captain until a name is chosen (decided 2026-12-20:
  "Not sure yet. We'll just call him Captain for now."). He is a crew member like any other: one
  person, one plot, one lift ([home-grid.md](home-grid.md)), on the default start, the homestead,
  so his home is a player's home.
- **His day** is a timetable, a list of slots in his crew row (planned): each slot a start, an end,
  a place and an activity, from waking to sleep (crew rung B's shape, above). His work slots are
  section 2's duties; the rest are the player's own day: wash, eat, tend the plot, eat with the
  crew, rest.
- **Watching things change.** What his day changes is real and stays: his garden grows and he
  harvests it into his stores, his pantry empties at meals and fills from the harvest, the ship's
  numbers he reads move with everyone's work. Each change is the outcome of one of his slots,
  written when the slot ends into the same stores a player's work goes to (derive, do not stream,
  above).
- **In the app: Follow** (planned). A Follow button on a person, in Find's results and on the talk
  card, turns the camera to a third-person view behind them; Back to me returns it. The followed
  person's walk is derived on your computer from his timetable over the same navigation mesh the
  relay uses, so following him sends nothing for his walking. What the relay adds: it sends you the
  players near the person you follow (its interest round the followed position, `in_view_m` in
  `data/ship/shared_world.ron`, 250 m, instead of round your body), at the rate it sends players
  today.
- **Safe by default.** Following shows nothing that standing there would not, and nobody is watched
  unknowingly: a followed person carries a small "watched by N" mark that the players near them
  see, and a player who hides their presence (Settings > Privacy, the hide-presence choice) is drawn
  as an unnamed figure in a follow view. The website never names a player: a meeting with a
  player's character reads "met a volunteer".
- **On the website.** The web has no renderer of the ship
  ([maps-zoom-to-anything.md](maps-zoom-to-anything.md), increment 3), so it shows his state, not
  his picture:
  - his day: today's timetable, fetched once a game day. The page works out "now" from the clock,
    so its line ("The Captain is holding the morning meeting in the Commons") changes with no
    traffic;
  - where he is: his dot on the web's ship plan, worked out the same way, once that plan is of the
    steel ship;
  - his home: the Avatar page's columns (below), refreshed when a slot's outcome changes them;
  - one small request a minute asking whether anything changed, answered "not modified" almost
    every time, for the deviations: a player talked to him, a slot was cut short, an event.
- **The web Avatar page's example home becomes his live home** (decided 2026-12-20: "Yes, let's have
  it be the Captain."). It is right for two reasons
  and on one condition:
  - the example exists to show what Play holds ("We can do an example version on the web since
    people can't really play through the web", in `scripts/gen-game-example.js`'s header, and
    [top-menu-and-game-pages.md](top-menu-and-game-pages.md));
    a home somebody lives in shows that better, and it changes, which is what he asked to see;
  - the Captain lives on the default start, so his first day is today's example.
    `data/game_example.json` stays, as his day 1 and as the test fixture (a test that the relay's
    day-1 state equals what `scripts/gen-game-example.js` writes), and it is what the page shows
    from a server that runs no Captain;
  - the condition is **one shape.** The relay serves his state in the example's JSON shape
    (`layout`, `start`, `vitals`, `pack`, `home`, `storage`, `garden` and the rest), so
    `web/pages/avatar-app.js` keeps one code path, and the Quests column shows his day's slots where
    the opening quest stands. The banner says whose home it is and which day, and keeps "Get the
    desktop app".
- **Budgets** (the compute and bandwidth rule):
  - per frame in the app: one more tier-3 person, and the people near him while he is followed.
    The follow camera is the third-person camera aimed at someone else, no extra pass;
  - on the relay, per tick: nothing for his routine. Each slot's outcome is written when it ends,
    from a queue of slot ends ordered by time: about 16 a day for him, a few microseconds each
    (estimated), against the relay's 20 Hz tick (`src/relay/handlers/game_state.rs`);
  - network in the app: his day once, about 1.3 KB of JSON for 16 slots (estimated), then only
    deviations, each about the size of today's crew update (225 bytes, measured on a sample
    `game_npc_update`). Today a walking crew member sends every player in view one of those every
    0.5 s (`NPC_POSITION_BROADCAST_INTERVAL`), about 450 bytes a second; derived, nothing;
  - network on the website: his day once (about 0.5 KB compressed, estimated); his home once (the
    example measures 18.6 KB as compact JSON and 5.3 KB compressed, 3.1 KB of it the storage); then
    about 200 bytes a minute while the page is open, and a changed section when a slot changes
    one. A thousand open pages cost the relay about 3 KB a second (derived);
  - reuse: the home the relay serves is rebuilt when one of his slots ends, and obeys the one off
    switch (`HUMANITY_NO_REUSE=1`), under which it is built for every request.

#### 2. The Captain first, and his duties

- **Why him first:** one working before many. His day is mostly walking and talking, the cheapest
  actions to make work; he meets every officer, so each officer joins as someone the Captain
  already meets; and he is the person the operator named.
- **A captain on a long cruise** fights nothing and steers little: the helm "mostly flies itself"
  (Helm Officer Vex's line in `data/npc/crew.ron`). His duties are keeping the ship and its people
  well, and each is made of actions a player has (the crew rule above: no action exists only for
  crew):

| Duty | Where | Whom he meets | The player's actions it uses |
|---|---|---|---|
| His own home first | his plot | his neighbours | wash, eat, tend and harvest the garden |
| The morning meeting | the Commons | the officers: Helm Officer Vex (the helm and the notices), Dr. Kel (the clinic), Chief Tan (the engineering), Botanist Yara (the farms) | walk; talk, the talk card's action (between crew it resolves as an outcome, and shows as a conversation when watched) |
| The ship's numbers | a screen in the Commons | | look at a screen showing the Fleet ledger and Your home's ship section, the pages a player opens ([in-world-screens.md](in-world-screens.md)) |
| Rounds | the streets, the underside, the air plant, the hangar deck | the crew on duty there, CB-7 among them | walk, ride the lift, inspect a machine (its card), service it (maintenance and repair, partial in [activities.md](activities.md): until wear exists a service changes no number) |
| Meals with the crew | the mess hall | whoever sits with him, Crewmate Nia among them | eat at the mess hall |
| Welcoming arrivals | the hangar deck now; Arrivals on the disc once it is built (the master plan's 3.22.5 and 1.18) | new volunteers | talk |
| The build | the yard on the disc, once built | the yard's hauler crews | walk, look, read the yard's ledger |
| Evening and sleep | his home | | eat, rest (`provides: "rest"`) |

- **What waits for the player:** setting the ship's course, giving others orders or their duty rota,
  and calling a ship-wide vote in the game are actions no player has yet (player roles such as
  captain are deferred, [the-mothership.md](the-mothership.md)). The Captain takes them up only
  once a player can, so his day never shows a power the game keeps from the player.
- His five personality numbers and his persona are written by hand, as a named character's are
  (crew rung C).

#### 3. From one to the whole ship

Each step is checked working before the next. The steel ship's floor gives 2,248 m2 a home, so a
250 m view takes in about 87 homes' plots (derived), most of their people indoors or at work: the
people in view stay under the 500 the scaling ladder above calls comfortable at every step.

| Step | People | What it adds | Per frame (app) | Relay: slot ends (16 a person a day, estimated) | Network |
|---|---|---|---|---|---|
| 1. The Captain | 1 | his day, Follow, the website's live home | 1 tier-3 person | 16 a day | his day once; deviations |
| 2. The officers | 7 | today's six crew move to the steel ship with homes and days; his meetings have partners | up to 7 | 112 a day | days once; deviations |
| 3. One hall's neighbourhood | about 470 | the homes over one hangar hall (16,005 homes a ring over 35 row pairs), a roster from the seed, each doing crew rung A's work at home; the hangar feed's traffic | the people in view | about 7,500 a day | the seed and the rules once; deviations |
| 4. One ring | about 15,350 | the ring's roster (its homes less a tenth kept free) | the people in view | about 250,000 a day, 3 a second | the same |
| 5. The whole ship | about 30,700 | question 35's recommendation (one adult a home less a tenth), crew rung F | the people in view | about 490,000 a day, under 6 a second, about 0.3 a tick: microseconds a tick (estimated) | the same |

- **What must come first** (the build order above): the timetable refactor (build order rung 3),
  which every step needs; the crew on the navigation mesh (crowd navigation rung 4), before step 1,
  since he walks; bill 1 (the join message sends every crew member and breaks near 200), fixed by
  sending the seed and the timetable rules instead, before step 3.
- **Storage** at the caps (4.6 KB a person, above) is about 140 MB at step 5 if everyone reached
  them, which almost nobody does.
- At every step the people of other ships are tier 1: numbers, never people.

#### 4. Donor names: the donor's choice, and only a name

Today a donor is a member an admin of a server marks with `/donor`
(`src/relay/handlers/role_commands.rs`), a role with the Verified powers
([chat-access.md](chat-access.md)). [funding.md](funding.md) already says no donor's name is shown
unless they opt in.

- **Opt-in, by the donor, never the default.** A member holding the donor role on a server sees one
  choice, "Name a crew member after me", off until they turn it on. Nobody else can turn it on, an
  admin included, and the app never asks twice.
- **Where it lives:** in both apps, under Settings > Privacy (`src/gui/pages/privacy.rs`,
  `web/pages/settings-privacy.js`), for that server, since the crew belong to that server's world.
  The Donate page links to it in one line, so there is one control. It is kept with the member's
  other choices on that server (planned) and erased with the account.
- **Revocable at once.** Turning it off renames the crew member that day to a name from the seed.
  Their life goes on under their own id, so no one's memories keep the donor's name. Losing the
  donor role or erasing the account does the same.
- **A name is the only thing used:** the name they already use on that server, which its name rules
  have checked. The crew member's face, body, personality, voice, job and life come from the seed
  like anyone's: no likeness, no real face, no photo, nothing from the donor's profile. The choice
  says so in plain words, and says that the crew member can be found with Find and that things
  happen to them as to anyone.
- **Which crew member:** a free adult roster slot, given at random. The Captain and the officers keep
  the names written for them.
- **Needs** a roster: step 3.

#### 5. The busy hangar feed

- **What exists.** In-world screens rung 3 shows the world from a placed camera post on any screen
  (`camera:<post>`, [in-world-screens.md](in-world-screens.md)), rendered at 640 x 360 for about a
  quarter of a full view's cost: the screens den measured 17 ms at 1280 x 720 (2026-09-18), so
  about 4 ms of GPU while the feed's screen is in view (estimated). Ship-gen's hangars landed today
  (`642f281e2`): a 55 m hall under each round path, 37 a ring on the steel ship.
- **What a camera inside one hall sees.** The hall curves up ahead with the floor, and its 13 m
  ceiling cuts the view at about 490 m (derived: the chord of the hall's outer circle that grazes
  its ceiling, 2 x the square root of 2 x 2,286 m x 13 m). That is about 9 pairs of homes, 18
  homes' bays. At one trip out and back a home a day, about 36 movements a day in view, one every
  40 minutes (derived): not busy.
- **Where it is busy: the hall's way out.** Every craft of a hall's 470 or so homes passes it: at
  one round trip a home a day, about 950 movements a day, one every 90 seconds on average and more
  at the shift change (derived). So the feed's camera stands at a hall's lock. How a craft leaves
  the hangar deck of a spinning ring is not designed yet: the master plan's 1.12 set the hangar's
  size, not its door. The plan here takes the simplest real answer, a lock in the deck's floor, the
  outer hull. A craft drops out at the rim's 151 m/s, as a load leaves a bomb bay, and coming back
  climbs up into the lock against the ring's 1 g, as a jet that lands vertically rises into a
  hangar above it (the steel ship's rim: 151 m/s at 1.0 g, the master plan's 1.14). A hall shares
  a few locks (decided 2026-12-20: "I think a shared hall makes sense."), so the feed is busy. The
  hangar's design, one ship or many, spinning or still, is the master plan's 3.22.16.
- **The traffic is the crew's real day.** Each departure and arrival is a crew member's slot
  (crewing a hauler, a supply run, a flight to the yard), derived like everything else: no traffic
  generator and no invented ships. A quiet hour is a quiet feed; a showcase picks the busy hour, or
  a server runs its world faster (`world_time_scale`).
- **The rungs** (planned here, built in ship-gen's lane):
  1. A camera post and a world screen in one hall, the screen in the Commons: the empty hall renders
     within the budget above (needs the hall's walls and lights).
  2. Each home's craft parked in its hangar bay, placed from the household's vehicles.
  3. The hall's shared locks and their cradles, drawn (the master plan's 3.22.16).
  4. The traffic: the neighbourhood's slots (section 3, step 3) move craft between their bays and
     the lock along the hall, derived on each computer; the craft in the camera's view are promoted
     with the camera post as a viewpoint, as Follow's are.
  5. The board: the hall's departures and arrivals from the same slots, on a screen beside the feed
     and on both apps as a page. The website shows the board and not the picture, since it has no
     renderer (web mirrors native: the board is on both, the picture is the app's).
- **Budgets:** about 4 ms of GPU while the feed's screen is in view (estimated, above), nothing when
  it is not; the craft are tier 3 only in the camera's view; nothing per tick on the relay beyond
  the slots it already ends; nothing on the network, since the slots are derived. Not chosen:
  rendering the feed on the server and streaming it to the website as video. The relay's computer
  has no GPU, and a 640 x 360 picture at five frames a second costs each viewer about 150 KB a
  second (estimated), where the board costs a few hundred bytes a minute.

#### 6. The order, and where Find fits

Find is [maps-zoom-to-anything.md](maps-zoom-to-anything.md)'s increment 4, "finding your way
aboard": search for rooms, places, services and the people who share their presence, a route, and
its directions ("Guide me"). The desktop-pages lane plans and builds it now. People appear in Find
as crew come to exist:

1. **First:** the steel ship generated (ship-gen, under way), the crew on the navigation mesh
   (crowd navigation rung 4), the timetable refactor (build order rung 3).
2. **The Captain's day:** crew rungs A and B for one person: his row, his timetable, his home, his
   slots' outcomes written as they end.
3. **Find** (maps increment 4, the desktop-pages lane): rooms, places, services, people who share
   their presence. It does not wait for the crew.
4. **Follow** in the app, with the "watched by N" mark; Find lists the Captain, Follow beside Guide
   me.
5. **The website's live Captain:** the Avatar page's example becomes his home, with his line and his
   dot.
6. **The officers** (section 3, step 2), in Find.
7. **One neighbourhood** (step 3, bill 1 fixed first), in Find.
8. **The busy hangar feed** (section 5's rungs).
9. **Donor names** (section 4), once the neighbourhood's roster exists.
10. **One ring, then the whole ship** (steps 4 and 5; crew rung F). Personality, memories and
    relationships (crew rungs C, D and E) come in beside these, the Captain first.

The routine and the year (section 7) ride with these: the Captain's two day shapes with rung 2,
the year's events once the officers have days (rung 6), the admins' editor after that.

**Decided 2026-12-20** (the master plan's question 36), his answers:
- **The name:** "Not sure yet. We'll just call him Captain for now."
- **The hangar's way out:** "I think a shared hall makes sense. We technically should design a
  hangar that's single ship, multiship, and fit for the spinning ring and for the static
  nonrotating ships. Since we're not concerned about radiation that much we could have a single
  disc per train." The hangar kinds are the master plan's 3.22.16; one disc a train is its 1.18.
- **The website's home:** "Yes, let's have it be the Captain. We'll want to develop a routine. Like
  a per day routine. We could even figure out how to schedule a full year for special events.
  Dynamically add/remove them." The routine and the year: section 7.

#### 7. The Captain's routine, and a year of events (2026-12-20)

His words are above. (Proposal; nothing is built.)

**A routine is a few day shapes and a rule for which day gets which** (data in his crew row,
planned):
- **Day shapes:** a working day and a rest day for the Captain. Other crew have their own: a night
  shift, a farm day, a hauler crew's day at the yard.
- **The rule:** the game's clock counts days (`day_count`, [game-clock.md](game-clock.md)) and has
  no week, so a week here is seven days of that count. The Captain rests one day in seven; other
  crew rest on a day of the seven picked from their seed, so the ship never stops all at once. (A
  judgement, data to change.)

**The Captain's working day** (a draft on the game clock's 24-hour day; each line is one slot of
section 1, and section 2 says what each duty is made of):

| From | Slot | Where |
|---|---|---|
| 06:30 | wake, wash, dress | his home |
| 07:00 | breakfast | his home |
| 07:30 | the garden: water, weed, harvest what is ripe | his plot |
| 08:30 | the morning meeting with the officers | the Commons |
| 09:30 | rounds: the streets and the air plant | the ring, the underside |
| 12:00 | lunch with the crew | the mess hall |
| 13:00 | the ship's numbers: the Fleet ledger and the ship's state | a screen in the Commons |
| 14:00 | the hangar hall: craft out and in, new arrivals met | the hangar deck |
| 15:30 | the clinic hour with Dr. Kel, then the farms with Botanist Yara | the Commons, the farms |
| 17:00 | rounds: the underside's machines with Chief Tan and CB-7 | the underside |
| 18:30 | dinner with the crew | the mess hall |
| 19:30 | the walk home, the garden | the streets, his plot |
| 21:00 | reading | his home |
| 22:00 | sleep | his home |

**His rest day:** up at 08:00, a long breakfast, a long morning in the garden, lunch at home, an
afternoon walk on the greenbelt or a visit to friends (the ties of crew rung E, once built), dinner
at the mess hall, sleep at 22:00.

**A year of events** (his "schedule a full year for special events. Dynamically add/remove them"):
- **An event is a row of data:** when (a day of the year and an hour, or a day count for a one-off),
  how long, how often (once, yearly, every N days), where (a place's id), who (everyone, a role, a
  neighbourhood, named people, the Captain), what they do there (an activity slot that takes the
  place of their routine's for that time), and how much it matters (where two overlap, the one
  that matters more wins).
- **Kinds** (examples, not a fixed list): ship-wide (the day the fleet departed, a new ring's
  spin-up, a vote closing such as the ship's name, [game-setting-and-intro.md](game-setting-and-intro.md)
  10.3, a day of remembrance under the ship's motto); a neighbourhood's (a market day, a hall's
  open day); personal (birthdays come free, since every crew member has a birth date, above); and
  one-offs (an admin's concert, a visiting ship).
- **Added and removed while the world runs:** in a data file a modder edits in Notepad,
  `data/calendar/events.ron` (planned), reloaded live; and in the app by a server's admins,
  beside the world clock (Server Settings > Rules of the game > Shared world clock,
  `src/gui/pages/world_clock_admin.rs`, its web mirror the Game Admin window), so no shell is
  needed. An event added or removed reaches every game as one small message, a deviation, and
  every crew member's day reshapes itself at once, since a day is worked out from the routine, the
  year's events and the clock.
- **Still derived:** where a person is at a time reads their day shape, then any event covering that
  time that includes them (a lookup by time, microseconds), then the deviations. Nothing ticks.
- **Budgets:** a year of a few hundred events is a few tens of KB, sent once on joining (estimated:
  300 events of about 150 bytes, 45 KB, a few KB compressed); a change is a few hundred bytes; an
  event costs nothing for the 30,700 crew until someone looks, since each person's slot is worked
  out when asked, and outcomes are written when slots end, as above.
- **Safe by default:** events are world events. A player's real birthday, or anything else about the
  person playing, never enters the calendar.
- **On the website** the Captain's day shows the year's events in it: "Today: the market day in the
  South Commons".

**Rungs:** (a) the Captain's two day shapes and the rule of seven, with section 6's rung 2; (b) the
year's calendar file, read, its events taking the place of routine slots; (c) the admins' events
editor beside the world clock in both apps, its changes sent as deviations.

## One town's day (2026-12-24)

> "Could we setup a livestream of the town center from some physical camera in game of the map? Then we
> can simulate at least 1 town hall worth of activity. We could expand this to high traffic hangar door
> entrances. What other cool places could we put a livestream that'll have AI/human activity?" (operator,
> 2026-12-23)

**In short.** The people of one town square live a day that a camera on the square can watch: they come
up from the trams and out of the mall, shop, eat, meet, stop for a while and go home, and at three in
the morning somebody is sweeping. Who comes, when, by which door and along which line is worked out by
every computer for itself from a text file, the ship's own walls and the clock. So two players on the
square see the same people at the same places, and nothing about them is ever sent.

**State: rung 1 is built, and making way for a player** (`crates/humanity-ship/src/town_life/`, `src/engine/town_life.rs`,
`data/crowd/town_day.ron`, `data/crowd/townspeople.ron`), seen in the game 2026-12-25. A livestream's
video comes from a computer with a graphics card, never from the server, which has none (section 5 of
[Following someone](#5-the-busy-hangar-feed)).

### How many people, and why

How many are on the square at once, "as in life", by the hour aboard:

| Hour | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 | 22 | 23 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A few | 5 | 4 | 3 | 3 | 3 | 4 | 7 | 10 | 13 | 15 | 16 | 18 | 21 | 20 | 19 | 20 | 20 | 21 | 23 | 22 | 18 | 14 | 10 | 6 |
| As in life | 6 | 5 | 4 | 4 | 4 | 5 | 9 | 16 | 21 | 24 | 27 | 32 | 37 | 35 | 33 | 34 | 35 | 39 | 42 | 39 | 33 | 24 | 17 | 10 |
| Busy (the start) | 13 | 7 | 6 | 5 | 6 | 9 | 19 | 37 | 54 | 63 | 72 | 86 | 104 | 96 | 89 | 93 | 98 | 108 | 117 | 110 | 92 | 67 | 44 | 24 |

- **Whose town.** A ring's 17,055 homes over its eight town centres are 2,132 homes each, one adult a
  home less a tenth: 1,919 people. (*2026-12-24:* a ring has 16,577 homes since the herds' pasture took 478 of them.
  That is 3 people in 100 fewer, one on the square at noon, so the figure stays as it was counted.)
- **What they do at each hour** is measured: the share of people shopping, eating, with friends and at
  leisure in each hour of the day, from the [American Time Use Survey for 2025, table A-3](https://www.bls.gov/tus/tables/a3-2025.htm).
  At six in the evening 15.3 in 100 are eating, 5.8 are with friends and 4.5 are shopping.
- **How many of those are on the square just then is a judgement**, written in the file as one: 1 in 12
  of the shoppers, 1 in 25 of those eating, 1 in 12 of those with friends, 1 in 100 of those at leisure.
- **Two things put more people here than on a town square on the ground** (the Orchestrator's question,
  2026-12-23), and "As in life" has both in it:
  1. *Nobody drives.* A person in England makes 862 trips a year, 502 of them in a car ([National Travel
     Survey 2022](https://www.gov.uk/government/statistics/national-travel-survey-2022/national-travel-survey-2022-introduction-and-main-findings)).
     Here each of those is a tram's, with an end at this square: 5,280 crossings a day, about 25 seconds
     each. That is 1.5 people on the average and about 3 in the rush: real, and smaller than it sounds.
  2. *Many eat out.* Of the 294 people eating at six in the evening, one in five at the mall's food hall
     and a quarter of those ten minutes on the square before or after is about 5 more people at mealtimes.
- **Refuted once.** Frome in England, 26,000 people, had 218 passers-by in ten minutes at its busiest
  spot on a market day and 169 on an ordinary one ([benchmarking report, 2016](https://www.frometowncouncil.gov.uk/wp-content/uploads/2021/02/Frome-People-and-Places-Insight-Limited-2016-Benchmarking-Report-002.pdf)).
  Scaled to 1,919 people, and with the lengths of stay it gives, that is about 45 people in the whole
  centre and about 15 on one square in the late morning. The table has 27 to 32 then, twice as many:
  a car park's worth of Frome's visitors never cross its square, and here everybody does. So "As in life"
  is at the high end of honest, and **"Busy" is three times what a town of this size would show**. It is
  where the ship starts, because the operator would "rather get a happy, healthy, thriving, lived in
  colony ship, then an empty one", and Settings says so in those words.
- **The quietest hour** is three in the morning: three of the crew on their rounds, one sweeping, one
  watering, one going from lamp to lamp, each with a short break inside at another time, and one or two
  who cannot sleep. For a minute or two of a half hour only one of them may be in the picture.

### How it is worked out

- **The day is a file** (`data/crowd/town_day.ron`): who comes for what at which hour, for how long, by
  which door, the shifts, the places people stop at, the levels. Saved in Notepad while the game runs, the
  square follows. Settings > Graphics > Townspeople has the levels: Nobody, A few, As in life, Busy, each
  saying how many people it is and what it costs. A level added to the file shows up there.
- **Not steering.** The dev crowd's walkers (`crowd_nav::avoid`) step round each other a frame at a time
  from where everybody was a frame ago. A computer that joins at six in the evening would have to run the
  whole day to know where they are, and two that draw at different rates never agree. Here a person's
  whole visit, from the door to the door, is worked out at once and round everybody worked out before them
  (prioritized planning: Silver, "Cooperative Pathfinding", AIIDE 2005). They wait inside a door, step
  round whoever is in the way, or let them pass. Where somebody is at a moment is then only looked up. It
  is also why "nobody walks through anybody" is a test and not a hope. Somebody who finds no way or no
  room stays at home: 134 of 2,475 round six in the evening on Busy, the fullest hour (2026-12-25, with the room
  for shoulders below; 113 of 2,479 before it).
- **Joining late costs nothing.** Time is cut into half hours. The even ones are planned without looking
  at each other, the odd ones round the two beside them, and no visit lasts longer than one. So any moment
  needs a handful of half hours, never the day before it.
- **The levels are nested.** "A few" is planned first, "As in life" round them, "Busy" round those. The
  people of a lower level are the same people at the same places on every computer, whatever its own level.
- **The first show first** (2027-01-01). "A few" of this half hour are seen as soon as they are worked out, the others a level at
  a time, the next half hour last. A plan that nobody needs any more (another hour, another square) is stopped. Until
  then the square stayed empty for 20 to 45 seconds after somebody came in, for the plan of the hour the world began at was
  finished first and nobody was seen before the last of all three levels. A test holds the first people to a count of steps of
  work, which a slow machine cannot turn red.
- **Every way from a door is found at once** (2027-01-01, `Ways`, docs/design/crowd-navigation.md section 4). Every visit begins and
  ends at one of ten doors, and the searches, one by one, were five sixths of the work.
- **What stands on the square is taken from the ship,** never from a list: the walls and the furniture
  that stop a body make the walking map, and the places to stop at are found on it: beside any low wall (a
  planter's), beside any tall thin one (a lamp post), round anything called `fountain`, and on open ground.
  When the fountain is built, people stand round it with nothing changed here.
- **Rounds written out** (2026-12-25, `written.rs`). The walking map is of one floor, so where it does not reach, first on the town
  hall's planted roof, a round is a list of points and stops in the same file (`elsewhere`): walk to, stand and look, sit on that
  seat, hands in that bush. All of them begin again and again on one beat, the longest of them and a break, each time with somebody else.
  Nobody up there walks round anybody, so a test walks the whole beat at five speeds of the clock and finds nobody nearer than 0.55 m to
  another (0.70 m is the least there is). They sit on the ship's own benches, found where they stand, and are as many at every level but
  "Nobody". A round takes nine minutes at least, so with the clock 72 times as fast as life the roof is empty some of the day.
- **Room for shoulders** (2026-12-25). Beside a wall as high as a shoulder a body's middle keeps 0.46 m, the width
  of a person's shoulders; beside a planter's rim or a table 0.25 m, as on the crowd's map, and in a doorway as
  much as it is wide enough for. **A door on hinges stands open in the room**, on the side away from whoever opened it, so
  its leaf is a wall on both sides of it, and nobody stops or waits where one swings. The picture tour of
  2026-12-25 had found a head, a shoulder and a hand sticking out of the council chamber's door: the map knew the
  doorway and not the leaf, which is 2.2 m long.
- **The same on every computer.** A ship set down somewhere else, or another town centre round the ring, has
  its walls at other numbers. Everything is measured from the town centre's own corner and rounded to the
  millimetre first, and all the arithmetic is the kind that is the same on every machine
  (`humanity_core::det_math`).
- **Where it runs.** On a thread of its own, half an hour ahead, only while a player's eye or a camera
  whose screen somebody is before is within 130 m of a town square. A frame looks everybody up. The relay
  does nothing at all, and nothing is sent: not even the seed, which is in the file everybody has.
- **Reality or simplified** is the levels: "Nobody" is the empty square as it was, for a computer with
  nothing to spare. The low-impact runs of the rigs use it.

### What it costs

| | |
|---|---|
| The relay, the network | nothing; a test looks for the town's name in every file that talks to either |
| A frame, looking everybody up | 0.12 ms of the processor, 0.44 ms at the worst (`cpu.town_life`) |
| A frame, drawing about 120 of them | processor: 2.8 ms to move and dress them (`cpu.animation`) and 0.9 ms for their shadows; the whole frame 2.7 ms longer. Graphics card: 3.4 ms (the picture 1.6, their shadows 1.1, bending their bodies 0.7), from 31.5 to 34.9 ms |
| Planning a half hour, on its own thread: the first people | 0.15 s, 0.94 s until 2027-01-01 ("The town's people: the first ... are there after ... ms" in the log). The square is empty until then |
| The same, everybody at "Busy" | 1.9 s, 13.2 s until 2027-01-01 ("... planned in ... ms"); with the clock 20 times as fast as life 9.4 s, 40.9 s until then |
| The ways from the ten doors | 0.08 s of each of those, and about 19 MB while the square is planned for |

Measured in the game 2026-12-25 on an i7-8700K with an RTX 4070, 2560 by 1387, the operator's own settings (each at its
best), on the view `town-square-evening-people` at 18:27: "Busy" against "Nobody", three pairs one after the other in one
run, the middle one of each three. The frame's length swings more than the difference, so read the stages, not the frame.
In the game on 2027-01-02, over 79 stops all along the ring, the first people of a half hour planned for the first time were there after
0.14 to 0.86 s and everybody after 4.0 to 8.1 s, beside the game's own work; one second after a jump onto the square it has its people.
The planning was measured on one of GitHub's machines on 2027-01-01, at 18:06, the ship's crate fully optimised; another of them took
1.7 times as long for the same, and the operator's computer has not been measured since.

### What it does not do yet

- They step aside for a player and never stop for one, so a line of players across a doorway is walked
  through, and so is a player on the station's stair, where there is no room beside.
- A clock set to another speed starts another plan, so people change places at once. Nobody is about while
  the clock runs more than 120 times as fast as life, as in a night slept through.
- A chair somebody pulled out is not walked round, only the furniture as it was placed.
- A door that somebody opens from the other side can still brush past a person who is walking up to it, for the
  moment it takes to swing. Once it stands open they walk round it.
- Everybody in a shared world needs the same `town_day.ron`. With another, a player sees other people.
- On the square they stand, walk and look about. Sitting there, talking with their hands and carrying things are rung 2. On a round
  written out they sit and tend plants already, and do not step aside for a player.

### The rungs

| Rung | What a person sees | State |
|---|---|---|
| 1 | The square with its people through the day, the crew on their rounds at night | built 2026-12-24, seen in the game 2026-12-25 |
| 2 | They make way for a player (built 2026-12-24, below). They sit on the planters and the fountain's edge, talk, sweep and water with their hands | the rest is next |
| 3 | The people on the trams are the ones who come up the stairs; the mall's food hall and its shops have theirs; the walk home | planned |
| 4 | The six crew of today live by the same timetable, and the relay stops moving them: it sends only what changed because of a player | planned |
| 5 | A market day, an evening of music, a shift's change, a repair crew where something broke, children on their way from school (the year's events, section 7 of Following someone) | planned |
| 6 | The other seven town squares, and the hangar halls' doors, each from its own rows of the same kind of file | planned |

**Making way for a player** (rung 2, built 2026-12-24: `crates/humanity-ship/src/town_life/aside.rs`). The
plan cannot know where a player will be, and walking through one is what somebody would notice first. Nothing
is sent for it: every computer already knows where the players near it are. Somebody whose line comes within
0.65 m of a player (`make_way_m` in the timetable) begins to step beside it 0.9 seconds before they would
meet, on the right if there is room and else on the left, and somebody standing moves off as a player walks up
to them; never into a wall or a neighbour. The plan itself does not change, so a moment later everybody is
back on the line every other computer has them on. While a player is near, two computers may have somebody a
few centimetres apart, as they have the player. The ship's six crew are made way for in the same way.

**Other places a camera is worth it,** once their people are there: a hangar hall's lock at the change of
a shift; the food hall at half past six; the tram stop at eight in the morning; the promenade along the
turning end cap at sunset; the farm deck at first light; a holodeck arena's stands on a match night.

### How each test was seen to fail

Each was broken on purpose on a branch of its own and run on GitHub (2026-12-24). The planner's tests are in
`crates/humanity-ship/src/town_life/tests.rs`, the app's in `src/engine/town_life_tests.rs`.

| What it holds | What was broken | What it said |
|---|---|---|
| Two computers have the same people | what stands there not rounded to the millimetre | "the two walking maps differ" |
| Nobody stands in another person | the odd half hours do not look at the even ones beside them | 10,279 pairs too near, the first 0.47 m apart on the station's stair |
| | nobody looks for anybody | 40,769 pairs |
| Nobody stands in a wall or a thing | the walking map made for a body 0.4 times as wide | 1,905 times, the first 0.15 m from a planter's wall |
| Nobody is in a door, nobody has a shoulder in a wall (2026-12-25) | the doors' leaves left off the walking map | 1,184 times in 20 minutes, the first 0.11 m from the council chamber's open door |
| | people allowed to wait where a door swings | 38 times, the first in the council chamber's |
| | walls with room for the body and not for the shoulders | 426 times, the first 0.30 m from a wall |
| The square holds who the timetable says | each visit reckoned half as long as it is | "life at 10:00: 47.4 on the square, 26.3 wanted" |
| | half the visits, and one try at each (2026-12-25) | "36 people at the most, 117 wanted" |
| Hardly anybody is kept away | one party in eight turned away (2026-12-25) | "394 found no room and 2105 came" |
| Somebody is always at work at night | the crew all take their break at once | "nobody at work for 1595 s of the night" |
| A day that goes round fast is still a day | people about however fast the clock | `!rhythm(3600.0).walks()` failed: a night slept through had people in it |
| A day has no jumps | people put at the nearer end of each piece of their walk instead of along it | 172,441 jumps, the first "went 2.62 m in 1 s" |
| People come and go out of sight | the town hall's door put in the middle of the square | "hall ends at Vec3(36.0, 0.0, 24.5), in sight" |
| The places to stop are found as built | a thing called `fountain_0` not taken for a fountain | "people can stop all round a fountain 4 m across: 0" |
| Nothing goes over the network | a line naming the town in one of the relay's files | "the network code names the town", and which file |
| The clock is put right without a jump | every correction made at once | "they jumped 1.017 s in a frame" |
| The people shown are the people worked out | the town centre's place in the ship left out | "over the floor of the town centre: 0 of 18" |
| The square shown is the one somebody stands on | the farthest in reach taken instead of the nearest | "c" for "a": "not the one 75 m off" |
| Every level and errand has its words | a level "crowded" added to the file | "no words for graphics.townspeople_choice.crowded" |
| People step round a player, never into a wall | the step taken without asking whether there is room | "into the wall at Vec2(0.0, 0.3)", and 45 times in a wall on the full square |
| They step aside for the player who is there | nobody told where the players are | "0 of 9 standing gave a player room" |

Two breaks went by unseen at first, and the test was put right each time: the app's people 74 m from where
they belong were still "near the middle", and the choice between two squares was only ever offered one.

## Open questions

- **Where does tier 2 live, relay or client?** Deriving it on both is the whole
  point, but somebody must own deviations. Probably: relay owns the seed, the
  timetable and the deviation list; clients derive everything else. (*2026-12-24:* the seed and the
  timetable are a file both have; only the deviations are left to own.)
- **What is the promotion volume?** A zone, a room, a radius, or a portal-visible
  set. The zone system already partitions the ship, which argues for zone plus
  adjacency, matching the rendering LOD strategy already proposed in
  mothership-superstructure.md.
- **Do inhabitants persist?** (*Answered 2026-12-19:* yes, memories and relationships for a fixed
  permanent crew, [above](#crew-who-do-the-work-and-have-lives-2026-12-19).) A roster derived from a seed is free but forgets
  everything. A roster with saved state costs storage per person. Likely: derived
  by default, with a small promoted set of "known" inhabitants who persist once a
  player interacts with them.
- **How much does an inhabitant matter?** (*Answered 2026-12-19:* they do the ship's real work,
  the player's work, [above](#crew-who-do-the-work-and-have-lives-2026-12-19).) If crowd members consume resources in
  the tier-1 aggregate, the player's actions can starve them, which is the whole
  Generation-Ship co-op thesis. If they are scenery, the ship is a diorama. This
  is a taste call and it is the operator's.

## Related docs

- [npc-crowd-stress.md](npc-crowd-stress.md), the measurement protocol and the
  corrected inventory of what exists
- [mothership-superstructure.md](mothership-superstructure.md), zones and the
  aggregate population reasoning
- [game-modes.md](game-modes.md), where this sits among the engagement axes
- [infinite-of-x.md](infinite-of-x.md), why rosters, shifts and schedules are data

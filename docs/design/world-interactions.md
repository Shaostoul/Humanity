# World interactions: what E does

**Status (2026-12-11):** Built, grown one link at a time: machine cards on E (v0.431), door
control panels (v0.567) and locks stage 1 (v0.570), vehicles (v0.690), farm animals (v0.751), crew
talk (v0.797), built beds and chests (2026-09-27), doors in built walls (2026-09-28), the home's
bed (2026-10-04), death packs (2026-10-04), built fires (2026-10-05, BUG-153), seats, lying and
hand anchors (character animation rung 2b, 2026-11-10), respawners and the medbay (2026-11-21).
Planned: lock stages 2 to 4 ([locks.md](locks.md)); E on most room actions. Dormant: the ECS
`InteractionSystem` (section 6).
**Code:** `src/engine/frame_keys.rs` (the chain, `:475`), `src/engine/frame_look_env.rs` (the
targets), `src/engine/interact.rs`, `built_uses.rs`, `doors.rs`, `death_pack.rs`,
`crates/humanity-systems/src/construction/uses.rs`, `crates/humanity-ship/src/sight.rs`,
`crates/humanity-animation/src/interact.rs`.
**Data:** `data/characters/interactions.ron`, `data/machines/*.ron` (`provides`, `anchors`),
`data/blueprints/basic.ron` (`provides`, `doorway`, `burns`), `data/blueprints/opening_styles.ron`,
`lock_types.ron`, `data/rooms.ron`, `data/rooms/room_actions.ron`, `data/world/death.ron`,
`data/keybinds.toml` (`interact`).
**Related:** [locks.md](locks.md), [containers.md](containers.md),
[death-and-your-pack.md](death-and-your-pack.md), [character-animation.md](character-animation.md)
(sections 3.3 and 17), [home-machines.md](home-machines.md) (machine definitions),
[build-editor.md](build-editor.md), [movement-aboard.md](movement-aboard.md).

## 1. What it is for

The player uses things with one key, Interact (E by default). Many things answer it: a door, a
chair, a bed, a chest, a fire, a machine, a person, an animal, a vehicle, the pack left where you
died, a mirror. Only one of them may answer a press, and the crosshair prompt must promise exactly
what the press will do. This document is how that is decided, what each use does, and how to add
a new usable thing.

## 2. How it works

### 2.1 Every frame: the targets

`frame_look_env.rs` `run` finds each kind of target from the camera's eye and look direction, and
writes the prompt the HUD shows:

| Target | Field | How it is found |
|---|---|---|
| A home machine | `gui_state.targeted_machine` | `sight::walk_up_target`: nearest machine label within 5 m (`moves::INTERACT_REACH_M`), inside a cone of cos 0.9 (`WALK_UP_CONE_COS`), on the player's storey (by the machine's foot, not its label) and in sight (no wall, shut door or solid slab between) |
| A vehicle | `targeted_vehicle` | Nearest `Vehicle` 0.5 to 6 m away, cos 0.85; "[E] drive X", or "[E] exit vehicle" while driving |
| A farm animal | `targeted_livestock` | Nearest living `Creature` 0.3 to 4 m away, cos 0.8; the collect prompt and its care lines (`animal_care::walk_up_lines`) |
| A crew member | `gui_state.targeted_npc` | Nearest `RemoteNpc` that has lines, 0.3 to 2.5 m, cos 0.8 (`net::sync::nearest_facing_target`); a faced person clears the animal behind them |
| A door you can work | `gui_state.targeted_control_panel` | First person only: a manual control-panel door, or a door with locks that is locked (or manual), 0.1 to 2.5 m to its panel or first lock, cos 0.55 |

Two more targets are found in their own frame functions, and each **declines while any target
above is set**, so a prompt never promises an E an earlier link takes:
- `built_uses::frame` (the `target` helper): the finished built piece in view within 5 m
  (`construction::uses::looked_at`), in the frame the player is in (the home aboard, the build site
  on a planet), its prompt from `StructureUse::prompt`.
- `death_pack::frame`: a pack within `reach_m` (3.0) and `facing_cos` (0.7) of
  `data/world/death.ron`, aboard or on a planet.

### 2.2 The press: one ordered chain

Before the chain, three things can take the press:
1. An in-world modal is open: E advances the open crew talk card (`frame_keys.rs:134`), and the
   press goes no further.
2. A blueprint in hand: `build_place::key` (`frame_keys.rs:174`) builds it
   ([build-editor.md](build-editor.md), section 3).
3. A page is open: the chain needs `active_page == None`.

Then `frame_keys.rs:475` tries each link in order; the first that answers ends it:

| # | When | What E does | Where |
|---|---|---|---|
| 1 | Driving | Step out beside the vehicle | `frame_keys.rs` |
| 2 | Facing a vehicle | Take the seat (`VehicleSeat`), cancel its self-drive route | `frame_keys.rs` |
| 3 | Facing an animal | Collect from it (settled against the pack by the frame bridge) | `pending_livestock_harvest` |
| 4 | Facing crew | Open the talk card; fires the `talk_<name>` quest event | `gui::talk::open_for` |
| 5 | Facing a door panel | Locked: unlock every lock. Unlocked and manual: open or shut | `door_locks`, `door_manual_open` |
| 6 | Seated or lying | Get up (the exit plays) | `interact::press_e` |
| 7 | Facing the home's bed or a respawner | Sleep the night and lie down; or make this the place you wake | `built_uses::use_machine`, then `interact::press_e` |
| 8 | Facing a seat | Sit on its nearest seat | `interact::press_e` |
| 9 | Facing any other machine | Open or close its card | `selected_machine` |
| 10 | Facing a built piece | Sleep (bed), open the Inventory page (chest), open or shut (a door in a wall), put fuel on (fire) | `built_uses::activate` |
| 11 | Facing your death pack | Take back what fits | `death_pack::activate` |
| 12 | A machine card is pinned | Close it, from anywhere | `selected_machine = None` |
| 13 | In a room with a station | Mirror: the appearance editor; wardrobe: the wardrobe; medbay: treatment | `hud::room_at(..).action_pages` |

The order is the rule. A person outranks an animal, a door panel outranks a chair beside it, and
the death pack yields to a built piece in view.

### 2.3 What each kind of use does

**Doors.** A home door is an `Opening` on an interior wall (`home_structure.rs`), drawn as a door
panel. `doors.rs` `tick` eases every door each frame toward open or shut by who is near it (the
player, other players, crowd walkers, animals, by their feet, so only a body on the door's storey
counts), its style, its locks, a manual opening and a lift's landing. An `auto_open` door opens by
itself within `open_dist`; a style with `hand` (the swing door in `opening_styles.ron`) is pushed
open by a walking person's hand within `reach_m` of its handle. Only a manual door with a control
panel, or a door with locks, needs E. Locks: `door_locked_now` is the one test every consumer uses;
in stage 1 E unlocks every lock without checking a key, code or skill. The model and its stages are
[locks.md](locks.md). The walk collides against the open fraction the doors leave
(`built_uses::shut_door_segments`).

**Seats and beds (root driven).** An anchor is a row of `data/characters/interactions.ron`: the
root the person stands on while it holds, which way they face, where they stand before it
(`approach`), the contacts (hips on the seat), the enter, hold and exit clips, `root_driven`,
`reach_m`, and for a seat `pull_out_m` and `tuck_after`. `interact::press_e` takes the targeted
machine's Sit and Lie anchors within reach (a bed's Lie wins over its edge) and `grant`s the nearest.
A chair tucked under a desk is slid out first and the person stands clear of every footprint
(`plan_seat`, BUG-298). While it holds, the capsule is eased to the anchor's root and held
(`CameraController::held`: no walk, gravity or falls); a movement key or E gets up.

**Ladders, stations and door handles (not root driven).** The ladder's own climb moves the capsule
([movement-aboard.md](movement-aboard.md)); the body shows hands and feet on its rungs
(`interact::ladder_near`). A workbench takes both hands while its card is open and the player stands
at it (`at_station`). A swing door's handle takes a hand as it opens (`door_handle`). These are shown,
never decided: "GAMEPLAY NEVER WAITS FOR ANIMATION" (`crates/humanity-animation/src/interact.rs`).

**Built pieces.** A finished `Structure` carries the `provides` it was built with.
`StructureUse::from_provides` maps `rest` to Sleep, `storage` to Store and `respawn` to Wake; a
blueprint's `doorway` gives Door and `burns` gives Tend. Sleep asks `systems::sleep::request` for the
night; Store opens the Inventory page, where the chest is a place in the tree
(`uses::storage_path(uid)`), so every way of moving items works on it; Tend puts a fuel item on the
fire (`fires::add_fuel`). `shelter` is not an E use: it works by standing in it (`uses::shelter_at`).
Taking a piece down is F with a blueprint in hand ([build-editor.md](build-editor.md)).

**The home's machines.** A machine def's `provides: "rest"` makes it sleepable like a built bed;
`provides: "respawn"` makes E choose it as where you wake (`engine/wake.rs` `choose_here`). Every
other machine's E opens its card.

**The death pack.** `systems::death_pack::take_back` moves what fits into the backpack and says
what is left; the rules are [death-and-your-pack.md](death-and-your-pack.md).

**Room stations.** The room the HUD's room card names (`hud::room_at`) lists the pages its actions
open, joined from `data/rooms.ron` and `data/rooms/room_actions.ron`. E opens three of them:
`appearance`, `wardrobe` and `medbay`.

**Containers.** A chest is a place for items. What a vessel held and whether it can hold
something else is a separate model: [containers.md](containers.md).

### 2.4 What crosses the network

Gameplay state is local unless named here. For an anchor, only its id and phase
(`humanity_core::stance::Act`) travel in the movement message, each read through one clamping
reader at both ends; the receiver puts the hips on the seat from the anchor's own row. The relay
and the game drop an anchor id `interactions.ron` does not list (`stance::AnchorIds`). Doors open on
each screen for whoever is near (cosmetic), and a hand on a door handle is never sent.

## 3. Data and modding

| File | Format | The fields that matter | Reload |
|---|---|---|---|
| `data/characters/interactions.ron` | RON list | `id` (32 characters at most), `kind` (Sit, Lie, Climb, Station, Door), `root`, `facing_deg`, `approach` (metres in the object's frame), `contacts`, `enter`/`hold`/`exit` (clip from `clips.ron`, `max_s`), `root_driven`, `reach_m`, `span_m`, `pull_out_m` (0 by default), `tuck_after` (true) | Re-read when a library file changes (`animation::ensure_loaded`) |
| `data/machines/*.ron` | RON | A def's `anchors` (ids above), `provides` (`rest`, `respawn`) | World load |
| `data/blueprints/basic.ron` | RON | `provides` (`rest`, `storage`, `shelter`), `doorway`, `burns` | `BlueprintRegistry` |
| `data/blueprints/structure_types.ron` | RON | A piece's `anchors` (the ladder's `ladder_climb`) | Compiled in |
| `data/blueprints/opening_styles.ron` | RON | A style's `anchors`, `hand` (`reach_m` 0.40, `touch_m` 0.42, `swing_rate`, `sprint_mps`) | Compiled in (the file says so) |
| `data/blueprints/lock_types.ron` | RON | `interaction` (KeyItem, Code, Knob, Crank, Biometric, Panel), `defeats`, `power_dependent` | Compiled in |
| `data/rooms.ron`, `data/rooms/room_actions.ron` | RON maps | A room type's `actions`; an action's `label` and `page` | World load |
| `data/world/death.ron` | RON | The pack's `reach_m` (3.0), `facing_cos` (0.7) | See death-and-your-pack.md |
| `data/keybinds.toml` | TOML | `interact = ["E"]` | Live |

**Adding a usable thing, by data alone:**
- A new chair, couch or bunk: an anchor row in `interactions.ron` and its id in the machine def's
  `anchors`. A seat's heights are measured from the drawn model (the file's header says how).
- A new bed or chest you build: `provides: Some("rest")` or `Some("storage")` on a blueprint. A
  bunk or hammock is a data edit (`uses.rs`).
- A new sleepable machine or respawner: `provides: "rest"` or `"respawn"` on its def.
- A mirror or wardrobe in any room: give the room type an action whose page is `appearance` or
  `wardrobe`.
- A new lock kind using an existing interaction: a row in `lock_types.ron` (then a rebuild).

**Adding a new kind of use takes code:** a `StructureUse` variant, its `from_provides` word, its
prompt, and its branch in `built_uses::activate`; or a new link in the chain at `frame_keys.rs:475`,
with a target finder in `frame_look_env.rs` that sets a prompt, and a `busy` check in the later
finders so prompts and presses still agree.

## 4. Interfaces

- **Key:** `GameAction::Interact` (`crates/humanity-core/src/input/bindings.rs`), bound in
  `data/keybinds.toml`. E also sets `InputState::interact` for the ECS (`frame_keys.rs:811`).
- **GuiState prompts the HUD draws:** `vehicle_prompt`, `livestock_prompt`, `livestock_care`,
  `npc_prompt`, `control_panel_prompt`, `structure_prompt`, `death_pack.prompt`, plus the machine
  card under `targeted_machine` (`src/gui/pages/hud.rs`).
- **EngineState:** `door_panels`, `door_locks`, `door_manual_open`, `interact` (`InteractRuntime`:
  `me`, the held chairs, the probe), `driving_vehicle`, `targeted_vehicle`, `targeted_livestock`.
- **Systems asked:** `systems::sleep::request`, `fires::add_fuel`, `death_pack::take_back`,
  `quests::push_quest_event`, `engine::wake::choose_here`, `gui::pages::medbay::ask`.
- **Dev IPC:** `{"anchor_probe":"1.5"}` measures the drawn body against what it touches and writes
  `debug/anchor_probe.json` (`src/engine/anchor_probe.rs`), for the vantages' `anchor_probe` check.

## 5. Rules that must stay true

- **One press, one answer, and the prompt says which.** Each later finder declines while an earlier
  target is set (`built_uses.rs` and `death_pack.rs` `target`). A new link that skips this makes the
  prompt lie.
- **E reaches only what the relay would allow:** within 5 m, on your storey, in sight
  (`sight::walk_up_target`; tested from the engine's footing in
  `src/engine/crossing_tests/ship_sight.rs`: every shipped machine is reachable from its own floor).
- **Gameplay never waits for animation:** the capsule, reach, move checks and footing decide; the
  anchors only show (`crates/humanity-animation/src/interact.rs`).
- **Every anchor a def names exists** (`src/engine/animation_interact_tests.rs`), and
  `Anchors::check` refuses a row whose clip or grip is missing when the library loads.
- **`door_locked_now` is the only "is it locked" test** ([locks.md](locks.md)).
- **A store that holds anything cannot be taken down** (`build_place::take_down_plan`).
- Tests: `src/engine/animation_interact_tests.rs`, `src/engine/death_pack_tests.rs`,
  `crates/humanity-systems/src/construction/uses.rs` tests, `build_place.rs` tests.

## 6. Limits and known gaps

- **Locks are a stub:** E unlocks any lock without a key, code or skill (locks.md stage 1).
- **Most room actions do nothing on E.** `room_actions.ron` lists terminals, chat, showers, laundry,
  sleep, storage; E opens only `appearance`, `wardrobe` and `medbay`. The file's header still says
  the pages are "UNWIRED in the keystone slice v0.439".
- **The ECS `InteractionSystem` is dead code.** `crates/humanity-systems/src/interaction.rs` is
  registered and ticks, but no entity carries an `Interactable` component, nothing reads the
  `interaction_prompt` it writes, and on E it only logs. A candidate for removal (KISS).
- **The chain is code, not data:** its order lives in one long `if`/`else if` in `frame_keys.rs`;
  the prompts are written in Rust (`format!("[E] drive {label}")`), not from `data/i18n/en.json`.
- **Distances and cones are constants in code** (5 m, 6 m, 4 m, 2.5 m, the cone cosines) except the
  death pack's and the anchors' own `reach_m`, which are data.
- **Opening styles and lock types are compiled in:** a change needs a rebuild.

## 7. What is next

Written plans:
- [locks.md](locks.md) stages 2 to 4 (knobs, cranks, key items; lockpicking and hacking; wall
  locks), and powered doors and hacking a door's data cable in
  [spline-routing.md](spline-routing.md), section 13 (rungs 17 and 18).
- More anchors (lying with a clip, more seats): [character-animation.md](character-animation.md)
  section 17 says which poses still stand in for clips.

Suggestions (this writer's): route E for every room action whose page exists; move the reach and
cone numbers into a data file beside `death.ron`; remove the dormant `InteractionSystem`.

## 8. Where to look

- `src/engine/frame_keys.rs`: the chain (`:475`), the modal and piece-in-hand gates (`:134`, `:174`).
- `src/engine/frame_look_env.rs`: the targets and their prompts.
- `crates/humanity-ship/src/sight.rs`: `walk_up_target`, `WALK_UP_CONE_COS`, sight blockers.
- `src/engine/interact.rs`: anchors placed in the world, `press_e`, `grant`, `plan_seat`, `tick`.
- `crates/humanity-animation/src/interact.rs`: the anchor rows, poses, hands and grips.
- `src/engine/built_uses.rs`: built pieces and the home's bed or respawner.
- `crates/humanity-systems/src/construction/uses.rs`: `StructureUse`, `looked_at`, shelter.
- `src/engine/doors.rs`: door easing; `src/engine/home_meshes.rs`: `door_locked_now`, `door_target`.
- `crates/humanity-ship/src/lock_types.rs`: the lock registry.
- `src/engine/death_pack.rs` and `crates/humanity-systems/src/death_pack.rs`: the pack.
- `src/engine/anchor_probe.rs`: the measuring probe. (`src/engine/org_door.rs` is the
  organisation membership "door" on the relay, not a door in the world.)

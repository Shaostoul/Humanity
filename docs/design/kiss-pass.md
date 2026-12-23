# The Keep It Stupid Simple pass

The operator, 2026-11-24 (CLAUDE.md, Working norms): "We find efficiency and security in removing
superfluous things like that. [...] The goal is to "Keep It Stupid Simple" because, that's where the
most efficiency and security comes from." So an unused account, service, file, setting, branch or
layer of nesting is removed, not kept "just in case", and a refactor pass for needless nesting is
planned work. Dev and debug tooling is never trimmed (the forever-development rule).

The rule as CLAUDE.md stated it until 2026-12-18:

**Keep It Stupid Simple: remove what is superfluous (operator, 2026-11-24).** Verbatim: "We find
efficiency and security in removing superfluous things like that. It's similar to the no backwards
compatibility rule until v1.0 to prevent ugly code from it. We want clean and efficient code. In the
future we'll have to do a refactor of the code to ensure things are efficient and that there isn't
weird code nesting that adds unnecessary complexity/inefficiency. The goal is to "Keep It Stupid
Simple" because, that's where the most efficiency and security comes from." So an unused account,
service, file, setting, branch or layer of nesting is removed, not kept "just in case"; the
simplest design that does the job wins; a refactor pass for needless nesting and complexity is
planned work (never trimming dev or debug tooling, below). **No duplicate
pages (operator, 2026-12-10):** "I want to avoid as many duplicate pages as possible." A new feature
folds into the page that already does that job; a new page only when none fits. **One working
before many (operator, 2026-12-11):** "Like adding the full row of homes before we even have 1 home
working properly." Get one instance working and checked before multiplying its variants; the
home's minimum is `docs/design/minimum-home.md`.

(Moved here from CLAUDE.md on 2026-12-18, word for word, when it was trimmed again; operator: "Maybe it'll save tokens and reading time?" CLAUDE.md keeps the rule's name and a short form, with its full force.)

This file is that pass's ledger: what was removed and why, and what was found but left for a
decision. Each entry gives where it is, the evidence that it is unused or needlessly nested, the
proposed removal or flattening, and the risk.

## Removed

### 2026-11-29, first pass

1. **`crates/humanity-systems/src/farming/automation.rs`**: an empty `FarmAutomation` stub (a
   struct with only a TODO) whose header said it read `config/farming_automation.ron`, a file that
   never existed. Declared in `farming/mod.rs`, used by nothing. The farm clock
   (`farming/clock.rs`, docs/design/farm-clock.md) and the time-away ledger do the job it named.
2. **Eleven more stub modules: a type and nothing else, no caller, often citing a data or config
   file that never existed.** Found by a scan for files none of whose top-level `pub` names appears
   in any other code file, each confirmed by grep (no use, no test, no string mention):
   - `crates/humanity-systems/src/farming/crops.rs` (`CropDef`; plants come from `PlantDef` in
     `farming/mod.rs`),
   - `crates/humanity-systems/src/crafting/workstations.rs` (`WorkstationDef`, citing a
     `data/workstations.csv` that does not exist),
   - `crates/humanity-systems/src/vehicles/propulsion.rs` and `vehicles/ships.rs` (`PropulsionDef`,
     `ShipSystems`, both already reported dead in gravity-and-movement.md and leaving-the-ship.md),
   - `crates/humanity-systems/src/ai/behavior.rs` (`BehaviorNode`/`BehaviorStatus`: no evaluator,
     `data/behaviors.ron` never existed; reported dead in npc-crowd-stress.md since 2026-09-15),
   - `crates/humanity-systems/src/ai/flow_field.rs` (`FlowField` with only `new`, citing a missing
     `config/flow_field.toml`; crowd-navigation.md section 4.4 builds the real field in
     `crowd_nav` at rung 5),
   - `crates/humanity-systems/src/economy/fleet.rs` (`FleetResources`; the live fleet ledger is
     `src/engine/fleet.rs`),
   - `crates/humanity-core/src/audio/spatial.rs` (`SpatialSource`, a "stub for Steam Audio
     integration"; spatial sound is `AudioManager::play_spatial`),
   - `src/renderer/multi_scale.rs` (`MultiScaleManager`, citing a missing `config/multi_scale.toml`),
   - `src/renderer/floating_origin.rs` (`FloatingOrigin`, never wired; the renderer draws
     camera-relative itself; cosmos-architecture.md claimed it was wired),
   - `src/assets/loader.rs` (`AssetType`, `load_asset_bytes`: the parsers moved to
     `humanity_core::data_parse` in the crate split; these three leftovers had no caller),
   - and inside the live `construction/routing.rs`, the empty `AutoRouter` struct and the
     `RouteType` enum nothing used (the docs that named them as the implementation now name
     `plan_pipe`).

   Risk: none at run time (nothing reached them). The docs that cited them were updated.
3. **`prlint.pdb` at the repo root**: a 3 MB MSVC debug database a hand-compiled lint left behind,
   committed by accident with a29fa8467 (2026-07-23, a `page_registry_lint` change). Nothing reads
   it. `.gitignore` now ignores `*.pdb`, `*.ilk` and `*.exp`, so the next one cannot be staged.
4. **Dead code hidden behind `#[allow(dead_code)]`, and allows that hid nothing.** Each allow is a
   place the compiler is told not to say "unused", so a stale one hides the next dead thing.
   - `_import_anchor` functions in `src/relay/api_v2_did.rs` and
     `src/relay/storage/signed_objects.rs`: functions that existed only to "use" an import so it
     would not warn. The imports themselves were unused; both went, with the unused
     `compute_did_for_pubkey` re-export beside the first (a forwarding alias nothing called).
   - `_SERIALIZE` and `_path_unused` in signed_objects.rs's tests: a lock nothing took and a
     function nothing called, kept only to "use" two imports.
   - `opening_frame` and `split_wall_for_doorways` in `crates/humanity-ship/src/fibonacci.rs`:
     their own comments said "superseded by opening_casing v0.457" and "superseded by the
     per-wall `WallKind` path (v0.453)". 126 lines. (`SharedEdge`'s fields, which the second
     claimed to keep alive, are all read by the live `build_meshes`.)
   - The allows on `Storage::add_federated_server` (called from ten places) and
     `Storage::with_read_conn` (the read pool, used by every read path) were stale: both are used.

   Risk: none; the compiler checks every one of these now.
5. **Legacy and "kept for compatibility" leftovers** (the no-backwards-compatibility rule before
   v1.0 says change a shape outright, never keep the old path):
   - `src/renderer/hologram.rs`: the old orrery path, `load_solar_system`,
     `generate_hologram_from_data`, `generate_hologram_fallback` and their `SolarSystemData` /
     `CelestialBodyDef` (about 190 lines). The orrery has been built from the canonical
     `humanity_core::cosmos` model since v0.262.13 (`generate_hologram_from_cosmos`); nothing
     called the old path or its hardcoded fallback.
   - `crates/humanity-core/src/audio/sounds.rs`: twenty fallback path constants (interface,
     actions, ambient, music) that nothing read, all naming `data/audio/...` files that do not
     exist, and `SurfaceType::footstep_sound` ("Legacy: get the hardcoded fallback path").
   - `src/renderer/camera.rs`: `set_mouse_pressed` ("Legacy helper"), no caller.
   - `src/relay/handlers/broadcast.rs`: `broadcast_voice_rooms` ("legacy, kept for compatibility"),
     a wrapper that only forwarded to `broadcast_voice_channel_list`, no caller.
   - `crates/humanity-core/src/platform.rs`: `log_info` (a wrapper over `log::info!`),
     `current_time_secs` and `load_asset_bytes_sync`, the native halves of a platform layer
     nothing calls.

   Risk: none at run time; nothing reached any of them.
6. **Two loaders for `data/tasks/default_projects.json`.** `gui/loaders.rs` had
   `load_default_task_projects(data_dir)` (the data folder, then the built-in copy) that nothing
   called, while `gui/pages/tasks.rs` kept its own `load_default_projects()` that read the path
   relative to the WORKING folder, so the Tasks page started with no projects whenever the app
   was launched from anywhere but a folder holding `data/`. The page now uses the shared loader
   and the private copy is gone.
7. **`GuiState` fields that nothing reads.** A scan of every field of `GuiState` and `AppConfig`
   counted where each name appears in the code; these appeared only at their definition, their
   default and (for three) a write:
   - `map_zoom`, `voice_channel_ids`, `groups_settings_popup_open` (the groups retired with the
     relay's group tables), `server_settings_channel_name`, `server_settings_invite_code`: defined
     and defaulted, never touched again.
   - `map_selected_planet` (picked "Earth" at boot), `inventory_max_slots` (copied from the
     player's inventory every frame) and `map_planets` (the planet list built at boot): written,
     never read. With `map_planets` went its only producer, `gui::load_planets`, its `GuiPlanet`
     type and the test that checked the list it built (a list no page has shown since the Maps
     page reads `humanity_core::cosmos` itself).

   Not removed, because it is a defect rather than dead state: `identity_lookup_pending`, set by
   the Identity page's "Look up" button and read by nothing, so the button does nothing. Filed as
   BUG-435, fixed 2026-12-17: the button asks the server (src/gui/pages/identity_lookup.rs) and the
   flag is gone, replaced by the look-up's state.
8. **Functions, constants and types nothing calls (about 70), and the ratchet that keeps new ones
   out.** rustc's dead-code warning never fires for a `pub` item in a library crate, and every
   crate of ours is a library, so these were invisible to `just verify`. Each was found by the
   unreferenced-name scan below and confirmed by grep; removing some exposed others (their only
   caller was the first), which went too:
   - `src/assets/mod.rs`: the `AssetManager`'s generic loaders nobody called (`load_csv`,
     `load_toml`, `load_ron`, the `*_or_embedded` TOML, RON and JSON variants, `get_embedded_str`,
     `store`, `get`) and their private parsers. Only `load_csv_or_embedded` (for `game.csv`) and
     the hot-reload `invalidate` had callers; their cache stays for them.
   - The GUI: `drop_files::words_now`, `how_to::chosen_view` and `audience_shows`,
     `music::styles::style_now`, `Theme::icon_radius` and `half_gap`, `icons::paint_gamepad`,
     `sound_view::SEEK_TIP` (an English sentence written in code), `TreeState::clear_selection`.
   - The renderer: `Camera::uniforms_with_lights`, `is_transitioning`, the mirror's
     `mirror_target_size`, the skinning's `skin_joint_count`, the particles'
     `collect_all_vertices` and `particle_count`.
   - The relay: `handle_federation_welcome` (a duplicate of the welcome handling inline in
     `handlers/federation.rs`), `GameWorld::spawn_entity` and `despawn_entity`, and thirteen
     storage reads and writes no route used (`get_bug_by_id`, `get_user_listings`,
     `reorder_listing_images`, `load_messages_after`, `max_message_id`, `upsert_peer`,
     `is_channel_voice_enabled`, `voice_channel_exists`, `get_pinned_count`, `get_profiles_batch`,
     `count_signed_profiles`, `get_top_skills`, `get_trust_score_for_fp`). No table or column
     changed.
   - humanity-core: the physics wrapper's `add_rigid_body`, `add_collider`, `add_static_collider`
     and `remove_rigid_body`, `Asteroid::has_ore`, the landing tracker's `is_exempt` ("for tests",
     no test), `Port::fluid_out`, and `data_parse::parse_toml`.
   - humanity-terrain: `PlanetRenderer` and `PlanetLod` (the altitude-banded planet LOD "kept as
     the seed of the future landing arc" and never wired; the surface is `planet_chunks`), with
     `Icosphere::face_center` and `scaled_vertices`, `voxel_world_pos`, `MapGround::surface_of`
     and `beds_counted_at` (and the bed tile's `counts` it alone used), the vortex's
     `swirl_height_m` and `VORTEX_HEIGHT_GAIN`, and the ocean's `FOAM_J_THR` and `FOAM_SHARP`
     (their comment said "kept because the lockstep tests pin them"; no test or shader names them).
   - humanity-systems: `Inventory::remove_item_report`, `transfer_to`, `empty_slots` and
     `used_slots`, `mining::phase_secs` ("exposed so the Mining UI can draw a per-stage progress
     bar"; the UI never did) and the three phase-duration constants only it read, the rope's
     `breaking_n`, `ship_power::tap_watts`, the mech's `mech_state` and `is_overheated`, and the
     skill system's `level_ups` list: every level-up was
     pushed onto it and nothing ever drained it, so it only grew.
   - humanity-animation: `Pose::with_len`. humanity-ship: `generate_homestead` (a wrapper over
     `generate_from_layout(&load_layout_or_fallback())` with no caller).

   **The ratchet:** `scripts/check-unreferenced.js`, in `just lints`, finds every `pub` item under
   `src/` and `crates/*/src/` whose name appears exactly once in all the code (Rust, the web's
   JavaScript and HTML, the shaders, scripts and tests; a mention in a string counts as a use).
   A new one fails until it is used, removed, or added to `scripts/unreferenced-keep.json` with a
   reason. The 61 kept today are the questions below, the dev tools, wire shapes, and the areas
   other sessions held during this pass. `--list` prints the survey. Seen red: a probe function
   appended to `mining.rs` failed it with its path and line. Its tests:
   `scripts/tests/check-unreferenced.test.js`.
9. **Scripts whose job is done, or that cannot work.** Nothing (the Justfile, CI, the hooks,
   another script, a test) runs any of them:
   - `scripts/seed-tasks.py` and `scripts/seed-tasks.sh`: one-shot seeders that posted the
     feature list to the live server's task board. **The Python one carried a default API secret
     written into the file** (used when no argument was given). The file is gone from the tree but
     not from git history: if that value is, or ever was, the live relay's API secret, it should be
     rotated (the operator's call: secrets are his).
   - `scripts/dev-server.js`: a static server for a `ui/` folder that no longer exists.
   - `scripts/strip-em-dashes.js`, `strip-emdash-data.js`, `strip-emdash-strings.js` and
     `strip-emdash-web.js`: the June 2026 sweeps that replaced every em dash. The rule changed on
     2026-09-18 to "sparingly", with quotations reproduced EXACTLY, so running one now would break
     the current rule (it rewrites quoted text). `tests/emdash_lint.rs` holds the app's strings.
   - `scripts/reorg-docs.js`: the one-shot docs reorganisation of June 2026 ("One-shot docs
     reorg"), long since run.

### 2026-12-22, the operator's PC and GitHub (no source file changed)

The operator: "I almost feel like we should do a full cleanup of the files/folders. [...] We have to
careful not to break or lose anything valuable though." Done with his go-ahead, from `C:\Humanity`:

- **Copied first**, to `E:\HumanityOS\cleanup-2026-12-22\keep\`: every branch in one git bundle (the parked
  ones were on this PC only) and the old website's archive. Each copy was compared or restored to check it.
- **Moved to `delete-after-2027-01-22\` beside it** (6,915 files, 12.2 GB, each compared before its original
  went): test folders no script names, picture sweeps from August to October, two old test copies of the game
  and old logs. Kept in `.probe-rig/sweeps/`: the five sweeps the docs cite and the newest one.
- **Deleted:** 12 finished agents' worktrees and 59 GitHub branches, each with nothing that main lacked.
- **Left alone:** build folders. `scripts/pc-disk-guard.js` trims them every hour, and emptying them by hand
  only makes every session compile again.

**Never proposed for removal: icons, pictures and other art, used or not.** The same day: "I don't want to get
rid of any icons/assets like that as we might end up using them in the future. Unless we've replaced them with
like vector art or something I'm disinclined to delete icon art." So `assets/icons/` and
`web/shared/landing/` stay whole, though most of their files are named by nothing today.

## Found, not removed

Each needs a decision (the operator's, or the next pass's), or sat in an area another session held
during this pass. "Evidence" is how it was found to be unused; "risk" is what removing it costs.

### Features half-built or never wired (operator decisions)

- **The offline web bundle, `app/web/` (433 files).** Generated by `scripts/bundle-web.js` inside
  `just ship`; nothing reads it (its own README: "nothing consumes it yet: the feature is
  half-built"; the decision is recorded in docs/PRIORITIES.md). Proposal: finish it or drop the
  tree, the script and its Justfile lines. Risk: dropping removes a planned feature.
- **The `wasm` feature.** The root and `humanity-core` both carry a `wasm` feature (15 `cfg`
  sites, two WASM helpers left in `platform.rs`), the root declares `js-sys` and
  `wasm-bindgen-futures` that no root source uses, and nothing builds it (no CI job, no recipe).
  Proposal: confirm whether a browser build of the engine is still wanted; if not, remove the
  feature, its `cfg` branches and its dependencies. **Decided 2026-12-20: kept.** The operator:
  "I feel like we should consider having it. We're not using it at the moment but, that could be
  different a week or month from now." The question was a 3D view on the website someday (walking
  round the Captain's home), which the engine's own browser build would draw from the app's code.
  Still nothing builds it, so its first use starts by getting it to compile again
  ([engine-wasm.md](engine-wasm.md)).
- **The `mesh` feature's LoRa transport** (`src/relay/transport/lora.rs`, `LoraConfig`,
  `LoraTransport`, the `serialport` dependency): nothing constructs it. Same question.
- **Pipe routing** (`crates/humanity-systems/src/construction/routing.rs`, about 350 lines, and
  `data/routing_rules.ron`): nothing has drawn its plan since v0.530 (2026-06-24), when live
  connection lines replaced it; the commit kept it "for a possible future realistic routing render
  mode". Proposal: remove (git keeps it) unless that mode is on the roadmap. Risk: none at run time.
- **The cosmos position model** (`crates/humanity-core/src/ecs/cosmos.rs`, 498 lines:
  `VesselRegistry`, `ContainerRef`, `PositionInUniverse`): "Phase 2" of
  docs/design/cosmos-architecture.md (a 2026-05-09 proposal), never bridged to anything. Proposal:
  keep only if that proposal is still the plan.
- **The ship layout schema** (`crates/humanity-ship/src/layout.rs` and `rooms.rs`): no caller, and
  no data file has `ShipDef`'s shape (`data/ships/*.ron` are read by the relay in its own shape).
  docs/design/crowd-navigation.md section 4.3 plans its rung 3 on this rooms graph, so it stayed.
  Proposal: build that graph from `ship_structure` when rung 3 comes and delete these.
- **The homestead layout's file-or-fallback chain in the ship crate**
  (`fibonacci::load_layout_or_fallback`, `save_layout`, `fallback_layout`): the engine keeps its
  own fallback (`engine/world_sim.rs`); check whether the construction editor still uses these.
- **Content data with no loader**: `data/enchantments.csv`, `data/factions.ron`,
  `data/psychology.ron`, `data/dialogues.ron`, `data/materials/procedural_materials.ron`,
  `data/onboarding/sim_guides.json` ("Needs a render surface"), `data/constellations.geojson`
  (beside the `constellations.json` the sky reads), and most of `data/closed_loop/` (only
  `mothership.ron` is read by code). Several headers say "Loaded by AssetManager": the generic
  loaders they meant were the unused ones removed in entry 8. Proposal: wire each to the system it
  was written for, or remove it (git keeps it). Risk: content, not code; a decision per file.
- **`data/world/solar_system.ron`**: the drifted orrery copy whose only reader went in entry 5.
  It is still compiled in (`embedded_data`) and `lib.rs::find_data_dir` uses its presence to
  recognise a complete data folder. Proposal: point that check at a file the app reads, then
  delete it.
- **Relay storage with no caller that marks a missing feature, not just dead code**:
  `key_rotation.rs` (`record_key_rotation`, `get_key_rotation`, `resolve_current_key`: an identity
  key rotation is recorded by nothing); `cleanup_expired_friend_codes` (expired friend codes are
  never deleted: a retention question); `rebuild_fts_index`; the per-role limits
  `max_chars_for_role`, `max_upload_mb_for_role`, `max_uploads_per_user_for_role` (read by nothing;
  the flood-defense allowances by role are being built in another session, so they were left).
- **Input queues nothing feeds**: `CombatSystem::deal_damage` and `apply_effect`,
  `InventorySystem::queue_op`, `ContainerCompatibilitySystem::queue_store`. Damage arrives through
  the `damage_events` channel; the code each system's tick spends draining its queue never sees
  an entry. Proposal: remove each queue and its draining, or route the real events through it.
- **ECS components nothing attaches**: `Renderable`, `Hardpoints` (and `HardpointSlot`),
  `VoxelBody` (`crates/humanity-core/src/ecs/components.rs`).
- **`construction/structural.rs::analyze`**, the structural solver's "de-risk spike" entry point:
  no caller.
- **`mods::scan_mods`**: mod folders are never scanned, though `mods/` ships an example and
  `just mod-kat` runs. Check whether mods load another way before removing.
- **The Identity page's "Look up"** does nothing: BUG-435.

### Duplicates and needless layers

- **`now_ms()` is written 36 times** (eleven in `src/engine/`, six in `src/gui/`, fourteen in
  `src/relay/`, two in `src/net/`, three in the crates), returning `u64`, `i64` or `i128`.
  Proposal: one `humanity_core` clock helper (milliseconds since 1970 as `u64`, with an `i64`
  twin for SQLite) and delete the copies. It touches the DM and net files other sessions held, so
  it is the next pass's.
- **`smoothstep` is written 12 times** (renderer, terrain, animation, the Maps page). Several are
  deliberate mirrors of WGSL functions kept beside their shader's tests; the others could share
  one.
- **Two desktop-shortcut makers**: `scripts/create-shortcut.js` and `scripts/make-shortcut.ps1`
  both make the same shortcut to `scripts/launch.bat`; nothing calls either. Keep one.
- **The footstep fallback paths** in `crates/humanity-core/src/audio/sounds.rs` name
  `data/audio/sfx/*.ogg`, files that do not exist (the shipped sounds are under `assets/audio/`),
  so the fallback can never play. Proposal: drop the fallback argument and read the catalogue only.
- **The root `Cargo.toml` declares dependencies only the crates use since the split**:
  `thiserror`, `rand_core_06` (removed 2026-12-06 with the cryptography libraries' upgrade:
  nothing turned on a feature through it), `ml-dsa`, `ml-kem`, `blahaj` (no root source names them). Check
  with `cargo tree -e features` before removing: the root may be what turns on a feature a crate
  relies on (`ml-kem`'s `getrandom`). `humanity-animation` declares `log` and never uses it.
- **`docs/contributor/ENGINE_REFERENCE.md`** is dated 2026-04-01 (engine v0.88, "32,361 LOC
  across 97 Rust files"; the tree is about 880,000 lines now) and still calls itself the "Source of
  truth for AI agents". docs/ai/code-map.md and the crate cards replaced it. **Done 2026-11-29**
  (the orchestrator, at merge): moved to docs/history/2026-04-01-engine-reference.md under a
  "superseded" header, with its references repointed (docs/contributor/README.md,
  multi-agent-development.md), and the April hand-off file `.claude/next-session-prompt.md`, which
  nothing read and which named a path that no longer exists, removed. docs/design/multi-agent-development.md
  went the same way (docs/history/2026-04-25-multi-agent-development.md): it told agents to read
  and update the old reference, named the identity algorithm the project replaced, listed removed
  modules and asked for a version bump per Rust change; README.md and storage-architecture.md now
  point at docs/ai/orchestrator.md.
- **A backwards-compatibility test before v1.0**: `transit.rs`'s
  `the_repos_own_home_still_reads_in_an_older_build` keeps the repo's home readable by an OLDER
  build. Under the no-compatibility rule it may go; it guards a persisted format, so it is the
  operator's call.

### Dev and debug tooling (kept; listed so the owner can confirm)

- `billboard_bake::bake_billboard_to_png` ("reachable from the showcase IPC"; nothing calls it
  now), `Renderer::grass_instance_count` (a diagnostic nothing displays),
  `cloud_reference::phase_anchor` (its test stopped calling it), `layers::EGUI_DROP_DOWNS`,
  `ContainerRef::debug_label`.
- 41 scripts that no recipe, CI job, hook, script or test runs, most of them measurement tools
  from the cloud, ocean and HDR work (`cloud-*`, `ocean-*`, `band-census`, `hdr-ab/abdiff`,
  `home-sky-metrics`, `resolve-diag`), plus `archive-wordpress`, `backup-drill-pc.ps1`,
  `build-constitution`, `devlog-digest`, `download-etopo2022`, `dump-albedo-png`, `fix-doc-links`,
  `gen-loot-items`, `gen-og-banner`, `gen-test-glb`, `gen-web-galaxy-bg`,
  `generate-asset-manifest`, `generate-icon`, the three `humanity-*.sh` server helpers,
  `launch.sh`, `render-sky-wallpaper`, `serve-instrument-packs`, `test-perception-api`,
  `vps/clean-announcements.py` and `ws-test-client`. Proposal: a one-line index of what each is
  for (a Justfile recipe where it is still used), and drop what nobody claims.

### Areas other sessions held during this pass (look again next pass)

- `src/net/`: `api_v2.rs`'s group-message helpers (`submit_group_msg_v1`,
  `fetch_and_decrypt_group_messages`, "legacy convenience wrapper") after the relay's group tables
  were retired, and `group_e2ee.rs` with them; `dm_store::forget_permits_from`;
  `files_policy::NOT_SENT_PUBLIC` (an English sentence written in code; removed 2026-12-15, when
  `files_policy`'s words moved to `data/i18n/en.json` and nothing read it); `sync::set_player_id`;
  `voice::voice_session_status`.
- The relay's tailnet and Tor setup (`audience::on_tailnet`), `host_node::running_local_name`,
  `private_files::is_private_file`.
- The music crate's accessors with no caller (`composer::structure_section`, `piece_bar`,
  `run_dry`, `dsp::amp_to_db`, `mei::starts_word`, `mood::chord_index`, `render::bed_context`,
  `score::written_player`, `smf::qpm_at`, `seconds_at`, `voice::release_role`,
  `wavetable::level_count`): the crate is in active development.
- The shared widgets no page uses: `widgets::sidebar_frame`, `sidebar_dark_frame` (named by
  docs/design/ui-system.md), `rgb_section_divider` (the operator's 2026-06-08 divider), and
  `with_color`.
- Wire shapes nothing parses: `api::UserSkillQuery`, `api_v2_liveness::AttestedSessionPayload`,
  `api_v2_zk::StarkPresentationPayload`; and `SolanaRpc::with_timeout_ms` (its whole file went on 2026-12-22, BUG-636).
- `GuiState` fields named four times or fewer (about 95: definition, default, one write, one
  read is the usual shape, so most are fine): a field-by-field look for write-only ones, the
  `profile_*` group after the Profile page work lands.

## How to find more

- `node scripts/check-unreferenced.js --list`: every `pub` item whose name appears once in all the
  code. Its limits: a common name (`new`, `get`) used anywhere hides a dead one, and so does a name
  mentioned only inside its own file (a self-referencing type). A dead MODULE shows better by
  asking which files have no top-level name appearing in any other file.
- Settings and state: count where each field's name appears; two mentions (definition and default)
  means never read, three or four needs a look.
- Data files: tracked `data/` files that no code names by path, by file name or by folder.
- Scripts: `scripts/` files that no Justfile line, CI job, hook, script or test names.
- `#[allow(dead_code)]`: each one is a question; most remaining ones sit on fields a data file
  fills (serde reads them, nothing else does), which is fine.
